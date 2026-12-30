use windows::Win32::Foundation::HGLOBAL;
pub fn colado() -> Option<String> {
    use windows::Win32::System::{DataExchange::*, Memory::*};
    unsafe {
        OpenClipboard(None).ok()?;
        let r = GetClipboardData(13).ok().and_then(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; if p.is_null() { return None; } let s = windows::core::PCWSTR(p).to_string().ok(); let _ = GlobalUnlock(g); s });
        let _ = CloseClipboard();
        r.map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s.len() < 2000)
    }
}

pub fn cor_atual() -> u32 {
    crate::regras::ler()["acento_hex"].as_str()
        .and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok())
        .filter(|v| *v <= 0xffffff)
        .unwrap_or(0x98989d)
}
