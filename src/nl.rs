//! Dutch (Standard, Netherlandic) grapheme-to-phoneme, espeak-style notation.
//!
//! Rules only: morphological layering (unstressed prefixes be-/ge-/ver-/…, stressed separable prefixes, -heid/-lijk/-ig/-tie suffixes), syllable openness for
//! vowel length, schwa placement for unstressed `e`, final and cluster devoicing, and a small built-in exception table for frequent loans and irregular words.
//! `nl-int.lex` of the data directory (27,000 words with the main stress of the Instituut voor de Nederlandse Taal) ships with the package; the optional `nl.lex`
//! takes its place when present. The lexicon also drives compound splitting the way `de.rs` does.
//!
//! Notation (espeak `nl`): aː eː oː øː / ɑ ɛ ɔ ɵ ɪ / i y u / ɛɪ œy ʌʊ / ə,
//! w = ʋ, g = ɣ (x when voiceless), stress `ˈ` directly before the vowel.

use crate::memo::{Seed, endings};
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::lexicon::Lexicon;
use crate::stress::Accents;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "komma";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː", "beː", "seː", "deː", "eː", "ɛf", "ɣeː", "haː", "i", "jeː", "kaː", "ɛl", "ɛm", "ɛn", "oː", "peː", "ky", "ɛr", "ɛs",
    "teː", "y", "veː", "ʋeː", "ɪks", "ɛɪ", "zɛt",
]);

const EREN_TSV: &str = include_str!("../data/nl_eren.tsv");

/// Whole-word pronunciations: function words (reduced forms), frequent loans
/// and words the rules get wrong.
const EXC: &[(&str, &str)] = &[
    ("de", "də"), ("eene", "ənə"), ("den", "dən"), ("der", "dɛr"), ("des", "dɛs"), ("het", "ət"), ("een", "ən"), ("één", "ˈeːn"), ("er", "ər"), ("je", "jə"), ("ze", "zə"), ("we", "ʋə"),
    ("me", "mə"), ("te", "tə"), ("ik", "ɪk"), ("en", "ɛn"), ("ge", "ɣə"), ("'t", "ət"), ("'n", "ən"), ("'s", "s"), ("'k", "ək"),
    ("'m", "əm"), ("z'n", "zən"), ("m'n", "mən"), ("d'r", "dər"), ("zo'n", "zoːn"), ("hun", "hɵn"), ("hen", "hɛn"),
    ("mijn", "mɛɪn"), ("zijn", "zɛɪn"), ("zich", "zɪx"), ("ons", "ɔns"), ("niet", "nit"), ("wat", "ʋɑt"), ("dat", "dɑt"),
    ("dit", "dɪt"), ("die", "di"), ("deze", "dˈeːzə"), ("hij", "hɛɪ"), ("zij", "zɛɪ"), ("wij", "ʋɛɪ"), ("jij", "jɛɪ"),
    ("u", "y"), ("uw", "yw"), ("men", "mɛn"), ("van", "vɑn"), ("in", "ɪn"), ("op", "ɔp"), ("om", "ɔm"), ("aan", "aːn"),
    ("uit", "œyt"), ("bij", "bɛɪ"), ("tot", "tɔt"), ("met", "mɛt"), ("of", "ɔf"), ("als", "ɑls"), ("dan", "dɑn"),
    ("is", "ɪs"), ("was", "ʋɑs"), ("zal", "zɑl"), ("kan", "kɑn"), ("heb", "hɛp"), ("ben", "bɛn"), ("bent", "bɛnt"),
    ("al", "ɑl"), ("ook", "oːk"), ("wel", "ʋɛl"), ("maar", "maːr"), ("want", "ʋɑnt"), ("dus", "dɵs"),
    ("toch", "tɔx"), ("nu", "ny"), ("zo", "zoː"), ("ja", "jaː"), ("nee", "neː"), ("hé", "heː"), ("oké", "oːkˈeː"),
    // irregular / loans
    ("bijzonder", "bizˈɔndər"), ("bijzondere", "bizˈɔndərə"), ("bijzonders", "bizˈɔndərs"), ("meteen", "mɛtˈeːn"),
    ("beneden", "bənˈeːdən"), ("bevel", "bəvˈɛl"), ("benzine", "bɛnzˈinə"), ("sandwiches", "sˈɛntʋɪtʃəs"), ("ingrediënt", "ɪnɣreːdiˈɛnt"), ("ingrediënten", "ɪnɣreːdiˈɛntən"), ("genie", "ʒənˈi"), ("villa", "vˈilaː"), ("generaal", "ɣeːnərˈaːl"), ("versie", "vˈɛrzi"),
    ("versies", "vˈɛrzis"), ("baby", "bˈeːbi"), ("inderdaad", "ɪndərdˈaːt"), ("afrika", "ˈaːfrikaː"),
    ("amerika", "ɑmˈeːrikaː"), ("europa", "øːrˈoːpaː"), ("ingenieur", "ɪnʒeːnjˈøːr"), ("internet", "ˈɪntərnɛt"),
    ("computer", "kɔmpjˈutər"), ("computers", "kɔmpjˈutərs"), ("team", "tim"), ("teams", "tims"), ("plannen", "plˈɑnən"), ("manchester", "mˈɛnʧɛstər"), ("magazine", "mɛɡəzˈin"), ("sloerie", "slˈuri"), ("magazines", "mɛɡəzˈins"), ("backpacker", "bˈɛkpɛkər"), ("backpackers", "bˈɛkpɛkərs"), ("manager", "mˈɛnədʒər"),
    ("weekend", "ʋˈikɛnt"), ("online", "ɔnlˈɑin"), ("website", "ʋˈɛpsɑit"), ("websites", "ʋˈɛpsɑits"),
    ("shows", "ʃoːs"), ("design", "dizˈɑɪn"), ("game", "ɡeːm"), ("games", "ɡeːms"), ("email", "ˈimeːl"), ("e-mail", "ˈimeːl"),
    ("mail", "meːl"), ("mails", "meːls"), ("clubs", "klɵps"), ("jazz", "dʒɛs"), ("jeans", "dʒins"),
    ("juice", "dʒus"), ("jungle", "ʤˈɵŋɡəl"), ("journalist", "ʒurnaːlˈɪst"), ("journalisten", "ʒurnaːlˈɪstən"),
    ("journaal", "ʒurnˈaːl"), ("route", "rˈutə"), ("routes", "rˈutəs"), ("retour", "rətˈur"), ("douche", "duʃ"),
    ("douane", "duʋˈaːnə"), ("souvenir", "suvənˈir"), ("coach", "koːtʃ"), ("lunch", "lɵnʃ"), ("match", "mɛtʃ"), ("check", "tʃɛk"),
    ("chat", "tʃɛt"), ("chef", "ʃɛf"), ("chaos", "xˈaːɔs"), ("chemie", "xeːmˈi"), ("chemisch", "xˈeːmis"),
    ("christelijk", "krˈɪstələk"), ("christen", "krˈɪstən"), ("christenen", "krˈɪstənən"), ("cholera", "kˈoːləraː"),
    ("toilet", "tʋaːlˈɛt"), ("detail", "deːtˈɑi"), ("details", "deːtˈɑis"), ("mais", "mɑis"), ("museum", "myzˈeːɵm"),
    ("muziek", "myzˈik"), ("genre", "ʒˈɑnrə"), ("horloge", "hɔrlˈoːʒə"), ("college", "kɔlˈeːʒə"), ("colleges", "kɔlˈeːʒəs"),
    ("regisseur", "reːʒisˈøːr"), ("regie", "reːʒˈi"), ("regime", "reːʒˈim"), ("prestige", "prɛstˈiʒə"), ("logeren", "loːʒˈeːrən"),
    ("energie", "eːnərʒˈi"), ("bagage", "baːɣˈaːʒə"), ("garage", "ɣaːrˈaːʒə"), ("etage", "eːtˈaːʒə"), ("beige", "bɛːʒə"), ("fraîche", "frɛːʃ"), ("crème", "krɛːm"), ("crèmes", "krɛːms"), ("brûlée", "brylˈeː"), ("lingerie", "lɛnʒərˈi"), ("aubergine", "oːbərʒˈinə"), ("aubergines", "oːbərʒˈinəs"), ("enquête", "ɑŋkˈɛːtə"), ("enquêtes", "ɑŋkˈɛːtəs"), ("enquêteur", "ɑŋkɛːtˈøːr"), ("crêpe", "krɛːp"), ("crêpes", "krɛːps"), ("chaise", "ʃɛːz"), ("longue", "lɔŋ"), ("ragout", "raːɣˈu"), ("consommé", "kɔnsɔmˈeː"), ("mayonaise", "maːjoːnˈɛːzə"), ("mayonnaise", "maːjoːnˈɛːzə"), ("creme", "krɛːm"), ("fraiche", "frɛːʃ"), ("croissantje", "krʋɑsˈɑntjə"), ("croissantjes", "krʋɑsˈɑntjəs"), ("champignon", "ʃɑmpinjˈɔn"), ("champignons", "ʃɑmpinjˈɔns"), ("croissant", "krʋɑsˈɑnt"), ("croissants", "krʋɑsˈɑnts"), ("baguette", "baːɣˈɛt"), ("baguettes", "baːɣˈɛts"), ("manege", "maːnˈeːʒə"), ("sergeant", "sɛrʒˈɑnt"), ("sergeants", "sɛrʒˈɑnts"), ("jus", "ʒy"),
    ("rouge", "ruʒ"), ("loge", "lˈoːʒə"), ("rage", "rˈaːʒə"), ("budget", "bɵdʒˈɛt"), ("champagne", "ʃɑmpˈɑnjə"),
    ("cognac", "kɔnjˈɑk"), ("lasagne", "laːzˈɑnjə"), ("signaal", "sɪnjˈaːl"), ("hotel", "hoːtˈɛl"), ("hotels", "hoːtˈɛls"),
    ("model", "moːdˈɛl"), ("modellen", "moːdˈɛlən"), ("kapel", "kaːpˈɛl"), ("expert", "ɛkspˈɛrt"), ("experts", "ɛkspˈɛrts"),
    ("concert", "kɔnsˈɛrt"), ("concerten", "kɔnsˈɛrtən"), ("modern", "moːdˈɛrn"), ("moderne", "moːdˈɛrnə"),
    ("intens", "ɪntˈɛns"), ("mens", "mɛns"), ("mensen", "mˈɛnsən"), ("grens", "ɣrɛns"), ("zeventien", "zˈeːvəntin"),
    ("negentien", "nˈeːɣəntin"), ("zeventig", "zˈeːvəntəx"), ("negentig", "nˈeːɣəntəx"), ("zeventiende", "zˈeːvəntində"),
    ("negentiende", "nˈeːɣəntində"), ("zeventigste", "zˈeːvəntəxstə"), ("negentigste", "nˈeːɣəntəxstə"),
    ("opent", "ˈoːpənt"), ("oefent", "ˈufənt"), ("wapent", "ˈʋaːpənt"), ("ordent", "ˈɔrdənt"), ("tekent", "tˈeːkənt"),
    ("rekent", "rˈeːkənt"), ("betekent", "bətˈeːkənt"), ("zegent", "zˈeːɣənt"), ("regent", "rˈeːɣənt"),
    ("dergelijk", "dˈɛrɣələk"), ("dergelijke", "dˈɛrɣələkə"), ("pensioen", "pɛnʃˈun"), ("station", "staːʃˈɔn"),
    ("stations", "staːʃˈɔns"), ("politie", "poːlˈitsi"), ("kwestie", "kʋˈɛsti"), ("kwesties", "kʋˈɛstis"),
    ("tevreden", "təvrˈeːdən"), ("terecht", "tərˈɛxt"), ("terug", "tərˈɵx"), ("tegelijk", "təɣəlˈɛɪk"),
    ("tegelijkertijd", "təɣəlˈɛɪkərtɛɪt"), ("tegemoet", "təɣəmˈut"), ("tekort", "təkˈɔrt"), ("teveel", "təvˈeːl"),
    ("tevens", "tˈeːvəns"), ("terwijl", "tɛrʋˈɛɪl"),
    ("tehuis", "təhˈœys"), ("tezamen", "təzˈaːmən"), ("tenzij", "tɛnzˈɛɪ"), ("tegenwoordig", "teːɣənʋˈoːrdəx"),
    ("tegenover", "teːɣənˈoːvər"), ("tegenwoordige", "teːɣənʋˈoːrdəɣə"), ("telefoon", "teːləfˈoːn"),
    ("telefoons", "teːləfˈoːns"), ("februari", "fˌeːbryˈaːri"), ("januari", "jˌɑnyˈaːri"), ("atlas", "ˈɑtlɑs"),
    ("atleet", "ɑtlˈeːt"), ("atleten", "ɑtlˈeːtən"), ("cadeau", "kaːdˈoː"), ("cadeaus", "kaːdˈoːs"), ("bureau", "byrˈoː"),
    ("niveau", "nivˈoː"), ("niveaus", "nivˈoːs"), ("restaurant", "rɛstoːrˈɑnt"), ("restaurants", "rɛstoːrˈɑnts"),
    ("tunnel", "tˈɵnəl"), ("label", "lˈeːbəl"), ("appel", "ˈɑpəl"), ("appels", "ˈɑpəls"), ("kasteel", "kɑstˈeːl"),
    ("yoghurt", "jˈɔxɵrt"), ("pyjama", "pijˈaːmaː"), ("pizza", "pˈitsaː"), ("taxi", "tˈɑksi"),
    ("tank", "tɛŋk"), ("racket", "rˈɛkət"), ("basket", "bˈɑskət"), ("ticket", "tˈɪkət"),
    ("tickets", "tˈɪkəts"), ("cent", "sɛnt"), ("centen", "sˈɛntən"), ("euro", "ˈøːroː"), ("euro's", "ˈøːroːs"),
    ("dollar", "dˈɔlɑr"), ("dollars", "dˈɔlɑrs"), ("procent", "proːsˈɛnt"), ("miljoen", "mɪljˈun"), ("miljard", "mɪljˈɑrt"),
    ("miljoenen", "mɪljˈunən"), ("miljarden", "mɪljˈɑrdən"), ("biljoen", "bɪljˈun"), ("triljoen", "trɪljˈun"),
    ("elf", "ɛlf"), ("twaalf", "tʋaːlf"), ("dertien", "dˈɛrtin"), ("veertien", "vˈeːrtin"), ("dertig", "dˈɛrtəx"),
    ("veertig", "vˈeːrtəx"), ("tachtig", "tˈɑxtəx"), ("honderd", "hˈɔndərt"), ("duizend", "dˈœyzənt"), ("nul", "nɵl"),
    ("komma", "kˈɔmaː"), ("plus", "plɵs"), ("min", "mɪn"), ("apenstaartje", "ˈaːpənstaːrtjə"), ("graden", "ɣrˈaːdən"),
    ("pond", "pɔnt"), ("iemand", "ˈimɑnt"), ("niemand", "nˈimɑnt"), ("jullie", "jˈɵli"), ("misschien", "mɪsxˈin"),
    ("wereld", "ʋˈeːrəlt"), ("werelden", "ʋˈeːrəldən"), ("video", "vˈidijoː"), ("video's", "vˈidijoːs"),
    ("radio", "rˈaːdijoː"), ("piano", "pijˈaːnoː"), ("idee", "idˈeː"), ("ideeën", "idˈeːən"), ("bioscoop", "bijɔskˈoːp"),
    ("opera", "ˈoːpəraː"), ("camera's", "kˈaːməraːs"), ("kalender", "kaːlˈɛndər"),
    ("menu", "mənˈy"), ("menu's", "mənˈys"), ("mango", "mˈɑŋɡoː"), ("tango", "tˈɑŋɡoː"), ("engels", "ˈɛŋəls"),
    ("engelse", "ˈɛŋəlsə"), ("engeland", "ˈɛŋəlɑnt"), ("ritme", "rˈɪtmə"), ("thuis", "tœys"), ("thans", "tɑns"),
    ("ochtend", "ˈɔxtənt"), ("avond", "ˈaːvɔnt"), ("avonds", "ˈaːvɔnts"), ("avonden", "ˈaːvɔndən"), ("maand", "maːnt"),
    ("maanden", "mˈaːndən"), ("vriend", "vrint"), ("vrienden", "vrˈindən"), ("vriendin", "vrindˈɪn"), ("duidelijk", "dˈœydələk"),
    ("eindelijk", "ˈɛɪndələk"), ("gelijk", "ɣəlˈɛɪk"), ("ongelijk", "ɔnɣəlˈɛɪk"), ("vergelijken", "vərɣəlˈɛɪkən"),
    ("vergelijking", "vərɣəlˈɛɪkɪŋ"), ("vergelijkbaar", "vərɣəlˈɛɪkbaːr"), ("soortgelijke", "sˈoːrtxəlɛɪkə"),
    ("lelijk", "lˈeːlək"), ("huwelijk", "hˈyʋələk"), ("vrolijk", "vrˈoːlək"), ("mogelijk", "mˈoːɣələk"),
    ("vijftien", "vˈɛɪftin"), ("zestien", "zˈɛstin"), ("achttien", "ˈɑxtin"), ("achtste", "ˈɑxstə"), ("eerste", "ˈeːrstə"),
    ("derde", "dˈɛrdə"), ("elfde", "ˈɛlvdə"), ("twaalfde", "tʋˈaːlvdə"), ("honderdste", "hˈɔndərtstə"),
    ("duizendste", "dˈœyzəntstə"), ("ooit", "oːit"), ("nooit", "noːit"), ("wie", "ʋi"), ("hoe", "hu"), ("toen", "tun"),
    ("doen", "dun"), ("moet", "mut"), ("goed", "ɣut"), ("water", "ʋˈaːtər"), ("land", "lɑnt"), ("hand", "hɑnt"),
    ("kind", "kɪnt"), ("mond", "mɔnt"), ("hond", "hɔnt"), ("bed", "bɛt"), ("web", "ʋˈɛp"), ("heeft", "heːft"),
    ("wordt", "ʋɔrt"), ("werd", "ʋɛrt"), ("had", "hɑt"), ("zei", "zɛɪ"), ("ga", "ɣaː"), ("sta", "staː"), ("sla", "slaː"),
    ("na", "naː"), ("zie", "zi"), ("doe", "du"), ("mee", "meː"), ("toe", "tu"), ("daar", "daːr"), ("waar", "ʋaːr"),
    ("hier", "hir"), ("vóór", "voːr"), ("voor", "voːr"), ("door", "doːr"), ("naar", "naːr"), ("over", "ˈoːvər"),
    ("onder", "ˈɔndər"), ("zonder", "zˈɔndər"), ("tegen", "tˈeːɣən"), ("tussen", "tˈɵsən"), ("achter", "ˈɑxtər"),
    ("sinds", "sɪnts"), ("tijdens", "tˈɛɪdəns"), ("wegens", "ʋˈeːɣəns"), ("volgens", "vˈɔlɣəns"), ("ondanks", "ɔndˈɑŋks"),
    ("behalve", "bəhˈɑlvə"), ("nadat", "naːdˈɑt"), ("omdat", "ɔmdˈɑt"), ("voordat", "voːrdˈɑt"), ("zodat", "zoːdˈɑt"),
    ("hoewel", "huʋˈɛl"), ("zoals", "zoːˈɑls"), ("alsof", "ɑlsˈɔf"), ("echter", "ˈɛxtər"), ("immers", "ˈɪmərs"),
    ("ergens", "ˈɛrɣəns"), ("nergens", "nˈɛrɣəns"), ("overal", "oːvərˈɑl"), ("altijd", "ˈɑltɛɪt"), ("vaak", "vaːk"),
    ("sommige", "sˈɔməɣə"), ("enige", "ˈeːnəɣə"), ("enigszins", "ˈeːnəxsɪns"), ("weinig", "ʋˈɛɪnəx"), ("weinige", "ʋˈɛɪnəɣə"),
    ("koningin", "koːnɪŋˈɪn"), ("koninklijk", "kˈoːnɪŋklək"), ("koninklijke", "kˈoːnɪŋkləkə"), ("koninkrijk", "kˈoːnɪŋkrɛɪk"),
    ("cijfer", "sˈɛɪfər"), ("cijfers", "sˈɛɪfərs"), ("asociaal", "aːsoːʃˈaːl"), ("ratio", "rˈaːtsijoː"), ("patio", "pˈaːtijoː"),
    ("regio", "rˈeːɣijoː"), ("regio's", "rˈeːɣijoːs"), ("vooral", "voːrˈɑl"), ("vooraf", "voːrˈɑf"), ("alleen", "ɑlˈeːn"),
    ("elkaar", "ɛlkˈaːr"), ("mekaar", "məkˈaːr"), ("sowieso", "zoːʋizˈoː"), ("überhaupt", "ybərhˈʌʊpt"),
    ("nederland", "nˈeːdərlɑnt"), ("nederlands", "nˈeːdərlɑnts"), ("nederlandse", "nˈeːdərlɑntsə"), ("amsterdam", "ɑmstərdˈɑm"),
    ("rotterdam", "rɔtərdˈɑm"), ("utrecht", "ˈytrɛxt"), ("belgië", "bˈɛlɣijə"), ("belgisch", "bˈɛlɣis"), ("belgische", "bˈɛlɣisə"),
    ("vlaanderen", "vlˈaːndərən"), ("vlaams", "vlaːms"), ("brussel", "brˈɵsəl"), ("limburg", "lˈɪmbɵrx"),
    ("duitsland", "dˈœytslɑnt"), ("duits", "dœyts"), ("frankrijk", "frˈɑŋkrɛɪk"), ("frans", "frɑns"), ("italië", "itˈaːlijə"),
    ("spanje", "spˈɑnjə"), ("china", "ʃˈinaː"), ("chinees", "ʃinˈeːs"), ("chinese", "ʃinˈeːsə"), ("rusland", "rˈɵslɑnt"),
    ("turkije", "tɵrkˈɛɪə"), ("engel", "ˈɛŋəl"), ("engelen", "ˈɛŋələn"), ("honger", "hˈɔŋər"), ("vinger", "vˈɪŋər"),
    ("vingers", "vˈɪŋərs"), ("jongen", "jˈɔŋən"), ("jongens", "jˈɔŋəns"), ("zingen", "zˈɪŋən"), ("lezen", "lˈeːzən"),
    ("tv", "teːvˈeː"), ("pc", "peːsˈeː"), ("ok", "oːkˈeː"), ("oh", "oː"), ("ah", "aː"), ("eh", "ɛ"), ("hm", "hm"),
    ("thee", "tˈeː"), ("theater", "teːˈaːtər"), ("theorie", "teːoːrˈi"), ("thema", "tˈeːmaː"), ("methode", "meːtˈoːdə"),
    ("katholiek", "kɑtoːlˈik"), ("katholieke", "kɑtoːlˈikə"), ("bibliotheek", "bibliˌoːtˈeːk"), ("apotheek", "aːpoːtˈeːk"),
    ("sympathiek", "sɪmpaːtˈik"), ("atheïst", "aːteːˈɪst"), ("interview", "ˈɪntərvjuː"), ("interviews", "ˈɪntərvjuːs"),
    ("unie", "ˈyni"), ("universiteit", "ˌynivɛrzitˈɛɪt"), ("universiteiten", "ˌynivɛrzitˈɛɪtən"), ("minister", "minˈɪstər"),
    ("ministers", "minˈɪstərs"), ("minuut", "minˈyt"), ("minuten", "minˈytən"), ("bank", "bˈɑŋk"), ("banken", "bˈɑŋkən"),
    ("film", "fɪlm"), ("films", "fɪlms"), ("foto", "fˈoːtoː"), ("foto's", "fˈoːtoːs"), ("auto", "ˈʌʊtoː"), ("auto's", "ˈʌʊtoːs"),
    ("tweede", "tʋˈeːdə"), ("goede", "ɣˈudə"), ("eigen", "ˈɛɪɣən"), ("eigenlijk", "ˈɛɪɣənlək"), ("natuurlijk", "naːtˈyrlək"),
    ("bezig", "bˈeːzəx"), ("lijk", "lɛɪk"), ("lijken", "lˈɛɪkən"), ("lijkt", "lɛɪkt"), ("bevelen", "bəvˈeːlən"),
    ("nadelen", "nˈaːdeːlən"), ("oordelen", "ˈoːrdeːlən"), ("kastelen", "kɑstˈeːlən"), ("kamelen", "kaːmˈeːlən"),
    ("tafereel", "taːfərˈeːl"), ("reclame", "rəklˈaːmə"), ("probleem", "proːblˈeːm"), ("problemen", "proːblˈeːmən"),
    ("systemen", "sistˈeːmən"), ("item", "ˈɑitəm"), ("items", "ˈɑitəms"), ("sorry", "sˈɔri"),
    ("hobby", "hˈɔbi"), ("party", "pˈɑrti"), ("hockey", "hˈɔki"), ("baby'tje", "bˈeːbitjə"),
    ("gym", "ɣɪm"), ("goal", "ɡoːl"), ("goals", "ɡoːls"), ("playstation", "plˈeːsteːʃən"),
    ("gratis", "ɣrˈaːtɪs"), ("crisis", "krˈizɪs"), ("basis", "bˈaːzɪs"), ("praktijk", "prɑktˈɛɪk"), ("mozaïek", "moːzaːˈik"),
    ("huis", "hˈœys"), ("huizen", "hˈœyzən"), ("ieder", "ˈidər"), ("iedere", "ˈidərə"), ("iedereen", "ˌidərˈeːn"),
    ("elkaars", "ɛlkˈaːrs"), ("iets", "its"), ("niets", "nits"), ("niks", "nɪks"), ("even", "ˈeːvən"), ("eventjes", "ˈeːvəntjəs"),
    ("alles", "ˈɑləs"), ("tenminste", "tɛnmˈɪnstə"), ("intussen", "ɪntˈɵsən"), ("inmiddels", "ɪnmˈɪdəls"),
    ("uiteraard", "œytərˈaːrt"), ("vanzelf", "vɑnzˈɛlf"), ("vanmiddag", "vɑnmˈɪdɑx"), ("vanavond", "vɑnˈaːvɔnt"),
    ("vanmorgen", "vɑnmˈɔrɣən"), ("vandaag", "vɑndˈaːx"), ("vannacht", "vɑnˈɑxt"), ("vanwege", "vɑnʋˈeːɣə"),
    ("vanuit", "vɑnˈœyt"), ("vandaar", "vɑndˈaːr"), ("nabij", "naːbˈɛɪ"), ("voorbij", "voːrbˈɛɪ"), ("dichtbij", "dɪxtbˈɛɪ"),
    ("bijna", "bˈɛɪnaː"), ("bijvoorbeeld", "bɛɪvˈoːrbeːlt"), ("tenslotte", "tɛnslˈɔtə"), ("eerst", "eːrst"),
    ("eens", "eːns"), ("meest", "meːst"), ("meeste", "mˈeːstə"), ("meestal", "mˈeːstɑl"), ("liever", "lˈivər"),
    ("liefst", "lifst"), ("vrouw", "vrʌʊ"), ("vrouwen", "vrˈʌʊən"), ("man", "mˈɑn"), ("mannen", "mˈɑnən"), ("hoor", "hoːr"),
    ("leuk", "løːk"), ("leuke", "lˈøːkə"), ("oei", "ui"), ("au", "ʌʊ"), ("zeg", "zɛx"), ("zegt", "zˈɛxt"), ("lag", "lɑx"),
    ("dag", "dˈɑx"), ("weg", "ʋɛx"), ("nog", "nɔx"), ("og", "ɔx"), ("erg", "ɛrx"), ("mag", "mɑx"),
    ("wraak", "vraːk"), ("berlijn", "bɛrlˈɛɪn"), ("wellicht", "ʋɛlˈɪxt"), ("zetmeel", "zˈɛtmeːl"), ("koffie", "kˈɔfi"), ("roosendaal", "roːzəndˈaːl"), ("veenendaal", "veːnəndˈaːl"), ("oldenzaal", "ɔldənzˈaːl"), ("studie", "stˈydi"), ("kolonie", "koːlˈoːni"), ("optie", "ˈɔpsi"), ("ministerie", "minɪstˈeːri"), ("wreed", "vrˈeːt"), ("wrijven", "vrˈɛɪvən"), ("wringen", "vrˈɪŋən"), ("sjaal", "ʃaːl"),
    ("sjabloon", "ʃaːblˈoːn"), ("tjonge", "tʃˈɔŋə"), ("tsjechië", "tʃˈɛxijə"), ("tsjechisch", "tʃˈɛxis"),
    ("zee", "zeː"), ("zeeën", "zˈeːən"), ("twee", "tʋeː"), ("drie", "dri"), ("vier", "vir"), ("vijf", "vɛɪf"), ("zes", "zɛs"),
    ("zeven", "zˈeːvən"), ("acht", "ɑxt"), ("negen", "nˈeːɣən"), ("tien", "tin"), ("twintig", "tʋˈɪntəx"),
    ("vijftig", "vˈɛɪftəx"), ("zestig", "zˈɛstəx"), ("sex", "sɛks"), ("seks", "sɛks"), ("sexy", "sˈɛksi"), ("x", "ɪks"),
    ("ex", "ɛks"), ("extra", "ˈɛkstraː"), ("examen", "ɛksˈaːmən"), ("examens", "ɛksˈaːməns"), ("exact", "ɛksˈɑkt"),
    ("jou", "jʌʊ"), ("jouw", "jʌʊ"), ("nou", "nʌʊ"), ("zou", "zʌʊ"), ("zouden", "zˈʌʊdən"), ("oud", "ˈʌʊt"), ("oude", "ˈʌʊdə"),
    ("ouder", "ˈʌʊdər"), ("ouders", "ˈʌʊdərs"), ("goud", "ɣʌʊt"), ("koud", "kʌʊt"), ("hout", "hʌʊt"), ("fout", "fʌʊt"),
    ("blauw", "blˈʌʊ"), ("vrouwtje", "vrˈʌʊtjə"), ("bouw", "bʌʊ"), ("bouwen", "bˈʌʊən"), ("trouwen", "trˈʌʊən"),
    ("dezelfde", "dəzˈɛlfdə"), ("hetzelfde", "hətzˈɛlfdə"), ("diezelfde", "dizˈɛlfdə"), ("datzelfde", "dɑtzˈɛlfdə"), ("zelfde", "zˈɛlfdə"),
    ("mezelf", "məzˈɛlf"), ("jezelf", "jəzˈɛlf"), ("onszelf", "ɔnszˈɛlf"), ("uzelf", "yzˈɛlf"), ("hemzelf", "hɛmzˈɛlf"), ("haarzelf", "haːrzˈɛlf"),
    ("henzelf", "hɛnzˈɛlf"), ("mijnheer", "mənˈeːr"), ("meneer", "mənˈeːr"), ("mevrouw", "məvrˈʌʊ"), ("weleens", "ʋɛlˈeːns"), ("weliswaar", "ʋɛlɪsʋˈaːr"),
    ("namelijk", "nˈaːmələk"), ("nameloos", "nˈaːməloːs"), ("plezier", "pləzˈir"), ("plezierig", "pləzˈirəx"), ("chip", "tʃɪp"), ("chips", "ʃɪps"),
    ("checken", "tʃˈɛkən"), ("chill", "tʃɪl"), ("chillen", "tʃˈɪlən"), ("serieus", "seːriˈøːs"), ("serieuze", "seːriˈøːzə"),
    ("oke", "oːkˈeː"), ("collega", "kɔlˈeːɣaː"), ("collega's", "kɔlˈeːɣaːs"), ("precies", "prəsˈis"), ("april", "ɑprˈɪl"), ("categorie", "kɑtəɣoːrˈi"), ("categorieën", "kaːtəɣoːrˈiən"),
    ("record", "rˈɛkɔrt"), ("records", "rˈɛkɔrts"), ("stage", "stˈaːʒə"), ("stages", "stˈaːʒəs"), ("nogal", "nɔɣˈɑl"),
    ("zoiets", "zoːˈits"), ("luxe", "lˈyksə"), ("luxueus", "lyksyˈøːs"), ("concurrent", "kɔŋkyrˈɛnt"), ("concurrentie", "kɔŋkyrˈɛnsi"),
    ("concurrenten", "kɔŋkyrˈɛntən"), ("drugs", "drɵks"), ("milieu", "mɪljˈøː"), ("origineel", "oːriʒinˈeːl"), ("originele", "oːriʒinˈeːlə"),
    ("enthousiast", "ɛntuzijˈɑst"), ("enthousiaste", "ɛntuzijˈɑstə"), ("enthousiasme", "ɛntuzijˈɑsmə"), ("gouverneur", "ɣuvərnˈøːr"),
    ("boulevard", "buləvˈaːr"), ("coupon", "kupˈɔn"), ("bouillon", "bujˈɔn"), ("goulash", "ɣˈulɑʃ"), ("limousine", "limuzˈinə"),
    ("mousse", "mus"), ("routine", "rutˈinə"), ("courant", "kurˈɑnt"), ("courgette", "kurʒˈɛtə"), ("troubadour", "trubaːdˈur"),
    ("souper", "supˈeː"), ("toernooi", "turnˈoːi"), ("coupe", "kup"), ("couvert", "kuvˈɛːr"), ("bourgeois", "burʒʋˈaː"),
    ("amoureus", "ɑmurˈøːs"), ("touché", "tuʃˈeː"), ("roulette", "rulˈɛtə"), ("silhouet", "silʋˈɛt"), ("jaloers", "jaːlˈurs"),
    // English loans
    ("site", "sɑit"), ("sites", "sɑits"), ("update", "ˈɵpdeːt"), ("updates", "ˈɵpdeːts"), ("facebook", "fˈeːsbuk"),
    ("google", "ɣˈuɣəl"), ("twitter", "tʋˈɪtər"), ("youtube", "jˈutjub"), ("cool", "kul"), ("tweet", "tʋit"), ("tweets", "tʋits"),
    ("feedback", "fˈidbɛk"), ("finish", "fˈɪnɪʃ"), ("cash", "kɛʃ"), ("crash", "krɛʃ"), ("sushi", "sˈuʃi"), ("download", "dˈɑunloːt"),
    ("downloads", "dˈɑunloːts"), ("downloaden", "dˈɑunloːdən"), ("app", "ɛp"), ("apps", "ɛps"), ("plastic", "plˈɛstɪk"),
    ("webcam", "ʋˈɛpkɛm"), ("chatten", "tʃˈɛtən"), ("race", "reːs"), ("races", "rˈeːsəs"), ("date", "deːt"), ("dates", "deːts"),
    ("timing", "tˈɑimɪŋ"), ("privacy", "prˈɑivəsi"), ("fulltime", "fˈultɑim"), ("parttime", "pˈɑrttɑim"), ("performance", "pərfˈoːrməns"),
    ("relaxed", "rilˈɛkst"), ("relaxen", "rilˈɛksən"), ("volleybal", "vˈɔlibɑl"), ("community", "kɔmjˈunɪti"), ("living", "lˈɪvɪŋ"),
    ("journalistiek", "ʒurnaːlɪstˈik"), ("journaliste", "ʒurnaːlˈɪstə"), ("jam", "ʃɛm"), ("deal", "dil"), ("deals", "dils"),
    ("marketing", "mˈɑrkətɪŋ"), ("meeting", "mˈitɪŋ"), ("meetings", "mˈitɪŋs"), ("business", "bˈɪsnɪs"), ("service", "sˈɵrvɪs"),
    ("hardware", "hˈɑrtʋɛːr"), ("software", "sˈɔftʋɛːr"), ("image", "ˈɪmɪdʒ"), ("trend", "trɛnt"), ("trends", "trɛnts"),
    ("fan", "fɛn"), ("fans", "fɛns"), ("camping", "kˈɛmpɪŋ"), ("caravan", "kˈɛrəvɛn"), ("printer", "prˈɪntər"), ("laptop", "lˈɛptɔp"),
    ("smartphone", "smˈɑrtfoːn"), ("mobiel", "moːbˈil"), ("mobiele", "moːbˈilə"), ("blog", "blɔx"), ("blogs", "blɔxs"), ("podcast", "pˈɔtkɑst"),
    ("playlist", "plˈeːlɪst"), ("dance", "dɛns"), ("house", "hɑus"), ("party's", "pˈɑːrtis"), ("show", "ʃoː"), ("shoppen", "ʃˈɔpən"),
    ("shop", "ʃɔp"), ("shops", "ʃɔps"), ("fashion", "fˈɛʃən"), ("outfit", "ˈɑutfɪt"), ("sneakers", "snˈikərs"), ("cake", "keːk"),
    ("cocktail", "kˈɔkteːl"), ("cocktails", "kˈɔkteːls"), ("fastfood", "fˈɑstfut"), ("burger", "bˈɵrɣər"), ("sandwich", "sˈɛntʋɪtʃ"),
    ("brunch", "brɵnʃ"), ("trip", "trɪp"), ("creditcard", "krˈɛdɪtkɑrt"), ("job", "dʒɔp"), ("jobs", "dʒɔps"), ("freelance", "frˈilɑns"),
    ("freelancer", "frˈilɑnsər"), ("fitness", "fˈɪtnɛs"), ("workout", "ʋˈɵrkɑut"), ("yoga", "jˈoːɣaː"), ("score", "skˈoːrə"), ("scores", "skˈoːrəs"),
    ("finale", "finˈaːlə"), ("box", "bɔks"), ("display", "dɪsplˈeː"), ("gamer", "ɡˈeːmər"), ("gamers", "ɡˈeːmərs"), ("level", "lˈɛvəl"),
    ("levels", "lˈɛvəls"), ("upgrade", "ˈɵpɡreːt"), ("upload", "ˈɵploːt"), ("uploaden", "ˈɵploːdən"), ("file", "fɑil"), ("files", "fɑils"),
    ("folder", "fˈɔldər"), ("desktop", "dˈɛsktɔp"), ("browser", "brˈɑuzər"), ("link", "lɪŋk"), ("links", "lɪŋks"), ("offline", "ɔflˈɑin"),
    ("posts", "poːsts"), ("like", "lɑik"), ("likes", "lɑiks"), ("followers", "fˈɔloːʋərs"), ("account", "ɑkˈɑunt"),
    ("accounts", "ɑkˈɑunts"), ("password", "pˈɑsʋɵrt"), ("login", "lˈɔɣɪn"), ("user", "jˈuzər"), ("users", "jˈuzərs"), ("cookie", "kˈuki"),
    ("cookies", "kˈukis"), ("spam", "spɛm"), ("hacker", "hˈɛkər"), ("hackers", "hˈɛkərs"), ("hack", "hɛk"), ("virus", "vˈirɵs"),
    ("backup", "bˈɛkɵp"), ("server", "sˈɵrvər"), ("servers", "sˈɵrvərs"), ("cloud", "klɑut"), ("data", "dˈaːtaː"), ("bug", "bɵx"),
    ("bugs", "bɵxs"), ("reset", "risˈɛt"), ("install", "ɪnstˈɔl"), ("mode", "mˈoːdə"), ("event", "ivˈɛnt"),
    ("events", "ivˈɛnts"), ("ranking", "rˈɛŋkɪŋ"), ("single", "sˈɪŋɡəl"), ("singles", "sˈɪŋɡəls"), ("beach", "bitʃ"), ("club", "klɵp"),
    ("pub", "pɵp"), ("drinks", "drɪŋks"), ("boys", "bɔis"), ("girls", "ɡɵrls"), ("baby's", "bˈeːbis"), ("teddy", "tˈɛdi"), ("teddybeer", "tˈɛdibeːr"),
    ("hobby's", "hˈɔbis"), ("comedy", "kˈɔmədi"), ("thriller", "trˈɪlər"), ("tv-serie", "teːvˈeː sˈeːri"), ("serie", "sˈeːri"), ("series", "sˈeːris"),
    ("exemplaar", "ɛksɛmplˈaːr"), ("exemplaren", "ɛksɛmplˈaːrən"), ("liefde", "lˈifdə"), ("liefdes", "lˈifdəs"), ("geliefde", "ɣəlˈifdə"),
    ("geliefden", "ɣəlˈifdən"), ("verenigd", "vərˈeːnəxt"), ("verenigde", "vərˈeːnɪɣdə"), ("mama", "mˈɑmaː"), ("papa", "pˈɑpaː"), ("advocaat", "ɑdvoːkˈaːt"), ("advocaten", "ɑdvoːkˈaːtən"),
    ("antwerpen", "ˈɑntʋɛrpən"), ("antwerps", "ˈɑntʋɛrps"), ("premier", "prəmjˈeː"), ("diegene", "diɣˈeːnə"),
    ("datgene", "dɑtxˈeːnə"), ("hetgeen", "hətxˈeːn"), ("alsjeblieft", "ɑlsjəblˈift"), ("alstublieft", "ɑlstyblˈift"), ("machine", "mɑʃˈinə"),
    ("machines", "mɑʃˈinəs"), ("wasmachine", "ʋˈɑsmɑʃinə"), ("zoekmachine", "zˈukmaːʃˌinə"), ("haarlem", "hˈaːrlɛm"), ("arnhem", "ˈɑrnɛm"),
    ("recept", "rəsˈɛpt"), ("recepten", "rəsˈɛptən"), ("seconde", "səkˈɔndə"), ("seconden", "səkˈɔndən"), ("medaille", "meːdˈɑjə"),
    ("medailles", "meːdˈɑjəs"), ("diner", "dinˈeː"), ("thailand", "tˈɑilɑnt"), ("hoogleraar", "hoːxlˈeːraːr"), ("weigeren", "ʋˈɛɪɣərən"),
    ("weigert", "ʋˈɛɪɣərt"), ("weigerde", "ʋˈɛɪɣərdə"), ("geweigerd", "ɣəʋˈɛɪɣərt"), ("hersenen", "hˈɛrsənən"), ("hersens", "hˈɛrsəns"),
    ("high", "hɑi"), ("down", "dɑun"), ("wow", "ʋɑu"), ("live", "lɑif"), ("my", "mɑi"), ("shirt", "ʃɵrt"), ("shirts", "ʃɵrts"),
    ("nationaal", "naːʃoːnˈaːl"), ("nationale", "naːʃoːnˈaːlə"), ("natie", "nˈaːtsi"), ("naties", "nˈaːtsis"), ("ai", "ɑi"),
    ("waardering", "ʋaːrdˈeːrɪŋ"), ("waarderen", "ʋaːrdˈeːrən"), ("gewaardeerd", "ɣəʋaːrdˈeːrt"), ("desondanks", "dɛsɔndˈɑŋks"),
    ("schiphol", "sxˈɪphɔl"), ("uitgeverij", "œytxeːvərˈɛɪ"), ("beoordeling", "bəˈoːrdeːlɪŋ"), ("beoordelen", "bəˈoːrdeːlən"),
    ("tabel", "taːbˈɛl"), ("tabellen", "taːbˈɛlən"), ("première", "prəmjˈɛːrə"), ("speech", "spitʃ"), ("douchen", "dˈuʃən"),
    ("bridge", "brɪdʒ"), ("circuit", "sɪrkʋˈi"), ("musical", "mjˈuzikəl"), ("producer", "proːdjˈusər"), ("academie", "aːkaːdˈeːmi"),
    ("strategie", "straːteːɣˈi"), ("horeca", "hˈoːreːkaː"), ("arena", "aːrˈeːnaː"), ("federatie", "feːdeːrˈaːtsi"),
    ("herinneren", "hɛrˈɪnərən"), ("herinnering", "hɛrˈɪnərɪŋ"), ("herinneringen", "hɛrˈɪnərɪŋən"), ("herinnerd", "hɛrˈɪnərt"),
    ("herinnert", "hɛrˈɪnərt"), ("herinnerde", "hɛrˈɪnərdə"),
    ("intelligent", "ɪntəliɣˈɛnt"), ("intelligente", "ɪntəliɣˈɛntə"), ("intelligentie", "ɪntɛliɣˈɛnsi"), ("ademen", "ˈaːdəmən"),
    ("tour", "tur"), ("tours", "turs"), ("flat", "flɛt"), ("flats", "flɛts"), ("tram", "trɛm"), ("trams", "trɛms"),
    ("truck", "trɵk"), ("trucks", "trɵks"), ("jeep", "dʒip"), ("scooter", "skˈutər"), ("scooters", "skˈutərs"), ("camera", "kˈaːməraː"),
    ("zover", "zoːvˈɛr"), ("verdere", "vˈɛrdərə"), ("verderop", "vɛrdərˈɔp"), ("uiterlijk", "ˈœytərlək"), ("uiterlijke", "ˈœytərləkə"),
    ("uiterst", "ˈœytərst"), ("uiterste", "ˈœytərstə"), ("althans", "ɑltˈɑns"), ("drenthe", "drˈɛntə"), ("esther", "ˈɛstər"),
    ("logisch", "lˈoːɣis"), ("logische", "lˈoːɣisə"), ("cover", "kˈɔvər"), ("special", "spˈɛʃɑl"), ("initiatief", "inisjaːtˈif"),
    ("initiatieven", "inisjaːtˈivən"), ("initiatiefnemer", "inisjaːtˈifneːmər"), ("initieel", "iniʃˈeːl"), ("regering", "rəɣˈeːrɪŋ"),
    ("regeringen", "rəɣˈeːrɪŋən"), ("regeren", "rəɣˈeːrən"), ("religie", "rəlˈiɣi"), ("religies", "rəlˈiɣis"), ("reserve", "rəzˈɛrvə"),
    ("agenda", "aːɣˈɛndaː"), ("tantes", "tˈɑntəs"), ("vertel", "vərtˈɛl"), ("degene", "dəɣˈeːnə"), ("degenen", "dəɣˈeːnən"), ("chauffeur", "ʃoːfˈøːr"), ("jury", "ʒˈyri"), ("dankjewel", "dɑŋkjəʋˈɛl"),
    ("teleurgesteld", "təlˈøːrɣəstɛlt"), ("teleurgestelde", "təlˈøːrɣəstɛldə"), ("teleurstelling", "təlˈøːrstɛlɪŋ"), ("teleurstellen", "təlˈøːrstɛlən"), ("teleurstellend", "təløːrstˈɛlənt"), ("assistent", "ɑsistˈɛnt"), ("assistente", "ɑsistˈɛntə"), ("systeem", "sistˈeːm"), ("zichzelf", "zɪxzˈɛlf"),
    ("nieuw", "nˈiw"), ("nieuws", "niws"), ("eeuw", "eːw"), ("eeuwen", "ˈeːwən"), ("leeuw", "lˈeːw"),
    ("sneeuw", "sneːw"), ("schuw", "sxyw"), ("ruw", "ryw"), ("duw", "dyw"), ("zwaluw", "zʋˈaːlyw"), ("kieuw", "kiw"),
    // loans and names of the frequency list
    ("creditcards", "krˈɛdɪtkɑrts"), ("abnormaal", "ɑbnɔrmˈaːl"), ("scan", "skˈɛn"), ("scans", "skˈɛns"), ("scannen", "skˈɛnən"), ("liken", "lˈɑikən"),
    ("hiphop", "hˈɪphɔp"), ("lafaard", "lˈɑfaːrt"), ("lafaards", "lˈɑfaːrts"), ("monique", "moːnˈik"), ("bowlen", "bˈoːlən"), ("undercover", "ˌɑndərkˈɑvər"),
    ("gadget", "ɡˈɛʤət"), ("gadgets", "ɡˈɛʤəts"), ("system", "sˈɪstəm"), ("patrick", "pˈɑtrɪk"), ("madrid", "mɑdrˈɪt"), ("boeddhisme", "budˈɪsmə"),
    ("boeddhist", "budˈɪst"), ("mountainbike", "mˈʌʊntənbˌɑik"), ("mountainbiken", "mˈʌʊntənbˌɑikən"), ("stream", "strˈim"), ("streams", "strˈims"), ("streamen", "strˈimən"),
    ("brochure", "broːʃˈyrə"), ("brochures", "broːʃˈyrəs"), ("deadline", "dˈɛdlɑin"), ("deadlines", "dˈɛdlɑins"), ("onlogisch", "ɔnlˈoːɣis"), ("tevergeefs", "təvərɣˈeːfs"),
    ("tevergeefse", "təvərɣˈeːfsə"), ("presidentiële", "preːzidɛnʃˈeːlə"), ("texel", "tˈɛsəl"), ("hannah", "hˈɑnaː"), ("sarah", "sˈaːraː"), ("simpele", "sˈɪmpələ"),
    ("ramadan", "rˈaːmaːdɑn"), ("feyenoord", "fˈɛɪənoːrt"), ("migraine", "miɣrˈɛːnə"), ("curaçao", "kyraːsˈʌʊ"), ("depot", "deːpˈoː"), ("depots", "deːpˈoːs"),
    ("transgender", "trɑnsʤˈɛndər"), ("transgenders", "trɑnsʤˈɛndərs"), ("michel", "miʃˈɛl"), ("roberto", "roːbˈɛrtoː"), ("alberto", "ɑlbˈɛrtoː"), ("elena", "eːlˈeːnaː"),
    ("kinshasa", "kɪnʃˈaːsaː"), ("hygiëne", "hiɣijˈɛnə"), ("flow", "flˈoː"), ("weblog", "ʋˈɛblɔx"), ("malware", "mˈɛlʋɛːr"), ("wikipedia", "ʋikipˈeːdijaː"),
    ("edwin", "ˈɛdʋɪn"), ("edward", "ˈɛdʋɑrt"), ("owen", "ˈoːʋən"), ("up", "ˈɑp"), ("the", "ðə"), ("vanaf", "vɑnˈɑf"),
    ("le", "lə"), ("são", "sˈʌʊ"), ("athene", "aːtˈeːnə"), ("wilhelmina", "ʋɪlhɛlmˈinaː"), ("gorinchem", "ɣˈɔrkɵm"), ("nintendo", "nɪntˈɛndoː"),
    ("genesis", "ɣˈeːnəsɪs"), ("misdadiger", "mɪsdˈaːdəɣər"), ("misdadigers", "mɪsdˈaːdəɣərs"), ("diegenen", "diɣˈeːnən"), ("aankondiging", "ˈaːnkˌɔndəɣɪŋ"), ("leidinggevende", "lˈɛɪdɪŋɣˌeːvəndə"),
    ("leidinggevenden", "lˈɛɪdɪŋɣˌeːvəndən"), ("cinema", "sˈineːmaː"),
    ("taxichauffeur", "tˈɑksiʃoːfˌøːr"), ("taxichauffeurs", "tˈɑksiʃoːfˌøːrs"), ("prestigieus", "prɛstiʒˈøːs"), ("prestigieuze", "prɛstiʒˈøːzə"), ("inspirerende", "ɪnspirˈeːrəndə"), ("inspirerend", "ɪnspirˈeːrənt"),
    ("zorgverzekeraar", "zˈɔrxfərzˌeːkəraːr"), ("zorgverzekeraars", "zˈɔrxfərzˌeːkəraːrs"), ("zorgverzekering", "zˈɔrxfərzˌeːkərɪŋ"), ("autoverzekering", "ˈʌʊtoːvərzˌeːkərɪŋ"), ("monniken", "mˈɔnɪkən"), ("maatregelen", "mˈaːtrˌeːɣələn"),
    ("uefa", "yˈeːfaː"), ("oisterwijk", "ˈoːstərʋˌɛɪk"), ("schoongemaakt", "sxˈoːnɣəmˌaːkt"), ("longontsteking", "lˈɔŋɔntstˌeːkɪŋ"), ("maleisië", "maːlˈɛɪziə"), ("refrein", "rəfrˈɛɪn"),
    ("universitaire", "ynivɛrsitˈɛːrə"), ("universitair", "ynivɛrsitˈɛːr"), ("literair", "liteːrˈɛːr"), ("literaire", "liteːrˈɛːrə"), ("eu", "eːˈy"), ("kennismaken", "kˈɛnɪsmˌaːkən"),
    ("procedure", "proːseːdˈyrə"), ("resterende", "rɛstˈeːrəndə"), ("vreselijk", "vrˈeːsələk"), ("vreselijke", "vrˈeːsələkə"), ("machinist", "maːʃinˈɪst"), ("vergelijkt", "vərɣəlˈɛɪkt"),
    ("rechercheur", "rəʃɛrʃˈøːr"), ("rechercheurs", "rəʃɛrʃˈøːrs"), ("recherche", "rəʃˈɛrʃə"), ("onderste", "ˈɔndərstə"), ("lochem", "lˈɔxəm"), ("uitdagende", "œydˈaːɣəndə"),
    ("geassocieerd", "ɣəɑsoːʃˈeːrt"), ("chauffeurs", "ʃoːfˈøːrs"),
    // from the list of the INT: the word, its singular or stem, or both its parts
    ("appartementencomplex", "ɑpɑrtəmˈɛntənkɔmplˌɛks"), ("arrangement", "ɑrɑnʒəmˈɛnt"), ("arrangementen", "ɑrɑnʒəmˈɛntən"), ("arrangeren", "ɑrɑnʒˈeːrən"), ("barbecue", "bˈɑrbəkjuw"), ("bordeaux", "bɔrdˈoː"), ("branche", "brˈɑnʃ"),
    ("branches", "brˈɑnʃəs"), ("cappuccino", "kɑputʃˈinoː"), ("charge", "ʃˈɑrʒə"), ("chemische", "xˈeːmisə"), ("chic", "ʃˈik"), ("controversieel", "kɔntroːvɛrʃˈeːl"), ("desalniettemin", "dɛsɑlnitəmˈɪn"),
    ("diagnose", "diaːɣnˈoːzə"), ("energiebedrijf", "eːnɛrʒˈibədrˌɛɪf"), ("energiebedrijven", "eːnɛrʒˈibədrˌɛɪvən"), ("energiebesparing", "eːnɛrʒˈibəspˌaːrɪŋ"), ("energiek", "eːnɛrʒˈik"), ("energieke", "eːnɛrʒˈikə"), ("energieverbruik", "eːnɛrʒˈivərbrˌœyk"),
    ("engageren", "ɑŋɡaːʒˈeːrən"), ("enz", "ˈɛnzoːvoːrt"), ("excellentie", "ɛksəlˈɛnsi"), ("exploitant", "ɛksplʋɑtˈɑnt"), ("exploitatie", "ɛksplʋɑtˈaːtsi"), ("fungeren", "fɵŋɣˈeːrən"), ("gage", "ɣˈaːʒə"),
    ("gelei", "ʒəlˈɛɪ"), ("juweel", "jyʋˈeːl"), ("juwelen", "jyʋˈeːlən"), ("juwelier", "jyʋəlˈir"), ("juweliers", "jyʋəlˈirs"), ("manchet", "mɑnʃˈɛt"), ("manchetten", "mɑnʃˈɛtən"),
    ("mechanisch", "meːxˈaːnis"), ("mechanische", "meːxˈaːnisə"), ("nonchalant", "nɔnʃaːlˈɑnt"), ("nr", "nˈɵmər"), ("origine", "oːriʒˈinə"), ("page", "pˈaːʒə"), ("personage", "pɛrsoːnˈaːʒə"),
    ("personages", "pɛrsoːnˈaːʒəs"), ("poncho", "pˈɔnʃoː"), ("privilege", "privilˈeːʒə"), ("privileges", "privilˈeːʒəs"), ("punch", "pˈɵnʃ"), ("regiment", "reːʒimˈɛnt"), ("signalen", "sɪnjˈaːlən"),
    ("signaleren", "sɪnjaːlˈeːrən"), ("stafchef", "stˈɑfʃˌɛf"), ("striptekenaar", "strˈɪptˌeːkənaːr"), ("striptekenaars", "strˈɪptˌeːkənaːrs"), ("tequila", "teːkˈiljaː"), ("terrorisme", "tɛroːrˈɪsmə"), ("terrorist", "tɛroːrˈɪst"),
    ("terroristen", "tɛroːrˈɪstən"), ("vanille", "vaːnˈijə"), ("whisky", "ʋˈɪski"),
    // BEGIN Wiktionary only (CC BY-SA): to drop them, delete up to END
    ("anneke", "ˈɑnəkə"), ("daniel", "dˈaːniɛl"), ("ehm", "əm"), ("enschede", "ˈɛnsxədeː"), ("frederik", "frˈeːdərɪk"), ("gerard", "ɣˈeːrɑrt"), ("geuit", "ɣəˈœyt"),
    ("isabel", "izaːbˈɛl"), ("istanbul", "ˈɪstɑnbul"), ("jeroen", "jərˈun"), ("khan", "kaːn"), ("kosovo", "kˈɔsoːvoː"), ("meyer", "mˈɛɪər"), ("ov", "oːvˈeː"),
    ("peru", "pˈeːru"), ("purmerend", "pɵrmərˈɛnt"), ("veluwe", "vˈeːlyʋə"),
    // END
];

/// Letters before -er(en) where the e is a schwa (counts from data/nl_eren.tsv).
fn eren_table() -> &'static HashMap<&'static str, (u32, u32)> {
    static T: OnceLock<HashMap<&'static str, (u32, u32)>> = OnceLock::new();
    T.get_or_init(|| {
        EREN_TSV
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut it = l.split('\t');
                let k = it.next()?;
                let s: u32 = it.next()?.parse().ok()?;
                let e: u32 = it.next()?.parse().ok()?;
                Some((k, (s, e)))
            })
            .collect()
    })
}

/// Is the `e` of -eren a schwa after these two letters (vergad-eren vs stud-eren)?
fn eren_schwa(before: &str) -> bool {
    // bevorderen, marmeren; blokkeren, presteren
    if ["vord", "marm", "bet", "huiv", "oud"].iter().any(|x| before.ends_with(x)) {
        return true;
    }
    if ["blokk", "prest", "rest", "pret", "loss", "publiek"].iter().any(|x| before.ends_with(x)) {
        return false;
    }
    // whole roots, before the counts of two letters: native verbs and plurals in -eren (luisteren, herinneren, kinderen) ...
    const NATIVE: &str = " vergad blad nad vad badd fladd klodd lied goed broed held schild pold verand dend kind vlind mind zind dond wond afzond uitzond blund meerd oud buld kaff off cijf schilf beleg bagg trigg peig weig zuig zwang sling ving hong erg burg sjach schui kui slui banj bak blak stick woek zek suik spijk wakk kikk knikk imk klink fonk vonk jok pok wiel schem emm lemm komm lomm numm zoom zom inn kiep pamp wapp knisp fat wat miet foet ploet toet acht slecht nucht treit filt kent wint klont count belast godslast geest meest koest gist knist luist fluist bijst glinst monst roost schett knett tett kwett bitt schitt twitt tott klaut leut peut comput zev huiv snuiv zuiv ijv zilv cov tov ijz wijz verov hamm stott stutt hap jamm timm sluim folt lui voed volk hoend kalv lamm rund beend geled jong gemoed ";
    // ... and loans, which stress the ending (protesteren, garanderen, debatteren)
    const LOAN: &str = " mask patent frequent contingent test sist dat asfalt contrast debat debut decret disput amput ecut epat essay expand fecund fest fing formatt fund fung garand halt halv innov renov promov konvooi lut mank marchand pirat portrett programm prolong rang relat repet result rok scand schak sond spend torped tutoy complet command correspond crem conced acced barricad bivakk blasfem budgett charg constat bombard deklar notit dicteer rapport ment sent port ct pt ";
    let ends = |l: &str| l.split_whitespace().filter(|r| before.ends_with(r) && (r.chars().count() > 2 || before == *r || matches!(*r, "ct" | "pt"))).map(|r| r.len()).max();
    match (ends(NATIVE), ends(LOAN)) {
        (Some(a), Some(b)) => return a >= b,
        (Some(_), None) => return true,
        (None, Some(_)) => return false,
        _ => {}
    }
    let t = eren_table();
    let key: String = before.chars().rev().take(2).collect::<Vec<_>>().into_iter().rev().collect();
    if let Some(&(s, e)) = t.get(key.as_str()) {
        return s > e;
    }
    // back off to the last letter
    let last = key.chars().last().unwrap_or('#');
    let (mut s, mut e) = (0, 0);
    for (k, &(ks, ke)) in t.iter() {
        if k.ends_with(last) {
            s += ks;
            e += ke;
        }
    }
    if s + e == 0 {
        // consonant + u before -eren is a loan verb in stressed -éren (evalueren, situeren, attenueren); ui/eu/ou are native
        return !(last == 'u' && !key.starts_with(is_v));
    }
    s > e
}

/// Words without a stress of their own: articles, pronouns, prepositions, conjunctions, auxiliaries, particles.
const WEAK: &[&str] = &[
    "de", "eene", "den", "der", "des", "het", "een", "er", "je", "ze", "we", "me", "te", "ik", "en", "ge", "'t", "'n", "'s", "'k", "'m", "z'n", "m'n", "d'r", "zo'n",
    "hun", "hen", "mijn", "zijn", "zich", "ons", "niet", "wat", "dat", "dit", "die", "hij", "zij", "wij", "jij", "jou", "jouw", "u", "uw", "men", "van", "in", "op", "om",
    "aan", "uit", "bij", "tot", "met", "of", "als", "dan", "is", "was", "zal", "kan", "heb", "ben", "bent", "al", "nog", "ook", "wel", "maar", "want", "dus", "toch", "nu",
    "zo", "wie", "hoe", "toen", "moet", "heeft", "wordt", "werd", "had", "zou", "na", "daar", "waar", "hier", "voor", "door", "naar", "sinds", "hm",
];

/// The table of `EXC`; a word of one syllable that is not in `WEAK` gets its stress mark (thuis, tien, wraak).
fn exc() -> &'static HashMap<&'static str, String, Seed> {
    static M: OnceLock<HashMap<&'static str, String, Seed>> = OnceLock::new();
    M.get_or_init(|| {
        EXC.iter()
            .map(|&(w, p)| {
                let v = p.find(['a', 'e', 'i', 'o', 'u', 'y', 'ø', 'œ', 'ɑ', 'ɛ', 'ɔ', 'ɵ', 'ɪ', 'ʌ', 'ə']);
                match v.filter(|_| !p.contains('ˈ') && !WEAK.contains(&w)) {
                    Some(v) => (w, format!("{}ˈ{}", &p[..v], &p[v..])),
                    None => (w, p.to_string()),
                }
            })
            .collect()
    })
}

// ---------------------------------------------------------------- optional lexicon

fn lexicon() -> Option<&'static Lexicon> {
    static L: OnceLock<Option<Lexicon>> = OnceLock::new();
    L.get_or_init(|| {
        let d = crate::data_dir()?;
        Lexicon::open(&d.join("nl.lex")).or_else(|_| Lexicon::open(&d.join("nl-int.lex"))).ok()
    })
    .as_ref()
}

fn lookup(w: &str) -> Option<String> {
    lexicon()?.get(w).map(|p| p.to_string())
}

// ---------------------------------------------------------------- public API

/// Pre-1934 (Marchant) spelling: `sch` after a consonant at the end of a word or before the suffix -e/-en/-er/-ers reads `s` (mensch, versch, Duitsche, Haagsche,
/// menschen), and `ssch` is `ss` (tusschen, wasschen, frissche); today's spelling is mens, vers, Duitse, Haagse, mensen, tussen. Word-initial and seam `sch`
/// (school, handschoen, geschenk, misschien) is untouched because the pattern needs a preceding consonant and a word end/suffix after it.
/// ("verouderde spelling van mens".)
fn reform_sch(w: &str) -> String {
    if w.starts_with("sch") || w.starts_with("misschien") {
        return w.to_string();
    }
    let c: Vec<char> = crate::chars::vec(w);
    let mut out = String::with_capacity(w.len() + 2);
    let mut i = 0;
    let at: Vec<usize> = w.char_indices().map(|x| x.0).collect();
    // the word from letter `i` on
    let rest = |i: usize| &w[at[i]..];
    while i < c.len() {
        let rest = rest(i);
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        if rest.starts_with("sch") && i > 0 {
            let tail = &rest[3..];
            let suffix_ok = matches!(tail, "" | "e" | "en" | "er" | "ers");
            if suffix_ok && prev == 's' && i >= 2 && !"aeiou".contains(c[i - 2]) {
                // ssch after a consonant is not the pattern; fall through
            } else if suffix_ok && prev == 's' {
                out.push('s'); // ssch -> ss (the first s is already in `out`)
                i += 3;
                continue;
            } else if suffix_ok && !"aeiouyäëïöüsc".contains(prev) {
                out.push('s');
                i += 3;
                continue;
            }
        }
        // the Greek -soof, -somen keep a voiceless s: filosoof, filosofie, chromosoom
        if i > 0 && c[i] == 's' && ["oof", "ofi", "ofe", "oom", "ome"].iter().any(|r| rest[1..].starts_with(r)) && ["filo", "chromo", "ribo", "lyso", "theo"].iter().any(|b| out.ends_with(b)) {
            out.push('ç');
            i += 1;
            continue;
        }
        // academie, pandemie, epidemie
        if rest.starts_with("demi") && ["pan", "epi", "aca", "aka", "en", "ende"].contains(&out.as_str()) && (!out.starts_with('a') || matches!(rest, "demie" | "demies" | "demiën") || rest.starts_with("demis")) {
            out.push_str("dee");
            i += 2;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// Endings written after an apostrophe.
const APOSTROPHE_END: &[(&str, &str)] = &[
    ("er", "ər"), ("ers", "ərs"), ("en", "ən"), ("t", "t"), ("te", "tə"), ("ten", "tən"), ("de", "də"), ("den", "dən"), ("je", "jə"), ("jes", "jəs"),
    ("tje", "tjə"), ("tjes", "tjəs"), ("etje", "ətjə"), ("etjes", "ətjəs"),
];

/// An abbreviation in small letters with a vowel that is read letter by letter: no word is made as hbo, vwo, vmbo are; apk and cao are listed (spell.rs).
fn letter_names(w: &str) -> Option<String> {
    if !w.is_ascii() {
        return None;
    }
    let unreadable = w.len() <= 4 && w.find(['a', 'e', 'i', 'o', 'u']).is_some_and(|k| k > 1 && k + 1 == w.len()) && !valid_onset(w) && !w[1..].starts_with(['h', 'j', 'r', 'l', 's', 'w', 'z']);
    let listed = crate::spell::NL_BY_LETTER.contains(&w.to_ascii_uppercase().as_str());
    (unreadable || listed).then(|| crate::spell::spell(w, crate::Lang::Nl)).flatten()
}

/// Second parts that begin with a vowel: the consonant before them is at the end of the first part (hoofd|ingang, avond|eten, hoog|uit).
const VOWEL_HEAD: &[&str] = &[
    "aambeeld", "aanleg", "aansl", "aanv", "aanw", "aanb", "aard", "aas", "achtend", "adem", "ader", "af$", "afd", "afg", "afl", "afs", "afv", "afw", "akker", "angst", "appel", "arbeid", "arend", "arm$", "armen$", "armoe",
    "arts", "auto", "economie", "eerlijk", "eik$", "eiken$", "eiland", "eind", "eisen", "eiser", "emmer", "eng$", "eter", "eten$", "expert", "ijs", "ijzer", "indeling", "industr", "infor", "ingang", "instru", "invloed", "inwaarts",
    "oefen", "oever", "offer", "olie", "onder", "ongel", "ontst", "ontv", "ontw", "onw", "oog$", "oogst", "oor$", "oord$", "oost", "oorlog", "op$", "opg", "ope", "opl", "opn", "opp", "opr", "ops", "opv", "opw", "opz", "organi", "oven", "over", "uit",
];

/// A word with the sounds of its seams: b d g z are voiceless before a second part with a vowel; -mens and the numbers in -en-.
pub fn word(lw: &str) -> String {
    seams(lw, read(lw))
}

fn seams(w: &str, mut p: String) -> String {
    let Some(v) = nuclei_if_plain(w, &p) else { return p };
    for (i, c) in w.char_indices().skip(3) {
        let (a, b) = w.split_at(i);
        if !is_v(c) || !a.ends_with(['b', 'd', 'g', 's']) || !VOWEL_HEAD.iter().any(|h| h.strip_suffix('$').map_or(b.starts_with(h), |h| b == h)) {
            continue;
        }
        // aardappel, aardolie with d; aardoppervlak with t
        if matches!(a, "bed" | "rad" | "waard" | "stand") || a.ends_with("aard") && ["appel", "olie"].iter().any(|h| b.starts_with(h)) {
            continue;
        }
        let known = |x: &str| is_member(x) || lookup(x).is_some() || exc().contains_key(x) || matches!(x, "oog" | "ploeg" | "blaas" | "boos" | "aard" | "goud" | "noord" | "zuid" | "maas" | "paas" | "grond" | "speelgoed" | "bed" | "zaad" | "droog");
        // zelfmoord|aanslag, dekbed|overtrek: the end of the first part
        if !known(a) && !a.char_indices().skip(3).any(|(k, _)| a.len() - k > 3 && known(&a[k..])) {
            continue;
        }
        let Some(&at) = v.get(nvowels(a)) else { continue };
        let head = p[..at].trim_end_matches(['ˈ', 'ˌ']);
        let Some(x) = head.chars().last() else { continue };
        let y = match x {
            'b' => 'p',
            'd' => 't',
            'ɣ' => 'x',
            'z' => 's',
            _ => continue,
        };
        // woning|aanbod: ng is one sound
        if a.ends_with("ng") && head[..head.len() - x.len_utf8()].ends_with('ŋ') {
            p.replace_range(head.len() - x.len_utf8()..head.len(), "");
            break;
        }
        let from = head.len() - x.len_utf8();
        p.replace_range(from..head.len(), &y.to_string());
        break;
    }
    // universiteit, compensatie, cursus: Latin stems with z after n and r
    const Z: &[&str] = &[
        "compens", "conserv", "conversa", "converser", "cursus", "expans", "insulin", "recursi", "universe", "universi",
    ];
    if w != "university" && Z.iter().any(|z| w.contains(z)) {
        for (a, b) in [("ns", "nz"), ("rs", "rz")] {
            for m in ["", "ˈ", "ˌ"] {
                for v in ["a", "ɑ", "e", "ɛ", "i", "ɪ", "o", "ɔ", "y", "ɵ", "ə"] {
                    p = p.replace(&format!("{a}{m}{v}"), &format!("{b}{m}{v}"));
                }
            }
        }
    }
    if w.ends_with("mens") && lookup(&w[..w.len() - 1]).is_none() && w.strip_suffix("mens").is_some_and(|a| ["", "s", "en"].iter().any(|l| a.strip_suffix(l).is_some_and(|x| is_member(x) || x.len() > 2 && lookup(x).is_some()))) {
        p = p.strip_suffix("məns").map(|h| format!("{h}mˌɛns")).unwrap_or(p);
    }
    if w.starts_with("hersen") {
        p = p.replacen("rsɛn", "rsən", 1);
    }
    // chemisch, chemicus: x in every chem- of the list of the INT
    if w.starts_with("chem") {
        p = p.replacen('ʃ', "x", 1);
    }
    // computerchips: the plural of chip, not the snack
    if let Some(a) = w.strip_suffix("chips") {
        if ["computer", "micro", "geheugen", "silicium", "video", "bio"].contains(&a) {
            p = p.replacen("ʃˌɪps", "tʃˌɪps", 1);
        }
    }
    if w.contains("machin") {
        p = p.replace("ɑx", "ɑʃ").replace("aːx", "aːʃ");
    }
    // vijfentwintig, achtendertigste
    const TEN: &[&str] = &["twintig", "dertig", "veertig", "vijftig", "zestig", "zeventig", "tachtig", "negentig"];
    if ["een", "twee", "drie", "vier", "vijf", "zes", "zeven", "acht", "negen"].iter().any(|o| w.strip_prefix(o).and_then(|r| r.strip_prefix("en")).is_some_and(|r| TEN.iter().any(|t| r.starts_with(t)))) {
        p = p.replacen("ɛn", "ən", 1).replacen("ˈən", "ən", 1).replacen("ˌən", "ən", 1);
    }
    p
}

/// Where the vowels of `p` are, when there are as many as in the spelling.
fn nuclei_if_plain(w: &str, p: &str) -> Option<Vec<usize>> {
    if !w.chars().all(crate::chars::letter) {
        return None;
    }
    let v = nuclei(p);
    (v.len() == nvowels(w)).then_some(v)
}

fn read(lw: &str) -> String {
    let w: String = lw.chars().filter(|c| crate::chars::letter(*c) || matches!(c, '\'' | '-' | '’')).collect::<String>().replace('’', "'");
    if !w.chars().any(|c| crate::chars::letter(c)) {
        return String::new();
    }
    if let Some(p) = exc().get(w.as_str()) {
        return p.to_string();
    }
    if w.chars().count() == 1 {
        if let Some(i) = w.chars().next().filter(char::is_ascii_lowercase).map(|c| c as usize - 'a' as usize) {
            return LETTERS.unwrap()[i].to_string();
        }
    }
    if w.contains('-') {
        let parts: Vec<String> = w.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect();
        return parts.join(" ");
    }
    if let Some((a, b)) = w.split_once('\'') {
        if a.is_empty() {
            return word(b);
        }
        if b == "s" || b.is_empty() {
            return format!("{}s", word(a));
        }
        // an ending after letters that are read by name (sms'en, hbo'er, cd'tje), or after a word (baby'tje, havo'er)
        if let Some((_, end)) = APOSTROPHE_END.iter().find(|(e, _)| *e == b) {
            let a = letter_names(a).unwrap_or_else(|| word(a));
            let glide = if a.ends_with("eː") && end.starts_with('ə') { "j" } else { "" };
            return format!("{a}{glide}{end}");
        }
        return word(&format!("{a}{b}"));
    }
    if let Some(p) = letter_names(&w) {
        return p;
    }
    if let Some(p) = lookup(&w) {
        return p;
    }
    let new = reform_sch(&w);
    if new != w {
        return word(&new);
    }
    // misselijkheid as misselijk
    if let Some(b) = w.strip_suffix("heid").filter(|b| b.ends_with("elijk") && !b.ends_with("gelijk") && b.chars().count() > 6) {
        let p = word(b);
        if p.contains('ˈ') && !NOUN_HEID.iter().any(|x| w.strip_suffix(x).is_some_and(|l| l.chars().count() > 2)) {
            return format!("{p}hɛɪt");
        }
    }
    // dagelijkse, jaarlijkse as dagelijks
    if let Some(b) = w.strip_suffix('e').filter(|b| b.ends_with("lijks")) {
        return format!("{}ə", word(b));
    }
    // the plural -s changes nothing before it: wapens ʋˈaːpəns, nagels, gevoelens, uitgevers, vacatures, ruimtes
    if let Some(b) = w.strip_suffix('s').filter(|b| b.chars().count() > 4 && (["en", "el", "ure", "mte", "gte", "kte", "fte"].iter().any(|e| b.ends_with(e)) || b.ends_with("er") && b.chars().count() > 6)) {
        // not a plural: grens, medemens, eveneens, koers, dwars
        if !["mmen", "nten", "nsen", "spen", "gren", "demen", "een", "oer", "uwel"].iter().any(|e| b.ends_with(e)) {
            let p = word(b);
            if p.contains('ˈ') {
                return p + "s";
            }
        }
    }
    let mut p = finalize(&analyze(&w, 0));
    // the past of verbs in v and z: leefde lˈeːvdə, reisden rˈɛɪzdən (levend, reizen); not zelfde, vijfde, liefde, zesde
    if (w.ends_with("fde") || w.ends_with("fden") || w.ends_with("sde") || w.ends_with("sden")) && !["zelfde", "vijfde", "elfde", "liefde", "zesde", "zelfden", "vijfden", "liefden"].iter().any(|x| w.ends_with(x)) {
        for (x, y) in [("fdə", "vdə"), ("sdə", "zdə")] {
            if let Some(k) = p.rfind(x) {
                p.replace_range(k..k + x.len(), y);
            }
        }
    }
    adjective_stress(&w, &p).unwrap_or(p)
}

/// Endings of adjectives, and the syllables that count from the end of the word.
const ADJECTIVE_END: &[(&str, usize)] = &[
    ("lijkheid", 2), ("baarheid", 2), ("zaamheid", 2), ("igheid", 2), ("lijke", 2), ("lijk", 1), ("bare", 2), ("baar", 1), ("zame", 2), ("zaam", 1), ("ige", 2), ("igen", 2), ("ig", 1),
];
/// Nouns in on- keep the first stress: ongeval, ongeluk.
const ON_NOUN: &[&str] = &[
    "onbegrip", "onbehag", "onbenul", "ongediert", "ongeduld", "ongeloof", "ongeluk", "ongemak", "ongenad", "ongenoeg", "ongerief", "ongeval", "onverlaat", "onvermogen", "onverstand",
];

/// Nouns in -heid that are the last part of compounds.
const NOUN_HEID: &[&str] = &["veiligheid", "mogelijkheid", "moeilijkheid", "gelijkheid", "werkzaamheid", "duidelijkheid", "persoonlijkheid", "gezelligheid", "aansprakelijkheid"];
/// Latin nouns in in-, which is no separable prefix there.
const IN_LOAN: &[&str] = &[
    "inductie", "infectie", "inflectie", "infractie", "infusie", "injectie", "inspectie", "instantie", "instructie", "intentie", "introductie", "introspectie", "invasie", "inventie", "intolerantie", "incontinentie", "incompetentie",
    "incongruentie", "inconsistentie", "indifferentie", "indulgentie", "insolventie", "insurgentie",
    "inadvertentie", "incandescentie", "incidentie", "incoherentie", "inconsequentie", "inconstantie", "indecentie", "indictie", "indigentie", "indolentie", "inductantie", "inferentie", "influentie", "inherentie", "injunctie", "insistentie", "insolentie",
    "intransigentie", "infanterie",
];

/// Adjectives of two parts have the main stress on the last full syllable before -ig, -lijk, -baar, -zaam (afhˈankelijk, veelzˈijdig), and those in
/// on- before ge-, be-, ver-, ont- on the stem (onbekˈend). Not the numerals (drieëntwintig) nor -achtig.
fn adjective_stress(w: &str, p: &str) -> Option<String> {
    let swap = |i: usize, t: &str| format!("{}ˈ{}", p[..i].replace('ˈ', "ˌ"), t);
    let on = ["onge", "onbe", "onver", "onont"].iter().any(|x| w.strip_prefix(x).is_some_and(|y| y.starts_with(|c| !is_v(c))));
    let noun = ON_NOUN.iter().any(|x| w.starts_with(x)) && !w.starts_with("onvermogend");
    if on && !noun {
        let i = p.find('ˌ').filter(|_| p.starts_with("ˈɔn"))?;
        return Some(swap(i, &p[i + 'ˌ'.len_utf8()..]));
    }
    let bare = w.strip_suffix("heid").or_else(|| w.strip_suffix("en")).unwrap_or(w).trim_end_matches('e');
    // a noun and a noun: verkeers|veiligheid, keuze|mogelijkheid; not aan|wezigheid, onafhankelijkheid
    // and a noun and an adjective: klant|vriendelijk, leeftijds|afhankelijk; not on|vriendelijk
    let noun_of_two = NOUN_HEID.iter().any(|x| w.strip_suffix(x).is_some_and(|l| l.chars().count() > 2))
        || ["vriendelijk", "afhankelijk", "toegankelijk", "verantwoordelijk", "misselijk", "geestelijk"].iter().any(|x| bare.strip_suffix(x).is_some_and(|l| l.chars().count() > 2));
    // infectie, introductie, invasie: a loan, not the prefix in-; inbraak|preventie, inruil|actie are compounds
    let loan = |x: &&str| w.strip_suffix('s').unwrap_or(w) == *x;
    if IN_LOAN.iter().any(loan) && p.starts_with("ˈɪn") && p.matches('ˌ').count() == 1 {
        let i = p.find('ˌ')?;
        return Some(swap(i, &p[i + 'ˌ'.len_utf8()..]));
    }
    let numeral = ["tien", "twin", "der", "veer", "vijf", "zes", "zeven", "tach", "negen"].iter().any(|x| bare.strip_suffix("tig").is_some_and(|y| y.ends_with(x)));
    if numeral || bare.ends_with("uig") || bare.ends_with("huwelijk") && !bare.ends_with("schuwelijk") || noun_of_two || bare.ends_with("achtig") && !bare.ends_with("krachtig") {
        return None;
    }
    let (_, after) = ADJECTIVE_END.iter().find(|(e, _)| w.ends_with(e))?;
    let vowels = nuclei(p);
    let k = vowels.len().checked_sub(*after).filter(|k| *k > 1)?;
    let head = &p[..vowels[k]];
    let main = p.find('ˈ')?;
    let Some(i) = head.strip_suffix('ˌ').unwrap_or(head).rfind('ˌ') else {
        // no second stress: the last vowel that is not weak has the stress (waarschˈijnlijk, persˈoonlijk, veelzˈijdig)
        // or the one before -elijk (oorsprˈonkelijk, noodzˈakelijk)
        let e = bare.ends_with("elijk") && k > 2 && p[vowels[k - 1]..].starts_with('ə');
        let k = if e { k - 1 } else { k };
        let v = vowels[k - 1];
        let full = !p[v..].starts_with('ə') && (e || !p[v..].starts_with('ɪ')) && !p[..v].ends_with(['ˈ', 'ˌ']) && vowels[k - 2] + p[vowels[k - 2]..].chars().next().map_or(1, char::len_utf8) < v;
        return (main < v && full && !p[main..].contains('ˌ')).then(|| format!("{}{}ˈ{}", &p[..main], &p[main + 'ˈ'.len_utf8()..v], &p[v..]));
    };
    if main > i {
        return None;
    }
    Some(swap(i, &p[i + 'ˌ'.len_utf8()..].replace('ˌ', "")))
}

/// Where the vowels of a transcription begin; a diphthong is one.
fn nuclei(p: &str) -> Vec<usize> {
    let mut v = Vec::new();
    let mut skip = 0;
    for (i, c) in p.char_indices() {
        if i < skip || !"aeiouyɑɛɔɪʊəøœɵʌ".contains(c) {
            continue;
        }
        v.push(i);
        if let Some(d) = ["ʌʊ", "ɛɪ", "œy"].iter().find(|d| p[i..].starts_with(**d)) {
            skip = i + d.len();
        }
    }
    v
}

/// Word-level context rules. A stand-alone `t` before a word is the clitic 't (the apostrophe was lost in the text:
/// `t is`), and a stand-alone `s` before a time word is 's (`s avonds`), as with the apostrophe (`'t is` -> `ət ɪs`,
/// `'s avonds`). "Den Haag" keeps the full `dɛn` (the article reduction below is for the archaic article).
pub fn join(outs: &mut [Out]) {
    for i in 0..outs.len() {
        let next = outs[i + 1..].iter().find(|o| !o.ph.is_empty()).map(|o| o.src.clone());
        let Some(next) = next else { continue };
        if outs[i].pause_after {
            continue;
        }
        match outs[i].src.as_str() {
            "t" => outs[i].ph = "ət".into(),
            "s" if matches!(next.as_str(), "avonds" | "morgens" | "middags" | "nachts" | "winters" | "zomers" | "maandags" | "zondags") => outs[i].ph = "s".into(),
            "den" if matches!(next.as_str(), "haag" | "bosch" | "helder" | "burg" | "oever" | "hoorn" | "dolder" | "ham" | "briel") => outs[i].ph = "dɛn".into(),
            _ => {}
        }
    }
}

const ONES: [&str; 20] = [
    "nul", "één", "twee", "drie", "vier", "vijf", "zes", "zeven", "acht", "negen", "tien", "elf", "twaalf", "dertien",
    "veertien", "vijftien", "zestien", "zeventien", "achttien", "negentien",
];
const TENS: [&str; 10] = ["", "tien", "twintig", "dertig", "veertig", "vijftig", "zestig", "zeventig", "tachtig", "negentig"];

/// Number below 1000 as one orthographic word (drieënveertig, tweehonderdvijf).
fn below_thousand(n: u128) -> String {
    let mut s = String::new();
    let h = n / 100;
    let r = n % 100;
    if h > 0 {
        if h > 1 {
            s.push_str(ONES[h as usize].replace('é', "e").as_str());
        }
        s.push_str("honderd");
    }
    if r >= 20 {
        let u = r % 10;
        if u > 0 {
            let one = ONES[u as usize].replace('é', "e");
            s.push_str(&one);
            s.push_str(if one.ends_with('e') { "ën" } else { "en" });
        }
        s.push_str(TENS[(r / 10) as usize]);
    } else if r > 0 || n == 0 {
        s.push_str(&if h > 0 { ONES[r as usize].replace('é', "e") } else { ONES[r as usize].to_string() });
    }
    s
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n < 1000 {
        return vec![below_thousand(n)];
    }
    let mut out = Vec::new();
    let scales: [(u128, &str, &str); 5] = [
        (1_000_000_000_000_000_000, "triljoen", "triljoen"),
        (1_000_000_000_000_000, "biljard", "biljard"),
        (1_000_000_000_000, "biljoen", "biljoen"),
        (1_000_000_000, "miljard", "miljard"),
        (1_000_000, "miljoen", "miljoen"),
    ];
    let mut rest = n;
    for (v, name, _) in scales {
        if rest >= v {
            let k = rest / v;
            rest %= v;
            out.extend(cardinal(k));
            out.push(name.to_string());
        }
    }
    if rest >= 1000 {
        let k = rest / 1000;
        rest %= 1000;
        if k == 1 {
            out.push("duizend".to_string());
        } else if k < 1000 {
            out.push(format!("{}duizend", below_thousand(k).replace('é', "e")));
        } else {
            out.extend(cardinal(k));
            out.push("duizend".to_string());
        }
    }
    if rest > 0 {
        out.push(below_thousand(rest));
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "procent",
        '$' => "dollar",
        '€' => "euro",
        '£' => "pond",
        '&' => "en",
        '+' => "plus",
        '@' => "apenstaartje",
        '°' => "graden",
        '=' => "is",
        _ => return None,
    })
}

// ---------------------------------------------------------------- morphology

/// Unstressed prefixes (pronunciation given) — the stem keeps the main stress.
const PREFIX_UNSTRESSED: &[(&str, &str)] =
    &[("inter", "ɪntər"), ("ver", "vər"), ("her", "hɛr"), ("ont", "ɔnt"), ("be", "bə"), ("ge", "ɣə"), ("er", "ɛr")];

/// Separable / compound-like prefixes that carry the primary stress.
const PREFIX_STRESSED: &[&str] = &[
    "tegen", "samen", "terug", "achter", "binnen", "buiten", "boven", "onder", "tussen", "voort", "over", "door", "voor",
    "weer", "rond", "langs", "opper", "aan", "uit", "mee", "toe", "weg", "oer", "bij", "mis", "op", "af", "in", "om", "na", "on",
];
/// Stressed prefixes that may be followed by a vowel-initial stem (onafhankelijk, uiteindelijk).
const PREFIX_VOWEL_OK: &[&str] =
    &["on", "uit", "in", "af", "aan", "om", "bij", "achter", "onder", "boven", "binnen", "buiten", "tussen", "tegen", "voor", "over"];
/// Native words in -ele whose e is a schwa (the rest are inflected loans in -eel).
const ELE_NATIVE: &[&str] = &["enkele", "edele", "dubbele", "wankele", "ijdele", "vele", "hele", "stekele", "nevele", "regele", "ibele", "nozele"];
const TIE_HEADS: &[(&str, &str)] = &[
    ("politie", "poːlˈitsi"), ("actie", "ˈɑksi"), ("informatie", "ɪnfɔrmˈaːtsi"), ("vakantie", "vaːkˈɑnsi"), ("relatie", "reːlˈaːtsi"),
    ("organisatie", "ɔrɣaːnizˈaːtsi"), ("communicatie", "kɔmynikˈaːtsi"), ("administratie", "ɑtministrˈaːtsi"),
    ("registratie", "reːɣistrˈaːtsi"), ("productie", "proːdˈɵksi"), ("inspiratie", "ɪnspirˈaːtsi"), ("traditie", "traːdˈitsi"),
    ("justitie", "jɵstˈitsi"), ("ambitie", "ɑmbˈitsi"), ("coalitie", "koːaːlˈitsi"), ("positie", "poːzˈitsi"),
    ("recreatie", "reːkreːjˈaːtsi"), ("motivatie", "moːtivˈaːtsi"), ("emigratie", "eːmiɣrˈaːtsi"), ("immigratie", "ɪmiɣrˈaːtsi"),
    ("integratie", "ɪntəɣrˈaːtsi"), ("evacuatie", "eːvaːkyʋˈaːtsi"), ("prestatie", "prɛstˈaːtsi"), ("locatie", "loːkˈaːtsi"),
    ("formatie", "fɔrmˈaːtsi"), ("isolatie", "izoːlˈaːtsi"), ("ventilatie", "vɛntilˈaːtsi"), ("notitie", "noːtˈitsi"),
];
/// er- as a pronominal adverb (erop, ervan) or in a few verbs.
const ER_STEMS: &[&str] = &[
    "op", "af", "aan", "in", "uit", "om", "onder", "over", "achter", "bij", "van", "voor", "door", "mee", "naar", "toe",
    "tegen", "tussen", "heen", "langs", "na", "ken", "var", "vaar",
];

fn is_v(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'é' | 'è' | 'ê' | 'ë' | 'ï' | 'ö' | 'ü' | 'ä' | 'â' | 'ô' | 'û' | 'î' | 'á' | 'à' | 'ó' | 'ú' | 'í'
    )
}

/// Can a Dutch word start with the consonant letters `rem` begins with?
fn valid_onset(rem: &str) -> bool {
    let cl = &rem[..rem.find(is_v).unwrap_or(rem.len())];
    if cl.chars().nth(1).is_none() {
        return true;
    }
    const ONSETS: &[&str] = &[
        "bl", "br", "ch", "chr", "chl", "cl", "cr", "dr", "dw", "fl", "fr", "gl", "gn", "gr", "kl", "kn", "kr", "kw", "pl", "pn",
        "pr", "ps", "ph", "phr", "sc", "sch", "schr", "schw", "scr", "sf", "sj", "sk", "sl", "sm", "sn", "sp", "spl", "spr", "st",
        "str", "sw", "th", "thr", "tj", "tr", "ts", "tsj", "tw", "vl", "vr", "wr", "zw", "ʃ", "dj", "sh", "qu", "squ",
    ];
    cl.len() <= 4 && ONSETS.contains(&cl)
}

fn secondary(p: &str) -> String {
    p.replace('ˈ', "ˌ")
}

fn nvowels(w: &str) -> usize {
    let c: Vec<char> = crate::chars::vec(&w);
    let mut n = 0;
    groups(&c, |v, _| n += usize::from(v));
    n
}

/// Does `rem` (the part after a prefix) hold a full (non-schwa) syllable? A consonant-initial
/// stem of two or more reduced syllables also counts (ver-delen, ver-velend): its first one is full.
fn has_full_syllable(rem: &str) -> bool {
    real_full_syllable(rem) || (nvowels(rem) >= 2 && !rem.starts_with(is_v))
}

/// Is `rem` only the reduced tail of one word rather than a stem after a prefix? Consonants + `erlijk` (+ an ending):
/// `mee|sterlijk`, `in|nerlijk`, `her|derlijk` are meesterlijk, innerlijk, herderlijk (-er + -lijk, both reduced);
/// and, after a stressed prefix only, `-lijk` with an ending: `achter|lijke`, `achter|lijkheid` (achterlijke,
/// achterlijkheid; after `ge-` the `lijk` is the stem: gelijke).
fn erlijk_tail(rem: &str, stressed_prefix: bool) -> bool {
    const ENDS: [&str; 7] = ["", "e", "er", "st", "ste", "heid", "heden"];
    let body = rem.trim_start_matches(|c: char| !is_v(c));
    let er = body.len() < rem.len() && body.strip_prefix("erlijk").is_some_and(|e| ENDS.contains(&e));
    er || (stressed_prefix && rem.strip_prefix("lijk").is_some_and(|e| !e.is_empty() && ENDS.contains(&e)))
}

fn real_full_syllable(rem: &str) -> bool {
    let c: Vec<char> = crate::chars::vec(&rem);
    let u = units(&c);
    let vi: Vec<usize> = (0..u.len()).filter(|&k| u[k].v).collect();
    let m = vi.len();
    for (k, &ui) in vi.iter().enumerate() {
        let letters = u[ui].s.as_str();
        let onset = if ui > 0 && !u[ui - 1].v { u[ui - 1].s.as_str() } else { "" };
        let coda = u.get(ui + 1).filter(|x| !x.v).map(|x| x.s.as_str()).unwrap_or("");
        let last = k + 1 == m;
        let schwa = match letters {
            "e" => {
                if m == 1 {
                    // a monosyllabic stem after a prefix is full unless it is a bare -e/-en/-er/-el (be-ter, ge-ven)
                    matches!(coda, "" | "n" | "r" | "m")
                        || coda == "ns" && onset == "v"
                        || (matches!(coda, "l" | "s") && final_schwa(onset, coda) && !onset.ends_with("st") && !onset.ends_with("sp"))
                } else if last {
                    final_schwa(onset, coda)
                } else {
                    matches!(coda, "r" | "l" | "n" | "tj")
                }
            }
            "i" => coda.starts_with('g') && (last || coda == "g"),
            "ij" => onset.ends_with('l') && coda.starts_with('k'),
            _ => false,
        };
        if !schwa {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------- compounds

/// Everyday Dutch words that make compounds, on either side of the seam. Their regular forms (`forms`) count too.
const MEMBERS: &str = "\
    aap aarde acteur adel adem ader akker angst apparaat appel arbeid arm arts auto avond baan baard baas bad bak bal balk band bank bed bedrijf beeld \
    been beest bek beker belasting beleid berg bericht beroep best bestand bestuur beurs beweging bezit bezoek bier bijbel blad blauw blik bloed bloem \
    bloesem boek boer bok bom bond bont boog boom boon boot bord borst bos boter bouw brand breedte breuk brief bril broek broer brood brug bruin buik \
    buis bureau burg burger buur buurt cel centrum club controle cruise cultuur dag dak dal dam damp dans deel dek deken denken denkend denker depot \
    deur dienst diep diepte dier dijk dochter doek doel dolk dom dood doof doop doos dorp draad draak drager drank drift dril droog droom druif druk \
    duif duin duivel duur dwang eend eenvoudig eigen eigenaar eigendom eik eiland eind einde elf engel erwt examen ezel fabriek feest fiets fles fluit \
    fonds fruit gang gans garen gas gast gat gebied gebouw gebruik gedicht geel geest geit geld geluid gemeente geneeskunde gerecht geschiedenis \
    geschut gesprek getal gevaar geval gevecht gevoel gewas gewicht gezicht gif glas god golf gordijn goud graad graaf graan graf gras graven grens \
    griep grijs groei groen groente groep groet grond groot gunst haard haas hagel hak hal hals halte hamer hand handel hang hard hart haven haver heer \
    heft heide heil hek heks held helm help hemd hemel hengst herfst hersenen hert hertog heuvel hield hitte hobby hoed hoef hoek hoen hoer hoes hof \
    hok hond honger honing hoofd hoog hoogte hooi hoop hoorn horen horloge houden houder hout huid huis hulp huur ijzer inspecteur jaar jacht jager \
    jarig jas jeugd jong jongen jurk kaak kaal kaap kaars kaart kaas kabel kalf kam kamer kamp kanaal kans kant kap kapper kar kast kat keer keizer \
    kelder kennis kerk kern ketel ketting keuken keuring kever kiel kiem kies kijker kikker kin kind kip kist klacht klank klas kleed klem kleur \
    kleurig klier klok klomp kloof klooster kluis knaap knie knoop knop koe koek koers koffer koffie kok koken kolen komst konijn koning kool koop koor \
    koord koorts kop koper koppel koren korf korps korrel korst kosten kou kraag kraai kraam kraan kracht krans krant kras kring kroeg kroon kruid \
    kruis kruk kudde kuil kuip kunde kundig kunst kust kwaad kwartier kwast laag laars lading lamp land lang lans last laster lawaai leed leeg leen \
    leger leider leiding lengte lening lens lepel leraar letsel letter leven lever lezer lichaam licht lid lied liefde lijf lijn lijst linie lip lood \
    loods loon loop loos loper los lot lucht luik luis lust maaltijd maan maat macht maker mal man mand mantel mark markt mast mat meel meer meester \
    meisje melk mens merk meter middel mijl mijn mis misdaad moeder molen mond monster moord mos motor muis munt mus muts muur muziek naad naakt naald \
    naam nacht nagel nat natuur nek nerf nest neus nieuws nood noot norm nummer oester oever offer olie olifant onderwijs onderzoek oogst oord oordeel \
    oorlog oost orde organisatie orgel paal paar paard pad pak paleis pan pand papier park partij pas patroon patrouille paus pers persoon pest pet \
    pijl pijn pijp pin plaat plaats plan plank plant plas plein plek ploeg poes pol polder pomp pont poort poot pop post pot praat prent prijs prik \
    prins proef punt put raad raam rad ramp rand rat rechten rechter reeks regel regen reis rek reken rekenaar rekening rest reus rib ridder riem riet rif rijk \
    rijst ritme roede roem roer rok roman romp rood rook room roos rots rug ruim ruimte ruiter rust saus schaal schaap schade schaduw schakel schat \
    scheiding scheld scherm scherp schild schilder schip schoen school schoot schot schotel schouw schrift schrijf schrijver schuld schuur slaaf slaap \
    slag slager slak slang slecht slee sleutel slijm sloot slot smaak smid snede sneeuw snel snelheid snoep soep soldaat soort spaar span spanning spek \
    spel speler spier spijs spin spit spoed spoel spoor sport spraak spreuk sprong staaf staal staart staat stad stam stand stang stap stapel station \
    steek steen stel stelling stelsel stem stenen stengel sterk stijf stijl stoel stof stok stoom stoornis storm straal straat straf strand streek \
    streep streng strijd strik stroom stroop struik studie stuk stuur suiker taak taal taart tafel tak tal tand tank tarief tas teelt tegel teken tekst \
    teler teller telling tent test thee thema tijd tijger titel tocht toets ton toon toren touw trap trein trek trekker troep troon trots trouw tuig \
    tuin twijg uil vaart vaas vacht vader vak val valk vandaal vanger vangst varen varken vast vat vecht vee veen veer veger veld venster verband \
    verbod verdrag verf vergadering vergunning verhaal verhoging verkeer verkoop verkoper verlies vers verslag vervoer verwarming verzekering vet \
    vijand vijver vin vinger vink vis visser vlag vlak vlees vleugel vlieg vliet vloed vloei vloer vlucht vocht voedsel voer voet vogel vol volk \
    voorstel vorm vorst vos vraag vracht vrede vreemd vriend vrij vrouw vrucht vuil vuist vuur waan waard waarde waarts wacht wagen wal wand wandel \
    wapen warm warmte was water weg weide wereld werk werken werker werp werper wesp west wet wetenschap wezen wiel wier wijf wijk wijn wijs wind \
    winkel winter wit woede woestijn wolf wolk woning woord worm worst wortel woud wraak zaad zaag zaak zaal zacht zak zalf zalm zand zang zanger \
    zee zeep zeer zegel zeil zelf zender zenuw zetel zetting ziek ziekte ziel zijde zin zoeker zoen zon zonde zone zoon zorg zout zucht zuid zuil \
    zuivel zus zuster zwaan zwaar zwam zwart zweer zweet zwem zwemmer baby foto drone bliksem klimaat seizoen termijn garnizoen automaat kapitaal hospitaal lantaarn fabrikant muzikant predikant diamant chauffeur redacteur procedure syndroom limonade brigadier lokaal portaal kwartaal prostaat promenade gaard contact";
/// Short ones whose letters are also the end of many a simple word (hamster, handel, zadel, winkel): only after a member.
const MEMBERS_SHORT: &str = "aard beer bel bes bol bot ding eet eeuw erf eter geweer haan haar hel hol hop ijs kers laan leer les maag mes net oog oom oor oven peer pil recht rechts rem rit rol \
    stal steel ster tang tel term uur vel zuur";
/// Endings after which no seam is looked for: loan suffixes and derivations that hold a member by chance (temper|atuur).
const NO_SEAM: &[&str] = &[
    "eren", "eerd", "eerde", "iteit", "iteiten", "lijk", "lijke", "elen", "isch", "ische", "atie", "aties", "isme", "ist", "isten", "waarts", "atuur",
    "eling", "elingen", "erig", "erige", "elig", "elige", "age", "ages", "olie", "abel", "abele", "ibel", "ibele", "umentaal", "umentale", "amentaal",
    "amentale", "ering", "eringen", "nentaal", "nentale", "mentaal", "mentale", "minderde", "minderden",
];
/// Members that are also the stressed end of a loan (formeel, diplomaat, favoriet, karmijn, blazoen, horizontale).
const LOAN_MEMBER: &[&str] = &[
    "boon", "maat", "maten", "ton", "meel", "mijn", "mijnen", "pijn", "pijnen", "riet", "rieten", "tale", "zoen", "zoenen", "vuren", "mele",
];
/// Ends of loans with the stress on the last part, which looks like a word (fabri|kant, digi|taal, resis|tent, gra|vure): no cut when the first part is none.
const LOAN_TAIL: &[&str] = &[
    "ikant", "ikanten", "itaal", "itale", "frontaal", "frontale", "wartaal", "ortaal", "ortalen", "rutaal", "rutale", "totaal", "totale", "ikaal", "ikale", "okaal", "okale", "skaal", "utomaat", "utomaten",
    "iamant", "iamanten", "harmant", "harmante", "rokant", "rokante", "rbier", "rbiers", "asmijn", "antsoen", "auffeur", "auffeurs", "auffeuse", "ndaal", "nzaal", "rigadier", "rigadiers", "rostaat", "bstraat",
    "bstraten", "onade", "onades", "enade", "enades", "inade", "petent", "petente", "istent", "istente", "potent", "oreus", "avereus", "ochtoon", "onotoon", "yndroom", "yndromen", "orduur", "orduren",
    "rocedure", "rocedures", "ektronen", "omoveer", "omoveert", "omoveren", "dacteur", "dacteurs", "cipaal", "cipale", "ravure", "gravures",
];
/// What follows a member but is an ending, not a second member.
const NOT_A_MEMBER: &[&str] = &[
    "schap", "derij", "terij", "deraar", "teraar", "lijk", "ling", "loos", "loze", "heid", "stens", "sten", "ster", "baar", "bare", "haft", "zaam", "zame", "ment", "teit",
    "tair", "tie", "misd",
];
/// Longest member form looked for, in letters.
const MEMBER_MAX: usize = 22;

/// The regular forms of a member: plural, diminutive, verb and adjective endings, with the doubled consonant or the
/// single vowel letter of the open syllable (bakken, straten, brieven, huizen).
fn forms(w: &str) -> Vec<String> {
    let c: Vec<char> = crate::chars::vec(&w);
    let plain = |x: char| matches!(x, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    let n = c.len();
    let mut out = vec![w.to_string()];
    if w.ends_with('e') && !w.ends_with("ee") && !w.ends_with("ie") && !w.ends_with("oe") {
        out.extend([format!("{w}n"), format!("{w}s")]);
        return out;
    }
    let coda = c.iter().rev().take_while(|&&x| !plain(x)).count();
    let end: String = c[n - coda..].iter().collect();
    let mut k = n - coda;
    while k > 0 && plain(c[k - 1]) {
        k -= 1;
    }
    let mut v: String = c[k..n - coda].iter().collect();
    let mut end = end;
    if v == "i" && end.starts_with('j') {
        v.push('j');
        end.remove(0);
    }
    let one = end.chars().count() == 1;
    let long = v.chars().count() > 1;
    let mut b = w.to_string();
    if matches!(v.as_str(), "aa" | "ee" | "oo" | "uu") && one {
        b = format!("{}{}{end}", c[..k].iter().collect::<String>(), &v[..1]);
    } else if !long && one && nvowels(w) == 1 && !matches!(end.as_str(), "w" | "x") {
        b.push_str(&end);
    }
    let voiced = match end.as_str() {
        "f" if long => "v",
        "s" if long => "z",
        "lf" | "rf" => "v",
        _ => "",
    };
    if !voiced.is_empty() {
        b.pop();
        b.push_str(voiced);
    }
    for e in ["e", "en", "er", "ers", "end", "ende", "ing", "ingen"] {
        out.push(format!("{b}{e}"));
    }
    if b.chars().count() > 3 {
        out.extend([format!("{b}ig"), format!("{b}ige")]);
    }
    for e in ["s", "t", "je", "jes", "tje", "tjes", "baar", "bare", "loos", "loze", "schap", "ster", "sters"] {
        out.push(format!("{w}{e}"));
    }
    out
}

/// Member forms: 0 for a form of a short member, 1 for a form of the others, 2 for a member as listed.
fn members() -> &'static HashMap<String, u8, Seed> {
    static M: OnceLock<HashMap<String, u8, Seed>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m: HashMap<String, u8, Seed> = HashMap::default();
        for w in MEMBERS_SHORT.split_whitespace() {
            for f in forms(w).into_iter().filter(|f| f.chars().count() >= if f.starts_with(is_v) { 5 } else { 3 }) {
                m.insert(f, 0);
            }
        }
        for w in MEMBERS.split_whitespace() {
            for f in forms(w) {
                m.entry(f).and_modify(|x| *x = (*x).max(1)).or_insert(1);
            }
        }
        // the words of the table: koffie|machine, thuis|computer
        for (w, _) in EXC {
            if w.chars().count() >= 5 && w.chars().all(crate::chars::letter) && !FUNC.contains(w) && !matches!(*w, "lijken" | "lijkt" | "thuis" | "tabel" | "tabellen" | "genie") {
                m.entry(w.to_string()).or_insert(1);
            }
        }
        for w in MEMBERS.split_whitespace() {
            m.insert(w.to_string(), 2);
        }
        m
    })
}

fn is_member(w: &str) -> bool {
    members().get(w).is_some_and(|&x| x > 0)
}

/// A known first member, bare or with the linking -s-, -en-.
fn known_left(l: &str) -> bool {
    ["", "s", "en"].iter().any(|e| l.strip_suffix(e).is_some_and(|x| is_member(x) || exc().contains_key(x)))
}

/// Can `l` be the first member before the member `r`?
fn left_ok(l: &str, r: &str) -> bool {
    let c: Vec<char> = crate::chars::vec(&l);
    let n = c.len();
    let (last, before) = (c[n - 1], c[n - 2]);
    let r0 = r.chars().next().unwrap_or('#');
    // sch is one onset (boog|schieten); a stop + r, l may be the onset of the second member (slaap|gebrek, not slaapgeb|rek)
    let cluster = matches!(r0, 'r' | 'l') && matches!(last, 'b' | 'd' | 'g' | 'k' | 'p' | 't' | 'f' | 'v' | 'c');
    // (zak|lamp, dak|raam: both are listed words; not matroos)
    if last == 's' && r.starts_with("ch") || cluster && n < 4 && (members().get(l) != Some(&2) || l == "mat" && r.starts_with("ro")) {
        return false;
    }
    // the endings of past forms, comparatives and nouns: vermin|derde, war|mere, kerst|ening; schap|pers, ge|vers
    let stem = r.trim_start_matches(|x: char| !is_v(x));
    let inflected = r.chars().count() - stem.chars().count() < 4 && ["ere", "erde", "erden", "eren", "erend", "erende", "erens"].contains(&stem);
    if inflected && ["ver", "be", "ge", "ont"].iter().any(|p| l.starts_with(p)) {
        return false;
    }
    // wetenschap|pers
    if last == 'p' && matches!(r, "pers" | "stelt") {
        return false;
    }
    if known_left(l) {
        return true;
    }
    // les|rooster, snel|hechter: the letter before the vowel belongs to the second part
    if is_v(r0) && (1..3).any(|k| n > k + 2 && known_left(&c[..n - k].iter().collect::<String>())) {
        return false;
    }
    if inflected
        || matches!(r, "ening" | "stel" | "stels" | "lens" | "kers")
        || last == 'n' && r == "geld"
        || l.ends_with("ge") && r == "vers"
    {
        return false;
    }
    if last == 'c' || cluster && !matches!((last, r0), ('d' | 't', 'l')) && !(matches!(last, 'd' | 't') && ["rijk", "rood", "rand", "rech", "raad"].iter().any(|x| r.starts_with(x))) {
        return false;
    }
    // a doubled letter after a short vowel is one sound (bakker), unless the vowel is the schwa of -el, -en, -er
    if last == r0 && !is_v(r0) && is_v(before) && !(n >= 3 && is_v(c[n - 3])) && !(matches!((before, last), ('e', 'l' | 'n' | 'r')) && nvowels(l) > 1) {
        return false;
    }
    if is_v(r0) && (r.chars().count() <= 5 || n < 6 && (l.starts_with("ge") || l.starts_with("be"))) {
        return false;
    }
    (real_full_syllable(l) || l.ends_with("en") || l.ends_with("er") || l.ends_with("el"))
        && nvowels(l) > 0
        && (!matches!(last, 'v' | 'z' | 'j' | 'q') || l.ends_with("ij"))
        && !(last == before && !is_v(last))
        && !(nvowels(l) == 1 && last == 'e' && !matches!(before, 'e' | 'i' | 'o'))
}

/// The seam of a compound: before the longest known second member, else after a known first one.
fn seam(w: &str) -> Option<usize> {
    let cuts: Vec<usize> = w.char_indices().map(|x| x.0).collect();
    let n = cuts.len();
    if n < 6 || members().contains_key(w) || endings!(w, NO_SEAM).next().is_some() {
        return None;
    }
    let from = |k: usize| k.max(n.saturating_sub(MEMBER_MAX));
    let loan = endings!(w, LOAN_TAIL).next().is_some();
    let short = |i: usize| {
        let (l, r) = w.split_at(cuts[i]);
        members().get(r) == Some(&0) && ["", "s", "en"].iter().any(|e| l.strip_suffix(e).is_some_and(|x| x.chars().count() >= 3 && is_member(x)))
    };
    if let Some(i) = (from(4)..n - 2).find(|&i| short(i)).or_else(|| (from(3)..n - 2).find(|&i| is_member(&w[cuts[i]..]) && left_ok(&w[..cuts[i]], &w[cuts[i]..]) && !(loan && !known_left(&w[..cuts[i]])))) {
        // a prefix belongs to the second member: ongedierte|bestrijding
        let l = &w[..cuts[i]];
        let bare = ["be", "ge", "ver"].iter().find_map(|p| l.strip_suffix(p)).filter(|x| x.len() > 3 && x.ends_with('e') && nvowels(x) > 1 && !known_left(l));
        return Some(bare.map_or(cuts[i], str::len));
    }
    // a second member with a prefix: levens|onderhoud, aard|verschuiving
    let prefixed = |i: usize| {
        let (l, r) = w.split_at(cuts[i]);
        let pre = ["aan", "uit", "onder", "over", "in", "op", "af", "om", "ver", "be", "ge", "ont"];
        pre.iter().any(|p| r.strip_prefix(p).is_some_and(|x| x.chars().count() >= 4 && is_member(x) && valid_onset(x)))
            && ["", "s", "en", "e"].iter().any(|e| l.strip_suffix(e).is_some_and(is_member))
    };
    if let Some(i) = (from(3)..n.saturating_sub(5)).find(|&i| prefixed(i)) {
        return Some(cuts[i]);
    }
    // a known first member before an unlisted one: arbeids|ethos
    (4..n.saturating_sub(3).min(MEMBER_MAX)).rev().find(|&i| open_right(w, cuts[i])).map(|i| cuts[i])
}

fn open_right(w: &str, at: usize) -> bool {
    let (l, r) = w.split_at(at);
    let (last, r0) = (l.chars().last().unwrap_or('#'), r.chars().next().unwrap_or('#'));
    // perspectief, autoritair, autopsie
    if ["perspe", "autorit", "autops"].iter().any(|x| w.starts_with(x)) {
        return false;
    }
    if is_v(r0) || !valid_onset(r) || !real_full_syllable(r) || last == r0 || last == 'c' || last == 's' && r.starts_with("ch") {
        return false;
    }
    if matches!(last, 'b' | 'd' | 'g' | 'k' | 'p' | 't' | 'f' | 'v') && matches!(r0, 'r' | 'l' | 'h') || matches!(r0, 'n' | 'j') || r.starts_with("tj") || r.starts_with("sj") {
        return false;
    }
    if NOT_A_MEMBER.iter().any(|x| r.starts_with(x)) {
        return false;
    }
    // -ten-, -der-, -kens-: the ending of the first word, not the start of a second
    let c: Vec<char> = r.chars().skip_while(|&x| !is_v(x)).take(3).collect();
    if c.len() > 1 && c[0] == 'e' && matches!(c[1], 'n' | 'r' | 'l' | 'm' | 's') && !c.get(2).is_some_and(|&x| is_v(x)) {
        return false;
    }
    let listed = |x: &str| members().get(x) == Some(&2);
    listed(l) || ["s", "en"].iter().any(|e| l.strip_suffix(e).is_some_and(|x| x.chars().count() >= 4 && listed(x)))
}

/// Seams that the letters show without a word list, for a word that does not start with a prefix: after -heids- -teits- -schaps- -ings-;
/// before -achtig; before zestig, zeventig in a number word, which are said with s there; between two equal consonants
/// after a long vowel (oog|getuige), which Dutch does not write inside one word.
fn plain_seam(w: &str) -> Option<usize> {
    for x in ["heids", "teits", "schaps", "ings"] {
        if let Some(i) = w.find(x) {
            let (l, r) = w.split_at(i + x.len());
            let ok = w[..i].chars().count() >= 3 && nvowels(&w[..i]) > 0 && r.chars().count() >= 3;
            if ok && !r.starts_with(['c', 't', 'p', 'k']) && valid_onset(r) && has_full_syllable(r) {
                return Some(l.len());
            }
        }
    }
    if let Some(i) = w.rfind("achtig") {
        let l = &w[..i];
        if matches!(&w[i + 6..], "" | "e" | "er" | "heid" | "ste" | "st") && l.chars().count() >= 3 && nvowels(l) > 0 && !["kr", "pr", "kl", "acht", "mach", "ent", "ënt", "reus"].iter().any(|x| l.ends_with(x)) {
            return Some(i);
        }
    }
    let c: Vec<(usize, char)> = w.char_indices().collect();
    for k in 2..c.len().saturating_sub(3) {
        let (b, x) = c[k + 1];
        let two: String = [c[k - 2].1, c[k - 1].1].iter().collect();
        // the i of oui is a glide (patrouille)
        let oui = two == "ui" && k > 2 && c[k - 3].1 == 'o';
        if !oui && x == c[k].1 && matches!(x, 'b' | 'd' | 'f' | 'g' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't') && matches!(two.as_str(), "aa" | "ee" | "oo" | "uu" | "oe" | "eu" | "ui" | "ij" | "ei" | "ou" | "au" | "ie") {
            let r = &w[b..];
            if valid_onset(r) && has_full_syllable(r) && !["el", "er", "en"].iter().any(|e| r[x.len_utf8()..].starts_with(e)) {
                return Some(b);
            }
        }
    }
    None
}

/// Phonemize a word with its morphology: prefixes first, then the stem. `|` marks a seam for `finalize`.
const FUNC: &[&str] = &["de", "het", "een", "er", "je", "ze", "we", "me", "te", "en", "u", "ge", "op", "in", "om", "aan", "uit", "bij", "na", "mee", "toe", "af", "weg", "voor", "door", "over", "onder", "tegen"];

fn analyze(w: &str, depth: usize) -> String {
    let p = parts(w, depth);
    static T: OnceLock<Accents> = OnceLock::new();
    let Some(k) = T.get_or_init(|| Accents::parse(include_str!("../data/nl_stress.txt"), syllables)).word(w) else { return p };
    // counted from the end: the i of patiënt has no sound of its own
    let after = syllables(&w.chars().collect::<Vec<_>>()).len() - k;
    let mut p = p.replace(['ˈ', 'ˌ'], "");
    // voltooid: ooi is written with two signs
    let at = nuclei(&p);
    let Some(&at) = at.get(if at.len() > k + after { k } else { at.len().saturating_sub(after) }) else { return p };
    // a weak e is full under the stress: ellˈɛndig, volˈeːdig
    if let Some(rest) = p[at..].strip_prefix('ə') {
        let open = rest.chars().nth(1).is_some_and(|c| "aeiouyɑɛɔɪəø".contains(c));
        p = format!("{}{}{rest}", &p[..at], if open { "eː" } else { "ɛ" });
    }
    p.insert(at, 'ˈ');
    p
}

/// Where the vowels of a word begin.
fn syllables(c: &[char]) -> Vec<usize> {
    let u = units(c);
    (0..u.len()).filter(|&i| u[i].v).map(|i| unit_start(&u, i)).collect()
}

fn parts(w: &str, depth: usize) -> String {
    if let Some(p) = exc().get(w) {
        if depth == 0 || !FUNC.contains(&w) {
            return p.to_string();
        }
    }
    let n = w.chars().count();
    // frequent compound heads whose final -tie would otherwise read as ti- (politiebureau)
    for (head, ph) in TIE_HEADS {
        if let Some(rem) = w.strip_prefix(head) {
            if rem.chars().count() >= 3 && has_full_syllable(rem) && valid_onset(rem) {
                return format!("{ph}{}", secondary(&analyze(rem, depth + 1)));
            }
        }
    }
    if depth < 4 {
        for suf in ["atie", "itie", "utie", "otie", "etie"] {
            if let Some(pos) = w.find(suf) {
                let cut = pos + suf.len();
                let (head, rem) = w.split_at(cut);
                if pos >= 3 && rem.chars().count() >= 3 && !rem.starts_with('k') && !rem.starts_with('s') && valid_onset(rem) && has_full_syllable(rem) {
                    return format!("{}{}", analyze(head, depth + 1), secondary(&analyze(rem, depth + 1)));
                }
            }
        }
    }
    if depth < 4 && n >= 4 {
        for (p, ph) in PREFIX_UNSTRESSED {
            let Some(rem) = w.strip_prefix(p) else { continue };
            if n < 5 && *p != "er" {
                continue;
            }
            if !valid_onset(rem) {
                continue;
            }
            let rc = rem.chars().next().unwrap_or('#');
            let first_ok = !is_v(rc)
                || matches!(rc, 'ë' | 'ï' | 'ö' | 'ü' | 'ä')
                || matches!(*p, "ver" | "her" | "ont" | "er" | "inter")
                || (matches!(*p, "be" | "ge") && matches!(rc, 'a' | 'o'));
            if !first_ok || rem.chars().count() < if *p == "er" { 2 } else { 3 } || !has_full_syllable(rem) || erlijk_tail(rem, false) {
                continue;
            }
            if *p == "er" && !ER_STEMS.iter().any(|s| rem.starts_with(s)) {
                continue;
            }
            // beker, beter, bezig, bevend; on|tevreden
            if *p == "be" && (matches!(rem, "ker" | "kers" | "kertje" | "kertjes" | "ven" | "vend" | "vende") || rem.starts_with("ter") || rem.starts_with("zig"))
                || *p == "ge" && matches!(rem, "vend" | "vende")
                || *p == "ont" && rem.starts_with("evred")
            {
                continue;
            }
            if *p == "ge" && (rem.starts_with("ving") || rem.starts_with("ner")) {
                continue; // om-geving, wet-geving
            }
            // heren|boer, heren|huis are no her-, nor is herberg; genitief, geniaal, genius have the Latin gen-
            if *p == "her" && (rem.starts_with("en") && !rem.starts_with("enig") || rem.starts_with("berg") && !rem.starts_with("bergi")) || *p == "ge" && ["nia", "nit", "niu"].iter().any(|x| rem.starts_with(x)) {
                continue;
            }
            // geologie, geografie, geometrie: the Greek geo-, not ge- + o (geopend, geordend)
            if *p == "ge" && rem.strip_prefix('o').is_some_and(|x| ["log", "graf", "metr", "poli", "fys", "ther", "centr", "morf", "magn", "dri"].iter().any(|y| x.starts_with(y))) {
                continue;
            }
            if *p == "ont" && rem.starts_with('v') {
                return format!("{ph}f{}", analyze(&rem[1..], depth + 1)); // ontvangen: ɔntf
            }
            return format!("{ph}{}", analyze(rem, depth + 1));
        }
        for p in PREFIX_STRESSED {
            let Some(rem) = w.strip_prefix(p) else { continue };
            // meester|schap is no mee + ster, naderen no na + deren
            if !valid_onset(rem) || *p == "mee" && rem.starts_with("ster") || *p == "na" && rem.starts_with("der") || *p == "af" && rem.starts_with("fiche") {
                continue;
            }
            let rc = rem.chars().next().unwrap_or('#');
            if is_v(rc) {
                if !PREFIX_VOWEL_OK.contains(p) {
                    continue;
                }
                // a digraph would have formed across the boundary (mee + r, na + a)
                let pl = p.chars().last().unwrap();
                if is_v(pl) && DIGRAPHS.iter().any(|d| d.starts_with(pl) && d[pl.len_utf8()..].starts_with(base(rc))) {
                    continue;
                }
            }
            if rem.chars().count() < 3 || !has_full_syllable(rem) || erlijk_tail(rem, true) {
                continue;
            }
            // in-nemen, op-peren: across a doubled consonant only a stem with a full vowel counts
            if p.ends_with(rc) && !real_full_syllable(rem) {
                continue;
            }
            let head = match (*p, rem.chars().next().unwrap_or('#')) {
                ("terug", _) => "tərˈɵx".to_string(),
                ("mis", 'd') => "mˈɪz".to_string(),
                // afdeling, afdruk, afdoen with v, else f: afdalen, afdrukken
                ("af", 'd') if rem.starts_with("deling") || matches!(rem, "doen" | "druk" | "drukt" | "drukte" | "drukten") => "ˈɑv".to_string(),
                ("aan", 'k') => "ˈaːŋ".to_string(),
                ("in", 'k') => "ˈɪŋ".to_string(),
                ("on", 'k') => "ˈɔŋ".to_string(),
                // n stays alveolar before the fricative ɣ: ongeluk, aangeven, ingaan
                ("on", 'g') => "ˈɔn".to_string(),
                ("aan", 'g') => "ˈaːn".to_string(),
                ("in", 'g') => "ˈɪn".to_string(),
                _ => stem(p),
            };
            let tail = analyze(rem, depth + 1);
            // a stress-attracting suffix keeps the main stress after a separable prefix: uitgeverij, informeren,
            // ingewikkeld is not (Booij, The Phonology of Dutch: -erij, -eren, -ief, -iteit, -atie carry main stress)
            let strong = ["erij", "erijen", "ief", "ieve", "ieven", "eerd", "eerde", "eerden", "eert", "iteit", "iteiten", "atie", "aties", "isme", "ismen"]
                .iter()
                .any(|x| rem.ends_with(x))
                || rem.strip_suffix("eren").is_some_and(|b| b.chars().count() >= 3 && !eren_schwa(b));
            if strong && tail.contains('ˈ') {
                return format!("{}|{tail}", secondary(&head));
            }
            // mis|doen, af|doen keep the voice their prefix has before d
            let seam = if matches!((*p, rc), ("mis" | "af", 'd')) { "" } else { "|" };
            return format!("{head}{seam}{}", secondary(&tail));
        }
    }
    // -heid / -heden keep the stem intact (zekerheid); h is a morpheme boundary
    for (suf, ph) in [("heden", "heːdən"), ("heids", "hɛɪts"), ("heid", "hɛɪt")] {
        if let Some(stem) = w.strip_suffix(suf) {
            if nvowels(stem) >= 1 {
                return format!("{}|{ph}", analyze(stem, depth + 1));
            }
        }
    }
    if depth < 4 {
        if let Some(i) = ["zestig", "zeventig"].iter().filter_map(|x| w.find(x)).min().filter(|&i| i > 3 && (w[..i].ends_with("en") || w[..i].ends_with("ën"))) {
            let tail = secondary(&analyze(&w[i..], depth + 1));
            return format!("{}|s{}", analyze(&w[..i], depth + 1), &tail[1..]);
        }
        if let Some(i) = plain_seam(w) {
            // the linking s after -ing, -heid is not part of the ending
            let (l, link) = match w[..i].strip_suffix('s') {
                Some(l) if ["heid", "teit", "schap", "ing"].iter().any(|x| l.ends_with(x)) => (l, "s"),
                _ => (&w[..i], ""),
            };
            return format!("{}{link}|{}", analyze(l, depth + 1), secondary(&analyze(&w[i..], depth + 1)));
        }
        if let Some(i) = seam(w) {
            let l = &w[..i];
            let mut a = analyze(l, depth + 1);
            // for|meel, favo|riet, digi|tale: a loan with a stressed ending that looks like a word, when the first part is none
            if LOAN_MEMBER.contains(&&w[i..]) && !["", "s", "en"].iter().any(|e| l.strip_suffix(e).is_some_and(is_member)) {
                let one = stem(w);
                if one.find('ˈ').is_some_and(|k| nuclei(&one[..k]).len() == nuclei(&a).len()) {
                    return one;
                }
            }
            let b = analyze(&w[i..], depth + 1);
            // daar|achter, inder|tijd: these adverbs have the stress on the second part
            if depth == 0 && ["daar", "waar", "hier", "naar", "der", "inder", "dit"].contains(&l) && b.contains('ˈ') {
                return format!("{}|{b}", a.replace('ˈ', ""));
            }
            // wel|vaart, zij|kant: a weak word has the stress as a first part
            if !a.contains('ˈ') && let Some(&k) = nuclei(&a).first() {
                a.insert(k, 'ˈ');
            }
            return format!("{a}|{}", secondary(&b));
        }
    }
    stem(w)
}

// ---------------------------------------------------------------- letter groups

#[derive(Clone, Debug)]
struct U {
    v: bool,
    /// letters, accents stripped
    s: String,
    /// the accented/diaeresis letter the group starts with, or ' '
    acc: char,
}

const DIGRAPHS: &[&str] = &[
    "eeuw", "ieuw", "aai", "ooi", "oei", "eau", "ouw", "auw", "ieu", "aa", "ee", "oo", "uu", "ie", "oe", "eu", "ui", "ij",
    "ei", "ou", "au", "ai", "oi", "uw", "ay", "ey", "oy", "uy",
];

fn base(c: char) -> char {
    match c {
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'ï' | 'î' | 'í' => 'i',
        'ö' | 'ô' | 'ó' => 'o',
        'ü' | 'û' | 'ú' => 'u',
        'ä' | 'â' | 'á' | 'à' => 'a',
        _ => c,
    }
}

/// Split a word into vowel and consonant letter groups.
fn units(c: &[char]) -> Vec<U> {
    let mut out: Vec<U> = Vec::with_capacity(c.len());
    groups(c, |v, g| {
        let acc = if v && base(g[0]) != g[0] { g[0] } else { ' ' };
        out.push(U { v, s: g.iter().map(|&x| if v { base(x) } else { x }).collect(), acc });
    });
    out
}

/// The groups of [`units`], each with whether it is one of vowels.
fn groups(c: &[char], mut group: impl FnMut(bool, &[char])) {
    let n = c.len();
    let at = |k: usize| -> char { if k < n { c[k] } else { '#' } };
    // y is a consonant word-initially before a vowel and between vowels; u after q is a consonant
    let is_cons = |k: usize| -> bool {
        let ch = c[k];
        if !is_v(ch) {
            return true;
        }
        if ch == 'y' && is_v(at(k + 1)) && (k == 0 || is_v(c[k - 1])) {
            return true;
        }
        ch == 'u' && k > 0 && c[k - 1] == 'q'
    };
    let mut i = 0;
    while i < n {
        if is_cons(i) {
            let start = i;
            while i < n && is_cons(i) {
                i += 1;
            }
            group(false, &c[start..i]);
            continue;
        }
        let ch = c[i];
        let mut taken = 1;
        // -eum (museum): e + u, not eu
        let eum = ch == 'e' && at(i + 1) == 'u' && at(i + 2) == 'm' && i + 3 == n && i >= 2;
        let ieu = ch == 'i' && at(i + 1) == 'e' && ((at(i + 2) == 'u' && at(i + 3) != 'w' && i + 3 < n) || at(i + 2) == 'e');
        if !eum && !ieu {
            // (the first letter may have an accent; a later one must be plain: a diaeresis starts a new group)
            let b = base(ch);
            let digraph = DIGRAPHS.iter().map(|d| d.as_bytes()).find(|d| {
                char::from(d[0]) == b
                    && i + d.len() <= n
                    && d[1..].iter().zip(&c[i + 1..]).all(|(&x, &y)| char::from(x) == y)
                    // a y before a vowel is a consonant (mayo), a u after q too
                    && !(d.ends_with(b"y") && is_v(at(i + d.len())))
            });
            taken = digraph.map_or(1, |d| d.len());
        }
        group(true, &c[i..i + taken]);
        i += taken;
    }
}

/// How many consonant "slots" a cluster fills for syllable weight.
fn weight(cl: &str) -> usize {
    let c: Vec<char> = crate::chars::vec(&cl);
    let mut i = 0;
    let mut w = 0;
    while i < c.len() {
        let two: String = c[i..(i + 2).min(c.len())].iter().collect();
        let three: String = c[i..(i + 3).min(c.len())].iter().collect();
        if three == "sch" {
            w += 3;
            i += 3;
        } else if matches!(two.as_str(), "ch" | "ng" | "nk" | "ck" | "sj" | "tj" | "dj") {
            w += 2;
            i += 2;
        } else if matches!(two.as_str(), "th" | "ph" | "qu") {
            w += 1;
            i += 2;
        } else if c[i] == 'x' {
            w += 2;
            i += 1;
        } else {
            w += 1;
            i += 1;
        }
    }
    w
}

/// Is a vowel followed by this cluster in an open syllable?
fn open_before(cl: &str, next_vowel: bool) -> bool {
    let w = weight(cl);
    if w == 0 {
        return true;
    }
    if !next_vowel {
        return false;
    }
    if w == 1 {
        return true;
    }
    // loan clusters: C + r, and b/p/k/g/f + l (zebra, publiek), but not tl/dl (atlas)
    let c: Vec<char> = crate::chars::vec(&cl);
    if c.len() == 2 {
        let (a, b) = (c[0], c[1]);
        if b == 'r' && matches!(a, 'b' | 'd' | 'g' | 'k' | 'p' | 't' | 'f' | 'v' | 'c') {
            return true;
        }
        if b == 'l' && matches!(a, 'b' | 'p' | 'k' | 'f' | 'c') {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------- stem rules

/// Stress-attracting suffixes: (suffix, index of the stressed vowel group counted from the end).
const STRESS_SUFFIX: &[(&str, usize)] = &[
    ("iches", 2), ("iche", 2), ("erings", 2), ("erne", 2), ("elle", 2), ("ette", 2), ("esse", 2), ("enne", 2),
    ("ië", 3), ("iteiten", 2), ("iteit", 1), ("aties", 2), ("atie", 2), ("ische", 3), ("isch", 2), ("ismen", 2), ("isme", 2),
    ("ect", 1), ("ecten", 2), ("uct", 1), ("ucten", 2), ("ict", 1), ("icten", 2), ("iëren", 2), ("ures", 2), ("fases", 2), ("kanen", 2), ("ianen", 2), ("biel", 1), ("fiel", 1), ("tiel", 1),
    ("isten", 2), ("ist", 1), ("uren", 2), ("uur", 1), ("eringen", 3), ("ering", 2), ("eren", 2), ("erijen", 2), ("erij", 1),
    ("cratieën", 2), ("cratie", 1), ("ties", 2), ("tie", 2), ("sies", 2), ("sie", 2), ("cie", 2), ("ieën", 2), ("ieuze", 2), ("ieus", 1), ("ieke", 2),
    ("iek", 1), ("iers", 1), ("ier", 1), ("eel", 1), ("ele", 2), ("eurs", 1), ("eur", 1), ("euse", 2), ("euze", 2),
    ("eus", 1), ("onen", 2), ("oon", 1), ("aal", 1), ("ale", 2), ("aten", 2), ("aat", 1), ("ine", 2), ("ijnen", 2),
    ("ijn", 1), ("ein", 1), ("oenen", 2), ("oen", 1), ("eau", 1), ("ese", 2), ("ees", 1), ("eten", 2), ("eet", 1),
    ("anten", 2), ("ant", 1), ("enten", 2), ("ent", 1), ("istente", 2), ("petente", 2), ("potente", 2), ("quente", 2), ("llente", 2), ("manente", 2), ("minente", 2), ("gente", 2), ("cente", 2), ("dente", 2), ("ijen", 2), ("ij", 1), ("aire", 2), ("air", 1), ("age", 2),
    ("ade", 2), ("ure", 2), ("ose", 2), ("oot", 1), ("oom", 1), ("iet", 1), ("ique", 2), ("ie", 1),
    // adjectives in -ief (creatief, actief) and the participles of the stressed -eren verbs (gecontroleerd)
    ("ieven", 2), ("ieve", 2), ("ief", 1), ("eerden", 2), ("eerde", 2), ("eerd", 1), ("eert", 1),
    // Romance -es (proces, adres, succes) and the stressed feminine -es (prinses, lerares), with the plural -essen
    ("essen", 2), ("es", 1),
    ("çoof", 1), ("çofen", 2), ("çofe", 2), ("çoom", 1), ("çomen", 2),
];

/// Nouns in -rie with the stress on the vowel before it (serie, historie), without the -ie; the others have it on the ending (galerie, theorie).
const PENULT_RIE: &[&str] = &["ser", "mater", "bacter", "arter", "inister", "myster", "mister", "histor", "sistor", "glor", "memor", "victor", "por"];
const FINAL_SERIE: &[&str] = &["tisser", "rasser", "rosser", "fiser"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Full,
    Schwa,
    Ig,
    Lijk,
}

/// Rewrite loan spellings whose sound is not derivable letter by letter (ti/ci + vowel -> ʃ).
fn rewrite(w: &str) -> String {
    let kr;
    let w = if let Some(r) = w.strip_prefix("chris") {
        kr = format!("kris{r}");
        kr.as_str()
    } else {
        w
    };
    let c: Vec<char> = crate::chars::vec(&w);
    let n = c.len();
    let mut out = String::with_capacity(n + 2);
    let mut i = 0;
    let at: Vec<usize> = w.char_indices().map(|x| x.0).collect();
    // the word from letter `i` on
    let rest = |i: usize| &w[at[i]..];
    while i < n {
        let rest = rest(i);
        let prev = if i > 0 { c[i - 1] } else { '#' };
        let prev_ok = (i > 0 && prev != 's') || (i == 0 && rest.starts_with("tio"));
        if rest.starts_with("ssio") {
            out.push_str("ʃʃ");
            i += 3;
            continue;
        }
        if prev_ok && (c[i] == 't' || c[i] == 'c') && i + 2 < n && c[i + 1] == 'i' {
            // (t or c and i)
            let after = &rest[2..];
            let sh = after.starts_with('a')
                || after.starts_with('o')
                || after.starts_with("ee")
                || after.starts_with("eu")
                || after.starts_with("ël")
                || (c[i] == 't' && after.starts_with("ënt"));
            // but not -tie(s)/-cie(s) and not ti + vowel digraphs like "tieu(w)"
            if sh && !after.starts_with("ieu") {
                out.push('ʃ');
                if after.starts_with("ënt") {
                    out.push('ʃ'); // pa-tiënt: the a stays short
                }
                i += 2;
                continue;
            }
        }
        if rest.starts_with("sion") && prev_ok && !after_vowel(&c, i) {
            out.push_str("ʃon");
            i += 4;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn after_vowel(c: &[char], i: usize) -> bool {
    i > 0 && is_v(c[i - 1])
}

/// Old spellings of names: ae is aa (Haelen, Lockaert), the j of aaij, ooij, uij, eij is part of the glide (Ravenswaaij,
/// Kuijpers); and the linking -en- before gr (kolen|gruis), where ng is not one sound (written ĝ here).
fn old_letters(w: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&w);
    let n = c.len();
    let vowel = |k: usize| k < n && matches!(c[k], 'a' | 'e' | 'i' | 'o' | 'u');
    let mut out = String::with_capacity(w.len());
    let mut i = 0;
    while i < n {
        let two = |a: char, b: char| c[i] == a && i + 1 < n && c[i + 1] == b;
        if two('a', 'e') && i + 2 < n && !is_v(c[i + 2]) && c[i + 2] != 'x' && !(i > 0 && (vowel(i - 1) || c[i - 1] == 'q')) {
            out.push_str("aa");
            i += 2;
        } else if two('i', 'j') && i > 0 && (matches!(c[i - 1], 'u' | 'e') || i > 1 && matches!((c[i - 2], c[i - 1]), ('a', 'a') | ('o', 'o'))) {
            out.push('i');
            i += 2;
        } else if two('n', 'g') && i > 2 && c[i - 1] == 'e' && !vowel(i - 2) && i + 3 < n && c[i + 2] == 'r' && vowel(i + 3) {
            out.push_str("nĝ");
            i += 2;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Greek and Latin first elements that end in a vowel: an s after them starts the second one and stays voiceless
/// (biseks, para|siet, dino|saurus).
const NEOCLASSICAL: &[&str] = &[
    "mono", "auto", "foto", "micro", "macro", "tele", "bio", "neo", "retro", "anti", "hyper", "super", "metro", "homo", "hetero", "para", "pseudo", "psycho",
    "elektro", "radio", "video", "kilo", "mini", "multi", "semi", "euro", "aero", "agro", "hydro", "thermo", "geo", "astro", "cardio", "neuro", "proto",
    "poly", "ultra", "infra", "extra", "contra", "turbo", "crypto", "dino",
];

/// Is ou the French u here (route, tour, coup, boulevard, douche, camouflage)? Dutch has its own ou before d, t, w, s, k.
fn french_ou(before: &str, cd: &str, after: &str, has_next: bool) -> bool {
    matches!(cd.chars().next(), Some('r' | 'p' | 'l' | 'v' | 'b' | 'f' | 'q' | 'g'))
        || matches!(cd, "ch" | "ss" | "k")
        || cd == "s" && has_next && ["sin", "sel", "sia"].iter().any(|x| after.starts_with(x))
        || before.ends_with('r') && (after.starts_with("te") || after.starts_with("ti"))
}

fn stem(w: &str) -> String {
    let w = rewrite(&old_letters(w));
    let c: Vec<char> = crate::chars::vec(&w);
    let u = units(&c);
    let vi: Vec<usize> = (0..u.len()).filter(|&k| u[k].v).collect();
    let m = vi.len();
    if m == 0 {
        // no vowel letters: an abbreviation read letter by letter (sms, dvd)
        let names = LETTERS.unwrap();
        let mut out = String::new();
        for (i, ch) in c.iter().enumerate() {
            if ch.is_ascii_lowercase() {
                let name = names[*ch as usize - 'a' as usize];
                if i + 1 == c.len() {
                    let (a, b) = name.split_at(name.find(|x: char| "aeiouyɛɔɪɵəø".contains(x)).unwrap_or(0));
                    out.push_str(a);
                    out.push('ˈ');
                    out.push_str(b);
                } else {
                    out.push_str(name);
                }
            }
        }
        return out;
    }
    let letters = |k: usize| -> &str { u[vi[k]].s.as_str() };
    let coda = |k: usize| -> &str { if vi[k] + 1 < u.len() && !u[vi[k] + 1].v { u[vi[k] + 1].s.as_str() } else { "" } };
    let onset = |k: usize| -> &str { if vi[k] > 0 && !u[vi[k] - 1].v { u[vi[k] - 1].s.as_str() } else { "" } };
    let before = |k: usize| -> String { c[..unit_start(&u, vi[k])].iter().collect() };
    let plain_e = |k: usize| -> bool {
        // ë before a closing r is a schwa too (Australiër, Hebreeër, Arriërveld); before r + vowel it is the stressed eː of -ëren
        let er_close = coda(k).starts_with('r') && !(coda(k) == "r" && k + 1 < m);
        letters(k) == "e" && (u[vi[k]].acc == ' ' || (u[vi[k]].acc == 'ë' && (coda(k).is_empty() || coda(k).starts_with('n') || er_close)))
    };

    // -- trailing chain of unstressed syllables (-en, -er, -el, -ig, -lijk, -eren …)
    let mut kind = vec![K::Full; m];
    let last_e_open = plain_e(m - 1) && coda(m - 1).is_empty();
    let mut ing_at: Option<usize> = None;
    let mut ij_at: Option<usize> = None;
    let mut k = m - 1;
    while k > 0 {
        let cd = coda(k);
        let last = k == m - 1;
        let on = onset(k);
        let next_schwa = !last && (kind[k + 1] != K::Full || ing_at == Some(k + 1));
        // -ing / -ingen is unstressed but not a schwa: the chain continues past it (ver-eni-ging)
        let plural = k + 2 == m && kind[m - 1] == K::Schwa && cd.is_empty() && coda(m - 1) == "n"; // boerderijen
        if letters(k) == "ij" && (last || plural) && on.ends_with('r') && k >= 2 {
            ij_at = Some(k);
            k -= 1;
            continue;
        }
        let nis = letters(k) == "i" && on.ends_with('n') && (cd == "s" || (cd == "ss" && !last)) && (last || kind[k + 1] == K::Schwa) && k >= 2;
        if ((letters(k) == "i" && cd.starts_with("ng")) || nis) && (last || kind[k + 1] == K::Schwa) && k >= 1 {
            ing_at = Some(k);
            k -= 1;
            continue;
        }
        let tail_kind = if plain_e(k) {
            let erij = cd == "r" && ij_at == Some(k + 1);
            let is_tail = if last {
                final_schwa(on, cd)
            } else if cd == "r" && kind[k + 1] == K::Ig {
                true // -erig: huiverig, slaperig
            } else {
                (next_schwa || erij)
                    // -erlijk: the e before r + lijk is a schwa (meesterlijk, innerlijk, herderlijk)
                    && (matches!(cd, "r" | "l" | "n" | "tj") || (matches!(cd, "ll" | "rl") && !last && kind[k + 1] == K::Lijk))
                    && !(cd == "r" && ((kind[k + 1] == K::Schwa && coda(k + 1) != "") || ing_at == Some(k + 1)) && !eren_schwa(&before(k)))
                    // -ele is mostly the inflected loan suffix -eel (originele); native -ele words are listed
                    && !(cd == "l" && last_e_open && k + 2 == m && m >= 3 && !ELE_NATIVE.iter().any(|x| w.ends_with(x)))
            };
            if is_tail { Some(K::Schwa) } else { None }
        } else if letters(k) == "i" && u[vi[k]].acc == ' ' && cd.starts_with('g') {
            let ig = (last && matches!(cd, "g" | "gs" | "gst" | "gt" | "gd"))
                || (next_schwa && matches!(cd, "g" | "gst" | "gd"))
                || (!last && cd == "g" && ing_at == Some(k + 1));
            if ig { Some(K::Ig) } else { None }
        } else if letters(k) == "ij" && on.ends_with('l') && cd.starts_with('k') {
            let b = before(k);
            let ok = ((last && matches!(cd, "k" | "ks" | "kst")) || (next_schwa && matches!(cd, "k" | "kst")))
                && b != "ge"
                && b.chars().any(is_v);
            if ok { Some(K::Lijk) } else { None }
        } else {
            None
        };
        let Some(tk) = tail_kind else { break };
        kind[k] = tk;
        k -= 1;
    }

    // -- stress
    let mut stress: Option<usize> = None;
    let wb: String = c.iter().map(|&x| if x == 'ë' { x } else { base(x) }).collect();
    // galerˈie, hysterˈie, theorˈie, but sˈerie, histˈorie
    let penult = |b: &str| PENULT_RIE.iter().any(|x| b.ends_with(x)) && !FINAL_SERIE.iter().any(|x| b.ends_with(x));
    if m >= 2 && wb.strip_suffix('s').unwrap_or(&wb).strip_suffix("ie").is_some_and(penult) {
        stress = Some(m - 2);
    }
    for (suf, from_end) in STRESS_SUFFIX.iter().filter(|_| stress.is_none()) {
        // compounds of brief, dief, lief (liefdesbrief)
        if *suf == "ief" && ["brief", "dief", "elief"].iter().any(|x| w.ends_with(x)) && w != "relief" {
            continue;
        }
        if wb.len() <= suf.len() + 1 || !wb.ends_with(suf) {
            continue;
        }
        if *from_end >= m {
            break;
        }
        let cand = m - from_end;
        if cand == 0 {
            break;
        }
        if *suf == "es" && (m < 2 || wb.ends_with("jes") || wb.ends_with("ges") || wb.ends_with("ees") || wb.ends_with("ies")) {
            break; // diminutive plural -tjes, native dinges; ee / ie are other vowels
        }
        if *suf == "essen" && m < 3 {
            break;
        }
        if *suf == "ië" {
            if kind[cand] != K::Full {
                break;
            }
        } else if *suf == "ie" || *suf == "ieën" {
            if !(letters(m - 1) == "ie" || (*suf == "ieën" && m >= 2 && letters(m - 2) == "ie")) {
                break;
            }
            if before(m - 1).ends_with('l') {
                break;
            }
        } else if kind[cand] != K::Full {
            break;
        }
        stress = Some(cand);
        break;
    }
    if u[vi[m - 1]].acc == 'é' {
        stress = Some(m - 1);
    }
    let stress = stress.unwrap_or_else(|| (0..m).find(|&k| kind[k] == K::Full).unwrap_or(0));
    if kind[stress] != K::Full {
        kind[stress] = K::Full;
    }

    // -- emit
    let mut out = String::new();
    let mut prev_reduced = false;
    for (idx, un) in u.iter().enumerate() {
        if !un.v {
            let prev_v = idx > 0;
            let next_v = idx + 1 < u.len();
            let next_letters: &str = if next_v { u[idx + 1].s.as_str() } else { "" };
            let first = idx == 0;
            let last = idx + 1 == u.len();
            let mut s: String = un.s.clone();
            let head: String = u[..idx].iter().map(|x| x.s.as_str()).collect();
            let tail: String = u[idx + 1..].iter().map(|x| x.s.as_str()).collect();
            // -tie / -ties: t -> ts after a vowel, s after a consonant; -sie after r/n -> zi
            let final_ie = next_v
                && ((next_letters == "ie" && (idx + 2 == u.len() || (idx + 3 == u.len() && u[idx + 2].s == "s")))
                    || (next_letters == "i" && idx + 3 == u.len() && u[idx + 2].acc == 'ë'));
            if final_ie {
                if s.ends_with('t') && !s.ends_with("st") {
                    s.pop();
                    s.push_str(if prev_v && s.is_empty() { "ts" } else { "s" });
                } else if s == "rs" && !first {
                    s.pop();
                    s.push('z');
                }
            }
            let prev_letters: &str = if prev_v { u[idx - 1].s.as_str() } else { "" };
            // -isch(e): sch -> s, the i stays i
            let ischer = next_letters == "e" && idx + 3 == u.len() && matches!(u[idx + 2].s.as_str(), "r" | "rs");
            if s.starts_with("sch") && prev_v && prev_letters == "i" && (last || (next_letters == "e" && idx + 2 == u.len()) || ischer) {
                out.push('s');
                out.push_str(&cons(&s[3..], Ctx { prev_v: false, next_v, first: false, last, next_letters, prev_letters: "", before: "", after: "" }));
                continue;
            }
            if s == "gn" && prev_v && ((next_letters == "e" && idx + 2 == u.len()) || (next_letters == "ie" && idx + 2 == u.len())) {
                out.push_str("nj");
                continue;
            }
            // -age (massage, percentage): g -> ʒ in words of three or more syllables
            if s == "g" && prev_letters == "a" && m >= 3 && (next_letters == "e" && (idx + 2 == u.len() || (idx + 3 == u.len() && u[idx + 2].s == "s"))) {
                out.push('ʒ');
                continue;
            }
            out.push_str(&cons(&s, Ctx { prev_v, next_v, first, last, next_letters, prev_letters, before: &head, after: &tail }));
            continue;
        }
        let k = vi.iter().position(|&x| x == idx).unwrap();
        let cd = coda(k);
        let has_next = k + 1 < m;
        let open = open_before(cd, has_next);
        let l = un.s.as_str();
        let stressed = k == stress;
        let hiatus = has_next && cd.is_empty();
        let mut ph: String = match kind[k] {
            K::Schwa | K::Ig | K::Lijk => "ə".to_string(),
            // -ig- before a consonant of an ending or a second member: beledigbaar, heiligschennis
            K::Full if l == "i" && k >= 1 && !stressed && has_next && !onset(k).is_empty() && cd.starts_with('g') && matches!(cd.chars().nth(1), Some('b' | 's' | 'v' | 'j' | 't' | 'd')) => "ə".to_string(),
            K::Full => {
                if plain_e(k) {
                    let next_i = k + 1 < m && letters(k + 1).starts_with('i');
                    let next_ing = ing_at == Some(k + 1);
                    // before -isch, -isme, -ist, -iek the syllable is open and full: magnetisch, hellenisme
                    let romance = open && cd.chars().count() == 1 && {
                        let r: String = c[unit_start(&u, idx) + 2..].iter().collect();
                        ["isch", "isme", "ist", "iek"].iter().any(|x| r.starts_with(x))
                    };
                    if l == "e" && k + 2 == m && k > 0 && stress == m - 1 && letters(m - 1) == "ie" && coda(m - 1).is_empty() && cd == "r" {
                        "ə".to_string() // galerie, hysterie
                    } else if cd == "rg" && w.ends_with("bergen") {
                        "ɛ".to_string() // Albergen, as berg
                    } else if hiatus || romance && k > 0 && k + 1 < m && !stressed {
                        "eː".to_string()
                    } else {
                        // a Latin prefix is not a stem: no linker after con-/com-/dis-/ex-/pro-/trans- (consensus, condensator)
                        let latin_prefix = k == 1 && ["con", "com", "kon", "kom", "dis", "ex", "pro", "trans"].iter().any(|p| wb.starts_with(p));
                        e_quality(k, m, stressed, open, &kind, cd, next_i, next_ing, prev_reduced, k > 0 && k - 1 == stress && !latin_prefix)
                    }
                } else if l == "ou" && french_ou(&before(k), cd, &c[unit_start(&u, idx) + 2..].iter().collect::<String>(), has_next) {
                    "u".to_string()
                } else if l == "y" && (matches!(cd, "c" | "t" | "l" | "sc" | "s") || ["ch", "cl", "ss", "st"].iter().any(|x| cd.starts_with(x)) && cd != "st") {
                    "i".to_string() // y is i in a closed syllable too: psychose, systeem, acryl
                } else if l == "i" && cd == "ch" && ["iche", "iches"].iter().any(|x| wb.ends_with(x)) {
                    "i".to_string() // affiche, cliché
                } else if l == "ai" && cd.starts_with('r') {
                    "ɛː".to_string()
                } else if l == "i" && cd.starts_with("sch") && (!has_next || (k + 2 == m && kind[k + 1] == K::Schwa)) {
                    "i".to_string()
                } else {
                    vowel(l, open, un.acc).to_string()
                }
            }
        };
        prev_reduced = ph == "ə";
        if hiatus {
            // glide into the next vowel: ide-j-aal, draai-j-en, mooi-j-er, nieu-ʋ-e
            match l {
                // nieuwe has the glide ʋ, other words keep the diphthong (vernieuwen, Nieuwegein)
                "ieuw" if w == "nieuwer" || w == "nieuwere" || w.ends_with("nieuwe") => {
                    ph.pop();
                    ph.push('ʋ');
                }
                "e" | "ee" if letters(k + 1).starts_with('a') => ph.push('j'),
                "aai" | "ooi" | "oei" => {
                    ph.pop();
                    ph.push('j');
                }
                _ => {}
            }
        }
        if stressed {
            out.push('ˈ');
        }
        out.push_str(&ph);
    }
    out
}

fn unit_start(u: &[U], idx: usize) -> usize {
    u[..idx].iter().map(|x| x.s.chars().count()).sum()
}

/// Is a word-final `e` syllable with this coda a schwa (-el, -en, -er, -es …)?
fn final_schwa(onset: &str, coda: &str) -> bool {
    let last = onset.chars().last().unwrap_or('#');
    match coda {
        "" | "n" | "r" | "nd" | "rd" | "rs" | "ls" | "ms" | "rt" | "nds" | "rds" | "lds" | "nts" | "tj" | "tjs" => true,
        "m" => last != 'h',
        "nt" => last == 'k',
        "l" => !matches!(last, 'c' | 'w' | 'n' | '#'),
        "s" => {
            let oc: Vec<char> = crate::chars::vec(&onset);
            match oc.len() {
                0 => false,
                1 => !matches!(oc[0], 'r' | 'c' | 's'),
                n if oc[n - 1] == 'j' => true,
                _ => oc[oc.len() - 1] == oc[oc.len() - 2] && oc[oc.len() - 1] != 'c',
            }
        }
        "ns" => !matches!(last, 'm' | 'p' | 'l') && !onset.ends_with("gr"),
        "ld" => !matches!(last, 'v' | 'g' | 'w' | 'h'),
        "lt" => !matches!(last, 'v' | 'b'),
        _ => false,
    }
}

/// Quality of a full (non-tail) `e`.
#[allow(clippy::too_many_arguments)]
fn e_quality(k: usize, m: usize, stressed: bool, open: bool, kind: &[K], cd: &str, next_i: bool, next_ing: bool, prev_reduced: bool, prev_stressed: bool) -> String {
    if k == 0 || stressed || k == m - 1 {
        return (if open { "eː" } else { "ɛ" }).to_string();
    }
    // medial unstressed
    if open {
        let next_final_tail = k + 1 == m - 1 && (kind[k + 1] != K::Full || next_ing);
        if next_final_tail || (cd == "r" && next_i) {
            return "eː".to_string();
        }
        return "ə".to_string();
    }
    let c0 = cd.chars().next().unwrap_or('#');
    let c1 = cd.chars().nth(1).unwrap_or('#');
    // a closed er/el/en syllable is reduced after a full syllable (Nederland, boekenkast),
    // not after a reduced one (medewerker)
    if prev_reduced && matches!(cd.chars().next(), Some('r' | 'l')) {
        return "ɛ".to_string();
    }
    if c0 == c1 {
        return "ɛ".to_string();
    }
    match c0 {
        'r' | 'l' => "ə".to_string(),
        'm' => (if matches!(c1, 'b' | 'p') { "ɛ" } else { "ə" }).to_string(),
        'n' => {
            let next_tail = kind[k + 1] != K::Full;
            let loan = matches!(cd, "nt" | "ns" | "nc" | "nz" | "ntr" | "nts" | "nsi");
            // a linking -en- right after the stressed syllable, before s/z (wapensysteem, koeiensap): the n is part of the
            // linker, not of a loan cluster -ens-/-enz- (an -ent- after the stress is often a stem: student, centrum)
            let linker = prev_stressed && (cd.starts_with("ns") || cd.starts_with("nz")) && !cd.starts_with("nst");
            (if cd.starts_with("ng") || (loan && !linker && !(next_tail && matches!(cd, "nd" | "ns"))) { "ɛ" } else { "ə" }).to_string()
        }
        // the linker -es- right after the stressed syllable (damesmantel, bijltjesdag): ə; -est-/-esp-/-esk- stay full (loan clusters)
        's' if prev_stressed && !matches!(c1, 't' | 'p' | 'k' | 's') => "ə".to_string(),
        _ => "ɛ".to_string(),
    }
}

/// Phones of a vowel group.
fn vowel(l: &str, open: bool, acc: char) -> &'static str {
    match acc {
        'é' => return "eː",
        'è' => return "ɛ",
        'ê' => return "ɛː",
        _ => {}
    }
    match l {
        "a" => if open { "aː" } else { "ɑ" },
        "e" => if open { "eː" } else { "ɛ" },
        "i" => if open { "i" } else { "ɪ" },
        "o" => if open { "oː" } else { "ɔ" },
        "u" => if open { "y" } else { "ɵ" },
        "y" => if open { "i" } else { "ɪ" },
        "aa" => "aː",
        "ee" => "eː",
        "oo" => "oː",
        "uu" => "y",
        "ie" => "i",
        "oe" => "u",
        "eu" => "øː",
        "ui" | "uy" => "œy",
        "ij" | "ei" => "ɛɪ",
        "ou" | "au" | "ouw" | "auw" => "ʌʊ",
        "aai" => "aːi",
        "ooi" => "oːi",
        "oei" => "ui",
        "eeuw" => "eːw",
        "ieuw" => "iw",
        "uw" => "yw",
        "eau" => "oː",
        "ai" | "ay" => "eː",
        "ey" => "ɛɪ",
        "oi" | "oy" => "ɔi",
        "ieu" => "jøː",
        _ => "ə",
    }
}

// ---------------------------------------------------------------- consonants

struct Ctx<'a> {
    prev_v: bool,
    next_v: bool,
    first: bool,
    last: bool,
    next_letters: &'a str,
    prev_letters: &'a str,
    /// the letters of the word before and after the group
    before: &'a str,
    after: &'a str,
}

/// Phones of a consonant letter group (voicing is settled later in `finalize`).
fn cons(s: &str, cx: Ctx) -> String {
    let c: Vec<char> = crate::chars::vec(&s);
    let n = c.len();
    let at = |k: usize| -> char { if k < n { c[k] } else { '#' } };
    let front_next = cx.next_v && cx.next_letters.starts_with(|x: char| matches!(x, 'e' | 'i' | 'y'));
    let mut out = String::new();
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let nx = at(i + 1);
        let n2 = at(i + 2);
        match ch {
            's' => {
                if nx == 'c' && n2 == 'h' {
                    out.push_str(if cx.last && i + 3 == n { "s" } else { "sx" });
                    i += 3;
                    continue;
                }
                if nx == 'j' {
                    out.push('ʃ');
                    i += 2;
                    continue;
                }
                if nx == 'h' && cx.first {
                    out.push('ʃ');
                    i += 2;
                    continue;
                }
                if nx == 'h' && i + 2 == n && (cx.last || cx.next_letters.starts_with('i')) {
                    out.push('ʃ');
                    i += 2;
                    continue;
                }
                let diph = matches!(cx.prev_letters, "ei" | "ij" | "ui" | "ou" | "au" | "ouw" | "auw" | "aai" | "ooi" | "oei" | "eeuw" | "ieuw" | "uw" | "ai" | "oi" | "uy" | "ay" | "ey" | "oy");
                let ese = cx.prev_letters == "ee" && cx.next_letters == "e";
                if n == 1 && cx.prev_v && cx.next_v && !cx.first && !diph && !ese && !NEOCLASSICAL.contains(&cx.before) {
                    out.push('z');
                } else {
                    out.push('s');
                }
            }
            'c' => {
                if nx == 'h' {
                    if cx.first && i == 0 {
                        // chl-/chr- (chloor, chronisch) are Greek x; christ- is rewritten to krist- in `rewrite`
                        out.push(if matches!(n2, 'r' | 'l') { 'x' } else { 'ʃ' });
                    } else if i > 0 && c[i - 1] == 't' || n == 2 && cx.prev_letters == "i" && matches!(cx.after, "e" | "es") {
                        out.push('ʃ'); // match; affiche, postiche
                    } else {
                        out.push('x');
                    }
                    i += 2;
                    continue;
                }
                if nx == 'k' {
                    i += 1;
                    continue;
                }
                if nx == 'c' {
                    out.push('k');
                    i += 1;
                    continue;
                }
                let front = i + 1 == n && front_next;
                out.push(if front { 's' } else { 'k' });
            }
            'ĝ' => out.push('ɣ'),
            'g' => {
                if nx == 'h' {
                    out.push('ɣ');
                    i += 2;
                    continue;
                }
                out.push('ɣ');
            }
            'n' => {
                if nx == 'g' {
                    out.push('ŋ');
                    // loans: congres, mangrove, mango, Hongarije keep the g
                    if i + 2 == n && cx.next_letters.starts_with(|x: char| matches!(x, 'a' | 'o' | 'u')) || n2 == 'r' && matches!(cx.before, "co" | "ko" | "ma") {
                        out.push('ɣ');
                    }
                    i += 2;
                    continue;
                }
                if matches!(nx, 'k' | 'x' | 'q') || (nx == 'c' && !(i + 2 == n && front_next) && n2 != 'h') {
                    out.push('ŋ');
                } else {
                    out.push('n');
                }
            }
            't' => {
                // th is t in loans (synthese, ortho-); t + h at a seam keeps both (Houthem, vasthoudend)
                let rest = || format!("{}{}", c[i + 2..].iter().collect::<String>(), cx.after);
                if nx == 'h' && (i == 0 || !(rest() == "em" || ["oud", "ui", "oe", "orst", "ar", "al", "an", "ist", "oo", "ei", "am"].iter().any(|x| rest().starts_with(x)))) {
                    out.push('t');
                    i += 2;
                    continue;
                }
                if nx == 's' && n2 == 'j' {
                    out.push_str("tʃ");
                    i += 3;
                    continue;
                }
                out.push('t');
            }
            'p' => {
                if nx == 'h' {
                    out.push('f');
                    i += 2;
                    continue;
                }
                out.push('p');
            }
            'q' => {
                out.push_str("kʋ");
                if nx == 'u' {
                    i += 1;
                }
            }
            'x' => out.push_str("ks"),
            'w' => out.push(if cx.first && i == 0 && nx == 'r' { 'v' } else { 'ʋ' }),
            'y' => out.push('j'),
            'r' if nx == 'h' && cx.first && i == 0 => {
                out.push('r'); // Rhenen, rho
                i += 2;
                continue;
            }
            'h' => {
                if !(cx.last && i + 1 == n && cx.prev_v) {
                    out.push('h');
                }
            }
            'ʃ' => out.push('ʃ'),
            'ç' => out.push('s'),
            'b' | 'd' | 'f' | 'j' | 'k' | 'l' | 'm' | 'r' | 'v' | 'z' => out.push(ch),
            _ => {}
        }
        i += 1;
    }
    out
}

fn voiced(c: char) -> bool {
    matches!(c, 'b' | 'd' | 'v' | 'z' | 'ɣ' | 'ʒ' | 'ɡ')
}
fn voiceless(c: char) -> bool {
    matches!(c, 'p' | 't' | 'k' | 'f' | 's' | 'x' | 'ʃ')
}
fn devoice(c: char) -> char {
    match c {
        'b' => 'p',
        'd' => 't',
        'v' => 'f',
        'z' => 's',
        'ɣ' => 'x',
        'ʒ' => 'ʃ',
        'ɡ' => 'k',
        _ => c,
    }
}
fn is_cons_ph(c: char) -> bool {
    matches!(c, 'p' | 't' | 'k' | 'b' | 'd' | 'f' | 'v' | 's' | 'z' | 'x' | 'ɣ' | 'ʃ' | 'ʒ' | 'ɡ' | 'm' | 'n' | 'ŋ' | 'l' | 'r' | 'ʋ' | 'j' | 'h')
}

/// Final devoicing, cluster voicing assimilation, doubled consonants, dj -> tj.
/// A `|` is a seam: an obstruent before it is final (wind|roos, oog|arts), and an l or r after it starts its own syllable.
fn finalize(p: &str) -> String {
    let mut c: Vec<char> = Vec::with_capacity(p.len());
    let all: Vec<char> = crate::chars::vec(&p);
    for (i, &ch) in all.iter().enumerate() {
        if ch == '|' {
            continue;
        }
        let ch = if all.get(i + 1) == Some(&'|') { devoice(ch) } else { ch };
        if is_cons_ph(ch) && c.last() == Some(&ch) {
            continue; // doubled letters (bedden, hebben) and boundary geminates (uittrekken)
        }
        c.push(ch);
    }
    let n = c.len();
    if n == 0 {
        return String::new();
    }
    // word-final obstruent
    let last = n - 1;
    c[last] = devoice(c[last]);
    // syllable-final obstruents are voiceless: before a voiceless obstruent, and before any
    // consonant that cannot start a syllable with it (wereld-wijd, gezond-heid, ad-vies)
    for i in (0..n - 1).rev() {
        if voiced(c[i]) && is_cons_ph(c[i + 1]) {
            let long_before = i >= 1 && c[i - 1] == 'ː';
            let onset = i == 0
                || (matches!((c[i], c[i + 1]), ('b' | 'd' | 'ɣ' | 'v', 'r') | ('b' | 'ɣ' | 'v', 'l') | ('z', 'ʋ') | ('ɡ', 'r' | 'l')) && !(c[i] == 'ɣ' && c[i + 1] == 'l' && long_before))
                || (c[i] == 'd' && c[i + 1] == 'ʋ' && matches!(c[i - 1], 'ə' | 'r'))
                || (matches!(c[i], 'ɣ' | 'v' | 'z' | 'b') && c[i + 1] == 'd');
            if !onset {
                c[i] = devoice(c[i]);
            }
        }
    }
    // progressive: fricative after a voiceless obstruent
    for i in 1..n {
        if matches!(c[i], 'v' | 'z' | 'ɣ') && voiceless(c[i - 1]) {
            c[i] = devoice(c[i]);
        }
        if c[i] == 'j' && c[i - 1] == 'd' && i + 1 < n && c[i + 1] == 'ə' && i + 2 == n {
            c[i - 1] = 't';
        }
    }
    let mut out = String::with_capacity(p.len());
    let mut prev = '#';
    for (i, &ch) in c.iter().enumerate() {
        if ch == prev && is_cons_ph(ch) {
            continue;
        }
        if ch == 't' && i + 1 < n && c[i + 1] == 'd' {
            continue; // tot-dat, ont-dekken: t merges into d
        }
        out.push(ch);
        prev = ch;
    }
    out
}

#[cfg(test)]
crate::memo::agree!(
    endings(NO_SEAM),
    endings(LOAN_TAIL),
);

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn vowel_length() {
        for (w, p) in [
            ("maken", "mˈaːkən"), ("man", "mˈɑn"), ("mannen", "mˈɑnən"), ("water", "ʋˈaːtər"), ("tafel", "tˈaːfəl"),
            ("lopen", "lˈoːpən"), ("bollen", "bˈɔlən"), ("minuut", "minˈyt"), ("muren", "mˈyrən"), ("bus", "bˈɵs"),
            ("lezen", "lˈeːzən"), ("bedden", "bˈɛdən"), ("liter", "lˈitər"), ("dik", "dˈɪk"), ("kachel", "kˈɑxəl"),
            ("jongen", "jˈɔŋən"), ("koning", "kˈoːnɪŋ"), ("zebra", "zˈeːbraː"), ("publiek", "pyblˈik"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn digraphs_and_diphthongs() {
        for (w, p) in [
            ("huis", "hˈœys"), ("tijd", "tˈɛɪt"), ("klein", "klˈɛɪn"), ("oud", "ˈʌʊt"), ("blauw", "blˈʌʊ"), ("deur", "dˈøːr"),
            ("boek", "bˈuk"), ("dier", "dˈir"), ("mooi", "mˈoːi"), ("draai", "drˈaːi"), ("groei", "ɣrˈui"), ("nieuw", "nˈiw"),
            ("leeuw", "lˈeːw"), ("vrouwen", "vrˈʌʊən"), ("ideeën", "idˈeːən"), ("zeeën", "zˈeːən"), ("reünie", "reːynˈi"),
            ("ruïne", "ryˈinə"), ("coördinatie", "koːɔrdinˈaːtsi"), ("museum", "myzˈeːɵm"), ("café", "kaːfˈeː"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn consonants() {
        for (w, p) in [
            ("school", "sxˈoːl"), ("schrijven", "sxrˈɛɪvən"), ("logisch", "lˈoːɣis"), ("lachen", "lˈɑxən"), ("dag", "dˈɑx"),
            ("dagen", "dˈaːɣən"), ("zegt", "zˈɛxt"), ("hoofd", "hˈoːft"), ("abt", "ˈɑpt"), ("web", "ʋˈɛp"), ("werk", "ʋˈɛrk"),
            ("wreed", "vrˈeːt"), ("quiz", "kʋˈɪs"), ("taxi", "tˈɑksi"), ("centrum", "sˈɛntrɵm"), ("cultuur", "kɵltˈyr"),
            ("bank", "bˈɑŋk"), ("zingen", "zˈɪŋən"), ("meisje", "mˈɛɪʃə"), ("hondje", "hˈɔntjə"), ("thee", "tˈeː"),
            ("afzien", "ˈɑfsˌin"), ("ontvangen", "ɔntfˈɑŋən"), ("afval", "ˈɑfˌɑl"), ("nationaal", "naːʃoːnˈaːl"), ("internationaal", "ɪntərnaːʃoːnˈaːl"),
            ("sociaal", "soːʃˈaːl"), ("politie", "poːlˈitsi"), ("actie", "ˈɑksi"), ("functie", "fˈɵŋksi"), ("relatie", "reːlˈaːtsi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn schwa_and_morphology() {
        for (w, p) in [
            ("gegeven", "ɣəɣˈeːvən"), ("beter", "bˈeːtər"), ("gevel", "ɣˈeːvəl"), ("verder", "vˈɛrdər"), ("bezoek", "bəzˈuk"),
            ("werkgever", "ʋˈɛrkxˌeːvər"), ("werknemer", "ʋˈɛrkneːmər"), ("wetenschap", "ʋˈeːtənsxɑp"), ("medewerker", "mˈeːdəʋˌɛrkər"),
            ("leveren", "lˈeːvərən"), ("studeren", "stydˈeːrən"), ("kinderen", "kˈɪndərən"), ("regelen", "rˈeːɣələn"),
            ("vriendelijk", "vrˈindələk"), ("mogelijk", "mˈoːɣələk"), ("eigenlijk", "ˈɛɪɣənlək"), ("gelijk", "ɣəlˈɛɪk"),
            ("twintig", "tʋˈɪntəx"), ("weinig", "ʋˈɛɪnəx"), ("nodige", "nˈoːdəɣə"), ("mogelijkheid", "mˈoːɣələkhɛɪt"),
            ("ontwikkeling", "ɔntʋˈɪkəlɪŋ"), ("onafhankelijk", "ˌɔnˌɑfhˈɑŋkələk"), ("ongeveer", "ˌɔnɣəvˈeːr"), ("aangeven", "ˈaːnɣˌeːvən"),
            ("interessant", "ɪntərɛsˈɑnt"), ("universiteit", "ˌynivɛrzitˈɛɪt"), ("telefoon", "teːləfˈoːn"),
            ("generaal", "ɣeːnərˈaːl"), ("materiaal", "maːteːriˈaːl"), ("student", "stydˈɛnt"), ("energie", "eːnərʒˈi"),
            ("economie", "eːkoːnoːmˈi"), ("familie", "faːmˈili"), ("regering", "rəɣˈeːrɪŋ"), ("verandering", "vərˈɑndərɪŋ"),
            ("eenentwintig", "ˈeːnəntʋˌɪntəx"), ("zevenentwintig", "zˈeːvənəntʋˌɪntəx"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn linkers_loans() {
        for (w, p) in [
            // ë before a closing r is a schwa; -ëren keeps the stressed eː
            ("belgiër", "bˈɛlɣiər"), ("stratiër", "strˈaːtiər"),
            // linking -es- / -ens- right after the stressed syllable
            ("dameshoed", "dˈaːməshˌut"), ("rijtjeshuis", "rˈɛɪtjəshˌœys"),
            // chl-/chr- are x, christ- stays kr
            ("chloor", "xlˈoːr"), ("chronisch", "xrˈoːnis"), ("christus", "krˈɪstɵs"), ("chris", "krˈɪs"),
            // no linker after a Latin prefix
            ("consensus", "kˈɔnsɛnsɵs"), ("condensator", "kˈɔndɛnsaːtɔr"),
            // consonant + u before -eren: stressed -éren
            ("evalueren", "eːvaːlyˈeːrən"), ("situeren", "sityˈeːrən"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn chips() {
        for (w, p) in [("chips", "ʃˈɪps"), ("chip", "tʃˈɪp"), ("computerchips", "kɔmpjˈutərtʃˌɪps")] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress_of_adjectives() {
        for (w, first) in [("afhankelijk", "ˌɑfhˈ"), ("onbekend", "ˌɔnbəkˈ"), ("ongewenst", "ˌɔnɣəʋˈ"), ("onafhankelijk", "ˌɔn"), ("steenachtig", "stˈ"), ("drieëntwintig", "drˈ"), ("ongeval", "ˈɔn"), ("waarschijnlijk", "ʋaːrsxˈ"), ("vriendelijk", "vrˈ"), ("klimaat", "klimˈ"), ("seizoenen", "sɛɪzˈ"), ("formeel", "fɔrmˈ"), ("landklimaat", "lˈ"), ("welvaart", "ʋˈ"), ("deskundigen", "dˌɛskˈ"), ("daarachter", "daːrˈ"), ("verwaarlozen", "vərʋˈ"), ("verkeersveiligheid", "vərkˈ"), ("onafhankelijkheid", "ˌɔn"), ("oorspronkelijke", "oːrsprˈ"), ("noodzakelijk", "noːtsˈ"), ("afschuwelijk", "ˌɑfsxˈ"), ("introductie", "ˌɪntroːdˈ"), ("inbraakpreventie", "ˈɪnbr"), ("inruilactie", "ˈɪnr"), ("inkomensgarantie", "ˈɪŋk"), ("klantvriendelijk", "klˈ"), ("onvriendelijk", "ˌɔnvrˈ"), ("inkomensafhankelijk", "ˈɪŋk"), ("misselijkheid", "mˈɪsələkhɛɪt"), ("resistente", "reːzɪstˈ")] {
            assert!(word(w).starts_with(first), "{w} {}", word(w));
        }
    }

    /// Compounds are cut before a known second member: the first word ends in a voiceless sound, the second keeps its
    /// own vowels; Greek and French spellings, old names, stress of the one-syllable words of the table.
    #[test]
    fn seams_and_old_spellings() {
        for (w, p) in [
            ("aardverschuiving", "ˈaːrtfərsxœyvɪŋ"), ("boogschieten", "bˈoːxsxˌitən"), ("levensonderhoud", "lˈeːvənsˌɔndərhʌʊt"), ("kolengruis", "kˈoːlənɣrˌœys"),
            ("persoonlijkheidsstoornis", "pˈɛrsoːnləkhɛɪtstˌoːrnɪs"), ("psychose", "psixˈoːsə"), ("synthese", "sɪntˈeːzə"), ("route", "rˈutə"), ("geologie", "ɣeːoːloːɣˈi"),
            ("haelen", "hˈaːlən"), ("drieënzeventig", "drˈiənsˌeːvəntəx"), ("zeventig", "zˈeːvəntəx"),
            ("zes", "zˈɛs"), ("tien", "tˈin"), ("twaalf", "tʋˈaːlf"), ("wraak", "vrˈaːk"), ("berlijn", "bɛrlˈɛɪn"), ("wellicht", "ʋɛlˈɪxt"), ("zetmeel", "zˈɛtmeːl"), ("de", "də"),
            ("fabrikant", "faːbrikˈɑnt"), ("kapitaal", "kaːpitˈaːl"), ("digitaal", "diɣitˈaːl"), ("automaat", "ʌʊtoːmˈaːt"), ("diamant", "diaːmˈɑnt"), ("resistent", "reːzɪstˈɛnt"),
            ("koffiekop", "kˈɔfikˌɔp"), ("wijngaarden", "ʋˈɛɪnɣˌaːrdən"), ("wetenschappers", "ʋˈeːtənsxɑpərs"), ("langzaam", "lˈɑŋzaːm"), ("bekers", "bˈeːkərs"), ("dagelijkse", "dˈaːɣələksə"), ("burgemeesterschap", "bˈɵrɣəmˌeːstərsxɑp"), ("verminderde", "vərmˈɪndərdə"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["nul"]);
        assert_eq!(cardinal(21), vec!["eenentwintig"]);
        assert_eq!(cardinal(22), vec!["tweeëntwintig"]);
        assert_eq!(cardinal(123), vec!["honderddrieëntwintig"]);
        assert_eq!(cardinal(2500), vec!["tweeduizend", "vijfhonderd"]);
        assert_eq!(cardinal(1_000_000), vec!["één", "miljoen"]);
        assert_eq!(cardinal(3_000_000_000), vec!["drie", "miljard"]);
        assert_eq!(word("tweeëntwintig"), "tʋˈeːəntʋˌɪntəx");
    }

    /// Romance suffix stress (-ief, -eerd(e), -es/-essen) also after a separable prefix with -eren/-erij; the
    /// diminutive -tje is t + j.
    #[test]
    fn suffix_stress_tj() {
        for (w, p) in [
            ("actief", "ɑktˈif"),
            ("gecontroleerd", "ɣəkɔntroːlˈeːrt"),
            ("adres", "aːdrˈɛs"),
            ("informeren", "ˌɪnfɔrmˈeːrən"),
            ("puntje", "pˈɵntjə"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
        // native -es / diminutive plural stay initial
        assert!(word("huisjes").starts_with("hˈ"));
    }


    #[test]
    fn tables_made_by_hand() {
        // the reading of a listed word, with the stress mark of a word of one syllable
        let plain = |p: &str| p.replace('ˈ', "");
        let rows: Vec<_> = super::EXC.iter().map(|(w, p)| (*w, plain(p))).collect();
        crate::memo::check::table(&rows, |w| super::exc().get(w).map(|p| plain(p)));
        for (w, p) in super::EXC {
            assert!(p.contains('ˈ') || super::WEAK.contains(w) || super::exc()[w].contains('ˈ') || !p.contains(['a', 'e', 'i', 'o', 'u', 'y', 'ø', 'œ', 'ɑ', 'ɛ', 'ɔ', 'ɵ', 'ɪ', 'ʌ', 'ə']), "{w}");
        }
        // the members as listed are 2, their other forms 1, forms of short ones 0 and only where no other rule gives the word
        for w in super::MEMBERS.split_whitespace() {
            assert_eq!(super::members()[w], 2, "{w}");
            assert!(super::forms(w).iter().all(|f| super::members()[f] > 0), "{w}");
        }
        for (w, &k) in super::members() {
            let listed = super::MEMBERS.split_whitespace().any(|m| m == w);
            assert_eq!(k == 2, listed, "{w}");
        }
    }
}
