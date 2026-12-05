//! Kazakh grapheme-to-phoneme: Cyrillic script to IPA. Rules only.
//!
//! Notation follows espeak-ng's `kk` voice: `ɑ æ e o ɵ ʊ u ə ɪ` for а ә е о ө ұ ү ы і, `q ʀ` for қ ғ,
//! `ŋ`, `ʒ ʃ tʃ`, `ɾ` for р, `w` for у next to a vowel and dark `ɫ` for л in a back-vowel word
//! (`l` in a front-vowel word). Where it departs: a word-initial е is `je` (espeak `e`; the Wiktionary
//! data and speakers have the glide).
//!
//! Stress (espeak's placement, Kazakh's stress is final and weak): the last syllable, unless the word
//! has a syllable with ы (`ə`): then the syllable before the first one, or that syllable itself
//! when it is the first (`жақсы` ʒˈɑqsə, `жұмыс` ʒˈʊməs, `қыз` qˈəz).
//!
//! Vowel harmony allophones (the lowered and rounded variants the narrow transcription writes),
//! the voicing and aspiration of the stops, and Russian loan phonology (`я` after a consonant, `ь`)
//! are not modelled beyond the table.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "бүтін";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_vowel_ph(p: &str) -> bool {
    matches!(p, "ɑ" | "æ" | "e" | "o" | "ɵ" | "ʊ" | "u" | "ə" | "ɪ" | "a")
}

pub fn word(lw: &str) -> String {
    let src: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).collect();
    // front-vowel word: ә ө ү і (and е и э, which occur in both)
    let front = src.iter().any(|c| matches!(c, 'ә' | 'ө' | 'ү' | 'і')) && !src.iter().any(|c| matches!(c, 'ы' | 'ұ' | 'қ' | 'ғ'));
    let mut ph: Vec<String> = vec![];
    let vowel_letter = |c: char| matches!(c, 'а' | 'ә' | 'е' | 'ё' | 'и' | 'о' | 'ө' | 'ұ' | 'ү' | 'ы' | 'і' | 'э' | 'ю' | 'я');
    for (i, &c) in src.iter().enumerate() {
        let prev_vowel = i > 0 && vowel_letter(src[i - 1]);
        let next_vowel = src.get(i + 1).is_some_and(|&n| vowel_letter(n));
        let s: &[&str] = match c {
            'а' => &["ɑ"],
            'ә' => &["æ"],
            'б' => &["b"],
            'в' => &["v"],
            'г' => &["ɡ"],
            'ғ' => &["ʀ"],
            'д' => &["d"],
            'е' => {
                if i == 0 {
                    &["j", "e"]
                } else {
                    &["e"]
                }
            }
            'ё' => &["j", "o"],
            'ж' => &["ʒ"],
            'з' => &["z"],
            'и' => &["ɪ"],
            'й' => &["j"],
            'к' => &["k"],
            'қ' => &["q"],
            'л' => {
                if front {
                    &["l"]
                } else {
                    &["ɫ"]
                }
            }
            'м' => &["m"],
            'н' => &["n"],
            'ң' => &["ŋ"],
            'о' => &["o"],
            'ө' => &["ɵ"],
            'п' => &["p"],
            'р' => &["ɾ"],
            'с' => &["s"],
            'т' => &["t"],
            'у' => {
                if prev_vowel || next_vowel {
                    &["w"]
                } else if front {
                    &["u"]
                } else {
                    &["ʊ"]
                }
            }
            'ұ' => &["ʊ"],
            'ү' => &["u"],
            'ф' => &["f"],
            'х' => &["x"],
            'һ' => &["h"],
            'ц' => &["t", "s"],
            'ч' => &["tʃ"],
            'ш' => &["ʃ"],
            'щ' => &["ʃ", "ʃ"],
            'ы' => &["ə"],
            'і' => &["ɪ"],
            'э' => &["e"],
            'ю' => &["j", "u"],
            'я' => &["j", "a"],
            _ => &[],
        };
        ph.extend(s.iter().map(|x| x.to_string()));
    }
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| is_vowel_ph(p)).map(|(i, _)| i).collect();
    let mark = match nuclei.iter().position(|&i| ph[i] == "ə") {
        None => nuclei.last().copied(),
        Some(0) => Some(nuclei[0]),
        Some(k) => Some(nuclei[k - 1]),
    };
    let mut out = String::new();
    for (i, p) in ph.iter().enumerate() {
        if Some(i) == mark {
            out.push('ˈ');
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["нөл", "бір", "екі", "үш", "төрт", "бес", "алты", "жеті", "сегіз", "тоғыз"];
const TENS: [&str; 10] = ["", "он", "жиырма", "отыз", "қырық", "елу", "алпыс", "жетпіс", "сексен", "тоқсан"];

fn below_1000(n: u128, out: &mut Vec<String>, one: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || one {
            out.push(ONES[h].into());
        }
        out.push("жүз".into());
    }
    if t > 0 {
        out.push(TENS[t].into());
    }
    if u > 0 {
        out.push(ONES[u].into());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["нөл".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "миллиард"), ((n / 1_000_000) % 1000, "миллион"), ((n / 1000) % 1000, "мың")] {
        if v > 0 {
            if !(name == "мың" && v == 1) {
                below_1000(v, &mut out, true);
            }
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "пайыз",
        '$' => "доллар",
        '€' => "еуро",
        '£' => "фунт",
        '&' => "және",
        '+' => "плюс",
        '@' => "эт",
        '°' => "градус",
        '=' => "тең",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("қазақстан", "qɑzɑqstˈɑn"),
            ("сәлем", "sælˈem"),
            ("жақсы", "ʒˈɑqsə"),
            ("көк", "kˈɵk"),
            ("қыз", "qˈəz"),
            ("мектеп", "mektˈep"),
            ("кітап", "kɪtˈɑp"),
            ("жұмыс", "ʒˈʊməs"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "нөл"), (10, "он"), (21, "жиырма бір"), (100, "жүз"), (200, "екі жүз"), (1000, "мың"), (2024, "екі мың жиырма төрт")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
