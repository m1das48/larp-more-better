# Musa's HDR mod for Larp More Better

This fork integrates [Musa's RenoDX shaders](https://github.com/mqhaji/renodx/tree/7ce10865729865042465a0ce52487b31d5b70ce2/src/games/gta6) into LMB v0.8.1. It adds 21 settings under **F10 → Display & HDR** and supports Vanilla, Vanilla+, PhotocurrentDRT, PsychoV-37 and SDR. No ReShade installation is required.

## Updating from 54d71c9

Replace the engine and shader folder together. The new shaders read 160 bytes per settings buffer. Mixing them with the old 128-byte engine can corrupt the image. Back up `renodx-musa.ini` before updating. Highlights, Shadows and Deep Shadow read the previous key names. Highlight Definition and Shadow Softness were removed upstream. Highlights, Shadows and Contrast now use an exponential scale with 50 as the neutral setting.

## Build on Windows

Use the Rust toolchain pinned in this repository, Visual Studio C++ build tools, Python 3 and the DirectX Shader Compiler (`dxc.exe` on PATH or set `DXC` to its full path). Run these commands in PowerShell from the fork root, with a separate checkout for RenoDX.

```powershell
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --locked --release -p larp --bin larp
git clone --branch gta6 https://github.com/mqhaji/renodx.git ../renodx-musa
git -C ../renodx-musa checkout --detach 7ce10865729865042465a0ce52487b31d5b70ce2
python musa/build.py ../renodx-musa target/musa-shaders
```

The build script checks the field order and compiles 37 programs twice. It changes the heap constants in a temporary copy for the 2,097,152-entry variant. The original HLSL checkout stays untouched.

For a package covering all launcher choices, save the first build as `bin/larp.exe`. Repeat the Cargo command with `-C target-cpu=znver5` and `-C target-cpu=alderlake` in `RUSTFLAGS`, copying each output to `bin/larp-znver5.exe` and `bin/larp-alderlake.exe` respectively before the next build overwrites it.

## Run

Back up the original executable in an existing LMB v0.8.1 installation. Copy `target/release/larp.exe` to `bin/larp.exe` and the complete `target/musa-shaders` directory to `bin/musa-shaders`, including `heap-2097152`. For HDR output, enable HDR in Windows and the launcher.

Make sure the launcher starts the modified `larp.exe`. Some CPU presets can select a separate executable such as `larp-znver5.exe`. Select the x86-64-v3 build in that case. Search for **RenoDX** in F10. Settings are saved in `bin/renodx-musa.ini`. Peak brightness defaults to automatic display detection.

With the shader directory present, the runtime disables the stock HDR tone mapping and vignette patch and bypasses external shader overrides. To restore stock controls, rename the directory or set `LARP_MUSA=0` before restarting.

## Verify and update

Check `logs/play.log.err` for `37 shader pairs loaded`. A `replacement accepted` entry confirms translation accepted a replacement. A `binding settings` entry marks the first settings upload attempt for a pass. Which passes run depends on the scene. The initial Windows test used an RTX 4080 SUPER. Other GPU vendors remain unverified.

- Keep [programs.json](programs.json) and [musa_programs.rs](../crates/larp-gpu/src/musa_programs.rs) in sync when updating the shader set. The alternate composite hash `fc1d3a0b71275bae` has incompatible inputs and is excluded.
- [musa.rs](../crates/larp-gpu/src/musa.rs) packs the shader constants at `b0, space50`. Check the field order against Musa's ShaderInjectData after updates.
- [settings.rs](../crates/larp-ingame-ui/src/settings.rs) defines the menu. [overlay.rs](../crates/larp-hle/src/settings/overlay.rs) connects it to the runtime. [check.rs](check.rs) covers the menu and constants.

Based on [LMB v0.8.1](https://github.com/larp-more-better/larp-more-better/commit/82a3657af3d76bd4daaa305663344a59ff32d8b5). Shader and tone mapping work by Musa and the RenoDX contributors. [musa_gamut.rs](../crates/larp-gpu/src/musa_gamut.rs) adapts Musa's CPU gamut calculations under the [MIT license](LICENSE-RenoDX.txt).
