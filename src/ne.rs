//! Nepali (Devanagari) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Shares the Brahmic decoder (`indic.rs`) and the segment / stress code of `hi.rs`. Nepali's own:
//! * the inherent vowel is `ʌ` (written `ə` unstressed, like espeak); no vowel length in the output;
//!   `ऐ औ` are `ʌi ʌu`, `ऋ` is `ri`;
//! * `च छ ज झ` are the affricates `ts tsʰ dz dzʱ`; `श ष स` are all `s`; `व` is `w` (`b` after a nasal);
//! * the final schwa is dropped after a vowel or after a single consonant and kept after a conjunct
//!   (measured on the 2 329-word Wiktionary list: after a vowel sign 354 dropped / 66 kept, after
//!   cons+schwa 173 / 13, after a cluster 38 / 96);
//! * case markers and postpositions are written attached (`नेपालको`, `उनले`, `घरमा`, `-हरूलाई`): they
//!   are split off first, the stem loses its final schwa as a free word does (`nepalko`, not `nepaləko`)
//!   and keeps the stress; the markers are unstressed clitics;
//! * medial schwa deletion in VC_CV, right to left as in Hindi (`तरकारी tʌrkari`, `मतदान`, `सगरमाथा`),
//!   with Nepali's difference that a schwa before a word-final open CV stays (`रचना rʌtsʌna`,
//!   `जनता dzʌnʌta`, `कपडा`), where Hindi drops it (rəcnaː, jəntaː);
//! * `न्` and `ं` assimilate to the place of a following stop (`झन्डा dzʰʌɳɖa`).

use std::sync::OnceLock;

use crate::hi::{nasal_of, place, stress, Seg, K};
use crate::indic::{self, U};
use crate::lettag::{self, LetTag};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "दशमलव";
/// English letter names as spoken in ne text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈi", "sˈi", "ɖˈi", "ˈi", "ˈepʰ", "ʣˈi", "ˈeʦ", "ˈai", "ʣˈe", "kˈe", "ˈel", "ˈem", "ˈen", "ˈo", "pˈi", "kjˈu", "ˈaɾ", "ˈes", "ʈˈi", "jˈu", "wˈi", "ɖˈʌblju", "ˈeksə", "wˈai", "zˈeɖ"]);

pub fn join(_outs: &mut [Out]) {}

const NUM: indic::Indian = indic::Indian {
    ones: "शून्य एक दुई तीन चार पाँच छ सात आठ नौ \
           दश एघार बाह्र तेह्र चौध पन्ध्र सोह्र सत्र अठार उन्नाइस \
           बीस एक्काइस बाइस तेइस चौबीस पच्चीस छब्बीस सत्ताइस अठ्ठाइस उनन्तीस \
           तीस एकतीस बत्तीस तेत्तीस चौँतीस पैँतीस छत्तीस सैँतीस अठतीस उनन्चालीस \
           चालीस एकचालीस बयालीस त्रिचालीस चौवालीस पैँतालीस छयालीस सतचालीस अठचालीस उनन्चास \
           पचास एकाउन्न बाउन्न त्रिपन्न चौवन्न पचपन्न छपन्न सन्ताउन्न अन्ठाउन्न उनन्साठी \
           साठी एकसट्ठी बासट्ठी त्रिसट्ठी चौँसट्ठी पैँसट्ठी छयसट्ठी सतसट्ठी अठसट्ठी उनन्सत्तरी \
           सत्तरी एकहत्तर बहत्तर त्रिहत्तर चौहत्तर पचहत्तर छयहत्तर सतहत्तर अठहत्तर उनासी \
           असी एकासी बयासी त्रियासी चौरासी पचासी छयासी सतासी अठासी उनान्नब्बे \
           नब्बे एकानब्बे बयानब्बे त्रियानब्बे चौरानब्बे पन्चानब्बे छयानब्बे सन्तानब्बे अन्ठानब्बे उनान्सय",
    hundred: "एक_सय दुई_सय तीन_सय चार_सय पाँच_सय छ_सय सात_सय आठ_सय नौ_सय",
    hundred_rem: "एक_सय दुई_सय तीन_सय चार_सय पाँच_सय छ_सय सात_सय आठ_सय नौ_सय",
    scales: ["हजार", "लाख", "करोड", "अर्ब", "खर्ब"],
    max: 1_000_000_000_000_000,
};

/// Cardinals in the Indian system; numbers the scale words do not reach are read digit by digit.
pub fn cardinal(n: u128) -> Vec<String> {
    NUM.cardinal(n)
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "प्रतिशत",
        '$' => "डलर",
        '€' => "युरो",
        '£' => "पाउन्ड",
        '&' => "र",
        '+' => "प्लस",
        '@' => "एट",
        '°' => "डिग्री",
        '=' => "बराबर",
        '¥' => "येन",
        '₹' => "रुपैयाँ",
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
        0x1A => "t͡s", 0x1B => "t͡sʰ", 0x1C => "d͡z", 0x1D => "d͡zʰ", 0x1E => "ɲ",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "ɳ",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 | 0x29 => "n",
        0x2A => "p", 0x2B => "pʰ", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "j", 0x30 | 0x31 => "ɾ", 0x32 => "l", 0x33 | 0x34 => "ɭ", 0x35 => "w",
        0x36..=0x38 => "s", 0x39 => "h",
        _ => "",
    }
}

fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ə", 0x06 => "a", 0x07 | 0x08 => "i", 0x09 | 0x0A => "u",
        0x0B | 0x60 => "ɾi", 0x0D => "æ", 0x11 | 0x49 => "ɔ", 0x0E | 0x0F | 0x46 | 0x47 => "e",
        0x10 | 0x48 => "ʌi", 0x12 | 0x13 | 0x4A | 0x4B => "o", 0x14 => "ʌu",
        _ => "",
    }
}

/// Letter tagger trained on Google's Nepali pronunciation dictionary (CC BY 4.0, see NOTICE; tools/google_lex.py).
fn tagger() -> &'static LetTag {
    static T: OnceLock<LetTag> = OnceLock::new();
    T.get_or_init(|| LetTag::from_static(include_bytes!("../data/ne.ltag")))
}

/// One stem: the tagger's reading, or the rules for a word with a letter the tagger does not know.
fn read_stem(lw: &str) -> String {
    let w: String = lw.chars().filter(|c| !matches!(c, '\u{200C}' | '\u{200D}' | '-' | '‐' | '\'' | '·')).collect();
    let ph = if w.chars().count() < 2 { None } else { tagger().read(&w) };
    let Some(ph) = ph else { return rules(lw) };
    // a nasal sign or a nasal with virama takes the place of a following stop, as in `rules` (घंटा ɡʰʌɳʈa, रण्डी)
    let cs: Vec<char> = w.chars().collect();
    let mut s = String::new();
    for (i, p) in ph.iter().enumerate() {
        let rest = &cs[i + 1..];
        let next = match cs[i] {
            '\u{0902}' => rest.first(),
            'ङ' | 'ञ' | 'ण' | 'न' if rest.first() == Some(&'\u{094D}') => rest.get(1).filter(|c| matches!(c, 'क'..='घ' | 'ट'..='ढ')),
            _ => None,
        };
        match next {
            Some(&c @ ('क'..='घ' | 'च'..='झ' | 'ट'..='ढ' | 'त'..='ध' | 'प'..='भ')) if matches!(*p, "n" | "m" | "ŋ" | "ɳ" | "ɲ") => {
                s.push_str(nasal_of(place(c as u32 - indic::DEVA)))
            }
            _ => s.push_str(p),
        }
    }
    // क्षि is kʦʰi (दक्षिण), with the glide of क्ष only before other vowels (कक्षा)
    let s = s.replace("sʰji", "sʰi").replace("ktsji", "ktsi");
    let mut segs: Vec<Seg> = Vec::new();
    for c in lettag::doubled_aspirates(&s).chars() {
        if "aeiouə".contains(c) {
            segs.push(Seg { ph: c.to_string(), k: K::V, schwa: c == 'ə', long: false, off: 0 });
        } else if let (true, Some(l)) = (matches!(c, 'ʰ' | '\u{0303}'), segs.last_mut()) {
            l.ph.push(c);
        } else if let (true, Some(l)) = (matches!(c, 's' | 'z'), segs.last_mut().filter(|l| l.ph == if c == 's' { "t" } else { "d" })) {
            // the affricates are one segment
            l.ph.push('\u{0361}');
            l.ph.push(c);
        } else {
            segs.push(Seg { ph: c.to_string(), k: K::C, schwa: false, long: false, off: 0 });
        }
    }
    stress(&mut segs);
    segs.iter().map(|s| s.ph.as_str()).collect()
}

/// The rules alone.
fn rules(lw: &str) -> String {
    let mut u = indic::decode(lw, indic::DEVA);
    u.retain(|x| !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, keep: &Vec<bool>, j: usize| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]);
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, &keep, j)) {
        let i = n - 1;
        // a final conjunct keeps the schwa (अर्थ, अगस्त); so does ं + C
        let cluster = i >= 3 && u[i - 2] == U::Vir;
        let nasal = i >= 2 && matches!(u[i - 2], U::Anu);
        if !cluster && !nasal && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    // medial VC_CV deletion, right to left, never in the first syllable and never straight after a written
    // conjunct; a schwa whose following C V ends the word stays (रचना, जनता keep it; तरकारी, मतदान lose it)
    for i in (1..n.saturating_sub(1)).rev() {
        if u[i] != U::Inh || !keep[i] || !matches!(u[i - 1], U::C { .. }) || !(0..i).any(|j| nuc(&u, &keep, j)) {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Vir {
            continue;
        }
        let vc_cv = matches!(u.get(i + 1), Some(U::C { .. }))
            && match u.get(i + 2) {
                Some(U::V(_)) => true,
                Some(U::Inh) => keep[i + 2],
                _ => false,
            };
        let final_cv = u.get(i + 3..).unwrap_or(&[]).iter().all(|x| matches!(x, U::Anu | U::Cand | U::Vis));
        if vc_cv && !final_cv {
            keep[i] = false;
        }
    }
    let mut segs: Vec<Seg> = Vec::new();
    for i in 0..n {
        match &u[i] {
            U::C { off, nukta } => {
                let mut ph = cons(*off, *nukta).to_string();
                // geminate affricate / aspirate: first half plain, च्छ = t + tsʰ (अच्छा ʌttsʰa)
                if i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == 0x1A && (o2 == 0x1B || o2 == 0x1A) {
                            ph = "t".into();
                        } else if *off == o2 || (*off + 1 == o2 && matches!(*off, 0x15 | 0x17 | 0x1F | 0x21 | 0x24 | 0x26 | 0x2A | 0x2C)) {
                            ph = cons(*off, *nukta).trim_end_matches('ʰ').to_string();
                        }
                    }
                }
                // ज्ञ is ɡj (ज्ञान ɡjan)
                if *off == 0x1C && !*nukta && i + 2 < n && u[i + 1] == U::Vir && matches!(u[i + 2], U::C { off: 0x1E, .. }) {
                    ph = "ɡ".into();
                }
                if *off == 0x1E && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1C, nukta: false }) {
                    ph = "j".into();
                }
                // ट ठ ड after स् are dental in loans (इस्टोनिया istonija)
                if matches!(*off, 0x1F | 0x20 | 0x21) && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x38, .. }) {
                    ph = "t".into();
                }
                // व after a nasal is b (संवाद sʌmbad)
                if *off == 0x35 && i >= 1 && (matches!(u[i - 1], U::Anu) || (i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x28 | 0x2E, .. }))) {
                    ph = "b".into();
                }
                // a virama nasal takes the place of the next stop (झन्डा: ɳɖ)
                if matches!(*off, 0x28 | 0x2E | 0x19 | 0x1E | 0x23) && i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        let pl = place(o2);
                        if pl > 0 && *off != 0x2E && !matches!(o2, 0x1A..=0x1D) {
                            ph = nasal_of(pl).into();
                        }
                    }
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
                segs.push(Seg { ph: ph.to_string(), k: K::V, schwa: ph == "ə", long: false, off: 0 });
            }
            U::Anu | U::Cand => {
                let nx = u[i + 1..].iter().find(|x| !matches!(x, U::Inh));
                let pl = match nx {
                    Some(U::C { off, .. }) if u[i] == U::Anu => place(*off),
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

/// Case markers and postpositions written attached to the noun, with their own unstressed reading.
/// `बाट सँग तिर भित्र` keep their final schwa (baʈə, sə̃ɡə).
const CLITICS: &[(&str, &str)] = &[
    ("लाई", "lai"), ("बाट", "baʈə"), ("देखि", "dekʰi"), ("सम्म", "səmmə"), ("सँग", "sə̃ɡə"), ("संग", "səŋɡə"),
    ("भन्दा", "bʰənda"), ("तिर", "tiɾə"), ("भित्र", "bʰitɾə"), ("माथि", "matʰi"), ("पछि", "pət͡sʰi"),
    ("द्वारा", "dwaɾa"), ("जस्तो", "d͡zəsto"), ("जस्तै", "d͡zəstʌi"), ("हरू", "həɾu"), ("हरु", "həɾu"),
    ("को", "ko"), ("का", "ka"), ("की", "ki"), ("ले", "le"), ("मा", "ma"),
];

pub fn word(lw: &str) -> String {
    let mut stem = lw;
    let mut tail: Vec<&str> = Vec::new();
    'strip: loop {
        for (sfx, ph) in CLITICS {
            if let Some(st) = stem.strip_suffix(sfx) {
                // the stem must be a word of its own: it has a consonant or vowel and does not end in a
                // virama or a bare vowel sign of a split letter (शर्मा is not शर् + मा)
                let ok = st.chars().last().is_some_and(|c| c != '\u{094D}' && c != '\u{093C}')
                    && st.chars().any(|c| matches!(c as u32, 0x0905..=0x0939));
                if ok {
                    tail.push(ph);
                    stem = st;
                    continue 'strip;
                }
            }
        }
        break;
    }
    let mut out = read_stem(stem);
    for ph in tail.iter().rev() {
        out.push_str(ph);
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Ne)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("संयम", "sˈʌmjəm"),
            ("हँसिलो", "hˈʌ̃silo"),
            ("रचना", "ɾˈʌʦəna"),
            ("घर", "ɡʰˈʌɾ"),
            ("अर्थ", "ˈʌɾtʰə"),
            ("संवाद", "sˈʌmbad"),
            ("झन्डा", "ʣʰˈʌɳɖa"),
            ("शिकारी", "sˈikaɾi"),
            ("अच्छा", "ˈʌtʦʰa"),
            ("अगस्त", "əɡˈʌst"),
            ("नेपाल", "nˈepal"),
            ("अठ्ठाइस", "ˈʌʈʈʰais"),
            ("समय", "sˈʌməjə"),
            ("मुख्य", "mˈukʰjə"),
            ("दक्षिण", "dˈʌkʦʰiɳ"),
            ("रक्षित", "ɾˈʌkʦit"),
            ("कक्षा", "kˈʌkʦʰja"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    /// An attached case marker or postposition is split off: the stem is read as a free word (its final schwa goes,
    /// it keeps the stress) and the marker is an unstressed clitic.
    #[test]
    fn attached_markers() {
        for (w, e) in [("कलमले", "kˈʌləmle"), ("बजारहरूमा", "bˈʌʣaɾhəɾuma"), ("घरमा", "ɡʰˈʌɾma"), ("शर्मा", "sˈʌɾma")] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    /// The letter rules (used for a word with a letter the tagger does not know): medial VC_CV deletion, a schwa
    /// before a word-final open CV stays, ज्ञ is ɡj.
    #[test]
    fn letter_rules() {
        for (w, e) in [("सरकार", "sˈʌɾkaɾ"), ("मतदान", "mˈʌtdan"), ("जनता", "ʣˈʌnəta"), ("गर्छ", "ɡˈʌɾʦʰə"), ("ज्ञान", "ɡjˈan")] {
            assert_eq!(crate::fold::fold(&super::rules(w)), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "शून्य"),
            (21, "एक्काइस"),
            (100, "एक सय"),
            (101, "एक सय एक"),
            (2024, "दुई हजार चौबीस"),
            (100000, "एक लाख"),
            (12345678, "एक करोड तेइस लाख पैँतालीस हजार छ सय अठहत्तर"),
            (999999999, "उनान्सय करोड उनान्सय लाख उनान्सय हजार नौ सय उनान्सय"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("प्रतिशत"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
