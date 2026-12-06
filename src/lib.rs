//! polyg2p: fast multilingual grapheme-to-phoneme conversion for TTS.
//!
//! Output follows espeak-ng's IPA conventions (as normalized by BlueTTS) so it is
//! a drop-in replacement for models trained on espeak phonemes, while fixing the
//! pronunciations espeak gets wrong. Apache-2.0; contains no espeak code or data.

pub mod de;
pub mod en;
pub mod en_accent;
pub mod es;
pub mod fold;
pub mod hetero;
pub mod homograph;
pub mod tagger;
pub mod polyphone;
pub mod it;
pub mod lexicon;
pub mod nn;
pub mod num;
pub mod norm;
pub mod ru;
pub mod spell;
pub mod text;
pub mod fr;
pub mod pt;
pub mod pl;
pub mod uk;
pub mod tr;
pub mod lb;
pub mod be;
pub mod mn;
pub mod la;
pub mod eo;
pub mod ms;
pub mod tl;
pub mod sq;
pub mod az;
pub mod uz;
pub mod kk;
pub mod hy;
pub mod ka;
pub mod vi;
pub mod ko;
pub mod nl;
pub mod cs;
pub mod el;
pub mod ro;
pub mod hu;
pub mod fi;
mod fi_ctx;
mod fi_verbs;
pub mod sv;
pub mod id;
pub mod ca;
pub mod ar;
pub mod am;
pub mod ti;
pub mod sw;
pub mod ha;
pub mod zu;
pub mod xh;
pub mod af;
pub mod rw;
pub mod sn;
pub mod om;
pub mod bg;
pub mod da;
pub mod et;
pub mod hr;
pub mod lt;
pub mod lv;
pub mod sk;
pub mod sl;
pub mod indic;
pub mod dravid;
pub mod hi;
pub mod mr;
pub mod ne;
pub mod bn;
pub mod pa;
pub mod gu;
pub mod ta;
pub mod te;
pub mod kn;
pub mod ml;
pub mod si;


use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use text::Tok;

/// Top-level domains after a spoken "dot".
const TLD: &[&str] = &["com", "org", "net", "edu", "gov", "io", "co", "de", "fr", "it", "es", "uk", "nl", "ru", "info", "eu", "ch", "at", "br", "pt", "se", "pl", "cz", "il", "tv", "me", "ai", "dev", "app", "html", "htm", "php", "pdf", "jpg", "png", "txt", "mp3", "mp4", "zip", "exe", "js", "py", "rs"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    Es,
    It,
    De,
    Ru,
    Fr,
    Pt,
    Pl,
    Uk,
    Tr,
    Nl,
    Cs,
    El,
    Ro,
    Hu,
    Fi,
    Sv,
    Id,
    Ca,
    Ar,
    /// Amharic (Ge'ez script)
    Am,
    Bg,
    Da,
    Et,
    Hr,
    Lt,
    Lv,
    Sk,
    Sl,
    /// Tigrinya (Ge'ez script)
    Ti,
    Sw,
    Ha,
    Zu,
    Xh,
    Af,
    Rw,
    Sn,
    Om,
    Hi,
    Mr,
    Ne,
    Bn,
    Pa,
    Gu,
    Ta,
    Te,
    Kn,
    Ml,
    Si,
    Lb,
    Be,
    Mn,
    La,
    Eo,
    Ms,
    Tl,
    Sq,
    Az,
    Uz,
    Kk,
    Hy,
    Ka,
    Vi,
    Ko,
    /// Latin American Spanish (espeak's es-419): seseo, yeísmo
    EsLa,
    /// Levantine Arabic: generic, Lebanese, Syrian, Jordanian, Palestinian urban and rural
    ArLev,
    ArLb,
    ArSy,
    ArJo,
    ArPs,
    ArPsRural,
    /// English accents: the American engine plus `en_accent` (Southern British,
    /// Australian, New Zealand, Indian, Scottish, Irish, Canadian)
    EnGb,
    EnAu,
    EnNz,
    EnIn,
    EnSc,
    EnIe,
    EnCa,
}

impl Lang {
    /// Why a language code is deliberately not served here (Hebrew and Yiddish have their own engines).
    pub fn unsupported(s: &str) -> Option<&'static str> {
        match s.to_ascii_lowercase().as_str() {
            "he" | "heb" | "iw" | "he-il" | "hep" => Some("not supported: Hebrew is not part of polyg2p, use RenikudPlus"),
            "yi" | "yid" | "ji" => Some("not supported: Yiddish is not part of polyg2p, use its own engine (phonikud-yi)"),
            _ => None,
        }
    }

    pub fn parse(s: &str) -> Option<Lang> {
        match s.to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en_us" | "eng" => Some(Lang::En),
            "en-gb" | "en_gb" | "en-uk" | "en_uk" | "en-gb-x-rp" => Some(Lang::EnGb),
            "en-au" | "en_au" => Some(Lang::EnAu),
            "en-nz" | "en_nz" => Some(Lang::EnNz),
            "en-in" | "en_in" => Some(Lang::EnIn),
            "en-sc" | "en_sc" | "en-gb-scotland" | "en_gb_scotland" | "en-scotland" | "en_scotland" => Some(Lang::EnSc),
            "en-ie" | "en_ie" => Some(Lang::EnIe),
            "en-ca" | "en_ca" => Some(Lang::EnCa),
            "es" | "es-es" | "spa" => Some(Lang::Es),
            "es-419" | "es-la" | "es-mx" | "es-ar" | "es-us" | "es-co" | "es-cl" | "es-pe" | "es-ve" | "es-419-sys" => Some(Lang::EsLa),
            "it" | "it-it" | "ita" => Some(Lang::It),
            "de" | "ge" | "de-de" | "deu" | "ger" => Some(Lang::De),
            "ru" | "ru-ru" | "rus" => Some(Lang::Ru),
            "fr" | "fr-fr" | "fra" | "fre" => Some(Lang::Fr),
            "pt" | "pt-br" | "por" => Some(Lang::Pt),
            "pl" | "pol" => Some(Lang::Pl),
            "uk" | "ukr" => Some(Lang::Uk),
            "tr" | "tur" => Some(Lang::Tr),
            "nl" | "nld" | "dut" => Some(Lang::Nl),
            "cs" | "ces" | "cze" => Some(Lang::Cs),
            "el" | "ell" | "gre" => Some(Lang::El),
            "ro" | "ron" | "rum" => Some(Lang::Ro),
            "hu" | "hun" => Some(Lang::Hu),
            "fi" | "fin" => Some(Lang::Fi),
            "sv" | "swe" => Some(Lang::Sv),
            "id" | "ind" => Some(Lang::Id),
            "ca" | "cat" => Some(Lang::Ca),
            "ar" | "ara" | "arb" => Some(Lang::Ar),
            "apc" | "ar-lev" => Some(Lang::ArLev),
            "ar-lb" | "apc-lb" => Some(Lang::ArLb),
            "ar-sy" | "apc-sy" => Some(Lang::ArSy),
            "ar-jo" | "ajp" | "ajp-jo" => Some(Lang::ArJo),
            "ar-ps" | "ajp-ps" => Some(Lang::ArPs),
            "ar-ps-rural" | "ajp-ps-rural" => Some(Lang::ArPsRural),
            "am" | "amh" | "am-et" | "am_et" => Some(Lang::Am),
            "bg" | "bul" => Some(Lang::Bg),
            "da" | "dan" => Some(Lang::Da),
            "et" | "est" => Some(Lang::Et),
            "hr" | "hrv" => Some(Lang::Hr),
            "lt" | "lit" => Some(Lang::Lt),
            "lv" | "lav" => Some(Lang::Lv),
            "sk" | "slk" => Some(Lang::Sk),
            "sl" | "slv" => Some(Lang::Sl),
            "sw" | "swa" => Some(Lang::Sw),
            "ha" | "hau" => Some(Lang::Ha),
            "zu" | "zul" => Some(Lang::Zu),
            "xh" | "xho" => Some(Lang::Xh),
            "af" | "afr" => Some(Lang::Af),
            "rw" | "kin" => Some(Lang::Rw),
            "sn" | "sna" => Some(Lang::Sn),
            "om" | "orm" => Some(Lang::Om),
            "ti" | "tir" | "ti-er" | "ti_er" | "ti-et" | "ti_et" => Some(Lang::Ti),
            "hi" | "hin" => Some(Lang::Hi),
            "mr" | "mar" => Some(Lang::Mr),
            "ne" | "nep" => Some(Lang::Ne),
            "bn" | "ben" => Some(Lang::Bn),
            "pa" | "pan" => Some(Lang::Pa),
            "gu" | "guj" => Some(Lang::Gu),
            "ta" | "tam" => Some(Lang::Ta),
            "te" | "tel" => Some(Lang::Te),
            "kn" | "kan" => Some(Lang::Kn),
            "ml" | "mal" => Some(Lang::Ml),
            "si" | "sin" => Some(Lang::Si),
            "ko" | "kor" => Some(Lang::Ko),
            "vi" | "vie" => Some(Lang::Vi),
            "ka" | "kat" => Some(Lang::Ka),
            "hy" | "hye" => Some(Lang::Hy),
            "kk" | "kaz" => Some(Lang::Kk),
            "uz" | "uzb" => Some(Lang::Uz),
            "az" | "aze" => Some(Lang::Az),
            "sq" | "sqi" | "als" => Some(Lang::Sq),
            "tl" | "tgl" | "fil" => Some(Lang::Tl),
            "ms" | "msa" | "zsm" | "may" => Some(Lang::Ms),
            "eo" | "epo" => Some(Lang::Eo),
            "la" | "lat" => Some(Lang::La),
            "mn" | "mon" | "khk" => Some(Lang::Mn),
            "be" | "bel" => Some(Lang::Be),
            "lb" | "ltz" => Some(Lang::Lb),
            _ => None,
        }
    }
}

impl Lang {
    /// The Arabic variety a code selects (`None` for other languages).
    pub fn ar_dialect(self) -> Option<ar::Dialect> {
        Some(match self {
            Lang::Ar => ar::Dialect::Msa,
            Lang::ArLev => ar::Dialect::Lev,
            Lang::ArLb => ar::Dialect::Lebanese,
            Lang::ArSy => ar::Dialect::Syrian,
            Lang::ArJo => ar::Dialect::Jordanian,
            Lang::ArPs => ar::Dialect::PalUrban,
            Lang::ArPsRural => ar::Dialect::PalRural,
            _ => return None,
        })
    }

    /// The engine a dialect code runs on (es-419 uses the Spanish rules).
    pub fn base(self) -> Lang {
        match self {
            Lang::EsLa => Lang::Es,
            l if l.accent().is_some() => Lang::En,
            l => l,
        }
    }

    /// The English accent a dialect code selects (`None` for plain `en` and other languages).
    pub fn accent(self) -> Option<en_accent::Accent> {
        use en_accent::Accent::*;
        Some(match self {
            Lang::EnGb => Gb,
            Lang::EnAu => Au,
            Lang::EnNz => Nz,
            Lang::EnIn => In,
            Lang::EnSc => Sc,
            Lang::EnIe => Ie,
            Lang::EnCa => Ca,
            _ => return None,
        })
    }

    /// Every language code the crate knows, in a stable order.
    pub const ALL: &[Lang] = &[Lang::En, Lang::EnGb, Lang::EnAu, Lang::EnNz, Lang::EnIn, Lang::EnSc, Lang::EnIe, Lang::EnCa, Lang::Es, Lang::EsLa, Lang::It, Lang::De, Lang::Ru, Lang::Fr, Lang::Pt, Lang::Pl, Lang::Uk, Lang::Tr, Lang::Nl, Lang::Cs, Lang::El, Lang::Ro, Lang::Hu, Lang::Fi, Lang::Sv, Lang::Id, Lang::Ca, Lang::Ar, Lang::ArLev, Lang::ArLb, Lang::ArSy, Lang::ArJo, Lang::ArPs, Lang::ArPsRural, Lang::Am, Lang::Bg, Lang::Da, Lang::Et, Lang::Hr, Lang::Lt, Lang::Lv, Lang::Sk, Lang::Sl, Lang::Ti, Lang::Sw, Lang::Ha, Lang::Zu, Lang::Xh, Lang::Af, Lang::Rw, Lang::Sn, Lang::Om, Lang::Hi, Lang::Mr, Lang::Ne, Lang::Bn, Lang::Pa, Lang::Gu, Lang::Ta, Lang::Te, Lang::Kn, Lang::Ml, Lang::Si, Lang::Ko, Lang::Lb, Lang::Be, Lang::Mn, Lang::La, Lang::Eo, Lang::Ms, Lang::Tl, Lang::Sq, Lang::Az, Lang::Uz, Lang::Kk, Lang::Hy, Lang::Ka, Lang::Vi];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::EsLa => "es-419",
            Lang::EnGb => "en-gb",
            Lang::EnAu => "en-au",
            Lang::EnNz => "en-nz",
            Lang::EnIn => "en-in",
            Lang::EnSc => "en-sc",
            Lang::EnIe => "en-ie",
            Lang::EnCa => "en-ca",
            Lang::It => "it",
            Lang::De => "de",
            Lang::Ru => "ru",
            Lang::Fr => "fr",
            Lang::Pt => "pt",
            Lang::Pl => "pl",
            Lang::Uk => "uk",
            Lang::Tr => "tr",
            Lang::Nl => "nl",
            Lang::Cs => "cs",
            Lang::El => "el",
            Lang::Ro => "ro",
            Lang::Hu => "hu",
            Lang::Fi => "fi",
            Lang::Sv => "sv",
            Lang::Id => "id",
            Lang::Ca => "ca",
            Lang::Ar => "ar",
            Lang::ArLev => "ar-lev",
            Lang::ArLb => "ar-lb",
            Lang::ArSy => "ar-sy",
            Lang::ArJo => "ar-jo",
            Lang::ArPs => "ar-ps",
            Lang::ArPsRural => "ar-ps-rural",
            Lang::Am => "am",
            Lang::Bg => "bg",
            Lang::Da => "da",
            Lang::Et => "et",
            Lang::Hr => "hr",
            Lang::Lt => "lt",
            Lang::Lv => "lv",
            Lang::Sk => "sk",
            Lang::Sl => "sl",
            Lang::Ti => "ti",
            Lang::Sw => "sw",
            Lang::Ha => "ha",
            Lang::Zu => "zu",
            Lang::Xh => "xh",
            Lang::Af => "af",
            Lang::Rw => "rw",
            Lang::Sn => "sn",
            Lang::Om => "om",
            Lang::Hi => "hi",
            Lang::Mr => "mr",
            Lang::Ne => "ne",
            Lang::Bn => "bn",
            Lang::Pa => "pa",
            Lang::Gu => "gu",
            Lang::Ta => "ta",
            Lang::Te => "te",
            Lang::Kn => "kn",
            Lang::Ml => "ml",
            Lang::Si => "si",
            Lang::Lb => "lb",
            Lang::Be => "be",
            Lang::Mn => "mn",
            Lang::La => "la",
            Lang::Eo => "eo",
            Lang::Ms => "ms",
            Lang::Tl => "tl",
            Lang::Sq => "sq",
            Lang::Az => "az",
            Lang::Uz => "uz",
            Lang::Kk => "kk",
            Lang::Hy => "hy",
            Lang::Ka => "ka",
            Lang::Vi => "vi",
            Lang::Ko => "ko",
        }
    }

    /// The Brahmic-script languages, whose words contain viramas and joiners (see `text::tokenize_for`).
    pub fn is_indic(self) -> bool {
        matches!(self, Lang::Hi | Lang::Mr | Lang::Ne | Lang::Bn | Lang::Pa | Lang::Gu | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml | Lang::Si)
    }

    /// Languages whose own script is not Latin and that new text mixes with Latin words (see `push_word`).
    pub fn is_non_latin(self) -> bool {
        self.is_indic() || matches!(self, Lang::Ko | Lang::Ka | Lang::Hy | Lang::Be | Lang::Kk | Lang::Mn)
    }

    /// Does this build have a working engine for the language (stubs return false)?
    pub fn implemented(self) -> bool {
        match self {
            Lang::En | Lang::Es | Lang::EsLa | Lang::It | Lang::De | Lang::Ru => true,
            Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => true,
            Lang::Fr => fr::IMPLEMENTED,
            Lang::Pt => pt::IMPLEMENTED,
            Lang::Pl => pl::IMPLEMENTED,
            Lang::Uk => uk::IMPLEMENTED,
            Lang::Tr => tr::IMPLEMENTED,
            Lang::Nl => nl::IMPLEMENTED,
            Lang::Cs => cs::IMPLEMENTED,
            Lang::El => el::IMPLEMENTED,
            Lang::Ro => ro::IMPLEMENTED,
            Lang::Hu => hu::IMPLEMENTED,
            Lang::Fi => fi::IMPLEMENTED,
            Lang::Sv => sv::IMPLEMENTED,
            Lang::Id => id::IMPLEMENTED,
            Lang::Ca => ca::IMPLEMENTED,
            Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural => ar::IMPLEMENTED,
            Lang::Am => am::IMPLEMENTED,
            Lang::Bg => bg::IMPLEMENTED,
            Lang::Da => da::IMPLEMENTED,
            Lang::Et => et::IMPLEMENTED,
            Lang::Hr => hr::IMPLEMENTED,
            Lang::Lt => lt::IMPLEMENTED,
            Lang::Lv => lv::IMPLEMENTED,
            Lang::Sk => sk::IMPLEMENTED,
            Lang::Sl => sl::IMPLEMENTED,
            Lang::Ti => ti::IMPLEMENTED,
            Lang::Sw => sw::IMPLEMENTED,
            Lang::Ha => ha::IMPLEMENTED,
            Lang::Zu => zu::IMPLEMENTED,
            Lang::Xh => xh::IMPLEMENTED,
            Lang::Af => af::IMPLEMENTED,
            Lang::Rw => rw::IMPLEMENTED,
            Lang::Sn => sn::IMPLEMENTED,
            Lang::Om => om::IMPLEMENTED,
            Lang::Hi => hi::IMPLEMENTED,
            Lang::Mr => mr::IMPLEMENTED,
            Lang::Ne => ne::IMPLEMENTED,
            Lang::Bn => bn::IMPLEMENTED,
            Lang::Pa => pa::IMPLEMENTED,
            Lang::Gu => gu::IMPLEMENTED,
            Lang::Ta => ta::IMPLEMENTED,
            Lang::Te => te::IMPLEMENTED,
            Lang::Kn => kn::IMPLEMENTED,
            Lang::Ml => ml::IMPLEMENTED,
            Lang::Si => si::IMPLEMENTED,
            Lang::Lb => lb::IMPLEMENTED,
            Lang::Be => be::IMPLEMENTED,
            Lang::Mn => mn::IMPLEMENTED,
            Lang::La => la::IMPLEMENTED,
            Lang::Eo => eo::IMPLEMENTED,
            Lang::Ms => ms::IMPLEMENTED,
            Lang::Tl => tl::IMPLEMENTED,
            Lang::Sq => sq::IMPLEMENTED,
            Lang::Az => az::IMPLEMENTED,
            Lang::Uz => uz::IMPLEMENTED,
            Lang::Kk => kk::IMPLEMENTED,
            Lang::Hy => hy::IMPLEMENTED,
            Lang::Ka => ka::IMPLEMENTED,
            Lang::Vi => vi::IMPLEMENTED,
            Lang::Ko => ko::IMPLEMENTED,
        }
    }
}

#[doc(hidden)]
pub fn fold_for_test(s: &str) -> String {
    fold::fold(s)
}

/// One output word: its phonemes plus the punctuation that follows it.
#[derive(Debug, Clone, Default)]
pub struct Out {
    pub ph: String,
    pub punct: String,
    /// a pause (punctuation) follows: blocks cross-word assimilation
    pub pause_after: bool,
    /// source word (lower-case), for context rules
    pub src: String,
    /// the source word starts with an upper-case letter (feature of the heteronym model)
    pub cap: bool,
}

/// The G2P engine. Language resources load lazily on first use.
pub struct G2p {
    data_dir: Option<PathBuf>,
    en: OnceLock<en::English>,
    de: OnceLock<de::German>,
    it: OnceLock<it::Italian>,
    ru: OnceLock<ru::Russian>,
    poly: [OnceLock<Option<polyphone::Polyphone>>; 3],
    am: OnceLock<am::Gem>,
    /// optional Arabic diacritization taggers: MSA (`ar-msa.g2p`) and Levantine (`ar-lev.g2p`)
    ar: [OnceLock<Option<tagger::Tagger>>; 2],
}

/// `‘` between two letters becomes `'` (it would otherwise split the word).
fn mid_word_quote(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    cs.iter()
        .enumerate()
        .map(|(i, &c)| if c == '\u{2018}' && i > 0 && cs[i - 1].is_alphabetic() && cs.get(i + 1).map_or(false, |d| d.is_alphabetic()) { '\'' } else { c })
        .collect()
}

impl G2p {
    /// `data_dir` holds optional lexicon/model files (`en.lex`, `en.g2p`, `de.lex`, ...).
    /// Without it, each language falls back to its built-in resources and rules.
    pub fn new(data_dir: Option<&Path>) -> Self {
        let _ = DATA_DIR.set(data_dir.map(|p| p.to_path_buf()));
        G2p { data_dir: data_dir.map(|p| p.to_path_buf()), en: OnceLock::new(), de: OnceLock::new(), it: OnceLock::new(), ru: OnceLock::new(), poly: [OnceLock::new(), OnceLock::new(), OnceLock::new()], am: OnceLock::new(), ar: [OnceLock::new(), OnceLock::new()] }
    }

    fn file(&self, name: &str) -> Option<PathBuf> {
        let p = self.data_dir.as_ref()?.join(name);
        p.exists().then_some(p)
    }

    pub fn english(&self) -> &en::English {
        self.en.get_or_init(|| {
            // POLYG2P_EN_MODEL=large picks the bigger, slower, more accurate OOV model
            let large = std::env::var("POLYG2P_EN_MODEL").is_ok_and(|v| v == "large");
            let model = if large { self.file("en-large.g2p").or_else(|| self.file("en.g2p")) } else { self.file("en.g2p") };
            let mut en = en::English::load(self.file("en.lex").as_deref(), model.as_deref());
            // the optional sentence-level heteronym model; POLYG2P_EN_HOMOGRAPH=off keeps the context rules only
            if std::env::var("POLYG2P_EN_HOMOGRAPH").map_or(true, |v| v != "off") {
                if let Some(p) = self.file("en_homograph.g2p") {
                    en.load_homograph(&p);
                }
            }
            en
        })
    }
    pub fn german(&self) -> &de::German {
        self.de.get_or_init(|| de::German::load(self.file("de.lex").as_deref(), self.file("de.g2p").as_deref()))
    }
    pub fn italian(&self) -> &it::Italian {
        self.it.get_or_init(|| it::Italian::load(self.file("it.lex").as_deref()))
    }

    /// The Arabic diacritization tagger for a variety: `ar-msa.g2p` for MSA, `ar-lev.g2p` for the
    /// Levantine dialects, each falling back to the other when its file is missing.
    pub fn arabic_tagger(&self, d: ar::Dialect) -> Option<&tagger::Tagger> {
        let load = |k: usize| {
            self.ar[k].get_or_init(|| self.file(["ar-msa.g2p", "ar-lev.g2p"][k]).and_then(|p| tagger::Tagger::open(&p).ok())).as_ref()
        };
        let k = usize::from(d != ar::Dialect::Msa);
        load(k).or_else(|| load(1 - k))
    }

    pub fn russian(&self) -> &ru::Russian {
        self.ru.get_or_init(|| {
            // Latin-script words inside Russian text go to the English engine (not espeak)
            let en = std::sync::Arc::new(en::English::load(self.file("en.lex").as_deref(), self.file("en.g2p").as_deref()));
            ru::Russian::load(self.data_dir.as_deref()).with_latin(move |w| {
                let mut outs = Vec::new();
                let p = en.word(w, &outs);
                outs.clear();
                p
            })
        })
    }

    /// The polyphone model of `lang`, if its file (`zh-poly.g2p`, ...) is in the data directory.
    pub fn polyphone(&self, lang: polyphone::PolyLang) -> Option<&polyphone::Polyphone> {
        self.poly[lang.idx()].get_or_init(|| self.file(lang.file()).and_then(|p| polyphone::Polyphone::open(&p).ok())).as_ref()
    }

    /// Context readings of every polyphonic character of `text` (`zh`, `yue`, `ja`):
    /// `(character index, reading)`. Empty when the language is unknown or its model file is absent.
    pub fn readings(&self, text: &str, lang: &str) -> Vec<(usize, String)> {
        match polyphone::PolyLang::parse(lang).and_then(|l| self.polyphone(l)) {
            Some(m) => m.readings(text).into_iter().map(|r| (r.index, r.reading)).collect(),
            None => Vec::new(),
        }
    }

    /// Uses `gem` as the Amharic gemination layer instead of loading one from the data directory.
    pub fn with_amharic(mut self, gem: am::Gem) -> Self {
        self.am = OnceLock::from(gem);
        self
    }

    /// Optional Amharic gemination layer (empty without its table).
    pub fn amharic(&self) -> &am::Gem {
        self.am.get_or_init(|| am::Gem::load(self.data_dir.as_deref()))
    }

    /// Phonemize running text. Bracketed tags (`[laughs]`, `[sighs]`) pass through unchanged.
    pub fn phonemize(&self, text: &str, lang: Lang) -> String {
        if text.contains('[') {
            if let Some(out) = self.phonemize_with_tags(text, lang) {
                return out;
            }
        }
        let out = self.phonemize_plain(text, lang.base(), lang.accent());
        match lang {
            Lang::EsLa => es::latin_american(&out),
            _ => out,
        }
    }

    /// Split around `[tag]` spans, phonemize the text between them, keep the tags.
    fn phonemize_with_tags(&self, text: &str, lang: Lang) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        let mut rest = text;
        let mut found = false;
        while let Some(a) = rest.find('[') {
            let Some(len) = rest[a..].find(']') else { break };
            let tag = &rest[a..a + len + 1];
            let inner = &tag[1..tag.len() - 1];
            if inner.is_empty() || inner.len() > 40 || !inner.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.' | '\'')) {
                break;
            }
            found = true;
            let before = self.phonemize(rest[..a].trim(), lang);
            if !before.is_empty() {
                parts.push(before);
            }
            rest = &rest[a + len + 1..];
            // punctuation glued to the tag stays with it: "[laughter]."
            // (Ethiopic marks included: "[laughs]።")
            let glued: String = rest.chars().take_while(|&c| text::KEPT_PUNCT.contains(&c) || matches!(lang, Lang::Am | Lang::Ti) && am::is_mark(c)).collect();
            rest = &rest[glued.len()..];
            let punct = if matches!(lang, Lang::Am | Lang::Ti) { am::tag_marks(&glued) } else { glued };
            parts.push(format!("{tag}{punct}"));
        }
        if !found {
            return None;
        }
        let after = self.phonemize(rest.trim(), lang);
        if !after.is_empty() {
            parts.push(after);
        }
        Some(parts.join(" "))
    }

    fn phonemize_plain(&self, text: &str, lang: Lang, accent: Option<en_accent::Accent>) -> String {
        if lang == Lang::Ru {
            return self.russian().phonemize(text);
        }
        let outs = self.plain_outs(text, lang, accent);
        let mut s = String::with_capacity(text.len() * 2);
        for o in &outs {
            if o.ph.is_empty() {
                if !o.punct.is_empty() {
                    s.push_str(&o.punct);
                }
                continue;
            }
            if !s.is_empty() && !o.src.is_empty() && !o.ph.starts_with('\u{0}') {
                s.push(' ');
            }
            s.push_str(o.ph.trim_start_matches('\u{0}'));
            s.push_str(&o.punct);
        }
        fold::fold(s.trim())
    }

    /// The words of `text` after the sentence pass, each with its source word
    /// (lower-case) and phonemes, before they are joined into one string. For
    /// tools that score one word in context (`tools/en_homograph_bench.py`).
    /// Empty for Russian, which phonemizes whole sentences.
    pub fn phonemize_words(&self, text: &str, lang: Lang) -> Vec<(String, String)> {
        if matches!(lang.base(), Lang::Ru) {
            return Vec::new();
        }
        self.plain_outs(text, lang.base(), lang.accent())
            .into_iter()
            .filter(|o| !o.src.is_empty())
            .map(|o| (o.src, fold::fold(o.ph.trim_start_matches('\u{0}'))))
            .collect()
    }

    /// For training and checking the Finnish boundary-gemination model (`tools/fi_ctx_check.py`): the encoder
    /// input of `text` and, per word, (character offset in it, word, is one of the ambiguous verb forms).
    pub fn fi_ctx_input(&self, text: &str) -> (String, Vec<(usize, String, bool)>) {
        let outs = self.token_outs(text, Lang::Fi);
        let (t, offs) = fi_ctx::encoder_input(&outs);
        let words = outs.iter().zip(offs).filter_map(|(o, p)| p.map(|p| (p, o.src.clone(), fi::ctx_word(o)))).collect();
        (t, words)
    }

    /// The sentence pass of `lang` over the words of `text` (`token_outs`).
    fn plain_outs(&self, text: &str, lang: Lang, accent: Option<en_accent::Accent>) -> Vec<Out> {
        // Arabic-Indic digits (٢٥, ۱۲) and separators read as ASCII ones
        let digits;
        let text = if lang.ar_dialect().is_some() && text.chars().any(|c| ('\u{0660}'..='\u{066C}').contains(&c) || ('\u{06F0}'..='\u{06F9}').contains(&c)) {
            digits = text.chars().map(|c| match c {
                '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
                '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
                '\u{066B}' => '.',
                '\u{066C}' => ',',
                c => c,
            }).collect::<String>();
            digits.as_str()
        } else {
            text
        };
        // Arabic: the tagger restores the vowel marks the text leaves out, then the rules read them
        let marked;
        let text = match lang.ar_dialect().and_then(|d| self.arabic_tagger(d).map(|tg| (tg, d))) {
            Some((tg, d)) => {
                marked = ar::diacritize(tg, text, d);
                marked.as_str()
            }
            None => text,
        };
        let mut outs = self.token_outs(text, lang);
        hetero::apply(self, lang, &mut outs);
        match lang {
            Lang::Es | Lang::EsLa => es::join(&mut outs),
            Lang::En | Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => {
                self.english().join(&mut outs);
                if let Some(a) = accent {
                    en_accent::apply(self.english(), &mut outs, a);
                }
            }
            Lang::It => it::join(&mut outs),
            Lang::De | Lang::Ru => {}
            Lang::Fr => fr::join(&mut outs),
            Lang::Pt => pt::join(&mut outs),
            Lang::Pl => pl::join(&mut outs),
            Lang::Uk => uk::join(&mut outs),
            Lang::Tr => tr::join(&mut outs),
            Lang::Nl => nl::join(&mut outs),
            Lang::Cs => cs::join(&mut outs),
            Lang::El => el::join(&mut outs),
            Lang::Ro => ro::join(&mut outs),
            Lang::Hu => hu::join(&mut outs),
            Lang::Fi => {
                let ctx = fi_ctx::decisions(self, &outs, fi::ctx_word);
                fi::join(&mut outs, &ctx)
            }
            Lang::Sv => sv::join(&mut outs),
            Lang::Id => id::join(&mut outs),
            Lang::Ca => ca::join(&mut outs),
            Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural => ar::join(&mut outs, lang.ar_dialect().unwrap_or(ar::Dialect::Msa)),
            Lang::Am => {
                am::join(&mut outs);
                self.amharic().apply(&mut outs);
            }
            Lang::Bg => bg::join(&mut outs),
            Lang::Da => da::join(&mut outs),
            Lang::Et => et::join(&mut outs),
            Lang::Hr => hr::join(&mut outs),
            Lang::Lt => lt::join(&mut outs),
            Lang::Lv => lv::join(&mut outs),
            Lang::Sk => sk::join(&mut outs),
            Lang::Sl => sl::join(&mut outs),
            Lang::Ti => ti::join(&mut outs),
            Lang::Sw => sw::join(&mut outs),
            Lang::Ha => ha::join(&mut outs),
            Lang::Zu => zu::join(&mut outs),
            Lang::Xh => xh::join(&mut outs),
            Lang::Af => af::join(&mut outs),
            Lang::Rw => rw::join(&mut outs),
            Lang::Sn => sn::join(&mut outs),
            Lang::Om => om::join(&mut outs),
            Lang::Hi => hi::join(&mut outs),
            Lang::Mr => mr::join(&mut outs),
            Lang::Ne => ne::join(&mut outs),
            Lang::Bn => bn::join(&mut outs),
            Lang::Pa => pa::join(&mut outs),
            Lang::Gu => gu::join(&mut outs),
            Lang::Ta => ta::join(&mut outs),
            Lang::Te => te::join(&mut outs),
            Lang::Kn => kn::join(&mut outs),
            Lang::Ml => ml::join(&mut outs),
            Lang::Si => si::join(&mut outs),
            Lang::Lb => lb::join(&mut outs),
            Lang::Be => be::join(&mut outs),
            Lang::Mn => mn::join(&mut outs),
            Lang::La => la::join(&mut outs),
            Lang::Eo => eo::join(&mut outs),
            Lang::Ms => ms::join(&mut outs),
            Lang::Tl => tl::join(&mut outs),
            Lang::Sq => sq::join(&mut outs),
            Lang::Az => az::join(&mut outs),
            Lang::Uz => uz::join(&mut outs),
            Lang::Kk => kk::join(&mut outs),
            Lang::Hy => hy::join(&mut outs),
            Lang::Ka => ka::join(&mut outs),
            Lang::Vi => vi::join(&mut outs),
            Lang::Ko => ko::join(&mut outs),
        }
        outs
    }

    /// The input of the English heteronym model for `text`: its units and, for each word of
    /// the sentence pass, the index of its unit (`tools/train_homograph.py` reads these from
    /// `en_homograph --units`, so training sees exactly what inference does).
    pub fn heteronym_units(&self, text: &str) -> (Vec<homograph::Unit>, Vec<(String, usize)>) {
        let mut outs = self.token_outs(text, Lang::En);
        self.english().expand_titles(&mut outs);
        let (u, at) = homograph::units(&outs);
        let words = outs.iter().zip(at).filter(|(o, _)| !o.src.is_empty()).map(|(o, a)| (o.src.clone(), a)).collect();
        (u, words)
    }

    /// Words (tokenization, numbers, abbreviations) of `text` before the sentence pass.
    fn token_outs(&self, text: &str, lang: Lang) -> Vec<Out> {
        // Ethiopic punctuation is mapped to the kept marks before tokenizing (am.rs)
        let mapped;
        let text = if lang == Lang::Am {
            mapped = am::marks(text);
            mapped.as_str()
        } else if lang == Lang::Ti {
            mapped = ti::marks(text);
            mapped.as_str()
        } else {
            text
        };
        // per-language spelling fixes that must happen before words are split (ko.rs/uz.rs/hy.rs)
        let pre: Option<String> = match lang {
            // composed (NFC) input: two-part vowel signs (ො ொ ে+া), precomposed Latin/Cyrillic letters
            Lang::Ko | Lang::Bn | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml | Lang::Si | Lang::Af | Lang::Az | Lang::Sq
            | Lang::Eo | Lang::Tl | Lang::Kk | Lang::Mn | Lang::Be | Lang::Lb => {
                Some({ use unicode_normalization::UnicodeNormalization; text.nfc().collect() })
            }
            Lang::Uz => Some(uz::prenormalize(text)),
            Lang::Hy => Some(hy::prenormalize(text)),
            Lang::Vi => Some(vi::prenormalize(text)),
            Lang::Ha => Some(ha::prenormalize(text)),
            _ => None,
        };
        let text = pre.as_deref().unwrap_or(text);
        // second stage: apostrophe and hyphen variants that the tokenizer does not know
        let pre2: Option<String> = match lang {
            // a left single quote between letters is the apostrophe of sa'a / ng'ombe
            Lang::Sw | Lang::Ha | Lang::Om => Some(mid_word_quote(text)),
            // the article 'n may be written ŉ, ʼn or ‘n
            Lang::Af => Some(text.replace('\u{0149}', "'n").replace("\u{02BC}n", "'n").replace("\u{2018}n", "'n")),
            // U+2010 is a hyphen
            Lang::Tl => Some(text.replace('\u{2010}', "-")),
            _ => None,
        };
        let text = pre2.as_deref().unwrap_or(text);
        // native digits of the Brahmic scripts are read as the ASCII digits
        let digits;
        let text = if lang.is_indic() && text.chars().any(|c| native_digit(c).is_some()) {
            digits = text.chars().map(|c| native_digit(c).unwrap_or(c)).collect::<String>();
            digits.as_str()
        } else {
            text
        };
        // Finnish: thousands written with a space, minus signs, km/h (fi.rs)
        let fi_text = if lang == Lang::Fi { Some(fi::prenormalize(text)) } else { None };
        let toks = text::tokenize_for(fi_text.as_deref().unwrap_or(text), lang.is_indic());
        let mut outs: Vec<Out> = Vec::with_capacity(toks.len());
        let mut words: Vec<String> = Vec::new();
        let mut skip = 0usize;
        // the next Word token after `i`, skipping separators (not punctuation)
        let next_word = |i: usize| -> Option<&str> {
            toks[i..].iter().find_map(|t| match t {
                Tok::Word(w) => Some(w.as_str()),
                Tok::Sep => None,
                _ => Some(""),
            }).filter(|w| !w.is_empty())
        };
        for (ti, t) in toks.iter().enumerate() {
            if ti < skip {
                continue;
            }
            if lang == Lang::Fi {
                // inflected numerals and abbreviations, ordinals, dates, clock times, units
                let exp = fi::expand_token(&toks, ti, outs.last().map(|o| o.src.as_str()).unwrap_or(""));
                if let Some((pieces, used)) = exp {
                    for p in pieces {
                        match p {
                            fi::Piece::Word(w) => self.push_word(&mut outs, &w, lang),
                            fi::Piece::Ph(ph, src) => outs.push(Out { ph, punct: String::new(), pause_after: false, src, cap: false }),
                        }
                    }
                    skip = ti + used;
                    continue;
                }
            }
            match t {
                Tok::Word(w) if toks.get(ti + 1) == Some(&Tok::Punct('.')) && {
                    let lw = w.to_lowercase();
                    // multi-part abbreviations: z.B., d.h., sig.ra, i.d.R., d.v.s. (the longest key wins)
                    let mut found = norm::abbrev(lang, &lw).map(|x| (x, ti + 2, lw.clone()));
                    let (mut key, mut pos) = (lw.clone(), ti + 2);
                    while let Some(Tok::Word(b)) = toks.get(pos) {
                        key = format!("{key}.{}", b.to_lowercase());
                        let dotted = toks.get(pos + 1) == Some(&Tok::Punct('.'));
                        if let Some(x) = norm::abbrev(lang, &key) {
                            found = Some((x, if dotted { pos + 2 } else { pos + 1 }, key.clone()));
                        }
                        if !dotted {
                            break;
                        }
                        pos += 2;
                    }
                    if let Some((full, end, key)) = found {
                        for part in full.split(' ') {
                            self.push_word(&mut outs, part, lang);
                        }
                        // the period is the abbreviation's, not a sentence end, unless a sentence
                        // can end there (etc.) and the next word is capitalized
                        let cap_next = next_word(end).is_some_and(|w| w.chars().next().is_some_and(|c| c.is_uppercase()));
                        let title = norm::is_title(lang, &key);
                        let keep_dot = next_word(end).is_none() || cap_next && (norm::sentence_final(&key) || lang != Lang::De && !title);
                        skip = if keep_dot { end - 1 } else { end };
                        true
                    } else {
                        false
                    }
                } => {}
                // a sentence-initial capital one-letter preposition (pl W/Z, cs S/Z/K/V) is the word, not a letter name
                Tok::Word(w) if prep_capital(lang, w)
                    && outs.last().is_none_or(|o| o.punct.ends_with(['.', '?', '!', ':']))
                    && matches!(toks.get(ti + 1), Some(Tok::Sep))
                    && matches!(toks.get(ti + 2), Some(Tok::Word(_))) =>
                {
                    self.push_word(&mut outs, &w.to_lowercase(), lang)
                }
                Tok::Word(w) => self.push_word(&mut outs, w, lang),
                Tok::Sym(c) if num::is_currency(*c) && matches!(toks.get(ti + 1), Some(Tok::Num(_))) => {
                    let Some(Tok::Num(n)) = toks.get(ti + 1) else { unreachable!() };
                    words.clear();
                    num::currency(*c, n, lang, &mut words);
                    for w in words.drain(..) {
                        self.push_word(&mut outs, &w, lang);
                    }
                    skip = ti + 2;
                }
                // ordinals written with a digit: cs/hu `5. května` (period dropped), el `21ου`
                Tok::Num(n) if ordinal_tokens(lang, n, &toks, ti, &mut words) => {
                    skip = if lang == Lang::El { ti + 2 } else { ti + 2 };
                    for w in words.drain(..) {
                        self.push_word(&mut outs, &w, lang);
                    }
                }
                Tok::Num(n) => {
                    // look at the next word for context (years, units, currency suffixes)
                    let next = toks[ti + 1..].iter().find_map(|t| match t {
                        Tok::Word(w) => Some(w.as_str()),
                        Tok::Sym(_) | Tok::Punct(_) => Some(""),
                        _ => None,
                    });
                    let prev = outs.last().map(|o| o.src.as_str()).unwrap_or("");
                    let prev = prev.to_string();
                    words.clear();
                    let month_after = toks.get(ti + 1) == Some(&Tok::Punct('.'))
                        && next_word(ti + 2).is_some_and(|w| norm::is_month(lang, &w.to_lowercase()));
                    if month_after && n.chars().all(|c| c.is_ascii_digit()) && n.len() <= 2 && lang == Lang::De {
                        // am 3. Oktober
                        let d: u128 = n.parse().unwrap_or(0);
                        words.push(norm::de_ordinal(d, true));
                        skip = ti + 2;
                    } else {
                        num::expand(n, lang, &prev, next.unwrap_or(""), &mut words);
                    }
                    if lang == Lang::Am && !words.is_empty() {
                        // a prefix or a suffix written against the digits is one word with
                        // them: በ5 → በአምስት, 5ኛ → አምስተኛ. Any other word stays apart: 5ሰዎች
                        let before = match ti.checked_sub(1).map(|k| &toks[k]) {
                            Some(Tok::Word(w)) if am::num_prefix(w) && outs.last().is_some_and(|o| o.src == *w) => outs.pop().map(|o| o.src),
                            _ => None,
                        };
                        let after = match toks.get(ti + 1) {
                            Some(Tok::Word(w)) if words.last().is_some_and(|l| am::num_suffix(l, w)) => {
                                skip = ti + 2;
                                Some(w.as_str())
                            }
                            _ => None,
                        };
                        am::glue(before.as_deref(), &mut words, after);
                    }
                    if lang == Lang::De && words.iter().any(|w| w == "Uhr") {
                        // 14:30 Uhr: the expansion already says Uhr
                        if let Some(k) = toks[ti + 1..].iter().position(|t| !matches!(t, Tok::Sep)) {
                            if matches!(&toks[ti + 1 + k], Tok::Word(w) if w.eq_ignore_ascii_case("uhr")) {
                                skip = ti + 2 + k;
                            }
                        }
                    }
                    for w in words.drain(..) {
                        self.push_word(&mut outs, &w, lang);
                    }
                }
                Tok::Sym(c) => {
                    if let Some(ws) = num::symbol(*c, lang) {
                        for w in ws.split(' ') {
                            self.push_word(&mut outs, w, lang);
                        }
                    }
                }
                Tok::Punct('.') if ti > 0 && matches!(toks[ti - 1], Tok::Word(_)) && matches!(toks.get(ti + 1), Some(Tok::Word(w)) if {
                    let w = w.to_lowercase();
                    let prev = outs.last().map(|o| o.src.as_str()).unwrap_or("");
                    prev == "www" || TLD.contains(&w.as_str())
                }) => {
                    // www.example.com: the period is spoken
                    let dot = match lang {
                        Lang::En => "dot",
                        Lang::De => "Punkt",
                        Lang::Es | Lang::It | Lang::Pt | Lang::Ca => "punto",
                        Lang::Fr => "point",
                        Lang::Nl => "punt",
                        Lang::Pl => "kropka",
                        Lang::Tr => "nokta",
                        Lang::Sv => "punkt",
                        _ => "dot",
                    };
                    self.push_word(&mut outs, dot, lang);
                }
                Tok::Punct(p) => {
                    if let Some(o) = outs.last_mut() {
                        if !o.punct.is_empty() && *p == '.' && o.punct.ends_with('.') {
                            continue;
                        }
                        o.punct.push(*p);
                        o.pause_after = true;
                    }
                }
                Tok::Sep => {}
            }
        }
        outs
    }

    /// Phonemize many texts using all available cores (order preserved).
    pub fn phonemize_batch(&self, texts: &[String], lang: Lang) -> Vec<String> {
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        if threads <= 1 || texts.len() < 64 {
            return texts.iter().map(|t| self.phonemize(t, lang)).collect();
        }
        // warm the language resources once before fanning out
        let _ = self.phonemize("a", lang);
        let chunk = texts.len().div_ceil(threads);
        let mut out: Vec<Vec<String>> = Vec::new();
        std::thread::scope(|s| {
            let handles: Vec<_> = texts
                .chunks(chunk)
                .map(|c| s.spawn(move || c.iter().map(|t| self.phonemize(t, lang)).collect::<Vec<_>>()))
                .collect();
            out = handles.into_iter().map(|h| h.join().expect("worker panicked")).collect();
        });
        out.into_iter().flatten().collect()
    }

    fn push_word(&self, outs: &mut Vec<Out>, w: &str, lang: Lang) {
        if lang == Lang::Fi && (w.eq_ignore_ascii_case("www") || spell::is_acronym(w)) {
            // W inside an abbreviation is read vee in Finnish (fi.rs)
            outs.push(Out { ph: fi::spell_acronym(w), punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: false });
            return;
        }
        if w.eq_ignore_ascii_case("www") {
            let ph = if lang == Lang::En { Some("dˌʌbəljuːdˌʌbəljuːdˈʌbəljuː".to_string()) } else { spell::spell("WWW", lang) };
            if let Some(ph) = ph {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: "www".into(), cap: false });
                return;
            }
        }
        // a Latin-script word inside text of a non-Latin-script language (iPhone, KBS): the English engine reads it,
        // and the language's letter names (else English's) spell it when English has nothing
        if lang.is_non_latin() && is_latin_word(w) {
            let ph = self.english().word(w, outs);
            let ph = if ph.trim().is_empty() { spell::spell(w, lang).or_else(|| spell::spell(w, Lang::Es)).unwrap_or_default() } else { ph };
            outs.push(Out { ph, punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.chars().next().is_some_and(char::is_uppercase) });
            return;
        }
        // Turkish has dotted and dotless i: I -> ı, İ -> i
        let lw = if matches!(lang, Lang::Tr | Lang::Az) {
            w.chars().map(|c| match c { 'I' => 'ı', 'İ' => 'i', c => c }).collect::<String>().to_lowercase()
        } else if lang == Lang::Fi && !w.is_ascii() {
            // composed form, so a + combining diaeresis is ä in the context rules too
            use unicode_normalization::UnicodeNormalization;
            w.to_lowercase().nfc().collect()
        } else {
            w.to_lowercase()
        };
        let single_letter = w.chars().count() == 1
            && w.chars().next().is_some_and(|c| {
                c.is_ascii_uppercase() && !"AEIOUY".contains(c)
                    // la h, la ñ: lower-case single consonants are letter names in languages with no one-letter words
                    || c.is_lowercase() && !"aeiouyàèìòùáéíóúâêôäöüãõ".contains(c) && matches!(lang, Lang::Es | Lang::It | Lang::De | Lang::Pt | Lang::Fr)
            });
        if lang != Lang::En && (spell::is_acronym(w) || single_letter) {
            if let Some(ph) = spell::spell(w, lang) {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: lw, cap: w.chars().next().is_some_and(char::is_uppercase) });
                return;
            }
        }
        let ph = match lang {
            Lang::Es | Lang::EsLa => es::word(&lw),
            Lang::En | Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => self.english().word(w, outs),
            Lang::It => self.italian().word(&lw),
            Lang::De => self.german().word(w),
            Lang::Ru => self.russian().phonemize(w),
            Lang::Fr => fr::word(&lw),
            Lang::Pt => pt::word(&lw),
            Lang::Pl => pl::word(&lw),
            Lang::Uk => uk::word(&lw),
            Lang::Tr => tr::word(&lw),
            Lang::Nl => nl::word(&lw),
            Lang::Cs => cs::word(&lw),
            Lang::El => el::word(&lw),
            Lang::Ro => ro::word(&lw),
            Lang::Hu => hu::word(&lw),
            Lang::Fi => fi::word(&lw),
            // capitalised Tom is the name (tˈɔm); the adjective tom is lower case (sv.wiktionary tom: tʊm / toːm)
            Lang::Sv if w == "Tom" => "tˈɔm".to_string(),
            Lang::Sv => sv::word(&lw),
            Lang::Id => id::word(&lw),
            Lang::Ca => ca::word(&lw),
            Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural => ar::word_in(&lw, lang.ar_dialect().unwrap_or(ar::Dialect::Msa)),
            Lang::Am => am::word(&lw),
            Lang::Bg => bg::word(&lw),
            Lang::Da => da::word(&lw),
            Lang::Et => et::word(&lw),
            Lang::Hr => hr::word(&lw),
            Lang::Lt => lt::word(&lw),
            Lang::Lv => lv::word(&lw),
            Lang::Sk => sk::word(&lw),
            Lang::Sl => sl::word(&lw),
            Lang::Ti => ti::word(&lw),
            Lang::Sw => sw::word(&lw),
            Lang::Ha => ha::word(&lw),
            Lang::Zu => zu::word(&lw),
            Lang::Xh => xh::word(&lw),
            Lang::Af => af::word(&lw),
            Lang::Rw => rw::word(&lw),
            Lang::Sn => sn::word(&lw),
            Lang::Om => om::word(&lw),
            Lang::Hi => hi::word(&lw),
            Lang::Mr => mr::word(&lw),
            Lang::Ne => ne::word(&lw),
            Lang::Bn => bn::word(&lw),
            Lang::Pa => pa::word(&lw),
            Lang::Gu => gu::word(&lw),
            Lang::Ta => ta::word(&lw),
            Lang::Te => te::word(&lw),
            Lang::Kn => kn::word(&lw),
            Lang::Ml => ml::word(&lw),
            Lang::Si => si::word(&lw),
            Lang::Lb => lb::word(&lw),
            Lang::Be => be::word(&lw),
            Lang::Mn => mn::word(&lw),
            Lang::La => la::word(&lw),
            Lang::Eo => eo::word(&lw),
            Lang::Ms => ms::word(&lw),
            Lang::Tl => tl::word(&lw),
            Lang::Sq => sq::word(&lw),
            Lang::Az => az::word(&lw),
            Lang::Uz => uz::word(&lw),
            Lang::Kk => kk::word(&lw),
            Lang::Hy => hy::word(&lw),
            Lang::Ka => ka::word(&lw),
            Lang::Vi => vi::word(&lw),
            Lang::Ko => ko::word(&lw),
        };
        outs.push(Out { ph, punct: String::new(), pause_after: false, src: lw, cap: w.chars().next().is_some_and(char::is_uppercase) });
    }
}

/// The ASCII digit for a Devanagari, Bengali, Gurmukhi, Gujarati, Odia, Tamil, Telugu, Kannada, Malayalam or Sinhala digit.
fn native_digit(c: char) -> Option<char> {
    let u = c as u32;
    for base in [0x0966u32, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66, 0x0DE6] {
        if (base..base + 10).contains(&u) {
            return char::from_digit(u - base, 10);
        }
    }
    None
}

/// A word written only in Latin letters.
fn is_latin_word(w: &str) -> bool {
    let mut any = false;
    for c in w.chars().filter(|c| c.is_alphabetic()) {
        if !(c.is_ascii_alphabetic() || matches!(c as u32, 0x00C0..=0x024F)) {
            return false;
        }
        any = true;
    }
    any
}

/// `N.` + a lower-case word (cs, hu) or digits + a Greek ordinal ending (el) read as the ordinal word(s).
fn ordinal_tokens(lang: Lang, n: &str, toks: &[Tok], ti: usize, out: &mut Vec<String>) -> bool {
    if n.is_empty() || n.len() > 3 || !n.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let v: u128 = n.parse().unwrap_or(0);
    out.clear();
    let word_after = |from: usize| -> Option<&str> {
        match toks.get(from..)?.iter().find(|t| !matches!(t, Tok::Sep))? {
            Tok::Word(w) => Some(w.as_str()),
            _ => None,
        }
    };
    match lang {
        Lang::Cs | Lang::Hu if toks.get(ti + 1) == Some(&Tok::Punct('.')) => {
            let Some(w) = word_after(ti + 2) else { return false };
            if !w.chars().next().is_some_and(char::is_lowercase) {
                return false;
            }
            let r = if lang == Lang::Cs {
                const GEN: [&str; 12] = ["ledna", "února", "března", "dubna", "května", "června", "července", "srpna", "září", "října", "listopadu", "prosince"];
                // no gender / locative guess from the noun or the word before it: the masculine ordinal, genitive only before a month name
                cs::ordinal(v, GEN.contains(&w))
            } else {
                hu::ordinal(v)
            };
            match r {
                Some(x) => {
                    out.extend(x);
                    true
                }
                None => false,
            }
        }
        Lang::El => {
            let Some(Tok::Word(e)) = toks.get(ti + 1) else { return false };
            if !matches!(e.as_str(), "ος" | "ου" | "ο" | "η" | "ης" | "ων" | "α" | "ους") {
                return false;
            }
            match el::ordinal(v, e) {
                Some(x) => {
                    out.extend(x);
                    true
                }
                None => false,
            }
        }
        _ => false,
    }
}

/// Capital one-letter prepositions/conjunctions that open a sentence (Wiktionary: pl `w`, `z`; cs `s`, `z`, `k`, `v`).
/// Anywhere else a lone capital (vitamín K, bod Z) stays a letter name.
fn prep_capital(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Pl => matches!(w, "W" | "Z"),
        Lang::Cs => matches!(w, "S" | "Z" | "K" | "V"),
        _ => false,
    }
}

static DATA_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();

/// The data directory of the first engine created in this process (or
/// `POLYG2P_DATA`). Language modules without their own slot on `G2p` (uk, …)
/// find their optional packs here.
pub fn data_dir() -> Option<PathBuf> {
    DATA_DIR.get().cloned().flatten().or_else(|| std::env::var_os("POLYG2P_DATA").map(PathBuf::from))
}

/// Process-wide default engine (no external data directory).
pub fn default_engine() -> &'static G2p {
    static E: OnceLock<G2p> = OnceLock::new();
    E.get_or_init(|| G2p::new(std::env::var_os("POLYG2P_DATA").as_deref().map(Path::new)))
}
