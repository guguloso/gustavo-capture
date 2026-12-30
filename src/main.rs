#![windows_subsystem = "windows"]
#![allow(dead_code)]
mod aparelhos;
mod atualiza;
mod atalho;
mod instala;
mod janelinha;
mod rede;
mod reg;
mod acoes;
mod ajustes;
mod captura;
mod casca;
mod clipe;
mod clipador;
mod fundo;
mod galeria;
mod tocador;
mod gravador;
mod ic;
mod mp4;
mod paginas;
mod painel;
mod regras;
mod som;
mod ui;
mod video;
mod win;

const NOME: &str = "GustavoCaptura";

fn main() {
    use windows::Win32::UI::HiDpi::*;
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let valor = |i: usize, padrao: &'static str| args.get(i).map(String::as_str).unwrap_or(padrao);
    if args.is_empty() && instala::sou_setup() {
        return janelinha::instalar();
    }
    match valor(0, "") {
        "--bandeja" => fundo::abrir(false),
        "--reabrir" => { fundo::esperar_saida(); fundo::abrir(false); }
        "--atualizar" => janelinha::atualizar(true),
        "--atualizar-auto" => janelinha::atualizar(false),
        "--desinstalar" => instala::remover(),
        "--painel" => painel::abrir(),
        "--clipes" if valor(1, "") == "prova" => clipador::fazer_prova(),
        "--clipes" => clipador::abrir(),
        "--clipar" => clipador::clipar(),
        "--clipe-aviso" => painel::aviso(valor(1, ""), valor(2, ""), args.get(3).map(String::as_str)),
        "--print" => captura::abrir(valor(1, "area")),
        "--gravar" if valor(1, "") == "area" => { if !gravador::parar_aberta() { captura::abrir("gravar"); } }
        "--gravar" => gravador::tela(),
        "--galeria" => galeria::abrir(valor(1, "0").parse::<usize>().unwrap_or(0).min(3)),
        "--pasta" => acoes::abrir(&clipador::pasta(&regras::ler()).to_string_lossy(), ""),
        "--ajustes" => galeria::abrir(2),
        _ => fundo::abrir(true),
    }
}

