//! A token no language can have as a word (50,000 letters, 50,000 digits) is read in pieces: time grows with the
//! length, not with its square, nothing panics and the output is not empty. `POLYG2P_LONG=all` adds every rule file
//! and prints the slowest, `POLYG2P_LONG=ru,ar` takes these languages; `POLYG2P_DATA` adds the models.
use polyg2p::{G2p, Lang};
use std::time::Instant;

const N: usize = 50_000;

/// Letters the language reads, in no particular order.
fn letters(l: Lang) -> &'static str {
    let script = l.rule_file().map(|e| e.script);
    match (l.base().code(), script) {
        (_, Some("Cyrl")) | ("ru" | "uk" | "be" | "bg" | "mk" | "sr" | "kk" | "mn", _) => "абвгдежзиклмнопрстуфхцчш",
        (_, Some("Grek")) | ("el", _) => "αβγδεζηθικλμνοπρστυφχψω",
        (_, Some("Arab")) => "بتجدرزسعفقكلمنهوي",
        (_, Some("Hebr")) => "אבגדהוזחטיכלמנסעפצקרשת",
        (_, Some("Deva")) | ("hi" | "mr" | "ne", _) => "कगचजटडतदनपबमयरलवसहािे",
        (_, Some("Ethi")) | ("am" | "ti", _) => "ሀለመረሰቀበተነአከወዘየደገጠፈ",
        ("bn", _) => "কগচজটডতদনপবমযরলসহািে",
        ("pa", _) => "ਕਗਚਜਟਡਤਦਨਪਬਮਰਲਵਸਹਾਿੇ",
        ("gu", _) => "કગચજટડતદનપબમયરલવસહાિે",
        ("ta", _) => "கசடதபறனநமயரலவாிே",
        ("te", _) => "కగచజటడతదనపబమయరలవసహాి",
        ("kn", _) => "ಕಗಚಜಟಡತದನಪಬಮಯರಲವಸಹಾಿ",
        ("ml", _) => "കഗചജടഡതദനപബമയരലവസഹാി",
        ("si", _) => "කගචජටඩතදනපබමයරලවසහාි",
        ("th", _) => "กขคงจชดตทนบปพมยรลวสหอา",
        ("lo", _) => "ກຂຄງຈຊດຕທນບປພມຍລວສຫອາ",
        ("my", _) => "ကခဂငစညတနပမယရလဝသအာ",
        ("km", _) => "កខគងចញតនបមយរលវសហអា",
        ("ko", _) => "가나다라마바사아자차카타파하한국",
        ("ka", _) => "აბგდევზთიკლმნოპრსტუფქღ",
        ("hy" | "hyw", _) => "աբգդեզէթիլխկհմնոպսվտրցւփք",
        ("ja" | "zh" | "zh-tw" | "yue", _) => "的一是不了人我在有他这中大来上国",
        _ if l.ar_dialect().is_some() => "بتجدرزسعفقكلمنهوي",
        _ => "abdefghiklmnoprstuvz",
    }
}

#[test]
fn time_is_linear_in_the_length_of_a_token() {
    let data = std::env::var_os("POLYG2P_DATA");
    let g = G2p::new(data.as_deref().map(std::path::Path::new));
    let pick = std::env::var("POLYG2P_LONG").unwrap_or_default();
    let all = !pick.is_empty();
    // a debug build is many times slower: it checks the reading only
    let limit = if cfg!(debug_assertions) { f64::MAX } else { 1.0 };
    let n = if cfg!(debug_assertions) { 5_000 } else { N };
    let mut langs: Vec<Lang> = Lang::ALL.iter().copied().filter(|l| l.implemented() && g.missing_data(*l).is_none()).collect();
    if all && pick != "all" {
        langs = pick.split(',').filter_map(Lang::parse).filter(|l| g.missing_data(*l).is_none()).collect();
    } else if all {
        langs.extend(polyg2p::ruleset::all().iter().filter_map(|e| Lang::parse(e.code)));
    } else {
        langs.extend(["cy", "eu", "ga", "yo", "fa", "ur", "tt", "sa", "gez", "la-eccl"].iter().filter_map(|c| Lang::parse(c)));
    }
    let mut rng = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng as usize
    };
    let mut slow = Vec::new();
    for l in langs {
        let al: Vec<char> = letters(l).chars().collect();
        let word: String = (0..n).map(|_| al[next() % al.len()]).collect();
        let same: String = std::iter::repeat_n(al[0], n).collect();
        let digits: String = (0..n).map(|_| char::from(b'1' + (next() % 9) as u8)).collect();
        let grouped = format!("1{}", ",234".repeat(n / 4));
        // the tables of a language are built on its first word
        g.phonemize(&al[..4].iter().collect::<String>(), l);
        for (what, t) in [("letters", &word), ("one letter", &same), ("digits", &digits), ("groups", &grouped)] {
            if what == "one letter" && !all {
                continue;
            }
            let t0 = Instant::now();
            let out = g.phonemize(t, l);
            let s = t0.elapsed().as_secs_f64();
            if all && s > 0.1 {
                eprintln!("{} {what} {s:.2}", l.code());
            }
            if s > limit {
                slow.push(format!("{} {what}: {s:.2} s", l.code()));
            }
            let read = match what {
                "one letter" => 1,
                // a script the rules leave out in part
                "letters" => n / 10,
                _ => if l.rule_file().is_some_and(|e| !e.rules().has_numbers()) { 0 } else { n / 4 },
            };
            assert!(out.chars().count() >= read, "{} {what}: {} characters came back", l.code(), out.chars().count());
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}
