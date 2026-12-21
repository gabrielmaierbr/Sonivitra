//! Ícones dos aplicativos que estão tocando: buscados no Windows numa linha à
//! parte, só para as fontes de um widget que mostra o ícone.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use sonivitra_platform::icon::Pixels;
use sonivitra_render::Graphics;

use crate::instance::Instance;
use crate::source::Source;

/// Sem ícone agora (o aplicativo ainda abrindo): tenta de novo depois disto.
const RETRY: Duration = Duration::from_secs(20);

pub struct AppIcons {
    /// Quando cada aplicativo foi pedido.
    asked: HashMap<String, Instant>,
    tx: Sender<(String, Option<Pixels>)>,
    rx: Receiver<(String, Option<Pixels>)>,
}

impl Default for AppIcons {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            asked: HashMap::new(),
            tx,
            rx,
        }
    }
}

impl AppIcons {
    /// Pede os ícones que faltam às fontes em uso e guarda os que chegaram.
    pub fn update(
        &mut self,
        graphics: &Graphics,
        config: &sonivitra_storage::Config,
        sources: &mut HashMap<String, Source>,
        widgets: &mut [Instance],
    ) {
        while let Ok((key, pixels)) = self.rx.try_recv() {
            let Some(p) = pixels else { continue };
            let Some(source) = sources.get_mut(&key) else {
                continue;
            };
            match graphics.pixels(p.width, p.height, &p.data) {
                Ok(image) => source.now.app_icon = Some(image),
                Err(e) => eprintln!("ícone de {} ilegível: {e}", source.app_id()),
            }
            for w in widgets.iter_mut() {
                if w.source_key.as_deref() == Some(key.as_str()) {
                    w.invalidate();
                }
            }
        }
        for w in widgets.iter() {
            let shows = config
                .widgets
                .iter()
                .any(|c| c.id == w.id && c.shows_app_icon());
            let Some(key) = w.source_key.as_ref().filter(|_| shows) else {
                continue;
            };
            let missing = sources
                .get(key)
                .filter(|s| s.present && !s.is_demo() && s.now.app_icon.is_none());
            let Some(source) = missing else { continue };
            if self.asked.get(key).is_some_and(|t| t.elapsed() < RETRY) {
                continue;
            }
            self.asked.insert(key.clone(), Instant::now());
            let (key, app_id, tx) = (key.clone(), source.app_id().to_string(), self.tx.clone());
            std::thread::spawn(move || {
                use windows::Win32::System::Com::{
                    COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize,
                };
                let ready = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
                let pixels = sonivitra_platform::icon::of_app(&app_id);
                if ready {
                    unsafe { CoUninitialize() };
                }
                let _ = tx.send((key, pixels));
            });
        }
    }
}
