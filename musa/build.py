"""Build both LMB view heap variants without editing the RenoDX checkout."""
from pathlib import Path
import concurrent.futures, json, os, shutil, subprocess, sys, tempfile, re

here = Path(__file__).resolve().parent
src = Path(sys.argv[1]).resolve() / 'src' / 'games' / 'gta6'
dest = Path(sys.argv[2]).resolve()
mapping = json.loads((here / 'programs.json').read_text())
dxc = os.environ.get('DXC', 'dxc')
assert len(mapping) == 37 and set(mapping) == set(re.findall(r'GameShader\(0x\w+, (\w+)\)', (src/'addon.cpp').read_text(encoding='utf8')))
with tempfile.TemporaryDirectory() as tmp:
    # Preserve the relative ../../shaders includes. Only change the two
    # heap constants in a staging copy for the 2M variant.
    root = Path(tmp)/'src'
    wide = root/'games/gta6'
    shutil.copytree(src, wide)
    shutil.copytree(src.parents[1]/'shaders', root/'shaders')
    common = wide/'common.hlsli'
    text = common.read_text(encoding='utf8')
    assert text.count('1000000u') == text.count('606783u') == 1
    common.write_text(text.replace('1000000u', '2097152u').replace('606783u', '1703935u'),encoding='utf8')
    def compile_one(item):
        source, out = item
        name, target, _ = source.name.split('.')
        stage = {'cs':'compute','ps':'pixel'}[target[:2]]
        out.mkdir(exist_ok=True,parents=True)
        path = out / f'{mapping[name]}.{stage}.dxil'
        subprocess.run([dxc,source,'-T',target,'-HV','2021','-DNDEBUG','-enable-16bit-types','-nologo','-O3','-Qstrip_reflect','-E','main','-Fo',path],check=True)
    jobs = [(s, out) for source,out in [(src,dest),(wide,dest/'heap-2097152')] for s in source.rglob('*.hlsl')]
    assert len(jobs)==74
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        list(pool.map(compile_one, jobs))
    print('37 programs built for both descriptor heap sizes')
