use crate::{ajustes, captura, fundo, regras, ui::*};
use serde_json::{json, Value};
use std::{collections::HashMap, path::PathBuf, sync::mpsc::{self, Receiver, Sender}, time::Instant};
use windows::core::w;
use windows::Win32::{Foundation::*, Graphics::Gdi::*, System::{Com::*, LibraryLoader::GetModuleHandleW},
    UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}};

#[path = "galeria_editor.rs"]
mod editor;
#[path = "galeria_ajustes.rs"]
mod ajustes_captura;
use editor::{Clp, CMsg};

const CLASSE: windows::core::PCWSTR = w!("GustavoCapturaGaleria");
const ACORDAR: u32 = WM_APP + 1;
const MUDAR_ABA: u32 = WM_APP + 2;

enum Msg { Clipes(CMsg), Baixando(String), Acorda }
#[derive(Clone)]
struct Correio { tx: Sender<Msg>, janela: isize }
impl Correio {
    fn manda(&self, msg: Msg) {
        if self.tx.send(msg).is_ok() {
            unsafe { let _ = PostMessageW(Some(HWND(self.janela as *mut _)), ACORDAR, WPARAM(0), LPARAM(0)); }
        }
    }
    fn fundo(&self, f: impl FnOnce(&Correio) + Send + 'static) {
        let c = self.clone();
        std::thread::spawn(move || f(&c));
    }
}

struct Galeria {
    h: HWND,
    clp: Clp,
    pcfg: Value,
    cor: Correio,
    inbox: Receiver<Msg>,
    campos: HashMap<&'static str, String>,
    apagar: Option<PathBuf>,
    confirmar_corte: bool,
    escolher_pasta: Option<bool>,
    aba: usize,
    estado: HashMap<&'static str, bool>,
    abrir_arquivo: bool,
    editando_tecla: Option<String>,
    ocupado: Option<String>,
    aviso: Option<(String, bool, Instant)>,
    refoto: bool,
    outra: bool,
    volta: usize,
    rolagem: f32,
    max_rolagem: f32,
}
impl Galeria {
    fn cartao(&self, u: &mut Ui, x: f32, y: f32, w: f32, h: f32) {
        u.ret(r(x, y, w, h), 13.0, Cor(CARTAO, 1.0));
        u.borda(r(x, y, w, h), 13.0, Cor(BR, 0.055), 1.0);
    }
    fn titulo(&self, u: &mut Ui, x: f32, y: f32, w: f32, t: &str, _: &str) -> f32 {
        u.txt(r(x, y, w, 34.0), t, 24.0, 700, Cor(BR, 1.0), Al::E);
        y + 48.0
    }
    fn dizer(&mut self, texto: String, bom: bool) { self.aviso = Some((texto, bom, Instant::now())); }
    fn pap(&mut self, k: &str, v: Value) {
        regras::por(k, v.clone());
        self.pcfg[k] = v;
    }
    fn pintar(&mut self, u: &mut Ui, w: f32, h: f32) {
        while let Ok(msg) = self.inbox.try_recv() {
            match msg {
                Msg::Clipes(m) => self.clp_chegou(m),
                Msg::Baixando(s) => self.ocupado = Some(s),
                Msg::Acorda => {}
            }
        }
        if std::mem::take(&mut self.outra) {
            self.rolagem = 0.0;
            u.foco = None;
        }
        self.rolagem = (self.rolagem - u.roda * 78.0).clamp(0.0, self.max_rolagem);
        u.ret(r(0.0, 0.0, w, h), 0.0, Cor(FUNDO, 1.0));
        const ABAS: &[&str] = &["Clipes", "Replay", "Print", "Gravação"];
        let l = ABAS.iter().map(|a| u.larg(a, 12.0, 500) + 24.0).sum::<f32>() + 4.0;
        if let Some(aba) = u.seg(id("secao"), 24.0 + l, 12.0, ABAS, self.aba) {
            self.aba = aba;
            self.rolagem = 0.0;
            u.foco = None;
            if aba != 0 { self.clp_sair(); }
        }
        let corpo = r(0.0, 52.0, w, (h - 88.0).max(1.0));
        u.recortar(corpo);
        let base = corpo.y + 8.0 - self.rolagem;
        let largura = (w - 48.0).max(700.0);
        let fim = match self.aba {
            0 => self.p_clipes(u, 24.0, base, largura),
            1 => self.clp_ajustes(u, 24.0, base, largura),
            _ => self.p_captura(u, 24.0, base, largura),
        };
        u.soltar();
        self.max_rolagem = (fim + self.rolagem + 16.0 - (corpo.y + corpo.h)).max(0.0);
        if let Some((_, _, quando)) = &self.aviso {
            if quando.elapsed().as_secs() >= 5 { self.aviso = None; }
        }
        let rodape = r(0.0, corpo.y + corpo.h, w, 36.0);
        u.ret(rodape, 0.0, Cor(CARTAO, 1.0));
        let (label, cor) = if let Some(t) = &self.ocupado { (t.as_str(), BR) }
            else if let Some((t, ok, _)) = &self.aviso { (t.as_str(), if *ok { BR } else { AMARELO }) }
            else { ("Espaço pausa e retoma a prévia · I marca o início · O marca o final", 0xb5b5be) };
        u.txt(r(24.0, corpo.y + corpo.h, w - 48.0, 36.0), label, 12.0, 500, Cor(cor, 1.0), Al::E);
    }
}

fn gb(b: u64) -> String {
    if b >= 1 << 30 { format!("{:.1} GB", b as f64 / 1073741824.0) }
    else { format!("{:.0} MB", b as f64 / 1048576.0) }
}

struct Janela { ui: Ui, galeria: Galeria, quadro: Instant, mouse: bool }
static mut JANELA: Option<Janela> = None;
#[allow(static_mut_refs)]
fn janela() -> Option<&'static mut Janela> { unsafe { JANELA.as_mut() } }

pub fn abrir(aba: usize) {
    unsafe {
        if let Ok(h) = FindWindowW(CLASSE, None) {
            let _ = PostMessageW(Some(h), MUDAR_ABA, WPARAM(aba), LPARAM(0));
            crate::win::trazer(h);
            return;
        }
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let inst = GetModuleHandleW(None).unwrap();
        RegisterClassW(&WNDCLASSW { hInstance: inst.into(), lpszClassName: CLASSE,
            lpfnWndProc: Some(proc), hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default() });
        let dpi = GetDpiForSystem().max(96) as i32;
        let Ok(h) = CreateWindowExW(WS_EX_APPWINDOW, CLASSE, w!("Gustavo Captura · Meus clipes"),
            WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 1050 * dpi / 96, 820 * dpi / 96,
            None, None, Some(inst.into()), None) else { return };
        aparencia(crate::paginas::cor_atual(), false);
        let Ok(ui) = Ui::novo() else { return };
        let (tx, inbox) = mpsc::channel();
        let mut galeria = Galeria {
            h, clp: Clp::default(), pcfg: regras::ler(), cor: Correio { tx, janela: h.0 as isize },
            inbox, campos: HashMap::new(), apagar: None, confirmar_corte: false, escolher_pasta: None, aba,
            estado: HashMap::new(), abrir_arquivo: false, editando_tecla: None, ocupado: None,
            aviso: None, refoto: false, outra: false, volta: 0, rolagem: 0.0, max_rolagem: 0.0,
        };
        galeria.clp_entrar();
        JANELA = Some(Janela { ui, galeria, quadro: Instant::now(), mouse: false });
        let _ = ShowWindow(h, SW_SHOW);
        SetTimer(Some(h), 1, 750, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

fn escolher(h: HWND, pasta: bool) -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetTitle(if pasta { w!("Escolher pasta de destino") } else { w!("Abrir vídeo MP4") }).ok()?;
        let tipo = if pasta { FOS_PICKFOLDERS | FOS_PATHMUSTEXIST } else { FOS_FILEMUSTEXIST };
        d.SetOptions(FOS_FORCEFILESYSTEM | tipo).ok()?;
        d.Show(Some(h)).ok()?;
        let s = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = s.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(s.0 as *const _));
        path
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(j) = janela() else { return DefWindowProcW(h, m, wp, lp) };
    let e = GetDpiForWindow(h).max(96) as f32 / 96.0;
    let ponto = || (lp.0 as i16 as f32 / e, (lp.0 >> 16) as i16 as f32 / e);
    let sujo = || { let _ = InvalidateRect(Some(h), None, false); };
    match m {
        WM_GETMINMAXINFO => {
            let p = &mut *(lp.0 as *mut MINMAXINFO);
            p.ptMinTrackSize.x = (780.0 * e) as i32;
            p.ptMinTrackSize.y = (480.0 * e) as i32;
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEMOVE => {
            j.ui.mouse = ponto();
            if !j.mouse {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE,
                    hwndTrack: h, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
                j.mouse = true;
            }
            sujo();
        }
        WM_MOUSELEAVE => { j.mouse = false; j.ui.mouse = (-1.0, -1.0); sujo(); }
        WM_LBUTTONDOWN => { SetCapture(h); j.ui.mouse = ponto(); j.ui.baixo = true; sujo(); }
        WM_LBUTTONUP => {
            let _ = ReleaseCapture();
            j.ui.mouse = ponto();
            j.ui.clique = j.ui.baixo;
            j.ui.baixo = false;
            sujo();
        }
        WM_SETCURSOR if lp.0 as u16 == HTCLIENT as u16 => {
            SetCursor(LoadCursorW(None, if j.ui.mao { IDC_HAND } else { IDC_ARROW }).ok());
            return LRESULT(1);
        }
        WM_MOUSEWHEEL => { j.ui.roda += (wp.0 >> 16) as i16 as f32 / 120.0; sujo(); }
        WM_KEYDOWN if j.ui.foco.is_none() => {
            if let Some(chave) = j.galeria.editando_tecla.clone() {
                let tecla = wp.0 as u32;
                if tecla == VK_ESCAPE.0 as u32 {
                    j.galeria.editando_tecla = None;
                } else if !matches!(tecla, 0x10 | 0x11 | 0x12 | 0x5b | 0x5c) {
                    use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
                    let down = |key: i32| GetKeyState(key) < 0;
                    let mods = (down(0x5b) || down(0x5c)) as u32 * 8
                        | down(0x11) as u32 * 2 | down(0x12) as u32
                        | down(0x10) as u32 * 4;
                    if mods & 8 != 0 && matches!(tecla, 0x44 | 0x4d) {
                        let nome = if tecla == 0x44 { "Win + D" } else { "Win + M" };
                        j.galeria.dizer(format!("{nome} é reservado ao Windows. Escolha outra combinação."), false);
                    } else {
                        regras::por_tecla(&chave, mods, tecla);
                        j.galeria.pcfg = regras::ler();
                        fundo::reler();
                    }
                    j.galeria.editando_tecla = None;
                }
                sujo();
            } else if j.galeria.clp_tecla(wp.0 as u16) { j.galeria.outra |= wp.0 == 0x1b; sujo(); }
        }
        WM_CHAR => if j.ui.foco.is_some() {
            if let Some(c) = char::from_u32(wp.0 as u32) { j.ui.teclas.push(c); sujo(); }
        }
        WM_TIMER => {
            j.galeria.volta += 1;
            j.galeria.pcfg = regras::ler();
            j.galeria.clp_tique();
            sujo();
        }
        MUDAR_ABA => {
            j.galeria.aba = wp.0.min(3);
            if wp.0 != 0 { j.galeria.clp_sair(); }
            j.galeria.outra = true;
            sujo();
        }
        ACORDAR => sujo(),
        WM_PAINT => {
            let mut p = PAINTSTRUCT::default();
            BeginPaint(h, &mut p);
            let mut q = RECT::default();
            let _ = GetClientRect(h, &mut q);
            j.ui.dt = j.quadro.elapsed().as_secs_f32().min(0.04);
            j.quadro = Instant::now();
            if q.right > 0 && q.bottom > 0 && j.ui.comecar(h, q.right as u32, q.bottom as u32, e * 96.0).is_ok() {
                j.galeria.pintar(&mut j.ui, q.right as f32 / e, q.bottom as f32 / e);
                j.ui.acabar();
            }
            let _ = EndPaint(h, &p);
            let abrir = std::mem::take(&mut j.galeria.abrir_arquivo);
            let apagar = j.galeria.apagar.take();
            let pasta = j.galeria.escolher_pasta.take();
            let substituir = std::mem::take(&mut j.galeria.confirmar_corte);
            if j.ui.animando || j.galeria.outra { sujo(); }
            if abrir {
                if let Some(p) = escolher(h, false) {
                    let j = janela().unwrap();
                    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) {
                        j.galeria.abrir_mp4(p);
                    } else { j.galeria.dizer("Escolha um arquivo MP4.".into(), false); }
                    sujo();
                }
            }
            if let Some(video) = pasta {
                if let Some(p) = escolher(h, true) {
                    janela().unwrap().galeria.pap(if video { "video_pasta" } else { "print_pasta" }, json!(p));
                    sujo();
                }
            }
            if substituir && MessageBoxW(Some(h), w!("Substituir o original pelo trecho selecionado? O original vai para a Lixeira depois que o corte for salvo."),
                w!("Gustavo Captura"), MB_YESNO | MB_ICONQUESTION) == IDYES {
                janela().unwrap().galeria.clp_substituir();
                sujo();
            }
            if let Some(p) = apagar {
                if MessageBoxW(Some(h), w!("Mover este clipe para a Lixeira?"), w!("Gustavo Captura"),
                    MB_YESNO | MB_ICONQUESTION) == IDYES {
                    janela().unwrap().galeria.clp_apagar(p);
                    sujo();
                }
            }
        }
        WM_CLOSE if j.galeria.ocupado.is_some() => {}
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}

