pub fn dados() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let pasta = base.join(crate::NOME);
    let _ = std::fs::create_dir_all(&pasta);
    pasta
}
