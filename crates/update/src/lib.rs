//! Atualização pelos releases do GitHub.
//!
//! Só oferece: procura a versão mais nova, e só baixa e instala quando o
//! usuário pede. O ZIP baixado é conferido pelo SHA-256 publicado e pela
//! assinatura minisign (Ed25519) feita com a chave do projeto; a chave
//! pública vai embutida (não é segredo). A instalação troca os arquivos ao
//! lado do executável e nunca toca na pasta `data` (nem na `dados` antiga).

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use sonivitra_platform::http;

pub mod packs;

/// Repositório dos releases.
pub const REPO: &str = "gabrielmaierbr/Sonivitra";

/// Chave pública minisign do projeto (a linha base64 do `minisign.pub`).
/// Sem chave, nenhuma atualização é instalada pelo programa: ele só mostra a
/// página do release.
pub const PUBLIC_KEY: &str = "RWSmzKtC2YsvxSEAIAiD/hWi0QlS3eXkLLG9sbqaFTIGgBAAJBHjLOJ2";

/// Tamanho máximo aceito para o ZIP.
const MAX_ZIP: u64 = 800 * 1024 * 1024;

/// Pasta que a atualização nunca toca.
const DATA_DIRS: [&str; 2] = ["data", "dados"];
/// Pasta de dados atual (usada nos testes).
#[cfg(test)]
const DATA_DIR: &str = DATA_DIRS[0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

/// A versão mais nova publicada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Sem o "v" da etiqueta (ex.: `0.2.0`).
    pub version: String,
    /// Notas da versão, como escritas no release (Markdown).
    pub notes: String,
    /// Página do release no GitHub.
    pub page: String,
    pub zip: Option<Asset>,
    pub signature: Option<Asset>,
    pub sums: Option<Asset>,
}

impl Release {
    /// Dá para baixar e instalar pelo programa (tem ZIP, assinatura, somas
    /// e há chave pública para conferir).
    pub fn installable(&self) -> bool {
        !PUBLIC_KEY.is_empty()
            && self.zip.is_some()
            && self.signature.is_some()
            && self.sums.is_some()
    }
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn parse_release(json: &[u8]) -> Result<Option<Release>, String> {
    let r: GhRelease = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    if r.draft || r.prerelease {
        return Ok(None);
    }
    let asset = |pred: &dyn Fn(&str) -> bool| {
        r.assets.iter().find(|a| pred(&a.name)).map(|a| Asset {
            name: a.name.clone(),
            url: a.browser_download_url.clone(),
            size: a.size,
        })
    };
    let zip = asset(&|n: &str| n.ends_with("-windows-x64.zip"));
    let signature = zip
        .as_ref()
        .and_then(|z| asset(&|n: &str| n == format!("{}.minisig", z.name)));
    let sums = asset(&|n: &str| n == "SHA256SUMS.txt");
    Ok(Some(Release {
        version: r.tag_name.trim_start_matches(['v', 'V']).to_string(),
        notes: r.body.unwrap_or_default(),
        page: r.html_url,
        zip,
        signature,
        sums,
    }))
}

/// Release estável mais recente. `Ok(None)` se ainda não há nenhum.
///
/// A API do GitHub só aceita 60 pedidos por hora de cada endereço de internet,
/// somando todos os programas (e os vizinhos que dividem o endereço); acima
/// disso responde 403. Sem ela, vale o arquivo de somas do release mais novo,
/// que não tem esse limite.
pub fn latest(user_agent: &str) -> Result<Option<Release>, String> {
    from_api(user_agent).or_else(|e| match from_sums(user_agent) {
        Ok(r) => Ok(Some(r)),
        Err(other) => {
            eprintln!("somas do release mais novo: {other}");
            Err(e)
        }
    })
}

/// O release mais novo pelo `SHA256SUMS.txt` anexado a ele.
fn from_sums(user_agent: &str) -> Result<Release, String> {
    let path = format!("/{REPO}/releases/latest/download/SHA256SUMS.txt");
    let r = http::get(user_agent, "github.com", &path).map_err(|e| e.to_string())?;
    if r.status != 200 {
        return Err(format!("HTTP {}", r.status));
    }
    release_from_sums(&String::from_utf8_lossy(&r.body)).ok_or_else(|| "arquivo ilegível".into())
}

/// Os nomes dos arquivos dizem a versão; os endereços seguem dela.
fn release_from_sums(sums: &str) -> Option<Release> {
    let names: Vec<&str> = sums
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1))
        .map(|n| n.trim_start_matches('*'))
        .collect();
    let (zip, version) = names.iter().find_map(|n| {
        let v = n.strip_prefix("Sonivitra-")?;
        Some((*n, v.strip_suffix("-windows-x64.zip")?))
    })?;
    parse_version(version)?;
    let asset = |name: &str| Asset {
        name: name.to_string(),
        url: format!("https://github.com/{REPO}/releases/download/v{version}/{name}"),
        size: 0,
    };
    let signature = format!("{zip}.minisig");
    Some(Release {
        version: version.to_string(),
        notes: String::new(),
        page: format!("https://github.com/{REPO}/releases/tag/v{version}"),
        zip: Some(asset(zip)),
        signature: names
            .contains(&signature.as_str())
            .then(|| asset(&signature)),
        sums: Some(asset("SHA256SUMS.txt")),
    })
}

fn from_api(user_agent: &str) -> Result<Option<Release>, String> {
    let r = http::get(
        user_agent,
        "api.github.com",
        &format!("/repos/{REPO}/releases/latest"),
    )
    .map_err(|e| e.to_string())?;
    match r.status {
        200 => parse_release(&r.body),
        404 => Ok(None),
        s => Err(format!("HTTP {s}")),
    }
}

/// `1.2.3`, `v1.2.3-beta.1` → números e se é pré-versão.
fn parse_version(v: &str) -> Option<(Vec<u64>, bool)> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match v.split_once(['-', '+']) {
        Some((c, rest)) => (c, !rest.is_empty() && v.contains('-')),
        None => (v, false),
    };
    let nums = core
        .split('.')
        .map(|p| p.parse().ok())
        .collect::<Option<Vec<u64>>>()?;
    Some((nums, pre))
}

/// `candidate` é mais nova que `current`?
pub fn is_newer(current: &str, candidate: &str) -> bool {
    let (Some((mut a, a_pre)), Some((mut b, b_pre))) =
        (parse_version(current), parse_version(candidate))
    else {
        return false;
    };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    match b.cmp(&a) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => a_pre && !b_pre,
    }
}

/// Soma esperada de `name` num `SHA256SUMS.txt` (`<hex>  <nome>`).
fn expected_sum(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut parts = l.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        (file == name && hash.len() == 64).then(|| hash.to_ascii_lowercase())
    })
}

/// SHA-256 do arquivo, em hexadecimal minúsculo.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Confere a assinatura minisign do arquivo com a chave `public_key`.
fn verify_signature(path: &Path, signature: &str, public_key: &str) -> Result<(), String> {
    let pk = minisign_verify::PublicKey::from_base64(public_key).map_err(|e| e.to_string())?;
    let sig = minisign_verify::Signature::decode(signature).map_err(|e| e.to_string())?;
    let mut verifier = pk.verify_stream(&sig).map_err(|e| e.to_string())?;
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        verifier.update(&buf[..n]);
    }
    verifier.finalize().map_err(|e| e.to_string())
}

/// Baixa o ZIP do release para `dir` e confere o SHA-256 e a assinatura.
/// `progress(baixado, total)` acompanha o ZIP. Devolve o caminho do ZIP.
pub fn download(
    user_agent: &str,
    release: &Release,
    dir: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    if !release.installable() {
        return Err("release sem os arquivos de conferência".into());
    }
    let (Some(zip), Some(sig), Some(sums)) = (&release.zip, &release.signature, &release.sums)
    else {
        return Err("release incompleto".into());
    };
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let fetch_small = |a: &Asset| -> Result<String, String> {
        let p = dir.join(&a.name);
        let status = http::download(user_agent, &a.url, &p, 1024 * 1024, &mut |_, _| {})
            .map_err(|e| e.to_string())?;
        if status != 200 {
            return Err(format!("HTTP {status} em {}", a.name));
        }
        fs::read_to_string(&p).map_err(|e| e.to_string())
    };
    let sums_text = fetch_small(sums)?;
    let sig_text = fetch_small(sig)?;
    let zip_path = dir.join(&zip.name);
    let status = http::download(user_agent, &zip.url, &zip_path, MAX_ZIP, progress)
        .map_err(|e| e.to_string())?;
    if status != 200 {
        return Err(format!("HTTP {status} em {}", zip.name));
    }
    check(&zip_path, &zip.name, &sums_text, &sig_text, PUBLIC_KEY)?;
    Ok(zip_path)
}

/// Confere o ZIP baixado: SHA-256 publicado e assinatura.
fn check(
    zip: &Path,
    name: &str,
    sums: &str,
    signature: &str,
    public_key: &str,
) -> Result<(), String> {
    let want = expected_sum(sums, name).ok_or("SHA-256 do ZIP não está no SHA256SUMS.txt")?;
    let got = sha256_file(zip).map_err(|e| e.to_string())?;
    if got != want {
        return Err("SHA-256 não confere".into());
    }
    verify_signature(zip, signature, public_key).map_err(|e| format!("assinatura inválida: {e}"))
}

/// Arquivos (caminhos relativos) dentro de `root`, sem pastas.
fn files_under(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel) = stack.pop() {
        for e in fs::read_dir(root.join(&rel))? {
            let e = e?;
            let r = rel.join(e.file_name());
            if e.file_type()?.is_dir() {
                stack.push(r);
            } else {
                out.push(r);
            }
        }
    }
    Ok(out)
}

fn old_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".old");
    PathBuf::from(s)
}

/// Extrai o ZIP em `dir` (que já deve existir).
fn extract(zip: &Path, dir: &Path) -> Result<(), String> {
    // tar.exe acompanha o Windows 10/11 e lê ZIP.
    let tar = std::env::var_os("SystemRoot")
        .map(|r| PathBuf::from(r).join("System32").join("tar.exe"))
        .unwrap_or_else(|| PathBuf::from("tar.exe"));
    let ok = Command::new(tar)
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(dir)
        .status()
        .map_err(|e| e.to_string())?
        .success();
    if ok {
        Ok(())
    } else {
        Err("não foi possível extrair o ZIP".into())
    }
}

/// Instala o ZIP (já conferido) na pasta de `exe`: extrai em `work`, troca
/// cada arquivo guardando o anterior como `.old` (o executável aberto pode
/// ser renomeado) e, se algo falhar, desfaz. As pastas de dados ficam intactas.
pub fn install(zip: &Path, exe: &Path, work: &Path) -> Result<(), String> {
    let target_dir = exe.parent().ok_or("pasta do executável")?;
    let unpack = work.join("novo");
    let _ = fs::remove_dir_all(&unpack);
    fs::create_dir_all(&unpack).map_err(|e| e.to_string())?;
    extract(zip, &unpack)?;
    // O ZIP tem uma pasta raiz (Sonivitra\…) ou os arquivos soltos.
    let mut root = unpack.clone();
    let entries: Vec<_> = fs::read_dir(&unpack)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    if entries.len() == 1 && entries[0].path().is_dir() {
        root = entries[0].path();
    }
    let exe_name = exe.file_name().ok_or("nome do executável")?;
    if !root.join(exe_name).is_file() {
        return Err("o ZIP não tem o executável".into());
    }
    let files = files_under(&root).map_err(|e| e.to_string())?;
    let mut done: Vec<(PathBuf, bool)> = Vec::new();
    let result = (|| -> Result<(), String> {
        for rel in &files {
            if rel
                .components()
                .next()
                .is_some_and(|c| DATA_DIRS.iter().any(|d| c.as_os_str() == *d))
            {
                continue;
            }
            let to = target_dir.join(rel);
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let existed = to.exists();
            if existed {
                let old = old_path(&to);
                let _ = fs::remove_file(&old);
                fs::rename(&to, &old).map_err(|e| format!("{}: {e}", rel.display()))?;
            }
            done.push((to.clone(), existed));
            fs::copy(root.join(rel), &to).map_err(|e| format!("{}: {e}", rel.display()))?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        // Desfaz na ordem inversa.
        for (to, existed) in done.into_iter().rev() {
            let _ = fs::remove_file(&to);
            if existed {
                let _ = fs::rename(old_path(&to), &to);
            }
        }
        return Err(e);
    }
    let _ = fs::remove_dir_all(&unpack);
    Ok(())
}

/// Apaga os `.old` deixados pela última atualização (fora das pastas de dados).
pub fn cleanup(dir: &Path) {
    let Ok(files) = files_under(dir) else { return };
    for rel in files {
        if rel
            .components()
            .next()
            .is_some_and(|c| DATA_DIRS.iter().any(|d| c.as_os_str() == *d))
        {
            continue;
        }
        if rel.extension().is_some_and(|e| e == "old") {
            let _ = fs::remove_file(dir.join(rel));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versoes() {
        assert!(is_newer("0.0.1", "0.0.2"));
        assert!(is_newer("0.9.9", "v1.0"));
        assert!(is_newer("1.0.0-beta.2", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0-rc.1"));
        assert!(!is_newer("1.2.0", "1.1.9"));
        assert!(!is_newer("1.0.0", "lixo"));
    }

    #[test]
    fn release_do_github() {
        let json = br#"{"tag_name":"v0.2.0","body":"Novidades","html_url":"https://github.com/x/y/releases/tag/v0.2.0","draft":false,"prerelease":false,
          "assets":[{"name":"Sonivitra-0.2.0-windows-x64.zip","browser_download_url":"https://github.com/a.zip","size":10},
                    {"name":"Sonivitra-0.2.0-windows-x64.zip.minisig","browser_download_url":"https://github.com/a.sig","size":1},
                    {"name":"SHA256SUMS.txt","browser_download_url":"https://github.com/s.txt","size":1}]}"#;
        let r = parse_release(json).unwrap().unwrap();
        assert_eq!(r.version, "0.2.0");
        assert_eq!(r.zip.unwrap().size, 10);
        assert!(r.signature.is_some() && r.sums.is_some());
        let pre = br#"{"tag_name":"v0.3.0-beta","html_url":"x","prerelease":true}"#;
        assert_eq!(parse_release(pre).unwrap(), None);
    }

    #[test]
    fn release_pelas_somas() {
        let sum = "a".repeat(64);
        let text = format!(
            "{sum}  Sonivitra-1.4.5-windows-x64.zip\r\n{sum}  Sonivitra-1.4.5-windows-x64.zip.minisig\r\n"
        );
        let r = release_from_sums(&text).unwrap();
        assert_eq!(r.version, "1.4.5");
        assert!(r.installable());
        assert_eq!(
            r.zip.unwrap().url,
            format!(
                "https://github.com/{REPO}/releases/download/v1.4.5/Sonivitra-1.4.5-windows-x64.zip"
            )
        );
        // Sem a assinatura, só a página; outra coisa não é um release.
        let unsigned = format!("{sum}  Sonivitra-1.4.5-windows-x64.zip");
        assert!(!release_from_sums(&unsigned).unwrap().installable());
        assert!(release_from_sums("<html>erro</html>").is_none());
        assert!(release_from_sums(&format!("{sum}  Sonivitra-../x-windows-x64.zip")).is_none());
    }

    /// Pela internet: os dois caminhos acham o mesmo release.
    #[test]
    #[ignore]
    fn api_e_somas_concordam() {
        let api = from_api("Sonivitra/teste").unwrap().unwrap();
        let sums = from_sums("Sonivitra/teste").unwrap();
        let url = |a: Option<Asset>| a.unwrap().url;
        assert_eq!((&api.version, &api.page), (&sums.version, &sums.page));
        assert_eq!(url(api.zip), url(sums.zip.clone()));
        assert_eq!(url(api.signature), url(sums.signature.clone()));
        assert_eq!(url(api.sums), url(sums.sums.clone()));
        let dir = std::env::temp_dir().join(format!("sonivitra-somas-{}", std::process::id()));
        download("Sonivitra/teste", &sums, &dir, &mut |_, _| {}).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn somas() {
        let s = "abc  outro.zip\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA *Sonivitra.zip\n";
        assert_eq!(expected_sum(s, "Sonivitra.zip").unwrap(), "a".repeat(64));
        assert_eq!(expected_sum(s, "nada.zip"), None);
    }

    /// Assina como o `minisign -S` atual (pré-hash BLAKE2b-512) e devolve
    /// (chave pública, assinatura).
    fn minisign_sign(data: &[u8]) -> (String, String) {
        use base64::Engine;
        use blake2::Digest as _;
        use ed25519_dalek::Signer;
        let b64 = base64::engine::general_purpose::STANDARD;
        let key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let keynum = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let mut pk = b"Ed".to_vec();
        pk.extend_from_slice(&keynum);
        pk.extend_from_slice(key.verifying_key().as_bytes());
        let hash = blake2::Blake2b512::digest(data);
        let sig = key.sign(&hash).to_bytes();
        let mut sig_line = b"ED".to_vec();
        sig_line.extend_from_slice(&keynum);
        sig_line.extend_from_slice(&sig);
        let trusted = "timestamp:1	file:pacote.zip";
        let mut global = sig.to_vec();
        global.extend_from_slice(trusted.as_bytes());
        let global = key.sign(&global).to_bytes();
        let text = format!(
            "untrusted comment: teste
{}
trusted comment: {trusted}
{}
",
            b64.encode(sig_line),
            b64.encode(global)
        );
        (b64.encode(pk), text)
    }

    #[test]
    fn assinatura_e_soma() {
        let dir = std::env::temp_dir().join(format!("sonivitra-assin-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("pacote.zip");
        fs::write(&f, b"conteudo do pacote").unwrap();
        let (pk, sig) = minisign_sign(b"conteudo do pacote");
        let sums = format!(
            "{}  pacote.zip
",
            sha256_file(&f).unwrap()
        );
        assert!(check(&f, "pacote.zip", &sums, &sig, &pk).is_ok());
        // Outro conteúdo com a mesma soma publicada: falha no SHA-256.
        fs::write(&f, b"conteudo adulterado").unwrap();
        assert!(check(&f, "pacote.zip", &sums, &sig, &pk).is_err());
        // Soma atualizada pelo atacante, mas sem a chave: falha na assinatura.
        let sums = format!(
            "{}  pacote.zip
",
            sha256_file(&f).unwrap()
        );
        let err = check(&f, "pacote.zip", &sums, &sig, &pk).unwrap_err();
        assert!(err.starts_with("assinatura"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Instala um pacote real numa pasta temporária:
    /// `SONIVITRA_ZIP=dist\\Sonivitra-x-windows-x64.zip cargo test -p sonivitra-update -- --ignored`
    #[test]
    #[ignore]
    fn instala_pacote_real() {
        let zip = PathBuf::from(std::env::var("SONIVITRA_ZIP").expect("SONIVITRA_ZIP"));
        let dir = std::env::temp_dir().join(format!("sonivitra-pacote-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(DATA_DIR)).unwrap();
        fs::write(dir.join("sonivitra.exe"), b"antigo").unwrap();
        fs::write(dir.join(DATA_DIR).join("config.toml"), b"meu").unwrap();
        let exe = dir.join("sonivitra.exe");
        install(&zip, &exe, &dir.join(DATA_DIR).join("atualizacao")).unwrap();
        assert!(fs::metadata(&exe).unwrap().len() > 1_000_000);
        assert!(dir.join("licenses").join("rust").join("LISTA.txt").exists());
        assert_eq!(
            fs::read(dir.join(DATA_DIR).join("config.toml")).unwrap(),
            b"meu"
        );
        cleanup(&dir);
        assert!(!dir.join("sonivitra.exe.old").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn instala_e_desfaz() {
        let base = std::env::temp_dir().join(format!("sonivitra-inst-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let app = base.join("app");
        let pkg = base.join("pkg").join("Sonivitra");
        fs::create_dir_all(app.join(DATA_DIR)).unwrap();
        fs::create_dir_all(pkg.join("licenses")).unwrap();
        fs::create_dir_all(pkg.join(DATA_DIR)).unwrap();
        fs::write(app.join("sonivitra.exe"), b"velho").unwrap();
        fs::write(app.join(DATA_DIR).join("config.toml"), b"meu").unwrap();
        fs::write(pkg.join("sonivitra.exe"), b"novo").unwrap();
        fs::write(pkg.join("licenses").join("A.txt"), b"a").unwrap();
        fs::write(pkg.join(DATA_DIR).join("config.toml"), b"pacote").unwrap();
        let zip = base.join("p.zip");
        let ok = Command::new("tar")
            .args(["-a", "-cf"])
            .arg(&zip)
            .arg("-C")
            .arg(base.join("pkg"))
            .arg("Sonivitra")
            .status()
            .unwrap()
            .success();
        assert!(ok);
        install(&zip, &app.join("sonivitra.exe"), &base.join("work")).unwrap();
        assert_eq!(fs::read(app.join("sonivitra.exe")).unwrap(), b"novo");
        assert_eq!(fs::read(app.join("sonivitra.exe.old")).unwrap(), b"velho");
        assert_eq!(fs::read(app.join("licenses").join("A.txt")).unwrap(), b"a");
        assert_eq!(
            fs::read(app.join(DATA_DIR).join("config.toml")).unwrap(),
            b"meu"
        );
        cleanup(&app);
        assert!(!app.join("sonivitra.exe.old").exists());
        // ZIP sem o executável: nada muda.
        let bad = base.join("bad.zip");
        fs::remove_file(pkg.join("sonivitra.exe")).unwrap();
        Command::new("tar")
            .args(["-a", "-cf"])
            .arg(&bad)
            .arg("-C")
            .arg(base.join("pkg"))
            .arg("Sonivitra")
            .status()
            .unwrap();
        assert!(install(&bad, &app.join("sonivitra.exe"), &base.join("work")).is_err());
        assert_eq!(fs::read(app.join("sonivitra.exe")).unwrap(), b"novo");
        let _ = fs::remove_dir_all(&base);
    }

    /// Assinatura feita com a chave do projeto (minisign 2, Ed25519):
    /// `SONIVITRA_SIG_TEST=<arquivo>` com `<arquivo>.minisig` ao lado.
    #[test]
    #[ignore]
    fn assinatura_real() {
        let Ok(file) = std::env::var("SONIVITRA_SIG_TEST") else {
            return;
        };
        let path = Path::new(&file);
        let sig = fs::read_to_string(format!("{file}.minisig")).unwrap();
        verify_signature(path, &sig, PUBLIC_KEY).unwrap();
    }
}
