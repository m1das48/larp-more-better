//! Shared between the renderer and the F10 catalog. The choice is fixed for this process.
pub fn directory() -> std::path::PathBuf {
    std::env::current_exe()
        .expect("LMB executable")
        .with_file_name("musa-shaders")
}
pub fn active() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // LMB's launcher sets LARP_SHADER_REPLACE=off when its optional
    // external override directory is empty. The integrated Musa pack
    // has its own switch and never consumes that external directory.
    *ON.get_or_init(|| {
        directory().is_dir()
            && !std::env::var("LARP_MUSA")
                .is_ok_and(|s| matches!(s.to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    })
}
