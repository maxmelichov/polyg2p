//! polyg2p: fast multilingual grapheme-to-phoneme conversion for TTS.
//!
//! Output follows espeak-ng's IPA conventions (with the foldings of `fold.rs`) so it is
//! a drop-in replacement for models trained on espeak phonemes, while fixing the
//! pronunciations espeak gets wrong. Apache-2.0; contains no espeak code or data.

pub mod de;
mod de_text;
pub mod eth_verbs;
pub mod en;
pub mod en_accent;
mod en_medicine;
mod en_derive;
pub mod en_text;
mod english_run;
pub mod es;
pub mod fold;
pub mod hetero;
pub mod hg_context;
pub mod homograph;
mod dense;
#[cfg(all(target_arch = "aarch64", not(polyg2p_portable)))]
mod kernel;
pub mod tagger;
pub mod polyphone;
mod cursor;
mod per;
mod english_in;
mod en_small;
mod money_once;
mod prices;
mod regnal;
mod rulers;
pub mod it;
pub mod ja;
mod ja_dic;
mod ja_mecab;
mod ja_njd;
pub mod ja_reader;
mod ja_tables;
mod ja_text;
pub mod lettag;
mod memo;
mod chars;
pub mod l2s;
pub mod lexicon;
pub mod nn;
pub mod num;
mod counted;
mod number_case;
mod es_text;
mod romance_num;
pub mod norm;
mod slavic_num;
mod num_gender;
mod ru_case;
pub mod ru_glance;
mod codes;
mod loans;
mod marks;
mod short;
mod short_forms;
mod clean;
pub use clean::html_names;
mod names;
mod spoken;
pub mod sign_words;
mod days;
pub mod ruleset;
pub mod reader;
pub mod units;
pub mod ru;
pub mod spell;
pub mod text;
pub mod fr;
mod fr_ent;
mod fr_region;
mod endings;
pub mod pt;
pub mod pt_pt;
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
pub mod th;
pub mod lo;
pub mod hy;
pub mod ka;
pub mod vi;
pub mod my;
pub mod km;
pub mod ko;
pub mod nl;
pub mod cs;
pub mod el;
pub mod el_text;
pub mod ro;
pub mod hu;
pub mod fi;
mod fi_ctx;
mod fi_verbs;
pub mod sv;
pub mod id;
pub mod ipa;
pub mod ca;
pub mod ar;
pub mod am;
mod am_context;
mod am_length;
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
pub mod nb;
pub mod et;
pub mod hr;
pub mod lt;
pub mod mk;
pub mod stress;
mod dates;
mod numtail;
pub mod lv;
pub mod sk;
pub mod sl;
pub mod stress_ngram;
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
pub mod yue;
mod romanised;
pub mod sinitic;
pub mod zh;
mod zh_text;


use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use text::Tok;

/// Top-level domains after a spoken "dot".
const TLD: &[&str] = &["com", "org", "net", "edu", "gov", "io", "co", "de", "fr", "it", "es", "uk", "nl", "ru", "info", "eu", "ch", "at", "br", "pt", "se", "pl", "cz", "il", "tv", "me", "ai", "dev", "app", "html", "htm", "php", "pdf", "jpg", "png", "txt", "mp3", "mp4", "zip", "exe", "js", "py", "rs"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    /// Japanese (needs the `ja-dic/` dictionary of the data pack; see `ja.rs`)
    Ja,
    /// Mandarin (needs `zh.lex` of the data directory; see `zh.rs`); simplified and traditional characters
    Zh,
    /// Mandarin with the readings of Taiwan
    ZhTw,
    /// Cantonese (needs `yue.lex`; see `yue.rs`)
    Yue,
    /// Gan (Nanchang), Xiang (Changsha) and Jin (Taiyuan) in Chinese characters (need `zh.lex`; see `sinitic.rs`)
    Gan,
    Hsn,
    Cjy,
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
    /// Norwegian Bokmål
    Nb,
    Et,
    Hr,
    /// Serbian (Cyrillic or Latin) and Bosnian / Montenegrin: the `hr.rs` engine with their own number words
    Sr,
    Bs,
    Lt,
    Mk,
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
    /// Western Armenian
    Hyw,
    Ka,
    Vi,
    /// Thai (Bangkok).
    Th,
    /// Lao (Vientiane).
    Lo,
    /// Burmese (Myanmar script, `my.rs`)
    My,
    /// Khmer (`km.rs`)
    Km,
    /// Vietnamese, Saigon standard (espeak's vi-vn-x-south)
    ViSouth,
    /// Vietnamese, Hue (espeak's vi-vn-x-central)
    ViCentral,
    Ko,
    /// Latin American Spanish (espeak's es-419): seseo, yeísmo
    EsLa,
    /// Spanish of one American country (`es-mx`): es-419 with the number format and the money of the country (`es_text.rs`)
    EsIn(u8),
    /// European Portuguese
    PtPt,
    /// French of Canada (Quebec)
    FrCa,
    /// French of Belgium
    FrBe,
    /// Levantine Arabic: generic, Lebanese, Syrian, Jordanian, Palestinian urban and rural
    ArLev,
    ArLb,
    ArSy,
    ArJo,
    ArPs,
    ArPsRural,
    /// Other Arabic varieties (Egyptian, Gulf, Iraqi, Yemeni, Sudanese, Maghrebi; see `ar::Dialect`)
    ArEg,
    ArSaid,
    ArGulf,
    ArNajd,
    ArHijz,
    ArBh,
    ArOm,
    ArBdw,
    ArIq,
    ArYe,
    ArSd,
    ArMa,
    ArDz,
    ArTn,
    ArLy,
    /// English accents: the American engine plus `en_accent` (Southern British,
    /// Australian, New Zealand, Indian, Scottish, Irish, Canadian)
    EnGb,
    EnAu,
    EnNz,
    EnIn,
    EnSc,
    EnIe,
    EnCa,
    /// a rule-file language, by its place in `ruleset::all()`
    Rules(u16),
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
            "es-419" | "es-la" | "es-419-sys" => Some(Lang::EsLa),
            c if es_text::country(c).is_some() => es_text::country(c).map(Lang::EsIn),
            "it" | "it-it" | "ita" => Some(Lang::It),
            "de" | "ge" | "de-de" | "deu" | "ger" => Some(Lang::De),
            "ru" | "ru-ru" | "rus" => Some(Lang::Ru),
            "fr" | "fr-fr" | "fra" | "fre" => Some(Lang::Fr),
            "fr-ca" | "fr_ca" => Some(Lang::FrCa),
            "fr-be" | "fr_be" => Some(Lang::FrBe),
            "pt" | "pt-br" | "por" => Some(Lang::Pt),
            "pt-pt" | "pt_pt" => Some(Lang::PtPt),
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
            "ar-eg" | "arz" | "ar-egy" => Some(Lang::ArEg),
            "ar-said" | "aec" => Some(Lang::ArSaid),
            "ar-gulf" | "afb" => Some(Lang::ArGulf),
            "ar-najd" | "ars" => Some(Lang::ArNajd),
            "ar-hijz" | "acw" => Some(Lang::ArHijz),
            "ar-bh" | "abv" => Some(Lang::ArBh),
            "ar-om" | "acx" => Some(Lang::ArOm),
            "ar-bdw" | "avl" => Some(Lang::ArBdw),
            "ar-iq" | "acm" => Some(Lang::ArIq),
            "ar-ye" | "ayy" | "ayn" | "acq" => Some(Lang::ArYe),
            "ar-sd" | "apd" => Some(Lang::ArSd),
            "ar-ma" | "ary" => Some(Lang::ArMa),
            "ar-dz" | "arq" => Some(Lang::ArDz),
            "ar-tn" | "aeb" => Some(Lang::ArTn),
            "ar-ly" | "ayl" => Some(Lang::ArLy),
            "am" | "amh" | "am-et" | "am_et" => Some(Lang::Am),
            "bg" | "bul" => Some(Lang::Bg),
            "da" | "dan" => Some(Lang::Da),
            "nb" | "no" | "nob" | "nor" | "nb-no" | "nb_no" | "no-no" => Some(Lang::Nb),
            "et" | "est" | "ekk" => Some(Lang::Et),
            "hr" | "hrv" => Some(Lang::Hr),
            "sr" | "srp" | "sr-latn" | "sr-cyrl" | "sr-rs" => Some(Lang::Sr),
            "bs" | "bos" | "cnr" | "sr-me" | "sh" | "hbs" => Some(Lang::Bs),
            "lt" | "lit" => Some(Lang::Lt),
            "mk" | "mkd" => Some(Lang::Mk),
            "lv" | "lav" | "lvs" => Some(Lang::Lv),
            "sk" | "slk" => Some(Lang::Sk),
            "sl" | "slv" => Some(Lang::Sl),
            "sw" | "swa" | "swh" => Some(Lang::Sw),
            "ha" | "hau" => Some(Lang::Ha),
            "zu" | "zul" => Some(Lang::Zu),
            "xh" | "xho" => Some(Lang::Xh),
            "af" | "afr" => Some(Lang::Af),
            "rw" | "kin" => Some(Lang::Rw),
            "sn" | "sna" => Some(Lang::Sn),
            "om" | "orm" | "gaz" => Some(Lang::Om),
            "ti" | "tir" | "ti-er" | "ti_er" | "ti-et" | "ti_et" => Some(Lang::Ti),
            "hi" | "hin" => Some(Lang::Hi),
            "mr" | "mar" => Some(Lang::Mr),
            "ne" | "nep" | "npi" => Some(Lang::Ne),
            "bn" | "ben" => Some(Lang::Bn),
            "pa" | "pan" => Some(Lang::Pa),
            "gu" | "guj" => Some(Lang::Gu),
            "ta" | "tam" => Some(Lang::Ta),
            "te" | "tel" => Some(Lang::Te),
            "kn" | "kan" => Some(Lang::Kn),
            "ml" | "mal" => Some(Lang::Ml),
            "si" | "sin" => Some(Lang::Si),
            "ko" | "kor" => Some(Lang::Ko),
            "ja" | "jpn" | "ja-jp" | "ja_jp" => Some(Lang::Ja),
            "zh" | "cmn" | "zho" | "chi" | "zh-cn" | "zh_cn" | "zh-hans" | "zh-hant" | "zh-sg" | "cmn-hans" | "cmn-hant" => Some(Lang::Zh),
            "zh-tw" | "zh_tw" | "cmn-tw" => Some(Lang::ZhTw),
            "yue" | "zh-hk" | "zh_hk" | "zh-yue" | "zh-mo" | "yue-hk" | "yue-hant" | "yue-hans" => Some(Lang::Yue),
            "gan" | "zh-gan" | "gan-hans" | "gan-hant" => Some(Lang::Gan),
            "hsn" | "zh-xiang" | "zh-hsn" => Some(Lang::Hsn),
            "cjy" | "zh-cjy" => Some(Lang::Cjy),
            "vi" | "vie" => Some(Lang::Vi),
            "th" | "tha" | "th-th" => Some(Lang::Th),
            "lo" | "lao" | "lo-la" => Some(Lang::Lo),
            "my" | "mya" | "bur" => Some(Lang::My),
            "km" | "khm" => Some(Lang::Km),
            "vi-vn-x-south" | "vi-sgn" | "vi-south" => Some(Lang::ViSouth),
            "vi-vn-x-central" | "vi-hue" | "vi-central" => Some(Lang::ViCentral),
            "ka" | "kat" => Some(Lang::Ka),
            "hy" | "hye" => Some(Lang::Hy),
            "hyw" | "hy-arevmda" => Some(Lang::Hyw),
            "kk" | "kaz" => Some(Lang::Kk),
            "uz" | "uzb" | "uzn" => Some(Lang::Uz),
            "az" | "aze" | "azj" => Some(Lang::Az),
            "sq" | "sqi" | "als" => Some(Lang::Sq),
            "tl" | "tgl" | "fil" => Some(Lang::Tl),
            "ms" | "msa" | "zsm" | "may" | "zlm" => Some(Lang::Ms),
            "eo" | "epo" => Some(Lang::Eo),
            "la" | "lat" => Some(Lang::La),
            "mn" | "mon" | "khk" => Some(Lang::Mn),
            "be" | "bel" => Some(Lang::Be),
            "lb" | "ltz" => Some(Lang::Lb),
            c => ruleset::find(c).map(Lang::Rules),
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
            Lang::ArEg => ar::Dialect::Egyptian,
            Lang::ArSaid => ar::Dialect::Saidi,
            Lang::ArGulf => ar::Dialect::Gulf,
            Lang::ArNajd => ar::Dialect::Najdi,
            Lang::ArHijz => ar::Dialect::Hijazi,
            Lang::ArBh => ar::Dialect::Bahraini,
            Lang::ArOm => ar::Dialect::Omani,
            Lang::ArBdw => ar::Dialect::Bedouin,
            Lang::ArIq => ar::Dialect::Iraqi,
            Lang::ArYe => ar::Dialect::Yemeni,
            Lang::ArSd => ar::Dialect::Sudanese,
            Lang::ArMa => ar::Dialect::Moroccan,
            Lang::ArDz => ar::Dialect::Algerian,
            Lang::ArTn => ar::Dialect::Tunisian,
            Lang::ArLy => ar::Dialect::Libyan,
            _ => return None,
        })
    }

    /// The Vietnamese standard a regional code selects (`None` for plain `vi`, Hanoi, and other languages).
    pub fn vi_region(self) -> Option<vi::Region> {
        match self {
            Lang::ViSouth => Some(vi::Region::South),
            Lang::ViCentral => Some(vi::Region::Central),
            _ => None,
        }
    }

    /// The engine a dialect code runs on (es-419 uses the Spanish rules).
    pub fn base(self) -> Lang {
        match self {
            Lang::EsLa | Lang::EsIn(_) => Lang::Es,
            Lang::PtPt => Lang::Pt,
            Lang::FrCa | Lang::FrBe => Lang::Fr,
            Lang::ZhTw | Lang::Gan | Lang::Hsn | Lang::Cjy => Lang::Zh,
            Lang::ViSouth | Lang::ViCentral => Lang::Vi,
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
    pub const ALL: &[Lang] = &[Lang::En, Lang::EnGb, Lang::EnAu, Lang::EnNz, Lang::EnIn, Lang::EnSc, Lang::EnIe, Lang::EnCa, Lang::Es, Lang::EsLa, Lang::It, Lang::De, Lang::Ru, Lang::Fr, Lang::FrCa, Lang::FrBe, Lang::Pt, Lang::PtPt, Lang::Pl, Lang::Uk, Lang::Tr, Lang::Nl, Lang::Cs, Lang::El, Lang::Ro, Lang::Hu, Lang::Fi, Lang::Sv, Lang::Id, Lang::Ca, Lang::Ar, Lang::ArLev, Lang::ArLb, Lang::ArSy, Lang::ArJo, Lang::ArPs, Lang::ArPsRural, Lang::ArEg, Lang::ArSaid, Lang::ArGulf, Lang::ArNajd, Lang::ArHijz, Lang::ArBh, Lang::ArOm, Lang::ArBdw, Lang::ArIq, Lang::ArYe, Lang::ArSd, Lang::ArMa, Lang::ArDz, Lang::ArTn, Lang::ArLy, Lang::Am, Lang::Bg, Lang::Da, Lang::Nb, Lang::Et, Lang::Hr, Lang::Sr, Lang::Bs, Lang::Lt, Lang::Mk, Lang::Lv, Lang::Sk, Lang::Sl, Lang::Ti, Lang::Sw, Lang::Ha, Lang::Zu, Lang::Xh, Lang::Af, Lang::Rw, Lang::Sn, Lang::Om, Lang::Hi, Lang::Mr, Lang::Ne, Lang::Bn, Lang::Pa, Lang::Gu, Lang::Ta, Lang::Te, Lang::Kn, Lang::Ml, Lang::Si, Lang::Ko, Lang::Lb, Lang::Be, Lang::Mn, Lang::La, Lang::Eo, Lang::Ms, Lang::Tl, Lang::Sq, Lang::Az, Lang::Uz, Lang::Kk, Lang::Hy, Lang::Hyw, Lang::Ka, Lang::Vi, Lang::ViSouth, Lang::ViCentral, Lang::My, Lang::Km, Lang::Ja, Lang::Zh, Lang::ZhTw, Lang::Yue, Lang::Gan, Lang::Hsn, Lang::Cjy, Lang::Th, Lang::Lo];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::EsLa => "es-419",
            Lang::EsIn(k) => es_text::code(k),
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
            Lang::PtPt => "pt-pt",
            Lang::FrCa => "fr-ca",
            Lang::FrBe => "fr-be",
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
            Lang::ArEg => ar::Dialect::Egyptian.code(),
            Lang::ArSaid => ar::Dialect::Saidi.code(),
            Lang::ArGulf => ar::Dialect::Gulf.code(),
            Lang::ArNajd => ar::Dialect::Najdi.code(),
            Lang::ArHijz => ar::Dialect::Hijazi.code(),
            Lang::ArBh => ar::Dialect::Bahraini.code(),
            Lang::ArOm => ar::Dialect::Omani.code(),
            Lang::ArBdw => ar::Dialect::Bedouin.code(),
            Lang::ArIq => ar::Dialect::Iraqi.code(),
            Lang::ArYe => ar::Dialect::Yemeni.code(),
            Lang::ArSd => ar::Dialect::Sudanese.code(),
            Lang::ArMa => ar::Dialect::Moroccan.code(),
            Lang::ArDz => ar::Dialect::Algerian.code(),
            Lang::ArTn => ar::Dialect::Tunisian.code(),
            Lang::ArLy => ar::Dialect::Libyan.code(),
            Lang::Am => "am",
            Lang::Bg => "bg",
            Lang::Da => "da",
            Lang::Nb => "nb",
            Lang::Et => "et",
            Lang::Hr => "hr",
            Lang::Sr => "sr",
            Lang::Bs => "bs",
            Lang::Lt => "lt",
            Lang::Mk => "mk",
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
            Lang::Hyw => "hyw",
            Lang::Ka => "ka",
            Lang::Vi => "vi",
            Lang::Th => "th",
            Lang::Lo => "lo",
            Lang::My => "my",
            Lang::Km => "km",
            Lang::ViSouth => "vi-vn-x-south",
            Lang::ViCentral => "vi-vn-x-central",
            Lang::Ko => "ko",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
            Lang::ZhTw => "zh-tw",
            Lang::Yue => "yue",
            Lang::Gan => "gan",
            Lang::Hsn => "hsn",
            Lang::Cjy => "cjy",
            Lang::Rules(i) => ruleset::entry(i).code,
        }
    }

    /// The Brahmic-script languages, whose words contain viramas and joiners (see `text::tokenize_for`).
    pub fn is_indic(self) -> bool {
        matches!(self, Lang::Hi | Lang::Mr | Lang::Ne | Lang::Bn | Lang::Pa | Lang::Gu | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml | Lang::Si)
    }

    /// Languages whose own script is not Latin and that new text mixes with Latin words (see `push_word`).
    pub fn is_non_latin(self) -> bool {
        self.is_indic() || matches!(self, Lang::Ko | Lang::My | Lang::Km | Lang::Ka | Lang::Hy | Lang::Hyw | Lang::Be | Lang::Kk | Lang::Mn | Lang::Am | Lang::Ti | Lang::Uk | Lang::El | Lang::Bg | Lang::Mk | Lang::Th | Lang::Lo) || self.ar_dialect().is_some() || self.rule_file().is_some_and(|e| e.script != "Latn")
    }

    /// A code with an optional private-use register subtag, Arabic dialects only: `ar-eg-x-casual`,
    /// `ar-hijz-x-formal`, `ar-sy-x-observed` (the default; `ar::Register`). Returns the code without the subtag
    /// and the register; a code without one comes back whole (`en-gb-x-rp` is such a code).
    pub fn split_register(code: &str) -> (&str, Option<ar::Register>) {
        let low = code.to_ascii_lowercase();
        match low.rfind("-x-").and_then(|k| ar::Register::parse(&low[k + 3..]).map(|r| (k, r))) {
            Some((k, r)) => (&code[..k], Some(r)),
            None => (code, None),
        }
    }

    /// A code with an optional BCP-47 script subtag: the language and whether its text is written in Latin
    /// letters that are not its own. `ar-eg-Latn` (or `ar-Latn-EG`) is Egyptian Arabic in Arabizi (read by
    /// `ar::arabizi`), `-Arab` is the default script; `-Latn` of a language written in Latin letters (`sr-Latn`,
    /// `uz-Latn`) is that language. Codes without a subtag parse as `Lang::parse`.
    pub fn parse_script(s: &str) -> Option<(Lang, bool)> {
        let low = s.to_ascii_lowercase().replace('_', "-");
        // a rule file may be the reading of one script (`tt-latn`)
        if let Some(l @ Lang::Rules(_)) = Lang::parse(&low) {
            return Some((l, false));
        }
        let parts: Vec<&str> = low.split('-').collect();
        let Some(k) = parts.iter().skip(1).position(|p| matches!(*p, "latn" | "arab")).map(|k| k + 1) else {
            return Lang::parse(s).map(|l| (l, false));
        };
        let rest: Vec<&str> = parts.iter().enumerate().filter(|&(j, _)| j != k).map(|(_, p)| *p).collect();
        let l = Lang::parse(&rest.join("-"))?;
        if l.ar_dialect().is_some() {
            return Some((l, parts[k] == "latn"));
        }
        // sr-latn, uz-latn, de-latn: a language that is written in Latin letters (hi-latn, ru-latn are not)
        let latin = !l.is_non_latin() && !matches!(l, Lang::Ru | Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue);
        (parts[k] == "latn" && latin).then_some((l, false))
    }

    /// The rule file of a language that has one (`ruleset.rs`).
    pub fn rule_file(self) -> Option<&'static ruleset::Entry> {
        match self {
            Lang::Rules(i) => Some(ruleset::entry(i)),
            _ => None,
        }
    }

    /// Every language: `ALL`, then the rule-file languages.
    pub fn every() -> Vec<Lang> {
        let mut v = Lang::ALL.to_vec();
        v.extend((0..ruleset::all().len()).map(|i| Lang::Rules(i as u16)));
        v
    }

    /// Does this build have a working engine for the language (stubs return false)?
    pub fn implemented(self) -> bool {
        match self {
            Lang::En | Lang::Es | Lang::EsLa | Lang::EsIn(_) | Lang::It | Lang::De | Lang::Ru => true,
            Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => true,
            Lang::Fr | Lang::FrCa | Lang::FrBe => fr::IMPLEMENTED,
            Lang::Pt | Lang::PtPt => pt::IMPLEMENTED,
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
            Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy => ar::IMPLEMENTED,
            Lang::Am => am::IMPLEMENTED,
            Lang::Bg => bg::IMPLEMENTED,
            Lang::Da => da::IMPLEMENTED,
            Lang::Nb => nb::IMPLEMENTED,
            Lang::Et => et::IMPLEMENTED,
            Lang::Hr | Lang::Sr | Lang::Bs => hr::IMPLEMENTED,
            Lang::Lt => lt::IMPLEMENTED,
            Lang::Mk => mk::IMPLEMENTED,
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
            Lang::Hy | Lang::Hyw => hy::IMPLEMENTED,
            Lang::Ka => ka::IMPLEMENTED,
            Lang::Vi | Lang::ViSouth | Lang::ViCentral => vi::IMPLEMENTED,
            Lang::Th => th::IMPLEMENTED,
            Lang::Lo => lo::IMPLEMENTED,
            Lang::My => my::IMPLEMENTED,
            Lang::Km => km::IMPLEMENTED,
            Lang::Ko => ko::IMPLEMENTED,
            Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => true,
            Lang::Rules(_) => true,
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

/// Takes the stress off the small words (`weak`) inside a phrase. A word alone keeps it, and the last word of a phrase unless `at_end`
/// (a preposition before its noun is weak, `hvad ser du på` is not; the postpositions of Hindi are weak there too).
pub(crate) fn unstress(outs: &mut [Out], weak: impl Fn(&str) -> bool, at_end: bool) {
    for i in 0..outs.len() {
        let last = |k: usize| k + 1 == outs.len() || outs[k].pause_after;
        let alone = last(i) && (i == 0 || last(i - 1));
        if !alone && (at_end || !last(i)) && weak(&outs[i].src) {
            outs[i].ph = outs[i].ph.replace('ˈ', "");
        }
    }
}

/// The last consonant of a word before the next word of the phrase. A preposition of `preps` is one with its noun: z vodo, but s before
/// sestro. With `all` the end of every word is voiced before a voiced stop or fricative (mož dela mˈɔʒ dˈɛla).
pub(crate) fn voicing(outs: &mut [Out], preps: &[&str], all: bool) {
    const PAIRS: [(&str, &str); 10] = [("f", "v"), ("tʃ", "dʒ"), ("tɕ", "dʑ"), ("ts", "dz"), ("p", "b"), ("t", "d"), ("k", "ɡ"), ("s", "z"), ("ʃ", "ʒ"), ("t̪", "d̪")];
    for k in 1..outs.len() {
        let (a, b) = outs.split_at_mut(k);
        let (word, next) = (&mut a[k - 1], b[0].ph.trim_start_matches(['ˈ', 'ˌ']));
        let prep = preps.contains(&word.src.as_str());
        if word.pause_after || next.is_empty() || !(prep || all) {
            continue;
        }
        let voiced = next.starts_with(['b', 'd', 'ɡ', 'z', 'ʒ']);
        let voiceless = next.starts_with(['p', 't', 'k', 'f', 's', 'ʃ', 'x', 'h', 'c']);
        // before a vowel, m or r a preposition sounds as it is written
        let voice = voiced || prep && !voiceless && word.src.ends_with(['b', 'd', 'g', 'z', 'ž', 'б', 'д', 'з']);
        let pair = PAIRS.map(|(l, v)| if voice { (l, v) } else { (v, l) });
        if let Some((end, to)) = pair.into_iter().find(|(end, _)| (voice || prep && voiceless) && word.ph.ends_with(end)) {
            word.ph.truncate(word.ph.len() - end.len());
            word.ph.push_str(to);
        }
    }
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
    ja: OnceLock<Result<ja::Japanese, String>>,
    zh: OnceLock<Result<zh::Chinese, String>>,
    yue: OnceLock<Result<yue::Cantonese, String>>,
    /// optional Arabic diacritization taggers: MSA (`ar-msa.g2p`), Levantine (`ar-lev.g2p`) and the
    /// variety-conditioned one (`ar-dialect.g2p`, FiLM over the variety tree)
    ar: [OnceLock<Option<tagger::Tagger>>; 3],
    /// optional per-word dialect reflexes (`ar-lex.tsv`), installed into `ar` on first use
    ar_lex: OnceLock<()>,
    /// optional reading models of rule-file languages (`<code>.g2p`, `<code>-read.tsv`; reader.rs)
    readers: std::sync::Mutex<std::collections::HashMap<Lang, Option<std::sync::Arc<reader::Reader>>>>,
    dropped: std::sync::Mutex<std::collections::HashMap<Lang, std::sync::Arc<Vec<char>>>>,
}

/// `‘` between two letters becomes `'` (it would otherwise split the word).
fn mid_word_quote(text: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(&text);
    cs.iter()
        .enumerate()
        .map(|(i, &c)| if c == '\u{2018}' && i > 0 && cs[i - 1].is_alphabetic() && cs.get(i + 1).map_or(false, |d| d.is_alphabetic()) { '\'' } else { c })
        .collect()
}

/// `text` as it is read out: numbers, signs, units, dates and prices in words, in the form the sentence asks for. Reading the result
/// again gives the phonemes of the text itself; a line with a word that another language lends (`numbers = ` of a rule file) stays as it is
/// written for that reason, tags in square brackets do too. HTML tags and character references, compatibility characters (ﬁ, full-width letters) and
/// brackets inside words are taken out first (clean.rs).
///
/// An abbreviation that is read as a word or words is written out too, with a capital where it has one: `Dr. Souza` is `Doutor Souza` in
/// Portuguese, `Mme Petit` is `Madame Petit` in French. What is spelled letter by letter (FBI, p.m.) stays, and so do the few forms for
/// which an engine has phonemes and no word (sv `bl.`, en `Ms.`). Every other word is returned as written.
///
/// A text the pass changes may come back with single spaces where the input had runs of them.
pub fn text_pass(text: &str, lang: Lang) -> String {
    if matches!(lang, Lang::FrCa | Lang::FrBe) {
        return fr_region::with(lang, || text_pass(text, Lang::Fr));
    }
    spoken::pass(text, lang)
}

/// The first part of [`text_pass`]: what is rewritten before words are split. Unit symbols, numeric dates and some of the abbreviations
/// where `lang` has rules for them (the others stay as they are written: French `bd` is boulevard, `Mme` stays), Roman numerals as digits
/// or ordinal words, minus signs and some symbols become words; plain numbers stay digits and `%` and the signs of money may stay. For
/// callers that read the numbers themselves.
pub fn text_pass_digits(text: &str, lang: Lang) -> String {
    if matches!(lang, Lang::FrCa | Lang::FrBe) {
        return fr_region::with(lang, || text_pass_digits(text, Lang::Fr));
    }
    let lang = by_alphabet(text, lang);
    let text = cleaned(text, lang);
    let text = clean::lines(&text, lang);
    in_variety(lang, || clean::around_tags(&text, |t| Some(written(t, lang)))).unwrap_or_default()
}

/// Runs `f`, which reads the base language, with the settings of the variety `lang`: the region of Vietnamese, European Portuguese, the
/// written forms of a Spanish-speaking country.
fn in_variety<R>(lang: Lang, f: impl FnOnce() -> R) -> R {
    match lang.vi_region() {
        Some(r) => vi::with_region(r, f),
        None if lang == Lang::PtPt => pt::european(f),
        None if lang.base() == Lang::Es => es_text::in_country(lang, f),
        None => f(),
    }
}

/// The first steps of every reader of a text (`G2p::phonemize`, `text_pass`): a token of thousands of letters in pieces, HTML and other
/// mess taken out, the digits of every script as ASCII digits. Line breaks are left (`G2p::one_line`).
fn cleaned(text: &str, lang: Lang) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    // (a pass that looks behind the spaces of a number would look at a long run of them again and again)
    const RUN: &str = "                                ";
    let owned = match text::cap_tokens(text) {
        Cow::Borrowed(t) if t.len() < 2000 || !t.contains(RUN) => {
            return match clean::pass(t, lang) {
                Cow::Borrowed(t) => money_once::pass(norm::ascii_digits(t, lang), lang),
                Cow::Owned(t) => money_once::pass(norm::ascii_digits(&t, lang), lang).into_owned().into(),
            };
        }
        t => t.split(RUN).filter(|s| !s.is_empty()).map(|s| s.trim_matches(' ')).collect::<Vec<_>>().join(" "),
    };
    money_once::pass(norm::ascii_digits(&clean::pass(&owned, lang), lang), lang).into_owned().into()
}

/// Canonically equivalent spellings read the same: decomposed input (a + U+0308, й as и + U+0306, kana with a separate voicing mark) is
/// composed, since the letter rules match composed letters. Large numbers get the separators of the language.
fn composed(text: &str, lang: Lang) -> std::borrow::Cow<'_, str> {
    match chars::nfc(text) {
        std::borrow::Cow::Borrowed(t) => num::own_groups(t, lang),
        std::borrow::Cow::Owned(t) => num::own_groups(&t, lang).into_owned().into(),
    }
}

/// A rule file may rewrite the raw text: characters typed for a letter (Adyghe к1э for кӏэ), `[text]` rules, words written without their
/// marks. Numbers with a sign that another language says become one character run.
fn typed(text: &str, lang: Lang) -> std::borrow::Cow<'_, str> {
    let Some(r) = lang.rule_file().map(|e| e.rules()) else { return text.into() };
    let text = r.retype(text);
    let text = match num::lend_signs(&text, lang) {
        Some(t) => t.into(),
        None => text,
    };
    if r.spelling_target().is_some() { text } else { r.restore(text) }
}

/// The passes of `text_pass_digits`. A text with a word that another language lends stays as it is written: read again, that word
/// would be read by the rules of this language.
fn written(text: &str, lang: Lang) -> String {
    passes(text, lang).unwrap_or_else(|| text.to_string())
}

/// `written`, or `None` for a text with a lent word.
fn passes(text: &str, lang: Lang) -> Option<String> {
    if let Some(v) = match lang {
        Lang::Zh | Lang::Gan | Lang::Hsn | Lang::Cjy => Some(zh_text::Variety::Zh),
        Lang::ZhTw => Some(zh_text::Variety::Tw),
        Lang::Yue => Some(zh_text::Variety::Yue),
        _ => None,
    } {
        return Some(zh_text::normalize(signs(text, lang).as_deref().unwrap_or(text), v));
    }
    if lang == Lang::Ja {
        let t = ja_text::normalize(text);
        return Some(signs(&t, lang).unwrap_or_else(|| t.into_owned()));
    }
    let whole = text;
    let own = sign_words::variety(text, lang);
    let text = own.as_deref().unwrap_or(text);
    let codes = signs(text, lang.base());
    let out = after_signs(codes.as_deref().unwrap_or(text), text, lang);
    if out.contains(|c| ruleset::is_lent(c) || sign_words::is_lent(c)) {
        return None;
    }
    // a replacement is padded with spaces: do not hand the padding back
    Some(if out == whole { out } else { out.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") })
}

/// The passes after `signs`, as `G2p::phonemize_plain` runs them; `line` is the text before `signs`.
fn after_signs(read: &str, line: &str, lang: Lang) -> String {
    // (a headline in capitals: its short words are words, for which the lexicon is asked)
    let shouting = lang.base() == Lang::En && !line.contains(char::is_lowercase);
    let known = |w: &str| shouting && spoken::bare().english().has_word(w);
    let en = if lang.base() == Lang::En { en_text::rewrite(read, en_text::day_first(lang.accent()), &known) } else { None };
    let src = en.as_deref().unwrap_or(read);
    let lang = lang.base();
    let pre = norm::prenormalize(src, lang);
    let t = pre.as_deref().unwrap_or(src);
    let t = text::spell_minus(t, lang);
    let t = text::spell_symbols(&t, lang);
    let out = match lang {
        Lang::El => el_text::prenormalize(&t),
        // ranges and Roman numerals (5-6 คน, thế kỷ XIX), as `token_steps` has them
        Lang::Th if t.contains(|c: char| c.is_numeric()) => th::prenormalize(&t),
        Lang::Vi if t.contains(|c: char| c.is_numeric() || matches!(c, 'I' | 'V' | 'X')) => vi::prenormalize(&t),
        _ => t.into_owned(),
    };
    // (after the pass for Roman numerals: the X of path?x=1 is a letter, as `phonemize` has it)
    if en.is_some() { en_text::plain_letters(&out) } else { out }
}

/// The text with a space for a no-break space between a number, or its period, and a letter; `None` when there is none.
fn number_space(text: &str) -> Option<String> {
    let fixed = |c: char| matches!(c, '\u{a0}' | '\u{202f}');
    if !chars::any_byte(text, |b| matches!(b, 0xC2 | 0xE2)) || !text.contains(fixed) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let number = |i: usize| i > 0 && (c[i - 1].is_ascii_digit() || c[i - 1] == '.' && i > 1 && c[i - 2].is_ascii_digit());
    let out: String = (0..c.len()).map(|i| if fixed(c[i]) && number(i) && c.get(i + 1).is_some_and(|x| x.is_alphabetic()) { ' ' } else { c[i] }).collect();
    (out != text).then_some(out)
}

/// Prices and rates with a slash (per.rs), signs, short dates, scales, file names in the words of the tables (sign_words.rs), endings and Roman numerals (numtail.rs), abbreviations and signs next to a number (short.rs), telephone numbers, versions, sums, addresses (codes.rs), fractions, ranges and scores (marks.rs) and dates (days.rs) in
/// words; `None` when the text has none.
fn signs(text: &str, lang: Lang) -> Option<String> {
    // 2015 г., 5. století with a no-break space, as Wikipedia writes them: the passes look for the space
    let spaced = number_space(text);
    let text = spaced.as_deref().unwrap_or(text);
    let small = spell::small_capitals(text, lang);
    let text = small.as_deref().unwrap_or(text);
    let native = days::native_dates(text);
    // the written forms of one language, before the passes all share
    let own = match lang {
        Lang::Es => es_text::pass(native.as_deref().unwrap_or(text)),
        Lang::Bs => hr::bosnian_text(native.as_deref().unwrap_or(text)),
        Lang::Hyw => hy::western_text(native.as_deref().unwrap_or(text)),
        Lang::Ru => {
            let text = native.as_deref().unwrap_or(text);
            let small = ru_case::small_capitals(text);
            ru_case::pass(small.as_deref().unwrap_or(text)).or(small)
        }
        Lang::Lb => lb::article(native.as_deref().unwrap_or(text)),
        Lang::Uk | Lang::Be => uk::places(native.as_deref().unwrap_or(text), lang),
        _ => None,
    };
    let native = own.or(native);
    let native = per::pass(native.as_deref().unwrap_or(text), lang).or(native);
    let native = prices::pass(native.as_deref().unwrap_or(text), lang).or(native);
    let native = prices::endings(native.as_deref().unwrap_or(text), lang).or(native);
    // (before short.rs, which reads the noun prefix together with the day: ka-15)
    let native = if matches!(lang, Lang::Zu | Lang::Xh) { days::pass(native.as_deref().unwrap_or(text), lang).or(native) } else { native };
    let text = native.as_deref().unwrap_or(text);
    let words = sign_words::pass(text, lang);
    let text = words.as_deref().unwrap_or(text);
    let t = numtail::pass(text, lang);
    let t = short::pass(t.as_deref().unwrap_or(text), lang).or(t);
    let t = numtail::romans(t.as_deref().unwrap_or(text), lang).or(t);
    let t = codes::pass(t.as_deref().unwrap_or(text), lang).or(t);
    let t = marks::pass(t.as_deref().unwrap_or(text), lang).or(t);
    days::pass(t.as_deref().unwrap_or(text), lang).or(t).or_else(|| words.clone()).or(native).or(small).or(spaced)
}

impl G2p {
    /// `data_dir` holds optional lexicon/model files (`en.lex`, `en.g2p`, `de.lex`, ...).
    /// Without it, each language falls back to its built-in resources and rules.
    pub fn new(data_dir: Option<&Path>) -> Self {
        // an engine without data does not keep a later one from its files
        if let Some(p) = data_dir {
            let _ = DATA_DIR.set(Some(p.to_path_buf()));
        }
        Self::bare(data_dir)
    }

    fn bare(data_dir: Option<&Path>) -> Self {
        G2p { data_dir: data_dir.map(|p| p.to_path_buf()), en: OnceLock::new(), de: OnceLock::new(), it: OnceLock::new(), ru: OnceLock::new(), poly: [OnceLock::new(), OnceLock::new(), OnceLock::new()], am: OnceLock::new(), ja: OnceLock::new(), zh: OnceLock::new(), yue: OnceLock::new(), ar: [OnceLock::new(), OnceLock::new(), OnceLock::new()], ar_lex: OnceLock::new(), dropped: Default::default(), readers: Default::default() }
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
                if let Some(p) = self.file("en_context.g2p") {
                    en.load_context(&p);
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

    /// The Arabic diacritization tagger for a variety: `ar-dialect.g2p` (one model for every variety,
    /// conditioned on it) when present; otherwise `ar-msa.g2p` for MSA and `ar-lev.g2p` for the dialects,
    /// each falling back to the other when its file is missing.
    pub fn arabic_tagger(&self, d: ar::Dialect) -> Option<&tagger::Tagger> {
        self.arabic_lexicon();
        let load = |k: usize| {
            self.ar[k]
                .get_or_init(|| self.file(["ar-msa.g2p", "ar-lev.g2p", "ar-dialect.g2p"][k]).and_then(|p| tagger::Tagger::open(&p).ok()))
                .as_ref()
        };
        let k = usize::from(d != ar::Dialect::Msa);
        load(2).or_else(|| load(k)).or_else(|| load(1 - k))
    }

    /// The reading model of a rule-file language, if its file is in the data directory.
    fn reader(&self, lang: Lang) -> Option<std::sync::Arc<reader::Reader>> {
        let e = lang.rule_file()?;
        let mut readers = self.readers.lock().unwrap();
        if let Some(r) = readers.get(&lang) {
            return r.clone();
        }
        // `reader = fa`: that language's model, in the respelling of this one's list
        let of = e.rules().reader;
        let list = |code: &str| self.file(&format!("{code}-read.tsv"));
        let model = self.file(&format!("{}.g2p", of.unwrap_or(e.code)));
        let r = model.and_then(|p| reader::Reader::open(&p, list(of.unwrap_or(e.code)).as_deref(), of.and_then(|_| list(e.code)).as_deref())).map(std::sync::Arc::new);
        readers.insert(lang, r.clone());
        r
    }

    /// Install the per-word Arabic dialect lexicon of the data pack (`ar-lex.tsv`), once.
    pub fn arabic_lexicon(&self) {
        self.ar_lex.get_or_init(|| {
            if let Some(t) = self.file("ar-lex.tsv").and_then(|p| std::fs::read_to_string(p).ok()) {
                ar::set_lexicon(&t);
            }
        });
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
    /// `(character index, reading)`; for `ja` every word with several readings, by its first character. Empty when the language is
    /// unknown or its model file (`ja`: `ja-reader.g2p`, and the dictionary) is absent. The indexes count the characters of `text`, so
    /// HTML and tags are not taken out here: the caller gives plain text.
    pub fn readings(&self, text: &str, lang: &str) -> Vec<(usize, String)> {
        if polyphone::PolyLang::parse(lang) == Some(polyphone::PolyLang::Ja) {
            // (`ja-poly.g2p` of the older kind goes the way of the others: the caller puts its codes into the text, docs/polyphones.md)
            if let Some(j) = self.japanese().filter(|j| j.has_reader()) {
                return j.readings(text);
            }
        }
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

    /// The Japanese engine, if the dictionary (`ja-dic/sys.dic`, `unk.dic`, `matrix.bin`, `char.bin`)
    /// is in the data directory and loads. [`G2p::japanese_status`] says why it is not there.
    pub fn japanese(&self) -> Option<&ja::Japanese> {
        self.japanese_status().ok()
    }

    /// The Japanese engine, or why it could not be loaded: no data directory, no `ja-dic/`, a missing
    /// file (named), or a file that is not a valid dictionary (named, with the reason).
    pub fn japanese_status(&self) -> Result<&ja::Japanese, &str> {
        self.ja
            .get_or_init(|| match &self.data_dir {
                None => Err("no data directory: the Japanese dictionary is read from <data>/ja-dic/".to_string()),
                // the compact form of the dictionary in one file, else the directory
                Some(d) => self.file("ja.dic").map_or_else(|| ja::Japanese::load(&d.join("ja-dic")), |p| ja::Japanese::load_compact(&p)).and_then(|j| {
                    // optional; `ja-poly.g2p` is the model of `readings` (polyphone.rs), another format
                    match self.file("ja-reader.g2p").map(|p| ja_reader::Reader::open(&p)).transpose() {
                        Ok(r) => Ok(j.with_readings(r)),
                        Err(e) => Err(format!("ja-reader.g2p: {e}")),
                    }
                }),
            })
            .as_ref()
            .map_err(String::as_str)
    }

    /// The Mandarin engine, or why it could not be loaded (`zh.lex` of the data directory).
    pub fn mandarin_status(&self) -> Result<&zh::Chinese, &str> {
        let load = || self.data_dir.as_deref().map_or(Err("no data directory: Mandarin reads <data>/zh.lex".to_string()), zh::Chinese::load);
        self.zh.get_or_init(load).as_ref().map_err(String::as_str)
    }

    /// The Cantonese engine, or why it could not be loaded (`yue.lex` of the data directory).
    pub fn cantonese_status(&self) -> Result<&yue::Cantonese, &str> {
        let load = || self.data_dir.as_deref().map_or(Err("no data directory: Cantonese reads <data>/yue.lex".to_string()), yue::Cantonese::load);
        self.yue.get_or_init(load).as_ref().map_err(String::as_str)
    }

    /// Why `lang` cannot be read with this data directory: the dictionary of a language that has no rules without
    /// one (Japanese, Chinese). `phonemize` returns an empty string then, so callers check this first.
    pub fn missing_data(&self, lang: Lang) -> Option<String> {
        match lang {
            Lang::Ja => self.japanese_status().err().map(|why| format!("Japanese needs the Open JTalk dictionary as ja-dic/ in the data directory (`python -m polyg2p fetch-ja` downloads it): {why}")),
            Lang::Zh | Lang::ZhTw | Lang::Gan | Lang::Hsn | Lang::Cjy => self.mandarin_status().err().map(|why| format!("Mandarin (and Gan, Xiang and Jin) needs zh.lex in the data directory: {why}")),
            Lang::Yue => self.cantonese_status().err().map(|why| format!("Cantonese needs yue.lex in the data directory: {why}")),
            _ => None,
        }
    }

    /// What is lost because a file of the data directory is missing or cannot be read, for a language that is read all the same
    /// (`missing_data`: one that is not read at all). The command line prints it.
    pub fn incomplete_data(&self, lang: Lang) -> Option<String> {
        if let Some(d) = self.data_dir.as_deref().filter(|d| !d.is_dir()) {
            return Some(format!("{}: no such data directory", d.display()));
        }
        match lang.base() {
            Lang::En if !self.english().has_lexicon() => Some("no usable en.lex in the data directory: most English words are said letter by letter".into()),
            Lang::Rules(_) => {
                let e = lang.rule_file()?;
                let model = e.rules().reader.unwrap_or(e.code);
                let lost = matches!(model, "fa" | "ps" | "ur") && self.reader(lang).is_none();
                lost.then(|| format!("no usable {model}.g2p in the data directory: the vowels that {} does not write are left out", e.name))
            }
            _ => None,
        }
    }

    /// `text` of `hak` or `cdo` with its Chinese characters in the Latin orthography of the language, and the characters without a reading;
    /// `None` for other languages and for text without characters.
    fn romanised(&self, text: &str, lang: Lang) -> Option<(String, Vec<char>)> {
        let t = romanised::table(lang.code())?;
        text.contains(zh::is_han).then(|| romanised::romanise(t, self.mandarin_status().ok(), text))
    }

    /// The Chinese characters of `text` that `lang` has no reading for, each once: [`G2p::phonemize`] leaves them out. For `hak` and `cdo`;
    /// all of them when `zh.lex`, which cuts the text into words, is not in the data directory.
    pub fn unread(&self, text: &str, lang: Lang) -> Vec<char> {
        let mut seen = std::collections::HashSet::new();
        let missing = self.romanised(text, lang).map_or(Vec::new(), |r| r.1);
        missing.into_iter().filter(|c| seen.insert(*c)).collect()
    }

    /// Optional Amharic gemination layer (empty without its table).
    pub fn amharic(&self) -> &am::Gem {
        self.am.get_or_init(|| am::Gem::load(self.data_dir.as_deref()))
    }

    /// `spell::heading`; English reads its headlines itself, German keeps what is no word (EU).
    fn heading(&self, text: &str, lang: Lang) -> Option<String> {
        if lang.is_non_latin() || lang.base() == Lang::En || !text.contains(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        spell::heading(text, lang, &|w| lang.base() != Lang::De || self.german().reads_as_word(w))
    }

    /// Phonemize running text. Bracketed tags (`[laughs]`, `[sighs]`, `[S1]`) pass through unchanged, other words in brackets are
    /// read; an empty line ends a sentence.
    pub fn phonemize(&self, text: &str, lang: Lang) -> String {
        if matches!(lang, Lang::FrCa | Lang::FrBe) {
            return fr_region::sounds(&fr_region::with(lang, || self.phonemize(text, Lang::Fr)), lang);
        }
        let lang = by_alphabet(text, lang);
        self.phonemize_decoded(&self.one_line(&cleaned(text, lang), lang), lang)
    }

    /// The text with the short words of its headings in small letters and its line breaks read.
    fn one_line<'t>(&self, text: &'t str, lang: Lang) -> std::borrow::Cow<'t, str> {
        match in_variety(lang, || self.heading(text, lang)) {
            Some(t) => clean::lines(&t, lang).into_owned().into(),
            None => clean::lines(text, lang),
        }
    }

    /// `phonemize` of a text whose character references are read (once: `&amp;lt;` is `&lt;`).
    fn phonemize_decoded(&self, text: &str, lang: Lang) -> String {
        let text = &*composed(text, lang);
        // Hakka and Eastern Min in Chinese characters
        if let Some((t, _)) = self.romanised(text, lang) {
            return self.phonemize_decoded(&t, lang);
        }
        let text = typed(text, lang);
        // a second script of a language: its spelling is converted and that language reads the text
        if let Some((r, l)) = lang.rule_file().map(|e| e.rules()).and_then(|r| Some((r, r.spelling_target()?))) {
            // its own [units] first: the other alphabet's symbols (км) are not known to that language
            let units = r.measures.as_ref().and_then(|_| norm::prenormalize(&text, lang));
            return self.phonemize_decoded(&norm::ascii_digits(&r.respell(units.as_deref().unwrap_or(&text)), l), l);
        }
        self.phonemize_text(&text, lang)
    }

    /// `phonemize` after the raw-text rules, which run once per text.
    fn phonemize_text(&self, text: &str, lang: Lang) -> String {
        if text.contains('[') {
            if let Some(out) = self.phonemize_with_tags(text, lang) {
                return out;
            }
        }
        if matches!(lang, Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy) {
            // whole sentences: words, readings, tone sandhi (zh.rs, yue.rs). Empty without the lexicon (`missing_data`)
            let en = |s: &str| self.phonemize_decoded(s, Lang::En);
            let text = written(text, lang);
            return match lang {
                Lang::Yue => self.cantonese_status().map_or(String::new(), |y| y.phonemize(&text, &en)),
                Lang::Gan | Lang::Hsn | Lang::Cjy => {
                    let city = match lang {
                        Lang::Gan => sinitic::City::Nanchang,
                        Lang::Hsn => sinitic::City::Changsha,
                        _ => sinitic::City::Taiyuan,
                    };
                    self.mandarin_status().map_or(String::new(), |z| sinitic::phonemize(z, &text, city, &en))
                }
                _ => self.mandarin_status().map_or(String::new(), |z| z.phonemize(&text, lang == Lang::ZhTw, &en)),
            };
        }
        if lang == Lang::Ja {
            // whole sentences: morphological analysis, then accent phrases (ja.rs). Empty without the dictionary:
            // callers that must not get that silently check `japanese_status()` first (the CLI exits 2, Python raises)
            let Some(j) = self.japanese() else { return String::new() };
            // its own prices, times and dates first, then the signs all languages share
            let text = &*ja_text::normalize(text);
            let codes = signs(text, lang);
            let text = codes.as_deref().unwrap_or(text);
            // words of scripts the dictionary does not have (Москва, 서울)
            if foreign_run(text, lang).is_some() {
                return self.japanese_with_others(text, lang);
            }
            // a run of Latin-script words that the dictionary does not know would be spelled letter by letter
            // (Maps: emɯeːpiːesɯ): the English engine reads such a run. Words the dictionary reads (iPhone, Google
            // in their Japanese form) and capital-letter acronyms (CD, NHK), which are spelled in Japanese too, stay
            // compared without accent marks, spaces and length, and with ei as e (A alone is ei, in a word eː)
            let flat = |s: String| s.chars().filter(|c| !matches!(c, ' ' | '↓')).collect::<String>().replace("ei", "e").replace('ː', "");
            // a word is spelled when the reading of its whole run holds its letter names (Google Maps: emɯeːpiːesɯ);
            // New York, read whole by the dictionary, is not
            let spelled = |w: &str, run: &str| {
                // short words, acronyms (as many capitals as small letters: NHK, iOS, mRNA) and vowelless abbreviations
                // (km, GmbH) are spelled in Japanese too
                let upper = w.chars().filter(|c| c.is_uppercase()).count();
                if w.chars().count() < 3 || upper >= w.chars().count() - upper || !w.chars().any(|c| "aeiouyAEIOUY".contains(c)) {
                    return false;
                }
                if !w.is_ascii() {
                    return true;
                }
                let names: String = w.chars().map(|c| flat(j.phonemize(&c.to_ascii_uppercase().to_string()))).collect();
                run.contains(&names)
            };
            // sentence marks after a run the English engine reads stay with it (hello。 hello、world), also past a
            // closing bracket or quote (「hello」。); an ellipsis is a comma, and a run of marks gives one (hello...)
            let mark = |c: char| match c {
                '。' | '.' => Some('.'),
                '、' | ',' | '…' => Some(','),
                '！' | '!' => Some('!'),
                '？' | '?' => Some('?'),
                _ => None,
            };
            let closing = |c: char| matches!(c, '」' | '』' | '）' | ')' | '”' | '’');
            let mut parts: Vec<String> = Vec::new();
            let mut pending = String::new();
            let runs = latin_runs(text);
            let mut strip = 0usize;
            for (k, &(latin, seg)) in runs.iter().enumerate() {
                let seg = &seg[std::mem::take(&mut strip)..];
                // letters written against digits (2nd, 4th, 5G) are read with them
                let digit_next = |r: Option<&(bool, &str)>, last: bool| {
                    r.and_then(|(_, t)| if last { t.chars().last() } else { t.chars().next() }).is_some_and(|c| c.is_ascii_digit())
                };
                let by_digit = digit_next(k.checked_sub(1).and_then(|i| runs.get(i)), true) || digit_next(runs.get(k + 1), false);
                let run = if latin { flat(j.phonemize(seg)) } else { String::new() };
                if latin && !by_digit && seg.split(|c: char| !crate::chars::letter(c)).any(|w| spelled(w, &run)) {
                    let p = j.phonemize(&pending);
                    let mut en = self.phonemize_decoded(seg, Lang::En).trim().to_string();
                    if let Some((_, next)) = runs.get(k + 1) {
                        let close: usize = next.chars().take_while(|&c| closing(c)).map(char::len_utf8).sum();
                        let lead: String = next[close..].chars().take_while(|&c| mark(c).is_some()).collect();
                        if let Some(m) = lead.chars().find_map(mark) {
                            en.push(m);
                            strip = close + lead.len();
                        }
                    }
                    parts.extend([p.trim().to_string(), en]);
                    pending.clear();
                } else {
                    pending.push_str(seg);
                }
            }
            if !pending.is_empty() {
                parts.push(j.phonemize(&pending).trim().to_string());
            }
            parts.retain(|p| !p.is_empty());
            return parts.join(" ");
        }
        let own = sign_words::variety(text, lang);
        let text = own.as_deref().unwrap_or(text);
        let plain = || self.phonemize_plain(text, lang.base(), lang.accent());
        let out = in_variety(lang, plain);
        match lang {
            Lang::EsLa | Lang::EsIn(_) => es::latin_american(&out),
            _ => out,
        }
    }

    /// Japanese text with words of other scripts: each is read by its own language, with the sentence mark after it.
    fn japanese_with_others(&self, text: &str, lang: Lang) -> String {
        let mut parts: Vec<String> = Vec::new();
        let mut rest = text;
        while let Some((from, to)) = foreign_run(rest, lang) {
            parts.push(self.phonemize_text(&rest[..from], lang));
            parts.push(self.other_script(&rest[from..to], lang).unwrap_or_default());
            rest = &rest[to..];
            parts.retain(|p| !p.is_empty());
            let marks = rest.len() - rest.trim_start_matches(|c: char| "」』）)”’。、！？.,!?".contains(c)).len();
            let mark = rest[..marks].chars().find_map(|c| match c {
                '。' | '.' => Some('.'),
                '、' | ',' => Some(','),
                '！' | '!' => Some('!'),
                '？' | '?' => Some('?'),
                _ => None,
            });
            // the particle of the foreign word belongs to it, not to the next phrase: 서울と東京
            const PARTICLES: &[(&str, &str)] = &[("から", "kaɾa"), ("まで", "made"), ("と", "to"), ("は", "wa"), ("が", "ɡa"), ("を", "o"), ("に", "ni"), ("で", "de"), ("の", "no"), ("も", "mo"), ("や", "ja"), ("へ", "e")];
            let particle = PARTICLES.iter().filter(|_| marks == 0).find(|(w, _)| rest.strip_prefix(w).is_some_and(|r| !r.starts_with(|c| ('ぁ'..='ゖ').contains(&c))));
            if let Some(p) = parts.last_mut() {
                p.extend(mark);
                p.extend(particle.map(|(_, ph)| *ph));
            }
            rest = &rest[particle.map_or(marks, |(w, _)| w.len())..];
        }
        parts.push(self.phonemize_text(rest, lang));
        parts.retain(|p| !p.is_empty());
        parts.join(" ")
    }

    /// Split around `[tag]` spans, phonemize the text between them, keep the tags.
    fn phonemize_with_tags(&self, text: &str, lang: Lang) -> Option<String> {
        let spans = clean::tag_spans(text);
        if spans.is_empty() {
            return None;
        }
        let mut parts: Vec<String> = Vec::new();
        let mut from = 0;
        for (a, b) in spans {
            let before = self.phonemize_text(text[from..a].trim(), lang);
            if !before.is_empty() {
                parts.push(before);
            }
            let (tag, rest) = (&text[a..b], &text[b..]);
            // punctuation glued to the tag stays with it: "[laughter]."
            // (Ethiopic marks included: "[laughs]።")
            let glued: String = rest.chars().take_while(|&c| text::KEPT_PUNCT.contains(&c) || matches!(lang, Lang::Am | Lang::Ti) && am::is_mark(c)).collect();
            from = b + glued.len();
            let punct = if matches!(lang, Lang::Am | Lang::Ti) { am::tag_marks(&glued) } else { glued };
            parts.push(format!("{tag}{punct}"));
        }
        let after = self.phonemize_text(text[from..].trim(), lang);
        if !after.is_empty() {
            parts.push(after);
        }
        Some(parts.join(" "))
    }

    /// `phonemize` for a language code that may carry a script subtag (`Lang::parse_script`): Arabic tagged
    /// `-Latn` is Arabizi, transliterated by `ar::arabizi` and read by the rules (without the tagger, the
    /// transliteration writes every vowel). `None` for an unknown code.
    pub fn phonemize_code(&self, text: &str, code: &str) -> Option<String> {
        let (code, register) = Lang::split_register(code);
        // a local Arabic variety (`ar-iq-mosul`, `ar-kw`): its parent's engine with its own consonants
        let local = ar::Accent::parse(code);
        let (lang, latn) = Lang::parse_script(local.map_or(code, |a| a.parent.code()))?;
        let run = || match lang.ar_dialect() {
            Some(d) if latn => ar::without_tagger(|| self.phonemize(&ar::arabizi(&clean::pass(text, lang), d), lang)),
            _ => self.phonemize(text, lang),
        };
        let run = || match local {
            Some(a) => ar::with_accent(a, run),
            None => run(),
        };
        Some(match register {
            Some(r) if lang.ar_dialect().is_some() => ar::with_register(r, run),
            Some(_) => return None,
            None => run(),
        })
    }

    fn phonemize_plain(&self, text: &str, lang: Lang, accent: Option<en_accent::Accent>) -> String {
        // telephone numbers, versions, sums, web addresses (codes.rs)
        let codes = signs(text, lang);
        let text = codes.as_deref().unwrap_or(text);
        let joined = names::joined(text, lang);
        let text = joined.as_deref().unwrap_or(text);
        // Arabic: letter variants and both digit sets first (ar::normalize), so the minus
        // sign and the symbols below see ASCII digits
        let arn;
        let text = if let Some(d) = lang.ar_dialect() {
            self.arabic_lexicon();
            arn = ar::prepare(text, d);
            arn.as_str()
        } else {
            text
        };
        // English: dates, times, amounts, telephone numbers, addresses, acronyms (en_text.rs)
        let en = if lang == Lang::En { en_text::rewrite(text, en_text::day_first(accent), &|w| self.english().has_word(w)) } else { None };
        let text = en.as_deref().unwrap_or(text);
        // written abbreviations, units, numeric dates, ordinals and clock times of some languages are read out (norm.rs)
        let pre = norm::prenormalize(text, lang);
        let text = pre.as_deref().unwrap_or(text);
        let text = &*text::spell_minus(text, lang);
        let text = &*text::spell_symbols(text, lang);
        if lang == Lang::Ru {
            return self.russian().phonemize_with_others(&spell::spell_russian_acronyms(text, &|w| self.russian().is_word(w)), &|w| {
                // (Київ, Ђорђе: words of the other Cyrillic alphabets)
                let by = script_lang(w).filter(|&l| l != Lang::Ru && script_of(l) == 1 && l.implemented() && !w.ends_with('ъ'));
                by.and_then(|l| handed_over(|| self.phonemize(w, l))).or_else(|| self.other_script(w, lang)).unwrap_or_else(|| {
                    // Безцвѣтныя: letters of the spelling before 1918
                    let new: String = w.chars().map(|c| "ѣіѳѵѢІѲѴ".chars().position(|l| l == c).and_then(|k| "еифиЕИФИ".chars().nth(k)).unwrap_or(c)).collect();
                    if new != w { self.russian().phonemize(&new) } else { String::new() }
                })
            });
        }
        let spelled;
        let text = if matches!(lang, Lang::Uk | Lang::Be | Lang::Bg | Lang::Mk | Lang::Sr | Lang::Hr | Lang::Bs | Lang::Kk | Lang::Hy | Lang::Mn) || lang.rule_file().is_some_and(|e| e.script == "Cyrl") {
            spelled = spell::spell_cyrillic_acronyms(text, lang);
            &*spelled
        } else {
            text
        };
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
        if matches!(lang, Lang::FrCa | Lang::FrBe) {
            let words = fr_region::with(lang, || self.phonemize_words(text, Lang::Fr));
            return words.into_iter().map(|(w, p)| (w, fr_region::sounds(&p, lang))).collect();
        }
        if matches!(lang.base(), Lang::Ru) {
            return Vec::new();
        }
        let lang = by_alphabet(text, lang);
        let text = cleaned(text, lang);
        let text = self.one_line(&text, lang);
        let text = composed(&text, lang);
        let text = &*typed(&text, lang);
        let outs = || self.plain_outs(text, lang.base(), lang.accent());
        in_variety(lang, outs)
            .into_iter()
            .filter(|o| !o.src.is_empty())
            .map(|o| (if o.src.starts_with(english_run::is_lent) { english_run::unlend(&o.src).to_lowercase() } else { o.src }, fold::fold(o.ph.trim_start_matches('\u{0}'))))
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
        // Arabic: letter variants, Arabic-Indic digits (٢٥, ۱۲) and separators (ar::normalize)
        let digits;
        let text = if let Some(d) = lang.ar_dialect() {
            // the per-word lexicon is read by the rules, so it is installed here too: an Arabizi (`-Latn`) or
            // tagger-off session never asks for the tagger, which installs it otherwise
            self.arabic_lexicon();
            digits = ar::prepare(text, d);
            digits.as_str()
        } else {
            text
        };
        // Arabic: the tagger restores the vowel marks the text leaves out, then the rules read them
        let marked;
        let text = match lang.ar_dialect().filter(|_| !ar::tagger_off()).and_then(|d| self.arabic_tagger(d).map(|tg| (tg, d))) {
            Some((tg, d)) => {
                marked = ar::diacritize(tg, text, d);
                marked.as_str()
            }
            None => match lang.ar_dialect() {
                Some(d) => {
                    marked = ar::as_typed(text, d);
                    marked.as_str()
                }
                None => text,
            },
        };
        // Arabic punctuation (، ؛ ؟) after the tagger, which reads it as written
        let punct;
        let text = if lang.ar_dialect().is_some() {
            punct = ar::punct(text);
            &*punct
        } else {
            text
        };
        // a rule-file language that leaves vowels out: the reading model writes them (reader.rs)
        let read;
        let text = match self.reader(lang) {
            Some(tg) => {
                read = reader::write_out(&tg, text);
                read.as_str()
            }
            None => text,
        };
        // (its code points are private: a text that has them itself loses them)
        let typed;
        let text = if chars::any_byte(text, |b| b == 0xF3) && text.contains(english_run::is_lent) {
            typed = text.replace(english_run::is_lent, "");
            &*typed
        } else {
            text
        };
        // the English in a text of another Latin-script language goes through the rest as words that are read as English (english_run.rs)
        let lent = (!lang.is_non_latin() && lang != Lang::En && lang.rule_file().is_none()).then(|| english_run::lend(text, lang, &|w| self.english().has_word(w)));
        let mut outs = self.token_outs(lent.flatten().as_deref().unwrap_or(text), lang);
        hetero::apply(self, lang, &mut outs);
        match lang {
            Lang::Es | Lang::EsLa | Lang::EsIn(_) => es::join(&mut outs),
            Lang::En | Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => {
                self.english().join(&mut outs);
                if let Some(a) = accent {
                    en_accent::apply(self.english(), &mut outs, a);
                }
            }
            Lang::De | Lang::Ru => {}
            Lang::It => it::join(&mut outs),
            Lang::Fr | Lang::FrCa | Lang::FrBe => {
                fr_ent::pass(&mut outs);
                fr::join(&mut outs)
            }
            Lang::Pt | Lang::PtPt => pt::join(&mut outs),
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
            Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy => ar::join(&mut outs, lang.ar_dialect().unwrap_or(ar::Dialect::Msa)),
            Lang::Am => {
                am::join(&mut outs);
                self.amharic().apply(&mut outs);
            }
            Lang::Bg => bg::join(&mut outs),
            Lang::Da => da::join(&mut outs),
            Lang::Nb => nb::join(&mut outs),
            Lang::Et => et::join(&mut outs),
            Lang::Hr | Lang::Sr | Lang::Bs => hr::join(&mut outs),
            Lang::Lt => lt::join(&mut outs),
            Lang::Mk => mk::join(&mut outs),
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
            Lang::Hy | Lang::Hyw => hy::join(&mut outs),
            Lang::Ka => ka::join(&mut outs),
            Lang::Vi | Lang::ViSouth | Lang::ViCentral => vi::join(&mut outs),
            Lang::Th => th::join(&mut outs),
            Lang::Lo => lo::join(&mut outs),
            Lang::My => my::join(&mut outs),
            Lang::Km => km::join(&mut outs),
            Lang::Ko => ko::join(&mut outs),
            // Japanese and Chinese do not use the word pipeline (see `phonemize`)
            Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => {}
            Lang::Rules(_) => {}
        }
        // ar.rs works with ASCII g; the output has the IPA letter, like every other language
        if lang.ar_dialect().is_some() {
            outs.iter_mut().filter(|o| o.ph.contains('g')).for_each(|o| o.ph = o.ph.replace('g', "ɡ"));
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
        self.token_steps(text, lang, &mut None)
    }

    /// `token_outs`; with a `trace` the words are not read: each `Out` holds the written word, and the trace says which part of
    /// the text it stands for (`spoken::pass`, the text form of a line).
    fn token_steps(&self, text: &str, lang: Lang, trace: &mut Option<spoken::Trace>) -> Vec<Out> {
        // Ethiopic punctuation is mapped to the kept marks before tokenizing (am.rs)
        let mapped;
        let text = if trace.is_some() {
            text
        } else if lang == Lang::Am {
            mapped = am::marks(text);
            mapped.as_str()
        } else if lang == Lang::Ti {
            mapped = ti::marks(text);
            mapped.as_str()
        } else {
            text
        };
        // per-language spelling fixes that must happen before words are split (ko.rs/uz.rs/hy.rs)
        let pre: Option<std::borrow::Cow<str>> = match lang {
            _ if trace.is_some() && !matches!(lang, Lang::Vi | Lang::El) => None,
            // composed (NFC) input: two-part vowel signs (ො ொ ে+া), precomposed Latin/Cyrillic letters
            Lang::Ko | Lang::Bn | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml | Lang::Si | Lang::Af | Lang::Az | Lang::Sq
            | Lang::Eo | Lang::Tl | Lang::Kk | Lang::Mn | Lang::Be | Lang::Lb => {
                Some(chars::nfc(text))
            }
            Lang::En => en_text::open_quotes(text).map(Into::into),
            Lang::Uz => Some(uz::prenormalize(text).into()),
            Lang::Hy | Lang::Hyw => Some(hy::prenormalize(text).into()),
            Lang::Vi => Some(vi::prenormalize(text).into()),
            Lang::Th => Some(th::prenormalize(text).into()),
            Lang::Lo => Some(lo::prenormalize(text).into()),
            // words are not separated: these also segment
            Lang::My => Some(my::prenormalize(text).into()),
            Lang::Km => Some(km::prenormalize(text).into()),
            Lang::Ha => Some(ha::prenormalize(text).into()),
            // abbreviations, Greek-capital acronyms, ranges, fractions, degrees (el_text.rs)
            Lang::El => Some(el_text::prenormalize(text).into()),
            Lang::Rules(i) if lang.is_non_latin() => {
                let r = ruleset::entry(i).rules();
                let t = ruleset::punct(text, r.comma_thousands);
                // the Burmese signs that stand for words only separate words where the rules do not read them (Shan)
                let sign = |c: char| matches!(c, '\u{104C}'..='\u{104F}') && !r.knows(c);
                Some(if t.chars().any(sign) { t.replace(sign, " ").into() } else { t })
            }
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
        let native = lang.is_indic() || matches!(lang, Lang::My | Lang::Km | Lang::Th | Lang::Lo) || lang.rule_file().is_some_and(|e| e.script != "Latn");
        let text = if native && chars::has_native_digit(text) {
            digits = text.chars().map(|c| native_digit(c).unwrap_or(c)).collect::<String>();
            digits.as_str()
        } else {
            text
        };
        // Finnish: thousands written with a space, minus signs, km/h (fi.rs)
        let fi_text = if lang == Lang::Fi { Some(fi::prenormalize(text)) } else { None };
        // vowel signs and viramas of other scripts stay in their words too (दिल्ली in English text)
        let native = native || chars::any_byte(text, |b| b >= 0xD8) && text.chars().any(|c| matches!(c as u32, 0x0600..=0x1CFF | 0x2C80..=0xABFF | 0x10A00..=0x1FFFF));
        let text = fi_text.as_deref().unwrap_or(text);
        let mut starts = trace.as_ref().map(|_| Vec::new());
        let toks = text::tokenize_at(text, native, lang != Lang::Fi, lang.rule_file().is_some(), starts.as_mut());
        let say = trace.is_some();
        if let (Some(t), Some(at)) = (trace.as_mut(), starts) {
            t.begin(text, at, &toks);
        }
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
            if let Some(t) = trace {
                t.step(ti, outs.len());
            }
            if lang == Lang::Fi {
                // inflected numerals and abbreviations, ordinals, dates, clock times, units
                let exp = fi::expand_token(&toks, ti, outs.last().map(|o| o.src.as_str()).unwrap_or(""));
                if let Some((pieces, used)) = exp {
                    if matches!(t, Tok::Word(_)) && toks.get(ti + 1) == Some(&Tok::Punct('.')) && !matches!(toks[..ti].iter().rev().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Num(_))) {
                        trace.iter_mut().for_each(spoken::Trace::full);
                    }
                    for p in pieces {
                        match p {
                            fi::Piece::Word(w) => self.put(say, &mut outs, &w, lang),
                            fi::Piece::Ph(_, src) if say => {
                                if matches!(t, Tok::Word(_)) {
                                    trace.iter_mut().for_each(spoken::Trace::keep);
                                }
                                self.put(say, &mut outs, &src, lang)
                            }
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
                    // multi-part abbreviations: z.B., z. B., d.h., sig.ra, i.d.R., d.v.s., J.-C. (the longest key wins);
                    // at most 4 parts, one separator (a space or hyphen) may follow each period
                    let mut found = abbrev_key(lang, &lw).map(|x| (x, ti + 2, lw.clone()));
                    // ALL-CAPS tokens (nl `BV.`) are never the lower-case one-part abbreviation
                    if w.chars().count() >= 2 && w.chars().all(|c| c.is_uppercase()) && !(lang.base() == Lang::Fr && lw == "mm") {
                        found = None;
                    }
                    // es gl ast an: D. is don (D. José), but a letter among initials (J. D. Salinger, D. H. Lawrence)
                    if lw == "d" && found.as_ref().is_some_and(|f| f.0 == "don") {
                        let initial = |w: &str| w.chars().count() == 1 && w.chars().all(char::is_uppercase);
                        let mut before = toks[..ti].iter().rev().filter(|t| !matches!(t, Tok::Sep));
                        let after = matches!((before.next(), before.next()), (Some(Tok::Punct('.')), Some(Tok::Word(p))) if initial(p));
                        if after || next_word(ti + 2).is_some_and(|n| initial(n)) {
                            found = None;
                        }
                    }
                    // fr vol, art, ex are words too (son dernier vol. / l'histoire de l'art. / mon ex.): abbreviations before
                    // a number, ex. also before a lower-case word
                    if lang.base() == Lang::Fr && matches!(lw.as_str(), "vol" | "art" | "ex") {
                        let word = match toks[ti + 2..].iter().find(|t| !matches!(t, Tok::Sep)) {
                            Some(Tok::Num(_)) => false,
                            Some(Tok::Word(x)) if lw == "ex" => x.chars().next().is_some_and(char::is_uppercase),
                            Some(Tok::Word(x)) => !x.chars().all(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'R')),
                            Some(_) => lw != "ex",
                            None => true,
                        };
                        if word {
                            found = None;
                        }
                    }
                    let single_found = found.clone();
                    // initials: every part one letter and the first a capital (`D. H. Lawrence`)
                    let mut cur_init = w.chars().count() == 1 && w.chars().all(|c| c.is_uppercase());
                    let mut initials = false;
                    let (mut cur_sp, mut hit_sp) = (false, false);
                    let (mut key, mut pos) = (lw.clone(), ti + 2);
                    for _ in 1..4 {
                        let sp = matches!(toks.get(pos), Some(Tok::Sep));
                        let wpos = pos + sp as usize;
                        let Some(Tok::Word(b)) = toks.get(wpos) else { break };
                        cur_init &= b.chars().count() == 1;
                        cur_sp |= sp;
                        let b = b.to_lowercase();
                        let dotted = toks.get(wpos + 1) == Some(&Tok::Punct('.'));
                        let plain = format!("{key}.{b}");
                        // fr: the hyphen of "J.-C." / "c.-à-d." is a separator token
                        let hyph = if sp && lang == Lang::Fr { Some(format!("{key}.-{b}")) } else { None };
                        let hit = [Some(&plain), hyph.as_ref()].into_iter().flatten().find_map(|k| abbrev_key(lang, k).map(|x| (x, k.clone())));
                        match hit {
                            Some((x, k)) => {
                                found = Some((x, if dotted { wpos + 2 } else { wpos + 1 }, k.clone()));
                                initials = cur_init;
                                hit_sp = cur_sp;
                                key = k;
                            }
                            None => key = plain,
                        }
                        if !dotted {
                            break;
                        }
                        pos = wpos + 2;
                    }
                    // a multi-part hit written as initials, or an era marker (a. C., d. C., J.-C.) with no year before it
                    if found.as_ref().is_some_and(|f| f.2.contains('.')) {
                        let era = matches!(found.as_ref().map(|f| f.2.as_str()), Some("a.c" | "d.c" | "j.-c" | "j.c"));
                        let mut before = toks[..ti].iter().rev().filter(|t| !matches!(t, Tok::Sep));
                        let era_bad = era && !before.next().is_some_and(|t| match t {
                            Tok::Num(_) => true,
                            // `apr. J.-C.`, `III sec. a.C.`: the era follows an abbreviation, not an initial (A. C. Francisco)
                            Tok::Punct('.') => !matches!(before.next(), Some(Tok::Word(p)) if p.chars().count() == 1 && p.chars().all(char::is_uppercase)),
                            // terzo secolo a.C., século terceiro a.C.
                            Tok::Word(r) => {
                                let century = |w: &str| ["secol", "sécul", "millenn", "milén", "milên"].iter().any(|s| w.to_lowercase().starts_with(s));
                                r.chars().all(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C' | 'M')) || century(r) || matches!(before.next(), Some(Tok::Word(p)) if century(p))
                            }
                            _ => false,
                        });
                        // (dotted letter acronyms U.S.A. stay when written without spaces)
                        if (initials && !era && !(!hit_sp && found.as_ref().is_some_and(|f| f.0.starts_with('#')))) || era_bad {
                            found = single_found;
                        }
                    }
                    if let Some((full, end, key)) = found {
                        if let (Some(t), true) = (trace.as_mut(), full.starts_with('#')) {
                            t.keep();
                        } else if let Some(letters) = full.strip_prefix('#') {
                            // dotted letter acronym (en p.m., U.S.): letter names, no stops
                            for l in letters.split(' ') {
                                outs.push(Out { ph: en::letter_name(l).to_string(), punct: String::new(), pause_after: false, src: l.to_string(), cap: false });
                            }
                        } else {
                            // (it S p A: spelled)
                            if full.split(' ').filter(|p| p.chars().count() == 1).count() < 2 {
                                trace.iter_mut().for_each(spoken::Trace::full);
                            }
                            for part in full.split(' ') {
                                // (bg така́: the accent of the table is not written where the word has it anyway; то́ would lose it)
                                let plain = Some(part.replace('\u{301}', "")).filter(|p| say && p.len() + 2 == part.len() && p.chars().count() > 2 && self.sounds_like(p, part, lang));
                                self.put(say, &mut outs, plain.as_deref().unwrap_or(part), lang);
                            }
                        }
                        // the period is the abbreviation's, not a sentence end, unless a sentence
                        // can end there (etc.) and the next word is capitalized
                        let cap_next = next_word(end).is_some_and(|w| w.chars().next().is_some_and(|c| c.is_uppercase()));
                        let title = norm::is_title(lang, &key);
                        let keep_dot = next_word(end).is_none() || cap_next && (norm::sentence_final(&key) || !matches!(lang, Lang::De | Lang::Lb) && !title);
                        // a number straight after the abbreviation (Nr. 5, ca. 20 km) continues the phrase
                        let keep_dot = keep_dot && !(matches!(toks[end..].iter().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Num(_))) && !norm::sentence_final(&key));
                        // (V.le Monza: no period at its end)
                        skip = if keep_dot && toks[end - 1] == Tok::Punct('.') { end - 1 } else { end };
                        true
                    } else {
                        false
                    }
                } => {}
                // a sentence-initial capital one-letter preposition (pl W/Z, cs S/Z/K/V, hu S), also before a number or a quote is the word, not a letter name
                Tok::Word(w) if prep_capital(lang, w)
                    && outs.last().is_none_or(|o| o.punct.ends_with(['.', '?', '!', ':']))
                    && matches!(toks.get(ti + 1), Some(Tok::Sep))
                    && matches!(toks[ti + 1..].iter().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Word(_) | Tok::Num(_))) =>
                {
                    if lang == Lang::Hu {
                        outs.push(Out { ph: "ʃ".into(), punct: String::new(), pause_after: false, src: "s".into(), cap: true });
                    } else {
                        self.put(say, &mut outs, &w.to_lowercase(), lang)
                    }
                }
                // id Rp 5.000 / Rp. 5.000: the amount, then rupiah
                Tok::Word(w) if lang == Lang::Id && w.eq_ignore_ascii_case("rp") && {
                    let mut k = ti + 1;
                    if toks.get(k) == Some(&Tok::Punct('.')) {
                        k += 1;
                    }
                    while toks.get(k) == Some(&Tok::Sep) {
                        k += 1;
                    }
                    matches!(toks.get(k), Some(Tok::Num(_)))
                } => {
                    let mut k = ti + 1;
                    if toks.get(k) == Some(&Tok::Punct('.')) {
                        k += 1;
                    }
                    while toks.get(k) == Some(&Tok::Sep) {
                        k += 1;
                    }
                    let Some(Tok::Num(n)) = toks.get(k) else { unreachable!() };
                    words.clear();
                    num::expand(n, lang, "", "", &mut words);
                    words.push("rupiah".into());
                    for w in words.drain(..) {
                        self.put(say, &mut outs, &w, lang);
                    }
                    skip = k + 1;
                }
                // Dr Jones, without the period
                Tok::Word(w) if matches!(w.as_str(), "Dr" | "Др") && toks.get(ti + 1) == Some(&Tok::Sep) && matches!(toks.get(ti + 2), Some(Tok::Word(x)) if x.starts_with(char::is_uppercase))
                    && abbrev_key(lang, &w.to_lowercase()).is_some() => {
                    // (др. is други in Bulgarian and Macedonian)
                    let title = if matches!(lang, Lang::Bg | Lang::Mk) { "доктор" } else { abbrev_key(lang, &w.to_lowercase()).unwrap_or(w) };
                    trace.iter_mut().for_each(spoken::Trace::full);
                    for part in title.split(' ') {
                        self.put(say, &mut outs, part, lang);
                    }
                }
                Tok::Word(w) if say && let Some(full) = spoken::whole(w, lang).filter(|full| self.sounds_like(w, full, lang)) => {
                    trace.iter_mut().for_each(spoken::Trace::full);
                    for part in full.split(' ') {
                        self.put(say, &mut outs, part, lang);
                    }
                }
                // en Mr. Jones, vs., etc.: the phonemes come later (en.rs, expand_titles)
                Tok::Word(w) if say && lang == Lang::En && let Some(full) = en::title(&w.to_lowercase(), toks.get(ti + 1) == Some(&Tok::Punct('.')) && !matches!(toks.get(ti + 2), Some(Tok::Punct(_)))) => {
                    trace.iter_mut().for_each(spoken::Trace::full);
                    self.put(say, &mut outs, full, lang);
                    let next = toks[ti + 1..].iter().skip(1).find(|t| !matches!(t, Tok::Sep));
                    if toks.get(ti + 1) == Some(&Tok::Punct('.')) && full != "etcetera" && matches!(next, Some(Tok::Word(_) | Tok::Num(_))) {
                        skip = ti + 2;
                    }
                }
                // words of another script in a row are read as one phrase: السلام عليكم
                Tok::Word(w) if !w.is_ascii() && {
                    let id = foreign_id(w, lang);
                    let next = |k: usize| toks.get(k) == Some(&Tok::Sep) && matches!(toks.get(k + 1), Some(Tok::Word(x)) if id.is_some() && foreign_id(x, lang) == id);
                    let mut k = ti + 1;
                    while next(k) && k < ti + 40 {
                        k += 2;
                    }
                    skip = k;
                    k > ti + 1
                } => {
                    let run = toks[ti..skip].iter().filter_map(|t| if let Tok::Word(w) = t { Some(w.as_str()) } else { None }).collect::<Vec<_>>().join(" ");
                    self.put(say, &mut outs, &run, lang);
                }
                // A4, B12, E5: the name of the letter, never the word; a lone A in the text of another script (витамин A) as well,
                // unless an English word follows it (A Beautiful Mind)
                Tok::Word(w) if !say && w.len() == 1 && w.starts_with(|c: char| c.is_ascii_uppercase()) && lang.base() != Lang::En && {
                    let digits = matches!(toks.get(ti + 1), Some(Tok::Num(_)));
                    let phrase = matches!((toks.get(ti + 1), toks.get(ti + 2)), (Some(Tok::Sep), Some(Tok::Word(x))) if x.len() > 1 && is_latin_word(x));
                    let own = lang.rule_file().is_some_and(|e| e.rules().reads(w) && lang.is_non_latin());
                    let name = if own || matches!(lang, Lang::Uk | Lang::El) {
                        None
                    } else if lang.is_non_latin() {
                        (w == "A" && (digits || !phrase)).then(|| en::letter_name("a").to_string())
                    } else if digits {
                        // (German, Finnish: the letter alone has its name already)
                        let mut alone = Vec::new();
                        self.push_word(&mut alone, w, lang);
                        spell::spell(w, lang).filter(|s| !s.is_empty() && !alone.iter().any(|o| o.ph.contains('ˈ')))
                    } else {
                        None
                    };
                    let found = name.is_some();
                    // (the capital in `src`: `a` is an article or a preposition for the sentence pass)
                    outs.extend(name.map(|ph| Out { ph, punct: String::new(), pause_after: false, src: w.clone(), cap: true }));
                    found
                } => {}
                // one letter with a period (k. t. p.) is an abbreviation that has no entry, also where the letter alone is a word;
                // so is a capital written against a number (М06)
                Tok::Word(w) if w.chars().count() == 1 && (toks.get(ti + 1) == Some(&Tok::Punct('.')) || lang.is_non_latin() && w.chars().all(char::is_uppercase) && matches!(toks.get(ti + 1), Some(Tok::Num(_)))) => {
                    let mut read = Vec::new();
                    self.push_word(&mut read, w, lang);
                    if uk::word_at_end(&toks, ti, lang) || !(read.len() == 1 && spell::no_vowel(&read[0].ph) && self.push_names(say, &mut outs, w, lang)) {
                        self.put(say, &mut outs, w, lang);
                    }
                }
                Tok::Word(w) => self.put(say, &mut outs, w, lang),
                // pt R$ 12,50 / R$12,50: reais, then centavos (the R is the sign's, not a letter)
                Tok::Sym('$') if lang == Lang::Pt && ti > 0 && matches!(&toks[ti - 1], Tok::Word(w) if w == "R")
                    && matches!(toks[ti + 1..].iter().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Num(_))) => {
                    let k = ti + 1 + toks[ti + 1..].iter().position(|t| !matches!(t, Tok::Sep)).unwrap_or(0);
                    let Tok::Num(n) = &toks[k] else { unreachable!() };
                    if outs.last().is_some_and(|o| o.src == "r") {
                        outs.pop();
                        trace.iter_mut().for_each(spoken::Trace::join);
                    }
                    // R$ 2,5 bilhões: dois vírgula cinco bilhões de reais
                    let (scale, end) = scale_after(&toks, k + 1, lang);
                    if !scale.is_empty() {
                        words.clear();
                        num::currency('R', n, &scale, lang, &mut words);
                        for w in words.drain(..) {
                            self.put(say, &mut outs, &w, lang);
                        }
                        skip = end;
                        continue;
                    }
                    let (int, cents) = match n.rsplit_once(',') {
                        Some((a, b)) if (1..=2).contains(&b.len()) && b.chars().all(|c| c.is_ascii_digit()) => (a, Some(if b.len() == 1 { format!("{b}0") } else { b.to_string() })),
                        _ => (n.as_str(), None),
                    };
                    words.clear();
                    num::expand(int, lang, "", "", &mut words);
                    words.push(if int == "1" { "real" } else { "reais" }.into());
                    if let Some(c) = cents.filter(|c| c != "00") {
                        words.push("e".into());
                        num::expand(c.trim_start_matches('0'), lang, "", "", &mut words);
                        words.push(if c == "01" { "centavo" } else { "centavos" }.into());
                    }
                    for w in words.drain(..) {
                        self.put(say, &mut outs, &w, lang);
                    }
                    skip = k + 1;
                }
                Tok::Sym(c) if num::is_currency(*c) && {
                    // the sign may be followed by a space: "€ 12,50" (not "12,50 € 3": a number before it owns the sign)
                    let before = toks[..ti].iter().rev().find(|t| !matches!(t, Tok::Sep));
                    !(toks.get(ti + 1) == Some(&Tok::Sep) && matches!(before, Some(Tok::Num(_))))
                        && matches!(toks[ti + 1..].iter().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Num(_)))
                } => {
                    let k = ti + 1 + toks[ti + 1..].iter().position(|t| !matches!(t, Tok::Sep)).unwrap_or(0);
                    let Tok::Num(n) = &toks[k] else { unreachable!() };
                    // US$ 5, R$ 5: the letters belong to the sign
                    let mut sign = *c;
                    if let (true, Some(Tok::Word(w))) = (sign == '$' && lang != Lang::En, ti.checked_sub(1).map(|j| &toks[j])) {
                        let real = w == "R" && num::joint_amount('R', lang);
                        if (real || w == "US") && outs.last().is_some_and(|o| o.src.eq_ignore_ascii_case(w)) {
                            outs.pop();
                            trace.iter_mut().for_each(spoken::Trace::join);
                            sign = if real { 'R' } else { sign };
                        }
                    }
                    let (scale, end) = scale_after(&toks, k + 1, lang);
                    words.clear();
                    num::currency(sign, n, &scale, lang, &mut words);
                    for w in words.drain(..) {
                        self.put(say, &mut outs, &w, lang);
                    }
                    skip = end;
                }
                // 1 €, 5 $: as €1, $5
                Tok::Num(n) if {
                    let k = ti + 1 + usize::from(toks.get(ti + 1) == Some(&Tok::Sep));
                    matches!(toks.get(k), Some(Tok::Sym(c)) if num::is_currency(*c) && num::joint_amount(*c, lang)) && !matches!(toks.get(k + 1), Some(Tok::Num(_)))
                } => {
                    let k = ti + 1 + usize::from(toks.get(ti + 1) == Some(&Tok::Sep));
                    let Tok::Sym(c) = toks[k] else { unreachable!() };
                    words.clear();
                    num::currency(c, n, &[], lang, &mut words);
                    for w in words.drain(..) {
                        self.put(say, &mut outs, &w, lang);
                    }
                    skip = k + 1;
                }
                // ordinals written with a digit: cs/hu `5. května` (period dropped), el `21ου`
                Tok::Num(n) if ordinal_tokens(lang, n, &toks, ti, &mut words) => {
                    skip = if lang == Lang::El { ti + 2 } else { ti + 2 };
                    for w in words.drain(..) {
                        self.put(say, &mut outs, &w, lang);
                    }
                }
                Tok::Num(n) => {
                    // look at the next word for context (years, units, currency suffixes)
                    // (within a few tokens: a list of thousands of numbers has no next word)
                    let next = toks[ti + 1..].iter().take(40).find_map(|t| match t {
                        Tok::Word(w) => Some(w.as_str()),
                        Tok::Sym(_) | Tok::Punct(_) => Some(""),
                        _ => None,
                    });
                    // 200 grandes ciudades: doscientas
                    let next = match (lang.base(), next) {
                        (Lang::Es, Some(w)) => {
                            let mut after = toks[ti + 1..].iter().take(8).filter(|t| !matches!(t, Tok::Sep)).skip(1);
                            Some(es_text::counted(w, if let Some(Tok::Word(a)) = after.next() { a } else { "" }))
                        }
                        _ => next,
                    };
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
                    } else if lang == Lang::De
                        && n.ends_with('0')
                        && n.chars().all(|c| c.is_ascii_digit())
                        && let Some(Tok::Word(sfx)) = toks.get(ti + 1)
                        && matches!(sfx.split('-').next(), Some("er" | "ern" | "ers"))
                    {
                        // decades: 1920er = neunzehnhundertzwanziger, den 70ern = siebzigern (the -er adjective
                        // ending is written against the digits)
                        num::expand(n, lang, "", "", &mut words);
                        // (die 1960er-Jahre)
                        let (end, rest) = sfx.split_once('-').unwrap_or((sfx, ""));
                        if let Some(last) = words.last_mut() {
                            last.push_str(end);
                        }
                        words.extend(rest.split('-').filter(|w| !w.is_empty()).map(String::from));
                        skip = ti + 2;
                    } else {
                        // Kapitel 1 Seite 10: the number belongs to the noun before it
                        let mut back = toks[..ti].iter().rev().take(6).filter(|t| !matches!(t, Tok::Sep)).map(|t| if let Tok::Word(w) = t { w.to_lowercase() } else { String::new() });
                        let (noun, before) = (back.next().unwrap_or_default(), back.next().unwrap_or_default());
                        num::expand_before(n, lang, &prev, next.unwrap_or(""), !num_gender::label(&noun, &before), &mut words);
                    }
                    if lang == Lang::Am && !words.is_empty() {
                        // a prefix or a suffix written against the digits is one word with
                        // them: በ5 → በአምስት, 5ኛ → አምስተኛ. Any other word stays apart: 5ሰዎች
                        let before = match ti.checked_sub(1).map(|k| &toks[k]) {
                            Some(Tok::Word(w)) if am::num_prefix(w) && outs.last().is_some_and(|o| o.src == *w) => {
                                trace.iter_mut().for_each(spoken::Trace::join);
                                outs.pop().map(|o| o.src)
                            }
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
                    if lang == Lang::Ti && !words.is_empty() && !say {
                        // a proclitic written against the digits keeps its vowel: ብ13 → bɨ (ti.rs)
                        if let Some(Tok::Word(w)) = ti.checked_sub(1).map(|k| &toks[k]) {
                            if let (Some(p), Some(o)) = (ti::proclitic(w), outs.last_mut()) {
                                if o.src == *w {
                                    o.ph = p.to_string();
                                }
                            }
                        }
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
                        self.put(say, &mut outs, &w, lang);
                    }
                }
                // 2,5 millions €, 1 $: after the number, with its scale word
                Tok::Sym(c) if num::is_currency(*c) && lang != Lang::En && {
                    let mut back = toks[..ti].iter().rev().filter(|t| !matches!(t, Tok::Sep));
                    matches!(back.next(), Some(Tok::Num(_))) || matches!(toks[..ti].iter().rev().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Word(w)) if num::scale_word(lang, w).is_some()) && matches!(back.next(), Some(Tok::Num(_) | Tok::Word(_)))
                } => {
                    let (num, scale) = match toks[..ti].iter().rev().find(|t| !matches!(t, Tok::Sep)) {
                        Some(Tok::Num(n)) => (n.as_str(), None),
                        Some(Tok::Word(w)) => ("", num::scale_word(lang, w)),
                        _ => ("", None),
                    };
                    for w in num::currency_after(*c, lang, num, scale) {
                        self.put(say, &mut outs, &w, lang);
                    }
                }
                Tok::Sym(c) => {
                    if let Some(ws) = num::symbol(*c, lang) {
                        for w in ws.split(' ') {
                            self.put(say, &mut outs, w, lang);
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
                    self.put(say, &mut outs, dot, lang);
                }
                // etc., St.; ecc.?: the period belongs to the abbreviation, the next mark is the pause
                Tok::Punct('.') if ti > 0 && matches!(toks[ti - 1], Tok::Word(_)) && matches!(toks.get(ti + 1), Some(Tok::Punct(',' | ';' | ':' | '?' | '!'))) => {}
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

    /// Does the reading of a word depend on more than its lower-case form: capitals, the data of this `G2p`, a variety kept in a
    /// thread-local? Other words are remembered (memo.rs).
    fn varies(w: &str, lang: Lang) -> bool {
        match lang.base() {
            Lang::En | Lang::It | Lang::De | Lang::Ru | Lang::Mn | Lang::Kk | Lang::Tr | Lang::Pt | Lang::Vi => true,
            Lang::Sv => w == "Tom",
            Lang::Es => es::by_capital(w),
            Lang::Rules(i) => ruleset::entry(i).rules().spelling_target().is_some() || ruleset::entry(i).rules().english.is_some(),
            l => l.ar_dialect().is_some(),
        }
    }

    /// The word reader of `lang` alone (no acronym, foreign-script or letter-folding step).
    fn read_word(&self, w: &str, lw: &str, lang: Lang, outs: &mut Vec<Out>) -> String {
        if Self::varies(w, lang) { self.read_word_new(w, lw, lang, outs) } else { memo::word(lang.code(), lw, || self.read_word_new(w, lw, lang, outs)) }
    }

    fn read_word_new(&self, w: &str, lw: &str, lang: Lang, outs: &mut Vec<Out>) -> String {
            if let Some(p) = english_in::reads(lang).and_then(|code| english_in::word(code, lw)) {
                return p;
            }
            match lang {
                Lang::Es | Lang::EsLa | Lang::EsIn(_) => es::word(if es::by_capital(w) { w } else { &lw }),
                Lang::En | Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => self.english().word(w, outs),
                Lang::It => self.italian().word(&lw),
                Lang::De => self.german().word(w),
                Lang::Ru => self.russian().phonemize(w),
                Lang::Fr | Lang::FrCa | Lang::FrBe => fr::word(&lw),
                Lang::Pt | Lang::PtPt => pt::word(&lw),
                Lang::Pl => pl::word(&lw),
                Lang::Uk => uk::word(&lw),
                Lang::Tr => tr::word_cased(&lw, w.starts_with(char::is_uppercase)),
                Lang::Nl => chars::foreign_sh(nl::word(&lw)),
                Lang::Cs => cs::word(&lw),
                Lang::El => el::word(&lw),
                Lang::Ro => ro::word(&lw),
                Lang::Hu => hu::word(&lw),
                Lang::Fi => fi::word(&lw),
                // capitalised Tom is the name (tˈɔm); the adjective tom is lower case (sv.wiktionary tom: tʊm / toːm)
                Lang::Sv if w == "Tom" => "tˈɔm".to_string(),
                Lang::Sv => chars::foreign_sh(sv::word(&lw)),
                Lang::Id => id::word(&lw),
                Lang::Ca => ca::word(&lw),
                Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy => ar::word_in(lw, lang.ar_dialect().unwrap_or(ar::Dialect::Msa)),
                Lang::Am => am::word(&lw),
                Lang::Bg => bg::word(&lw),
                Lang::Da => da::word(&lw),
                Lang::Nb => nb::word(&lw),
                Lang::Et => chars::foreign_sh(et::word(&lw)),
                Lang::Hr => hr::croatian(&lw),
                Lang::Sr | Lang::Bs => hr::word(&lw),
                Lang::Lt => lt::word(&lw),
                Lang::Mk => mk::word(&lw),
                Lang::Lv => lv::word(&lw),
                Lang::Sk => sk::word(&lw),
                Lang::Sl => sl::word(&lw),
                Lang::Ti => ti::word(&lw),
                Lang::Sw => sw::word(&lw),
                Lang::Ha => ha::word(&lw),
                Lang::Zu => zu::word(&lw),
                Lang::Xh => xh::word(&lw),
                Lang::Af => chars::foreign_sh(af::word(&lw)),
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
                Lang::Lb => chars::foreign_sh(lb::word(&lw)),
                Lang::Be => be::word(&lw),
                Lang::Mn => mn::word_with(&lw, if mn::loan_shape(&lw) { mn::loan_stress(&lw, |w| self.russian().dictionary_stress(w)) } else { None }),
                Lang::La => la::word(&lw),
                Lang::Eo => eo::word(&lw),
                Lang::Ms => ms::word(&lw),
                Lang::Tl => tl::word(&lw),
                Lang::Sq => sq::word(&lw),
                Lang::Az => az::word(&lw),
                Lang::Uz => uz::word(&lw),
                Lang::Kk => kk::read(&lw, |w| self.russian().dictionary_stress(w)),
                Lang::Hy => hy::word(&lw),
                Lang::Hyw => hy::word_western(&lw),
                Lang::Ka => ka::word(&lw),
                Lang::Vi | Lang::ViSouth | Lang::ViCentral => vi::word(&lw),
                Lang::Th => th::word(&lw),
                Lang::Lo => lo::word(&lw),
                Lang::My => my::word(&lw),
                Lang::Km => km::word(&lw),
                Lang::Ko => ko::word(&lw),
                Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => String::new(),
                Lang::Rules(i) => {
                    let r = ruleset::entry(i).rules();
                    match r.spelling_target() {
                        Some(l) => {
                            let w = r.word(lw);
                            self.read_word(&w, &w, l, outs)
                        }
                        None if r.english.is_some() => self.english_in(lang, lw).map_or_else(|| memo::word(lang.code(), lw, || r.word(lw)), |(_, ph)| ph),
                        None => r.word(&lw),
                    }
                }
            }
    }

    /// `english = ` of a rule file: a lower-case word that the file does not list and the English dictionary has, in the phones of
    /// English and in those the file writes for them. Not a word only the English letter rules could read: most of those are the
    /// file's own spellings.
    pub fn english_in(&self, lang: Lang, lw: &str) -> Option<(String, String)> {
        let r = lang.rule_file()?.rules();
        let by = Lang::parse(r.english?)?;
        if r.has_reading(lw) || !lw.is_ascii() || lw.len() < 2 {
            return None;
        }
        let en = self.english();
        let Some(ga) = en.lexicon_form(lw) else {
            // a compound with such a word in it
            let parts: Vec<&str> = lw.split('-').filter(|p| !p.is_empty()).collect();
            if parts.len() < 2 {
                return None;
            }
            let read: Vec<_> = parts.iter().map(|p| self.english_in(lang, p)).collect();
            return read.iter().any(Option::is_some).then(|| {
                let all = read.into_iter().zip(&parts).map(|(e, p)| e.unwrap_or_else(|| (p.to_string(), r.word(p))));
                all.reduce(|a, b| (format!("{}-{}", a.0, b.0), a.1 + &b.1)).unwrap_or_default()
            });
        };
        let ph = by.accent().map_or_else(|| ga.to_string(), |a| en_accent::word_at(en, ga, lw, a, true, true).0);
        let ph = en_accent::schwa_letters(&ph, lw);
        let own = r.english_word(&ph);
        Some((ph, own))
    }

    /// Non-ASCII Latin letters that `lang`'s reader drops without a sound (ø, ł, ř, ñ in a language whose
    /// rules have no reading for them), found once per language by reading each letter alone and between
    /// vowels. Names and loans keep their base letter instead of losing it: Dvořák, Łódź, Ærø.
    fn dropped_letters(&self, lang: Lang) -> std::sync::Arc<Vec<char>> {
        if let Some(v) = self.dropped.lock().unwrap().get(&lang) {
            return v.clone();
        }
        // ʔ does not count: a Tagalog word list gives the probe word itself a final one
        let sounds = |s: String| s.chars().filter(|c| crate::chars::letter(*c) && !matches!(c, 'ˈ' | 'ˌ' | 'ː' | 'ˑ' | 'ʔ')).collect::<String>();
        let mut scratch = Vec::new();
        // (Lithuanian without its tagger, which asks for a millisecond a word and drops no letter)
        // (Danish and Swedish by their letter rules: the model behind the lexicon makes up a reading for a letter it hardly knows)
        let mut rd = |t: &str| {
            sounds(match lang {
                Lang::Lt => lt::untagged(t),
                Lang::Da => da::by_letters(t),
                Lang::Sv => sv::rules(t),
                _ => self.read_word(t, t, lang, &mut scratch),
            })
        };
        // a dropped letter adds no sound; it may still shift a neighbour (a German vowel before it reads short)
        let n = |s: String| s.chars().count();
        let (pata, ka) = (n(rd("pata")), n(rd("ka")));
        let mut v = Vec::new();
        for c in (0x00C0u32..=0x024F).chain(0x1E00..=0x1EFF).filter_map(char::from_u32) {
            if !c.is_lowercase() || fold_letter(c).is_none() {
                continue;
            }
            if rd(&c.to_string()).is_empty() && n(rd(&format!("pa{c}ta"))) == pata && n(rd(&format!("ka{c}"))) == ka {
                v.push(c);
            }
        }
        let v = std::sync::Arc::new(v);
        self.dropped.lock().unwrap().insert(lang, v.clone());
        v
    }

    /// `w` with each letter that `lang` drops replaced by its base letter(s), or `None` when nothing changes.
    fn fold_dropped(&self, w: &str, lang: Lang) -> Option<String> {
        let cand = |c: char| !c.is_ascii() && c.is_alphabetic() && fold_letter(c).is_some();
        if !w.chars().any(cand) {
            return None;
        }
        let drop = self.dropped_letters(lang);
        // a rule file reads the letters of its left sides itself
        let rules = lang.rule_file().map(|e| e.rules());
        let drop = |l: &char| drop.contains(l) && !rules.is_some_and(|r| r.knows(*l));
        let mut out = String::with_capacity(w.len());
        let mut changed = false;
        for c in w.chars() {
            let mut lc = c.to_lowercase();
            let l = lc.next().filter(|_| lc.next().is_none()).unwrap_or(c);
            match (cand(c) && drop(&l)).then(|| fold_letter(c)).flatten() {
                Some(f) => {
                    out.push_str(&f);
                    changed = true;
                }
                None => out.push(c),
            }
        }
        changed.then_some(out)
    }

    /// The reading of a word (or of a few words of one other script) that has letters of a script `lang` is not written in:
    /// each stretch of one script by the language of that script. `None` when all letters are the language's own, or when
    /// nothing reads the others.
    fn other_script(&self, w: &str, lang: Lang) -> Option<String> {
        let own = own_scripts(lang);
        if !w.chars().any(|c| !own.contains(&script_id(c)) && !neutral(c)) {
            return None;
        }
        let parts = script_parts(w);
        // one letter typed for its look (Avar магIарул with a Latin I, a Cyrillic а in a Latin word) does not cut a word
        if parts.len() > 1 && parts.iter().all(|(id, p)| own.contains(id) || *id < 3 && p.chars().filter(|&c| !neutral(c)).count() == 1) {
            return None;
        }
        let mut all = Vec::new();
        let mut read = false;
        for &(id, part) in &parts {
            let ph = if own.contains(&id) {
                let mut sub = Vec::new();
                self.push_word(&mut sub, part, lang);
                sub.into_iter().map(|o| o.ph).collect::<Vec<_>>().join(" ")
            } else if id == 2 && w.chars().filter(|c| crate::chars::letter(*c)).count() == 1 {
                return None;
            } else {
                // Cyrillic words of a language that has a file for them: az-cyrl, ku-cyrl (Arabic ones in a Kazakh text are Arabic)
                let by = if id == 0 { Some(Lang::En) } else { alphabet_file(id, lang).filter(|_| id == 1).or_else(|| script_reader(id, part)) };
                let Some(by) = by.filter(|&l| l.implemented() && self.missing_data(l).is_none()) else { continue };
                handed_over(|| self.phonemize(part, by)).unwrap_or_default()
            };
            let ph = ph.trim_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | '!' | '?' | ';' | ':'));
            if ph.contains(|c: char| crate::chars::letter(c)) {
                read |= !own.contains(&id);
                all.push(ph.to_string());
            }
        }
        read.then(|| all.join(" "))
    }

    /// The Bantu languages put their prefixes before an acronym, with a hyphen or without one (`i-NHK`, `iMS`, `yeFIC`), and names join
    /// one by a hyphen (`US-China`, `Super-G`): the acronym is spelled, the rest is read as a word.
    fn acronym_inside(&self, w: &str, lang: Lang, outs: &mut Vec<Out>) -> Option<String> {
        if !w.bytes().skip(1).any(|b| b.is_ascii_uppercase()) || !matches!(lang.code(), "sw" | "zu" | "xh" | "sn" | "nso" | "ny" | "ln" | "lg" | "kam" | "luo" | "umb") {
            return None;
        }
        let parts: Vec<&str> = w.split(['-', '‐']).filter(|p| !p.is_empty()).collect();
        let letters = |p: &str| {
            let one = p.len() == 1 && p.chars().all(|c| c.is_ascii_uppercase() && !"AEIOU".contains(c));
            if spell::is_spelled(p, lang) || parts.len() > 1 && one { spell::spell(p, lang) } else { None }
        };
        let mut found = false;
        let mut all: Vec<String> = Vec::new();
        for p in &parts {
            // the prefix ends in a vowel, so mRNA is none
            let cut = p.find(|c: char| !c.is_ascii_lowercase()).unwrap_or(0);
            let ph = if let Some(ph) = letters(p) {
                found = true;
                ph
            } else if let (true, Some(ph)) = (cut > 0 && p[..cut].ends_with(['a', 'e', 'i', 'o', 'u']), letters(&p[cut..])) {
                found = true;
                self.read_word(&p[..cut], &p[..cut], lang, outs).replace(['ˈ', 'ˌ'], "") + &ph
            } else {
                self.read_word(p, &p.to_lowercase(), lang, outs)
            };
            all.push(ph);
        }
        found.then(|| all.join(" "))
    }

    /// The names of the letters of `w` (`spell::letter_names`), in a trace as they are written; false when the language has none for them.
    fn push_names(&self, say: bool, outs: &mut Vec<Out>, w: &str, lang: Lang) -> bool {
        if lang.base() == Lang::En || lang.rule_file().is_some() {
            return false;
        }
        let Some((names, words)) = spell::letter_names(w, lang).filter(|n| n.1 || !say) else { return false };
        if words {
            for n in names.split(' ') {
                self.put(say, outs, n, lang);
            }
        } else {
            outs.push(Out { ph: names, punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.chars().next().is_some_and(char::is_uppercase) });
        }
        true
    }

    /// The reading of a name of `names.rs`, with its ending, and of a word that ends in an acronym (ChatGPT, OpenAI): the word, then the
    /// names of the letters.
    fn known_name(&self, w: &str, lang: Lang, outs: &mut Vec<Out>) -> Option<String> {
        if let Some((name, ending)) = names::find(w, lang) {
            let mut ph = match name.strip_prefix('/') {
                Some(ph) => ph.to_string(),
                None if ending.is_empty() || ending.starts_with(['\'', '-']) => self.read_word(&name, &name, lang, outs),
                None => {
                    let whole = format!("{name}{ending}");
                    return Some(self.read_word(&whole, &whole, lang, outs));
                }
            };
            // the s of the plural is silent in French
            if ending == "s" && lang == Lang::Fr {
                return Some(ph);
            }
            let ending = ending.trim_start_matches(['\'', '-']);
            if !ending.is_empty() {
                let read = self.read_word(ending, ending, lang, outs);
                // (a lone s is the ending, not the letter's name)
                let read = if ending == "s" && read.chars().count() > 1 { "s" } else if ending == "t" && lang == Lang::Hu { "t" } else { &*read };
                ph.extend(read.chars().filter(|c| !matches!(c, 'ˈ' | 'ˌ')));
            }
            return Some(ph);
        }
        let head = w.trim_end_matches(|c: char| c.is_ascii_uppercase());
        let end = &w[head.len()..];
        if head.len() < 4 || !(2..=5).contains(&end.len()) || !head.bytes().skip(1).all(|b| b.is_ascii_lowercase()) || !head.is_ascii() || !spell::is_spelled(end, lang) {
            return None;
        }
        let low = head.to_lowercase();
        let first = if low == "chat" { names::chat(lang) } else { None };
        let first = match first {
            Some(n) => n.strip_prefix('/').map_or_else(|| self.read_word(n, n, lang, outs), str::to_string),
            None => self.read_word(head, &low, lang, outs),
        };
        Some(format!("{} {}", first, spell::spell(end, lang)?))
    }

    /// `push_word`, or in a trace the word as it is written.
    /// Is the word `w` read as the words `full`?
    fn sounds_like(&self, w: &str, full: &str, lang: Lang) -> bool {
        let read = |words: &str| {
            let mut outs = Vec::new();
            words.split(' ').for_each(|w| self.push_word(&mut outs, w, lang));
            outs.iter().map(|o| o.ph.as_str()).collect::<Vec<_>>().join(" ")
        };
        // (pl itd without its period: the k of tak stays, no g)
        read(w) == read(full) && self.phonemize(w, lang) == self.phonemize(full, lang)
    }

    fn put(&self, say: bool, outs: &mut Vec<Out>, w: &str, lang: Lang) {
        if say {
            outs.push(Out { ph: w.replace('+', ""), punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.starts_with(char::is_uppercase) });
        } else {
            self.push_word(outs, w, lang)
        }
    }

    fn push_word(&self, outs: &mut Vec<Out>, w: &str, lang: Lang) {
        let repeats = !Self::varies(w, lang);
        if repeats {
            if let Some((ph, src, cap)) = memo::read(lang.code(), w) {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src, cap });
                return;
            }
        }
        let written = w;
        // English (english_run.rs), perhaps with a part of this language: di-share, partnernya
        if let Some(at) = w.find(english_run::is_lent) {
            let end = at + w[at..].find(|c| !english_run::is_lent(c)).unwrap_or(w.len() - at);
            let said = english_run::unlend(&w[at..end]);
            let ph = memo::word(lang.code(), &w[at..end], || match english_run::sounds(lang) {
                Some(own) => english_run::native(&said, own, |t| self.phonemize(t, Lang::EnSc)),
                None => self.phonemize(&said, Lang::En),
            });
            let part = |outs: &mut Vec<Out>, p: &str| if !p.is_empty() { self.push_word(outs, p, lang) };
            part(outs, w[..at].trim_end_matches('-'));
            outs.push(Out { ph: ph.trim_end_matches('.').to_string(), punct: String::new(), pause_after: false, src: w[at..end].to_string(), cap: false });
            if w[end..].starts_with('-') {
                part(outs, w[end..].trim_start_matches('-'));
            } else if end < w.len() {
                let mut tail = Vec::new();
                part(&mut tail, &w[end..]);
                let tail: String = tail.iter().flat_map(|o| o.ph.chars()).filter(|c| !matches!(c, 'ˈ' | 'ˌ')).collect();
                if let Some(o) = outs.last_mut() {
                    o.ph += &tail;
                    o.src += &w[end..];
                }
            }
            return;
        }
        // a sign in the words of another language
        if w.starts_with(sign_words::is_lent) {
            for (said, by) in w.chars().filter_map(|c| sign_words::lent(c, lang)) {
                outs.push(Out { ph: self.phonemize(said, by).trim_end_matches('.').to_string(), punct: String::new(), pause_after: false, src: said.to_string(), cap: false });
            }
            return;
        }
        // a number in the words of another language (`numbers = ` of a rule file), perhaps with an ending of this one
        if w.starts_with(ruleset::is_lent) {
            if let Some(by) = lang.rule_file().and_then(|e| e.rules().numbers).and_then(Lang::parse) {
                let end = w.find(|c| !ruleset::is_lent(c)).unwrap_or(w.len());
                // American Spanish has both signs and says which one; three digits after either are thousands there, so they are written out
                let american = matches!(by, Lang::EsLa | Lang::EsIn(_));
                let point = if num::decimal_point(if american { lang } else { by }) { '.' } else { ',' };
                let mut n = ruleset::lent(&w[..end], point);
                if let Some((whole, rest)) = n.split_once(point).filter(|_| american) {
                    let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
                    if let (3, Ok(k)) = (digits, whole.trim_start_matches('-').parse()) {
                        let words = |k: u128| num::cardinal(k, by).join(" ");
                        let said: Vec<String> = rest[..digits].bytes().map(|b| words((b - b'0') as u128)).collect();
                        let sign = if whole.starts_with('-') { "menos " } else { "" };
                        n = format!("{sign}{} {} {}{}", words(k), if point == '.' { "punto" } else { "coma" }, said.join(" "), &rest[digits..]);
                    }
                }
                // (999 is read as a number, not as the English emergency call)
                let text = if by.base() == Lang::En && n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()) { num::cardinal(n.parse().unwrap_or(0), by).join(" ") } else { n.clone() };
                let mut ph = self.phonemize(&text, by).trim_end_matches('.').to_string();
                if end < w.len() {
                    let mut tail = Vec::new();
                    self.push_word(&mut tail, &w[end..], lang);
                    ph.extend(tail.iter().flat_map(|o| o.ph.chars()).filter(|c| !matches!(c, 'ˈ' | 'ˌ')));
                }
                if repeats && !Self::varies(&n, by) {
                    memo::keep_read(lang.code(), w, (ph.clone(), n.clone(), false));
                }
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: n, cap: false });
                return;
            }
        }
        if lang == Lang::Fi && (w.eq_ignore_ascii_case("www") || spell::is_acronym(w)) {
            // W inside an abbreviation is read vee in Finnish (fi.rs)
            outs.push(Out { ph: fi::spell_acronym(w), punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: false });
            return;
        }
        if w.eq_ignore_ascii_case("www") {
            let ph = if lang == Lang::En { None } else { spell::spell("WWW", lang) };
            let ph = ph.or_else(|| (lang == Lang::En || lang.is_non_latin()).then(|| "dˌʌbəljuːdˌʌbəljuːdˈʌbəljuː".to_string()));
            if let Some(ph) = ph {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: "www".into(), cap: false });
                return;
            }
        }
        // a Latin-script word with a native suffix after a hyphen (ka Google-ში, iPhone-ის): each part is read on its
        // own (the Latin one as below) and the parts stay one word. Only at a hyphen: a Latin letter glued inside a
        // native word is a look-alike typo (Mосква) that the language folds itself.
        let parts: Vec<&str> = w.split(['-', '‐']).filter(|p| !p.is_empty()).collect();
        if lang.is_non_latin()
            && parts.len() > 1
            && parts.iter().any(|p| is_latin_word(p))
            && parts.iter().any(|p| p.chars().any(crate::chars::letter) && !p.chars().any(is_latin_letter))
            && parts.iter().all(|p| is_latin_word(p) || !p.chars().any(is_latin_letter))
        {
            let mut ph = String::new();
            let mut tmp: Vec<Out> = Vec::new();
            for part in parts {
                tmp.clear();
                self.push_word(&mut tmp, part, lang);
                ph.extend(tmp.iter().map(|o| o.ph.trim_start_matches('\u{0}')));
            }
            outs.push(Out { ph, punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.chars().next().is_some_and(char::is_uppercase) });
            return;
        }
        // a Latin-script word inside text of a non-Latin-script language (iPhone, KBS): the English engine reads it,
        // and the language's letter names (else English's) spell it when English has nothing
        let own = lang.rule_file().is_some_and(|e| e.rules().reads(w));
        if !own && lang.is_non_latin() && is_latin_word(w) && !(matches!(lang, Lang::Uk | Lang::El) && w.chars().count() == 1) {
            let ph = self.english().word(w, outs);
            let ph = if ph.trim().is_empty() { spell::spell(w, lang).or_else(|| spell::spell(w, Lang::Es)).unwrap_or_default() } else { ph };
            outs.push(Out { ph, punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.chars().next().is_some_and(char::is_uppercase) });
            return;
        }
        // a word with letters of another script (a Cyrillic or Greek name in Latin-script text, Hangul in Hindi text, 北京) is
        // read by the language of that script instead of being dropped
        // (a lone Greek letter is a symbol or a label there: 2π, α β γ, γ rays)
        if !own && !w.is_ascii() {
            if let Some(ph) = self.other_script(w, lang) {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.chars().next().is_some_and(char::is_uppercase) });
                return;
            }
        }
        // COVID, iPhone, ChatGPT where the letters mislead the rules of the language (names.rs)
        if !lang.is_non_latin() && lang.base() != Lang::En && lang.rule_file().is_none() {
            if let Some(ph) = self.known_name(w, lang, outs) {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: w.to_lowercase(), cap: w.starts_with(char::is_uppercase) });
                return;
            }
        }
        // letters of other Latin alphabets that this language's rules do not read keep their base letter
        let folded;
        let w = match lang.base() {
            Lang::En | Lang::Ja | Lang::Zh | Lang::Yue | Lang::Ru | Lang::Uk | Lang::El | Lang::Ar | Lang::Bg | Lang::Mk => w,
            l if l.is_non_latin() || !l.implemented() => w,
            // a lone letter the language has a name for (de ç, it ß, es ß) is spelled below, not folded
            _ if w.chars().count() == 1 && matches!(lang, Lang::Es | Lang::It | Lang::De | Lang::Pt | Lang::Fr) && spell::spell(w, lang).is_some_and(|s| !s.is_empty()) => w,
            // a German loan word the lexicon has with its accent (Varieté, Crêpe, Maurerdekolleté) is looked up as written
            Lang::De if self.german().in_lexicon(w) => w,
            // so is a word of a rule file's own lists
            Lang::Rules(_) if lang.rule_file().is_some_and(|e| e.rules().listed(&e.rules().lower(w))) => w,
            _ => match self.fold_dropped(w, lang) {
                Some(f) => {
                    folded = f;
                    folded.as_str()
                }
                None => w,
            },
        };
        // Turkish has dotted and dotless i: I -> ı, İ -> i
        let lw = if matches!(lang, Lang::Tr | Lang::Az) {
            w.chars().map(|c| match c { 'I' => 'ı', 'İ' => 'i', c => c }).collect::<String>().to_lowercase()
        } else if lang == Lang::Fi && !w.is_ascii() {
            // composed form, so a + combining diaeresis is ä in the context rules too
            use unicode_normalization::UnicodeNormalization;
            w.to_lowercase().nfc().collect()
        } else if let Some(e) = lang.rule_file() {
            e.rules().lower(w)
        } else {
            w.to_lowercase()
        };
        let single_letter = w.chars().count() == 1
            && w.chars().next().is_some_and(|c| {
                c.is_ascii_uppercase() && !"AEIOUY".contains(c)
                    // la h, la ñ: lower-case single consonants are letter names in languages with no one-letter words
                    || c.is_lowercase() && !"aeiouyàèìòùáéíóúâêôäöüãõ".contains(c) && matches!(lang, Lang::Es | Lang::It | Lang::De | Lang::Pt | Lang::Fr)
            });
        let single_letter = single_letter && !lang.rule_file().is_some_and(|e| e.rules().listed(&lw));
        // fr l'ADN, d'EDF, qu'EDF, it dell'FBI, ca l'FBI: the elided article, then the acronym's letter names
        // (it, ca: `L'ALTRO`, `D'UN` are words in capitals; behind a capital article only a consonant shows an acronym, L'FBI, or L'UE, L'IA)
        if matches!(lang, Lang::Fr | Lang::It | Lang::Ca) {
            if let Some((pre, rest)) = w.split_once('\'') {
                let consonants = rest.bytes().take_while(|c| !b"AEIOU".contains(c)).count();
                // fr L'OR, D'UN in capitals: the words of two letters (L'UE, L'IA are none)
                let word = lang == Lang::Fr && pre.ends_with(char::is_uppercase) && matches!(rest, "UN" | "OR" | "ON" | "AN" | "EN" | "OS")
                    || lang != Lang::Fr && (rest == "OK" || pre.ends_with(char::is_uppercase) && (consonants == 0 && !matches!(rest, "UE" | "IA") || rest.starts_with('H') && consonants == 1));
                let pre_ph = match (lang, pre) {
                    (_, "l" | "L") => Some("l"),
                    (_, "d" | "D") => Some("d"),
                    (Lang::Fr, "qu") => Some("k"),
                    (Lang::It, "un" | "Un") => Some("ʊn"),
                    (Lang::It, "sull" | "Sull") => Some("sʊll"),
                    (Lang::It, "dell" | "all" | "dall" | "nell" | "Dell" | "All" | "Dall" | "Nell") => lw.split('\'').next(),
                    _ => None,
                };
                if let (Some(pre_ph), true) = (pre_ph, !word && spell::is_spelled(rest, lang)) {
                    if let Some(sp) = spell::spell(rest, lang) {
                        if sp.chars().find(|&c| c != 'ˌ' && c != 'ˈ').is_some_and(|c| "aeiouyɛɔøœəɑɪʊ".contains(c)) {
                            outs.push(Out { ph: format!("{pre_ph}{sp}"), punct: String::new(), pause_after: false, src: lw, cap: false });
                            return;
                        }
                    }
                }
            }
        }
        // the plural or the genitive of an acronym that could be read as a word: es ONGs, da USAs (but DAs, WAs: a shift held too long)
        if matches!(lang, Lang::Es | Lang::EsLa | Lang::EsIn(_) | Lang::Pt | Lang::PtPt | Lang::Da | Lang::Nb | Lang::Sv | Lang::De | Lang::Nl | Lang::Af | Lang::Cs | Lang::Sk | Lang::Tr | Lang::Id) && w.len() <= 5 {
            if let Some(ph) = w.strip_suffix('s').filter(|h| (h.len() > 2 || h.len() == 2 && (*h == "EU" || !h.contains(['A', 'E', 'I', 'O', 'U']))) && spell::is_spelled(h, lang)).and_then(|h| spell::spell(h, lang)) {
                outs.push(Out { ph: format!("{ph}{}", if matches!(lang, Lang::Pt | Lang::PtPt) && pt::is_european() { "ʃ" } else { "s" }), punct: String::new(), pause_after: false, src: lw, cap: true });
                return;
            }
        }
        if let Some(ph) = self.acronym_inside(w, lang, outs) {
            outs.push(Out { ph, punct: String::new(), pause_after: false, src: lw, cap: false });
            return;
        }
        // hu: ENSZ and KRESZ are words (Wiktionary [ɛns], [krɛs]); sz is one consonant
        let word_sz = lang == Lang::Hu && matches!(w.split('-').next(), Some("ENSZ" | "KRESZ"));
        // hr NPWS-om, BDP-a, sl BDP-ja, pl PKB-u, hu EU-ban, az BMT-nin: the letter names, then the ending. tr ABD'nin, TDK'den: the
        // ending follows the name of the last letter (Türk Dil Kurumu, "Kısaltmalar"); NATO'dan is a word
        // ro ONG-uri, CFR-ul (DOOM 3); sq OKB-së
        if matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs | Lang::Sl | Lang::Pl | Lang::Hu | Lang::Az | Lang::Tr | Lang::Ro | Lang::Sq) {
            let most = if matches!(lang, Lang::Hu | Lang::Az | Lang::Tr | Lang::Ro) { 6 } else { 4 };
            let marks: &[char] = if lang == Lang::Tr { &['\'', '’', '-'] } else { &['-'] };
            if let Some((head, end)) = w.split_once(marks).filter(|(h, e)| !word_sz && spell::is_spelled(h, lang) && (1..=most).contains(&e.chars().count()) && e.chars().all(char::is_lowercase)) {
                if let Some(ph) = spell::spell(head, lang) {
                    let mut tail: Vec<Out> = Vec::new();
                    self.push_word(&mut tail, end, lang);
                    let tail: String = tail.iter().flat_map(|o| o.ph.chars()).filter(|c| !matches!(c, 'ˈ' | 'ˌ')).collect();
                    let tail = if end == "t" && lang == Lang::Hu { "t".into() } else { tail }; // EU-t
                    outs.push(Out { ph: ph + &tail, punct: String::new(), pause_after: false, src: lw, cap: true });
                    return;
                }
            }
        }
        let german_word = lang == Lang::De && self.german().word_in_capitals(w) && spell::fixed(w, lang).is_none();
        if lang != Lang::En && !word_sz && !german_word && (spell::is_spelled(w, lang) || single_letter || spell::is_mixed_case_symbol(w) || lang == Lang::De && self.german().is_spelled(w)) {
            if let Some(ph) = spell::spell(w, lang) {
                outs.push(Out { ph, punct: String::new(), pause_after: false, src: lw, cap: w.chars().next().is_some_and(char::is_uppercase) });
                return;
            }
        }
        // lb d'EU, D'KI-Fuerschung: the article, with the voice of the sound after it (lb.rs), then the acronym's letter names
        if lang == Lang::Lb {
            if let Some(rest) = w.strip_prefix(['d', 'D']).and_then(|r| r.strip_prefix('\'')).filter(|r| r.split('-').next().is_some_and(spell::is_acronym)) {
                let mut tmp: Vec<Out> = Vec::new();
                self.push_word(&mut tmp, rest, lang);
                if let [o] = tmp.as_slice() {
                    let art = if o.ph.trim_start_matches(['ˈ', 'ˌ']).starts_with(['p', 't', 'k', 'f', 's', 'ʃ']) { 't' } else { 'd' };
                    outs.push(Out { ph: format!("{art}{}", o.ph), punct: String::new(), pause_after: false, src: lw, cap: true });
                    return;
                }
            }
        }
        // NSA-na, NSA-mannen, LHV-s: the letter names, then the ending or the second member (a capitalised noun in Luxembourgish: NSA-Mann)
        if matches!(lang, Lang::Et | Lang::Lv | Lang::Lt | Lang::Nl | Lang::Af | Lang::Sv | Lang::Nb | Lang::Da | Lang::Lb) {
            let lower_tail = |t: &str| t.chars().skip((lang == Lang::Lb && t.chars().count() > 1) as usize).all(char::is_lowercase) && t.chars().all(crate::chars::letter);
            if let Some((head, tail)) = w.split_once('-').filter(|(h, t)| spell::is_acronym(h) && (*h != "TV" || matches!(lang, Lang::Et | Lang::Lv | Lang::Lt | Lang::Af)) && !t.is_empty() && lower_tail(t)) {
                if let Some(sp) = spell::spell(head, lang) {
                    let ph = if tail == "s" { "s".to_string() } else { self.read_word(tail, &tail.to_lowercase(), lang, outs) };
                    // an ending has no stress, a second member the weaker one (FN-hus, EU-top)
                    let ending = match lang {
                        Lang::Et | Lang::Lv | Lang::Lt => tail.chars().count() <= 3,
                        // the endings of nouns: NRK-en, vd-ar, SMS-ene
                        Lang::Sv => ["n", "en", "ens", "t", "et", "ets", "r", "er", "ar", "or", "na", "erna", "arna", "orna"].contains(&tail),
                        Lang::Nb | Lang::Da => ["en", "ens", "et", "ets", "r", "er", "ers", "ene", "ere", "erne"].contains(&tail),
                        _ => false,
                    };
                    let ph = if ending { ph.replace(['ˈ', 'ˌ'], "") } else { ph.replace('ˈ', "ˌ") };
                    outs.push(Out { ph: format!("{sp}{ph}"), punct: String::new(), pause_after: false, src: lw, cap: true });
                    return;
                }
            }
        }
        let ph = self.read_word(w, &lw, lang, outs);
        // consonants alone are an abbreviation the language has no entry for (et lk, rw tel is a word): its letters by name.
        // One letter alone is a word in the Slavic languages and in Hungarian (v, k, z, s)
        let lone = w.chars().count() == 1;
        // (Portuguese reads w as u: bmw, gw, vw have no written vowel)
        let w_only = matches!(lang, Lang::Pt | Lang::PtPt) && !lone && lw.contains('w') && lw.chars().all(|c| c.is_ascii_lowercase() && !"aeiouy".contains(c));
        if (w_only || spell::no_vowel(&ph)) && !(lone && (lang == Lang::Hu || lang.is_non_latin() || matches!(lang, Lang::Pl | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Ro))) {
            if self.push_names(false, outs, w, lang) {
                return;
            }
        }
        // a word with no reading (a script the language's rules do not know) gives nothing, not a bare stress mark
        let ph = if ph.chars().any(|c| chars::letter(c) && !matches!(c, 'ˈ' | 'ˌ' | 'ː' | 'ˑ')) { ph } else { String::new() };
        let cap = w.chars().next().is_some_and(char::is_uppercase);
        // (a word of another script that came this far was not read: its engine's data is missing, or it is being handed over already)
        if repeats && written.chars().all(|c| script_id(c) == 0 || own_scripts(lang).contains(&script_id(c)) || neutral(c)) {
            memo::keep_read(lang.code(), written, (ph.clone(), lw.clone(), cap));
        }
        outs.push(Out { ph, punct: String::new(), pause_after: false, src: lw, cap });
    }
}

/// The ASCII digit for an Arabic, Thai, Lao, Tibetan, Myanmar, Khmer, Mongolian, ... Devanagari, Bengali, Gurmukhi, Gujarati, Odia, Tamil, Telugu, Kannada, Malayalam or Sinhala digit.
fn native_digit(c: char) -> Option<char> {
    let u = c as u32;
    if u < 0x0660 || !chars::number(c) {
        return None;
    }
    for base in [0x0660u32, 0x06F0, 0x07C0, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946, 0x19D0, 0x1B50, 0x1C50, 0xA8D0, 0xA9D0, 0xAA50, 0xABF0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66, 0x0DE6] {
        if (base..base + 10).contains(&u) {
            return char::from_digit(u - base, 10);
        }
    }
    None
}

/// The base letter(s) of a Latin letter with a diacritic or of a special letter (ł l, ø o, æ ae, ß ss, þ th, ç s), with its case.
fn fold_letter(c: char) -> Option<String> {
    use unicode_normalization::UnicodeNormalization;
    let special = match c {
        'ł' => "l", 'Ł' => "L", 'ø' => "o", 'Ø' => "O", 'æ' => "ae", 'Æ' => "Ae", 'œ' => "oe", 'Œ' => "Oe", 'ß' => "ss",
        'đ' | 'ð' => "d", 'Đ' | 'Ð' => "D", 'þ' => "th", 'Þ' => "Th", 'ı' => "i", 'ħ' => "h", 'Ħ' => "H", 'ŋ' => "ng",
        'Ŋ' => "Ng", 'ŧ' => "t", 'Ŧ' => "T", 'ƒ' => "f", 'ſ' => "s", 'ĸ' => "k", 'ç' => "s", 'Ç' => "S",
        _ => "",
    };
    if !special.is_empty() {
        return Some(special.to_string());
    }
    let b = c.nfd().next()?;
    (b != c && b.is_ascii_alphabetic()).then(|| b.to_string())
}

thread_local! {
    static HANDED_OVER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f`, the reading of a word by another engine; `None` inside such a reading. The Mandarin and Japanese engines give what they
/// cannot read (々 alone, a rare character) back to the English reader, which must not hand it over again.
fn handed_over<T>(f: impl FnOnce() -> T) -> Option<T> {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            HANDED_OVER.with(|h| h.set(false));
        }
    }
    if HANDED_OVER.with(|h| h.replace(true)) {
        return None;
    }
    let _reset = Reset;
    Some(f())
}

/// The script of a letter, in the numbers of [`script_of`] (0 Latin); `u8::MAX`: none that is known here.
fn script_id(c: char) -> u8 {
    match c as u32 {
        0..=0x02FF | 0x1D00..=0x1DBF | 0x1E00..=0x1EFF | 0x2C60..=0x2C7F | 0xA720..=0xA7FF | 0xAB30..=0xAB6F | 0xFF21..=0xFF5A => 0,
        0x0400..=0x052F | 0x1C80..=0x1C8F | 0x2DE0..=0x2DFF | 0xA640..=0xA69F => 1,
        0x0370..=0x03FF | 0x1F00..=0x1FFF => 2,
        0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF => 3,
        0x10A0..=0x10FF | 0x1C90..=0x1CBF | 0x2D00..=0x2D2F => 4,
        0x0530..=0x058F => 5,
        0x1200..=0x139F | 0x2D80..=0x2DDF | 0xAB00..=0xAB2F => 6,
        0x0900..=0x097F | 0xA8E0..=0xA8FF => 7,
        0x0980..=0x09FF => 8,
        0x0A00..=0x0A7F => 9,
        0x0A80..=0x0AFF => 10,
        0x0B80..=0x0BFF => 11,
        0x0C00..=0x0C7F => 12,
        0x0C80..=0x0CFF => 13,
        0x0D00..=0x0D7F => 14,
        0x0D80..=0x0DFF => 15,
        0x3005..=0x3007 | 0x3041..=0x30FF | 0x31F0..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF66..=0xFF9F | 0x20000..=0x323AF => 16,
        0x0600..=0x06FF | 0x0750..=0x077F | 0x0870..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => 17,
        0x0E00..=0x0E7F => 19,
        0x0E80..=0x0EFF => 20,
        0x1000..=0x109F | 0xA9E0..=0xA9FF | 0xAA60..=0xAA7F => 21,
        0x1780..=0x17FF => 22,
        u => OTHER_SCRIPTS.iter().position(|x| (x.0..=x.1).contains(&u)).map_or(u8::MAX, |k| 30 + k as u8),
    }
}

/// Scripts of rule files only: the block, its ISO 15924 code and the rule file that reads a word of it in other text.
const OTHER_SCRIPTS: &[(u32, u32, &str, &str)] = &[
    (0x0700, 0x074F, "Syrc", "aii"), (0x0780, 0x07BF, "Thaa", "dv"), (0x0B00, 0x0B7F, "Orya", "or"), (0x0F00, 0x0FFF, "Tibt", "bo"), (0x13A0, 0x13FF, "Cher", "chr"),
    (0xAB70, 0xABBF, "Cher", "chr"), (0x1400, 0x167F, "Cans", "iu"), (0x1800, 0x18AF, "Mong", "cmg"), (0x1900, 0x194F, "Limb", "lif"), (0x1C00, 0x1C4F, "Lepc", "lep"),
    (0x1C50, 0x1C7F, "Olck", "sat"), (0x2C00, 0x2C5F, "Glag", "cu"), (0x2C80, 0x2CFF, "Copt", "cop"), (0x2D30, 0x2D7F, "Tfng", "zgh"), (0xA000, 0xA4CF, "Yiii", "ii"),
    (0xA4D0, 0xA4FF, "Lisu", "lis"), (0xA800, 0xA82F, "Sylo", "syl"), (0xA900, 0xA92F, "Kali", "kyu"), (0xA980, 0xA9DF, "Java", "jv-java"), (0xABC0, 0xABFF, "Mtei", "mni"),
    (0xAAE0, 0xAAFF, "Mtei", "mni"), (0x16A0, 0x16FF, "Runr", "non-runr"), (0x10000, 0x100FF, "Linb", "gmy"), (0x10300, 0x1032F, "Ital", "ett"), (0x10330, 0x1034F, "Goth", "got"),
    (0x104B0, 0x104FF, "Osge", "osa"), (0x10B00, 0x10B3F, "Avst", "ae"), (0x1A00, 0x1A1F, "Bugi", "bug-bugi"), (0x1B00, 0x1B7F, "Bali", "ban-bali"), (0x1B80, 0x1BBF, "Sund", "su-sund"),
    (0x1E900, 0x1E95F, "Adlm", "ff-adlm"),
];

/// A character that belongs to the script of its neighbours: marks, modifier letters (ʼ in Ukrainian), hyphens.
fn neutral(c: char) -> bool {
    !c.is_alphabetic() || matches!(c as u32, 0x02B0..=0x036F | 0x30FC) || text::is_script_mark(c)
}

/// The scripts whose words a language reads itself.
fn own_scripts(lang: Lang) -> [u8; 2] {
    // (the Arabic dialects have codes of their own)
    let id = if lang.ar_dialect().is_some() { 17 } else { script_of(lang.base()) };
    // Serbian, Croatian and Bosnian share one engine for both alphabets; every other reader of a non-Latin script leaves
    // Latin words to `push_word`
    [id, if matches!(lang, Lang::Hr | Lang::Sr | Lang::Bs) || !lang.is_non_latin() && !matches!(lang, Lang::Ru | Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy) { 0 } else { id }]
}

/// The rule file of `lang` in another alphabet: az-cyrl, kk-arab, tt-latn.
fn alphabet_file(id: u8, lang: Lang) -> Option<Lang> {
    let tag = match id {
        0 => "latn",
        1 => "cyrl",
        17 => "arab",
        _ => return None,
    };
    Lang::parse(&format!("{}-{tag}", lang.code())).filter(|&l| l != lang && l.rule_file().is_some())
}

/// `lang`, or its rule file for the alphabet that the whole text is in: Tatar in Latin letters is read by tt-latn. The text must have a
/// letter that names in English, German or French (Windows XP, Café Müller) and Arabic do not have.
fn by_alphabet(text: &str, lang: Lang) -> Lang {
    use unicode_normalization::UnicodeNormalization;
    let plain = |c: char| neutral(c) || c != 'ë' && matches!(c, '\0'..='\u{FF}' | '\u{621}'..='\u{64A}' | 'ٱ' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}');
    let letters = || text.chars().filter(|&c| !neutral(c));
    let Some(id) = letters().next().map(script_id).filter(|id| !own_scripts(lang).contains(id)) else { return lang };
    // (or a word that its file names as one Arabic does not have: ms-arab ساي)
    let shown = || alphabet_file(id, lang).and_then(|l| l.rule_file()).is_some_and(|e| text.split(|c: char| !crate::chars::letter(c)).any(|w| e.rules().shown_by.contains(&w)));
    if letters().any(|c| script_id(c) != id) || text.nfc().all(plain) && !(id == 17 && shown()) {
        return lang;
    }
    // (tiếng Việt in a Kazakh text is not Kazakh)
    alphabet_file(id, lang).filter(|l| id != 0 || l.rule_file().is_some_and(|e| e.rules().reads(text))).unwrap_or(lang)
}

/// The script of a word that is written wholly in one that `lang` does not read (Latin letters are looked at elsewhere).
fn foreign_id(w: &str, lang: Lang) -> Option<u8> {
    let mut ids = w.chars().filter(|&c| !neutral(c)).map(script_id);
    let id = ids.next().filter(|&id| id != 0 && !own_scripts(lang).contains(&id))?;
    if id == 2 && w.chars().filter(|c| crate::chars::letter(*c)).count() == 1 {
        return None; // α β γ are symbols
    }
    (ids.all(|x| x == id) && !lang.rule_file().is_some_and(|e| e.rules().reads(w))).then_some(id)
}

/// The first run of words (of two letters or more) in one script that `lang` does not read, with the spaces between them.
fn foreign_run(text: &str, lang: Lang) -> Option<(usize, usize)> {
    if text.is_ascii() {
        return None;
    }
    let own = own_scripts(lang);
    let mut run: Option<(u8, usize, usize)> = None;
    for (i, c) in text.char_indices() {
        let e = i + c.len_utf8();
        let id = script_id(c);
        run = match run {
            Some((r, a, _)) if text::is_script_mark(c) || c.is_alphabetic() && id == r => Some((r, a, e)),
            Some(_) if c == ' ' => run,
            Some((_, a, b)) if text[a..b].chars().count() > 1 => break,
            _ if c.is_alphabetic() && !matches!(id, 0 | u8::MAX) && !own.contains(&id) => Some((id, i, e)),
            _ => None,
        };
    }
    run.filter(|&(_, a, b)| text[a..b].chars().count() > 1).map(|(_, a, b)| (a, b))
}

/// `w` cut where the script changes; marks, hyphens and spaces stay with the letters before them.
fn script_parts(w: &str) -> Vec<(u8, &str)> {
    let mut v: Vec<(u8, usize, usize)> = Vec::new();
    for (i, c) in w.char_indices() {
        let e = i + c.len_utf8();
        if neutral(c) {
            if let Some(l) = v.last_mut() {
                l.2 = e;
            }
            continue;
        }
        let id = script_id(c);
        match v.last_mut() {
            Some(l) if l.0 == id => l.2 = e,
            _ => v.push((id, i, e)),
        }
    }
    v.into_iter().map(|(id, a, b)| (id, &w[a..b])).collect()
}

/// The language that reads words of a script other than Latin in the text of another language.
fn script_reader(id: u8, w: &str) -> Option<Lang> {
    match id {
        16 => {
            let kana = |c: char| matches!(c, '\u{3041}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}');
            // (々 alone is no word)
            Some(if w.contains(kana) { Lang::Ja } else { Lang::Zh })
        }
        17 => {
            // letters that only one of the languages has: Pashto, Urdu, Uyghur, Sorani Kurdish, Persian
            let has = |s: &str| w.chars().any(|c| s.contains(c));
            let code = if has("ټډړږښڼځڅۍ") { "ps" } else if has("ٹڈڑںےۓۂ") { "ur" } else if has("ۇۈۋېڭ") { "ug" } else if has("ێۆڕڵڤ") { "ckb" } else if has("پچژگکی") { "fa" } else { "ar" };
            Lang::parse(code)
        }
        30.. => OTHER_SCRIPTS.get(id as usize - 30).and_then(|x| Lang::parse(x.3)),
        _ => script_lang(w),
    }
}

/// The served language that reads a word written wholly in one non-Latin script (Cyrillic: Ukrainian, Kazakh,
/// Mongolian or Belarusian when the word has a letter only that alphabet has, else Russian; Greek, Hangul, Georgian, Armenian, Ethiopic and the Indic scripts:
/// their language). `None` for Latin, mixed scripts and scripts no served language reads (Han, kana, Arabic).
fn script_lang(w: &str) -> Option<Lang> {
    let mut found: Option<Lang> = None;
    for c in w.chars().filter(|&c| chars::letter(c) && !text::is_mark(c)) {
        let l = match c as u32 {
            // the letters every Cyrillic alphabet shares
            0x0410..=0x044F => Lang::Ru,
            // letters of one alphabet that has a rule file: Tajik, Ossetic, Bashkir, Tatar, Chuvash, Yakut
            0x0400..=0x04FF if "ӯҷҳӣӮҶҲӢӕӔҙҘҫҪҗҖӑӗӳӐӖӲҕҔ".contains(c) => {
                return Lang::parse(match c {
                    'ӕ' | 'Ӕ' => "os",
                    'ҙ' | 'Ҙ' | 'ҫ' | 'Ҫ' => "ba",
                    'җ' | 'Җ' => "tt",
                    'ӑ' | 'ӗ' | 'ӳ' | 'Ӑ' | 'Ӗ' | 'Ӳ' => "cv",
                    'ҕ' | 'Ҕ' => "sah",
                    _ => "tg",
                });
            }
            0x0400..=0x04FF if "ђћЂЋ".contains(c) => Lang::Sr,
            0x0400..=0x04FF if "ѓќѕЃЌЅ".contains(c) => Lang::Mk,
            0x0400..=0x04FF if "џљњјЏЉЊЈ".contains(c) => if matches!(found, Some(Lang::Mk)) { Lang::Mk } else { Lang::Sr },
            0x0400..=0x04FF if "әғқңұһӘҒҚҢҰҺ".contains(c) => Lang::Kk,
            0x0400..=0x04FF if "үөҮӨ".contains(c) => Lang::Mn,
            0x0400..=0x04FF if "ўЎ".contains(c) => Lang::Be,
            0x0400..=0x052F | 0x1C80..=0x1C8F | 0xA640..=0xA69F => if "іїєґІЇЄҐ".contains(c) { Lang::Uk } else { Lang::Ru },
            0x0370..=0x03FF | 0x1F00..=0x1FFF => Lang::El,
            0xAC00..=0xD7A3 | 0x1100..=0x11FF | 0x3130..=0x318F => Lang::Ko,
            0x10A0..=0x10FF => Lang::Ka,
            0x0530..=0x058F => Lang::Hy,
            0x1200..=0x139F | 0x2D80..=0x2DDF => Lang::Am,
            0x0900..=0x097F => Lang::Hi,
            0x0980..=0x09FF => Lang::Bn,
            0x0A00..=0x0A7F => Lang::Pa,
            0x0A80..=0x0AFF => Lang::Gu,
            0x0B80..=0x0BFF => Lang::Ta,
            0x0C00..=0x0C7F => Lang::Te,
            0x0C80..=0x0CFF => Lang::Kn,
            0x0D00..=0x0D7F => Lang::Ml,
            0x0D80..=0x0DFF => Lang::Si,
            0x0E00..=0x0E7F => Lang::Th,
            0x0E80..=0x0EFF => Lang::Lo,
            0x1000..=0x109F => Lang::My,
            0x1780..=0x17FF => Lang::Km,
            _ => return None,
        };
        match found {
            None => found = Some(l),
            // a letter of one Cyrillic alphabet anywhere (ї, ә, ө, ў) makes the whole word that language's;
            // і alone is Ukrainian unless the word has a Kazakh or Belarusian letter
            Some(Lang::Ru) if script_of(l) == 1 => found = Some(l),
            Some(Lang::Uk) if matches!(l, Lang::Kk | Lang::Be) => found = Some(l),
            Some(Lang::Sr) if l == Lang::Mk => found = Some(l),
            Some(f) if script_of(f) == 1 && script_of(l) == 1 => {}
            Some(f) if f != l => return None,
            _ => {}
        }
    }
    found
}

/// The scale words right after an amount (`$ 2,5 millones`, `$ 3 mil millones`, `R$ 2 mi`, `$ 5 Mio.`) and the token
/// after them.
fn scale_after(toks: &[Tok], from: usize, lang: Lang) -> (Vec<&'static str>, usize) {
    let (mut words, mut end) = (Vec::new(), from);
    while words.len() < 2 {
        let k = end + usize::from(toks.get(end) == Some(&Tok::Sep));
        let Some(Tok::Word(w)) = toks.get(k).filter(|_| k > end) else { break };
        let Some(full) = num::scale_word(lang, w) else { break };
        words.push(full);
        end = k + 1;
        // the period of an abbreviation inside a sentence
        if !full.eq_ignore_ascii_case(w) && toks.get(end) == Some(&Tok::Punct('.')) && matches!(toks[end + 1..].iter().find(|t| !matches!(t, Tok::Sep)), Some(Tok::Word(w)) if w.starts_with(char::is_lowercase)) {
            end += 1;
        }
    }
    (words, end)
}

/// The writing system a language is read from (languages sharing one never hand words to each other).
fn script_of(l: Lang) -> u8 {
    match l {
        Lang::Ru | Lang::Uk | Lang::Be | Lang::Kk | Lang::Mn | Lang::Bg | Lang::Mk | Lang::Sr | Lang::Hr | Lang::Bs => 1,
        Lang::El => 2,
        Lang::Ko => 3,
        Lang::Ka => 4,
        Lang::Hy | Lang::Hyw => 5,
        Lang::Am | Lang::Ti => 6,
        Lang::Hi | Lang::Mr | Lang::Ne => 7,
        Lang::Bn => 8,
        Lang::Pa => 9,
        Lang::Gu => 10,
        Lang::Ta => 11,
        Lang::Te => 12,
        Lang::Kn => 13,
        Lang::Ml => 14,
        Lang::Si => 15,
        Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => 16,
        Lang::Th => 19,
        Lang::Lo => 20,
        Lang::Ar => 17,
        Lang::My => 21,
        Lang::Km => 22,
        Lang::Rules(_) => match l.rule_file().map_or("Latn", |e| e.script) {
            "Latn" => 0,
            "Cyrl" => 1,
            "Grek" => 2,
            "Geor" => 4,
            "Armn" => 5,
            "Ethi" => 6,
            "Deva" => 7,
            "Beng" => 8,
            "Guru" => 9,
            "Gujr" => 10,
            "Taml" => 11,
            "Telu" => 12,
            "Knda" => 13,
            "Mlym" => 14,
            "Sinh" => 15,
            "Arab" => 17,
            "Thai" => 19,
            "Laoo" => 20,
            "Mymr" => 21,
            "Khmr" => 22,
            "Hang" => 3,
            "Jpan" | "Kana" | "Hira" => 16,
            s => OTHER_SCRIPTS.iter().position(|x| x.2 == s).map_or(18, |k| 30 + k as u8),
        },
        _ => 0,
    }
}

/// `text` cut into runs of Latin-script words (ASCII or Latin-1/Extended letters, with the spaces, apostrophes,
/// hyphens and periods between them) and the text around them, in order, as (is Latin, run).
fn latin_runs(text: &str) -> Vec<(bool, &str)> {
    let is_l = |c: char| crate::chars::letter(c) && (c.is_ascii_alphabetic() || matches!(c as u32, 0x00C0..=0x024F));
    let mut out = Vec::new();
    let (mut start, mut in_l) = (0usize, false);
    let mut last_l_end = 0usize;
    for (i, c) in text.char_indices() {
        let e = i + c.len_utf8();
        if is_l(c) {
            if !in_l {
                if i > start {
                    out.push((false, &text[start..i]));
                }
                start = i;
                in_l = true;
            }
            last_l_end = e;
        } else if in_l && !matches!(c, ' ' | '\'' | '’' | '-' | '.' | '&') {
            out.push((true, &text[start..last_l_end]));
            start = last_l_end;
            in_l = false;
        }
    }
    if in_l {
        out.push((true, &text[start..last_l_end]));
        start = last_l_end;
    }
    if start < text.len() {
        out.push((false, &text[start..]));
    }
    out
}

/// A Latin letter (basic or with a diacritic).
fn is_latin_letter(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c as u32, 0x00C0..=0x024F) && c.is_alphabetic()
}

/// A word written only in Latin letters.
fn is_latin_word(w: &str) -> bool {
    let mut any = false;
    for c in w.chars().filter(|&c| chars::letter(c)) {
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
                // no gender / locative guess from the noun or the word before it: the masculine ordinal, genitive only before a month name
                cs::ordinal(v, norm::months(lang).contains(&w))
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

/// Capital one-letter prepositions/conjunctions that open a sentence (Wiktionary: pl `w`, `z`; cs and sk `s`, `z`, `k`, `v`; sl `v`, `s`, `z`, `k`, `h`).
/// Anywhere else a lone capital (vitamín K, bod Z) stays a letter name.
fn prep_capital(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Pl => matches!(w, "W" | "Z"),
        Lang::Cs | Lang::Sk => matches!(w, "S" | "Z" | "K" | "V"),
        // hu "S" = "s", the short form of "és" (and)
        Lang::Hu => w == "S",
        // sl `v`, `s`, `z`, `k`, `h`
        Lang::Sl => matches!(w, "V" | "S" | "Z" | "K" | "H"),
        Lang::Hr | Lang::Sr | Lang::Bs => matches!(w, "S" | "K"),
        _ => false,
    }
}

static DATA_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();

/// The data directory of the first engine with one created in this process (or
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

/// `norm::abbrev` plus the dotted forms the pipeline needs that norm.rs does not carry: fr "av. J.-C." (wins over
/// avenue), en dotted letter acronyms (`#` prefix: spelled as letter names, no stops).
fn abbrev_key(lang: Lang, key: &str) -> Option<&'static str> {
    if let Some(e) = lang.rule_file() {
        return e.rules().abbrev(key);
    }
    let extra = match (lang.base(), key) {
        (Lang::Fr, "av.j.-c" | "av.j.c") => Some("avant Jésus-Christ"),
        (Lang::Fr, "apr.j.-c" | "apr.j.c") => Some("après Jésus-Christ"),
        (Lang::En, "a.m") => Some("#a m"),
        (Lang::En, "p.m") => Some("#p m"),
        (Lang::En, "u.s") => Some("#u s"),
        (Lang::En, "u.s.a") => Some("#u s a"),
        (Lang::En, "u.k") => Some("#u k"),
        (Lang::En, "u.n") => Some("#u n"),
        (Lang::En, "e.u") => Some("#e u"),
        // Dutch text quotes the English dotted acronyms; they are said as English letters
        (Lang::Nl, "u.s") => Some("#u s"),
        (Lang::Nl, "u.s.a") => Some("#u s a"),
        (Lang::Nl, "u.k") => Some("#u k"),
        _ => None,
    };
    extra.or_else(|| norm::abbrev(lang, key))
}
