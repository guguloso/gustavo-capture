use std::path::Path;
pub fn atalho_para(alvo: &Path, pasta: &Path, onde: &Path, sobre: &str) -> bool {
    use windows::core::{Interface, HSTRING};
    use windows::Win32::{System::Com::*, UI::Shell::*};
    (|| unsafe {
        if let Some(d) = onde.parent() { let _ = std::fs::create_dir_all(d); }
        let s: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        s.SetPath(&HSTRING::from(alvo.as_os_str()))?;
        s.SetWorkingDirectory(&HSTRING::from(pasta.as_os_str()))?;
        s.SetDescription(&HSTRING::from(sobre))?;
        s.cast::<IPersistFile>()?.Save(&HSTRING::from(onde.as_os_str()), true)
    })().is_ok()
}

