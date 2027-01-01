//! Romanian grapheme-to-phoneme, espeak-style notation.
//!
//! Romanian spelling is nearly phonemic; the hard parts are the glide/hiatus
//! status of `i` and `u` next to other vowels and the (lexical) stress. This
//! module is rules only. Notation follows espeak-ng's `ro` voice:
//!
//! * vowels `a e i o u ə ɨ`; the diphthongs are written `ea` (`avˈea`), `ɔa`
//!   (`pˈɔate`), `aɪ eɪ uɪ əɪ ɨɪ iɪ` (`maɪ`, `lˈuɪ`, `ˈaniɪ`), `oj` (`dˈoj`),
//!   `aʊ eʊ oʊ əʊ iʊ` word-finally (`stˈaʊ`, `nˈoʊ`, `fˈiʊ`); `u` between vowels
//!   is `w` (`zˈiwa`, `dˈowə`), `i` between vowels is `j` (`femˈeje`).
//! * `ce ci ge gi` are `tʃ dʒ` (ligatured by `fold.rs`), `che chi ghe ghi` are
//!   `k ɡ`, `ș ț j x` are `ʃ ts ʒ ks` (`ɡz` in `ex-` + vowel), `h` is `h`.
//! * a word-final `i` after a consonant is the whispered palatal offglide: espeak
//!   writes `ʲʲ` after a plain consonant (`ˈanʲʲ`, `tˈotsʲʲ`) and `ʲ` after
//!   `tʃ dʒ k ɡ` (`nˈitʃʲ`, `ˈokʲ`); it is a full `i` after a consonant + liquid
//!   cluster (`mˈembri`) and in monosyllables (`ʃi`).
//! * `r` is a tap `ɾ` between vowels (`kˈaɾe`), a trill `r` elsewhere; `n` is
//!   `ŋ` before `g`.
//! * `e-` is `je-` in the forms of *a fi* and the personal pronouns (`jˈeste`,
//!   `jˈel`, `jˈa`).
//! * Stress `ˈ` goes right before the stressed vowel; secondary `ˌ` on every
//!   second syllable counted from the word start before the primary one and on
//!   the syllable two after it, as espeak does (`ˌɨntʃepˈut`, `asˈemenˌea`).
//!   Placement: penultimate for words ending in a syllabic vowel, final for
//!   words ending in a consonant or a glide, with morphological overrides
//!   (article and plural suffixes keep the stem's stress, `-ic(ă)`, `-ie` nouns,
//!   verb endings, `-ă` never stressed next to the end …) and a small list of
//!   exceptions. `join` moves the stress of an infinitive after the marker `a`
//!   to the ending (`a lukrˈa`, `a vorbˈi`).
//!
//! Rules with no page named beside them rest on development words; the stresses added outside the dev-only block agree with dexonline, used as a check only.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "virgulă";
/// Letter names a..z (phonemes).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "ʧe", "de", "e", "ef", "ʤe", "haʃ", "i", "ʒe", "ka", "el", "em", "en", "o", "pe", "kju", "er", "es",
    "te", "u", "ve", "dubluve", "iks", "iɡrek", "zet",
]);

/// Clitics and short function words espeak reads without any stress mark.
const UNSTRESSED: &[&str] = &[
    "de", "în", "și", "a", "la", "să", "din", "o", "pe", "cu", "mai", "un", "se", "ca", "al", "dar", "sau", "ne",
    "le", "prin", "când", "ale", "in", "te", "vă", "mi", "mă", "îl", "ți", "cam", "ni", "ție", "ci", "vi", "li",
    "s", "n", "l", "m", "v", "i",
];
/// Function words that carry a secondary stress only (espeak: `kˌaɾe`).
const SECONDARY: &[&str] = &[
    "care", "pentru", "dacă", "fie", "unui", "unei", "îi", "ceea", "unor", "ori", "îmi", "îți", "unele",
    "niște", "tocmai", "aceștia", "unii", "acești", "multor", "căreia", "căruia", "căror", "cărora", "fiecărui",
    "fiecărei", "alea", "acelor", "anumitor", "unuia", "uneia",
];

/// Words whose pronunciation is given outright (clitic groups, `e-` → `je-`,
/// abbreviations, foreign words). Unstressed ones carry no mark.
const FIXED: &[(&str, &str)] = &[
    ("anti", "ˈanti"), ("site", "sˈaɪt"), ("online", "onlˈaɪn"), ("offline", "oflˈaɪn"), ("software", "sˈoftwer"), ("live", "lˈaɪv"), ("show", "ʃˈoʊ"),
    ("feedback", "fˈidbek"), ("job", "ʤˈob"),
    ("e", "je"), ("el", "jˈel"), ("ea", "jˈa"), ("ei", "jˈeɪ"), ("ele", "jˈele"), ("eu", "jˈeʊ"),
    ("este", "jˈeste"), ("ești", "jˈeʃtʲ"), ("era", "jeɾˈa"), ("eram", "jeɾˈam"), ("erai", "jeɾˈaɪ"),
    ("erați", "jeɾˈatsʲʲ"), ("erau", "jeɾˈaʊ"), ("ești", "jˈeʃtʲ"),
    ("s-a", "sa"), ("s-au", "saʊ"), ("n-a", "na"), ("n-au", "naʊ"), ("n-am", "nam"), ("n-ai", "naɪ"),
    ("n-ar", "nar"), ("n-aș", "naʃ"), ("n-o", "no"), ("n-are", "nˈaɾe"), ("n-avea", "navˈea"),
    ("l-a", "la"), ("l-au", "laʊ"), ("l-am", "lam"), ("l-ai", "laɪ"), ("l-aș", "laʃ"), ("l-ar", "lar"),
    ("m-a", "ma"), ("m-am", "mam"), ("m-au", "maʊ"), ("m-ai", "maɪ"), ("m-ar", "mar"), ("m-aș", "maʃ"),
    ("v-a", "va"), ("v-am", "vam"), ("v-au", "vaʊ"), ("v-ați", "vatsʲʲ"), ("v-ar", "var"), ("v-o", "vo"),
    ("i-a", "ja"), ("i-au", "jaʊ"), ("i-am", "jam"), ("i-ai", "jaɪ"), ("i-ar", "jar"), ("i-aș", "jaʃ"),
    ("i-o", "jo"), ("i-e", "je"), ("i-l", "il"), ("i-i", "iɪ"),
    ("mi-a", "mja"), ("mi-au", "mjaʊ"), ("mi-am", "mjam"), ("mi-ai", "mjaɪ"), ("mi-ar", "mjar"),
    ("mi-aș", "mjaʃ"), ("mi-e", "mje"), ("mi-o", "mjo"), ("mi-l", "mil"), ("mi-i", "miɪ"), ("mi-s", "mis"),
    ("ți-a", "tsja"), ("ți-au", "tsjaʊ"), ("ți-am", "tsjam"), ("ți-ai", "tsjaɪ"), ("ți-ar", "tsjar"),
    ("ți-e", "tsje"), ("ți-o", "tsjo"), ("ți-l", "tsil"), ("ți-i", "tsiɪ"),
    ("și-a", "ʃja"), ("și-au", "ʃjaʊ"), ("și-am", "ʃjam"), ("și-ai", "ʃjaɪ"), ("și-ar", "ʃjar"), ("și-o", "ʃjo"),
    ("și-l", "ʃil"), ("și-i", "ʃiɪ"), ("și-e", "ʃje"),
    ("ni-a", "nja"), ("ni-au", "njaʊ"), ("ni-l", "nil"), ("ni-i", "niɪ"), ("ni-e", "nje"), ("ni-s", "nis"),
    ("vi-a", "vja"), ("vi-au", "vjaʊ"), ("vi-l", "vil"), ("vi-i", "viɪ"), ("vi-e", "vje"), ("vi-s", "vis"),
    ("li-a", "lja"), ("li-au", "ljaʊ"), ("li-e", "lje"), ("li-s", "lis"),
    ("ne-a", "nea"), ("ne-au", "neaʊ"), ("ne-am", "neam"), ("ne-ai", "neaɪ"), ("ne-ar", "near"), ("ne-o", "neo"),
    ("ne-ați", "neatsʲʲ"),
    ("le-a", "lea"), ("le-au", "leaʊ"), ("le-am", "leam"), ("le-ai", "leaɪ"), ("le-ar", "lear"), ("le-o", "leo"),
    ("se-a", "sea"), ("te-a", "tea"), ("te-au", "teaʊ"), ("te-am", "team"), ("te-ai", "teaɪ"), ("te-ar", "tear"),
    ("te-o", "teo"), ("ce-a", "tʃea"), ("ce-au", "tʃeaʊ"), ("ce-am", "tʃeam"), ("ce-ai", "tʃeaɪ"), ("ce-ar", "tʃear"),
    ("ce-i", "tʃeɪ"), ("ce-o", "tʃeo"), ("ce-l", "tʃel"), ("de-a", "dea"), ("de-al", "deal"), ("de-ai", "deaɪ"),
    ("de-ale", "deˈale"), ("de-o", "deo"), ("de-un", "deun"), ("pe-un", "peun"), ("pe-o", "peo"), ("c-o", "ko"),
    ("c-un", "kun"), ("d-o", "do"), ("d-un", "dun"), ("nu-i", "nuɪ"), ("nu-l", "nul"), ("nu-s", "nus"),
    ("nu-mi", "numʲʲ"), ("nu-ți", "nutsʲʲ"), ("nu-și", "nuʃʲʲ"), ("cu-n", "kun"), ("să-i", "səɪ"), ("să-l", "səl"),
    ("să-mi", "səmʲʲ"), ("să-ți", "sətsʲʲ"), ("să-și", "səʃʲʲ"), ("să-și", "səʃʲʲ"), ("să-i", "səɪ"),
    ("să-și", "səʃʲʲ"), ("că-i", "kəɪ"), ("că-l", "kəl"), ("că-s", "kəs"), ("dă-i", "dˈəɪ"), ("dă-mi", "dˈəmʲʲ"),
    ("într-o", "ˈɨntro"), ("într-un", "ˈɨntrun"), ("dintr-o", "dˈintro"), ("dintr-un", "dˈintrun"),
    ("printr-o", "prˈintro"), ("printr-un", "prˈintrun"), ("într-una", "ˈɨntruna"), ("într-adevăr", "ˌɨntradevˈər"),
    ("într-însa", "ɨntrˈɨnsa"), ("într-însul", "ɨntrˈɨnsul"), ("printr-însa", "printrˈɨnsa"),
    ("etc", "ettʃˈeteɾa"), ("etcetera", "ettʃˈeteɾa"), ("nr", "numˈərul"), ("str", "strˈada"), ("dl", "dˈomnul"), ("dna", "dˈɔamna"),
    ("dnei", "dˈɔamneɪ"), ("km", "kilomˈetri"), ("kg", "kiloɡrˈame"), ("art", "artˈikolul"), ("tel", "telefˈon"),
    ("ok", "okˈeɪ"), ("ora", "ˈoɾa"),
    // the ordinal of `a 8-a` as the number reader writes it; `opta` is the verb, optˈa
    ("ópta", "ˈopta"),
    ("sunt", "sˈunt"), ("sînt", "sˈɨnt"), ("suntem", "sˈuntem"), ("sunteți", "sˈuntetsʲʲ"), ("aici", "aˈitʃʲ"),
    ("aidoma", "aˈidoma"), ("ioana", "iˈɔana"), ("ioan", "iˈɔan"), ("ion", "iˈon"), ("ionuț", "ionˈuts"),
    ("ionescu", "ionˈesku"), ("ionel", "ionˈel"), ("iov", "iˈov"), ("înainte", "ˌɨnaˈinte"), ("înaintea", "ˌɨnaˈintea"), ("uita", "uɪtˈa"), ("uită", "ˈuɪtə"),
    ("uitat", "uɪtˈat"), ("uitată", "uɪtˈatə"), ("uitați", "uɪtˈatsʲʲ"), ("uit", "ˈuɪt"), ("uiți", "ˈuɪtsʲʲ"),
    ("uitare", "uɪtˈaɾe"), ("uite", "ˈuɪte"), ("cuib", "kˈuɪb"), ("cuiburi", "kˈuɪbuɾʲʲ"), ("niciun", "nitʃiˈun"), ("nicio", "nˈitʃio"), ("niciuna", "nitʃiˈuna"),
    ("niciunul", "nitʃiˈunul"), ("niciunei", "nitʃiˈuneɪ"), ("niciunui", "nitʃiˈunuɪ"), ("aievea", "aˈjevea"), ("iie", "ˈije"),
];

/// Words with irregular stress: the stressed vowel letter is upper-cased.
const STRESS: &[&str] = &[
    "Oameni", "Oamenii", "copIi", "copIii", "nUmai", "sÂmbătă", "dumInică", "vIneri", "lIniște", "lAcrimă",
    "pAgină", "pAgini", "mArgine", "mArgini", "drAgoste", "Oaspete", "Oaspeți", "Iepure", "Iepuri", "pEpene",
    "rEpede", "cAmeră", "cAmera", "cAmere", "Operă", "Opera", "Opere", "lImită", "lImita", "lImite", "Ancoră",
    "fOrmulă", "fOrmula", "fOrmule", "sEcol", "sEcole", "nimIc", "amIc", "voinIc",
    "pitIc", "inamIc", "pisIcă", "pisIca", "pisIci", "furnIcă", "furnIca", "furnIci", "bunIcă", "bunIca",
    "bunIci", "bunIc", "ridIcă", "aplIcă", "explIcă", "indIcă", "implIcă", "complIcă", "dedIcă", "predIcă",
    "mânEcă", "adevĂr", "arĂt", "Iunie", "Iulie", "August", "polItică", "polItica", "polItici", "polItice",
    "Ultimul", "Ultima", "Ultimii", "Ultime", "Ultim", "Ultimă", "Ultimei", "Altfel", "Astfel", "Astăzi",
    "dejA", "tOtuși", "Orice", "cevA", "cinevA", "altcevA", "cumvA", "cândvA", "undevA", "câtevA", "câțivA",
    "Ăștia", "acEștia", "desIgur", "aurIe", "aurIi", "argintIe", "cenușIe", "cafenIe", "luA", "vIzită", "vIzita", "vIzite", "bUcur", "lIder", "lIderi", "lIderul",
    "lIderii", "Insula", "Insulă", "Insule", "modEle", "modElele", "gAlben", "gAlbenă", "gAlbeni", "gAlbene",
    "tErmină", "tErmin", "tErmini", "prEot", "prEotul", "prEoți", "prImei", "femEi", "idEi", "evrEi", "Isus",
    "Epocă", "Epoca", "Epoci", "tEnis", "asIgură", "asIgur", "asIguri", "asIgure", "descrIe", "înscrIe",
    "prescrIe", "descrIere", "descrIu", "grAtis", "cÂntec", "cÂntece", "cÂntecul", "detErmină", "detErmin",
    "detErmini", "considerA", "spIrit", "spIritul", "spIrite", "epIscop", "epIscopul", "opEră", "opEre",
    "Ieri", "sUflă", "mĂnâncă", "mĂnânc", "mĂnânci", "lUcrează", "cUmpără", "cUmpăr", "cUmperi", "cUmpere", "obicEi", "obicEiul", "obicEiuri", "cĂrei", "cElei", "mErită", "mErit",
    "mEriți", "pAgina", "servIcii", "mUreș", "sprIjin", "sprIjinul", "sprIjină", "sUper", "tUdor", "rObert",
    "dAvid", "mAximă", "mAxim", "mAxime", "mInimă", "mInim", "mInime", "rEgulă", "rEgula", "rEguli", "ilIe",
    "mOscova", "nEutru", "nEutră", "Euro", "împreUnă", "Opt", "cOntra", "Împotrivă", "vasIle", "zIlei", "cAsei", "fEtei", "mAmei", "destUl", "destUlă",
    "destUle", "destUi", "acEstei", "acEstuia", "acEstora", "acEsteia", "acEstor", "acElei", "acEluia", "acElora",
    "acEleia", "acElor", "ghEorghe", "gEorge", "vIdeo", "rAdio", "stUdio", "aUdio", "lIber", "lIberă", "lIberi",
    "lIbere", "cAncer", "acOper", "descOper", "Inimă", "Inima", "Inimi", "consIderă", "consIder", "consIderi",
    "mIjloc", "mIjlocul", "mIjloace", "artIcol", "artIcole", "profEsor", "profEsori", "profEsoară", "profEsoare",
    "tErmen", "tErmene", "Aer", "Aerul", "sIngura", "sIngurii", "sIngurele", "sIngurei", "actOr", "actOri",
    "ridicA", "aplicA", "explicA", "indicA", "implicA", "complicA", "comunicA", "dedicA", "predicA", "ridicAt",
    "pOate", "trEbuie", "lUmii", "lUnii", "țĂrii", "pÂinii", "mÂinii", "cĂrții", "vIeții", "mOrții", "nOpții",
    "pĂrții", "fEței", "cUrții", "gUrii", "dUpă", "cÂnd", "fIindcă", "orIcât", "cÂt", "atÂt", "Aur", "Aurul", "Aurului", "sIngur", "sIngură", "sIngure", "sIngurul", "sIgur", "sIgură", "sIguri", "sIgure", "Ungur", "Unguri", "priEten", "priEteni", "priEtenă", "priEtene", "alĂturi", "asEmenea", "nImeni", "dIncolo", "dOctor", "dOctori", "Ordin",
    "Ordine", "Ordinea", "sUflet", "sUflete", "Înger", "Îngeri", "Umeri", "Umerii", "nUmere", "tIneri",
    "tInerii", "tInere", "sUferă", "zgOmot", "zgOmote", "lIngură", "mĂtură", "pĂcură", "pUlbere", "pUlberea",
    "pUlberi", "Aripă", "Aripa", "Aripi", "mObilă", "mObila", "mObile", "sIlabă", "sIlaba", "sIlabe",
    "pEștera", "pEșteri", "cUmpăna", "cUmpene", "lEbăda", "lEbede", "pĂsări", "vEsel", "vEseli",
    "Optulea", "pAtrulea", "cIncilea", "Șaselea", "Șaptelea", "nOuălea", "zEcelea", "sUtelea", "sUtălea", "mIilea",
    "cafeA", "cureA", "măseA", "nuiA", "perdeA", "podeA", "șoseA", "rețeA", "cafeneA", "basmA", "vopseA",
    "pijamA", "canapeA", "aveA", "puteA", "vedeA", "păreA", "plăceA", "cădeA", "ședeA", "tăceA", "zăceA",
    "prevedeA", "revedeA", "dureA", "încăpeA", "apăreA", "dispăreA", "veneA", "vorbeA", "trăiA", "scriA",
    "citeA", "iubeA", "simțeA", "doreA", "munceA", "deveneA", "primeA", "găseA", "priveA", "mureA", "opreA",
    "porneA", "soseA", "reușeA", "foloseA", "auzeA", "plăteA", "ieșeA", "dormeA", "fugeA", "numeA",
    "trebuiA", "trEbuie", "gIurgiu", "pustIu", "pustIul", "târzIu", "sibIu", "sibIului", "aurIu", "argintIu",
    "arămIu", "cenușIu", "cafenIu", "castanIu", "vișinIu", "portocalIu", "ruginIu", "stacojIu", "trandafirIu",
    "fIii", "relIgie", "relIgia", "relIgii", "chEstie", "chEstia", "chEstii", "bEstie", "modEstie", "custOdie",
    "cOpie", "cOpia", "germAnia", "germAniei", "spAnia", "spAniei", "polOnia", "polOniei", "sErbia", "japOnia",
    "India", "bElgia", "suEdia", "norvEgia", "soțIe", "soțIa", "soțIi", "soțIile", "soțIilor", "tărIe",
    "tărIa", "mândrIe", "mândrIa", "bogățIe", "bogățIa", "datorIe", "datorIa", "teorIe", "teorIa",
    "categorIe", "categorIa", "poezIe", "poezIa", "bucurIe", "bucurIa", "călătorIe", "călătorIa", "meserIe",
    "meserIa", "mărturIe", "mărturIa", "veselIe", "veselIa", "frizerIe", "frizerIa", "galerIe", "galerIa",
    "loterIe", "loterIa", "bijuterIe", "bijuterIa", "periferIe", "periferIa", "fantezIe", "fantezIa",
    "burghezIe", "burghezIa", "galaxIe", "galaxIa", "melancolIe", "melancolIa", "sărăcIe", "sărăcIa",
    "căsnicIe", "căsnicIa", "amicIe", "feerIe", "istorIa", "istorIe", "glorIe", "glorIa",
];

/// Second/third-conjugation verb stems whose 1pl/2pl endings `-em -eți` keep the stem's
/// stress (`fˈatʃem`, `spˈunetsʲʲ`); other `-em/-eți` words are stressed on the ending.
/// Their imperfect `-ea` is stressed on the ending (`spunˈea`).
const STEM_STRESS_EM: &[&str] = &[
    "fac", "merg", "spun", "zic", "duc", "pun", "cred", "trec", "cer", "scri", "țin", "bat", "vind", "ajung",
    "plâng", "cunoașt", "nașt", "rămân", "pierd", "râd", "prind", "cuprind", "deschid", "închid", "aprind",
    "trimit", "permit", "promit", "admit", "înțeleg", "aleg", "culeg", "strâng", "ating", "împing", "cresc",
    "cunosc", "rup", "umpl", "împart", "ard", "întrec", "petrec", "frâng", "înving", "sting", "ling", "mulg",
    "ucid", "decid", "creșt", "făc", "ofer", "acoper", "descoper", "sufer", "întoarc", "convinc", "trag", "distrug", "ajung",
    "încep", "concep", "pricep", "încap", "desprind", "surprind", "întind", "vând", "pătrund", "răspund",
    "ascund", "întrerup", "corup", "fierb", "scad", "zbat", "străbat", "dezbat", "combat", "abat",
];

/// Frequent 4th-conjugation infinitives (present in -esc, so the form is unambiguous):
/// their final i is a full stressed vowel (vorbˈi), not the whispered offglide.
const INFINITIVES_I: &[&str] = &[
    "vorbi", "citi", "iubi", "găsi", "privi", "muri", "dori", "opri", "porni", "sosi", "gândi", "reuși", "sfârși",
    "folosi", "veni", "deveni", "reveni", "primi", "mulțumi", "plăti", "stabili", "împlini", "ghici", "trăi",
    "lovi", "hotărî", "clădi", "zidi", "munci", "izbuti", "sfătui", "povesti", "pregăti", "pricepe",
    "trezi", "sosi", "greși", "glumi", "grăbi", "rosti", "umili", "goli", "mări", "mâhni", "lipi", "topi",
    "orbi", "robi", "slăbi", "înțepeni", "pomeni", "amăgi", "părăsi", "pedepsi", "răni", "zări", "jigni",
    "ocoli", "cuceri", "zdrobi", "hrăni", "ferici", "deosebi", "vesti", "cinsti", "pândi", "sorbi",
    "dobândi", "înmulți", "împărți", "numi", "potrivi", "lipsi", "înlocui", "locui", "construi", "contribui",
    "constitui", "atribui", "bănui", "chinui", "alcătui", "prăbuși", "obosi", "osteni",
    "nimeri", "împărtăși", "înfăptui", "zugrăvi", "ucenici", "roși", "albi", "învechi", "îmbogăți",
    "îmbătrâni", "întineri", "înnoi", "înflori", "înveli", "închipui", "înghiți", "înlesni",
    "înnebuni", "însoți", "întări", "întâlni", "întocmi", "întregi", "înțelepți",
    "învălui", "învârti", "lămuri", "liniști", "mărturisi", "mântui", "mistui", "năpusti",
    "necăji", "nenoroci", "obișnui", "ocroti", "odihni", "oglindi", "orândui", "osândi", "pârî", "plictisi",
    "potoli", "prăpădi", "prelungi", "pricinui", "prigoni", "răsplăti", "răzbuni", "rătăci", "regăsi", "risipi",
    "sili", "smeri", "socoti", "stărui", "străluci", "stăpâni", "tăinui", "tâlcui", "tocmi", "tulbura",
    "urmări", "urzi", "vrăji", "zăbovi", "citi", "clipi", "coji", "dărui", "dobori", "domoli",
    "dospi", "dumiri", "făgădui", "găzdui", "gâtui", "hăitui", "hăpăi", "hoinări", "ieftini", "iscăli", "iscodi",
    "isprăvi", "împodobi", "împotrivi", "împuternici", "înăbuși", "înălți", "încălzi", "încălți", "înfiora",
    "îngriji", "îngrozi", "înjosi", "înrăi", "înveseli",
    "învinui", "învinovăți", "mângâi", "mâzgăli", "mocni", "moțăi", "mucezi", "murdări", "obloji", "pălmui",
    "păzi", "pipăi", "plesni", "pomeni", "porunci", "poticni", "preamări", "prețui", "prihăni",
    "scrânti", "sfinți", "slobozi", "sluji", "smuci", "sprijini", "stabilì",
    "strivi", "suci", "șovăi", "tămădui", "tânji", "trebui", "trudi", "zgâlțâi", "zori",
    "zvârli",
    "păgubi", "despăgubi", "îndobitoci", "buluci", "răsuci", "răci", "dovedi", "spovedi", "logodi", "dezamăgi", "jerpeli", "șterpeli", "ciufuli", "căli", "uimi", "răcni", "împăienjeni", "ademeni", "încremeni", "contraveni", "conveni", "interveni", "preveni", "surveni", "parveni", "răstigni", "goni", "scorni", "urni", "râvni", "săblăzni", "îndrăzni", "zdrăngăni", "dușmăni", "binevoi", "scopi", "recuceri", "înrâuri", "făuri", "pălăvrăgi", "catadicsi", "economisi", "agonisi", "caterisi", "dosi", "irosi", "molipsi", "vopsi", "clinti", "prevesti", "prosti", "hârbui", "zincui", "nădăjdui", "rândui", "prădui", "fulgui", "chiui", "plănui", "jupui", "vărui", "păsui", "cheltui", "căpătui", "chibzui", "bizui", "viețui", "supraviețui", "izbăvi", "îmbolnăvi", "bâjbâi", "ticăi", "miorlăi", "agrăi", "sforăi", "copleși", "săvârși", "desăvârși", "înavuți", "îmbunătăți", "biciui",
];

/// First-conjugation infinitives (= 3sg imperfect) that no ending rule of `infinitive_a` covers and that have no
/// commoner articulated-noun reading: stressed on the final -a (`aʒutˈa`), like every -a verb.
const INFINITIVES_A: &str = "abandona aborda abrevia accelera accentua accepta achita acorda acosta acumula acuza acționa adapta adera admira adora \
    aduna adăuga afecta afirma afișa afla agita ajusta ajuta alerga alimenta alinta aluneca alunga alătura ameliora amenda \
    amenința amesteca amplasa amuza angaja angrena anticipa anula anunța apela aplica aprecia aproba apropia apăsa arbora \
    aresta argumenta articula arunca arăta asculta asigura asista asocia aspira ataca atasa atașa atenua atesta atârna \
    autoriza avansa așeza aștepta beneficia blestema bloca bombarda brusca bucura calcula camufla captiva cauta celebra \
    cerceta cerșeta chema circula cita cizela clătina colabora colecta colinda colora comenta compara compensa complica \
    comporta comunica concedia concentra concura condamna conecta confirma confisca confrunta confunda conjura consemna \
    conserva consolida consta constata consulta consuma conta contacta contempla contesta continua controla contura \
    conversa coopera coordona coresponda costa crea crăpa cultiva cumpăra curta curăța călca căpăta căra căsca căuta dansa \
    datora debarca debuta decapita declama declanșa declara decola decora dedica degaja degrada delega demara demasca \
    denatura depana depista deplasa deplora deporta depozita deranja deriva descifra descuia descuraja descurca descărca \
    desemna desena desfășura deshidrata despica detecta determina devasta devia devora dezactiva dezbrăca dezgusta dezlega \
    dezola dezvolta deșerta dialoga diferenția difuza dilata diminua discuta disimula dispensa disputa distra domina dona \
    dormita dubla dăuna educa elabora elibera elimina emana emigra enerva enumera enunța epuiza escalada estima etala \
    evacua evada evalua evapora evidenția evita evoca exagera exalta examina excita executa exercita exersa exila exista \
    expedia experimenta expira exploata exploda explora exporta exprima expulza ezita eșua fabrica facilita fascina \
    felicita filma finanța fixa freca frecventa fredona frustra fuma fura genera ghida grupa gusta gâdila hesita ierta \
    ignora imagina imita implica importa impresiona improviza inaugura incita inculpa indica influenția informa ingera \
    inhala initia iniția inova insinua insista inspira instala instaura insulta integra intensifica intercala interpreta \
    intona intra invada inventa inversa investiga invita invoca iradia iriga irita izola juca judeca jura lega legăna leza \
    leșina livra lucra lustra lăsa lătra lăuda macina manifesta manipula merita micșora mima minimaliza mișca modela \
    mustra muta mânca măcina măsura mătura necesita nega neglija negocia număra observa ocupa omora onora opera opta \
    ordona organiza ospăta parodia participa pedala perfora persevera picta plasa pleca ploua popula poseda preda predica \
    prefera pregeta prelucra preocupa prepara presa presta presăra pretexta prezenta priva proceda procesa proclama \
    procura profila proiecta prolifera promova pronunța propaga propulsa proteja protesta provoca publica pulsa purta \
    păstra radia ratifica reanima recapitula recita reclama recolta recomanda recruta recupera recăpăta reda reedita \
    reflecta refula refuza regla regreta relata relaxa relua remarca remedia remorca renova renunța repara repatria repeta \
    replica reproșa reputa respecta respira restaura returna revendica rezerva rezista rezulta rezuma ridica rima risca \
    rota ruga rula rumega răsturna răsufla răzbuna sabota saluta sancționa satura schimba sconta scufunda scuipa scula \
    scutura scăpa seca secera seda selecta semnala semăna separa sesiza seta sforța sfărâma simula situa solda solicita \
    spala specula spera speria spinteca spiona spăla stimula stopa strangula strecura strica strânsura strămuta studia \
    sublinia sufla sufoca sugera suna suporta supraveghea suprima supăra suspenda săgeta sălta săpa săruta sătura tachina \
    tapeta tatua tempera tenta termina testa tolera tonifia transfera transforma transpira transplanta trata traversa \
    tremura trăda tulbura tuna turba tăia uita umbla urca urla usca uza ușura vaccina valora varia verifica versa vindeca \
    viola vocaliza voma vota vâna vântura văita vărsa zbiera zbura zgâria zvânta îmbrăca îmbrățișa împacheta împiedeca \
    împiedica împrospăta împrumuta împrăștia împușca împăca înainta încasa încerca înceta încheia închiria încolona \
    înconjura încorona încuia încuraja încurca încânta încălca încărca îndepărta îndesa îndrepta îndruma îndura înfrunta \
    înfuria înfășura înfățișa îngheța îngrijora îngropa îngrășa înhăța înjura înlătura înota înregistra însera însura \
    întemeia întreba întuneca întâmpina întârzia înviora învăța înălța înșela înțepa șchiopăta șifona știa țesăla țipa \
    salva lansa anexa bara antrena parca apuca aranja amâna umfla uda culca pilota comemora dărâma agrava mâneca venera delimita penaliza imprima fluiera coagula declina asigna disipa galopa conjuga abroga excava abunda fecunda răbda recrimina perturba exacerba tritura aviva afâna ameriza asalta asedia ateriza atrofia bandaja banaliza blinda boicota breveta bronza candida capitula cataloga certifica clasifica claxona codifica coloniza compila complota confecționa conspira contracta contraria coopta corecta crispa dactilografia debita decanta decima decongela decupa dedubla deforma degenera deghiza delecta deleta demobiliza demola demonta demoraliza denigra denunța depăna deraia derapa derula deruta desfăta despera destabiliza destina destrăma detalia detesta detona devaloriza devansa diagnostica dicta digera dinamita dirija discredita disloca dota dramatiza echilibra egala elogia emancipa embarca exaspera exclama excomunica exonera expropria exulta falsifica familiariza favoriza finaliza flata flutura formata fortifica fraterniza fuziona garanta generaliza gesticula glorifica gonfla gratula gresa hiberna hipnotiza humifica identifica ilumina ilustra imobiliza implanta implementa implora impulsiona incendia incinera inclina incomoda incrimina indigna inflama inflata infiltra inhiba injecta insera instiga instrumenta intenta intimida intoxica ironiza justifica lamenta legitima lichida localiza majora materializa memora memoriza menaja menționa minuna mixa mobiliza moderniza modifica motiva multiplica naviga neutraliza nitra nominaliza obiecta obliga oculta oftica opina oscila paraliza parafa pasa pava pensiona perpetua personaliza pigmenta pivota plafona planifica pleda polariza polemiza precipita preciza predestina prejudicia premedita premia privatiza progresa pronostica prospera psalmodia pulveriza purifica raporta raționa realiza reabilita reacționa rebuta recapta recicla reconcilia reconforta regiza reglementa regresa reitera relansa releva reprima reproba repudia retracta retrograda revigora revizita rezona ridiculiza rivaliza sanctifica satiriza savura scana segmenta sensibiliza simplifica sincroniza socializa sponsoriza sprinta stabiliza staționa stipula subestima subjuga subvenționa sugruma telefona teroriza totaliza trafica trasa traumatiza triumfa trona trișa turna utiliza valida vaporiza verbaliza veghea victimiza vira dezaproba adjudeca îndupleca adulmeca dumica sofistica convoca reconvoca cerca bifurca bulbuca astruca împroșca hibrida scălda expanda demoda dezmierda preluda divaga alega relega abnega agrega lubrifia hipertrofia expatria bruia dezavantaja purja ambala reambala dezambala dribla remodela flagela bosumfla anihila asimila depila ventila ejacula macula recalcula precalcula acidula emula congratula dezinflama reprograma blasfema rezema autoafirma entuziasma afuma exhuma repugna încina halucina parafina tâmpina preîntâmpina gestiona tampona orna împreuna ajuna înscăuna cășuna înfrâna îndopa developa reocupa astupa calibra recalibra dezechilibra masacra aera abera încarcera confedera modera refrigera sângera șuiera regenera oblitera adultera delira odora abhora filtra defenestra înzestra abjura împrejura epura susura ustura degresa glisa condensa aclimata difracta cugeta înfometa încumeta coabita suscita regurgita debilita gravita catapulta replanta împlânta frământa înveșmânta avânta adnota conota readapta excepta deștepta sorta exorta infesta coexista repercuta refuta amputa reamputa luxa boteza abuza încrucișa înfricoșa încătușa descătușa înfrumuseța înștiința întrebuința însămânța cocoța divorța cruța pișa viziona zdruncina încadra îngâna înnoda însăila înscena însemna întemnița întrona înțesa învenina";

/// More stressed vowels (upper case): pronouns and determiners, nouns and names off the default syllable, and
/// 3sg present forms with a stressed stem.
const STRESS2: &str = "adIcă isUs marIa cântA orIce unUl Unui Unei Unor Unele Unii Unora Unuia Uneia Altui Altei Altor Altora Altuia Alteia cĂrui cĂruia cĂreia cĂror \
    cĂrora fiecĂrui fiecĂrei fiecĂruia fiecĂreia mUltor mUltora acElași acElorași acEluiași acEleiași acEiași acEi acEa \
    acEl Însuși Însăși Înșiși Înseși Însele Însumi Însămi Însuți Însăți Înșine Înșivă cElelalte cElorlalte ceIlalți \
    cElălalt ceAlaltă cElorlalți cEluilalt cEleilalte Altceva Altcineva Altundeva Altcuiva Altcumva cuivA oricE oricIne \
    oricUi oricÂnd oricUm oriUnde așA deoarecE tOcmai întOcmai acEeași acEleași acEea pretutIndeni asEmeni Alea haIdeți \
    haIdem imAgine orIgine sEctor crEdit cUget sUnet clOpot zÂmbet dEget Umblet răsUnet trEmur cutrEmur vUltur cApăt \
    vEstic Estic depOzit dEbit mArket gEamăt scÂncet țIpăt strIgăt gEmăt sUspin cAmpus vIrus mInus bOnus stAtus hAos cAos \
    lOtus cEnsus cIrcus tEtanus sInus cOnsul prOconsul mAster compUter mAnager lAser pOker bUnker hAcker sIncer sInceri \
    sInceră sIncere sUfer tAbără tAbere tAbăra tEmniță tEmnița vEveriță vEverița grAniță grAnița grAnițe mItocan lAcrimi \
    lAcrimile mArtor mArtori pAstor pAstori fActor fActori victOrii memOrii teritOrii rOmii Epoci impOzit crEștet chIvot \
    stAndard fOtbal vOlei hOchei nOtebook lIteră lItera lItere cApete vIctimă vIctima vIctime sArcină sArcina sArcini \
    iEftin iEftină iEftini iEftine vItreg vItregă vItrege Ager Ageră Ageri rOșie privElište privEliște priveliștEa \
    gOspodar necAz arhiepIscop Ulcer pUrpură clEștar tArabă tAraba pAcoste zEstre vEșted vEștedă rEpezi lImpede lImpezi \
    Umed Umedă Umezi Umede lEneș lEneși lEneșă lEneșe fUlger fUlgere nEgură nEguri pIeptăn pIepteni sEmăn cEarcăn cEarcăne \
    lEagăn lEagăne clEapănă stUdii banAl interviU drAgobete mAnagement mArketing sÂnge sÂngele cinemA belEa halvA mucavA \
    gÂscă dușmAn andrEi matEi sergEi elisEi ulEi temEi bordEi condEi ardEi crâmpEi obicEi mărunțEi pAvel mArtin cArol \
    cArmen Argeș maramUreș dÂmbovița bIstrița iAlomița Olteț prAhova vrAncea slAtina tImiș bUdapesta dobrOgea nIstru sImon \
    emIl pUtin hItler wAlter kEvin rObin mArius mArcus kIev lOndra hAmburg mExic adAm jAcob pEter wIlliam rIchard Edward \
    mArtha mIller rOger cArlos jAson hEnry stEven jErry tOmmy jImmy bIlly hArry lArry dOnald rOnald nElson wIlson jOhnson \
    jAckson wAshington mănÂncă mănÂnc mănÂnci lucrEază vIndecă vIndec împiEdică împiEdic împiEdici contInuă contInui \
    contInue constItuie necEsită exErcită exErcite solIcită solIcit solIcite partIcipă partIcip partIcipe partIcipi \
    cIrculă cIrcule cIrculi aprOpie aprOpii stImulă bUcură bUcure alĂtură alĂture alĂturi scUtură scUture dOmină dOmine \
    elImină elImine tErmine tErmină tErmini tErmin detErmine exAmină exAmine sprIjine predOmină Animă Anime mAcină fUlgeră \
    nUmără nUmere cUtremură cUtremure jUdecă jUdece jUdeci mEstecă amEstecă amEstece aplIcă fErmecă Umflă rĂstoarnă \
    rezOlvă scApără trEmură trEmure trEieră pIaptănă dEapănă lEagănă sEamănă răsUnă însEamnă fUmegă rUmegă sÂngeră \
    întUnecă întUnece \
    contInuu ridIce iArăși crEier crEierul crEieri acElui taxI taxIul taxIuri primăvAră apropO capItol capItolul capItole stomAc devIi sUnete sUnetele sUnetul sUnetului miștO dEgete dEgetele dEgetul fOrmulă drAgostei drAgostea mErite adesEori exAmen exAmenul exAmene exAmenele andrEea stabIl stabIlă instabIl interzIce prezIce abdIce mucenIc mArmură mArmura adIo Arbore Arborele Arborelui timpurIu timpurIe rAmură rAmura maneA dEmon dEmoni dEmonul dEmonii păiAnjen păiAnjeni păiAnjenul păiAnjenii vĂduvă vĂduva vĂduve vĂduv ridIc Abur Aburi Aburul Aburii mascUl mascUli mascUlul bOxer fArmec fArmecul fArmece pOdium pOdiumul ebrAică ebrAic arhAic iudAic mozAic gAbor flUture flUturi flUturele flUturii tricolOr tricolOrul pEnis pEnisul pEnisului complIce complIci șosEle șosElele șoseAua pAlid pAlidă pAlizi mOrcov mOrcovi mOrcovul mOrcovii metAforă metAfora metAfore cÂnepă pĂtură pĂtura pĂturi nUmeri țițEi țițEiul tUlbure tUlburi prIncipe catifeA laleA salteA tEmem nEted nEtedă frAged frAgedă mUced pUtred pUtredă evrEică evrEica regInei regIne regInele alEile crAter crAterul mămIcă mămIca pIvniță pIvnița pIvnițe elImini sătUl sătUlă sicrIu sicrIul parAgină mahalA complIci tovArăș tovArăși tovArășul tovArășii tovArășe frânghIe frânghIa argintIi alO Uter Uterul Uterului stImuli șmEcher șmEcheri șmEcherul dArămite altmInteri lAcom lAcomă lAcomi inErție inErția cândvA întrucâtvA câtvA bUfniță bUfnița bUfnițe grIndină grIndina frAsin cicatrIce cicatrIci cicatrIcea tătIc tătIcul colibrI nIchel cObalt scÂndură scÂndura scÂnduri grijulIu Idolii Idol Idoli Idolul chElner chElneri chElnerul chelnerIță bArman bArmanul urzIcă urzIci rachIu rachIul bretEle strUgure strUguri strUgurii mÂnecii mÂnecă mÂneca mÂneci elOgiu elOgiul elOgii batjOcură batjOcura testIcul testIcule testIculele minifOtbal fAgure fAguri moldovenEsc țUrțuri țUrțure țUrțur țigănIe șurubElniță șurubElnița viEzure viEzuri mUrmur sErvus cOrpus Anus cÂrtiță cÂrtițe canIculă libelUlă libelUle grEier grEieri Iepure vUltur vUlturi vUlturul unsprezEcelea Unșpe lEpădă purpurIu hazlIu zglobIu brumărIu măslinIu cărămizIu străvezIu aurIul durdulIu străjEr șoArece șoAreci șoArecele șoArecii parIu parIul parIuri interziceA preziceA abdiceA \
    fusErăm făcU crescU cunoscU recunoscU dedU șezU începU cerU putU abătU temU trecU petrecU tăcU văzU prevăzU căzU născU pierdU vândU avU vrU plăcU dispărU scăzU \
      lAcrima pAtimă vIșină lIndină cădElniță acArniță lIșiță rEșița Arșița tOplița târgOviște \
    baclavA haznA altcândvA niscaivA transcrIu burghIu fistichIu liliachIu achIu gălbIu alunIu fumurIu plumburIu sângerIu pardesIu vizitIu \
    abagIu zarzavagIu mahalagIu camionagIu scandalagIu cafegIu geamgIu hangIu tinichigIu surugIu giuvaiergIu duelgIu \
    pAjură pAjura vErgură mĂgură pAjoră catalOnia boEmia evlAvia \
    dinozAur strUgur scUtur bisturIu trÂndav trÂntor nUferi nUfăr minUsculi rĂget tUnet tUnete prUrit sErus coronavIrus zAriște Undiță Undița cElniță vErtex sImplex";

// ==== dev-only block: not found in dexonline, backed only by development words; empty the string to take them out ====
const STRESS_DEV: &str = "cEhia cambOdgia estOnia letOnia morAvia oltEnița orșOva racOviță strĂchină tarAclia federA";
// ==== end of the dev-only block ====

/// A fused clitic group (`s-a`, `într-o`) when one side is this short.
fn clitic_part(p: &str) -> bool {
    let n = p.chars().count();
    n <= 2 || !p.chars().any(is_v) || matches!(p, "într" | "dintr" | "printr")
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'ă' | 'â' | 'e' | 'i' | 'î' | 'o' | 'u')
}

/// Normalise a token: cedilla ș/ț, y → i, letters only.
fn norm(w: &str) -> String {
    w.chars()
        .filter(|c| c.is_alphabetic())
        .map(|c| match c {
            'ş' => 'ș',
            'ţ' => 'ț',
            'y' => 'i',
            'ã' => 'ă',
            'ó' => 'o',
            _ => c,
        })
        .collect()
}

fn fixed() -> &'static HashMap<&'static str, &'static str> {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    M.get_or_init(|| FIXED.iter().copied().collect())
}

/// Lexical stress: word -> letter index of the stressed vowel.
fn lexicon() -> &'static HashMap<String, usize> {
    static M: OnceLock<HashMap<String, usize>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m = HashMap::with_capacity(STRESS.len());
        for e in STRESS2.split_whitespace().chain(STRESS_DEV.split_whitespace()).chain(STRESS.iter().copied()) {
            let mut idx = 0;
            let mut lw = String::with_capacity(e.len());
            for (k, c) in e.chars().enumerate() {
                if c.is_uppercase() {
                    idx = k;
                    lw.extend(c.to_lowercase());
                } else {
                    lw.push(c);
                }
            }
            m.entry(lw).or_insert(idx);
        }
        m
    })
}

/// Phonemize one lower-case word (no context).
/// A final `-i` after a consonant is one palatal offglide `ʲ` (buni `bˈunʲ`, en.wiktionary buni /bunʲ/); the
/// doubled `ʲʲ` of the espeak notation is written once so the label does not carry a symbol twice.
pub fn word(w: &str) -> String {
    word_raw(w).replace("ʲʲ", "ʲ")
}

const PHONE_VOWELS: [char; 8] = ['a', 'e', 'i', 'o', 'u', 'ɪ', 'ʊ', 'ə'];

/// r as a tap where `segments` has one, for a word given in phones.
fn tapped(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let tap = |k: usize| {
        let next = c[k + 1..].iter().find(|x| **x != 'ˈ');
        c[k] == 'r' && k > 0 && PHONE_VOWELS.contains(&c[k - 1]) && next.is_some_and(|x| PHONE_VOWELS.contains(x) || matches!(x, 'j' | 'ʲ'))
    };
    (0..c.len()).map(|k| if tap(k) { 'ɾ' } else { c[k] }).collect()
}

fn word_raw(w: &str) -> String {
    let w = w.trim_matches(|c: char| !crate::chars::letter_or_number(c));
    let w = w.replace('ş', "ș").replace('ţ', "ț");
    if let Some(p) = fixed().get(w.as_str()) {
        return (*p).to_string();
    }
    // an English word, also with its article or plural: job, jobul, joburi
    if let Some(p) = crate::loans::romanian(&w) {
        return tapped(&p);
    }
    for end in ["urile", "urilor", "ului", "uri", "ul", "ii", "ilor", "i"] {
        if let Some(p) = w.strip_suffix(end).and_then(crate::loans::romanian) {
            let glide = end == "i" && !p.ends_with(PHONE_VOWELS);
            return tapped(&(p + &if glide { "ʲ".into() } else { word(end).replace(['ˈ', 'ˌ'], "") }));
        }
    }
    // hyphen / apostrophe: a clitic group fuses into one word, a compound is read in parts
    if w.contains('-') || w.contains('\'') {
        let parts: Vec<&str> = w.split(['-', '\'']).filter(|p| p.chars().any(|c| crate::chars::letter(c))).collect();
        if parts.is_empty() {
            return String::new();
        }
        // an English loan with its article: site-ul, feedback-ul, show-uri
        if let (2, Some(p), "ul" | "ului" | "uri" | "urile" | "urilor") = (parts.len(), fixed().get(parts[0]), parts[parts.len() - 1]) {
            return format!("{p}{}", word(parts[1]).replace(['ˈ', 'ˌ'], ""));
        }
        // the verb keeps its stress before a pronoun: făcându-se, spune-mi, uitați-vă
        if parts.len() == 2 && matches!(parts[1], "mă" | "te" | "se" | "ne" | "vă" | "mi" | "ți" | "și" | "i" | "le" | "o") {
            let verb: Vec<char> = norm(parts[0]).chars().collect();
            if verb.iter().filter(|c| is_v(**c)).count() > 1 {
                return read(&norm(&parts.concat()), Some(stress_letter(&verb, &segment(&verb))));
            }
        }
        if parts.len() == 2 && (clitic_part(parts[0]) || clitic_part(parts[1])) {
            return word(&parts.concat());
        }
        // dă-mi-l, dându-i-l: the last pronoun is a consonant and closes the syllable before it
        if parts.len() > 2 && matches!(parts[parts.len() - 1], "l" | "s" | "m" | "n") {
            let (last, before) = (parts[parts.len() - 1], parts[parts.len() - 2]);
            let mut outs: Vec<String> = parts[..parts.len() - 2].iter().map(|p| word(p)).collect();
            outs.push(word(&format!("{before}{last}")));
            return outs.join(" ");
        }
        let outs: Vec<String> = parts.iter().map(|p| word(p)).filter(|p| !p.is_empty()).collect();
        return outs.join(" ");
    }
    read(&norm(&w), None)
}

/// One word of letters only; `at` is the stressed letter where it is known.
fn read(lw: &str, at: Option<usize>) -> String {
    if lw.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = crate::chars::vec(&lw);
    if !chars.iter().any(|&c| is_v(c)) {
        return spell_consonants(&chars);
    }
    let level = if UNSTRESSED.contains(&lw) {
        Level::None
    } else if SECONDARY.contains(&lw) {
        Level::Secondary
    } else {
        Level::Primary
    };
    let mut segs = segment(&chars);
    let nuclei: Vec<usize> = segs.iter().enumerate().filter(|(_, s)| s.nucleus).map(|(i, _)| i).collect();
    if nuclei.is_empty() {
        return segs.iter().map(|s| s.ph).collect();
    }
    let letter = at.unwrap_or_else(|| stress_letter(&chars, &segs));
    let stressed = nucleus_at(&segs, &nuclei, letter);
    // an unstressed hiatus i before a final u is a glide (mˈedju); stressed it stays (tɨrzˈiʊ)
    let mut primary = stressed;
    if let Some(k) = segs.iter().position(|s| s.iu) {
        if k != nuclei[stressed] {
            segs[k].ph = "j";
            segs[k].nucleus = false;
            segs[k + 1].ph = "u";
            primary = segs[..nuclei[stressed]].iter().filter(|s| s.nucleus).count();
        } else {
            segs[k + 1].ph = "ʊ";
            segs[k + 1].nucleus = false;
        }
    }
    render(&segs, primary, level)
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Primary,
    Secondary,
    None,
}

#[derive(Clone, Debug)]
struct Seg {
    ph: &'static str,
    nucleus: bool,
    /// letter index this segment came from
    letter: usize,
    /// hiatus `i` before a word-final `u`: resolved by stress
    iu: bool,
}

/// consonant
fn c(ph: &'static str, letter: usize) -> Seg {
    Seg { ph, nucleus: false, letter, iu: false }
}
/// glide (j w ɪ ʊ) or the palatal offglide
fn g(ph: &'static str, letter: usize) -> Seg {
    c(ph, letter)
}
/// nucleus
fn v(ph: &'static str, letter: usize) -> Seg {
    Seg { ph, nucleus: true, letter, iu: false }
}

/// Index of the nucleus containing letter `letter` (or the last one before it).
fn nucleus_at(segs: &[Seg], nuclei: &[usize], letter: usize) -> usize {
    let mut best = 0;
    for (k, &ix) in nuclei.iter().enumerate() {
        if segs[ix].letter <= letter {
            best = k;
        } else {
            break;
        }
    }
    best
}

/// Letters -> segments (no stress yet).
fn segment(ch: &[char]) -> Vec<Seg> {
    let n = ch.len();
    let at = |i: usize| -> char { if i < n { ch[i] } else { '#' } };
    let mut segs: Vec<Seg> = Vec::with_capacity(n + 4);
    let word: String = ch.iter().collect();
    // 4th-conjugation infinitives (-esc verbs): the final i is a full stressed vowel
    let inf_i = INFINITIVES_I.contains(&word.as_str());
    let mut i = 0usize;
    while i < n {
        let c0 = ch[i];
        let nx = at(i + 1);
        // doubled consonant letters (înnoda, Bill): one phone; cc/gg before e/i differ (accent)
        if i > 0 && ch[i - 1] == c0 && !is_v(c0) && !(matches!(c0, 'c' | 'g') && matches!(nx, 'e' | 'i')) {
            i += 1;
            continue;
        }
        if is_v(c0) {
            let start = i;
            let mut j = i;
            while j < n && is_v(ch[j]) {
                j += 1;
            }
            // consonant + liquid cluster right before the run (membri, patrie)
            let cluster = start >= 2 && matches!(ch[start - 1], 'r' | 'l') && !is_v(ch[start - 2]) && ch[start - 2] != 'h';
            let prev_letter = if start > 0 { ch[start - 1] } else { '#' };
            // real, creat, ideal, teatru, ocean: e-a in hiatus, not the diphthong
            let ea_hiatus = (start == 1 && (word.starts_with("rea") || word.starts_with("teatr")))
                || (start == 2 && (word.starts_with("crea") || word.starts_with("idea") || word.starts_with("ocean")));
            if ea_hiatus && ch[start] == 'e' && at(start + 1) == 'a' {
                segs.push(v("e", start));
                vowel_run(&ch[start + 1..j], start + 1, j == n, 'e', false, &mut segs);
                i = j;
                continue;
            }
            // voință, bunăvoință: vo-in-ță, against voinic
            if ch[start..j] == ['o', 'i'] && at(j) == 'n' && at(j + 1) == 'ț' {
                segs.push(v("o", start));
                segs.push(v("i", start + 1));
                i = j;
                continue;
            }
            vowel_run(&ch[start..j], start, j == n, prev_letter, cluster || (j == n && inf_i), &mut segs);
            i = j;
            continue;
        }
        match c0 {
            'c' | 'g' => {
                let hard: &'static str = if c0 == 'c' { "k" } else { "ɡ" };
                let soft: &'static str = if c0 == 'c' { "tʃ" } else { "dʒ" };
                if nx == 'h' {
                    segs.push(c(hard, i));
                    i += 2;
                    // chi + vowel: the i is a glide (kjˈar); che + a: diphthong handled by the run
                    // (not in ochii, unghii: the plural with its article has two syllables, like lupii)
                    if at(i) == 'i' && at(i + 1) == 'u' && i + 2 == n && lexicon().get(&word) == Some(&i) {
                        continue;
                    }
                    if at(i) == 'i' && is_v(at(i + 1)) && !(at(i + 1) == 'i' && i + 2 == n) {
                        segs.push(g("j", i));
                        i += 1;
                    }
                    continue;
                }
                if matches!(nx, 'e' | 'i') {
                    segs.push(c(soft, i));
                    // non-final ci/gi + vowel (the gold's majority readings): ciu/cio → tʃu tʃo
                    // (tʃudˈat, pitʃˈor), gia/gio/giu → dʒjV, cia → tʃia (hiatus, by the vowel run)
                    if nx == 'i' && matches!(at(i + 2), 'a' | 'o' | 'u') && i + 3 != n {
                        if c0 == 'c' && at(i + 2) != 'a' {
                            i += 2;
                            continue;
                        }
                        if c0 == 'g' {
                            segs.push(g("j", i + 1));
                            i += 2;
                            continue;
                        }
                    }
                } else {
                    segs.push(c(hard, i));
                }
            }
            'x' => {
                if i == 1 && ch[0] == 'e' && is_v(nx) {
                    segs.push(c("ɡ", i));
                    segs.push(c("z", i));
                } else {
                    segs.push(c("k", i));
                    segs.push(c("s", i));
                }
            }
            'n' => segs.push(c(if nx == 'g' { "ŋ" } else { "n" }, i)),
            'ș' => segs.push(c("ʃ", i)),
            'ț' => segs.push(c("ts", i)),
            'j' => segs.push(c("ʒ", i)),
            'q' => segs.push(c("k", i)),
            'w' => segs.push(g("w", i)),
            'k' => segs.push(c("k", i)),
            'b' => segs.push(c("b", i)),
            'd' => segs.push(c("d", i)),
            'f' => segs.push(c("f", i)),
            'h' if i > 0 && ch[i - 1] == 'p' => {}
            'h' => segs.push(c("h", i)),
            'l' => segs.push(c("l", i)),
            'm' => segs.push(c("m", i)),
            // foreign names and words: Sophia, Philips, Philadelphia
            'p' if nx == 'h' => segs.push(c("f", i)),
            'p' => segs.push(c("p", i)),
            'r' => segs.push(c("r", i)),
            's' => segs.push(c("s", i)),
            't' => segs.push(c("t", i)),
            'v' => segs.push(c("v", i)),
            'z' => segs.push(c("z", i)),
            _ => {}
        }
        i += 1;
    }
    // r is a tap between a vowel and a vowel or palatal glide
    for k in 1..segs.len().saturating_sub(1) {
        if segs[k].ph == "r" && segs[k - 1].nucleus && (segs[k + 1].nucleus || matches!(segs[k + 1].ph, "j" | "ʲ" | "ʲʲ")) {
            segs[k].ph = "ɾ";
        }
    }
    segs
}

fn vowel_run(v_: &[char], start: usize, final_: bool, prev: char, cluster: bool, segs: &mut Vec<Seg>) {
    let m = v_.len();
    let at = |k: usize| -> char { if k < m { v_[k] } else { '#' } };
    let after_cons = prev != '#';
    let mut k = 0usize;
    while k < m {
        let ch = v_[k];
        let nx = at(k + 1);
        let li = start + k;
        match ch {
            'a' => segs.push(v("a", li)),
            'ă' => segs.push(v("ə", li)),
            'â' | 'î' => segs.push(v("ɨ", li)),
            'e' => {
                if nx == 'a' {
                    segs.push(v("ea", li)); // diphthong; aceea: e + ea
                    k += 2;
                    continue;
                }
                segs.push(v("e", li));
            }
            'o' => {
                if nx == 'a' {
                    segs.push(v("ɔa", li));
                    k += 2;
                    continue;
                }
                segs.push(v("o", li));
            }
            'i' => {
                if is_v(nx) && nx != 'i' {
                    if k > 0 || !after_cons {
                        // between vowels or word-initial: glide (femˈeje, jˈar)
                        segs.push(g("j", li));
                    } else if final_ && m == 2 {
                        // final -ia -ie -io: hiatus (famˈilie); -iu: decided by stress
                        let mut s = v("i", li);
                        s.iu = nx == 'u';
                        segs.push(s);
                    } else if final_ && m == 3 && at(1) == 'e' && at(2) == 'i' {
                        segs.push(v("i", li)); // -iei
                    } else if !cluster && matches!(nx, 'a' | 'e' | 'ă') && matches!(prev, 'p' | 'b' | 'f' | 'v' | 'm') {
                        segs.push(g("j", li)); // piatră, fier, viață
                    } else {
                        segs.push(v("i", li)); // hiatus: prieten, național, știut, italian
                    }
                } else if nx == 'i' {
                    segs.push(v("i", li));
                    k += 1;
                    if at(k + 1) == 'i' {
                        // copiii: i j i
                        segs.push(g("j", li + 1));
                        segs.push(v("i", li + 2));
                        k += 2;
                        continue;
                    }
                    if k + 1 == m && final_ {
                        segs.push(g("ɪ", li + 1));
                    } else {
                        segs.push(v("i", li + 1)); // fiind, știință: hiatus
                    }
                    k += 1;
                    continue;
                } else if k > 0 {
                    // after a vowel: offglide, or hiatus in -ui/-ăi verbs
                    let pv = v_[k - 1];
                    let last = final_ && k + 1 == m;
                    let nuclei_before = segs.iter().filter(|s| s.nucleus).count();
                    let verb_hiatus = last && nuclei_before >= 2 && (pv == 'u' && prev != 'l' || pv == 'ă');
                    // trăit, construit, ruină: ă/u + i + consonant is a hiatus
                    let medial_hiatus = !last && matches!(pv, 'ă' | 'u') && !(pv == 'u' && nuclei_before == 0);
                    if verb_hiatus || medial_hiatus {
                        segs.push(v("i", li));
                    } else if let Some(&Seg { ph: "ea", .. }) = segs.last() {
                        segs.push(g("ɪ", li));
                    } else {
                        segs.push(g(if pv == 'o' { "j" } else { "ɪ" }, li));
                    }
                } else if final_ && m == 1 && after_cons {
                    let nuclei_before = segs.iter().filter(|s| s.nucleus).count();
                    if nuclei_before == 0 || cluster || prev == 'x' {
                        segs.push(v("i", li));
                    } else {
                        let pal = matches!(segs.last().map(|s| s.ph), Some("tʃ") | Some("dʒ") | Some("k") | Some("ɡ"));
                        segs.push(g(if pal { "ʲ" } else { "ʲʲ" }, li));
                    }
                } else {
                    segs.push(v("i", li));
                }
            }
            'u' => {
                if is_v(nx) && nx != 'i' {
                    if k > 0 {
                        segs.push(g("w", li)); // ziua, două
                    } else {
                        segs.push(v("u", li)); // lua, continua
                    }
                } else if nx == 'i' {
                    segs.push(v("u", li));
                } else if k > 0 && final_ && k + 1 == m {
                    // final diphthong: aʊ eʊ oʊ əʊ iʊ, but eaw; -iu after a consonant waits for the stress
                    if segs.last().map_or(false, |s| s.iu) {
                        segs.push(v("u", li));
                    } else if let Some(&Seg { ph: "ea", .. }) = segs.last() {
                        segs.push(g("w", li));
                    } else {
                        segs.push(g("ʊ", li));
                    }
                } else {
                    segs.push(v("u", li)); // aur, neutru, european: hiatus
                }
            }
            _ => {}
        }
        k += 1;
    }
}

/// Present stems in -r whose 1pl -ăm / 2pl -ați are the present (`komparˈəm`), not the simple perfect (`lukrˈarəm`).
const R_STEMS: &str = "compar separ prepar declar repar apăr cumpăr număr sper oper consider toler prefer măsur asigur îndur jur \
    fur procur configur bucur tortur scutur admir respir inspir transpir expir conspir ador onor decor ignor explor colabor elabor evapor \
    încorpor implor devor șubrezor zbor cobor dor omor desfășur înfășur împrumut recuper elibera eliber gener sugera suger acapar compar ampar demar";

fn r_stem(st: &str) -> bool {
    R_STEMS.split_whitespace().any(|v| st.ends_with(v))
}

/// Does the infinitive (3sg imperfect) in -a carry the stress on the ending? Verb suffixes, then the list.
fn infinitive_a(s: &str) -> bool {
    static M: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    if M.get_or_init(|| INFINITIVES_A.split_whitespace().collect()).contains(s) {
        return true;
    }
    const SUF: &[&str] = &["iza", "ționa", "siona", "ziona", "ifica", "plica", "menta", "venta", "prezenta", "orienta", "frecventa", "tenta", "accidenta", "ecta", "unța", "emna", "ampla", "âmpla", "istra", "onstra", "ustra",
        "entra", "ăstra", "iga", "olva", "porta", "serva", "stitua", "actua", "ectua", "centua", "lua"];
    const NOUNS: &[&str] = &["criza", "analiza", "expertiza", "franciza", "repriza", "marchiza", "remiza", "baliza", "deviza", "valiza", "surpriza", "luiza", "incinta", "planta",
        "menta", "polenta", "magenta", "agenta", "studenta", "componenta", "existenta", "rezistenta", "clienta", "parenta", "rezidenta", "asistenta", "absolventa", "recenta", "violenta", "permanenta", "prezenta", "evidenta",
        "excelenta", "inteligenta", "eficienta", "frecventa", "curenta", "sfânta", "patenta", "insecta", "secta", "corecta", "directa", "indirecta", "perfecta", "suspecta", "liga", "intriga",
        "albastra", "registra", "sinistra", "bistra", "minerva", "amiga", "piua"];
    !NOUNS.contains(&s) && SUF.iter().any(|x| s.ends_with(x))
}

/// Is a verb stem 3rd conjugation (stressed: `ʃtˈerdʒetsʲ`, `konvˈindʒere`), judging by its last consonant?
fn third_conjugation(st: &str) -> bool {
    const SECOND: &[&str] = &["plac", "plăc", "tac", "tăc", "zac", "zăc", "ved", "văd", "șed", "șăd", "căd", "scăd", "put", "av", "vr", "dur", "păr", "par", "încăp", "răc", "brâncov", "tineret"];
    if SECOND.iter().any(|v| st.ends_with(v)) {
        return false;
    }
    const OTHER: &[&str] = &["mit", "bat", "scot", "scoat", "oașt", "nașt", "crești", "crește", "creșt", "rup", "ncep", "ricep", "cep", "scri", "coas", "ierb", "umpl", "cern", "pun", "mân", "țin", "cer", "solv"];
    st.ends_with('g') || st.ends_with('c') || st.ends_with('d') && st.len() > 3 || OTHER.iter().any(|v| st.ends_with(v))
}

/// Feminine nouns in stressed -tură and a few others in -ură: plural `leɡətˈurʲ`, against neuter `ɡˈusturʲ`.
/// `st` is the word before `-uri`, without the `ur`.
fn ura_noun(st: &str, nuclei: usize) -> bool {
    ["ăt", "ct", "mpăt"].iter().any(|x| st.ends_with(x)) && nuclei >= 1 && !["efect", "aspect", "contact", "impact", "act", "omăt"].contains(&st)
        || (st.ends_with("it") || st.ends_with("at")) && nuclei >= 2 && !["venit", "profit", "sfârșit", "certificat", "mandat", "tratat", "rezultat", "sat"].iter().any(|x| st.ends_with(x))
        || ["cult", "nat", "măs", "căld", "păd", "fig", "avent", "ars", "răspânt", "tort", "font", "arm", "spânzur", "garnit", "text", "clăt", "băut", "vopsit", "cent", "cunoștint"].contains(&st)
}

/// Letter index of the stressed vowel.
fn stress_letter(w: &[char], segs: &[Seg]) -> usize {
    let nuc: Vec<usize> = segs.iter().filter(|s| s.nucleus).map(|s| s.letter).collect();
    let n = w.len();
    if nuc.len() <= 1 {
        return nuc.first().copied().unwrap_or(0);
    }
    let s: String = w.iter().collect();
    if let Some(&p) = lexicon().get(&s) {
        return p;
    }
    let last = nuc[nuc.len() - 1];
    let pen = nuc[nuc.len() - 2];
    // antepenult, or the first syllable of a shorter word
    let ante = nuc[nuc.len().saturating_sub(3)];
    let ends = |suf: &str| s.ends_with(suf);
    let stem = |cut: usize| -> Option<usize> {
        if cut >= n {
            return None;
        }
        let st = &w[..n - cut];
        if !st.iter().any(|&c| is_v(c)) {
            return None;
        }
        let ss = segment(st);
        Some(stress_letter(st, &ss))
    };
    // the stress of the same word with its last `cut` letters replaced
    let as_word = |cut: usize, tail: &str| -> usize {
        let mut st: Vec<char> = w[..n - cut].to_vec();
        st.extend(tail.chars());
        let ss = segment(&st);
        stress_letter(&st, &ss)
    };
    let before = |cut: usize| -> String { w[..n - cut].iter().collect() };
    let count_v = |cut: usize| w[..n.saturating_sub(cut)].iter().filter(|&&c| is_v(c)).count();
    // simple perfect and pluperfect: the vowel before -răm -răți, -seră -sem -seși (lukrˈarəm, fusˈeserə, vəzˈusem)
    if nuc.len() >= 3 && (ends("serăm") || ends("serăți") || ends("seră")) {
        return ante;
    }
    if ends("sem") && is_v(w[n - 4]) && nuc.len() >= 3 || (ends("seși") || ends("seți") && is_v(w[n - 5])) && nuc.len() >= 3 {
        return pen;
    }
    if (ends("răm") || ends("răți")) && nuc.len() >= 3 {
        let cut = if ends("răm") { 3 } else { 4 };
        return if is_v(w[n - cut - 1]) && !r_stem(&before(cut - 1)) && !(w[n - cut - 1] == 'e' && !before(cut).ends_with("se") && infinitive_a(&format!("{}a", before(cut - 1)))) { pen } else { last };
    }
    // definite article / plural suffixes keep the stem's stress
    if ends("ului") && n > 4 && !is_v(w[n - 5]) {
        if let Some(p) = stem(4) {
            return p;
        }
    }
    if ends("lui") && n > 3 && is_v(w[n - 4]) {
        if let Some(p) = stem(3) {
            return p;
        }
    }
    if ends("ul") && n > 2 && !ends("cul") {
        // muzeul, fiul, noul: the u belongs to the stem
        if let Some(p) = stem(if is_v(w[n - 3]) { 1 } else { 2 }) {
            return p;
        }
    }
    if ends("cul") && n > 3 && nuc.len() >= 2 {
        // trafˈikul, but vehˈikul particles: -ic + article
        if let Some(p) = stem(2) {
            return p;
        }
    }
    if ends("iilor") || ends("iile") {
        return as_word(if ends("iile") { 2 } else { 3 }, "");
    }
    if ends("ilor") || ends("elor") || (ends("lor") && n > 3 && is_v(w[n - 4])) {
        // prˈimilor, sfˈinților: plurals that look like 4th-conjugation infinitives
        let cut = if ends("ilor") && INFINITIVES_I.contains(&before(3).as_str()) { 4 } else { 3 };
        if let Some(p) = stem(cut) {
            return p;
        }
    }
    if ends("uri") || ends("urile") || ends("urilor") {
        let cut = if ends("uri") { 3 } else if ends("urile") { 5 } else { 6 };
        let soft_i = n > cut + 1 && w[n - cut - 1] == 'i' && matches!(w[n - cut - 2], 'c' | 'g' | 'h');
        if n > cut && is_v(w[n - cut - 1]) && !soft_i {
            return n - cut - 1; // birˈouri, intervˈiuri, rˈâuri
        }
        if n > cut {
            let st = before(cut);
            if ura_noun(&st, count_v(cut)) {
                return n - cut;
            }
            if let Some(p) = stem(cut) {
                return p;
            }
        }
    }
    // civˈile, difitʃˈile: feminine plural of -il adjectives, not an article
    if ["ficile", "utile", "ragile", "ostile", "extile", "fantile", "enile", "atile", "reptile", "codile", "ertile", "imobile"].iter().any(|x| ends(x))
        || matches!(s.as_str(), "civile" | "facile" | "virile" | "stabile" | "instabile" | "sterile" | "umile")
    {
        return pen;
    }
    if (ends("ele") || ends("ile")) && count_v(2) >= 2 {
        if let Some(p) = stem(2) {
            return p;
        }
    }
    // femˈeii, evrˈeii, idˈeii
    if ends("eii") {
        return n - 3;
    }
    if ends("ginii") || ends("dinii") || ends("ordinea") {
        return as_word(if ends("nii") { 2 } else { 1 }, if ends("nii") { "e" } else { "" });
    }
    if (ends("gini") || ends("tudini") || ends("ordini")) && nuc.len() >= 3 {
        return pen;
    }
    if ends("ordine") && nuc.len() >= 3 {
        return ante;
    }
    if ends("ii") && n > 2 && (!is_v(w[n - 3]) || w[n - 3] == 'o') {
        let base = before(2);
        // apărării, dezvoltării: genitive of an -are noun; primării: of an -ărie one
        if ends("ării") {
            return if ["prim", "gospod", "juc", "pușc", "copil", "bucăt", "măcel", "libr", "școl", "cofet", "fier", "spit", "vis"].contains(&before(4).as_str()) { last } else { pen };
        }
        // conducerii, nașterii: genitive of an -ere noun
        if ends("erii") && nuc.len() >= 3 && !ii_stressed(&base) {
            return as_word(2, "e");
        }
        // fotografii, categorii: plural of an -ie noun stressed on the i
        if ii_stressed(&base) && nuc.len() >= 2 {
            return last;
        }
        if let Some(p) = stem(2) {
            return p;
        }
    }
    if ends("iei") && n > 3 && !is_v(w[n - 4]) {
        // genitive of an -ie noun: as the noun
        return as_word(2, "e");
    }
    // al șaisprezecelea, a unsprezecea: as the cardinal; al douăzecilea: the i of -zeci is a syllable of its own
    if ends("zecilea") {
        return n - 6;
    }
    if ends("sprezece") || ends("sprezecelea") || ends("sprezecea") {
        return nuc[0];
    }
    if INFINITIVES_I.contains(&s.as_str()) || ends("î") {
        return last;
    }
    // locuˈia, bənuˈia: imperfects of -ui verbs, against the pronoun genitives acestuia, căruia
    if ends("uia") && nuc.len() >= 3 && !["estuia", "eluia", "ăruia", "unuia", "ltuia", "tatuia"].iter().any(|x| ends(x)) {
        return last;
    }
    if w[n - 1] == 'a' && infinitive_a(&s) {
        return last;
    }
    // ʃˈaptesprezeʧelea: also the short form, doișpelea
    if ends("șpelea") || ends("șpea") {
        return nuc[0];
    }
    // chinezoaică, timaică, prozaic: the a of the diphthong
    if n >= 5 && (ends("aică") || ends("aice") || ends("aica")) {
        return pen;
    }
    if ends("aic") {
        return n - 3;
    }
    // laparoplastˈie, pederastˈie; dinastˈiei
    if ["plastie", "plastia", "derastie", "derastia", "nastie", "nastia"].iter().any(|x| ends(x)) {
        return pen;
    }
    // -ic adjectives: penultimate; -ică/-ice/-ici: antepenultimate
    if ends("ic") || ends("bil") || ends("ctor") || (ends("col") && !ends("tocol")) {
        return pen;
    }
    // celˈulă, formˈula, molecˈulele: the stress of the stem
    for stem in ["celul", "capsul", "formul", "molecul", "modul", "pilul", "patrul", "nicul", "necul", "dracul"] {
        if let Some(p) = s.rfind(stem) {
            let after = &s[p + stem.len()..];
            if after == "a" || !after.is_empty() && !after.starts_with('a') {
                return s[..p + stem.len() - 2].chars().count();
            }
        }
    }
    if nuc.len() >= 3 && (ends("gine") || ends("bilă") && !ends("stabilă") || ends("bile") || ends("bila") || ends("ulă") || ends("ule") || ends("ula") || ends("ulei") || ends("ulelor") || ends("tudine") || ends("ică") || ends("ice") || ends("ica") || ends("cole") || ends("colă") || ends("cola")) {
        return ante;
    }
    if ends("bili") {
        return pen;
    }
    if ends("ginea") || ends("dinea") {
        return as_word(1, "");
    }
    // 3rd-conjugation nouns and verb forms: kondˈutʃere, krˈeʃterea, trˈetʃeri, fˈatʃem, ʃtˈerdʒetsʲ
    for (suf, cut) in [("ere", 3), ("erea", 4), ("eri", 3), ("erile", 5), ("erilor", 6), ("em", 2), ("eți", 3)] {
        if ends(suf) && n > cut && nuc.len() >= 2 {
            let st = before(cut);
            if third_conjugation(&st) {
                // the last vowel of the stem: extˈindere, interzˈicerea
                if let Some(p) = nuc.iter().copied().filter(|&p| p < n - cut).next_back() {
                    return p;
                }
            }
            if STEM_STRESS_EM.iter().any(|v| st.ends_with(v)) && !["plăc", "tăc", "zăc"].iter().any(|v| st.ends_with(v)) {
                if let Some(p) = stem(cut) {
                    return p;
                }
            }
        }
    }
    // litˈeră-type loans in -eră: litˈ- (tˈabərə, deskˈoperə, sˈintʃerə); preferă, carieră keep the penult
    if ends("eră") && nuc.len() >= 3 && !["ier", "fer", "ver", "ster", "aler", "imer", "nter", "sfer", "gger", "iger", "rter", "ener", "ader", "ajer"].iter().any(|x| before(1).ends_with(x)) {
        return ante;
    }
    // feminine genitive -ei (ekˈipei, eurˈopei)
    if ends("ei") && !ends("iei") && !is_v(w[n - 3]) {
        // insulei, camerei, bisericii: as the -ă/-a noun
        if nuc.len() >= 3 && (ends("erei") || ends("icei") || ends("inei") || ends("iței")) {
            return as_word(2, "ă");
        }
        return pen;
    }
    if ends("ici") {
        return pen;
    }
    // hiatus -ie -ia -io -iu after a consonant
    if n >= 3 && w[n - 2] == 'i' && matches!(w[n - 1], 'e' | 'a' | 'o' | 'u') && !is_v(w[n - 3]) && nuc.len() >= 3 {
        let i_stressed = if w[n - 1] == 'u' { iu_stressed(&s) } else { ie_stressed(&s) };
        return if i_stressed { pen } else { ante };
    }
    // plətʃˈerea, vedˈerea: articulated long infinitives; tʃerˈea, suferˈea are imperfects
    if ends("erea") && !["cer", "ofer", "sufer", "coper"].contains(&before(2).as_str()) && !before(2).ends_with("coper") && nuc.len() >= 3 {
        return pen;
    }
    // -ea: verbs and a few nouns on the ending, articulated nouns before it
    if ends("ea") {
        // articulated noun whose base is in the lexicon (drˈaɡostea, mˈardʒinea)
        if let Some(&p) = lexicon().get(&s[..s.len() - 1]) {
            return p;
        }
        let st = &s[..s.len() - 2];
        if STEM_STRESS_EM.iter().any(|v| st.ends_with(v) && v.len() >= 3) {
            return last;
        }
        if nuc.len() >= 2 && w[pen] == 'ă' && w[n - 3] != 'r' {
            // stətˈea, pregətˈea, trədʒˈea: imperfects of verbs with unstressed ă
            return last;
        }
        // dˈunəɾea, pˈasəɾea: ă before the ending is not stressed
        if nuc.len() >= 3 && w[pen] == 'ă' {
            return ante;
        }
        return pen;
    }
    // final syllable with ă is unstressed (nˈumər, ˈumər)
    if n >= 3 && w[n - 2] == 'ă' && matches!(w[n - 1], 'r' | 'n' | 't' | 'l') && !is_v(w[n - 3]) {
        return pen;
    }
    // default: penultimate if the last letter is a syllabic vowel, else final
    let last_syllabic = last == n - 1;
    if last_syllabic {
        let mut k = nuc.len() - 2;
        // ă is not stressed in the penult of a longer word (pˈasəɾe, sˈɨmbətə) except -ăște
        if w[nuc[k]] == 'ă' && nuc.len() >= 3 && !ends("ăște") && !ends("ăsc") && !ends("ăsem") && !ends("ăseși") {
            // ɨnvətsˈa, kumpəɾˈa: ă before a final -a marks an infinitive
            if w[n - 1] == 'a' {
                return last;
            }
            k -= 1;
        }
        // kˈauzə, lˈaudə, nˈeutru: the u of a hiatus au/eu/ou is not stressed
        if nuc.len() >= 3 && w[nuc[k]] == 'u' && nuc[k] > 0 && matches!(w[nuc[k] - 1], 'a' | 'o') && (nuc[k] == 1 || !is_v(w[nuc[k] - 2])) {
            k -= 1;
        }
        nuc[k]
    } else {
        last
    }
}

/// Nouns in -ie stressed on the i (biolodʒˈie, bukətəɾˈie, kateɡorˈie), by the stem before -ie: Greek and
/// Romance suffixes, agent and quality nouns (-ătorie, -ărie, -erie, -icie, -ăție), and the exceptions to them.
fn ie_stem_stressed(st: &str) -> bool {
    const UNSTRESSED_IE: &[&str] = &["mater", "ser", "arter", "bacter", "inser", "mizer", "imper", "infanter", "relig", "spong", "med", "maf", "cop", "prop", "colon", "anton", "babilon", "patron", "polon", "pron",
        "japon", "industr", "patr", "biș", "lv", "ev", "sab", "vrab", "alb", "rab", "amfib", "insom", "per", "sper", "alger", "siber", "iber", "liber", "niger", "valer", "oliv", "goslav", "indonez", "malaez", "polinez", "felic", "ov"];
    const STRESSED_IE: &[&str] = &["ăr", "er", "ător", "itor", "categor", "dator", "teor", "dinast", "sloven", "japon", "colon", "etn", "ind", "malad", "tehn", "ceh", "cetățen", "mân", "actor", "alegor", "fantasmagor", "căsător", "bucur", "farfur", "mărtur", "aur", "coptur", "iatr", "metr", "măiestr", "cr", "chir", "știr", "trandafir",
        "prieten", "omen", "fren", "igien", "man", "șarlatan", "hatman", "on", "vișin", "măslin", "vecin", "român", "stăpân", "bun", "un", "mn", "g", "temel", "fel", "portocal", "vesel", "mișel", "melancol", "mitropol", "vijel", "bătăl",
        "anomal", "fil", "ic", "vec", "farmac", "mijloc", "ăc", "ez", "târz", "gelos", "geloz", "sloboz", "magaz", "curtoaz", "ipocriz", "paraliz", "cărămiz", "ps", "ăț", "craț", "plomaț", "garanț", "ședinț", "studenț", "sfinț", "părinț", "beț", "ofeț",
        "umeț", "hoț", "soț", "avuț", "acrobaț", "cut", "prost", "pat", "polit", "hârt", "pust", "șt", "m", "aged", "omed", "oped", "loped", "melod", "custod", "parod", "rapsod", "f", "p", "v", "arh", "oh", "turgh", "rb", "ob", "x",
        "moș", "fâș", "răș", "loș", "nuș", "ioș", "nom", "log", "graf", "sof", "terap", "urg", "erg", "scop", "fob", "nol"];
    let longest = |l: &[&str]| l.iter().filter(|x| st.ends_with(**x)).map(|x| x.len()).max().unwrap_or(0);
    longest(STRESSED_IE) > longest(UNSTRESSED_IE)
}

/// Is `st` + `ii` the plural of an -ie noun stressed on the i (fotografˈii), not a masculine plural (medicii)?
fn ii_stressed(st: &str) -> bool {
    ["olog", "graf", "craț", "onom", "ofil", "sof", "etr", "pat", "fon", "tom", "terap", "urg", "nerg", "lerg", "dem", "nol", "scop", "fob", "categor", "teor", "bucur", "bucăt", "ceremon", "armon", "iron", "simfon", "dator", "poez", "fantez", "galax",
     "felon", "farmac", "mijloc", "târz", "cut", "hârt", "prost", "soț", "fel", "bătăl", "temel", "energ", "strateg", "anal", "farfur", "mărtur", "galer", "bater", "loter", "meser", "bijuter", "lenjer", "căsător", "călător", "arh", "melod", "traged", "comed", "parod"]
        .iter()
        .any(|x| st.ends_with(x)) && !st.ends_with("human") && !st.ends_with("roman") && !st.ends_with("german")
}

/// Is the `i` of a final -ie/-ia/-io stressed? (prostˈie vs famˈilie)
fn ie_stressed(s: &str) -> bool {
    let st = &s[..s.len() - 2]; // before the i + vowel
    ie_stem_stressed(st)
}

/// Is the `i` of a final -iu stressed (tɨrzˈiʊ) or a glide (mˈedju)?
fn iu_stressed(s: &str) -> bool {
    let st = &s[..s.len() - 2];
    st.ends_with("ăr") || st.ends_with("ăl") || st.ends_with("str") || st.ends_with("iz") || st.ends_with("ch")
        || st.ends_with('g') && !st.ends_with("ag") && !st.ends_with("eg")
}

/// Output with stress marks.
fn render(segs: &[Seg], primary: usize, level: Level) -> String {
    let mut out = String::with_capacity(segs.len() * 2 + 4);
    let total = segs.iter().filter(|s| s.nucleus).count();
    let mut nk = 0usize;
    for s in segs {
        if s.nucleus {
            let mark = match level {
                Level::None => "",
                Level::Secondary => if nk == primary { "ˌ" } else { "" },
                Level::Primary => {
                    if nk == primary {
                        "ˈ"
                    } else if (nk + 1 < primary && nk % 2 == 0) || (nk == primary + 2 && nk < total) {
                        "ˌ"
                    } else {
                        ""
                    }
                }
            };
            out.push_str(mark);
            nk += 1;
        }
        out.push_str(s.ph);
    }
    out
}

/// Letter names for a vowel-less token.
fn spell_consonants(chars: &[char]) -> String {
    let names = LETTERS.unwrap();
    let mut out = String::new();
    let n = chars.len();
    for (k, &ch) in chars.iter().enumerate() {
        let name = match ch {
            'ș' => "ʃe",
            'ț' => "tse",
            'a'..='z' => names[(ch as u8 - b'a') as usize],
            _ => continue,
        };
        let mark = if k + 1 == n { "ˈ" } else { "ˌ" };
        let pos = name.find(|c: char| "aeiou".contains(c)).unwrap_or(0);
        out.push_str(&name[..pos]);
        out.push_str(mark);
        out.push_str(&name[pos..]);
    }
    out
}

/// Sentence pass: none. The infinitive reading after the marker `a` (`a lucra`, final stress) was decided by that
/// keyword and is gone; every word keeps its dictionary / rule reading.
///
/// After the infinitive `a` and after the future and conditional auxiliaries a word in -a is an infinitive, stressed on
/// the ending: a formula, va opera, ar lupta (the nouns formula, opera, lupta are not). Possessive `a` stands before
/// ordinals and pronouns in -a.
pub fn join(outs: &mut [Out]) {
    const NOT: &[&str] = &["doua", "treia", "patra", "cincea", "șasea", "șaptea", "opta", "noua", "zecea", "suta", "mia", "asta", "aceasta", "aceea", "alta", "acelora", "acestora", "altora", "unora", "tuturora", "cărora"];
    for k in 1..outs.len() {
        let (prev, w) = (outs[k - 1].src.as_str(), outs[k].src.as_str());
        if outs[k - 1].pause_after || !matches!(prev, "a" | "va" | "vor" | "vei" | "vom" | "veți" | "ar" | "aș") {
            continue;
        }
        if !w.ends_with('a') || w.contains(['-', '\'']) || outs[k].cap || NOT.contains(&w) || ["uia", "eia", "lea", "zecea"].iter().any(|x| w.ends_with(x)) && prev == "a" && !w.ends_with("cheia") {
            continue;
        }
        let lw = norm(w);
        let n = lw.chars().count();
        if lw.chars().filter(|&c| is_v(c)).count() >= 2 && lw.chars().all(crate::chars::letter) && crate::loans::romanian(&lw).is_none() {
            outs[k].ph = read(&lw, Some(n - 1)).replace("ʲʲ", "ʲ");
        }
    }
}

const ONES: [&str; 20] = [
    "zero", "unu", "doi", "trei", "patru", "cinci", "șase", "șapte", "opt", "nouă", "zece", "unsprezece",
    "doisprezece", "treisprezece", "paisprezece", "cincisprezece", "șaisprezece", "șaptesprezece",
    "optsprezece", "nouăsprezece",
];
const TENS: [&str; 10] = ["", "", "douăzeci", "treizeci", "patruzeci", "cincizeci", "șaizeci", "șaptezeci", "optzeci", "nouăzeci"];

fn below_100(n: u128, fem: bool, out: &mut Vec<String>) {
    if n < 20 {
        let w = match (n, fem) {
            (1, true) => "una",
            (2, true) => "două",
            (12, true) => "douăsprezece",
            _ => ONES[n as usize],
        };
        out.push(w.into());
        return;
    }
    out.push(TENS[(n / 10) as usize].into());
    if n % 10 > 0 {
        out.push("și".into());
        below_100(n % 10, fem, out);
    }
}

fn below_1000(n: u128, fem: bool, out: &mut Vec<String>) {
    let h = n / 100;
    let r = n % 100;
    if h == 1 {
        out.push("o".into());
        out.push("sută".into());
    } else if h > 1 {
        below_100(h, true, out);
        out.push("sute".into());
    }
    if r > 0 || n == 0 {
        below_100(r, fem, out);
    }
}

/// Cardinal number words (masculine: `doi`, `douăzeci și unu`).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zero".into()];
    }
    let mut out = Vec::new();
    const SCALES: [(u128, &str, &str, bool); 6] = [
        (1_000_000_000_000_000_000, "trilion", "trilioane", false),
        (1_000_000_000_000_000, "cvadrilion", "cvadrilioane", false),
        (1_000_000_000_000, "trilion", "trilioane", false),
        (1_000_000_000, "miliard", "miliarde", false),
        (1_000_000, "milion", "milioane", false),
        (1_000, "mie", "mii", true),
    ];
    let mut rest = n;
    for (val, one, many, fem) in SCALES {
        let q = rest / val;
        if q > 0 {
            if q == 1 {
                out.push(if fem { "o" } else { "un" }.into());
                out.push(one.into());
            } else {
                below_1000(q, fem, &mut out);
                if q >= 20 {
                    out.push("de".into());
                }
                out.push(many.into());
            }
            rest %= val;
        }
    }
    if rest > 0 {
        below_1000(rest, false, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "la sută",
        '$' => "dolari",
        '€' => "euro",
        '£' => "lire",
        '&' => "și",
        '+' => "plus",
        '@' => "a rond",
        '°' => "grade",
        '=' => "egal",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn basics() {
        for (w, p) in [
            ("casă", "kˈasə"),
            ("când", "kɨnd"),
            ("încă", "ˈɨnkə"),
            ("ce", "tʃˈe"),
            ("cinci", "tʃˈintʃʲ"),
            ("geam", "dʒˈeam"),
            ("ghid", "ɡˈid"),
            ("chiar", "kjˈar"),
            ("ochii", "ˈokiɪ"),
            ("unghii", "ˈuŋɡiɪ"),
            ("ochi", "ˈokʲ"),
            ("ședință", "ʃedˈintsə"),
            ("joc", "ʒˈok"),
            ("exact", "eɡzˈakt"),
            ("text", "tˈekst"),
            ("singur", "sˈiŋɡur"),
            ("bancă", "bˈankə"),
            ("fără", "fˈəɾə"),
            ("este", "jˈeste"),
            ("ea", "jˈa"),
            ("ei", "jˈeɪ"),
            ("era", "jeɾˈa"),
            ("exemplu", "eɡzˈemplu"),
            ("ţară", "tsˈaɾə"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress_by_class() {
        for (w, p) in [
            ("bisericii", "bisˈeɾitʃˌiɪ"),
            ("polițiștii", "pˌolitsˈiʃtiɪ"),
            ("celulă", "tʃelˈulə"),
            ("sfinților", "sfˈintsilˌor"),
            ("imaginile", "imˈadʒinˌile"),
            ("extindere", "ekstˈindeɾˌe"),
            ("interzicerea", "ˌinterzˈitʃeɾˌea"),
            ("cântaseți", "kɨntˈasetsʲ"),
            ("râuri", "rˈɨuɾʲ"),
            ("civile", "tʃivˈile"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn glides() {
        for (w, p) in [
            ("poate", "pˈɔate"),
            ("avea", "avˈea"),
            ("lumea", "lˈumea"),
            ("mai", "maɪ"),
            ("dau", "dˈaʊ"),
            ("nou", "nˈoʊ"),
            ("doi", "dˈoj"),
            ("lui", "lˈuɪ"),
            ("său", "sˈəʊ"),
            ("câine", "kˈɨɪne"),
            ("ziua", "zˈiwa"),
            ("două", "dˈowə"),
            ("femeie", "femˈeje"),
            ("ploaie", "plˈɔaje"),
            ("iarnă", "jˈarnə"),
            ("piatră", "pjˈatrə"),
            ("fier", "fjˈer"),
            ("prieten", "priˈeten"),
            ("național", "nˌatsionˈal"),
            ("familie", "famˈiliˌe"),
            ("familia", "famˈiliˌa"),
            ("prostie", "prostˈie"),
            ("mediu", "mˈedju"),
            ("târziu", "tɨrzˈiʊ"),
            ("fiu", "fˈiʊ"),
            ("copii", "kopˈiɪ"),
            ("anii", "ˈaniɪ"),
            ("copiii", "kopˈiji"),
            ("aur", "ˈaur"),
            ("cauză", "kˈauzˌə"),
            ("fiind", "fiˈind"),
            ("construit", "kˌonstruˈit"),
            ("muzeul", "muzˈeul"),
            ("european", "ˌeuɾopˈean"),
            ("lua", "luˈa"),
            ("bănui", "bˌənuˈi"),
            ("ciudat", "tʃudˈat"),
            ("cioban", "tʃobˈan"),
            ("social", "sˌotʃiˈal"),
            ("serviciu", "servˈitʃju"),
            ("membri", "mˈembri"),
            ("mergeau", "merdʒˈeaw"),
            ("aceea", "atʃˈeea"),
            ("României", "rˌomɨnˈieɪ"),
        ] {
            assert_eq!(word(&w.to_lowercase()), p, "{w}");
        }
    }

    #[test]
    fn stress() {
        for (w, p) in [
            ("oameni", "ˈɔamenʲ"),
            ("oamenilor", "ˈɔamenˌilor"),
            ("lucrurile", "lˈukruɾˌile"),
            ("anului", "ˈanulˌuɪ"),
            ("numărul", "nˈuməɾˌul"),
            ("politică", "polˈitikˌə"),
            ("public", "pˈublik"),
            ("nimic", "nimˈik"),
            ("duminică", "dumˈinikˌə"),
            ("sâmbătă", "sˈɨmbətˌə"),
            ("pasăre", "pˈasəɾˌe"),
            ("facem", "fˈatʃem"),
            ("faceți", "fˈatʃetsʲ"),
            ("lucrați", "lukrˈatsʲ"),
            ("vorbim", "vorbˈim"),
            ("hotărî", "hˌotəɾˈɨ"),
            ("început", "ˌɨntʃepˈut"),
            ("românia", "rˌomɨnˈia"),
            ("activitatea", "ˌaktivitˈatea"),
            ("asemenea", "asˈemenˌea"),
            ("internațional", "ˌinternˌatsionˈal"),
            ("care", "kˌaɾe"),
            ("de", "de"),
            ("într-o", "ˈɨntro"),
            ("s-a", "sa"),
            ("nord-vest", "nˈord vˈest"),
            ("douăzeci", "dˌowəzˈetʃʲ"),
            ("probabil", "probˈabil"),
            ("biserica", "bisˈeɾikˌa"),
            ("conducerea", "kondˈutʃeɾˌea"),
            ("echipei", "ekˈipeɪ"),
            ("veni", "venˈi"),
            ("unsprezece", "ˈunsprezˌetʃe"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["zero"]);
        assert_eq!(cardinal(21), vec!["douăzeci", "și", "unu"]);
        assert_eq!(cardinal(100), vec!["o", "sută"]);
        assert_eq!(cardinal(212), vec!["două", "sute", "doisprezece"]);
        assert_eq!(cardinal(1000), vec!["o", "mie"]);
        assert_eq!(cardinal(2000), vec!["două", "mii"]);
        assert_eq!(cardinal(25_000), vec!["douăzeci", "și", "cinci", "de", "mii"]);
        assert_eq!(cardinal(1_000_000), vec!["un", "milion"]);
        assert_eq!(cardinal(3_000_000), vec!["trei", "milioane"]);
    }
}
