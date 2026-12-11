//! Dados de romanização de cada língua, baixados à parte quando o usuário
//! pede: os dicionários do japonês e do chinês e as tabelas de letras do
//! coreano e do cirílico.
//!
//! Ficam fora do executável e dentro da pasta de dados, que a
//! atualização do programa nunca toca: `data\romanization\<língua>\`. Cada
//! ZIP é conferido pelo SHA-256 gravado aqui antes de ser extraído; um ZIP
//! diferente do esperado nunca é usado.

use std::fs;
use std::path::{Path, PathBuf};

use sonivitra_platform::http;

use crate::{REPO, extract, sha256_file};

/// Release (pré-lançamento) com os ZIPs dos dicionários.
pub const PACKS_TAG: &str = "romanization-1";

/// Um dicionário para baixar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack {
    /// Nome da pasta dentro de `dir` e do ZIP na release.
    pub key: &'static str,
    /// Arquivo que mostra que o pacote está completo na pasta.
    pub marker: &'static str,
    /// SHA-256 do ZIP, em hexadecimal minúsculo.
    pub sha256: &'static str,
    /// Tamanho do ZIP, em bytes.
    pub size: u64,
}

/// UniDic 2.1.2 (japonês), compilado pelo Lindera.
pub const JAPANESE: Pack = Pack {
    key: "japanese",
    marker: DICTIONARY,
    sha256: "ab0100896b0116c8b71bc83a69371eb69c308272e13a18b88c209a258950dee5",
    size: 46_287_930,
};

/// CC-CEDICT (chinês), compilado pelo Lindera.
pub const CHINESE: Pack = Pack {
    key: "chinese",
    marker: DICTIONARY,
    sha256: "d2bec9dddfc1d472987ff5b75e0375d3860627c9845abd45e23da69f9b6791f3",
    size: 7_226_353,
};

/// Tabelas da Romanização Revisada (coreano).
pub const KOREAN: Pack = Pack {
    key: "korean",
    marker: TABLE,
    sha256: "019981a391dd6761de41706a1176ba1e630751e218f551db0bc1c3d4324ee442",
    size: 698,
};

/// Tabelas de transliteração do cirílico (russo, ucraniano, bielorrusso,
/// búlgaro, sérvio, macedônio).
pub const CYRILLIC: Pack = Pack {
    key: "cyrillic",
    marker: TABLE,
    sha256: "1b52ce54219c9d529ba575e3b6c4aaf6918f575ee5c01b1bdaeb0d59b5ffa3f4",
    size: 947,
};

/// Marcas de pacote completo: dicionário do Lindera ou tabela de letras.
const DICTIONARY: &str = "metadata.json";
const TABLE: &str = "table.json";

pub const ALL: [Pack; 4] = [JAPANESE, CHINESE, KOREAN, CYRILLIC];

/// Pasta dos dicionários dentro da pasta de dados.
pub fn dir(data: &Path) -> PathBuf {
    data.join("romanization")
}

impl Pack {
    fn url(&self) -> String {
        format!(
            "https://github.com/{REPO}/releases/download/{PACKS_TAG}/{}.zip",
            self.key
        )
    }

    /// Já está na pasta, pronto para usar.
    pub fn installed(&self, dir: &Path) -> bool {
        dir.join(self.key).join(self.marker).is_file()
    }

    /// Baixa, confere e extrai em `dir/<key>`. `progress(baixado, total)`
    /// acompanha o download.
    pub fn install(
        &self,
        user_agent: &str,
        dir: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<(), String> {
        if self.sha256.is_empty() {
            return Err("dicionário ainda não publicado".into());
        }
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let zip = dir.join(format!("{}.zip.part", self.key));
        let status = http::download(user_agent, &self.url(), &zip, self.size + 1024, progress)
            .map_err(|e| e.to_string());
        let result = status.and_then(|status| {
            if status != 200 {
                return Err(format!("HTTP {status}"));
            }
            self.install_zip(&zip, dir)
        });
        let _ = fs::remove_file(&zip);
        result
    }

    /// Confere o ZIP pelo SHA-256 e o extrai em `dir/<key>`, trocando o que
    /// houver lá só depois de extrair tudo.
    pub fn install_zip(&self, zip: &Path, dir: &Path) -> Result<(), String> {
        let got = sha256_file(zip).map_err(|e| e.to_string())?;
        if got != self.sha256 {
            return Err("SHA-256 não confere".into());
        }
        let tmp = dir.join(format!("{}.new", self.key));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        if let Err(e) = extract(zip, &tmp) {
            let _ = fs::remove_dir_all(&tmp);
            return Err(e);
        }
        if !tmp.join(self.marker).is_file() {
            let _ = fs::remove_dir_all(&tmp);
            return Err("o ZIP não tem o dicionário".into());
        }
        let target = dir.join(self.key);
        let _ = fs::remove_dir_all(&target);
        fs::rename(&tmp, &target).map_err(|e| e.to_string())
    }

    /// Apaga o dicionário da pasta.
    pub fn remove(&self, dir: &Path) -> Result<(), String> {
        let target = dir.join(self.key);
        if target.exists() {
            fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sonivitra-packs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Um ZIP com um "dicionário" de mentira, feito pelo tar do Windows.
    fn fake_zip(dir: &Path) -> PathBuf {
        let src = dir.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("metadata.json"), "{}").unwrap();
        fs::write(src.join("dict.words"), "palavras").unwrap();
        let zip = dir.join("pack.zip");
        let ok = std::process::Command::new("tar")
            .args(["-a", "-c", "-f"])
            .arg(&zip)
            .arg("-C")
            .arg(&src)
            .args(["metadata.json", "dict.words"])
            .status()
            .unwrap()
            .success();
        assert!(ok);
        zip
    }

    #[test]
    fn instala_confere_e_remove() {
        let base = scratch("ok");
        let zip = fake_zip(&base);
        let sum: &'static str = Box::leak(sha256_file(&zip).unwrap().into_boxed_str());
        let pack = Pack {
            key: "japanese",
            marker: DICTIONARY,
            sha256: sum,
            size: 1,
        };
        let dir = dir(&base.join("data"));
        assert!(!pack.installed(&dir));
        pack.install_zip(&zip, &dir).unwrap();
        assert!(pack.installed(&dir));
        assert_eq!(
            fs::read_to_string(dir.join("japanese").join("dict.words")).unwrap(),
            "palavras"
        );
        // De novo: troca o que havia.
        pack.install_zip(&zip, &dir).unwrap();
        assert!(!dir.join("japanese.new").exists());
        pack.remove(&dir).unwrap();
        assert!(!pack.installed(&dir));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn soma_errada_nao_instala() {
        let base = scratch("bad");
        let zip = fake_zip(&base);
        let pack = Pack {
            key: "chinese",
            marker: DICTIONARY,
            sha256: "00",
            size: 1,
        };
        let dir = dir(&base.join("data"));
        assert!(pack.install_zip(&zip, &dir).is_err());
        assert!(!pack.installed(&dir));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn pasta_dentro_dos_dados() {
        // A atualização não toca na pasta de dados; os dicionários ficam nela.
        let d = dir(Path::new("C:/x/data"));
        assert!(d.starts_with("C:/x/data"));
        assert!(crate::DATA_DIRS.contains(&"data"));
    }
}
