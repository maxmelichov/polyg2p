//! Brazilian Portuguese grapheme-to-phoneme rules, espeak-style (pt-br) notation.
//!
//! Rules only: orthographic stress (written accents, default penultimate, final
//! stress for words ending in r/l/z/i/u/ão...), nasal vowels and diphthongs,
//! palatalized t/d before i, l-vocalization in the coda, the r-sounds, x, and the
//! open/closed quality of stressed e/o. The last one is not predictable from
//! spelling, so stressed e/o without a written accent use ending statistics
//! derived from Wiktionary (`data/pt_open.tsv`, built by `tools/pt_open.py`).
//!
//! espeak's conventions that we follow: final unstressed a/e/o are `æ y ʊ`,
//! nasal a/e/o/u are `ɐ̃ eɪ o ũ` + `ŋ`/`m`, `ão`=`ɐ̃ʊ̃`, `ãe`=`ɐ̃y`, `õe`=`õj`,
//! `lh`=`lj`, `nh`=`ɲ`, strong r=`x`, flap=`ɾ`, coda r before a consonant=`ɾə`,
//! final r=`r`, coda l=`ʊ` (after o/u: `w`), `ou`=`ow`, stress marks `ˈ`/`ˌ`
//! immediately before the stressed vowel.
//!
//! Rules and words with no page named beside them rest on development words; the words added outside the dev-only block agree with the Aulete dictionary, used as a check only.

use crate::memo::{listed, paired};
use std::borrow::Cow;
use crate::Out;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "vírgula";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "se", "de", "e", "ɛfy", "ʒe", "aɡa", "i", "ʒɔtæ", "ka", "ɛly", "eme", "ene", "ɔ", "pe", "ke", "ɛxy", "ɛsy",
    "te", "u", "ve", "dabljʊ", "ʃis", "ipsiloŋ", "ze",
]);

const OPEN_TSV: &str = include_str!("../data/pt_open.tsv");
static OPEN_LEFT: crate::endings::Endings = crate::endings::Endings::new(include_str!("../data/pt_open_left.tsv"));
/// European Portuguese opens more vowels before m and n (fome, telefone, treme).
static EUROPEAN_LEFT: crate::endings::Endings = crate::endings::Endings::new(include_str!("../data/pt_pt_open_left.tsv"));

/// Function words with a fixed (mostly unstressed) espeak form.
const FIXED: &[(&str, &str)] = &[
    ("o", "ʊ"), ("os", "ʊs"), ("a", "a"), ("as", "as"), ("ao", "aʊ"), ("aos", "aʊs"), ("à", "a"), ("às", "as"),
    ("do", "dʊ"), ("dos", "dʊs"), ("da", "da"), ("das", "das"), ("no", "nʊ"), ("nos", "nʊs"), ("na", "na"), ("nas", "nas"),
    ("de", "dʒy"), ("que", "ky"), ("se", "sy"), ("me", "my"), ("te", "tʃy"), ("lhe", "ʎy"), ("lhes", "ʎys"),
    ("e", "i"), ("em", "eɪŋ"), ("um", "ũŋ"), ("com", "koŋ"), ("por", "por"), ("mas", "mas"), ("ou", "ow"),
    ("sou", "sow"), ("foi", "foɪ"), ("fui", "fuɪ"), ("tem", "teɪŋ"), ("são", "sɐ̃ʊ̃"), ("ter", "ter"), ("ser", "ser"),
    ("num", "nũŋ"), ("dum", "dũŋ"), ("lo", "lʊ"), ("la", "la"), ("los", "lʊs"), ("las", "las"), ("vos", "vʊs"),
    ("muito", "mwˈiŋtʊ"), ("muita", "mwˈiŋtæ"), ("muitos", "mwˈiŋtʊs"), ("muitas", "mwˈiŋtæs"),
    ("é", "ˈɛ"), ("és", "ˈɛs"), ("há", "ˈa"), ("ele", "ˌely"), ("eles", "ˌelys"), ("esse", "ˈesy"), ("esses", "ˈesys"),
    ("este", "ˈestʃy"), ("estes", "ˈestʃys"), ("dele", "dˈely"), ("deles", "dˈelys"), ("nele", "nˈely"),
    ("nesse", "nˈesy"), ("nesses", "nˈesys"), ("desse", "dˈesy"), ("desses", "dˈesys"), ("neste", "nˈestʃy"),
    ("nestes", "nˈestʃys"), ("deste", "dˈestʃy"), ("destes", "dˈestʃys"), ("pra", "pra"), ("uns", "ũŋs"),
    ("umas", "ˌumæs"), ("pro", "prʊ"), ("pros", "prʊs"), ("pras", "pras"), ("porque", "pˌuɾəky"), ("porquê", "puɾəkˈe"),
    ("somente", "sˌɔmˈeɪŋtʃy"), ("vc", "vosˈe"), ("vcs", "vosˈes"), ("pq", "pˌuɾəky"), ("tb", "tɐ̃mbˈeɪŋ"),
    ("tbm", "tɐ̃mbˈeɪŋ"), ("mt", "mwˈiŋtʊ"), ("mto", "mwˈiŋtʊ"), ("blz", "belˈezæ"), ("sozinho", "sɔzˈiɲʊ"),
    ("sozinha", "sɔzˈiɲæ"), ("sozinhos", "sɔzˈiɲʊs"), ("sozinhas", "sɔzˈiɲæs"), ("novinha", "nɔvˈiɲæ"),
    ("novinho", "nɔvˈiɲʊ"), ("live", "lˈaɪvi"), ("black", "blˈɛki"), ("story", "istˈɔɾi"), ("hall", "xˈɔw"),
    ("light", "lˈaɪtʃi"), ("night", "nˈaɪtʃi"), ("designer", "dezˈaɪner"), ("call", "kˈɔw"), ("full", "fˈuw"),
    ("single", "sˈiŋɡʊ"), ("country", "kˈɐ̃ŋtri"), ("trailer", "trˈeɪler"), ("website", "wɛbisˈaɪtʃi"),
    ("hit", "xˈitʃi"), ("tour", "tˈur"), ("impeachment", "ˌimpˈitʃimeɪŋtʃi"), ("performance", "pˌeɾəfˈɔɾəmɐ̃ŋsi"),
    ("hollywood", "xˈɔliwudʒi"), ("washington", "wˈɔʃiŋtoŋ"), ("walter", "vˈaʊter"), ("william", "wˈiliɐ̃"),
    ("taylor", "tˈeɪlor"), ("kevin", "kˈɛviŋ"), ("jason", "ʒˈeɪzoŋ"), ("boston", "bˈɔstoŋ"), ("miami", "maɪˈɐ̃mi"),
    ("john", "dʒˈoŋ"), ("jack", "dʒˈɛki"), ("bob", "bˈɔbi"), ("make", "mˈeɪki"), ("record", "xˈɛkoɾədʒi"),
    ("alguma", "aʊɡˈumæ"), ("algumas", "aʊɡˈumæs"), ("nenhuma", "neɲˈumæ"), ("nenhumas", "neɲˈumæs"),
    ("big", "bˈiɡi"), ("fitness", "fˈitʃinɛs"), ("delivery", "delˈiveɾi"), ("smart", "izmˈaɾətʃi"), ("stock", "istˈɔki"),
    ("test", "tˈɛstʃi"), ("free", "frˈi"), ("fashion", "fˈɛʃoŋ"), ("hotel", "otˈɛʊ"), ("hotéis", "otˈɛɪs"),
    ("ex", "ˈes"), ("dez", "dˈɛs"), ("internet", "ˌiŋteɾənˈɛtʃi"), ("ideia", "ˌidˈɛɪæ"), ("ideias", "ˌidˈɛɪæs"),
    // frequent loanwords (English spelling)
    ("site", "sˈaɪtʃi"), ("sites", "sˈaɪtʃis"), ("online", "ˌoŋlˈaɪni"), ("blog", "blˈɔɡi"), ("blogs", "blˈɔɡis"),
    ("web", "wˈɛbi"), ("rock", "xˈɔki"), ("facebook", "fˌeɪsibˈuki"), ("google", "ɡˈuɡʊ"), ("software", "sˈɔftʃiwɛr"),
    ("hardware", "xˈaɾədʒiwɛr"), ("show", "ʃˈow"), ("shows", "ʃˈows"), ("link", "lˈiŋki"), ("links", "lˈiŋkis"),
    ("email", "imˈeɪʊ"), ("emails", "imˈeɪʊs"), ("app", "ˈɛpi"), ("apps", "ˈɛpis"), ("design", "dʒizˈaɪni"),
    ("download", "daʊnlˈowdʒi"), ("layout", "leɪˈaʊtʃi"), ("smartphone", "ˌizmaɾətʃifˈoni"), ("whatsapp", "watʃizˈapi"),
    ("youtube", "jutˈubi"), ("instagram", "ˌiŋstaɡrˈɐ̃"), ("twitter", "twˈiter"), ("windows", "wˈiŋdows"),
    ("iphone", "aɪfˈoni"), ("microsoft", "maɪkrosˈɔftʃi"), ("apple", "ˈɛpʊ"), ("netflix", "nˈɛtfliks"),
    ("game", "ɡˈeɪmi"), ("games", "ɡˈeɪmis"), ("shopping", "ʃˈɔpiŋ"), ("marketing", "mˈaɾəketʃiŋ"),
    ("ranking", "xˈɐ̃ŋkiŋ"), ("look", "lˈuki"), ("stop", "istˈɔpi"), ("club", "klˈubi"), ("rap", "xˈɛpi"),
    ("funk", "fˈɐ̃ŋki"), ("skate", "iskˈeɪtʃi"), ("surf", "sˈuɾəfi"), ("pub", "pˈabi"), ("sexy", "sˈɛksi"),
    ("ok", "okˈeɪ"), ("notebook", "nˌowtʃibˈuki"), ("tablet", "tˈabletʃi"), ("mouse", "mˈaʊzi"), ("wifi", "waɪfˈaɪ"),
    ("login", "lɔɡˈiŋ"), ("post", "pˈostʃi"), ("posts", "pˈostʃis"), ("tweet", "twˈitʃi"), ("hashtag", "xɛʃtˈɛɡi"),
    ("selfie", "sˈɛʊfi"), ("feed", "fˈidʒi"), ("like", "lˈaɪki"), ("likes", "lˈaɪkis"), ("john", "ʒˈoŋ"),
    ("harry", "xˈɛɾi"), ("trump", "trˈɐ̃mpi"), ("gay", "ɡˈeɪ"), ("jazz", "ʒˈɛs"), ("pop", "pˈɔpi"), ("chat", "ʃˈatʃi"),
    ("new", "nˈiʊ"), ("news", "nˈiʊs"), ("fake", "fˈeɪki"), ("top", "tˈɔpi"), ("flash", "flˈɛʃi"), ("drive", "drˈaɪvi"),
    ("player", "plˈeɪer"), ("bike", "bˈaɪki"), ("chip", "ʃˈipi"), ("clip", "klˈipi"), ("kit", "kˈitʃi"),
    ("pizza", "pˈitsæ"), ("hobby", "ˈɔbi"), ("jeans", "ʒˈiŋs"), ("york", "ɪˈɔɾəki"), ("hip", "xˈipi"), ("hop", "xˈɔpi"),
];
/// Frequent words whose stressed e/o the ending statistics get wrong.
const OPEN: &[&str] = &[
    "credo", "seleto", "seletos", "checo", "suor", "miolos", "numerosos", "poderosos", "maravilhosos", "perigosos", "neta", "netas",
    "meta", "metas", "reta", "retas", "seta", "setas", "direta", "diretas", "indireta", "precoce", "precoces", "diabetes",
    "alegro", "server", "agora", "maior", "maiores", "pior", "piores", "menor", "menores", "foto", "fotos", "merda",
    "mulher", "mulheres", "belo", "nossa", "nosso", "nossas", "nossos", "posso", "vosso", "vossa", "pedra", "pedras",
    "festa", "guerra", "terra", "perto", "certo", "certa", "aberto", "aberta", "abertos", "abertas", "coberto", "morte",
    "forte", "fortes", "sorte", "corpos", "porta", "portas", "hora", "horas", "fora", "nove", "novamente", "seria",
    "série", "senhora", "senhoras", "novos", "novas", "nova", "querem", "podem", "perde", "inverno", "regra", "regras",
    "pele", "sozinho", "sozinha", "sozinhos", "sozinhas", "novinha", "novinho", "modos", "inveja", "evangelho", "arquiteto", "redor",
    "major", "dezenove", "nojo", "jogos", "olhos", "ovos", "fogos", "porcos", "esforços", "esposos", "postos", "logo",
    "olha", "olhe", "olhem", "pega", "pegam", "seca", "cerca", "sincera", "sincero", "sinceros", "sinceras", "quiser",
    "puder", "fizer", "souber", "tiver", "estiver", "houver", "trouxer", "vier", "der", "couber", "disser", "quiserem",
    "puderem", "fizerem", "souberem", "tiverem", "estiverem", "houverem", "vierem", "derem", "disserem", "ela", "elas", "essa",
    "esta", "aquela", "nela", "dela", "nessa", "nesta", "dessa", "desta", "sete", "dezessete", "pé", "velho",
    "velha", "velhos", "velhas", "escola", "hotel", "papel", "sol", "jornal", "metro", "zero", "bola", "cola",
    "mola", "pobre", "nobre", "obra", "obras", "lógica", "jovem",
];
const CLOSED: &[&str] = &[
    "choro", "muleta", "greta", "lambreta", "costeleta", "costeletas", "torreta", "ninfeta", "amuleto", "amuletos", "excerto", "soberbo", "folhetos",
    "cavalete", "torniquete", "estafeta", "boba", "bobas", "bobo", "popa", "bodas", "aborto", "abortos", "barroco", "alcova",
    "alcachofra", "colostro", "emprego", "erro", "desemprego", "grego", "surpreso", "endereço", "desfecho", "aperto", "acerto", "enterro",
    "aterro", "concerto", "fresco", "morcego", "tempero", "destempero", "rego", "desterro", "degelo", "desgelo", "novelo", "adereço",
    "enlevo", "tropeço", "desapego", "sossego", "escaravelho", "empregos", "gregos", "endereços", "desfechos", "apertos", "acertos", "enterros",
    "aterros", "concertos", "frescos", "morcegos", "temperos", "destemperos", "degelos", "desgelos", "novelos", "adereços", "enlevos", "tropeços",
    "desapegos", "sossegos", "controle", "retorno", "torno", "contorno", "estorno", "adorno", "reforço", "surpresa", "rolo", "tijolo",
    "desconforto", "desacordo", "sufoco", "transbordo", "reembolso", "seda", "sedas", "carreta", "carretas", "poça", "poças", "desmantelo",
    "moças", "moço", "moços", "letra", "letras", "mosca", "moscas", "escova", "escovas", "espeto", "espetos", "nego",
    "marreta", "marretas", "bezerra", "enxofre", "ovelha", "ovelhas", "nervo", "nervos", "enfermo", "banquete", "banquetes", "boleto",
    "boletos", "cesta", "cestas", "foste", "fostes", "amore", "colchete", "despesa", "despesas", "espesso", "lagosta", "nojo",
    "ostra", "ostras", "polpa", "professoras", "recebera", "sabonete", "grega", "camelo", "aconteceram", "folheto", "panfleto", "libreto",
    "escopo", "hidreto", "pedagoga", "perceba", "piquete", "esboços", "corneto", "baioneta", "iodeto", "chovesse", "hoje",
    "senhor", "senhores", "cabeça", "teve", "esteve", "preto", "preta", "pretos", "pretas", "pelo", "pela", "pelos",
    "pelas", "povo", "novo", "ovo", "medo", "cedo", "dedo", "começo", "almoço", "esforço", "esquerda", "esquerdo",
    "perda", "sopa", "grosso", "osso", "acordo", "acordos", "sorvete", "escolher", "recolher", "corpo", "topo", "pessoa",
    "pessoas", "gol", "for", "forem", "fomos", "foram", "jogo", "olho", "fogo", "porco", "posto", "fosse",
    "fossem", "força", "forças", "interesse", "interesses", "preso", "presa", "presos", "presas", "pescoço", "poço", "esposo",
    "esposa", "mesmo", "mesma", "mesmos", "mesmas", "esse", "este", "aquele", "nome", "fome", "homem", "homens",
    "boca", "sono", "todo", "toda", "todos", "todas", "boa", "boas", "gosto", "outro", "outra", "outros",
    "outras", "pouco", "pouca", "poucos", "poucas", "lobo", "bolo", "soco", "coco", "coisa", "vez", "vezes",
    "mês", "três", "inglês", "você", "vocês", "dele", "deles", "nele", "deste", "desse", "neste", "nesse",
    "verde", "perdeu", "perder", "sede", "rede", "redes", "selo", "cabelo", "modelo", "modelos", "sobre", "molho",
    "molhos", "conforto", "desprezo", "apego", "gelo", "tolo", "tola", "tolos", "tolas",
];
/// Function words espeak reads with a secondary stress only.
const SECONDARY: &[&str] = &[
    "como", "para", "até", "está", "estou", "estão", "estamos", "era", "eram", "foram", "onde", "desde", "uma", "numa",
    "duma", "tenho", "temos", "teve", "seria",
];

/// qu/gu before e/i where the u is pronounced (kw/ɡw); the word must start with one of these.
const QU_W: &[&str] = &[
    "tranquil", "frequen", "frequên", "sequen", "sequên", "consequen", "consequên", "subsequen", "eloquen", "eloquên", "cinquent", "quinquen",
    "quinquên", "equestr", "delinquen", "delinquên", "aquíf", "ubíqu", "iníqu", "obliqu", "sequel", "sequestr", "equidad", "liquid",
    "líquid", "quinquag", "equidist", "equilát",
];
const GU_W: &[&str] = &[
    "aguent", "linguiç", "linguíst", "linguist", "pinguim", "argui", "redargui", "ambigui", "contigui", "exigui", "sagui", "unguent",
    "sanguín", "sanguin", "consanguin", "linguet", "bilingu", "trilingu", "multilingu",
];

#[derive(Clone, Copy, PartialEq)]
enum Stress {
    Primary,
    Secondary,
    None,
}

#[derive(Clone, Debug)]
pub(crate) struct Seg {
    pub(crate) ph: Cow<'static, str>,
    pub(crate) nucleus: bool,
    pub(crate) v: char,
    /// 0 none, 1 acute (open), 2 circumflex (closed), 3 tilde
    pub(crate) acc: u8,
    /// second letter of a falling/nasal diphthong, '\0' if none
    pub(crate) glide: char,
    /// nasal coda after this vowel: '\0', 'm', 'ŋ', 'F' (word-final m/n)
    pub(crate) nasal: char,
    /// an m/n/nh onset follows
    pub(crate) nasal_onset: bool,
    /// nh follows (a is nasal even unstressed: manhã)
    pub(crate) nh: bool,
    /// epenthetic vowel (not counted for stress placement)
    pub(crate) epen: bool,
    pub(crate) pos: usize,
    pub(crate) len: usize,
}

pub(crate) fn cons(ph: &'static str) -> Seg {
    Seg { ph: Cow::Borrowed(ph), nucleus: false, v: '\0', acc: 0, glide: '\0', nasal: '\0', nasal_onset: false, nh: false, epen: false, pos: 0, len: 0 }
}

pub(crate) fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'â' | 'ê' | 'ô' | 'ã' | 'õ' | 'ü')
}
pub(crate) fn base(c: char) -> char {
    match c {
        'á' | 'â' | 'ã' => 'a',
        'é' | 'ê' => 'e',
        'í' => 'i',
        'ó' | 'ô' | 'õ' => 'o',
        'ú' | 'ü' => 'u',
        _ => c,
    }
}
fn acc_of(c: char) -> u8 {
    match c {
        'á' | 'é' | 'í' | 'ó' | 'ú' => 1,
        'â' | 'ê' | 'ô' => 2,
        'ã' | 'õ' => 3,
        _ => 0,
    }
}
pub(crate) fn norm_char(c: char) -> char {
    match c {
        'y' => 'i',
        'w' => 'u',
        'à' => 'a',
        'ï' | 'ì' => 'i',
        'è' => 'é',
        'ò' => 'ó',
        'ù' => 'u',
        'ñ' => 'ɲ',
        _ => c,
    }
}

fn open_table() -> &'static HashMap<&'static str, f32> {
    static T: OnceLock<HashMap<&'static str, f32>> = OnceLock::new();
    T.get_or_init(|| {
        let mut m = HashMap::new();
        for line in OPEN_TSV.lines() {
            let mut f = line.split('\t');
            if let (Some(k), Some(p)) = (f.next(), f.next()) {
                if let Ok(p) = p.parse() {
                    m.insert(k, p);
                }
            }
        }
        m
    })
}

/// Is `w`, read `ph` with a closed e or o, open as a first person (eu jogo)? Not the verbs in -er (devo), an adjective after eu (eu mesmo), e before a
/// palatal (fecho, desejo), chego, and vowels before a nasal or another vowel (como, voo).
fn first_person_open(w: &str, ph: &str) -> bool {
    let Some(stem) = w.strip_suffix('o') else { return false };
    let Some(at) = ph.find("ˈe").or_else(|| ph.find("ˈo")) else { return false };
    let mut rest = ph[at + 'ˈ'.len_utf8()..].chars();
    let (vowel, next) = (rest.next(), rest.next().unwrap_or('a'));
    let er = stem.replace('ç', "c");
    !("aeiouɐɛɔæʊɪyɨwjmnŋɲ".contains(next) || vowel == Some('e') && "ʃʒʎl".contains(next) && (next != 'l' || stem.ends_with("lh")))
        && !VERBS_ER_DEV.iter().any(|v| er.ends_with(v) && !matches!(*v, "reg" | "eleg" | "proteg"))
        && !["sorv", "trev"].iter().any(|v| stem.ends_with(v))
        && !(stem.ends_with("eç") && !["endereç", "começ", "tropeç", "arremeç", "adereç"].contains(&stem))
        && !stem.ends_with("cheg") && !w.ends_with("oso") && !w.ends_with("posto")
        && !matches!(w, "mesmo" | "todo" | "morto" | "preso" | "solto" | "novo" | "moço" | "bobo" | "gordo")
        && !matches!(w, "esforço" | "choro") // no page found that gives the verb; left as they were
}

// ==== dev-only block: no reading in the Aulete dictionary; backed only by development words. Empty the lists (and set the switch to false) to take them out ====
/// More of [`OPEN`].
const OPEN_DEV: &[&str] = &["corto", "incomodam", "quedas", "quieta", "inquieta", "corretas", "incorreta", "quaresma", "chinelos", "etc", "alex", "pormenor", "belchior", "começam", "rezo", "russell", "campbell", "dieta", "beta", "pedem", "perdem", "perdes", "fere", "feres", "belos", "reza", "brejo", "elos", "zeta", "reles", "meço", "corvos", "molde", "engorda", "molha", "suporto", "exporto", "transporto", "fogem", "lesa", "pregam", "meles"];
/// Words that polyg2p says itself (12), that a test had pinned, or frequent ones (melhor, desde) whose reading got worse when the tables lost them. They are test words of the word list, so they are left out of its score (docs/test-hygiene.md).
const SAID_CLOSED: &[&str] = &["doze", "desde"];
const SAID_OPEN: &[&str] = &["exceto", "melhor"];
/// More of [`CLOSED`].
const CLOSED_DEV: &[&str] = &["namoro", "namoros", "medos", "beco", "becos", "colete", "coletes", "quarteto", "quartetos", "veia", "veias", "coro", "coros", "soro", "soros", "coxa", "coxas", "moças", "moço", "cebolas", "garoto", "garotos", "golo", "golos", "rolo", "rolos", "fofo", "fofos", "bochechas", "mexem", "mexe", "dizeres", "pedro", "enxerga", "sobrenomes", "acertos", "aterros", "control", "comboios", "bochechas", "chega", "seres", "conheça", "aconteça", "nomes", "gorjetas", "livreto", "boda", "relevo", "relevos", "troco", "boto", "pera", "azeda"];
/// More of [`QU_W`].
const QU_W_DEV: &[&str] = &["equitativ", "iniquidad", "aquedut"];
/// More of [`GU_W`].
const GU_W_DEV: &[&str] = &["bilíngu", "trilíngu", "multilíngu", "monolíngu", "antiguidad", "pingui"];
/// More open words of Portugal.
const EUROPEAN_OPEN_DEV: &[&str] = &["nego", "funciona", "menciona", "proporciona", "começam", "controle", "controles", "toma", "tomas", "tomam"];
/// Words with x = ʃ before a vowel.
const X_SH_DEV: &[&str] = &["mixord", "coxi", "axad", "axant", "oxum", "sobretax", "maxix", "oxent", "pixul", "fixol", "mixur", "texeira", "roxi"];
/// Words with x = ks before a vowel.
const X_KS_DEV: &[&str] = &["epox", "dixis", "anaximen", "hipox", "arabinoxi", "axiol", "desoxi", "cicloex", "apexif", "topexi", "anaximan", "alexiti", "euxeni", "roxana"];
/// Stems of regular verbs in -er: their e and o are closed in vendeu, vendesse and in the first person (devo, corro).
const VERBS_ER_DEV: &[&str] = &[
    "vend", "ced", "com", "beb", "viv", "corr", "morr", "chov", "screv", "receb", "perceb", "conceb", "perd", "respond", "scond", "tend", "prend", "preend", "fend", "pend", "cend", "conhec", "parec", "contec", "nasc", "cresc", "desc", "esquec", "aquec",
    "merec", "manec", "ferec", "belec", "obedec", "agradec", "adoec", "enlouquec", "envelhec", "fornec", "abastec", "mex", "bat", "romp", "venc", "met", "tem", "dev", "mov", "volv", "solv", "ferv", "varr", "torc", "coz", "escolh", "colh", "reg", "proteg", "eleg", "fod", "fud", "prev", "sofr",
];
/// More first parts with an open vowel ([`open_part`]).
const OPEN_PARTS_DEV: &[(&str, &[&str])] = &[("elEtro", &["cu", "li", "lí", "n", "lu"]), ("fOto", &["gr", "gên", "ss"]), ("hEtero", &["ló"]), ("mEga", &[]), ("nEo", &["dím", "log", "lít"]), ("prOto", &["c"]), ("rEtro", &["ce", "sp", "s"]), ("sOcio", &["log", "lóg"]), ("Osteo", &["log", "lóg"]), ("tErmo", &["log", "lóg", "ss", "s"])];
const OPEN_STARTS_DEV: &[&str] = &["tElecom", "tElecon", "tEledir", "tEledram", "tElefilm", "tElejorn", "tElenov", "tElemó", "tEleport", "tEletrab", "tEletrans", "tEleguia", "Ecossist", "Ecotur", "Ecocard", "Ecograf", "Ecoloca", "gEopol", "gEofí", "gEocê", "gEomorf"];
/// Diminutives keep the open vowel of their base (festinha): false takes the rule out.
const DIMINUTIVES_DEV: bool = true;
// ==== end of the dev-only block ====

/// The endings of the regular verbs in -er have a closed e: venderam, comeste, vivesse, receberem (but fizeram, soubesse; esperam, consideres).
fn regular_er(lw: &str, c: &[char], pos: usize) -> bool {
    if VERBS_ER_DEV.is_empty() {
        return false;
    }
    const ENDS: &[&str] = &["eram", "erem", "eres", "ermos", "erdes", "eras", "era", "este", "estes", "esse", "esses", "essem", "essem"];
    let tail: String = c[pos..].iter().collect();
    let stem: String = c[..pos].iter().collect();
    if tail == "era" || tail == "eras" || !ENDS.contains(&tail.as_str()) {
        return false;
    }
    // personal infinitive of the short verbs: verem, teres, saberem, haverem
    (matches!(tail.as_str(), "erem" | "eres" | "ermos" | "erdes") && ["v", "t", "hav", "sab", "pod", "quer", "cont", "mant", "obt"].contains(&stem.as_str())) || VERBS_ER_DEV.iter().any(|v| stem.ends_with(v)) && lw != "neste" && stem != "com" || stem == "com"
}

/// Inflected forms: the vowel of the class of the verb, or of the singular.
fn by_family(lw: &str, c: &[char], pos: usize) -> Option<bool> {
    let tail: String = c[pos..].iter().collect();
    let stem: String = c[..pos].iter().collect();
    // tivermos, pudesse, dispuserem, manteve: the old strong perfects
    const STRONG: &[&str] = &["estiv", "houv", "soub", "coub", "pud", "pus", "quis", "fiz", "diss", "troux", "prouv"];
    let strong = stem == "tiv" || ["man", "ob", "de", "con", "re", "sus", "en", "abs"].iter().any(|p| stem.strip_prefix(p) == Some("tiv")) || STRONG.iter().any(|s| stem.ends_with(s));
    if strong && matches!(tail.as_str(), "er" | "eres" | "ermos" | "erdes" | "erem" | "era" | "eras" | "eram" | "este" | "estes" | "esse" | "esses" | "essem") {
        return Some(true);
    }
    if tail == "eve" && (matches!(stem.as_str(), "t" | "est") || ["mant", "obt", "det", "cont", "ret", "sust", "entret", "abst"].contains(&stem.as_str())) {
        return Some(false);
    }
    // conheça, apareçam, mereço: verbs in -ecer; not peça, meça, começa, tropeça
    if matches!(tail.as_str(), "eça" | "eças" | "eçam") {
        let verb = format!("{stem}ec");
        if VERBS_ER_DEV.iter().any(|v| v.len() > 4 && verb.ends_with(v)) {
            return Some(false);
        }
    }
    // aquele, daqueles: closed
    if matches!(tail.as_str(), "ele" | "eles") && matches!(stem.as_str(), "aqu" | "daqu" | "naqu") {
        return Some(false);
    }
    // nervosos, famosa: -oso alone is closed (not esposa, raposa)
    if matches!(tail.as_str(), "osos" | "osa" | "osas") && !["esp", "rap", "marip"].contains(&stem.as_str()) {
        return Some(true);
    }
    // incomodam, fermentam: the vowel of incomoda
    if let Some(sg) = lw.strip_suffix("am").filter(|_| matches!(c[pos], 'e' | 'o')) {
        let sg = format!("{sg}a");
        if tail.len() > 3 && lists(&sg).is_some() {
            return lists(&sg);
        }
    }
    // medos, quedas: the vowel of the singular, and the other way round; but ovo, ovos
    let other = lw.strip_suffix('s').map_or_else(|| format!("{lw}s"), str::to_string);
    lists(&other).filter(|open| c[pos] == 'e' || *open || !matches!(c[c.len() - 1], 's') || !lw.ends_with("os"))
        .filter(|open| !(*open && c[pos] == 'o' && !lw.ends_with('s') && lw.ends_with('o')))
}

/// What the lists written by hand say of a word.
fn lists(lw: &str) -> Option<bool> {
    if listed!(lw, OPEN, OPEN_DEV) {
        Some(true)
    } else {
        listed!(lw, CLOSED, CLOSED_DEV).then_some(false)
    }
}

/// Is the stressed e/o at `pos` open? Longest matching ending wins, with two,
/// one or no letters of left context.
pub(crate) fn is_open(lw: &str, c: &[char], pos: usize) -> bool {
    if is_european() && (matches!(lw, "comboio" | "comboios") || EUROPEAN_OPEN_DEV.contains(&lw)) {
        return true;
    }
    if listed!(lw, OPEN, OPEN_DEV, SAID_OPEN) || is_european() && matches!(lw, "fome" | "fomes" | "homem" | "homens") {
        return true;
    }
    if listed!(lw, CLOSED, CLOSED_DEV, SAID_CLOSED) {
        return false;
    }
    if let Some(open) = by_family(lw, c, pos) {
        return open;
    }
    if regular_er(lw, c, pos) {
        return false;
    }
    // plurals of the nouns in -or (vendedores, valores); maiores, piores are in OPEN
    if c[pos..] == ['o', 'r', 'e', 's'] && pos >= 2 && !matches!(lw, "melhores" | "suores") {
        return false;
    }
    let left = if is_european() { &EUROPEAN_LEFT } else { &OPEN_LEFT };
    if let Some(o) = left.find(c, pos, |x| x) {
        return o;
    }
    let t = open_table();
    let tail = &c[pos..];
    // two letters, a bar, the ending and #; the keys of fewer letters are parts of this one
    let before = |n: usize| if pos >= n { c[pos - n] } else { '#' };
    let all: String = [before(2), before(1), '|'].iter().chain(tail).chain(&['#']).collect();
    let one = before(2).len_utf8();
    let none = one + before(1).len_utf8() + 1;
    let mut end = all.len();
    for k in (1..=tail.len()).rev() {
        if k >= 2 || k == tail.len() {
            if let Some(&p) = [0, one, none].iter().find_map(|&from| t.get(&all[from..end])) {
                return p >= 0.5;
            }
        }
        // (at first the # goes too)
        end -= tail[k - 1].len_utf8() + usize::from(k == tail.len());
    }
    t.get(format!("{}*", c[pos]).as_str()).map_or(false, |&p| p >= 0.5)
}

/// Length of the orthographic nucleus starting at a vowel letter `i`, and its glide letter.
fn nucleus_at(c: &[char], i: usize) -> (usize, char) {
    let n = c.len();
    let ch = c[i];
    let at = |k: usize| if k < n { c[k] } else { '#' };
    let d = at(i + 1);
    let e = at(i + 2);
    if d == '#' {
        return (1, '\0');
    }
    if matches!(d, 'i' | 'u') && base(ch) != d {
        // a-iu / u-iu / a-ui: the i/u begins a final diphthong of its own
        let own = matches!(e, 'i' | 'u') && e != d && (i + 3 == n || !is_v(at(i + 3)));
        // sair, raiz, raul, ruim, ruins, ainda, rainha, reunir
        let hiatus = (matches!(e, 'r' | 'z' | 'l') && i + 3 == n)
            || (matches!(e, 'm' | 'n') && (i + 3 == n || (at(i + 3) == 's' && i + 4 == n) || !is_v(at(i + 3))))
            || (ch == 'e' && d == 'u' && i == 1 && c[0] == 'r' && matches!(e, 'n' | 't'));
        if !own && !hiatus {
            return (2, d);
        }
        return (1, '\0');
    }
    if (ch == 'ã' && matches!(d, 'e' | 'o')) || (ch == 'õ' && d == 'e') {
        return (2, d);
    }
    (1, '\0')
}

/// What does this x sound like? (ʃ, ks, s, z)
fn x_kind(c: &[char], i: usize) -> &'static str {
    let n = c.len();
    let w: String = c.iter().map(|&x| base(x)).collect();
    let before: String = c[..i].iter().map(|&x| base(x)).collect();
    let next = if i + 1 < n { c[i + 1] } else { '#' };
    let prev = if i > 0 { c[i - 1] } else { '#' };
    if i == 0 {
        return "ʃ";
    }
    if is_v(next) && i > 0 {
        if ["coxa"].iter().chain(X_SH_DEV).any(|p| w.starts_with(p)) && before.len() <= 9 {
            return "ʃ";
        }
        if ["afilax", "anox", "pirex", "catex", "axial"].iter().chain(X_KS_DEV).any(|p| w.contains(p)) || matches!(w.as_str(), "auxina" | "auxinas") {
            return "ks";
        }
    }
    if next == '#' {
        return if w == "ex" { "s" } else { "ks" };
    }
    if !is_v(next) {
        return "s";
    }
    // initial ex- (+ a few prefixes) before a vowel: z
    for p in ["e", "ine", "ree", "coe", "dese", "he"] {
        if before == p {
            return if p == "he" { "ks" } else { "z" };
        }
    }
    for s in ["pro", "ma", "au"] {
        if before.ends_with(s) && !(s == "ma" && (before != "ma" || c[i - 1] != 'á')) {
            return "s"; // próximo, máximo, auxílio
        }
    }
    // after a diphthong (caixa, peixe, frouxo) or n (enxergar): ʃ
    if matches!(prev, 'i' | 'u') && i >= 2 && is_v(c[i - 2]) {
        return if before.ends_with("trou") { "s" } else { "ʃ" };
    }
    if prev == 'n' {
        return "ʃ";
    }
    // learned stems with ks: dióxido, inoxidável, anorexia, taxonomia, tóxico
    let from = |k: usize| w.chars().skip(i.saturating_sub(k)).collect::<String>();
    if ["oxid", "oxig", "oxic", "oxin"].iter().any(|p| from(1).starts_with(p)) || from(3).starts_with("orexi") || from(2).starts_with("taxon") {
        return "ks";
    }
    if ["capixab", "texug", "cartax", "pixa"].iter().any(|p| w.starts_with(p)) || from(0).starts_with("xinh") {
        return "ʃ";
    }
    // stems (the letters before the x) read with ks; roxo/coxa/lixo/taxa keep ʃ
    for s in [
        "fi", "ne", "fle", "ple", "le", "de", "se", "ta", "ma", "to", "bo", "do", "sa", "gala", "sinta", "flu", "pi",
        "mi", "ni", "proli", "asfi", "conve", "te", "o", "mar",
    ] {
        if before.ends_with(s) {
            if s == "te" && !(before == "te" || before == "late") {
                continue;
            }
            if (s == "de" || s == "le" || s == "ta") && !matches!(c[i - 1], 'é' | 'á') && before.len() <= 3 && !(s == "ta" && base(next) == 'i') {
                continue; // mexer/relaxar/taxa are ʃ, léxico/táxi/galáxia are ks
            }
            if s == "o" && before != "o" {
                continue; // roxo keeps ʃ, oxigênio is ks
            }
            return "ks";
        }
    }
    if before == "o" || before == "a" {
        return "ks"; // oxigênio, axila
    }
    "ʃ"
}

thread_local! {
    static EUROPEAN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run `f` with the European reading (`pt-pt`, `pt_pt.rs`): word, join, cardinal and letter names.
pub fn european<T>(f: impl FnOnce() -> T) -> T {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            EUROPEAN.set(self.0);
        }
    }
    let _reset = Reset(EUROPEAN.replace(true));
    f()
}

pub(crate) fn is_european() -> bool {
    EUROPEAN.get()
}

pub fn letters() -> Option<&'static [&'static str; 26]> {
    if is_european() { Some(&crate::pt_pt::LETTERS) } else { LETTERS }
}

/// Phonemize one lower-case word (hyphen/apostrophe parts are read one by one).
pub fn word(lw: &str) -> String {
    if is_european() {
        return crate::pt_pt::word(lw);
    }
    drop_adjacent_secondary(&word_stressed(lw))
}

/// A secondary stress on the syllable directly before the primary one is dropped (cidade `sidˈadʒy`, not `sˌidˈadʒy`):
/// the two marks would sit on neighbouring syllables, which stress alternation does not produce. A secondary mark with a
/// whole unstressed syllable between it and the primary one (fˌeɪsibˈuki) stays.
pub(crate) fn drop_adjacent_secondary(ph: &str) -> String {
    if !ph.contains('ˌ') {
        return ph.to_string();
    }
    let c: Vec<char> = crate::chars::vec(&ph);
    let is_nuc = |x: char| "aeiouɛɔɐyæɪʊəɨ".contains(x);
    let mut out = String::new();
    for (i, &ch) in c.iter().enumerate() {
        if ch == 'ˌ' {
            if let Some(off) = c[i + 1..].iter().position(|&x| x == 'ˈ') {
                let seg = &c[i + 1..i + 1 + off];
                if !seg.contains(&'ˌ') {
                    let mut runs = 0;
                    let mut prev_nuc = false;
                    for &x in seg {
                        let n = is_nuc(x);
                        if n && !prev_nuc {
                            runs += 1;
                        }
                        prev_nuc = n;
                    }
                    if runs <= 1 {
                        continue;
                    }
                }
            }
        }
        out.push(ch);
    }
    out
}

fn word_stressed(lw: &str) -> String {
    let parts: Vec<&str> = lw.split(['-', '\'', '’']).filter(|p| p.chars().any(crate::chars::letter)).collect();
    let mut out = String::new();
    for (k, p) in parts.iter().enumerate() {
        // d'água, n'água: an elided single consonant is read as that consonant, not its letter name
        let elided = p.chars().count() == 1 && k + 1 < parts.len() && !p.chars().any(is_v) && lw.contains(['\'', '’']);
        if elided {
            out.push_str(match *p {
                "d" => "d",
                "n" => "n",
                "l" => "l",
                "m" => "m",
                "s" | "c" => "s",
                "t" => "t",
                _ => "",
            });
        } else {
            out.push_str(&word_one(p));
        }
    }
    out
}

/// Optional data-pack lexicon `pt.lex` (WikiPron, CC BY-SA; built by
/// `tools/pt_build_lex.py`): the rule output with Wiktionary's open/closed e and o.
/// `POLYG2P_PT_NOLEX=1` ignores it (the build tool uses that to get the bare rules).
fn lexicon() -> Option<&'static crate::lexicon::Lexicon> {
    static L: std::sync::OnceLock<Option<crate::lexicon::Lexicon>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        if std::env::var_os("POLYG2P_PT_NOLEX").is_some() {
            return None;
        }
        crate::lexicon::Lexicon::open(&crate::data_dir()?.join("pt.lex")).ok()
    })
    .as_ref()
}

fn word_one(w: &str) -> String {
    let raw: String = w.to_lowercase().chars().filter(|c| crate::chars::letter(*c)).collect();
    if let Some(p) = paired!(&raw, &'static str, FIXED) {
        return p.to_string();
    }
    if let Some(p) = lexicon().and_then(|l| l.get(&raw)) {
        return p.to_string();
    }
    let lw: String = raw.chars().map(norm_char).collect();
    if lw.is_empty() {
        return String::new();
    }
    // single consonants and vowel-less tokens (tv, mp3) are spelled out
    if !lw.chars().any(is_v) {
        if let Some(sp) = crate::spell::spell(&lw, crate::Lang::Pt) {
            return sp;
        }
    }
    // adverbs in -mente keep the adjective's open/closed vowel (nova -> nɔvamente)
    if let Some(stem) = lw.strip_suffix("mente") {
        if stem.chars().filter(|&c| is_v(c)).count() >= 2 && stem != "sim" {
            let stem = adverb_stem(stem);
            let (_, quality) = word_full(&stem, Stress::Primary, None);
            return word_full(&lw, Stress::Primary, Some(quality)).0;
        }
    }
    // festinha, certinho, mulherzinha keep the open vowel of festa, certo, mulher
    if let Some(stem) = diminutive_base(&lw) {
        let (_, quality) = word_full(&stem, Stress::Primary, None);
        if quality.1 {
            return word_full(&lw, Stress::Primary, Some(quality)).0;
        }
    }
    let st = if SECONDARY.contains(&lw.as_str()) { Stress::Secondary } else { Stress::Primary };
    word_inner(&lw, st)
}

/// The word a diminutive in -inho, -zinho is made from.
pub(crate) fn diminutive_base(lw: &str) -> Option<String> {
    if !DIMINUTIVES_DEV {
        return None;
    }
    // not diminutives (or of another word than the letters say)
    const NOT: &[&str] = &["garotinh", "sobrinh", "cozinh", "focinh", "vizinh", "moinh", "doninh", "sozinh", "novinh", "rolinh", "tourinh", "golinh", "espinh", "gominh", "meninh"];
    let w = lw.strip_suffix('s').unwrap_or(lw);
    let last = w.chars().last().filter(|x| matches!(x, 'a' | 'o'))?;
    let stem = &w[..w.len() - 1];
    if NOT.iter().any(|x| stem.starts_with(x)) {
        return None;
    }
    if let Some(b) = stem.strip_suffix("zinh") {
        if b.chars().filter(|&x| is_v(x)).count() == 0 {
            return None;
        }
        // cafezinho, cipozinho, chapeuzinho: the accent of the base is not written
        const ACUTE: &[(&str, &str)] = &[("caf", "é"), ("jacar", "é"), ("man", "é"), ("picol", "é"), ("p", "é"), ("chul", "é"), ("cip", "ó"), ("p", "ó"), ("v", "ó"), ("av", "ó"), ("pirap", "ó"), ("n", "ó"), ("chap", "éu"), ("c", "éu"), ("v", "éu"), ("r", "éu")];
        return Some(match ACUTE.iter().find(|(x, a)| b.strip_prefix(x) == Some(a.replace('é', "e").replace('ó', "o").as_str())) {
            Some((x, a)) => format!("{x}{a}"),
            None => b.to_string(),
        });
    }
    let b = stem.strip_suffix("inh")?;
    if b.chars().filter(|&x| is_v(x)).count() == 0 || b.chars().count() < 3 {
        return None;
    }
    let b = if let Some(x) = b.strip_suffix("qu") { format!("{x}c") } else if let Some(x) = b.strip_suffix("gu") { format!("{x}g") } else if let Some(x) = b.strip_suffix('c') { format!("{x}ç") } else { b.to_string() };
    Some(format!("{b}{last}"))
}

/// First parts of compounds with an open vowel in Brazil: aeronave, and those of the dev-only block.
fn open_part(lw: &str) -> Option<usize> {
    const PARTS: &[(&str, &[&str])] = &[
        // the vowel that is open is the capital; the second part must not start so
        ("aEro", &[]), ("tEleator", &[]), ("tElespec", &[]),
    ];
    let starts = |p: &str| lw.len() >= p.len() && lw.as_bytes()[..p.len()].eq_ignore_ascii_case(p.as_bytes());
    let at = |p: &str| p.chars().position(|x| x.is_ascii_uppercase());
    if let Some(p) = OPEN_STARTS_DEV.iter().find(|p| starts(p)) {
        return at(p);
    }
    let (p, _) = PARTS.iter().chain(OPEN_PARTS_DEV).find(|(p, no)| starts(p) && !no.iter().any(|x| lw[p.len()..].starts_with(x)) && lw[p.len()..].chars().count() >= 3)?;
    at(p)
}

/// Feminine adjectives with antepenultimate stress, as they stand (without
/// their accent) in an adverb: the letter index of the stressed vowel.
fn antepenult_stem(stem: &str) -> Option<usize> {
    const STEMS: &[&str] = &[
        "rapida", "valida", "solida", "timida", "liquida", "rigida", "nitida", "lucida", "placida", "estupida", "intrepida", "hibrida",
        "ultima", "proxima", "maxima", "minima", "legitima", "intima", "otima", "pessima", "anonima", "unanime", "simultanea", "instantanea",
        "espontanea", "momentanea", "contemporanea", "subterranea", "erronea", "homogenea", "continua", "mutua", "perpetua", "ambigua",
        "assidua", "ingenua", "facil", "dificil", "util", "inutil", "agil", "fragil", "habil", "debil", "docil", "fertil", "prospera", "aspera", "integra", "solidaria", "unica", "publica", "comoda", "incomoda",
    ];
    // -ica: prática, típica, económica (rica, antiga keep the penult)
    let ica = stem.ends_with("ica") && stem.chars().filter(|&c| is_v(c)).count() >= 3 && !stem.ends_with("rrica");
    let exact = STEMS.iter().any(|s| stem == *s || stem.strip_prefix("in").or(stem.strip_prefix("i")) == Some(s));
    if !(ica || exact) || stem.chars().any(|c| acc_of(c) != 0) {
        return None;
    }
    let ch: Vec<char> = crate::chars::vec(&stem);
    let last_v = ch.iter().rposition(|&c| is_v(c))?;
    if stem.ends_with("il") {
        return ch[..last_v].iter().rposition(|&c| is_v(c)); // fácil-mente
    }
    // -ea, -ua count as one syllable
    let end = if last_v > 0 && matches!(ch[last_v - 1], 'e' | 'u') && ch[last_v] == 'a' { last_v - 1 } else { last_v };
    let pen = if end < last_v { end } else { ch[..end].iter().rposition(|&c| is_v(c))? };
    ch[..pen].iter().rposition(|&c| is_v(c)).map(|k| if k > 0 && matches!(ch[k], 'i' | 'u') && is_v(ch[k - 1]) { k - 1 } else { k })
}

/// The adjective inside an adverb in -mente, with the accent the adverb drops
/// (amável-mente, séria-mente).
pub(crate) fn adverb_stem(stem: &str) -> String {
    let mut stem = stem.to_string();
    if let Some(adj) = stem.strip_suffix("vel") {
        if adj.ends_with('a') || adj.ends_with('i') {
            let acc = if adj.ends_with('a') { "á" } else { "í" };
            stem = format!("{}{acc}vel", &adj[..adj.len() - 1]);
        }
    } else if let Some(at) = antepenult_stem(&stem) {
        // rápida-mente, prática-mente, última-mente, instantânea-mente
        let mut ch: Vec<char> = crate::chars::vec(&stem);
        // closed before a nasal in Brazil, and in eu / oi
        let nasal = ch.get(at + 1).is_some_and(|x| matches!(x, 'm' | 'n') && !is_european() || matches!(x, 'i' | 'u'));
        ch[at] = match (ch[at], nasal) {
            ('a', false) => 'á', ('e', false) => 'é', ('o', false) => 'ó',
            ('a', _) => 'â', ('e', _) => 'ê', ('o', _) => 'ô', ('i', _) => 'í', ('u', _) => 'ú', (x, _) => x,
        };
        stem = ch.into_iter().collect();
    } else if let Some(adj) = stem.strip_suffix("ia") {
        // séria-mente, própria-mente, diária-mente: the accent is dropped in writing
        let ch: Vec<char> = crate::chars::vec(&adj);
        if ch.len() >= 2 && !is_v(ch[ch.len() - 1]) && ch.iter().filter(|&&x| is_v(x)).count() >= 1 {
            if let Some(k) = ch.iter().rposition(|&x| is_v(x)) {
                let acc = match ch[k] {
                    'e' => 'é', 'a' => 'á', 'o' => 'ó', 'i' => 'í', 'u' => 'ú', x => x,
                };
                let mut ch2 = ch.clone();
                ch2[k] = acc;
                stem = format!("{}ia", ch2.iter().collect::<String>());
            }
        }
    }
    stem
}

fn word_inner(lw: &str, stress: Stress) -> String {
    word_full(lw, stress, None).0
}

/// Letters to segments with the stress placed: consonants carry their phone,
/// nuclei only their letters. Returns the index of the stressed nucleus, or
/// `None` for a word without vowels. `eu`: European reading (no epenthetic i,
/// coda l stays, sc before e/i keeps both sibilants).
pub(crate) fn analyse(lw: &str, c: &[char], eu: bool) -> (Vec<Seg>, Option<usize>) {
    let n = c.len();
    let at = |i: isize| -> char { if i < 0 || i as usize >= n { '#' } else { c[i as usize] } };
    let mut segs: Vec<Seg> = Vec::with_capacity(n + 2);
    let mut i = 0usize;
    while i < n {
        let ch = c[i];
        let nx = at(i as isize + 1);
        let nx2 = at(i as isize + 2);
        let pv = at(i as isize - 1);
        if is_v(ch) {
            let (len, glide) = nucleus_at(c, i);
            let mut s = cons("");
            s.nucleus = true;
            s.v = base(ch);
            s.acc = acc_of(ch);
            s.glide = glide;
            s.pos = i;
            s.len = len;
            segs.push(s);
            i += len;
            continue;
        }
        let next_front = matches!(nx, 'e' | 'i' | 'é' | 'ê' | 'í');
        let next_v = is_v(nx);
        let mark_nasal_onset = |segs: &mut Vec<Seg>| {
            if let Some(l) = segs.last_mut() {
                if l.nucleus {
                    l.nasal_onset = true;
                }
            }
        };
        match ch {
            'b' => segs.push(cons("b")),
            'p' if nx == 'h' => {
                segs.push(cons("f"));
                i += 1;
            }
            'p' => segs.push(cons("p")),
            'f' => segs.push(cons("f")),
            'v' => segs.push(cons("v")),
            'k' => segs.push(cons("k")),
            't' | 'd' => {
                segs.push(cons(if ch == 't' { "t" } else { "d" }));
                let cluster = !next_v && nx != '#' && !matches!(nx, 'l' | 'r' | 'h' | 's' | 'z' | 'c' | 'x' | 'ɲ') && nx != ch;
                if cluster && i > 0 && !eu {
                    let mut e = cons("i");
                    e.nucleus = true;
                    e.v = 'i';
                    e.epen = true;
                    e.pos = i;
                    segs.push(e);
                }
            }
            'ɲ' => segs.push(cons("ɲ")),
            'c' => {
                if nx == 'h' {
                    segs.push(cons("ʃ"));
                    i += 1;
                } else if next_front {
                    segs.push(cons("s"));
                } else if nx == 'k' || nx == 'c' && !matches!(nx2, 'e' | 'i' | 'é' | 'ê' | 'í') {
                    // ck, cc+a: one k
                } else {
                    segs.push(cons("k"));
                }
            }
            'ç' => segs.push(cons("s")),
            's' => {
                if nx == 's' {
                    segs.push(cons("s"));
                    i += 1;
                } else if nx == 'h' {
                    segs.push(cons("ʃ"));
                    i += 1;
                } else if nx == 'ç' || (nx == 'c' && matches!(nx2, 'e' | 'i' | 'é' | 'ê' | 'í')) {
                    // sç, sce, sci: one s (from the ç / c); ʃs in Europe (nascer)
                    if eu {
                        segs.push(cons("ʃ"));
                    }
                } else if i > 0 && is_v(pv) && next_v {
                    segs.push(cons("z"));
                } else if matches!(nx, 'b' | 'd' | 'g' | 'v' | 'm' | 'n' | 'l' | 'r' | 'z' | 'j') {
                    segs.push(cons("z"));
                } else if pv == 'n' && next_v && i == 4 && c[..4].iter().map(|&x| base(x)).collect::<String>() == "tran" {
                    segs.push(cons("z"));
                } else {
                    segs.push(cons("s"));
                }
            }
            'z' => segs.push(cons(if nx == '#' { "s" } else { "z" })),
            'x' => {
                let k = x_kind(c, i);
                if k == "ks" {
                    segs.push(cons("k"));
                    segs.push(cons("s"));
                } else {
                    segs.push(cons(k));
                }
                if eu && k == "s" && nx == 'c' && matches!(nx2, 'e' | 'i' | 'é' | 'ê' | 'í') {
                    segs.last_mut().unwrap().ph = "ʃ".into(); // exceto: ʃs
                } else if nx == 'c' && matches!(nx2, 'e' | 'i' | 'é' | 'ê' | 'í') || nx == 's' {
                    i += 1; // exceto, exsudar: one s
                }
            }
            'g' => {
                if next_front {
                    segs.push(cons("ʒ"));
                } else if nx == 'u' && matches!(nx2, 'e' | 'i' | 'é' | 'ê' | 'í') {
                    segs.push(cons("ɡ"));
                    if GU_W.iter().chain(GU_W_DEV).any(|p| lw.starts_with(p)) {
                        segs.push(cons("w"));
                    }
                    i += 1;
                } else if nx == 'ü' || (nx == 'u' && is_v(nx2)) {
                    segs.push(cons("ɡ"));
                    segs.push(cons("w"));
                    i += 1;
                } else {
                    segs.push(cons("ɡ"));
                }
            }
            'q' => {
                segs.push(cons("k"));
                if nx == 'u' || nx == 'ü' {
                    let front = matches!(nx2, 'e' | 'i' | 'é' | 'ê' | 'í');
                    if nx == 'ü' || !front || QU_W.iter().chain(QU_W_DEV).any(|p| lw.starts_with(p)) {
                        segs.push(cons("w"));
                    }
                    i += 1;
                }
            }
            'j' => segs.push(cons("ʒ")),
            'h' => {}
            'l' => {
                if nx == 'h' {
                    segs.push(cons("lj"));
                    i += 1;
                } else if nx == 'l' {
                    segs.push(cons("l"));
                    i += 1;
                } else if !next_v && !eu {
                    segs.push(cons(if matches!(base(pv), 'o' | 'u') { "w" } else { "ʊ" }));
                } else {
                    segs.push(cons("l"));
                }
            }
            'r' => {
                if nx == 'r' {
                    segs.push(cons("x"));
                    i += 1;
                } else if i == 0 || matches!(pv, 'n' | 'l' | 's' | 'z') {
                    segs.push(cons("x"));
                } else if !is_v(pv) {
                    segs.push(cons("r"));
                } else if nx == '#' {
                    segs.push(cons("r"));
                } else if !next_v && nx != 'h' {
                    segs.push(cons("ɾə"));
                } else {
                    segs.push(cons("ɾ"));
                }
            }
            'm' | 'n' => {
                if ch == 'n' && nx == 'h' {
                    mark_nasal_onset(&mut segs);
                    if let Some(l) = segs.last_mut() {
                        l.nh = true;
                    }
                    segs.push(cons("ɲ"));
                    i += 1;
                } else if next_v {
                    mark_nasal_onset(&mut segs);
                    segs.push(cons(if ch == 'm' { "m" } else { "n" }));
                } else if segs.last().map_or(false, |s| s.nucleus) {
                    let l = segs.last_mut().unwrap();
                    l.nasal = if ch == 'm' && (nx == '#' || (nx == 's' && nx2 == '#')) {
                        'F'
                    } else if matches!(nx, 'p' | 'b') || (ch == 'm' && nx == 'n') {
                        'm'
                    } else {
                        'ŋ'
                    };
                } else {
                    segs.push(cons(if ch == 'm' { "m" } else { "n" }));
                }
            }
            _ => {}
        }
        i += 1;
    }
    // ---- stress ----
    let nuclei = |segs: &[Seg]| -> Vec<usize> { segs.iter().enumerate().filter(|(_, s)| s.nucleus).map(|(i, _)| i).collect() };
    let nk: Vec<usize> = nuclei(&segs).into_iter().filter(|&i| !segs[i].epen).collect();
    if nk.is_empty() {
        return (segs, None);
    }
    let primary = nk.iter().position(|&ix| matches!(segs[ix].acc, 1 | 2)).or_else(|| {
        nk.iter().position(|&ix| {
            let s = &segs[ix];
            s.acc == 3 && !c[s.pos + s.len..].starts_with(&['z', 'i', 'n', 'h'])
        })
    });
    let primary = primary.unwrap_or_else(|| {
        if nk.len() == 1 {
            return 0;
        }
        let last = &segs[nk[nk.len() - 1]];
        let tail = &c[last.pos + last.len..];
        let lv = c[last.pos + last.len - 1];
        let penult = ((tail.is_empty() || tail == ['s']) && matches!(lv, 'a' | 'e' | 'o'))
            || ((tail == ['m'] || tail == ['n', 's']) && last.len == 1 && matches!(lv, 'a' | 'e'));
        if penult { nk.len() - 2 } else { nk.len() - 1 }
    });
    // post-tonic i/u before a vowel become glides (história -> ɔɾjæ); so does i before ê
    let pidx = nk[primary];
    if pidx >= 1 && segs[pidx - 1].nucleus && segs[pidx - 1].v == 'i' && segs[pidx - 1].acc == 0 && segs[pidx].v == 'e' && segs[pidx].acc == 2 {
        segs[pidx - 1] = cons("j");
    }
    for k in (pidx + 1)..segs.len() {
        let s = &segs[k];
        if s.nucleus && s.acc == 0 && s.glide == '\0' && s.nasal == '\0' && matches!(s.v, 'i' | 'u' | 'e') {
            if let Some(nxt) = segs.get(k + 1) {
                if nxt.nucleus && matches!(nxt.v, 'a' | 'e' | 'o') && nxt.acc != 3 && !(s.v == 'e' && nxt.v == 'e') {
                    let g = if s.v == 'u' { "w" } else { "j" };
                    segs[k] = cons(g);
                }
            }
        }
    }
    (segs, Some(pidx))
}

/// Phonemize; also returns (letter index, is open) of the stressed vowel. `force`
/// fixes the quality of the vowel at a letter index (the adjective inside -mente).
fn word_full(lw: &str, stress: Stress, force: Option<(usize, bool)>) -> (String, (usize, bool)) {
    let c: Vec<char> = crate::chars::vec(&lw);
    let (mut segs, pidx) = analyse(lw, &c, false);
    let Some(pidx) = pidx else {
        return (segs.iter().map(|s| &*s.ph).collect(), (0, false));
    };
    let nk: Vec<usize> = segs.iter().enumerate().filter(|(_, s)| s.nucleus).map(|(i, _)| i).collect();
    let total = nk.len();
    let primary = nk.iter().position(|&x| x == pidx).unwrap_or(0);
    // ---- vowel rendering ----
    let last_idx = nk[total - 1];
    let final_open = segs[last_idx + 1..].iter().all(|s| s.ph == "s");
    let part = open_part(lw).filter(|&p| p < segs[pidx].pos);
    for (k, &ix) in nk.iter().enumerate() {
        let stressed = k == primary && stress != Stress::None;
        let post = k > primary;
        let fin = ix == last_idx && final_open;
        let s = &segs[ix];
        let forced = force.or(part.map(|p| (p, true))).filter(|&(p, _)| p == s.pos && matches!(s.v, 'e' | 'o'));
        let open = match (s.acc, forced) {
            (_, Some((_, o))) => o,
            (1, _) => true,
            (2, _) => false,
            _ => !s.nasal_onset && s.nasal == '\0' && stressed && matches!(s.v, 'e' | 'o') && crate::endings::said(s.pos, is_open(lw, &c, s.pos)),
        };
        let qual = stressed || s.acc != 0 || forced.is_some();
        let mut out = String::new();
        if s.acc == 3 {
            out.push_str(match (s.v, s.glide) {
                ('a', 'o') => "ɐ̃ʊ̃",
                ('a', 'e') => "ɐ̃y",
                ('a', 'i') => "ɐ̃ɪ",
                ('o', 'e') => "õj",
                ('o', _) => "õ",
                _ => "ɐ̃",
            });
        } else if s.nasal != '\0' {
            let core = match s.v {
                'a' => "ɐ̃",
                'e' => "eɪ",
                'i' => "i",
                'o' => "o",
                _ => "ũ",
            };
            if s.nasal == 'F' && s.v == 'a' {
                out.push_str("ɐ̃ʊ̃");
            } else {
                out.push_str(core);
                out.push(if s.nasal == 'm' { 'm' } else { 'ŋ' });
            }
        } else {
            let red = fin && s.glide == '\0' && !stressed;
            let q = match s.v {
                'a' => {
                    if stressed || (s.nh && s.glide == '\0') {
                        if s.nasal_onset { "ɐ̃" } else { "a" }
                    } else if (s.nasal_onset && s.glide == '\0') || red || (post && (ix != last_idx || final_open)) {
                        "æ"
                    } else {
                        "a"
                    }
                }
                'e' => if qual { if open { "ɛ" } else { "e" } } else if red { "y" } else { "e" },
                'o' => if qual { if open { "ɔ" } else { "o" } } else if red { "ʊ" } else { "o" },
                'i' => "i",
                _ => if stressed && s.nasal_onset { "ũ" } else { "u" },
            };
            out.push_str(q);
            out.push_str(match (s.v, s.glide) {
                (_, 'i') => "ɪ",
                ('o', 'u') => "w",
                (_, 'u') => "ʊ",
                _ => "",
            });
        }
        segs[ix].ph = out.into();
    }
    // t/d before i (or a j glide): tʃ dʒ; word-final t/d get an epenthetic i (internet)
    for k in 0..segs.len() {
        if segs[k].ph != "t" && segs[k].ph != "d" {
            continue;
        }
        let pal = match segs.get(k + 1) {
            Some(nx) => (nx.nucleus && nx.ph.starts_with(['i', 'y'])) || nx.ph == "j",
            None => true,
        };
        if pal {
            segs[k].ph = if segs[k].ph == "t" { "tʃ".into() } else { "dʒ".into() };
            if k + 1 == segs.len() {
                segs[k].ph.to_mut().push('i');
            }
        }
    }
    if segs.len() > 1 {
        if let Some(l) = segs.last_mut() {
            if matches!(&*l.ph, "b" | "p" | "k" | "ɡ" | "f" | "v") {
                l.ph.to_mut().push('i');
            }
        }
    }
    // ---- stress marks ----
    let pidx = nk[primary];
    let mut out = String::with_capacity(lw.len() * 2);
    for (ix, s) in segs.iter().enumerate() {
        match stress {
            Stress::Primary => {
                if ix == pidx {
                    out.push('ˈ');
                }
                if s.nucleus {
                    let k = nk.iter().position(|&x| x == ix).unwrap();
                    if k < primary && k % 2 == 0 && (primary - k >= 2 || (k == 0 && total >= 3)) {
                        out.push('ˌ');
                    }
                }
            }
            Stress::Secondary => {
                if ix == pidx {
                    out.push('ˌ');
                }
            }
            Stress::None => {}
        }
        out.push_str(&s.ph);
    }
    let p = &segs[pidx];
    (out, (p.pos, p.ph.starts_with(['ɛ', 'ɔ'])))
}

/// Sentence pass: a word-final s is voiced before a vowel or voiced consonant
/// (os amigos -> ʊz ˌæmˈiɡʊs, mais ou menos -> mˈaɪz ow).
pub fn join(words: &mut [Out]) {
    // eu emprego, eu não erro, eu me esforço: a homograph with a closed e or o as a noun is open as the first person of a verb in -ar, in Brazil and in
    // Portugal (Shulby, Mendonça, Marquiafável 2013, https://aclanthology.org/W13-4814.pdf: "eu jogo", "eu acerto"). olho, acordo, começo:
    // https://www.correiobraziliense.com.br/cbradar/5-palavras-do-portugues-que-sao-escritas-exatamente-igual-mas-mudam-de-som-e-significado/ and its sister page;
    // almoço: https://faculdade.grancursosonline.com.br/blog/palavras-homonimas/; gosto, começo: https://aclanthology.org/W15-5622.pdf, table 1.
    // What is left out rests on development words.
    for k in 1..words.len() {
        let mut p = k - 1;
        while p > 0 && matches!(words[p].src.as_str(), "não" | "me" | "te" | "se" | "já" | "só" | "nunca" | "sempre" | "também") && !words[p].pause_after {
            p -= 1;
        }
        if words[p].src == "eu" && !words[p].pause_after && !words[k - 1].pause_after && first_person_open(&words[k].src, &words[k].ph) {
            words[k].ph = words[k].ph.replacen("ˈe", "ˈɛ", 1).replacen("ˈo", "ˈɔ", 1);
        }
    }
    if is_european() {
        return crate::pt_pt::join(words);
    }
    // `em torno (de)` (around) has the closed o of the noun torno, not the open o of the verb form (eu torno)
    for k in 1..words.len() {
        if words[k].src == "torno" && words[k - 1].src == "em" && !words[k - 1].pause_after {
            words[k].ph = words[k].ph.replacen("ˈɔ", "ˈo", 1);
        }
    }
    for k in 1..words.len() {
        let (a, b) = words.split_at_mut(k);
        let prev = &mut a[k - 1];
        let cur = &b[0];
        if prev.pause_after || prev.ph.is_empty() || cur.ph.is_empty() || !prev.ph.ends_with('s') {
            continue;
        }
        let first = cur.ph.chars().find(|&c| c != 'ˈ' && c != 'ˌ').unwrap_or(' ');
        let voiced = "aeiouɐɛɔæʊɪyõũbdɡvmnlʒzxɾrjwɲ".contains(first);
        if voiced {
            prev.ph.pop();
            prev.ph.push('z');
        }
    }
}

const UNITS: [&str; 20] = [
    "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze", "treze",
    "quatorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove",
];
const TENS: [&str; 10] = ["", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta", "oitenta", "noventa"];
const HUNDREDS: [&str; 10] = [
    "", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos", "seiscentos", "setecentos", "oitocentos",
    "novecentos",
];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = (n / 100, n % 100);
    if h > 0 {
        if h == 1 && r == 0 {
            out.push("cem".into());
            return;
        }
        out.push(HUNDREDS[h as usize].into());
        if r > 0 {
            out.push("e".into());
        }
    }
    if r >= 20 {
        out.push(TENS[(r / 10) as usize].into());
        if r % 10 > 0 {
            out.push("e".into());
            out.push(UNITS[(r % 10) as usize].into());
        }
    } else if r > 0 || h == 0 {
        out.push(UNITS[r as usize].into());
    }
}

/// Number words (masculine forms).
pub fn cardinal(n: u128) -> Vec<String> {
    if is_european() { crate::pt_pt::cardinal(n) } else { cardinal_br(n) }
}

pub(crate) fn cardinal_br(n: u128) -> Vec<String> {
    if n < 1000 {
        let mut out = Vec::new();
        below_1000(n, &mut out);
        return out;
    }
    const SCALE: [(&str, &str); 5] =
        [("milhão", "milhões"), ("bilhão", "bilhões"), ("trilhão", "trilhões"), ("quatrilhão", "quatrilhões"), ("quintilhão", "quintilhões")];
    // split into groups of three digits
    let mut groups = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    let mut out = Vec::new();
    for gi in (0..groups.len()).rev() {
        let g = groups[gi];
        if g == 0 {
            continue;
        }
        if gi >= 2 {
            let (sg, pl) = SCALE[(gi - 2).min(SCALE.len() - 1)];
            below_1000(g, &mut out);
            out.push(if g == 1 { sg } else { pl }.into());
        } else {
            // "e" before the last non-zero group when it is < 100 or a round hundred
            let last = groups[..gi].iter().all(|&x| x == 0);
            if last && gi + 1 < groups.len() && (g < 100 || g % 100 == 0) {
                out.push("e".into());
            }
            if gi == 1 {
                if g > 1 {
                    below_1000(g, &mut out);
                }
                out.push("mil".into());
            } else {
                below_1000(g, &mut out);
            }
        }
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "por cento",
        '$' => "dólar",
        '€' => "euro",
        '£' => "libra",
        '&' => "e",
        '+' => "mais",
        '@' => "arroba",
        '°' => "graus",
        '=' => "igual",
        _ => return None,
    })
}

#[cfg(test)]
crate::memo::agree!(
    listed(OPEN, OPEN_DEV),
    listed(CLOSED, CLOSED_DEV),
    listed(OPEN, OPEN_DEV, SAID_OPEN),
    listed(CLOSED, CLOSED_DEV, SAID_CLOSED),
    paired[&'static str](FIXED),
);

#[cfg(test)]
mod tests {
    use super::{cardinal, join, word, Out};

    #[test]
    fn basics() {
        for (w, p) in [
            ("casa", "kˈazæ"),
            ("tempo", "tˈeɪmpʊ"),
            ("porta", "pˈɔɾətæ"),
            ("cidade", "sidˈadʒy"),
            ("tia", "tʃˈiæ"),
            ("não", "nˈɐ̃ʊ̃"),
            ("mãe", "mˈɐ̃y"),
            ("ações", "asˈõjs"),
            ("bem", "bˈeɪŋ"),
            ("também", "tɐ̃mbˈeɪŋ"),
            ("falam", "fˈalɐ̃ʊ̃"),
            ("homem", "ˈomeɪŋ"),
            ("jardim", "ʒaɾədʒˈiŋ"),
            ("comum", "komˈũŋ"),
            ("bom", "bˈoŋ"),
            ("filho", "fˈiljʊ"),
            ("banho", "bˈɐ̃ɲʊ"),
            ("carro", "kˈaxʊ"),
            ("rato", "xˈatʊ"),
            ("honra", "ˈoŋxæ"),
            ("mal", "mˈaʊ"),
            ("brasil", "brazˈiʊ"),
            ("sol", "sˈɔw"),
            ("fácil", "fˈasiʊ"),
            ("caixa", "kˈaɪʃæ"),
            ("exame", "ezˈɐ̃my"),
            ("texto", "tˈestʊ"),
            ("táxi", "tˈaksi"),
            ("próximo", "prˈɔsimʊ"),
            ("fixo", "fˈiksʊ"),
            ("chave", "ʃˈavy"),
            ("gente", "ʒˈeɪŋtʃy"),
            ("guerra", "ɡˈɛxæ"),
            ("água", "ˈaɡwæ"),
            ("quase", "kwˈazy"),
            ("quem", "kˈeɪŋ"),
            ("cinquenta", "siŋkwˈeɪŋtæ"),
            ("mesmo", "mˈezmʊ"),
            ("casas", "kˈazæs"),
            ("luz", "lˈus"),
            ("nascer", "nasˈer"),
            ("história", "istˈɔɾjæ"),
            ("dia", "dʒˈiæ"),
            ("sair", "saˈir"),
            ("rainha", "xaˈiɲæ"),
            ("ruim", "xuˈiŋ"),
            ("cuidado", "kuɪdˈadʊ"),
            ("avó", "avˈɔ"),
            ("avô", "avˈo"),
            ("pé", "pˈɛ"),
            ("você", "vosˈe"),
            ("ela", "ˈɛlæ"),
            ("ele", "ˌely"),
            ("coração", "kˌoɾasˈɐ̃ʊ̃"),
            ("comunicação", "kˌomunˌikasˈɐ̃ʊ̃"),
            ("agora", "aɡˈɔɾæ"),
            ("escola", "eskˈɔlæ"),
            ("importante", "ˌimpoɾətˈɐ̃ŋtʃy"),
            ("de", "dʒy"),
            ("os", "ʊs"),
            ("muito", "mwˈiŋtʊ"),
            ("pouco", "pˈowkʊ"),
            ("primeiro", "primˈeɪɾʊ"),
            ("ideia", "idˈɛɪæ"),
            ("pessoa", "pesˈoæ"),
            ("bêbado", "bˈebædʊ"),
            ("órgão", "ˈɔɾəɡɐ̃ʊ̃"),
            ("sobre-humano", "sˈobryumˈɐ̃nʊ"),
            ("novamente", "nˌɔvæmˈeɪŋtʃy"),
            ("provavelmente", "prˌovaveʊmˈeɪŋtʃy"),
            ("seriamente", "sˌɛɾiæmˈeɪŋtʃy"),
            ("máximo", "mˈasimʊ"),
            ("maxilar", "mˌaksilˈar"),
            ("peixe", "pˈeɪʃy"),
            ("auxílio", "aʊsˈiljʊ"),
            ("enxergar", "ˌeɪŋʃeɾəɡˈar"),
            ("internet", "ˌiŋteɾənˈɛtʃi"),
            ("advogado", "ˌadʒivoɡˈadʊ"),
            ("show", "ʃˈow"),
            ("tranquilo", "trɐ̃ŋkwˈilʊ"),
            ("linguiça", "liŋɡwˈisæ"),
            ("quiser", "kizˈɛr"),
            ("número", "nˈũmeɾʊ"),
            ("espanhol", "ˌespɐ̃ɲˈɔw"),
            ("óleo", "ˈɔljʊ"),
            ("tv", "tevˈe"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn sentence_pass() {
        let mut outs: Vec<Out> = ["os", "amigos", "mais", "ou", "menos", "dez", "casas"]
            .iter()
            .map(|w| Out { ph: word(w), punct: String::new(), pause_after: false, src: w.to_string(), cap: false })
            .collect();
        join(&mut outs);
        let got: Vec<&str> = outs.iter().map(|o| o.ph.as_str()).collect();
        assert_eq!(got, ["ʊz", "æmˈiɡʊz", "mˈaɪz", "ow", "mˈenʊz", "dˈɛs", "kˈazæs"]);
    }

    #[test]
    fn numbers() {
        let j = |n| cardinal(n).join(" ");
        assert_eq!(j(21), "vinte e um");
        assert_eq!(j(100), "cem");
        assert_eq!(j(101), "cento e um");
        assert_eq!(j(1000), "mil");
        assert_eq!(j(1001), "mil e um");
        assert_eq!(j(1234), "mil duzentos e trinta e quatro");
        assert_eq!(j(2000), "dois mil");
        assert_eq!(j(1_000_000), "um milhão");
        assert_eq!(j(2_500_000), "dois milhões e quinhentos mil");
        assert_eq!(j(1_000_000_000), "um bilhão");
    }
}
