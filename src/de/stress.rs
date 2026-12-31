//! The main stress of German words that no list has: loans whose end carries it (Attraktivit|ät, Fischer|ei), nouns of a prefix (Ándrohung),
//! first parts in e- that are no prefix (Best|marke, Erd|kunde), names of places and regions (Pfaffenh|ofen, Süd|afrika), Greek and Latin
//! first parts (Mikro|welle, but psycho|somatisch) and short words in a vowel (Akku). Duden, Das Aussprachewörterbuch, gives the rules.

/// Where each vowel of `p` starts; a diphthong is one.
fn vowels(p: &str) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let mut before = ' ';
    for (i, c) in p.char_indices() {
        let second = matches!((before, c), ('a', 'ɪ' | 'ʊ') | ('ɔ', 'ø') | ('ʊ', 'ɐ'));
        if "aɑeɛiɪoɔuʊyʏøœəɜɐ".contains(c) && !second {
            out.push(i);
        }
        before = if second { ' ' } else { c };
    }
    out
}

/// Which vowel has the main stress, from the first.
fn main(p: &str) -> Option<usize> {
    let at = p.find('ˈ')? + 'ˈ'.len_utf8();
    vowels(p).iter().position(|&v| v == at)
}

/// The main stress on vowel `k`; one before it becomes secondary when `keep` and a vowel lies between, the others go.
fn at(p: &str, k: usize, keep: bool) -> String {
    let old = main(p);
    let vs = vowels(p);
    let mut out = String::with_capacity(p.len() + 4);
    for (i, c) in p.char_indices() {
        if let Some(n) = vs.iter().position(|&v| v == i) {
            let had = p[..i].ends_with('ˌ');
            if n == k {
                out.push('ˈ');
                if c == 'ə' {
                    out.push_str("eː"); // no stressed schwa
                    continue;
                }
            } else if n + 1 < k && keep && (Some(n) == old && old == Some(0) || had) || n > k + 1 && (had || Some(n) == old) {
                out.push('ˌ');
            }
        }
        if !matches!(c, 'ˈ' | 'ˌ') {
            out.push(c);
        }
    }
    out
}

/// The main stress on the vowel `n` from the end (1 is the last).
fn from_end(p: &str, n: usize, keep: bool) -> String {
    match vowels(p).len().checked_sub(n) {
        Some(k) => at(p, k, keep),
        None => p.to_string(),
    }
}

/// The end of `p` from its vowel `n` from the end is `tail`, which has the main stress.
fn ending(p: &str, n: usize, tail: &str) -> String {
    // Fotograf|jən: the i of the ending was read as a consonant
    if tail == "ˈiːən" && let Some(b) = p.strip_suffix("jən") {
        let k = vowels(b).len();
        return at(&format!("{b}iːən"), k, true);
    }
    let vs = vowels(p);
    let Some(k) = vs.len().checked_sub(n) else { return p.to_string() };
    let head = p[..vs[k]].trim_end_matches(['ˈ', 'ˌ']);
    let head = at(&format!("{head}a"), k, true);
    let head = head.strip_suffix('a').unwrap_or(&head).trim_end_matches('ˈ');
    format!("{head}{tail}")
}

/// Ends of loans: the letters, how many vowels they have, their sounds.
const LOAN: &[(&str, usize, &str)] = &[
    ("istische", 3, "ˈɪstɪʃə"), ("istischen", 3, "ˈɪstɪʃən"), ("istischer", 3, "ˈɪstɪʃɜ"), ("istisches", 3, "ˈɪstɪʃəs"), ("istischem", 3, "ˈɪstɪʃəm"), ("istisch", 2, "ˈɪstɪʃ"),
    ("matische", 3, "ˈɑːtɪʃə"), ("matischen", 3, "ˈɑːtɪʃən"), ("matischer", 3, "ˈɑːtɪʃɜ"), ("matisches", 3, "ˈɑːtɪʃəs"), ("matischem", 3, "ˈɑːtɪʃəm"), ("matisch", 2, "ˈɑːtɪʃ"),
    ("etisch", 2, "ˈeːtɪʃ"), ("etische", 3, "ˈeːtɪʃə"), ("etischen", 3, "ˈeːtɪʃən"), ("etischer", 3, "ˈeːtɪʃɜ"), ("etisches", 3, "ˈeːtɪʃəs"),
    ("anisch", 2, "ˈɑːnɪʃ"), ("anische", 3, "ˈɑːnɪʃə"), ("anischen", 3, "ˈɑːnɪʃən"), ("anischer", 3, "ˈɑːnɪʃɜ"), ("anisches", 3, "ˈɑːnɪʃəs"),
    ("logisch", 2, "ˈoːɡɪʃ"), ("logische", 3, "ˈoːɡɪʃə"), ("logischen", 3, "ˈoːɡɪʃən"), ("logischer", 3, "ˈoːɡɪʃɜ"), ("logisches", 3, "ˈoːɡɪʃəs"),
    ("nomisch", 2, "ˈoːmɪʃ"), ("nomische", 3, "ˈoːmɪʃə"), ("nomischen", 3, "ˈoːmɪʃən"), ("nomischer", 3, "ˈoːmɪʃɜ"), ("nomisches", 3, "ˈoːmɪʃəs"),
    ("ismus", 2, "ˈɪsmʊs"), ("ismen", 2, "ˈɪsmən"),
    ("tivität", 1, "ˈɛːt"), ("tivitäten", 2, "ˈɛːtən"), ("lität", 1, "ˈɛːt"), ("litäten", 2, "ˈɛːtən"), ("izität", 1, "ˈɛːt"),
    ("graphie", 1, "ˈiː"), ("grafie", 1, "ˈiː"), ("logie", 1, "ˈiː"), ("therapie", 1, "ˈiː"), ("nomie", 1, "ˈiː"), ("fantasie", 1, "ˈiː"), ("pathie", 1, "ˈiː"), ("asthenie", 1, "ˈiː"), ("metrie", 1, "ˈiː"),
    ("graphien", 2, "ˈiːən"), ("grafien", 2, "ˈiːən"), ("logien", 2, "ˈiːən"), ("therapien", 2, "ˈiːən"), ("tegien", 2, "ˈiːən"),
    ("tiell", 1, "jˈɛl"), ("tielle", 2, "jˈɛlə"), ("tiellen", 2, "jˈɛlən"), ("tieller", 2, "jˈɛlɜ"), ("tielles", 2, "jˈɛləs"), ("ziell", 1, "jˈɛl"), ("zielle", 2, "jˈɛlə"), ("ziellen", 2, "jˈɛlən"), ("zieller", 2, "jˈɛlɜ"), ("zielles", 2, "jˈɛləs"), ("riell", 1, "jˈɛl"), ("rielle", 2, "jˈɛlə"), ("riellen", 2, "jˈɛlən"), ("rieller", 2, "jˈɛlɜ"), ("rielles", 2, "jˈɛləs"), ("turell", 1, "ˈɛl"), ("mentell", 1, "ˈɛl"), ("suell", 1, "ˈɛl"),
    ("arität", 1, "ˈɛːt"), ("tarismus", 2, "ˈɪsmʊs"), ("ograf", 1, "ˈɑːf"), ("ografen", 2, "ˈɑːfən"), ("ograph", 1, "ˈɑːf"), ("agraf", 1, "ˈɑːf"), ("agrafen", 2, "ˈɑːfən"),
];

/// The ends of `LOAN` that also close a compound of German words (Welt|politik) are read so only when the first part is one of these.
const COMBINING: &[&str] = &[
    "aero", "afro", "agro", "andro", "anthropo", "anti", "auto", "bi", "bio", "chemo", "chrono", "demo", "disko", "elektro", "ethno", "etymo", "foto", "geo", "gynä", "hetero", "homo", "hydro", "hyper",
    "hypo", "infra", "inter", "intra", "karto", "klima", "krypto", "makro", "mega", "meta", "mikro", "mono", "morpho", "multi", "neo", "neuro", "öko", "orni", "ortho", "paläo", "para", "patho", "phäno", "philo", "phono", "photo",
    "phylo", "physio", "poly", "prä", "proto", "pseudo", "psycho", "radio", "rätoro", "retro", "serbo", "sozio", "stereo", "techno", "tele", "theo", "thermo", "topo", "trans", "tschecho", "typo", "ultra", "xeno", "zoo", "zyto",
];

/// Prefixes and first parts with the stress before a German noun: Mikro|welle, Öko|strom, Super|held.
const FIRST: &[(&str, &str)] = &[
    ("bio", "bˈiːoː"), ("euro", "ˈɔøroː"), ("geo", "ɡˈeːoː"), ("makro", "mˈakɾoː"), ("mikro", "mˈiːkɾoː"), ("mini", "mˈɪniː"), ("multi", "mˈʊltiː"), ("öko", "ˈøːkoː"), ("poli", "pˈoːliː"), ("super", "zˈuːpɜ"), ("vize", "fˈiːtsə"),
    ("ex", "ˈɛks"), ("video", "vˈiːdeːoː"), ("kaffee", "kˈafeː"), ("pop", "pˈɔp"), ("rot", "rˈoːt"), ("kilo", "kˈiːloː"), ("thermo", "tˈɛɾmoː"), ("turbo", "tˈʊɐboː"), ("mono", "mˈoːnoː"),
];

/// First parts that look like a prefix or are too short to be found: Best|marke, Erb|gut, Geh|stock.
const SHORT_FIRST: &[(&str, &str)] = &[
    ("best", "bˈɛst"), ("erb", "ˈɛɾp"), ("erd", "ˈeːɾt"), ("geh", "ɡˈeː"), ("geld", "ɡˈɛlt"), ("impf", "ˈɪmpf"), ("aal", "ˈɑːl"), ("tee", "tˈeː"), ("elf", "ˈɛlf"), ("hub", "hˈuːp"), ("rot", "rˈoːt"), ("ski", "ʃˈiː"), ("neu", "nˈɔø"),
    ("tür", "tˈyːɾ"), ("ton", "tˈoːn"), ("huf", "hˈuːf"), ("blut", "blˈuːt"), ("alp", "ˈalp"), ("start", "ʃtˈaɾt"), ("amok", "ˈɑːmɔk"), ("akku", "ˈakuː"), ("jahr", "jˈɑːɾ"), ("glatt", "ɡlˈat"), ("schad", "ʃˈɑːt"), ("stick", "ʃtˈɪk"), ("roh", "rˈoː"),
];

/// Ends of names of places with the stress when more than one syllable is before them: Reckling|hausen, Pfaffen|hofen; -hofen, -hagen always.
const PLACE: &[(&str, usize, &str)] = &[
    ("hausen", 2, "ˈaʊzən"), ("hausens", 2, "ˈaʊzəns"), ("hausener", 3, "ˈaʊzənɜ"), ("hofen", 2, "ˈoːfən"), ("hofens", 2, "ˈoːfəns"), ("hofener", 3, "ˈoːfənɜ"), ("nofen", 2, "ˈoːfən"), ("nofens", 2, "ˈoːfəns"),
    ("hagen", 2, "ˈɑːɡən"), ("hagens", 2, "ˈɑːɡəns"), ("hagener", 3, "ˈɑːɡənɜ"), ("leiningen", 3, "ˈaɪnɪŋən"),
];

const REGION: &[&str] = &["afrika", "afrikas", "amerika", "amerikas", "europa", "europas", "asien", "asiens", "korea", "koreas", "vietnam", "holstein", "friesland", "england", "afrikaner", "amerikaner", "koreaner", "europäer", "asiate"];
const SIDE: &[&str] = &["süd", "nord", "ost", "west", "südost", "südwest", "nordost", "nordwest", "zentral", "latein", "mittel"];
const DAYS: &[&str] = &["montag", "dienstag", "mittwoch", "donnerstag", "freitag", "samstag", "sonntag"];

/// Words of a class: names in -stan, terms of grammar in -iv, which have the stress at the beginning although adjectives in -iv have it at the end.
const WORDS: &[(&str, &str)] = &[
    ("ablativ", "ˈaplatiːf"), ("adjektiv", "ˈatjɛktiːf"), ("akkusativ", "ˈakuːzatiːf"), ("aktiv", "ˈaktiːf"), ("dativ", "dˈɑːtiːf"), ("genitiv", "ɡˈeːniːtiːf"), ("imperativ", "ˈɪmpeːratiːf"), ("indikativ", "ˈɪndiːkatiːf"),
    ("infinitiv", "ˈɪnfiːniːtiːf"), ("komparativ", "kˈɔmparatiːf"), ("konjunktiv", "kˈɔnjʊŋktiːf"), ("nominativ", "nˈoːmiːnatiːf"), ("optativ", "ˈɔptatiːf"), ("passiv", "pˈasiːf"), ("perfekt", "pˈɛɾfɛkt"), ("plural", "plˈuːrɑːl"),
    ("präfix", "pɾˈɛːfɪks"), ("singular", "zˈɪŋɡuːlɑːɾ"), ("substantiv", "zˈʊpstantiːf"), ("suffix", "zˈʊfɪks"), ("superlativ", "zˈuːpɜlatiːf"),
    ("absurdistan", "apzˈʊɐdɪstɑːn"), ("afghanistan", "afɡˈɑːnɪstɑːn"), ("kasachstan", "kˈɑːzaxstɑːn"), ("kirgisistan", "kɪɾɡˈiːzɪstɑːn"), ("kirgistan", "kˈɪɾɡɪstɑːn"), ("kurdistan", "kˈʊɐdɪstɑːn"), ("pakistan", "pˈɑːkɪstɑːn"),
    ("tadschikistan", "taʤˈiːkɪstɑːn"), ("turkmenistan", "tʊɐkmˈeːnɪstɑːn"), ("usbekistan", "ʊsbˈeːkɪstɑːn"),
];
/// The terms of `WORDS` that are also adjectives with the stress at the end.
const NOUN_ONLY: &[&str] = &["aktiv", "passiv", "perfekt"];

/// Short words and names in a vowel that keep the stress on the end: they are French or have the ending -ie, or are listed.
fn end_stressed(lw: &str) -> bool {
    ["ee", "eau", "ou", "é", "eu", "ie", "ei", "au", "ai", "äu"].iter().any(|e| lw.ends_with(e)) || ["büro", "niveau", "depot", "trikot", "hurra", "papa", "mama", "voila", "bourgeoisie", "soundso", "wieso", "sowieso", "ebenso", "genauso", "umso", "oho", "aha", "haha", "tabu", "peru", "filou", "nanu", "ragout", "juhu", "dazu", "hierzu", "hinzu", "wozu"].contains(&lw)
}

/// Sounds that depend on the parts of a word: Nerven|kostüm with f, Hatsch|ek, box with a short o, Stick|stoff with ʃ, an|ver|trauen.
pub fn sounds(lw: &str, p: String) -> String {
    let mut p = p;
    if lw.contains("nerven") {
        p = p.replace("nˈɛɾvən", "nˈɛɾfən").replace("nˌɛɾvən", "nˌɛɾfən");
    }
    if lw.contains("anver") || lw.contains("unver") {
        p = p.replace("nvɜ", "nfɛɾ").replace("nvɛɾ", "nfɛɾ");
    }
    if lw.ends_with("ek") && !lw.ends_with("thek") {
        p = p.strip_suffix("ək").map(|b| format!("{b}ɛk")).unwrap_or(p);
    }
    if lw.contains("ox") {
        p = p.replace("oːks", "ɔks");
    }
    if lw.contains("terpen") && !lw.contains("terpent") {
        p = p.replace("tɜpən", "tɛɾpˈeːn").replace("tˈɜpən", "tɛɾpˈeːn");
    }
    // the head keeps its ʃ
    const HEADS: &[(&str, &str)] = &[("stoff", "ɔf"), ("stürm", "ʏɾm"), ("steuer", "ɔøɜ"), ("stadt", "at"), ("stadi", "ɑːd"), ("strukt", "ɾʊkt"), ("spekta", "ɛkt")];
    for (h, ph) in HEADS {
        if lw.find(h).is_some_and(|i| i > 1) && (*h != "strukt" || lw.contains("infra")) {
            let c = if h.starts_with("sp") { 'p' } else { 't' };
            for m in ["", "ˈ", "ˌ"] {
                let (a, b) = match ph.strip_prefix('ɾ') {
                    Some(v) => (format!("s{c}ɾ{m}{v}"), format!("ʃ{c}ɾ{m}{v}")),
                    None => (format!("s{c}{m}{ph}"), format!("ʃ{c}{m}{ph}")),
                };
                p = p.replace(&a, &b);
            }
        }
    }
    p
}

/// un|begrenzt, un|verzüglich: the words made from a participle have the main stress on un-.
pub fn participle(lw: &str, p: String) -> String {
    let made = lw.strip_prefix("un").is_some_and(|b| ["be", "ge", "ver", "er", "ent", "zer", "miss", "voll"].iter().any(|x| b.starts_with(x)))
        && ["t", "te", "ten", "ter", "tes", "tem", "theit", "en", "ene", "enen", "ener", "enes", "lich", "liche", "licher", "liches"].iter().any(|e| lw.ends_with(e));
    if made && p.starts_with('ʊ') && !p.starts_with("ʊɐ") && main(&p).is_some_and(|k| k > 0) { at(&p, 0, true) } else { p }
}

/// What holds for listed words too: the terms of grammar and the names in -stan, the plural of -ie (Strategien), the participles with un-.
pub fn known(w: &str, lw: &str, p: String, read: &dyn Fn(&str) -> String) -> String {
    let noun = w.starts_with(char::is_uppercase);
    let (base, s) = lw.strip_suffix('s').filter(|b| WORDS.iter().any(|x| x.0 == *b)).map_or((lw, ""), |b| (b, "s"));
    if (noun || !NOUN_ONLY.contains(&base)) && let Some((_, r)) = WORDS.iter().find(|x| x.0 == base) {
        return format!("{r}{s}");
    }
    if noun && p.ends_with("jən") && let Some(b) = lw.strip_suffix('n').filter(|b| b.ends_with("ie") && b.len() > 5) {
        let q = read(&super::capitalize(b));
        if q.ends_with("ˈiː") {
            return q + "ən";
        }
    }
    participle(lw, p)
}

/// `p`, the reading of `w` (`lw` in small letters), which is in no list, with the stress of its class. `has`: the list has the word;
/// `read`: the reading of a part.
pub fn place(w: &str, lw: &str, p: String, has: &dyn Fn(&str) -> bool, read: &dyn Fn(&str) -> String) -> String {
    let noun = w.starts_with(char::is_uppercase);
    let p = super::orin(lw, p);
    // Jahrhundert|e, Exemplar|e: the plural keeps the stress
    if noun && let Some((b, end)) = [("en", "ən"), ("es", "əs"), ("er", "ɜ"), ("e", "ə")].iter().find_map(|(e, ph)| lw.strip_suffix(e).filter(|b| b.chars().count() > 4 && !b.ends_with("or") && has(&super::capitalize(b))).map(|b| (b, *ph))) {
        let q = read(&super::capitalize(b));
        if main(&q).is_some() && main(&q) != main(&p) && vowels(&q).len() + 1 == vowels(&p).len() {
            let q = if q.ends_with('s') && !b.ends_with("ss") { format!("{}z", &q[..q.len() - 1]) } else { q };
            return super::feminine_reading(b, &q, end);
        }
    }
    let p = participle(lw, p);
    let Some(now) = main(&p) else { return p };
    let n = vowels(&p).len();
    let is_vowel = |x: &str| x.starts_with(['a', 'e', 'i', 'o', 'u', 'ä', 'ö', 'ü', 'y']);
    // a German word, not only an end of one
    let head = |x: &str| x.chars().count() > 2 && x.contains(['a', 'e', 'i', 'o', 'u', 'ä', 'ö', 'ü']) && (has(x) || ["s", "es", "e", "en", "er", "n", "ung", "ungen", "in", "ern", "ig", "ige", "igen"].iter().any(|e| x.strip_suffix(e).is_some_and(|b| b.chars().count() > 2 && (has(b) || has(&format!("{b}en"))))));
    let compound = |first: &str, rest: &str| format!("{first}{}", super::secondary(&read(&if noun { super::capitalize(rest) } else { rest.to_string() })));

    // Bäcker|ei, Schmeichel|ei; not Hühner|ei, allerlei
    if let Some((k, tail)) = [("erei", 1, "ˈaɪ"), ("ereien", 2, "ˈaɪən"), ("elei", 1, "ˈaɪ"), ("eleien", 2, "ˈaɪən")].iter().find(|x| lw.ends_with(x.0)).map(|x| (x.1, x.2))
        && noun && n > k + 1
        && !["vogelei", "hühnerei", "osterei", "spiegelei", "erlei", "wachtelei", "vogeleier"].iter().any(|x| lw.contains(x))
    {
        let q = ending(&p, k, tail);
        return q.replace("ɛlˈaɪ", "əlˈaɪ").replace("eːrˈaɪ", "ərˈaɪ");
    }
    if let Some(rest) = SIDE.iter().find_map(|x| lw.strip_prefix(x).filter(|r| REGION.contains(r))) {
        let side = &lw[..lw.len() - rest.len()];
        let first = read(side).replace('ˈ', "ˌ");
        return format!("{first}{}", read(&super::capitalize(rest)));
    }
    if DAYS.iter().any(|d| lw.strip_prefix(d).is_some_and(|r| matches!(r, "abend" | "abends" | "abende"))) && let Some(k) = p.rfind("ˌ") {
        let v = k + 'ˌ'.len_utf8();
        if let Some(k) = vowels(&p).iter().position(|&x| x == v) {
            return at(&p, k, true);
        }
    }
    if noun && let Some((e, k, tail)) = PLACE.iter().find(|x| lw.ends_with(x.0)) {
        let before = n.saturating_sub(*k);
        if before > 1 && !["mühlhaus", "schaffhaus", "nordhaus", "oberhaus", "unterhaus", "niederhaus"].iter().any(|x| lw.starts_with(x)) || before == 1 && !e.starts_with("hausen") {
            return ending(&p, *k, tail);
        }
    }
    // Best|marke, Hub|raum
    let two = |x: &str| x.char_indices().skip(3).any(|(i, _)| has(&x[..i]) && head(&x[i..]) || x[..i].ends_with(['s', 'n']) && has(&x[..i - 1]) && head(&x[i..]));
    if let Some((f, r)) = SHORT_FIRST.iter().find(|(f, _)| lw.strip_prefix(*f).is_some_and(|r| (head(r) || two(r)) && !["en", "er", "ig"].iter().any(|x| r.starts_with(x)))).filter(|_| !["be", "ge", "er"].iter().any(|x| lw.strip_prefix(x).is_some_and(|r| head(r)))).filter(|x| noun || matches!(x.0, "erd" | "aal" | "stick" | "schad")) {
        let rest = &lw[f.len()..];
        if now > 0 || p.contains("jɜ") {
            return compound(r, rest);
        }
    }
    if noun && let Some((f, r)) = FIRST.iter().find(|(f, _)| lw.strip_prefix(*f).is_some_and(|r| r.chars().count() > 3 && !lw.starts_with("minist") && !lw.starts_with("supervis") && head(r) && !(is_vowel(r) && *f == "ex"))) {
        let rest = &lw[f.len()..];
        if !LOAN.iter().any(|x| rest.ends_with(x.0)) && now > 0 {
            return compound(r, rest);
        }
    }
    // An|drohung, Zu|lieferer: a noun of a prefix and a listed stem
    if noun && now > 0 && let Some((f, rest)) = ["nach", "auf", "aus", "ein", "vor", "mit", "bei", "her", "hin", "weg", "end", "ab", "an", "zu"].iter().find_map(|f| lw.strip_prefix(f).map(|r| (*f, r))) {
        let known = has(rest) || ["ung", "ungen", "er", "ern", "erin"].iter().any(|e| rest.strip_suffix(e).is_some_and(|b| b.chars().count() > 2 && (has(&format!("{b}en")) || b.ends_with(['r', 'l']) && has(&format!("{b}n")))));
        if known && rest.chars().count() > 2 && !(f == "zu" && (rest.starts_with("sammen") || rest.starts_with("rück"))) {
            return compound(&super::prefix_reading(f), rest);
        }
    }
    // Glatt|eis, Finanz|amt: heads that begin with a vowel
    if noun && let Some((first, h)) = ["öl", "eis", "eisen", "art", "all", "ei", "arm", "auge", "abend", "amt", "insel", "ofen", "ort", "uhr", "obst", "anzug", "eingang", "ausgang", "antrag", "akte", "egel", "umsatz", "anteil"].iter().find_map(|h| lw.strip_suffix(h).filter(|a| a.chars().count() > 2 && has(a)).map(|a| (a, *h))) {
        return compound(&read(&super::capitalize(first)), h);
    }
    // the ends of loans
    if let Some((e, k, tail)) = LOAN.iter().filter(|x| lw.ends_with(x.0)).max_by_key(|x| x.0.len()) {
        let b = &lw[..lw.len() - e.len()];
        let start = n.saturating_sub(*k);
        // the first part is a German word of its own: Massen|tourismus, Welt|politik
        let own = (4..b.len()).any(|i| b.is_char_boundary(i) && (has(&b[..i]) || b[..i].ends_with(['s', 'n']) && has(&b[..i - 1])) && !COMBINING.contains(&&b[..i]) && b[i..].contains(['a', 'e', 'i', 'o', 'u']) && !is_vowel(&b[i..]) && (has(&format!("{}{e}", &b[i..]))));
        if start > 0 && now != start && !own && !lw.starts_with("un") {
            return ending(&p, *k, tail).replace("jj", "j").replace("ijˈ", "jˈ");
        }
    }
    // Trˈaktor, Spˈonsor, the plural -toren apart
    if noun && now + 1 == n && n > 1 && ["ktor", "ator", "nsor", "ssor", "otor"].iter().any(|e| lw.ends_with(e)) {
        return from_end(&p, 2, true);
    }
    // Pr|aktikum, Alg|orithmus: a syllable before the last two of the Latin ending
    if let Some(k) = [("ikum", 3), ("ika", 3), ("ithmus", 2)].iter().find(|x| lw.ends_with(x.0)).map(|x| x.1)
        && n >= k && !lw.ends_with("publikum") && noun && n > 2
    {
        return from_end(&p, k, true);
    }
    // Akku, Disko, Soli: a last vowel has no stress; Cabrio, Radio: nor has the i before it
    let c: Vec<char> = lw.chars().rev().take(3).collect();
    if now + 1 == n && n > 1 && matches!(c[0], 'a' | 'i' | 'o' | 'u' | 'y') && !end_stressed(lw) && c[0] != c[1] && !(matches!(c[0], 'i' | 'y') && is_vowel(&c[1].to_string())) && !lw.chars().all(|x| "ivxlcdm".contains(x)) {
        return from_end(&p, if c[1] == 'i' && n > 2 { 3 } else { 2 }, false);
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved() {
        assert_eq!(vowels("fˈɪʃəraɪ").len(), 3);
        assert_eq!(ending("fˈɪʃəraɪ", 1, "ˈaɪ"), "fˌɪʃərˈaɪ");
        assert_eq!(from_end("akˈuː", 2, false), "ˈakuː");
        assert_eq!(at("ʊnbəɡɾˈɛntst", 0, true), "ˈʊnbəɡɾˌɛntst");
    }

    #[test]
    fn words_are_sorted_by_class() {
        assert!(NOUN_ONLY.iter().all(|w| WORDS.iter().any(|x| x.0 == *w)));
    }
}
