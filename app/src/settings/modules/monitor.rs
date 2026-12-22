//! Escolha do monitor em que um widget ou a ilha aparece.

use sonivitra_platform::monitor;

use crate::i18n::Strings;
use crate::settings::PageCtx;
use crate::settings::modules::card::setting_card;
use crate::settings::modules::combo::combo_setting;
use crate::settings::ui::{Ui, icon};

/// O principal ou um dos ligados agora (`current` = o guardado); devolve a
/// nova escolha. Com um monitor só, o cartão diz por que não há o que
/// escolher.
pub(crate) fn monitor_setting(
    ui: &mut Ui,
    p: &mut PageCtx,
    s: &Strings,
    current: Option<&str>,
    desc: &str,
) -> Option<Option<String>> {
    let title = s.get("monitor.title");
    let all = monitor::all();
    if all.len() < 2 {
        setting_card(ui, p, icon::ISLAND, title, s.get("monitor.single"), 0.0);
        return None;
    }
    let mut options = vec![s.get("monitor.primary").to_string()];
    options.extend(all.iter().enumerate().map(|(i, m)| {
        let (w, h) = (
            m.bounds.right - m.bounds.left,
            m.bounds.bottom - m.bounds.top,
        );
        s.fmt(
            "monitor.n",
            &[("n", &(i + 1).to_string()), ("size", &format!("{w} × {h}"))],
        )
    }));
    let sel = current
        .and_then(|d| all.iter().position(|m| m.device == d))
        .map_or(0, |i| i + 1);
    combo_setting(ui, p, "monitor", icon::ISLAND, title, desc, &options, sel)
        .map(|i| (i > 0).then(|| all[i - 1].device.clone()))
}
