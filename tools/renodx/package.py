"""Build the three LMB CPU variants and a matched shader pack on Windows."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
REV = "b2844a69828bf81fff7b5bd4cace16437ddb1847"
CPUS = {"x86-64-v3": "larp.exe", "znver5": "larp-znver5.exe", "alderlake": "larp-alderlake.exe"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("renodx", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    src = args.renodx.resolve()
    out = args.output.resolve()
    git = ["git", "-C", str(src)]
    if subprocess.check_output(git + ["rev-parse", "HEAD"], text=True).strip() != REV:
        parser.error(f"Check out the reviewed RenoDX revision {REV}")
    if subprocess.check_output(git + ["status", "--porcelain", "--", "src/games/gta6", "src/shaders"]):
        parser.error("Use a clean shader source tree")
    out.mkdir(parents=True, exist_ok=True)
    dest = out / f"LMB-0.8.1-Musa-HDR-{REV[:7]}-PsychoV-Smootherstep-All-CPU.zip"
    if dest.exists():
        parser.error(f"Already exists: {dest}")
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        folder = Path(tmp) / "bin"
        shaders = folder / "musa-shaders"
        subprocess.run([sys.executable, HERE / "build.py", src, shaders], check=True)
        mapping = json.loads((HERE / "programs.json").read_text())
        names = {f"{h}.{'compute' if k.startswith('CS_') else 'pixel'}.dxil" for k, h in mapping.items()}
        for tree in (shaders, shaders / "heap-2097152"):
            if len(names) != len(mapping) or {p.name for p in tree.glob("*.dxil")} != names:
                raise ValueError(f"Unexpected shader set: {tree}")
        for cpu, leaf in CPUS.items():
            print(f"Building {cpu}", flush=True)
            env = dict(os.environ, RUSTFLAGS=f"-C target-cpu={cpu}")
            env.pop("CARGO_ENCODED_RUSTFLAGS", None)
            subprocess.run(["cargo", "build", "--locked", "--release", "--target-dir", target,
                            "-p", "larp", "--bin", "larp"], cwd=ROOT, env=env, check=True)
            exe = folder / leaf
            shutil.copyfile(target / "release/larp.exe", exe)
            data = exe.read_bytes()
            if f"RenoDX Musa {REV[:7]}".encode() not in data or f"larp: {leaf} needs".encode() not in data:
                raise ValueError(f"Wrong runtime or CPU guard in {leaf}")
        files = {p.relative_to(tmp).as_posix(): p for p in folder.rglob("*") if p.is_file()}
        if len(files) != 2 * len(mapping) + len(CPUS):
            raise ValueError("Unexpected package contents")
        archive = Path(tmp) / dest.name
        with zipfile.ZipFile(archive, "x", zipfile.ZIP_DEFLATED, compresslevel=7) as z:
            for name, path in files.items():
                z.write(path, name)
        with zipfile.ZipFile(archive) as z:
            for name, path in files.items():
                if z.read(name) != path.read_bytes():
                    raise ValueError(name)
        with archive.open("rb") as source, dest.open("xb") as output:
            shutil.copyfileobj(source, output)
        print(dest)


if __name__ == "__main__":
    main()
