use serde_json::{json,Value};
use windows::core::BOOL;
use windows::Win32::{Foundation::*,Graphics::Gdi::*,UI::WindowsAndMessaging::*};
pub const ARQUIVO: &str = "captura.json";
pub fn caminho() -> std::path::PathBuf { crate::ajustes::dados().join(ARQUIVO) }

pub fn ler() -> Value {
    std::fs::read(caminho()).ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}
pub fn por(k: &str, v: Value) {
    let mut config = ler();
    config[k] = v;
    salvar(config);
}
pub fn limpar_win_reservados() -> bool {
    let mut config = ler();
    let Some(teclas) = config["teclas"].as_object_mut() else { return false };
    let antes = teclas.len();
    teclas.retain(|_, hotkey| {
        !(hotkey[0].as_u64().is_some_and(|m| m & 8 != 0)
            && matches!(hotkey[1].as_u64(), Some(0x44 | 0x4d)))
    });
    let mudou = teclas.len() != antes;
    if mudou { salvar(config); }
    mudou
}
pub fn por_tecla(k: &str, modificadores: u32, tecla: u32) {
    let mut config = ler();
    if !config["teclas"].is_object() { config["teclas"] = json!({}); }
    config["teclas"][k] = json!([modificadores, tecla]);
    salvar(config);
}
fn salvar(config: Value) {
    let path = caminho();
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&temp, serde_json::to_vec_pretty(&config).unwrap()).is_ok() {
        let _ = std::fs::rename(&temp, &path);
    }
    let _ = std::fs::remove_file(temp);
}
pub fn n(c: &Value, k: &str, d: i64) -> i64 { c[k].as_i64().unwrap_or(d) }
pub fn classe(h: HWND) -> String { let mut b = [0u16; 80]; let n = unsafe { GetClassNameW(h, &mut b) } as usize; String::from_utf16_lossy(&b[..n]) }
pub fn telas() -> Vec<RECT> {
    extern "system" fn cb(_: HMONITOR, _: HDC, r: *mut RECT, l: LPARAM) -> BOOL { unsafe { (*(l.0 as *mut Vec<RECT>)).push(*r); } TRUE }
    let mut v: Vec<RECT> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(cb), LPARAM(&mut v as *mut _ as isize)); }
    v
}
