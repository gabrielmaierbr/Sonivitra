//! Romanização das letras, feita no próprio programa e sem internet:
//! - coreano pela Romanização Revisada, a partir do hangul;
//! - japonês pelo Hepburn: o dicionário UniDic (embutido) separa as palavras
//!   e dá a leitura dos kanji pelo contexto;
//! - chinês em pinyin com tons: o CC-CEDICT (embutido) dá a leitura de cada
//!   palavra, e caracteres soltos usam a leitura mais comum.
//!
//! Os dicionários são mapeados do executável e carregados na primeira letra
//! que precisar deles; só as partes consultadas ocupam memória.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use lindera::dictionary::load_dictionary;
use lindera::mode::Mode;
use lindera::segmenter::Segmenter;
use pinyin::ToPinyin;

use crate::lrc::Line;

/// Escrita de uma linha, para escolher o romanizador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Korean,
    Japanese,
    Chinese,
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
fn script(line: &str, japanese_song: bool) -> Option<Script> {
    if line.chars().any(is_hangul) {
        Some(Script::Korean)
    } else if line.chars().any(is_kana) {
        Some(Script::Japanese)
    } else if line.chars().any(is_han) {
        Some(if japanese_song {
            Script::Japanese
        } else {
            Script::Chinese
        })
    } else {
        None
    }
}

/// Preenche a romanização de todas as linhas da letra.
pub fn fill(lines: &mut [Line]) {
    let japanese_song = lines.iter().any(|l| l.text.chars().any(is_kana));
    let mut done: HashMap<String, Option<String>> = HashMap::new();
    for line in lines {
        let roman = done
            .entry(line.text.clone())
            .or_insert_with(|| romanize_as(&line.text, japanese_song))
            .clone();
        line.roman = roman;
    }
}

/// Romanização de uma linha avulsa (sem o contexto da letra inteira).
pub fn romanize(line: &str) -> Option<String> {
    romanize_as(line, false)
}

fn romanize_as(line: &str, japanese_song: bool) -> Option<String> {
    let out = match script(line, japanese_song)? {
        Script::Korean => korean(line),
        Script::Japanese => japanese(line),
        Script::Chinese => chinese(line),
    };
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (!out.is_empty() && out != line).then_some(out)
}

fn segmenter(cell: &'static OnceLock<Option<Segmenter>>, uri: &str) -> Option<&'static Segmenter> {
    cell.get_or_init(|| {
        load_dictionary(uri)
            .ok()
            .map(|d| Segmenter::new(Mode::Normal, d, None))
    })
    .as_ref()
}

// ---------- Japonês: UniDic + Hepburn ----------

/// Campos do UniDic: classe, subclasse e pronúncia da forma que aparece.
const POS: usize = 0;
const POS2: usize = 1;
const PRON: usize = 9;

fn japanese(line: &str) -> String {
    static JA: OnceLock<Option<Segmenter>> = OnceLock::new();
    let Some(seg) = segmenter(&JA, "embedded://unidic") else {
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
    static ZH: OnceLock<Option<Segmenter>> = OnceLock::new();
    let tokens = segmenter(&ZH, "embedded://cc-cedict")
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

const INITIAL: [&str; 19] = [
    "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p",
    "h",
];
const VOWEL: [&str; 21] = [
    "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we",
    "wi", "yu", "eu", "ui", "i",
];
/// Final pronunciado isolado (antes de consoante ou no fim).
const FINAL: [&str; 28] = [
    "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p",
    "t", "t", "ng", "t", "t", "k", "t", "p", "t",
];
/// Final seguido de vogal (ㅇ inicial): o que fica e o que passa para a
/// sílaba seguinte (ligação).
const LINK: [(&str, &str); 28] = [
    ("", ""),
    ("", "g"),
    ("", "kk"),
    ("k", "s"),
    ("", "n"),
    ("n", "j"),
    ("n", ""),
    ("", "d"),
    ("", "r"),
    ("l", "g"),
    ("l", "m"),
    ("l", "b"),
    ("l", "s"),
    ("l", "t"),
    ("l", "p"),
    ("l", ""),
    ("", "m"),
    ("", "b"),
    ("p", "s"),
    ("", "s"),
    ("", "ss"),
    ("ng", ""),
    ("", "j"),
    ("", "ch"),
    ("", "k"),
    ("", "t"),
    ("", "p"),
    ("", ""),
];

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

fn korean(line: &str) -> String {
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
        let initial = carried.take().unwrap_or_else(|| INITIAL[l].to_string());
        out.push_str(&initial);
        out.push_str(VOWEL[v]);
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
                let (stay, go) = LINK[t];
                out.push_str(stay);
                carried = Some(go.to_string());
            }
            // ㄹ + ㄹ e ㄴ + ㄹ / ㄹ + ㄴ → ll.
            Some((nl, _, _)) if (t == 8 && (nl == 5 || nl == 2)) || (t == 4 && nl == 5) => {
                out.push('l');
                carried = Some("l".into());
            }
            // Nasalização: k/t/p antes de ㄴ ou ㅁ.
            Some((nl, _, _)) if nl == 2 || nl == 6 => {
                let f = match FINAL[t] {
                    "k" => "ng",
                    "t" => "n",
                    "p" => "m",
                    f => f,
                };
                out.push_str(f);
            }
            _ => out.push_str(FINAL[t]),
        }
    }
    out
}

// ---------- Japonês (kana): Hepburn ----------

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

    #[test]
    fn coreano() {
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
    fn japones_kana() {
        assert_eq!(romanize("ありがとう").as_deref(), Some("arigatou"));
        assert_eq!(romanize("きょう").as_deref(), Some("kyou"));
        assert_eq!(romanize("しゃしん").as_deref(), Some("shashin"));
        assert_eq!(romanize("がっこう").as_deref(), Some("gakkou"));
        assert_eq!(romanize("まっちゃ").as_deref(), Some("matcha"));
        assert_eq!(romanize("コーヒー").as_deref(), Some("kōhī"));
        assert_eq!(romanize("こんや").as_deref(), Some("kon'ya"));
    }

    #[test]
    fn sem_romanizacao() {
        assert_eq!(romanize("Hello"), None);
        assert_eq!(romanize("123 !"), None);
    }

    #[test]
    fn japones_com_kanji() {
        let r = |l: &str| romanize_as(l, true).unwrap();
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
