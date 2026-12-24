//! Onde ficam os dados do usuário: `%APPDATA%\Sonivitra`.
//!
//! Até a versão 1.4.6 eles ficavam na pasta `data`, ao lado do executável. Na
//! primeira vez que uma versão nova abre, essa pasta é copiada para o lugar
//! novo; a antiga fica como está. O `config.toml` é copiado por último: com ele
//! lá, a cópia terminou.
//!
//! Um arquivo `portable.txt` ao lado do executável mantém os dados junto dele.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::{DATA_DIR, OLD_DATA_DIR};

/// Nome da pasta em `%APPDATA%`.
pub const APP_DIR: &str = "Sonivitra";
/// Ao lado do executável, mantém os dados na pasta dele.
pub const PORTABLE: &str = "portable.txt";
const CONFIG: &str = "config.toml";
/// Restos de uma atualização: não fazem falta no lugar novo.
const SKIP: &str = "update";

static HOME: OnceLock<PathBuf> = OnceLock::new();

/// Onde os dados ficam e, se ainda estão no lugar antigo, de onde copiar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub dir: PathBuf,
    pub from: Option<PathBuf>,
}

/// Pasta `data` (ou `dados`) ao lado do executável que tem uma configuração.
fn beside(app: &Path) -> Option<PathBuf> {
    [DATA_DIR, OLD_DATA_DIR]
        .into_iter()
        .map(|n| app.join(n))
        .find(|d| d.join(CONFIG).is_file())
}

/// Escolhe o lugar para o programa em `app`, com `roaming` = `%APPDATA%`.
fn place(app: &Path, roaming: Option<&Path>) -> Place {
    let stay = || Place {
        dir: crate::data_dir(app),
        from: None,
    };
    let Some(roaming) = roaming.filter(|_| !app.join(PORTABLE).is_file()) else {
        return stay();
    };
    let dir = roaming.join(APP_DIR);
    let from = if dir.join(CONFIG).is_file() {
        None
    } else {
        beside(app)
    };
    Place { dir, from }
}

fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn current() -> Place {
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
    place(&app_dir(), roaming.as_deref().filter(|p| p.is_absolute()))
}

/// O arquivo de configuração do lugar antigo, se os dados ainda estão lá
/// esperando a cópia ([`prepare`]).
pub fn pending() -> Option<PathBuf> {
    current().from.map(|d| d.join(CONFIG))
}

/// Copia os dados do lugar antigo, se preciso, e fixa a pasta desta execução.
/// Se a cópia falha, o programa segue com a pasta antiga e tenta de novo na
/// próxima vez. Devolve de onde copiou.
pub fn prepare() -> io::Result<Option<PathBuf>> {
    let Place { dir, from } = current();
    let Some(old) = from else {
        let _ = HOME.set(dir);
        return Ok(None);
    };
    match migrate(&old, &dir) {
        Ok(()) => {
            let _ = HOME.set(dir);
            Ok(Some(old))
        }
        Err(e) => {
            let _ = HOME.set(old);
            Err(e)
        }
    }
}

/// Pasta dos dados do usuário.
pub fn dir() -> PathBuf {
    HOME.get().cloned().unwrap_or_else(|| {
        let p = current();
        p.from.unwrap_or(p.dir)
    })
}

/// `path` é a configuração ao lado deste executável? O registro de abrir com
/// o Windows das versões antigas guarda esse caminho.
pub fn is_beside(path: &Path) -> bool {
    let app = app_dir();
    let same = |a: &Path, b: &Path| {
        let full = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
        full(a)
            .as_os_str()
            .eq_ignore_ascii_case(full(b).as_os_str())
    };
    [DATA_DIR, OLD_DATA_DIR]
        .into_iter()
        .any(|n| same(path, &app.join(n).join(CONFIG)))
}

fn migrate(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == SKIP || name == CONFIG {
            continue;
        }
        copy(&entry.path(), &to.join(name))?;
    }
    // Por último e de uma vez: é ele que diz que o lugar novo vale.
    let tmp = to.join("config.toml.new");
    copy(&from.join(CONFIG), &tmp)?;
    std::fs::rename(&tmp, to.join(CONFIG))
}

/// Copia um arquivo ou uma pasta inteira, conferindo o tamanho.
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if from.extension().is_some_and(|e| e == "tmp") {
        return Ok(());
    }
    let size = std::fs::metadata(from)?.len();
    if std::fs::copy(from, to)? != size {
        return Err(io::Error::other(format!(
            "{} copiado pela metade",
            from.display()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("sonivitra-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Self(d)
        }

        fn write(&self, path: &str, text: &str) -> PathBuf {
            let p = self.0.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            p
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn primeira_vez_nao_ha_o_que_copiar() {
        let t = Temp::new("casa-nova");
        let (app, roaming) = (t.0.join("app"), t.0.join("roaming"));
        std::fs::create_dir_all(&app).unwrap();
        let p = place(&app, Some(&roaming));
        assert_eq!(p.dir, roaming.join(APP_DIR));
        assert_eq!(p.from, None);
        // Sem `%APPDATA%`, ao lado do executável, como sempre.
        assert_eq!(place(&app, None).dir, app.join(DATA_DIR));
    }

    #[test]
    fn copia_tudo_uma_vez_e_deixa_a_antiga() {
        for name in [DATA_DIR, OLD_DATA_DIR] {
            let t = Temp::new(&format!("casa-{name}"));
            let (app, roaming) = (t.0.join("app"), t.0.join("roaming"));
            t.write(&format!("app/{name}/config.toml"), "version = 1");
            t.write(&format!("app/{name}/widgets/styles/01.toml"), "a");
            t.write(&format!("app/{name}/images/x.gif"), "gif");
            t.write(&format!("app/{name}/widgets/widget-1.toml.tmp"), "meio");
            t.write(&format!("app/{name}/update/pacote.zip"), "zip");
            let p = place(&app, Some(&roaming));
            let old = p.from.clone().unwrap();
            assert_eq!(old, app.join(name));
            migrate(&old, &p.dir).unwrap();
            let read = |f: &str| std::fs::read_to_string(p.dir.join(f)).unwrap();
            assert_eq!(read("config.toml"), "version = 1");
            assert_eq!(read("widgets/styles/01.toml"), "a");
            assert_eq!(read("images/x.gif"), "gif");
            assert!(!p.dir.join("update").exists());
            assert!(!p.dir.join("widgets/widget-1.toml.tmp").exists());
            assert!(old.join("config.toml").is_file());
            // Da próxima vez vale o lugar novo, mesmo com a antiga ali.
            t.write(&format!("app/{name}/config.toml"), "outra");
            let again = place(&app, Some(&roaming));
            assert_eq!(again.from, None);
            assert_eq!(again.dir, p.dir);
        }
    }

    #[test]
    fn copia_interrompida_recomeca() {
        let t = Temp::new("casa-meio");
        let (app, roaming) = (t.0.join("app"), t.0.join("roaming"));
        t.write("app/data/config.toml", "version = 1");
        t.write("app/data/images/x.gif", "inteira");
        // Parou no meio: sem o config.toml, o lugar novo ainda não vale.
        t.write("roaming/Sonivitra/images/x.gif", "met");
        let p = place(&app, Some(&roaming));
        migrate(&p.from.unwrap(), &p.dir).unwrap();
        let x = std::fs::read_to_string(p.dir.join("images/x.gif")).unwrap();
        assert_eq!(x, "inteira");
    }

    #[test]
    fn portatil_fica_ao_lado() {
        let t = Temp::new("casa-portatil");
        t.write("app/data/config.toml", "version = 1");
        t.write("app/portable.txt", "");
        let p = place(&t.0.join("app"), Some(&t.0.join("roaming")));
        assert_eq!(p.dir, t.0.join("app").join(DATA_DIR));
        assert_eq!(p.from, None);
    }

    #[test]
    fn sem_permissao_a_antiga_continua() {
        let t = Temp::new("casa-falha");
        let old = t.write("app/data/config.toml", "version = 1");
        // Um arquivo no lugar da pasta: não dá para criar.
        let to = t.write("roaming/Sonivitra", "x");
        assert!(migrate(old.parent().unwrap(), &to).is_err());
        assert!(old.is_file());
    }
}
