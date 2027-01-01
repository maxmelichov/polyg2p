//! CLI: `g2p <lang> [--data DIR] [--words] [--text]` reads lines on stdin, writes phonemes.
//! An Arabic code with `-Latn` (`ar-eg-Latn`, `ar-Latn-LB`) reads Arabizi; an Arabic dialect code with a
//! register (`ar-hijz-x-casual`, `ar-eg-x-formal`) reads the dialect's consonants in that register.
//! With --text each line comes back as it is read out, in words. --text=digits stops before words are split
//! (units, abbreviations and dates of the languages that have rules for them; numbers still in digits).
//! With --words each input line is a single word and is phonemized in isolation.
//! Piped input is phonemized in chunks on all cores (order preserved); a terminal
//! is answered line by line.
use std::io::{self, BufRead, BufWriter, IsTerminal, Write};

const CHUNK: usize = 2048;

/// `g2p zh-readings [--data DIR]`: one sentence per line in, `index:reading` pairs (space separated,
/// character indices) out; `yue-readings` and `ja-readings` likewise.
fn readings_main(lang: &str, args: &[String]) {
    let data = args.iter().position(|a| a == "--data").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from);
    let g = polyg2p::G2p::new(data.as_deref());
    // the old Japanese model answers to its own codes only
    if polyg2p::Lang::parse(lang) == Some(polyg2p::Lang::Ja) && !g.japanese().is_some_and(|j| j.has_reader()) {
        eprintln!("g2p: {}; only the codes of ja-poly.g2p in a text are read (docs/polyphones.md)", g.japanese_status().err().unwrap_or("no ja-reader.g2p in --data DIR"));
    }
    let mut out = BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().split(b'\n') {
        let line = String::from_utf8_lossy(&line.unwrap()).trim_end_matches('\r').to_string();
        let r: Vec<String> = g.readings(&line, lang).into_iter().map(|(i, r)| format!("{i}:{r}")).collect();
        writeln!(out, "{}", r.join(" ")).unwrap();
    }
}

/// `g2p ja-kana [--data DIR]`: Japanese readings in katakana with accent marks (JSUT label notation:
/// `^` start, `[` rise, `]` fall, `#` accent phrase boundary, `_` pause, `$` end).
/// `g2p ja-words [--data DIR]`: the word chain after the accent passes, one word per tab-separated
/// field `surface/pron/accent/morae/chain flag` (for checking against Open JTalk).
/// `g2p ja-morphs`: the dictionary route's words before the later passes, `surface/feature`; `g2p ja-entries`: one word per
/// line in, its dictionary entries out, `cost/feature`.
/// The Japanese engine, or exit 2 naming the missing or bad dictionary file: without it `ja` would
/// write empty lines.
fn japanese_or_exit(g: &polyg2p::G2p) -> &polyg2p::ja::Japanese {
    g.japanese_status().unwrap_or_else(|why| {
        eprintln!("g2p: Japanese needs the Open JTalk dictionary as ja-dic/ in --data DIR (`python -m polyg2p fetch-ja --data DIR` downloads it): {why}");
        std::process::exit(2)
    })
}

fn ja_main(mode: &str, args: &[String]) {
    let data = args.iter().position(|a| a == "--data").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from);
    let g = polyg2p::G2p::new(data.as_deref());
    let ja = japanese_or_exit(&g);
    let mut out = BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().split(b'\n') {
        let line = String::from_utf8_lossy(&line.unwrap()).trim_end_matches('\r').to_string();
        let text = polyg2p::text_pass_digits(&line, polyg2p::Lang::Ja);
        let r = if mode == "ja-kana" {
            ja.prosody_kana(&text)
        } else if mode == "ja-morphs" {
            ja.morphs(&line).iter().map(|(s, f)| format!("{s}/{f}")).collect::<Vec<_>>().join("\t")
        } else if mode == "ja-entries" {
            ja.entries(&line).iter().map(|(f, c)| format!("{c}/{f}")).collect::<Vec<_>>().join("\t")
        } else if mode == "ja-pos" {
            ja.words(&text).iter().map(|w| format!("{}/{}/{}", w.pos, w.kind, w.base)).collect::<Vec<_>>().join("\t")
        } else {
            ja.words(&text).iter().map(|w| format!("{}/{}/{}/{}/{}", w.string, w.pron, w.acc, w.mora_size, w.chain_flag)).collect::<Vec<_>>().join("\t")
        };
        writeln!(out, "{r}").unwrap();
    }
}

/// `g2p zh-pinyin|zh-tw-pinyin|yue-jyutping [--data DIR] [--lexical]`: readings of each line, a space between
/// syllables and ` / ` between words; Mandarin after tone sandhi unless `--lexical`.
/// `g2p zh-segment`: words with their dictionary readings (the input of tools/train_zh_ctx.py).
fn chinese_main(mode: &str, args: &[String]) {
    let data = args.iter().position(|a| a == "--data").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from).or_else(|| std::env::var_os("POLYG2P_DATA").map(std::path::PathBuf::from));
    let lexical = args.iter().any(|a| a == "--lexical");
    let g = polyg2p::G2p::new(data.as_deref());
    let lang = match mode {
        "yue-jyutping" => polyg2p::Lang::Yue,
        "zh-tw-pinyin" => polyg2p::Lang::ZhTw,
        _ => polyg2p::Lang::Zh,
    };
    if let Some(why) = g.missing_data(lang) {
        eprintln!("g2p: {why}");
        std::process::exit(2)
    }
    let mut out = BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().split(b'\n') {
        let line = String::from_utf8_lossy(&line.unwrap()).trim_end_matches('\r').to_string();
        let r = match (g.mandarin_status(), g.cantonese_status()) {
            (_, Ok(y)) if lang == polyg2p::Lang::Yue => y.jyutping(&polyg2p::text_pass_digits(&line, lang), true),
            (Ok(z), _) if mode == "zh-segment" => z.segmented(&line),
            (Ok(z), _) => z.pinyin(&polyg2p::text_pass_digits(&line, lang), lang == polyg2p::Lang::ZhTw, !lexical, true),
            _ => String::new(),
        };
        writeln!(out, "{r}").unwrap();
    }
}

/// `g2p rules-check CODE...`: the errors of the rule files (all of them without a code), exit 1 when there are any.
/// `g2p rules-trace CODE WORD...`: every step of a word through the rules. `g2p rules-phones CODE`: the phones the
/// file can write. `g2p rules-list`: code, script and name of every rule-file language.
/// With `POLYG2P_RULES=DIR` the files of DIR are read instead of the built-in ones (`docs/rule-files.md`).
fn rules_main(mode: &str, args: &[String]) {
    use polyg2p::ruleset;
    let get = |c: &String| {
        ruleset::find(c).map(ruleset::entry).unwrap_or_else(|| {
            eprintln!("g2p: no rule file for {c}");
            std::process::exit(2)
        })
    };
    match mode {
        "rules-check" => {
            let list: Vec<&ruleset::Entry> = if args.is_empty() { ruleset::all().iter().collect() } else { args.iter().map(get).collect() };
            let mut bad = false;
            for e in list {
                for m in e.check() {
                    bad = true;
                    println!("{}: {m}", e.code);
                }
                if e.rules().numbers.is_some() {
                } else if !e.rules().has_numbers() {
                    println!("{}: note: no [num] section, numbers are not read", e.code);
                } else if e.rules().cardinal(0).is_empty() {
                    println!("{}: note: no word for 0", e.code);
                }
                let alike = e.rules().alike();
                if let Some((a, b)) = alike.first() {
                    println!("{}: note: {a} and {b} have the same words, as {} pairs of numbers do", e.code, alike.len());
                }
            }
            std::process::exit(i32::from(bad))
        }
        "rules-trace" if args.len() > 1 => {
            let r = get(&args[0]).rules();
            for w in &args[1..] {
                let mut steps = Vec::new();
                if let Some(out) = r.borrowed(&r.lower(w)) {
                    println!("{w}\n  =        {} (by the word list of `lexicon`)", polyg2p::fold_for_test(&out));
                    continue;
                }
                // (a word of the English dictionary, with POLYG2P_DATA set)
                let english = polyg2p::Lang::parse(&args[0]).and_then(|l| polyg2p::default_engine().english_in(l, &r.lower(w)));
                let out = match english {
                    Some((en, own)) => {
                        steps.push(format!("english  {en}"));
                        own
                    }
                    None => r.word_traced(&r.lower(w), Some(&mut steps)),
                };
                println!("{w}\n  {}\n  =        {}", steps.join("\n  "), polyg2p::fold_for_test(&out));
            }
        }
        "rules-phones" if args.len() == 1 => println!("{}", get(&args[0]).rules().output_phones().join(" ")),
        "rules-list" => ruleset::all().iter().for_each(|e| println!("{}\t{}\t{}", e.code, e.script, e.name)),
        _ => {
            eprintln!("usage: g2p rules-check [CODE...] | rules-trace CODE WORD... | rules-phones CODE | rules-list");
            std::process::exit(2)
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(m @ ("zh-pinyin" | "zh-tw-pinyin" | "yue-jyutping" | "zh-segment")) = args.get(1).map(String::as_str) {
        return chinese_main(m, &args);
    }
    if args.get(1).is_some_and(|a| a == "--counted-from") {
        // tools/test_words.py asks before it scores test words
        return print!("{}", include_str!("../../data/counted_from.txt"));
    }
    if let Some(m) = args.get(1).filter(|m| m.starts_with("rules-")) {
        return rules_main(m, &args[2..]);
    }
    if let Some(m @ ("ja-kana" | "ja-words" | "ja-pos" | "ja-morphs" | "ja-entries")) = args.get(1).map(String::as_str) {
        return ja_main(m, &args);
    }
    if let Some(l) = args.get(1).and_then(|a| a.strip_suffix("-readings")) {
        if polyg2p::polyphone::PolyLang::parse(l).is_none() {
            eprintln!("usage: g2p <zh|yue|ja>-readings [--data DIR]");
            std::process::exit(2)
        }
        return readings_main(l, &args);
    }
    if let Some(why) = args.get(1).and_then(|l| polyg2p::Lang::unsupported(l)) {
        eprintln!("g2p: {why}");
        std::process::exit(2)
    }
    // an Arabic code may carry a script subtag: `ar-eg-Latn` is Arabizi (`polyg2p::Lang::parse_script`)
    // and a register subtag: `ar-hijz-x-casual` (`polyg2p::Lang::split_register`)
    // and may name a local variety: `ar-iq-mosul`, `ar-kw` (`polyg2p::ar::Accent`), read as its parent with its own consonants
    let local = args.get(1).and_then(|l| polyg2p::ar::Accent::parse(polyg2p::Lang::split_register(l).0));
    let register = local.is_some() || args.get(1).is_some_and(|l| polyg2p::Lang::split_register(l).1.is_some());
    let (lang, latn) = args.get(1).and_then(|l| polyg2p::Lang::parse_script(local.map_or(polyg2p::Lang::split_register(l).0, |a| a.parent.code()))).filter(|(l, _)| !register || l.ar_dialect().is_some_and(|d| d != polyg2p::ar::Dialect::Msa)).unwrap_or_else(|| {
        eprintln!("usage: g2p <en|es|it|de|ru|ar-eg-Latn|...> [--data DIR] [--words] [--text|--text=digits]");
        std::process::exit(2)
    });
    if !lang.implemented() {
        eprintln!("g2p: language '{}' is not implemented", args[1]);
        std::process::exit(2)
    }
    // --data, else POLYG2P_DATA (the variable the Python package reads)
    let data = args
        .iter()
        .position(|a| a == "--data")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("POLYG2P_DATA").filter(|v| !v.is_empty()).map(std::path::PathBuf::from));
    if lang == polyg2p::Lang::Ru && !args.iter().any(|a| a == "--text" || a == "--text=digits") && !data.as_ref().is_some_and(|d| d.join("ru_accents.lex").is_file()) {
        eprintln!("g2p: no ru_accents.lex in the data folder (--data DIR or POLYG2P_DATA): Russian stress is guessed by suffix rules and is often wrong");
    }
    let g = polyg2p::G2p::new(data.as_deref());
    if let Some(why) = g.missing_data(lang).filter(|_| !args.iter().any(|a| a == "--text" || a == "--text=digits")) {
        eprintln!("g2p: {why} (--data DIR or POLYG2P_DATA)");
        std::process::exit(2)
    }
    if let Some(why) = g.incomplete_data(lang).filter(|_| !args.iter().any(|a| a == "--text" || a == "--text=digits")) {
        eprintln!("g2p: {why} (--data DIR or POLYG2P_DATA)");
    }
    // --text: the line as it is read out, in words; --text=digits: only what is rewritten before words are split, numbers stay digits
    let text_only = args.iter().any(|a| a == "--text" || a == "--text=digits");
    let digits = args.iter().any(|a| a == "--text=digits");
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut out = BufWriter::new(io::stdout().lock());
    // invalid UTF-8 in one line must not lose the batch: decode each line lossily
    let mut lines = stdin.lock().split(b'\n').map(|l| {
        l.map(|mut b| {
            if b.last() == Some(&b'\r') {
                b.pop();
            }
            String::from_utf8_lossy(&b).into_owned()
        })
    });
    loop {
        let mut chunk: Vec<String> = Vec::with_capacity(if interactive { 1 } else { CHUNK });
        while chunk.len() < chunk.capacity() {
            match lines.next() {
                Some(l) => chunk.push(l.expect("stdin")),
                None => break,
            }
        }
        if chunk.is_empty() {
            break;
        }
        if text_only {
            for l in &chunk {
                writeln!(out, "{}", if digits { polyg2p::text_pass_digits(l, lang) } else { polyg2p::text_pass(l, lang) }).unwrap();
            }
        } else if latn || register {
            for l in &chunk {
                writeln!(out, "{}", g.phonemize_code(l, &args[1]).unwrap_or_default()).unwrap();
            }
        } else {
            for l in &chunk {
                let left: String = g.unread(l, lang).into_iter().collect();
                if !left.is_empty() {
                    let why = g.mandarin_status().err().map_or(String::new(), |why| format!(": {why}"));
                    eprintln!("g2p: characters without a reading in {}, left out: {left}{why}", lang.code());
                }
            }
            for ph in g.phonemize_batch(&chunk, lang) {
                writeln!(out, "{ph}").unwrap();
            }
        }
        if interactive {
            out.flush().unwrap();
        }
    }
}
