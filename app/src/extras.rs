//! Extras: a tela sempre acesa (cafeína) e o lembrete para beber água.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use sonivitra_platform::{awake, toast};
use sonivitra_render::{Graphics, Image};
use sonivitra_storage::{ExtrasConfig, WaterConfig};
use sonivitra_widgets::widget::notice::Notice;

use crate::i18n::Strings;
use crate::instance::Instance;
use crate::tray::Tray;

/// Imagem do lembrete quando o usuário não escolheu outra.
pub(crate) const WATER_PICTURE: &[u8] = include_bytes!("../../assets/water.png");
/// Ícone do programa nas notificações.
const SYMBOL: &[u8] = include_bytes!("../../assets/symbol.png");

#[derive(Default)]
pub(crate) struct Extras {
    caffeine: bool,
    water: Reminder,
}

/// Conta o tempo entre dois lembretes.
#[derive(Default)]
struct Reminder {
    every: Option<Duration>,
    next: Option<Instant>,
}

impl Reminder {
    /// `every`: intervalo pedido (`None` = desligado). `true` na hora de
    /// lembrar. Mudar o intervalo recomeça a contagem; depois de o
    /// computador dormir, lembra uma vez só.
    fn tick(&mut self, every: Option<Duration>, now: Instant) -> bool {
        if every != self.every {
            self.every = every;
            self.next = every.map(|e| now + e);
            return false;
        }
        match (every, self.next) {
            (Some(e), Some(t)) if now >= t => {
                self.next = Some(now + e);
                true
            }
            _ => false,
        }
    }
}

impl Extras {
    /// Aplica as opções e lembra quando chega a hora.
    pub fn step(
        &mut self,
        config: &ExtrasConfig,
        tray: &Tray,
        strings: &Strings,
        widgets: &mut [Instance],
        graphics: &Graphics,
    ) {
        if config.caffeine != self.caffeine {
            self.caffeine = config.caffeine;
            let ok = awake::keep(self.caffeine);
            println!(
                "cafeína {}{}",
                if self.caffeine { "ligada" } else { "desligada" },
                if ok { "" } else { " (recusada pelo Windows)" }
            );
        }
        let w = &config.water;
        let every = w
            .enabled
            .then(|| Duration::from_secs(u64::from(w.minutes) * 60));
        let was = self.water.every.is_some();
        if self.water.tick(every, Instant::now()) {
            remind(w, tray, strings, widgets, graphics);
        }
        // Desligado: o registro que a notificação usa não fica para trás.
        if was && every.is_none() {
            toast::unregister();
        }
    }
}

/// Mostra o lembrete agora: no widget escolhido ou, sem ele à vista, na
/// notificação do Windows.
pub(crate) fn remind(
    config: &WaterConfig,
    tray: &Tray,
    strings: &Strings,
    widgets: &mut [Instance],
    graphics: &Graphics,
) {
    // O que o usuário não escreveu fica com o texto do programa.
    let or = |own: &str, key: &str| match own.trim() {
        "" => strings.get(key).to_string(),
        own => own.to_string(),
    };
    let title = &or(&config.title, "water.notify");
    let text = &or(&config.message, "water.notify_text");
    let chosen = widgets
        .iter_mut()
        .find(|w| config.widget != 0 && w.id == config.widget && w.can_notify());
    if let Some(w) = chosen {
        println!("lembrete de água em \"{}\"", w.name);
        let now = Instant::now();
        w.notify(Notice {
            title: title.clone(),
            text: text.clone(),
            image: picture(config, graphics),
            since: now,
            until: now + Duration::from_secs(u64::from(config.seconds)),
        });
        return;
    }
    match show(config, title, text) {
        Ok(()) => println!("lembrete de água"),
        // Sem a notificação com imagem, a simples, pela bandeja.
        Err(e) => {
            eprintln!("lembrete de água sem imagem: {e}");
            tray.remind(title, text);
        }
    }
}

/// A imagem do lembrete: a escolhida ou, se ela sumiu, a do programa.
fn picture(config: &WaterConfig, graphics: &Graphics) -> Option<Image> {
    let own = (!config.picture.is_empty())
        .then(|| std::fs::read(sonivitra_storage::pictures_dir().join(&config.picture)).ok())
        .flatten()
        .and_then(|b| graphics.image(&b).ok());
    own.or_else(|| graphics.image(WATER_PICTURE).ok())
}

fn show(config: &WaterConfig, title: &str, text: &str) -> Result<(), String> {
    let dir = sonivitra_storage::pictures_dir();
    let save = |bytes: &[u8]| sonivitra_storage::save_picture(bytes, "png");
    let icon = save(SYMBOL).map_err(|e| e.to_string())?;
    let picture: PathBuf = match dir.join(&config.picture) {
        p if !config.picture.is_empty() && p.is_file() => p,
        _ => dir.join(save(WATER_PICTURE).map_err(|e| e.to_string())?),
    };
    toast::register("Sonivitra", &dir.join(icon)).map_err(|e| e.to_string())?;
    toast::show(title, text, &picture, "water").map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lembra_no_intervalo() {
        let t = Instant::now();
        let min = |n: u64| Duration::from_secs(n * 60);
        let mut r = Reminder::default();
        assert!(!r.tick(Some(min(30)), t));
        assert!(!r.tick(Some(min(30)), t + min(29)));
        assert!(r.tick(Some(min(30)), t + min(30)));
        assert!(!r.tick(Some(min(30)), t + min(31)));
        // Horas dormindo: um aviso só.
        assert!(r.tick(Some(min(30)), t + min(300)));
        assert!(!r.tick(Some(min(30)), t + min(301)));
        // Outro intervalo recomeça a conta; desligado, nada.
        assert!(!r.tick(Some(min(5)), t + min(400)));
        assert!(r.tick(Some(min(5)), t + min(405)));
        assert!(!r.tick(None, t + min(900)));
    }
}
