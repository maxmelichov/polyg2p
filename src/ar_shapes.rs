//! The shapes (أوزان) of Arabic nouns and verbs, for a word that stands alone.
//!
//! The tagger marks each letter by itself, so on a single word it can put marks together that no word has: the short
//! middle of the noun *fahm* with the ending of the verb *fahima*. Here the most likely combinations of its marks are
//! listed and the ones that make a shape of the language are preferred. ف ع ل stand for the letters of the root.
//! Inside a sentence the context settles the marks and this is not used.
//! Sources: Arabic Wikipedia, "ميزان صرفي", "جمع تكسير", "نسبة (لغة)", "اسم منقوص".

use std::collections::HashMap;
use std::sync::OnceLock;

const SHAPES: &str = "
فَعْل فِعْل فُعْل فَعَل فَعِل فَعُل فُعُل فُعَل فِعَل فُعَّل فَعَلَ فَعِلَ فَعُلَ فَعَّلَ فَلّ فِلّ فُلّ فَلَّ فَال فُول فِيل فَوْل فَيْل فَيِّل فَالَ
فَعْلَة فِعْلَة فُعْلَة فَعَلَة فَعِلَة فُعَلَة فِعَلَة فُعُلَة فُعَّلَة فُعُلَّة فِعِلَّة فَلَّة فِلَّة فُلَّة فَالَة فُولَة فِيلَة فَوْلَة فَيْلَة
فَيِّلَة فَالَّة فَاعِل فَاعَلَ فَاعَل فَاعُول فَاعُولَة فَاعِلَة فَالّ فَعَال فِعَال فُعَال فَعَّال فُعَّال فِعَّال فَعَالَة فِعَالَة فُعَالَة
فَعَّالَة فُعَّالَة فُعَالَى فَعَالَى فَعَالِي فَعِيل فُعَيْل فِعِّيل فُعَّيْل فَعِيلَة فُعَيْلَة فِعِّيلَة فَعُول فُعُول فَعُّول فُعُّول فَعُولَة
فُعُولَة فَعُّولَة فَيْعُول فَيْعَل فَوْعَل فَيْعَال فَوْعَلَة فَيْعَلَة فَيْعُولَة فَعْوَل فِعْيَل فِعْوَل فَعَلَان فَعْلَان فِعْلَان فُعْلَان
فَعْلَانَة فَعْلَاء فُعَلَاء فَعَالَاء فَعْلَى فُعْلَى فِعْلَى فَعَلَى فَعْلَا فُعْلَا فَعَى فِعَى فُعَى فَعًى فُعًى فِعًى فَعَّى فَعَا فَعًا فَاعَى
فَعِيّ فُعِيّ فَعِيَّة فَعْي فِعْي فُعْي فَعْو فَعْيَة فُعْيَة فِعْيَة فُعُوّ فُعُوَّة فَعُوّ فَالٍ فَاعٍ أَفْعَل أَفْعُل أَفْعَال أَفْعِلَة أَفْعِلَاء
أَفْعَلَ أَفَاعِل أَفَاعِيل أُفْعُول أُفْعُولَة أَفَلّ أَفَلَّ أَفِلَّة أَفِلَّاء أَفَالَ أَفْعَى أُفْعِيَّة أُفْعُلّ أُفْعُلَّة إِفْعَال إِفَالَة
إِفْعِيل إِفْعِل أُفْعُل آفَال آفِل آفِلَة آفَلَ أَوْعَال مَفْعَل مَفْعِل مِفْعَل مُفْعَل مُفْعِل مَفْعُل مُفَعِّل مُفَعَّل مُفَعِّلَة مُفَعَّلَة
مَفْعَلَة مَفْعِلَة مِفْعَلَة مُفْعِلَة مُفْعَلَة مَفْعُلَة مَفْعُول مَفْعُولَة مِفْعَال مِفْعِيل مُفَاعِل مُفَاعَل مُفَاعَلَة مُفَاعِلَة مَفَاعِل
مَفَاعِيل مَفَال مُفَال مَفَالَة مُفَالَة مَفِيل مُفِيل مَفِيلَة مُفِيلَة مَفُول مَفُولَة مَفَلّ مِفَلّ مُفِلّ مَفَلَّة مِفَلَّة مُفِلَّة مَفَالّ
مَفْعَى مُفْعًى مَفْعًى مُفْعٍ مُفَعٍّ مُفَاعٍ مَفَاعٍ مَفْعِيّ مَفْعِيَّة مَفْعُوّ مُفَعًّى مِفْعَى مِفْعَاة مَفْعَاة مُفَاعَاة مُفْتَعٍ مُنْفَعٍ
مُتَفَعٍّ مُتَفَاعٍ مُسْتَفْعٍ مُفْتَعًى مُسْتَفْعًى مُفْعِيَة مُفَعِّيَة مُتَفَعِّيَة مُتَفَاعِيَة مُتَفَعِّل مُتَفَعَّل مُتَفَاعِل مُتَفَعِّلَة
مُتَفَاعِلَة مُنْفَعِل مُنْفَعَل مُنْفَعِلَة مُفْتَعِل مُفْتَعَل مُفْتَعِلَة مُفْتَعَلَة مُفْعَلّ مُفْعَلَّة مُسْتَفْعِل مُسْتَفْعَل مُسْتَفْعِلَة
مُسْتَفْعَلَة مُسْتَفِيل مُسْتَفَال مُفْتَال مُنْفَال مُسْتَفِلّ مُفْتَلّ مُفَعْلِل مُفَعْلَل مُفَعْلِلَة مُفَعْلَلَة مُتَفَعْلِل مُتَفَعْلِلَة
تَفْعِيل تَفْعِلَة تَفْعَال تَفْعُل تَفَعُّل تَفَعَّلَ تَفَاعُل تَفَاعَلَ تَفَاعِيل تَفَاعِل تَفَعَّى تَفَعٍّ تَفَاعَى تَفَاعٍ تَفْعِيَة تَفْعِيلَة
تَفَعُّلَة تَفْعُلَة تَفَعْلَلَ تَفَعْلُل تَفْعِيلَات تَفَعُّلَات تَفَاعُلَات اِفْتَعَلَ اِفْتِعَال اِنْفَعَلَ اِنْفِعَال اِسْتَفْعَلَ اِسْتِفْعَال
اِفْعَلَّ اِفْعِلَال اِسْتَفَالَ اِسْتِفَالَة اِفْتَالَ اِفْتِيَال اِنْفَالَ اِنْفِيَال اِفْتَعَى اِنْفَعَى اِسْتَفْعَى اِفْتِعَاء اِنْفِعَاء
اِسْتِفْعَاء اِفْتَلَّ اِنْفَلَّ اِسْتَفَلَّ اِتَّعَلَ اِتِّعَال اِفْعَوْعَلَ اِفْعَلَلَّ اِفْعِلَّال اِفْعِيلَال اِفْتَعَلَّ فَعْلَل فِعْلِل فُعْلُل
فِعْلَل فَعْلَلَ فَعْلَلَة فِعْلِلَة فُعْلُلَة فُعَلِل فَعْلَال فِعْلَال فُعْلَال فَعْلُول فُعْلُول فِعْلِيل فَعْلِيل فُعْلُولَة فِعْلَوْل فَعَلَّل
فَعَلْلَل فُعْلَالَة فَعَالِل فَعَالِيل فَعَالِلَة فَعَلْلُول فَعَيْلَل فُعَيْلِل فَوَاعِل فَوَاعِيل فَعَائِل فَيَاعِل فَيَاعِيل فَعَاعِيل فَعَالِين
فَعَلَات فَعْلَات فُعُلَات فُعْلَات فِعْلَات فَعَالَات فِعَالَات فُعَالَات فَعِيلَات فُعُولَات فَاعِلَات فَالَات مُفَاعَلَات مُفْعِلَات مُفْعَلَات
مُفَعِّلَات مُفَعَّلَات مَفْعُولَات مَفْعَلَات مُتَفَعِّلَات مُسْتَفْعَلَات
";

const A: u8 = 1;
const I: u8 = 2;
const U: u8 = 4;
const AN: u8 = 8;
const IN: u8 = 16;
const DOUBLE: u8 = 32;
/// a vowel written with the long-vowel letter after it
const LONG: u8 = 64;
/// a sukun: no part of a shape, only copied to the output
const NONE: u8 = 128;

type Marked = Vec<(char, u8)>;

fn bit(mark: char) -> u8 {
    match mark {
        '\u{064E}' => A,
        '\u{0650}' => I,
        '\u{064F}' => U,
        '\u{064B}' => AN,
        '\u{064D}' => IN,
        '\u{0651}' => DOUBLE,
        _ => 0,
    }
}

/// One spelling for one reading: fatha before ا ى ة goes without saying, u and i before a bare و ي are long.
fn normal(w: &[(char, u8)]) -> Marked {
    (0..w.len())
        .map(|k| {
            let (c, mut m) = (w[k].0, w[k].1 & !NONE);
            if let Some(&(next, nm)) = w.get(k + 1) {
                let glide = w.get(k + 2).is_some_and(|x| x.0 == 'ا');
                let short = if next == 'و' { U } else { I };
                match next {
                    'ا' | 'ى' | 'ة' => m &= !A,
                    'و' | 'ي' if nm & !NONE == 0 && !glide && (m & short != 0 || m & !DOUBLE == 0) => m |= short | LONG,
                    _ => {}
                }
            }
            // (the first alif is i-, u- or a- by the shape: not compared)
            (c, if k == 0 && c == 'ا' { 0 } else { m })
        })
        .collect()
}

/// The shapes by their number of letters.
fn shapes() -> &'static HashMap<usize, Vec<Marked>> {
    static S: OnceLock<HashMap<usize, Vec<Marked>>> = OnceLock::new();
    S.get_or_init(|| {
        let mut by: HashMap<usize, Vec<Marked>> = HashMap::new();
        for s in SHAPES.split_whitespace() {
            let mut w: Marked = Vec::new();
            for c in s.chars() {
                match w.last_mut() {
                    Some(l) if super::is_mark(c) => l.1 |= bit(c),
                    _ => w.push((c, 0)),
                }
            }
            by.entry(w.len()).or_default().push(normal(&w));
        }
        by
    })
}

fn is_shape(w: &[(char, u8)]) -> bool {
    let w = normal(w);
    shapes().get(&w.len()).is_some_and(|all| {
        all.iter().any(|s| {
            s.iter().zip(&w).all(|(s, l)| s.1 == l.1 && if matches!(s.0, 'ف' | 'ع' | 'ل') { !matches!(l.0, 'ا' | 'ى' | 'ة') } else { s.0 == l.0 })
        })
    })
}

/// A shape, also behind the article and with the ending of the nisba (-iyy, -iyya).
fn is_form(w: &[(char, u8)]) -> bool {
    if is_shape(w) {
        return true;
    }
    let mut stem = w.to_vec();
    if stem.len() > 4 && stem[0].0 == 'ا' && stem[1].0 == 'ل' {
        stem.drain(..2);
        stem[0].1 &= !DOUBLE;
        if is_shape(&stem) {
            return true;
        }
    }
    let n = stem.len();
    let y = if stem[n - 1].0 == 'ة' { n - 2 } else { n - 1 };
    if y < 2 || stem[y].0 != 'ي' || stem[y].1 & DOUBLE == 0 {
        return false;
    }
    stem.truncate(y);
    stem[y - 1].1 &= DOUBLE;
    is_shape(&stem)
}

/// How much a form is preferred, on the scale of the tagger's log-probabilities.
fn preference(w: &[(char, u8)]) -> f32 {
    let n = w.len();
    let (last, end) = w[n - 1];
    let mut p = if is_form(w) { 1.0 } else { 0.0 };
    // -iyy, not the pronoun -ī "my": that needs a noun known from the context
    if last == 'ي' && end & DOUBLE != 0 && w[n - 2].1 & I != 0 {
        p += 1.0;
    }
    if !matches!(last, 'ا' | 'ى' | 'ة') && end & A != 0 {
        // ʔafʕal is the comparative, the colour or the plural before it is the verb ʔafʕala
        if n == 4 && w[0].0 == 'أ' {
            p -= 1.0;
        }
        // the citation form of the hollow verb keeps its -a (māta, ʕāʃa)
        if n == 3 && w[1].0 == 'ا' {
            p += 1.5;
        }
    }
    // fuʕūl, the verbal noun and the plural, before the adjective faʕūl
    if n == 4 && w[2].0 == 'و' && w[0].1 == U && w[1].1 == U && w[2].1 & !NONE == 0 {
        p += 1.0;
    }
    p
}

/// `word` with the marks that are likely letter by letter and make a form together. For each letter `rows` holds the
/// log-odds of the shadda and the scores of the marks named in `names`.
pub fn vowel(word: &[char], rows: &[(f32, &[f32])], names: &[String]) -> String {
    const BEAM: usize = 24;
    let n = word.len();
    let mut beam: Vec<(f32, Vec<(char, u8)>)> = vec![(0.0, Vec::new())];
    for (k, (&c, (shadda, row))) in word.iter().zip(rows).enumerate() {
        let log_sum = {
            let top = row.iter().copied().fold(f32::MIN, f32::max);
            top + row.iter().map(|x| (x - top).exp()).sum::<f32>().ln()
        };
        let mut marks: Vec<(u8, f32)> = Vec::new();
        for (name, x) in names.iter().zip(row.iter()) {
            let m = match name.as_str() {
                "a" => A,
                "i" => I,
                "u" => U,
                // (-an stands before a silent alif; tāʾ marbūṭa has none in the pausal form)
                "F" if k + 1 == n && c != 'ة' || k + 2 == n && matches!(word[n - 1], 'ا' | 'ى') => AN,
                "K" if k + 1 == n => IN,
                "F" | "K" | "D" if k + 1 < n => continue,
                "o" => NONE,
                _ => 0,
            };
            for double in [0, DOUBLE] {
                if double > 0 && (k == 0 || matches!(c, 'ا' | 'ى' | 'ة' | 'آ' | 'أ' | 'إ' | 'ء' | 'ئ')) {
                    continue;
                }
                let odds = if double > 0 { -shadda } else { *shadda };
                let score = x - log_sum - odds.exp().ln_1p();
                match marks.iter_mut().find(|o| (o.0 ^ (m | double)) & !NONE == 0) {
                    Some(o) if o.1 < score => *o = (m | double, score),
                    Some(_) => {}
                    None => marks.push((m | double, score)),
                }
            }
        }
        marks.sort_by(|a, b| b.1.total_cmp(&a.1));
        marks.truncate(6);
        beam = beam.iter().flat_map(|(s, w)| marks.iter().map(move |&(m, x)| (s + x, w.iter().copied().chain([(c, m)]).collect()))).collect();
        beam.sort_by(|a, b| b.0.total_cmp(&a.0));
        beam.truncate(BEAM);
    }
    let best = beam.into_iter().max_by(|a, b| (a.0 + preference(&a.1)).total_cmp(&(b.0 + preference(&b.1))));
    let mut out = String::new();
    for (c, m) in best.map(|b| b.1).unwrap_or_default() {
        out.push(c);
        for (b, mark) in [(DOUBLE, '\u{0651}'), (A, '\u{064E}'), (I, '\u{0650}'), (U, '\u{064F}'), (AN, '\u{064B}'), (IN, '\u{064D}'), (NONE, '\u{0652}')] {
            if m & b != 0 {
                out.push(mark);
            }
        }
    }
    out
}
