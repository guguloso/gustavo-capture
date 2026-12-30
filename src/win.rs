use crate::regras::classe;
use std::{collections::HashMap,sync::{LazyLock,Mutex}};
use windows::core::{w, BOOL, HSTRING, PWSTR};
use windows::Win32::{Foundation::*,Graphics::{Dwm::*,Gdi::*},System::Threading::*,UI::{Input::KeyboardAndMouse::*,WindowsAndMessaging::*}};
const SHELL: &[&str] = &["#32769", "Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "Windows.UI.Core.CoreWindow", "NotifyIconOverflowWindow"];
pub fn da_mesa(h: HWND) -> bool { SHELL.contains(&classe(h).as_str()) }
pub fn titulo(h: HWND) -> String { let mut b = [0u16; 300]; let n = unsafe { GetWindowTextW(h, &mut b) } as usize; String::from_utf16_lossy(&b[..n]) }
pub fn pid(h: HWND) -> u32 { let mut p = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut p)); } p }
pub fn exe_pid(p: u32) -> String {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, p) else { return String::new() };
        let (mut b, mut n) = ([0u16; 1024], 1024u32);
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(h);
        if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}
pub fn exe(h: HWND) -> String {
    static C: LazyLock<Mutex<HashMap<(isize, u32), String>>> = LazyLock::new(Default::default);
    let k = (h.0 as isize, pid(h));
    let mut c = C.lock().unwrap();
    if c.len() > 500 { c.clear(); }
    c.entry(k).or_insert_with(|| exe_pid(k.1)).clone()
}
pub fn base(e: &str) -> String { let b = e.replace('/', "\\"); let b = b.rsplit('\\').next().unwrap_or("").to_lowercase(); b.strip_suffix(".exe").unwrap_or(&b).to_string() }
/// Nome de exibicao do programa (Brave Browser, Discord...).
pub fn nome_app(e: &str) -> String {
    static C: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
    if let Some(n) = C.lock().unwrap().get(e) { return n.clone(); }
    use windows::Win32::Storage::FileSystem::*;
    let mut o = e.rsplit('\\').next().unwrap_or("").to_string();
    if o.to_lowercase().ends_with(".exe") { o.truncate(o.len() - 4); }
    unsafe {
        let c = HSTRING::from(e);
        let n = GetFileVersionInfoSizeW(&c, None);
        let mut b = vec![0u8; n as usize];
        if n > 0 && GetFileVersionInfoW(&c, None, n, b.as_mut_ptr() as *mut _).is_ok() {
            let (mut p, mut t) = (std::ptr::null_mut(), 0u32);
            if VerQueryValueW(b.as_ptr() as *const _, w!("\\VarFileInfo\\Translation"), &mut p, &mut t).as_bool() && t >= 4 {
                let (x, y) = (*(p as *const u16), *(p as *const u16).add(1));
                if VerQueryValueW(b.as_ptr() as *const _, &HSTRING::from(format!("\\StringFileInfo\\{x:04x}{y:04x}\\FileDescription")), &mut p, &mut t).as_bool() && t > 1 {
                    let v = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, t as usize)).trim_end_matches('\0').trim().to_string();
                    if v.chars().count() > 1 && v.chars().count() < 40 { o = v; }
                }
            }
        }
    }
    let mut k = o.chars();
    let o = k.next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + k.as_str());
    C.lock().unwrap().insert(e.into(), o.clone());
    o
}
fn estilo(h: HWND) -> u32 { unsafe { GetWindowLongPtrW(h, GWL_STYLE) as u32 } }
fn ex(h: HWND) -> u32 { unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 } }
fn por_ex(h: HWND, v: u32) { unsafe { SetWindowLongPtrW(h, GWL_EXSTYLE, v as isize); } }
fn dono(h: HWND) -> bool { unsafe { GetWindow(h, GW_OWNER) }.is_ok_and(|x| !x.is_invalid()) }
fn oculta(h: HWND) -> bool { let mut c = 0u32; unsafe { let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut c as *mut _ as *mut _, 4); } c != 0 }
pub fn todas() -> Vec<HWND> { extern "system" fn cb(h: HWND, l: LPARAM) -> BOOL { unsafe { (*(l.0 as *mut Vec<HWND>)).push(h); } TRUE } let mut v: Vec<HWND> = vec![]; unsafe { let _ = EnumWindows(Some(cb), LPARAM(&mut v as *mut _ as isize)); } v }
#[derive(Clone, Debug)] pub struct Jan { pub h: isize, pub exe: String, pub t: String }
/// Janela normal de programa: visivel, com titulo, sem dono.
pub fn comum(h: HWND) -> bool { unsafe { IsWindowVisible(h).as_bool() && !dono(h) && ex(h) & WS_EX_TOOLWINDOW.0 == 0 && !titulo(h).is_empty() && !da_mesa(h) && pid(h) != std::process::id() } }
pub fn janelas() -> Vec<Jan> { todas().into_iter().filter(|h| comum(*h) && !oculta(*h)).map(|h| Jan { h: h.0 as isize, exe: exe(h), t: titulo(h) }).collect() }
/// Janela principal de programa, com moldura e sem dono? Serve antes mesmo de ela aparecer ou ter titulo.
pub fn programa(h: HWND) -> bool { let s = estilo(h); s & WS_CHILD.0 == 0 && s & WS_CAPTION.0 == WS_CAPTION.0 && s & 0x70000 != 0 && ex(h) & 0x2000a0 == 0 && !dono(h) && !da_mesa(h) }
pub fn frente() -> HWND { unsafe { GetForegroundWindow() } }
pub fn existe(h: HWND) -> bool { unsafe { IsWindow(Some(h)) }.as_bool() }
pub fn visivel(h: HWND) -> bool { unsafe { IsWindowVisible(h) }.as_bool() }
pub fn minimizada(h: HWND) -> bool { unsafe { IsIconic(h) }.as_bool() }
pub fn retangulo(h: HWND) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetWindowRect(h, &mut r); } r }
/// Contorno visivel, sem a borda invisivel do Windows 10.
pub fn moldura(h: HWND) -> RECT { let mut r = RECT::default(); if unsafe { DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut _, 16) }.is_err() || r.right <= r.left { return retangulo(h); } r }
pub fn sumida(h: HWND) -> bool { !visivel(h) || oculta(h) }
pub fn principal() -> RECT { unsafe { let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY), &mut m); m.rcMonitor } }
/// Janela que de fato aparece na frente: fora as escondidas pelo Windows, as invisiveis e as que so deixam o mouse passar.
pub fn tampa(h: HWND) -> bool { !h.is_invalid() && visivel(h) && !minimizada(h) && !oculta(h) && !da_mesa(h) && pid(h) != std::process::id() && !classe(h).starts_with("GustavoCaptura") && ex(h) & (WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) == 0 && camada(h) != Some(0) }
pub fn tela_cheia() -> bool {
    let h = frente();
    if !tampa(h) { return false; }
    if unsafe { IsZoomed(h) }.as_bool() && estilo(h) & WS_THICKFRAME.0 != 0 { return false; } // maximizada nao e tela cheia, mesmo que a barra ainda nao tenha reservado o lugar dela
    unsafe {
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTOPRIMARY), &mut m).as_bool() || m.dwFlags & 1 == 0 { return false; }
        let (a, r) = (retangulo(h), m.rcMonitor);
        a.left <= r.left + 1 && a.top <= r.top + 1 && a.right >= r.right - 1 && a.bottom >= r.bottom - 1
    }
}
pub fn no_topo(h: HWND) { unsafe { let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); } }
pub fn trazer(h: HWND) { unsafe { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } let _ = SetForegroundWindow(h); } }
/// Como `trazer`, mas confere se veio e insiste por outros caminhos. Espera pelo programa: so em linha separada.
pub fn focar(h: HWND) { unsafe { if SetForegroundWindow(h).as_bool() && frente() == h { return; } keybd_event(0xe8, 0, KEYBD_EVENT_FLAGS(0), 0); keybd_event(0xe8, 0, KEYEVENTF_KEYUP, 0); let _ = SetForegroundWindow(h); } }
/// O programa que a pessoa esta usando: se o dock ou outra janela nossa ficou com a vez, e o de cima da pilha.

#[derive(Clone)] pub struct Foto { pub px: std::sync::Arc<Vec<u8>>, pub w: i32, pub h: i32 }
pub fn camada(h: HWND) -> Option<u8> {
    if ex(h) & WS_EX_LAYERED.0 == 0 { return Some(255); }
    let (mut v, mut f) = (255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
    (unsafe { GetLayeredWindowAttributes(h, None, Some(&mut v), Some(&mut f)) }.is_ok() && f == LWA_ALPHA).then_some(v)
}