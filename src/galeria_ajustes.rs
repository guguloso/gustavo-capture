use super::*;
use crate::ic;

impl Galeria {
    fn linha(&self, u: &mut Ui, q: R, k: usize, i: Option<(char, u32)>, n: &str, d: &str, dir: f32) {
        if k > 0 { let e = if i.is_some() { 54.0 } else { 16.0 }; u.ret(r(q.x + e, q.y, q.w - e, 1.0), 0.0, Cor(BR, 0.055)); }
        let mut x = q.x + 16.0;
        if let Some((i, c)) = i { u.ladrilho(q.x + 14.0, q.y + (q.h - 27.0) / 2.0, 27.0, i, c); x = q.x + 54.0; }
        let w = q.x + q.w - x - dir - 14.0;
        if d.is_empty() { u.txt(r(x, q.y, w, q.h), n, 13.0, 500, Cor(BR, 0.95), Al::E); } else {
            u.txt(r(x, q.y + q.h / 2.0 - 18.0, w, 18.0), n, 13.0, 500, Cor(BR, 0.95), Al::E);
            u.txt(r(x, q.y + q.h / 2.0 + 0.5, w, 17.0), d, 11.5, 400, Cor(BR, 0.5), Al::E);
        }
    }
    pub(super) fn chavesp(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, l: &[(&'static str, bool, &str, &str)]) -> f32 {
        self.cartao(u, x, y, w, 54.0 * l.len() as f32);
        for (k, (c, pad, n, d)) in l.iter().enumerate() {
            let q = r(x, y + 54.0 * k as f32, w, 54.0);
            self.linha(u, q, k, None, n, d, 60.0);
            let v = self.pcfg[*c].as_bool().unwrap_or(*pad);
            if u.chave(id(c) ^ 0x77, x + w - 58.0, q.y + 14.5, v, true) { self.pap(c, json!(!v)); }
        }
        y + 54.0 * l.len() as f32 + 18.0
    }
    #[allow(clippy::type_complexity)]
    pub(super) fn segsn(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, l: &[(&'static str, &str, &str, i64, &[(i64, &str)])]) -> f32 {
        self.cartao(u, x, y, w, 54.0 * l.len() as f32);
        for (k, (c, n, d, pad, op)) in l.iter().enumerate() {
            let q = r(x, y + 54.0 * k as f32, w, 54.0);
            self.linha(u, q, k, None, n, d, 310.0);
            let v = regras::n(&self.pcfg, c, *pad);
            let nomes: Vec<&str> = op.iter().map(|o| o.1).collect();
            if let Some(s) = u.seg(id(c) ^ 0x77, x + w - 14.0, q.y + 13.0, &nomes, op.iter().position(|o| o.0 == v).unwrap_or(0)) { self.pap(c, json!(op[s].0)); }
        }
        y + 54.0 * l.len() as f32 + 18.0
    }
    pub(super) fn reguasp(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, l: &[(&'static str, &str, &str, i64, f32, f32, &str)]) -> f32 {
        self.cartao(u, x, y, w, 54.0 * l.len() as f32);
        for (k, (c, n, d, pad, a, b, s)) in l.iter().enumerate() {
            let q = r(x, y + 54.0 * k as f32, w, 54.0);
            self.linha(u, q, k, None, n, d, 310.0);
            let v = regras::n(&self.pcfg, c, *pad) as f32;
            u.txt(r(x + w - 74.0, q.y, 60.0, 54.0), &format!("{v:.0}{s}"), 12.0, 500, Cor(BR, 0.6), Al::D);
            if let Some(n) = u.regua(id(c) ^ 0x77, x + w - 280.0, q.y + 27.0, 196.0, v, *a, *b) { self.pap(c, json!(n as i64)); }
        }
        y + 54.0 * l.len() as f32 + 18.0
    }
    fn rotulo(&self, u: &mut Ui, x: f32, y: f32, t: &str) -> f32 { u.txt(r(x + 4.0, y, 500.0, 20.0), t, 12.0, 600, Cor(BR, 0.55), Al::E); y + 26.0 }
    pub(super) fn pasta_linha(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, video: bool) -> f32 {
        self.cartao(u, x, y, w, 56.0);
        let p = captura::pasta(&self.pcfg, video);
        self.linha(u, r(x, y, w, 56.0), 0, None, "Onde salvar", &p.to_string_lossy(), 220.0);
        if u.botao(r(x + w - 104.0, y + 13.0, 90.0, 30.0), "Mudar", 0, true) { self.escolher_pasta = Some(video); }
        if u.botao(r(x + w - 202.0, y + 13.0, 90.0, 30.0), "Abrir", 0, true) { crate::acoes::abrir(&p.to_string_lossy(), ""); }
        y + 74.0
    }
    pub(super) fn p_captura(&mut self, u: &mut Ui, x: f32, mut y: f32, w: f32) -> f32 {
        let print_s = if self.pcfg["print_win"] == false { "Win + Shift + S usa o recorte do Windows" } else { "Win + Shift + S abre a captura do Gustavo Captura" };
        y += self.chavesp(u, x, y, w, &[("print_win", true, "Usar também no Win + Shift + S", print_s)]);
        y = self.grupo_teclas(u, x, y, w, &["print", "print_tela", "print_janela", "cor"]);
        let mut y = self.titulo(u, x, y, w, "Print e gravação", ["Arraste para escolher uma área ou clique numa janela. Depois dá para riscar, apontar e borrar antes de copiar.", "Grava em MP4 com o som do PC. O controle na tela não aparece no vídeo."][(self.aba - 2).min(1)]);
        if self.aba == 2 {
            if u.botao(r(x, y, 130.0, 36.0), "Tirar print", 1, true) { fundo::eu(&["--print", "area"]); }
            if u.botao(r(x + 140.0, y, 130.0, 36.0), "Conta-gotas", 0, true) { fundo::eu(&["--print", "cor"]); }
            y += 54.0;
            y = self.chavesp(u, x, y, w, &[("print_direto", false, "Copiar direto", "Sem a barra de lápis, seta e borrão"), ("print_salvar", true, "Salvar também quando copiar", ""), ("print_jpg", false, "Salvar em JPG", "Arquivo menor. Desligado, salva em PNG"), ("print_aviso", true, "Miniatura no canto", "Clique nela para abrir o arquivo"), ("cor_rgb", false, "Conta-gotas em RGB", "Desligado, copia no formato #RRGGBB")]);
            y = self.segsn(u, x, y, w, &[("print_espera", "Esperar antes do print", "Para abrir um menu antes", 0, &[(0, "Não"), (2, "2 s"), (5, "5 s")])]);
            self.pasta_linha(u, x, y, w, false)
        } else {
            if u.botao(r(x, y, 130.0, 36.0), "Gravar a tela", 1, true) { fundo::eu(&["--gravar"]); }
            if u.botao(r(x + 140.0, y, 130.0, 36.0), "Gravar uma área", 0, true) { fundo::eu(&["--gravar", "area"]); }
            y += 54.0;
            y = self.grupo_teclas(u, x, y, w, &["gravar", "gravar_area"]);
            let res = editor::resolucoes();
            let res: Vec<(i64, &str)> = res.iter().map(|x| (x.0, x.1.as_str())).collect();
            y = self.segsn(u, x, y, w, &[("video_fps", "Quadros por segundo", "60 deixa o movimento mais suave", 60, &[(30, "30"), (60, "60"), (120, "120")]), ("video_alt", "Resolução", "Menor deixa o arquivo mais leve", 0, &res), ("video_conta", "Contagem antes de começar", "", 3, &[(0, "Não"), (3, "3 s"), (5, "5 s")])]);
            y = self.segsn(u, x, y, w, &[("video_mbps", "Qualidade (Mbps)", "Mais alto deixa mais nítido e o arquivo maior", 0, &[(0, "Auto"), (15, "15"), (30, "30"), (50, "50"), (80, "80")])]);
            y = self.nota_tela(u, x, y, w);
            y = self.aparelhos(u, x, y, w);
            y = self.chavesp(u, x, y, w, &[("video_som", true, "Som do PC", ""), ("video_mic", false, "Microfone", "Grava junto com o som do PC"), ("video_cursor", true, "Mostrar o cursor", ""), ("video_pilula", false, "Botão flutuante enquanto grava", "Sem ele, o tempo e o parar ficam no painel de captura")]);
            y = self.reguasp(u, x, y, w, &[("video_vol_pc", "Volume do PC no vídeo", "", 100, 0.0, 200.0, "%"), ("video_vol_mic", "Volume do microfone no vídeo", "", 100, 0.0, 200.0, "%")]);
            self.pasta_linha(u, x, y, w, true)
        }
    }
    pub(super) fn aparelhos(&mut self, u: &mut Ui, x: f32, y: f32, w: f32) -> f32 {
        use crate::aparelhos::{lista, Que};
        let mut y = self.rotulo(u, x, y, "De onde gravar");
        for (q, i, n, d) in [(Que::Mic, ic::MIC, "Microfone", "Para a sua voz"), (Que::Som, ic::SPEAKER, "Som do PC", "O que toca nesta saída entra no vídeo"), (Que::Tela, ic::DESKTOP, "Monitor", "Automático segue o jogo ou o mouse")] {
            let l = lista(q);
            let k = q.chave();
            let at = self.pcfg[k].as_str().unwrap_or("").to_string();
            let sel = l.iter().position(|a| a.0 == at);
            let ab = *self.estado.get(k).unwrap_or(&false);
            let a = 56.0 + if ab { l.len() as f32 * 38.0 + 8.0 } else { 0.0 };
            self.cartao(u, x, y, w, a);
            self.linha(u, r(x, y, w, 56.0), 0, Some((i, 0x5e5ce6)), n, d, 330.0);
            let nome = sel.map_or("Desligado agora, usando o padrão".to_string(), |s| l[s].1.clone());
            let (s, c) = u.area(r(x, y, w, 56.0));
            u.txt(r(x + w - 340.0, y, 304.0, 56.0), &nome, 13.0, 600, Cor(BR, if s { 1.0 } else { 0.78 }), Al::D);
            u.divisa(x + w - 20.0, y + 28.0, 4.5, if ab { 3 } else { 1 }, Cor(BR, 0.6));
            if c { self.estado.insert(k, !ab); }
            if ab { for (j, (id_, nm)) in l.iter().enumerate() {
                let q = r(x + 8.0, y + 56.0 + j as f32 * 38.0, w - 16.0, 36.0);
                let (s, c) = u.area(q);
                if s || sel == Some(j) { u.ret(q, 9.0, Cor(BR, if s { 0.09 } else { 0.05 })); }
                u.txt(r(q.x + 46.0, q.y, q.w - 90.0, q.h), nm, 13.0, if sel == Some(j) { 600 } else { 500 }, Cor(BR, 0.92), Al::E);
                if sel == Some(j) { u.ico(q.x + 24.0, q.y + 18.0, 15.0, ic::CHECK, Cor(acento(), 1.0)); }
                if c { self.pap(k, json!(id_)); self.estado.insert(k, false); }
            } }
            y += a + 10.0;
        }
        y + 8.0
    }
    /// O que passa do monitor nao aparece no video: melhor dizer do que deixar parecer defeito.
    pub(super) fn nota_tela(&self, u: &mut Ui, x: f32, y: f32, w: f32) -> f32 {
        let hz = unsafe { let mut d = windows::Win32::Graphics::Gdi::DEVMODEW { dmSize: size_of::<windows::Win32::Graphics::Gdi::DEVMODEW>() as u16, ..Default::default() }; let _ = windows::Win32::Graphics::Gdi::EnumDisplaySettingsW(None, windows::Win32::Graphics::Gdi::ENUM_CURRENT_SETTINGS, &mut d); d.dmDisplayFrequency };
        let sh = unsafe { windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(windows::Win32::UI::WindowsAndMessaging::SM_CYSCREEN) };
        u.txt(r(x + 4.0, y - 10.0, w - 8.0, 18.0), &format!("O seu monitor é {sh}p a {hz} Hz. Resolução ou quadros acima disso não deixam o vídeo melhor. A gravação usa o ajuste novo na próxima vez"), 11.5, 400, Cor(BR, 0.5), Al::E);
        y + 20.0
    }
    pub(super) fn segsp(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, l: &[(&'static str, &str, &str, &[(&str, &str)])]) -> f32 {
        self.cartao(u, x, y, w, 54.0 * l.len() as f32);
        for (k, (c, n, d, op)) in l.iter().enumerate() {
            let q = r(x, y + 54.0 * k as f32, w, 54.0);
            self.linha(u, q, k, None, n, d, 310.0);
            let v = self.pcfg[*c].as_str().unwrap_or("");
            let nomes: Vec<&str> = op.iter().map(|o| o.1).collect();
            if let Some(s) = u.seg(id(c) ^ 0x77, x + w - 14.0, q.y + 13.0, &nomes, op.iter().position(|o| o.0 == v).unwrap_or(0)) { self.pap(c, json!(op[s].0)); }
        }
        y + 54.0 * l.len() as f32 + 18.0
    }

    pub(super) fn grupo_teclas(&mut self, u: &mut Ui, x: f32, y: f32, w: f32, chaves: &[&'static str]) -> f32 {
        self.cartao(u, x, y, w, 54.0 * chaves.len() as f32);
        for (i, chave) in chaves.iter().enumerate() {
            let nomes = [
                ("faz:painel", "Painel"), ("clipe", "Salvar clipe"),
                ("print", "Print de área"), ("print_tela", "Print da tela"),
                ("print_janela", "Print da janela"), ("gravar", "Gravar"),
                ("gravar_area", "Gravar área"), ("cor", "Conta-gotas"),
            ];
            let titulo = nomes.iter().find(|n| n.0 == *chave).map_or(*chave, |n| n.1);
            let q = r(x, y + 54.0 * i as f32, w, 54.0);
            self.linha(u, q, i, None, titulo, &fundo::nome(fundo::tecla(&self.pcfg, chave)), 200.0);
            if u.botao(r(x + w - 142.0, q.y + 12.0, 128.0, 30.0),
                if self.editando_tecla.as_deref() == Some(chave) { "Pressione..." } else { "Alterar tecla" }, 0, true) {
                self.editando_tecla = Some((*chave).into());
                self.dizer("Pressione a combinação desejada. Esc cancela.".into(), true);
            }
        }
        y + 54.0 * chaves.len() as f32 + 18.0
    }
}

