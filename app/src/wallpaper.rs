//! Cor do papel de parede de cada monitor, acompanhada em segundo plano: os
//! programas que o animam (e a apresentação de slides do Windows) trocam a
//! imagem sem avisar.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use sonivitra_platform::wallpaper::{self, Source, Wallpaper};
use sonivitra_widgets::palette::{Palette, Rgb};

/// De quanto em quanto tempo confere se o papel de parede mudou.
const EVERY: Duration = Duration::from_secs(5);
/// Só olhando a janela dá para saber que ela mudou, e olhar custa mais.
const LOOK_EVERY: Duration = Duration::from_secs(30);

/// A cor de um monitor; `None` = praticamente cinza.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tone {
    device: String,
    primary: bool,
    color: Option<Rgb>,
}

/// A última leitura, para a central e os widgets.
static TONES: Mutex<Vec<Tone>> = Mutex::new(Vec::new());

/// Cor do papel de parede do monitor `device` (ausente ou desligado = o
/// principal).
pub(crate) fn of(device: Option<&str>) -> Option<Rgb> {
    let tones = TONES.lock().ok()?;
    pick(&tones, device)
}

fn pick(tones: &[Tone], device: Option<&str>) -> Option<Rgb> {
    let own = device.and_then(|d| tones.iter().find(|t| t.device == d));
    own.or_else(|| tones.iter().find(|t| t.primary))?.color
}

/// O que a leitura de um monitor achou, e quando.
struct Seen {
    wallpaper: Wallpaper,
    color: Option<Rgb>,
    /// Veio de olhar a janela: a imagem pode ter mudado sem aviso.
    looked: bool,
    at: Instant,
}

/// Lê de tempos em tempos numa linha à parte, só enquanto alguém usa.
pub(crate) struct Watcher {
    wanted: std::sync::Arc<AtomicBool>,
    wake: Option<Sender<()>>,
    changed: Receiver<()>,
    notify: Sender<()>,
}

impl Watcher {
    pub fn new() -> Self {
        let (notify, changed) = channel();
        Self {
            wanted: Default::default(),
            wake: None,
            changed,
            notify,
        }
    }

    /// Liga ou desliga a leitura; a primeira vez cria a linha.
    pub fn want(&mut self, on: bool) {
        let was = self.wanted.swap(on, Ordering::Relaxed);
        if !on || was {
            return;
        }
        if let Some(wake) = &self.wake {
            let _ = wake.send(());
            return;
        }
        let (wake, woken) = channel();
        let (wanted, notify) = (self.wanted.clone(), self.notify.clone());
        let spawned = std::thread::Builder::new()
            .name("papel de parede".into())
            .spawn(move || {
                let mut seen: Vec<Seen> = Vec::new();
                loop {
                    if wanted.load(Ordering::Relaxed) && step(&mut seen) {
                        let _ = notify.send(());
                    }
                    let wait = woken.recv_timeout(EVERY);
                    if wait == Err(std::sync::mpsc::RecvTimeoutError::Disconnected) {
                        break;
                    }
                }
            });
        if spawned.is_ok() {
            self.wake = Some(wake);
        }
    }

    /// Confere já (o Windows avisou que algo mudou).
    pub fn refresh(&self) {
        if let Some(wake) = &self.wake {
            let _ = wake.send(());
        }
    }

    /// Alguma cor mudou desde a última chamada?
    pub fn take(&self) -> bool {
        self.changed.try_iter().count() > 0
    }
}

/// Uma leitura; `true` se alguma cor mudou.
fn step(seen: &mut Vec<Seen>) -> bool {
    let old = std::mem::take(seen);
    for w in wallpaper::read() {
        let same = old
            .iter()
            .find(|s| s.wallpaper == w && (!s.looked || s.at.elapsed() < LOOK_EVERY));
        seen.push(match same {
            Some(s) => Seen {
                wallpaper: w,
                color: s.color,
                looked: s.looked,
                at: s.at,
            },
            None => {
                let (color, looked) = color_of(&w);
                Seen {
                    wallpaper: w,
                    color,
                    looked,
                    at: Instant::now(),
                }
            }
        });
    }
    let tones: Vec<Tone> = seen
        .iter()
        .map(|s| Tone {
            device: s.wallpaper.device.clone(),
            primary: s.wallpaper.primary,
            color: s.color,
        })
        .collect();
    let Ok(mut now) = TONES.lock() else {
        return false;
    };
    let changed = *now != tones;
    if changed {
        println!("cor do papel de parede: {tones:?}");
        *now = tones;
    }
    changed
}

/// A cor de um papel de parede, e se foi preciso olhar a janela dele.
fn color_of(w: &Wallpaper) -> (Option<Rgb>, bool) {
    // A que o usuário escolheu no programa de papel de parede vale mais.
    if w.chosen.is_some() {
        return (w.chosen, false);
    }
    for source in &w.sources {
        let looked = matches!(source, Source::Window(..));
        if let Some(pixels) = pixels(source) {
            // Imagem cinza: a cor que o autor declarou, se há.
            let color = Palette::wallpaper_color(&pixels).or(w.declared);
            return (color, looked);
        }
    }
    (w.declared, false)
}

fn pixels(source: &Source) -> Option<Vec<Rgb>> {
    let found = match source {
        Source::Image(path, _) => {
            let bytes = std::fs::read(path).ok()?;
            sonivitra_render::thumbnail_pixels(&bytes, 64).ok()
        }
        Source::Video(path, _) => wallpaper::thumbnail(path),
        Source::Window(hwnd, area) => wallpaper::window_pixels(*hwnd, *area),
        Source::Color(c) => Some(vec![*c]),
    };
    found.filter(|p| !p.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paper(sources: Vec<Source>, chosen: Option<Rgb>, declared: Option<Rgb>) -> Wallpaper {
        Wallpaper {
            device: r"\\.\DISPLAY1".into(),
            primary: true,
            sources,
            chosen,
            declared,
        }
    }

    #[test]
    fn a_escolhida_depois_a_da_imagem_depois_a_do_autor() {
        let blue = Source::Color((30, 60, 220));
        let gray = Source::Color((90, 90, 90));
        let gone = Source::Image("nao-existe.jpg".into(), None);
        let red = Some((200, 20, 20));
        let w = paper(vec![blue.clone()], red, None);
        assert_eq!(color_of(&w), (red, false));
        // O arquivo sumiu: vale o próximo lugar.
        let (r, _, b) = color_of(&paper(vec![gone, blue], None, red)).0.unwrap();
        assert!(b > 180 && r < 80);
        assert_eq!(color_of(&paper(vec![gray.clone()], None, red)).0, red);
        assert_eq!(color_of(&paper(vec![gray], None, None)).0, None);
    }

    #[test]
    fn cada_monitor_com_a_cor_dele() {
        let tone = |device: &str, primary, color| Tone {
            device: device.into(),
            primary,
            color,
        };
        let list = [tone("A", true, Some((1, 2, 3))), tone("B", false, None)];
        assert_eq!(pick(&list, None), Some((1, 2, 3)));
        assert_eq!(pick(&list, Some("B")), None);
        // Monitor desligado: o widget vai para o principal.
        assert_eq!(pick(&list, Some("C")), Some((1, 2, 3)));
        assert_eq!(pick(&[], None), None);
    }
}
