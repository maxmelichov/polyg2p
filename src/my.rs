//! Burmese grapheme-to-phoneme: spoken standard Burmese (Yangon).
//!
//! The script gives the syllables; what it does not give is where a word begins, which first syllables are reduced
//! (တစ် tə-, ဘုရား pʰəja), and which consonants are voiced inside a word. Steps: `prenormalize` repairs the typing
//! variants (and Zawgyi), and splits the text into words with `data/my_words.txt`; `word` reads the syllables, with
//! `IRREGULAR` for the words written in another way than they are read; close juncture voices a plain or aspirated
//! consonant after an open or nasal syllable, not after a stop (ʔ); `join` does the same across a compound.
//!
//! Notation: the tone after the syllable in Chao letters: low ˨, high ˥, creaky ˥˧ with a creaky vowel (a̰); a syllable
//! closed by ʔ and a reduced one (ə) have none. ɴ is the final nasal, which nasalizes the vowel; n̥ m̥ ŋ̊ ɲ̥ l̥ are voiceless.
//!
//! Sources: https://en.wikipedia.org/wiki/Burmese_language#Phonology and Burmese_alphabet for the values and the sandhi;
//! Zawgyi code points after Google's myanmar-tools (Apache-2.0); word list: tools/my_words.py and NOTICE.
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ဒသမ";
pub const LETTERS: Option<&[&str; 26]> = None;

/// How a syllable ends.
#[derive(Clone, Copy, PartialEq, Debug)]
enum End {
    Open,
    Nasal,
    Stop,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tone {
    Low,
    High,
    Creaky,
    /// checked syllable: the glottal stop is the tone
    Checked,
    /// reduced syllable (ə)
    None,
}

#[derive(Clone, Debug)]
struct Syl {
    /// the letters of the syllable
    src: String,
    base: char,
    ini: String,
    w: bool,
    v: &'static str,
    end: End,
    tone: Tone,
    /// a bare consonant letter: inherent vowel, ə or a̰
    bare: bool,
    /// read from `IRREGULAR`: no rule changes it
    fixed: bool,
    /// final consonants of loans, read as written (ဘေ့စ် bḛs)
    extra: &'static str,
}

fn is_cons(c: char) -> bool {
    matches!(c as u32, 0x1000..=0x1021 | 0x103F)
}

fn is_indep(c: char) -> bool {
    matches!(c as u32, 0x1023..=0x1027 | 0x1029 | 0x102A | 0x104C..=0x104F)
}

const ASAT: char = '\u{103A}';
const VIRAMA: char = '\u{1039}';
const DOT: char = '\u{1037}';
const VISARGA: char = '\u{1038}';
const ANUSVARA: char = '\u{1036}';

/// Splits a word into written syllables: a new one starts at every consonant that is not a coda
/// (no asat, not the upper letter of a stack) and at every independent vowel.
fn split(w: &[char]) -> Vec<(usize, usize)> {
    let mut starts: Vec<usize> = Vec::new();
    for i in 0..w.len() {
        let c = w[i];
        let s = if is_cons(c) {
            // coda: followed by asat (a dot may stand between), or by the virama of a stack
            let mut k = i + 1;
            if w.get(k) == Some(&DOT) {
                k += 1;
            }
            let coda = i > 0 && (w.get(k) == Some(&ASAT) && !matches!(w.get(k + 1), Some('\u{103B}'..='\u{103E}')) || w.get(i + 1) == Some(&VIRAMA));
            !coda && !(i > 0 && w[i - 1] == VIRAMA && i < 2)
        } else {
            is_indep(c)
        };
        if s || i == 0 {
            starts.push(i);
        }
    }
    let n = starts.len();
    (0..n).map(|k| (starts[k], if k + 1 < n { starts[k + 1] } else { w.len() })).collect()
}

/// Onset of a consonant letter with its medials ya, ra and ha.
fn onset(c: char, y: bool, r: bool, h: bool) -> &'static str {
    let g = y || r;
    match c {
        'က' if g => "tɕ",
        'က' => "k",
        'ခ' if g => "tɕʰ",
        'ခ' => "kʰ",
        'ဂ' | 'ဃ' if g => "dʑ",
        'ဂ' | 'ဃ' => "ɡ",
        'င' if g && h => "ɲ\u{30A}",
        'င' if g => "ɲ",
        'င' if h => "ŋ\u{30A}",
        'င' => "ŋ",
        'စ' => "s",
        'ဆ' => "sʰ",
        'ဇ' | 'ဈ' => "z",
        'ဉ' | 'ည' if h => "ɲ\u{30A}",
        'ဉ' | 'ည' => "ɲ",
        'တ' | 'ဋ' if g => "tj",
        'တ' | 'ဋ' => "t",
        'ထ' | 'ဌ' => "tʰ",
        'ဒ' | 'ဓ' | 'ဍ' | 'ဎ' if g => "dj",
        'ဒ' | 'ဓ' | 'ဍ' | 'ဎ' => "d",
        'န' | 'ဏ' if h => "n\u{325}",
        'န' | 'ဏ' => "n",
        'ပ' if g => "pj",
        'ပ' => "p",
        'ဖ' if g => "pʰj",
        'ဖ' => "pʰ",
        'ဗ' | 'ဘ' if g => "bj",
        'ဗ' | 'ဘ' => "b",
        'မ' if g && h => "m\u{325}j",
        'မ' if g => "mj",
        'မ' if h => "m\u{325}",
        'မ' => "m",
        'ယ' | 'ရ' if h => "ʃ",
        'ယ' | 'ရ' => "j",
        'လ' | 'ဠ' if h && g => "ʃ",
        'လ' | 'ဠ' if h => "l\u{325}",
        'လ' | 'ဠ' if g => "lj",
        'လ' | 'ဠ' => "l",
        'ဝ' if h => "ʍ",
        'ဝ' => "w",
        'သ' | 'ဿ' if h => "ʃ",
        'သ' | 'ဿ' if y => "ʃ",
        'သ' | 'ဿ' if r => "θj",
        'သ' | 'ဿ' => "θ",
        'ဟ' => "h",
        _ => "ʔ",
    }
}

fn has_any(v: &str, set: &str) -> bool {
    v.chars().any(|c| set.contains(c))
}

/// One written syllable to phones. `extra` receives the onset of a second syllable for ဿ.
fn syllable(s: &[char]) -> Vec<Syl> {
    let src: String = s.iter().collect();
    let mk = |ini: &str, w: bool, v: &'static str, end: End, tone: Tone| Syl { src: src.clone(), base: s[0], ini: ini.to_string(), w, v, end, tone, bare: false, fixed: false, extra: "" };
    match s[0] {
        '\u{104C}' => return vec![mk("n\u{325}", false, "aɪ", End::Stop, Tone::Checked)],
        '\u{104D}' => return vec![mk("j", true, "e", End::Open, Tone::Creaky)],
        '\u{104E}' => return vec![mk("l", false, "ə", End::Open, Tone::None), mk("ɡ", false, "aʊ", End::Nasal, Tone::High)],
        '\u{104F}' => return vec![mk("ʔ", false, "i", End::Open, Tone::Creaky)],
        _ => {}
    }
    let mut i = 1;
    let (mut y, mut r, mut w, mut h) = (false, false, false, false);
    let mut v = String::new();
    match s[0] {
        'ဣ' => v.push('ိ'),
        'ဤ' => v.push('ီ'),
        'ဥ' => v.push('ု'),
        'ဦ' => v.push('ူ'),
        'ဧ' => v.push('ေ'),
        'ဩ' => v.push_str("ော"),
        'ဪ' => v.push_str("ောA"),
        _ => {}
    }
    let mut coda: Option<char> = None;
    let mut extra = "";
    let mut asat = false;
    let (mut dot, mut vis, mut anu) = (false, false, false);
    while i < s.len() {
        let c = s[i];
        match c {
            '\u{103B}' => y = true,
            '\u{103C}' => r = true,
            '\u{103D}' => w = true,
            '\u{103E}' => h = true,
            '\u{102B}' | '\u{102C}' => v.push('ာ'),
            '\u{102D}'..='\u{1032}' => v.push(c),
            ANUSVARA => anu = true,
            DOT => dot = true,
            VISARGA => vis = true,
            ASAT => asat = true,
            VIRAMA => {}
            // the first coda letter makes the rhyme; a second one, or one after a vowel that takes no such coda, is a
            // loan's own final (ရပ်စ် ɹaʔs, ဘေ့စ် bḛs, ဘယ်လ် bɛl) and is read; the လ် of ဗိုလ် is silent
            c if is_cons(c) => {
                let full = coda.is_some() || asat || dot || vis;
                let shut = has_any(&v, "ေဲ") || v.contains('ိ') && v.contains('ု');
                extra = match c {
                    'စ' if full || shut => "s",
                    'လ' if full || matches!(v.as_str(), "ာ" | "ီ" | "ေ") => "l",
                    'ရ' if full && s.get(i + 1) == Some(&'\u{103E}') || full && s.get(i + 2) == Some(&'\u{103E}') => "ʃ",
                    'ဇ' if full || matches!(v.as_str(), "ိ" | "ီ" | "ူ") => "z",
                    'ဒ' if full => "d",
                    'ဖ' if full => "f",
                    _ => {
                        if coda.is_none() {
                            coda = Some(c);
                        }
                        extra
                    }
                };
            }
            _ => {}
        }
        i += 1;
    }
    // သြ with ော is the letter ဩ
    let ini = if s[0] == 'သ' && r && v.starts_with('ေ') { "ʔ" } else { onset(s[0], y, r, h) };
    let tone = |t: Tone| if dot { Tone::Creaky } else if vis { Tone::High } else { t };
    let has = |c: char| v.contains(c);
    let bare = v.is_empty() && coda.is_none() && !anu && !asat;
    let wv = w || s[0] == 'ဝ';
    let mut medial_w = w && s[0] != 'ဝ';
    let nas = |c: char| matches!(c, 'န' | 'မ' | 'ဏ');
    let stop = |c: char| matches!(c, 'တ' | 'ပ' | 'ဋ' | 'ဌ' | 'ထ' | 'ဒ' | 'ဓ' | 'ဍ' | 'ဎ' | 'ဗ' | 'ဘ' | 'ဖ' | 'သ' | 'ဿ');
    let (vv, end, t): (&'static str, End, Tone) = if anu || coda.is_some_and(nas) {
        let q = if has('ိ') && has('ု') { "aɪ" } else if has('ိ') || has('ီ') { "eɪ" } else if has('ု') || has('ူ') { "oʊ" } else if has('ေ') && has('ာ') { "aʊ" } else if has('ေ') { "eɪ" } else if wv && !has('ာ') {
            medial_w = false;
            "ʊ"
        } else { "a" };
        (q, End::Nasal, tone(Tone::Low))
    } else if let Some(c) = coda.filter(|c| matches!(c, 'င' | 'ဉ')) {
        let q = if c == 'ဉ' && has('ု') { "oʊ" } else if has('ိ') { "aɪ" } else if has('ေ') && has('ာ') { "aʊ" } else { "ɪ" };
        (q, End::Nasal, tone(Tone::Low))
    } else if coda == Some('ည') {
        ("i", End::Open, tone(Tone::Low))
    } else if let Some(c) = coda.filter(|c| matches!(c, 'က' | 'ခ' | 'ဂ' | 'ဃ')) {
        let _ = c;
        let q = if has('ိ') && has('ု') { "aɪ" } else if has('ေ') && has('ာ') { "aʊ" } else if has('ိ') { "eɪ" } else if has('ု') { "oʊ" } else { "ɛ" };
        (q, End::Stop, Tone::Checked)
    } else if coda.is_some_and(|c| matches!(c, 'စ' | 'ဆ' | 'ဇ' | 'ဈ')) && !has('ိ') && !has('ု') {
        ("ɪ", End::Stop, Tone::Checked)
    } else if coda.is_some_and(|c| stop(c) || matches!(c, 'စ' | 'ဇ')) && !(has('ိ') && has('ု')) && !(has('ေ') && has('ာ')) {
        let q = if has('ိ') || has('ီ') { "eɪ" } else if has('ု') || has('ူ') { "oʊ" } else if has('ေ') { "ɪ" } else if wv && !has('ာ') {
            medial_w = false;
            "ʊ"
        } else { "a" };
        (q, End::Stop, Tone::Checked)
    } else {
        // open syllables; ယ် is ɛ, a written coda that is not read (လ် ရ် ဟ် သ် after a full vowel) is silent
        let (q, d) = if coda == Some('ယ') && !(has('ိ') && has('ု')) { ("ɛ", Tone::Low) } else if has('ိ') && has('ု') { ("o", Tone::Low) } else if has('ိ') { ("i", Tone::Creaky) } else if has('ီ') { ("i", Tone::Low) } else if has('ု') { ("u", Tone::Creaky) } else if has('ူ') { ("u", Tone::Low) } else if has('ဲ') { ("ɛ", Tone::High) } else if has('ေ') && has('ာ') {
            ("ɔ", if asat && coda.is_none() || v.ends_with('A') { Tone::Low } else { Tone::High })
        } else if has('ေ') { ("e", Tone::Low) } else if has('ာ') { ("a", Tone::Low) } else { ("a", Tone::Creaky) };
        (q, End::Open, tone(d))
    };
    // m and labials lose the palatal glide before w (မြွေ mwè)
    let mut ini = ini.to_string();
    if medial_w && ini == "mj" {
        ini = "m".into();
    }
    // p b m before the palatal finals keep the glide of the old spelling: ပစ် pjɪʔ, ပဉ္စ pjɪɴsa̰, မဉ္ဇူ mjɪɴzu
    if (coda == Some('ဉ') && matches!(ini.as_str(), "p" | "m") || coda == Some('စ') && ini == "p") && v.is_empty() {
        ini.push('j');
    }
    vec![Syl { src: src.clone(), base: s[0], ini, w: medial_w, v: vv, end, tone: t, bare, fixed: false, extra }]
}

fn render(s: &Syl, out: &mut String) {
    out.push_str(&s.ini);
    if s.w {
        out.push('w');
    }
    let mut it = s.v.chars();
    if let Some(c) = it.next() {
        out.push(c);
        if s.tone == Tone::Creaky {
            out.push('\u{330}');
        }
    }
    out.extend(it);
    match s.end {
        End::Nasal => out.push('ɴ'),
        End::Stop => out.push('ʔ'),
        End::Open => {}
    }
    let extra = s.extra;
    out.push_str(match s.tone {
        Tone::Low => "˨",
        Tone::High => "˥",
        Tone::Creaky => "˥˧",
        Tone::Checked | Tone::None => "",
    });
    out.push_str(extra);
}

fn syllables(w: &str) -> Vec<Syl> {
    let cs: Vec<char> = w.chars().filter(|&c| c as u32 >= 0x1000 && c as u32 <= 0x109F).collect();
    let mut v: Vec<Syl> = Vec::new();
    for (a, b) in split(&cs) {
        if cs[a] == 'ဿ' {
            if let Some(p) = v.last_mut().filter(|p| p.end == End::Open) {
                let (q, _) = match p.v { "i" => ("eɪ", 0), "u" => ("oʊ", 0), _ => ("a", 0) };
                p.v = q;
                p.end = End::Stop;
                p.tone = Tone::Checked;
                p.bare = false;
            }
        }
        v.extend(syllable(&cs[a..b]));
    }
    v
}

/// Morphemes whose first consonant is voiced after an open or nasal syllable: nouns and particles that are regularly the
/// second member of a close compound. Loans, Pali words and verbs in a verb series keep the written consonant, and
/// nothing is voiced after a glottal stop, after the prefix အ or after the negation မ.
const VOICING: &str = "
ကြီး တော် စား သား ကား စာ သူ သီး ပါး စု တင်း တိုက် ဆီ ပင် ချက် ထောင် ပွဲ ဖြူ ပေါင်း ကောင်း ပန်း ချုပ် ခဲ စက် စိမ်း တောင်
တိုင် တန်း ခန်း စုံ ခြင်း စပ် ပေါက် တိုး ပိုင် ခါး ဆွဲ ပုံ ပြား ပို့ ပြင် စဉ် ပတ် ခေါင်း ကောင် ပဲ တို့ ကျင် ထောက် တော့ ဆိပ် ကြမ်း ကွင်း
ဆေး ကုန် ပိုး တမ်း ဆံ ခြား ပေါင် ခွက် ကျောင်း ခြောက် ကြော် ချမ်း ပွင့် စည်း တပ် တုတ် ကွယ် ကံ စည် ထုပ် ပြီ ပွား ကြိုး ခင်း ခေါင်
ထီး ပွန်း သိုလ် ကျား စိုက် ခြစ် ပျံ ပါတ် စွန် ပြေ ချောင်း ဖူး ကျောက် ကြောင်း ကောက် ထူး ဆောင် ခွဲ ဆိုင် တွင်း သည်
တယ် တဲ့ ဖို ဖို့ ဆိတ် ဆူး ခွံ ချောင် ချိုင့် ကြား ကွက် ခွေး ချေး တံတား တိုင်း ကျွန်း ကျူး ခုံ တွဲ စိုး တံ ပုံး ချို ကြို စောင်း ခွင် ပြာ ခြေ
";

/// Frequent words (also inside compounds) that are not read as written: spelling, then the reading with one item per
/// written syllable, the tones as accents (à low, á high, a̰ creaky). Hand-written; the usual cases are first
/// syllables reduced to ə, voicing that no rule gives, and historical spellings.
const IRREGULAR: &str = "
ရန်ကုန် jàɴ ɡòʊɴ
ဘုရား pʰə já
ဖုရား pʰə já
မိဖုရား mḭ bə já
လက်ဖက် lə pʰɛʔ
လက်ဘက် lə pʰɛʔ
ငါးပိ ŋə pḭ
ငါးမန်း ŋə mán
ငါးရှဉ့် ŋə ʃɪ̰ɴ
ငါးခူ ŋə kʰù
ငါးရံ့ ŋə ja̰ɴ
ငါးခြောက် ŋə tɕʰaʊʔ
ဖိနပ် pʰə naʔ
သေနတ် θə naʔ
ခင်ဗျား kʰə mjá
ခင်ဗျာ kʰə mjà
ကျွန်တော် tɕə nɔ̀
ကျွန်မ tɕə ma̰
ယောက်ျား jaʊʔ tɕá
ယောက်ကျား jaʊʔ tɕá
ကုလား kə lá
ကုလားထိုင် kə lə tʰàɪɴ
ကုတင် ɡə dɪ̀ɴ
ကုမ္ပဏီ kòʊɴ pə nì
စကား zə ɡá
ချိုင်း dʑáɪɴ
တောကြောင် tɔ́ dʑàʊɴ
စကားပြော zə ɡə bjɔ́
ကစား ɡə zá
သတိ ðə dḭ
သတင်း ðə dɪ́ɴ
သဘော ðə bɔ́
သဘာဝ θə bà wa̰
စပါး zə bá
တရုတ် tə joʊʔ
အစ်ကို ʔə kò
အစ်မ ʔə ma̰
ညီအစ်ကို ɲì ʔə kò
ဘယ်သူ bə ðù
ဘယ်လောက် bə laʊʔ
ပုဂံ bə ɡàɴ
ပုလင်း pə lɪ́ɴ
ပုလဲ pə lɛ́
ပုတီး bə dí
ပုဆိုး pə sʰó
ပုခက် pə kʰɛʔ
ပုစွန် bə zʊ̀ɴ
ပုဇွန် bə zʊ̀ɴ
ပုရွက် pə jwɛʔ
ပုဝါ pə wà
ပုခုံး pə kʰóʊɴ
ပုရစ် pə jɪʔ
ပုဂ္ဂလိက poʊʔ ɡə lḭ ka̰
ကမ္ဘာ ɡə bà
သင်္ဘော θɪ́ɴ bɔ́
သင်္ကြန် θɪ́ɴ dʑàɴ
သင်္ကန်း θɪ́ɴ ɡáɴ
အင်္ကျီ ʔɪ́ɴ dʑì
အင်္ဂလိပ် ʔɪ́ɴ ɡə leɪʔ
အင်္ဂလန် ʔɪ́ɴ ɡə làɴ
အင်္ဂါ ʔɪ̀ɴ ɡà
စားပွဲ zə bwɛ́
စားဖို zə bò
သားရေ θə jè
သားရဲ θə jɛ́
နွားမ nə ma̰
ပါးစပ် bə zaʔ
ဓားမ də ma̰
ဓားပြ də mja̰
ဓားစာခံ də zà ɡàɴ
ဆံပင် zə bɪ̀ɴ
ဆံထုံး zə dóʊɴ
ပန်းကန် bə ɡàɴ
ပန်းချီ bə dʑì
ပန်းပု bə bṵ
ပန်းတိမ် bə dèɪɴ
ပန်းရံ bə jàɴ
သူကြီး ðə dʑí
သူငယ် θə ŋɛ̀
သူခိုး θə kʰó
သူဌေး θə tʰé
သူတောင်းစား ðə dáʊɴ zá
သူရဲ θə jɛ́
သူရဲကောင်း θə jɛ́ ɡáʊɴ
သူပုန် ðə bòʊɴ
ပညာ pjɪ̀ɴ ɲà
ပစ္စည်း pjɪʔ sí
ပဉ္စ pjɪ̀ɴ sa̰
ပြဿနာ pjaʔ θə nà
မျက်နှာ mjɛʔ n̥à
နားရွက် nə jwɛʔ
နားထောင် ná tʰàʊɴ
နားထင် nə tʰɪ̀ɴ
လူကြီး lù dʑí
ခုနစ် kʰʊ̀ɴ n̥ɪʔ
ခုနှစ် kʰʊ̀ɴ n̥ɪʔ
သောကြာ θaʊʔ tɕà
ကြာသပတေး tɕà ðə bə dé
တနင်္ဂနွေ tə nɪ́ɴ ɡə nwè
တနင်္လာ tə nɪ́ɴ là
ဥပဒေ ʔṵ bə dè
မင်္ဂလာ mɪ̀ɴ ɡə là
မန္တလေး máɴ də lé
မနက်ဖြန် mə nɛʔ pʰjàɴ
ကတော် ɡə dɔ̀
မြို့တော် mjo̰ dɔ̀
ရွှေတိဂုံ ʃwè də ɡòʊɴ
တက္ကသိုလ် tɛʔ kə θò
ဥယျာဉ် ʔṵ jìɴ
ဥက္ကဋ္ဌ ʔoʊʔ kə tʰa̰
ဗိသုကာ bḭ θə kà
လေယာဉ် lè jɪ̀ɴ
သန်းခေါင် ðə ɡàʊɴ
စံပယ် zə bɛ̀
ဘီလူး bə lú
ဥပမာ ʔṵ pə mà
ကလေး kə lé
ခလေး kʰə lé
ကိရိယာ kə ɹḭ jà
ပြတင်း bə dɪ́ɴ
ဂျပန် dʑə pàɴ
ပြဒါး bə dá
နာရီ nà jì
ဘယ်နှ bɛ̀ n̥ə
ကျွန်နုပ် tɕə noʊʔ
မိနစ် mḭ nɪʔ
ရသည် ja̰ ðì
ရတယ် ja̰ dɛ̀
ရရှိ ja̰ ʃḭ
ရယူ ja̰ jù
ရအောင် ja̰ ʔàʊɴ
ရလဒ် ja̰ laʔ
ဒေသ dè θa̰
ဒေသနာ dè θə nà
ဒေသစာရီ dè ðə zà jì
ပဒေသရာဇ် bə dè θə ɹɪʔ
ဟတ်ဇ် haʔ
တယ်ရာဘိုက် tɛ̀ ɹà baɪʔ
အာရှ ʔà ʃa̰
အာဖရိက ʔà pʰə ɹḭ ka̰
အမေရိက ʔə mè ɹḭ ka̰
အမေရိကန် ʔə mè ɹḭ kàɴ
";

fn irregular() -> &'static std::collections::HashMap<&'static str, Vec<Syl>> {
    static S: std::sync::OnceLock<std::collections::HashMap<&'static str, Vec<Syl>>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        IRREGULAR
            .lines()
            .filter_map(|l| l.split_once(' '))
            .map(|(w, r)| (w, r.split(' ').map(reading).collect()))
            .collect()
    })
}

/// One syllable of a reading written with accents.
fn reading(r: &str) -> Syl {
    use unicode_normalization::UnicodeNormalization;
    let cs: Vec<char> = r.nfd().collect();
    let k = cs.iter().position(|c| "aeiouəɛɔɪʊ".contains(*c)).unwrap_or(cs.len());
    let mut tone = Tone::None;
    let mut v = String::new();
    let mut end = End::Open;
    for &c in &cs[k..] {
        match c {
            '\u{300}' => tone = Tone::Low,
            '\u{301}' => tone = Tone::High,
            '\u{330}' => tone = Tone::Creaky,
            'ɴ' | 'n' => end = End::Nasal,
            'ʔ' => (end, tone) = (End::Stop, Tone::Checked),
            c => v.push(c),
        }
    }
    let v = ["a", "e", "i", "o", "u", "ə", "ɛ", "ɔ", "ɪ", "ʊ", "aɪ", "aʊ", "eɪ", "oʊ"].into_iter().find(|x| *x == v).unwrap_or("a");
    Syl { src: String::new(), base: ' ', ini: cs[..k].iter().collect(), w: false, v, end, tone, bare: false, fixed: true, extra: "" }
}

/// Units and classifiers after a number.
const CLASSIFIER: &str = "ဆယ် ဆယ့် ရာ ရာ့ ထောင် ထောင့် သောင်း သိန်း သန်း ကု ယောက် ခု ကောင် ပါး လုံး စင်း ချောင်း ချပ် ရွက် ကြိမ် လ ပတ် ရက် နာ မိ နေ့ ခါ ဦး မျိုး စု တန် ထပ် ဖက် အုပ် စောင် ဆောင် ခန်း ခြမ်း ဆင့် ဆ ကြိုး လမ်း ထည် ရံ ရန် ကွက် တွဲ";

fn voicing() -> &'static std::collections::HashSet<&'static str> {
    static S: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| VOICING.split_whitespace().collect())
}

fn voiced(ini: &str) -> Option<&'static str> {
    Some(match ini {
        "k" | "kʰ" => "ɡ",
        "tɕ" | "tɕʰ" => "dʑ",
        "s" | "sʰ" => "z",
        "t" | "tʰ" => "d",
        "tj" => "dj",
        "p" | "pʰ" => "b",
        "pj" | "pʰj" => "bj",
        "θ" => "ð",
        "θj" => "ðj",
        _ => return None,
    })
}

fn plain_stop(c: char) -> bool {
    matches!(c, 'က' | 'စ' | 'တ' | 'ပ')
}

/// ည် after its onset: i, e or ɛ (spelling does not tell; the common value of each syllable).
fn nya_rhyme(s: &str) -> Option<&'static str> {
    Some(match s {
        "ရည်" | "ရှည်" | "ရှည့်" | "ပြည့်" | "ဖြည့်" | "ဖြည်" | "ဖြည်း" | "ပည့်" => "e",
        "လည်" | "လည့်" | "လည်း" | "သည်း" | "မည်း" | "ထည်" | "ထည့်" | "ထည်း" | "ဧည့်" | "ဆည်" | "ဆည့်" | "မှည့်" | "မှည်" | "လှည်" | "လှည့်" | "လှည်း" | "တည်း" | "ပည်" | "ဖည်" | "ဖည့်" => "ɛ",
        _ => return None,
    })
}

pub fn word(lw: &str) -> String {
    // `-` stands before a particle or a unit that `prenormalize` attached to the word
    let mut s: Vec<Syl> = Vec::new();
    let mut start: Vec<bool> = Vec::new();
    for (k, part) in lw.split('-').enumerate() {
        let v = syllables(part);
        start.extend((0..v.len()).map(|i| i == 0 && k > 0 && !s.is_empty()));
        s.extend(v);
    }
    let n = s.len();
    // irregular words, the longest at each syllable
    let mut i = 0;
    while i < n {
        let hit = (1..=(n - i).min(5)).rev().filter(|&k| !start[i + 1..i + k].contains(&true)).find_map(|k| {
            let key: String = s[i..i + k].iter().map(|x| x.src.as_str()).collect();
            irregular().get(key.as_str()).filter(|r| r.len() == k)
        });
        match hit {
            Some(r) => {
                for (j, x) in r.iter().enumerate() {
                    s[i + j] = Syl { src: s[i + j].src.clone(), base: s[i + j].base, ..x.clone() };
                }
                i += r.len();
            }
            None => i += 1,
        }
    }
    for i in 0..n {
        if s[i].fixed {
            continue;
        }
        let last = i + 1 == n || start[i + 1];
        if s[i].bare && !last {
            // a syllable with a medial is a verb or noun of its own (ပြ, ကျ, လှ), not a reduced prefix
            let medial = s[i].src.chars().count() > 1;
            let night = matches!(s[i].base, 'ည' | 'ဏ');
            if !(medial || night) {
                s[i].v = "ə";
                s[i].tone = Tone::None;
            }
        }
        // one, two and seven lose their rhyme before a classifier or a unit: တစ်ယောက် təjaʊʔ, နှစ်ဆယ် n̥əsʰɛ̀
        if i + 1 < n && (s[i].src == "တစ်" && !last || matches!(s[i].src.as_str(), "တစ်" | "နှစ်" | "နစ်") && is_classifier(&s[i + 1].src)) {
            (s[i].v, s[i].end, s[i].tone) = ("ə", End::Open, Tone::None);
        }
        if let Some(v) = nya_rhyme(&s[i].src) {
            s[i].v = v;
        }
    }
    // r is read y, but stays in loans and Pali words
    for i in 1..n {
        if s[i].base == 'ရ' && s[i].ini == "j" && !s[i].fixed && !start[i] {
            let x = s[i].src.as_str();
            let next_ya = s.get(i + 1).is_some_and(|t| t.src.starts_with("ယ"));
            let loan = matches!(x, "ရိ" | "ရီ" | "ရို" | "ရစ်" | "ရမ်" | "ရွန်" | "ရတ်" | "ရိန်း" | "ရိတ်") || x == "ရီး" && next_ya || x.ends_with("စ်") && x.chars().count() > 4
                || s[i - 1].bare && matches!(s[i - 1].base, 'ဂ' | 'ဘ' | 'ဗ' | 'ဒ' | 'ပ');
            if loan {
                s[i].ini = "ɹ".into();
            }
        }
    }
    // voicing in close juncture
    for i in 1..n {
        let p = &s[i - 1];
        if s[i].fixed || p.end == End::Stop || p.src == "အ" || p.src == "မ" && i == 1 {
            continue;
        }
        if start[i] {
            // particles and units are voiced wherever the syllable before allows it: သွားတယ် θwádɛ̀, သုံးဆယ် θóʊɴzɛ̀
            if let Some(a) = voiced(&s[i].ini).filter(|_| p.tone != Tone::None) {
                s[i].ini = a.into();
            }
            continue;
        }
        // reduplicated adverbs voice the second half: စင်စင် sɪ̀ɴzɪ̀ɴ
        if p.src == s[i].src && !p.bare {
            if let Some(a) = voiced(&s[i].ini) {
                s[i].ini = a.into();
            }
            continue;
        }
        let first_pair = i == 1 && !p.fixed && p.bare && p.tone == Tone::None;
        if first_pair {
            // two plain stops around a reduced vowel are both voiced: ကစား ɡəzá, စကား zəɡá, သတိ ðədḭ
            if (plain_stop(p.base) || p.base == 'သ') && plain_stop(s[i].base) && p.src.chars().count() == 1 {
                if let (Some(a), Some(b)) = (voiced(&s[i - 1].ini), voiced(&s[i].ini)) {
                    s[i - 1].ini = a.into();
                    s[i].ini = b.into();
                }
            }
            continue;
        }
        if voicing().contains(s[i].src.as_str()) && !(p.tone == Tone::None && matches!(s[i].base, 'ခ' | 'ဆ' | 'ထ' | 'ဖ' | 'သ')) {
            if let Some(a) = voiced(&s[i].ini) {
                s[i].ini = a.into();
            }
        }
    }
    let mut out = String::new();
    for x in &s {
        render(x, &mut out);
    }
    out
}

fn is_classifier(w: &str) -> bool {
    CLASSIFIER.split(' ').any(|c| c == w)
}

/// Particles, auxiliaries and endings that are pronounced as one word with what they follow.
const PARTICLES: &str = "
က ကို မှ မှာ တွင် ၌ ၏ ၍ နဲ့ နှင့် ဖြင့် သို့ ဆီ ထိ ထဲ ထဲမှာ အထိ ရဲ့ လို လို့ ဖို့ ရန် အတွက် ကြောင့် ကြောင်း နှင့်အတူ
တယ် သည် မယ် မည် မယ့် မည့် တဲ့ သည့် သော သောအခါ ပြီ ပြီး ပြီးတော့ ပြီးနောက် ဘူး ဘဲ ပဲ ပါ ပါတယ် ပါသည် ပါမယ် ပါဘူး ပါနဲ့ ပါစေ ပါရစေ ပေ ပေသည် ပေမယ့် ပေမဲ့
လား သလား မလား လဲ သလဲ မလဲ လည်း တော့ တာ တာပါ မှု ခြင်း ချက် စွာ စေ စေရန် စေသည် ကြ ကြသည် ကြတယ် ကြပါ ခဲ့ ခဲ့သည် ခဲ့တယ် နေသည် နေတယ် ထားသည် ထားတယ် ရသည် ရတယ်
များ တို့ တွေ တိုင်း နိုင် နိုင်သည် နိုင်တယ် လိမ့် လိမ့်မည် လိမ့်မယ် လျှင် ရင် ရင်း ကတည်းက သေး တုန်း တုန်းက လေ နော် ပေါ့ ပါပဲ ကော ရော စရာ စရာကောင်း ဟု ဟူသော ဟူ၍ ဆိုသည် တည်း ချင် ချင်တယ် ဖူး အောင်
";

fn particles() -> &'static std::collections::HashSet<&'static str> {
    static S: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| PARTICLES.split_whitespace().collect())
}

/// The word list, without an entry that is the end of a word and the particle နှင့် (it cuts ဒေသနှင့် in the wrong place).
fn words() -> &'static std::collections::HashSet<&'static str> {
    static S: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| include_str!("../data/my_words.txt").lines().filter(|w| *w != "သနှင့်").chain(IRREGULAR.lines().filter_map(|l| l.split_once(' ').map(|x| x.0))).collect())
}

/// Splits a run of Burmese letters into words, a space between words and a `-` before a particle. The best split has
/// the fewest words; syllables outside the word list cost more, and of two equal splits the one with the longer
/// words wins.
fn segment(run: &[char], out: &mut String) {
    let syl = split(run);
    let n = syl.len();
    let at: Vec<usize> = syl.iter().map(|x| x.0).chain([run.len()]).collect();
    // best[i]: cost of the first i syllables, and where the last word starts
    let mut best: Vec<(i32, usize, bool)> = vec![(i32::MAX, 0, false); n + 1];
    best[0] = (0, 0, true);
    for i in 1..=n {
        for j in i.saturating_sub(7)..i {
            if best[j].0 == i32::MAX {
                continue;
            }
            let w: String = run[at[j]..at[i]].iter().collect();
            let k = (i - j) as i32;
            let known = particles().contains(w.as_str()) || words().contains(w.as_str());
            // the letters က and မ alone are usually part of an unlisted name when their neighbours are
            let weak = matches!(w.as_str(), "က" | "လေ" | "တာ") && !best[j].2;
            if !known && k > 1 {
                continue;
            }
            let c = best[j].0 + if weak { 160 } else if known { 100 - k * k } else { 170 };
            if c < best[i].0 {
                best[i] = (c, j, known && !weak);
            }
        }
    }
    let mut cuts = vec![n];
    while let Some(&i) = cuts.last().filter(|&&i| i > 0) {
        cuts.push(best[i].1);
    }
    cuts.reverse();
    let mut prev_unknown = false;
    let mut prefix = false;
    for w in cuts.windows(2) {
        let t: String = run[at[w[0]]..at[w[1]]].iter().collect();
        let known = best[w[1]].2;
        // a bare letter is a reduced prefix or the start of a loan: it belongs to the next syllable (the negation မ, the
        // noun prefix အ, တ "one": တစိတ် təseɪʔ, စတိုး sətó), at the end of the text run to the one before. The letters
        // that are words stay (ရ get, လ month, ည night, ဝ fat, က particle)
        let bare = w[1] == w[0] + 1 && t.chars().count() == 1 && !matches!(t.as_str(), "ရ" | "လ" | "ည" | "ဝ" | "က" | "ဥ" | "ဤ" | "ဧ" | "၏" | "၌" | "၍");
        if bare && w[1] == n && w[0] > 0 && t != "မ" {
            out.push_str(&t);
            continue;
        }
        if bare {
            if !out.is_empty() && !out.ends_with(char::is_whitespace) {
                out.push(' ');
            }
            out.push_str(&t);
            prefix = true;
            prev_unknown = false;
            continue;
        }
        let part = particles().contains(t.as_str());
        if part && w[0] == 0 && out.ends_with(' ') && out[..out.len() - 1].chars().last().is_some_and(|c| matches!(c as u32, 0x1000..=0x109F)) {
            // text with a space before the particles
            out.pop();
        }
        let sep = if prefix || out.is_empty() || out.ends_with(char::is_whitespace) {
            ""
        } else if part {
            "-"
        } else if prev_unknown && !known {
            // unlisted syllables in a row are one name or loan
            ""
        } else {
            " "
        };
        out.push_str(sep);
        out.push_str(&t);
        prefix = false;
        prev_unknown = !known;
    }
}

/// Usual misspellings: the digit zero for the letter wa and the other way round, ဥ for ဉ, စျ for ဈ, ၄င်း for ၎င်း.
fn respell(mut c: Vec<char>) -> Vec<char> {
    let letter = |c: Option<&char>| c.is_some_and(|&c| matches!(c as u32, 0x1000..=0x103F));
    let digit = |c: Option<&char>| c.is_some_and(|c| matches!(c, '၀'..='၉'));
    for i in 0..c.len() {
        let (p, n) = (i.checked_sub(1).and_then(|k| c.get(k)), c.get(i + 1));
        let r = match c[i] {
            '၀' if !digit(p) && letter(n) || letter(p) && !digit(n) => 'ဝ',
            'ဝ' if digit(p) && (digit(n) || !letter(n) || n == Some(&'ဝ')) => '၀',
            'ဥ' if matches!(n, Some(&ASAT | &VIRAMA)) || n == Some(&DOT) && c.get(i + 2) == Some(&ASAT) => 'ဉ',
            '၄' if n == Some(&'င') && c.get(i + 2) == Some(&ASAT) => '၎',
            x => x,
        };
        c[i] = r;
    }
    let mut i = 0;
    while i + 1 < c.len() {
        // a vowel or medial after asat: the consonant is written once and read twice (ကျွန်ုပ် for ကျွန်နုပ်)
        if i > 0 && c[i] == ASAT && is_cons(c[i - 1]) && matches!(c[i + 1], '\u{102B}'..='\u{1032}' | '\u{103B}'..='\u{103E}') {
            let l = c[i - 1];
            c.insert(i + 1, l);
        }
        if c[i] == 'စ' && c[i + 1] == '\u{103B}' {
            c[i] = 'ဈ';
            c.remove(i + 1);
        }
        i += 1;
    }
    c
}

/// Written Burmese to words: Zawgyi text to Unicode, native digits and stops to the shared ones, words separated.
pub fn prenormalize(text: &str) -> String {
    let conv;
    let text = if is_zawgyi(text) {
        conv = from_zawgyi(text);
        conv.as_str()
    } else {
        text
    };
    let mut out = String::with_capacity(text.len() * 2);
    let mut run: Vec<char> = Vec::new();
    let chars = respell(text.chars().filter(|c| !matches!(c, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}')).collect());
    for (i, &c) in chars.iter().enumerate() {
        let letter = matches!(c as u32, 0x1000..=0x103F | 0x104C..=0x109F | 0xAA60..=0xAA7F | 0xA9E0..=0xA9FE) && !matches!(c, '\u{1090}'..='\u{1099}');
        if letter {
            // a sign that stands for a word is no ending of a Latin word before it (Google၏)
            if run.is_empty() && matches!(c, '\u{104C}'..='\u{104F}') && i > 0 && crate::chars::letter(chars[i - 1]) {
                out.push(' ');
            }
            run.push(c);
            continue;
        }
        if !run.is_empty() {
            segment(&run, &mut out);
            run.clear();
            if matches!(c, '၀'..='၉') || c.is_ascii_alphanumeric() {
                out.push(' ');
            }
        }
        match c {
            '၀'..='၉' => out.push((b'0' + (c as u32 - '၀' as u32) as u8) as char),
            '-' | '\u{2212}' if matches!(chars.get(i + 1), Some('၀'..='၉')) && (i == 0 || chars[i - 1].is_whitespace()) => out.push_str("အနုတ် "),
            '၊' => out.push(','),
            '။' => out.push('.'),
            // a hyphen between Burmese words is no particle mark
            '-' if i > 0 && matches!(chars[i - 1] as u32, 0x1000..=0x109F) => out.push(' '),
            ' ' if i > 0 && matches!(chars[i - 1], 'မ' | 'အ') && (i < 2 || !matches!(chars[i - 2] as u32, 0x1000..=0x109F)) => {}
            c => out.push(c),
        }
    }
    if !run.is_empty() {
        segment(&run, &mut out);
    }
    out
}

/// Zawgyi (a font encoding that puts other letters on the Myanmar code points): a text with a sequence that Unicode
/// Burmese does not have is read both ways, and the reading with more listed words is taken. The signs: a virama that
/// closes a syllable, ေ or the medial ra typed before its consonant, and the code points of the ligatures.
fn is_zawgyi(text: &str) -> bool {
    let cs: Vec<char> = crate::chars::vec(&text);
    let odd = cs.iter().enumerate().any(|(i, &c)| {
        let after_letter = i > 0 && (is_cons(cs[i - 1]) || matches!(cs[i - 1], '\u{103B}'..='\u{103E}'));
        match c {
            VIRAMA => !cs.get(i + 1).is_some_and(|&d| is_cons(d)) || !after_letter && i > 0 && cs[i - 1] != ASAT,
            '\u{1031}' | '\u{103B}' => !after_letter,
            '\u{1033}' | '\u{1034}' | '\u{105A}' | '\u{1060}'..='\u{1097}' => true,
            // two medials of the same slot, or asat read as the medial ya
            '\u{102D}' | '\u{102F}' => i > 0 && cs[i - 1] == ASAT,
            _ => false,
        }
    });
    if !odd {
        return false;
    }
    // share of syllables inside listed words of two or more syllables or with a vowel sign
    let listed = |t: &str| -> usize {
        let mut n = 0;
        for run in t.split(|c: char| !matches!(c as u32, 0x1000..=0x109F)).filter(|r| !r.is_empty()) {
            let cs: Vec<char> = crate::chars::vec(&run);
            let mut o = String::new();
            segment(&cs, &mut o);
            n += o.split([' ', '-']).filter(|w| w.chars().count() > 1 && (words().contains(w) || particles().contains(w))).map(|w| w.chars().count()).sum::<usize>();
        }
        n
    };
    listed(&from_zawgyi(text)) > listed(text)
}

/// Zawgyi to Unicode, after the mapping of Google's ZawgyiToUnicodeConverter (language-resources, Apache-2.0).
fn from_zawgyi(text: &str) -> String {
    // the marks of one letter in Unicode order
    fn rank(c: char) -> u8 {
        match c {
            '\u{1039}' => 0,
            '\u{103B}'..='\u{103E}' => 1 + (c as u32 - 0x103B) as u8,
            '\u{1031}' => 5,
            '\u{102D}' | '\u{102E}' | '\u{1032}' => 6,
            '\u{102F}' | '\u{1030}' => 7,
            '\u{102B}' | '\u{102C}' => 8,
            '\u{1036}' => 9,
            '\u{1037}' => 10,
            '\u{103A}' => 11,
            '\u{1038}' => 12,
            _ => 13,
        }
    }
    struct Cl {
        base: Option<char>,
        kinzi: bool,
        stack: Option<char>,
        marks: Vec<char>,
    }
    let flush = |c: &mut Cl, out: &mut String| {
        if c.kinzi {
            out.push_str("\u{1004}\u{103A}\u{1039}");
        }
        out.extend(c.base);
        if let Some(s) = c.stack {
            out.push('\u{1039}');
            out.push(s);
        }
        c.marks.sort_by_key(|&m| rank(m));
        c.marks.dedup();
        out.extend(c.marks.iter());
        *c = Cl { base: None, kinzi: false, stack: None, marks: vec![] };
    };
    let mut out = String::with_capacity(text.len());
    let mut cur = Cl { base: None, kinzi: false, stack: None, marks: vec![] };
    let cs: Vec<char> = crate::chars::vec(&text);
    for &c in &cs {
        // (letter, stacked letter, marks)
        let (b, st, m): (Option<char>, Option<char>, &str) = match c {
            '\u{1031}' => (None, None, "<\u{1031}"),
            '\u{103B}' | '\u{107E}'..='\u{1084}' => (None, None, "<\u{103C}"),
            '\u{1033}' => (None, None, "\u{102F}"),
            '\u{1034}' => (None, None, "\u{1030}"),
            '\u{1039}' => (None, None, "\u{103A}"),
            '\u{103A}' | '\u{107D}' => (None, None, "\u{103B}"),
            '\u{103C}' => (None, None, "\u{103D}"),
            '\u{103D}' | '\u{1087}' => (None, None, "\u{103E}"),
            '\u{105A}' => (None, None, "\u{102B}\u{103A}"),
            '\u{1064}' => (None, None, "K"),
            '\u{108B}' => (None, None, "K\u{102D}"),
            '\u{108C}' => (None, None, "K\u{102E}"),
            '\u{108D}' => (None, None, "K\u{1036}"),
            '\u{1088}' => (None, None, "\u{103E}\u{102F}"),
            '\u{1089}' => (None, None, "\u{103E}\u{1030}"),
            '\u{108A}' => (None, None, "\u{103D}\u{103E}"),
            '\u{108E}' => (None, None, "\u{102D}\u{1036}"),
            '\u{1094}' | '\u{1095}' => (None, None, "\u{1037}"),
            '\u{1096}' => (None, Some('တ'), "\u{103D}"),
            '\u{1060}' => (None, Some('က'), ""),
            '\u{1061}' => (None, Some('ခ'), ""),
            '\u{1062}' => (None, Some('ဂ'), ""),
            '\u{1063}' => (None, Some('ဃ'), ""),
            '\u{1065}' => (None, Some('စ'), ""),
            '\u{1066}' | '\u{1067}' => (None, Some('ဆ'), ""),
            '\u{1068}' => (None, Some('ဇ'), ""),
            '\u{1069}' => (None, Some('ဈ'), ""),
            '\u{106C}' => (None, Some('ဋ'), ""),
            '\u{106D}' => (None, Some('ဌ'), ""),
            '\u{1070}' => (None, Some('ဏ'), ""),
            '\u{1071}' | '\u{1072}' => (None, Some('တ'), ""),
            '\u{1073}' | '\u{1074}' => (None, Some('ထ'), ""),
            '\u{1075}' => (None, Some('ဒ'), ""),
            '\u{1076}' => (None, Some('ဓ'), ""),
            '\u{1077}' => (None, Some('န'), ""),
            '\u{1078}' => (None, Some('ပ'), ""),
            '\u{1079}' => (None, Some('ဖ'), ""),
            '\u{107A}' => (None, Some('ဗ'), ""),
            '\u{107B}' | '\u{1093}' => (None, Some('ဘ'), ""),
            '\u{107C}' => (None, Some('မ'), ""),
            '\u{1085}' => (None, Some('လ'), ""),
            '\u{106A}' => (Some('ဉ'), None, ""),
            '\u{106B}' => (Some('ည'), None, ""),
            '\u{106E}' => (Some('ဍ'), Some('ဍ'), ""),
            '\u{106F}' => (Some('ဍ'), Some('ဎ'), ""),
            '\u{1086}' => (Some('ဿ'), None, ""),
            '\u{108F}' => (Some('န'), None, ""),
            '\u{1090}' => (Some('ရ'), None, ""),
            '\u{1091}' => (Some('ဏ'), Some('ဍ'), ""),
            '\u{1092}' => (Some('ဋ'), Some('ဌ'), ""),
            '\u{1097}' => (Some('ဋ'), Some('ဋ'), ""),
            c if is_cons(c) || is_indep(c) || c == '\u{1040}' => (Some(c), None, ""),
            '\u{102B}'..='\u{1032}' | '\u{1036}'..='\u{1038}' => (None, None, ""),
            // anything else ends the letter group
            _ => {
                flush(&mut cur, &mut out);
                out.push(c);
                continue;
            }
        };
        if let Some(pre) = m.strip_prefix('<') {
            // typed before the consonant: a new group starts here
            if cur.base.is_some() {
                flush(&mut cur, &mut out);
            }
            cur.marks.extend(pre.chars());
            continue;
        }
        if let Some(b) = b {
            if cur.base.is_some() {
                flush(&mut cur, &mut out);
            }
            cur.base = Some(b);
        }
        if st.is_some() {
            cur.stack = st;
        }
        if b.is_none() && st.is_none() && m.is_empty() {
            cur.marks.push(c);
        }
        for k in m.chars() {
            if k == 'K' {
                cur.kinzi = true;
            } else {
                cur.marks.push(k);
            }
        }
    }
    flush(&mut cur, &mut out);
    // the digit zero is typed for the letter wa next to letters
    let cs: Vec<char> = crate::chars::vec(&out);
    let burmese = |c: Option<&char>| c.is_some_and(|&c| matches!(c as u32, 0x1000..=0x103F));
    cs.iter().enumerate().map(|(i, &c)| if c == '\u{1040}' && (burmese(cs.get(i + 1)) || i > 0 && burmese(cs.get(i - 1))) { 'ဝ' } else { c }).collect()
}

/// Nouns of `VOICING` that make compounds freely (verbs of the same spelling left out).
const VOICING_HEADS: &str = "
ကြီး တော် သား သူ သီး ပါး တင်း တိုက် ဆီ ပင် ချက် ပွဲ ပန်း ချုပ် ခဲ စက် တောင် တန်း ခန်း စုံ ခြင်း ပေါက် ခါး ပုံ ပြား စဉ် ခေါင်း ကောင် ဆိပ် ကွင်း
ဆေး ပိုး ဆံ ပေါင် ခွက် ကျောင်း ကြော် စည်း ထုပ် ကြိုး ထီး ချောင်း ကြောင်း ဆိုင် တွင်း ဖို ခွံ ကွက် ကျွန်း ခုံ ပုံး ခြေ တံ စာ
";

fn voice_onset(ph: &mut String) {
    for (x, y) in [("tɕʰ", "dʑ"), ("tɕ", "dʑ"), ("kʰ", "ɡ"), ("k", "ɡ"), ("sʰ", "z"), ("s", "z"), ("tʰ", "d"), ("t", "d"), ("pʰ", "b"), ("p", "b"), ("θ", "ð")] {
        if let Some(r) = ph.strip_prefix(x) {
            *ph = format!("{y}{r}");
            break;
        }
    }
}

/// Sentence pass: numerals and classifiers are one phrase.
pub fn join(outs: &mut [Out]) {
    for i in 1..outs.len() {
        let (a, b) = outs.split_at_mut(i);
        let (p, c) = (&mut a[i - 1], &mut b[0]);
        if p.pause_after || !p.punct.is_empty() {
            continue;
        }
        let first = c.src.split('-').next().unwrap_or("");
        // a noun of one syllable after another word closes a compound that the word list does not have
        if VOICING_HEADS.split_whitespace().any(|v| v == first) && !p.ph.ends_with(['ʔ', 'ə']) && p.src != "အ" {
            voice_onset(&mut c.ph);
            continue;
        }
        let numeral = |w: &str| ["တစ်", "နှစ်", "ခုနစ်", "သုံး", "လေး", "ငါး", "ခြောက်", "ရှစ်", "ကိုး", "ဆယ်", "ရာ", "ထောင်", "သောင်း", "သိန်း", "သန်း"].iter().any(|n| w.ends_with(n));
        if !is_classifier(first) || !numeral(&p.src) {
            continue;
        }
        if p.src.ends_with("တစ်") || p.src.ends_with("နှစ်") || p.src.ends_with("ခုနစ်") {
            if let Some(k) = p.ph.rfind("ɪʔ") {
                p.ph.truncate(k);
                p.ph.push('ə');
            }
        } else if !p.ph.ends_with('ʔ') {
            voice_onset(&mut c.ph);
        }
    }
}

const ONES: [&str; 10] = ["သုည", "တစ်", "နှစ်", "သုံး", "လေး", "ငါး", "ခြောက်", "ခုနစ်", "ရှစ်", "ကိုး"];

/// Number words. ten, hundred and thousand take the creaky tone before a smaller unit (ဆယ့်, ရာ့, ထောင့်); a `-` before
/// each unit lets `word` read numeral and unit together.
pub fn cardinal(n: u128) -> Vec<String> {
    if n < 10 {
        return vec![ONES[n as usize].into()];
    }
    if n >= 1_000_000_000_000_000 {
        return n.to_string().bytes().map(|d| ONES[(d - b'0') as usize].to_string()).collect();
    }
    let mut out = Vec::new();
    let mut n = n;
    if n >= 10_000_000 {
        let mut v = cardinal(n / 10_000_000);
        if let Some(l) = v.last_mut() {
            l.push_str("-ကုဋေ");
        }
        out.extend(v);
        n %= 10_000_000;
    }
    let mut tail = String::new();
    for (v, full, creaky) in [(1_000_000, "သန်း", "သန်း"), (100_000, "သိန်း", "သိန်း"), (10_000, "သောင်း", "သောင်း"), (1000, "ထောင်", "ထောင့်"), (100, "ရာ", "ရာ့"), (10, "ဆယ်", "ဆယ့်")] {
        let d = (n / v) as usize;
        n %= v;
        if d == 0 {
            continue;
        }
        let unit = if n > 0 { creaky } else { full };
        // 11 to 19 on their own have no "one": ဆယ့်တစ်
        let w = if v == 10 && d == 1 && n > 0 && out.is_empty() { unit.to_string() } else { format!("{}-{unit}", ONES[d]) };
        if v == 10 {
            tail = w;
        } else {
            out.push(w);
        }
    }
    if n > 0 {
        tail.push_str(ONES[n as usize]);
    }
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "ရာခိုင်နှုန်း",
        '$' => "ဒေါ်လာ",
        '€' => "ယူရို",
        '£' => "ပေါင်",
        '¥' => "ယန်း",
        '&' => "နှင့်",
        '+' => "အပေါင်း",
        '=' => "ညီမျှခြင်း",
        '@' => "အက်",
        '°' => "ဒီဂရီ",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(t: &str) -> String {
        prenormalize(t).split_whitespace().map(word).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn words() {
        for (w, p) in [
            ("မြန်မာ", "mjaɴ˨ma˨"),
            ("ကျောင်းသား", "tɕaʊɴ˥ða˥"), // voiced inside the word
            ("စာအုပ်", "sa˨ʔoʊʔ"),
            ("ထမင်း", "tʰəmɪɴ˥"), // reduced first syllable
            ("ဗုဒ္ဓ", "boʊʔda̰˥˧"),  // stacked letters
            ("ရန်ကုန်", "jaɴ˨ɡoʊɴ˨"),
            ("သူ၏", "θu˨ʔḭ˥˧"), // the four signs that stand for words
            ("၎င်းတို့", "ləɡaʊɴ˥do̰˥˧"),
            ("ကျော်၍", "tɕɔ˨jwḛ˥˧"),
            ("ပွဲများ၌", "pwɛ˥mja˥n̥aɪʔ"),
            ("ရရှိ", "ja̰˥˧ʃḭ˥˧"), // ရ "get" is not reduced
            ("သွားရသည်", "θwa˥ja̰˥˧ði˨"),
            ("ဒေသနာ", "de˨θəna˨"), // the longer listed word wins
            ("ဒေသစာရီ", "de˨ðəza˨ji˨"),
            ("ဒေသနှင့်", "de˨θa̰˥˧n̥ɪ̰ɴ˥˧"),
            ("အမေရိကန်", "ʔəme˨ɹḭ˥˧kaɴ˨"),
        ] {
            assert_eq!(read(w), p, "{w}");
        }
    }

    #[test]
    fn zawgyi_reads_as_unicode() {
        assert_eq!(read("ျမန္မာ"), read("မြန်မာ"));
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0).concat().replace('-', ""), "သုည");
        for n in [7u128, 11, 25, 100, 1234, 999_999, 1_000_000] {
            assert!(!cardinal(n).iter().any(|w| w.is_empty()), "{n}");
        }
    }
}
