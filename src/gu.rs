//! Gujarati grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Built on the Brahmic decoder (`indic.rs`) and the segment / stress code of `hi.rs`. Gujarati's own:
//! * inherent vowel `ə`, `આ` is `a`, `ે` / `ો` are `eː oː` (`ɛ ɔ` for `ઍ ઑ ૅ ૉ`), `ઐ ઔ` are `əi əu`, `ઋ` `ɾu`;
//! * `ું` is `ũ` (the usual neuter ending); `ં` is the homorganic nasal before a stop, a nasalised vowel
//!   elsewhere (`ગોમાંસ`);
//! * schwa: the final one is dropped (after a conjunct too), except after a conjunct that ends in a sonorant
//!   (`કાર્ય kaɾjə`, `ચક્ર cəkɾə`, `ધર્મ dʰəɾmə`); a medial one goes in VC_CV, processed right to left (so a compound
//!   or a suffixed stem keeps its own vowels: `બદલવું bədəlʋũ`, `જનવરી ɟənəʋɾi`), never in the first syllable, never
//!   next to a dropped one and never straight after a conjunct (`ફેક્ટરી pʰeːkʈəɾi`);
//! * `ક્ષ` is `kʂ`, `જ્ઞ` is `ɡn`, `ળ` is `ɭ`; `ડ` is the flap `ɽ` except word-initially, doubled, after a nasal or `ર`,
//!   and after another consonant it is `ɽ` only before a vowel (`ચામડી camɽi`);
//!   `ં` before a palatal is `ɲ`; a geminate aspirate loses the aspiration on its first half.

use crate::hi::{final_element, nasal_of, place, stress, Seg, K};
use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "દશાંશ";
/// English letter names as spoken in gu text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈeː", "bˈi", "sˈi", "ɖˈi", "ˈi", "ˈeːpʰ", "ɟˈi", "ˈeːc", "ˈai", "ɟˈeː", "kˈeː", "ˈeːl", "ˈeːm", "ˈeːn", "ˈoː", "pˈi", "kjˈu", "ˈaɾ", "ˈeːs", "ʈˈi", "jˈu", "ʋˈi", "ɖəbˈʌlju", "ˈeːks", "ʋˈaj", "zˈeːɖ"]);

pub fn join(_outs: &mut [Out]) {}

const NUM: indic::Indian = indic::Indian {
    ones: "શૂન્ય એક બે ત્રણ ચાર પાંચ છ સાત આઠ નવ \
           દસ અગિયાર બાર તેર ચૌદ પંદર સોળ સત્તર અઢાર ઓગણીસ \
           વીસ એકવીસ બાવીસ ત્રેવીસ ચોવીસ પચીસ છવ્વીસ સત્તાવીસ અઠ્ઠાવીસ ઓગણત્રીસ \
           ત્રીસ એકત્રીસ બત્રીસ તેત્રીસ ચોત્રીસ પાંત્રીસ છત્રીસ સાડત્રીસ અડત્રીસ ઓગણચાળીસ \
           ચાલીસ એકતાલીસ બેતાલીસ તેંતાલીસ ચુમ્માલીસ પિસ્તાલીસ છેતાલીસ સુડતાલીસ અડતાલીસ ઓગણપચાસ \
           પચાસ એકાવન બાવન ત્રેપન ચોપન પંચાવન છપ્પન સત્તાવન અઠ્ઠાવન ઓગણસાઠ \
           સાઠ એકસઠ બાસઠ ત્રેસઠ ચોસઠ પાંસઠ છાસઠ સડસઠ અડસઠ ઓગણોસિત્તેર \
           સિત્તેર એકોતેર બોતેર તોતેર ચુમોતેર પંચોતેર છોતેર સિત્યોતેર ઇઠ્યોતેર ઓગણએંસી \
           એંસી એક્યાસી બ્યાસી ત્યાસી ચોર્યાસી પંચાસી છ્યાસી સત્યાસી અઠ્યાસી નેવ્યાસી \
           નેવું એક્યાણું બાણું ત્રાણું ચોરાણું પંચાણું છન્નું સત્તાણું અઠ્ઠાણું નવ્વાણું",
    hundred: "સો બસો ત્રણસો ચારસો પાંચસો છસો સાતસો આઠસો નવસો",
    hundred_rem: "એકસો બસો ત્રણસો ચારસો પાંચસો છસો સાતસો આઠસો નવસો",
    scales: ["હજાર", "લાખ", "કરોડ", "અબજ", "ખર્વ"],
    max: 1_000_000_000_000_000,
};

/// Cardinals in the Indian system; numbers the scale words do not reach are read digit by digit.
pub fn cardinal(n: u128) -> Vec<String> {
    NUM.cardinal(n)
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ટકા",
        '$' => "ડૉલર",
        '€' => "યુરો",
        '£' => "પાઉન્ડ",
        '&' => "અને",
        '+' => "પ્લસ",
        '@' => "એટ",
        '°' => "ડિગ્રી",
        '=' => "બરાબર",
        '¥' => "યેન",
        '₹' => "રૂપિયા",
        _ => return None,
    })
}

fn cons(off: u32, nukta: bool) -> &'static str {
    if nukta {
        match off {
            0x15 => return "q",
            0x16 => return "x",
            0x17 => return "ɣ",
            0x1C => return "z",
            0x21 => return "ɽ",
            0x22 => return "ɽʰ",
            0x2B => return "f",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "c", 0x1B => "cʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 | 0x29 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 | 0x31 => "ɾ", 0x32 => "l", 0x33 | 0x34 => "ɭ", 0x35 => "ʋ",
        0x36 => "ʃ", 0x37 => "ʂ", 0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "a", 0x07 | 0x08 => "i", 0x09 | 0x0A => "u", 0x0B | 0x60 => "ɾu",
        0x11 | 0x49 => "ɔ", 0x0D | 0x0E | 0x45 | 0x46 => "ɛ", 0x0F | 0x47 => "eː", 0x10 | 0x48 => "əi",
        0x12 | 0x13 | 0x4A | 0x4B => "oː", 0x14 => "əu",
        _ => "",
    }
}

/// Elements that open a new word inside a compound: their first schwa is not touched.
const ELEMENTS: &[&str] = &["નગર", "ખબર", "પતિ", "ગણિત", "વતી", "કથા", "સભા", "પણું", "પણી", "મરો", "જગત"];

/// The primary postpositions and the forms of the genitive, the longest first.
const POSTPOSITIONS: &[&str] = &["માંથી", "માંના", "માંની", "માંનું", "માંનો", "માં", "થી", "ને", "ના", "ની", "નું", "નો", "નાં"];

fn sonorant(off: u32) -> bool {
    matches!(off, 0x2F | 0x30 | 0x35 | 0x2E | 0x32 | 0x28 | 0x23)
}

pub fn word(lw: &str) -> String {
    let mut u = indic::decode(lw, indic::GUJR);
    u.retain(|x| !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, keep: &Vec<bool>, j: usize| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]);
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, &keep, j)) {
        let i = n - 1;
        // dropped after a conjunct too (અંક əŋk, અત્યંત ətjənt, અંતરિક્ષ əntrikʂ, માર્ગ maɾɡ, રક્ત ɾəkt), except
        // when the conjunct ends in a sonorant ય ર વ મ લ ન ણ: કાર્ય kaɾjə, ચક્ર cəkɾə, ધર્મ dʰəɾmə, લગ્ન ləɡnə
        let conj_son = i >= 3 && u[i - 2] == U::Vir && matches!(u[i - 1], U::C { off, nukta: false } if sonorant(off));
        if matches!(u[i - 1], U::C { .. }) && !conj_son {
            keep[i] = false;
        }
    }
    // a postposition is written together with a whole word, whose last schwa is silent as in the word alone: ફિલ્ડમાં pʰilɖmã,
    // વર્ષની ʋəɾʂni (after a sonorant it stays: રાજ્યના ɾaɟjəna)
    let noun = ["કલ્પના", "પ્રાર્થના", "અર્ચના"].iter().any(|e| lw.ends_with(e));
    if let Some(i) = POSTPOSITIONS.iter().filter_map(|p| lw.strip_suffix(p)).map(|s| indic::decode(s, indic::GUJR).len()).find(|&l| l > 3 && l < n && u[l - 1] == U::Inh && u[l - 3] == U::Vir) {
        if !noun && !matches!(u[i - 2], U::C { off, nukta: false } if sonorant(off)) {
            keep[i - 1] = false;
        }
    }
    let at = ELEMENTS.iter().find(|e| lw.ends_with(**e) && lw.len() > e.len() + 3).map(|e| n - indic::decode(e, indic::GUJR).len()).filter(|&a| a > 0 && u[a - 1] != U::Vir);
    // right to left: the rightmost deletable schwa goes first, its neighbours keep theirs
    for i in (1..n).rev() {
        if u[i] != U::Inh || !keep[i] || i == n - 1 || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        if !(0..i).any(|j| nuc(&u, &keep, j) ) {
            continue;
        }
        // never straight after a cluster (a conjunct or ં + consonant): ફેક્ટરી pʰeːkʈəɾi, જિંદગી ɟindəɡi
        if i >= 2 && u[i - 2] == U::Vir {
            continue;
        }
        // the last element of a compound starts afresh: ગાંધીનગર ɡandʰinəɡəɾ, ભૂખમરો
        if at.is_some_and(|a| a + 1 == i) {
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            // the infinitive ending -વું and the diminutive -ડું -ડો -ડી are suffixes, not elements (કરડવું, રમકડું)
            if !matches!(u[i + 1], U::C { off: 0x35 | 0x21, .. }) && final_element(&u, &keep, i) {
                continue;
            }
            keep[i] = false;
        }
    }
    let mut segs: Vec<Seg> = Vec::new();
    for i in 0..n {
        match &u[i] {
            U::C { off, nukta } => {
                let mut ph = cons(*off, *nukta).to_string();
                // ડ is the flap ɽ except word-initially, doubled or after a nasal or ર (ઝાડુ d͡ʒaɽu, દાંડી ɖ, ઘરડું ɖ);
                // after another consonant only before a pronounced vowel (ચામડી camɽi, લાકડું lakɽũ)
                let vowel_next = match u.get(i + 1) {
                    Some(U::V(_)) => true,
                    Some(U::Inh) => keep[i + 1],
                    _ => false,
                };
                let after_c = segs.last().is_some_and(|s| s.k == K::C);
                let after_r = matches!(u.get(i.wrapping_sub(2)), Some(U::C { off: 0x30, .. })) && after_c;
                if *off == 0x21 && !*nukta && !segs.is_empty() && !matches!(u[i - 1], U::Anu | U::Vir) && !after_r && (!after_c || vowel_next) {
                    ph = "ɽ".into();
                }
                // geminate: the first half is never aspirated (અઠ્ઠાવન əʈʈʰaʋən)
                if i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == o2 || (*off + 1 == o2 && matches!(*off, 0x15 | 0x17 | 0x1F | 0x21 | 0x24 | 0x26 | 0x2A | 0x2C)) {
                            ph = ph.trim_end_matches('ʰ').to_string();
                        }
                        if *off == 0x1A && o2 == 0x1B {
                            ph = "t".into();
                        }
                    }
                }
                // ક્ષ kʂ, જ્ઞ ɡn
                if i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == 0x1C && o2 == 0x1E {
                            ph = "ɡ".into();
                        }
                    }
                }
                if *off == 0x1E && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1C, .. }) {
                    ph = "n".into();
                }
                segs.push(Seg { ph, k: K::C, schwa: false, long: false, off: *off });
            }
            U::Inh => {
                if keep[i] {
                    segs.push(Seg { ph: "ə".into(), k: K::V, schwa: true, long: false, off: 0 });
                }
            }
            U::V(v) => {
                let ph = vowel(*v);
                segs.push(Seg { ph: ph.to_string(), k: K::V, schwa: ph == "ə", long: ph.ends_with('ː'), off: 0 });
            }
            U::Anu | U::Cand => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                // after a long vowel before a voiceless stop the sign is a nasalised vowel (આંખ ãkʰ, પાંચ pãc, ઈંટ ĩʈ), but for
                // the learned words in -ાંત (શાંતિ, પ્રાંત, એકાંત; દાંત and આંત are native)
                let long = matches!(segs.last(), Some(s) if s.k == K::V && !s.schwa) && !matches!(u[i - 1], U::V(0x07 | 0x09 | 0x13F | 0x141));
                let voiceless = matches!(nx, Some(U::C { off: 0x15 | 0x16 | 0x1A | 0x1B | 0x1F | 0x20 | 0x24 | 0x25 | 0x2A | 0x2B, .. }));
                let learned = matches!(nx, Some(U::C { off: 0x24, .. })) && lw.contains("ાંત") && !lw.starts_with("દાંત") || lw.starts_with("આંતર");
                let pl = match nx {
                    _ if long && voiceless && !learned => 0,
                    Some(U::C { off: 0x1A..=0x1E, .. }) if u[i] == U::Anu => 2, // palatal ɲ (અંજીર əɲɟir)
                    Some(U::C { off, .. }) if u[i] == U::Anu && !matches!(*off, 0x36..=0x39 | 0x35 | 0x2F | 0x30 | 0x32 | 0x33 | 0x28) => place(*off),
                    _ => 0,
                };
                if pl > 0 {
                    segs.push(Seg { ph: nasal_of(pl).into(), k: K::C, schwa: false, long: false, off: 0 });
                } else if let Some(last) = segs.last_mut() {
                    if last.k == K::V {
                        last.ph = format!("{}\u{0303}", last.ph);
                    }
                }
            }
            U::Vis => segs.push(Seg { ph: "h".into(), k: K::C, schwa: false, long: false, off: 0 }),
            U::Vir | U::Other(_) => {}
        }
    }
    // a word-final े is ə after a consonant cluster-free stem is lexical; not guessed
    stress(&mut segs);
    segs.iter().map(|s| s.ph.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Gu)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("હંસ", "hˈʌ̃s"),
            ("ભારત", "bʰˈaɾət"),
            ("અનલ", "ˈʌnəl"),
            ("કરડવું", "kəɾˈʌɽʋũ"),
            ("બદલવું", "bədˈʌlʋũ"),
            ("કાર્ય", "kˈaɾjə"),
            ("ચક્ર", "cˈʌkɾə"),
            ("માર્ગ", "mˈaɾɡ"),
            ("રક્ત", "ɾˈʌkt"),
            ("ફેક્ટરી", "pʰˈeːkʈəɾi"),
            ("ચામડી", "cˈamɽi"),
            ("ઘરડું", "ɡʰˈʌɾɖũ"),
            ("ઝાડુ", "ɟʰˈaɽu"),
            ("દાંડી", "dˈaɳɖi"),
            ("ગોમાંસ", "ɡoːmˈãs"),
            ("અંજીર", "ˈʌɲɟiɾ"),
            ("ખાધું", "kʰˈadʰũ"),
            ("અઠ્ઠાવન", "ˈʌʈʈʰaʋən"),
            ("જ્ઞાન", "ɡnˈan"),
            ("ગાંધીનગર", "ɡˈandʰinəɡəɾ"),
            ("લાકડી", "lˈakɽi"),
            ("પાંચ", "pˈãc"),
            ("શાંતિ", "ʃˈanti"),
            ("ક્રૅશ", "kɾˈɛʃ"),
            ("ઍપ", "ˈɛp"),
            ("કૉલ", "kˈɔl"),
            ("ફિલ્ડમાં", "pʰˈilɖma\u{303}"),
            ("કલ્પના", "kˈʌlpəna"),
            ("વર્ષની", "ʋˈʌɾʂni"),
            ("રાજ્યના", "ɾˈaɟjəna"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "શૂન્ય"),
            (21, "એકવીસ"),
            (100, "સો"),
            (101, "એકસો એક"),
            (2024, "બે હજાર ચોવીસ"),
            (100000, "એક લાખ"),
            (12345678, "એક કરોડ ત્રેવીસ લાખ પિસ્તાલીસ હજાર છસો ઇઠ્યોતેર"),
            (999999999, "નવ્વાણું કરોડ નવ્વાણું લાખ નવ્વાણું હજાર નવસો નવ્વાણું"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("ટકા"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
