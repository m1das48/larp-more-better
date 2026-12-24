# Musa's HDR mod for Larp More Better

This fork integrates [Musa's RenoDX shaders](https://github.com/mqhaji/renodx/tree/b2844a69828bf81fff7b5bd4cace16437ddb1847/src/games/gta6) into LMB v0.8.1. It adds 21 settings under **F10 → Display** and supports Vanilla, Vanilla+, PhotopicDRT, psychoV (Test37), psychoV (new) and SDR. No ReShade installation is required.

## psychoV (new)

This fork adds an optional custom37 variant alongside Musa's original psychoV. Select it in **F10 → Display → RenoDX Tone Mapper**. The INI keeps SDR at 4 and assigns the new mode 5.

- Both calibration and rendering use automatic compression h. At 450 nits peak and 100 nits Game Brightness, h is approximately 1.323.
- At neutral grading the curve uses Musa's calibrated exposure and cone exponent through scene gray (0.18). A cubic Hermite segment in log luminance connects it to a cone exponent of 1 at 0.72 (+2 EV). The derivative controls the color response through the transition.
- Saturation 50 sets purity to 1 without the original ODT saturation multiplier.

[custom37.hlsli](../tools/renodx/custom37.hlsli) implements the variant. The [integration patch](../tools/renodx/custom37.patch) applies to a temporary copy during the build. The RenoDX checkout stays clean.

## Updating to b2844a6

Replace all three executables and the complete `bin/musa-shaders` directory together. Back up your INI first. The same 21 settings and the 128-byte layout from 04f5a17 still apply. The update includes Musa's PhotopicDRT and PsychoV saturation adjustments and QuasiLog changes.

## Footage shaders

The [program map](../tools/renodx/programs.json) includes the original 37 entries and 136 additional PostFXFootage pixel shaders. These cover 27 blend modes in five texture layouts plus one entity-mask pass. LMB identifies the latter as `PS_PostFXFootage_Normal_TexSingleRGBA_UseEntityMask` (hash `46e2b7ce96f78e48`). Musa calls it `EPS_PostFXFootage_Normal_TexSingleRGBA_UseEntityMask`. The unmodified HLSL uses the mask when blending footage over the frame. The separate displacement and mask-writing passes are outside the upstream replacement set.

The mapping uses LMB container hashes, not the source build's shader identifiers. 156 programs read the settings CBV at b0, space50. Each program ships in both descriptor heap variants.

## Build on Windows

Use the Rust toolchain pinned in this repository, Visual Studio C++ build tools, Python 3 and the DirectX Shader Compiler (`dxc.exe` on PATH or set `DXC` to its full path). Run these commands in PowerShell from the fork root, with a separate checkout for RenoDX.

```powershell
git clone --branch gta6 https://github.com/mqhaji/renodx.git ../renodx-musa
git -C ../renodx-musa checkout --detach b2844a69828bf81fff7b5bd4cace16437ddb1847
python tools/renodx/package.py ../renodx-musa ../packages
```

The script verifies the reviewed revision and the shader buffer layout, compiles both descriptor heap variants in a temporary directory, builds the three CPU executables and verifies all 349 ZIP entries. It leaves the installation untouched. Use an empty output directory or move the previous ZIP before rebuilding the same revision.

For a new upstream revision, review changes to `addon.cpp`, `shared.h`, `gamut.hpp`, shader inputs and the program list first. Update the integration, tests, revision in `package.py` and the version logged by `shader_replace.rs` together. The script cannot infer changes in slider semantics or packing from shader names.

## Run

Back up the existing engine files, shader directory and INI. Extract the ZIP into the LMB v0.8.1 root folder and replace the included files together. For HDR output, enable HDR in Windows and the launcher.

The launcher automatically selects one of the three packaged CPU variants. Search for **RenoDX** in F10. Settings are saved in `bin/renodx-musa.ini`. Peak brightness defaults to automatic display detection.

With the shader directory present, the runtime disables the stock HDR tone mapping and vignette patch and bypasses external shader overrides. To restore stock controls, rename the directory or set `LARP_MUSA=0` before restarting.

## Verify and update

Check `logs/play.log.err` for `173 shader pairs loaded`. A `replacement accepted` entry confirms translation accepted a replacement. A `binding settings` entry marks the first settings upload attempt for a pass. Which passes run depends on the scene. The initial Windows test used an RTX 4080 SUPER. Other GPU vendors remain unverified.

- Keep [programs.json](../tools/renodx/programs.json) and [renodx_programs.rs](../crates/larp-gpu/src/renodx_programs.rs) in sync when updating the shader set. The alternate composite hash `fc1d3a0b71275bae` has incompatible inputs and is excluded.
- [renodx.rs](../crates/larp-gpu/src/renodx.rs) packs the shader constants at `b0, space50`. Check the field order against Musa's ShaderInjectData after updates.
- [settings.rs](../crates/larp-ingame-ui/src/settings.rs) defines the menu. [overlay.rs](../crates/larp-hle/src/settings/overlay.rs) connects it to the runtime. [check.rs](../tools/renodx/check.rs) covers the menu and constants.

Based on [LMB v0.8.1](https://github.com/larp-more-better/larp-more-better/commit/82a3657af3d76bd4daaa305663344a59ff32d8b5). Shader and tone mapping work by Musa and the RenoDX contributors. [renodx_gamut.rs](../crates/larp-gpu/src/renodx_gamut.rs) adapts Musa's CPU gamut calculations under the [MIT license](../third-party/renodx/LICENSE.txt).
