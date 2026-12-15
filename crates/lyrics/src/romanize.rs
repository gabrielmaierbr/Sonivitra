//! Romanização das letras, feita no próprio programa e sem internet:
//! - coreano pela Romanização Revisada, a partir do hangul;
//! - japonês pelo Hepburn: o dicionário UniDic separa as palavras e dá a
//!   leitura dos kanji pelo contexto;
//! - chinês em pinyin com tons: o CC-CEDICT dá a leitura de cada palavra, e
//!   caracteres soltos usam a leitura mais comum;
//! - cirílico por tabela (russo, ucraniano, bielorrusso, búlgaro, sérvio e
//!   macedônio), com a língua decidida pelas letras próprias de cada uma.
//!
//! Os dados de cada língua são baixados à parte, numa pasta própria
//! (`configure`): os dicionários do japonês e do chinês, mapeados de lá (só
//! as partes consultadas ocupam memória), e as tabelas de letras do coreano
//! e do cirílico; as regras ficam aqui. Tudo é carregado na primeira letra
//! que precisar. Cada língua pode ser desligada; a dela fica sem
//! romanização.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use lindera::dictionary::load_fs_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;
use pinyin::ToPinyin;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::lrc::Line;

/// Línguas ligadas e a pasta dos dicionários baixados.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// Pasta com uma subpasta por dicionário (`japanese`, `chinese`).
    pub dir: Option<PathBuf>,
    pub japanese: bool,
    pub chinese: bool,
    pub korean: bool,
    pub cyrillic: bool,
}

/// Subpastas de cada língua dentro de `Settings::dir`.
pub const JAPANESE_DIR: &str = "japanese";
pub const CHINESE_DIR: &str = "chinese";
pub const KOREAN_DIR: &str = "korean";
pub const CYRILLIC_DIR: &str = "cyrillic";
/// Arquivo das tabelas do coreano e do cirílico, dentro da subpasta.
pub const TABLE_FILE: &str = "table.json";

static SETTINGS: RwLock<Settings> = RwLock::new(Settings {
    dir: None,
    japanese: false,
    chinese: false,
    korean: false,
    cyrillic: false,
});
static GENERATION: AtomicU64 = AtomicU64::new(1);
static JA: Mutex<Option<Arc<Segmenter>>> = Mutex::new(None);
static ZH: Mutex<Option<Arc<Segmenter>>> = Mutex::new(None);
static KO: Mutex<Option<Arc<Korean>>> = Mutex::new(None);
static CY: Mutex<Option<Arc<Cyrillic>>> = Mutex::new(None);

/// Troca as línguas ligadas (e a pasta dos dicionários). Se algo mudou, as
/// letras já romanizadas ficam velhas: `generation` muda.
pub fn configure(settings: Settings) {
    if SETTINGS.read().is_ok_and(|s| *s == settings) {
        return;
    }
    if let Ok(mut s) = SETTINGS.write() {
        *s = settings;
    }
    for cell in [&JA, &ZH] {
        if let Ok(mut c) = cell.lock() {
            *c = None;
        }
    }
    if let Ok(mut c) = KO.lock() {
        *c = None;
    }
    if let Ok(mut c) = CY.lock() {
        *c = None;
    }
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

/// Muda a cada `configure` que muda algo: letras romanizadas numa geração
/// anterior devem ser romanizadas de novo.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

fn settings() -> Settings {
    SETTINGS.read().map(|s| s.clone()).unwrap_or_default()
}

/// Escrita de uma linha, para escolher o romanizador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Korean,
    Japanese,
    Chinese,
    Cyrillic,
}

/// O que a letra inteira diz sobre a língua de cada linha.
#[derive(Debug, Clone, Copy, Default)]
struct Song {
    /// Tem kana: ideogramas soltos são japoneses.
    japanese: bool,
    /// Língua das linhas em cirílico.
    slavic: Slavic,
}

fn is_cyrillic(c: char) -> bool {
    matches!(c as u32, 0x0400..=0x04FF)
}

fn is_kana(c: char) -> bool {
    matches!(c as u32, 0x3041..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F) && c != '・'
}

fn is_han(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2FA1F)
}

fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0xAC00..=0xD7A3)
}

/// Linhas só com ideogramas são japonesas se a letra tiver kana em algum
/// lugar; senão, chinesas.
/// Língua desligada: `None` (a linha fica sem romanização).
fn script(line: &str, song: Song, on: &Settings) -> Option<Script> {
    let script = if line.chars().any(is_hangul) {
        Script::Korean
    } else if line.chars().any(is_kana) {
        Script::Japanese
    } else if line.chars().any(is_han) {
        if song.japanese {
            Script::Japanese
        } else {
            Script::Chinese
        }
    } else if line.chars().any(is_cyrillic) {
        Script::Cyrillic
    } else {
        return None;
    };
    let enabled = match script {
        Script::Korean => on.korean,
        Script::Japanese => on.japanese,
        Script::Chinese => on.chinese,
        Script::Cyrillic => on.cyrillic,
    };
    enabled.then_some(script)
}

/// Preenche a romanização de todas as linhas da letra.
pub fn fill(lines: &mut [Line]) {
    let song = Song {
        japanese: lines.iter().any(|l| l.text.chars().any(is_kana)),
        slavic: Slavic::detect(lines.iter().map(|l| l.text.as_str())),
    };
    let mut done: HashMap<String, Option<String>> = HashMap::new();
    for line in lines {
        let roman = done
            .entry(line.text.clone())
            .or_insert_with(|| romanize_as(&line.text, song))
            .clone();
        line.roman = roman;
    }
}

/// Romanização de uma linha avulsa (sem o contexto da letra inteira).
pub fn romanize(line: &str) -> Option<String> {
    let song = Song {
        slavic: Slavic::detect([line]),
        ..Song::default()
    };
    romanize_as(line, song)
}

fn romanize_as(line: &str, song: Song) -> Option<String> {
    let script = script(line, song, &settings())?;
    let convert = |part: &str| match script {
        Script::Korean => match table(&KO, KOREAN_DIR) {
            Some(t) => korean(part, &t),
            None => part.to_string(),
        },
        Script::Japanese => japanese(part),
        Script::Chinese => chinese(part),
        Script::Cyrillic => match table(&CY, CYRILLIC_DIR) {
            Some(t) => cyrillic(part, song.slavic, &t),
            None => part.to_string(),
        },
    };
    // O que já está no nosso alfabeto (um verso em inglês no meio de uma
    // letra em japonês) passa como está: o separador de palavras do japonês
    // e do chinês o quebraria letra por letra.
    let out = runs(line)
        .into_iter()
        .map(|(plain, part)| {
            if plain {
                part.to_string()
            } else {
                convert(part)
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (!out.is_empty() && out != line).then_some(out)
}

/// Tabela da língua `pack`, lida da pasta na primeira vez.
fn table<T: DeserializeOwned>(cell: &Mutex<Option<Arc<T>>>, pack: &str) -> Option<Arc<T>> {
    let mut slot = cell.lock().ok()?;
    if let Some(t) = slot.as_ref() {
        return Some(t.clone());
    }
    let path = settings().dir?.join(pack).join(TABLE_FILE);
    let t: T = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let t = Arc::new(t);
    *slot = Some(t.clone());
    Some(t)
}

/// Segmentador do dicionário `pack`, carregado da pasta na primeira vez.
fn segmenter(cell: &Mutex<Option<Arc<Segmenter>>>, pack: &str) -> Option<Arc<Segmenter>> {
    let mut slot = cell.lock().ok()?;
    if let Some(s) = slot.as_ref() {
        return Some(s.clone());
    }
    let dir = settings().dir?.join(pack);
    let dictionary = load_fs_dictionary(&dir).ok()?;
    let s = Arc::new(Segmenter::new(Mode::Normal, dictionary, None));
    *slot = Some(s.clone());
    Some(s)
}

// ---------- Japonês: UniDic + Hepburn ----------

/// Campos do UniDic: classe, subclasse e pronúncia da forma que aparece.
const POS: usize = 0;
const POS2: usize = 1;
const PRON: usize = 9;

/// Precisa de romanização (escrita que não é a latina).
fn foreign(c: char) -> bool {
    is_kana(c)
        || is_han(c)
        || is_hangul(c)
        || is_cyrillic(c)
        || !(c.is_ascii() || c.is_alphabetic())
}

/// A linha em trechos seguidos do nosso alfabeto (`true`) e dos outros
/// (`false`). Espaços e sinais ficam com o trecho em que estão.
fn runs(line: &str) -> Vec<(bool, &str)> {
    let mut out: Vec<(bool, &str)> = Vec::new();
    let mut start = 0;
    let mut kind: Option<bool> = None;
    for (i, c) in line.char_indices() {
        // Espaço e pontuação não mudam o trecho.
        if c.is_whitespace() || (c.is_ascii_punctuation()) {
            continue;
        }
        let plain = !foreign(c);
        match kind {
            Some(k) if k != plain => {
                out.push((k, &line[start..i]));
                start = i;
                kind = Some(plain);
            }
            None => kind = Some(plain),
            _ => {}
        }
    }
    if start < line.len() {
        out.push((kind.unwrap_or(true), &line[start..]));
    }
    out
}

fn japanese(line: &str) -> String {
    let Some(seg) = segmenter(&JA, JAPANESE_DIR) else {
        return kana(line);
    };
    let Ok(tokens) = seg.segment(Cow::Borrowed(line)) else {
        return kana(line);
    };
    // Palavras: cada uma junta a base com o que se cola nela (terminações
    // verbais, partículas de ligação "te", sufixos), em kana, e só então vira
    // Hepburn — assim o っ do fim de uma parte dobra a consoante seguinte.
    let mut words: Vec<String> = Vec::new();
    let mut after_te = false;
    for mut t in tokens {
        let surface = t.surface.to_string();
        if surface.trim().is_empty() {
            words.push(String::new());
            after_te = false;
            continue;
        }
        let d: Vec<String> = t.details().iter().map(|x| x.to_string()).collect();
        let pos = d.get(POS).map(String::as_str).unwrap_or("");
        let pos2 = d.get(POS2).map(String::as_str).unwrap_or("");
        let pron = d.get(PRON).filter(|p| !p.is_empty() && *p != "*");
        let reading = match pron {
            Some(p) if surface.chars().any(|c| is_kana(c) || is_han(c)) => {
                long_vowels(p, surface.contains('ー'))
            }
            _ => surface.clone(),
        };
        let attach = matches!(pos, "助動詞" | "接尾辞" | "補助記号")
            || (pos == "助詞" && pos2 == "接続助詞")
            || (pos == "動詞" && pos2 == "非自立可能" && after_te);
        after_te = pos == "助詞" && pos2 == "接続助詞";
        match words.last_mut() {
            Some(w) if attach && !w.is_empty() => w.push_str(&reading),
            _ => words.push(reading),
        }
    }
    words
        .iter()
        .filter(|w| !w.is_empty())
        .map(|w| kana(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A pronúncia do UniDic marca vogais longas com ー (トーキョー). Em palavras
/// escritas sem ー, volta à grafia: ou depois de "o", ei depois de "e" e a
/// vogal repetida nos outros casos (toukyou, eien). Em palavras escritas com
/// ー (コーヒー), mantém, e o Hepburn usa o mácron.
fn long_vowels(pron: &str, written_long: bool) -> String {
    if written_long {
        return pron.to_string();
    }
    let mut out = String::new();
    let mut last = None;
    for c in pron.chars() {
        if c == 'ー' {
            if let Some(v) = last {
                out.push(match v {
                    'o' => 'ウ',
                    'e' => 'イ',
                    'a' => 'ア',
                    'i' => 'イ',
                    _ => 'ウ',
                });
            }
            continue;
        }
        if let Some(r) = kana_base(c) {
            last = r.chars().last();
        }
        out.push(c);
    }
    out
}

// ---------- Chinês: CC-CEDICT + pinyin ----------

/// Campo do CC-CEDICT com a leitura numerada (`yue4 liang5`).
const PINYIN: usize = 4;

fn chinese(line: &str) -> String {
    let seg = segmenter(&ZH, CHINESE_DIR);
    let tokens = seg
        .as_deref()
        .and_then(|seg| seg.segment(Cow::Borrowed(line)).ok());
    let Some(tokens) = tokens else {
        return line.chars().map(hanzi).collect::<Vec<_>>().join(" ");
    };
    let mut out: Vec<String> = Vec::new();
    for mut t in tokens {
        let surface = t.surface.to_string();
        if surface.trim().is_empty() {
            continue;
        }
        let d: Vec<String> = t.details().iter().map(|x| x.to_string()).collect();
        let numbered = d.get(PINYIN).filter(|p| !p.is_empty() && *p != "*");
        let word = match numbered {
            // Palavras de dois ou mais caracteres: a leitura do dicionário,
            // que resolve os caracteres de várias leituras (银行 yínháng).
            Some(p) if surface.chars().filter(|c| is_han(*c)).count() > 1 => p
                .split_whitespace()
                .map(tone_mark)
                .collect::<String>()
                .to_lowercase(),
            // Caractere solto: a leitura mais comum (的 de, 还 hái).
            _ => surface.chars().map(hanzi).collect::<String>(),
        };
        out.push(word);
    }
    out.join(" ")
}

fn hanzi(c: char) -> String {
    match c.to_pinyin() {
        Some(p) => p.with_tone().to_string(),
        None => match c {
            '，' => ",".into(),
            '。' => ".".into(),
            '！' => "!".into(),
            '？' => "?".into(),
            '、' => ",".into(),
            '　' => " ".into(),
            other => other.to_string(),
        },
    }
}

/// `liang5` → `liang`, `zhong4` → `zhòng`, `lu:4` → `lǜ`.
fn tone_mark(syl: &str) -> String {
    let (base, tone) = match syl.chars().last().and_then(|c| c.to_digit(10)) {
        Some(t) => (&syl[..syl.len() - 1], t),
        None => (syl, 5),
    };
    let base = base.replace("u:", "ü").replace('v', "ü");
    if !(1..=4).contains(&tone) {
        return base;
    }
    let lower = base.to_lowercase();
    // A marca vai no a ou no e; em "ou", no o; senão, na última vogal.
    let at = lower
        .find('a')
        .or_else(|| lower.find('e'))
        .or_else(|| lower.find("ou"))
        .or_else(|| {
            lower
                .char_indices()
                .rev()
                .find(|(_, c)| "iouü".contains(*c))
                .map(|(i, _)| i)
        });
    let Some(at) = at else { return base };
    let marks = |v: char| -> Option<char> {
        let set = match v.to_ascii_lowercase() {
            'a' => "āáǎà",
            'e' => "ēéěè",
            'i' => "īíǐì",
            'o' => "ōóǒò",
            'u' => "ūúǔù",
            'ü' => "ǖǘǚǜ",
            _ => return None,
        };
        set.chars().nth(tone as usize - 1)
    };
    let mut out = String::new();
    for (i, c) in base.char_indices() {
        if i == at {
            out.push(marks(c).unwrap_or(c));
        } else {
            out.push(c);
        }
    }
    out
}

// ---------- Coreano: Romanização Revisada ----------

/// Tabelas da Romanização Revisada (baixadas): inicial, vogal e final de
/// cada sílaba; `link` é o final seguido de vogal (ㅇ inicial): o que fica e
/// o que passa para a sílaba seguinte (ligação).
#[derive(Debug, Deserialize)]
struct Korean {
    initial: [String; 19],
    vowel: [String; 21],
    /// Final pronunciado isolado (antes de consoante ou no fim).
    #[serde(rename = "final")]
    finals: [String; 28],
    link: [(String, String); 28],
}

fn syllable(c: char) -> Option<(usize, usize, usize)> {
    let s = (c as u32).checked_sub(0xAC00)?;
    if s > 11171 {
        return None;
    }
    let s = s as usize;
    Some((s / 588, (s % 588) / 28, s % 28))
}

/// Final `t` seguido da inicial `next` com ㅎ no meio: o que fica na sílaba
/// e a consoante aspirada que passa para a seguinte.
fn aspirated(t: usize, next: usize) -> Option<(&'static str, &'static str)> {
    let hard = |n: usize| match n {
        0 => Some("k"),
        3 => Some("t"),
        12 => Some("ch"),
        _ => None,
    };
    match (t, next) {
        // ㅎ, ㄶ, ㅀ + ㄱ/ㄷ/ㅈ.
        (27, n) => hard(n).map(|h| ("", h)),
        (6, n) => hard(n).map(|h| ("n", h)),
        (15, n) => hard(n).map(|h| ("l", h)),
        // ㄱ/ㄷ/ㅂ/ㅈ (e afins) + ㅎ.
        (1 | 2 | 24, 18) => Some(("", "k")),
        (7 | 19 | 20 | 25, 18) => Some(("", "t")),
        (17 | 26, 18) => Some(("", "p")),
        (22 | 23, 18) => Some(("", "ch")),
        _ => None,
    }
}

fn korean(line: &str, k: &Korean) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    // Inicial já decidida pela sílaba anterior (ligação), se houver.
    let mut carried: Option<String> = None;
    for (i, &c) in chars.iter().enumerate() {
        let Some((l, v, t)) = syllable(c) else {
            carried = None;
            out.push(c);
            continue;
        };
        let initial = carried.take().unwrap_or_else(|| k.initial[l].clone());
        out.push_str(&initial);
        out.push_str(&k.vowel[v]);
        let next = chars.get(i + 1).and_then(|&n| syllable(n));
        match next {
            // Aspiração: ㅎ final + ㄱ/ㄷ/ㅈ (이렇게 → ireoke) e ㄱ/ㄷ/ㅂ/ㅈ
            // final + ㅎ (야속한 → yasokan) viram k/t/ch/p.
            Some((nl, _, _)) if aspirated(t, nl).is_some() => {
                let (stay, go) = aspirated(t, nl).unwrap_or(("", ""));
                out.push_str(stay);
                carried = Some(go.to_string());
            }
            // Ligação: final + ㅇ.
            Some((11, _, _)) if t != 0 => {
                let (stay, go) = &k.link[t];
                out.push_str(stay);
                carried = Some(go.clone());
            }
            // ㄹ + ㄹ e ㄴ + ㄹ / ㄹ + ㄴ → ll.
            Some((nl, _, _)) if (t == 8 && (nl == 5 || nl == 2)) || (t == 4 && nl == 5) => {
                out.push('l');
                carried = Some("l".into());
            }
            // Nasalização: k/t/p antes de ㄴ ou ㅁ.
            Some((nl, _, _)) if nl == 2 || nl == 6 => {
                let f = match k.finals[t].as_str() {
                    "k" => "ng",
                    "t" => "n",
                    "p" => "m",
                    f => f,
                };
                out.push_str(f);
            }
            _ => out.push_str(&k.finals[t]),
        }
    }
    out
}

// ---------- Japonês (kana): Hepburn ----------

/// Língua eslava da letra, pelas letras que só ela usa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Slavic {
    #[default]
    Russian,
    Ukrainian,
    Belarusian,
    Bulgarian,
    Serbian,
    Macedonian,
}

impl Slavic {
    fn detect<'a>(lines: impl IntoIterator<Item = &'a str>) -> Self {
        let mut text = String::new();
        for l in lines {
            text.push_str(&l.to_lowercase());
            text.push('\n');
        }
        let has = |set: &str| text.chars().any(|c| set.contains(c));
        if has("ѓќѕ") {
            Self::Macedonian
        } else if has("ђћ") || (has("јљњџ") && !has("ыэё")) {
            Self::Serbian
        } else if has("ґєї") || (has("і") && !has("ыў")) {
            Self::Ukrainian
        } else if has("ў") || has("і") {
            Self::Belarusian
        } else if !has("ыэё") && bulgarian_hard_sign(&text) {
            Self::Bulgarian
        } else {
            Self::Russian
        }
    }
}

/// Em búlgaro o "ъ" é vogal e aparece no meio das palavras ("същото");
/// em russo, quase só antes de е/ё/ю/я ("объявить").
fn bulgarian_hard_sign(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut vowel = 0;
    let mut other = 0;
    for (i, &c) in chars.iter().enumerate() {
        if c != 'ъ' {
            continue;
        }
        match chars.get(i + 1) {
            Some(n) if "еёюя".contains(*n) => other += 1,
            Some(n) if n.is_alphabetic() => vowel += 1,
            _ => {}
        }
    }
    vowel > 0 && vowel >= other
}

/// Transliteração do cirílico. Russo pelo sistema prático usado em letras
/// (zh, kh, ts, ch, sh, shch, ya); ucraniano e bielorrusso pelos sistemas
/// oficiais (ye/ie, yu/iu, ya/ia conforme o lugar na palavra); búlgaro pelo
/// oficial (sht, a para ъ); sérvio e macedônio pelas próprias formas latinas.
fn cyrillic(line: &str, lang: Slavic, table: &Cyrillic) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len() * 2);
    for (i, &c) in chars.iter().enumerate() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        if !is_cyrillic(lower) {
            out.push(c);
            continue;
        }
        // Começo de palavra ou depois de vogal/sinal: e, ю, я com "y".
        let prev = i
            .checked_sub(1)
            .and_then(|j| chars.get(j))
            .map(|p| p.to_lowercase().next().unwrap_or(*p));
        let initial = prev.is_none_or(|p| !p.is_alphabetic() || "аеёиоуыэюяіїєьъ'’".contains(p));
        let start = prev.is_none_or(|p| !p.is_alphabetic());
        let latin = table.letter(lower, lang, initial, start);
        let upper = c != lower;
        if upper {
            let whole = chars
                .get(i + 1)
                .is_some_and(|n| n.is_uppercase() && is_cyrillic(*n));
            let mut it = latin.chars();
            if let Some(f) = it.next() {
                out.extend(f.to_uppercase());
                if whole {
                    out.extend(it.flat_map(char::to_uppercase));
                } else {
                    out.extend(it);
                }
            }
        } else {
            out.push_str(latin);
        }
    }
    out
}

/// Letra latina de uma letra cirílica: fixa, ou com uma forma no começo da
/// palavra (`start`) ou no começo e depois de vogal (`initial`).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Letter {
    Plain(String),
    Start { start: String, other: String },
    Initial { initial: String, other: String },
}

/// Tabelas do cirílico (baixadas): as letras próprias de cada língua e as
/// comuns a todas.
#[derive(Debug, Deserialize)]
struct Cyrillic {
    base: HashMap<String, Letter>,
    languages: HashMap<String, HashMap<String, Letter>>,
}

impl Slavic {
    fn key(self) -> &'static str {
        match self {
            Self::Russian => "russian",
            Self::Ukrainian => "ukrainian",
            Self::Belarusian => "belarusian",
            Self::Bulgarian => "bulgarian",
            Self::Serbian => "serbian",
            Self::Macedonian => "macedonian",
        }
    }
}

impl Cyrillic {
    /// `initial`: começo de palavra ou depois de vogal; `start`: só o
    /// começo de palavra.
    fn letter(&self, c: char, lang: Slavic, initial: bool, start: bool) -> &str {
        let mut buf = [0u8; 4];
        let key: &str = c.encode_utf8(&mut buf);
        let found = self
            .languages
            .get(lang.key())
            .and_then(|m| m.get(key))
            .or_else(|| self.base.get(key));
        match found {
            Some(Letter::Plain(s)) => s,
            Some(Letter::Start { start: a, other }) => {
                if start {
                    a
                } else {
                    other
                }
            }
            Some(Letter::Initial { initial: a, other }) => {
                if initial {
                    a
                } else {
                    other
                }
            }
            None => "",
        }
    }
}

fn kana_base(c: char) -> Option<&'static str> {
    // Katakana → hiragana (mesma tabela).
    let c = match c as u32 {
        0x30A1..=0x30F6 => char::from_u32(c as u32 - 0x60)?,
        _ => c,
    };
    Some(match c {
        'あ' => "a",
        'い' => "i",
        'う' => "u",
        'え' => "e",
        'お' => "o",
        'か' => "ka",
        'き' => "ki",
        'く' => "ku",
        'け' => "ke",
        'こ' => "ko",
        'が' => "ga",
        'ぎ' => "gi",
        'ぐ' => "gu",
        'げ' => "ge",
        'ご' => "go",
        'さ' => "sa",
        'し' => "shi",
        'す' => "su",
        'せ' => "se",
        'そ' => "so",
        'ざ' => "za",
        'じ' => "ji",
        'ず' => "zu",
        'ぜ' => "ze",
        'ぞ' => "zo",
        'た' => "ta",
        'ち' => "chi",
        'つ' => "tsu",
        'て' => "te",
        'と' => "to",
        'だ' => "da",
        'ぢ' => "ji",
        'づ' => "zu",
        'で' => "de",
        'ど' => "do",
        'な' => "na",
        'に' => "ni",
        'ぬ' => "nu",
        'ね' => "ne",
        'の' => "no",
        'は' => "ha",
        'ひ' => "hi",
        'ふ' => "fu",
        'へ' => "he",
        'ほ' => "ho",
        'ば' => "ba",
        'び' => "bi",
        'ぶ' => "bu",
        'べ' => "be",
        'ぼ' => "bo",
        'ぱ' => "pa",
        'ぴ' => "pi",
        'ぷ' => "pu",
        'ぺ' => "pe",
        'ぽ' => "po",
        'ま' => "ma",
        'み' => "mi",
        'む' => "mu",
        'め' => "me",
        'も' => "mo",
        'や' => "ya",
        'ゆ' => "yu",
        'よ' => "yo",
        'ら' => "ra",
        'り' => "ri",
        'る' => "ru",
        'れ' => "re",
        'ろ' => "ro",
        'わ' => "wa",
        'ゐ' => "i",
        'ゑ' => "e",
        'を' => "o",
        'ん' => "n",
        'ゔ' => "vu",
        'ぁ' => "a",
        'ぃ' => "i",
        'ぅ' => "u",
        'ぇ' => "e",
        'ぉ' => "o",
        'ゃ' => "ya",
        'ゅ' => "yu",
        'ょ' => "yo",
        'ゎ' => "wa",
        _ => return None,
    })
}

fn kana(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut double_next = false;
    while i < chars.len() {
        let c = chars[i];
        // Pequeno tsu: dobra a consoante seguinte.
        if matches!(c, 'っ' | 'ッ') {
            double_next = true;
            i += 1;
            continue;
        }
        // Prolongamento: repete a última vogal com mácron.
        if c == 'ー' {
            if let Some(v) = out.pop() {
                out.push(match v {
                    'a' => 'ā',
                    'i' => 'ī',
                    'u' => 'ū',
                    'e' => 'ē',
                    'o' => 'ō',
                    other => other,
                });
            }
            i += 1;
            continue;
        }
        let Some(mut syl) = kana_base(c).map(str::to_string) else {
            double_next = false;
            out.push(match c {
                '　' => ' ',
                '、' => ',',
                '。' => '.',
                '！' => '!',
                '？' => '?',
                '・' => ' ',
                other => other,
            });
            i += 1;
            continue;
        };
        // Combinações com ya/yu/yo pequenos: きゃ → kya, しゃ → sha.
        if let Some(&small) = chars.get(i + 1)
            && matches!(small, 'ゃ' | 'ゅ' | 'ょ' | 'ャ' | 'ュ' | 'ョ')
            && syl.ends_with('i')
            && syl.len() > 1
        {
            let y = kana_base(small).unwrap_or("");
            let stem = &syl[..syl.len() - 1];
            syl = if ["sh", "ch", "j"].contains(&stem) {
                format!("{stem}{}", &y[1..])
            } else {
                format!("{stem}{y}")
            };
            i += 1;
        }
        // ん antes de vogal ou y: n'.
        if syl == "n"
            && let Some(next) = chars.get(i + 1).and_then(|&n| kana_base(n))
            && next.starts_with(['a', 'i', 'u', 'e', 'o', 'y'])
        {
            syl = "n'".into();
        }
        if double_next {
            double_next = false;
            if syl.starts_with("ch") {
                out.push('t');
            } else if let Some(first) = syl.chars().next().filter(|c| !"aiueon".contains(*c)) {
                out.push(first);
            }
        }
        out.push_str(&syl);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pasta dos dicionários para os testes: `SONIVITRA_DICTS` ou a que o
    /// script dos pacotes monta em `target/romanization`.
    fn dicts() -> PathBuf {
        std::env::var_os("SONIVITRA_DICTS")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/romanization")
            })
    }

    /// Tudo ligado. Devolve se os dicionários estão na pasta (sem eles, os
    /// testes de japonês com kanji e de chinês não rodam).
    fn on() -> bool {
        let dir = dicts();
        // As tabelas vêm direto do repositório (o script dos pacotes também
        // as copia para lá).
        static COPY: std::sync::Once = std::sync::Once::new();
        COPY.call_once(|| {
            let tables = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tools/romanization-packs/tables");
            for name in [KOREAN_DIR, CYRILLIC_DIR] {
                let to = dir.join(name);
                let _ = std::fs::create_dir_all(&to);
                let _ = std::fs::copy(tables.join(format!("{name}.json")), to.join(TABLE_FILE));
            }
        });
        configure(Settings {
            dir: Some(dir.clone()),
            japanese: true,
            chinese: true,
            korean: true,
            cyrillic: true,
        });
        dir.join(JAPANESE_DIR).join("metadata.json").is_file()
            && dir.join(CHINESE_DIR).join("metadata.json").is_file()
    }

    #[test]
    fn coreano() {
        on();
        assert_eq!(romanize("사랑해").as_deref(), Some("saranghae"));
        assert_eq!(romanize("한국어").as_deref(), Some("hangugeo"));
        assert_eq!(romanize("감사합니다").as_deref(), Some("gamsahamnida"));
        assert_eq!(romanize("신라").as_deref(), Some("silla"));
        assert_eq!(romanize("널 사랑해").as_deref(), Some("neol saranghae"));
        assert_eq!(romanize("이렇게").as_deref(), Some("ireoke"));
        assert_eq!(romanize("야속한").as_deref(), Some("yasokan"));
        assert_eq!(romanize("좋다").as_deref(), Some("jota"));
        assert_eq!(romanize("많고").as_deref(), Some("manko"));
    }

    #[test]
    fn trecho_em_alfabeto_latino_fica_inteiro() {
        if on() {
            let r = romanize("You can fly away 世界は君の 輝きを待ってる").unwrap();
            assert_eq!(r, "You can fly away sekai wa kimi no kagayaki o matteru");
        }
        let r = romanize("You can fly away きみの").unwrap();
        assert!(r.starts_with("You can fly away "), "{r}");
        assert!(r.ends_with("kimino") || r.ends_with("kimi no"), "{r}");
        assert_eq!(
            runs("You can 世界 ok"),
            vec![(true, "You can "), (false, "世界 "), (true, "ok")]
        );
    }

    #[test]
    fn japones_kana() {
        on();
        assert_eq!(romanize("ありがとう").as_deref(), Some("arigatou"));
        assert_eq!(romanize("きょう").as_deref(), Some("kyou"));
        assert_eq!(romanize("しゃしん").as_deref(), Some("shashin"));
        assert_eq!(romanize("がっこう").as_deref(), Some("gakkou"));
        assert_eq!(romanize("まっちゃ").as_deref(), Some("matcha"));
        assert_eq!(romanize("コーヒー").as_deref(), Some("kōhī"));
        assert_eq!(romanize("こんや").as_deref(), Some("kon'ya"));
    }

    #[test]
    fn cirilico() {
        on();
        let r = |l: &str| romanize(l).unwrap();
        // Russo.
        assert_eq!(r("Я тебя люблю"), "Ya tebya lyublyu");
        assert_eq!(r("Ещё раз"), "Yeshchyo raz");
        assert_eq!(r("хорошо, объявить"), "khorosho, obyavit");
        assert_eq!(r("МОСКВА"), "MOSKVA");
        // Ucraniano (tem і/ї/є).
        assert_eq!(r("Ще не вмерла України"), "Shche ne vmerla Ukrainy");
        assert_eq!(r("Київ і моє серце"), "Kyiv i moie sertse");
        // Bielorrusso (ы e і juntos).
        assert_eq!(
            r("Мой родны кут, як ты мне мілы"),
            "Moy rodny kut, yak ty mnie mily"
        );
        // Macedônio.
        assert_eq!(r("Ѓорѓи и ѕвезда"), "Gjorgji i dzvezda");
        // Sérvio.
        assert_eq!(r("Љубав и ђак"), "Ljubav i đak");
        // Búlgaro (ъ no meio da palavra).
        assert_eq!(r("същото щастие"), "sashtoto shtastie");
    }

    #[test]
    fn lingua_desligada() {
        on();
        let off = Settings {
            cyrillic: false,
            ..settings()
        };
        let song = Song::default();
        assert_eq!(script("Я тебя люблю", song, &off), None);
        assert_eq!(script("사랑해", song, &off), Some(Script::Korean));
    }

    #[test]
    fn sem_romanizacao() {
        on();
        assert_eq!(romanize("Hello"), None);
        assert_eq!(romanize("123 !"), None);
    }

    #[test]
    fn japones_com_kanji() {
        if !on() {
            eprintln!("sem os dicionários em {}", dicts().display());
            return;
        }
        let song = Song {
            japanese: true,
            ..Song::default()
        };
        let r = |l: &str| romanize_as(l, song).unwrap();
        assert_eq!(
            r("東京の夜空に星は見えない"),
            "toukyou no yozora ni hoshi wa mienai"
        );
        assert_eq!(r("明日へ向かって"), "asu e mukatte");
        assert_eq!(r("二人を近づける季節"), "futari o chikazukeru kisetsu");
        assert_eq!(r("永遠に"), "eien ni");
    }

    #[test]
    fn chines_pinyin() {
        if !on() {
            eprintln!("sem os dicionários em {}", dicts().display());
            return;
        }
        assert_eq!(romanize("我爱你").as_deref(), Some("wǒ ài nǐ"));
        assert_eq!(romanize("银行在哪里").as_deref(), Some("yínháng zài nǎlǐ"));
        assert_eq!(romanize("重新开始").as_deref(), Some("chóngxīnkāishǐ"));
        assert_eq!(
            romanize("月亮代表我的心").as_deref(),
            Some("yuèliang dàibiǎo wǒ de xīn")
        );
    }

    #[test]
    fn letra_inteira_decide_o_idioma() {
        if !on() {
            eprintln!("sem os dicionários em {}", dicts().display());
            return;
        }
        let mut lines = vec![
            Line {
                time_ms: None,
                text: "永遠".into(),
                ..Default::default()
            },
            Line {
                time_ms: None,
                text: "愛してる".into(),
                ..Default::default()
            },
        ];
        fill(&mut lines);
        assert_eq!(lines[0].roman.as_deref(), Some("eien"));
        let mut zh = vec![Line {
            time_ms: None,
            text: "永远".into(),
            ..Default::default()
        }];
        fill(&mut zh);
        assert_eq!(zh[0].roman.as_deref(), Some("yǒngyuǎn"));
    }
}
