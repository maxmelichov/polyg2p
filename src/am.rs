//! Amharic grapheme-to-phoneme: Ge'ez script (fidel) to IPA. Rules only.
//!
//! Fidel is a syllabary whose code points are laid out as consonant row x vowel
//! order, so the letter-to-sound part is a table lookup:
//!
//! * A fidel is `consonant + vowel`. The seven orders are `ə u i a e (none) o`;
//!   the eighth form of a row is the labialized `Cʷa` (`ሏ` → `lʷa`).
//! * The first order of the gutturals `ሀ ሐ ኀ አ ዐ` is `a`, not `ə`.
//! * `ሀ ሐ ኀ ኸ` are all `h`; `ሰ ሠ` are `s`; `ጸ ፀ` are `sʼ`. Ejectives are written
//!   with the modifier apostrophe: `pʼ tʼ kʼ sʼ tʃʼ`.
//! * `አ` and `ዐ` carry a vowel. No glottal stop is written at the start of a word;
//!   inside a word after a vowel it is `ʔ` (`ሰዓት` → `səʔat`).
//! * The sixth order is a bare consonant. The epenthetic vowel `ɨ` comes from a
//!   left-to-right syllabification, syllable = (C)V(C), with CVCC only at the end
//!   of the word: a bare consonant after a vowel is a coda; after a consonant or
//!   at the start of the word it opens a syllable and takes `ɨ`. The last
//!   consonant of the word joins the coda when sonority does not rise
//!   (`ልብስ` → `lɨbs`, `አንድ` → `and`); otherwise `ɨ` goes between the two
//!   (`ክፍል` → `kɨfɨl`, `እግር` → `ɨɡɨr`). `h` never opens a cluster (`እኅት` →
//!   `ɨhɨt`).
//! * `n m ɲ h ʃ` never close a cluster: at the end of a word they are nearly
//!   always the suffixes `-ን -ም -ኝ -ህ -ሽ`, which take `ɨ` after a consonant
//!   (`ያለውን` → `jaləwɨn`, `ወይም` → `wəjɨm`, `ቤትህ` → `betɨh`, `ይስጥልኝ` →
//!   `jɨstʼɨlɨɲ`). The words whose stem ends in such a cluster are listed in
//!   `CLUSTER` (`ዓይን` → `ajn`, `ፊልም` → `film`, loans such as `ኦንላይን`).
//! * The subject endings of the perfective are not those suffixes: 1pl `-n`,
//!   2fsg `-ʃ` and 2msg `-h` are bare consonants (`ሰበርን` *säbbärn*, `ሰበርሽ`
//!   *säbbärš*). A verbal prefix + a stem of `PERF` + `ን ሽ ህ` is read by
//!   sonority alone: `ነበርን` → `nəbərn`, `ካልን` → `kaln`, `ነበርሽ` → `nəbərʃ`.
//! * A bare `t` before `ʃ`, a bare `d` before `ʒ` or `z`, and a bare `t` before
//!   a word-final `s` takes `ɨ` (`ቤትሽ` → `betɨʃ`). Written next to each other
//!   the two would be folded into the affricate (`fold.rs`), and `ቤትሽ` would
//!   come out the same as `ቤች`.
//! * `STEMS`: a few stems whose `ɨ` stands next to a long consonant, which
//!   the script does not write, keep their shape before a suffix (`አምስት` →
//!   `amɨst`, so `አምስተኛ` → `amɨstəɲa`).
//!
//! Gemination: fidel does not write it. It is lexical for nouns and is added by the optional packs
//! (word table `am-gem.tsv`, verb rules `am-verbs.tsv`, see [`Gem`]). Without them the only one predicted
//! is the second radical of a triradical perfective 3sg verb, three first-order letters (`ሰበረ` → `səbbərə`).
//! The `ɨ` rule works on the written word, so a one-letter prefix is syllabified
//! together with its stem.
//!
//! Text goes through the shared tokenizer after [`marks`] has mapped Ethiopic
//! punctuation (`። ፣ ፤ ፥ ፦ ፧ ፡`) to the kept marks and turned everything the
//! module does not read into a space. [`join`] then makes sure no mark is left
//! standing alone.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ነጥብ";
pub const LETTERS: Option<&[&str; 26]> = None;

/// Consonant of each regular row (first code point of the row).
fn row(r: u32) -> Option<&'static str> {
    Some(match r {
        0x1200 | 0x1210 | 0x1280 | 0x12B8 => "h",
        0x1208 => "l",
        0x1218 => "m",
        0x1220 | 0x1230 => "s",
        0x1228 => "r",
        0x1238 => "ʃ",
        0x1240 | 0x1250 => "kʼ",
        0x1260 => "b",
        0x1268 => "v",
        0x1270 => "t",
        0x1278 => "tʃ",
        0x1290 => "n",
        0x1298 => "ɲ",
        0x12A0 | 0x12D0 => "ʔ",
        0x12A8 => "k",
        0x12C8 => "w",
        0x12D8 => "z",
        0x12E0 => "ʒ",
        0x12E8 => "j",
        0x12F0 | 0x12F8 => "d",
        0x1300 => "dʒ",
        0x1308 => "ɡ",
        0x1318 => "ŋ",
        0x1320 => "tʼ",
        0x1328 => "tʃʼ",
        0x1330 => "pʼ",
        0x1338 | 0x1340 => "sʼ",
        0x1348 => "f",
        0x1350 => "p",
        _ => return None,
    })
}

/// Labialized series `ቈ ኈ ኰ ጐ` (and the Tigrinya `ቘ ዀ`): `ʷə . ʷi ʷa ʷe ʷɨ`.
fn lab_row(r: u32) -> Option<&'static str> {
    Some(match r {
        0x1248 | 0x1258 => "kʼʷ",
        0x1288 | 0x12C0 => "hʷ",
        0x12B0 => "kʷ",
        0x1310 => "ɡʷ",
        _ => return None,
    })
}

const ORDERS: [&str; 7] = ["ə", "u", "i", "a", "e", "", "o"];

/// One fidel as (consonant, labialized, vowel). An empty vowel is the sixth
/// order (bare consonant); `labialized` is the eighth form `Cʷa`. `None` for
/// anything that is not an Amharic syllable letter.
pub fn fidel(ch: char) -> Option<(&'static str, bool, &'static str)> {
    match ch {
        'ኧ' => return Some(("ʔ", false, "ə")),
        'ፘ' => return Some(("rj", false, "a")),
        'ፙ' => return Some(("mj", false, "a")),
        'ፚ' => return Some(("fj", false, "a")),
        'ሇ' | 'ኇ' => return Some(("h", false, "o")),
        'ቇ' => return Some(("kʼ", false, "o")),
        'ኯ' => return Some(("k", false, "o")),
        'ዏ' => return Some(("w", false, "o")),
        'ዯ' => return Some(("j", false, "o")),
        'ጏ' => return Some(("ɡ", false, "o")),
        'ፇ' => return Some(("sʼ", false, "o")),
        _ => {}
    }
    let o = ch as u32;
    let (r, k) = (o & !7, (o & 7) as usize);
    if let Some(c) = lab_row(r) {
        let v = match k {
            0 => "ə",
            2 => "i",
            3 => "a",
            4 => "e",
            5 => "",
            _ => return None,
        };
        return Some((c, false, v));
    }
    // unassigned code points inside the rows below
    if matches!(o, 0x1257 | 0x12BF | 0x12D7) {
        return None;
    }
    let c = row(r)?;
    if k == 7 {
        return Some((c, true, "a"));
    }
    let guttural = matches!(r, 0x1200 | 0x1210 | 0x1280 | 0x12A0 | 0x12D0);
    Some((c, false, if guttural && k == 0 { "a" } else { ORDERS[k] }))
}

fn sonority(c: &str) -> u8 {
    match c.trim_end_matches('ʷ') {
        "w" | "j" => 4,
        "l" | "r" => 3,
        "m" | "n" | "ɲ" | "ŋ" => 2,
        _ => 1,
    }
}

/// Would `fold.rs` write `c1 c2` as one affricate letter wherever they meet?
fn folds(c1: &str, c2: &str) -> bool {
    matches!((c1, c2), ("t", "ʃ") | ("d", "ʒ") | ("d", "z"))
}

/// The consonants of the suffixes `-ን -ም -ኝ -ህ -ሽ`. They take `ɨ` after a
/// consonant, so none of them is the second consonant of a word-final cluster.
fn no_coda(c: &str) -> bool {
    matches!(c, "n" | "m" | "ɲ" | "h" | "ʃ")
}

/// May the word end in the cluster `c1 c2` by sonority alone? It must not rise,
/// and two sonorants need a fall. `h` does not open a cluster, and neither
/// consonant may be part of a pair the affricate fold would merge (`ts` is
/// folded at the end of a word).
fn son_ok(c1: &str, c2: &str) -> bool {
    if c1 == c2 || c1 == "h" || folds(c1, c2) || (c1, c2) == ("t", "s") {
        return false;
    }
    let (s1, s2) = (sonority(c1), sonority(c2));
    // ምግብ mɨɡɨb, ነጥብ nətʼɨb: b and ɡ do not close a pair of stops (ንግድ nɨɡd)
    if s1 == 1 && (matches!(c2, "b" | "ɡ") || (c1, c2) == ("t", "d")) && !matches!(c1, "s" | "z" | "ʃ" | "f") {
        return false;
    }
    if s2 > 1 { s1 > s2 } else { s1 >= s2 }
}

/// May the word end in the cluster `c1 c2` without `ɨ`? [`son_ok`], and
/// `n m ɲ h ʃ` do not close one: [`CLUSTER`] lists the words that do end in
/// one, [`perfective`] finds the verb forms that do.
fn coda_ok(c1: &str, c2: &str) -> bool {
    // ይውል jɨwɨl, እቅድ ɨkʼɨd
    if matches!((c1, c2), ("w", "l") | ("kʼ", "d")) {
        return false;
    }
    !no_coda(c2) && son_ok(c1, c2)
}

/// One-letter proclitics. A [`CLUSTER`] word or a [`STEMS`] entry may follow one.
const PROCLITICS: [(char, &str); 4] = [('የ', "jə"), ('በ', "bə"), ('ለ', "lə"), ('ከ', "kə")];

/// Words that end in a lexical cluster with `n` or `m`, where the suffix rule
/// would write `ɨ`. Sources: `ዓይን` `a j n`, `ሕልም` `h ɨ l m`, `ፊልም` `f i l m` in
/// Wiktionary's pronunciations (WikiPron `amh_ethi_broad`); `ወይን` `wäyn` in
/// Wiktionary's entry; `ዲዛይን`, `ኦንላይን`, `ዳውን`, `ታይም`, `ፎርም`, `ሪፎርም`,
/// `ፕላትፎርም` are the English *design*, *online*, *down*, *time*, *form*,
/// *reform*, *platform*; `የሚገርም` is the type A imperfect of `ገረመ` (`yɨgərm`).
///
/// Second group: more forms of type A verbs whose last radical is `m` (the
/// imperfect and jussive stem ends in the last two radicals, as in `ይሰብር`
/// *yəsäbr*): `ገረመ`, `አረመ`, `ፈረመ`. `እውን` is the stem of `እውነት` (`ɨwnət`);
/// `ማርሽ` is the Italian *marcia*.
///
/// Third group: loans and names seen in running text, all with a final
/// cluster in the source language: *design*, *online* (three spellings),
/// *headline*, *decline*, *Caroline*, *Valentine*, *Byzantine* (two
/// spellings), *-stein*, *define*, *join*, *cocaine*, *bitcoin*, *examine*,
/// *explain*, *Ukraine*, *pain*, *wine*, *mine*, *Rhine*, *town*, *horn*,
/// *learn*, *pattern*, *Melbourne*, *concern*, *sovereign*, *this time*,
/// *last time*, *crime*, *I'm*, *Stockholm* (two spellings), *confirm*,
/// *inform*, *term*, *brush*.
const CLUSTER: &[&str] = &[
    "ዓይን", "አይን", "ዐይን", "ሕልም", "ህልም", "ፊልም", "ወይን", "ዲዛይን", "ኦንላይን", "ዳውን", "ታይም", "ፎርም", "ሪፎርም", "ፕላትፎርም", "የሚገርም", "በሚገርም", "ሲገርም",
    "ይገርም", "አይገርም", "ወደሚገርም", "እንደሚገርም", "እናርም", "እንዳትፈርም", "እውን", "ዕውን", "ማርሽ",
    "ድዛይን", "አንላይን", "ኦላይን", "ሄድላይን", "ዲክላይን", "ካሮላይን", "ቫላንታይን", "ባይዛንታይን", "ባዛንታይን", "ሽታይን", "ዲፋይን", "ጆይን", "ኮካይን", "ቢትኮይን",
    "ኤግዛማይን", "ኤክስፕሌይን", "ዩክሬይን", "ፔይን", "ዋይን", "ማይን", "ራይን", "ታውን", "ሆርን", "ለርን", "ፓተርን", "ሜልበርን", "ኮንሰርን", "ሶቬርን",
    "ዚስታይም", "ላስታይም", "ክራይም", "አይም", "ስቶክሆልም", "ስቶኮልም", "ኮንፈርም", "ኢንፎርም", "ተርም", "ቡርሽ",
];

/// Perfective stems. The subject endings of the perfective are consonants:
/// 1pl `-n`, 2fsg `-ʃ`, 2msg `-h` (`ሰበርን` *säbbärn*, `ሰበርሽ` *säbbärš*), unlike
/// the accusative `-(ə)n`, the possessives `-(ə)h` `-(ə)š` and the object
/// suffixes, which take the vowel after a consonant. The script does not tell
/// a perfective stem from a noun (`ነገርን` is "the thing" and "we told"), so the
/// stems are listed: verbs met with these endings in running text, none of
/// them also a noun. A verb that is not listed is read by the suffix rule.
///
/// * in `r`: *was*, *begin*, *live*, *try*, *change*, *add*, *speak*, *talk
///   together*, *learn*, *learn from each other*, *teach*, *cross*, *carry
///   out*, *celebrate*, *combine*, *be created*;
/// * in `l`: *say*, *can*, *be called*, *pay*, *share*, *continue*, *follow*,
///   *receive*, *ring*, *notice*, *ripen*;
/// * others, for `-ʃ`: *do*, *know*, *think*, *present*, *like*, *explain*.
const PERF: [&str; 33] = [
    "ነበር", "ጀመር", "ኖር", "ሞከር", "ቀየር", "ጨመር", "ተናገር", "ተነጋገር", "ተማር", "ተማማር", "አስተማር", "ተሻገር", "ተገበር", "አከበር", "አጣመር", "ተፈጠር",
    "አል", "ቻል", "ተባል", "ከፈል", "ተካፈል", "ቀጠል", "ተከተል", "ተቀበል", "ደወል", "አስተዋል", "በሰል", "አደረግ", "አወቅ", "አሰብ", "አቀረብ", "ወደድ", "ገለጽ",
];

/// What may stand before a [`PERF`] stem: nothing, the relative `የ`, the
/// conjunctions `ከ እየ ስለ እንደ እስከ`, and the negative `አል` alone or after one
/// of them.
const HEADS: [&str; 13] = ["", "የ", "ከ", "እየ", "ስለ", "እንደ", "እስከ", "አል", "ያል", "ካል", "ባል", "ስላል", "እንዳል"];
/// The same before a stem that starts with `አ`, which merges with them
/// (`እየ` + `አስተማር` → `እያስተማር`).
const HEADS_A: [&str; 12] = ["አ", "ያ", "ካ", "እያ", "ስላ", "እንዳ", "እስካ", "አላ", "ያላ", "ካላ", "ስላላ", "እንዳላ"];

const T_ROW: &str = "ትተቱቲታቴቶቷ";

/// Stems read as listed when one of the letters in `.1` follows: (letters, next
/// letter, phonemes, also after a proclitic). The `ɨ` of these stands next to a
/// long consonant, which the script does not write, so the syllabifier cannot
/// place it once a suffix follows.
///
/// * The numerals `አምስት` `ስድስት` `ስምንት` (`a mː ɨ s t`, `s ɨ dː ɨ s t`,
///   `s ɨ mː ɨ n t` in Wiktionary's pronunciations; `ስድስተኛ` is `səddəstäñña`
///   in its entry): `አምስተኛ` → `amɨstəɲa`, `ስድስቱ` → `sɨdɨstu`.
/// * `ትልቅ` (`təlləḳ` in Wiktionary's entry): `tɨlɨkʼ`, `ትልቁ` → `tɨlɨkʼu`.
/// * `ክርስት-` at the start of a word (`ክርስቲያን` is `krəstiyan` in Wiktionary's
///   entry, `ክርስትና` `k r ɨ s t ɨ nː a` in its pronunciations): `ክርስቶስ` →
///   `kɨrɨstos`, like `ቤተክርስቲያን` → `betəkrɨstijan`. After a proclitic the
///   syllabifier already gives `-krɨs-`.
const STEMS: [(&str, &str, &[&str], bool); 5] = [
    ("አምስ", T_ROW, &["a", "m", "ɨ", "s"], true),
    ("ስድስ", T_ROW, &["s", "ɨ", "d", "ɨ", "s"], true),
    ("ስምን", T_ROW, &["s", "ɨ", "m", "ɨ", "n"], true),
    ("ትል", "ቅቁቋ", &["t", "ɨ", "l", "ɨ"], true),
    ("ክርስ", T_ROW, &["k", "ɨ", "r", "ɨ", "s"], false),
];

fn is_vowel(p: &str) -> bool {
    matches!(p, "ə" | "u" | "i" | "a" | "e" | "ɨ" | "o")
}

/// Does `w` start with `p`, counted in letters?
fn starts(w: &[char], p: &str) -> bool {
    let mut n = 0;
    p.chars().all(|c| {
        n += 1;
        w.get(n - 1) == Some(&c)
    })
}

/// Is `w` one of the [`CLUSTER`] words, with or without a proclitic?
fn cluster_word(w: &[char]) -> bool {
    let listed = |w: &[char]| CLUSTER.iter().any(|x| x.chars().count() == w.len() && starts(w, x));
    listed(w) || (w.first().is_some_and(|c| PROCLITICS.iter().any(|(p, _)| p == c)) && listed(&w[1..]))
}

/// Is `w` a verbal prefix ([`HEADS`]) + a [`PERF`] stem + one of the subject
/// endings `ን ሽ ህ`?
fn perfective(w: &[char]) -> bool {
    let Some((end, body)) = w.split_last() else { return false };
    if !matches!(end, 'ን' | 'ሽ' | 'ህ') {
        return false;
    }
    PERF.iter().any(|s| {
        let merged = s.starts_with('አ');
        let tail: Vec<char> = s.chars().skip(usize::from(merged)).collect();
        let Some(k) = body.len().checked_sub(tail.len()) else { return false };
        let heads: &[&str] = if merged { &HEADS_A } else { &HEADS };
        body[k..] == tail[..] && heads.iter().any(|h| h.chars().count() == k && starts(body, h))
    })
}

/// The [`STEMS`] entry the word starts with, with or without a proclitic:
/// (letters consumed, their phonemes). `(0, [])` when there is none.
fn stem(w: &[char]) -> (usize, Vec<&'static str>) {
    let pre = PROCLITICS.iter().find(|(c, _)| w.first() == Some(c)).map(|&(_, ph)| ph);
    // at the start of the word first, then after its proclitic
    for skip in 0..=usize::from(pre.is_some()) {
        for (s, next, ph, proclitic) in STEMS {
            let k = skip + s.chars().count();
            if (proclitic || skip == 0) && starts(&w[skip..], s) && w.get(k).is_some_and(|c| next.contains(*c)) {
                let mut out = Vec::with_capacity(ph.len() + 2);
                if let (1, Some(pre)) = (skip, pre) {
                    out.push(pre);
                    // hiatus after the proclitic: በአምስት → bəʔamɨst
                    if is_vowel(ph[0]) {
                        out.push("ʔ");
                    }
                }
                out.extend_from_slice(ph);
                return (k, out);
            }
        }
    }
    (0, Vec::new())
}

/// Letters of a written word: Ethiopic, and the Ethiopic Supplement, Extended
/// and Extended-A blocks. Only the first is read ([`fidel`]); a letter of the
/// other three is skipped without splitting the word.
fn in_run(c: char) -> bool {
    matches!(c as u32, 0x1200..=0x135A | 0x1380..=0x138F | 0x2D80..=0x2DDF | 0xAB01..=0xAB2E) && c.is_alphabetic()
}

/// Phonemes of one run of fidel (one written word). `gem[i]` marks the i-th
/// letter long (gemination layer, see [`Gem`]); no flags = the plain reading.
fn run(w: &str, gem: &[bool], out: &mut String) {
    let letters: Vec<char> = w.chars().filter(|&c| fidel(c).is_some()).collect();
    let seg: Vec<(&str, bool, &str)> = letters.iter().filter_map(|&c| fidel(c)).collect();
    let n = seg.len();
    if let Some((_, p)) = PROCLITICS.iter().find(|(p, _)| letters.first() == Some(p)).filter(|_| listed_stem(&letters[1..])) {
        out.push_str(p);
        return run(&letters[1..].iter().collect::<String>(), gem.get(1..).unwrap_or(&[]), out);
    }
    let bare = |i: usize| seg[i].0 != "ʔ" && seg[i].2.is_empty();
    let ok = guards(&letters);
    // a flag stands only where the guards allow a long consonant
    let g: Vec<bool> = (0..n).map(|i| gem.get(i).copied().unwrap_or(false) && ok[i]).collect();
    let (mut k0, mut ph) = stem(&letters);
    // the stem table is skipped when a flag falls on a stem letter or on the letter right after it
    if (0..=k0.min(n.saturating_sub(1))).any(|i| g.get(i).copied().unwrap_or(false)) {
        k0 = 0;
        ph.clear();
    }
    ph.reserve(3 * n);
    // consonants since the last vowel
    let mut coda = u8::from(ph.last().is_some_and(|p| !is_vowel(p)));
    // may the last two consonants end the word as a cluster?
    let fin = n >= 2 && bare(n - 2) && bare(n - 1) && {
        let (c1, c2) = (seg[n - 2].0, seg[n - 1].0);
        // a perfective form ends in a cluster wherever sonority allows one
        // (ነበርን → nəbərn); with -h only after l and r (ነበርህ → nəbərh)
        // እርግጥ ɨrɡɨtʼ: three bare consonants r/l + stop + stop are split before the last one
        let three = n >= 4 && bare(n - 3) && matches!(seg[n - 3].0, "r" | "l") && sonority(c1) == 1 && sonority(c2) == 1;
        !three && coda_ok(c1, c2) || cluster_word(&letters) || (perfective(&letters) && son_ok(c1, c2) && (c2 != "h" || sonority(c1) == 3))
    };
    for i in k0..n {
        let (c, lab, v) = seg[i];
        let last = i + 1 == n;
        let m = if g[i] { "ː" } else { "" };
        let gn = !last && g[i + 1];
        if c == "ʔ" && !lab {
            // vowel carrier (sixth order እ = ɨ); ʔ only in hiatus inside the word
            if !ph.is_empty() && coda == 0 {
                ph.push("ʔ");
                // ምዕራብ mɨʔrab, ማዕበል maʔbəl: it closes the syllable before a consonant with a vowel
                if v.is_empty() && (letters[i] == 'ዕ' || bare(i - 1)) && !at_stem(&letters, i) && i + 1 < n && !seg[i + 1].2.is_empty() && seg[i + 1].0 != "ʔ" {
                    coda = 1;
                    continue;
                }
            }
            // ረቡዕ → rəbuʔ: no ɨ after a word-final carrier that follows a vowel
            if !(last && v.is_empty() && !ph.is_empty() && coda == 0) {
                ph.push(if v.is_empty() { "ɨ" } else { v });
            }
            coda = 0;
        } else if !v.is_empty() {
            ph.push(c);
            if lab {
                ph.push("ʷ");
            }
            if g[i] {
                ph.push(m);
            }
            ph.push(v);
            coda = 0;
        } else if !last && (ph.is_empty() || coda > 0) {
            // opens a syllable
            ph.push(c);
            if g[i] {
                ph.push(m);
            }
            ph.push("ɨ");
            coda = 0;
        } else if !last
            && ((i + 3 == n && fin)
                || (seg[i + 1].0 == "ɲ" && !seg[i + 1].1 && !seg[i + 1].2.is_empty() && letters[i + 1] != 'ኘ')
                || folds(c, seg[i + 1].0)
                || opens(&letters, &seg, i)
                || medial_split(&seg, i, &g, at_stem(&letters, i), ph.last().copied().unwrap_or(""))
                // R2: a long bare consonant opens a syllable too (ምሽት → mɨʃːɨt), except before a glide (ኢትዮጵያ → itjopʼːja)
                || (g[i] && !(!seg[i + 1].1 && !seg[i + 1].2.is_empty() && matches!(seg[i + 1].0, "j" | "w")))
                // R1: a bare consonant before a long one takes ɨ (ሀብታምነት → habtamɨnːət)
                || gn)
        {
            // after a vowel, but it still opens a syllable: the final cluster comes
            // first (ስምንት → sɨmɨnt), ɲ is long before a vowel (ማንኛው → manɨɲaw), and
            // t + ʃ must not read as the affricate (ቤትሻ → betɨʃa)
            ph.push(c);
            if g[i] {
                ph.push(m);
            }
            ph.push("ɨ");
            coda = 0;
        } else if !last || coda == 0 {
            // coda after a vowel (a word that is one bare consonant stays bare)
            ph.push(c);
            if g[i] {
                ph.push(m);
            }
            coda = 1;
        } else if coda == 1 && fin {
            ph.push(c);
            coda = 2;
        } else {
            ph.push("ɨ");
            ph.push(c);
            coda = 1;
        }
    }
    for p in ph {
        out.push_str(p);
    }
}

/// Does a word of data/am_stems.txt begin here? Behind a preposition it is read as it is alone: `በብዙ` `bəbɨzu`, but `በልቶ` `bəlto`, where `በ`
/// is part of the verb.
fn listed_stem(rest: &[char]) -> bool {
    static STEMS: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    let stems = STEMS.get_or_init(|| include_str!("../data/am_stems.txt").lines().filter(|l| !l.starts_with('#')).map(|l| l.chars().map(fold).collect()).collect());
    let w: String = rest.iter().map(|&c| fold(c)).collect();
    // every letter is three bytes: a longer form of a stem of three letters or more counts too (የህዳሴው)
    w.starts_with("ትክክል") || stems.contains(&w) || (9..w.len()).step_by(3).any(|k| stems.contains(&w[..k]))
}

/// Is the bare consonant `i` the first radical of a verb of two consonants in the imperfective? It keeps its vowel: `ይችላል` `jɨʧɨlal` (Leslau
/// `yəčəlal`), `የሚችሉ` `jəmːiʧɨlu`, as in `አይችልም` `ajʧɨlɨm`.
fn opens(letters: &[char], seg: &[(&str, bool, &str)], i: usize) -> bool {
    let n = letters.len();
    // ይ/ት/እ + C + Ca + ል, ሉ, ለሁ...
    if i == 1 && matches!(letters[0], 'ይ' | 'ት' | 'እ') && n >= 4 && seg[2].2 == "a" && seg[2].0 != "ʔ" {
        return matches!(&letters[3..], ['ል' | 'ሉ'] | ['ለ', 'ሁ' | 'ህ' | 'ሽ' | 'ች' | 'ን'] | ['ላ', 'ች', 'ሁ']);
    }
    // (የ በ ለ ከ እንደ) + ሚ + C + Cu (ም)
    let end = if letters[n - 1] == 'ም' { n - 1 } else { n };
    (1..=4).contains(&i) && i + 2 == end && letters[i - 1] == 'ሚ' && seg[end - 1].2 == "u"
}

/// Is letter `i` the first one behind a preposition (`የ በ ለ ከ`), behind `ባለ ስለ ወደ በየ`, or behind both (`የባለሥልጣን`)?
fn at_stem(letters: &[char], i: usize) -> bool {
    let procl = |c: char| PROCLITICS.iter().any(|(p, _)| *p == c);
    match i {
        1 => procl(letters[0]),
        2 | 3 => {
            (i == 2 || procl(letters[0]))
                && matches!((letters[i - 2], letters[i - 1]), ('ባ' | 'ስ', 'ለ') | ('ወ', 'ደ') | ('በ' | 'ከ' | 'ለ', 'የ'))
        }
        _ => false,
    }
}

/// Three consonants between vowels, `V C1 C2 C3V` with `C1` and `C2` bare: where does the `ɨ` go? Either
/// `VC1.C2ɨ.C3V` (the left-to-right default: `C1` is a coda) or `V.C1ɨC2.C3V` (`C2` is the coda). The split
/// with the better syllable contact (the larger sonority fall from coda to onset) wins, so `C1` opens with `ɨ`
/// when `son(C2) - son(C3) > son(C1) - son(C2)`, or when all three are obstruents (the stem keeps its final
/// cluster: `ንግሥት` `nɨɡɨst`, `ንግሥቶች` → `nɨɡɨstotʃ`): `አፍንጫ` → `afɨntʃʼa`, `እግርጌ` → `ɨɡɨrɡe`, while
/// `እንግሊዝ` → `ɨnɡɨliz`, `ምክንያት` → `mɨknɨjat` and `እርምጃ` → `ɨrmɨdʒa` keep the default (Wiktionary
/// `ərməǧǧa`: a tie that is not all obstruents stays left to right). Not when a length
/// flag is set on any of the three (the gemination rules R1/R2 place the vowel then), when `C2` is `ʔ`/`h`
/// (no coda), or when the pair would fold into an affricate.
///
/// The better contact alone decides at the start of a stem, behind a one-letter preposition or `ባለ` `ስለ` `ወደ`
/// (`at_stem`); inside a stem see the end of the function. `prev`: the vowel before `C1`.
fn medial_split(seg: &[(&str, bool, &str)], i: usize, g: &[bool], at_stem: bool, prev: &str) -> bool {
    let long = |k: usize| g.get(k).copied().unwrap_or(false);
    if i + 2 >= seg.len() || long(i) || long(i + 1) || long(i + 2) {
        return false;
    }
    let (c1, c2, c3) = (seg[i], seg[i + 1], seg[i + 2]);
    if !c2.2.is_empty() || c3.2.is_empty() || c2.1 || matches!(c2.0, "ʔ" | "h") || c3.0 == "ʔ" || c1.0 == c2.0 || c2.0 == c3.0 {
        return false;
    }
    if folds(c2.0, c3.0) || c3.0 == "ɲ" {
        return false;
    }
    let (s1, s2, s3) = (sonority(c1.0) as i8, sonority(c2.0) as i8, sonority(c3.0) as i8);
    let contact = s2 - s3 > s1 - s2 || (s1 == 1 && s2 == 1 && s3 == 1);
    // a stem that begins with the pair, behind a preposition: የምርጫ jəmɨrtʃʼa, ባለሥልጣን baləsɨltʼan
    if at_stem {
        return contact;
    }
    // elsewhere the pair is inside a stem. Verbs keep `C1C2ɨC3` (አድርጎ adrɨɡo, ተሰብስቦ təsəbsɨbo, ተመስርቶ
    // təməsrɨto, like አክብሮ akbɨro), so `C1ɨ` only
    contact && match c2.0 {
        "n" | "m" | "ɲ" | "w" => true, // ሳምንታት samɨntat, አፍንጫ afɨntʃʼa, አግኝቶ aɡɨɲto, ህልውና hɨlɨwna
        "s" | "ʃ" | "tʃʼ" | "dʒ" => c3.0 == "t", // ንግሥቶች nɨɡɨstotʃ, አክስቴ akɨste like አክስት akɨst
        // እግርጌ ɨɡɨrɡe, ባህርዳር bahɨrdar, but ግብርና ɡɨbrɨnːa, ትውልዱ tɨwlɨdu
        "r" | "l" => {
            (matches!(c1.0, "h" | "w") || matches!(prev, "ɨ" | "i") || matches!(c3.0, "w" | "j"))
                && c3.0 != "h"
                && (c2.0, c3.0) != ("r", "n")
                && (c1.0, prev) != ("w", "ɨ")
        }
        _ => false,
    }
}

/// Where a length mark may stand: not word-initial, not on a vowel carrier,
/// not on `h` (any row of it, labialized too).
pub fn guards(letters: &[char]) -> Vec<bool> {
    letters
        .iter()
        .enumerate()
        .map(|(i, &ch)| {
            let c = fidel(ch).map_or("ʔ", |f| f.0);
            i > 0 && c != "ʔ" && c.trim_end_matches('ʷ') != "h"
        })
        .collect()
}

/// The one-to-one homophone fold the gemination table is keyed by
/// (ሠ → ሰ, ጸ → ፀ, ዐ ዓ ኣ → አ, the h rows → ሀ): positions are kept.
pub fn fold(c: char) -> char {
    match c {
        'ሠ' => 'ሰ', 'ሡ' => 'ሱ', 'ሢ' => 'ሲ', 'ሣ' => 'ሳ', 'ሤ' => 'ሴ', 'ሥ' => 'ስ', 'ሦ' => 'ሶ',
        'ጸ' => 'ፀ', 'ጹ' => 'ፁ', 'ጺ' => 'ፂ', 'ጻ' => 'ፃ', 'ጼ' => 'ፄ', 'ጽ' => 'ፅ', 'ጾ' => 'ፆ',
        'ዐ' => 'አ', 'ዑ' => 'ኡ', 'ዒ' => 'ኢ', 'ዓ' => 'አ', 'ዔ' => 'ኤ', 'ዕ' => 'እ', 'ዖ' => 'ኦ', 'ኣ' => 'አ',
        'ሃ' => 'ሀ', 'ሐ' => 'ሀ', 'ሑ' => 'ሁ', 'ሒ' => 'ሂ', 'ሓ' => 'ሀ', 'ሔ' => 'ሄ', 'ሕ' => 'ህ', 'ሖ' => 'ሆ',
        'ኀ' => 'ሀ', 'ኁ' => 'ሁ', 'ኂ' => 'ሂ', 'ኃ' => 'ሀ', 'ኄ' => 'ሄ', 'ኅ' => 'ህ', 'ኆ' => 'ሆ',
        'ኸ' => 'ሀ', 'ኹ' => 'ሁ', 'ኺ' => 'ሂ', 'ኻ' => 'ሀ', 'ኼ' => 'ሄ', 'ኽ' => 'ህ', 'ኾ' => 'ሆ',
        _ => c,
    }
}

/// Optional Amharic gemination layer: an unwritten long consonant is a property of
/// the word, not of the script, so it needs data. One optional file in the data
/// directory: `am-gem.tsv`, `word<TAB>word with U+135F after each long letter`.
/// A word found in the table gets its marks; every other word keeps the plain
/// reading. `$POLYG2P_AM_GEM=0` switches the layer off.
///
/// Without the table nothing changes: [`Gem::apply`] returns at once.
pub struct Gem {
    table: Option<std::collections::HashMap<String, Vec<bool>>>,
    verbs: Option<Verbs>,
    suffixes: Option<Suffixes>,
    /// the verb forms by root and type; always there unless the layer is switched off
    roots: Option<&'static crate::eth_verbs::EthVerbs>,
}

/// The long letters of an everyday word, with or without a preposition (ከስድስት); the optional table does not list them all.
fn everyday(w: &str) -> Option<Vec<bool>> {
    const WORDS: &str = "እኛ፟ እሱ፟ እሷ፟ እነ፟ሱ፟ ሁሉ፟ ሁሉ፟ም ስድ፟ስት ስም፟ንት አዲ፟ስ አዳ፟ዲስ አለ፟ አሉ፟ አለ፟ው አሉ፟ት አለ፟በ፟ት የለ፟ም የሉ፟ም የላ፟ቸ፟ውም አይደለ፟ም ያለ፟ ያሉ፟ ያለ፟ው ያሉ፟ት ካለ፟ ካሉ፟ ካለ፟ው ካሉ፟ት ባሉ፟ ትል፟ቅ ትል፟ቋ \
        ትን፟ሽ ትን፟ሹ ትናን፟ሽ እና፟ እና፟ም እና፟ንተ ያን፟ን ናቸ፟ው ብቻ፟ ትክክ፟ል ትክክ፟ለኛ፟ በኩ፟ል ከፍ፟ ረጅ፟ም አጭ፟ር ቀላ፟ል ፈጣ፟ን ታላ፟ቅ ውድ፟ ዋና፟ ቀይ፟ ነጭ፟ ቢጫ፟ አስ፟ር እና፟ት አባ፟ት አያ፟ት ብር፟ በር፟ ልብ፟ ውሻ፟ ድመ፟ት ዳቦ፟ ቡና፟ \
        ህግ፟ ህጎ፟ች፟ ህጋ፟ዊ ክሶ፟ች፟ ክል፟ል ውድድ፟ር ጉዳ፟ይ በሽ፟ታ ዝግጅ፟ት ማስረጃ፟ አቅጣጫ፟ አውራጃ፟ ሩጫ፟ ቀጥ፟ታ መጨረ፟ሻ አየ፟ አወ፟ቀ ተመል፟ሶ ተከት፟ሎ መጠበ፟ቅ ይቻ፟ላል ይባ፟ላል ይባ፟ላሉ፟ ይወዳ፟ል ያነባ፟ል አልፈል፟ግም ነፋስ እንደገና ወንድም፟ ምልክ፟ት ድርጅ፟ት ድርጅ፟ቱ ድርጅ፟ቶች ሁለቱ፟ ሁለተ፟ኛ፟ \
        አለ፟ኝ አለ፟ን አላ፟ት አላ፟ች፟ሁ አለ፟ህ አለ፟ሽ አላ፟ቸ፟ው አለ፟ች፟ አለ፟ብ፟ኝ አለ፟ብ፟ን አለ፟ባ፟ት አለ፟ባ፟ቸ፟ው አለ፟በ፟ት ያለ፟ኝ ያለ፟ን ያላ፟ት ያላ፟ች፟ሁ ያለ፟ህ ያለ፟ሽ ያላ፟ቸ፟ው ያለ፟ች፟ ያለ፟ብ፟ኝ ያለ፟ብ፟ን ያለ፟ባ፟ት ያለ፟ባ፟ቸ፟ው ያለ፟በ፟ት ካለ፟ኝ ካለ፟ን ካላ፟ት ካላ፟ች፟ሁ ካለ፟ህ ካለ፟ሽ ካላ፟ቸ፟ው ካለ፟ች፟ ካለ፟ብ፟ኝ ካለ፟ብ፟ን ካለ፟ባ፟ት ካለ፟ባ፟ቸ፟ው ካለ፟በ፟ት ባለ፟ኝ ባለ፟ን ባላ፟ት ባላ፟ች፟ሁ ባለ፟ህ ባለ፟ሽ ባላ፟ቸ፟ው ባለ፟ች፟ ባለ፟ብ፟ኝ ባለ፟ብ፟ን ባለ፟ባ፟ት ባለ፟ባ፟ቸ፟ው ባለ፟በ፟ት ስላለ፟ኝ ስላለ፟ን ስላላ፟ት ስላላ፟ች፟ሁ ስላለ፟ህ ስላለ፟ሽ ስላላ፟ቸ፟ው ስላለ፟ች ስላለ፟ብ፟ኝ ስላለ፟ብ፟ን ስላለ፟ባ፟ት ስላለ፟ባ፟ቸ፟ው ስላለ፟በ፟ት እንዳለ፟ኝ እንዳለ፟ን እንዳላ፟ት እንዳላ፟ች፟ሁ እንዳለ፟ህ እንዳለ፟ሽ እንዳላ፟ቸ፟ው እንዳለ፟ች እንዳለ፟ብ፟ኝ እንዳለ፟ብ፟ን እንዳለ፟ባ፟ት እንዳለ፟ባ፟ቸ፟ው እንዳለ፟በ፟ት እያለ፟ኝ እያለ፟ን እያላ፟ት እያላ፟ች፟ሁ እያለ፟ህ እያለ፟ሽ እያላ፟ቸ፟ው እያለ፟ች፟ እያለ፟ብ፟ኝ እያለ፟ብ፟ን እያለ፟ባ፟ት እያለ፟ባ፟ቸ፟ው እያለ፟በ፟ት የለ፟ውም የላ፟ትም የለ፟ኝም የለ፟ንም የላ፟ች፟ሁም የለ፟ህም የለ፟ሽም የለ፟በ፟ትም የለ፟ባ፟ቸ፟ውም የለ፟ብ፟ንም የለ፟ች፟ም \
        ምቹ፟ እኮ፟ ከዛ፟ ከዚ፟ያ እሳ፟ቸ፟ው ወሎ፟ ጋሻ፟ ውሳ፟ኔ ጥያ፟ቄ ነጋ፟ዴ ጭም፟ር እነ፟ ጉዳ፟ዮች፟ ስደ፟ተኛ፟ \
        ህሊ፟ና ፀጥ፟ታ ተከት፟ለው ተከት፟ላ ተከት፟ለዋል ተከት፟ሏል ተከት፟ለን ጎላ፟ የጎላ፟ ጋብቻ፟ ምትክ፟ ጥይ፟ት ጥይ፟ቶች፟ የሚ፟ባ፟ል በሚ፟ባ፟ል ለሚ፟ባ፟ል ከሚ፟ባ፟ል መከ፟ላከያ መመ፟ሳጠር እሳ፟ቤ ብቸ፟ኛ፟ ትጥ፟ቅ መላ፟ አካ፟ባቢ አካ፟ባቢው አካ፟ባቢዎች፟ ሀሳ፟ብ ሀሳ፟ቡ ሀሳ፟ቦች፟ ውጭ፟ ውጪ፟ የሚ፟ታ፟ወ፟ቅ የሚ፟ታ፟ወ፟ቀው የሚ፟ታ፟ወ፟ቁት የሚ፟ታ፟ወ፟ቁ ይታ፟ወ፟ቃል ሰራ፟ተኛ፟ ሰራ፟ተኛ፟ው ሰራ፟ተኞ፟ች፟ ይጠቁ፟ማል ይጠቁ፟ማሉ፟ ብልሹ፟ ሽብ፟ር ጥሪ፟ ጥንቃ፟ቄ መካ፟ሄድ መካ፟ሄዱ ፍሳ፟ሽ ታላ፟ቁ መመ፟ልከት ቅድ፟ስት መነ፟ሻ ኩ፟ሉ ጦርነ፟ት ጦርነ፟ቱ ጦርነ፟ቶች፟ እያሳ፟የ ባሳለ፟ፍነው ያለ፟ፈው ባለ፟ፈው ድም፟ር ድም፟ሩ ተገነባ፟ የተገነባ፟ የተገነባ፟ው የተገነቡ፟ እየ፟ተገነባ፟ እየ፟ተገነቡ፟ ህገ፟መንግስት ህገ፟መንግስቱ \
        ዮሀን፟ስ መኝ፟ታ ረጃጅ፟ም ዋነ፟ኛ፟ አቋ፟ራጭ ክል፟ሎች፟ ምክክ፟ር ንግግ፟ር ህክ፟ምና፟ አሰ፟ራር ግል፟ ግሌ፟ ግሉ፟ ቅጥ፟ር ይገ፟ባ፟ል ይገ፟ባ፟ቸ፟ዋል ይገ፟ባ፟ዋል ይገ፟ባ፟ናል ይገ፟ባ፟ሀል ይገ፟ባ፟ኛል ታሰ፟ረ ታሰ፟ሩ የታሰ፟ሩ የታሰ፟ሩት የታሰ፟ረው ማሰ፟ብ ለማሰ፟ብ ቆይ፟ቶ ቆየ፟ ቆዩ፟ መቆየ፟ት መቆየ፟ቱ መቆየ፟ቱን ቢባ፟ል ሲባ፟ል እንዲባ፟ል የሚ፟ባ፟ል የሚ፟ባ፟ለው የጎደ፟ለ የጎደ፟ለው ይኼን፟ን ኢትዮጵ፟ያ ኢትዮጵ፟ያዊ ኢትዮጵ፟ያውያን \
        ደብዳቤ፟ ዝግጁ፟ ገና፟ ህግ፟ም ህጉ፟";
    static M: std::sync::OnceLock<std::collections::HashMap<String, Vec<bool>>> = std::sync::OnceLock::new();
    let words = M.get_or_init(|| Gem::parse_table(&WORDS.split_whitespace().map(|w| format!("\t{w}\n")).collect::<String>()));
    with_affixes(words, w)
}

/// The marks of a listed word that stands behind a preposition or before an ending.
pub fn with_affixes(words: &std::collections::HashMap<String, Vec<bool>>, w: &str) -> Option<Vec<bool>> {
    const ENDINGS: &str = "ን ም ና ው ውን ዎች፟ ዎች፟ን ዎቹ፟ ዎቹ፟ን ዎቻ፟ቸው ዎቻ፟ችን ዊ ነ፟ት ነ፟ቱ ዋ ዋን ዬ";
    // a preposition, and an ending behind a word of three letters or more (ከውሳኔው, የሁለተኛው)
    ["", "የ", "በ", "ለ", "ከ", "እንደ", "ስለ"].iter().find_map(|p| {
        let rest = w.strip_prefix(p)?;
        let mut f = vec![false; p.chars().count()];
        if let Some(m) = words.get(rest) {
            f.extend(m);
            return Some(f);
        }
        ENDINGS.split(' ').find_map(|e| {
            let plain = e.replace('\u{135F}', "");
            let stem = rest.strip_suffix(plain.as_str()).filter(|s| s.chars().count() >= 3)?;
            let m = words.get(stem)?;
            let mut f = f.clone();
            f.extend(m);
            for c in e.chars() {
                match c {
                    '\u{135F}' => *f.last_mut()? = true,
                    _ => f.push(false),
                }
            }
            // and: -ɨnːa behind a consonant
            if e == "ና" && stem.chars().last().and_then(fidel).is_some_and(|x| x.2.is_empty()) {
                *f.last_mut()? = true;
            }
            Some(f)
        })
    })
}

/// The long letters that hold for every stem. The auxiliary of the compound imperfective has a long l (እሄዳለሁ ɨhedalːəhu,
/// ይጫወታሉ jɨʧʼawətalːu, ትሄዳለች, እንሄዳለን, ትሄዳላችሁ), and ñ before a vowel is long inside a word (ሰኞ səɲːo).
fn regular(l: &[char]) -> Vec<usize> {
    let n = l.len();
    if n < 2 {
        return Vec::new();
    }
    let order = |c: char| fidel(c).map_or("", |f| f.2);
    let mut long: Vec<usize> = (1..n).filter(|&i| matches!(fidel(l[i]), Some(("ɲ", _, v)) if !v.is_empty()) && !(l[i] == 'ኘ' && l.get(i + 1).is_some_and(|c| matches!(c, 'ት' | 'ቱ' | 'ቷ' | 'ታ'))) && (!order(l[i - 1]).is_empty() || l[i] == 'ኛ')).collect();
    if n >= 4 && matches!(l[0], 'እ' | 'ት' | 'ይ') {
        let aux = match l[n - 1] {
            'ሉ' => n - 1,
            'ሁ' if l[n - 2] == 'ች' && l[n - 3] == 'ላ' => n - 3,
            'ሁ' | 'ህ' | 'ሽ' | 'ች' | 'ን' if l[n - 2] == 'ለ' => n - 2,
            _ => 0,
        };
        if aux >= 2 && order(l[aux - 1]) == "a" {
            long.push(aux);
        }
    }
    // the plural ends in a long ʧ: ቤቶች betoʧː, ሰዎችም; and so do its forms with a vowel (the suffix rules have those)
    let plural = if n >= 3 && matches!(l[n - 1], 'ም' | 'ና' | 'ን') && l[n - 2] == 'ች' { n - 2 } else { n - 1 };
    if plural >= 2 && l[plural] == 'ች' && order(l[plural - 1]) == "o" {
        long.push(plural);
    }
    // "and", and nouns in -ና behind a consonant: ሰላምና səlamɨnːa, ትምህርትና, ብልፅግና, ሙስና; ፖለቲካዊና, ኢትዮጵያና
    if n >= 3 && l[n - 1] == 'ና' && (order(l[n - 2]).is_empty() || l[n - 2] == 'ዊ' || l[n - 2] == 'ያ' && n >= 5) {
        const SHORT: [&str; 8] = ["ሙስና", "አምና", "ደህና", "ደሕና", "ጀግና", "ኩሽና", "ቻይና", "ሳውና"];
        let w: String = l.iter().collect();
        if !SHORT.iter().any(|s| w.ends_with(s)) {
            long.push(n - 1);
        }
    }
    // -(ɨ)nːət makes abstract nouns (FSI Amharic Basic Course, unit 26): መሪነት mərinːət, አንድነት andɨnːət; not in words of a root with n
    let w: String = l.iter().collect();
    if let Some(b) = ["", "ን", "ም", "ና", "ንም", "ንና"].iter().find_map(|e| w.strip_suffix(e).filter(|b| b.ends_with("ነት"))).or_else(|| ["ነቱ", "ነቱን", "ነቷ", "ነታቸው", "ነታቸውን", "ነታችን", "ነታችንን"].iter().find(|e| w.ends_with(**e)).map(|_| w.as_str())) {
        const ROOTS: [&str; 13] = ["ፍጥነት", "እምነት", "እውነት", "አይነት", "ዓይነት", "ሁነት", "ኩነት", "ገነት", "ጭነት", "ክህነት", "ብክነት", "ሆነት", "ኮነት"];
        let at = b.chars().rev().position(|c| c == 'ነ').map_or(0, |k| b.chars().count() - 1 - k);
        let root: String = l[..at].iter().collect::<String>() + "ነት";
        if at >= 2 && !ROOTS.iter().any(|r| root.ends_with(r)) {
            long.push(at);
        }
    }
    // she: ሄደች hedəʧː, ትሄዳለች; you all: -ላችሁ -aʧːɨhu; their: -ቸው -aʧːəw, and them after a verb (ነገርኳቸው nä́ggärhw-áččäw,
    // Voigt 2019, Aethiopica 22, on stress in Amharic)
    if l[n - 1] == 'ች' && order(l[n - 2]) == "ə" {
        long.push(n - 1);
    }
    for (end, at) in [("ችሁ", 2), ("ችሁም", 3), ("ቸው", 2), ("ቸውን", 3), ("ቸውም", 3), ("ቸዋል", 3)] {
        if n > at && l.iter().rev().take(at).eq(end.chars().rev().collect::<Vec<_>>().iter()) && order(l[n - at - 1]) == "a" {
            long.push(n - at);
        }
    }
    // to be: ነበር nəbːər, ስለነበር, የነበሩ
    if let Some(i) = l.windows(3).position(|w| w[0] == 'ነ' && w[1] == 'በ' && matches!(w[2], 'ር' | 'ሩ' | 'ረ')) {
        if matches!(l[..i].iter().collect::<String>().as_str(), "" | "የ" | "በ" | "ከ" | "ለ" | "ስለ" | "እንደ" | "አል" | "ያል") {
            long.push(i + 1);
        }
    }
    // the passive of a verb that begins with a vowel: ይታወቃል jɨtːawəkʼal, የሚታይ, መታወቅ
    if let Some(k) = ["ይታ", "መታ", "የሚታ"].iter().find(|b| starts(l, b)).map(|b| b.chars().count() - 1).filter(|k| n > k + 1) {
        long.push(k);
    }
    // the relative marker before a present: የሚሄድ jəmːihed, የምትሄድ, በማይሄድ, እንደሚሉ. Not a noun after a preposition (የሚኒስትር, የምንጭ)
    const BEFORE: [&str; 10] = ["እንደ", "እስከ", "ስለ", "ወደ", "ከየ", "በየ", "የ", "በ", "ከ", "ለ"];
    // the beginnings of nouns, long enough to leave the verbs alone (የሚናገር, የሚካሄድ, የሚሳተፍ, የሚስማማ, የምንጨርስ, የምትክድ)
    const NOUNS: &[&str] = &[
        "ሚኒ", "ሚንስት", "ሚንስቴ", "ሚስት", "ሚስጥ", "ሚስማር", "ሚስዮ", "ሚዲያ", "ሚዲተ", "ሚሊ", "ሚልዮ", "ሚልየ", "ሚዛን", "ሚካኤ", "ሚያዝያ", "ሚሳኤ", "ሚሳይ", "ሚላኖ", "ሚሼ", "ሚችጋ", "ሚሲ", "ሚክሮ", "ሚክስ", "ሚቶ", "ሚጥሚ", "ሚዜ", "ሚዳቋ",
        "ማይልስ", "ማይሎ", "ማይክ", "ማይነስ", "ማይምነ", "ምትሀት", "ምንም", "ምንድን", "ምንዛሪ", "ምንዛሬ", "ምንጣፍ", "ምንጣፎ", "ምንጮ", "ምንጩ", "ምንጫቸ", "ምንጫች", "ምንጭነ", "ምትካቸ", "ምትካች", "ምትክነ",
    ];
    // whole nouns, some with a verb that begins the same way
    const WHOLE: &[&str] = &["ሚና", "ሚናው", "ሚናቸው", "ማይል", "ማይም", "ምንጭ", "ምንጭና", "ምንጭም", "ምንጯ", "ምትክ", "ምትኩ", "ምትኳ"];
    if let Some(k) = BEFORE.iter().find(|b| starts(l, b)).map(|b| b.chars().count()) {
        let rest = &l[k..];
        let marker = rest.len() >= 3 && (starts(rest, "ሚ") || starts(rest, "ማይ") || starts(rest, "ምት") || starts(rest, "ምን")) || rest.len() == 2 && rest[0] == 'ሚ';
        if marker && !NOUNS.iter().any(|w| starts(rest, w)) && !WHOLE.iter().any(|w| w.chars().eq(rest.iter().copied())) {
            long.push(k);
        }
        // በዚህ bəzːih, ስለዚህ, ከዚያ
        if rest.len() >= 2 && rest[0] == 'ዚ' && matches!(rest[1], 'ህ' | 'ያ' | 'ሁ') {
            long.push(k);
        }
    }
    // እዚህ ɨzːih, እነዚህ ɨnːəzːih
    for (w, at) in [("እዚህ", &[1][..]), ("እዚያ", &[1]), ("እዚሁ", &[1]), ("እነዚህ", &[1, 2]), ("እነዚያ", &[1, 2])] {
        if starts(l, w) {
            long.extend(at);
        }
    }
    // behind a preposition or not: mutual nouns (ውይይት wɨjɨjːɨt, ቁጥጥር kʼutʼɨtʼːɨr), nouns of manner (አመራር amːərar, አፈፃፀም afːəsʼasʼəm) and
    // verbal nouns in -e (ውሳኔ wɨsːane, ስያሜ). Recordings of 144 such words have the long consonant in 138 (docs/results/am.md)
    for o in [0, usize::from(n > 4 && matches!(l[0], 'የ' | 'በ' | 'ለ' | 'ከ'))] {
        let w = &l[o..];
        let same = |i: usize, j: usize| matches!((fidel(w[i]), fidel(w[j])), (Some(a), Some(b)) if a.0 == b.0 && a.1 == b.1);
        let k = w.len();
        if (4..=6).contains(&k) && (order(w[0]).is_empty() || order(w[0]) == "u") && order(w[1]).is_empty() && order(w[2]).is_empty() && same(1, 2) && !same(0, 1) && !starts(w, "ምክክ") && !starts(w, "ስምም") && !starts(w, "ክፍፍ") {
            long.push(o + 2);
        }
        if (4..=7).contains(&k) && w[0] == 'አ' && order(w[1]) == "ə" && order(w[2]) == "a" && same(2, 3) && order(w[k - 1]) != "ə" && !starts(w, "አመታት") {
            long.push(o + 1);
        }
        if k == 3 && order(w[0]).is_empty() && order(w[1]) == "a" && order(w[2]) == "e" && !starts(w, "ቅዳሜ") {
            long.push(o + 1);
        }
    }
    // the continuous እየሄደ ɨjːəhedə; not እየሱስ
    if n >= 4 && starts(l, "እየ") && !starts(l, "እየሱስ") && !starts(l, "እየሩ") {
        long.push(1);
    }
    long
}

/// A past in -ə or -əʧ whose root the verb table does not have: the last but one consonant is long when it and the letter
/// before it have ə (ተከተለ təkətːələ, ተሽከረከረ, እንደነበረ ɨndənəbːərə). Words with other vowels there have no such rule.
fn perfect(l: &[char]) -> Option<usize> {
    let l = if l.last() == Some(&'ች') { &l[..l.len() - 1] } else { l };
    let n = l.len();
    let first = |c: char| fidel(c).is_some_and(|f| f.2 == "ə" && !f.1 && f.0 != "ʔ");
    (n >= 4 && l[n - 3..].iter().all(|&c| first(c))).then(|| n - 2)
}

impl Gem {
    pub fn load(data_dir: Option<&std::path::Path>) -> Self {
        if std::env::var_os("POLYG2P_AM_GEM").is_some_and(|v| v == "0") {
            return Gem { table: None, verbs: None, suffixes: None, roots: None };
        }
        let table = data_dir.and_then(|d| std::fs::read_to_string(d.join("am-gem.tsv")).ok()).map(|t| Self::parse_table(&t));
        let verbs = data_dir.and_then(|d| std::fs::read_to_string(d.join("am-verbs.tsv")).ok()).map(|t| Verbs::parse(&t));
        let suffixes = data_dir.and_then(|d| std::fs::read_to_string(d.join("am-suffix.tsv")).ok()).map(|t| Suffixes::parse(&t));
        Gem { table, verbs, suffixes, roots: Some(crate::eth_verbs::EthVerbs::amharic()) }
    }

    pub fn from_table(table: Option<&str>) -> Self {
        Gem { table: table.map(Self::parse_table), verbs: None, suffixes: None, roots: None }
    }

    /// The word table and the verb rules ([`Verbs`], `am-verbs.tsv`) given as text.
    pub fn from_packs(table: Option<&str>, verbs: Option<&str>) -> Self {
        Gem { table: table.map(Self::parse_table), verbs: verbs.map(Verbs::parse), suffixes: None, roots: None }
    }

    /// Adds the suffix rules ([`Suffixes`], `am-suffix.tsv`) given as text.
    pub fn with_suffix_pack(mut self, suffixes: Option<&str>) -> Self {
        self.suffixes = suffixes.map(Suffixes::parse);
        self
    }

    fn parse_table(t: &str) -> std::collections::HashMap<String, Vec<bool>> {
        let mut m = std::collections::HashMap::new();
        for l in t.lines() {
            let Some((_, marked)) = l.split_once('\t') else { continue };
            let (mut word, mut long) = (String::new(), Vec::new());
            for c in marked.chars() {
                if c == '\u{135F}' {
                    if let Some(x) = long.last_mut() {
                        *x = true;
                    }
                } else if fidel(c).is_some() {
                    word.push(fold(c));
                    long.push(false);
                }
            }
            m.entry(word).or_insert(long);
        }
        m
    }

    pub fn is_empty(&self) -> bool {
        self.table.is_none() && self.verbs.is_none() && self.suffixes.is_none() && self.roots.is_none()
    }

    /// Flags (one per fidel letter) for every word; a word the table does not know has none.
    pub fn flags(&self, words: &[&str]) -> Vec<Vec<bool>> {
        // without an optional file the answer depends on the word alone, and text repeats its words
        let built_in = self.table.is_none() && self.verbs.is_none() && self.suffixes.is_none() && self.roots.is_some();
        words
            .iter()
            .map(|w| {
                let l: Vec<char> = w.chars().filter(|&c| fidel(c).is_some()).collect();
                if built_in && (1..32).contains(&l.len()) {
                    let bits = crate::memo::number("am-long", w, || self.word_flags(&l).iter().enumerate().map(|(i, &x)| usize::from(x) << i).sum());
                    return (0..l.len()).map(|i| bits >> i & 1 == 1).collect();
                }
                self.word_flags(&l)
            })
            .collect()
    }

    fn word_flags(&self, l: &[char]) -> Vec<bool> {
        let kl: Vec<char> = l.iter().map(|&c| fold(c)).collect();
        let key: String = kl.iter().collect();
        // a word the table lists keeps the table's marks (even none); the verb and suffix rules only see the others
        let mut f = match everyday(&key).or_else(|| self.table.as_ref()?.get(&key).cloned()) {
            Some(f) => f,
            None => {
                let mut f = (self.roots.and_then(|r| r.marks(&kl)))
                    .or_else(|| self.verbs.as_ref().map(|v| v.flags(&key)))
                    .unwrap_or_else(|| vec![false; l.len()]);
                if let Some(s) = &self.suffixes {
                    for i in s.marks(&kl) {
                        f[i] = true;
                    }
                }
                if !f.iter().any(|&x| x) {
                    if let Some(i) = perfect(&kl) {
                        f[i] = true;
                    }
                }
                for i in regular(&kl) {
                    f[i] = true;
                }
                f
            }
        };
        // the built-in rules are completed by what is heard; a word of the optional table keeps its marks
        if self.roots.is_some() && self.table.as_ref().is_none_or(|t| !t.contains_key(&key)) {
            crate::am_length::mark(&key, &kl, &mut f);
        }
        for (x, ok) in f.iter_mut().zip(guards(l)) {
            *x = *x && ok;
        }
        f
    }

    /// Rewrites `ph` of every word that has a long letter. Runs after [`join`].
    pub fn apply(&self, outs: &mut [Out]) {
        if self.is_empty() || outs.is_empty() {
            return;
        }
        let words: Vec<&str> = outs.iter().map(|o| o.src.as_str()).collect();
        let mut flags = self.flags(&words);
        // two readings of one spelling: ይሰጣል jɨsətʼal, jɨsːətʼːal; አለ alə, alːə
        for (i, at, long) in crate::am_context::decide(outs) {
            for k in at {
                if let Some(x) = flags[i].get_mut(k) {
                    *x = long;
                }
            }
        }
        for (o, f) in outs.iter_mut().zip(flags) {
            if f.iter().any(|&x| x) {
                o.ph = word_gem(&o.src, &f);
            }
        }
    }
}

/// Prefixes a noun may carry (prepositions) and what a verb form starts with after them: the possessive
/// rule reads a word as a noun only when no reading of the leading prepositions is followed by a verb prefix.
const NOUN_PREP: [&str; 12] = ["", "በ", "ከ", "ለ", "የ", "ስለ", "እንደ", "እስከ", "ወደ", "ከየ", "በየ", "ለየ"];
const VERB_PREFIX: [&str; 20] =
    ["ሚ", "ሊ", "ይ", "ሲ", "ያ", "ል", "እንዲ", "እንዳ", "ም", "ስ", "ት", "ን", "እ", "አ", "ተ", "እየ", "አል", "አይ", "ባ", "ካ"];

fn nounish(l: &[char]) -> bool {
    NOUN_PREP.iter().all(|p| {
        let n = p.chars().count();
        !starts(l, p) || !VERB_PREFIX.iter().any(|v| starts(&l[n..], v))
    })
}

enum Prev {
    Any,
    /// the letter before the core ends in one of these vowels (`ɨ` = sixth order)
    Vowels(Vec<String>),
    /// the letter before the core is one of these and the word reads as a noun ([`nounish`])
    NounLetters(Vec<char>),
}

struct SuffixRule {
    name: String,
    core: Vec<char>,
    pos: Vec<usize>,
    prev: Prev,
    tails: Vec<Vec<char>>,
    min_stem: usize,
}

/// Suffix rules (optional pack `am-suffix.tsv`): unwritten long consonants that a suffix carries whatever the stem is
/// (plural -očč and its clitics, possessive -aččäw / -aččɨn, conjunction -nna, -ñña, -nnät ...). A rule is a
/// closed suffix string, the letters of it that are long, the vowel of the letter before it and the clitic tails that may
/// follow; the marks stay inside the core. They apply to words the word table does not list, together with the
/// verb rules. Where the analysis is ambiguous (a verb prefix before the possessive) nothing is marked.
pub struct Suffixes {
    rules: Vec<SuffixRule>,
    /// `X` lines: rule name -> folded stems that end in the rule's core themselves (ቻይና, ፈተና: no -nna there)
    stems: Vec<(String, Vec<Vec<char>>)>,
}

impl Suffixes {
    /// `S<TAB>name<TAB>core<TAB>long offsets<TAB>prev<TAB>tails<TAB>min stem`; prev = `*` | `V:o,a` | `L:ታያ`; tails separated by `|`, `-` = none.
    /// `X<TAB>name<TAB>stems separated by |`: words (after a preposition `በ ከ ለ የ ...`) the rule leaves alone.
    pub fn parse(t: &str) -> Self {
        let mut rules = Vec::new();
        let mut stems = Vec::new();
        let fold_s = |s: &str| -> Vec<char> { s.chars().map(fold).collect() };
        for l in t.lines() {
            if l.starts_with('#') || l.trim().is_empty() {
                continue;
            }
            let a: Vec<&str> = l.split('\t').collect();
            if a.len() >= 3 && a[0] == "X" {
                stems.push((a[1].to_string(), a[2].split('|').filter(|x| !x.is_empty()).map(fold_s).collect()));
                continue;
            }
            if a.len() < 7 || a[0] != "S" {
                continue;
            }
            let prev = match a[4].split_once(':') {
                Some(("V", v)) => Prev::Vowels(v.split(',').map(str::to_string).collect()),
                Some(("L", v)) => Prev::NounLetters(fold_s(v)),
                _ => Prev::Any,
            };
            rules.push(SuffixRule {
                name: a[1].to_string(),
                core: fold_s(a[2]),
                pos: a[3].split(',').filter_map(|x| x.parse().ok()).collect(),
                prev,
                tails: a[5].split('|').map(|t| if t == "-" { Vec::new() } else { fold_s(t) }).collect(),
                min_stem: a[6].parse().unwrap_or(2),
            });
        }
        Suffixes { rules, stems }
    }

    /// The word, or the word after one of the prepositions of [`NOUN_PREP`], is a stem listed for rule `name`.
    fn listed(&self, name: &str, l: &[char]) -> bool {
        self.stems.iter().filter(|(n, _)| n == name).any(|(_, ws)| {
            ws.iter().any(|w| NOUN_PREP.iter().any(|p| starts(l, p) && l[p.chars().count()..] == w[..]))
        })
    }

    /// Indices of the long letters of a folded word (before the guards).
    fn marks(&self, l: &[char]) -> Vec<usize> {
        let n = l.len();
        let mut out = Vec::new();
        for r in &self.rules {
            for t in &r.tails {
                let sl = r.core.len() + t.len();
                if n < sl || l[n - sl..n - t.len()] != r.core[..] || l[n - t.len()..] != t[..] {
                    continue;
                }
                let st = n - sl;
                if st < r.min_stem.max(1) {
                    continue;
                }
                let ok = match &r.prev {
                    Prev::Any => true,
                    Prev::Vowels(vs) => fidel(l[st - 1]).is_some_and(|(_, _, v)| {
                        let v = if v.is_empty() { "ɨ" } else { v };
                        vs.iter().any(|x| x == v)
                    }),
                    Prev::NounLetters(ls) => ls.contains(&l[st - 1]) && nounish(l),
                };
                if ok && !self.listed(&r.name, l) {
                    out.extend(r.pos.iter().map(|p| st + p).filter(|&i| i < n));
                }
            }
        }
        out
    }
}

/// One slot of a verb template: a literal letter of the affix, or the `k`-th radical of the root
/// with the vowel order (empty = sixth) and labialization it is written with.
#[derive(Clone, PartialEq)]
enum Slot {
    X(char),
    R(usize, String, bool),
}

struct Key {
    cell: u32,
    slots: Vec<Slot>,
    long: Vec<usize>,
}

/// Verb rules (optional pack `am-verbs.tsv`, derived from the Armbruster verb tables): unwritten long
/// consonants of the forms of a verb whose root is in the pack's root list, for roots the word table
/// does not know. A template is a cell of the verb table (perfect, imperfect, jussive, ...) with the root
/// radicals as variables; it marks a letter only where at least 90% of the verbs that share the template
/// agree (type A and type B verbs differ in the imperfect, so there nothing is marked). A word is read
/// after stripping a prefix chain (`የ በ ለ ከ ስለ እንደ እስከ ወደ እንዲ` + `አል እየ`, or the person-replacing
/// `ሲ ሚ አይ እንዲ እንዳይ`) and a suffix chain (object and clitic); the person endings of the last radical
/// come from [`ENDINGS`]. When two readings disagree nothing is marked.
pub struct Verbs {
    roots: std::collections::HashSet<Vec<String>>,
    keys: Vec<Key>,
    pre: Vec<(Vec<char>, bool)>,
    suf: std::collections::HashSet<String>,
}

const PREP: [&str; 11] = ["", "የ", "በ", "ለ", "ከ", "ስለ", "እንደ", "እስከ", "ወደ", "እንዲ", "ስለሚ"];
const AUXP: [&str; 3] = ["", "አል", "እየ"];
const PREP_R0: [&str; 9] = ["", "የ", "በ", "ለ", "ከ", "ስለ", "እንደ", "እስከ", "ወደ"];
const AUXR: [&str; 5] = ["ሲ", "ሚ", "አይ", "እንዲ", "እንዳይ"];
const OBJ: [&str; 19] = ["", "ው", "ዋ", "ሽ", "ህ", "ኝ", "ት", "ን", "ሁ", "ቸው", "ችሁ", "ችን", "ሽው", "ዎ", "ት", "ልኝ", "ላት", "ለት", "ልን"];
const CLI: [&str; 5] = ["", "ም", "ና", "ስ", "ን"];
/// (vowel of the last radical, letters after it) in a template -> the endings the running text may carry instead.
const ENDINGS: [(&str, &str, &[(&str, &str)]); 3] = [
    ("ə", "", &[("ə", ""), ("ə", "ች"), ("", "ኩ"), ("", "ክ"), ("", "ህ"), ("", "ሽ"), ("", "ን"), ("", "ኩት"), ("", "ኩህ"), ("u", ""), ("", "ኩሽ")]),
    ("a", "ል", &[("a", "ል"), ("a", "ለች"), ("a", "ለሁ"), ("a", "ለን"), ("a", "ሉ"), ("a", "ሎች")]),
    ("", "", &[("", ""), ("u", ""), ("i", ""), ("", "ኡ")]),
];

fn person(c: char) -> &'static str {
    match c {
        'ይ' => "ይትእን",
        'ያ' => "ያታአና",
        _ => "",
    }
}

impl Verbs {
    pub fn parse(t: &str) -> Self {
        let (mut roots, mut keys) = (std::collections::HashSet::new(), Vec::new());
        for l in t.lines() {
            if l.starts_with('#') || l.trim().is_empty() {
                continue;
            }
            let a: Vec<&str> = l.split('\t').collect();
            match a[0] {
                "R" if a.len() >= 2 => {
                    roots.insert(a[1].split(' ').map(str::to_string).collect::<Vec<_>>());
                }
                "K" if a.len() >= 4 => {
                    let slots: Vec<Slot> = a[2]
                        .split(' ')
                        .filter_map(|t| {
                            let mut ch = t.chars();
                            match ch.next()? {
                                'X' => Some(Slot::X(ch.next()?)),
                                'R' => {
                                    let f: Vec<&str> = ch.as_str().split(':').collect();
                                    Some(Slot::R(f.first()?.parse().ok()?, f.get(1)?.to_string(), *f.get(2)? == "1"))
                                }
                                _ => None,
                            }
                        })
                        .collect();
                    let long = a[3].split(',').filter_map(|x| x.parse().ok()).collect();
                    keys.push(Key { cell: a[1].parse().unwrap_or(0), slots, long });
                }
                _ => {}
            }
        }
        let mut pre = std::collections::BTreeSet::new();
        for p in PREP {
            for q in AUXP {
                pre.insert((format!("{p}{q}"), false));
            }
        }
        for p in PREP_R0 {
            for q in AUXR {
                pre.insert((format!("{p}{q}"), true));
            }
        }
        let pre = pre.into_iter().map(|(s, r)| (s.chars().collect(), r)).collect();
        let mut suf = std::collections::HashSet::new();
        for o in OBJ {
            for c in CLI {
                suf.insert(format!("{o}{c}"));
            }
        }
        Verbs { roots, keys, pre, suf }
    }

    /// Long letters (one flag per fidel letter) of a folded word, none when no verb reading or when the readings disagree.
    pub fn flags(&self, key: &str) -> Vec<bool> {
        let l: Vec<char> = crate::chars::vec(&key);
        let mut flags = vec![false; l.len()];
        let marks = self.marks(&l);
        if let Some(m) = marks {
            for i in m {
                if i < flags.len() {
                    flags[i] = true;
                }
            }
        }
        flags
    }

    fn marks(&self, l: &[char]) -> Option<std::collections::BTreeSet<usize>> {
        let seg: Vec<(&str, bool, &str)> = l.iter().filter_map(|&c| fidel(c)).collect();
        if seg.len() != l.len() {
            return None;
        }
        // (base consonant, labialized, vowel) as the templates were learnt
        let lt: Vec<(&str, bool, &str)> = seg.iter().map(|&(c, lab, v)| (c.trim_end_matches('ʷ'), lab || c.ends_with('ʷ'), v)).collect();
        let mut readings: Vec<std::collections::BTreeSet<usize>> = Vec::new();
        for (p, repl) in &self.pre {
            if l.len() < p.len() || l[..p.len()] != p[..] {
                continue;
            }
            let o = p.len();
            for k in &self.keys {
                let mut slots: &[Slot] = &k.slots;
                if *repl {
                    if !matches!(k.cell, 2..=4) || slots.first() != Some(&Slot::X('ይ')) {
                        continue;
                    }
                    slots = &slots[1..];
                }
                let Some(lr) = slots.iter().rposition(|s| matches!(s, Slot::R(..))) else { continue };
                let head = &slots[..lr];
                if l.len() - o < head.len() + 1 {
                    continue;
                }
                let mut got: Vec<Option<&str>> = vec![None; slots.len()];
                let mut ok = true;
                for (i, s) in head.iter().enumerate() {
                    let (ch, c) = (l[o + i], lt[o + i]);
                    match s {
                        Slot::X(x) => {
                            if !(ch == *x || (i == 0 && person(*x).contains(ch))) {
                                ok = false;
                                break;
                            }
                        }
                        Slot::R(r, v, lab) => {
                            if c.2 != v || c.1 != *lab {
                                ok = false;
                                break;
                            }
                            got[*r] = Some(c.0);
                        }
                    }
                }
                if !ok {
                    continue;
                }
                let Slot::R(fr, fv, flab) = &slots[lr] else { continue };
                let c = lt[o + head.len()];
                got[*fr] = Some(c.0);
                if c.1 != *flab {
                    continue;
                }
                let tail: Option<String> = slots[lr + 1..].iter().map(|s| if let Slot::X(x) = s { Some(*x) } else { None }).collect();
                let Some(tail) = tail else { continue };
                let rs: String = l[o + head.len() + 1..].iter().collect();
                let own = [(fv.as_str(), tail.as_str())];
                let ends: &[(&str, &str)] = ENDINGS.iter().find(|e| e.0 == fv && e.1 == tail).map(|e| e.2).unwrap_or(&own);
                let good = ends.iter().any(|&(v, t)| {
                    c.2 == v && (rs == t || (rs.starts_with(t) && self.suf.contains(&rs[t.len()..])))
                });
                if !good {
                    continue;
                }
                let nr = slots.iter().filter(|s| matches!(s, Slot::R(..))).count();
                let root: Option<Vec<String>> = (0..nr).map(|i| got[i].map(str::to_string)).collect();
                let Some(root) = root else { continue };
                if !self.roots.contains(&root) {
                    continue;
                }
                let sh = usize::from(*repl);
                readings.push(k.long.iter().filter(|&&i| o + i >= sh).map(|&i| o + i - sh).collect());
            }
        }
        let first = readings.first()?;
        if readings.iter().any(|r| r != first) {
            return Some(Default::default());
        }
        Some(first.clone())
    }
}

/// Context-free phonemes of one word: its fidel letters as one run (anything
/// else in the token is skipped).
pub fn word(lw: &str) -> String {
    word_gem(lw, &perfective_gem(lw))
}

/// The one gemination the spelling itself predicts: a triradical verb in the perfective 3rd person masculine
/// (or feminine, `-ች`) doubles its second radical in both the A and B classes (`ሰበረ` *säbbärä*, `ነገረ`
/// *näggärä*, `ሰበረች`). That form is three first-order letters (the C class has `a` after the first radical);
/// gutturals (`ሀ ሐ ኀ አ ዐ ኸ`) never geminate and carry `a`, so a word with one is left alone.
fn perfective_gem(lw: &str) -> Vec<bool> {
    let l: Vec<u32> = lw.chars().map(|c| c as u32).collect();
    let first_order = |c: u32| (0x1200..0x1358).contains(&c) && (c - 0x1200) % 8 == 0 && !matches!(c, 0x1200 | 0x1210 | 0x1280 | 0x12A0 | 0x12B8 | 0x12D0);
    let stem = match l.as_slice() {
        [a, b, c] | [a, b, c, 0x127D] => [*a, *b, *c],
        _ => return Vec::new(),
    };
    if stem.iter().all(|&c| first_order(c)) {
        vec![false, true, false]
    } else {
        Vec::new()
    }
}

/// [`word`] with the letters flagged in `gem` read as long consonants (`ː`).
pub fn word_gem(lw: &str, gem: &[bool]) -> String {
    let mut out = String::with_capacity(lw.len());
    run(lw, gem, &mut out);
    out
}

/// Ethiopic and typographic punctuation → the mark the output keeps, followed
/// by a space so that it never reads as a digit separator (`3፣4` is two
/// numbers). `Some(" ")` is a word boundary; `Some("")` deletes the character,
/// so the letters around it join: quotation marks, apostrophes, and the
/// combining marks (the Ethiopic gemination and vowel-length marks
/// U+135D..U+135F, and U+0300..U+036F).
fn punct(c: char) -> Option<&'static str> {
    Some(match c {
        '።' | '፨' | '…' => ". ",
        '፣' | '፤' | '፥' | '(' | ')' | '–' | '—' | ';' => ", ",
        '፦' => ": ",
        '፧' => "? ",
        '፡' | '፠' => " ",
        '«' | '»' | '“' | '”' | '‘' | '’' | '"' | '\'' | '\u{135D}'..='\u{135F}' | '\u{0300}'..='\u{036F}' => "",
        _ => return None,
    })
}

const KEPT: &[char] = &['.', ',', '?', '!', ':'];
/// Symbols the shared tokenizer hands to [`symbol`].
const SPOKEN: &[char] = &['%', '$', '€', '£', '₪', '¥', '₽', '&', '+', '@', '°', '='];

/// The punctuation pass that runs before the shared tokenizer.
///
/// * Ethiopic punctuation becomes `. , : ?`; the word space `፡` becomes a space.
/// * `፡፡` and `::`, the usual ways to type `።`, are a full stop; `፡-` is `፦`.
/// * Quotation marks, apostrophes and combining marks are deleted.
/// * Fidel, Latin letters, digits, `. , ? ! :`, white space and the symbols that
///   are read (`%`, currency signs, `&`, `°`) pass through. A Latin word goes to
///   the English engine; a space is put where fidel and Latin letters touch.
/// * Anything else is a space: hyphens and dashes, slashes, other scripts,
///   Ethiopic numerals.
pub fn marks(text: &str) -> String {
    marks_with(text, true, abbreviations())
}

/// [`marks`] without the Amharic numeral and abbreviation readings.
pub fn marks_plain(text: &str) -> String {
    marks_with(text, false, &[])
}

/// [`marks_plain`] with another abbreviation list (Tigrinya shares the punctuation pass).
pub fn marks_abbr(text: &str, abbr: &'static [(Vec<char>, String)]) -> String {
    marks_with(text, false, abbr)
}

fn marks_with(text: &str, read: bool, abbr: &'static [(Vec<char>, String)]) -> String {
    let src: Vec<char> = crate::chars::vec(&text);
    let mut s = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        if read && is_numeral(c) {
            // Ethiopic numerals become the digits they stand for, so that the shared number
            // code (and the prefix / suffix gluing: `፭ኛ` -> `5ኛ` -> `አምስተኛ`) reads them.
            let n = src[i..].iter().take_while(|&&d| is_numeral(d)).count();
            s.push_str(&numeral_value(&src[i..i + n]).to_string());
            i += n;
            continue;
        }
        if let Some((n, exp)) = abbr_at(&src, i, abbr) {
            s.push(' ');
            s.push_str(exp);
            s.push(' ');
            i += n;
            continue;
        }
        i += 1;
        if matches!(c, '፡' | ':') && src.get(i) == Some(&c) {
            while src.get(i) == Some(&c) {
                i += 1;
            }
            s.push_str(". ");
        } else if c == '፡' && s.ends_with(|d: char| d.is_ascii_digit()) && src.get(i..i + 2).is_some_and(|d| d.iter().all(char::is_ascii_digit)) {
            // a clock time typed with the Ethiopic word space: 10፡30
            s.push(':');
        } else if c == '፡' && src.get(i) == Some(&'-') {
            i += 1;
            s.push_str(": ");
        } else if let Some(p) = punct(c) {
            s.push_str(p);
        } else if is_latin(c) || in_run(c) {
            // a Latin word is read by the English engine (lib.rs `push_word`); where it is written
            // against fidel (`Googleን`) the two are split, so each script is read by its own engine
            if s.chars().next_back().is_some_and(|p| (is_latin(p) && in_run(c)) || (in_run(p) && is_latin(c))) {
                s.push(' ');
            }
            s.push(c);
        } else if c.is_ascii_digit() || c.is_whitespace() || KEPT.contains(&c) || SPOKEN.contains(&c) {
            s.push(c);
        } else if c.is_alphabetic() || crate::text::is_script_mark(c) && s.ends_with(|p: char| p.is_alphabetic() || crate::text::is_script_mark(p)) {
            // a word of another script (Москва) is read by the language of that script (lib.rs `other_script`)
            if s.ends_with(|p: char| is_latin(p) || in_run(p)) && c.is_alphabetic() {
                s.push(' ');
            }
            s.push(c);
        } else {
            s.push(' ');
        }
    }
    s
}

/// Ethiopic numeral signs: ፩-፱ (1-9), ፲-፺ (10-90), ፻ (100), ፼ (10 000), U+1369..U+137C.
fn is_numeral(c: char) -> bool {
    matches!(c as u32, 0x1369..=0x137C)
}

/// Value of a run of Ethiopic numerals (Unicode Standard, Ethiopic: ፻ multiplies the digits written
/// before it by 100 and ፼ by 10 000; a bare sign means one: `፻` 100, `፼` 10 000;
/// `፬፻፸፭` 475, `፰፼፴፮፻፺፪` 83 692, `፼፼` 10^8).
pub fn numeral_value(run: &[char]) -> u128 {
    let (mut total, mut group, mut small) = (0u128, 0u128, 0u128);
    for &c in run {
        let v = c as u32 - 0x1369; // 0..=8 digits, 9..=17 tens, 18 hundred, 19 myriad
        match v {
            0..=8 => small = small.saturating_add(v as u128 + 1),
            9..=17 => small = small.saturating_add((v as u128 - 8) * 10),
            18 => {
                group = group.saturating_add(small.max(1).saturating_mul(100));
                small = 0;
            }
            _ => {
                let g = group.saturating_add(small);
                total = if g == 0 {
                    if total == 0 { 10_000 } else { total.saturating_mul(10_000) }
                } else {
                    total.saturating_add(g.saturating_mul(10_000))
                };
                group = 0;
                small = 0;
            }
        }
    }
    total.saturating_add(group).saturating_add(small)
}

static ABBR: std::sync::OnceLock<Vec<(Vec<char>, String)>> = std::sync::OnceLock::new();

/// The closed abbreviation list (`am_abbr.tsv`), longest key first.
fn abbreviations() -> &'static Vec<(Vec<char>, String)> {
    ABBR.get_or_init(|| parse_abbr(include_str!("am_abbr.tsv")))
}

/// `key<TAB>reading` lines, longest key first.
pub fn parse_abbr(t: &str) -> Vec<(Vec<char>, String)> {
    let mut v: Vec<(Vec<char>, String)> = t
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .filter_map(|l| l.split_once('\t'))
        .map(|(k, e)| (k.chars().collect(), e.to_string()))
        .collect();
    v.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    v
}

/// An abbreviation of the closed list that starts at `src[i]`: its length in `src` and its reading.
/// A `/` in the key matches `.` or `/` as typed. It must start a word (not follow a letter, nor a
/// separator that follows a letter) and must end it: a key whose last segment is a whole word
/// (`ት/ቤት`) may take letters after it (`ት/ቤቱ`). The dot after a dotted abbreviation (`ዓ.ም.`)
/// belongs to it.
fn abbr_at(src: &[char], i: usize, list: &'static [(Vec<char>, String)]) -> Option<(usize, &'static str)> {
    if !in_run(src[i]) {
        return None;
    }
    if i > 0 {
        let p = src[i - 1];
        if in_run(p) || (matches!(p, '.' | '/') && i > 1 && in_run(src[i - 2])) {
            return None;
        }
    }
    'next: for (key, exp) in list {
        let mut j = i;
        for &k in key {
            let ok = if k == '/' { matches!(src.get(j), Some('.' | '/')) } else { src.get(j) == Some(&k) };
            if !ok {
                continue 'next;
            }
            j += 1;
        }
        let dotted = key.contains(&'/');
        let last = key.iter().rev().take_while(|&&k| k != '/').count();
        let tail = src.get(j).is_some_and(|&c| c == '/' || in_run(c) && !(dotted && last >= 2));
        if tail && key.last() != Some(&'/') {
            continue;
        }
        if dotted && src.get(j) == Some(&'.') {
            j += 1;
        }
        return Some((j - i, exp.as_str()));
    }
    None
}

/// Is `c` Ethiopic punctuation? (`lib.rs` keeps it with an inline tag: `[laughs]።`.)
/// A Latin letter: ASCII, Latin-1 and Latin Extended-A/B (`é`, `ñ`, `ł`), not `×` `÷`.
fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic() || (matches!(c as u32, 0x00C0..=0x024F) && c.is_alphabetic())
}

pub fn is_mark(c: char) -> bool {
    matches!(c, '።' | '፨' | '፣' | '፤' | '፥' | '፦' | '፧' | '፡' | '፠')
}

/// `.`, `,`, `:` right after another mark are dropped (`?.` → `?`).
fn dedupe(punct: &mut String) {
    let mut first = true;
    punct.retain(|c| {
        let keep = first || !matches!(c, '.' | ',' | ':');
        first = false;
        keep
    });
}

/// The kept marks of a run of punctuation that follows an inline tag.
pub fn tag_marks(run: &str) -> String {
    let mut p: String = marks_plain(run).chars().filter(|c| KEPT.contains(c)).collect();
    dedupe(&mut p);
    p
}

/// Sentence pass: a mark never stands alone. A token with no phonemes (letters
/// the module does not read) is removed and its marks go to the word before it;
/// marks before the first word are dropped.
pub fn join(outs: &mut Vec<Out>) {
    let mut kept: Vec<Out> = Vec::with_capacity(outs.len());
    for o in outs.drain(..) {
        if !o.ph.is_empty() {
            kept.push(o);
        } else if let Some(prev) = kept.last_mut() {
            prev.pause_after |= !o.punct.is_empty();
            prev.punct.push_str(&o.punct);
        }
    }
    for o in &mut kept {
        dedupe(&mut o.punct);
    }
    *outs = kept;
}

/// Prefixes written against a number that are read as one word with it:
/// `በ5` → `በአምስት`, `እስከ5` → `እስከአምስት`.
pub fn num_prefix(w: &str) -> bool {
    matches!(w, "በ" | "ለ" | "ከ" | "የ" | "እስከ")
}

/// Is `a`, written right after a number whose last word is `last`, a suffix of
/// the number? Anything else is a word of its own (`5ሰዎች` is `አምስት ሰዎች`,
/// `10ሺህ` is `አሥር ሺህ`).
///
/// * the ordinal `ኛ` and its definite and case forms: `5ኛ`, `5ኛው`, `5ኛዋ`,
///   `5ኛውን`;
/// * the definite form, which restates the last consonant of the number word
///   in the second or the eighth order (`2ቱ`, `2ቷ`, `9ኙ`, `10ሩ`), or `ው` / `ዋ`
///   after a vowel (`20ው`);
/// * the plurals `ዎቹ` / `ዎች` (`1990ዎቹ`);
/// * the clitics `ን`, `ም`, `ና` alone or after any of the above (`2ም`, `5ቱን`).
pub fn num_suffix(last: &str, a: &str) -> bool {
    const TAILS: [&str; 6] = ["", "ን", "ም", "ና", "ንም", "ንና"];
    let Some(first) = a.chars().next() else { return false };
    let rest = &a[first.len_utf8()..];
    if TAILS.contains(&a) {
        return true;
    }
    if first == 'ኛ' {
        return TAILS.contains(&rest) || ["ው", "ዋ", "ዎቹ", "ዎች"].iter().any(|d| rest.strip_prefix(d).is_some_and(|t| TAILS.contains(&t)));
    }
    if let Some(t) = a.strip_prefix("ዎቹ").or_else(|| a.strip_prefix("ዎች")) {
        return TAILS.contains(&t);
    }
    if !TAILS.contains(&rest) {
        return false;
    }
    match last.chars().last().and_then(|e| Some((e, fidel(e)?))) {
        // a bare consonant: the same row in the second or eighth order
        Some((e, (c, false, ""))) if c != "ʔ" => {
            let (o, r) = (first as u32, e as u32 & !7);
            o == r + 1 || o == r + 7
        }
        Some(_) => matches!(first, 'ው' | 'ዋ'),
        None => false,
    }
}

/// A prefix ([`num_prefix`]) or a suffix ([`num_suffix`]) written against
/// digits is one word with them. The prefix goes in front of the first number
/// word (`በ5` → `በአምስት`). The suffix restates the end of the last one, as in
/// the written language:
///
/// * `ኛ` makes the ordinal: a final bare consonant takes its first order
///   (`5ኛ` → `አምስተኛ`, `1ኛ` → `አንደኛ`; `9ኛ` → `ዘጠነኛ`);
/// * a suffix that starts with the consonant the number word ends in replaces
///   that letter (`2ቱ` → `ሁለቱ`, `10ሩ` → `አሥሩ`);
/// * anything else is appended (`2ም` → `ሁለትም`).
pub fn glue(before: Option<&str>, words: &mut [String], after: Option<&str>) {
    if let (Some(b), Some(w)) = (before, words.first_mut()) {
        w.insert_str(0, b);
    }
    let (Some(a), Some(w)) = (after, words.last_mut()) else { return };
    let end = w.chars().last().and_then(|e| Some((e, fidel(e)?)));
    let start = a.chars().next().and_then(fidel);
    if let (Some((e, (ec, false, ""))), Some((sc, _, _))) = (end, start) {
        // the number word ends in a bare consonant
        let guttural = matches!(ec, "h" | "ʔ");
        if a.starts_with('ኛ') && !guttural {
            w.pop();
            w.push(if e == 'ኝ' { 'ነ' } else { char::from_u32(e as u32 & !7).unwrap_or(e) });
        } else if sc == ec && !guttural {
            w.pop();
        }
    }
    w.push_str(a);
}

const UNITS: [&str; 10] = ["ዜሮ", "አንድ", "ሁለት", "ሦስት", "አራት", "አምስት", "ስድስት", "ሰባት", "ስምንት", "ዘጠኝ"];
const TENS: [&str; 10] = ["", "አሥር", "ሃያ", "ሠላሳ", "አርባ", "ሃምሳ", "ስልሳ", "ሰባ", "ሰማንያ", "ዘጠና"];
const SCALES: [&str; 5] = ["", "ሺህ", "ሚሊዮን", "ቢሊዮን", "ትሪሊዮን"];

fn below_thousand(n: u128, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        out.push(UNITS[h as usize].to_string());
        out.push("መቶ".to_string());
    }
    let (t, u) = (r / 10, r % 10);
    match (t, u) {
        (0, 0) => {}
        (0, u) => out.push(UNITS[u as usize].to_string()),
        (1, 0) => out.push(TENS[1].to_string()),
        (1, u) => {
            // 11..19: አሥራ + unit
            out.push("አሥራ".to_string());
            out.push(UNITS[u as usize].to_string());
        }
        (t, 0) => out.push(TENS[t as usize].to_string()),
        (t, u) => {
            out.push(TENS[t as usize].to_string());
            out.push(UNITS[u as usize].to_string());
        }
    }
}

/// Number words, one written word per item (`መቶ` hundred, `ሺህ` thousand).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec![UNITS[0].to_string()];
    }
    if n >= 1_000_000_000_000_000 {
        // beyond the named scales: digit by digit
        return n.to_string().bytes().map(|b| UNITS[(b - b'0') as usize].to_string()).collect();
    }
    let mut groups = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    let mut out = Vec::new();
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        below_thousand(g, &mut out);
        if k > 0 {
            out.push(SCALES[k].to_string());
        }
    }
    out
}

/// Words for a spoken symbol. Symbols without an entry are skipped.
pub fn symbol(c: char) -> Option<&'static str> {
    match c {
        '%' => Some("በመቶ"),
        '$' => Some("ዶላር"),
        '€' => Some("ዩሮ"),
        '£' => Some("ፓውንድ"),
        '&' => Some("እና"),
        '°' => Some("ዲግሪ"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters() {
        for (w, p) in [
            ("ሰላም", "səlam"),
            ("ሀሎ", "halo"),
            ("ሁለት", "hulət"),
            ("ውሃ", "wɨha"),
            ("ቋንቋ", "kʼʷankʼʷa"),
            ("ጐረቤት", "ɡʷərəbet"),
            ("ጸሐይ", "sʼəhaj"),
            ("ፀሐይ", "sʼəhaj"),
            ("ጨው", "tʃʼəw"),
            ("ጳጳስ", "pʼapʼas"),
            ("ጀመረ", "dʒəmːərə"),
            ("ዠ", "ʒə"),
            ("ኧረ", "ərə"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn perfective_second_radical() {
        // triradical perfective 3sg: the second radical is long; a guttural, or another order, blocks it
        for (w, p) in [("ቀበረ", "kʼəbːərə"), ("ሰበረች", "səbːərətʃ"), ("ሰማ", "səma"), ("ሐመረ", "hamərə"), ("ገበሬ", "ɡəbəre")] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn carriers() {
        for (w, p) in [("አንድ", "and"), ("ኢትዮጵያ", "itjopʼja"), ("እግር", "ɨɡɨr"), ("ሰዓት", "səʔat"), ("ረቡዕ", "rəbuʔ"), ("ዓለም", "aləm")] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn epenthesis() {
        for (w, p) in [
            ("ስም", "sɨm"),
            ("ብር", "bɨr"),
            ("ልብስ", "lɨbs"),
            ("ስልክ", "sɨlk"),
            ("ክፍል", "kɨfɨl"),
            ("ክብር", "kɨbɨr"),
            ("ጥቅም", "tʼɨkʼɨm"),
            ("ድንግል", "dɨnɡɨl"),
            ("ትምህርት", "tɨmhɨrt"),
            ("መንግሥት", "mənɡɨst"),
            ("ስምንት", "sɨmɨnt"),
            ("አንድነት", "andɨnət"),
            ("ምክንያት", "mɨknɨjat"),
            ("ማንኛው", "manɨɲaw"),
            ("ሆስፒታል", "hospital"),
            ("ች", "tʃ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn clusters() {
        assert!(coda_ok("b", "s") && coda_ok("n", "d") && coda_ok("r", "t") && coda_ok("j", "kʼ") && coda_ok("j", "l"));
        assert!(!coda_ok("f", "l") && !coda_ok("ɡ", "r") && !coda_ok("kʼ", "m") && !coda_ok("m", "n") && !coda_ok("t", "t"));
        // h does not open a cluster
        assert!(!coda_ok("h", "t"));
        assert_eq!(word("እኅት"), "ɨhɨt");
    }

    #[test]
    fn suffix_consonants() {
        // n m ɲ h ʃ do not close a cluster, whatever stands before them
        for c1 in ["l", "r", "j", "w", "t", "b", "m", "dʒ"] {
            for c2 in ["n", "m", "ɲ", "h", "ʃ"] {
                assert!(!coda_ok(c1, c2), "{c1} {c2}");
            }
        }
        for (w, p) in [
            ("ያለውን", "jaləwɨn"),
            ("እግዚአብሔርን", "ɨɡziʔabherɨn"),
            ("ወይም", "wəjɨm"),
            ("አይችልም", "ajtʃɨlɨm"),
            ("ቤትህ", "betɨh"),
            ("ልጅህ", "lɨdʒɨh"),
            ("ፍትሕ", "fɨtɨh"),
            ("ስምሽ", "sɨmɨʃ"),
            ("ልጅሽ", "lɨdʒɨʃ"),
            ("ትንሽ", "tɨnɨʃ"),
            ("ይስጥልኝ", "jɨstʼɨlɨɲ"),
            ("ንገርኝ", "nɨɡərɨɲ"),
            // the consonant before the suffix closes the syllable before it
            ("ትምህርትን", "tɨmhɨrtɨn"),
            ("ስነግርሽ", "sɨnəɡrɨʃ"),
            // a vowel before the suffix: nothing to add
            ("ቤቱን", "betun"),
            ("ነህ", "nəh"),
            // other final clusters are untouched
            ("ኃይል", "hajl"),
            ("ሆንክ", "honk"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn lexical_clusters() {
        for (w, p) in [
            ("ዓይን", "ajn"),
            ("አይን", "ajn"),
            ("የዓይን", "jəʔajn"),
            ("ወይን", "wəjn"),
            ("ከወይን", "kəwəjn"),
            ("ሕልም", "hɨlm"),
            ("ህልም", "hɨlm"),
            ("ፊልም", "film"),
            ("የፊልም", "jəfilm"),
            ("ዲዛይን", "dizajn"),
            ("ኦንላይን", "onlajn"),
            ("ታይም", "tajm"),
            ("ዳውን", "dawn"),
            ("ፕላትፎርም", "pɨlatform"),
            ("የሚገርም", "jəmiɡərm"),
            ("ወደሚገርም", "wədəmiɡərm"),
            ("እናርም", "ɨnarm"),
            ("እውን", "ɨwn"),
            ("ማርሽ", "marʃ"),
            ("ታውን", "tawn"),
            ("ከራይን", "kərajn"),
            ("ቢትኮይን", "bitkojn"),
            ("ኮንፈርም", "konfərm"),
            ("ስቶክሆልም", "sɨtokholm"),
            // not listed: the suffix reading
            ("ላይን", "lajɨn"),
            ("ሰማይን", "səmajɨn"),
            ("ደስታውን", "dəstawɨn"),
            ("አይታይም", "ajtajɨm"),
            // only the listed word: a longer word that ends the same way takes the suffix reading
            ("ያህልም", "jahlɨm"),
            ("ሀገርም", "haɡərɨm"),
            ("ወይንም", "wəjnɨm"),
            // a suffix after the listed word
            ("ዓይንህ", "ajnɨh"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn perfective_endings() {
        for (w, p) in [
            // 1pl -n after a stem in r or l
            ("ነበርን", "nəbərn"),
            ("ጀመርን", "dʒəmərn"),
            ("ተነጋገርን", "tənəɡaɡərn"),
            ("ስለነበርን", "sɨlənəbərn"),
            ("እየኖርን", "ɨjənorn"),
            ("ካልጀመርን", "kaldʒəmərn"),
            ("እያስተማርን", "ɨjastəmarn"),
            ("እንዳከበርን", "ɨndakəbərn"),
            ("ካልን", "kaln"),
            ("እያልን", "ɨjaln"),
            ("አላልን", "alaln"),
            ("ከቻልን", "kətʃaln"),
            ("ስላልቻልን", "sɨlaltʃaln"),
            // 2fsg -ʃ, 2msg -h
            ("ነበርሽ", "nəbərʃ"),
            ("ያልሽ", "jalʃ"),
            ("ካልከፈልሽ", "kalkəfəlʃ"),
            ("አደረግሽ", "adərəɡʃ"),
            ("ወደድሽ", "wədədʃ"),
            ("ነበርህ", "nəbərh"),
            ("አደረግህ", "adərəɡɨh"),
            // sonority still decides: an obstruent before -n takes the vowel
            ("አደረግን", "adərəɡɨn"),
            // not a perfective form: nouns, the infinitive, a noun that looks like a stem
            ("ነገርን", "nəɡərɨn"),
            ("ሀገርን", "haɡərɨn"),
            ("መኖርን", "mənorɨn"),
            ("መማርን", "məmarɨn"),
            ("ባልን", "balɨn"),
            ("ሀሳብሽ", "hasabɨʃ"),
            // the benefactive -ll- + 1pl object keeps the vowel
            ("ይስጥልን", "jɨstʼɨlɨn"),
            ("እያሰፋልን", "ɨjasəfalɨn"),
            ("የላከልን", "jəlakəlɨn"),
            // the negative with -m is syllabified as before
            ("አልነበርንም", "alnəbərnɨm"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
        let chars = |w: &str| w.chars().collect::<Vec<char>>();
        assert!(perfective(&chars("ነበርን")) && perfective(&chars("ያስተማርሽ")) && perfective(&chars("አልህ")));
        assert!(!perfective(&chars("ነበር")) && !perfective(&chars("ን")) && !perfective(&chars("")) && !perfective(&chars("መኖርን")) && !perfective(&chars("ነበርም")));
    }

    #[test]
    fn stems() {
        for (w, p) in [
            ("አምስት", "amɨst"),
            ("አምስተኛ", "amɨstəɲa"),
            ("አምስቱ", "amɨstu"),
            ("አምስትም", "amɨstɨm"),
            ("ስድስት", "sɨdɨst"),
            ("ስድስተኛው", "sɨdɨstəɲaw"),
            ("ስድስቱን", "sɨdɨstun"),
            ("ስምንት", "sɨmɨnt"),
            ("ስምንተኛ", "sɨmɨntəɲa"),
            ("ስምንቱ", "sɨmɨntu"),
            ("በአምስት", "bəʔamɨst"),
            ("የአምስተኛው", "jəʔamɨstəɲaw"),
            ("ከስድስት", "kəsɨdɨst"),
            ("በስምንተኛ", "bəsɨmɨntəɲa"),
            ("ትልቅ", "tɨlɨkʼ"),
            ("ትልቁ", "tɨlɨkʼu"),
            ("በትልቅ", "bətɨlɨkʼ"),
            ("ትልቅነት", "tɨlɨkʼnət"),
            ("ክርስቶስ", "kɨrɨstos"),
            ("ክርስቲያን", "kɨrɨstijan"),
            ("ክርስትና", "kɨrɨstɨna"),
            ("ቤተክርስቲያን", "betəkrɨstijan"),
            ("በክርስቶስ", "bəkrɨstos"),
            // the stem needs its next letter: these are other words
            ("አምስ", "ams"),
            ("ትል", "tɨl"),
            ("ትልም", "tɨlɨm"),
            ("ስምን", "sɨmɨn"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn no_false_affricate() {
        // pairs fold.rs would write as ʧ ʦ ʤ ʣ are never left next to each other
        assert!(!coda_ok("t", "ʃ") && !coda_ok("t", "s") && !coda_ok("d", "ʒ") && !coda_ok("d", "z"));
        assert!(coda_ok("tʼ", "s") && coda_ok("d", "s") && coda_ok("t", "sʼ"));
        for (w, p) in [
            ("ቤትሽ", "betɨʃ"),
            ("ኮትሽ", "kotɨʃ"),
            ("ቤትሽን", "betɨʃɨn"),
            ("ቤትስ", "betɨs"),
            ("ቤትሻ", "betɨʃa"),
            ("ከብትሽ", "kəbtɨʃ"),
            ("ውድዥ", "wɨdɨʒ"),
            ("ውድዝ", "wɨdɨz"),
            ("ውድዛ", "wɨdɨza"),
            ("ትሿ", "tɨʃʷa"),
            // the real affricates and other clusters are untouched
            ("ቤች", "betʃ"),
            ("ቤትሳ", "betsa"),
            ("መንግሥት", "mənɡɨst"),
        ] {
            assert_eq!(word(w), p, "{w}");
            let folded = crate::fold::fold(&word(w));
            assert_eq!(folded.contains(['ʧ', 'ʦ', 'ʤ', 'ʣ']), w == "ቤች", "{w} -> {folded}");
        }
    }

    #[test]
    fn punctuation_pass() {
        assert_eq!(marks("ሰላም፣ ዓለም።"), "ሰላም,  ዓለም. ");
        // ፡፡ and :: are a full stop, ፡- is ፦, one ፡ is a space
        assert_eq!(marks("ሀገር፡፡"), "ሀገር. ");
        assert_eq!(marks("ሰላም::"), "ሰላም. ");
        assert_eq!(marks("ለምሳሌ፡- ቡና"), "ለምሳሌ:  ቡና");
        assert_eq!(marks("ሰላም፡ዓለም"), "ሰላም ዓለም");
        // an Ethiopic comma between digits is not a digit separator
        assert_eq!(marks("3፣4"), "3, 4");
        // deleted: quotation marks, apostrophes, combining marks
        assert_eq!(marks("«የ'ሰ\u{135F}ላ\u{0301}ም'»"), "የሰላም");
        // a space: hyphens, the minus sign, other slashes; listed abbreviations are expanded and
        // Ethiopic numerals become digits. Latin letters pass (the English engine reads them)
        assert_eq!(marks("ሥነ-ሥርዓት −5 ዶ/ር COVID-19 ፩"), "ሥነ ሥርዓት  5  ዶክተር  COVID 19 1");
        // fidel written against Latin letters is split from them
        assert_eq!(marks("Googleን café"), "Google ን café");
        assert_eq!(marks("ሰ/ሀ ፬፻፸፭"), "ሰ ሀ 475");
        assert_eq!(marks("$5 50% 3:30 1,000.5"), "$5 50% 3:30 1,000.5");
        assert_eq!(tag_marks("።"), ".");
        assert_eq!(tag_marks("?።"), "?");
        assert_eq!(tag_marks("፡፡"), ".");
        assert_eq!(tag_marks(";"), ",");
        assert_eq!(tag_marks("፡"), "");
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), ["ዜሮ"]);
        assert_eq!(cardinal(11), ["አሥራ", "አንድ"]);
        assert_eq!(cardinal(21), ["ሃያ", "አንድ"]);
        assert_eq!(cardinal(100), ["አንድ", "መቶ"]);
        assert_eq!(cardinal(1234), ["አንድ", "ሺህ", "ሁለት", "መቶ", "ሠላሳ", "አራት"]);
        assert_eq!(cardinal(2_000_000), ["ሁለት", "ሚሊዮን"]);
        assert_eq!(symbol('%'), Some("በመቶ"));
        assert_eq!(symbol('$'), Some("ዶላር"));
        assert_eq!(symbol('+'), None);
    }

    #[test]
    fn digits_against_letters() {
        let glued = |before: Option<&str>, n: u128, after: Option<&str>| {
            let mut w = cardinal(n);
            glue(before, &mut w, after);
            w.join(" ")
        };
        for (n, after, want) in [
            (1, "ኛ", "አንደኛ"),
            (2, "ኛ", "ሁለተኛ"),
            (5, "ኛ", "አምስተኛ"),
            (9, "ኛ", "ዘጠነኛ"),
            (10, "ኛ", "አሥረኛ"),
            (20, "ኛ", "ሃያኛ"),
            (100, "ኛው", "አንድ መቶኛው"),
            (1000, "ኛ", "አንድ ሺህኛ"),
            (2, "ቱ", "ሁለቱ"),
            (5, "ቱ", "አምስቱ"),
            (9, "ኙ", "ዘጠኙ"),
            (10, "ሩ", "አሥሩ"),
            (2, "ም", "ሁለትም"),
            (20, "ዎቹ", "ሃያዎቹ"),
        ] {
            assert_eq!(glued(None, n, Some(after)), want, "{n}{after}");
        }
        assert_eq!(glued(Some("በ"), 5, None), "በአምስት");
        assert_eq!(glued(Some("ከ"), 1000, Some("ኛ")), "ከአንድ ሺህኛ");
        assert_eq!(glued(None, 5, None), "አምስት");
        // the ordinal and the definite form keep the shape of the cardinal
        for (w, p) in [("አምስተኛ", "amɨstəɲa"), ("ስድስተኛ", "sɨdɨstəɲa"), ("ስምንተኛ", "sɨmɨntəɲa"), ("አምስቱ", "amɨstu"), ("ስድስቱ", "sɨdɨstu"), ("ስምንቱ", "sɨmɨntu")] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn what_is_glued_to_digits() {
        for (last, a) in [
            ("አምስት", "ኛ"),
            ("አምስት", "ኛው"),
            ("አምስት", "ኛዋ"),
            ("ሦስት", "ኛውን"),
            ("አምስት", "ኛም"),
            ("ሁለት", "ቱ"),
            ("ሁለት", "ቷ"),
            ("አምስት", "ቱን"),
            ("ዘጠኝ", "ኙ"),
            ("አሥር", "ሩ"),
            ("አንድ", "ዱ"),
            ("ሃያ", "ው"),
            ("ዘጠና", "ዎቹ"),
            ("ሃያ", "ዎቹን"),
            ("ሁለት", "ም"),
            ("ሁለት", "ን"),
            ("ሁለት", "ና"),
        ] {
            assert!(num_suffix(last, a), "{last} + {a}");
        }
        // words of their own
        for (last, a) in [("አሥር", "ሺህ"), ("ሦስት", "ሚሊዮን"), ("አምስት", "ሰዎች"), ("አምስት", "ዓ"), ("አምስት", "ብር"), ("ሁለት", "ሩ"), ("ሃያ", "ቱ"), ("አምስት", "ኛክፍል"), ("አምስት", "ቱር")] {
            assert!(!num_suffix(last, a), "{last} + {a}");
        }
        assert!(["በ", "ለ", "ከ", "የ", "እስከ"].iter().all(|w| num_prefix(w)));
        assert!(!num_prefix("ብር") && !num_prefix("ሰዓት") && !num_prefix(""));
    }

    #[test]
    fn long_consonants() {
        let l = |w: &str, g: &[usize]| {
            let n = w.chars().filter(|&c| fidel(c).is_some()).count();
            word_gem(w, &(0..n).map(|i| g.contains(&i)).collect::<Vec<_>>())
        };
        // R2: a long bare consonant that is not word-final takes ɨ
        assert_eq!(l("ምሽት", &[1]), "mɨʃːɨt");
        assert_eq!(l("አምስት", &[1]), "amːɨst");
        assert_eq!(l("ስድስት", &[1]), "sɨdːɨst");
        // R1: a bare consonant before a long one takes ɨ
        assert_eq!(l("ሀብታምነት", &[4]), "habtamɨnːət");
        assert_eq!(l("ማንኛው", &[2]), "manɨɲːaw");
        // guards: a first letter and h are never long; a final letter may be (ልብ)
        assert_eq!(l("ልብ", &[1]), "lɨbː");
        assert_eq!(l("ሰላም", &[0]), "səlam");
        assert_eq!(l("ሰሀ", &[1]), "səha");
        // a labialized letter and an ejective affricate: ː after the whole consonant
        assert_eq!(l("ሰሏ", &[1]), "səlʷːa");
        assert_eq!(l("ጠጨ", &[1]), "tʼətʃʼːə");
        // R2 does not apply before a glide (ኢትዮጵያ)
        assert_eq!(l("ኢትዮጵያ", &[3]), "itjopʼːja");
        // the stem table is skipped when a flag falls on a stem letter or on the letter after it
        assert_eq!(l("አምስተኛ", &[1]), "amːɨstəɲa");
        assert_eq!(l("አምስተኛ", &[3]), "amsɨtːəɲa");
        assert_eq!(l("አምስተኛ", &[]), "amɨstəɲa");
    }

    #[test]
    fn regular_long_consonants() {
        let g = Gem::load(None);
        for (w, long) in [("እሄዳለሁ", 3), ("ይጫወታሉ", 1), ("ትሄዳለች", 3), ("እንሄዳለን", 4), ("ትሄዳላችሁ", 3), ("ሰኞ", 1), ("ዳኛ", 1), ("የሚሄድ", 1), ("የምትሄድ", 1), ("ስለሚሄድ", 2), ("በዚህ", 1), ("እዚያ", 1), ("እነዚህ", 1), ("እየሄደ", 1), ("ተሽከረከረ", 4), ("እንደነበረ", 4), ("ሰዎች", 2), ("ቤቶችም", 2), ("ሄደች", 2), ("ይታወቃል", 1), ("ይታይ", 1), ("የሚታይ", 1), ("የሚናገር", 1), ("የሚካሄድ", 1), ("የሚሳተፍ", 1), ("የምንጨርስ", 1), ("የነበሩ", 2), ("ቤታቸው", 2), ("ሲያበረታታቸው", 6)] {
            assert_eq!(g.flags(&[w])[0].iter().position(|&x| x), Some(long), "{w}");
        }
        // no compound: a noun, the simple imperfective, ñ without a vowel
        for w in ["ይጣሉ", "ሰላም", "ይስጥልኝ", "የሚኒስትር", "የሚንስትር", "የሚንስቴር", "የሚልዮን", "የሚጥሚጣ", "የምንጭ", "ከምንጩ", "በምትኩ", "ማግኘት"] {
            assert!(!g.flags(&[w])[0].iter().any(|&x| x), "{w}");
        }
    }

    #[test]
    fn guards_and_fold() {
        let g = |w: &str| guards(&w.chars().collect::<Vec<_>>());
        assert_eq!(g("ሰላም"), vec![false, true, true]);
        assert_eq!(g("ሰሀ"), vec![false, false]);
        assert_eq!(g("አምስ"), vec![false, true, true]);
        assert_eq!(fold('ሠ'), 'ሰ');
        assert_eq!(fold('ዓ'), 'አ');
        assert_eq!(fold('ኸ'), 'ሀ');
        assert_eq!(fold('ሰ'), 'ሰ');
    }
}
