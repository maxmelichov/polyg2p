//! A token no language can have as a word (50,000 letters, 50,000 digits) is read in pieces: time grows with the
//! length, not with its square (a quarter of the text is timed too), nothing panics and the output is not empty. `POLYG2P_LONG=all` adds every rule file
//! and prints the slowest, `POLYG2P_LONG=ru,ar` takes these languages; `POLYG2P_DATA` adds the models.
use polyg2p::{G2p, Lang};

const N: usize = 50_000;

/// Does the time of `read` grow faster than the text? Seconds alone say little: a build without optimisation or a slow core takes
/// many times longer. Four times the text takes four times as long, or sixteen times where a scan stands inside a loop.
/// `first` is a time already taken, `read` reads a new text of a length. Long and short texts are read in turns, so that a busy machine meets both, and
/// the least time of each counts, for it only adds to them. Four turns as a rule; a text that looks slow gets up to twelve.
fn squares(first: f64, n: usize, mut read: impl FnMut(usize) -> f64) -> bool {
    if cfg!(debug_assertions) || first <= 0.2 {
        return false;
    }
    let (mut long, mut short) = (f64::MAX, f64::MAX);
    for turn in 1..=12 {
        long = long.min(read(n));
        short = short.min(read(n / 4));
        if turn >= 4 && long <= 8.0 * short {
            return false;
        }
    }
    true
}

/// The processor time of this thread in seconds: waiting for a core while others work does not count.
#[cfg(unix)]
fn now() -> f64 {
    // SAFETY: a time of zeros is one (the struct has hidden fields on some systems), and the clock writes into it
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }, 0);
    t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
}

#[cfg(windows)]
fn now() -> f64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut std::ffi::c_void;
        fn GetThreadTimes(thread: *mut std::ffi::c_void, made: *mut [u32; 2], ended: *mut [u32; 2], kernel: *mut [u32; 2], user: *mut [u32; 2]) -> i32;
    }
    let mut t = [[0u32; 2]; 4];
    let [made, ended, kernel, user] = &mut t;
    // SAFETY: four FILETIMEs (low and high half, units of 100 ns) to write into
    assert_ne!(unsafe { GetThreadTimes(GetCurrentThread(), made, ended, kernel, user) }, 0);
    let seconds = |x: [u32; 2]| (u64::from(x[1]) << 32 | u64::from(x[0])) as f64 / 1e7;
    seconds(t[2]) + seconds(t[3])
}

#[cfg(not(any(unix, windows)))]
fn now() -> f64 {
    static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
    START.elapsed().as_secs_f64()
}

fn seconds(read: impl Fn() -> String) -> f64 {
    let t0 = now();
    std::hint::black_box(read());
    now() - t0
}

/// Texts of short pieces, where something is looked for from every piece on: the rest of a sum, the word before a number, the end of a
/// comment, the character before the spaces.
#[test]
fn time_is_linear_in_many_short_pieces() {
    let g = G2p::new(None);
    let n = if cfg!(debug_assertions) { 2_000 } else { N };
    let many = |s: &str, n: usize| s.chars().cycle().take(n).collect::<String>();
    // before the pieces, the piece, after them
    let texts = [
        ("", "1=1+", "1"), ("", "1*", "1"), ("", "1 - ", "1"), ("", "1 : 2 : ", "1"), ("", "1 / 2 / ", "1"), ("", "1 x 2 x ", "1"), ("", "1 − 2 + ", "1 = 3"),
        ("", "5 a ", ""), ("", "±5≥3 ", ""), ("", "5 € ", ""), ("1", " 234", " €"), ("", "-½ ", ""), ("", "5. ", ""),
        ("5 % ", " ", "5"), ("-5 $ ", " ", "-5 $"), ("b.c ", "a~", ""), ("b.c ", "-/a", ""), ("5 ", "a@", ""), ("b.c ", "กข", ""), ("see www.a.com/", "a.com/", ""),
        ("5", "⁵", ""), ("5", "ᵗ", ""), ("<b> ", "<!--", ""), ("", "<script>", ""), ("", "<SCRIPT></SCRIPT>", ""), ("a", "\"\n", "a"),
        ("", "(5", ""), ("", "5%-", ""), ("a", " ", "5"), ("", "A1", ""), ("", "A.B.", ""), ("", "23/09/2025 ", ""),
    ];
    let mut slow = Vec::new();
    for code in ["en", "de", "es", "hu", "pl", "lt", "ru", "ar", "ar-eg", "th", "hi", "sw", "ga", "zh", "gan", "ja", "ko", "vi"] {
        let l = Lang::parse(code).unwrap();
        // the tables of a language are built on its first word
        g.phonemize("a 1-2", l);
        for (before, piece, after) in texts {
            let read = |n: usize| {
                let t = format!("{before}{}{after}", many(piece, n));
                seconds(|| polyg2p::text_pass(&t, l) + &g.phonemize(&t, l))
            };
            let s = read(n);
            if squares(s, n, read) {
                slow.push(format!("{code} {before}{piece}…: {s:.2} s"));
            }
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}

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

/// Signs inside a long token: every place that may start an address or a weekday is looked at in bounded time.
#[test]
fn time_is_linear_with_signs_in_a_long_token() {
    let g = G2p::new(None);
    let n = if cfg!(debug_assertions) { 5_000 } else { N };
    let kana = "あ".repeat(n) + " 3-4";
    let han = "国".repeat(n) + " 3-4";
    let address = format!("see x.y {}", "a:".repeat(n / 2));
    let query = format!("see x.y {}", "a=".repeat(n / 2));
    for code in ["de", "vi", "es", "ja"] {
        let l = Lang::parse(code).unwrap();
        g.phonemize("a 1-2", l);
        for (what, t) in [("kana", &kana), ("han", &han), ("colons", &address), ("equals", &query)] {
            // the least of up to four times
            let mut s = f64::MAX;
            for _ in 0..4 {
                s = s.min(seconds(|| polyg2p::text_pass_digits(t, l)));
                if s < 1.0 {
                    break;
                }
            }
            assert!(cfg!(debug_assertions) || s < 1.0, "{code} {what}: {s:.2} s");
        }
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
            let t0 = now();
            let out = g.phonemize(t, l);
            let s = now() - t0;
            if all && s > 0.1 {
                eprintln!("{} {what} {s:.2}", l.code());
            }
            // (another text than the first, whose words are remembered)
            let part = |n: usize| {
                let part: String = t.chars().cycle().skip(1 + next() % 100).take(n).collect();
                seconds(|| g.phonemize(&part, l))
            };
            if s > limit && squares(s, n, part) {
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
