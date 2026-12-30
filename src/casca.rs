use crate::{ajustes::dados, clipe::Imagem, ui::*};
use std::{sync::atomic::{AtomicU32, Ordering::Relaxed}, time::Instant};
use windows::core::{w,HSTRING};
use windows::Win32::{Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW, UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};
const PEDIDO: u32 = WM_APP + 9;
// movimento -------------------------------------------------------------------
/// Ritmo geral das animacoes: velocidade (1 = normal) e quanto balancam (1 = normal, menos = mais elastico).
pub static RITMO: AtomicU32 = AtomicU32::new(100);
pub static BALANCO: AtomicU32 = AtomicU32::new(100);
/// Mola amortecida de verdade: aceita mudar de alvo no meio do caminho.
#[derive(Clone, Copy, Debug)] pub struct Fis { pub v: f32, pub alvo: f32, pub vel: f32, pub k: f32, pub c: f32 }
impl Fis {
    pub const fn nova(v: f32, k: f32, c: f32) -> Fis { Fis { v, alvo: v, vel: 0.0, k, c } }
    /// Anda `dt`; devolve se ainda esta se mexendo. `e` e a folga para parar.
    pub fn passo(&mut self, dt: f32, e: f32) -> bool {
        if self.v == self.alvo && self.vel == 0.0 { return false; }
        let dt = dt * RITMO.load(Relaxed) as f32 / 100.0;
        if dt > 0.35 { self.para(self.alvo); return false; }
        let c = self.c * BALANCO.load(Relaxed) as f32 / 100.0;
        let n = ((dt / 0.004) as i32).max(1);
        for _ in 0..n { self.vel += ((self.alvo - self.v) * self.k - self.vel * c) * dt / n as f32; self.v += self.vel * dt / n as f32; }
        if (self.alvo - self.v).abs() < e && self.vel.abs() < e * 14.0 { self.v = self.alvo; self.vel = 0.0; return false; }
        true
    }
    pub fn para(&mut self, v: f32) { self.v = v; self.alvo = v; self.vel = 0.0; }
}
/// Afunda ao apertar e volta com um pulinho.
#[derive(Clone, Copy)] pub struct Toque { pub f: Fis, fundo: f32 }
impl Toque {
    pub const fn novo(fundo: f32) -> Toque { Toque { f: Fis::nova(1.0, 900.0, 30.0), fundo } }
    pub fn apertar(&mut self) { self.f.alvo = self.fundo; self.f.c = 50.0; }
    pub fn soltar(&mut self) { if self.f.alvo == 1.0 { return; } if self.f.v > self.fundo + 0.04 { self.f.v = self.fundo + 0.02; } self.f.alvo = 1.0; self.f.c = 24.0; }
}

// janela transparente -----------------------------------------------------------
pub struct Folha { nome: String, pub h: HWND, im: Imagem, pub x: i32, pub y: i32, pub w: i32, pub a: i32, pub vis: bool, pub op: f32, pub suja: bool, dx: i32, dy: i32, ult: Instant, pub mouse: (f32, f32) }
impl Folha {
    pub fn nova(nome: &str, foco: bool) -> Folha {
        unsafe {
            let i = GetModuleHandleW(None).unwrap();
            let mut e = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
            if !foco { e |= WS_EX_NOACTIVATE; }
            let h = CreateWindowExW(e, w!("GustavoCapturaCasca"), &HSTRING::from(nome), WS_POPUP, 0, 0, 8, 8, None, None, Some(i.into()), None).unwrap();
            Folha { nome: nome.into(), h, im: Imagem::nova(), x: 0, y: 0, w: 0, a: 0, vis: false, op: 1.0, suja: true, dx: 0, dy: 0, ult: Instant::now(), mouse: (-1.0, -1.0) }
        }
    }
    pub fn esc(&self) -> f32 { unsafe { GetDpiForWindow(self.h) }.max(96) as f32 / 96.0 }
    /// Lugar em pontos da tela.
    pub fn por(&mut self, x: i32, y: i32, w: i32, a: i32) { if (x, y, w, a) != (self.x, self.y, self.w, self.a) { (self.x, self.y, self.w, self.a) = (x, y, w.max(1), a.max(1)); self.im.medir(self.w, self.a); self.suja = true; } }
    pub fn mostrar(&mut self, v: bool) { if v != self.vis { self.vis = v; self.suja = true; if !v { unsafe { let _ = ShowWindow(self.h, SW_HIDE); } } } }
    /// Milesimos desde o ultimo quadro, sem mexer no relogio.
    pub fn parada_ms(&self) -> u128 { self.ult.elapsed().as_millis() }
    /// Tempo desde o ultimo quadro, sem saltos.
    pub fn dt(&mut self) -> f32 { let d = self.ult.elapsed().as_secs_f32(); self.ult = Instant::now(); if d > 0.1 { 0.016 } else { d.min(0.04) } }
    pub fn pintar(&mut self, u: &mut Ui, dt: f32, f: impl FnOnce(&mut Ui, f32, f32)) -> bool { self.pintar_parte(u, dt, None, f) }
    /// So o pedaco `q` mudou: o resto da imagem fica como estava.
    pub fn pintar_parte(&mut self, u: &mut Ui, dt: f32, q: Option<R>, f: impl FnOnce(&mut Ui, f32, f32)) -> bool {
        if self.w < 2 { return false; }
        let e = self.esc();
        u.dt = dt;
        u.carga = 99;
        u.mouse = self.mouse;
        let q = q.map(|q| { let v = |x: f32, s: i32, t: i32| (((x * e) as i32 + s) / 32 * 32).clamp(0, t); RECT { left: v(q.x - 2.0, 0, self.im.w), top: v(q.y - 2.0, 0, self.im.h), right: v(q.x + q.w + 2.0, 32, self.im.w), bottom: v(q.y + q.h + 2.0, 32, self.im.h) } }).filter(|q| q.right > q.left && q.bottom > q.top);
        if u.comecar_parte(self.im.dc, q.unwrap_or(RECT { left: 0, top: 0, right: self.im.w, bottom: self.im.h }), e * 96.0).is_err() { return true; }
        f(u, self.im.w as f32 / e, self.im.h as f32 / e);
        let (mao, an) = (u.mao, u.animando);
        u.acabar();
        unsafe { let _ = GdiFlush(); }
        self.subir_parte(q);
        if self.mouse.0 >= 0.0 && self.vis { unsafe { SetCursor(LoadCursorW(None, if mao { IDC_HAND } else { IDC_ARROW }).ok()); } }
        an
    }
    pub fn subir(&mut self) { self.subir_parte(None) }
    fn subir_parte(&mut self, q: Option<RECT>) {
        unsafe {
            let (p, s, o, b) = (POINT { x: self.x + self.dx, y: self.y + self.dy }, SIZE { cx: self.im.w, cy: self.im.h }, POINT::default(), BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: (self.op.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: 1 });
            let i = UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, hdcDst: HDC::default(), pptDst: &p, psize: &s, hdcSrc: self.im.dc, pptSrc: &o, crKey: COLORREF(0), pblend: &b, dwFlags: ULW_ALPHA, prcDirty: q.as_ref().map_or(std::ptr::null(), |q| q as *const _) };
            let _ = UpdateLayeredWindowIndirect(self.h, &i);
            if self.vis && !IsWindowVisible(self.h).as_bool() { let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE); }
        }
    }
    /// So muda a opacidade e o lugar: a imagem que ja esta la continua, sem copiar nada.
    pub fn andar(&mut self, dx: i32, dy: i32) {
        (self.dx, self.dy) = (dx, dy);
        if self.op >= 1.0 && (dx, dy) == (0, 0) { return self.subir(); } // chegou: manda a imagem inteira uma vez
        unsafe {
            let p = POINT { x: self.x + dx, y: self.y + dy };
            let _ = UpdateLayeredWindow(self.h, None, Some(&p), None, None, None, COLORREF(0), Some(&BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: (self.op.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: 1 }), ULW_ALPHA);
            if self.vis && !IsWindowVisible(self.h).as_bool() { let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE); }
        }
    }
    /// Cursor dentro dela, em pontos dela.
    pub fn cursor(&self) -> (f32, f32) { let p = cursor(); let e = self.esc(); ((p.0 - self.x) as f32 / e, (p.1 - self.y) as f32 / e) }
}
impl Drop for Folha { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.h); } } }
pub fn cursor() -> (i32, i32) { let mut p = POINT::default(); unsafe { let _ = GetCursorPos(&mut p); } (p.x, p.y) }

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Bt { E, D, M }
#[derive(Clone, Debug)] pub enum Ent { Move, Sai, Baixa(Bt), Sobe(Bt), Roda(f32), Letra(char), Tecla(u16), Perdeu, Fecha, Arrasta, Solta(Vec<String>) }
static mut FILA: Vec<(isize, Ent, (f32, f32))> = vec![];
#[allow(static_mut_refs)] fn fila() -> &'static mut Vec<(isize, Ent, (f32, f32))> { unsafe { &mut FILA } }
/// Evento que nao veio do mouse comum (arquivo arrastado).
pub fn empurra(h: HWND, e: Ent, p: (f32, f32)) { let f = fila(); if matches!(e, Ent::Arrasta) { f.retain(|x| x.0 != h.0 as isize || !matches!(x.1, Ent::Arrasta)); } f.push((h.0 as isize, e, p)); unsafe { let _ = PostMessageW(Some(h), WM_APP, WPARAM(0), LPARAM(0)); } }
extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let e = GetDpiForWindow(h).max(96) as f32 / 96.0;
        let p = || ((lp.0 & 0xffff) as i16 as f32 / e, (lp.0 >> 16 & 0xffff) as i16 as f32 / e);
        let por = |x: Ent, p: (f32, f32)| fila().push((h.0 as isize, x, p));
        match m {
            WM_MOUSEMOVE => { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); por(Ent::Move, p()); }
            WM_MOUSELEAVE => por(Ent::Sai, (-1.0, -1.0)),
            WM_LBUTTONDOWN => { SetCapture(h); por(Ent::Baixa(Bt::E), p()); }
            WM_LBUTTONUP => { let _ = ReleaseCapture(); por(Ent::Sobe(Bt::E), p()); }
            WM_RBUTTONUP => por(Ent::Sobe(Bt::D), p()),
            WM_MBUTTONUP => por(Ent::Sobe(Bt::M), p()),
            WM_MOUSEWHEEL => por(Ent::Roda((wp.0 >> 16) as i16 as f32 / 120.0), (0.0, 0.0)),
            WM_CHAR => if let Some(c) = char::from_u32(wp.0 as u32) { por(Ent::Letra(c), (0.0, 0.0)) },
            WM_KEYDOWN | WM_SYSKEYDOWN => { por(Ent::Tecla(wp.0 as u16), (0.0, 0.0)); if m == WM_SYSKEYDOWN { return DefWindowProcW(h, m, wp, lp); } }
            WM_ACTIVATE if wp.0 & 0xffff == 0 => por(Ent::Perdeu, (0.0, 0.0)),
            WM_CLOSE => por(Ent::Fecha, (0.0, 0.0)),
            PEDIDO => fila().push((0, Ent::Tecla(998), (0.0, 0.0))),
            WM_HOTKEY => fila().push((0, Ent::Tecla(wp.0 as u16), (0.0, 0.0))),
            WM_DISPLAYCHANGE | WM_DPICHANGED => fila().push((0, Ent::Tecla(999), (0.0, 0.0))),
            WM_SETCURSOR => return LRESULT(1),
            WM_ERASEBKGND => return LRESULT(1),
            WM_QUERYENDSESSION => { std::fs::write(dados().join("sair"), "").ok(); return LRESULT(1); }
            _ => return DefWindowProcW(h, m, wp, lp),
        }
        LRESULT(0)
    }
}

/// Para outro processo nosso usar as mesmas folhas: registra o tipo de janela e entrega o que aconteceu nelas.
pub fn registrar() { unsafe { let i = GetModuleHandleW(None).unwrap(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: i.into(), lpszClassName: w!("GustavoCapturaCasca"), ..Default::default() }); } }
pub fn recolher() -> Vec<(isize, Ent, (f32, f32))> { std::mem::take(fila()) }
