//! Imagens escolhidas pelo usuário (elemento Imagem do desenho).

use sonivitra_render::Graphics;

/// Lê a imagem `file` da pasta de imagens; `None` sem arquivo ou ilegível.
pub fn load_picture(
    graphics: &Graphics,
    file: &str,
) -> Option<(String, sonivitra_render::Animation)> {
    if file.is_empty() {
        return None;
    }
    let path = sonivitra_storage::pictures_dir().join(file);
    let bytes = std::fs::read(&path).ok()?;
    match graphics.animation(&bytes) {
        Ok(a) => Some((file.to_string(), a)),
        Err(e) => {
            eprintln!("imagem ilegível ({file}): {e}");
            None
        }
    }
}
