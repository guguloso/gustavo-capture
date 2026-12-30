use serde_json::Value;
use std::os::windows::process::CommandExt;
use windows::core::{w, HSTRING};
use windows::Win32::{Foundation::*, System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW}, UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}};

const BANDEJA: u32 = WM_APP + 1;
const RELER: u32 = WM_APP + 2;
const CLASSE: windows::core::PCWSTR = w!("GustavoCapturaBandeja");
static GANCHO: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static PRINT_WIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static SEGURANDO_CORTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

const ATALHOS: [(&str, u32, u32, &[&str]); 8] = [
    ("faz:painel", 3, 0x5a, &["--painel"]),
    ("clipe", 1, 0x79, &["--clipar"]),
    ("print", 0, 0x2c, &["--print", "area"]),
    ("print_tela", 2, 0x2c, &["--print", "tela"]),
    ("print_janela", 4, 0x2c, &["--print", "janela"]),
    ("gravar", 3, 0x47, &["--gravar"]),
    ("gravar_area", 7, 0x47, &["--gravar", "area"]),
    ("cor", 3, 0x43, &["--print", "cor"]),
];

pub fn tecla(c: &Value, k: &str) -> (u32, u32) {
    let padrao = ATALHOS.iter().find(|t| t.0 == k).map_or((0, 0), |t| (t.1, t.2));
    c["teclas"][k].as_array().filter(|a| a.len() == 2)
        .and_then(|a| Some((a[0].as_u64()? as u32, a[1].as_u64()? as u32)))
        .unwrap_or(padrao)
}

pub fn nome((m, v): (u32, u32)) -> String {
    let mut s = String::new();
    for (bit, nome) in [(8, "Win + "), (2, "Ctrl + "), (1, "Alt + "), (4, "Shift + ")] {
        if m & bit != 0 { s.push_str(nome); }
    }
    let tecla = match v {
        0x2c => "Print Screen".into(),
        0x70..=0x87 => format!("F{}", v - 0x6f),
        0x30..=0x39 | 0x41..=0x5a => char::from_u32(v).unwrap().to_string(),
        _ => format!("VK {v:#x}"),
    };
    s + &tecla
}

pub fn eu(args: &[&str]) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).args(args).creation_flags(0x08000000).spawn();
    }
}

pub fn hora_exe() -> Option<std::time::SystemTime> {
    std::env::current_exe().and_then(std::fs::metadata).and_then(|m| m.modified()).ok()
}

pub fn reler() {
    unsafe {
        if let Ok(h) = FindWindowW(CLASSE, None) {
            let _ = PostMessageW(Some(h), RELER, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe fn registrar(h: HWND, c: &Value) -> Vec<String> {
    PRINT_WIN.store(c["print_win"] != false, std::sync::atomic::Ordering::Relaxed);
    let mut falhas = Vec::new();
    for (i, (chave, _, _, _)) in ATALHOS.iter().enumerate() {
        let _ = UnregisterHotKey(Some(h), i as i32);
        let (m, v) = tecla(c, chave);
        if m & 8 != 0 && matches!(v, 0x44 | 0x4d) { continue; }
        if v != 0 && c["atalhos"] != false && RegisterHotKey(Some(h), i as i32, HOT_KEY_MODIFIERS(m) | MOD_NOREPEAT, v).is_err() {
            falhas.push(nome((m, v)));
        }
    }
    falhas
}

fn dados_icone(h: HWND) -> NOTIFYICONDATAW {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, uCallbackMessage: BANDEJA,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        hIcon: unsafe { let i = GetModuleHandleW(None).unwrap(); LoadIconW(Some(i.into()), windows::core::PCWSTR(1 as *const u16)).unwrap_or_default() },
        ..Default::default()
    };
    for (destino, letra) in d.szTip.iter_mut().zip("Gustavo Captura".encode_utf16()) {
        *destino = letra;
    }
    d
}

pub fn fechar() {
    unsafe {
        if let Ok(h) = FindWindowW(CLASSE, None) {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn esperar_saida() {
    for _ in 0..20 {
        if unsafe { FindWindowW(CLASSE, None) }.is_err() { break; }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    std::thread::sleep(std::time::Duration::from_millis(400));
}

pub fn abrir(mostrar_painel: bool) {
    unsafe {
        let Ok(trava) = CreateMutexW(None, false, w!("GustavoCapturaUnico")) else { return };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(trava);
            if mostrar_painel { crate::painel::abrir(); }
            return;
        }
        let i = GetModuleHandleW(None).unwrap();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: i.into(), lpszClassName: CLASSE, ..Default::default() });
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, CLASSE, w!("Gustavo Captura"), WS_POPUP, 0, 0, 0, 0, None, None, Some(i.into()), None) else { return };
        let d = dados_icone(h);
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
        if crate::regras::limpar_win_reservados() {
            crate::instala::dialogo("Removi Win + D e Win + M dos atalhos salvos. O Windows reserva essas combinações para a área de trabalho e para minimizar as janelas.");
        }
        let c = crate::regras::ler();
        let falhas = registrar(h, &c);
        if c["gr_on"] == true { crate::clipador::ligar(); }
        if !falhas.is_empty() {
            let msg = format!("Atalhos ocupados ou reservados pelo Windows:\n{}\n\nVocê pode usar o menu do ícone do app na bandeja.", falhas.join("\n"));
            MessageBoxW(None, &HSTRING::from(msg), w!("Gustavo Captura"), MB_OK | MB_ICONINFORMATION);
        }
        if mostrar_painel { eu(&["--painel"]); }
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(teclas_globais), None, 0).unwrap_or_default();
        GANCHO.store(hook.0 as isize, std::sync::atomic::Ordering::Relaxed);
        crate::atualiza::vigiar();
        std::thread::spawn(|| loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            if crate::clipador::falta_prova() && !crate::win::tela_cheia()
                && crate::painel::gravando().is_none() {
                eu(&["--clipes", "prova"]);
            }
        });
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 { DispatchMessageW(&m); }
        let gancho = GANCHO.swap(0, std::sync::atomic::Ordering::Relaxed);
        if gancho != 0 { let _ = UnhookWindowsHookEx(HHOOK(gancho as *mut _)); }
        let _ = Shell_NotifyIconW(NIM_DELETE, &d);
        let _ = CloseHandle(trava);
    }
}

unsafe fn menu(h: HWND) {
    let Ok(menu) = CreatePopupMenu() else { return };
    for (id, titulo) in [(1, "Painel de captura"), (2, "Salvar clipe"), (3, "Print de uma área"), (4, "Print da tela"), (5, "Galeria de clipes"), (7, "Buscar atualizações"), (6, "Sair")] {
        let _ = AppendMenuW(menu, MF_STRING, id, &HSTRING::from(titulo));
    }
    let mut p = POINT::default();
    let _ = GetCursorPos(&mut p);
    let _ = SetForegroundWindow(h);
    let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, Some(0), h, None).0;
    let _ = DestroyMenu(menu);
    let _ = PostMessageW(Some(h), WM_NULL, WPARAM(0), LPARAM(0));
    match id {
        1 => eu(&["--painel"]),
        2 => eu(&["--clipar"]),
        3 => eu(&["--print", "area"]),
        4 => eu(&["--print", "tela"]),
        5 => eu(&["--galeria"]),
        6 => { let _ = DestroyWindow(h); }
        7 => eu(&["--atualizar"]),
        _ => {}
    }
}

unsafe extern "system" fn teclas_globais(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let tecla = &*(lp.0 as *const KBDLLHOOKSTRUCT);
        let down = wp.0 as u32 == WM_KEYDOWN || wp.0 as u32 == WM_SYSKEYDOWN;
        let up = wp.0 as u32 == WM_KEYUP || wp.0 as u32 == WM_SYSKEYUP;
        if tecla.vkCode == 0x53 {
            if up && SEGURANDO_CORTE.swap(false, std::sync::atomic::Ordering::Relaxed) {
                return LRESULT(1);
            }
            if down && PRINT_WIN.load(std::sync::atomic::Ordering::Relaxed)
                && (GetAsyncKeyState(VK_LWIN.0 as i32) < 0 || GetAsyncKeyState(VK_RWIN.0 as i32) < 0)
                && GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 {
                if !SEGURANDO_CORTE.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    eu(&["--print", "area"]);
                }
                return LRESULT(1);
            }
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        BANDEJA if lp.0 as u32 == WM_RBUTTONUP => menu(h),
        BANDEJA if lp.0 as u32 == WM_LBUTTONDBLCLK => eu(&["--painel"]),
        WM_HOTKEY => if let Some(t) = ATALHOS.get(wp.0) { eu(t.3); },
        RELER => { registrar(h, &crate::regras::ler()); }
        WM_DESTROY => {
            crate::clipador::parar();
            crate::gravador::parar_aberta();
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}

