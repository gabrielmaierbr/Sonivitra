//! Converte as constantes conferidas para a configuração do programa.
//!
//! Cada campo tem um caminho (ex.: `design.cover.rect`); os valores viram
//! uma tabela com esses caminhos e passam pela mesma leitura e correção dos
//! arquivos de configuração. O que o arquivo não traz fica no padrão.

use toml::{Table, Value};

use super::error::PortableError;
use super::schema::FIELDS;
use super::schema::rotate_key;
use super::{Fields, Fx, FxKind, Lit, Portable, PortableIsland, PortableWidget};
use crate::design::AppIcon;
use crate::design::{Design, Extras, PartId, Picture};
use crate::{Appearance, Island};

fn value(lit: &Lit) -> Value {
    match lit {
        Lit::Bool(b) => Value::Boolean(*b),
        Lit::U32(n) => Value::Integer(i64::from(*n)),
        // Pelo texto, para 0.2 continuar 0.2 (e não 0.20000000298…).
        Lit::F32(n) => Value::Float(n.to_string().parse().unwrap_or(f64::from(*n))),
        Lit::Str(s) => Value::String(s.clone()),
        Lit::Array(a) => Value::Array(
            a.iter()
                .map(|n| Value::Float(n.to_string().parse().unwrap_or(f64::from(*n))))
                .collect(),
        ),
    }
}

fn put(table: &mut Table, path: &str, v: Value) {
    match path.split_once('.') {
        Some((head, tail)) => {
            let child = table
                .entry(head)
                .or_insert_with(|| Value::Table(Table::new()));
            if let Value::Table(t) = child {
                put(t, tail, v);
            }
        }
        None => {
            table.insert(path.into(), v);
        }
    }
}

/// A tabela `key`, com os lugares como nomes (`0`, `1`…), vira uma lista.
fn listed(table: &mut Table, key: &str) {
    let Some(Value::Table(t)) = table.get(key) else {
        return;
    };
    let len = t.keys().filter_map(|k| k.parse::<usize>().ok()).max();
    let list = (0..len.map_or(0, |n| n + 1))
        .map(|i| {
            t.get(&i.to_string())
                .cloned()
                .unwrap_or_else(|| Value::Table(Table::new()))
        })
        .collect();
    table.insert(key.into(), Value::Array(list));
}

/// Lê uma seção da tabela como `T` (campos ausentes ficam no padrão).
fn section<T: serde::de::DeserializeOwned + Default>(root: &Table, name: &str) -> T {
    root.get(name)
        .cloned()
        .and_then(|v| v.try_into().ok())
        .unwrap_or_default()
}

/// Área dos controles: a união das caixas dos botões visíveis.
fn controls_rect(f: &Fields) -> [f32; 4] {
    let (mut x, mut y, mut r, mut b) = (f32::MAX, f32::MAX, 0f32, 0f32);
    for button in ["PREVIOUS", "PLAY", "NEXT"] {
        if f.flag(&format!("{button}_VISIBLE")) {
            let [l, t, w, h] = f.array(&format!("{button}_RECT"));
            x = x.min(l);
            y = y.min(t);
            r = r.max(l + w);
            b = b.max(t + h);
        }
    }
    if r > 0.0 {
        [x, y, r - x, b - y]
    } else {
        [0.0, 0.0, 8.0, 8.0]
    }
}

fn effects(f: &Fields) -> Vec<Fx> {
    FxKind::ALL
        .into_iter()
        .filter(|k| f.has(k.fields()[0]))
        .map(|kind| {
            let [style, a, b, period] = kind.fields();
            Fx {
                kind,
                style: f.text(style).into(),
                colors: [f.text(a).into(), f.text(b).into()],
                period: f.num(period),
            }
        })
        .collect()
}

pub(super) fn convert(f: &Fields) -> Result<Portable, PortableError> {
    let name = f.text("NAME").trim().to_string();
    if let Some(kind) = FxKind::parse(f.text("KIND")) {
        let fx = effects(f).into_iter().find(|e| e.kind == kind);
        // A verificação já garantiu o efeito da própria categoria.
        return Ok(match fx {
            Some(fx) => Portable::Component { name, fx },
            None => unreachable!("componente conferido sem o efeito"),
        });
    }
    let mut root = Table::new();
    for &(key, path, _) in FIELDS {
        if path.is_empty() {
            continue;
        }
        if let Some(lit) = f.get(key) {
            put(&mut root, path, value(lit));
        }
    }
    put(
        &mut root,
        "design.controls.rect",
        Value::Array(
            controls_rect(f)
                .iter()
                .map(|n| Value::Float(f64::from(*n)))
                .collect(),
        ),
    );
    // Desenho próprio: não é um dos estilos prontos do programa.
    put(&mut root, "design.preset", Value::String("custom".into()));

    for section in ["design", "island"] {
        if let Some(Value::Table(t)) = root.get_mut(section) {
            listed(t, "pictures");
        }
    }
    let mut design: Design = section(&root, "design");
    // Imagem, aleatório e repetir só vêm na versão 3; sem eles, ocultos e
    // no canto do tamanho do desenho.
    if !f.has("PICTURE_RECT") {
        design.picture = Picture::corner(design.size);
    }
    design.extras = Extras::default();
    if !f.has("SHUFFLE_RECT") {
        design.shuffle = Extras::default();
    }
    if !f.has("REPEAT_RECT") {
        design.repeat = Extras::default();
    }
    if !f.has("APP_ICON_RECT") {
        design.app_icon = AppIcon::default();
    }
    design.sanitize_extras();
    if f.has("LAYERS") {
        let order: Vec<PartId> = f
            .text("LAYERS")
            .split(',')
            .filter_map(|k| PartId::from_key(k.trim()))
            .collect();
        design.set_layers(&order);
    }
    for part in PartId::ALL {
        let key = rotate_key(part);
        if f.has(&key) {
            design.set_rotation(part, f.num(&key));
        }
    }
    let pictures: super::Pictures = super::schema::PICTURE_DATA
        .into_iter()
        .filter_map(|k| Some((k, super::picture(f, k)?)))
        .collect();
    let mut appearance: Appearance = section(&root, "appearance");
    design.sanitize();
    appearance.sanitize();
    let effects = effects(f);
    for fx in &effects {
        if let Some(slot) = design.effects.slot(fx.kind) {
            *slot = Some(crate::effects::Effect {
                style: fx.style.clone(),
                a: fx.colors[0].clone(),
                b: fx.colors[1].clone(),
                period: fx.period,
            });
        }
    }
    design.effects.sanitize();
    let options = super::schema::OPTIONS_OF_USE
        .iter()
        .any(|k| f.has(k))
        .then(|| section(&root, "options"));
    if f.text("KIND") == "island" {
        let behavior = super::schema::BEHAVIOR.iter().any(|k| f.has(k));
        let mut island: Island = section(&root, "island");
        island.style.clear();
        // O movimento mora na ilha (não no desenho).
        island.motion =
            effects
                .iter()
                .find(|e| e.kind == FxKind::Motion)
                .map(|fx| crate::effects::Effect {
                    style: fx.style.clone(),
                    a: fx.colors[0].clone(),
                    b: fx.colors[1].clone(),
                    period: fx.period,
                });
        island.sanitize();
        Ok(Portable::Island(Box::new(PortableIsland {
            name,
            design,
            appearance,
            island,
            behavior,
            options,
            effects,
            pictures,
        })))
    } else {
        Ok(Portable::Widget(Box::new(PortableWidget {
            name,
            design,
            appearance,
            options,
            effects,
            pictures,
        })))
    }
}
