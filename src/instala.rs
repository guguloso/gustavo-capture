use crate::{atualiza, fundo, reg::{self, Raiz::U, Val}};
use std::{fs, io, path::{Path, PathBuf}, process::Command};
use windows::core::{w, HSTRING};
use windows::Win32::UI::WindowsAndMessaging::*;

const EXE: &str = "GustavoCaptura.exe";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const DESINST: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\GustavoCaptura";

fn destino() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir).join(r"Programs\GustavoCaptura")
}
fn programa() -> PathBuf { destino().join(EXE) }
pub fn tem() -> bool { programa().is_file() }

pub fn sou_setup() -> bool {
    std::env::current_exe().ok().and_then(|p| p.file_stem().map(|n| n.to_string_lossy().to_ascii_lowercase()))
        .is_some_and(|n| n.starts_with("gustavocaptura-setup"))
}

pub fn abrir_instalado(a: &[&str]) {
    if let Ok(p) = Command::new(programa()).args(a).spawn() {
        unsafe { let _ = AllowSetForegroundWindow(p.id()); }
    }
}

fn atalhos() -> [Option<PathBuf>; 2] {
    use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::*};
    [&FOLDERID_Programs, &FOLDERID_Desktop].map(|id| unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(|s| PathBuf::from(s).join("Gustavo Captura.lnk"))
    })
}

fn gravando() -> bool { crate::painel::gravando().is_some() }

pub fn bloquear_gravacao() -> Result<(), String> {
    if gravando() { return Err("Finalize a gravação antes de atualizar.".into()); }
    Ok(())
}

pub fn substituir(alvo: &Path, dados: &[u8]) -> io::Result<()> {
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let id = std::process::id();
    let novo = alvo.with_extension(format!("{id}.novo"));
    let velho = alvo.with_extension(format!("{id}.anterior"));
    fs::write(&novo, dados)?;
    let tinha = alvo.exists();
    if tinha {
        if let Err(e) = fs::rename(alvo, &velho) {
            let _ = fs::remove_file(novo);
            return Err(e);
        }
    }
    let movimento = unsafe { MoveFileExW(&HSTRING::from(novo.as_os_str()),
        &HSTRING::from(alvo.as_os_str()), MOVEFILE_WRITE_THROUGH) };
    if movimento.is_err() {
        if tinha { fs::rename(&velho, alvo)?; }
        let _ = fs::remove_file(novo);
        return Err(io::Error::other("Falha ao colocar o executável na pasta."));
    }
    let _ = fs::remove_file(velho);
    Ok(())
}

fn registrar(versao: &str, bytes: usize) -> Result<(), String> {
    let p = programa();
    let e = p.display();
    for (k, v) in [
        ("DisplayName", Val::Sz("Gustavo Captura".into())),
        ("DisplayVersion", Val::Sz(versao.into())),
        ("Publisher", Val::Sz("Gustavo".into())),
        ("DisplayIcon", Val::Sz(format!("{e},0"))),
        ("InstallLocation", Val::Sz(destino().display().to_string())),
        ("UninstallString", Val::Sz(format!("\"{e}\" --desinstalar"))),
        ("NoModify", Val::Dw(1)), ("NoRepair", Val::Dw(1)),
        ("EstimatedSize", Val::Dw((bytes / 1024) as u32)),
    ] { reg::por(U, DESINST, k, Some(&v))?; }
    Ok(())
}

pub fn atualizar_registro(alvo: &Path, versao: &str, bytes: usize) {
    if alvo == programa() { let _ = registrar(versao, bytes); }
}

pub fn instalar(op: [bool; 2], tinha: bool, diz: &dyn Fn(&str, f32)) -> Result<(), String> {
    bloquear_gravacao()?;
    let dir = destino();
    let exe = programa();
    let bytes = std::env::current_exe().and_then(fs::read).map_err(|e| e.to_string())?;
    diz("Copiando o programa", 0.35);
    fs::create_dir_all(&dir).and_then(|_| substituir(&exe, &bytes)).map_err(|e| e.to_string())?;
    diz("Criando os atalhos", 0.70);
    for (i, path) in atalhos().into_iter().enumerate() {
        if let Some(path) = path.filter(|_| i == 0 || !tinha && op[1]) {
            crate::atalho::atalho_para(&exe, &dir, &path, "Replay, gravações e prints");
        }
    }
    if !tinha && op[0] {
        reg::por(U, RUN, crate::NOME, Some(&Val::Sz(format!("\"{}\" --bandeja", exe.display()))))?;
    }
    registrar(atualiza::ATUAL, bytes.len())?;
    diz("Instalação concluída", 1.0);
    Ok(())
}

pub fn dialogo(texto: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(texto), w!("Gustavo Captura"), MB_OK | MB_ICONINFORMATION); }
}

pub fn remover() {
    use windows::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};
    let Ok(atual) = std::env::current_exe() else { return };
    let alvo = programa();
    if atual != alvo { return; }
    let sim = unsafe { MessageBoxW(None, w!("Remover o Gustavo Captura? Seus clipes, prints e ajustes serão preservados."),
        w!("Gustavo Captura"), MB_YESNO | MB_ICONQUESTION) == IDYES };
    if !sim { return; }
    if let Err(e) = bloquear_gravacao() { return dialogo(&e); }
    fundo::fechar();
    let removido = alvo.with_extension("removido");
    if let Err(e) = fs::rename(&alvo, &removido) { return dialogo(&e.to_string()); }
    for path in atalhos().into_iter().flatten() { let _ = fs::remove_file(path); }
    let _ = reg::por(U, RUN, crate::NOME, None);
    unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(DESINST)); }
    dialogo("O Gustavo Captura foi removido.");
    // Um processo separado consegue excluir a imagem depois que esta instância sair.
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command",
            "for ($i = 0; $i -lt 25; $i++) { try { Remove-Item -LiteralPath $env:GUSTAVO_CAPTURA_REMOVIDO -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 200 } }"])
        .env("GUSTAVO_CAPTURA_REMOVIDO", removido)
        .spawn();
}
