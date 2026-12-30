use windows::core::{w, HSTRING};
use windows::Win32::{UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL}};

pub fn abrir(alvo: &str, argumentos: &str) {
    unsafe {
        let _ = ShellExecuteW(None, w!("open"), &HSTRING::from(alvo),
            &HSTRING::from(argumentos), None, SW_SHOWNORMAL);
    }
}

pub fn mostrar(path: &std::path::Path) {
    abrir("explorer.exe", &format!("/select,\"{}\"", path.display()));
}

pub fn insistir<T>(mut f: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> { for _ in 0..9 { if let Ok(x) = f() { return Ok(x); } std::thread::sleep(std::time::Duration::from_millis(110)); } f() }
pub fn para_lixeira(p: &std::path::Path) -> bool {
    use windows::Win32::UI::Shell::*;
    let mut w: Vec<u16> = p.to_string_lossy().encode_utf16().collect(); w.extend([0, 0]);
    let mut o = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: windows::core::PCWSTR(w.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut o) == 0 && !p.exists() }
}
