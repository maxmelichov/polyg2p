//! Marathi (Devanagari) grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Shares the Brahmic decoder (`indic.rs`) and the segment / stress code of `hi.rs`. What is Marathi's own:
//! * no vowel length in the output (`ा ि ी ु ू` are `a i u`), `ऐ औ` are `əi əu`, `ऋ` is `ɾu`, `ॲ` `æ`;
//! * `च ज झ` are the affricates `ts dz` before a back vowel or a consonant and the palatals `c ɟ` before
//!   `i e y`; the gold (Wiktionary) varies by word here, so the choice is a rule, not a measurement;
//! * `ळ` is `ɭ`, `श` `ʃ`, `ष` `ʂ`, `ज्ञ` is `dnj` (ज्ञान `dnjan`);
//! * schwa deletion runs right to left: the final schwa goes, a medial one goes in VC_CV, never in the first
//!   syllable and never before a conjunct (`गणपती ɡʌɳəpti`, `करपवणे kʌɾpəʋɳeː`);
//! * `ं` is the homorganic nasal before a stop and a nasalised vowel elsewhere.

use crate::hi::{nasal_of, place, stress, Seg, K};
use crate::indic::{self, U};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "दशांश";
/// English letter names as spoken in mr text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈi", "sˈi", "ɖˈi", "ˈi", "ˈepʰ", "ɟˈi", "ˈeʦ", "ˈai", "ɟˈe", "kˈe", "ˈel", "ˈem", "ˈen", "ˈo", "pˈi", "kjˈu", "ˈaɾ", "ˈes", "ʈˈi", "jˈu", "ʋˈi", "ɖˈʌblju", "ˈeksə", "ʋˈai", "zˈeɖ"]);

pub fn join(_outs: &mut [Out]) {}

const NUM: indic::Indian = indic::Indian {
    ones: "शून्य एक दोन तीन चार पाच सहा सात आठ नऊ \
           दहा अकरा बारा तेरा चौदा पंधरा सोळा सतरा अठरा एकोणीस \
           वीस एकवीस बावीस तेवीस चोवीस पंचवीस सव्वीस सत्तावीस अठ्ठावीस एकोणतीस \
           तीस एकतीस बत्तीस तेहतीस चौतीस पस्तीस छत्तीस सदतीस अडतीस एकोणचाळीस \
           चाळीस एक्केचाळीस बेचाळीस त्रेचाळीस चव्वेचाळीस पंचेचाळीस सेहेचाळीस सत्तेचाळीस अठ्ठेचाळीस एकोणपन्नास \
           पन्नास एक्कावन्न बावन्न त्रेपन्न चौपन्न पंचावन्न छप्पन्न सत्तावन्न अठ्ठावन्न एकोणसाठ \
           साठ एकसष्ठ बासष्ठ त्रेसष्ठ चौसष्ठ पासष्ठ सहासष्ठ सदुसष्ठ अडुसष्ठ एकोणसत्तर \
           सत्तर एक्काहत्तर बाहत्तर त्र्याहत्तर चौऱ्याहत्तर पंचाहत्तर शहात्तर सत्याहत्तर अठ्ठ्याहत्तर एकोणऐंशी \
           ऐंशी एक्क्याऐंशी ब्याऐंशी त्र्याऐंशी चौऱ्याऐंशी पंच्याऐंशी शहाऐंशी सत्त्याऐंशी अठ्ठ्याऐंशी एकोणनव्वद \
           नव्वद एक्क्याण्णव ब्याण्णव त्र्याण्णव चौऱ्याण्णव पंच्याण्णव शहाण्णव सत्त्याण्णव अठ्ठ्याण्णव नव्व्याण्णव",
    hundred: "शंभर दोनशे तीनशे चारशे पाचशे सहाशे सातशे आठशे नऊशे",
    hundred_rem: "एकशे दोनशे तीनशे चारशे पाचशे सहाशे सातशे आठशे नऊशे",
    scales: ["हजार", "लाख", "कोटी", "अब्ज", "खर्व"],
    max: 1_000_000_000_000_000,
};

/// Cardinals in the Indian system; numbers the scale words do not reach are read digit by digit.
pub fn cardinal(n: u128) -> Vec<String> {
    NUM.cardinal(n)
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "टक्के",
        '$' => "डॉलर",
        '€' => "युरो",
        '£' => "पाउंड",
        '&' => "आणि",
        '+' => "प्लस",
        '@' => "अॅट",
        '°' => "अंश",
        '=' => "बरोबर",
        '¥' => "येन",
        '₹' => "रुपये",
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
        0x05 => "ə", 0x06 => "a", 0x07 | 0x08 => "i", 0x09 | 0x0A => "u",
        0x0B | 0x60 => "ɾu", 0x0D => "æ", 0x11 | 0x49 => "ɔ", 0x0E | 0x0F | 0x46 | 0x47 => "e",
        0x10 | 0x48 => "əi", 0x12 | 0x13 | 0x4A | 0x4B => "o", 0x14 => "əu",
        _ => "",
    }
}

fn front(p: &str) -> bool {
    p == "i" || p == "e" || p == "əi" || p == "æ"
}

/// न्ह म्ह ल्ह ऱ्ह व्ह are one consonant, an aspirated sonorant; र्ह is the cluster of Sanskrit words (अर्हता ʌɾʰəta).
fn aspirated(a: &U, h: &U) -> bool {
    matches!(a, U::C { off: 0x28 | 0x2E | 0x32 | 0x31 | 0x35, .. }) && matches!(h, U::C { off: 0x39, .. })
}

/// The endings -च्या (आमच्या amcja), -ल्या (आपल्या aplja) and the -ण्या- of the infinitive (करण्यास kəɾɳjas) are a palatal
/// consonant and a vowel, so the schwa before them goes as before -चा -ला -णे. The bare -ण्या and
/// -ण्यां- of nouns keep it (सारण्या, सारण्यांना), and so does कल्याण in compounds (लोककल्याण).
fn inflection(r: &[U]) -> bool {
    match r {
        [U::C { off, .. }, U::Vir, U::C { off: 0x2F, .. }, U::V(v), rest @ ..] if indic::vowel_letter(*v) == 0x06 => match off {
            0x1A => true,
            0x32 => !matches!(rest, [U::C { off: 0x23, .. }, ..]),
            0x23 => !rest.is_empty() && rest[0] != U::Anu,
            _ => false,
        },
        _ => false,
    }
}

/// Nouns whose own stem ends in -ण्य or -ल्य keep its schwa in every case form, like the bare word (अरण्य, अरण्यात əɾəɳjat).
/// लावण्य is not here: लावण्यात is nearly always the infinitive of लावणे.
const Y_STEMS: [&str; 12] =
    ["पुतण्य", "चांदण्य", "अरण्य", "अभयारण्य", "दंडकारण्य", "अहल्य", "कौशल्य", "कैवल्य", "मांगल्य", "प्राबल्य", "दौर्बल्य", "वैफल्य"];

/// `head` is the word up to the य of -ण्या or -ल्या.
fn y_stem(head: &[U]) -> bool {
    Y_STEMS.iter().any(|s| {
        let mut p = indic::decode(s, indic::DEVA);
        p.pop(); // the schwa of the य
        head.ends_with(&p)
    })
}

/// The ां of the plural before an ending is n: त्यांना tjanna, लोकांनी lokanni, वर्षांहून ʋəɾʂanhun, देशांमध्ये deʃanmədʰje.
fn plural_oblique(lw: &str) -> bool {
    lw.rsplit_once("ां").is_some_and(|(stem, e)| {
        !stem.is_empty()
            && (["ना", "नी", "नो"].contains(&e)
                || ["नाही", "नाच", "नीही", "नीच", "वर", "हून", "शी", "सह", "मध", "साठी", "सारख", "समोर", "सोबत", "शिवाय", "विषयी", "विरुद्ध"]
                    .iter().any(|b| e.starts_with(b)))
    })
}

pub fn word(lw: &str) -> String {
    let mut u = indic::decode(lw, indic::DEVA);
    u.retain(|x| !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, keep: &Vec<bool>, j: usize| matches!(u[j], U::V(_)) || (u[j] == U::Inh && keep[j]);
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, &keep, j)) {
        // a final consonant cluster (written or ं + C) keeps the schwa: अंग əŋɡə, अंत əntə, चैतन्य, अधर्म
        let i = n - 1;
        let cluster = i >= 3 && u[i - 2] == U::Vir;
        let nasal = i >= 2 && matches!(u[i - 2], U::Anu);
        if !cluster && !nasal && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    // the adverbs in -पणे (पूर्णपणे, मोठेपणे) do the same, but not the infinitives of short stems in प (करपणे, संतापणे)
    let adverb = lw.strip_suffix("पणे").is_some_and(|stem| stem.ends_with('े') || stem.chars().filter(|c| matches!(c, 'क'..='ह')).count() >= 3);
    let pana = n > 6 && (adverb || ["पणा", "पती"].iter().any(|e| lw.ends_with(e)));
    for i in (1..n).rev() {
        if u[i] != U::Inh || !keep[i] || i == n - 1 {
            continue;
        }
        if !(0..i).any(|j| nuc(&u, &keep, j)) || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Vir && !(i >= 3 && aspirated(&u[i - 3], &u[i - 1])) {
            continue; // after a cluster, written or nasal + consonant, the schwa stays (अश्वमेध, आत्मघात, मांडणे maɳɖəɳe)
        }
        // -पणा makes nouns of any word: its own schwa stays, the stem's goes (दमटपणा dəməʈpəɳa, कमीपणा)
        if pana && i + 3 == n {
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
        if inflection(&u[i + 1..]) && !y_stem(&u[..i + 4]) {
            keep[i] = false;
        }
    }
    let plural_at = plural_oblique(lw).then(|| u.iter().rposition(|x| *x == U::Anu)).flatten();
    // the vowel after each consonant decides the affricate
    let mut segs: Vec<Seg> = Vec::new();
    for i in 0..n {
        match &u[i] {
            U::C { off, nukta } => {
                let mut ph = cons(*off, *nukta).to_string();
                // sonorant + ह is an aspirated sonorant (आम्ही amʰi, उन्हाळा unʰaɭa)
                if *off == 0x39 && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x28 | 0x2E | 0x32 | 0x30 | 0x31 | 0x35, .. }) {
                    if let Some(l) = segs.last_mut() {
                        l.ph.push('ʰ');
                    }
                    continue;
                }
                if matches!(*off, 0x1A..=0x1D) && !*nukta {
                    let nxt = u[i + 1..].iter().find(|x| matches!(x, U::V(_) | U::Inh | U::C { .. }));
                    let fr = match nxt {
                        Some(U::V(v)) => front(vowel(*v)),
                        // त्यांच्या tjancja, राज्य ɾaɟjə
                        Some(U::C { off: 0x2F, .. }) => u[i + 1] == U::Vir,
                        _ => false,
                    };
                    if !fr {
                        ph = match *off { 0x1A => "t͡s", 0x1B => "t͡sʰ", 0x1C => "d͡z", _ => "d͡zʱ" }.into();
                        ph = ph.replace('ʱ', "ʰ");
                    }
                }
                if *off == 0x1E && i >= 2 && u[i - 1] == U::Vir && matches!(u[i - 2], U::C { off: 0x1C, .. }) {
                    // ज्ञान dnjan
                    ph = "nj".into();
                    if let Some(j) = segs.last_mut() {
                        j.ph = "d".into();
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
                let oblique = u[i] == U::Anu && plural_at == Some(i);
                let pl = match nx {
                    _ if oblique => 4,
                    Some(U::C { off, .. }) if u[i] == U::Anu => place(*off),
                    _ => 0,
                };
                // before र व श ष स ह the anusvara is a nasalised u-glide (संस्कार sə̃uskaɾ, सिंह sĩuhə, मांस mãusə), before य an
                // i-glide (संयम sə̃ijəm); before ल it is l
                let glide = match nx {
                    _ if oblique => "",
                    Some(U::C { off: 0x30 | 0x35..=0x39, .. }) if u[i] == U::Anu => "u",
                    Some(U::C { off: 0x2F, .. }) if u[i] == U::Anu => "i",
                    _ => "",
                };
                if let (false, Some(last)) = (glide.is_empty(), segs.last_mut().filter(|l| l.k == K::V)) {
                    last.ph = format!("{}\u{0303}{glide}", last.ph);
                } else if pl > 0 {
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
    // a doubled aspirate is a plain stop + the aspirate: ठ्ठ ʈʈʰ, ख्ख kkʰ (पुठ्ठा, अठ्ठावीस, अख्खा)
    for k in 1..segs.len() {
        if segs[k].k == K::C && segs[k - 1].k == K::C && segs[k].ph == segs[k - 1].ph && segs[k].ph.ends_with('ʰ') {
            segs[k - 1].ph.pop();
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
        G2p::new(None).phonemize(t, Lang::Mr)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("कँवल", "kˈʌ̃ʋəl"),
            ("संयम", "sˈʌ̃ijəm"),
            ("अजब", "ˈʌʣəb"),
            ("ज्ञान", "dnjˈan"),
            ("गणपती", "ɡˈʌɳpəti"),
            ("करपवणे", "kəɾpˈʌʋɳe"),
            ("काच", "kˈaʦ"),
            ("चिडणे", "cˈiɖɳe"),
            ("उन्हाळा", "ˈunʰaɭa"),
            ("अंग", "ˈʌŋɡə"),
            ("आम्ही", "ˈamʰi"),
            ("संस्कार", "sˈʌ̃uskaɾ"),
            ("सिंह", "sˈĩuhə"),
            ("दमटपणा", "dəmˈʌʈpəɳa"),
            ("करपणे", "kəɾˈʌpɳe"),
            ("पूर्णपणे", "pˈuɾɳəpəɳe"),
            ("पुठ्ठा", "pˈuʈʈʰa"),
            ("अख्खा", "ˈʌkkʰa"),
            ("आपल्या", "ˈaplja"),
            ("तुमच्याकडे", "tumcjˈakɖe"),
            ("राज्य", "ɾˈaɟjə"),
            ("करण्यासाठी", "kˈʌɾɳjasaʈʰi"),
            ("पुतण्या", "putˈʌɳja"),
            ("पुतण्याला", "putˈʌɳjala"),
            ("अरण्यात", "əɾˈʌɳjat"),
            ("अभयारण्यातल्या", "əbʰjaɾəɳjˈatlja"),
            ("कौशल्याने", "kəuʃˈʌljane"),
            ("लोककल्याण", "lokkˈʌljaɳ"),
            ("अर्हता", "ˈʌɾʰəta"),
            ("तऱ्हेने", "tˈʌɾʰene"),
            ("दरम्यान", "dəɾˈʌmjan"),
            ("नव्हते", "nˈʌʋʰte"),
            ("म्हणणे", "mʰˈʌɳɳe"),
            ("त्यांना", "tjˈanna"),
            ("लोकांनी", "lokˈanni"),
            ("वर्षांहून", "ʋəɾʂˈanhun"),
            ("लोकांवरही", "lokanʋˈʌɾhi"),
            ("लोकांशीही", "lokˈanʃihi"),
            ("लोकांसमोर", "lokˈansmoɾ"),
            ("लोकांशिवाय", "lokˈanʃiʋaj"),
            ("मांस", "mˈa\u{0303}usə"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "शून्य"),
            (21, "एकवीस"),
            (100, "शंभर"),
            (101, "एकशे एक"),
            (2024, "दोन हजार चोवीस"),
            (100000, "एक लाख"),
            (12345678, "एक कोटी तेवीस लाख पंचेचाळीस हजार सहाशे अठ्ठ्याहत्तर"),
            (999999999, "नव्व्याण्णव कोटी नव्व्याण्णव लाख नव्व्याण्णव हजार नऊशे नव्व्याण्णव"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("टक्के"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
