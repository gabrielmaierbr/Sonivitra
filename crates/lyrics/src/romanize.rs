//! Romanização feita no próprio programa, sem dicionários:
//! coreano pela Romanização Revisada (a partir do hangul) e japonês em kana
//! pelo Hepburn. Linhas com ideogramas (kanji, hanzi) precisam de leituras
//! de um dicionário e ficam sem romanização.

/// Romanização da linha, ou `None` se não há o que romanizar (já está em
/// alfabeto latino) ou se a linha tem ideogramas.
pub fn romanize(line: &str) -> Option<String> {
    let mut has_hangul = false;
    let mut has_kana = false;
    for c in line.chars() {
        match c as u32 {
            0xAC00..=0xD7A3 => has_hangul = true,
            0x3041..=0x30FF => has_kana = true,
            0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF => return None,
            _ => {}
        }
    }
    let out = if has_hangul {
        korean(line)
    } else if has_kana {
        kana(line)
    } else {
        return None;
    };
    Some(out)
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
        assert_eq!(romanize("愛してる"), None);
        assert_eq!(romanize("我爱你"), None);
    }
}
