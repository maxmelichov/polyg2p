//! Text normalization shared by the Latin-script languages: abbreviations,
//! dates, decades and German ordinal dates.

use crate::Lang;

/// Unicode decimal digits (category Nd): the zero of each run of ten.
const ZEROS: [u32; 66] = [
    0x30, 0x660, 0x6F0, 0x7C0, 0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66, 0xDE6, 0xE50, 0xED0, 0xF20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946,
    0x19D0, 0x1A80, 0x1A90, 0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10, 0x104A0, 0x10D30, 0x11066, 0x110F0,
    0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0, 0x11650, 0x116C0, 0x11730, 0x118E0, 0x11950, 0x11C50, 0x11D50, 0x11DA0, 0x16A60, 0x16AC0, 0x16B50, 0x1D7CE,
    0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E950, 0x1FBF0,
];

/// The ASCII digit of any decimal digit of Unicode (`２`, `٢`, `२`, `𝟐`).
pub(crate) fn decimal(c: char) -> Option<char> {
    if c.is_ascii() || !crate::chars::number(c) {
        return c.is_ascii_digit().then_some(c);
    }
    let u = c as u32;
    let k = ZEROS.partition_point(|&z| z <= u) - 1;
    char::from_digit(u - ZEROS[k], 10)
}

/// Several numbers whose groups of three have spaces: `1 000 2 000 3 000`, `2 000-3 000 km`. One such number is read by the readers of the languages
/// (`text::tokenize_at`), which leave a longer run of digits alone, as it may be a telephone number or a list (`7 12 100 205`). A run is
/// joined where every number of it is a head and its groups: all of them 000, or the heads short and the ends round (`2 000 3 500`); or where
/// both sides of a dash are such numbers. Korean reads its digits itself, and Swahili and others put the
/// unit before the number: they get the single number joined too.
fn spaced_numbers(text: &str, lang: Lang) -> Option<String> {
    if !text.contains(' ') || !(crate::chars::has_digit(text) || crate::chars::any_byte(text, |b| b >= 0xD9) && text.chars().any(|x| decimal(x).is_some())) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let d = |i: usize| c.get(i).and_then(|&x| decimal(x));
    // the runs of digits with one space between
    let run = |i: usize| -> (Vec<String>, usize) {
        let (mut toks, mut k) = (vec![String::new()], i);
        loop {
            match d(k) {
                Some(x) => toks.last_mut().unwrap().push(x),
                None if c.get(k) == Some(&' ') && d(k + 1).is_some() => toks.push(String::new()),
                None => return (toks, k),
            }
            k += 1;
        }
    };
    let head = |t: &String| t.len() <= 3 && !t.starts_with('0');
    // how many numbers the run is, and which tokens begin one
    let numbers = |t: &[String]| -> Option<Vec<bool>> {
        let zeros: Vec<bool> = t.iter().map(|x| x != "000").collect();
        // (a year stands alone: 2020 5 000)
        let year = |k: usize| t[k].len() == 4 && t.get(k + 1).is_none_or(|x| x != "000");
        if t[0] != "000" && t.iter().any(|x| x == "000") && (0..t.len()).all(|k| !zeros[k] || year(k) || head(&t[k]) && t.get(k + 1).is_some_and(|x| x == "000")) {
            return Some(zeros);
        }
        let begin: Vec<bool> = t.iter().map(|x| x.len() < 3).collect();
        let ok = (0..t.len()).all(|k| if begin[k] { head(&t[k]) && begin.get(k + 1) == Some(&false) } else { k > 0 && t[k].len() == 3 && (begin.get(k + 1) == Some(&false) || t[k].ends_with("00") || t[k].ends_with("50")) });
        ok.then_some(begin)
    };
    let one = |t: &[String]| t.len() > 1 && head(&t[0]) && t[1..].iter().all(|x| x.len() == 3) && !(t.len() == 3 && t[0].len() == 3 && t.iter().all(|x| x != "000"));
    let mut out = String::with_capacity(text.len());
    let (mut i, mut changed) = (0, false);
    // the run before this one ended at a dash and was one number of groups
    let mut left = false;
    // a plain number before a dash: 10-15 000
    let mut plain = false;
    while i < c.len() {
        if d(i).is_none() {
            let dash = matches!(c[i], '-' | '–' | '—') && d(i + 1).is_some();
            (left, plain) = (left && dash, plain && dash);
            out.push(c[i]);
            i += 1;
            continue;
        }
        let (t, e) = run(i);
        let free = i == 0 || !(crate::chars::letter_or_number(c[i - 1]) || matches!(c[i - 1], '+' | '.' | ',' | ':' | '/') || matches!(c[i - 1], '-' | '–' | '—') && i > 1 && d(i - 2).is_some() && !left && !(plain && t.len() == 2 && t[1] == "000"));
        let end = !(matches!(c.get(e), Some('.' | ',' | ':' | '/')) && d(e + 1).is_some());
        let right = || matches!(c.get(e), Some('-' | '–' | '—')) && d(e + 1).is_some() && { let (t, z) = run(e + 1); one(&t) && !matches!(c.get(z), Some('-' | '–' | '—')) };
        let single = free && end && one(&t);
        let begin = if single && (left || right() || lang == Lang::Ko || crate::units::unit_first(lang)) {
            Some((0..t.len()).map(|k| k == 0).collect())
        } else if free && end {
            numbers(&t).filter(|b| b.iter().filter(|x| **x).count() > 1)
        } else {
            None
        };
        (left, plain) = (single, t.len() == 1 && head(&t[0]));
        match begin {
            Some(b) => {
                for (k, x) in t.iter().enumerate() {
                    if k > 0 && (b[k] || lang == Lang::Ko) {
                        // (four digits on both sides of a dash are a telephone number in Korean: 2,000-3,000)
                        out.push(if b[k] { ' ' } else { ',' });
                    }
                    out.push_str(x);
                }
                changed = true;
            }
            None => out.extend(&c[i..e]),
        }
        i = e;
    }
    changed.then_some(out)
}

/// The first pass over a text: digits of other scripts become ASCII digits. The digits a language writes itself stay
/// for its own code, which reads dates, eras and separators by them (Arabic, the Brahmic scripts, the full-width digits of Chinese and Japanese).
pub(crate) fn ascii_digits(text: &str, lang: Lang) -> std::borrow::Cow<'_, str> {
    if let Some(t) = spaced_numbers(text, lang) {
        return ascii_digits(&t, lang).into_owned().into();
    }
    if text.is_ascii() {
        return text.into();
    }
    // the narrow spaces of typesetters between a number and its unit or sign: 300 km
    if crate::chars::any_byte(text, |b| b == 0xE2) && text.contains(['\u{2007}', '\u{2009}', '\u{202F}']) {
        let c: Vec<char> = crate::chars::vec(&text);
        let near = |k: Option<usize>, d: bool| k.and_then(|k| c.get(k)).is_some_and(|x| x.is_ascii_digit() == d);
        let new: String = (0..c.len()).map(|i| if matches!(c[i], '\u{2007}' | '\u{2009}' | '\u{202F}') && near(i.checked_sub(1), true) && near(Some(i + 1), false) { '\u{A0}' } else { c[i] }).collect();
        if new != text {
            return ascii_digits(&new, lang).into_owned().into();
        }
    }
    if !crate::chars::any_byte(text, |b| b >= 0xD9) || !text.chars().any(|c| !c.is_ascii() && crate::chars::number(c) && decimal(c).is_some()) {
        return text.into();
    }
    let brahmic = lang.is_indic() || matches!(lang, Lang::My | Lang::Km | Lang::Th | Lang::Lo) || lang.rule_file().is_some_and(|e| e.script != "Latn");
    let own = |c: char| match lang {
        Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue => matches!(c, '\u{FF10}'..='\u{FF19}'),
        _ if lang.ar_dialect().is_some() => matches!(c, '\u{0660}'..='\u{0669}' | '\u{06F0}'..='\u{06F9}'),
        _ => brahmic && crate::native_digit(c).is_some(),
    };
    text.chars().map(|c| if c.is_ascii() || own(c) { c } else { decimal(c).unwrap_or(c) }).collect::<String>().into()
}

/// Abbreviations read in full when written with a period (`Dr.`, `z.B.`).
/// Keys are lower case; a two-part key holds its inner period (`z.b`).
pub fn abbrev(lang: Lang, key: &str) -> Option<&'static str> {
    // the title of a doctor in languages with no entry of their own below
    let doctor = match (lang, key) {
        (Lang::Ca | Lang::La, "dr") => "doctor",
        (Lang::Ca, "etc") => "etcètera",
        (Lang::Cs | Lang::Sk | Lang::Sl | Lang::Et | Lang::Sq | Lang::Az, "dr") => "doktor",
        (Lang::Kk, "др") => "доктор",
        (Lang::Af, "dr") => "dokter",
        (Lang::Lb, "dr") => "Dokter",
        (Lang::Lv, "dr") => "doktors",
        (Lang::Sw, "dr") => "daktari",
        (Lang::Hi | Lang::Mr, "डॉ") => "डॉक्टर",
        (Lang::Ne, "डा" | "डॉ") => "डाक्टर",
        (Lang::Bn, "ডা") => "ডাক্তার",
        (Lang::Bn, "ড") => "ডক্টর",
        (Lang::Gu, "ડૉ" | "ડો") => "ડૉક્ટર",
        (Lang::Pa, "ਡਾ") => "ਡਾਕਟਰ",
        (Lang::Te, "డా") => "డాక్టర్",
        (Lang::Kn, "ಡಾ") => "ಡಾಕ್ಟರ್",
        (Lang::Ml, "ഡോ") => "ഡോക്ടർ",
        // (रु. is in data/signs)
        (Lang::Hi | Lang::Mr, "रू") => "रुपये",
        (Lang::Ne, "रु" | "रू") => "रुपैयाँ",
        (Lang::Gu, "દા.ત") => "દાખલા તરીકે",
        _ => "",
    };
    if !doctor.is_empty() {
        return Some(doctor);
    }
    let table: &[(&str, &str)] = match lang {
        Lang::De => &[
            ("dr", "Doktor"), ("prof", "Professor"), ("hr", "Herr"), ("hrn", "Herrn"), ("fr", "Frau"), ("frl", "Fräulein"),
            ("nr", "Nummer"), ("str", "Straße"), ("st", "Sankt"), ("ca", "circa"), ("bzw", "beziehungsweise"),
            ("usw", "und so weiter"), ("etc", "et cetera"), ("evtl", "eventuell"), ("ggf", "gegebenenfalls"),
            ("vgl", "vergleiche"), ("inkl", "inklusive"), ("exkl", "exklusive"), ("zzgl", "zuzüglich"),
            ("mio", "Millionen"), ("mrd", "Milliarden"), ("tsd", "Tausend"), ("jh", "Jahrhundert"), ("jhd", "Jahrhundert"),
            ("tel", "Telefon"), ("abs", "Absatz"), ("abb", "Abbildung"), ("bd", "Band"), ("bsp", "Beispiel"),
            ("geb", "geboren"), ("gest", "gestorben"), ("max", "maximal"), ("min", "mindestens"), ("mind", "mindestens"),
            ("sog", "sogenannt"), ("sogn", "sogenannt"), ("urspr", "ursprünglich"), ("ehem", "ehemalig"),
            ("allg", "allgemein"), ("bes", "besonders"), ("bzgl", "bezüglich"), ("insb", "insbesondere"),
            ("z.b", "zum Beispiel"), ("d.h", "das heißt"), ("u.a", "unter anderem"), ("o.ä", "oder ähnliches"),
            ("u.ä", "und ähnliches"), ("i.d.r", "in der Regel"), ("u.u", "unter Umständen"), ("z.t", "zum Teil"),
            ("z.zt", "zur Zeit"), ("s.o", "siehe oben"), ("s.u", "siehe unten"), ("v.a", "vor allem"),
            ("m.e", "meines Erachtens"), ("i.a", "im Allgemeinen"), ("a.d", "an der"), ("n.chr", "nach Christus"),
            ("v.chr", "vor Christus"), ("st.", "Sankt"), ("hbf", "Hauptbahnhof"), ("gmbh", "GmbH"),
        ],
        Lang::Es => &[
            ("sr", "señor"), ("sra", "señora"), ("srta", "señorita"), ("sres", "señores"), ("dr", "doctor"),
            ("dra", "doctora"), ("mr", "míster"), ("mrs", "mises"), ("ud", "usted"), ("uds", "ustedes"), ("vd", "usted"), ("vds", "ustedes"),
            ("d", "don"), ("dña", "doña"), ("prof", "profesor"), ("profa", "profesora"), ("lic", "licenciado"),
            ("ing", "ingeniero"), ("av", "avenida"), ("avda", "avenida"), ("pág", "página"), ("págs", "páginas"),
            ("pag", "página"), ("núm", "número"), ("num", "número"), ("tel", "teléfono"), ("etc", "etcétera"),
            ("ej", "ejemplo"), ("p.ej", "por ejemplo"), ("aprox", "aproximadamente"), ("cía", "compañía"),
            ("sta", "santa"), ("sto", "santo"), ("gral", "general"), ("cap", "capítulo"), ("art", "artículo"),
            ("ee.uu", "Estados Unidos"), ("a.c", "antes de Cristo"), ("d.c", "después de Cristo"),
            ("vol", "volumen"), ("máx", "máximo"), ("mín", "mínimo"), ("kg", "kilogramos"), ("km", "kilómetros"),
        ],
        Lang::It => &[
            ("dott", "dottor"), ("dr", "dottor"), ("dott.ssa", "dottoressa"), ("dr.ssa", "dottoressa"),
            ("sig", "signor"), ("sigg", "signori"), ("sig.ra", "signora"), ("sig.na", "signorina"),
            ("prof", "professor"), ("prof.ssa", "professoressa"), ("ing", "ingegner"), ("avv", "avvocato"),
            ("arch", "architetto"), ("geom", "geometra"), ("rag", "ragionier"), ("on", "onorevole"),
            ("ecc", "eccetera"), ("etc", "eccetera"), ("es", "esempio"), ("p.es", "per esempio"), ("ad es", "ad esempio"),
            ("n", "numero"), ("pag", "pagina"), ("pagg", "pagine"), ("p", "pagina"), ("pp", "pagine"), ("sec", "secolo"),
            ("ca", "circa"), ("cfr", "confronta"), ("vol", "volume"), ("art", "articolo"),
            ("tel", "telefono"), ("sant", "sant'"), ("cap", "capitolo"), ("a.c", "avanti Cristo"),
            ("d.c", "dopo Cristo"), ("c.a", "circa"), ("spa", "S p A"), ("srl", "S r l"), ("ass", "associazione"),
            ("max", "massimo"), ("min", "minimo"), ("km", "chilometri"), ("kg", "chilogrammi"),
            ("v.le", "viale"), ("p.za", "piazza"), ("p.zza", "piazza"), ("p.le", "piazzale"), ("c.so", "corso"), ("l.go", "largo"), ("f.lli", "fratelli"),
        ],
        Lang::En => &[("e.g", "for example"), ("i.e", "that is"), ("et al", "et al"), ("cf", "compare"), ("viz", "namely")],
        Lang::Pt => &[
            ("sr", "senhor"), ("sra", "senhora"), ("srta", "senhorita"), ("dr", "doutor"), ("dra", "doutora"),
            ("prof", "professor"), ("profa", "professora"), ("av", "avenida"), ("pág", "página"), ("etc", "etcétera"),
            ("tel", "telefone"), ("ex", "exemplo"), ("p.ex", "por exemplo"), ("n", "número"), ("nº", "número"),
            ("a.c", "antes de Cristo"), ("d.c", "depois de Cristo"), ("aprox", "aproximadamente"), ("pp", "páginas"),
            ("cap", "capítulo"), ("obs", "observação"), ("hab", "habitantes"), ("lda", "limitada"),
            ("ltda", "limitada"), ("sta", "santa"), ("sto", "santo"),
        ],
        Lang::Fr => &[
            ("m", "monsieur"), ("mm", "messieurs"), ("mme", "madame"), ("mmes", "mesdames"), ("mlle", "mademoiselle"),
            ("dr", "docteur"), ("pr", "professeur"), ("av", "avenue"), ("bd", "boulevard"), ("bvd", "boulevard"),
            ("etc", "etcétéra"), ("ex", "exemple"), ("p.ex", "par exemple"), ("tél", "téléphone"), ("env", "environ"),
            ("st", "saint"), ("ste", "sainte"), ("n", "numéro"), ("nº", "numéro"), ("c.-à-d", "c'est-à-dire"),
            ("cf", "confèr"), ("vol", "volume"), ("chap", "chapitre"), ("art", "article"), ("réf", "référence"),
            ("j.-c", "Jésus-Christ"), ("hab", "habitants"), ("pp", "pages"),
        ],
        Lang::Sv => &[
            ("t.ex", "till exempel"), ("bl.a", "bland annat"), ("d.v.s", "det vill säga"), ("o.s.v", "och så vidare"),
            ("s.k", "så kallad"), ("m.m", "med mera"), ("m.fl", "med flera"), ("t.o.m", "till och med"),
            ("f.n", "för närvarande"), ("ca", "cirka"), ("kl", "klockan"), ("bl.a", "bland annat"), ("osv", "och så vidare"),
            ("dvs", "det vill säga"), ("mfl", "med flera"), ("fr.o.m", "från och med"),
            ("jfr", "jämför"), ("resp", "respektive"), ("nr", "nummer"),
            ("e.kr", "efter Kristus"), ("f.kr", "före Kristus"), ("inkl", "inklusive"), ("exkl", "exklusive"), ("prof", "professor"),
            ("p.g.a", "på grund av"), ("ang", "angående"), ("betr", "beträffande"), ("tel", "telefon"), ("f.d", "före detta"),
            ("dr", "doktor"), ("omkr", "omkring"), ("pga", "på grund av"),
        ],
        Lang::Cs => &[
            ("ing", "inženýr"), ("mgr", "magistr"), ("bc", "bakalář"), ("prof", "profesor"), ("tzv", "takzvaný"), ("atd", "a tak dále"), ("apod", "a podobně"), ("např", "například"), ("tj", "to je"),
            ("resp", "respektive"), ("mj", "mimo jiné"), ("popř", "popřípadě"), ("tzn", "to znamená"), ("atp", "a tak podobně"),
            ("příp", "případně"), ("zvl", "zvláště"), ("pozn", "poznámka"), ("srov", "srovnej"),
            ("n.l", "našeho letopočtu"), ("př.n.l", "před naším letopočtem"), ("vč", "včetně"), ("zejm", "zejména"),
            ("odd", "oddělení"), ("kupř", "kupříkladu"), ("v.r", "vlastní rukou"),
        ],
        Lang::Sk => &[
            ("atď", "a tak ďalej"), ("napr", "napríklad"), ("resp", "respektíve"), ("t.j", "to jest"), ("tj", "to jest"),
            ("tzn", "to znamená"), ("tzv", "takzvaný"), ("tel", "telefón"), ("hod", "hodín"), ("apod", "a podobne"), ("n.l", "nášho letopočtu"), ("vč", "vrátane"),
        ],
        Lang::Sl => &[
            ("npr", "na primer"), ("tj", "to je"), ("itd", "in tako dalje"), ("ipd", "in podobno"), ("idr", "in drugi"), ("oz", "oziroma"),
            ("tel", "telefon"), ("pribl", "približno"), ("t.j", "to je"), ("g", "gospod"), ("ga", "gospa"), ("dr", "doktor"), ("prof", "profesor"),
            ("pr.n.št", "pred našim štetjem"), ("n.št", "našega štetja"),
        ],
        Lang::Lv => &[
            ("piem", "piemēram"), ("t.i", "tas ir"), ("u.tml", "un tamlīdzīgi"), ("utml", "un tamlīdzīgi"), ("tml", "tamlīdzīgi"), ("u.c", "un citi"), ("utt", "un tā tālāk"),
            ("p.m.ē", "pirms mūsu ēras"), ("sk", "skatīt"), ("plkst", "pulksten"),
        ],
        // the Afrikaans Wikipedia, "Afkorting": an abbreviation is always read in full; "Anno Domini" (v.C., n.C.); en.wiktionary (mnr. mev. a.g.v. i.p.v.)
        Lang::Af => &[
            ("bv", "byvoorbeeld"), ("ens", "ensovoorts"), ("asb", "asseblief"), ("mnr", "meneer"), ("mev", "mevrou"),
            ("bl", "bladsy"), ("d.w.s", "dit wil sê"), ("m.a.w", "met ander woorde"),
            ("a.g.v", "as gevolg van"), ("i.p.v", "in plaas van"),
            ("n.c", "na Christus"), ("v.c", "voor Christus"), ("etc", "et cetera"),
            // the list of the Afrikaans Wikipedia, "Afkorting"
            ("a.s", "aanstaande"), ("jl", "jongslede"), ("e.a", "en ander"), ("e.d", "en dergelike"), ("e.d.m", "en dergelike meer"),
            ("afd", "afdeling"), ("afb", "afbeelding"), ("fig", "figuur"),
            // the Afrikaans Wiktionary; genl.: Wikipedia, as above
            ("n.v.t", "nie van toepassing"), ("vm", "voormiddag"), ("nm", "namiddag"), ("genl", "generaal"),
        ],
        // "Abreviacions", Generalitat de Catalunya, Direcció General de Política Lingüística
        Lang::Ca => &[("sr", "senyor"), ("sra", "senyora"), ("srs", "senyors"), ("sres", "senyores")],
        // the Esperanto Wikipedia, "Mallongigo"; d-ro, s-ro: `bare_abbrev`
        Lang::Eo => &[
            ("ktp", "kaj tiel plu"), ("k.t.p", "kaj tiel plu"), ("ekz", "ekzemple"), ("t.e", "tio estas"), ("t.n", "tiel nomata"), ("k.a", "kaj aliaj"),
            ("k.c", "kaj ceteraj"), ("k.s", "kaj similaj"), ("i.a", "inter alie"), ("a.k", "antaŭ Kristo"), ("p.k", "post Kristo"), ("prof", "profesoro"),
            ("inĝ", "inĝeniero"), ("proks", "proksimume"), ("inkl", "inkluzive"), ("ekskl", "ekskluzive"), ("resp", "respektive"), ("rim", "rimarko"),
            ("bv", "bonvolu"), ("mln", "milionoj"), ("mld", "miliardoj"),
        ],
        Lang::Uz => &[("dr", "doktor"), ("tel", "telefon"), ("h.k", "hokazo"), ("mln", "million"), ("mlrd", "milliard")],
        // the Kazakh Wikipedia, "Қысқарған сөздер"
        Lang::Kk => &[("т.с.с", "тағы сол сияқты"), ("мыс", "мысалы")],
        // en.wiktionary, "Latin abbreviations"; the praenomina before a name: `bare_pass`
        Lang::La => &[("etc", "et cetera"), ("a.c.n", "ante Christum natum"), ("p.c.n", "post Christum natum"), ("a.d", "anno Domini"), ("i.e", "id est"), ("e.g", "exempli gratia")],
        Lang::Sq => &[("dmth", "domethënë"), ("tel", "telefon")],
        Lang::Tl => &[("n.u", "ng umaga"), ("n.h", "ng hapon"), ("n.g", "ng gabi")],
        // the Luxembourgish Wikipedia, "Ofkierzung"
        Lang::Lb => &[
            ("z.b", "zum Beispill"), ("asw", "an sou weider"), ("d.h", "dat heescht"), ("a.d.r", "an der Reegel"), ("ë.a", "ënner anerem"),
            ("etc", "et cetera"),
        ],
        Lang::Vi => &[("v.v", "vân vân")],
        // title before a name (Dr. is read in id.rs)
        Lang::Ms => &[("prof", "profesor")],
        Lang::Nl => &[
            ("bv", "bijvoorbeeld"), ("bijv", "bijvoorbeeld"), ("d.w.z", "dat wil zeggen"), ("nr", "nummer"), ("blz", "bladzijde"),
            ("o.a", "onder andere"), ("enz", "enzovoort"), ("m.b.t", "met betrekking tot"), ("t.o.v", "ten opzichte van"),
            ("i.p.v", "in plaats van"), ("ca", "circa"), ("evt", "eventueel"), ("dhr", "de heer"), ("mevr", "mevrouw"),
            ("dr", "doctor"), ("prof", "professor"), ("etc", "et cetera"),
            ("m.n", "met name"), ("n.chr", "na Christus"), ("v.chr", "voor Christus"), ("i.v.m", "in verband met"),
            ("m.a.w", "met andere woorden"), ("t.b.v", "ten behoeve van"), ("m.i", "mijns inziens"), ("e.d", "en dergelijke"),
            ("e.a", "en anderen"), ("incl", "inclusief"), ("excl", "exclusief"), ("mln", "miljoen"), ("mld", "miljard"),
            ("resp", "respectievelijk"), ("mw", "mevrouw"),
        ],
        Lang::Tr => &[
            ("vb", "ve benzeri"), ("vs", "vesaire"), ("bkz", "bakınız"), ("örn", "örneğin"), ("dr", "doktor"),
            ("prof", "profesör"), ("cad", "caddesi"), ("yy", "yüzyıl"), ("vd", "ve diğerleri"), ("doç", "doçent"),
            ("m.s", "milattan sonra"), ("m.ö", "milattan önce"), ("no", "numara"), ("yrd", "yardımcı"), ("uzm", "uzman"),
            ("çev", "çeviren"), ("tel", "telefon"), ("yak", "yaklaşık"), ("haz", "hazırlayan"),
        ],
        Lang::Da => &[
            ("f.eks", "for eksempel"), ("bl.a", "blandt andet"), ("osv", "og så videre"), ("dvs", "det vil sige"),
            ("ca", "cirka"), ("nr", "nummer"), ("kl", "klokken"), ("evt", "eventuelt"), ("pga", "på grund af"),
            ("mht", "med hensyn til"), ("m.fl", "med flere"), ("o.l", "og lignende"), ("m.m", "med mere"), ("jf", "jævnfør"),
            ("mfl", "med flere"), ("iflg", "ifølge"), ("fx", "for eksempel"),
            ("frk", "frøken"), ("dr", "doktor"), ("prof", "professor"), ("e.kr", "efter Kristus"), ("f.kr", "før Kristus"),
            ("fhv", "forhenværende"), ("hhv", "henholdsvis"), ("pct", "procent"), ("pr", "per"), ("vha", "ved hjælp af"),
            ("t.o.m", "til og med"), ("f.o.m", "fra og med"), ("inkl", "inklusive"), ("ekskl", "eksklusive"), ("ang", "angående"),
            ("vedr", "vedrørende"), ("iht", "i henhold til"), ("ifm", "i forbindelse med"), ("ift", "i forhold til"),
            ("sml", "sammenlign"), ("tlf", "telefon"), ("adr", "adresse"), ("mdr", "måneder"),
            ("t.v", "til venstre"), ("t.h", "til højre"), ("kr", "kroner"), ("mio", "millioner"), ("mia", "milliarder"),
            ("m.v", "med videre"), ("sek", "sekunder"), ("pt", "for tiden"), ("p.t", "for tiden"), ("etc", "et cetera"),
        ],
        Lang::Nb => &[
            ("f.eks", "for eksempel"), ("bl.a", "blant annet"), ("osv", "og så videre"), ("dvs", "det vil si"), ("ca", "cirka"),
            ("nr", "nummer"), ("kl", "klokka"), ("evt", "eventuelt"), ("pga", "på grunn av"), ("p.g.a", "på grunn av"),
            ("mht", "med hensyn til"), ("m.m", "med mer"), ("m.fl", "med flere"), ("mfl", "med flere"),
            ("o.l", "og lignende"), ("jf", "jamfør"), ("jfr", "jamfør"), ("dr", "doktor"), ("prof", "professor"),
            ("e.kr", "etter Kristus"), ("f.kr", "før Kristus"), ("hhv", "henholdsvis"), ("pst", "prosent"), ("pr", "per"),
            ("vha", "ved hjelp av"), ("t.o.m", "til og med"), ("f.o.m", "fra og med"), ("inkl", "inklusive"), ("ekskl", "eksklusive"),
            ("ang", "angående"), ("vedr", "vedrørende"), ("iht", "i henhold til"), ("ifm", "i forbindelse med"),
            ("ift", "i forhold til"), ("etc", "et cetera"), ("mtp", "med tanke på"), ("m.t.p", "med tanke på"), ("s.k", "såkalt"), ("tlf", "telefon"), ("adr", "adresse"),
            ("mnd", "måneder"), ("kr", "kroner"), ("mill", "millioner"), ("mrd", "milliarder"), ("sek", "sekunder"), ("st", "sankt"),
            ("sml", "sammenlign"), ("div", "diverse"), ("resp", "respektive"), ("gj.sn", "gjennomsnittlig"), ("d.å", "dette år"), ("art", "artikkel"),
        ],
        Lang::Ru => &[
            ("т.д", "так далее"), ("т.е", "то есть"), ("т.п", "тому подобное"), ("т.к", "так как"), ("др", "другие"),
            ("стр", "страница"), ("ул", "улица"), ("тыс", "тысяч"), ("млн", "миллионов"), ("млрд", "миллиардов"),
            ("руб", "рублей"), ("коп", "копеек"), ("т.н", "так называемый"), ("напр", "например"), ("проф", "профессор"),
            ("акад", "академик"), ("т.ч", "том числе"), ("рис", "рисунок"), ("табл", "таблица"), ("обл", "область"),
            ("н.э", "нашей эры"),
        ],
        Lang::Sw => crate::sw::ABBREV,
        Lang::Ha => crate::ha::ABBREV,
        Lang::Zu => crate::zu::ABBREV,
        Lang::Xh => crate::xh::ABBREV,
        Lang::Om => crate::om::ABBREV,
        Lang::Bg => &[
            ("т.е", "то́ ест"), ("т.нар", "така́ наре́чен"), ("т.н", "така́ ната́тък"), ("др", "други"), ("напр", "например"), ("ул", "улица"),
            ("бул", "булевард"), ("гр", "град"), ("лв", "лева"), ("ст", "стотинки"), ("хил", "хиляди"), ("млн", "милиона"), ("млрд", "милиарда"),
            ("проф", "професор"), ("доц", "доцент"), ("акад", "академик"), ("инж", "инженер"), ("св", "свети"), ("стр", "страница"), ("ок", "около"),
            ("вкл", "включително"), ("пр.н.е", "преди́ нашата ера"), ("н.е", "нашата ера"), ("пр.хр", "преди́ Христа́"), ("сл.хр", "след Христа́"),
            ("тел", "телефон"), ("чл", "член"), ("ал", "алинея"), ("г", "година"), ("вж", "виж"), ("бр", "броя"), ("мин", "минути"), ("ч", "часа"),
        ],
        Lang::Mk => &[
            ("т.е", "то ест"), ("т.н", "така наречен"), ("итн", "и така натаму"), ("др", "други"), ("проф", "професор"), ("бр", "број"),
            ("стр", "страница"), ("ул", "улица"), ("бул", "булевар"), ("год", "година"), ("г", "година"), ("св", "свети"), ("сл", "слично"),
            ("чл", "член"), ("мил", "милиони"), ("пр.н.е", "пред нашата ера"), ("н.е", "нашата ера"), ("тел", "телефон"), ("акад", "академик"),
            ("доц", "доцент"), ("инж", "инженер"), ("ден", "денари"),
        ],
        Lang::Hr => &[
            ("npr", "na primjer"), ("itd", "i tako dalje"), ("tj", "to jest"), ("tzv", "takozvani"), ("sl", "slično"), ("dr", "doktor"),
            ("prof", "profesor"), ("gosp", "gospodin"), ("br", "broj"), ("str", "stranica"), ("god", "godine"), ("sv", "sveti"), ("mr", "magistar"),
            ("čl", "članak"), ("st", "stavak"), ("tel", "telefon"), ("ul", "ulica"), ("mil", "milijuna"), ("mlrd", "milijardi"), ("tis", "tisuća"),
            ("usp", "usporedi"), ("p.n.e", "prije nove ere"), ("pr.n.e", "prije nove ere"), ("n.e", "nove ere"), ("pr.kr", "prije Krista"),
            ("odn", "odnosno"), ("uklj", "uključujući"), ("eng", "engleski"), ("ing", "inženjer"), ("min", "minuta"), ("sek", "sekundi"),
        ],
        Lang::Sr | Lang::Bs => return abbrev_sr(key, lang),
        Lang::Lt => &[
            ("pvz", "pavyzdžiui"), ("pav", "pavyzdžiui"), ("t.y", "tai yra"), ("t.t", "taip toliau"), ("pan", "panašiai"), ("kt", "kiti"),
            ("dr", "daktaras"), ("prof", "profesorius"), ("doc", "docentas"), ("g", "gatvė"), ("pr", "prospektas"), ("str", "straipsnis"),
            ("tūkst", "tūkstančių"), ("mln", "milijonų"), ("mlrd", "milijardų"), ("val", "valandų"), ("min", "minučių"), ("sek", "sekundžių"),
            ("nr", "numeris"), ("vad", "vadinamas"), ("psl", "puslapis"), ("pr.kr", "prieš Kristų"), ("po.kr", "po Kristaus"), ("šv", "šventas"),
            ("vid", "vidutiniškai"), ("proc", "procentų"), ("žr", "žiūrėk"), ("angl", "angliškai"), ("kun", "kunigas"), ("tel", "telefonas"),
            ("a", "amžiaus"), ("m", "metais"),
        ],
        _ => return None,
    };
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// Serbian and Bosnian abbreviations, in either script; the words are Latin (`hr.rs` reads both).
fn abbrev_sr(key: &str, lang: Lang) -> Option<&'static str> {
    let k = crate::dates::latin(key);
    // the words the two standards spell differently
    let sr = lang == Lang::Sr;
    Some(match k.as_str() {
        "npr" => if sr { "na primer" } else { "na primjer" },
        "p.n.e" | "pr.n.e" => if sr { "pre nove ere" } else { "prije nove ere" },
        "itd" => "i tako dalje",
        "tj" => "to jest",
        "tzv" => "takozvani",
        "sl" => "slično",
        "dr" => "doktor",
        "prof" => "profesor",
        "gosp" => "gospodin",
        "br" => "broj",
        "str" => "strana",
        "god" => "godine",
        "sv" => "sveti",
        "mr" => "magistar",
        "čl" => "član",
        "st" => "stav",
        "tel" => "telefon",
        "ul" => "ulica",
        "mil" => "miliona",
        "mlrd" => "milijardi",
        "hilj" => "hiljada",
        "n.e" => "nove ere",
        "odn" => "odnosno",
        "din" => "dinara",
        "inž" => "inženjer",
        "min" => "minuta",
        _ => return None,
    })
}

/// Abbreviations a sentence can end with (etc.).
pub fn sentence_final(key: &str) -> bool {
    matches!(key, "etc" | "ens" | "asw" | "usw" | "ecc" | "u.ä" | "o.ä" | "u.v.m" | "osv" | "o.s.v" | "m.m" | "m.fl" | "atd" | "apod" | "atp" | "atď" | "itd" | "ipd" | "utt" | "enz" | "vb" | "vs" | "т.д" | "т.п" | "т.е" | "др" | "f.eks" | "o.l" | "mfl" | "т.н" | "итн" | "итд" | "sl" | "сл" | "t.t" | "pan" | "kt" | "г" | "год" | "n.e" | "н.е" | "н.э" | "лв" | "ktp" | "k.t.p" | "k.a" | "k.c" | "k.s" | "т.с.с" | "h.k")
}

/// Titles and other abbreviations normally followed by a capitalized name.
pub fn is_title(lang: Lang, key: &str) -> bool {
    match lang {
        Lang::Es => matches!(key, "mr" | "mrs" | "sr" | "sra" | "srta" | "sres" | "dr" | "dra" | "d" | "dña" | "prof" | "profa" | "lic" | "ing" | "av" | "avda" | "sta" | "sto" | "gral" | "cía"),
        Lang::It => matches!(key, "dott" | "dr" | "dott.ssa" | "dr.ssa" | "sig" | "sigg" | "sig.ra" | "sig.na" | "prof" | "prof.ssa" | "ing" | "avv" | "arch" | "geom" | "rag" | "on" | "s" | "sant"),
        Lang::Pt => matches!(key, "sr" | "sra" | "srta" | "dr" | "dra" | "prof" | "profa" | "av"),
        Lang::Fr => matches!(key, "m" | "mm" | "mme" | "mmes" | "mlle" | "dr" | "pr" | "av" | "bd" | "bvd" | "st" | "ste"),
        Lang::Nl => matches!(key, "dhr" | "mevr" | "dr" | "prof"),
        Lang::Tr => matches!(key, "dr" | "prof" | "doç" | "cad"),
        Lang::Ms => matches!(key, "prof"),
        Lang::Ru => matches!(key, "ул" | "проф" | "акад" | "обл"),
        Lang::Sw | Lang::Ha | Lang::Zu | Lang::Xh | Lang::Om => title_like(lang, key),
        Lang::Bg | Lang::Mk => matches!(key, "ул" | "бул" | "гр" | "проф" | "доц" | "акад" | "инж" | "св"),
        Lang::Hr | Lang::Sr | Lang::Bs => matches!(crate::dates::latin(key).as_str(), "dr" | "prof" | "mr" | "gosp" | "sv" | "ul" | "ing" | "inž"),
        Lang::Lt => matches!(key, "dr" | "prof" | "doc" | "šv" | "kun"),
        Lang::Af => matches!(key, "dr" | "mnr" | "mev" | "genl"),
        Lang::Sl => matches!(key, "g" | "ga" | "dr" | "prof"),
        Lang::Ca => matches!(key, "dr" | "sr" | "sra" | "srs" | "sres"),
        Lang::Cs => matches!(key, "dr" | "ing" | "mgr" | "bc" | "prof"),
        Lang::Da => matches!(key, "dr" | "frk" | "prof"),
        Lang::Eo => matches!(key, "dr" | "prof"),
        Lang::Kk => key == "др",
        // (gl, ast, an: D. Xosé)
        _ => key == "dr" || key == "d" && lang.rule_file().is_some(),
    }
}

/// The months in the languages whose dates are read by an engine of their own.
const MONTHS: &[(Lang, [&str; 12])] = &[
    (Lang::En, ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"]),
    (Lang::De, ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"]),
    (Lang::Es, ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"]),
    (Lang::It, ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"]),
    (Lang::Pt, ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"]),
    (Lang::Fr, ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"]),
];

pub fn month_name(lang: Lang, m: u32) -> Option<&'static str> {
    MONTHS.iter().find(|x| x.0 == lang)?.1.get((m as usize).checked_sub(1)?).copied()
}

/// The months as a date names them; none for a language without a row.
pub(crate) fn months(lang: Lang) -> &'static [&'static str] {
    MONTHS.iter().chain(MON_NOM).find(|x| x.0 == lang).map_or(&[], |x| &x.1)
}

/// Is `w` a month name of `lang` (lower case)?
pub fn is_month(lang: Lang, w: &str) -> bool {
    (1..=12).any(|m| month_name(lang, m).is_some_and(|n| n.eq_ignore_ascii_case(w) || n.to_lowercase() == w))
}

/// German ordinal number word: dritte / dritten. A date takes the dative / accusative -n (am, vom, zum, den):
/// no preceding-word list decides it, the -n form is the only one a date is read with.
pub fn de_ordinal(n: u128, dative: bool) -> String {
    let base = match n {
        1 => "erste".to_string(),
        3 => "dritte".to_string(),
        7 => "siebte".to_string(),
        8 => "achte".to_string(),
        _ => {
            let c = crate::num::cardinal(n, Lang::De).join("");
            if n < 20 { format!("{c}te") } else { format!("{c}ste") }
        }
    };
    if dative { format!("{base}n") } else { base }
}

pub fn date(tok: &str, lang: Lang, _prev: &str) -> Option<Vec<String>> {
    let parts: Vec<&str> = tok.split(['/', '.', '-']).collect();
    if parts.len() != 3 || !parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    if parts[0].len() > 2 || parts[1].len() > 2 || !(parts[2].len() == 4 || parts[2].len() == 2) {
        return None;
    }
    let a: u32 = parts[0].parse().ok()?;
    let b: u32 = parts[1].parse().ok()?;
    let y: u128 = parts[2].parse().ok()?;
    let (day, month) = if lang == Lang::En { (b, a) } else { (a, b) };
    let (day, month) = if month > 12 && day <= 12 { (month, day) } else { (day, month) };
    if !(1..=31).contains(&day) || !(1..=12).contains(&month) {
        return None;
    }
    let mon = month_name(lang, month)?;
    let y = if parts[2].len() == 2 { if y < 50 { 2000 + y } else { 1900 + y } } else { y };
    let mut out = Vec::new();
    let year = |out: &mut Vec<String>| {
        let mut ys = Vec::new();
        crate::num::expand(&y.to_string(), lang, "", "", &mut ys);
        out.extend(ys);
    };
    match lang {
        Lang::En => {
            out.push(mon.to_string());
            let mut d = crate::num::cardinal(day as u128, lang);
            crate::num::en_ordinal(&mut d);
            out.extend(d);
            year(&mut out);
        }
        Lang::De => {
            out.push(de_ordinal(day as u128, true));
            out.push(mon.to_string());
            year(&mut out);
        }
        Lang::Es => {
            if day == 1 { out.push("primero".into()) } else { out.extend(crate::num::cardinal(day as u128, lang)) }
            out.push("de".into());
            out.push(mon.to_string());
            out.push("de".into());
            year(&mut out);
        }
        Lang::It => {
            if day == 1 { out.push("primo".into()) } else { out.extend(crate::num::cardinal(day as u128, lang)) }
            out.push(mon.to_string());
            year(&mut out);
        }
        Lang::Pt => {
            if day == 1 { out.push("primeiro".into()) } else { out.extend(crate::num::cardinal(day as u128, lang)) }
            out.push("de".into());
            out.push(mon.to_string());
            out.push("de".into());
            year(&mut out);
        }
        Lang::Fr => {
            if day == 1 { out.push("premier".into()) } else { out.extend(crate::num::cardinal(day as u128, lang)) }
            out.push(mon.to_string());
            year(&mut out);
        }
        _ => return None,
    }
    Some(out)
}

/// `1990s` → nineteen nineties (English); other languages read the number.
pub fn decade(tok: &str, lang: Lang) -> Option<Vec<String>> {
    let digits = tok.strip_suffix(['s', 'S'])?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut words = Vec::new();
    crate::num::expand(digits, lang, "", "", &mut words);
    if lang == Lang::En {
        if let Some(last) = words.last_mut() {
            *last = match last.as_str() {
                w if w.ends_with('y') => format!("{}ies", &w[..w.len() - 1]),
                w => format!("{w}s"),
            };
        }
    }
    Some(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_decades() {
        assert_eq!(date("12/03/2021", Lang::En, "").unwrap().join(" "), "december third twenty twenty one");
        assert_eq!(date("12/03/2021", Lang::Es, "").unwrap().join(" "), "doce de marzo de dos mil veintiuno");
        assert_eq!(date("3.10.2021", Lang::De, "am").unwrap().join(" "), "dritten Oktober zwei+tausend+ein+und+zwanzig");
        assert_eq!(date("1/5/21", Lang::It, "").unwrap().join(" "), "primo maggio duemila ventuno");
        assert!(date("1/2", Lang::En, "").is_none());
        assert_eq!(decade("1990s", Lang::En).unwrap().join(" "), "nineteen nineties");
        assert_eq!(decade("2000s", Lang::En).unwrap().join(" "), "two thousands");
        assert_eq!(de_ordinal(1, false), "erste");
        assert_eq!(de_ordinal(21, true), "ein+und+zwanzigsten");
        assert_eq!(abbrev(Lang::De, "z.b"), Some("zum Beispiel"));
        assert_eq!(abbrev(Lang::It, "sig.ra"), Some("signora"));
        assert_eq!(abbrev(Lang::Pl, "dr"), None);
    }
}

// ---------------------------------------------------------------------------
// Text-level pass (called once per text before tokenizing): abbreviations of the
// languages whose engine reads a written abbreviation as a word and leaves the
// period behind, units, numeric dates, ordinals and clock times.
// ---------------------------------------------------------------------------

/// Abbreviations read in full by the text pass: the tables of `abbrev` (nl tr da ru) and these.
fn text_abbrev(lang: Lang, key: &str) -> Option<&'static str> {
    let table: &[(&str, &str)] = match lang {
        Lang::Pl => &[
            ("prof", "profesor"), ("ul", "ulica"), ("al", "aleja"), ("dr", "doktor"), ("mgr", "magister"), ("nr", "numer"),
            ("tel", "telefon"), ("godz", "godzina"), ("ks", "ksiądz"), ("św", "święty"), ("bp", "biskup"), ("woj", "województwo"),
            ("wg", "według"), ("pkt", "punkt"), ("str", "strona"), ("np", "na przykład"), ("tzw", "tak zwany"), ("tzn", "to znaczy"),
            ("tj", "to jest"), ("itd", "i tak dalej"), ("itp", "i tym podobne"), ("m.in", "między innymi"), ("tys", "tysięcy"),
            ("mln", "milionów"), ("mld", "miliardów"), ("zł", "złotych"), ("ww", "wyżej wymieniony"),
            ("płn", "północny"), ("płd", "południowy"), ("wsch", "wschodni"), ("zach", "zachodni"), 
            
            ("mjr", "major"), ("szt", "sztuk"), 
            ("ds", "do spraw"), ("n.e", "naszej ery"), ("p.n.e", "przed naszą erą"), ("pw", "pod wezwaniem"), ("zob", "zobacz"),
            ("ws", "w sprawie"), ("cdn", "ciąg dalszy nastąpi"), ("ub.r", "ubiegłego roku"),
        ],
        Lang::Hu => &[
            ("dr", "doktor"), ("kb", "körülbelül"), ("pl", "például"), ("stb", "satöbbi"), ("ill", "illetve"), ("ld", "lásd"),
            ("vö", "vesd össze"), ("ún", "úgynevezett"), ("ui", "ugyanis"), ("db", "darab"), ("tkp", "tulajdonképpen"),
            ("ker", "kerület"), ("szt", "szent"), ("old", "oldal"),
            ("kr.e", "Krisztus előtt"), ("kr.u", "Krisztus után"), ("i.e", "időszámításunk előtt"), ("i.sz", "időszámításunk szerint"),
            ("id", "idősebb"), ("ifj", "ifjabb"), ("krt", "körút"), ("rkp", "rakpart"), ("tel", "telefon"),
            ("mill", "millió"), ("ált", "általános"), ("max", "maximum"),
        ],
        Lang::Ro => &[
            ("dl", "domnul"), ("dna", "doamna"), ("dnei", "doamnei"), ("nr", "numărul"), ("str", "strada"), 
            ("tel", "telefon"), ("art", "articolul"), ("dvs", "dumneavoastră"), 
            ("d.hr", "după Hristos"), ("î.hr", "înainte de Hristos"), ("d.ex", "de exemplu"), ("dr", "doctor"),
            ("prof", "profesor"), ("max", "maxim"), ("obs", "observație"), ("acad", "academician"),
        ],
        Lang::Uk => &[
            ("вул", "вулиця"), ("обл", "область"), ("ім", "імені"), ("св", "святий"), ("проф", "професор"), ("акад", "академік"),
            ("тис", "тисяч"), ("млн", "мільйонів"), ("млрд", "мільярдів"), ("грн", "гривень"), ("т.д", "так далі"), ("т.п", "тому подібне"),
            ("т.зв", "так званий"), ("тел", "телефон"), ("напр", "наприклад"), ("буд", "будинок"), ("стор", "сторінка"),
            ("т.ч", "тому числі"), 
            ("н.е", "нашої ери"),
        ],
        Lang::Id => &[
            ("jl", "jalan"), ("jln", "jalan"), ("bpk", "bapak"), ("sdr", "saudara"), ("no", "nomor"), ("dll", "dan lain-lain"),
            ("dsb", "dan sebagainya"), ("dst", "dan seterusnya"), ("tsb", "tersebut"), ("yg", "yang"), ("dgn", "dengan"),
            ("kec", "kecamatan"), ("kab", "kabupaten"), ("prov", "provinsi"), ("tgl", "tanggal"), ("thn", "tahun"), ("hlm", "halaman"),
            ("rp", "rupiah"), ("prof", "profesor"), ("ir", "insinyur"), ("drs", "doktorandus"), ("dkk", "dan kawan-kawan"),
            ("hal", "halaman"), ("yth", "yang terhormat"), ("drg", "dokter gigi"), ("dra", "doktoranda"),
        ],
        _ => return abbrev(lang, key),
    };
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

#[derive(Clone, PartialEq)]
enum PrevKind {
    Other,
    Num(String),
    Roman,
}

fn prev_kind(chars: &[char], i: usize) -> PrevKind {
    let mut k = i;
    while k > 0 && chars[k - 1] == ' ' {
        k -= 1;
    }
    let end = k;
    while k > 0 && chars[k - 1].is_ascii_digit() {
        k -= 1;
    }
    if k < end && (k == 0 || !crate::chars::letter(chars[k - 1])) {
        return PrevKind::Num(chars[k..end].iter().collect());
    }
    let mut k = end;
    while k > 0 && matches!(chars[k - 1], 'I' | 'V' | 'X' | 'L' | 'C' | 'M') {
        k -= 1;
    }
    if k < end && (k == 0 || !crate::chars::letter(chars[k - 1])) {
        return PrevKind::Roman;
    }
    PrevKind::Other
}

/// Russian / Polish plural form after a number: 0 = one, 1 = few, 2 = many.
fn slavic_form(num: &str) -> usize {
    let n: u128 = num.parse().unwrap_or(0);
    if n % 100 >= 11 && n % 100 <= 14 {
        2
    } else {
        match n % 10 {
            1 => 0,
            2..=4 => 1,
            _ => 2,
        }
    }
}

/// Is `chars[i..]` (an abbreviation `г.`/`r.` start) a year written with 3-4 digits that follows a date
/// preposition or a month name (`в 1990 г.`, `12 мая 1990 г.`, `w 1989 r.`)?
fn year_dated(chars: &[char], i: usize) -> bool {
    let mut k = i;
    while k > 0 && chars[k - 1] == ' ' {
        k -= 1;
    }
    let end = k;
    while k > 0 && chars[k - 1].is_ascii_digit() {
        k -= 1;
    }
    if !(3..=4).contains(&(end - k)) {
        return false;
    }
    // a four-digit number from 1000 to 2100 before `г.` / `r.` is a year wherever it stands (`в конце 2020 г.`,
    // `12.03.2021 г.`, `pod koniec 2019 r.`); a three-digit one only after a date preposition or a month
    if end - k == 4 {
        let y: u32 = chars[k..end].iter().collect::<String>().parse().unwrap_or(0);
        if (1000..=2100).contains(&y) && !(k > 0 && matches!(chars[k - 1], ',' | '.') && k >= 2 && chars[k - 2].is_ascii_digit() && !dotted_date_before(chars, k)) {
            return true;
        }
    }
    let w = word_before(chars, k);
    matches!(w.as_str(), "в" | "во" | "с" | "до" | "к" | "от" | "на" | "по" | "за" | "из" | "w" | "we" | "od" | "do" | "z" | "po" | "przed" | "około")
        || is_month_any(&w)
}

/// Do the digits at `k` end a numeric date (`12.03.` before the year)?
fn dotted_date_before(chars: &[char], k: usize) -> bool {
    // d.m. or dd.mm. directly before
    let s: String = chars[k.saturating_sub(6)..k].iter().collect();
    let parts: Vec<&str> = s.rsplit('.').collect();
    parts.len() >= 3 && parts[0].is_empty() && (1..=2).contains(&parts[1].len()) && parts[1].chars().all(|c| c.is_ascii_digit())
        && parts[2].chars().rev().take(2).take_while(|c| c.is_ascii_digit()).count() >= 1
}

pub(crate) fn month_in_dates(lang: Lang, w: &str) -> bool {
    MON_NOM.iter().any(|(l, t)| *l == lang && t.iter().any(|m| m.to_lowercase() == w))
}

fn is_month_any(w: &str) -> bool {
    MON_NOM.iter().any(|(_, t)| t.iter().any(|m| m.to_lowercase() == w))
}

/// Abbreviations that are also ordinary words: expanded only before a number (`рис. 5`, `old. 12`).
fn needs_number(lang: Lang, key: &str) -> bool {
    matches!((lang, key), (Lang::Ru, "рис") | (Lang::Hu, "old") | (Lang::Id, "hal"))
}

/// Titles and prefixes that always precede a name, so a capital after them is not a new sentence.
fn title_like(lang: Lang, key: &str) -> bool {
    match lang {
        Lang::Ru => matches!(key, "ул" | "проф" | "акад" | "обл" | "пл" | "пр" | "просп" | "пер" | "наб" | "бул"),
        Lang::Uk => matches!(key, "вул" | "проф" | "акад" | "св" | "обл" | "ім" | "див"),
        Lang::Pl => matches!(key, "prof" | "ul" | "al" | "dr" | "mgr" | "ks" | "św" | "bp" | "mjr" | "woj" | "pw"),
        Lang::Hu => matches!(key, "dr" | "szt" | "id" | "ifj"),
        Lang::Ro => matches!(key, "dl" | "dna" | "dnei" | "str" | "dr" | "prof" | "acad"),
        Lang::Da => matches!(key, "dr" | "prof" | "skt"),
        Lang::Nb => matches!(key, "dr" | "prof" | "st"),
        Lang::Id => matches!(key, "jl" | "jln" | "bpk" | "sdr" | "ir" | "drs" | "drg" | "dra" | "prof"),
        Lang::Nl => matches!(key, "dhr" | "mevr" | "dr" | "prof" | "mw"),
        Lang::Tr => matches!(key, "dr" | "prof" | "doç" | "cad" | "yrd" | "uzm" | "av"),
        // every one-part abbreviation of these tables but the "and so on" ones is a title or stands before its word
        Lang::Sw | Lang::Ha | Lang::Zu | Lang::Xh | Lang::Om => !matches!(key, "nk" | "sh" | "njl" | "njll" | "kkf") && !key.contains('.'),
        _ => false,
    }
}

/// Abbreviations whose reading depends on what is around them: ru `г.` `в.` `руб.`, pl `r.` `w.`.
fn abbrev_ctx(lang: Lang, key: &str, prev: &PrevKind, next: Option<char>, chars: &[char], i: usize, after: usize) -> Option<String> {
    let upper_next = next.is_some_and(|c| c.is_uppercase());
    match (lang, key) {
        (Lang::Ru, "г") => match prev {
            // a year: dated, or followed by the era (`44 г. до н. э.`, `300 г. н. э.`)
            PrevKind::Num(_) if year_dated(chars, i) || {
                let rest: String = chars[after.min(chars.len())..].iter().take(10).collect::<String>().to_lowercase();
                let rest = rest.trim_start().trim_start_matches("до ").replace(' ', "");
                rest.starts_with("н.э") || rest.starts_with("наше")
            } => Some("года".into()),
            PrevKind::Num(_) => None,
            // Г. with a capital inside the sentence is an initial (под командованием Г. Рундштедта)
            _ if upper_next && (chars[i].is_lowercase() || word_before(chars, i).is_empty() && chars[..i].iter().all(|c| !c.is_alphanumeric())) && {
                // `в г. Москве`, `из г. Тулы`, line-initial `Г. Москва`: a capitalised word of 3+ letters, no initial around
                let pw = word_before(chars, i);
                let (w, _) = word_after(chars, after);
                let initial_adj = i >= 2 && chars[..i].iter().rev().skip_while(|c| **c == ' ').next() == Some(&'.') && pw.chars().count() == 1;
                // (жители г. Тулы; but в прошлом г. Иванов is a year)
                let year = pw.chars().count() < 3 || pw != "это" && ["прошл", "эт", "нынешн", "текущ", "минувш", "будущ", "следующ", "предыдущ"].iter().any(|s| pw.starts_with(s)) || matches!(pw.as_str(), "том" | "того" | "тому" | "же");
                let prep = matches!(pw.as_str(), "в" | "во" | "из" | "под" | "у" | "к" | "ко" | "от" | "до" | "на" | "г" | "с" | "о" | "об" | "по" | "за" | "и");
                // Г. Гейне родился: an initial, unless the name ends like a town or ends the line or the phrase (Г. Москва, ул. Мира)
                let initial = chars[i].is_uppercase() && !["ск", "град", "бург"].iter().any(|s| w.to_lowercase().ends_with(s)) && {
                    let from = after + chars[after..].iter().take_while(|c| !c.is_alphabetic()).count() + w.chars().count();
                    chars[from.min(chars.len())..].iter().find(|c| **c != ' ').is_some_and(|c| c.is_alphabetic())
                };
                w.chars().count() >= 3 && !initial_adj && !initial && (pw.is_empty() || prep || !year)
            } => Some("город".into()),
            _ => None,
        },
        (Lang::Ru, "гг") if matches!(prev, PrevKind::Num(_)) => Some("годах".into()),
        // в 90-х гг., 1990-е гг.
        (Lang::Ru, "гг") => {
            let mut k = i;
            while k > 0 && matches!(chars[k - 1], ' ' | '\u{a0}') {
                k -= 1;
            }
            let end = k;
            while k > 0 && crate::chars::letter(chars[k - 1]) {
                k -= 1;
            }
            if k < 2 || !matches!(chars[k - 1], '-' | '\u{2011}' | '–') || !chars[k - 2].is_ascii_digit() {
                return None;
            }
            let mut d = chars[..k - 1].iter().rposition(|c| !c.is_ascii_digit()).map_or(0, |x| x + 1);
            // в 1920-х—1930-х гг., в 1920-х и 1930-х гг.: the preposition stands before the first decade
            let spaces = |mut k: usize| {
                while k > 0 && chars[k - 1] == ' ' {
                    k -= 1;
                }
                k
            };
            for _ in 0..8 {
                let mut k = spaces(d);
                if k > 0 && matches!(chars[k - 1], '-' | '–' | '—' | ',') || k > 1 && chars[k - 1] == 'и' && chars[k - 2] == ' ' {
                    k = spaces(k - 1);
                } else {
                    break;
                }
                let e = k;
                while k > 0 && crate::chars::letter(chars[k - 1]) {
                    k -= 1;
                }
                if k < e && k > 0 && matches!(chars[k - 1], '-' | '\u{2011}') {
                    k -= 1;
                } else if k < e {
                    break;
                }
                let e = k;
                while k > 0 && chars[k - 1].is_ascii_digit() {
                    k -= 1;
                }
                if k == e {
                    break;
                }
                d = k;
            }
            let inside = matches!(word_before(chars, d).as_str(), "в" | "во" | "о" | "об" | "на" | "при");
            Some(match chars[k..end].iter().collect::<String>().as_str() {
                "е" | "ые" => "годы",
                "х" | "ых" => if inside { "годах" } else { "годов" },
                "м" | "ым" => "годам",
                "ми" | "ыми" => "годами",
                _ => return None,
            }.into())
        }
        // на пл. Ленина, г. Тула, пр. Мира: before a name, after a preposition or a comma (и пр. is "and the rest", пер. also "translated by")
        (Lang::Ru, "пл" | "пр" | "просп" | "пер" | "наб" | "бул") if upper_next && word_after(chars, after).0.chars().count() >= 3 => {
            let comma = chars[..i].iter().rev().find(|c| **c != ' ').is_none_or(|c| *c == ',') && key != "пер";
            let place = matches!(word_before(chars, i).as_str(), "в" | "на" | "с" | "по" | "к" | "у" | "от" | "до" | "из" | "за" | "через" | "около" | "возле");
            // на углу пл. Восстания, со стороны пл. Ленина
            let square = key == "пл" && word_before(chars, i).chars().count() > 3;
            (comma || place || square).then(|| match key {
                "пл" => "площадь",
                "пр" | "просп" => "проспект",
                "пер" => "переулок",
                "наб" => "набережная",
                _ => "бульвар",
            }.into())
        }
        // тел. 5-12, тел.: +7 495, where the number may be in words by now; объём газообразных тел. is a word at the end of its sentence
        (Lang::Ru, "тел") => {
            let rest: String = chars[after.min(chars.len())..].iter().filter(|c| **c != ' ').take(2).collect();
            rest.trim_start_matches([':', '.', '№']).starts_with(|c: char| c.is_ascii_digit() || c.is_lowercase() || matches!(c, '+' | '(')).then(|| "телефон".into())
        }
        // 5 чел., 5 тыс. чел.
        (Lang::Ru, "чел") => Some(match prev {
            PrevKind::Num(n) if slavic_form(n) == 1 => "человека",
            _ => "человек",
        }.into()),
        (Lang::Ru, "в") if matches!(prev, PrevKind::Num(_) | PrevKind::Roman) => Some("века".into()),
        (Lang::Ru, "вв") if matches!(prev, PrevKind::Num(_) | PrevKind::Roman) => Some("веков".into()),
        (Lang::Ru, "руб" | "коп" | "долл" | "тыс" | "млн" | "млрд") => {
            let PrevKind::Num(n) = prev else { return (key == "долл").then(|| "долларов".into()) };
            let f: [&str; 3] = match key {
                "руб" => ["рубль", "рубля", "рублей"],
                "коп" => ["копейка", "копейки", "копеек"],
                "долл" => ["доллар", "доллара", "долларов"],
                "тыс" => ["тысяча", "тысячи", "тысяч"],
                "млн" => ["миллион", "миллиона", "миллионов"],
                _ => ["миллиард", "миллиарда", "миллиардов"],
            };
            // 1,5 руб.: рубля (1,250 is a thousand and more)
            let e = chars[..i].iter().rposition(|c| *c != ' ').map_or(0, |x| x + 1);
            let a = e - n.chars().count().min(e);
            let fraction = a > 1 && chars[a - 1] == ',' && chars[a - 2].is_ascii_digit() && e - a != 3;
            // от 1 рубля, без 2 копеек, за 1 копейку
            let gov = word_before(chars, a);
            if !fraction && let Ok(v) = n.parse() {
                if let Some(w) = crate::slavic_num::unit_after_word(lang, &gov, v, f[0], Some(f[1])) {
                    return Some(w.into());
                }
                if crate::slavic_num::takes_genitive(lang, &gov) {
                    return Some(f[2].into());
                }
            }
            Some(f[if fraction { 1 } else { slavic_form(n) }].into())
        }
        (Lang::Pl, "r") if matches!(prev, PrevKind::Num(_)) && year_dated(chars, i) => Some("roku".into()),
        (Lang::Pl, "rr") if matches!(prev, PrevKind::Num(_)) => Some("lat".into()),
        (Lang::Pl, "w") if matches!(prev, PrevKind::Num(_) | PrevKind::Roman) => Some("wieku".into()),
        (Lang::Pl, "ww") if matches!(prev, PrevKind::Num(_) | PrevKind::Roman) => Some("wieków".into()),
        // `ok. 5`, `ok. połowy`: before a capital it may be the word closing a sentence
        (Lang::Pl, "ok") if next.is_some_and(|c| c.is_ascii_digit() || c.is_lowercase()) => Some("około".into()),
        // uk `див. нижче`, `(див. Список)`, `Див. також`: lower case before a capital it is the word "wonders" closing a sentence
        (Lang::Uk, "див") if next.is_some_and(char::is_lowercase) || chars[i].is_uppercase() || (i > 0 && chars[i - 1] == '(') => Some("дивись".into()),
        // da `Skt. Hans` (sankt); lower-case `skt.` is sanskrit in word histories
        (Lang::Da, "skt") if upper_next && chars[i].is_uppercase() => Some("sankt".into()),
        // da `5 stk.` (styk), `stk. 2` of a law (stykke)
        (Lang::Da, "stk") if matches!(prev, PrevKind::Num(_)) => Some("styk".into()),
        (Lang::Da, "stk") if next.is_some_and(|c| c.is_ascii_digit()) => Some("stykke".into()),
        // da `d. 24.12.1985`, `d. 3. maj`: lower-case d. before a date is the article den
        (Lang::Nb, "d") if chars[i] == 'd' && next.is_some_and(|c| c.is_ascii_digit()) => Some("den".into()),
        (Lang::Nb, "stk") if matches!(prev, PrevKind::Num(_)) => Some("stykk".into()),
        (Lang::Nb, "mill" | "mrd") if matches!(prev, PrevKind::Num(n) if n == "1") => Some(if key == "mill" { "million" } else { "milliard" }.into()),
        (Lang::Da, "d") if chars[i] == 'd' && next.is_some_and(|c| c.is_ascii_digit()) => Some("den".into()),
        // pl `film pt. „Rejs”`: before a title; elsewhere `pt.` is Friday
        (Lang::Pl, "pt") if next.is_some_and(|c| c.is_uppercase() || matches!(c, '„' | '"' | '«' | '”' | '“')) => Some("pod tytułem".into()),
        // pl `w czerwcu br.`, `10 bm.`: lower case only (`Br.` is a name cut short)
        (Lang::Pl, "br") if chars[i].is_lowercase() => Some("bieżącego roku".into()),
        (Lang::Pl, "bm") if chars[i].is_lowercase() => Some("bieżącego miesiąca".into()),
        // id `s.d.`, `a.n.`, `u.b.`: lower case only (capitals are initials or a degree)
        (Lang::Id, "s.d") if chars[i].is_lowercase() => Some("sampai dengan".into()),
        (Lang::Id, "a.n") if chars[i].is_lowercase() => Some("atas nama".into()),
        (Lang::Id, "u.b") if chars[i].is_lowercase() => Some("untuk beliau".into()),
        // ro `ca` is also the word "as": the abbreviation only before a number
        (Lang::Ro, "ca") if next.is_some_and(|c| c.is_ascii_digit()) => Some("circa".into()),
        // tr `Av. Ahmet` (avukat); lower-case `av` is the word "hunt"
        (Lang::Tr, "av") if upper_next && chars[i].is_uppercase() => Some("avukat".into()),
        // tr `s. 12` (sayfa), `c. 3` (cilt): lower case, before a number
        (Lang::Tr, "s") if chars[i].is_lowercase() && next.is_some_and(|c| c.is_ascii_digit()) => Some("sayfa".into()),
        (Lang::Tr, "c") if chars[i].is_lowercase() && next.is_some_and(|c| c.is_ascii_digit()) => Some("cilt".into()),
        (Lang::Tr, "dk") if matches!(prev, PrevKind::Num(_)) => Some("dakika".into()),
        (Lang::Tr, "sa") if matches!(prev, PrevKind::Num(_)) => Some("saat".into()),
        (Lang::Tr, "kr") if matches!(prev, PrevKind::Num(_)) => Some("kuruş".into()),
        _ => crate::short_forms::read(lang, key, chars, i, after),
    }
}

/// Languages whose written abbreviations the text pass expands (period dropped).
fn abbrev_pass_lang(lang: Lang) -> bool {
    matches!(lang, Lang::Pl | Lang::Hu | Lang::Ro | Lang::Uk | Lang::Id | Lang::Nl | Lang::Tr | Lang::Da | Lang::Nb | Lang::Ru)
}

fn expand_abbrevs(text: &str, lang: Lang) -> Option<String> {
    if !text.contains('.') {
        return None;
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let n = chars.len();
    let mut out = String::new();
    // everything before `copied` is in `out`
    let (mut i, mut copied) = (0usize, 0usize);
    while i < n {
        let c = chars[i];
        if crate::chars::letter(c) && (i == 0 || !crate::chars::letter_or_number(chars[i - 1])) {
            // chain of `word.` pieces: z.B. / т.д. / m.in.
            // (a word without a period after it is none)
            let end = i + chars[i..].iter().take_while(|&&c| crate::chars::letter(c)).count();
            if chars.get(end) != Some(&'.') {
                i = end;
                continue;
            }
            let mut cands: Vec<(String, usize)> = Vec::new(); // (key, index after the dot)
            let (mut pos, mut key) = (i, String::new());
            // at most 4 parts (the longest key), so a run of `a.a.a.` is not walked to its end from every word
            for part in 0..4 {
                // one space may follow the period of an earlier part (`т. д.`, `f. Kr.`) when the next part is
                // lower case or the name in an era (Kr., Chr., Hr.); a capital otherwise opens a new sentence
                let spaced = part > 0 && chars.get(pos) == Some(&' ');
                if spaced {
                    pos += 1;
                }
                let mut e = pos;
                while e < n && crate::chars::letter(chars[e]) {
                    e += 1;
                }
                if e == pos || chars.get(e) != Some(&'.') {
                    break;
                }
                let raw: String = chars[pos..e].iter().collect();
                let w = raw.to_lowercase();
                if spaced && !(raw.starts_with(char::is_lowercase) || matches!(w.as_str(), "kr" | "chr" | "hr") || lang == Lang::De && key == "e" && w == "v") {
                    break;
                }
                key = if key.is_empty() { w } else { format!("{key}.{w}") };
                cands.push((key.clone(), e + 1));
                pos = e + 1;
            }
            let mut m: Option<(String, usize, String)> = None;
            let first_caps = cands.first().is_some_and(|_| {
                let mut e = i;
                while e < n && crate::chars::letter(chars[e]) {
                    e += 1;
                }
                e - i >= 2 && chars[i..e].iter().all(|c| c.is_uppercase())
            });
            for (k, end) in cands.iter().rev() {
                // ALL-CAPS tokens (`BV.`) are never the lower-case one-part abbreviation
                if first_caps && !k.contains('.') && !(lang == Lang::Fr && k == "mm") {
                    continue;
                }
                // hu 5 kB: kilobytes, not kb. (körülbelül)
                if lang == Lang::Hu && k == "kb" && chars[i..].starts_with(&['k', 'B']) {
                    continue;
                }
                // lower-case letters straight after the period of a one-part key belong to something longer
                // (dr.dk, dr.jur.), unless a number stands before it (5 тыс.человек) or they are an abbreviation
                // themselves (тыс.руб.)
                if !k.contains('.') && chars.get(*end).is_some_and(|c| c.is_lowercase()) && !matches!(prev_kind(&chars, i), PrevKind::Num(_)) {
                    let mut e2 = *end;
                    while e2 < n && crate::chars::letter(chars[e2]) {
                        e2 += 1;
                    }
                    let w2: String = chars[*end..e2].iter().collect::<String>().to_lowercase();
                    if !(chars.get(e2) == Some(&'.') && text_abbrev(lang, &w2).is_some()) {
                        continue;
                    }
                }
                // the tail of a longer run of initials (A.R.S.D.) is not a several-part abbreviation
                if k.contains('.') && i >= 2 && chars[i - 1] == '.' && crate::chars::letter(chars[i - 2]) {
                    continue;
                }
                let mut j = *end;
                while j < n && chars[j] == ' ' {
                    j += 1;
                }
                let next = chars.get(j).copied();
                // capital initials (E.A. Poe, M.I.T.) are not a several-part abbreviation; before a number they are an era (M.Ö. 500)
                if k.contains('.') && !(lang == Lang::Tr && k == "a.ş") && k.split('.').all(|p| p.chars().count() == 1) && !chars[i..*end].iter().any(|c| c.is_lowercase()) && !next.is_some_and(|c| c.is_ascii_digit()) {
                    continue;
                }
                let prev = prev_kind(&chars, i);
                // 5 dB., 5 W., ro 5 dl. pe zi: the unit, not hu db. (darab), pl w. (wieku), dl. (domnul)
                let raw: String = chars[i..*end].iter().collect::<String>().trim_end_matches('.').into();
                if matches!(prev, PrevKind::Num(_)) && (raw.contains(char::is_uppercase) && !next.is_some_and(char::is_lowercase) || lang == Lang::Ro && raw == "dl" && !next.is_some_and(char::is_uppercase))
                    && crate::units::lang(lang).is_some_and(|t| t.units.iter().any(|u| u.split_once('=').is_some_and(|u| u.0 == raw)))
                {
                    continue;
                }
                let v = abbrev_ctx(lang, k, &prev, next, &chars, i, *end)
                    .or_else(|| text_abbrev(lang, k).filter(|_| !crate::short_forms::only_here(lang)).filter(|_| !needs_number(lang, k) || next.is_some_and(|c| c.is_ascii_digit())).map(String::from));
                if let Some(v) = v {
                    let v = if lang == Lang::Ru { crate::ru_case::agree(v, &chars, i, *end) } else { v };
                    m = Some((v, *end, k.clone()));
                    break;
                }
            }
            if let Some((v, mut end, k)) = m {
                let mut j = end;
                while j < n && chars[j] == ' ' {
                    j += 1;
                }
                let drop = match chars.get(j) {
                    None => false,
                    Some(c) if c.is_uppercase() => title_like(lang, &k) || is_title(lang, &k) || (k == "г" && v.starts_with("город"))
                        || !crate::short_forms::closes(lang, &k, &chars, i) && crate::short_forms::read(lang, &k, &chars, i, end).is_some(),
                    Some('.' | '!' | '?') => false,
                    Some(_) => true,
                };
                out.extend(&chars[copied..i]);
                out.push_str(&v);
                if !drop {
                    out.push('.');
                }
                // sant'Antonio
                if v.ends_with('\'') && drop {
                    end = j;
                } else
                // written without a space (ул.Ленина): the full word needs one
                if chars.get(end).is_some_and(|c| c.is_alphabetic()) {
                    out.push(' ');
                }
                i = end;
                copied = end;
                continue;
            }
            // not an abbreviation: the word and the dots of the chain stay
            i = end;
            continue;
        }
        i += 1;
    }
    (copied > 0).then(|| {
        out.extend(&chars[copied..]);
        out
    })
}

// ----- numeric dates ---------------------------------------------------------

const MON_NOM: &[(Lang, [&str; 12])] = &[
    (Lang::Nl, ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"]),
    (Lang::Sv, ["januari", "februari", "mars", "april", "maj", "juni", "juli", "augusti", "september", "oktober", "november", "december"]),
    (Lang::Da, ["januar", "februar", "marts", "april", "maj", "juni", "juli", "august", "september", "oktober", "november", "december"]),
    (Lang::Nb, ["januar", "februar", "mars", "april", "mai", "juni", "juli", "august", "september", "oktober", "november", "desember"]),
    (Lang::Tr, ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"]),
    (Lang::Id, ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"]),
    (Lang::Ro, ["ianuarie", "februarie", "martie", "aprilie", "mai", "iunie", "iulie", "august", "septembrie", "octombrie", "noiembrie", "decembrie"]),
    (Lang::Sq, ["janar", "shkurt", "mars", "prill", "maj", "qershor", "korrik", "gusht", "shtator", "tetor", "nëntor", "dhjetor"]),
    (Lang::Hu, ["január", "február", "március", "április", "május", "június", "július", "augusztus", "szeptember", "október", "november", "december"]),
    (Lang::Cs, ["ledna", "února", "března", "dubna", "května", "června", "července", "srpna", "září", "října", "listopadu", "prosince"]),
    (Lang::Pl, ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"]),
    (Lang::Ru, ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"]),
    (Lang::Uk, ["січня", "лютого", "березня", "квітня", "травня", "червня", "липня", "серпня", "вересня", "жовтня", "листопада", "грудня"]),
    (Lang::El, ["Ιανουαρίου", "Φεβρουαρίου", "Μαρτίου", "Απριλίου", "Μαΐου", "Ιουνίου", "Ιουλίου", "Αυγούστου", "Σεπτεμβρίου", "Οκτωβρίου", "Νοεμβρίου", "Δεκεμβρίου"]),
];

/// Day as a genitive neuter-masculine ordinal (pl / ru / uk): 1..=31.
fn slavic_day(lang: Lang, d: u32) -> Option<String> {
    let (u, t20, t30): ([&str; 19], &str, &str) = match lang {
        Lang::Pl => (
            ["pierwszego", "drugiego", "trzeciego", "czwartego", "piątego", "szóstego", "siódmego", "ósmego", "dziewiątego", "dziesiątego", "jedenastego", "dwunastego", "trzynastego", "czternastego", "piętnastego", "szesnastego", "siedemnastego", "osiemnastego", "dziewiętnastego"],
            "dwudziestego", "trzydziestego"),
        Lang::Ru => (
            ["первого", "второго", "третьего", "четвёртого", "пятого", "шестого", "седьмого", "восьмого", "девятого", "десятого", "одиннадцатого", "двенадцатого", "тринадцатого", "четырнадцатого", "пятнадцатого", "шестнадцатого", "семнадцатого", "восемнадцатого", "девятнадцатого"],
            "двадцатого", "тридцатого"),
        Lang::Uk => (
            ["першого", "другого", "третього", "четвертого", "п'ятого", "шостого", "сьомого", "восьмого", "дев'ятого", "десятого", "одинадцятого", "дванадцятого", "тринадцятого", "чотирнадцятого", "п'ятнадцятого", "шістнадцятого", "сімнадцятого", "вісімнадцятого", "дев'ятнадцятого"],
            "двадцятого", "тридцятого"),
        _ => return None,
    };
    let (t20c, t30c) = match lang {
        Lang::Pl => ("dwudziestego", "trzydziestego"),
        Lang::Ru => ("двадцать", "тридцать"),
        _ => ("двадцять", "тридцять"),
    };
    Some(match d {
        1..=19 => u[d as usize - 1].to_string(),
        20 => t20.to_string(),
        21..=29 => format!("{} {}", if lang == Lang::Pl { t20c } else { t20c }, u[d as usize - 21]),
        30 => t30.to_string(),
        31 => format!("{} {}", t30c, u[0]),
        _ => return None,
    })
}

/// `12.05.2020` written out for languages whose engine has no date reading: day, month name, year.
fn date_text(lang: Lang, d: u32, m: u32, y: &str) -> Option<String> {
    if !(1..=31).contains(&d) || !(1..=12).contains(&m) {
        return None;
    }
    let mon = MON_NOM.iter().find(|(l, _)| *l == lang)?.1[m as usize - 1];
    Some(match lang {
        Lang::Pl | Lang::Ru | Lang::Uk => format!("{} {mon} {y}", slavic_day(lang, d)?),
        Lang::Hu => format!("{y} {mon} {}", hu_day(d)?.0),
        Lang::Cs => format!("{d}. {mon} {y}"),
        // da: the day is an ordinal (12.3.2021: tolvte marts)
        Lang::Da => format!("{} {mon} {y}", da_ordinal(d)?),
        Lang::Nb => format!("{} {mon} {y}", crate::nb::ordinal(d)?),
        Lang::Sv => format!("{} {mon} {y}", crate::days::swedish(d)?),
        Lang::Ro if d == 1 => format!("întâi {mon} {y}"),
        Lang::El if d == 1 => format!("πρώτη {mon} {y}"),
        _ => format!("{d} {mon} {y}"),
    })
}

/// `23/09` for the passes that read a day and a month: `23. September`, `23 de septiembre`, `двадцать третьего сентября`.
pub(crate) fn day_month(lang: Lang, d: u32, m: u32) -> Option<String> {
    let lang = lang.base();
    if !(1..=31).contains(&d) || !(1..=12).contains(&m) {
        return None;
    }
    let named = |lang| month_name(lang, m);
    Some(match lang {
        Lang::En => format!("{d} {}", capital(named(lang)?)),
        Lang::De => format!("{d}. {}", named(lang)?),
        Lang::Es | Lang::Pt => format!("{d} de {}", named(lang)?),
        Lang::It | Lang::Fr => format!("{d} {}", named(lang)?),
        Lang::Hu => format!("{} {}", MON_NOM.iter().find(|(l, _)| *l == lang)?.1[m as usize - 1], hu_day(d)?.0),
        _ => date_text(lang, d, m, "")?.trim_end().to_string(),
    })
}

fn capital(w: &str) -> String {
    let mut c = w.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Does this file read the abbreviation at `i..after` (its period included) in this place?
pub(crate) fn reads_in_context(lang: Lang, key: &str, chars: &[char], i: usize, after: usize) -> bool {
    let next = chars.get(after..).and_then(|c| c.iter().find(|c| **c != ' ')).copied();
    abbrev_ctx(lang.base(), key, &prev_kind(chars, i), next, chars, i, after).is_some()
}

/// Do the tables of this file read the abbreviation (small letters, without its last period)?
pub(crate) fn knows_abbreviation(lang: Lang, key: &str) -> bool {
    lang.rule_file().map_or_else(|| abbrev(lang, key).is_some() || text_abbrev(lang, key).is_some(), |e| e.rules().abbrev(key).is_some())
}

// ----- units -----------------------------------------------------------------

/// Does the unit symbol `key` stand at the start of `chars`? `²`/`³` may be written `2`/`3`, `µ` as the Greek `μ`.
fn symbol_at(chars: &[char], key: &str) -> bool {
    let mut n = 0;
    for kc in key.chars() {
        let Some(&c) = chars.get(n) else { return false };
        let same = c == kc || matches!((kc, c), ('²', '2') | ('³', '3') | ('µ', 'μ') | ('μ', 'µ'));
        if !same {
            return false;
        }
        n += 1;
    }
    true
}

/// A range in front of a unit: after the number that ends at `e`, a dash and a second number that is followed by a
/// unit, a percent sign or a currency sign (`5–10 km`, `50-60 %`). Returns the start of the second number.
fn range_before_unit(chars: &[char], e: usize, lang: Lang) -> Option<usize> {
    let ul = crate::units::lang(lang)?;
    if ul.range.is_empty() {
        return None;
    }
    let s2 = match (chars.get(e), chars.get(e + 1), chars.get(e + 2)) {
        (Some('-' | '–' | '—'), Some(d), _) if is_digit(*d) => e + 1,
        // Korean writes a range with a tilde: 5~10 km
        (Some('~' | '～'), Some(d), _) if lang == Lang::Ko && is_digit(*d) => e + 1,
        (Some(' '), Some('–' | '—'), Some(' ')) if chars.get(e + 3).is_some_and(|d| is_digit(*d)) => e + 3,
        _ => return None,
    };
    let mut e2 = digits_at(chars, s2);
    if matches!(chars.get(e2), Some('.' | ',')) && chars.get(e2 + 1).is_some_and(|c| is_digit(*c)) {
        e2 = digits_at(chars, e2 + 1);
    }
    let num2: String = chars[s2..e2].iter().collect();
    let k = if matches!(chars.get(e2), Some(' ' | '\u{a0}')) { e2 + 1 } else { e2 };
    let sign = chars.get(k).is_some_and(|c| matches!(c, '%' | '‰' | '€' | '$' | '£'));
    (sign || unit_after(chars, e2, lang, &num2, s2).is_some()).then_some(s2)
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// Unit written directly after the number that ends at `i`: (replacement words, index after the unit).
pub(crate) fn unit_after(chars: &[char], i: usize, lang: Lang, num: &str, start: usize) -> Option<(String, usize)> {
    let mut j = i;
    if chars.get(j) == Some(&' ') || chars.get(j) == Some(&'\u{a0}') {
        j += 1;
    }
    let rest: String = chars[j..chars.len().min(j + 12)].iter().collect();
    let ul = crate::units::lang(lang)?;
    // `20 Km`, `20 Km²`, `90 Km/h`: written with a capital, the kilometre all the same
    let lower: Vec<char>;
    let at = if rest.starts_with("Km") {
        lower = std::iter::once('k').chain(rest.chars().skip(1)).collect();
        &lower[..]
    } else {
        &chars[j..]
    };
    let mut best: Option<(&str, &str, usize)> = None;
    for line in ul.units {
        let (k, forms) = line.split_once('=').unwrap();
        let k2 = if k == "°C" && rest.starts_with("° C") { "° C" } else { k };
        if symbol_at(at, k2) && best.is_none_or(|b| k2.chars().count() > b.2) {
            best = Some((k, forms, k2.chars().count()));
        }
    }
    let (k, forms, klen) = best?;
    // `1990s`, `80s`: a decade, not seconds
    if k == "s" && j == i {
        return None;
    }
    let mut end = j + klen;
    if chars.get(end).is_some_and(|c| c.is_alphanumeric() || *c == '/' || *c == '²' || *c == '³') {
        return None;
    }
    if klen == 1 && !single_letter_unit_ok(chars, i, j, end, lang, start) {
        return None;
    }
    // es En 2021 ha llovido, it Nel 2021 ha vinto, sq 12 ha drekë (the verb), hu Csak 5 ha jól emlékszem (if): hectares at the end of a
    // clause, in 1500 ha de bosque and 5 ha föld
    if k == "ha" && matches!(lang.base(), Lang::Es | Lang::It | Lang::Ca | Lang::Hu | Lang::Sq) {
        let next: String = chars[end..].iter().skip_while(|c| c.is_whitespace()).take_while(|c| c.is_alphanumeric()).collect();
        let year = num.len() == 4 && num.parse::<u32>().is_ok_and(|y| (1900..2100).contains(&y));
        if !next.is_empty() && chars[end].is_whitespace() && (year || !match lang.base() {
            Lang::Hu => ["föld", "terület", "erdő", "szőlő", "szántó", "legelő"].iter().any(|w| next.starts_with(w)),
            Lang::Sq => next == "tokë",
            _ => matches!(next.as_str(), "de" | "d" | "di" | "y" | "e" | "i" | "o"),
        }) {
            return None;
        }
    }
    // `5 m.m.`, `5 s. o.`: the letter starts a dotted abbreviation, it is not a unit
    if klen == 1 && chars.get(end) == Some(&'.') {
        let n = if chars.get(end + 1) == Some(&' ') { end + 2 } else { end + 1 };
        if chars.get(n).is_some_and(|c| c.is_alphabetic()) && chars.get(n + 1) == Some(&'.') {
            return None;
        }
    }
    let f: Vec<&str> = forms.split(',').collect();
    // pl after a decimal: the genitive singular (3,5 kilograma, 2,5 stopnia Celsjusza)
    if lang == Lang::Pl && num.contains(['.', ',']) {
        let w = match k {
            "min" | "h" | "s" => f[1].to_string(),
            "°C" => "stopnia Celsjusza".to_string(),
            "km/h" => "kilometra na godzinę".to_string(),
            // 1,5 kilokalorii, milisekundy
            _ if ["ia", "ka", "ga"].iter().any(|e| f[0].ends_with(e)) => format!("{}i", &f[0][..f[0].len() - 1]),
            _ if f[0].ends_with('a') => format!("{}y", &f[0][..f[0].len() - 1]),
            _ => format!("{}a", f[0]),
        };
        return Some((w, end));
    }
    let whole = ungrouped(num, lang);
    let idx = (ul.form)(whole.as_deref().unwrap_or(num), f.len()).min(f.len() - 1);
    // 5 კმ-ის, 5 կմ-ից: the case ending joins the noun, in Georgian in place of its nominative -ი
    if matches!(lang, Lang::Ka | Lang::Hy) && chars.get(end) == Some(&'-') && chars.get(end + 1).is_some_and(|c| c.is_alphabetic() && !c.is_ascii()) {
        return Some((f[idx].trim_end_matches('ი').to_string(), end + 1));
    }
    // German Std. / Min. / Sek.: the period belongs to the abbreviation
    if lang == Lang::De && chars.get(end) == Some(&'.') && rest.starts_with(['S', 'M']) {
        let mut k = end + 1;
        while chars.get(k) == Some(&' ') {
            k += 1;
        }
        if chars.get(k).is_some_and(|c| c.is_lowercase() || c.is_ascii_digit() || *c == ',') {
            end += 1;
        }
    } else if chars.get(end) == Some(&'.') && chars.get(end + 1) == Some(&' ') && chars.get(end + 2).is_some_and(|c| c.is_lowercase()) {
        // ro `3 t. de grâu`, cs `5 min. poté`: no sentence begins with a small letter, the period belongs to the abbreviation
        end += 1;
    }
    Some((f[idx].to_string(), end))
}

/// `1,500` without its commas, in a rule-file language that groups thousands with them.
fn ungrouped(num: &str, lang: Lang) -> Option<String> {
    let mut g = num.split(',');
    let grouped = lang.rule_file().is_some() && num.contains(',') && crate::num::comma_thousands(lang) && g.next().is_some_and(|a| (1..=3).contains(&a.len())) && g.all(|x| x.len() == 3);
    grouped.then(|| num.replace(',', ""))
}

/// A letter glued to digits with a period group that is not a thousands group and that cannot be a decimal
/// written with a period (`802.11g`, `1.2.3a`; not `2.5g`): in a language that writes decimals with a comma this
/// is the name of a standard or a version, not a number and a unit.
pub(crate) fn dotted_name_before(chars: &[char], i: usize) -> bool {
    if i == 0 || !chars[i - 1].is_ascii_digit() {
        return false;
    }
    let mut k = i;
    while k > 0 && (chars[k - 1].is_ascii_digit() || chars[k - 1] == '.') {
        k -= 1;
    }
    let s: String = chars[k..i].iter().collect();
    let groups: Vec<&str> = s.split('.').collect();
    groups.len() > 1 && groups[1..].iter().any(|g| g.len() != 3) && (groups.len() > 2 || groups[0].len() >= 3)
}

/// A one-letter unit (m g l h s, ru м г л ч с) is also a word, an elided article or an initial: it is read only
/// when no apostrophe follows (it `l'Italia`), not straight after a currency sign, and, for the ones that are also
/// prepositions (ru `с`), only at the end of a clause; en needs the space and a clause end.
fn single_letter_unit_ok(chars: &[char], num_end: usize, unit_start: usize, end: usize, lang: Lang, start: usize) -> bool {
    if unit_start == num_end && !crate::num::comma_thousands(lang) && dotted_name_before(chars, num_end) {
        return false;
    }
    if chars.get(end).is_some_and(|c| matches!(c, '\'' | '\u{2019}' | '\u{2bc}' | '`')) {
        return false;
    }
    if start > 0 && matches!(chars[start - 1], '$' | '£' | '€' | '¥') {
        return false;
    }
    // Romanian `2020 s-a născut`, `2019 l-am văzut`: a hyphen and a letter make it a clitic, not a unit
    // (elsewhere the hyphen carries a suffix on the unit: kk `10 м-лік`)
    if lang == Lang::Ro && matches!(chars.get(end), Some('-' | '\u{2010}' | '\u{2011}')) && chars.get(end + 1).is_some_and(|c| c.is_alphabetic()) {
        return false;
    }
    // Polish `(45 l.)` is an age in years
    if lang == Lang::Pl && chars[unit_start] == 'l' && chars.get(end) == Some(&'.') && chars.get(end + 1) == Some(&')') {
        return false;
    }
    let clause_end = match chars.get(end).copied() {
        None => true,
        Some(c) if c.is_whitespace() => {
            let mut k = end;
            while chars.get(k).is_some_and(|c| c.is_whitespace()) {
                k += 1;
            }
            chars.get(k).is_none_or(|c| !c.is_alphanumeric())
        }
        Some(c) => !c.is_alphanumeric(),
    };
    if lang == Lang::En {
        return unit_start > num_end && clause_end;
    }
    // (cs s is also with, V and pl W begin a sentence: ve 2 s Petrem, 2005 V Praze)
    let preposition = match lang {
        Lang::Ru => 'с',
        Lang::Cs | Lang::Sk | Lang::Sl => if chars[unit_start] == 'V' { 'V' } else { 's' },
        // (hu 1848 s 1849: and)
        Lang::Hr | Lang::Sr | Lang::Bs | Lang::Hu => 's',
        Lang::Pl => 'W',
        _ => '\n',
    };
    if chars[unit_start] == preposition {
        return clause_end;
    }
    true
}


// ----- ordinals ----------------------------------------------------------------

/// Russian / Ukrainian ordinal stem of one number component (1-19, tens, hundreds, round thousands) and whether the
/// masculine nominative takes the stressed ending (ru `второй`, `шестой`, `сороковой`).
fn ordinal_stem(lang: Lang, c: u32) -> Option<(&'static str, bool)> {
    let ru = lang == Lang::Ru;
    Some(match c {
        1 => (if ru { "перв" } else { "перш" }, false),
        2 => (if ru { "втор" } else { "друг" }, ru),
        4 => (if ru { "четвёрт" } else { "четверт" }, false),
        5 => (if ru { "пят" } else { "п'ят" }, false),
        6 => (if ru { "шест" } else { "шост" }, ru),
        7 => (if ru { "седьм" } else { "сьом" }, ru),
        8 => (if ru { "восьм" } else { "восьм" }, ru),
        9 => (if ru { "девят" } else { "дев'ят" }, false),
        10 => ("десят", false),
        11 => (if ru { "одиннадцат" } else { "одинадцят" }, false),
        12 => (if ru { "двенадцат" } else { "дванадцят" }, false),
        13 => (if ru { "тринадцат" } else { "тринадцят" }, false),
        14 => (if ru { "четырнадцат" } else { "чотирнадцят" }, false),
        15 => (if ru { "пятнадцат" } else { "п'ятнадцят" }, false),
        16 => (if ru { "шестнадцат" } else { "шістнадцят" }, false),
        17 => (if ru { "семнадцат" } else { "сімнадцят" }, false),
        18 => (if ru { "восемнадцат" } else { "вісімнадцят" }, false),
        19 => (if ru { "девятнадцат" } else { "дев'ятнадцят" }, false),
        20 => (if ru { "двадцат" } else { "двадцят" }, false),
        30 => (if ru { "тридцат" } else { "тридцят" }, false),
        40 => ("сороков", ru),
        50 => (if ru { "пятидесят" } else { "п'ятдесят" }, false),
        60 => (if ru { "шестидесят" } else { "шістдесят" }, false),
        70 => (if ru { "семидесят" } else { "сімдесят" }, false),
        80 => (if ru { "восьмидесят" } else { "вісімдесят" }, false),
        90 => (if ru { "девяност" } else { "дев'яност" }, false),
        100 => ("сот", false),
        200 => (if ru { "двухсот" } else { "двохсот" }, false),
        300 => (if ru { "трёхсот" } else { "трьохсот" }, false),
        400 => (if ru { "четырёхсот" } else { "чотирьохсот" }, false),
        500 => (if ru { "пятисот" } else { "п'ятисот" }, false),
        600 => (if ru { "шестисот" } else { "шестисот" }, false),
        700 => (if ru { "семисот" } else { "семисот" }, false),
        800 => (if ru { "восьмисот" } else { "восьмисот" }, false),
        900 => (if ru { "девятисот" } else { "дев'ятисот" }, false),
        1000 => (if ru { "тысячн" } else { "тисячн" }, false),
        2000 => (if ru { "двухтысячн" } else { "двотисячн" }, false),
        3000 => (if ru { "трёхтысячн" } else { "трьохтисячн" }, false),
        _ => return None,
    })
}

/// `1990-х` -> `1900 девяностых`, `3-го` -> `третьего`, `5-я` -> `пятая`, uk `2-га` -> `друга`: the last component of
/// the number becomes an ordinal with the case the written ending shows; the part before it stays in digits and is
/// read as a cardinal. `2-х`, `3-х`, `4-х` are the common spelling of `двух`, `трёх`, `четырёх`. `None`: left as written.
fn suffix_ordinal(lang: Lang, n: u32, sfx: &str) -> Option<String> {
    if n == 0 {
        return None;
    }
    let ru = lang == Lang::Ru;
    if ru && sfx == "х" && (2..=4).contains(&n) {
        return Some(["двух", "трёх", "четырёх"][n as usize - 2].to_string());
    }
    // the last component: 1-19, else the units, the tens, the hundreds, a round thousand
    let comp = if (1..=19).contains(&(n % 100)) {
        n % 100
    } else if n % 10 != 0 {
        n % 10
    } else if n % 100 != 0 {
        n % 100
    } else if n % 1000 != 0 {
        n % 1000
    } else if n <= 3000 {
        n
    } else {
        return None;
    };
    let head = n - comp;
    // the case the written ending stands for
    #[derive(PartialEq)]
    enum C { NomM, Gen, Dat, Loc, Ins, GenPl, NomF, AccF, NomN, NomPl, InsPl }
    let case = if ru {
        match sfx {
            "й" | "ый" | "ой" | "ий" => C::NomM,
            "го" | "ого" | "его" => C::Gen,
            "му" | "ому" | "ему" => C::Dat,
            "м" | "ом" | "ем" => C::Loc,
            "ым" | "им" => C::Ins,
            "х" | "ых" | "их" => C::GenPl,
            "я" | "ая" | "ья" => C::NomF,
            "ю" | "ую" | "ью" => C::AccF,
            // `1990-е`, `90-е`: decades are plural; `5-е` is the neuter
            "е" if n % 10 == 0 => C::NomPl,
            "е" | "ое" | "ье" => C::NomN,
            "ые" | "ьи" => C::NomPl,
            "ми" | "ыми" | "ими" => C::InsPl,
            _ => return None,
        }
    } else {
        match sfx {
            "й" | "ий" | "ій" => C::NomM,
            s if s.ends_with("го") => C::Gen,
            s if s.ends_with("му") => C::Dat,
            s if s.ends_with("ми") => C::InsPl,
            "м" | "им" | "ім" => C::Ins,
            "х" | "их" | "іх" => C::GenPl,
            s if s.ends_with(['а', 'я']) => C::NomF,
            s if s.ends_with(['у', 'ю']) => C::AccF,
            s if s.ends_with(['е', 'є']) => C::NomN,
            s if s.ends_with('і') => C::NomPl,
            _ => return None,
        }
    };
    let word = if comp == 3 {
        // третий / третій: the soft declension
        let f: [&str; 11] = if ru {
            ["третий", "третьего", "третьему", "третьем", "третьим", "третьих", "третья", "третью", "третье", "третьи", "третьими"]
        } else {
            ["третій", "третього", "третьому", "третьому", "третім", "третіх", "третя", "третю", "третє", "треті", "третіми"]
        };
        f[case as usize].to_string()
    } else {
        let (stem, stressed) = ordinal_stem(lang, comp)?;
        let end = if ru {
            match case {
                C::NomM => if stressed { "ой" } else { "ый" },
                C::Gen => "ого",
                C::Dat => "ому",
                C::Loc => "ом",
                C::Ins => "ым",
                C::GenPl => "ых",
                C::NomF => "ая",
                C::AccF => "ую",
                C::NomN => "ое",
                C::NomPl => "ые",
                C::InsPl => "ыми",
            }
        } else {
            match case {
                C::NomM => "ий",
                C::Gen => "ого",
                C::Dat | C::Loc => "ому",
                C::Ins => "им",
                C::GenPl => "их",
                C::NomF => "а",
                C::AccF => "у",
                C::NomN => "е",
                C::NomPl => "і",
                C::InsPl => "ими",
            }
        };
        format!("{stem}{end}")
    };
    Some(if head > 0 { format!("{head} {word}") } else { word })
}

/// Spanish, Portuguese and Italian ordinals from 11 to 9999, the forms of the Unicode CLDR (common/rbnf es, pt, it); undécimo and
/// duodécimo are those of the dictionary of the Academy (Wikcionario).
fn ord_large(lang: Lang, n: u32, fem: bool, apocope: bool) -> Option<String> {
    if !(11..10_000).contains(&n) {
        return None;
    }
    if lang == Lang::It {
        let mut w = crate::num::cardinal(n as u128, lang).concat().replace('é', "e");
        // ventitré, ventisei keep their vowel: ventitreesimo, ventiseiesimo; duemila: duemillesimo
        if let Some(h) = w.strip_suffix("mila") {
            w = format!("{h}mille");
        }
        if !(n % 10 == 3 && n % 100 != 13 || n % 10 == 6 && n % 100 != 16) {
            w.pop();
        }
        return Some(format!("{w}esim{}", if fem { 'a' } else { 'o' }));
    }
    let es = lang == Lang::Es;
    let tens = if es {
        ["", "décimo", "vigésimo", "trigésimo", "cuadragésimo", "quincuagésimo", "sexagésimo", "septuagésimo", "octogésimo", "nonagésimo"]
    } else {
        ["", "décimo", "vigésimo", "trigésimo", "quadragésimo", "quinquagésimo", "sexagésimo", "septuagésimo", "octogésimo", "nonagésimo"]
    };
    let hundreds = if es {
        ["", "centésimo", "ducentésimo", "tricentésimo", "cuadringentésimo", "quingentésimo", "sexcentésimo", "septingentésimo", "octingentésimo", "noningentésimo"]
    } else {
        ["", "centésimo", "ducentésimo", "tricentésimo", "quadringentésimo", "quingentésimo", "sexcentésimo", "septingentésimo", "octingentésimo", "noningentésimo"]
    };
    // cuatro milésima: the number of the thousands has no gender
    let thousands = if n >= 2000 { crate::num::cardinal((n / 1000) as u128, lang) } else { Vec::new() };
    let mut words: Vec<String> = Vec::new();
    if n >= 1000 {
        words.push("milésimo".into());
    }
    words.push(hundreds[(n / 100 % 10) as usize].into());
    match n % 100 {
        11 if es => words.push("undécimo".into()),
        12 if es => words.push("duodécimo".into()),
        18 if es => words.push("decimoctavo".into()),
        r @ 13..=19 if es => words.push(format!("decimo{}", ord_small(lang, r - 10, false, apocope)?)),
        r => {
            words.push(tens[(r / 10) as usize].into());
            if r % 10 > 0 {
                words.push(ord_small(lang, r % 10, false, apocope)?);
            }
        }
    }
    let gender = |w: String| if fem && w.ends_with('o') { format!("{}a", &w[..w.len() - 1]) } else { w };
    Some(thousands.into_iter().chain(words.into_iter().filter(|w| !w.is_empty()).map(gender)).collect::<Vec<_>>().join(" "))
}

/// Nouns counted with an ordinal that may stand without an article (`en 15º lugar`, `11º ano`, `3° piano`).
pub(crate) fn ordinal_noun(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Es => matches!(w, "aniversario" | "lugar" | "puesto" | "piso" | "grado" | "curso" | "siglo" | "capítulo" | "congreso" | "festival"),
        Lang::Pt => {
            is_month(Lang::Pt, w)
                || matches!(w, "aniversário" | "lugar" | "andar" | "ano" | "século" | "dia" | "mês" | "período" | "capítulo" | "colocado" | "congresso" | "festival"
                    // troops, courts and offices, terms, rounds and games, people in a row
                    | "batalhão" | "regimento" | "pelotão" | "distrito" | "ofício" | "cartório" | "tabelionato" | "tribunal" | "juizado" | "encontro" | "seminário" | "simpósio" | "concurso" | "campeonato" | "torneio"
                    | "prêmio" | "prémio" | "semestre" | "trimestre" | "bimestre" | "mandato" | "governo" | "ciclo" | "grau" | "turno" | "round" | "assalto" | "jogo" | "gol" | "golo" | "título" | "parágrafo" | "artigo" | "inciso" | "volume" | "episódio"
                    | "presidente" | "ministro" | "primeiro" | "rei" | "papa" | "bispo" | "filho" | "neto")
        }
        _ => is_month(Lang::It, w) || matches!(w, "piano" | "posto" | "secolo" | "giorno" | "anno" | "anniversario" | "classificato" | "classificata" | "capitolo" | "turno"),
    }
}

/// Is a number with a bare º (its digits from `i`, the sign at `k`) an ordinal? The sign is typed for degrees too (`un giro de 180º`, `Fez 35º
/// aqui`), and degrees are plural. It is an ordinal after a singular article or determiner (`el 50º aniversario`, `seu 1000º selo`), before a
/// noun that is counted that way, before a name (`15º Congresso`), after the word for a place in a table (`Posição: 21º`), and when the line is
/// nothing else. Without such a sign the first `small` numbers are ordinals too, unless the line speaks of temperatures or angles.
fn bare_ordinal(lang: Lang, chars: &[char], i: usize, k: usize) -> bool {
    let next = word_after(chars, k + 1).0;
    let low = next.to_lowercase();
    // 3º B, 2º C: a school class or a door; 38º C, 45º N are degrees
    if next.chars().count() == 1 && next.chars().all(char::is_uppercase) {
        return ordinal_letter(chars, i, k, next.chars().next().unwrap_or(' '));
    }
    // 40º Celsius, 30º Norte
    if matches!(low.as_str(), "celsius" | "fahrenheit" | "centígrados" | "centigradi" | "norte" | "sur" | "sul" | "este" | "leste" | "oeste" | "nord" | "sud" | "est" | "ovest")
    {
        return false;
    }
    let before = word_before(chars, i);
    let determiner = match lang {
        Lang::Es => matches!(before.as_str(), "el" | "del" | "al" | "un" | "su" | "mi" | "tu" | "nuestro" | "este" | "ese" | "aquel" | "cada"),
        Lang::Pt => matches!(before.as_str(), "o" | "do" | "ao" | "no" | "pelo" | "um" | "num" | "seu" | "meu" | "nosso" | "este" | "esse" | "deste" | "neste" | "cada"),
        // l'80º anniversario
        _ => {
            i > 0 && matches!(chars[i - 1], '\'' | '’')
                || matches!(before.as_str(), "il" | "lo" | "del" | "dello" | "al" | "allo" | "nel" | "nello" | "dal" | "dallo" | "sul" | "un" | "suo" | "mio" | "nostro" | "questo" | "ogni")
        }
    };
    let mut c = next.chars();
    let name = c.next().is_some_and(char::is_uppercase) && c.next().is_some_and(char::is_lowercase);
    let n = chars[i..k].iter().filter_map(|c| c.to_digit(10)).fold(0u32, |n, d| n.saturating_mul(10).saturating_add(d));
    let angle = n > 0 && (n % 10 == 0 || n % 45 == 0);
    let label = {
        let b = chars[..i].iter().rposition(|x| !matches!(x, ' ' | ':')).map_or(0, |p| p + 1);
        matches!(word_before(chars, b).as_str(), "posição" | "colocação" | "classificação" | "lugar" | "ranking" | "posición" | "puesto" | "clasificación" | "posizione" | "classifica" | "posto")
    };
    let alone = || lang == Lang::Pt && !angle && chars[..i].iter().chain(&chars[k + 1..]).all(|x| !x.is_alphanumeric());
    if determiner || name || label || ordinal_noun(lang, &low) || alone() {
        return true;
    }
    // está 2º na tabela, è 15º in classifica: a place
    if n <= 20 && in_a_table(chars, k + 1) && !of_degrees(chars, i, k) {
        return true;
    }
    // Hoje está 12º, a 8º: a temperature; 30º mais ou menos. But `está em 3º`, `a 3º de primaria`
    if weather(&before) && !(before == "a" && matches!(low.as_str(), "de" | "do" | "da" | "del" | "della" | "di")) || matches!(low.as_str(), "mais" | "menos" | "más" | "più" | "meno") {
        return false;
    }
    let small = if lang == Lang::Pt { 12 } else { 10 };
    n <= small && !of_degrees(chars, i, k)
}

/// Does a preposition and a word for a table or a contest follow (na tabela, en la liga, in classifica)?
fn in_a_table(chars: &[char], k: usize) -> bool {
    let line: String = chars[k.min(chars.len())..].iter().take_while(|c| c.is_alphabetic() || **c == ' ').take(60).collect::<String>().to_lowercase();
    let mut words = line.split_whitespace();
    let first = words.next().unwrap_or("");
    let link = |w: &str| matches!(w, "na" | "no" | "em" | "en" | "in" | "nel" | "nella" | "de" | "del" | "della" | "da" | "do" | "di" | "dal");
    let article = |w: &str| matches!(w, "la" | "el" | "o" | "a" | "il" | "un" | "una" | "uma" | "um" | "su" | "sua" | "seu");
    link(first)
        && words.find(|w| !link(w) && !article(w)).is_some_and(|w| {
            matches!(
                w,
                "tabela" | "liga" | "classificação" | "ranking" | "lista" | "fila" | "campeonato" | "torneio" | "corrida" | "prova" | "competição" | "grupo" | "pódio"
                    | "tabla" | "clasificación" | "cola" | "torneo" | "carrera" | "competición" | "podio"
                    | "classifica" | "graduatoria" | "campionato" | "girone" | "gruppo" | "gara" | "corsa" | "coda"
            )
        })
}

/// Words before the degrees of the weather or of a thing (es pt it): hace 8º, está 12º, com 5º.
fn weather(before: &str) -> bool {
    matches!(
        before,
        "hace" | "hacía" | "hizo" | "hará" | "hacen" | "hacían" | "está" | "estaba" | "estamos" | "con" | "a"
            | "faz" | "fazia" | "fez" | "fará" | "estava" | "estão" | "estavam" | "com"
            | "fa" | "faceva" | "farà" | "menos" | "meno"
    )
}

/// A number up to twelve with º and a capital letter (3º B): an ordinal, unless the letter is F, the number is negative or the line speaks of degrees.
pub(crate) fn ordinal_letter(chars: &[char], i: usize, k: usize, letter: char) -> bool {
    let n = chars[i..k].iter().filter_map(|c| c.to_digit(10)).fold(0u32, |n, d| n.saturating_mul(10).saturating_add(d));
    let before = word_before(chars, i);
    // (vai a 2º C: a class)
    let weather = letter == 'C' && before != "a" && weather(&before);
    let negative = i > 0 && matches!(chars[i - 1], '-' | '−' | '+');
    letter != 'F' && (1..=12).contains(&n) && !negative && !weather && !of_degrees(chars, i, k)
}

/// Does the line around the number `i..k` speak of temperatures or angles?
fn of_degrees(chars: &[char], i: usize, k: usize) -> bool {
    const DEGREES: &[&str] = &["latitud", "longitud", "temperatur", "mínim", "máxim", "termómetr", "termômetr", "termometr", "bajo cero", "sobre cero", "abaixo de zero", "acima de zero", "sotto zero", "sotto lo zero", "sopra lo zero", "sota zero", "sobre zero", "sous zéro", "negativ", "febre", "fiebre", "febbre", "ângulo", "ángulo", "angolo", "giro de", "graus", "grados", "gradi"];
    let line = |r: &mut dyn Iterator<Item = &char>| r.take_while(|x| !matches!(x, '.' | '!' | '?' | '\n')).take(60).collect::<String>().to_lowercase();
    let (back, on) = (line(&mut chars[..i].iter().rev()), line(&mut chars[k + 1..].iter()));
    let back: String = back.chars().rev().collect();
    // a 90º C y 5º C: one temperature makes the others temperatures
    let celsius = |s: &str| {
        let c: Vec<char> = crate::chars::vec(&s);
        (0..c.len()).any(|j| {
            let sign = c[j] == '°' || c[j] == 'º' && c[..j].iter().rev().take_while(|x| x.is_ascii_digit()).collect::<String>().chars().rev().collect::<String>().parse::<u32>().is_ok_and(|n| n > 12);
            let e = j + 1 + usize::from(c.get(j + 1) == Some(&' '));
            sign && matches!(c.get(e), Some('c' | 'f')) && !c.get(e + 1).is_some_and(|x| x.is_alphanumeric())
        })
    };
    DEGREES.iter().any(|w| back.contains(w) || on.contains(w)) || celsius(&back) || celsius(&on)
}

pub(crate) fn ord_small(lang: Lang, n: u32, fem: bool, apocope: bool) -> Option<String> {
    let t: &[&str] = match lang {
        Lang::Es => &["primero", "segundo", "tercero", "cuarto", "quinto", "sexto", "séptimo", "octavo", "noveno", "décimo"],
        Lang::It => &["primo", "secondo", "terzo", "quarto", "quinto", "sesto", "settimo", "ottavo", "nono", "decimo"],
        Lang::Pt => &["primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono", "décimo"],
        Lang::Da => &["første", "anden", "tredje", "fjerde", "femte", "sjette", "syvende", "ottende", "niende", "tiende", "ellevte", "tolvte", "trettende", "fjortende", "femtende", "sekstende", "syttende", "attende", "nittende", "tyvende"],
        Lang::Sv => return crate::days::swedish(n).filter(|_| n <= 20),
        _ => return None,
    };
    let w = *t.get((n as usize).checked_sub(1)?)?;
    Some(match lang {
        Lang::Es if apocope && (n == 1 || n == 3) => w.trim_end_matches('o').to_string(),
        Lang::Es | Lang::It | Lang::Pt if fem => format!("{}a", w.trim_end_matches('o')),
        _ => w.to_string(),
    })
}

/// Danish ordinal 1-100: første ... tyvende, then unit + og + the tens ordinal (enogtyvende, fireogtyvende,
/// enogtredivte, halvtredsindstyvende); 100. is hundrede, as the cardinal.
pub fn da_ordinal(n: u32) -> Option<String> {
    const UNITS: [&str; 10] = ["", "en", "to", "tre", "fire", "fem", "seks", "syv", "otte", "ni"];
    const TENS: [&str; 10] = [
        "", "", "tyvende", "tredivte", "fyrretyvende", "halvtredsindstyvende", "tresindstyvende", "halvfjerdsindstyvende",
        "firsindstyvende", "halvfemsindstyvende",
    ];
    match n {
        1..=20 => ord_small(Lang::Da, n, false, false),
        21..=99 if n % 10 == 0 => Some(TENS[(n / 10) as usize].to_string()),
        21..=99 => Some(format!("{}og{}", UNITS[(n % 10) as usize], TENS[(n / 10) as usize])),
        100 => Some("hundrede".to_string()),
        _ => None,
    }
}

pub(crate) fn tr_ordinal(n: u32) -> Option<String> {
    let units = ["", "birinci", "ikinci", "üçüncü", "dördüncü", "beşinci", "altıncı", "yedinci", "sekizinci", "dokuzuncu"];
    let tens_o = ["", "onuncu", "yirminci", "otuzuncu", "kırkıncı", "ellinci", "altmışıncı", "yetmişinci", "sekseninci", "doksanıncı"];
    match n {
        1..=9 => Some(units[n as usize].into()),
        10..=99 if n % 10 == 0 => Some(tens_o[(n / 10) as usize].into()),
        10..=99 => Some(format!("{} {}", crate::tr::TENS[(n / 10) as usize], units[(n % 10) as usize])),
        100 => Some("yüzüncü".into()),
        _ => None,
    }
}

pub(crate) fn nl_ordinal(n: u32) -> Option<String> {
    let c = |n: u32| crate::num::cardinal(n as u128, Lang::Nl).join("").replace('+', "");
    Some(match n {
        1 => "eerste".into(),
        2 => "tweede".into(),
        3 => "derde".into(),
        8 => "achtste".into(),
        4..=19 => format!("{}de", c(n)),
        20..=999 => format!("{}ste", c(n)),
        _ => return None,
    })
}

/// Afrikaans: vierde, twintigste, een en twintigste, honderd en eerste (number list of Wiktionary).
fn af_ordinal(n: u32) -> Option<String> {
    let mut w = crate::num::cardinal(n as u128, Lang::Af);
    let last = w.pop()?;
    w.push(match (last.as_str(), n % 100) {
        ("een", 1) => "eerste".into(),
        ("twee", 2) => "tweede".into(),
        ("drie", 3) => "derde".into(),
        ("sewe", 7) => "sewende".into(),
        ("nege", 9) => "negende".into(),
        (_, 4..=19) if n % 100 != 8 => format!("{last}de"),
        _ => format!("{last}ste"),
    });
    (n > 0).then(|| w.join(" "))
}

fn fr_ordinal(n: u32, fem: bool) -> Option<String> {
    if n == 1 {
        return Some(if fem { "première" } else { "premier" }.into());
    }
    let mut w = crate::num::cardinal(n as u128, Lang::Fr);
    let last = w.pop()?;
    let o = match last.as_str() {
        "un" => "unième".to_string(),
        "cinq" => "cinquième".into(),
        l if l.ends_with("neuf") => format!("{}neuvième", &l[..l.len() - 4]), // dix-neuvième
        l if l.ends_with('e') => format!("{}ième", &l[..l.len() - 1]),
        l if l.ends_with("ts") => format!("{}ième", &l[..l.len() - 1]),
        l => format!("{l}ième"),
    };
    w.push(o);
    Some(w.join(" ").replace('+', "-"))
}

pub(crate) fn de_ord_word(n: u32, dative: bool) -> String {
    de_ordinal(n as u128, dative).replace('+', "")
}

// ----- Roman numerals ----------------------------------------------------------

/// VI, and VII at the start of a clause, that is a word of a text in capitals (gl `EU VI O MAR`, ca `EL VI NEGRE`, ro `VII ȘI LIVEZI`): a word in
/// capitals follows, and one of at most three letters, no name of a pope or king, stands before it.
pub(crate) fn word_in_capitals(before: &str, numeral: &str, after: &str) -> bool {
    let caps = |w: &str| !w.is_empty() && w.chars().all(char::is_uppercase);
    let letters = |c: char| !crate::chars::letter(c);
    // (EL VI CONGRÉS: a congress has a number)
    let next = after.strip_prefix(' ').map(|a| a.split(letters).next().unwrap_or("")).is_some_and(|a| {
        caps(a) && !["CONGR", "FESTIVAL", "CONCURS", "CERTAM", "SIMPOSI", "CAPÍT", "EDICI", "SEGLE", "SÈCUL", "ENCONTR", "TROB", "JORNAD", "PREMI"].iter().any(|s| a.starts_with(s))
    });
    let prev = before.strip_suffix(' ').and_then(|b| b.rsplit(letters).next()).filter(|w| !w.is_empty());
    next && match prev {
        Some(w) => numeral == "VI" && caps(w) && w.chars().count() <= 3 && !matches!(w, "PIO" | "PÍO" | "PAU"),
        None => numeral == "VII",
    }
}

/// Value of a Roman numeral written with `I`, `V`, `X` in its standard form, 1 to 39.
pub(crate) fn roman_value(tok: &[char]) -> Option<u32> {
    let mut n = 0u32;
    let mut prev = 0u32;
    for &c in tok.iter().rev() {
        let v = match c {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            _ => return None,
        };
        if v < prev { n = n.checked_sub(v)? } else { n += v }
        prev = prev.max(v);
    }
    let mut std = String::new();
    let mut r = n;
    for (v, t) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while r >= v {
            std.push_str(t);
            r -= v;
        }
    }
    ((1..=39).contains(&n) && std.chars().eq(tok.iter().copied())).then_some(n)
}

/// First names of monarchs and popes, lower case, as stems: a word that starts with one of them counts (`Петра`, `Ludwigs`).
const REGNAL: &[&str] = &[
    "henry", "louis", "charles", "george", "edward", "elizabeth", "william", "james", "richard", "john", "paul", "pius", "benedict", "leo", "gregory",
    "philip", "frederick", "peter", "catherine", "nicholas", "alexander", "ivan", "mary", "napoleon", "ramses", "ptolemy", "clement", "innocent", "urban",
    "alfonso", "ferdinand", "francis", "christian", "gustav", "harald", "olaf", "constantine", "mehmed", "leopold", "albert", "rudolf", "otto", "conrad",
    "stephen", "robert", "felipe", "juan", "pablo", "carlos", "fernando", "isabel", "enrique", "luis", "pedro", "benedicto", "pío", "león", "gregorio",
    "clemente", "inocencio", "urbano", "jorge", "guillermo", "eduardo", "federico", "catalina", "nicolás", "alejandro", "napoleón", "francisco", "ricardo",
    "jaime", "sancho", "joão", "manuel", "afonso", "dinis", "duarte", "josé", "maria", "luís", "filipe", "henrique", "bento", "pio", "leão", "paulo", "luigi",
    "carlo", "giovanni", "paolo", "vittorio", "emanuele", "umberto", "enrico", "guglielmo", "giorgio", "edoardo", "elisabetta", "filippo", "benedetto",
    "leone", "innocenzo", "francesco", "ferdinando", "alessandro", "nicola", "caterina", "pietro", "giacomo", "riccardo", "napoleone", "ottone", "henri",
    "françois", "philippe", "jean", "pie", "benoît", "léon", "grégoire", "clément", "urbain", "napoléon", "georges", "guillaume", "édouard", "élisabeth",
    "frédéric", "pierre", "nicolas", "alexandre", "jacques", "léopold", "baudouin", "ludwig", "friedrich", "wilhelm", "karl", "heinrich", "franz", "joseph",
    "georg", "elisabeth", "johannes", "benedikt", "philipp", "katharina", "nikolaus", "maximilian", "eduard", "jakob", "konrad", "albrecht", "sigismund",
    "august", "пётр", "петр", "екатерин", "никола", "александр", "иван", "павл", "павел", "елизавет", "людовик", "карл", "генрих", "георг", "эдуард",
    "вильгельм", "фридрих", "наполеон", "филипп", "иоанн", "бенедикт", "григори", "владимир", "ярослав", "васили", "фёдор", "федор", "борис", "рамзес",
    "ричард", "яков", "франциск", "леопольд", "фердинанд",
];

/// Women among them (the ordinal is feminine).
const REGNAL_FEM: &[&str] = &[
    "elizabeth", "catherine", "mary", "isabel", "catalina", "maria", "elisabetta", "caterina", "élisabeth", "elisabeth", "katharina", "екатерин", "елизавет",
    "isabella", "anne", "anna", "victoria", "margrethe", "beatrix", "juana",
];

fn regnal(word_lc: &str, list: &[&str]) -> bool {
    list.iter().any(|n| word_lc.starts_with(n) && word_lc.chars().count() <= n.chars().count() + 3)
}

/// Words for a chapter, a volume, a part, a book (and for a century in Arabic) before a Roman numeral that is said as the number, as `Kapitel 4` is.
fn heading_words(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::De => &["kapitel", "band", "teil", "buch", "abschnitt", "artikel", "akt"],
        Lang::Nl => &["hoofdstuk", "deel", "boek", "artikel", "bijlage"],
        Lang::Pl => &["rozdział", "rozdziale", "rozdziału", "tom", "tomie", "część", "części", "księga", "akt", "klasa"],
        Lang::Cs => &["kapitola", "kapitole", "kapitoly", "část", "části", "díl", "svazek", "kniha", "článek"],
        Lang::Sk => &["kapitola", "kapitole", "kapitoly", "časť", "časti", "diel", "zväzok", "kniha", "článok"],
        Lang::Sl => &["poglavje", "poglavju", "poglavja", "del", "knjiga", "člen", "zvezek"],
        Lang::Hr | Lang::Bs => &["poglavlje", "poglavlju", "poglavlja", "dio", "knjiga", "svezak", "članak"],
        Lang::Sr => &["poglavlje", "poglavlju", "deo", "knjiga", "tom", "поглавље", "поглављу", "део", "књига", "том"],
        Lang::Uk => &["розділ", "розділі", "розділу", "том", "томі", "частина", "частині", "глава", "главі"],
        Lang::Be => &["раздзел", "раздзеле", "том", "томе", "частка", "глава", "главе"],
        Lang::Bg => &["глава", "том", "част", "раздел", "книга"],
        Lang::Mk => &["глава", "том", "дел", "поглавје", "книга"],
        Lang::Ru => &["глава", "главе", "главы", "главу", "том", "томе", "часть", "части", "раздел", "разделе"],
        Lang::Da => &["kapitel", "bind", "bog", "artikel", "akt"],
        Lang::Nb => &["kapittel", "bind", "bok", "artikkel", "akt"],
        Lang::Sv => &["kapitel", "band", "bok", "artikel", "akt"],
        Lang::Fi => &["luku", "luvussa", "osa", "kirja", "nide"],
        Lang::Et => &["peatükk", "peatükis", "osa", "köide", "raamat"],
        Lang::Lt => &["skyrius", "skyriuje", "dalis", "tomas", "knyga"],
        Lang::Lv => &["nodaļa", "nodaļā", "daļa", "sējums", "grāmata"],
        Lang::Tr => &["bölüm", "cilt", "kısım", "kitap"],
        Lang::Az => &["fəsil", "cild", "hissə"],
        Lang::Af => &["hoofstuk", "deel", "boek", "artikel"],
        Lang::El => &["κεφάλαιο", "τόμος", "μέρος", "βιβλίο"],
        Lang::Hi => &["अध्याय", "भाग", "खंड"],
        Lang::Ar => &["القرن", "الفصل", "الجزء", "الباب", "المجلد"],
        _ => &[],
    }
}

/// Words a Roman numeral follows as a plain number or ordinal: (language, word, feminine).
const ROMAN_AFTER: &[(Lang, &str, bool)] = &[
    (Lang::En, "war", false), (Lang::En, "part", false), (Lang::En, "chapter", false), (Lang::En, "act", false), (Lang::En, "phase", false),
    (Lang::En, "volume", false), (Lang::En, "book", false), (Lang::En, "section", false), (Lang::En, "type", false), (Lang::En, "class", false),
    (Lang::En, "stage", false), (Lang::En, "level", false), (Lang::En, "title", false), (Lang::En, "article", false), (Lang::En, "appendix", false),
    (Lang::En, "episode", false), (Lang::En, "scene", false), (Lang::En, "category", false), (Lang::En, "annex", false), (Lang::En, "mark", false),
    (Lang::Fr, "chapitre", false), (Lang::Fr, "tome", false), (Lang::Fr, "acte", false), (Lang::Fr, "livre", false), (Lang::Fr, "partie", true),
    (Lang::Fr, "titre", false), (Lang::Fr, "annexe", true), (Lang::Fr, "phase", true), (Lang::Fr, "article", false), (Lang::Fr, "volume", false),
    (Lang::Es, "siglo", false), (Lang::Es, "capítulo", false), (Lang::Es, "tomo", false), (Lang::Es, "acto", false), (Lang::Es, "título", false),
    (Lang::Es, "fase", true), (Lang::Es, "parte", true), (Lang::Es, "libro", false), (Lang::Es, "volumen", false), (Lang::Es, "artículo", false),
    (Lang::Pt, "século", false), (Lang::Pt, "capítulo", false), (Lang::Pt, "tomo", false), (Lang::Pt, "ato", false), (Lang::Pt, "título", false),
    (Lang::Pt, "fase", true), (Lang::Pt, "parte", true), (Lang::Pt, "livro", false), (Lang::Pt, "volume", false), (Lang::Pt, "artigo", false),
    (Lang::It, "secolo", false), (Lang::It, "capitolo", false), (Lang::It, "atto", false), (Lang::It, "titolo", false), (Lang::It, "fase", true), (Lang::It, "parte", true),
    (Lang::It, "libro", false), (Lang::It, "volume", false), (Lang::It, "tomo", false), (Lang::It, "articolo", false), (Lang::It, "canto", false),
];

const IT_ORD: [&str; 39] = [
    "primo", "secondo", "terzo", "quarto", "quinto", "sesto", "settimo", "ottavo", "nono", "decimo", "undicesimo", "dodicesimo", "tredicesimo",
    "quattordicesimo", "quindicesimo", "sedicesimo", "diciassettesimo", "diciottesimo", "diciannovesimo", "ventesimo", "ventunesimo", "ventiduesimo",
    "ventitreesimo", "ventiquattresimo", "venticinquesimo", "ventiseiesimo", "ventisettesimo", "ventottesimo", "ventinovesimo", "trentesimo",
    "trentunesimo", "trentaduesimo", "trentatreesimo", "trentaquattresimo", "trentacinquesimo", "trentaseiesimo", "trentasettesimo", "trentottesimo",
    "trentanovesimo",
];

const PL_ORD: [&str; 21] = [
    "pierwszy", "drugi", "trzeci", "czwarty", "piąty", "szósty", "siódmy", "ósmy", "dziewiąty", "dziesiąty", "jedenasty", "dwunasty", "trzynasty",
    "czternasty", "piętnasty", "szesnasty", "siedemnasty", "osiemnasty", "dziewiętnasty", "dwudziesty", "dwudziesty pierwszy",
];

/// Polish ordinal 1-21 in the nominative (0), genitive (1) or locative / instrumental (2) masculine.
fn pl_ordinal(n: u32, case: usize) -> Option<String> {
    let nom = PL_ORD.get(n.checked_sub(1)? as usize)?;
    Some(nom.split(' ').map(|w| {
        let stem = &w[..w.len() - 1];
        let soft = w.ends_with('i');
        match case {
            1 => format!("{stem}{}", if soft { "iego" } else { "ego" }),
            2 => format!("{stem}{}", if soft { "im" } else { "ym" }),
            _ => w.to_string(),
        }
    }).collect::<Vec<_>>().join(" "))
}

fn en_ord_digits(n: u32) -> String {
    let sfx = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{sfx}")
}

/// Roman numerals where the text shows they are numbers: before or after the word for century, after a chapter-like
/// word, after a monarch's or pope's name, and (two letters or more) after another capitalized word inside a sentence
/// (`Apollo XI`). French `XXe`, `Ier`. Everything else (`I` the pronoun, `X` the letter, `IV` drip, initials) is left.
pub(crate) fn roman_pass(text: &str, lang: Lang) -> Option<String> {
    let base = lang.base();
    let known = matches!(base, Lang::En | Lang::De | Lang::Fr | Lang::Es | Lang::Pt | Lang::It | Lang::Ru | Lang::Pl | Lang::Af | Lang::Sv | Lang::El | Lang::Hi) || !heading_words(base).is_empty();
    if !known || !crate::chars::any_byte(text, |b| matches!(b, b'I' | b'V' | b'X')) {
        return None;
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let n = chars.len();
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0usize, false);
    while i < n {
        let c = chars[i];
        let free_before = i == 0 || !(crate::chars::letter_or_number(chars[i - 1]) || matches!(chars[i - 1], '.' | '-' | '\'' | '’' | '/' | '&'));
        if !(matches!(c, 'I' | 'V' | 'X') && free_before) {
            out.push(c);
            i += 1;
            continue;
        }
        let mut e = i;
        while e < n && matches!(chars[e], 'I' | 'V' | 'X') {
            e += 1;
        }
        let rep = roman_value(&chars[i..e]).and_then(|v| roman_reading(&chars, i, e, v, base));
        match rep {
            Some((w, end)) => {
                out.push_str(&w);
                i = end;
                changed = true;
            }
            None => {
                out.extend(&chars[i..e]);
                i = e;
            }
        }
    }
    changed.then_some(out)
}

/// French text in lower case (`louis xiv`, `chapitre vi`, `au xviiième siècle`): the numeral, and the king's name before
/// it, get their capitals back, so [`roman_pass`] reads them. `la vie`, `le ver`, `tome vivant` stay as they are.
fn fr_roman_capitals(text: &str) -> Option<String> {
    if !text.contains(['i', 'v', 'x']) {
        return None;
    }
    let chars: Vec<char> = crate::chars::vec(&text);
    let is_num = |c: char| matches!(c, 'i' | 'v' | 'x');
    let word_start = |i: usize| i == 0 || !(crate::chars::letter_or_number(chars[i - 1]) || matches!(chars[i - 1], '.' | '-' | '\'' | '’'));
    let mut out = chars.clone();
    let mut changed = false;
    let mut i = 0;
    while i < chars.len() {
        if !(is_num(chars[i]) && word_start(i)) {
            i += 1;
            continue;
        }
        let mut e = i;
        while e < chars.len() && is_num(chars[e]) {
            e += 1;
        }
        let mut w = e;
        while w < chars.len() && crate::chars::letter_or_number(chars[w]) {
            w += 1;
        }
        let upper: Vec<char> = chars[i..e].iter().map(|c| c.to_ascii_uppercase()).collect();
        let suffix: String = chars[e..w].iter().collect();
        let glued = chars.get(w).is_some_and(|c| matches!(c, '-' | '\'' | '’'));
        if roman_value(&upper).is_some() && !glued {
            let mut k = i;
            while k > 0 && chars[k - 1] == ' ' {
                k -= 1;
            }
            let mut p = k;
            while p > 0 && crate::chars::letter(chars[p - 1]) {
                p -= 1;
            }
            let prev: String = chars[p..k].iter().collect::<String>().to_lowercase();
            let century = word_after(&chars, w).0.to_lowercase().starts_with("siècle");
            let bare_century = century && suffix.is_empty() && matches!(prev.as_str(), "le" | "du" | "au" | "et" | "ou");
            let king = suffix.is_empty() && upper != ['I'] && regnal(&prev, REGNAL);
            let heading = suffix.is_empty() && ROMAN_AFTER.iter().any(|(l, w, _)| *l == Lang::Fr && *w == prev);
            // `vie` is a word and `ixe` the name of the letter (le film classé ixe, but la ixe république, le ixe arrondissement)
            let letter = || prev != "la" && !word_after(&chars, w).0.to_lowercase().starts_with("arrondissement");
            let word = upper == ['V', 'I'] || upper == ['I', 'X'] && suffix == "e" && letter();
            let ordinal = matches!(suffix.as_str(), "e" | "ème") && (century || upper.len() > 1 && !word)
                || suffix == "er" && upper == ['I'] && (matches!(prev.as_str(), "le" | "du" | "au") || regnal(&prev, REGNAL));
            if king || heading || ordinal || bare_century {
                for (o, u) in out[i..e].iter_mut().zip(&upper) {
                    *o = *u;
                }
                if king {
                    out[p] = chars[p].to_uppercase().next().unwrap_or(chars[p]);
                }
                changed = true;
            }
        }
        i = w.max(e);
    }
    changed.then(|| out.into_iter().collect())
}

/// The reading of the Roman numeral `chars[i..e]` (value `v`) and where the rewritten span ends; `None`: left as written.
fn roman_reading(chars: &[char], i: usize, e: usize, v: u32, base: Lang) -> Option<(String, usize)> {
    let len = e - i;
    let after = chars.get(e).copied();
    // French: XXe siècle, Ier, IIIe République
    if base == Lang::Fr {
        for sfx in ["ème", "eme", "ère", "ere", "er", "re", "nde", "nd", "e", "ᵉ"] {
            let sc: Vec<char> = crate::chars::vec(&sfx);
            if chars[e..].starts_with(&sc) && !chars.get(e + sc.len()).is_some_and(|c| c.is_alphanumeric()) {
                let first = matches!(sfx, "er" | "re" | "ère" | "ere");
                if first != (v == 1) && sfx != "e" && sfx != "ᵉ" && sfx != "ème" && sfx != "eme" {
                    return None;
                }
                let s = if v == 1 { if matches!(sfx, "re" | "ère" | "ere") { "1re".to_string() } else { "1er".to_string() } } else { format!("{v}e") };
                return Some((s, e + sc.len()));
            }
        }
    }
    let possessive = base == Lang::En && len > 1 && matches!(after, Some('\'' | '’')) && chars.get(e + 1) == Some(&'s') && !chars.get(e + 2).is_some_and(|c| c.is_alphanumeric()) && {
        let before = word_before(chars, i).to_lowercase();
        regnal(&before, REGNAL) || ROMAN_AFTER.iter().any(|(l, w, _)| *l == Lang::En && *w == before)
    };
    // nothing glued to the numeral: no letter, digit, hyphen or apostrophe after it
    if !possessive && after.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '\'' | '’' | '/' | '&')) {
        return None;
    }
    // an initial (`John V. Smith`): a period and then a capitalized word; German writes ordinals with that period
    let period = after == Some('.');
    let (next, next_at) = word_after(chars, if period { e + 1 } else { e });
    let next_lc = next.to_lowercase();
    let next_adjacent = next_at == e + 1 + usize::from(period);
    // `John V. Smith`: one letter, a period and a capitalized word is an initial; otherwise the period ends the sentence
    let initial = period && len == 1 && next.chars().next().is_some_and(char::is_uppercase);
    // the word directly before, one space away
    let (prev, prev_start) = if i >= 2 && chars[i - 1] == ' ' {
        let mut k = i - 1;
        while k > 0 && (crate::chars::letter(chars[k - 1]) || chars[k - 1] == '-' || crate::text::is_script_mark(chars[k - 1])) {
            k -= 1;
        }
        (chars[k..i - 1].iter().collect::<String>(), k)
    } else {
        (String::new(), i)
    };
    let prev_lc = prev.to_lowercase();
    let prev_cap = prev.chars().next().is_some_and(char::is_uppercase);
    // is the word before the first word of its sentence? (capitalized for that reason only)
    let prev_first = {
        let mut k = prev_start;
        while k > 0 && chars[k - 1] == ' ' {
            k -= 1;
        }
        k == 0 || matches!(chars[k - 1], '.' | '!' | '?' | ':' | ';' | '«' | '"' | '“' | '„' | '(' | '—' | '–')
    };
    let name = prev_cap && regnal(&prev_lc, REGNAL);
    let fem_name = name && regnal(&prev_lc, REGNAL_FEM);
    let kw = ROMAN_AFTER.iter().find(|(l, w, _)| *l == base && *w == prev_lc);
    // a title-like word inside a sentence (`Apollo XI`, `Final Fantasy VII`): two letters or more, never the bare IV
    let generic = len >= 2 && prev_cap && !prev_first && !matches!(chars[i..e].iter().collect::<String>().as_str(), "IV" | "XX" | "XXX");
    // a single letter is a word far more often than a number (the English pronoun, the Italian article `I`,
    // `X fois`): nothing may follow it but the end of the clause, unless the context is a capitalized heading word
    let single = len == 1;
    let clause_end = next.is_empty() || !next_adjacent;
    let lone_i = single && chars[i] == 'I';
    // Kapitel IV: the number of a chapter
    if !initial && prev_lc.len() > 1 && (len > 1 || clause_end) && heading_words(base).contains(&prev_lc.as_str()) {
        return Some((v.to_string(), e));
    }
    match base {
        // George VI: George die sesde; die XIX eeu
        Lang::Af => {
            let ord = format!("{v}{}", if v == 1 || v == 8 || v >= 20 { "ste" } else { "de" });
            if next_adjacent && !period && matches!(next_lc.as_str(), "eeu" | "eeue") {
                Some((ord, e))
            } else if initial || !name || lone_i && !clause_end {
                None
            } else {
                Some((format!("die {ord}"), e))
            }
        }
        Lang::Sv => (next_adjacent && !period && next_lc.starts_with("århundrade")).then(|| (format!("{v}:{}", if matches!(v % 10, 1 | 2) && !matches!(v, 11 | 12) { 'a' } else { 'e' }), e)),
        // τον XIX αιώνα: τον 19ο
        Lang::El => {
            let end = match (next_lc.as_str(), prev_lc.as_str()) {
                ("αιώνας", _) => "ος",
                ("αιώνα" | "αι", "του") => "ου",
                ("αιώνα" | "αι", _) => "ο",
                _ => return None,
            };
            next_adjacent.then(|| (format!("{v}{end}"), e))
        }
        Lang::Hi => (next_adjacent && matches!(next_lc.as_str(), "सदी" | "शताब्दी" | "सदियों")).then(|| {
            let said = match v {
                1 => "पहली".to_string(),
                2 => "दूसरी".into(),
                3 => "तीसरी".into(),
                4 => "चौथी".into(),
                6 => "छठी".into(),
                _ => crate::num::cardinal(v.into(), Lang::Hi).join(" ") + "वीं",
            };
            (said, e)
        }),
        Lang::En if matches!(after, Some('\'' | '’')) => {
            // Elizabeth II's son, World War II's end
            let word = if name && !lone_i { format!("the {}", crate::en_text::ord(v.into())) } else { crate::num::cardinal(v.into(), Lang::En).join(" ") };
            Some((word, e))
        }
        Lang::En => {
            if initial {
                return None;
            }
            if kw.is_some() {
                // `World War I ended`, `Part I`: the heading word is capitalized; `after the war I went` is the pronoun
                // `Mark` is a first name, and only the World Wars are numbered (`the Cold War I worked in`); a war
                // already numbered in words (`the Second World War I was`) is followed by the pronoun
                let heading = prev_cap && !prev_first && prev_lc != "mark" && (prev_lc != "war" || {
                    let head = &chars[..prev_start.saturating_sub(1)];
                    let before: String = head.iter().rev().take_while(|c| c.is_alphabetic()).collect();
                    let head2 = &head[..head.len().saturating_sub(before.chars().count() + 1)];
                    let mut counted: Vec<char> = head2.iter().rev().take_while(|c| c.is_alphanumeric()).copied().collect();
                    counted.reverse();
                    let counted = counted.iter().collect::<String>().to_lowercase();
                    before == "dlroW" && !matches!(counted.as_str(), "first" | "second" | "third" | "1st" | "2nd" | "3rd")
                });
                if lone_i && !(clause_end && prev_lc != "mark" || heading) {
                    return None;
                }
                Some((v.to_string(), e))
            } else if name {
                // `Henry I of England`, `Elizabeth I.`; `I told Mary I would come` is the pronoun
                if lone_i && !(clause_end || next_lc == "of") {
                    return None;
                }
                Some((format!("the {}", en_ord_digits(v)), e))
            } else if generic {
                Some((v.to_string(), e))
            } else {
                None
            }
        }
        Lang::De => {
            if period && next_adjacent && (next_lc.starts_with("jahrhundert") || next_lc == "jh" || next_lc.starts_with("jahrtausend")) {
                return Some((v.to_string(), e));
            }
            if !name {
                return None;
            }
            // case: genitive name (`Ludwigs XIV.`), a preposition before the name, else nominative
            let before_name = word_before(chars, prev_start).to_lowercase();
            let genit = prev_lc.ends_with('s') && !REGNAL.contains(&prev_lc.as_str());
            let dat = matches!(before_name.as_str(), "von" | "mit" | "bei" | "unter" | "nach" | "zu" | "seit" | "vom" | "zum" | "beim");
            let acc = matches!(before_name.as_str(), "für" | "gegen" | "durch" | "ohne" | "um");
            let (art, n_form) = match (fem_name, genit, dat, acc) {
                (true, true, _, _) | (true, _, true, _) => ("der", true),
                (true, _, _, _) => ("die", false),
                (false, true, _, _) => ("des", true),
                (false, _, true, _) => ("dem", true),
                (false, _, _, true) => ("den", true),
                _ => ("der", false),
            };
            // the ordinal period is eaten unless a new sentence follows
            let mut end = e;
            if period {
                let nx = chars[e + 1..].iter().find(|c| !c.is_whitespace());
                if nx.is_some_and(|c| c.is_lowercase() || matches!(c, ',' | ';' | ':' | ')')) {
                    end = e + 1;
                }
            }
            Some((format!("{art} {}", de_ord_word(v, n_form)), end))
        }
        Lang::Fr => {
            if initial {
                return None;
            }
            if single && matches!(next_lc.as_str(), "fois") {
                return None;
            }
            if next_lc.starts_with("siècle") && next_adjacent {
                return Some((format!("{v}e"), e)); // `le XIX siècle`, the ending left out
            }
            if kw.is_some() || name || generic {
                Some((if v == 1 && (name || kw.is_some()) { if fem_name || kw.is_some_and(|k| k.2) { "première".into() } else { "premier".into() } } else { v.to_string() }, e))
            } else {
                None
            }
        }
        Lang::Es | Lang::Pt => {
            if initial {
                return None;
            }
            if single && matches!(next_lc.as_str(), "veces" | "vezes") {
                return None;
            }
            if kw.is_some() || name {
                let fem = fem_name || kw.is_some_and(|k| k.2);
                Some((if v <= 10 { ord_small(base, v, fem, false)? } else { v.to_string() }, e))
            } else if generic {
                Some((v.to_string(), e))
            } else {
                None
            }
        }
        Lang::It => {
            if initial {
                return None;
            }
            let ord = |fem: bool| {
                let w = IT_ORD[v as usize - 1];
                if fem { format!("{}a", &w[..w.len() - 1]) } else { w.to_string() }
            };
            if next_adjacent && matches!(next_lc.as_str(), "secolo" | "sec" | "millennio") {
                Some((ord(false), e))
            } else if lone_i && !(clause_end || matches!(next_lc.as_str(), "di" | "d")) {
                // `il libro I promessi sposi`: the article
                None
            } else if single && next_lc == "volte" {
                None
            } else if kw.is_some() || name {
                Some((ord(fem_name || kw.is_some_and(|k| k.2)), e))
            } else if generic {
                Some((v.to_string(), e))
            } else {
                None
            }
        }
        Lang::Ru => {
            // before a form of век / столетие: the ordinal in that case
            let sfx = if period || !next_adjacent {
                None
            } else {
                match next_lc.as_str() {
                    "век" => Some("й"),
                    "века" | "столетия" | "тысячелетия" => Some("го"),
                    "веке" | "столетии" | "тысячелетии" => Some("м"),
                    "веку" | "столетию" => Some("му"),
                    "веком" | "столетием" => Some("ым"),
                    "веков" | "вв" | "столетий" => Some("х"),
                    "столетие" | "тысячелетие" => Some("ое"),
                    _ => None,
                }
            };
            if let Some(sfx) = sfx {
                return suffix_ordinal(Lang::Ru, v, sfx).map(|w| (w, e));
            }
            if initial || !name {
                return None;
            }
            // after a monarch's name: the case of the name
            let sfx = if fem_name {
                if prev_lc.ends_with(['а', 'я']) { "ая" } else { return None }
            } else if prev_lc.ends_with(['а', 'я']) {
                "го"
            } else if prev_lc.ends_with(['у', 'ю']) {
                "му"
            } else if prev_lc.ends_with("ом") || prev_lc.ends_with("ем") {
                "ым"
            } else if prev_lc.ends_with('е') {
                "м"
            } else {
                "й"
            };
            suffix_ordinal(Lang::Ru, v, sfx).map(|w| (w, e))
        }
        Lang::Pl => {
            if period || !next_adjacent {
                return None;
            }
            let before = word_before(chars, i).to_lowercase();
            let case = match next_lc.as_str() {
                "wiek" => 0,
                "wieku" if matches!(before.as_str(), "w" | "we" | "o" | "po" | "na" | "przy") => 2,
                "wieku" => 1,
                "wiekiem" => 2,
                _ => return None,
            };
            pl_ordinal(v, case).map(|w| (w, e))
        }
        _ => None,
    }
}

// ----- scanning ----------------------------------------------------------------

/// The possessive ordinal of a Hungarian day of the month and its long-vowel stem: (elseje, elsejé),
/// (harmadika, harmadiká), (tizenötödike, tizenötödiké).
fn hu_day(v: u32) -> Option<(String, String)> {
    if v == 1 {
        return Some(("elseje".to_string(), "elsejé".to_string()));
    }
    let ord = crate::hu::ordinal(v as u128)?.pop()?;
    let stem = ord.strip_suffix("dik")?;
    let back = stem.chars().rev().find(|c| "aáoóuúeéiíöőüű".contains(*c)).is_some_and(|c| "aáoóuú".contains(c));
    Some((format!("{ord}{}", if back { 'a' } else { 'e' }), format!("{ord}{}", if back { 'á' } else { 'é' })))
}

/// Hungarian day of the month after a month name: the ordinal with the possessive -a/-e (elseje, másodika,
/// tizenötödike) and the case endings written after a hyphen on its long-vowel stem (-n, -ig, -tól/-től, -i).
/// `e1` is the index after the digits; returns the words and the index after what they replace.
fn hu_month_day(v: u32, chars: &[char], e1: usize) -> Option<(String, usize)> {
    let (poss, long) = hu_day(v)?;
    let back = long.ends_with('á');
    match chars.get(e1) {
        Some('.') => {
            // `március 15. nemzeti ünnep`: the dot is the ordinal's; before a capital, a digit or the end it also ends the sentence
            let mut k = e1 + 1;
            while k < chars.len() && chars[k] == ' ' {
                k += 1;
            }
            let inner = chars.get(k).is_some_and(|c| c.is_lowercase() || matches!(c, ',' | ';' | ')'));
            Some((poss, if inner { e1 + 1 } else { e1 }))
        }
        Some('-' | '\u{2011}') => {
            let mut k = e1 + 1;
            while k < chars.len() && crate::chars::letter(chars[k]) {
                k += 1;
            }
            let sfx: String = chars[e1 + 1..k].iter().collect::<String>().to_lowercase();
            let core = sfx.strip_prefix('j').unwrap_or(&sfx);
            let core = core.strip_prefix(['á', 'é']).unwrap_or(core);
            let w = match core {
                "a" | "e" => poss,
                "n" => format!("{long}n"),
                "ig" => format!("{long}ig"),
                "tól" | "től" => format!("{long}{}", if back { "tól" } else { "től" }),
                "i" | "ai" | "ei" => format!("{poss}i"),
                _ => return None,
            };
            Some((w, k))
        }
        // no ordinal dot (`2010 április 1` from a numeric date): the day is still the possessive ordinal
        Some(c) if c.is_alphanumeric() => None,
        _ => {
            let mut k = e1;
            while k < chars.len() && chars[k] == ' ' {
                k += 1;
            }
            // `január 31 napos`, `december 24 órás`: a bare number before a word is a count, not the day;
            // `június 12 000 forint`: a group of three digits after a space continues the number
            let three = k > e1 && k + 3 <= chars.len() && chars[k..k + 3].iter().all(|c| c.is_ascii_digit())
                && !chars.get(k + 3).is_some_and(|c| c.is_ascii_digit());
            if chars.get(k).is_some_and(|c| c.is_alphabetic()) || three {
                return None;
            }
            Some((poss, e1))
        }
    }
}

fn word_before(chars: &[char], i: usize) -> String {
    let mut k = i;
    while k > 0 && matches!(chars[k - 1], ' ' | '.') {
        k -= 1;
    }
    let e = k;
    while k > 0 && crate::chars::letter(chars[k - 1]) {
        k -= 1;
    }
    chars[k..e].iter().collect::<String>().to_lowercase()
}

fn word_after(chars: &[char], i: usize) -> (String, usize) {
    let mut k = i.min(chars.len());
    while k < chars.len() && chars[k] == ' ' {
        k += 1;
    }
    let s = k;
    while k < chars.len() && crate::chars::letter(chars[k]) {
        k += 1;
    }
    (chars[s..k].iter().collect(), s)
}

fn digits_at(chars: &[char], i: usize) -> usize {
    let mut e = i;
    while e < chars.len() && is_digit(chars[e]) {
        e += 1;
    }
    e
}

/// Native digits in front of a unit in Latin letters (`၅ km`, `५ kg`) as ASCII digits, which the unit pass looks for.
fn native_before_unit(text: &str, base: Lang) -> Option<String> {
    if text.is_ascii() || crate::units::lang(base).is_none() {
        return None;
    }
    if !crate::chars::has_native_digit(text) {
        return None;
    }
    let mut c: Vec<char> = crate::chars::vec(text);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let s = i;
        while i < c.len() && (crate::native_digit(c[i]).is_some() || i > s && matches!(c[i], '.' | ',') && c.get(i + 1).is_some_and(|&d| crate::native_digit(d).is_some())) {
            i += 1;
        }
        if i == s {
            i += 1;
            continue;
        }
        let u = i + usize::from(matches!(c.get(i), Some(' ' | '\u{A0}' | '\u{202F}')));
        if c.get(u).is_some_and(|&x| x.is_ascii_alphabetic() || matches!(x, '°' | 'µ' | 'μ')) {
            for x in &mut c[s..i] {
                *x = crate::native_digit(*x).unwrap_or(*x);
            }
            changed = true;
        }
    }
    changed.then(|| c.into_iter().collect())
}

fn numeric_pass(text: &str, lang: Lang) -> Option<String> {
    let native = native_before_unit(text, lang.base());
    let text = native.as_deref().unwrap_or(text);
    if !crate::chars::has_digit(text) {
        return None;
    }
    let base = lang.base();
    let chars: Vec<char> = crate::chars::vec(&text);
    let n = chars.len();
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0usize, false);
    let date_lang = MON_NOM.iter().any(|(l, _)| *l == base);
    while i < n {
        let c = chars[i];
        // `2×3`, `2 × 3`, `5x10 cm`, `1920x1080`: the sign between two numbers is the language's word for it
        let times = crate::units::lang(base).map_or("", |u| u.times);
        if !times.is_empty() && matches!(c, '×' | 'x' | 'X') && i > 0 {
            let glued = is_digit(chars[i - 1]) && chars.get(i + 1).is_some_and(|d| is_digit(*d));
            let spaced = c == '×' && chars[i - 1] == ' ' && i >= 2 && is_digit(chars[i - 2]) && chars.get(i + 1) == Some(&' ') && chars.get(i + 2).is_some_and(|d| is_digit(*d));
            // `0x10` is a hexadecimal number
            let hex = c != '×' && i >= 1 && chars[i - 1] == '0' && (i == 1 || !is_digit(chars[i - 2]));
            if (glued || spaced) && !hex {
                if glued {
                    out.push(' ');
                }
                // English reads the letter as a size (`4x4`, `1920x1080`: by) and the sign as a product
                out.push_str(if base == Lang::En && c != '×' { "by" } else { times });
                if glued {
                    out.push(' ');
                }
                i += 1;
                changed = true;
                continue;
            }
        }
        let after_times = !times.is_empty() && i >= 2 && matches!(chars[i - 1], '×' | 'x' | 'X') && is_digit(chars[i - 2]);
        let starts = is_digit(c) && (i == 0 || after_times || !(crate::chars::letter_or_number(chars[i - 1]) || matches!(chars[i - 1], '.' | ',' | ':' | '/' | '°')));
        if !starts {
            out.push(c);
            i += 1;
            continue;
        }
        let e1 = digits_at(&chars, i);
        let d1: String = chars[i..e1].iter().collect();
        // a span of years (`1939–1945`, `1939-1945`, `1939 – 1945`): the language's word for "to" between them
        // (languages whose plain "to" word is what a reader says between two years; the others inflect or rephrase)
        let year_span = matches!(
            base,
            Lang::En | Lang::De | Lang::Da | Lang::Nb | Lang::Sv | Lang::Nl | Lang::Fr | Lang::Es | Lang::Pt | Lang::Pl | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Et | Lang::Id | Lang::Vi
                | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Bg | Lang::Mk
        );
        if year_span && e1 - i == 4 && !(i > 0 && matches!(chars[i - 1], '-' | '–' | '—')) && range_before_unit(&chars, e1, base).is_none() {
            let rw = crate::units::lang(base).map_or("", |u| u.range);
            let s2 = match (chars.get(e1), chars.get(e1 + 1), chars.get(e1 + 2)) {
                (Some('-' | '–' | '—'), Some(d), _) if is_digit(*d) => Some(e1 + 1),
                (Some(' '), Some('–' | '—'), Some(' ')) if chars.get(e1 + 3).is_some_and(|d| is_digit(*d)) => Some(e1 + 3),
                _ => None,
            };
            if let Some(s2) = s2.filter(|_| !rw.is_empty()) {
                let e2 = digits_at(&chars, s2);
                let d2: String = chars[s2..e2].iter().collect();
                let (y1, y2) = (d1.parse::<u32>().unwrap_or(0), d2.parse::<u32>().unwrap_or(0));
                // nothing joined to the second year: no further group (a phone number), no decimals, no letters
                let free = !chars.get(e2).is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '–' | '—' | '/' | ':'))
                    && !(matches!(chars.get(e2), Some('.' | ',')) && chars.get(e2 + 1).is_some_and(|c| is_digit(*c)));
                if e2 - s2 == 4 && (1000..=2099).contains(&y1) && y1 < y2 && y2 <= 2099 && free {
                    out.push_str(&d1);
                    out.push(' ');
                    out.push_str(rw);
                    out.push(' ');
                    out.push_str(&d2);
                    i = e2;
                    changed = true;
                    continue;
                }
            }
        }
        // ISO date yyyy-mm-dd
        if e1 - i == 4 && chars.get(e1) == Some(&'-') && !(i > 0 && chars[i - 1] == '-') {
            let e2 = digits_at(&chars, e1 + 1);
            let e3 = if chars.get(e2) == Some(&'-') { digits_at(&chars, e2 + 1) } else { e2 };
            let tail_ok = !chars.get(e3).is_some_and(|c| c.is_alphanumeric() || (matches!(c, '-' | '/' | ':') && chars.get(e3 + 1).is_some_and(|d| is_digit(*d))));
            if e2 == e1 + 3 && e3 == e2 + 3 && tail_ok {
                let (m, d): (u32, u32) = (chars[e1 + 1..e2].iter().collect::<String>().parse().ok()?, chars[e2 + 1..e3].iter().collect::<String>().parse().ok()?);
                if (1..=12).contains(&m) && (1..=31).contains(&d) && d1.parse::<u32>().is_ok_and(|y| (1000..=2100).contains(&y)) {
                    // languages whose own engine reads dates get the date in the shape that engine knows
                    let t = match base {
                        Lang::De => Some(format!("{d}.{m}.{d1}")),
                        Lang::Es | Lang::It | Lang::Pt | Lang::Fr => Some(format!("{d}/{m}/{d1}")),
                        Lang::En => Some(format!("{} {d}, {d1}", crate::en_text::MONTHS[m as usize - 1])),
                        _ => date_text(base, d, m, &d1),
                    };
                    if let Some(t) = t {
                        out.push_str(&t);
                        i = e3;
                        changed = true;
                        continue;
                    }
                }
            }
        }
        // numeric date d.m.yyyy
        if date_lang && e1 - i <= 2 && matches!(chars.get(e1), Some('.' | '/' | '-')) {
            let sep = chars[e1];
            let e2 = digits_at(&chars, e1 + 1);
            if e2 > e1 + 1 && e2 - (e1 + 1) <= 2 && chars.get(e2) == Some(&sep) {
                let e3 = digits_at(&chars, e2 + 1);
                let tail_ok = !chars.get(e3).is_some_and(|c| c.is_alphanumeric() || (matches!(c, '.' | ',' | '/' | '-') && chars.get(e3 + 1).is_some_and(|d| is_digit(*d))));
                if e3 - (e2 + 1) == 4 && tail_ok {
                    let m: String = chars[e1 + 1..e2].iter().collect();
                    let y: String = chars[e2 + 1..e3].iter().collect();
                    if let Some(t) = date_text(base, d1.parse().ok()?, m.parse().ok()?, &y) {
                        out.push_str(&t);
                        i = e3;
                        changed = true;
                        continue;
                    }
                }
            }
        }
        // German `3.10.` (day.month.) after a date preposition
        if base == Lang::De && e1 - i <= 2 && chars.get(e1) == Some(&'.') {
            let e2 = digits_at(&chars, e1 + 1);
            if e2 > e1 + 1 && e2 - (e1 + 1) <= 2 && chars.get(e2) == Some(&'.') && !chars.get(e2 + 1).is_some_and(|c| c.is_alphanumeric()) {
                let (d, m): (u32, u32) = (d1.parse().ok()?, chars[e1 + 1..e2].iter().collect::<String>().parse().ok()?);
                if (1..=31).contains(&d) && (1..=12).contains(&m) && matches!(word_before(&chars, i).as_str(), "am" | "vom" | "zum" | "bis" | "ab" | "seit" | "den" | "dem" | "vor" | "nach" | "ins") {
                    out.push_str(&format!("{} {}", de_ord_word(d, true), month_name(Lang::De, m).unwrap_or("")));
                    i = e2 + 1;
                    changed = true;
                    continue;
                }
            }
        }
        // clock time 14h30 (fr, pt)
        if matches!(base, Lang::Fr | Lang::Pt) && e1 - i <= 2 && chars.get(e1) == Some(&'h') {
            let e2 = digits_at(&chars, e1 + 1);
            let (h, mm): (u32, Option<u32>) = (d1.parse().ok()?, if e2 == e1 + 3 { chars[e1 + 1..e2].iter().collect::<String>().parse().ok() } else { None });
            if h <= 24 && (e2 == e1 + 1 || (e2 == e1 + 3 && mm.is_some_and(|m| m < 60))) && !chars.get(e2).is_some_and(|c| c.is_alphanumeric()) {
                let hw = match (base, h) {
                    (Lang::Fr, 1) => "heure",
                    (Lang::Fr, _) => "heures",
                    (_, 1) => "hora",
                    _ => "horas",
                };
                out.push_str(&format!("{h} {hw}"));
                if let Some(m) = mm.filter(|m| *m != 0) {
                    out.push_str(&if base == Lang::Pt { format!(" e {m}") } else { format!(" {m}") });
                }
                i = e2;
                changed = true;
                continue;
            }
        }
        // clock time H.MM / H:MM
        if matches!(base, Lang::Nl | Lang::Sv | Lang::Da | Lang::Nb | Lang::Cs | Lang::Id | Lang::Pl | Lang::Hu) && e1 - i <= 2 {
            let sep = chars.get(e1).copied();
            let dot_lang = matches!(base, Lang::Nl | Lang::Sv | Lang::Da | Lang::Nb | Lang::Cs | Lang::Id | Lang::Pl);
            if (sep == Some(':') && base == Lang::Hu) || (sep == Some('.') && dot_lang) {
                let e2 = digits_at(&chars, e1 + 1);
                if e2 == e1 + 3 && !chars.get(e2).is_some_and(|c| c.is_alphanumeric() || matches!(c, ':' | '/' | '%') || (*c == ',' && chars.get(e2 + 1).is_some_and(|d| is_digit(*d))) || (*c == '.' && chars.get(e2 + 1).is_some_and(|d| is_digit(*d)))) {
                    let (h, m): (u32, u32) = (d1.parse().ok()?, chars[e1 + 1..e2].iter().collect::<String>().parse().ok()?);
                    let pw = word_before(&chars, i);
                    let (aw, apos) = word_after(&chars, e2);
                    let ctx = match base {
                        // a time word next to it (`om 12.50`, `12.50 uur`, `kl.`), never an amount: `voor 12.50 euro`
                        Lang::Nl => (matches!(pw.as_str(), "om" | "kl" | "klokke") || aw == "uur")
                            && !matches!(aw.as_str(), "euro" | "euros" | "dollar" | "procent" | "cent" | "gulden" | "pond" | "km" | "kilometer" | "kg" | "kilo" | "liter" | "meter" | "gram" | "miljoen" | "miljard"),
                        Lang::Sv => matches!(pw.as_str(), "kl" | "klockan"),
                        Lang::Da => matches!(pw.as_str(), "kl" | "klokken"),
                        Lang::Nb => matches!(pw.as_str(), "kl" | "klokka" | "klokken"),
                        Lang::Cs => matches!(pw.as_str(), "v" | "ve" | "od" | "do" | "kolem") || matches!(aw.as_str(), "hod" | "hodin"),
                        Lang::Id => matches!(pw.as_str(), "pukul" | "jam"),
                        Lang::Pl => matches!(pw.as_str(), "godz" | "godzina" | "godzinie" | "godziny") || (matches!(pw.as_str(), "o" | "od" | "do") && h >= 6),
                        // hu: with -kor or the word óra (a score `21:19` is two numbers)
                        Lang::Hu => {
                            chars[e2..].starts_with(&['-', 'k', 'o', 'r']) || aw.starts_with("óra") || pw.starts_with("óra") || pw == "kb"
                        }
                        _ => false,
                    };
                    if h < 24 && m < 60 && ctx {
                        match base {
                            Lang::Nl => {
                                out.push_str(&format!("{h} uur"));
                                if m != 0 {
                                    out.push_str(&format!(" {m}"));
                                }
                                i = if aw == "uur" { apos + 3 } else { e2 };
                            }
                            Lang::Hu => {
                                out.push_str(&format!("{h} óra"));
                                if m != 0 {
                                    out.push_str(&format!(" {m} perc"));
                                }
                                i = if aw == "óra" { apos + aw.len() } else { e2 };
                            }
                            _ => {
                                if m == 0 { out.push_str(&h.to_string()) } else { out.push_str(&format!("{h} {m}")) }
                                i = e2;
                            }
                        }
                        changed = true;
                        continue;
                    }
                }
            }
        }
        // number with a decimal part / thousands: the number token for the unit check
        let mut e = e1;
        if matches!(chars.get(e), Some('.' | ',')) && chars.get(e + 1).is_some_and(|c| is_digit(*c)) {
            e = digits_at(&chars, e + 1);
        }
        let num: String = chars[i..e].iter().collect();
        // ru / uk: a number with an ordinal ending after a hyphen (`1990-х`, `3-го`, `5-я`, uk `2-га`, `1990-ті`)
        if matches!(base, Lang::Ru | Lang::Uk) && e == e1 && e1 - i <= 4 && matches!(chars.get(e1), Some('-' | '\u{2011}')) {
            let mut k = e1 + 1;
            while k < n && k - (e1 + 1) < 3 && ('а'..='я').contains(&chars[k]) || k < n && k - (e1 + 1) < 3 && matches!(chars[k], 'і' | 'є' | 'ї') {
                k += 1;
            }
            let sfx: String = chars[e1 + 1..k].iter().collect();
            if !sfx.is_empty() && !chars.get(k).is_some_and(|c| c.is_alphanumeric() || *c == '-') {
                if let Some(w) = d1.parse().ok().and_then(|v| suffix_ordinal(base, v, &sfx)) {
                    out.push_str(&w);
                    i = k;
                    changed = true;
                    continue;
                }
            }
        }
        // hu: the day after a month name is a possessive ordinal (`április 1.` -> április elseje, `március 15-én` ->
        // március tizenötödikén, `május 3-ig` -> május harmadikáig). The ordinal dot is dropped only inside a sentence.
        // (`15-én`, `3-án` are days without a month too)
        let day = || matches!(chars[e1..].iter().take_while(|c| **c == '-' || c.is_alphabetic()).collect::<String>().as_str(), "-án" | "-én" | "-ától" | "-étől" | "-áig" | "-éig");
        if base == Lang::Hu && e == e1 && e1 - i <= 2 && (day() || MON_NOM.iter().any(|(l, t)| *l == Lang::Hu && t.contains(&word_before(&chars, i).as_str()))) {
            if let Some((w, end)) = d1.parse::<u32>().ok().filter(|v| (1..=31).contains(v)).and_then(|v| hu_month_day(v, &chars, e1)) {
                out.push_str(&w);
                i = end;
                changed = true;
                continue;
            }
        }
        // ordinals
        // es, pt, it: 1.000º, 1000º too; fr 1000e
        let grouped = matches!(base, Lang::Es | Lang::Pt | Lang::It) && e == e1 + 4 && chars[e1] == '.' && chars[i] != '0' && e1 - i <= 3;
        let nn: Option<u32> = if grouped { num.replace('.', "").parse().ok() } else if e == e1 { d1.parse().ok() } else { None };
        let long = grouped || matches!(base, Lang::Es | Lang::Pt | Lang::It | Lang::Fr) && e1 - i == 4;
        if let Some(v) = nn.filter(|_| e1 - i <= 3 || long) {
            let e1 = if grouped { e } else { e1 };
            let rest = &chars[e1..];
            let sfx = |s: &str| rest.starts_with(&s.chars().collect::<Vec<_>>()) && !rest.get(s.chars().count()).is_some_and(|c| c.is_alphanumeric());
            let mut rep: Option<(String, usize)> = None;
            match base {
                Lang::Fr => {
                    for (s, f) in [("er", false), ("re", true), ("ère", true), ("ers", false), ("e", false), ("ème", false), ("è", false), ("eme", false)] {
                        if sfx(s) {
                            let w = if v == 1 || (s == "e" && v == 1) { fr_ordinal(1, f) } else { fr_ordinal(v, f) };
                            if v != 1 && matches!(s, "er" | "re" | "ère" | "ers") {
                                continue;
                            }
                            rep = w.map(|w| (w, e1 + s.chars().count()));
                            break;
                        }
                    }
                }
                Lang::Nl | Lang::Af => {
                    for s in ["ste", "de", "e"] {
                        if sfx(s) {
                            // 1e, 2e, 19e, 20e, 69e (Nederlandse Taalunie, quoted in nl.wikipedia.org Rangtelwoord)
                            let ok = base == Lang::Af || match s { "ste" => v >= 8, "de" => v >= 3, _ => true };
                            if ok {
                                rep = if base == Lang::Af { af_ordinal(v) } else { nl_ordinal(v) }.map(|w| (w, e1 + s.len()));
                                break;
                            }
                        }
                    }
                }
                Lang::Sv if rest.first() == Some(&':') => {
                    for s in [":a", ":e", ":de", ":te"] {
                        if sfx(s) {
                            // 21:a tjugoförsta, 30:e trettionde
                            let tens = |n: u32| crate::num::cardinal(n as u128, Lang::Sv).concat();
                            rep = ord_small(Lang::Sv, v, false, false)
                                .or_else(|| match v {
                                    21..=99 if v % 10 == 0 => Some(format!("{}nde", tens(v))),
                                    21..=99 => ord_small(Lang::Sv, v % 10, false, false).map(|w| format!("{}{w}", tens(v - v % 10))),
                                    100 => Some("hundrade".into()),
                                    _ => None,
                                })
                                .map(|w| (w, e1 + s.len()));
                            break;
                        }
                    }
                }
                Lang::Es | Lang::Pt | Lang::It => {
                    let sfxs: &[(&str, bool, bool)] = match base {
                        Lang::Es => &[(".º", false, true), (".er", false, true), (".ª", true, false), (".ᵃ", true, false), (".o", false, true), (".a", true, false), ("º", false, true), ("ª", true, false)],
                        Lang::Pt => &[("º", false, false), ("ª", true, false), (".º", false, false), (".ª", true, false)],
                        _ => &[("°", false, false), ("º", false, false), ("ª", true, false)],
                    };
                    // a 38 º: the sign is not read
                    if rest.starts_with(&[' ', 'º']) && !rest.get(2).is_some_and(|c| c.is_alphanumeric()) {
                        rep = Some((chars[i..e1].iter().collect(), e1 + 2));
                    }
                    for (s, f, ap) in sfxs {
                        let degree_unit = *s == "°" && rest.get(1).is_some_and(|c| matches!(c, 'C' | 'F' | ' ')) && rest.get(2).is_some_and(|c| matches!(c, 'C' | 'F'));
                        // a bare `°` is a degree unless a month or an ordinal noun follows (`1° maggio`, `3° piano`)
                        let bare_degree = base == Lang::It && *s == "°" && sfx(s) && {
                            let (w, _) = word_after(&chars, e1 + 1);
                            let w = w.to_lowercase();
                            !ordinal_noun(Lang::It, &w)
                        };
                        if !degree_unit && !bare_degree && sfx(s) && !(*s == "°" && rest.get(1).is_some_and(|c| matches!(c, 'C' | 'F'))) {
                            // apocope (tercer) only before a masculine noun; at a clause end it is `tercero`
                            let ap = (*ap || *s == ".er") && !(base == Lang::Es && {
                                let w = word_after(&chars, e1 + s.chars().count()).0.to_lowercase();
                                w.is_empty() || matches!(w.as_str(), "de" | "del" | "en" | "y" | "e" | "o" | "u" | "a" | "al" | "el" | "la" | "los" | "las" | "que" | "con" | "por" | "para" | "sin" | "es" | "fue")
                            });
                            if *s == "º" && !bare_ordinal(base, &chars, i, e1) {
                                // Tengo 38º: the sign is not read
                                rep = Some((chars[i..e1].iter().collect(), e1 + 1));
                                break;
                            }
                            rep = ord_small(base, v, *f, ap).or_else(|| ord_large(base, v, *f, ap)).map(|w| (w, e1 + s.chars().count()));
                            break;
                        }
                    }
                }
                Lang::De | Lang::Tr | Lang::Da | Lang::Nb | Lang::Hu if rest.first() == Some(&'.') && rest.get(1) == Some(&' ') => {
                    let (w, _) = word_after(&chars, e1 + 1);
                    let pw = word_before(&chars, i);
                    if !w.is_empty() {
                        match base {
                            Lang::De => {
                                let dat = matches!(pw.as_str(), "im" | "am" | "vom" | "zum" | "zur" | "beim" | "dem" | "den" | "einem" | "einer" | "des" | "eines");
                                let nom = matches!(pw.as_str(), "die" | "der" | "das" | "ein" | "eine");
                                let upper = w.chars().next().is_some_and(char::is_uppercase);
                                let is_mon = is_month(Lang::De, &w.to_lowercase());
                                // a sentence-starting pronoun/conjunction after `5.` means the period is a stop (`die 5. Das ist`)
                                let sentence_start = upper && matches!(w.as_str(), "Das" | "Die" | "Der" | "Es" | "Er" | "Sie" | "Wir" | "Ich" | "Dann" | "Und" | "Aber" | "Ihr" | "Du" | "Man" | "Wenn" | "Doch" | "Also");
                                if !is_mon && !sentence_start && v <= 100 && (dat || nom) && (upper || w.chars().next().is_some_and(char::is_lowercase)) {
                                    rep = Some((de_ord_word(v, dat), e1 + 1));
                                }
                            }
                            Lang::Tr if v <= 100 && w.chars().next().is_some_and(char::is_lowercase) && !matches!(w.as_str(), "sonra" | "ve" | "ama") => rep = tr_ordinal(v).map(|w| (w, e1 + 1)),
                            Lang::Da if v <= 100 && w.chars().next().is_some_and(char::is_lowercase) && !is_month(Lang::Da, &w) => {
                                rep = da_ordinal(v).map(|w| (w, e1 + 1))
                            }
                            // 17. mai, 1. januar, 3. plass
                            Lang::Nb if v <= 100 && w.chars().next().is_some_and(char::is_lowercase) => rep = crate::nb::ordinal(v).map(|w| (w, e1 + 1)),
                            Lang::Hu if e1 - i == 4 || v > 31 => {
                                // `2020. május`: the year's period is not a stop
                                if MON_NOM.iter().any(|(l, t)| *l == Lang::Hu && t.contains(&w.as_str())) {
                                    rep = Some((d1.clone(), e1 + 1));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            if let Some((w, end)) = rep {
                out.push_str(&w);
                i = end;
                changed = true;
                continue;
            }
        }
        // hungarian 4-digit year followed by `. month` (e1-i == 4 handled above only when v fits u32 and len<=3): 
        if base == Lang::Hu && e1 - i == 4 && chars.get(e1) == Some(&'.') && chars.get(e1 + 1) == Some(&' ') {
            let (w, _) = word_after(&chars, e1 + 1);
            if MON_NOM.iter().any(|(l, t)| *l == Lang::Hu && t.contains(&w.as_str())) {
                out.push_str(&d1);
                i = e1 + 1;
                changed = true;
                continue;
            }
        }
        // units
        if crate::units::lang(base).is_some() {
            // `5–10 km`: the dash of a range in front of a unit is the language's range word
            if !(i > 0 && matches!(chars[i - 1], '-' | '–' | '—')) {
                if let Some(s2) = range_before_unit(&chars, e, base) {
                    // unit first: `5–10 km` -> `kilomita 5 hadi 10`
                    if crate::units::unit_first(base) {
                        let mut e2 = digits_at(&chars, s2);
                        if matches!(chars.get(e2), Some('.' | ',')) && chars.get(e2 + 1).is_some_and(|c| is_digit(*c)) {
                            e2 = digits_at(&chars, e2 + 1);
                        }
                        let num2: String = chars[s2..e2].iter().collect();
                        if let Some((w, end)) = unit_after(&chars, e2, base, &num2, s2) {
                            let rw = crate::units::lang(base).map_or("", |u| u.range);
                            out.push_str(&format!("{w} {num} {rw} {num2}"));
                            i = end;
                            changed = true;
                            continue;
                        }
                    }
                    out.push_str(&num);
                    // a range word written with a leading hyphen is a suffix on the first number (ko `-에서`)
                    let rw = crate::units::lang(base).map_or("", |u| u.range);
                    match rw.strip_prefix('-') {
                        Some(sfx) => out.push_str(sfx),
                        None => {
                            out.push(' ');
                            out.push_str(rw);
                        }
                    }
                    out.push(' ');
                    i = s2;
                    changed = true;
                    continue;
                }
            }
            if let Some((w, end)) = unit_after(&chars, e, base, &num, i) {
                // Russian `г.` after a year is `года` (abbreviation pass), not the gram
                // Russian `г` after a four-digit year is `год` (with a period: the abbreviation pass), never the gram
                let year_g = base == Lang::Ru && matches!(w.as_str(), "грамм" | "грамма" | "граммов") && e - i == 4 && num.parse::<u32>().is_ok_and(|y| (1000..=2100).contains(&y));
                if !year_g {
                    // unit first; not after the last group of a number written with spaces (`5 000 km`: left as it was)
                    let spaced_tail = i >= 2 && chars[i - 1] == ' ' && is_digit(chars[i - 2]);
                    if crate::units::unit_first(base) && spaced_tail {
                        out.push_str(&num);
                        i = e;
                        continue;
                    }
                    if crate::units::unit_first(base) && !w.contains("{}") {
                        // a sign stays with the number: `-5 km` -> `kilomita -5`
                        let sign = out.chars().last().filter(|c| matches!(c, '-' | '\u{2212}' | '+'));
                        if sign.is_some() {
                            out.pop();
                        }
                        out.push_str(&w);
                        out.push(' ');
                        out.extend(sign);
                        out.push_str(&num);
                    } else if let Some(phrase) = w.strip_prefix('*') {
                        // the form carries its own word for "one" (`*eine Stunde`); after any other number that
                        // picks this form (`1,5 heure`) only the noun is kept
                        if num == "1" {
                            // `-1 °C`: the sign is read here, since the minus pass looks for a digit after it
                            let signed = i >= 1 && matches!(chars[i - 1], '-' | '\u{2212}') && out.ends_with(['-', '\u{2212}']);
                            let minus = if signed {
                                let w0 = i.saturating_sub(8);
                                let window: String = chars[w0..=i].iter().collect();
                                crate::text::minus_word(lang).filter(|_| crate::text::spell_minus(&window, lang) != window)
                            } else {
                                None
                            };
                            if let Some(m) = minus {
                                out.pop();
                                out.push_str(m);
                                out.push(' ');
                            }
                            out.push_str(phrase);
                        } else {
                            out.push_str(&num);
                            out.push(' ');
                            out.push_str(phrase.split_once([' ', '\'']).map_or(phrase, |p| p.1));
                        }
                    } else if w.contains("{}") {
                        out.push_str(&w.replace("{}", &num));
                    } else {
                        // not the last group of `5 000 km`, nor after a sign that is read with the digits
                        let bare = !spaced_tail && !(i >= 1 && matches!(chars[i - 1], '-' | '\u{2212}' | '+'));
                        let words = base.rule_file().filter(|_| bare).and_then(|r| r.rules().counted(ungrouped(&num, base).as_deref().unwrap_or(&num)));
                        out.push_str(words.as_deref().unwrap_or(&num));
                        out.push(' ');
                        out.push_str(&w);
                    }
                    i = end;
                    changed = true;
                    continue;
                }
            }
        }
        out.push_str(&num);
        i = e;
    }
    changed.then_some(out)
}

/// Abbreviations written without a period, matched as whole tokens in the spelling given (da `fx`, et `nt`,
/// vi `UBND`). A key that ends in a period is a title: it takes its period with it before a name (vi `TS. Lan`).
fn bare_abbrev(lang: Lang, tok: &str) -> Option<&'static str> {
    let table: &[(&str, &str)] = match lang {
        Lang::Da => &[
            ("fx", "for eksempel"), ("osv", "og så videre"), ("dvs", "det vil sige"), ("etc", "et cetera"), ("vedr", "vedrørende"), ("iflg", "ifølge"),
            ("inkl", "inklusive"), ("ekskl", "eksklusive"), ("pga", "på grund af"), ("mht", "med hensyn til"), ("vha", "ved hjælp af"), ("iht", "i henhold til"),
            ("ifm", "i forbindelse med"), ("ift", "i forhold til"), ("hhv", "henholdsvis"), ("mfl", "med flere"),
        ],
        Lang::Sv => &[
            ("dr", "doktor"), ("jfr", "jämför"), ("osv", "och så vidare"), ("inkl", "inklusive"), ("exkl", "exklusive"), ("omkr", "omkring"), ("mfl", "med flera"), ("pga", "på grund av"),
        ],
        Lang::Cs | Lang::Sk => &[("cca", "cirka")],
        Lang::Ro => &[("cca", "circa")],
        Lang::Hu => &[("mrd", "milliárd")],
        // the first and last letters with a hyphen (GOST R 7.0.12), whole tokens only
        Lang::Ru => &[
            ("д-р", "доктор"), ("д-ра", "доктора"), ("д-ру", "доктору"), ("г-н", "господин"), ("г-на", "господина"), ("г-ну", "господину"),
            ("г-жа", "госпожа"), ("г-жи", "госпожи"), ("г-же", "госпоже"), ("г-жу", "госпожу"), ("г-да", "господа"), ("р-н", "район"), ("р-на", "района"),
            ("р-не", "районе"), ("б-р", "бульвар"), ("пр-т", "проспект"), ("пр-та", "проспекта"), ("пр-ту", "проспекту"), ("пр-те", "проспекте"), ("ин-т", "институт"), ("ун-т", "университет"), ("з-д", "завод"),
            ("кол-во", "количество"), ("изд-во", "издательство"), ("об-во", "общество"),
        ],
        Lang::Uk => &[("д-р", "доктор"), ("р-н", "район"), ("б-р", "бульвар"), ("пр-т", "проспект"), ("ін-т", "інститут"), ("ун-т", "університет")],
        Lang::Be => &[("д-р", "доктар"), ("р-н", "раён"), ("ін-т", "інстытут"), ("ун-т", "універсітэт")],
        Lang::Mn => &[("д-р", "доктор"), ("н-р", "нөхөр")],
        Lang::Eo => &[
            ("d-ro", "doktoro"), ("d-rino", "doktorino"), ("s-ro", "sinjoro"), ("s-ino", "sinjorino"), ("f-ino", "fraŭlino"), ("n-ro", "numero"),
            ("ges-roj", "gesinjoroj"), ("s-ano", "samideano"), ("k-do", "kamarado"),
        ],
        Lang::Hy => &[("պ-ն", "պարոն")],
        Lang::Ka => &[
            ("ბ-ნი", "ბატონი"), ("ბ-ნმა", "ბატონმა"), ("ბ-ნს", "ბატონს"), ("ბ-ნის", "ბატონის"), ("ქ-ნი", "ქალბატონი"), ("ქ-ნმა", "ქალბატონმა"),
            ("ქ-ნს", "ქალბატონს"), ("ქ-ნის", "ქალბატონის"),
        ],
        // (the words are Latin, hr.rs reads both scripts)
        Lang::Hr | Lang::Sr | Lang::Bs => match crate::dates::latin(tok).as_str() {
            "gđa" | "gđa." => return Some("gospođa"),
            "gđica" | "gđica." => return Some("gospođica"),
            "cca" | "cca." => return Some("cirka"),
            _ => return None,
        },
        // praenomina before a name: `bare_pass`
        Lang::La => &[
            ("M.", "Marcus"), ("C.", "Gaius"), ("Cn.", "Gnaeus"), ("L.", "Lucius"), ("Q.", "Quintus"), ("T.", "Titus"), ("P.", "Publius"),
        ],
        // written with a period (`abbrev`), without one, and in Bengali with a visarga
        Lang::Hi | Lang::Mr => &[("डॉ", "डॉक्टर")],
        Lang::Bn => &[("ডঃ", "ডক্টর"), ("ডাঃ", "ডাক্তার")],
        Lang::Et => &[
            ("nt", "näiteks"), ("jne", "ja nii edasi"), ("sh", "sealhulgas"), ("nn", "niinimetatud"), ("vt", "vaata"),
            ("vrd", "võrdle"), ("eKr", "enne Kristust"), ("pKr", "pärast Kristust"), ("nr", "number"), ("nr.", "number"),
        ],
        Lang::Vi => &[
            ("BS.", "bác sĩ"), ("GS.", "giáo sư"), ("PGS.", "phó giáo sư"), ("TS.", "tiến sĩ"), ("Ts.", "tiến sĩ"),
            ("ThS.", "thạc sĩ"), ("TP.", "thành phố"), ("Tp.", "thành phố"), ("tp.", "thành phố"), ("TP", "thành phố"),
            ("TCN", "trước Công nguyên"), ("ĐH", "đại học"), ("VN", "Việt Nam"), ("UBND", "Ủy ban Nhân dân"),
            ("HĐND", "Hội đồng Nhân dân"), ("CHXHCN", "Cộng hòa Xã hội Chủ nghĩa"), ("TNHH", "trách nhiệm hữu hạn"),
            ("KCN", "khu công nghiệp"), ("KTX", "ký túc xá"), ("THPT", "trung học phổ thông"), ("THCS", "trung học cơ sở"),
            ("NXB", "nhà xuất bản"), ("NSND", "nghệ sĩ nhân dân"), ("NSƯT", "nghệ sĩ ưu tú"), ("TAND", "tòa án nhân dân"),
            ("VKSND", "viện kiểm sát nhân dân"), ("BĐS", "bất động sản"), ("CSGT", "cảnh sát giao thông"),
            ("CLB", "câu lạc bộ"), ("ĐTVN", "đội tuyển Việt Nam"),
        ],
        _ => return None,
    };
    table.iter().find(|(k, _)| *k == tok).map(|(_, v)| *v)
}

fn bare_pass(text: &str, lang: Lang) -> Option<String> {
    let title = match lang {
        Lang::Hi | Lang::Mr => "डॉ",
        Lang::Bn => "ঃ",
        _ => "",
    };
    if !text.contains(title) {
        return None;
    }
    let hyphens = matches!(lang, Lang::Ru | Lang::Uk | Lang::Be | Lang::Mn | Lang::Eo | Lang::Ka | Lang::Hy);
    let indic = matches!(lang, Lang::Hi | Lang::Mr | Lang::Bn);
    if !hyphens && !indic && !matches!(lang, Lang::Da | Lang::Sv | Lang::Cs | Lang::Sk | Lang::Ro | Lang::Hu | Lang::Et | Lang::Vi | Lang::Hr | Lang::Sr | Lang::Bs | Lang::La | Lang::Fr | Lang::Es | Lang::It | Lang::De) || hyphens && !text.contains('-') {
        return None;
    }
    use crate::chars::{letter, letter_or_number};
    let joins = |c: char| letter_or_number(c) || matches!(c, '-' | '\'' | '’');
    let chars: Vec<char> = crate::chars::vec(text);
    let n = chars.len();
    // everything before `copied` is in `out`
    let mut out = String::new();
    let (mut i, mut copied) = (0usize, 0usize);
    let mut w = String::with_capacity(32);
    while i < n {
        let c = chars[i];
        if letter(c) && (i == 0 || !(joins(chars[i - 1]) || chars[i - 1] == '.')) {
            let mut e = i;
            while e < n && (letter(chars[e]) || hyphens && chars[e] == '-' && chars.get(e + 1).is_some_and(|&c| letter(c))) {
                e += 1;
            }
            // (no form has more than seven letters)
            if e - i > 7 {
                i = e;
                continue;
            }
            w.clear();
            w.extend(&chars[i..e]);
            if let Some((v, z)) = crate::short_forms::bare(lang, &w, &chars, i, e) {
                out.extend(&chars[copied..i]);
                out.push_str(v);
                (i, copied) = (z, z);
                continue;
            }
            if hyphens || matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs) && w.chars().count() > 2 {
                w = w.to_lowercase();
            }
            // a title with its period, before a space and a word or a number (et `nr. 5`)
            if chars.get(e) == Some(&'.') && chars.get(e + 1) == Some(&' ') && chars.get(e + 2).is_some_and(|c| c.is_alphanumeric()) {
                // hr sr: `g.` is gospodin before a name (2025. g. is the year); la: a praenomen stands before a name
                let name = chars[e + 2].is_uppercase() && chars.get(e + 3).is_some_and(|c| c.is_lowercase());
                let year = chars[..i].iter().rev().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_numeric() || *c == '.');
                if matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs) && matches!(w.as_str(), "g" | "G" | "г" | "Г") && name && !year {
                    out.extend(&chars[copied..i]);
                    out.push_str("gospodin");
                    (i, copied) = (e + 1, e + 1);
                    continue;
                }
                if let Some(v) = bare_abbrev(lang, &format!("{w}.")).filter(|_| lang != Lang::La || name) {
                    out.extend(&chars[copied..i]);
                    out.push_str(v);
                    (i, copied) = (e + 1, e + 1);
                    continue;
                }
            }
            // a whole token: nothing joined to it, and a period after it does not lead into more letters (TP.HCM)
            let free = match chars.get(e) {
                None => true,
                // (the abbreviation tables take the Indic titles with their period)
                // (and the Danish and Swedish ones: inkl. moms)
                Some('.') => !indic && !matches!(lang, Lang::Da | Lang::Sv) && !chars.get(e + 1).is_some_and(|c| c.is_alphanumeric()),
                Some(c) => !joins(*c),
            };
            if let Some(v) = bare_abbrev(lang, &w).filter(|_| free) {
                out.extend(&chars[copied..i]);
                out.push_str(v);
                copied = e;
            }
            i = e;
            continue;
        }
        i += 1;
    }
    if copied == 0 {
        return None;
    }
    out.extend(&chars[copied..]);
    Some(out)
}

/// af `500 nm`: nanometer after a number that is no hour (8 nm., 8:30 nm. is namiddag); any white space between them.
fn af_nanometres(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut long = false;
    for piece in text.split_inclusive(char::is_whitespace) {
        let w = piece.trim_end();
        if let Some(r) = w.strip_prefix("nm").filter(|r| long && !r.starts_with(crate::chars::letter_or_number)) {
            out.push_str("nanometer");
            out.push_str(r);
            out.push_str(&piece[w.len()..]);
        } else {
            out.push_str(piece);
        }
        if !w.is_empty() {
            long = w.replace(',', ".").parse::<f64>().is_ok_and(|n| n > 12.0 || n.fract() != 0.0);
        }
    }
    out
}

/// `km 5`, `kg 3` in the languages that say and write the unit before its number: turned round, for the unit reader.
fn unit_before(text: &str, lang: Lang) -> Option<String> {
    if lang.rule_file().is_some() || !crate::units::unit_first(lang.base()) {
        return None;
    }
    let mut out: Option<String> = None;
    for u in ["km/h", "km", "cm", "mm", "kg", "mg", "ml"] {
        let pat = format!("{u} ");
        let mut from = 0;
        while let Some(k) = out.as_deref().unwrap_or(text)[from..].find(&pat).map(|k| from + k) {
            let t = out.as_deref().unwrap_or(text);
            let n = k + pat.len();
            let mut e = n + t[n..].bytes().take_while(|b| b.is_ascii_digit() || matches!(b, b',' | b'.')).count();
            while t[n..e].ends_with(['.', ',']) {
                e -= 1;
            }
            // `5 km 3`: the unit of the number before it
            let before = t[..k].trim_end().chars().next_back();
            let free = !t[..k].ends_with(|c: char| crate::chars::letter_or_number(c) || c == '/') && !before.is_some_and(|c| c.is_ascii_digit());
            if e == n || !free || t[e..].starts_with(crate::chars::letter) {
                from = n;
                continue;
            }
            let new = format!("{}{} {u}{}", &t[..k], &t[n..e], &t[e..]);
            from = e;
            out = Some(new);
        }
    }
    out
}

/// The text pass: `None` when nothing changed.
pub fn prenormalize(text: &str, lang: Lang) -> Option<String> {
    if lang == Lang::Ko {
        return Some(crate::ko::prenormalize(text));
    }
    let turned = unit_before(text, lang);
    let text = turned.as_deref().unwrap_or(text);
    let cased = crate::number_case::pass(text, lang);
    let counted = crate::counted::pass(cased.as_deref().unwrap_or(text), lang).or(cased).or(turned.clone());
    let text = counted.as_deref().unwrap_or(text);
    // Roman numerals of rulers and world wars (Slavic languages, Hungarian)
    let others = crate::dates::and_others(text, lang);
    let ruled = crate::regnal::pass(others.as_deref().unwrap_or(text), lang).or(others);
    let ruled = crate::rulers::pass(ruled.as_deref().unwrap_or(text), lang).or(ruled);
    let text = ruled.as_deref().unwrap_or(text);
    let mut cur: Option<String> = match lang {
        Lang::Id | Lang::Ms => crate::id::prenormalize(text, lang == Lang::Ms),
        Lang::Tl => crate::tl::prenormalize(text),
        Lang::De => crate::de_text::digit_strings(text),
        Lang::Af if text.contains("nm") => {
            let t = af_nanometres(text);
            crate::dates::spell(&t, lang).or(Some(t))
        }
        _ => crate::dates::spell(text, lang),
    };
    if abbrev_pass_lang(lang) || crate::short_forms::only_here(lang) {
        cur = expand_abbrevs(cur.as_deref().unwrap_or(text), lang).or(cur);
    }
    // ru uk be pl cs sk sl lv: numbers take the case and gender of the sentence
    if let Some(t) = crate::slavic_num::pass(cur.as_deref().unwrap_or(text), lang) {
        cur = Some(t);
    }
    if let Some(t) = bare_pass(cur.as_deref().unwrap_or(text), lang) {
        cur = Some(t);
    }
    if lang.base() == Lang::Fr {
        if let Some(t) = fr_roman_capitals(cur.as_deref().unwrap_or(text)) {
            cur = Some(t);
        }
    }
    if let Some(t) = roman_pass(cur.as_deref().unwrap_or(text), lang) {
        cur = Some(t);
    }
    // ca, ro: ordinals in digits and Roman numerals (`7a illa`, `al XVI-lea`)
    if let Some(t) = crate::romance_num::pass(cur.as_deref().unwrap_or(text), lang) {
        cur = Some(t);
    }
    // la: free-standing Roman numerals are numbers
    if lang == Lang::La && let Some(t) = crate::la::roman_numerals(cur.as_deref().unwrap_or(text)) {
        cur = Some(t);
    }
    if let Some(t) = numeric_pass(cur.as_deref().unwrap_or(text), lang) {
        cur = Some(t);
    }
    // bg mk hr sr bs lt pt ro: 1 and 2 in the gender of the noun after them
    if let Some(t) = crate::num_gender::pass(cur.as_deref().unwrap_or(text), lang) {
        cur = Some(t);
    }
    // et: `N.` is an ordinal (2005. aastal, 5. mail), after the date pass, before numbers are read as cardinals
    if lang == Lang::Et && let Some(t) = crate::et::ordinals(cur.as_deref().unwrap_or(text)) {
        cur = Some(t);
    }
    cur.or(ruled).or(counted)
}
