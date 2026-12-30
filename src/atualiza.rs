use crate::{ajustes::dados, instala, rede, regras};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const ATUAL: &str = env!("CARGO_PKG_VERSION");
const SETUP: &str = "GustavoCaptura-Setup.exe";
const MAX_SETUP: usize = 60 << 20;

#[derive(Clone)]
pub struct Nova {
    pub versao: String,
    pub novidades: Vec<String>,
    sha: String,
    tamanho: usize,
    casa: String,
}

fn partes(v: &str) -> Option<[u32; 3]> {
    let mut iter = v.split('.');
    let partes = [iter.next()?.parse().ok()?, iter.next()?.parse().ok()?, iter.next()?.parse().ok()?];
    iter.next().is_none().then_some(partes)
}

pub fn curta(v: &str) -> &str { v.strip_suffix(".0").unwrap_or(v) }

fn casas() -> Vec<String> {
    let c = regras::ler();
    let chave = &c["atualizacao_urls"];
    chave.as_array().into_iter().flatten().filter_map(Value::as_str)
        .map(str::trim).filter(|s| !s.is_empty()).take(2)
        .map(|s| format!("{}/", s.trim_end_matches('/'))).collect()
}

fn ler_manifesto(b: &[u8], casa: String) -> Result<Option<Nova>, String> {
    let j: Value = serde_json::from_slice(b).map_err(|_| "Manifesto inválido.")?;
    if j["app"] != crate::NOME { return Err("O manifesto é de outro aplicativo.".into()); }
    let versao = j["versao"].as_str().unwrap_or_default();
    let n = partes(versao).ok_or("Versão inválida no manifesto.")?;
    let sha = j["sha256"].as_str().unwrap_or_default();
    let tamanho = j["tamanho"].as_u64().and_then(|v| usize::try_from(v).ok())
        .filter(|v| (2..=MAX_SETUP).contains(v)).ok_or("Tamanho inválido no manifesto.")?;
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("SHA-256 inválido no manifesto.".into());
    }
    if n <= partes(ATUAL).unwrap() { return Ok(None); }
    let novidades = j["novidades"].as_array().into_iter().flatten().filter_map(Value::as_str)
        .take(6).map(|s| s.chars().filter(|c| !c.is_control()).take(65).collect()).collect();
    Ok(Some(Nova { versao: versao.into(), novidades, sha: sha.to_ascii_lowercase(), tamanho, casa }))
}

pub fn ver() -> Result<Option<Nova>, String> {
    let casas = casas();
    if casas.is_empty() {
        return Err("Configure o endereço de atualização em Mais ajustes.".into());
    }
    let mut melhor: Option<Nova> = None;
    let mut consultou = false;
    let mut erro = String::new();
    for casa in casas {
        let url = format!("{casa}versao.json");
        match rede::pegar(&url, 64 << 10, &|_, _| ()).and_then(|b| ler_manifesto(&b, casa)) {
            Ok(n) => {
                consultou = true;
                if let Some(n) = n.filter(|n| melhor.as_ref()
                    .is_none_or(|a| partes(&n.versao) > partes(&a.versao))) {
                    melhor = Some(n);
                }
            }
            Err(e) => erro = e,
        }
    }
    if consultou { Ok(melhor) } else { Err(erro) }
}

pub fn digital(b: &[u8]) -> String {
    use windows::Win32::Security::Cryptography::*;
    let mut o = [0u8; 32];
    if unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut o) }.is_err() {
        return String::new();
    }
    o.iter().map(|b| format!("{b:02x}")).collect()
}

fn conferir(n: &Nova, arquivo: &[u8]) -> Result<(), String> {
    if arquivo.len() != n.tamanho || !arquivo.starts_with(b"MZ") || digital(arquivo) != n.sha {
        return Err("O instalador veio diferente do esperado e foi descartado.".into());
    }
    Ok(())
}

pub fn baixar(n: &Nova, andou: &dyn Fn(usize, usize)) -> Result<(), String> {
    instala::bloquear_gravacao()?;
    let b = rede::pegar(&format!("{}{SETUP}", n.casa), n.tamanho, andou)?;
    conferir(n, &b)?;
    instala::bloquear_gravacao()?;
    let alvo = std::env::current_exe().map_err(|e| e.to_string())?;
    instala::substituir(&alvo, &b).map_err(|e| e.to_string())?;
    instala::atualizar_registro(&alvo, &n.versao, b.len());
    crate::fundo::fechar();
    crate::fundo::eu(&["--reabrir"]);
    Ok(())
}

fn agora() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }

pub fn depois(v: &str, pular: bool) {
    let estado = json!({"versao": v, "quando": agora(), "pular": pular});
    let _ = std::fs::write(dados().join("atualizacao.json"), estado.to_string());
}

fn calado(v: &str) -> bool {
    let a: Value = std::fs::read(dados().join("atualizacao.json")).ok()
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    a["versao"] == v && (a["pular"] == true
        || agora().saturating_sub(a["quando"].as_u64().unwrap_or(0)) < 20 * 3600)
}

pub fn vigiar() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(60));
        loop {
            if regras::ler()["atualizar"] != false && !casas().is_empty()
                && !crate::win::tela_cheia() && crate::painel::gravando().is_none() {
                if let Ok(Some(n)) = ver() {
                    if !calado(&n.versao) && !crate::win::tela_cheia() {
                        depois(&n.versao, false);
                        crate::fundo::eu(&["--atualizar-auto"]);
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(6 * 3600));
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn identifica_produto_versao_e_instalador() {
        let b = b"MZ-installer";
        let mut j = json!({"app": "GustavoCaptura", "versao": "99.1.0", "sha256": digital(b), "tamanho": b.len()});
        let ler = |j: &Value| ler_manifesto(&serde_json::to_vec(j).unwrap(), "https://example.test/".into());
        let n = ler(&j).unwrap().unwrap();
        assert!(conferir(&n, b).is_ok());
        assert!(conferir(&n, b"MZ-installeR").is_err());
        j["versao"] = json!(ATUAL);
        assert!(ler(&j).unwrap().is_none());
        j["app"] = json!("GustavoCustomizer");
        assert!(ler(&j).is_err());
    }
}
