//! Ferramentas portáteis da RRS: Rust (toolchain GNU, sem Visual Studio) e Git (MinGit).
//!
//! Ficam numa pasta só da RRS (`%LOCALAPPDATA%\RRS-Ferramentas`), baixadas no primeiro uso,
//! sem mexer no PATH do Windows. Ao abrir, a RRS coloca essas pastas no PATH **do próprio
//! processo**: o terminal embutido, o `cargo check` e o avaliador passam a usar essas versões.
//!
//! Segurança: todo download é conferido por SHA-256 antes de rodar ou extrair
//! (`rustup-init.exe` pelo `.sha256` oficial do static.rust-lang.org; MinGit pelo `digest`
//! que o próprio GitHub calcula). Sem hash conferido, a instalação para.

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const RUSTUP_INIT_URL: &str = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe";
const MINGIT_REPO: &str = "git-for-windows/git";

/// Pasta raiz das ferramentas. `RRS_FERRAMENTAS` troca o local (testes ou outro disco).
pub fn raiz() -> PathBuf {
    if let Some(p) = std::env::var_os("RRS_FERRAMENTAS").filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("RRS-Ferramentas")
}

pub fn rustup_home(r: &Path) -> PathBuf {
    r.join("rustup")
}
pub fn cargo_home(r: &Path) -> PathBuf {
    r.join("cargo")
}
pub fn cargo_bin(r: &Path) -> PathBuf {
    cargo_home(r).join("bin")
}
pub fn mingit_dir(r: &Path) -> PathBuf {
    r.join("mingit")
}
pub fn git_bin(r: &Path) -> PathBuf {
    mingit_dir(r).join("cmd")
}

fn exe(nome: &str) -> String {
    if cfg!(windows) {
        format!("{nome}.exe")
    } else {
        nome.to_string()
    }
}

pub fn rust_instalado(r: &Path) -> bool {
    cargo_bin(r).join(exe("cargo")).is_file() && cargo_bin(r).join(exe("rustc")).is_file()
}
pub fn git_instalado(r: &Path) -> bool {
    git_bin(r).join(exe("git")).is_file()
}

/// O que a tela de Ferramentas mostra.
#[derive(Debug, Clone, Default)]
pub struct Situacao {
    pub pasta: PathBuf,
    pub rust: Option<String>,
    pub cargo: Option<String>,
    pub clippy: bool,
    pub rustfmt: bool,
    pub git: Option<String>,
    pub tamanho_mb: u64,
}

/// Confere versões rodando os executáveis da pasta portátil (não os do sistema).
pub fn situacao() -> Situacao {
    let r = raiz();
    let bin = cargo_bin(&r);
    let mut s = Situacao { pasta: r.clone(), ..Default::default() };
    if rust_instalado(&r) {
        s.rust = versao(&bin.join(exe("rustc")), &[], &r);
        s.cargo = versao(&bin.join(exe("cargo")), &[], &r);
        s.clippy = versao(&bin.join(exe("cargo")), &["clippy"], &r).is_some();
        s.rustfmt = versao(&bin.join(exe("rustfmt")), &[], &r).is_some();
    }
    if git_instalado(&r) {
        s.git = versao(&git_bin(&r).join(exe("git")), &[], &r);
    }
    s.tamanho_mb = tamanho(&r) / (1024 * 1024);
    s
}

fn versao(programa: &Path, antes: &[&str], r: &Path) -> Option<String> {
    let mut c = Command::new(programa);
    c.args(antes).arg("--version");
    aplicar_env(&mut c, r);
    esconder_janela(&mut c);
    crate::subprocess::run_limited(c, crate::subprocess::QUICK, None)
        .ok()
        .filter(|o| o.success())
        .map(|o| o.stdout.lines().next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
}

fn tamanho(p: &Path) -> u64 {
    let Ok(lista) = std::fs::read_dir(p) else { return 0 };
    lista
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => tamanho(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

/// Pastas que entram na frente do PATH (só as que existem).
pub fn pastas_no_path(r: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if rust_instalado(r) {
        v.push(cargo_bin(r));
    }
    if git_instalado(r) {
        v.push(git_bin(r));
    }
    v
}

/// PATH com as pastas na frente, sem repetir as que já estão lá.
pub fn path_com_prefixos(atual: &str, prefixos: &[PathBuf]) -> String {
    let sep = if cfg!(windows) { ';' } else { ':' };
    let ja_tem = |p: &str| {
        atual
            .split(sep)
            .any(|x| x.trim_end_matches(['\\', '/']).eq_ignore_ascii_case(p.trim_end_matches(['\\', '/'])))
    };
    let mut partes: Vec<String> = prefixos
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .filter(|p| !ja_tem(p))
        .collect();
    if !atual.is_empty() {
        partes.push(atual.to_string());
    }
    partes.join(&sep.to_string())
}

fn aplicar_env(c: &mut Command, r: &Path) {
    if rust_instalado(r) || r.join("rustup").exists() {
        // Toolchain fixada por quem abriu a RRS (ex.: `cargo run` passa RUSTUP_TOOLCHAIN=...-msvc)
        // faria o rustup baixar outra toolchain inteira dentro da pasta portátil.
        c.env("RUSTUP_HOME", rustup_home(r)).env("CARGO_HOME", cargo_home(r)).env_remove("RUSTUP_TOOLCHAIN");
    }
    let atual = std::env::var("PATH").unwrap_or_default();
    c.env("PATH", path_com_prefixos(&atual, &pastas_no_path(r)));
}

/// Coloca as ferramentas portáteis no PATH do processo da RRS (chamado ao abrir e depois de instalar).
/// Não toca no PATH do Windows.
pub fn aplicar_no_processo() {
    let r = raiz();
    if rust_instalado(&r) {
        std::env::set_var("RUSTUP_HOME", rustup_home(&r));
        std::env::set_var("CARGO_HOME", cargo_home(&r));
        std::env::remove_var("RUSTUP_TOOLCHAIN");
    }
    let prefixos = pastas_no_path(&r);
    if !prefixos.is_empty() {
        let atual = std::env::var("PATH").unwrap_or_default();
        std::env::set_var("PATH", path_com_prefixos(&atual, &prefixos));
    }
}

/// Texto entre aspas simples do PowerShell ('' escapa a aspa).
fn ps_literal(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Comando de abertura do terminal embutido: põe as ferramentas no ambiente da sessão e mostra
/// um resumo. Só texto fixo e caminhos da RRS; nada vindo de catálogo, rede ou IA entra aqui.
pub fn script_inicio_powershell(r: &Path) -> String {
    let mut s = String::new();
    if rust_instalado(r) {
        s.push_str(&format!(
            "$env:RUSTUP_HOME={}; $env:CARGO_HOME={}; Remove-Item Env:RUSTUP_TOOLCHAIN -ErrorAction SilentlyContinue; ",
            ps_literal(&rustup_home(r).to_string_lossy()),
            ps_literal(&cargo_home(r).to_string_lossy())
        ));
    }
    for p in pastas_no_path(r).iter().rev() {
        let lit = ps_literal(&p.to_string_lossy());
        s.push_str(&format!(
            "if (-not (($env:PATH -split ';') -contains {lit})) {{ $env:PATH={lit}+';'+$env:PATH }}; "
        ));
    }
    s.push_str("Write-Host 'Terminal da RRS - Riva Rust Store' -ForegroundColor Cyan; ");
    if rust_instalado(r) || git_instalado(r) {
        let mut itens = Vec::new();
        if rust_instalado(r) {
            itens.push("cargo, rustc, rustup, clippy, rustfmt");
        }
        if git_instalado(r) {
            itens.push("git");
        }
        s.push_str(&format!(
            "Write-Host {} -ForegroundColor DarkGray",
            ps_literal(&format!("Ferramentas portateis prontas: {}", itens.join(", ")))
        ));
    } else {
        s.push_str("Write-Host 'Sem ferramentas portateis ainda: instale em Ferramentas.' -ForegroundColor DarkGray");
    }
    s
}

#[cfg(windows)]
fn esconder_janela(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
}
#[cfg(not(windows))]
fn esconder_janela(_c: &mut Command) {}

/// Primeiro hash SHA-256 (64 hex) do texto de um arquivo `.sha256`.
pub fn hash_do_texto(t: &str) -> Option<String> {
    t.split_whitespace()
        .map(|w| w.trim_start_matches('*'))
        .find(|w| w.len() == 64 && w.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|w| w.to_ascii_lowercase())
}

/// Escolhe o MinGit 64 bits comum (não o "busybox") entre os arquivos da release.
pub fn escolher_mingit(assets: &[crate::github::Asset]) -> Option<&crate::github::Asset> {
    assets.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        n.starts_with("mingit-") && n.ends_with("-64-bit.zip") && !n.contains("busybox")
    })
}

fn cliente() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent("gitstore/0.4")
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(60))
        .build()?)
}

/// Baixa `url` para `destino` e devolve o SHA-256 do que chegou.
async fn baixar(url: &str, destino: &Path, avisar: &(dyn Fn(String) + Send + Sync)) -> Result<String> {
    let mut resp = cliente()?
        .get(url)
        .send()
        .await
        .with_context(|| format!("falha ao baixar {url}"))?;
    if !resp.status().is_success() {
        bail!("servidor retornou HTTP {} para {url}", resp.status());
    }
    let total = resp.content_length().unwrap_or(0);
    let mut f = std::fs::File::create(destino).with_context(|| format!("falha ao criar {}", destino.display()))?;
    let mut h = Sha256::new();
    let mut baixado = 0u64;
    let mut ultimo_aviso = 0u64;
    while let Some(parte) = resp.chunk().await? {
        f.write_all(&parte)?;
        h.update(&parte);
        baixado += parte.len() as u64;
        if baixado - ultimo_aviso >= 2 * 1024 * 1024 {
            ultimo_aviso = baixado;
            avisar(if total > 0 {
                format!("Baixando... {} de {} MB", baixado / 1_048_576, total / 1_048_576)
            } else {
                format!("Baixando... {} MB", baixado / 1_048_576)
            });
        }
    }
    f.flush()?;
    Ok(format!("{:x}", h.finalize()))
}

fn pasta_temporaria(r: &Path) -> Result<PathBuf> {
    let p = r.join("_baixando");
    std::fs::create_dir_all(&p).with_context(|| format!("não foi possível criar {}", p.display()))?;
    Ok(p)
}

/// Instala (ou completa) o Rust portátil: rustup + toolchain stable GNU + clippy + rustfmt.
pub async fn instalar_rust(avisar: &(dyn Fn(String) + Send + Sync)) -> Result<String> {
    let r = raiz();
    if rust_instalado(&r) {
        return atualizar_rust(avisar).await;
    }
    let tmp = pasta_temporaria(&r)?;
    avisar("Conferindo o hash oficial do rustup-init...".into());
    let esperado_txt = cliente()?
        .get(format!("{RUSTUP_INIT_URL}.sha256"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let esperado = hash_do_texto(&esperado_txt).context("arquivo .sha256 oficial sem hash válido")?;
    let init = tmp.join("rustup-init.exe");
    let obtido = baixar(RUSTUP_INIT_URL, &init, avisar).await?;
    if obtido != esperado {
        let _ = std::fs::remove_file(&init);
        bail!("SHA-256 do rustup-init não confere (esperado {esperado}, veio {obtido}); nada foi instalado");
    }
    avisar("SHA-256 conferido. Instalando Rust (stable GNU, clippy, rustfmt); leva alguns minutos...".into());
    let r2 = r.clone();
    let saida = tokio::task::spawn_blocking(move || {
        let mut c = Command::new(&init);
        c.args([
            "-y",
            "--no-modify-path",
            "--profile",
            "minimal",
            "--default-host",
            "x86_64-pc-windows-gnu",
            "--default-toolchain",
            "stable",
            "-c",
            "clippy",
            "-c",
            "rustfmt",
        ])
        .env("RUSTUP_HOME", rustup_home(&r2))
        .env("CARGO_HOME", cargo_home(&r2))
        .env_remove("RUSTUP_TOOLCHAIN");
        esconder_janela(&mut c);
        let o = crate::subprocess::run_limited(c, LONGO, None);
        let _ = std::fs::remove_file(&init);
        o
    })
    .await??;
    if !saida.success() || !rust_instalado(&r) {
        bail!("o rustup-init falhou: {}", ultimas_linhas(&saida.stderr, 6));
    }
    aplicar_no_processo();
    Ok(versao(&cargo_bin(&r).join(exe("rustc")), &[], &r).unwrap_or_else(|| "Rust instalado".into()))
}

/// `rustup update` e garante clippy/rustfmt na pasta portátil.
pub async fn atualizar_rust(avisar: &(dyn Fn(String) + Send + Sync)) -> Result<String> {
    let r = raiz();
    if !rust_instalado(&r) {
        bail!("o Rust portátil ainda não está instalado");
    }
    avisar("Atualizando o Rust portátil (rustup update)...".into());
    let r2 = r.clone();
    let saida = tokio::task::spawn_blocking(move || {
        let rustup = cargo_bin(&r2).join(exe("rustup"));
        let mut c = Command::new(&rustup);
        c.args(["update", "stable", "--no-self-update"]);
        aplicar_env(&mut c, &r2);
        esconder_janela(&mut c);
        let o = crate::subprocess::run_limited(c, LONGO, None)?;
        let mut c2 = Command::new(&rustup);
        c2.args(["component", "add", "clippy", "rustfmt"]);
        aplicar_env(&mut c2, &r2);
        esconder_janela(&mut c2);
        let _ = crate::subprocess::run_limited(c2, LONGO, None);
        std::io::Result::Ok(o)
    })
    .await??;
    if !saida.success() {
        bail!("rustup update falhou: {}", ultimas_linhas(&saida.stderr, 6));
    }
    Ok(versao(&cargo_bin(&r).join(exe("rustc")), &[], &r).unwrap_or_else(|| "Rust atualizado".into()))
}

/// Instala ou atualiza o MinGit pela última release oficial do Git for Windows.
pub async fn instalar_git(avisar: &(dyn Fn(String) + Send + Sync)) -> Result<String> {
    let r = raiz();
    let tmp = pasta_temporaria(&r)?;
    avisar("Procurando a última versão do MinGit (git-for-windows)...".into());
    let gh = crate::github::Github::new(None)?;
    let rel = gh
        .latest_release(MINGIT_REPO)
        .await?
        .context("o Git for Windows não tem release publicada")?;
    let asset = escolher_mingit(&rel.assets).context("a release não tem o MinGit 64 bits")?.clone();
    let esperado = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(|d| d.to_ascii_lowercase())
        .context("o GitHub não informou o SHA-256 do MinGit; sem hash, a RRS não instala")?;
    let zip = tmp.join("mingit.zip");
    let obtido = baixar(&asset.browser_download_url, &zip, avisar).await?;
    if obtido != esperado {
        let _ = std::fs::remove_file(&zip);
        bail!("SHA-256 do MinGit não confere (esperado {esperado}, veio {obtido}); nada foi instalado");
    }
    avisar(format!("SHA-256 conferido. Extraindo {}...", asset.name));
    let novo = r.join("mingit.novo");
    let _ = std::fs::remove_dir_all(&novo);
    let (zip2, novo2) = (zip.clone(), novo.clone());
    tokio::task::spawn_blocking(move || crate::downloader::extract_zip_safely(&zip2, &novo2)).await??;
    let _ = std::fs::remove_file(&zip);
    if !novo.join("cmd").join(exe("git")).is_file() {
        bail!("o pacote do MinGit não tem cmd\\git.exe");
    }
    let atual = mingit_dir(&r);
    if atual.exists() {
        std::fs::remove_dir_all(&atual).with_context(|| format!("não foi possível trocar {}", atual.display()))?;
    }
    std::fs::rename(&novo, &atual)?;
    aplicar_no_processo();
    Ok(versao(&git_bin(&r).join(exe("git")), &[], &r).unwrap_or_else(|| format!("MinGit {}", rel.tag_name)))
}

/// Qual ferramenta remover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ferramenta {
    Rust,
    Git,
}

/// Apaga a ferramenta da pasta da RRS (é cache baixado da internet; dá para baixar de novo).
pub fn remover(f: Ferramenta) -> Result<()> {
    let r = raiz();
    let alvos = match f {
        Ferramenta::Rust => vec![rustup_home(&r), cargo_home(&r)],
        Ferramenta::Git => vec![mingit_dir(&r)],
    };
    for a in alvos {
        // Só apaga dentro da pasta de ferramentas.
        if a.starts_with(&r) && a.exists() {
            std::fs::remove_dir_all(&a).with_context(|| format!("não foi possível remover {}", a.display()))?;
        }
    }
    if f == Ferramenta::Rust {
        // Volta a usar o Rust do sistema (se houver) nesta sessão.
        for var in ["RUSTUP_HOME", "CARGO_HOME"] {
            if std::env::var_os(var).is_some_and(|v| Path::new(&v).starts_with(&r)) {
                std::env::remove_var(var);
            }
        }
    }
    Ok(())
}

/// Instalação e atualização do Rust baixam centenas de MB.
const LONGO: crate::subprocess::Limits = crate::subprocess::Limits {
    timeout: std::time::Duration::from_secs(45 * 60),
    max_output: 256 * 1024,
};

fn ultimas_linhas(t: &str, n: usize) -> String {
    let v: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    v[v.len().saturating_sub(n)..].join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::Asset;

    fn asset(nome: &str) -> Asset {
        Asset { name: nome.into(), size: 1, browser_download_url: String::new(), digest: None }
    }

    #[test]
    fn escolhe_o_mingit_certo() {
        let v = vec![
            asset("Git-2.50.0-64-bit.exe"),
            asset("MinGit-2.50.0-busybox-64-bit.zip"),
            asset("MinGit-2.50.0-32-bit.zip"),
            asset("MinGit-2.50.0-64-bit.zip"),
        ];
        assert_eq!(escolher_mingit(&v).unwrap().name, "MinGit-2.50.0-64-bit.zip");
        assert!(escolher_mingit(&v[..3]).is_none());
    }

    #[test]
    fn le_hash_do_arquivo_sha256() {
        let h = "A".repeat(64);
        assert_eq!(hash_do_texto(&format!("{h} *rustup-init.exe\n")), Some("a".repeat(64)));
        assert_eq!(hash_do_texto(&h), Some("a".repeat(64)));
        assert_eq!(hash_do_texto("sem hash aqui"), None);
        assert_eq!(hash_do_texto(&"g".repeat(64)), None);
    }

    #[test]
    fn path_nao_repete_pasta() {
        let p = vec![PathBuf::from(r"C:\x\cargo\bin")];
        let sep = if cfg!(windows) { ";" } else { ":" };
        let base = format!(r"C:\Windows{sep}C:\y");
        assert_eq!(path_com_prefixos(&base, &p), format!(r"C:\x\cargo\bin{sep}{base}"));
        let ja = format!(r"C:\X\Cargo\Bin\{sep}C:\Windows");
        assert_eq!(path_com_prefixos(&ja, &p), ja);
        assert_eq!(path_com_prefixos("", &p), r"C:\x\cargo\bin");
    }

    #[test]
    fn script_do_terminal_escapa_aspas_e_so_usa_texto_fixo() {
        assert_eq!(ps_literal("D:\\it's"), "'D:\\it''s'");
        let dir = std::env::temp_dir().join("rrs-ferr-teste-vazia-nao-existe");
        let s = script_inicio_powershell(&dir);
        assert!(s.contains("Terminal da RRS"));
        assert!(s.contains("instale em Ferramentas"));
        assert!(!s.contains("RUSTUP_HOME"));
    }

    #[test]
    fn rust_portatil_ignora_toolchain_fixada_por_quem_abriu() {
        let r = std::env::temp_dir().join(format!("rrs-ferr-teste-{}", std::process::id()));
        std::fs::create_dir_all(cargo_bin(&r)).unwrap();
        for f in ["cargo", "rustc"] {
            std::fs::write(cargo_bin(&r).join(exe(f)), b"").unwrap();
        }
        let s = script_inicio_powershell(&r);
        assert!(s.contains("Remove-Item Env:RUSTUP_TOOLCHAIN"));
        assert!(s.contains("$env:CARGO_HOME="));
        let mut c = Command::new("x");
        aplicar_env(&mut c, &r);
        assert!(c.get_envs().any(|(k, v)| k == "RUSTUP_TOOLCHAIN" && v.is_none()));
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn remover_nao_sai_da_pasta() {
        let r = raiz();
        for p in [rustup_home(&r), cargo_home(&r), mingit_dir(&r)] {
            assert!(p.starts_with(&r));
        }
    }
}
