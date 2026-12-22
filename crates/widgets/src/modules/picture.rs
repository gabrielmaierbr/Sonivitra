//! Imagens escolhidas pelo usuário (elementos Imagem do desenho e as da linha
//! recolhida da ilha).

use std::time::Instant;

use sonivitra_render::{Animation, Graphics, Image};

/// Lê a imagem `file` da pasta de imagens; `None` sem arquivo ou ilegível.
fn load(graphics: &Graphics, file: &str) -> Option<Animation> {
    if file.is_empty() {
        return None;
    }
    let path = sonivitra_storage::pictures_dir().join(file);
    let bytes = std::fs::read(&path).ok()?;
    match graphics.animation(&bytes) {
        Ok(a) => Some(a),
        Err(e) => {
            eprintln!("imagem ilegível ({file}): {e}");
            None
        }
    }
}

/// Imagens carregadas, cada uma na vaga dela, e desde quando animam.
pub struct Pictures {
    list: Vec<(String, Option<Animation>)>,
    since: Instant,
}

impl Default for Pictures {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            since: Instant::now(),
        }
    }
}

impl Pictures {
    /// Os arquivos de agora: só lê os que mudaram.
    pub fn set<'a>(&mut self, graphics: &Graphics, files: impl Iterator<Item = &'a str>) {
        let mut old = std::mem::take(&mut self.list);
        for file in files {
            let kept = old.iter().position(|(f, _)| f == file);
            self.list.push(match kept {
                Some(i) => old.swap_remove(i),
                None => (file.to_string(), load(graphics, file)),
            });
        }
    }

    /// O quadro de agora da imagem `i`; com `still`, o primeiro.
    pub fn frame(&self, i: usize, still: bool) -> Option<&Image> {
        let ms = if still {
            0
        } else {
            self.since.elapsed().as_millis() as u64
        };
        self.list.get(i)?.1.as_ref()?.frame_at(ms)
    }

    /// A imagem `i` tem mais de um quadro?
    pub fn animated(&self, i: usize) -> bool {
        let anim = self.list.get(i).and_then(|(_, a)| a.as_ref());
        anim.is_some_and(|a| a.frames.len() > 1)
    }

    /// Largura dividida pela altura (1 sem imagem).
    pub fn aspect(&self, i: usize) -> f32 {
        let anim = self.list.get(i).and_then(|(_, a)| a.as_ref());
        anim.map_or(1.0, |a| a.width as f32 / a.height.max(1) as f32)
    }
}

/// Os arquivos das imagens de um desenho, na ordem das vagas.
pub fn files_of(d: &sonivitra_storage::Design) -> impl Iterator<Item = &str> {
    (0..sonivitra_storage::PartId::PICTURES.len()).map(|i| d.picture_at(i).file.as_str())
}
