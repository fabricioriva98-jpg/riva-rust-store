//! A RRS se atualiza pela própria release do GitHub (ideia do `self_update`, com o que a RRS já
//! tem): procura a versão mais nova em `OFFICIAL_REPO`, baixa o `.exe` portátil, só aceita se o
//! SHA-256 conferir com o digest publicado pelo GitHub e troca o executável em uso com o crate
//! `self-replace` (Apache-2.0). Sem chave própria de assinatura ainda (como o catálogo online),
//! a garantia é a do digest do GitHub.

use crate::github::{Asset, Github, Release};
use anyhow::{bail, Result};
use std::path::Path;

/// Repositório oficial da RRS (o mesmo do README).
pub const OFFICIAL_REPO: &str = "fabricioriva98-jpg/riva-rust-store";

/// `true` se `tag` (ex.: `v0.5.0`) for mais nova que `current` (ex.: `0.4.0`).
/// Compara número a número; sufixo de pré-release (`-rc1`) conta como anterior à versão final.
pub fn is_newer(current: &str, tag: &str) -> bool {
    fn parse(v: &str) -> Option<(Vec<u64>, bool)> {
        let v = v.trim().trim_start_matches(['v', 'V']);
        let (nums, pre) = match v.split_once(['-', '+']) {
            Some((n, _)) => (n, true),
            None => (v, false),
        };
        let parts: Option<Vec<u64>> = nums.split('.').map(|p| p.parse().ok()).collect();
        parts.filter(|p| !p.is_empty()).map(|p| (p, pre))
    }
    let (Some((cur, cur_pre)), Some((new, new_pre))) = (parse(current), parse(tag)) else {
        return false;
    };
    let len = cur.len().max(new.len());
    let at = |v: &Vec<u64>, i: usize| v.get(i).copied().unwrap_or(0);
    for i in 0..len {
        if at(&new, i) != at(&cur, i) {
            return at(&new, i) > at(&cur, i);
        }
    }
    cur_pre && !new_pre
}

/// O `.exe` portátil da release (não o instalador).
pub fn pick_self_asset(release: &Release) -> Option<Asset> {
    release
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.ends_with(".exe")
                && n.contains("riva-rust-store")
                && !["instalador", "installer", "setup"].iter().any(|w| n.contains(w))
        })
        .cloned()
}

/// Procura atualização. `Some((tag, arquivo))` se houver versão mais nova com `.exe` portátil.
pub async fn check(client: &Github, include_prerelease: bool) -> Result<Option<(String, Asset)>> {
    let Some(release) = client.newest_release(OFFICIAL_REPO, include_prerelease).await? else {
        return Ok(None);
    };
    if !is_newer(env!("CARGO_PKG_VERSION"), &release.tag_name) {
        return Ok(None);
    }
    Ok(pick_self_asset(&release).map(|a| (release.tag_name.clone(), a)))
}

/// Baixa o `.exe` novo para `work_dir`, confere o SHA-256 com o GitHub e troca o executável atual.
pub async fn download_and_replace(asset: &Asset, work_dir: &Path) -> Result<String> {
    if cfg!(debug_assertions) {
        bail!("compilação de desenvolvimento: a autoatualização só roda no .exe de release");
    }
    if asset.digest.as_deref().is_none_or(|d| d.trim().is_empty()) {
        bail!("a release não publica o SHA-256 do arquivo; sem como conferir, a RRS não se atualiza sozinha");
    }
    let done = crate::downloader::download_and_verify(OFFICIAL_REPO, asset, work_dir, None).await?;
    if !done.verified {
        bail!("o arquivo baixado não foi conferido com o GitHub; atualização cancelada");
    }
    self_replace::self_replace(&done.path)?;
    Ok(format!(
        "✔ RRS atualizada para {} (SHA-256 conferido). Feche e abra a RRS para usar a versão nova.",
        asset.name
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_versoes() {
        assert!(is_newer("0.4.0", "v0.5.0"));
        assert!(is_newer("0.4.0", "0.4.1"));
        assert!(is_newer("0.4.0", "v1.0"));
        assert!(is_newer("0.4.0-rc1", "0.4.0"));
        assert!(!is_newer("0.4.0", "v0.4.0"));
        assert!(!is_newer("0.4.0", "v0.3.9"));
        assert!(!is_newer("0.4.0", "0.4.0-rc2"));
        assert!(!is_newer("0.4.0", "nightly"));
        assert!(!is_newer("0.4.0", ""));
    }

    #[test]
    fn escolhe_o_exe_portatil_e_nao_o_instalador() {
        let a = |n: &str| Asset { name: n.into(), size: 1, browser_download_url: format!("https://x/{n}"), digest: None };
        let rel = Release {
            tag_name: "v0.5.0".into(),
            published_at: None,
            prerelease: false,
            draft: false,
            assets: vec![a("Instalador-RRS.exe"), a("RRS-Riva-Rust-Store.exe"), a("RRS-Riva-Rust-Store.exe.sha256")],
        };
        assert_eq!(pick_self_asset(&rel).unwrap().name, "RRS-Riva-Rust-Store.exe");
        let so_instalador = Release { assets: vec![a("Instalador-RRS.exe")], ..rel };
        assert!(pick_self_asset(&so_instalador).is_none());
    }

    #[test]
    fn nao_atualiza_sem_digest_ou_em_desenvolvimento() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let asset = Asset { name: "RRS-Riva-Rust-Store.exe".into(), size: 1, browser_download_url: "https://127.0.0.1:9/x.exe".into(), digest: None };
        let err = rt.block_on(download_and_replace(&asset, &std::env::temp_dir())).unwrap_err();
        // Nos testes (debug) nunca troca o executável.
        assert!(format!("{err:#}").contains("desenvolvimento") || format!("{err:#}").contains("SHA-256"));
    }
}
