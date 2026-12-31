//! Indonesian grapheme-to-phoneme, espeak-style notation.
//!
//! Indonesian spelling is nearly phonemic; the one real ambiguity is the
//! letter `e`, which is either schwa (pepet, `ə`) or a front vowel (taling,
//! written `ɛ` as espeak-ng's `id` voice does). This module decides it from
//! morphology plus a small table:
//!
//! * derivational prefixes (`me-`/`mem-`/`men-`/`meng-`/`meny-`, `pe-`/`pen-`…,
//!   `ber-`, `ter-`, `per-`, `ke-`, `se-`, `di-`) always have schwa and are
//!   peeled off (`memperoleh` -> `məmpərˈolɛh`);
//! * inside the stem, `e` in a non-final syllable is schwa unless the word
//!   looks foreign (consonant clusters, `ks`, f/v/z, hiatus) or `e` stands
//!   before `w`, `h`+vowel or a vowel; a final closed syllable has `ɛ`
//!   (`-en -et -ek -es -el -eh -ep`) except `-er`/`-em` (`sumbər`, `sistəm`);
//! * ~450 frequent stems whose reading the rules get wrong (`mereka`,
//!   `dekat`, `memang`, `keren`, `meski`…) are in `E_TABLE`; derived forms
//!   reach the table through prefix/suffix stripping (`kesehatan` -> `sehat`).
//!   The table was derived from aggregate statistics over WikiPron.
//!
//! Notation follows espeak's `id` voice: `ɛ` for taling e, `ɔ` for o before
//! r, `aɪ aʊ` for the diphthongs ai/au (one syllable), `ŋ ɲ ʃ x` for ng ny sy
//! kh (espeak writes sy as `ç`, the sound is `ʃ`), `tʃ dʒ` for c j (folded to ligatures at the
//! end), final k as `k`, stress `ˈ` right before the vowel of the penultimate
//! syllable, or the last one when the penult has schwa (`təlˈah`); secondary
//! `ˌ` every second non-schwa syllable before it (`mˌanusˈia`).

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "koma";
/// Letter names a..z (phonemes). espeak reads the letter name vowel as plain `e`.
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "tʃe", "de", "e", "ɛf", "ɡe", "ha", "i", "dʒe", "ka", "ɛl", "ɛm", "ɛn", "o", "pe", "ki", "ɛr", "ɛs",
    "te", "u", "fe", "we", "ɛks", "je", "zɛt",
]);

/// Function words espeak reads without any stress mark.
const UNSTRESSED: &[&str] = &["yang", "dan", "di", "ke", "si", "sang", "per", "pun", "lah", "kah", "nya"];
/// Function words espeak reads with a secondary stress only (on the penultimate syllable).
const SECONDARY: &[&str] = &["dari", "untuk", "adalah", "pada", "atau", "sebagai", "bahwa", "suatu", "daripada", "ialah"];

/// Common abbreviations read as their full words.
pub(crate) const ABBREV: &[(&str, &str)] = &[
    ("yg", "yang"), ("dgn", "dengan"), ("dll", "dan lain-lain"), ("dsb", "dan sebagainya"), ("tsb", "tersebut"),
    ("tdk", "tidak"), ("krn", "karena"), ("spt", "seperti"), ("sdh", "sudah"), ("blm", "belum"), ("jl", "jalan"),
    ("jln", "jalan"), ("rp", "rupiah"), ("km", "kilometer"), ("kg", "kilogram"), ("cm", "sentimeter"), ("mm", "milimeter"),
    ("bpk", "bapak"), ("sdr", "saudara"), ("thn", "tahun"), ("bln", "bulan"), ("hrs", "harus"), ("utk", "untuk"),
    ("pd", "pada"), ("tgl", "tanggal"), ("dr", "dari"), ("dlm", "dalam"), ("sy", "saya"), ("ttg", "tentang"),
    ("bhw", "bahwa"), ("kpd", "kepada"), ("jg", "juga"), ("sm", "sama"), ("bs", "bisa"), ("dg", "dengan"),
    ("no", "nomor"), ("tp", "tapi"), ("org", "orang"), ("bnr", "benar"), ("sbg", "sebagai"), ("msh", "masih"),
    ("hr", "hari"), ("mnt", "menit"), ("dtk", "detik"), ("kec", "kecamatan"), ("kab", "kabupaten"), ("prov", "provinsi"),
];

/// Foreign names and words of everyday text, respelled the way they are said.
const NAMES: &[(&str, &str)] = &[
    ("android", "andrid"), ("apple", "apel"), ("celsius", "selsius"), ("chat", "cet"), ("facebook", "fesbuk"), ("game", "gem"), ("gmail", "jimel"),
    ("google", "gugel"), ("iphone", "aifon"), ("laptop", "leptop"), ("like", "laik"), ("live", "laif"), ("microsoft", "maikrosof"),
    ("mobile", "mobail"), ("offline", "oflain"), ("online", "onlain"), ("software", "sofwer"), ("tiktok", "tiktok"), ("twitter", "twiter"),
    ("website", "websait"), ("whatsapp", "wotsap"), ("wifi", "waifai"), ("windows", "windos"), ("youtube", "yutub"), ("you", "yu"), ("the", "de"),
    ("my", "mai"), ("okay", "oke"), ("africa", "afrika"), ("alicia", "alisia"), ("america", "amerika"), ("angelica", "anjelika"),
    ("arcadia", "arkadia"), ("association", "asosiesen"), ("atletico", "atletiko"), ("barca", "barsa"), ("barcelona", "barselona"),
    ("beatrice", "biatris"), ("benfica", "benfika"), ("blockchain", "blokcen"), ("bosco", "bosko"), ("cashback", "kesbek"), ("cisco", "sisko"),
    ("coca", "koka"), ("coco", "koko"), ("codex", "kodeks"), ("cox", "koks"), ("cyber", "saiber"), ("cyberjaya", "saiberjaya"), ("cyborg", "saiborg"),
    ("cybertron", "saibertron"), ("cynthia", "sintia"), ("cyrus", "sirus"), ("cyril", "siril"), ("darcy", "darsi"), ("draco", "drako"),
    ("eco", "eko"), ("erica", "erika"), ("excel", "eksel"), ("exco", "eksko"), ("francesca", "franseska"), ("francesco", "fransesko"),
    ("francis", "fransis"), ("francisco", "fransisko"), ("franco", "franko"), ("garcia", "garsia"), ("gracia", "grasia"), ("gucci", "guci"),
    ("hancock", "henkok"), ("hercules", "herkules"), ("ignacio", "ignasio"), ("jamaica", "jamaika"), ("javascript", "javaskrip"),
    ("jessica", "jesika"), ("luca", "luka"), ("lucia", "lusia"), ("lucy", "lusi"), ("malacca", "melaka"), ("marc", "mark"), ("marcel", "marsel"),
    ("marcelo", "marselo"), ("marco", "marko"), ("marcos", "markos"), ("marcus", "markus"), ("mauricio", "maurisio"), ("mercedes", "mersedes"),
    ("mercury", "merkuri"), ("mercy", "mersi"), ("metallica", "metalika"), ("mexico", "meksiko"), ("mocca", "moka"), ("monaco", "monako"),
    ("monica", "monika"), ("morocco", "maroko"), ("nancy", "nansi"), ("nico", "niko"), ("patricia", "patrisia"), ("percy", "persi"),
    ("piccolo", "pikolo"), ("quebec", "kuibek"), ("rebecca", "rebeka"), ("rica", "rika"), ("rico", "riko"), ("rocco", "roko"),
    ("sacramento", "sakramento"), ("sinclair", "sinkler"), ("soundcloud", "saunklaud"), ("stacy", "stesi"), ("tesco", "tesko"), ("tracy", "tresi"),
    ("unesco", "unesko"), ("valencia", "valensia"), ("veronica", "veronika"), ("bianca", "bianka"), ("cecilia", "sesilia"), ("colombia", "kolombia"),
    ("canada", "kanada"), ("carlos", "karlos"), ("costa", "kosta"), ("cameron", "kameron"), ("camilla", "kamila"), ("carolina", "karolina"),
    ("catalunya", "katalunya"), ("chelsea", "celsi"), ("claire", "kler"), ("clarke", "klark"), ("clyde", "klaid"), ("clive", "klaiv"),
    ("claude", "klaud"), ("craig", "kreg"), ("cruise", "krus"), ("joyce", "jois"),
];

/// Everyday words whose final k is a glottal stop for most speakers; in other words (baik, musik) it is a k that is not released.
const GLOTTAL: &[&str] = &["gak", "nggak", "enggak", "tidak", "tak", "kayak", "banyak", "agak", "kok", "pak", "bapak", "kak", "kakak", "mbak"];

/// Text pass for Indonesian and (`ms`) Malay: money with its unit after the amount, dates, times, ranges, fractions, phone
/// numbers, degrees, titles, Roman numerals and `buku2`.
pub fn prenormalize(text: &str, ms: bool) -> Option<String> {
    let c: Vec<char> = text.chars().collect();
    if !c.iter().any(|x| x.is_ascii_digit() || matches!(x, '.' | 'I' | 'V' | 'X')) {
        return None;
    }
    let at = |k: usize| c.get(k).copied().unwrap_or(' ');
    let dig = |k: usize| at(k).is_ascii_digit();
    let end = |mut k: usize| {
        while dig(k) {
            k += 1;
        }
        k
    };
    // a number with its separators: 1.250.000,50
    let number = |k: usize| {
        let mut e = end(k);
        while matches!(at(e), '.' | ',') && dig(e + 1) {
            e = end(e + 1);
        }
        e
    };
    let num = |a: usize, b: usize| c[a..b].iter().collect::<String>().parse::<u32>().unwrap_or(u32::MAX);
    let starts = |k: usize, w: &str| w.chars().enumerate().all(|(i, x)| at(k + i) == x);
    const SCALE: [&str; 7] = ["ribu", "juta", "miliar", "milyar", "triliun", "bilion", "trilion"];
    const MONTH: [&str; 12] = ["Januari", "Februari", "Mac", "April", "Mei", "Jun", "Julai", "Ogos", "September", "Oktober", "November", "Disember"];
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < c.len() {
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        if prev.is_alphanumeric() {
            // buku2, anak2nya: the word said twice; not Web2.0, win2k
            let other = at(i + 1) == '.' && dig(i + 2) || at(i + 1).is_alphabetic() && !at(i + 2).is_alphabetic();
            if c[i] == '2' && prev.is_lowercase() && !dig(i + 1) && !other {
                let w: String = out.chars().rev().take_while(|x| x.is_alphabetic()).collect::<Vec<_>>().into_iter().rev().collect();
                if w.chars().count() >= 3 {
                    out.push('-');
                    out.push_str(&w.to_lowercase());
                    i += 1;
                    continue;
                }
            }
            out.push(c[i]);
            i += 1;
            continue;
        }
        let before = out.trim_end().rsplit(|x: char| !x.is_alphabetic()).next().unwrap_or("").to_lowercase();
        // money
        let unit = [("US$", "dolar Amerika"), ("Rp", "rupiah"), ("RM", "ringgit")].iter().find(|(u, _)| starts(i, u));
        if let Some(&(u, name)) = unit {
            let mut k = i + u.chars().count();
            if at(k) == '.' {
                k += 1;
            }
            if at(k) == ' ' {
                k += 1;
            }
            if dig(k) {
                let e = number(k);
                let amount: String = c[k..e].iter().collect();
                let scale = SCALE.iter().find(|w| at(e) == ' ' && starts(e + 1, w) && !at(e + 1 + w.len()).is_alphanumeric());
                if let Some(w) = scale {
                    out.push_str(&format!("{amount} {w} {name}"));
                    i = e + 1 + w.len();
                    continue;
                }
                // RM15.50: ringgit and sen
                if ms && e - k > 3 && at(e - 3) == '.' && num(e - 2, e) > 0 {
                    out.push_str(&format!("{} {name} {} sen", c[k..e - 3].iter().collect::<String>(), num(e - 2, e)));
                } else if ms && e - k > 3 && at(e - 3) == '.' {
                    out.push_str(&format!("{} {name}", c[k..e - 3].iter().collect::<String>()));
                } else {
                    out.push_str(&format!("{amount} {name}"));
                }
                i = e;
                continue;
            }
        }
        if dig(i) {
            let j = end(i);
            let n = num(i, j);
            if ms {
                // 012-3456789
                if c[i] == '0' && (2..=3).contains(&(j - i)) && at(j) == '-' && end(j + 1) - j > 6 {
                    let e = end(j + 1);
                    out.push_str(&c[i..e].iter().filter(|x| x.is_ascii_digit()).map(|x| x.to_string()).collect::<Vec<_>>().join(" "));
                    i = e;
                    continue;
                }
                // 31/8/1957
                if matches!(at(j), '/' | '-' | '.') && dig(j + 1) && (1..=31).contains(&n) {
                    let e = end(j + 1);
                    let m = num(j + 1, e);
                    if at(e) == at(j) && dig(e + 1) && (1..=12).contains(&m) && end(e + 1) == e + 5 {
                        out.push_str(&format!("{n} {} {}", MONTH[m as usize - 1], num(e + 1, e + 5)));
                        i = e + 5;
                        continue;
                    }
                }
                // pukul 10.30, 10.00
                if matches!(at(j), '.' | ':') && end(j + 1) == j + 3 && n <= 24 && num(j + 1, j + 3) < 60 && (at(j) == ':' || before == "pukul" || before == "jam") {
                    let m = num(j + 1, j + 3);
                    out.push_str(&if m == 0 { n.to_string() } else { format!("{n} {m}") });
                    i = j + 3;
                    continue;
                }
            }
            // 1/2, 3/4
            if at(j) == '/' && dig(j + 1) {
                let e = end(j + 1);
                let m = num(j + 1, e);
                let named = matches!(before.as_str(), "tanggal" | "tgl" | "nomor" | "no" | "jalan" | "jl" | "jln" | "tarikh" | "nombor" | "bil" | "rt" | "blok");
                if at(e) != '/' && !at(e).is_alphanumeric() && n < m && (2..=10).contains(&m) && !named {
                    out.push_str(&if (n, m) == (1, 2) { "setengah".to_string() } else { format!("{n} per {m}") });
                    i = e;
                    continue;
                }
            }
            // 5-10 orang
            if matches!(at(j), '-' | '–') && dig(j + 1) && prev != '-' {
                let e = end(j + 1);
                if n < num(j + 1, e) && !matches!(at(e), '-' | '–' | '/' | '.' | ',' | ':') && !(j - i == 4 && e - j == 5) {
                    out.push_str(&format!("{n} {} {}", if ms { "hingga" } else { "sampai" }, num(j + 1, e)));
                    i = e;
                    continue;
                }
            }
            let e = number(i);
            out.extend(&c[i..e]);
            i = e;
            if at(i) == '°' && matches!(at(i + 1), 'C' | 'F') && !at(i + 2).is_alphabetic() {
                out.push_str(if ms { " darjah " } else { " derajat " });
                out.push_str(if at(i + 1) == 'C' { "Celsius" } else { "Fahrenheit" });
                i += 2;
            } else if starts(i, " x ") && dig(i + 3) {
                out.push_str(" kali ");
                i += 3;
            }
            continue;
        }
        // Dr. Sutomo, dr. Sutomo, En. Ali
        let title = [("Dr.", if ms { "Doktor" } else { "doktor" }), ("dr.", "dokter"), ("En.", "Encik"), ("Pn.", "Puan")]
            .iter()
            .position(|(t, _)| starts(i, t) && at(i + 3) == ' ' && at(i + 4).is_uppercase());
        if let Some(k) = title.filter(|&k| if ms { k != 1 } else { k < 2 }) {
            out.push_str(["doktor", "dokter", "Encik", "Puan"][k]);
            i += 3;
            continue;
        }
        // Perang Dunia II, abad XIX, ke-IV
        if matches!(c[i], 'I' | 'V' | 'X') {
            let mut j = i;
            while matches!(at(j), 'I' | 'V' | 'X') {
                j += 1;
            }
            let context = matches!(before.as_str(), "dunia" | "abad" | "bab" | "jilid" | "ke" | "kelas" | "bagian" | "bahagian" | "pasal" | "tahap" | "seri" | "babak" | "semester" | "triwulan");
            // Paus Yohanes Paulus II, Ratu Elizabeth II, Hamengkubuwono X: the number of a ruler is an ordinal
            // (gramedia.com/literasi/angka-romawi); only after a title at most four words before, with capitalised words between them
            let regnal = !context && {
                // from the back, at most five words of the same clause
                let mut words: Vec<&str> = Vec::new();
                for w in out.split_whitespace().rev().take(5) {
                    if w.ends_with(['.', ',', ';', ':']) {
                        break;
                    }
                    words.push(w.trim_start_matches('('));
                    if w.starts_with('(') {
                        break;
                    }
                }
                let name = words.first().is_some_and(|w| w.starts_with(|x: char| x.is_uppercase()));
                let capitals = words.iter().take_while(|w| w.starts_with(|x: char| x.is_uppercase())).count();
                name && words.iter().enumerate().any(|(k, w)| {
                    let w = w.to_lowercase();
                    (k > 0 && k <= capitals && ["paus", "raja", "ratu", "kaisar", "sultan", "tsar", "pangeran"].contains(&w.as_str()))
                        || (k == 0 && ["hamengkubuwono", "hamengkubuwana", "pakubuwono", "pakubuwana", "mangkunegara", "mangkunegoro"].contains(&w.as_str()))
                })
            };
            if (context || regnal) && !at(j).is_alphanumeric() {
                if let Some(n) = crate::vi::roman(&c[i..j].iter().collect::<String>()) {
                    // abad XX: abad kedua puluh, Perang Dunia II: Perang Dunia Kedua (Indonesian Wikipedia, "Angka Romawi")
                    if regnal || !ms && matches!(before.as_str(), "dunia" | "abad") {
                        out.push_str(&if n == 1 { "pertama".to_string() } else { format!("ke{}", cardinal(n as u128).join(" ")) });
                    } else {
                        out.push_str(&n.to_string());
                    }
                    i = j;
                    continue;
                }
            }
        }
        out.push(c[i]);
        i += 1;
    }
    (out != text).then_some(out)
}

pub(crate) type Stems = &'static [(&'static str, &'static str)];

/// Stems whose `e` readings the rules get wrong: one letter per written `e`
/// of the key, `ə` or `e`. Sorted for binary search. Keys are what is left
/// after stripping `-nya`, one suffix (`-kan -an -i`) and the derivational
/// prefixes, so `kesehatan` finds `sehat`; keys starting with `=` match the
/// whole word only (`=teras` is `tɛras`).
const E_TABLE: Stems = &[
    ("=belerang", "əe"), ("=dicoret", "ə"), ("=diseret", "ee"), ("=empati", "e"), ("=esai", "ə"), ("=gerai", "e"), ("=ke", "ə"),
    ("=kelewat", "əə"), ("=kemoterapi", "ee"), ("=kepri", "ə"), ("=kode", "ə"), ("=lebaran", "ə"), ("=lempar", "e"), ("=menetes", "eee"),
    ("=meneteskan", "eee"), ("=menstruasi", "e"), ("=penembak", "əe"), ("=periode", "eə"), ("=perkemahan", "ee"), ("=se", "ə"),
    ("=sedimen", "ee"), ("=seismik", "e"), ("=sekertaris", "eə"), ("=sekretariat", "eə"), ("=sekretaris", "eə"), ("=selo", "e"),
    ("=senator", "e"), ("=senior", "e"), ("=sensasional", "e"), ("=sensitivitas", "e"), ("=sentimen", "ee"), ("=sentimental", "ee"),
    ("=serang", "e"), ("=seret", "əə"), ("=sertifikat", "e"), ("=tembak", "e"), ("=tempel", "ee"), ("=tempelkan", "əə"), ("=terapi", "e"),
    ("=terapis", "e"), ("=teras", "e"), ("=terminator", "e"), ("=terminologi", "e"), ("=terorisme", "eə"), ("=tersier", "ee"),
    ("=tipe", "ə"), ("abetes", "eə"), ("ace", "ə"), ("agenda", "e"), ("agens", "e"), ("akadem", "e"), ("akademisi", "ə"),
    ("akreditas", "ə"), ("akte", "ə"), ("amelia", "e"), ("amerika", "e"), ("aneka", "e"), ("anekaragam", "e"), ("anime", "e"),
    ("apartemen", "əe"), ("apel", "ə"), ("apes", "ə"), ("are", "ə"), ("arek", "ə"), ("arema", "e"), ("arena", "e"), ("argentina", "e"),
    ("artefak", "ə"), ("artikel", "ə"), ("atmosfer", "e"), ("babel", "ə"), ("bahtera", "ə"), ("bandel", "ə"), ("bandeng", "ə"),
    ("banget", "ə"), ("barel", "ə"), ("bareng", "ə"), ("barometer", "eə"), ("bebas", "e"), ("bebek", "ee"), ("beber", "ee"), ("becak", "e"),
    ("becek", "ee"), ("beda", "e"), ("begal", "e"), ("bela", "e"), ("belanda", "ə"), ("belang", "e"), ("belas", "ə"), ("belet", "əə"),
    ("belgia", "e"), ("bella", "e"), ("belok", "e"), ("bendera", "əe"), ("bengkel", "ee"), ("bengkulu", "ə"), ("benteng", "ee"),
    ("berfirm", "ə"), ("berken", "əə"), ("besok", "e"), ("bet", "ə"), ("beta", "e"), ("bimbel", "ə"), ("biner", "e"), ("boneka", "e"),
    ("brebes", "əə"), ("brengsek", "əə"), ("brunei", "e"), ("ceko", "e"), ("cendol", "e"), ("ceta", "e"), ("cetak", "e"), ("chelsea", "e"),
    ("cilegon", "e"), ("cirebon", "ə"), ("dapet", "ə"), ("dateng", "ə"), ("debat", "e"), ("debit", "e"), ("dekan", "e"), ("dekat", "ə"),
    ("dekoratif", "ə"), ("delegas", "eə"), ("delta", "e"), ("demensia", "ee"), ("demo", "e"), ("demokrat", "e"), ("demonstr", "e"),
    ("denah", "e"), ("dennis", "e"), ("denpasar", "e"), ("densus", "e"), ("departemen", "əəe"), ("depok", "e"), ("depot", "e"),
    ("deput", "e"), ("deret", "ee"), ("desa", "e"), ("desain", "e"), ("desainer", "eə"), ("desember", "eeə"), ("desentralisas", "ee"),
    ("deta", "e"), ("dewi", "e"), ("dimens", "e"), ("dipes", "ə"), ("dokumentas", "e"), ("dokumenter", "ee"), ("ebook", "e"),
    ("ecer", "ee"), ("edar", "e"), ("eden", "eə"), ("edukas", "ə"), ("ekor", "e"), ("ekrut", "e"), ("eksekus", "eə"), ("eksekutif", "eə"),
    ("eksekutor", "eə"), ("ekspedisi", "eə"), ("eksperimen", "eee"), ("eksperimental", "eəe"), ("ekspres", "ee"), ("ekstens", "ee"),
    ("ekstrakurikuler", "ee"), ("ekstrem", "ee"), ("elepon", "ee"), ("elpon", "e"), ("email", "e"), ("emang", "e"), ("ember", "ee"),
    ("embrio", "e"), ("emirat", "e"), ("emma", "e"), ("emoj", "e"), ("empel", "əə"), ("empiris", "e"), ("enak", "e"), ("encer", "ee"),
    ("endemik", "eə"), ("energ", "ee"), ("energik", "ee"), ("enkrips", "e"), ("ensiklopedia", "ee"), ("ente", "ee"), ("entri", "e"),
    ("episode", "ee"), ("erat", "ə"), ("erjemah", "əə"), ("eropa", "e"), ("esel", "əə"), ("esensial", "ee"), ("estate", "ee"), ("eta", "e"),
    ("fabel", "ə"), ("fase", "ə"), ("federal", "eə"), ("fesyen", "eə"), ("fleksibel", "eə"), ("frase", "ə"), ("galer", "e"), ("gamel", "ə"),
    ("ganteng", "ə"), ("gebet", "ee"), ("geger", "ee"), ("geledah", "əe"), ("gema", "e"), ("gender", "əe"), ("generas", "eə"),
    ("generator", "eə"), ("genesis", "ee"), ("genetik", "əe"), ("genosida", "e"), ("genus", "e"), ("gepeng", "ee"), ("gereja", "əe"),
    ("gese", "ee"), ("gesek", "ee"), ("geser", "ee"), ("globe", "ə"), ("gresik", "ə"), ("halte", "ə"), ("hebat", "e"), ("helikopter", "eə"),
    ("hemat", "e"), ("hendra", "e"), ("herbal", "e"), ("hero", "e"), ("heroik", "e"), ("herpes", "ee"), ("hostel", "ə"), ("identik", "e"),
    ("ilegal", "e"), ("imperial", "e"), ("implementas", "əe"), ("impotens", "e"), ("independen", "əeə"), ("indonesia", "e"),
    ("infanter", "ə"), ("instrumental", "e"), ("integral", "ə"), ("integras", "ə"), ("internet", "eə"), ("interpretasi", "əə"),
    ("intolerans", "e"), ("isteri", "ə"), ("jahtera", "ə"), ("jateng", "ə"), ("jeli", "e"), ("jember", "əə"), ("jenazah", "ə"),
    ("jendela", "əe"), ("jenderal", "eə"), ("jenewa", "ee"), ("jengkel", "ee"), ("jerman", "e"), ("kabel", "ə"), ("kalender", "eə"),
    ("kalteng", "ə"), ("kamera", "e"), ("kangen", "ə"), ("karakteristik", "ə"), ("karaoke", "e"), ("karate", "e"), ("katedral", "ə"),
    ("kecap", "e"), ("kece", "ee"), ("kediri", "ə"), ("keju", "e"), ("kelok", "e"), ("kendari", "ə"), ("keren", "əe"), ("keretapi", "əe"),
    ("kernel", "eə"), ("kesah", "e"), ("kolega", "e"), ("komedi", "e"), ("komedo", "e"), ("komentar", "e"), ("komite", "e"),
    ("kompatibel", "ə"), ("kompetens", "əe"), ("kompetis", "e"), ("kompetisi", "ə"), ("kompetitif", "ə"), ("kompresor", "e"),
    ("konferensi", "əe"), ("konsekuensi", "əe"), ("konsentras", "e"), ("kontainer", "ə"), ("koroner", "e"), ("kristen", "ə"),
    ("kriteria", "e"), ("kudeta", "e"), ("kuel", "ə"), ("kunder", "e"), ("langgeng", "ə"), ("lebak", "e"), ("lebar", "e"), ("lebaran", "e"),
    ("leceh", "əə"), ("legal", "e"), ("legalitas", "e"), ("legenda", "əe"), ("legendaris", "əe"), ("legiun", "e"), ("leher", "ee"),
    ("lelang", "e"), ("lele", "ee"), ("leleh", "ee"), ("lemon", "e"), ("lempar", "e"), ("lendang", "e"), ("lengah", "e"), ("lengket", "ee"),
    ("lensa", "e"), ("lentera", "əe"), ("lereng", "ee"), ("les", "ə"), ("lesi", "e"), ("lestar", "ə"), ("lestari", "ə"), ("level", "eə"),
    ("linen", "ə"), ("linier", "e"), ("mabes", "ə"), ("macet", "ə"), ("majalengka", "e"), ("manchester", "ee"), ("mantel", "ə"),
    ("mapel", "ə"), ("maret", "ə"), ("marsekal", "ə"), ("matematika", "ə"), ("mater", "e"), ("material", "e"), ("mebel", "eə"),
    ("medan", "e"), ("medias", "e"), ("mediator", "e"), ("medina", "e"), ("medis", "e"), ("mega", "e"), ("megawati", "e"), ("meja", "e"),
    ("mekah", "e"), ("mekkah", "e"), ("meksiko", "e"), ("memang", "e"), ("memberes", "əee"), ("meme", "ee"), ("mene", "əə"),
    ("menel", "əə"), ("mengaktif", "ə"), ("mengedar", "əe"), ("mengejek", "əəə"), ("mengemb", "əə"), ("menghafal", "ə"), ("menghela", "əe"),
    ("menghemat", "əe"), ("mengklarifikas", "ə"), ("menkes", "əə"), ("mental", "e"), ("mentok", "e"), ("mentor", "e"), ("menu", "e"),
    ("menyeret", "əee"), ("merah", "e"), ("merauke", "ee"), ("merek", "eə"), ("merkur", "e"), ("mesir", "ə"), ("mesjid", "ə"),
    ("meski", "ə"), ("meskipun", "ə"), ("mesra", "ə"), ("mesta", "ə"), ("mesti", "ə"), ("met", "ə"), ("metabolisme", "eə"),
    ("metafora", "ə"), ("metana", "e"), ("meter", "eə"), ("metode", "ee"), ("minimarket", "ə"), ("mode", "ə"), ("molekul", "e"),
    ("momen", "ə"), ("momentum", "e"), ("negosias", "e"), ("nekat", "e"), ("nempel", "ee"), ("nenek", "ee"), ("nepal", "e"), ("netra", "ə"),
    ("nikel", "ə"), ("nirkabel", "ə"), ("november", "eə"), ("obesitas", "e"), ("observasi", "ə"), ("orde", "ə"), ("otoriter", "e"),
    ("oven", "ə"), ("overdosis", "ə"), ("palembang", "e"), ("pamer", "e"), ("pandem", "e"), ("panger", "e"), ("paramedis", "e"),
    ("parameter", "eə"), ("parlemen", "əe"), ("partikel", "ə"), ("pecel", "əə"), ("peci", "e"), ("peda", "e"), ("pedal", "e"),
    ("pede", "ee"), ("pedesa", "əe"), ("peka", "e"), ("pelat", "e"), ("peleset", "əee"), ("pelet", "ee"), ("pemprov", "ə"), ("pena", "e"),
    ("penalt", "e"), ("pencet", "əə"), ("pende", "ee"), ("pendek", "ee"), ("penetrasi", "eə"), ("pengedar", "əe"), ("pengen", "ee"),
    ("penggeledah", "əəe"), ("pengin", "e"), ("penguin", "e"), ("penis", "e"), ("pensil", "e"), ("perak", "e"), ("perancis", "ə"),
    ("perang", "ə"), ("peron", "e"), ("persik", "e"), ("peru", "e"), ("pesimis", "e"), ("peta", "e"), ("petak", "e"), ("petrokimia", "ə"),
    ("petrus", "ə"), ("peziarah", "ə"), ("pike", "ə"), ("piksel", "ə"), ("pokemon", "e"), ("polimer", "e"), ("ponpes", "ə"),
    ("portabel", "ə"), ("pose", "ə"), ("preferens", "eəe"), ("prem", "ə"), ("premier", "ee"), ("presentas", "ee"), ("primer", "e"),
    ("problem", "e"), ("proses", "e"), ("proyektil", "ə"), ("puskesmas", "ə"), ("ransel", "ə"), ("real", "e"), ("redaksi", "ə"),
    ("referensi", "eəe"), ("region", "e"), ("regional", "e"), ("register", "eə"), ("regulator", "e"), ("reguler", "ee"), ("reka", "e"),
    ("rekening", "eə"), ("rekomendas", "ee"), ("rekonsilias", "e"), ("rekonstruks", "e"), ("rekor", "e"), ("rekrutmen", "eə"),
    ("reksa", "ə"), ("rela", "e"), ("relaksas", "e"), ("relas", "e"), ("relaw", "e"), ("relev", "eə"), ("reli", "e"), ("relokas", "e"),
    ("remeh", "ee"), ("remis", "e"), ("rentet", "əə"), ("reparas", "e"), ("repot", "e"), ("republik", "e"), ("reputas", "e"),
    ("reseptor", "ee"), ("reservas", "əə"), ("reserve", "əeə"), ("reses", "ee"), ("residen", "ee"), ("residu", "e"), ("resimen", "ee"),
    ("resistens", "ee"), ("resmi", "ə"), ("resume", "ee"), ("reta", "e"), ("retail", "e"), ("retina", "e"), ("retorika", "e"),
    ("revolusioner", "ee"), ("rezek", "əə"), ("rezeki", "əə"), ("ribet", "ə"), ("sampel", "ə"), ("sebelas", "əə"), ("sedekah", "əə"),
    ("segel", "eə"), ("sekjen", "eə"), ("sekrup", "ə"), ("sekte", "eə"), ("sela", "e"), ("selandia", "e"), ("selebar", "əə"),
    ("selesa", "əe"), ("selsius", "e"), ("semarang", "ə"), ("semest", "əə"), ("sempet", "əə"), ("senat", "e"), ("sendok", "e"),
    ("senegal", "ee"), ("sengketa", "əe"), ("sensas", "e"), ("sense", "ee"), ("sensei", "ee"), ("sensus", "e"), ("senter", "eə"),
    ("sentra", "e"), ("sentral", "e"), ("sepele", "əee"), ("september", "eeə"), ("sera", "e"), ("serak", "e"), ("serbia", "e"),
    ("seri", "e"), ("serius", "e"), ("sero", "e"), ("sertifikasi", "ə"), ("serum", "e"), ("sesi", "e"), ("setan", "e"), ("sewa", "e"),
    ("simpel", "ə"), ("sinerg", "e"), ("singel", "ə"), ("sintesis", "e"), ("spektakuler", "ee"), ("stempel", "eə"), ("strateg", "e"),
    ("strategis", "e"), ("subyek", "ə"), ("sukarela", "e"), ("sukarelaw", "e"), ("sulsel", "ə"), ("sumsel", "ə"), ("supervis", "ə"),
    ("suplemen", "əe"), ("suvenir", "ə"), ("swedia", "e"), ("tabel", "ə"), ("talenta", "e"), ("tangsel", "ə"), ("tante", "ə"),
    ("tarekat", "e"), ("tega", "e"), ("tegal", "e"), ("tekad", "e"), ("teko", "e"), ("telegram", "ee"), ("telekomunikas", "ee"),
    ("telepat", "ee"), ("telepon", "ee"), ("teleskop", "ee"), ("telkom", "e"), ("telpon", "e"), ("tema", "e"), ("tembok", "e"),
    ("tempe", "ee"), ("temperamen", "eəe"), ("temperatur", "eə"), ("tempo", "e"), ("tenda", "e"), ("tender", "eə"), ("tengger", "ee"),
    ("tengok", "e"), ("tenis", "e"), ("tensi", "e"), ("tentakel", "eə"), ("terkes", "əə"), ("termal", "e"), ("terong", "e"), ("teror", "e"),
    ("tesis", "e"), ("tetes", "ee"), ("texas", "e"), ("titel", "ə"), ("token", "ə"), ("traged", "e"), ("tumpeng", "ə"), ("universal", "ə"),
    ("universitas", "ə"), ("variabel", "ə"), ("venezuela", "ee"), ("vertikal", "ə"), ("vietnam", "e"), ("visioner", "e"), ("volume", "ə"),
    ("wastafel", "ə"), ("wedang", "e"), ("wet", "ə"), ("wewenang", "əə"), ("wikipedia", "e"), ("wortel", "ə"), ("yerusalem", "ee"),
    ("yesus", "e"), ("yohanes", "ə"),
];

fn is_vowel(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')
}
fn nv(s: &[u8]) -> usize {
    s.iter().filter(|&&c| is_vowel(c)).count()
}

/// Fold the token to ASCII letters (diacritics dropped, apostrophes and digits removed).
fn ascii_letters(w: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(w.len());
    for c in w.chars() {
        let m = match c {
            'a'..='z' => c as u8,
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => b'a',
            'è' | 'é' | 'ê' | 'ë' | 'ĕ' => b'e',
            'ì' | 'í' | 'î' | 'ï' => b'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => b'o',
            'ù' | 'ú' | 'û' | 'ü' => b'u',
            'ç' => b'c',
            'ñ' => b'n',
            'ß' => b's',
            _ => continue,
        };
        out.push(m);
    }
    out
}

/// Phonemize one lower-case word (no context).
pub fn word(w: &str) -> String {
    word_with(w, &[])
}

/// `word` with stems of its own that go before `E_TABLE` (Malay).
pub(crate) fn word_with(w: &str, own: Stems) -> String {
    if let Some((_, r)) = NAMES.iter().find(|(k, _)| *k == w) {
        if r != &w {
            return word_with(r, own);
        }
    }
    // hyphenated compounds and reduplications: each part on its own
    if w.contains('-') && w.chars().any(|c| c.is_alphabetic()) {
        let parts: Vec<String> = w.split('-').map(|p| word_with(p, own)).filter(|p| !p.is_empty()).collect();
        return parts.join(" ");
    }
    let mut lw = ascii_letters(w);
    if lw.is_empty() {
        return String::new();
    }
    if let Some(&(_, full)) = ABBREV.iter().find(|&&(a, _)| a.as_bytes() == lw.as_slice()) {
        if full.as_bytes() != lw.as_slice() {
            return full.split(' ').map(|p| word_with(p, own)).collect::<Vec<_>>().join(" ");
        }
    }
    // a final y after a consonant is the vowel i: names and loans (Henry, Mary, Tommy, Lily); native words never end so
    // the e/ə pattern is read off the spelling as written (Kelly, Henry keep the e of their first syllable)
    let spelled = lw.clone();
    let n = lw.len();
    if n >= 3 && lw[n - 1] == b'y' && !is_vowel(lw[n - 2]) && lw[n - 2] != b'y' && lw[..n - 2].iter().any(|&c| is_vowel(c)) {
        lw[n - 1] = b'i';
    }
    let s = std::str::from_utf8(&lw).unwrap_or("");
    if nv(&lw) == 0 {
        return spell_consonants(&lw);
    }
    let mut schwa = e_pattern(&spelled, own);
    // a written accent decides: ê pepet (EYD V, "Huruf Vokal": têras; KBBI pêpêt), ĕ pepet (Kamus Dewan), é è taling (PUEBI)
    let marks: Vec<Option<bool>> = w
        .chars()
        .filter_map(|c| match c {
            'e' => Some(None),
            'ê' | 'ĕ' => Some(Some(true)),
            'é' | 'è' => Some(Some(false)),
            'ë' => Some(None),
            _ => None,
        })
        .collect();
    if marks.iter().any(Option::is_some) {
        let es: Vec<usize> = (0..spelled.len()).filter(|&i| spelled[i] == b'e').collect();
        for (&i, m) in es.iter().zip(&marks) {
            if let (Some(m), Some(s)) = (m, schwa.get_mut(i)) {
                *s = *m;
            }
        }
    }
    let stress = if UNSTRESSED.contains(&s) {
        Stress::None
    } else if SECONDARY.contains(&s) {
        Stress::Secondary
    } else {
        Stress::Primary
    };
    let p = realize(&lw, &schwa, stress);
    match p.strip_suffix('k') {
        Some(p) if GLOTTAL.contains(&s) => format!("{p}ʔ"),
        _ => p,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stress {
    Primary,
    Secondary,
    None,
}

// ---------------------------------------------------------------- e / ə ----

/// Enclitic stripped before suffix stripping (`-ku`/`-mu` are too often stem-final: temu, beku;
/// `-lah` too: telah, sekolah, sebelah, sejumlah, menikah, bersalah are single stems).
/// `-kah` and `-pun` only occur as particles (bolehkah, pernahkah, kemanapun) and must not move the
/// stem's `e` (Sneddon et al., Indonesian: A Comprehensive Grammar, 2nd ed., 2010, ch. 6).
const CLITICS: &[&str] = &["nya", "kah", "pun"];
/// One derivational suffix.
const SUFFIXES: &[&str] = &["kan", "an", "i"];
/// Derivational prefixes, longest first.
const PREFIXES: &[&str] = &[
    "memper", "diper", "member", "pember", "keber", "keter", "seper", "keper", "sebel", "dipel", "pel", "pem", "pen",
    "peng", "peny", "per", "mem", "men", "meng", "meny", "me", "pe", "ber", "bel", "ter", "ke", "se", "di",
];

/// Length of the word without `-nya` and without one of `-kan`/`-an` (the rules run on this).
fn rule_base(w: &[u8]) -> usize {
    let mut n = w.len();
    for c in CLITICS {
        if w.ends_with(c.as_bytes()) && nv(&w[..n - c.len()]) >= 2 {
            n -= c.len();
            break;
        }
    }
    for s in ["kan", "an"] {
        if w[..n].ends_with(s.as_bytes()) && nv(&w[..n - s.len()]) >= 2 {
            n -= s.len();
            break;
        }
    }
    n
}

/// The word, then with a clitic stripped, then with one suffix stripped (byte lengths).
fn suffix_forms(w: &[u8]) -> Vec<usize> {
    let mut out = vec![w.len()];
    let mut n = w.len();
    for c in CLITICS {
        if w[..n].ends_with(c.as_bytes()) && nv(&w[..n - c.len()]) >= 2 {
            n -= c.len();
            out.push(n);
            break;
        }
    }
    for s in SUFFIXES {
        if w[..n].ends_with(s.as_bytes()) && nv(&w[..n - s.len()]) >= 2 {
            // -i after a vowel is part of the stem (sampai, mulai)
            if *s == "i" && is_vowel(w[n - 2]) {
                continue;
            }
            out.push(n - s.len());
            break;
        }
    }
    out
}

/// Length of one derivational prefix at the start of `w`, if any.
fn peel_prefix(w: &[u8]) -> Option<usize> {
    for p in PREFIXES {
        let pb = p.as_bytes();
        if w.len() <= pb.len() || !w.starts_with(pb) {
            continue;
        }
        let rest = &w[pb.len()..];
        let r0 = rest[0];
        let r1 = rest.get(1).copied().unwrap_or(b'#');
        let ok = match *p {
            // me-/pe- only as mel- mer- mew- mey- (melihat, merasa, mewah? no: 1 vowel)
            "me" | "pe" => matches!(r0, b'l' | b'r' | b'w' | b'y') && is_vowel(r1),
            "pem" | "mem" => matches!(r0, b'b' | b'p' | b'f') || is_vowel(r0),
            "pen" | "men" => matches!(r0, b'd' | b't' | b'c' | b'j' | b's' | b'z') || is_vowel(r0),
            "peng" | "meng" => matches!(r0, b'g' | b'k' | b'h') || is_vowel(r0),
            "peny" | "meny" => is_vowel(r0),
            _ => true,
        };
        if !ok {
            continue;
        }
        if nv(rest) < 2 {
            return None;
        }
        return Some(pb.len());
    }
    None
}

/// Offsets of the stem after peeling 0..3 prefixes (first element is 0).
fn peel_all(w: &[u8]) -> Vec<usize> {
    let mut out = vec![0];
    let mut off = 0;
    for _ in 0..3 {
        match peel_prefix(&w[off..]) {
            Some(n) => {
                off += n;
                out.push(off);
            }
            None => break,
        }
    }
    out
}

fn has_loan_letter(s: &[u8]) -> bool {
    s.iter().any(|&c| matches!(c, b'f' | b'v' | b'z' | b'q'))
}

/// A two-consonant string that is one Indonesian sound or a native cluster (not a loan onset).
fn native_pair(a: u8, b: u8) -> bool {
    matches!(
        (a, b),
        (b'n', b'g') | (b'n', b'y') | (b's', b'y') | (b'k', b'h') | (b'm', b'b') | (b'n', b'd') | (b'n', b't') | (b'n', b'j')
            | (b'n', b'c') | (b'm', b'p') | (b'n', b's') | (b'n', b'k') | (b'g', b'g')
    )
}

/// A learned European word by its ending (reduksi, turbulensi, hipotesis, imperialisme, sentrifugal, stasioner).
fn learned(s: &[u8]) -> bool {
    if s == b"seketika" {
        return false;
    }
    let end = |l: &[&str]| l.iter().any(|x| s.ends_with(x.as_bytes()));
    match nv(s) {
        0 | 1 => false,
        2 => end(&["nsi", "ksi", "psi", "tis", "nsor", "ktor", "ntor", "ktif", "nsif"]),
        _ => {
            end(&[
                "ensi", "ansi", "ksi", "psi", "usi", "isme", "itas", "esis", "osis", "itis", "etis", "etika", "logi", "grafi", "emia", "omi", "ium", "tor", "sor", "oid", "gen", "ensia",
            ]) || nv(s) >= 4 && end(&["si", "is", "ik", "ika", "al", "if", "um"])
                || dutch_er(s)
        }
    }
}

/// -er from Dutch -air and -eer (stasioner, molekuler, militer, komplementer, biosfer), not kilometer, semester.
fn dutch_er(s: &[u8]) -> bool {
    let end = |l: &[&str]| l.iter().any(|x| s.ends_with(x.as_bytes()));
    nv(s) >= 3 && end(&["ner", "ler", "iter", "nter", "mer", "sfer", "ier"]) && !end(&["meter", "nder"])
}

/// Reading of the `e` at byte index `i` of `stem` (`prefixed`: a prefix was peeled before it).
fn stem_rule(stem: &[u8], i: usize, prefixed: bool) -> u8 {
    const SCHWA: u8 = b'@';
    const E: u8 = b'e';
    let total = nv(stem);
    let after = nv(&stem[i + 1..]);
    let rest = &stem[i + 1..];
    let pre = &stem[..i];
    let cons_len = rest.iter().take_while(|&&c| !is_vowel(c)).count();
    let cons = &rest[..cons_len];
    if total == 1 {
        return E;
    }
    if learned(stem) && after > 0 {
        // pemroduksi, mengeksploitasi: the prefix of a stem the peeling does not know
        if i == 1 && !prefixed && [&b"pem"[..], b"peng", b"mem", b"meng"].iter().any(|p| stem.starts_with(p)) {
            return SCHWA;
        }
        // er before a consonant is schwa in the Latin prefixes and after v (interupsi, hipertrofi, versi)
        if cons.len() >= 2 && cons[0] == b'r' && i > 0 && (pre.ends_with(b"int") || pre.ends_with(b"hip") || pre.ends_with(b"sup") || pre.ends_with(b"v") && cons[1] != b's' || pre == b"p") {
            return SCHWA;
        }
        // koperasi, liberal, toleransi
        if nv(pre) > 0 && !is_vowel(pre[i - 1]) && (rest.starts_with(b"ra") || rest.starts_with(b"ro")) {
            return SCHWA;
        }
        return E;
    }
    if total >= 3 && rest == b"ter" && pre.ends_with(b"m") {
        return E; // termometer
    }
    if after == 0 && dutch_er(stem) {
        return E;
    }
    if after == 0 {
        // final syllable
        if cons.is_empty() {
            if stem.ends_with(b"isme") {
                return SCHWA;
            }
            return if total == 2 { E } else { SCHWA };
        }
        if cons == b"r" || cons == b"m" {
            return SCHWA;
        }
        return E;
    }
    if i == 0 {
        if prefixed {
            return SCHWA;
        }
        // native em-/en-/eng- words (empat, enam, engkau); loans keep e (energi, ember)
        if matches!(rest[0], b'm' | b'n') && !has_loan_letter(stem) && total <= 3 {
            return SCHWA;
        }
        return E;
    }
    let r0 = rest[0];
    let r1 = rest.get(1).copied().unwrap_or(b'#');
    let p1 = pre[pre.len() - 1];
    if (is_vowel(r0) && r0 != b'e') || (is_vowel(p1) && p1 != b'e') {
        return E; // hiatus: daerah, teori, kue
    }
    if r0 == b'w' {
        return E; // lewat, dewan, hewan
    }
    if r0 == b'k' && r1 == b's' {
        return E; // eksekutif, teks
    }
    if r0 == b'h' && is_vowel(r1) && r1 != b'e' {
        return E; // sehat, leher
    }
    if has_loan_letter(stem) {
        return E;
    }
    // onset cluster before e (presiden, tragedi, spesial) -- not across a native pair
    if pre.len() >= 2 && !is_vowel(p1) && !is_vowel(pre[pre.len() - 2]) && (pre.len() == 2 || is_vowel(pre[pre.len() - 3]))
        && !native_pair(pre[pre.len() - 2], p1)
    {
        return E;
    }
    // obstruent cluster after e (teknik, sektor, elektronik)
    if matches!(r0, b'b' | b'd' | b'g' | b'k' | b'p' | b't' | b's' | b'f' | b'z')
        && matches!(r1, b'b' | b'c' | b'd' | b'f' | b'g' | b'j' | b'k' | b'l' | b'm' | b'n' | b'p' | b'r' | b's' | b't' | b'v' | b'z')
        && !native_pair(r0, r1)
    {
        return E;
    }
    SCHWA
}

/// Malay vowel harmony: before a full e or an o in the last syllable the e is full too (leher, elok, nenek; kecil and betul have a schwa).
/// Indonesian has many words from Javanese with a schwa there (beres, kebo).
fn harmonic(stem: &[u8], i: usize, prefixed: bool) -> bool {
    // the e of menge-, penge-, ber-, ter- before a root of one syllable is a schwa (mengebom, berkod)
    if i == 0 && prefixed || i == 1 && [b"ber", b"ter"].iter().any(|p| stem.starts_with(*p)) && stem.get(3).is_some_and(|&c| !is_vowel(c)) {
        return false;
    }
    let rest = &stem[i + 1..];
    let next = rest.iter().position(|&c| is_vowel(c)).filter(|_| nv(rest) == 1);
    next.is_some_and(|k| rest[k] == b'o' || rest[k] == b'e' && stem_rule(stem, i + 1 + k, prefixed) == b'e')
}

fn listed(key: &[u8], own: Stems) -> Option<&'static str> {
    [own, E_TABLE].iter().find_map(|t| Some(t[t.binary_search_by(|&(k, _)| k.as_bytes().cmp(key)).ok()?].1))
}

/// Rarer words, whole and in Indonesian only: data/id_e.tsv (tools/id_e.py), `ə` written `@`.
fn dictionary(key: &[u8]) -> Option<&'static str> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static [u8], String>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| {
        if std::env::var_os("POLYG2P_ID_E").is_some_and(|v| v == "0") {
            return Default::default();
        }
        include_str!("../data/id_e.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(w, p)| (w.as_bytes(), p.replace('@', "ə"))).collect()
    });
    t.get(key).map(String::as_str)
}

/// For each byte of `w`: true where a written `e` is schwa (other bytes false).
fn e_pattern(w: &[u8], own: Stems) -> Vec<bool> {
    let mut schwa = vec![false; w.len()];
    let es: Vec<usize> = (0..w.len()).filter(|&i| w[i] == b'e').collect();
    if es.is_empty() {
        return schwa;
    }
    // table lookup: the whole word (exact keys), then suffix forms x prefix levels
    let mut exact = Vec::with_capacity(w.len() + 1);
    exact.push(b'=');
    exact.extend_from_slice(w);
    if let Some(p) = listed(&exact, own).or_else(|| dictionary(w).filter(|_| own.is_empty())) {
        let pat: Vec<bool> = p.chars().map(|c| c == 'ə').collect();
        if pat.len() == es.len() {
            for (&i, &s) in es.iter().zip(&pat) {
                schwa[i] = s;
            }
            return schwa;
        }
    }
    for &end in &suffix_forms(w) {
        for &off in &peel_all(&w[..end]) {
            let stem = &w[off..end];
            let Some(p) = listed(stem, own) else { continue };
            let stem_es: Vec<usize> = es.iter().copied().filter(|&i| i >= off && i < end).collect();
            let pat_chars: Vec<bool> = p.chars().map(|c| c == 'ə').collect();
            if pat_chars.len() != stem_es.len() {
                continue;
            }
            for &i in &es {
                schwa[i] = true;
            }
            for (&i, &s) in stem_es.iter().zip(&pat_chars) {
                schwa[i] = s;
            }
            return schwa;
        }
    }
    let base = &w[..rule_base(w)];
    let mut off = *peel_all(base).last().unwrap_or(&0);
    // sedimentasi, sekuritas, kelenteng: se- and ke- do not start a learned word that has no -an
    if base.len() == w.len() && learned(w) && nv(w) >= 4 && (w.starts_with(b"se") || w.starts_with(b"ke")) && peel_prefix(w) == Some(2) {
        off = 0;
    }
    let stem = &base[off..];
    // (ber|kes|an: without the -an the prefix would stand before the last syllable)
    let harmony = !own.is_empty() && (off > 0 || base.len() == w.len());
    for &i in &es {
        schwa[i] = i < off || i < base.len() && stem_rule(stem, i - off, off > 0) == b'@' && !(harmony && harmonic(stem, i - off, off > 0));
    }
    schwa
}

// ------------------------------------------------------------ realization ----

/// Letter names for a vowel-less token (consonant abbreviations).
fn spell_consonants(w: &[u8]) -> String {
    let table = LETTERS.unwrap();
    let mut out = String::new();
    let n = w.len();
    for (k, &c) in w.iter().enumerate() {
        let name = table[(c - b'a') as usize];
        let mark = if k + 1 == n { "ˈ" } else { "ˌ" };
        let pos = name.find(|c: char| "aeiouɛ".contains(c)).unwrap_or(0);
        out.push_str(&name[..pos]);
        out.push_str(mark);
        out.push_str(&name[pos..]);
    }
    out
}

#[derive(Clone, Copy)]
struct Ph {
    s: &'static str,
    vowel: bool,
    schwa: bool,
}
const fn c(s: &'static str) -> Ph {
    Ph { s, vowel: false, schwa: false }
}
const fn v(s: &'static str) -> Ph {
    Ph { s, vowel: true, schwa: false }
}

/// Letters -> phones with espeak's symbols and stress marks.
fn realize(w: &[u8], schwa: &[bool], stress: Stress) -> String {
    let n = w.len();
    let at = |i: usize| -> u8 { if i < n { w[i] } else { b'#' } };
    let mut ph: Vec<Ph> = Vec::with_capacity(n + 2);
    let mut i = 0;
    while i < n {
        let ch = w[i];
        let nx = at(i + 1);
        // doubled consonants: one sound (allah, massa); nng/nny keep the n (lainnya)
        if !is_vowel(ch) && nx == ch && !(ch == b'n' && matches!(at(i + 2), b'g' | b'y')) {
            i += 1;
            continue;
        }
        match ch {
            b'a' => {
                if nx == b'i' {
                    ph.push(v("aɪ"));
                    i += 1;
                } else if nx == b'u' {
                    ph.push(v("aʊ"));
                    i += 1;
                } else {
                    ph.push(v("a"));
                }
            }
            b'e' => {
                if schwa[i] {
                    ph.push(Ph { s: "ə", vowel: true, schwa: true });
                } else {
                    ph.push(v("ɛ"));
                }
            }
            b'i' => ph.push(v("i")),
            b'o' => {
                if nx == b'e' && !(i == 1 && w[0] == b'k') {
                    // old spelling oe = u (Soekarno, Soeharto); ko-e- is a prefix (koefisien)
                    ph.push(v("u"));
                    i += 1;
                } else if nx == b'r' {
                    ph.push(v("ɔ"));
                } else {
                    ph.push(v("o"));
                }
            }
            b'u' => ph.push(v("u")),
            b'b' => {
                if nx == b'h' {
                    i += 1; // bhakti, bhayangkara
                }
                ph.push(c("b"));
            }
            // names: cl, cr are kl, kr (Clara, Cristiano; not after n: kinclong, muncrat)
            b'c' if matches!(nx, b'l' | b'r') && (i == 0 || w[i - 1] != b'n') => ph.push(c("k")),
            // c before a stop, a nasal or s is k: names only (Auckland, Rockhampton)
            b'c' if matches!(nx, b'b' | b'c' | b'd' | b'f' | b'g' | b'j' | b'k' | b'm' | b'n' | b'p' | b'q' | b's' | b't' | b'v' | b'z') && w.iter().any(|&x| is_vowel(x)) => {
                if nx == b'k' {
                    i += 1;
                }
                ph.push(c("k"));
            }
            b'c' => {
                if nx == b'h' {
                    i += 1; // ch: English loans (chat) and old spelling
                }
                ph.push(c("tʃ"));
            }
            b'd' => {
                if nx == b'h' {
                    i += 1; // dharma, Yudhoyono
                }
                ph.push(c("d"));
            }
            b'f' => ph.push(c("f")),
            b'g' => {
                if nx == b'h' {
                    i += 1; // ghaib
                }
                ph.push(c("ɡ"));
            }
            b'h' => ph.push(c("h")),
            b'j' => ph.push(c("dʒ")),
            b'k' => {
                if nx == b'h' {
                    ph.push(c("x"));
                    i += 1;
                } else {
                    ph.push(c("k"));
                }
            }
            b'l' => ph.push(c("l")),
            b'm' => ph.push(c("m")),
            b'n' => {
                if nx == b'g' {
                    ph.push(c("ŋ"));
                    i += 1;
                    if at(i + 1) == b'g' {
                        ph.push(c("ɡ"));
                        i += 1;
                    }
                } else if nx == b'y' {
                    ph.push(c("ɲ"));
                    i += 1;
                } else {
                    // bank, tank
                    ph.push(c(if nx == b'k' && i + 2 == w.len() { "ŋ" } else { "n" }));
                }
            }
            b'p' => {
                if nx == b'h' {
                    ph.push(c("f"));
                    i += 1;
                } else {
                    ph.push(c("p"));
                }
            }
            b'q' => ph.push(c("k")),
            b'r' => ph.push(c("r")),
            b's' => {
                // sy before a vowel, and in Arabic words before a consonant (syarat, masyhur; not system, jessy)
                if nx == b'h' || nx == b'y' && w.get(i + 2).is_some_and(|x| b"aeiou".contains(x) || i > 0 && !is_vowel(*x) && at(i + 3) != b's') {
                    ph.push(c("ʃ"));
                    i += 1;
                } else {
                    ph.push(c("s"));
                }
            }
            b't' => {
                if nx == b'h' {
                    i += 1; // Thamrin, Athena
                }
                ph.push(c("t"));
            }
            b'v' => ph.push(c("v")),
            b'w' => ph.push(c("w")),
            b'x' => {
                ph.push(c("k"));
                ph.push(c("s"));
            }
            b'y' => ph.push(c("j")),
            b'z' => ph.push(c("z")),
            _ => {}
        }
        i += 1;
    }
    // stress
    let vowels: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.vowel).map(|(k, _)| k).collect();
    let nsyl = vowels.len();
    let mut primary = if nsyl >= 2 { nsyl - 2 } else { 0 };
    if nsyl >= 2 && ph[vowels[primary]].schwa && !ph[vowels[nsyl - 1]].schwa {
        primary = nsyl - 1;
    }
    let mut marks: Vec<&'static str> = vec![""; nsyl];
    match stress {
        Stress::None => {}
        Stress::Secondary => marks[primary] = "ˌ",
        Stress::Primary => {
            marks[primary] = "ˈ";
            // secondary stress on every second non-schwa syllable before the primary
            let mut count = 0;
            for k in (0..primary).rev() {
                if ph[vowels[k]].schwa {
                    continue;
                }
                count += 1;
                if count % 2 == 0 {
                    marks[k] = "ˌ";
                }
            }
        }
    }
    let mut out = String::with_capacity(n * 2 + 4);
    let mut k = 0;
    for p in &ph {
        if p.vowel {
            out.push_str(marks[k]);
            k += 1;
        }
        out.push_str(p.s);
    }
    out
}

/// Sentence pass: nothing cross-word in Indonesian.
pub fn join(_outs: &mut [Out]) {}

// ---------------------------------------------------------------- numbers ----

const ONES: [&str; 10] = ["nol", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = n / 100;
    let r = n % 100;
    if h == 1 {
        out.push("seratus".into());
    } else if h > 1 {
        out.push(ONES[h as usize].into());
        out.push("ratus".into());
    }
    if r == 0 {
        if n == 0 {
            out.push("nol".into());
        }
    } else if r < 10 {
        out.push(ONES[r as usize].into());
    } else if r == 10 {
        out.push("sepuluh".into());
    } else if r == 11 {
        out.push("sebelas".into());
    } else if r < 20 {
        out.push(ONES[(r - 10) as usize].into());
        out.push("belas".into());
    } else {
        out.push(ONES[(r / 10) as usize].into());
        out.push("puluh".into());
        if r % 10 > 0 {
            out.push(ONES[(r % 10) as usize].into());
        }
    }
}

/// Cardinal number words (seratus, seribu, dua puluh satu, satu juta).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["nol".into()];
    }
    let mut out = Vec::new();
    const SCALES: [(u128, &str); 5] = [
        (1_000_000_000_000_000, "kuadriliun"),
        (1_000_000_000_000, "triliun"),
        (1_000_000_000, "miliar"),
        (1_000_000, "juta"),
        (1_000, "ribu"),
    ];
    let mut rest = n;
    for (val, name) in SCALES {
        let q = rest / val;
        if q > 0 {
            if q == 1 && val == 1_000 {
                out.push("seribu".into());
            } else {
                below_1000(q, &mut out);
                out.push(name.into());
            }
            rest %= val;
        }
    }
    if rest > 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "persen",
        '$' => "dolar",
        '€' => "euro",
        '£' => "paun sterling",
        '&' => "dan",
        '+' => "plus",
        '@' => "at",
        '°' => "derajat",
        '=' => "sama dengan",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn consonants_and_digraphs() {
        for (w, p) in [
            ("cara", "tʃˈara"),
            ("juga", "dʒˈuɡa"),
            ("banyak", "bˈaɲaʔ"),
            ("orang", "ˈɔraŋ"),
            ("menggunakan", "məŋɡunˈakan"),
            ("bangun", "bˈaŋun"),
            ("syarat", "ʃˈarat"),
            ("khusus", "xˈusus"),
            ("saya", "sˈaja"),
            ("tidak", "tˈidaʔ"),
            ("allah", "ˈalah"),
            ("taksi", "tˈaksi"),
            ("zaman", "zˈaman"),
            ("video", "vidˈɛo"),
            ("film", "fˈilm"),
            ("quran", "kˈuran"),
            ("auckland", "ˈaʊkland"),
            ("rockhampton", "rokhˈampton"),
            ("kinclong", "kˈintʃloŋ"),
            ("mary", "mˈari"),
            ("tommy", "tˈomi"),
            ("monkey", "mˈonkɛj"),
            ("kelly", "kˈɛli"),
            ("henry", "hˈɛnri"),
            ("wendy", "wˈɛndi"),
            ("sexy", "sˈɛksi"),
            ("lily", "lˈili"),
            ("party", "pˈarti"),
            ("hobby", "hˈobi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn written_e_accents() {
        // EYD V: ê is ə; é and è are the two e sounds
        for (w, p) in [("têras", "tərˈas"), ("sêrang", "sərˈaŋ"), ("sĕrang", "sərˈaŋ")] {
            assert_eq!(word(w), p, "{w}");
        }
        assert_eq!(word("apél").replace('ɛ', "e"), "ˈapel");
    }

    #[test]
    fn rulers() {
        for (t, r) in [
            ("Paus Yohanes Paulus II wafat", Some("Paus Yohanes Paulus kedua wafat")),
            ("Ratu Elizabeth II", Some("Ratu Elizabeth kedua")),
            ("Sultan Hamengkubuwono X", Some("Sultan Hamengkubuwono kesepuluh")),
            ("Raja Karl I", Some("Raja Karl pertama")),
            ("Bab II", Some("Bab 2")),
            ("Pelabuhan Dumai II", None),
        ] {
            assert_eq!(super::prenormalize(t, false).as_deref(), r, "{t}");
        }
    }

    #[test]
    fn vowels_and_diphthongs() {
        for (w, p) in [
            ("pulau", "pˈulaʊ"),
            ("sampai", "sˈampaɪ"),
            ("amboi", "ambˈoi"),
            ("koboi", "kobˈoi"),
            ("dia", "dˈia"),
            ("dunia", "dunˈia"),
            ("keluarga", "kəluˈarɡa"),
            ("saat", "sˈaat"),
            ("kota", "kˈota"),
            ("nomor", "nˈomɔr"),
            ("korban", "kˈɔrban"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn learned_words() {
        for (w, p) in [
            ("reduksi", "rɛdˈuksi"),
            ("turbulensi", "tˌurbulˈɛnsi"),
            ("degenerasi", "dˌɛɡɛnərˈasi"),
            ("stasioner", "stˌasiˈonɛr"),
            ("intervensi", "intərvˈɛnsi"),
            ("koperasi", "kopərˈasi"),
            ("mengatasi", "məŋatˈasi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn text_pass() {
        for (a, ms, b) in [
            ("Rp 2,5 juta", false, "2,5 juta rupiah"),
            ("US$100", false, "100 dolar Amerika"),
            ("buku2 dan anak2nya", false, "buku-buku dan anak-anaknya"),
            ("buku2 dan orang2", true, "buku-buku dan orang-orang"),
            ("Web2.0 win2k beruang2", true, "Web2.0 win2k beruang-beruang"),
            ("Perang Dunia II", false, "Perang Dunia kedua"),
            ("25°C", false, "25 derajat Celsius"),
            ("1/2, 3/4", false, "setengah, 3 per 4"),
            ("5-10 orang", false, "5 sampai 10 orang"),
            ("Dr. Sutomo", false, "doktor Sutomo"),
            ("tanggal 17/8/1945", false, "tanggal 17/8/1945"),
            ("RM15.50", true, "15 ringgit 50 sen"),
            ("31/8/1957", true, "31 Ogos 1957"),
            ("pukul 10.30", true, "pukul 10 30"),
            ("012-3456789", true, "0 1 2 3 4 5 6 7 8 9"),
        ] {
            assert_eq!(super::prenormalize(a, ms).unwrap_or(a.into()), b, "{a}");
        }
    }

    #[test]
    fn schwa_vs_e() {
        for (w, p) in [
            ("mereka", "mərˈɛka"),
            ("memang", "mˈɛmaŋ"),
            ("dekat", "dəkˈat"),
            ("kesehatan", "kəsɛhˈatan"),
            ("sehingga", "səhˈiŋɡa"),
            ("memperoleh", "məmpərˈolɛh"),
            ("tersebut", "tərsəbˈut"),
            ("sumber", "sˈumbər"),
            ("presiden", "prɛsˈidɛn"),
            ("ekonomi", "ˌɛkonˈomi"),
            ("empat", "əmpˈat"),
            ("enam", "ənˈam"),
            ("lewat", "lˈɛwat"),
            ("keren", "kərˈɛn"),
            ("teknologi", "tˌɛknolˈoɡi"),
            ("sepeda", "səpˈɛda"),
            ("proses", "prˈosɛs"),
            ("oleh", "ˈolɛh"),
            ("kakek", "kˈakɛk"),
            ("sistem", "sˈistəm"),
            ("mengerti", "məŋərtˈi"),
            ("penelitian", "pənəlitˈian"),
            ("ke", "kə"),
            ("perempuan", "pərəmpˈuan"),
            // -kah / -pun are particles: the stem keeps its own e (boleh is bolɛh, not bolǝh)
            ("bolehkah", "bolˈɛhkah"),
            ("boleh", "bˈolɛh"),
            ("meskipun", "məskˈipun"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress() {
        for (w, p) in [
            ("telah", "təlˈah"),
            ("benar", "bənˈar"),
            ("beberapa", "bəbərˈapa"),
            ("manusia", "mˌanusˈia"),
            ("universitas", "ˌunivərsˈitas"),
            ("memperhatikan", "məmpərhatˈikan"),
            ("internasional", "intərnˌasiˈonal"),
            ("yang", "jaŋ"),
            ("dari", "dˌari"),
            ("rumahnya", "rumˈahɲa"),
            ("orang-orang", "ˈɔraŋ ˈɔraŋ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn abbreviations() {
        assert_eq!(word("yg"), "jaŋ");
        assert_eq!(word("dll"), "dan lˈaɪn lˈaɪn");
        assert_eq!(word("tv"), "tˌefˈe");
        assert_eq!(word("rp"), "rupˈiah");
    }

    #[test]
    fn table_sorted() {
        for w in super::E_TABLE.windows(2) {
            assert!(w[0].0 < w[1].0, "{} >= {}", w[0].0, w[1].0);
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["nol"]);
        assert_eq!(cardinal(11), vec!["sebelas"]);
        assert_eq!(cardinal(15).join(" "), "lima belas");
        assert_eq!(cardinal(21).join(" "), "dua puluh satu");
        assert_eq!(cardinal(100), vec!["seratus"]);
        assert_eq!(cardinal(1000), vec!["seribu"]);
        assert_eq!(cardinal(1500).join(" "), "seribu lima ratus");
        assert_eq!(cardinal(2024).join(" "), "dua ribu dua puluh empat");
        assert_eq!(cardinal(100_000).join(" "), "seratus ribu");
        assert_eq!(cardinal(1_000_000).join(" "), "satu juta");
        assert_eq!(cardinal(2_000_000_000).join(" "), "dua miliar");
    }
}
