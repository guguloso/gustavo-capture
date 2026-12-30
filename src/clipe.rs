use windows::Win32::Graphics::Gdi::*;
pub struct Imagem { pub dc: HDC, bm: HBITMAP, pub px: *mut u8, pub w: i32, pub h: i32 }
impl Imagem {
    pub fn nova() -> Imagem { Imagem { dc: unsafe { CreateCompatibleDC(None) }, bm: HBITMAP::default(), px: std::ptr::null_mut(), w: 0, h: 0 } }
    pub fn medir(&mut self, w: i32, h: i32) {
        if (w, h) == (self.w, self.h) { return; }
        unsafe {
            let b = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut p = std::ptr::null_mut();
            let Ok(n) = CreateDIBSection(None, &b, DIB_RGB_COLORS, &mut p, None, 0) else { return };
            SelectObject(self.dc, n.into());
            if !self.bm.is_invalid() { let _ = DeleteObject(self.bm.into()); }
            (self.bm, self.px, self.w, self.h) = (n, p as *mut u8, w, h);
        }
    }
}
/// Poe a camada de cima (com transparencia) sobre o fundo.
pub fn misturar(d: &mut [u8], c: &[u8]) {
    for (d, c) in d.chunks_exact_mut(4).zip(c.chunks_exact(4)) {
        let a = 255 - c[3] as u32;
        if a == 255 { continue; }
        for k in 0..4 { d[k] = (c[k] as u32 + (d[k] as u32 * a + 127) / 255).min(255) as u8; }
    }
}

// janela --------------------------------------------------------
