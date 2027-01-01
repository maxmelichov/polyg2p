//! French grapheme-to-phoneme rules, espeak-style notation.
//!
//! French spelling is regular enough for rules once the silent final letters,
//! the `-ent` verb ending and the e-caduc are handled; a small built-in lexicon
//! covers the irregular residue (femme, fils, monsieur, ...). Notation follows
//! espeak-ng `fr-fr`: `ʁ`, nasal vowels `ɑ̃ ɛ̃ ɔ̃ œ̃` (combining tilde), the glide
//! /ɥ/ written `y`, `â` as `aː`, primary stress `ˈ` before the last vowel.
//! Function words carry no stress unless they end a phrase (as espeak does);
//! obligatory liaison is added by the sentence pass with the consonant attached
//! to the preceding word (`lez ɑ̃fɑ̃`).
//!
//! Rules and words with no page named beside them rest on development words; the ones outside the dev-only blocks agree with Lexique 3.83 or the TLFi, used as a check only.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use crate::Out;

/// marker letters produced by `rewrite`: a nasal ɑ̃ vowel, and tʃ
const NAS_A: char = '\u{E000}';
const TCH: char = '\u{E001}';
const TH: char = '\u{E002}';

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "virgule";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "se", "de", "ə", "ɛf", "ʒe", "aʃ", "i", "ʒi", "ka", "ɛl", "ɛm", "ɛn", "o", "pe", "ky", "ɛʁ",
    "ɛs", "te", "y", "ve", "dubləve", "iks", "iɡʁɛk", "zɛd",
]);

/// Irregular words (phones without stress). Everything else is rules.
const LEX: &[(&str, &str)] = &[
    // abbreviations in small letters, read by letters
    ("adn", "ˌadˌeɛn"), ("cdi", "sˌedˌei"), ("ong", "ˌoˌɛnʒe"), ("ivg", "ˌivˌeʒe"), ("irm", "ˌiˌɛʁɛm"), ("rsa", "ˌɛʁˌɛsa"),
    ("et", "e"), ("est", "ɛ"), ("es", "ɛ"), ("ai", "e"), ("as", "a"), ("eu", "y"), ("eus", "y"), ("eut", "y"),
    ("eût", "y"), ("eue", "y"), ("eues", "y"), ("eurent", "yʁ"), ("eusse", "ys"), ("eussent", "ys"),
    ("les", "le"), ("des", "de"), ("mes", "me"), ("tes", "te"), ("ses", "se"), ("ces", "se"),
    ("monsieur", "məsjø"), ("messieurs", "mesjø"), ("femme", "fam"), ("femmes", "fam"), ("fils", "fis"),
    // names and loans the rules misread (Tatoeba, WikiPron)
    ("ken", "kɛn"), ("bill", "bil"), ("facebook", "fɛsbuk"), ("twitter", "twitœʁ"), ("covid", "kɔvid"), ("saïd", "said"), ("taïwan", "tajwan"),
    ("michael", "mikaɛl"), ("mouloud", "mulud"), ("hichem", "iʃɛm"), ("short", "ʃɔʁt"), ("shorts", "ʃɔʁt"),
    ("venezuela", "venezɥela"), ("confucius", "kɔ̃fysjys"), ("mucus", "mykys"), ("canoë", "kanɔe"), ("canoës", "kanɔe"),
    ("pleuve", "pløv"), ("pleuvent", "pløv"), ("spaghetti", "spaɡeti"), ("spaghettis", "spaɡeti"), ("amazighe", "amaziɡ"),
    ("amazigh", "amaziɡ"), ("quechua", "ketʃwa"), ("surfer", "sœʁfe"), ("surf", "sœʁf"), ("pardessus", "paʁdəsy"),
    ("priam", "pʁijam"), ("fort", "fɔʁ"), ("forts", "fɔʁ"), ("eûmes", "ym"), ("eûtes", "yt"), ("bâille", "baj"),
    ("bâillement", "bajmɑ̃"), ("bâiller", "baje"), ("voyiez", "vwajje"), ("voyions", "vwajjɔ̃"), ("miaou", "mjau"),
    ("quotidiennement", "kotidjɛnmɑ̃"), ("quotidien", "kotidjɛ̃"), ("quotidienne", "kotidjɛn"),
    ("œil", "œj"), ("yeux", "jø"), ("pays", "pei"), ("paysage", "peizaʒ"), ("paysages", "peizaʒ"),
    ("paysan", "peizɑ̃"), ("paysans", "peizɑ̃"), ("paysanne", "peizan"), ("paysannes", "peizan"),
    ("abbaye", "abei"), ("examen", "ɛɡzamɛ̃"), ("examens", "ɛɡzamɛ̃"), ("oignon", "ɔɲɔ̃"), ("oignons", "ɔɲɔ̃"),
    ("second", "səɡɔ̃"), ("seconde", "səɡɔ̃d"), ("secondes", "səɡɔ̃d"), ("seconds", "səɡɔ̃"),
    ("secondaire", "səɡɔ̃dɛʁ"), ("secondaires", "səɡɔ̃dɛʁ"), ("solennel", "sɔlanɛl"), ("solennelle", "sɔlanɛl"),
    ("solennellement", "sɔlanɛlmɑ̃"), ("ennemi", "ɛnmi"), ("ennemis", "ɛnmi"), ("ennemie", "ɛnmi"),
    ("aujourd'hui", "oʒuʁdyi"), ("quelqu'un", "kɛlkœ̃"), ("tous", "tus"), ("plus", "plys"), ("os", "ɔs"),
    ("sens", "sɑ̃s"), ("gens", "ʒɑ̃"), ("mars", "maʁs"), ("ours", "uʁs"), ("mœurs", "mœʁs"), ("six", "sis"),
    ("dix", "dis"), ("huit", "yit"), ("vingt", "vɛ̃"), ("cinq", "sɛ̃k"), ("sept", "sɛt"), ("neuf", "nœf"),
    ("but", "byt"), ("août", "ut"), ("clef", "kle"), ("clefs", "kle"), ("nerf", "nɛʁ"), ("nerfs", "nɛʁ"),
    ("cerf", "sɛʁ"), ("cerfs", "sɛʁ"), ("œufs", "ø"), ("bœufs", "bø"), ("porc", "pɔʁ"), ("porcs", "pɔʁ"),
    ("tabac", "taba"), ("estomac", "ɛstɔma"), ("caoutchouc", "kautʃu"), ("gars", "ɡa"), ("soixante", "swasɑ̃t"),
    ("bruxelles", "bʁysɛl"), ("auxerre", "osɛʁ"), ("poêle", "pwal"), ("moelle", "mwal"), ("moelleux", "mwalø"),
    ("faisant", "fəzɑ̃"), ("faisait", "fəzɛ"), ("faisais", "fəzɛ"), ("faisons", "fəzɔ̃"), ("faisiez", "fəzje"),
    ("faisions", "fəzjɔ̃"), ("faisaient", "fəzɛ"), ("bienfaisant", "bjɛ̃fəzɑ̃"), ("malfaisant", "malfəzɑ̃"),
    ("automne", "otɔn"), ("fusil", "fyzi"), ("fusils", "fyzi"), ("gentil", "ʒɑ̃ti"), ("gentils", "ʒɑ̃ti"),
    ("outil", "uti"), ("outils", "uti"), ("persil", "pɛʁsi"), ("sourcil", "suʁsi"), ("sourcils", "suʁsi"),
    ("almanach", "almana"), ("hier", "jɛʁ"), ("hiver", "ivɛʁ"), ("amer", "amɛʁ"), ("enfer", "ɑ̃fɛʁ"),
    ("cancer", "kɑ̃sɛʁ"), ("cancers", "kɑ̃sɛʁ"), ("super", "sypɛʁ"), ("hyper", "ipɛʁ"), ("éther", "etɛʁ"),
    ("cuiller", "kyijɛʁ"), ("revolver", "ʁevɔlvɛʁ"), ("fer", "fɛʁ"), ("mer", "mɛʁ"), ("cher", "ʃɛʁ"),
    ("leader", "lidœʁ"), ("leaders", "lidœʁ"), ("speaker", "spikœʁ"), ("dealer", "dilœʁ"), ("manager", "manadʒœʁ"),
    ("managers", "manadʒœʁ"), ("designer", "dizajnœʁ"), ("trader", "tʁɛdœʁ"), ("scooter", "skutœʁ"),
    ("reporter", "ʁəpɔʁtɛʁ"), ("container", "kɔ̃tɛnɛʁ"), ("poker", "pɔkɛʁ"), ("gangster", "ɡɑ̃ɡstɛʁ"),
    ("hamster", "amstɛʁ"), ("master", "mastɛʁ"), ("cluster", "klœstœʁ"), ("bunker", "bunkɛʁ"), ("joker", "ʒɔkɛʁ"),
    ("sticker", "stikœʁ"), ("tanker", "tɑ̃kœʁ"), ("week-end", "wikɛnd"), ("football", "futbol"), ("foot", "fut"),
    ("match", "matʃ"), ("matchs", "matʃ"), ("jazz", "dʒaz"), ("jean", "ʒɑ̃"), ("jeans", "dʒin"), ("job", "dʒɔb"),
    ("jogging", "dʒɔɡiŋ"), ("wagon", "vaɡɔ̃"), ("wagons", "vaɡɔ̃"), ("sandwich", "sɑ̃dwitʃ"), ("gym", "ʒim"),
    ("parfum", "paʁfœ̃"), ("parfums", "paʁfœ̃"), ("rouen", "ʁwɑ̃"), ("caen", "kɑ̃"), ("paul", "pɔl"),
    ("rome", "ʁɔm"), ("donc", "dɔ̃k"), ("zinc", "zɛ̃ɡ"), ("legs", "lɛ"), ("asthme", "asm"), ("isthme", "ism"),
    ("gaz", "ɡaz"), ("quiz", "kwiz"), ("metz", "mɛs"), ("brut", "bʁyt"), ("chut", "ʃyt"), ("zut", "zyt"),
    ("scout", "skut"), ("ouest", "wɛst"), ("est-ce", "ɛs"), ("dot", "dɔt"), ("mat", "mat"), ("net", "nɛt"),
    ("internet", "ɛ̃tɛʁnɛt"), ("tibet", "tibɛ"), ("set", "sɛt"), ("huit", "yit"), ("accessit", "aksesit"),
    ("transit", "tʁɑ̃zit"), ("déficit", "defisit"), ("granit", "ɡʁanit"), ("audit", "odit"), ("brexit", "bʁɛɡzit"),
    ("sud", "syd"), ("bled", "blɛd"), ("oued", "wɛd"), ("raid", "ʁɛd"), ("caïd", "kaid"), ("david", "david"),
    ("madrid", "madʁid"), ("alfred", "alfʁɛd"), ("mohamed", "mɔamɛd"), ("bagdad", "baɡdad"), ("tchad", "tʃad"),
    ("djihad", "dʒiad"), ("fjord", "fjɔʁd"), ("stop", "stɔp"), ("top", "tɔp"), ("clip", "klip"), ("slip", "slip"),
    ("cap", "kap"), ("cep", "sɛp"), ("handicap", "ɑ̃dikap"), ("ketchup", "kɛtʃœp"), ("drap", "dʁa"), ("draps", "dʁa"),
    ("iceberg", "isbɛʁɡ"), ("bourg", "buʁ"), ("croc", "kʁo"), ("escroc", "ɛskʁo"), ("accroc", "akʁo"),
    ("broc", "bʁo"), ("clerc", "klɛʁ"), ("marc", "maʁ"), ("respect", "ʁɛspɛ"), ("aspect", "aspɛ"),
    ("aspects", "aspɛ"), ("suspect", "syspɛ"), ("instinct", "ɛ̃stɛ̃"), ("distinct", "distɛ̃"), ("succinct", "syksɛ̃"),
    ("exempt", "ɛɡzɑ̃"), ("prompt", "pʁɔ̃"), ("biceps", "bisɛps"), ("forceps", "fɔʁsɛps"), ("laps", "laps"),
    ("chips", "ʃips"), ("bus", "bys"), ("sus", "sys"), ("us", "ys"), ("lis", "lis"), ("lys", "lis"), ("vis", "vis"),
    ("bis", "bis"), ("jadis", "ʒadis"), ("gratis", "ɡʁatis"), ("hélas", "elas"), ("atlas", "atlas"),
    ("alias", "aljas"), ("maïs", "mais"), ("cassis", "kasis"), ("oasis", "ɔazis"), ("tennis", "tenis"),
    ("iris", "iʁis"), ("anus", "anys"), ("virus", "viʁys"), ("bonus", "bɔnys"), ("campus", "kɑ̃pys"),
    ("cactus", "kaktys"), ("lotus", "lɔtys"), ("rébus", "ʁebys"), ("terminus", "tɛʁminys"), ("autobus", "otɔbys"),
    ("consensus", "kɔ̃sɛ̃sys"), ("hiatus", "jatys"), ("corpus", "kɔʁpys"), ("focus", "fɔkys"), ("fœtus", "fetys"),
    ("lapsus", "lapsys"), ("sinus", "sinys"), ("cumulus", "kymylys"), ("stimulus", "stimylys"),
    ("prospectus", "pʁɔspɛktys"), ("papyrus", "papiʁys"), ("radius", "ʁadjys"), ("cursus", "kyʁsys"),
    ("processus", "pʁɔsesys"), ("cosmos", "kɔsmos"), ("albatros", "albatʁos"), ("rhinocéros", "ʁinoseʁɔs"),
    ("pathos", "patos"), ("tétanos", "tetanos"), ("ès", "ɛs"), ("palmarès", "palmaʁɛs"), ("herpès", "ɛʁpɛs"),
    ("faciès", "fasjɛs"), ("express", "ɛkspʁɛs"), ("dessus", "dəsy"), ("dessous", "dəsu"), ("pouls", "pu"),
    ("cul", "ky"), ("index", "ɛ̃dɛks"), ("félix", "feliks"), ("astérix", "asteʁiks"), ("phénix", "feniks"),
    ("aix", "ɛks"), ("flux", "fly"), ("reflux", "ʁəfly"), ("afflux", "afly"), ("influx", "ɛ̃fly"),
    ("munich", "mynik"), ("zurich", "zyʁik"), ("bach", "bak"), ("krach", "kʁak"), ("yacht", "jɔt"),
    ("gnocchi", "ɲɔki"), ("adam", "adɑ̃"), ("tram", "tʁam"), ("islam", "islam"), ("vietnam", "vjɛtnam"),
    ("macadam", "makadam"), ("ville", "vil"), ("villes", "vil"), ("mille", "mil"), ("tranquille", "tʁɑ̃kil"),
    ("tranquilles", "tʁɑ̃kil"), ("lille", "lil"), ("gilles", "ʒil"), ("achille", "aʃil"), ("bacille", "basil"),
    ("ubiquité", "ybikyite"), ("équilatéral", "ekyilateʁal"), ("linguistique", "lɛ̃ɡyistik"),
    ("linguistiques", "lɛ̃ɡyistik"), ("linguiste", "lɛ̃ɡyist"), ("linguistes", "lɛ̃ɡyist"), ("aiguille", "eɡyij"),
    ("aiguilles", "eɡyij"), ("aiguiller", "eɡyije"), ("aiguillon", "eɡyijɔ̃"), ("guy", "ɡi"), ("quelque", "kɛlkə"), ("cet", "sɛt"), ("relai", "ʁəlɛ"), ("relais", "ʁəlɛ"), ("cobaye", "kɔbaj"), ("bidonville", "bidɔ̃vil"), ("bidonvilles", "bidɔ̃vil"), ("péréquation", "peʁekwasjɔ̃"), ("quadrant", "kadʁɑ̃"), ("inuit", "inyit"), ("inuits", "inyit"), ("chiite", "ʃiit"), ("chiites", "ʃiit"),
    ("lesdits", "ledi"), ("lesdites", "ledit"), ("desdits", "dedi"), ("desdites", "dedit"), ("ledit", "lədi"), ("ladite", "ladit"),
    ("ennuyant", "ɑ̃nyijɑ̃"), ("outremer", "utʁəmɛʁ"), ("outre-mer", "utʁəmɛʁ"), ("contresens", "kɔ̃tʁəsɑ̃s"),
    ("nounours", "nunuʁs"), ("bisounours", "bizunuʁs"), ("appendicite", "apɛ̃disit"), ("appendice", "apɛ̃dis"),
    ("hautbois", "obwa"), ("montgolfière", "mɔ̃ɡɔlfjɛʁ"), ("gentilshommes", "ʒɑ̃tizɔm"), ("satiété", "sasjete"),
    ("vénitienne", "venisjɛn"), ("machiavélique", "makjavelik"), ("machiavel", "makjavɛl"), ("dichotomie", "dikɔtɔmi"),
    ("eucharistie", "økaʁisti"), ("kalachnikov", "kalaʃnikɔv"), ("loch", "lɔk"), ("hindi", "indi"), ("rut", "ʁyt"),
    ("zig", "zi"), ("instit", "ɛ̃stit"), ("aprèm", "apʁɛm"), ("yoyo", "jojo"), ("liber", "libɛʁ"), ("oculus", "ɔkylys"),
    ("humus", "ymys"), ("typhus", "tifys"), ("tonus", "tɔnys"), ("minus", "minys"), ("minibus", "minibys"),
    ("eucalyptus", "økaliptys"), ("syphilis", "sifilis"), ("clitoris", "klitɔʁis"), ("pastis", "pastis"), ("ibis", "ibis"),
    ("albinos", "albinos"), ("talmud", "talmyd"), ("mazout", "mazut"), ("prout", "pʁut"), ("peps", "pɛps"),
    ("merguez", "mɛʁɡɛz"), ("quidam", "kidam"), ("caméraman", "kameʁaman"), ("schtroumpf", "ʃtʁumf"),
    ("coyote", "kɔjɔt"), ("pitbull", "pitbul"), ("boomerang", "bumʁɑ̃ɡ"), ("m'sieur", "msjø"), ("mb", "mb"),
    ("chrétienté", "kʁetjɛ̃te"), ("clercs", "klɛʁ"), ("couscous", "kuskus"), ("tournevis", "tuʁnəvis"),
    ("summum", "sɔmɔm"), ("tacos", "takos"), ("yaourts", "jauʁt"), ("haïtiens", "aisjɛ̃"), ("haïtienne", "aisjɛn"),
    ("hospital", "ɔspital"), ("psyché", "psiʃe"), ("blockchain", "blɔktʃɛn"), ("cricket", "kʁikɛt"), ("racket", "ʁakɛt"),
    ("fix", "fiks"), ("hammam", "amam"), ("smiley", "smajlɛ"), ("gin", "dʒin"), ("yard", "jaʁd"), ("plug", "plœɡ"),
    ("pizzeria", "pidzeʁja"), ("munster", "mœ̃stɛʁ"), ("tong", "tɔ̃ɡ"), ("tongs", "tɔ̃ɡ"), ("waouh", "waw"),
    ("quatuor", "kwatyɔʁ"), ("utérus", "yteʁys"), ("chelem", "ʃlɛm"), ("canyon", "kaɲɔn"), ("alsacien", "alzasjɛ̃"),
    ("alsacienne", "alzasjɛn"), ("bruts", "bʁyt"), ("bruxellois", "bʁysɛlwa"), ("bruxelloise", "bʁysɛlwaz"),
    ("lithium", "litjɔm"), ("bienheureux", "bjɛ̃nøʁø"), ("transat", "tʁɑ̃zat"), ("flirt", "flœʁt"), ("flirter", "flœʁte"),
    ("placebo", "plasebo"), ("omnibus", "ɔmnibys"), ("ressusciter", "ʁesysite"), ("ressuscité", "ʁesysite"),
    ("alien", "aljɛn"), ("aliens", "aljɛn"), ("imam", "imam"), ("spaghetti", "spaɡeti"), ("ghetto", "ɡeto"),
    ("empathie", "ɑ̃pati"), ("psychique", "psiʃik"), ("psychiatre", "psikjatʁ"), ("psychiatrie", "psikjatʁi"),
    ("charisme", "kaʁism"), ("charismatique", "kaʁismatik"), ("choléra", "kɔleʁa"), ("cholestérol", "kɔlɛsteʁɔl"),
    ("schizophrénie", "skizɔfʁeni"), ("schizophrène", "skizɔfʁɛn"), ("zénith", "zenit"), ("élisabeth", "elizabɛt"),
    ("édith", "edit"), ("maestro", "maɛstʁo"), ("graal", "ɡʁal"), ("fasciste", "faʃist"), ("fascisme", "faʃism"),
    ("gentleman", "dʒɛntləman"), ("barman", "baʁman"), ("superman", "sypɛʁman"), ("batman", "batman"),
    ("sus", "sy"), ("ut", "yt"), ("dixit", "diksit"), ("clim", "klim"), ("slalom", "slalɔm"), ("versus", "vɛʁsys"),
    ("métis", "metis"), ("infarctus", "ɛ̃faʁktys"), ("yuan", "jyan"), ("thaï", "taj"), ("thaïlandais", "tajlɑ̃dɛ"),
    ("thaïlande", "tajlɑ̃d"), ("miam", "mjam"), ("oups", "ups"), ("aïe", "aj"), ("gus", "ɡys"), ("matos", "matos"),
    ("gratos", "ɡʁatos"), ("synopsis", "sinɔpsis"), ("maya", "maja"), ("fayard", "fajaʁ"), ("badminton", "badmintɔn"),
    ("newton", "njutɔn"), ("saoudien", "saudjɛ̃"), ("saoudite", "saudit"), ("cockpit", "kɔkpit"), ("gadget", "ɡadʒɛt"),
    ("gadgets", "ɡadʒɛt"), ("jackpot", "ʒakpɔt"), ("kebab", "kebab"), ("veto", "veto"), ("apartheid", "apaʁtɛd"),
    ("nets", "nɛt"), ("let", "lɛt"), ("pat", "pat"), ("spot", "spɔt"), ("shot", "ʃɔt"), ("drop", "dʁɔp"), ("kid", "kid"),
    ("soft", "sɔft"), ("hard", "aʁd"), ("bit", "bit"), ("bits", "bit"), ("shit", "ʃit"), ("speed", "spid"), ("deal", "dil"),
    ("light", "lajt"), ("sky", "skaj"), ("stone", "ston"), ("cloud", "klawd"), ("dead", "dɛd"), ("beach", "bitʃ"),
    ("geek", "ɡik"), ("check", "tʃɛk"), ("cheese", "tʃiz"), ("cake", "kɛk"), ("skate", "skɛt"), ("joke", "dʒok"),
    ("trade", "tʁɛd"), ("trading", "tʁediŋ"), ("quick", "kwik"), ("quid", "kwid"), ("bluff", "blœf"), ("rush", "ʁœʃ"),
    ("punch", "pœntʃ"), ("must", "mœst"), ("trust", "tʁœst"), ("truck", "tʁœk"), ("running", "ʁœniŋ"),
    ("remake", "ʁimɛk"), ("remix", "ʁəmiks"), ("mix", "miks"), ("cover", "kɔvœʁ"), ("driver", "dʁajvœʁ"),
    ("roller", "ʁɔlœʁ"), ("sniper", "snajpœʁ"), ("gamer", "ɡɛmœʁ"), ("spoiler", "spɔjlœʁ"), ("water", "watɛʁ"),
    ("weber", "vebɛʁ"), ("spencer", "spɛnsɛʁ"), ("bacon", "bekɔn"), ("random", "ʁɑ̃dɔm"), ("copyright", "kɔpiʁajt"),
    ("streaming", "stʁimiŋ"), ("leadership", "lidœʁʃip"), ("building", "bildiŋ"), ("lobbying", "lɔbiiŋ"),
    ("crowdfunding", "kʁawdfœndiŋ"), ("underground", "œndœʁɡʁawnd"), ("cowboys", "kobɔj"), ("flow", "flo"),
    ("slow", "slo"), ("low", "lo"), ("round", "ʁawnd"), ("bingo", "biŋɡo"), ("yang", "jaŋ"), ("mustang", "mystɑ̃ɡ"),
    ("bang", "bɑ̃ɡ"), ("because", "bikoz"), ("hype", "ajp"), ("strike", "stʁajk"), ("because", "bikoz"),
    ("spin", "spin"), ("ciao", "tʃao"), ("jihad", "dʒiad"), ("chum", "tʃɔm"), ("putsch", "putʃ"), ("wu", "wu"),
    ("siemens", "simɛns"), ("fantasy", "fɑ̃tezi"), ("soccer", "sɔkœʁ"), ("bitcoin", "bitkɔjn"), ("challenger", "tʃalɛndʒœʁ"),
    ("abc", "abese"), ("dsl", "dezɔle"), ("bcp", "boku"), ("qqn", "kɛlkœ̃"), ("mdr", "ɛmdeɛʁ"), ("tramways", "tʁamwɛ"),
    ("emmanuel", "emanyɛl"), ("emma", "ema"), ("mesdames", "medam"), ("mesdemoiselles", "medmwazɛl"), ("saône", "son"),
    ("subsiste", "sybzist"), ("subsistent", "sybzist"), ("subsister", "sybziste"), ("subsistance", "sybzistɑ̃s"),
    ("parasol", "paʁasɔl"), ("leclerc", "ləklɛʁ"), ("agnès", "aɲɛs"), ("tunis", "tynis"), ("régis", "ʁeʒis"),
    ("vénus", "venys"), ("opus", "ɔpys"), ("pénis", "penis"), ("blocus", "blɔkys"), ("istanbul", "istɑ̃bul"),
    ("beyrouth", "beʁut"), ("deschamps", "deʃɑ̃"), ("senior", "senjɔʁ"), ("seniors", "senjɔʁ"), ("sénior", "senjɔʁ"),
    ("interviews", "ɛ̃tɛʁvju"), ("boycott", "bɔjkɔt"), ("penalty", "penalti"), ("modem", "mɔdɛm"), ("zen", "zɛn"),
    ("rom", "ʁɔm"), ("strasbourg", "stʁazbuʁ"), ("israël", "izʁaɛl"), ("mons", "mɔ̃s"), ("lens", "lɑ̃s"),
    ("florent", "flɔʁɑ̃"), ("laurent", "lɔʁɑ̃"), ("dylan", "dilan"), ("abraham", "abʁaam"), ("xi", "ksi"),
    ("lesquels", "lekɛl"), ("lesquelles", "lekɛl"), ("auxquels", "okɛl"), ("auxquelles", "okɛl"), ("desquels", "dekɛl"),
    ("desquelles", "dekɛl"), ("duquel", "dykɛl"), ("mme", "madam"), ("mlle", "madmwazɛl"), ("dr", "dɔktœʁ"),
    ("mathieu", "matjø"), ("matthieu", "matjø"), ("kevin", "kevin"), ("inter", "ɛ̃tɛʁ"), ("alsace", "alzas"),
    ("dan", "dan"), ("smith", "smit"), ("baby", "bebi"), ("flash", "flaʃ"), ("benjamin", "bɛ̃ʒamɛ̃"), ("appart", "apaʁt"),
    ("francis", "fʁɑ̃sis"), ("reims", "ʁɛ̃s"), ("pizza", "pidza"), ("weekend", "wikɛnd"), ("stand", "stɑ̃d"),
    ("cannabis", "kanabis"), ("oeufs", "ø"), ("boeufs", "bø"), ("oeil", "œj"), ("oeuf", "œf"), ("boeuf", "bœf"),
    ("oeuvre", "œvʁ"), ("oeuvres", "œvʁ"), ("coeur", "kœʁ"), ("coeurs", "kœʁ"), ("soeur", "sœʁ"), ("soeurs", "sœʁ"),
    ("voeu", "vø"), ("voeux", "vø"), ("noeud", "nø"), ("marketing", "maʁketiŋ"), ("ed", "ɛd"), ("vincent", "vɛ̃sɑ̃"), ("buts", "byt"), ("derrière", "dɛʁjɛʁ"),
    ("quelques", "kɛlkə"), ("presque", "pʁɛskə"), ("puisque", "pyiskə"), ("lorsque", "lɔʁskə"), ("jusque", "ʒyskə"),
    ("quoique", "kwakə"), ("jusques", "ʒysk"), ("monsieur", "məsjø"), ("oui", "wi"), ("ouïe", "wi"), ("mil", "mil"),
    ("jeudi", "ʒødi"), ("jeûne", "ʒøn"), ("meule", "møl"), ("veule", "vøl"), ("eux", "ø"), ("ceux", "sø"),
    ("fleurir", "flœʁiʁ"), ("fleuriste", "flœʁist"), ("fleuri", "flœʁi"), ("fleurie", "flœʁi"), ("fleuron", "flœʁɔ̃"),
    ("chrome", "kʁom"), ("gnome", "ɡnom"), ("axiome", "aksjom"), ("idiome", "idjom"), ("zone", "zon"),
    ("zones", "zon"), ("clone", "klon"), ("drone", "dʁon"), ("cyclone", "siklon"), ("amazone", "amazon"),
    ("grosse", "ɡʁos"), ("grosses", "ɡʁos"), ("fosse", "fos"), ("fosses", "fos"), ("grossir", "ɡʁosiʁ"),
    ("grossesse", "ɡʁosɛs"), ("alcool", "alkɔl"), ("alcools", "alkɔl"), ("alcoolique", "alkɔlik"),
    ("zoo", "zo"), ("zoos", "zo"), ("mayonnaise", "majɔnɛz"), ("kayak", "kajak"), ("papaye", "papaj"),
    ("bayonne", "bajɔn"), ("bayard", "bajaʁ"), ("cayenne", "kajɛn"), ("mayotte", "majɔt"), ("ennui", "ɑ̃nyi"),
    ("ennuis", "ɑ̃nyi"), ("ennuyer", "ɑ̃nyije"), ("ennuyeux", "ɑ̃nyijø"), ("ennuyeuse", "ɑ̃nyijøz"),
    ("ennuyé", "ɑ̃nyije"), ("ennuie", "ɑ̃nyi"), ("ennoblir", "ɑ̃nɔbliʁ"), ("emmener", "ɑ̃məne"), ("emmène", "ɑ̃mɛn"),
    ("emménager", "ɑ̃menaʒe"), ("emmagasiner", "ɑ̃maɡazine"), ("emmêler", "ɑ̃mele"), ("condamner", "kɔ̃dane"),
    ("condamné", "kɔ̃dane"), ("condamnée", "kɔ̃dane"), ("condamnés", "kɔ̃dane"), ("condamnation", "kɔ̃danasjɔ̃"),
    ("condamne", "kɔ̃dan"), ("damner", "dane"), ("damné", "dane"), ("automnal", "otɔnal"), ("jeune", "ʒœn"),
    ("jeunes", "ʒœn"), ("jeunesse", "ʒœnɛs"), ("déjeuner", "deʒœne"), ("neuvième", "nœvjɛm"), ("veuvage", "vœvaʒ"),
    ("meubler", "mœble"), ("meublé", "mœble"), ("dix-sept", "disɛt"), ("dix-huit", "dizyit"), ("dix-neuf", "diznœf"),
    ("interview", "ɛ̃tɛʁvju"), ("whisky", "wiski"), ("sweat", "swit"), ("steak", "stɛk"), ("break", "bʁɛk"),
    ("team", "tim"), ("cheval", "ʃəval"), ("chevaux", "ʃəvo"), ("premier", "pʁəmje"), ("premiers", "pʁəmje"),
    ("premières", "pʁəmjɛʁ"), ("première", "pʁəmjɛʁ"), ("hockey", "ɔkɛ"), ("jockey", "ʒɔkɛ"), ("poney", "pɔnɛ"),
    ("volley", "vɔlɛ"), ("ananas", "anana"), ("moins", "mwɛ̃"), ("longtemps", "lɔ̃tɑ̃"), ("doigt", "dwa"),
    ("doigts", "dwa"), ("vingts", "vɛ̃"), ("exact", "ɛɡzakt"), ("exacts", "ɛɡzakt"), ("chef-d'œuvre", "ʃɛdœvʁ"),
    ("monsieurs", "məsjø"), ("sculpter", "skylte"), ("sculpture", "skyltyʁ"), ("sculpteur", "skyltœʁ"),
    ("baptême", "batɛm"), ("baptiser", "batize"), ("baptisé", "batize"), ("baptême", "batɛm"), ("compter", "kɔ̃te"),
    ("dompter", "dɔ̃te"), ("sept", "sɛt"), ("septième", "sɛtjɛm"), ("cinquième", "sɛ̃kjɛm"), ("ananas", "anana"),
    ("entier", "ɑ̃tje"), ("coefficient", "kɔefisjɑ̃"), ("efficient", "efisjɑ̃"), ("conscient", "kɔ̃sjɑ̃"),
    ("inconscient", "ɛ̃kɔ̃sjɑ̃"), ("subconscient", "sypkɔ̃sjɑ̃"), ("omniscient", "ɔmnisjɑ̃"), ("omniscience", "ɔmnisjɑ̃s"),
    ("conscience", "kɔ̃sjɑ̃s"), ("consciences", "kɔ̃sjɑ̃s"), ("inconscience", "ɛ̃kɔ̃sjɑ̃s"), ("science", "sjɑ̃s"),
    ("sciences", "sjɑ̃s"), ("hyène", "jɛn"), ("ailleurs", "ajœʁ"), ("faon", "fɑ̃"), ("paon", "pɑ̃"), ("taon", "tɑ̃"),
    ("laon", "lɑ̃"), ("saoul", "su"), ("saoule", "sul"), ("fût", "fy"), ("fûmes", "fym"), ("fûtes", "fyt"),
    ("thym", "tɛ̃"), ("lynx", "lɛ̃ks"), ("sphinx", "sfɛ̃ks"), ("larynx", "laʁɛ̃ks"), ("pharynx", "faʁɛ̃ks"),
    ("sprint", "spʁint"), ("yaourt", "jauʁt"), ("yoga", "jɔɡa"), ("yoghourt", "jɔɡuʁt"), ("shampoing", "ʃɑ̃pwɛ̃"),
    ("coing", "kwɛ̃"), ("poing", "pwɛ̃"), ("poings", "pwɛ̃"), ("gong", "ɡɔ̃ɡ"), ("ping-pong", "piŋpɔ̃ɡ"),
    ("punk", "pœ̃k"), ("junk", "dʒœ̃k"), ("brunch", "bʁœnʃ"), ("lunch", "lœnʃ"), ("bungalow", "bœ̃ɡalo"),
    ("club", "klœb"), ("clubs", "klœb"), ("pub", "pœb"), ("bug", "bœɡ"), ("bugs", "bœɡ"), ("rhum", "ʁɔm"),
    ("rugby", "ʁyɡbi"), ("puzzle", "pœzl"), ("fun", "fœn"), ("fan", "fan"), ("fans", "fan"), ("gang", "ɡɑ̃ɡ"),
    ("ranch", "ʁɑ̃tʃ"), ("lobby", "lɔbi"), ("hobby", "ɔbi"), ("hall", "ol"), ("halls", "ol"), ("goal", "ɡol"),
    ("coach", "kotʃ"), ("coachs", "kotʃ"), ("road", "ʁod"), ("toast", "tost"), ("boat", "bot"), ("show", "ʃo"),
    ("shows", "ʃo"), ("bowling", "boliŋ"), ("snowboard", "snobɔʁd"), ("blockbuster", "blɔkbœstœʁ"),
    ("business", "biznɛs"), ("fitness", "fitnɛs"), ("stress", "stʁɛs"), ("miss", "mis"), ("boss", "bɔs"),
    ("baseball", "bɛzbol"), ("basket", "baskɛt"), ("basket-ball", "baskɛtbol"), ("volley-ball", "vɔlɛbol"),
    ("handball", "ɑ̃dbal"), ("cocktail", "kɔktɛl"), ("e-mail", "imɛl"), ("mail", "mɛl"), ("mails", "mɛl"),
    ("email", "imɛl"), ("emails", "imɛl"), ("détail", "detaj"), ("détails", "detaj"), ("portail", "pɔʁtaj"),
    ("cookie", "kuki"), ("cookies", "kuki"), ("smartphone", "smaʁtfɔn"), ("iphone", "ajfon"), ("téléphone", "telefɔn"),
    ("microphone", "mikʁɔfɔn"), ("saxophone", "saksɔfɔn"), ("francophone", "fʁɑ̃kɔfɔn"), ("casting", "kastiŋ"),
    ("design", "dizajn"), ("designs", "dizajn"), ("cowboy", "kobɔj"), ("boy", "bɔj"), ("boys", "bɔj"),
    ("playboy", "plɛbɔj"), ("roy", "ʁwa"), ("tramway", "tʁamwɛ"), ("gay", "ɡɛ"), ("gays", "ɡɛ"), ("okay", "ɔkɛ"),
    ("spray", "spʁɛ"), ("ok", "ɔkɛ"), ("rock", "ʁɔk"), ("clown", "klun"), ("clowns", "klun"), ("town", "taun"),
    ("down", "daun"), ("brown", "bʁawn"), ("bowl", "bol"), ("pipeline", "pajplajn"), ("online", "ɔnlajn"),
    ("timeline", "tajmlajn"), ("skyline", "skajlajn"), ("deadline", "dɛdlajn"), ("live", "lajv"), ("like", "lajk"),
    ("likes", "lajk"), ("bike", "bajk"), ("nike", "najk"), ("mike", "majk"), ("drive", "dʁajv"), ("five", "fajv"),
    ("wifi", "wifi"), ("wi-fi", "wifi"), ("web", "wɛb"), ("www", "dubləvedubləvedubləve"), ("iphone", "ajfon"),
    ("ipad", "ajpad"), ("pop", "pɔp"), ("hip-hop", "ipɔp"), ("rap", "ʁap"), ("tip", "tip"), ("tips", "tips"),
    ("chip", "tʃip"), ("blog", "blɔɡ"), ("blogs", "blɔɡ"), ("gag", "ɡaɡ"), ("tag", "taɡ"), ("tags", "taɡ"),
    ("zigzag", "ziɡzaɡ"), ("grog", "ɡʁɔɡ"), ("mug", "mœɡ"), ("golf", "ɡɔlf"), ("surf", "sœʁf"), ("turf", "tyʁf"),
    ("œuvre", "œvʁ"), ("œuvres", "œvʁ"), ("œuf", "œf"), ("bœuf", "bœf"), ("cœur", "kœʁ"), ("cœurs", "kœʁ"),
    ("sœur", "sœʁ"), ("sœurs", "sœʁ"), ("vœu", "vø"), ("vœux", "vø"), ("nœud", "nø"), ("nœuds", "nø"),
    ("œdème", "edɛm"), ("œsophage", "ezɔfaʒ"), ("œcuménique", "ekymenik"), ("œdipe", "edip"),
    ("pneu", "pnø"), ("pneus", "pnø"), ("rythme", "ʁitm"), ("rythmes", "ʁitm"), ("algorithme", "alɡɔʁitm"),
    ("logarithme", "lɔɡaʁitm"), ("asthmatique", "asmatik"), ("second", "səɡɔ̃"), ("tienne", "tjɛn"), ("tiennes", "tjɛn"),
    ("tiennent", "tjɛn"), ("tiens", "tjɛ̃"), ("tient", "tjɛ̃"), ("tien", "tjɛ̃"), ("chrétien", "kʁetjɛ̃"),
    ("chrétiens", "kʁetjɛ̃"), ("chrétienne", "kʁetjɛn"), ("chrétiennes", "kʁetjɛn"), ("égyptien", "eʒipsjɛ̃"),
    ("égyptienne", "eʒipsjɛn"), ("égyptiens", "eʒipsjɛ̃"), ("vénitien", "venisjɛ̃"), ("haïtien", "aisjɛ̃"),
    ("tahitien", "taisjɛ̃"), ("capétien", "kapesjɛ̃"), ("martien", "maʁsjɛ̃"), ("martiens", "maʁsjɛ̃"),
    ("tiers", "tjɛʁ"), ("fier", "fjɛʁ"), ("fiers", "fjɛʁ"), ("fière", "fjɛʁ"), ("fièrement", "fjɛʁmɑ̃"),
    ("ver", "vɛʁ"), ("vers", "vɛʁ"), ("mers", "mɛʁ"), ("fers", "fɛʁ"), ("chers", "ʃɛʁ"), ("hivers", "ivɛʁ"),
    ("enfers", "ɑ̃fɛʁ"), ("amers", "amɛʁ"), ("tiers", "tjɛʁ"), ("anvers", "ɑ̃vɛʁs"), ("envers", "ɑ̃vɛʁ"),
    ("cyber", "sibɛʁ"), ("laser", "lazɛʁ"), ("lasers", "lazɛʁ"), ("polyester", "pɔljɛstɛʁ"), ("ester", "ɛstɛʁ"),
    ("jupiter", "ʒypitɛʁ"), ("lucifer", "lysifɛʁ"), ("magister", "maʒistɛʁ"), ("sweater", "swɛtœʁ"),
    ("hamburger", "ɑ̃buʁɡœʁ"), ("thriller", "sʁilœʁ"), ("killer", "kilœʁ"), ("partner", "paʁtnɛʁ"),
    ("partners", "paʁtnɛʁ"), ("teaser", "tizœʁ"), ("best-seller", "bɛstsɛlœʁ"), ("starter", "staʁtɛʁ"),
    ("scanner", "skanɛʁ"), ("scanners", "skanɛʁ"), ("tuner", "tynɛʁ"), ("mixer", "miksœʁ"), ("shaker", "ʃɛkœʁ"),
    ("gluten", "ɡlytɛn"), ("pollen", "pɔlɛn"), ("lichen", "likɛn"), ("abdomen", "abdɔmɛn"), ("spécimen", "spesimɛn"),
    ("amen", "amɛn"), ("cyclamen", "siklamɛn"), ("dolmen", "dɔlmɛn"), ("hymen", "imɛn"), ("carmen", "kaʁmɛn"),
    ("eden", "edɛn"), ("open", "ɔpɛn"), ("golden", "ɡɔldɛn"), ("ben", "bɛn"), ("amen", "amɛn"), ("sen", "sɛn"),
    ("yen", "jɛn"), ("yens", "jɛn"), ("citoyen", "sitwajɛ̃"), ("citoyens", "sitwajɛ̃"), ("moyen", "mwajɛ̃"),
    ("moyens", "mwajɛ̃"), ("doyen", "dwajɛ̃"), ("mitoyen", "mitwajɛ̃"), ("item", "itɛm"), ("items", "itɛm"),
    ("tandem", "tɑ̃dɛm"), ("totem", "tɔtɛm"), ("requiem", "ʁekyijɛm"), ("harem", "aʁɛm"), ("idem", "idɛm"),
    ("jérusalem", "ʒeʁyzalɛm"), ("bethléem", "bɛtleɛm"), ("intérim", "ɛ̃teʁim"), ("joachim", "ʒɔaʃim"),
    ("ibrahim", "ibʁaim"), ("selim", "selim"), ("karim", "kaʁim"), ("album", "albɔm"), ("albums", "albɔm"),
    ("maximum", "maksimɔm"), ("minimum", "minimɔm"), ("forum", "fɔʁɔm"), ("forums", "fɔʁɔm"), ("aluminium", "alyminjɔm"),
    ("médium", "medjɔm"), ("opium", "ɔpjɔm"), ("uranium", "yʁanjɔm"), ("sodium", "sɔdjɔm"), ("calcium", "kalsjɔm"),
    ("stadium", "stadjɔm"), ("podium", "pɔdjɔm"), ("référendum", "ʁefeʁɑ̃dɔm"), ("quorum", "kɔʁɔm"),
    ("muséum", "myzeɔm"), ("curriculum", "kyʁikylɔm"), ("sérum", "seʁɔm"), ("géranium", "ʒeʁanjɔm"),
    ("symposium", "sɛ̃pozjɔm"), ("consortium", "kɔ̃sɔʁsjɔm"), ("atrium", "atʁijɔm"), ("latium", "lasjɔm"),
    ("rhum", "ʁɔm"), ("album", "albɔm"), ("humour", "ymuʁ"), ("humeur", "ymœʁ"), ("humain", "ymɛ̃"),
    ("mathématiques", "matematik"), ("maths", "mat"), ("math", "mat"), ("william", "wiljam"), ("sam", "sam"),
    ("spam", "spam"), ("jam", "dʒam"), ("ram", "ʁam"), ("cam", "kam"), ("webcam", "wɛbkam"), ("amsterdam", "amstɛʁdam"),
    ("rotterdam", "ʁɔtɛʁdam"), ("siam", "sjam"), ("nom", "nɔ̃"), ("noms", "nɔ̃"), ("prénom", "pʁenɔ̃"),
    ("prénoms", "pʁenɔ̃"), ("pronom", "pʁɔnɔ̃"), ("renom", "ʁənɔ̃"), ("surnom", "syʁnɔ̃"), ("tom", "tɔm"),
    ("cd-rom", "sedeʁɔm"), ("intercom", "ɛ̃tɛʁkɔm"), ("dom", "dɔm"), ("boom", "bum"), ("zoom", "zum"),
    ("mnémonique", "mnemɔnik"), ("mnémotechnique", "mnemɔtɛknik"), ("pneumonie", "pnømɔni"), ("pneumatique", "pnømatik"),
    ("psychologie", "psikɔlɔʒi"), ("psychologue", "psikɔlɔɡ"), ("psychologique", "psikɔlɔʒik"), ("ptérodactyle", "pteʁɔdaktil"),
    ("sceptique", "sɛptik"), ("septique", "sɛptik"), ("septembre", "sɛptɑ̃bʁ"), ("sceau", "so"), ("sceaux", "so"),
    ("scène", "sɛn"), ("scènes", "sɛn"), ("ascension", "asɑ̃sjɔ̃"), ("asseoir", "aswaʁ"), ("rasseoir", "ʁaswaʁ"),
    ("surseoir", "syʁswaʁ"), ("suer", "sye"), ("sueur", "syœʁ"), ("muet", "myɛ"), ("muette", "myɛt"),
    ("muets", "myɛ"), ("fuel", "fjul"), ("duel", "dyɛl"), ("cruel", "kʁyɛl"), ("cruelle", "kʁyɛl"),
    ("cruellement", "kʁyɛlmɑ̃"), ("ruelle", "ʁyɛl"), ("nuée", "nye"), ("tuer", "tye"), ("tué", "tye"), ("tués", "tye"),
    ("tuée", "tye"), ("tuées", "tye"), ("tue", "ty"), ("tuent", "ty"), ("jésus", "ʒezy"), ("jésus-christ", "ʒezykʁi"),
    ("christ", "kʁist"), ("antéchrist", "ɑ̃tekʁist"), ("chaos", "kao"), ("chaotique", "kaɔtik"), ("chœur", "kœʁ"),
    ("chœurs", "kœʁ"), ("choral", "kɔʁal"), ("chorale", "kɔʁal"), ("chorales", "kɔʁal"), ("chorégraphie", "kɔʁeɡʁafi"),
    ("chorégraphe", "kɔʁeɡʁaf"), ("chorizo", "ʃɔʁizo"), ("écho", "eko"), ("échos", "eko"), ("orchestre", "ɔʁkɛstʁ"),
    ("orchestres", "ɔʁkɛstʁ"), ("orchidée", "ɔʁkide"), ("orchidées", "ɔʁkide"), ("archéologie", "aʁkeɔlɔʒi"),
    ("archéologue", "aʁkeɔlɔɡ"), ("archéologique", "aʁkeɔlɔʒik"), ("archaïque", "aʁkaik"), ("archange", "aʁkɑ̃ʒ"),
    ("archétype", "aʁketip"), ("lichen", "likɛn"), ("varech", "vaʁɛk"), ("machisme", "matʃism"), ("macho", "matʃo"),
    ("michel", "miʃɛl"), ("sandwichs", "sɑ̃dwitʃ"), ("sandwiches", "sɑ̃dwitʃ"), ("coach", "kotʃ"), ("tchèque", "tʃɛk"),
    ("tchèques", "tʃɛk"), ("tchat", "tʃat"), ("chat", "ʃa"), ("chats", "ʃa"), ("chatte", "ʃat"), ("yiddish", "jidiʃ"),
    ("sushi", "suʃi"), ("sushis", "suʃi"), ("shampooing", "ʃɑ̃pwɛ̃"), ("lingual", "lɛ̃ɡwal"), ("jaguar", "ʒaɡwaʁ"),
    ("iguane", "iɡwan"), ("guano", "ɡwano"), ("guadeloupe", "ɡwadlup"), ("guatemala", "ɡwatemala"),
    ("guacamole", "ɡwakamɔl"), ("aquarium", "akwaʁjɔm"), ("aquariums", "akwaʁjɔm"), ("aquatique", "akwatik"),
    ("aquatiques", "akwatik"), ("aquarelle", "akwaʁɛl"), ("aqueux", "akø"), ("équateur", "ekwatœʁ"),
    ("équation", "ekwasjɔ̃"), ("équations", "ekwasjɔ̃"), ("équatorial", "ekwatɔʁjal"), ("adéquat", "adekwa"),
    ("adéquate", "adekwat"), ("adéquation", "adekwasjɔ̃"), ("quadrilatère", "kwadʁilatɛʁ"), ("quadruple", "kwadʁypl"),
    ("quadrature", "kwadʁatyʁ"), ("quartz", "kwaʁts"), ("square", "skwaʁ"), ("quasar", "kwazaʁ"),
    ("quaker", "kwɛkœʁ"), ("aquaculture", "akwakyltyʁ"), ("quota", "kɔta"), ("quotas", "kɔta"),
    ("quotidien", "kɔtidjɛ̃"), ("quotidienne", "kɔtidjɛn"), ("quotidiens", "kɔtidjɛ̃"), ("quotient", "kɔsjɑ̃"),
    ("quiétude", "kjetyd"), ("inquiétude", "ɛ̃kjetyd"), ("ubiquité", "ybikyite"), ("aquifère", "akyifɛʁ"),
    ("équidistant", "ekyidistɑ̃"), ("équivalent", "ekivalɑ̃"), ("équivalents", "ekivalɑ̃"), ("équivalente", "ekivalɑ̃t"),
    ("équivaloir", "ekivalwaʁ"), ("loquace", "lɔkwas"), ("in-quarto", "inkwaʁto"), ("quasi", "kazi"),
    ("quasiment", "kazimɑ̃"), ("squash", "skwaʃ"), ("squat", "skwat"), ("squatter", "skwate"), ("jacquard", "ʒakaʁ"),
    ("jacques", "ʒak"), ("acquérir", "akeʁiʁ"), ("acquis", "aki"), ("acquise", "akiz"), ("acquisition", "akizisjɔ̃"),
    ("acquitter", "akite"), ("pied", "pje"), ("pieds", "pje"), ("sied", "sje"), ("assied", "asje"),
    ("nez", "ne"), ("chez", "ʃe"), ("assez", "ase"), ("rez", "ʁe"), ("riz", "ʁi"), ("raz", "ʁa"), ("berlioz", "bɛʁljoz"),
    ("fez", "fɛz"), ("suez", "syɛz"), ("ils", "il"), ("il", "il"), ("fil", "fil"), ("fils", "fis"), ("avril", "avʁil"),
    ("cil", "sil"), ("civil", "sivil"), ("exil", "ɛɡzil"), ("profil", "pʁɔfil"), ("péril", "peʁil"), ("subtil", "syptil"),
    ("vil", "vil"), ("nil", "nil"), ("gril", "ɡʁil"), ("grésil", "ɡʁezil"), ("nombril", "nɔ̃bʁil"), ("baril", "baʁil"),
    ("chenil", "ʃənil"), ("fournil", "fuʁni"), ("coutil", "kuti"), ("cerveau", "sɛʁvo"), ("cerveaux", "sɛʁvo"),
    ("wagon-lit", "vaɡɔ̃li"), ("hollande", "ɔlɑ̃d"), ("vosges", "voʒ"), ("lyon", "ljɔ̃"), ("lyonnais", "ljɔnɛ"),
    ("yankee", "jɑ̃ki"), ("yankees", "jɑ̃ki"), ("yeti", "jeti"), ("yéti", "jeti"), ("yéménite", "jemenit"), ("yemen", "jemɛn"),
    ("yémen", "jemɛn"), ("ypres", "ipʁ"), ("yves", "iv"), ("yvonne", "ivɔn"), ("yvelines", "ivlin"), ("yvan", "ivɑ̃"),
    ("ysengrin", "izɑ̃ɡʁɛ̃"), ("x", "iks"), ("y", "i"), ("w", "dubləve"), ("kg", "kilɔɡʁam"), ("km", "kilɔmɛtʁ"), ("cm", "sɑ̃timɛtʁ"), ("mm", "milimɛtʁ"), ("kgs", "kilɔɡʁam"), ("k", "ka"), ("q", "ky"),
    ("h", "aʃ"), ("z", "zɛd"), ("g", "ʒe"), ("j", "ʒi"), ("b", "be"), ("c", "se"), ("d", "de"), ("f", "ɛf"),
    ("l", "ɛl"), ("m", "ɛm"), ("n", "ɛn"), ("p", "pe"), ("r", "ɛʁ"), ("s", "ɛs"), ("t", "te"), ("v", "ve"),
    ("a", "a"), ("e", "ə"), ("i", "i"), ("o", "o"), ("u", "y"), ("à", "a"), ("ô", "o"), ("ç", "sesedij"),
    ("pm", "peɛm"), ("am", "aɛm"), ("ok", "ɔkɛ"), ("ô", "o"), ("ah", "a"), ("oh", "o"), ("eh", "e"), ("hé", "e"),
    ("hein", "ɛ̃"), ("euh", "ø"), ("bah", "ba"), ("ouf", "uf"), ("bof", "bɔf"), ("hum", "ɔm"), ("hop", "ɔp"),
    ("youpi", "jupi"), ("ouais", "wɛ"), ("eh", "e"), ("ô", "o"), ("ben", "bɛ̃"), ("mec", "mɛk"), ("mecs", "mɛk"),
    ("truc", "tʁyk"), ("trucs", "tʁyk"), ("cinq", "sɛ̃k"), ("brin", "bʁɛ̃"), ("moelleuse", "mwaløz"),
    ("poêlon", "pwalɔ̃"), ("poêlée", "pwale"), ("poêles", "pwal"), ("aulne", "on"), ("aulnes", "on"),
    ("renault", "ʁəno"), ("thibault", "tibo"), ("perrault", "pɛʁo"), ("arnault", "aʁno"), ("foucault", "fuko"),
    ("hérault", "eʁo"), ("legault", "ləɡo"), ("pouls", "pu"), ("soûl", "su"), ("soûle", "sul"), ("soûls", "su"),
    ("fusil-mitrailleur", "fyzimitʁajœʁ"), ("outillage", "utijaʒ"), ("outiller", "utije"), ("gentille", "ʒɑ̃tij"),
    ("gentilles", "ʒɑ̃tij"), ("gentillesse", "ʒɑ̃tijɛs"), ("gentiment", "ʒɑ̃timɑ̃"), ("gentilhomme", "ʒɑ̃tijɔm"),
    ("million", "miljɔ̃"), ("millions", "miljɔ̃"), ("milliard", "miljaʁ"), ("milliards", "miljaʁ"), ("millier", "milje"),
    ("milliers", "milje"), ("millième", "miljɛm"), ("millimètre", "milimɛtʁ"), ("millimètres", "milimɛtʁ"),
    ("milligramme", "miliɡʁam"), ("millénaire", "milenɛʁ"), ("millésime", "milezim"), ("millet", "mijɛ"),
    ("milliardaire", "miljaʁdɛʁ"), ("millionnaire", "miljɔnɛʁ"), ("million", "miljɔ̃"), ("village", "vilaʒ"),
    ("villages", "vilaʒ"), ("villa", "vila"), ("villas", "vila"), ("villageois", "vilaʒwa"), ("villégiature", "vileʒjatyʁ"),
    ("ville-marie", "vilmaʁi"), ("pupille", "pypij"), ("osciller", "ɔsile"), ("oscillation", "ɔsilasjɔ̃"),
    ("oscillations", "ɔsilasjɔ̃"), ("oscillateur", "ɔsilatœʁ"), ("distiller", "distile"), ("distillerie", "distilʁi"),
    ("distillation", "distilasjɔ̃"), ("instiller", "ɛ̃stile"), ("capillaire", "kapilɛʁ"), ("capillaires", "kapilɛʁ"),
    ("cyrillique", "siʁilik"), ("pénicilline", "penisilin"), ("codicille", "kɔdisil"), ("pusillanime", "pyzilanim"),
    ("armillaire", "aʁmilɛʁ"), ("maxillaire", "maksilɛʁ"), ("axillaire", "aksilɛʁ"), ("bacillaire", "basilɛʁ"),
    ("vaudeville", "vodvil"), ("illusion", "ilyzjɔ̃"), ("illusions", "ilyzjɔ̃"), ("bille", "bij"), ("billes", "bij"),
    ("billard", "bijaʁ"), ("villeneuve", "vilnœv"), ("villefranche", "vilfʁɑ̃ʃ"), ("villeurbanne", "vilœʁban"),
    ("trafic", "tʁafik"), ("sommes", "sɔm"), ("comme", "kɔm"), ("homme", "ɔm"), ("hommes", "ɔm"), ("pomme", "pɔm"),
    ("pommes", "pɔm"), ("somme", "sɔm"), ("gomme", "ɡɔm"), ("nomme", "nɔm"), ("tome", "tɔm"), ("tomes", "tɔm"),
    ("atome", "atom"), ("atomes", "atom"), ("génome", "ʒenom"), ("dôme", "dom"), ("arôme", "aʁom"), ("syndrome", "sɛ̃dʁom"),
    ("hippodrome", "ipɔdʁom"), ("aérodrome", "aeʁɔdʁom"), ("vélodrome", "velɔdʁom"), ("palindrome", "palɛ̃dʁom"),
    ("monochrome", "mɔnɔkʁom"), ("polychrome", "pɔlikʁom"), ("psychologie", "psikɔlɔʒi"),
];

/// Clitics and function words that espeak leaves unstressed inside a phrase.
/// Those in NEVER_STRESSED stay unstressed even at the end of a phrase.
const UNSTRESSED: &[&str] = &[
    "le", "la", "les", "un", "une", "des", "du", "de", "au", "aux", "à", "en", "dans", "sur", "sous", "chez",
    "par", "pour", "sans", "vers", "entre", "contre", "je", "tu", "il", "elle", "on", "nous", "vous", "ils",
    "elles", "me", "te", "se", "leur", "y", "ce", "ça", "celle", "celles", "mon", "ton", "son", "ma", "ta", "sa",
    "mes", "tes", "ses", "notre", "votre", "leurs", "nos", "vos", "cet", "cette", "ces", "quel", "quelle",
    "quels", "quelles", "chaque", "tout", "toute", "tous", "toutes", "qui", "que", "dont", "où", "et", "ou", "ni",
    "mais", "car", "comme", "quand", "est", "a", "es", "ne", "pas", "plus", "très", "trop", "peu", "tel", "telle",
    "tels", "telles", "autre", "autres",  "ceux", "quant", "dès",
    "lorsque", "puisque", "jusque", "presque", "quelque", "quelques", "afin", "alors", "ainsi", "aussi", "avec",
    "depuis", "lui", "cela", "ceci", "jamais", "rien", "assez", "beaucoup", "encore", "toujours", "plusieurs",
    "quoi", "suis", "lorsqu", "puisqu", "jusqu", "presqu", "quelqu", "quoiqu", "quoique",
];
/// Multi-syllable function words: `ˌ` inside a phrase, `ˈ` at its end (espeak).
const SECONDARY: &[&str] = &[
    "avec", "depuis", "lui", "cela", "ceci", "quelque", "quelques", "lorsque", "puisque", "afin", "alors", "ainsi",
    "aussi", "jamais", "rien", "assez", "beaucoup", "encore", "toujours", "plusieurs", "quoi", "suis", "celui",
    "quoique", "jusque", "presque",
];
const NEVER_STRESSED: &[&str] = &[
    "de", "des", "du", "je", "me", "te", "se", "ne", "ma", "ta", "sa", "mes", "tes", "ses", "nos", "vos", "ces",
    "cet", "cette", "mon", "ton", "notre", "votre", "leur", "car", "dont", "ou", "ni", "qu", "l", "d", "j", "n",
    "m", "t", "s", "c", "lorsqu", "puisqu", "jusqu", "presqu", "quelqu", "quoiqu",
];

/// Words beginning with an aspirated h: no liaison or elision before them.
const H_ASPIRE: &[&str] = &[
    "hache", "haie", "haine", "haïr", "hall", "halle", "halte", "hamac", "hamburger", "hameau", "hanche",
    "handicap", "hangar", "hanter", "harceler", "hardi", "harem", "hareng", "haricot", "harpe", "hasard",
    "hâte", "hausse", "haut", "hauteur", "havre", "hennir", "hérisson", "hernie", "héron", "héros", "hêtre",
    "hibou", "hideux", "hiérarchie", "hisser", "hockey", "hollande", "homard", "hongrie", "honte", "hoquet",
    "hors", "hotte", "houle", "housse", "hublot", "huche", "huer", "huit", "hurler", "hussard", "hutte",
    "hamster", "hockey", "hobby", "hip", "hop", "hall", "halo", "hamas", "hanoï", "hanovre", "harlem",
    "hollywood", "hongkong", "houston",
];

fn lex() -> &'static HashMap<&'static str, &'static str> {
    static L: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    L.get_or_init(|| {
        let words = include_str!("../data/fr_words.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t'));
        LEX.iter().copied().chain(words).collect()
    })
}
/// The irregular-word reading of `w`, or of its singular: a plural `-s` is silent (`spécimens`, `géraniums`).
fn irregular(w: &str) -> Option<&'static str> {
    lex().get(w).or_else(|| w.strip_suffix('s').filter(|x| x.chars().count() >= 5 && !x.ends_with('s')).and_then(|x| lex().get(x))).copied()
}
fn set(list: &'static [&'static str], cell: &'static OnceLock<HashSet<&'static str>>) -> &'static HashSet<&'static str> {
    cell.get_or_init(|| list.iter().copied().collect())
}
fn unstressed() -> &'static HashSet<&'static str> {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    set(UNSTRESSED, &S)
}
fn secondary() -> &'static HashSet<&'static str> {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    set(SECONDARY, &S)
}
fn never_stressed() -> &'static HashSet<&'static str> {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    set(NEVER_STRESSED, &S)
}

fn is_vl(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'à' | 'â' | 'ä' | 'é' | 'è' | 'ê' | 'ë' | 'î' | 'ï' | 'ô' | 'ö' | 'ù' | 'û' | 'ü' | 'ÿ' | 'œ' | 'æ')
}
/// Letters that never take part in a vowel digraph (they start a new nucleus).
fn breaks_run(c: char) -> bool {
    matches!(c, 'ï' | 'ë' | 'ü' | 'ÿ' | 'ä' | 'ö')
}
fn is_front(c: char) -> bool {
    matches!(c, 'e' | 'i' | 'y' | 'é' | 'è' | 'ê' | 'ë' | 'î' | 'ï' | 'ÿ' | 'æ')
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stress {
    Primary,
    Secondary,
    None,
}

/// Phonemize one lower-case token (may contain apostrophes and hyphens).
pub fn word(lw: &str) -> String {
    // milliseconde, microsecondes: the second part as the word seconde
    if let Some(a) = lw.strip_suffix('s').unwrap_or(lw).strip_suffix("seconde").filter(|a| a.chars().count() > 3 && a.ends_with(['a', 'i', 'o'])) {
        return word(a).replace('ˈ', "") + "səɡˈɔ̃d";
    }
    let w: String = lw.chars().filter(|c| crate::chars::letter(*c) || *c == '\'' || *c == '-' || *c == '’').map(|c| if c == '’' { '\'' } else { c }).collect();
    let w = w.trim_matches(|c| c == '\'' || c == '-').to_string();
    if !w.chars().any(|c| crate::chars::letter(c)) {
        return String::new();
    }
    if let Some(p) = irregular(&w) {
        return apply_stress(p, stress_class(&w));
    }
    if w.contains('-') {
        return hyphenated(&w);
    }
    if let Some((a, b)) = w.split_once('\'') {
        return apostrophe(a, b);
    }
    base(&w, stress_class(&w))
}

fn stress_class(w: &str) -> Stress {
    if unstressed().contains(w) {
        if secondary().contains(w) {
            Stress::Secondary
        } else {
            Stress::None
        }
    } else {
        Stress::Primary
    }
}

/// Apply the stress mark to a stress-free phone string: before the last nucleus.
fn apply_stress(p: &str, st: Stress) -> String {
    let mark = match st {
        Stress::Primary => "ˈ",
        Stress::Secondary => "ˌ",
        Stress::None => return p.to_string(),
    };
    let chars: Vec<char> = crate::chars::vec(&p);
    let mut last = None;
    for (i, &c) in chars.iter().enumerate() {
        let nucleus = match c {
            'a' | 'e' | 'ɛ' | 'i' | 'o' | 'ɔ' | 'u' | 'ø' | 'œ' | 'ə' | 'ɑ' => true,
            'y' => !chars.get(i + 1).map_or(false, |&n| matches!(n, 'a' | 'e' | 'ɛ' | 'i' | 'o' | 'ɔ' | 'u' | 'ø' | 'œ' | 'ɑ')),
            _ => false,
        };
        if nucleus {
            last = Some(i);
        }
    }
    let Some(mut ix) = last else { return p.to_string() };
    if chars[ix] == 'ə' && ix + 1 == chars.len() {
        if let Some(prev) = chars[..ix].iter().rposition(|&c| matches!(c, 'a' | 'e' | 'ɛ' | 'i' | 'o' | 'ɔ' | 'u' | 'ø' | 'œ' | 'ɑ' | 'y')) {
            ix = prev;
        }
    }
    let mut out = String::with_capacity(p.len() + 2);
    for (i, &c) in chars.iter().enumerate() {
        if i == ix {
            out.push_str(mark);
        }
        out.push(c);
    }
    out
}

const NUM_WORDS: &[&str] = &[
    "zéro", "un", "une", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze",
    "treize", "quatorze", "quinze", "seize", "vingt", "vingts", "trente", "quarante", "cinquante", "soixante", "septante", "huitante", "nonante",
    "cent", "cents", "mille", "million", "millions", "milliard", "milliards", "et",
];

fn hyphenated(w: &str) -> String {
    let parts: Vec<&str> = w.split('-').filter(|p| !p.is_empty()).collect();
    if parts.len() >= 2 && parts.iter().all(|p| NUM_WORDS.contains(p)) {
        return number_compound(&parts);
    }
    let mut out = String::new();
    let n = parts.len();
    for (k, p) in parts.iter().enumerate() {
        let ph = match *p {
            "t" if k > 0 => "t".to_string(),
            "ce" if k > 0 => "s".to_string(),
            "ci" | "là" => apply_stress(if *p == "ci" { "si" } else { "la" }, Stress::Primary),
            // the compass point keeps its consonants (est-ouest, nord-nord-est); the verb only stands before a pronoun
            "est" | "l'est" if parts.get(k + 1).is_none_or(|x| !matches!(*x, "il" | "elle" | "on" | "ce" | "t" | "ils" | "elles")) => {
                if *p == "est" { "ˈɛst" } else { "lˈɛst" }.to_string()
            }
            _ => {
                let st = if k + 1 == n || !unstressed().contains(p) { Stress::Primary } else { stress_class(p) };
                if let Some((a, b)) = p.split_once('\'') {
                    apostrophe(a, b)
                } else {
                    base(p, st)
                }
            }
        };
        out.push_str(&ph);
        // liaison inside the compound (peut-être, grand-oncle)
        if k + 1 < n {
            let next = parts[k + 1];
            let next_ph = base(next, Stress::None);
            if starts_with_vowel_phone(&next_ph) && !h_aspire(next) {
                if let Some(cons) = liaison(p).or_else(|| compound_liaison(p, next, k + 2 == n)) {
                    if !out.ends_with(cons) {
                        out.push_str(cons);
                    }
                }
            }
        }
    }
    out
}

/// Liaison that only happens across a hyphen: the inverted subject (`dit-il`, `prend-elle`, `parlent-ils`),
/// the imperative before a final `y` / `en` (`allons-y`, `prends-en`) and `saint` + vowel (`Saint-Antoine`).
fn compound_liaison(p: &str, next: &str, next_is_last: bool) -> Option<&'static str> {
    let end = p.chars().last()?;
    match next {
        "il" | "elle" | "on" | "ils" | "elles" if matches!(end, 't' | 'd') => Some("t"),
        "y" | "en" if next_is_last && matches!(end, 's' | 'x' | 'z') => Some("z"),
        _ if p == "saint" => Some("t"),
        _ => None,
    }
}

/// Pronounce a hyphenated number (`vingt-et-un`, `dix-huit`, `quatre-vingt-dix-neuf`).
fn number_compound(parts: &[&str]) -> String {
    let mut out = String::new();
    let n = parts.len();
    for (k, p) in parts.iter().enumerate() {
        let next = parts.get(k + 1).copied().unwrap_or("");
        let prev = if k > 0 { parts[k - 1] } else { "" };
        let next_vowel = matches!(next, "un" | "une" | "onze" | "et" | "huit");
        let next_cons = !next.is_empty() && !next_vowel;
        let ph: String = match *p {
            "zéro" => "zeʁo".into(),
            "un" => "œ̃".into(),
            "une" => "yn".into(),
            "deux" => if next_vowel { "døz" } else { "dø" }.into(),
            "trois" => if next_vowel { "tʁwaz" } else { "tʁwa" }.into(),
            "quatre" => if next.is_empty() { "katʁ" } else { "katʁə" }.into(),
            "cinq" => "sɛ̃k".into(),
            "six" => if next_vowel { "siz" } else if next_cons { "si" } else { "sis" }.into(),
            "sept" => "sɛt".into(),
            "huit" => if next_cons { "yi" } else { "yit" }.into(),
            "neuf" => "nœf".into(),
            "dix" => if next == "sept" { "dis" } else if next_vowel || next == "neuf" { "diz" } else if next_cons { "di" } else { "dis" }.into(),
            "onze" => "ɔ̃z".into(),
            "douze" => "duz".into(),
            "treize" => "tʁɛz".into(),
            "quatorze" => "katɔʁz".into(),
            "quinze" => "kɛ̃z".into(),
            "seize" => "sɛz".into(),
            "vingt" | "vingts" => {
                let t = prev != "quatre" && matches!(next, "et" | "deux" | "trois" | "quatre" | "cinq" | "six" | "sept" | "huit" | "neuf");
                if t { "vɛ̃t" } else { "vɛ̃" }.into()
            }
            "trente" => "tʁɑ̃t".into(),
            "quarante" => "kaʁɑ̃t".into(),
            "cinquante" => "sɛ̃kɑ̃t".into(),
            "soixante" => "swasɑ̃t".into(),
            "septante" => "sɛptɑ̃t".into(),
            "huitante" => "yitɑ̃t".into(),
            "nonante" => "nɔnɑ̃t".into(),
            "cent" | "cents" => "sɑ̃ ".into(),
            "mille" => if k > 0 { " mil " } else { "mil " }.into(),
            "million" | "millions" => "miljɔ̃ ".into(),
            "milliard" | "milliards" => "miljaʁ ".into(),
            "et" => "e".into(),
            _ => String::new(),
        };
        if k + 1 == n {
            out.push_str(&apply_stress(ph.trim_end(), Stress::Primary));
        } else {
            out.push_str(&ph);
        }
    }
    out
}

fn apostrophe(a: &str, b: &str) -> String {
    let pre = match a {
        "l" => "l",
        "d" => "d",
        "j" => "ʒ",
        "n" => "n",
        "m" => "m",
        "t" => "t",
        "s" => "s",
        "c" | "ç" => "s",
        "qu" => "k",
        "jusqu" => "ʒysk",
        "lorsqu" => "lɔʁsk",
        "puisqu" => "pyisk",
        "quoiqu" => "kwak",
        "presqu" => "pʁɛsk",
        "quelqu" => "kɛlk",
        "entr" => "ɑ̃tʁ",
        "p" => "p",
        "aujourd" => "oʒuʁd",
        _ => "",
    };
    if pre.is_empty() {
        // unknown apostrophe: treat as a word boundary without a pause
        return format!("{}{}", base(a, Stress::None), word(b));
    }
    format!("{pre}{}", word(b))
}

// ---------------------------------------------------------------------------
// the rule engine

#[derive(Clone, Copy)]
struct Seg {
    ph: &'static str,
    /// vowel nucleus
    v: bool,
    /// unstable e (e-caduc candidate)
    schwa: bool,
}
fn seg(ph: &'static str) -> Seg {
    Seg { ph, v: false, schwa: false }
}
fn vow(ph: &'static str) -> Seg {
    Seg { ph, v: true, schwa: false }
}

/// Rules-only pronunciation of a plain word (letters only).
fn base(w: &str, st: Stress) -> String {
    if let Some(p) = irregular(w) {
        return apply_stress(p, st);
    }
    let mut segs = rules(w);
    let mut s = String::with_capacity(w.len() * 2);
    if let Some(last_v) = segs.iter().rposition(|g| g.v) {
        for g in segs[..last_v].iter_mut() {
            g.ph = match g.ph {
                "aː" => "a",
                "oː" => "o",
                "yː" => "y",
                p => p,
            };
        }
    }
    let nuclei: Vec<usize> = segs.iter().enumerate().filter(|(_, g)| g.v).map(|(i, _)| i).collect();
    let last = nuclei.last().copied();
    for (i, g) in segs.iter().enumerate() {
        if Some(i) == last {
            s.push_str(match st {
                Stress::Primary => "ˈ",
                Stress::Secondary => "ˌ",
                Stress::None => "",
            });
        }
        s.push_str(g.ph);
    }
    s
}

/// Orthographic normalizations that make the scan simpler.
fn rewrite(w: &str) -> String {
    let mut s = w.to_string();
    for (a, b) in [
        ("oeu", "œu"), ("oei", "œi"), ("æ", "é"), ("ph", "f"), ("th", "\u{E002}"), ("ck", "k"), ("cqu", "qu"), ("rh", "r"),
        ("kh", "k"), ("gh", "g"), ("eschat", "eskat"), ("ischém", "iském"), ("ischio", "iskio"), ("schiz", "skiz"), ("sch", "sh"), ("sseoi", "ssoi"), ("paysa", "péisa"), ("payse", "péise"), ("second", "segond"), ("damn", "dan"), ("automn", "auton"), ("guë", "gü"), ("güe", "gü"), ("oê", "oi"),
        ("ress", "rəss"), ("tch", "\u{E001}"),
    ] {
        if s.contains(a) {
            // "ress" only at the start of the word (ressembler, ressource)
            if a == "ress" {
                if s.starts_with("ress") {
                    s = format!("rəss{}", &s[4..]);
                }
                continue;
            }
            s = s.replace(a, b);
        }
    }
    if s.starts_with("seoi") {
        s = format!("soi{}", &s[4..]);
    }
    if s.ends_with("cemment") {
        s.truncate(s.len() - 7);
        s.push_str("çamment");
    } else if s.ends_with("gemment") {
        s.truncate(s.len() - 7);
        s.push_str("jamment");
    } else if s.ends_with("emment") {
        s.truncate(s.len() - 6);
        s.push_str("amment");
    }
    if s.starts_with("emm") && !s.starts_with("emmental") {
        s = format!("{NAS_A}m{}", &s[3..]);
    } else if s.starts_with("enn") && (s.starts_with("ennui") || s.starts_with("ennuy")) || s.starts_with("ennob") {
        s = format!("{NAS_A}n{}", &s[3..]);
    } else if s.starts_with("enivr") || s.starts_with("enorg") {
        // en- + vowel: the prefix keeps its nasal vowel (enivrer, enorgueillir)
        s = format!("{NAS_A}n{}", &s[2..]);
    }
    s
}

// ==== dev-only block: not found in Lexique or the TLFi; backed only by development words. Empty the lists to take them out (and the block at the end of data/fr_words.tsv) ====
/// More of [`FINAL_READ`].
const FINAL_READ_DEV: &[&str] = &["houmous", "mimesis", "gloups", "binks", "karcher", "cimer"];
/// More verbs in -ent with a silent ending.
const VERB_ENT_DEV: &[&str] = &["abiment", "intiment", "cumulent", "éculent", "émulent"];
/// More nouns and adjectives in -ent, without the ending.
const NOUN_ENT_DEV: &[&str] = &["équipot", "tétraval", "quadrival"];
/// More places where ch is k: what comes before it and from it on.
const LEARNED_DEV: &[(&str, &str)] = &[("é", "chinoï"), ("ar", "chéolo"), ("géoar", "chéolo"), ("i", "ch\u{E002}y"), ("", "chiral"), ("", "chiridi"), ("tro", "chosph"), ("mélan", "choli"), ("melan", "choli"), ("œno", "cho"), ("", "chondr"), ("", "chitin"), ("", "chélydr"), ("", "chanan"), ("dextro", "ch")];
/// More words with a simple k in qua-: quadrijumeau.
const QUADR_DEV: &[&str] = &["quadrij", "quadris"];
/// More stems with ay = aj, and with aï = aj.
const AY_DEV: &[&str] = &["bayés", "mayenn", "chayot"];
const AI_DEV: &[&str] = &["saïgo", "taïw"];
/// Billiard, quintilliard.
const ILLIARD_DEV: &[&str] = &["illiard"];
// ==== end of the dev-only block ====

/// Learned words and loans that sound their last consonant: cosinus, cathéter, azimut (after the letter changes of `rewrite`).
const FINAL_READ: &[&str] = &[
    "cosinus", "sinus", "humérus", "\u{E002}ésaurus", "hypo\u{E002}alamus", "négus", "cunnilingus", "autofocus", "œstrus", "gibus",
    "consensus", "pubis", "pelvis", "\u{E002}ermos", "ca\u{E002}arsis", "némésis", "hystérésis", "orchis", "plexiglas", "calmos", "éros", "hypocras",
    "clebs", "quadriceps", "triceps", "ca\u{E002}éter", "aster", "polder", "sta\u{E002}ouder", "toner", "casher", "aber", "azimut",
    "occiput", "sinciput", "prurit", "digit", "explicit", "uppercut", "affidavit", "satisfecit", "knout", "granit", "pipit", "obit",
    "baroud", "farad", "caïd", "ramadan",
    "fallus", "résus", "shnaps", "sfincter", "fimosis", // phallus, rhésus and the like after `rewrite`
];
fn final_read() -> &'static HashSet<&'static str> {
    static S: OnceLock<HashSet<&'static str>> = OnceLock::new();
    S.get_or_init(|| FINAL_READ.iter().chain(FINAL_READ_DEV).copied().collect())
}

/// How many trailing letters are silent (final consonants, `-ent` of verbs...).
fn silent_tail(c: &[char]) -> usize {
    let n = c.len();
    if n < 2 {
        return 0;
    }
    let s: String = c.iter().collect();
    if final_read().contains(s.as_str()) {
        return 0;
    }
    if s.strip_suffix('s').is_some_and(|x| final_read().contains(x)) {
        return 1;
    }
    let last = c[n - 1];
    let prev = c[n - 2];
    let ends = |x: &str| s.ends_with(x);
    let vowels = c.iter().filter(|&&x| is_vl(x)).count();
    match last {
        's' => {
            if prev == 's' {
                return 0;
            }
            // accès, progrès, très ... are silent; names and loans are not (Dantès, Jaurès, aloès)
            if ends("ès") {
                return usize::from(matches!(s.as_str(), "dès" | "lès" | "profès") || ["près", "très", "cès", "grès"].iter().any(|x| ends(x)));
            }
            if ends("ius") || (["opolis", "épolis", "epolis", "apolis"].iter().any(|x| ends(x)) && s != "dépolis") {
                return 0;
            }
            if n >= 3 && c[n - 2] == 'e' && !is_vl(c[n - 3]) && c[n - 3] != 'ə' {
                // -es: silent e (the e rule handles it) + silent s; -ées, -ies etc. too
                return 1;
            }
            if ends("ents") {
                return 2;
            }
            if ends("rps") {
                return 2;
            }
            if ends("vers") {
                return 1;
            }
            if ends("virus") {
                return 0;
            }
            let base = &c[..n - 1];
            if is_vl(c[n - 2]) {
                return 1;
            }
            1 + silent_tail(base)
        }
        'x' => {
            if prev == 'i' && !is_vl(c[n.max(3) - 3]) && !["prix", "dix", "six", "fix", "drix", "monix"].iter().any(|x| ends(x)) {
                return 0; // Félix, Béatrix, phénix
            }
            if is_vl(prev) && !matches!(prev, 'e' | 'a' | 'o' | 'y') {
                return 1;
            }
            if ends("aix") || ends("eux") || ends("aux") || ends("eaux") || ends("oux") || ends("oix") {
                return 1;
            }
            if prev == 'e' || prev == 'a' || prev == 'o' || prev == 'y' {
                return 0;
            }
            0
        }
        't' => {
            if ends("ent") {
                let stem = &s[..s.len() - 3];
                if vowels <= 1 {
                    return 1;
                }
                return if ent_is_verb(&s, stem) { 2 } else { 1 };
            }
            if ends("ct") {
                return if ends("spect") || ends("nct") { 2 } else { 0 };
            }
            if ends("st") || ends("pt") || ends("lt") || ends("kt") {
                if ends("mpt") {
                    return 2;
                }
                if ends("ault") || ends("oult") {
                    return 2;
                }
                return 0;
            }
            1
        }
        'd' => {
            if ends("nd") || ends("rd") || is_vl(prev) {
                return 1;
            }
            1
        }
        'p' => {
            if prev == 'm' {
                return 1;
            }
            if ends("oup") || ends("rop") || ends("rop") || ends("lop") || ends("sirop") {
                return 1;
            }
            if ends("amp") || ends("emp") {
                return 1;
            }
            0
        }
        'g' => {
            if ends("ing") && n >= 4 && !is_vl(c[n - 4]) {
                return 0;
            }
            if prev == 'n' || ends("bourg") || ends("rg") && ends("bourg") {
                return 1;
            }
            0
        }
        'c' => {
            if prev == 'n' {
                return 1;
            }
            0
        }
        'r' => {
            if ends("er") && vowels >= 2 {
                return 1;
            }
            0
        }
        'z' => {
            if ends("ez") || ends("iz") {
                return 1;
            }
            0
        }
        'b' => {
            if prev == 'm' {
                1
            } else {
                0
            }
        }
        'h' => {
            if matches!(prev, 'c' | 's' | 't' | 'p') {
                0
            } else {
                1
            }
        }
        _ => 0,
    }
}

/// Is a word in `-ent` a third-person-plural verb form (silent ending)?
fn ent_is_verb(w: &str, stem: &str) -> bool {
    const NOUNS: &[&str] = &[
        "moment", "comment", "argent", "agent", "urgent", "client", "orient", "parent", "apparent", "transparent",
        "serment", "sarment", "présent", "absent", "omniprésent", "content", "mécontent", "patent", "latent",
        "compétent", "incompétent", "intermittent", "omnipotent", "impotent", "ardent", "serpent", "arpent",
        "vent", "souvent", "couvent", "fervent", "auvent", "lent", "violent", "excellent", "talent", "équivalent",
        "insolent", "succulent", "turbulent", "somnolent", "corpulent", "truculent", "purulent", "virulent",
        "opulent", "indolent", "ambivalent", "prévalent", "polyvalent", "bivalent", "univalent", "relent",
        "dolent", "féculent", "flatulent", "fraudulent", "éminent", "imminent", "pertinent", "impertinent",
        "continent", "proéminent", "permanent", "immanent", "rémanent", "fréquent", "éloquent", "conséquent",
        "subséquent", "grandiloquent", "onguent", "adjacent", "innocent", "décent", "indécent", "récent",
        "adolescent", "accent", "concurrent", "récurrent", "torrent", "laurent", "tangent", "contingent",
        "intelligent", "diligent", "négligent", "indigent", "indulgent", "détergent", "astringent", "sergent",
        "régent", "gent", "divergent", "convergent", "insurgent", "prudent", "imprudent", "décadent", "occident",
        "accident", "incident", "président", "résident", "évident", "dissident", "confident", "trident", "strident",
        "précédent", "antécédent", "excédent", "dent", "cent", "sent", "ment", "vincent", "consent",
        "ressent", "pressent", "tourment", "paravent", "auvent", "ingrédient",
        "expédient", "obédient", "récipient", "inconvénient", "coefficient", "conscient", "efficient", "quotient",
        "patient", "impatient", "omniscient", "déficient", "émollient", "escient", "gradient", "dividende",
        "ponent", "opposant", "spent", "trident", "ciment", "piment", "aliment", "segment", "fragment", "pigment",
        "firmament", "testament", "médicament", "parlement", "ornement", "tempérament", "armement", "élément",
        "sentiment", "compliment", "document", "argument", "monument", "instrument", "vêtement", "mouvement",
        "bâtiment", "jugement", "régiment", "sédiment", "supplément", "complément", "détriment", "ferment",
        "pénitent", "impénitent", "prééminent", "repent", "contrevent", "serment", "dément", "clément", "inclément", "véhément", "abstinent", "incontinent", "rent",
        "avent", "évent", "inconséquent", "sanguinolent", "supercontinent", "inintelligent",
    ];
    const VERBS: &[&str] = &[
        "aiment", "estiment", "expriment", "suppriment", "animent", "raniment", "riment", "abîment", "déciment",
        "réclament", "proclament", "acclament", "déclament", "entament", "affament", "diffament", "assument",
        "résument", "fument", "allument", "consument", "parfument", "écument", "plument", "hument", "sèment",
        "nomment", "consomment", "dénomment", "renomment", "assomment", "étudient", "remédient", "répudient",
        "apprécient", "déprécient", "remercient", "associent", "négocient", "dissocient", "copient", "expient",
        "envient", "dévient", "oublient", "publient", "multiplient", "plient", "replient", "supplient", "lient",
        "relient", "allient", "rallient", "humilient", "concilient", "réconcilient", "crient", "écrient", "prient",
        "rient", "sourient", "varient", "marient", "parient", "trient", "charient", "communient", "rassasient",
        "décident", "aident", "guident", "plaident", "vident", "élucident", "intimident", "liquident",
        "consolident", "valident", "invalident", "lapident", "dilapident", "oxydent", "éludent", "dénudent",
        "extrudent", "reculent", "calculent", "circulent", "accumulent", "articulent", "annulent", "basculent",
        "coagulent", "simulent", "stimulent", "formulent", "manipulent", "spéculent", "brûlent", "hurlent",
        "appellent", "rappellent", "excellent", "nivellent", "planent", "émanent", "ricanent", "déterminent",
        "imaginent", "dominent", "terminent", "examinent", "combinent", "dessinent", "exigent", "dirigent",
        "corrigent", "obligent", "rédigent", "affligent", "fustigent", "infligent", "voltigent", "émergent",
        "nagent", "partagent", "engagent", "voyagent", "dégagent", "encouragent", "ménagent", "déménagent",
        "commencent", "lancent", "avancent", "annoncent", "prononcent", "renoncent", "dénoncent", "influencent",
        "financent", "placent", "effacent", "remplacent", "menacent", "tracent", "déplacent", "exercent",
        "forcent", "percent", "amorcent", "divorcent", "coincent", "pincent", "grincent", "rincent", "bercent",
        "forment", "dorment", "ferment", "affirment", "enferment", "confirment", "alarment", "calment", "filment",
        "infirment", "informent", "transforment", "réforment", "déforment", "conforment", "charment", "arment",
        "désarment", "endorment", "réaffirment", "mentent", "sentent", "ressentent", "pressentent", "consentent",
        "présentent", "représentent", "inventent", "absentent", "patientent", "contentent", "mécontentent",
        "orientent", "désorientent", "argumentent", "documentent", "complimentent", "alimentent", "cimentent",
        "fermentent", "augmentent", "commentent", "fragmentent", "lamentent", "tourmentent", "régentent",
        "serpentent", "arpentent", "ventent", "éventent", "inventent", "chantent", "plantent", "tentent",
        "vantent", "rentent", "parent", "préparent", "séparent", "comparent", "réparent", "déclarent",
        "accaparent", "emparent", "garent", "égarent", "tarent", "effarent", "comparent", "disparent",
        "impriment", "compriment", "dépriment", "répriment", "oppriment", "escriment", "enveniment", "légitiment",
        "enflamment", "programment", "gomment", "rythment", "blâment", "pâment", "clament", "trament", "chôment",
        "embaument", "licencient", "différencient", "soucient", "coïncident", "bousculent", "pullulent", "ondulent", "entraident",
        "ry\u{E002}ment", "sucent", "accoutument",
        "surnomment", "prénomment", "essaiment", "briment", "périment", "rident", "brident", "copulent", "postulent", "adulent", "acculent", "épaulent", "immiscent", "déambulent", "inoculent", "capitulent", "congratulent", "régulent", "modulent", "hululent", "stipulent", "enculent",
    ];
    if NOUNS.contains(&w) || stem.ends_with("oval") || NOUN_ENT_DEV.contains(&stem) {
        return false;
    }
    if VERBS.contains(&w) || VERB_ENT_DEV.contains(&w) {
        return true;
    }
    let sc: Vec<char> = crate::chars::vec(&stem);
    let k = sc.len();
    if k == 0 {
        return false;
    }
    let last = sc[k - 1];
    let prev = if k >= 2 { sc[k - 2] } else { '#' };
    let ends = |x: &str| stem.ends_with(x);
    match last {
        'm' => {
            if ends("mm") {
                return false; // -amment / -emment adverbs
            }
            if matches!(prev, 'r' | 'l') {
                return true;
            }
            if is_vl(prev) {
                return prev == 'è'; // -Vment nouns and adverbs; parsèment, sèment
            }
            false
        }
        'i' => {
            if matches!(prev, 'a' | 'o' | 'u' | 'e' | 'ï') {
                return true; // -aient, -oient, -uient
            }
            // -ient: nouns unless a known -ier verb stem
            ends("ni") || ends("gi") || ends("ndi") || ends("fi") || ends("pli") || ends("bli") || ends("cri") || ends("pri") || ends("tri") || ends("vari")
                || ends("mari") || ends("pari") || ends("tudi") || ends("rci") || ends("éci") || ends("oci") || ends("ici")
        }
        'a' | 'o' | 'u' | 'é' | 'e' | 'y' | 'ï' | 'ë' | 'ô' | 'û' => true,
        'c' => ends("nc") || ends("rc") || ends("ac"),
        'g' => !ends("ng") || true,
        't' => true,
        's' => true,
        'd' => {
            if ends("nd") || ends("rd") || ends("od") || ends("ad") || ends("èd") || ends("oud") || ends("aud") {
                return true;
            }
            if ends("id") || ends("ud") || ends("éd") {
                return false;
            }
            true
        }
        'l' => {
            if ends("ul") && !ends("oul") && !ends("eul") {
                return false;
            }
            true
        }
        'n' => true,
        'r' => {
            if ends("ér") || ends("curr") || ends("torr") || ends("aberr") {
                return false; // différent, concurrent, torrent; but errent, serrent, enterrent
            }
            true
        }
        'p' | 'b' | 'f' | 'v' | 'h' | 'x' | 'z' | 'ç' => true,
        _ => true,
    }
}

/// The core letter scan.
fn rules(w: &str) -> Vec<Seg> {
    let rw = rewrite(w);
    let c: Vec<char> = crate::chars::vec(&rw);
    let n = c.len();
    let tail = silent_tail(&c);
    let m = n - tail; // pronounced region
    // the last pronounced letter is a silent e? (for syllable structure)
    let total_vowels = c[..m].iter().filter(|&&x| is_vl(x) || x == NAS_A || x == 'ə').count();
    let final_e_silent = m >= 2 && c[m - 1] == 'e' && (!is_vl(c[m - 2]) || (c[m - 2] == 'u' && m >= 3 && matches!(c[m - 3], 'q' | 'g'))) && total_vowels >= 2 && (tail == 0 || matches!(c[m], 's' | 'n'));
    let me = if final_e_silent { m - 1 } else { m };
    let at = |i: usize| -> char { if i < n { c[i] } else { '#' } };
    let in_region = |i: usize| i < m;
    let tail_first = at(m);
    // onset cluster (obstruent + liquid)
    let onset = |a: char, b: char| matches!(a, 'p' | 'b' | 't' | 'd' | 'k' | 'g' | 'f' | 'v' | 'c') && matches!(b, 'l' | 'r');
    // length of the consonant unit starting at j (0 if none / vowel / silent h)
    let cons_len = |j: usize| -> usize {
        if j >= me {
            return 0;
        }
        let a = c[j];
        if is_vl(a) || a == 'h' || a == 'ə' || a == NAS_A {
            return 0;
        }
        let b = at(j + 1);
        if j + 1 < me && (a == b) && !matches!(a, TCH) {
            return 2;
        }
        match (a, b) {
            ('c', 'h') | ('s', 'h') | ('g', 'n') => 2,
            ('q', 'u') => 2,
            ('g', 'u') if is_front(at(j + 2)) => 2,
            _ => 1,
        }
    };
    // is the vowel ending right before j in a closed syllable?
    let closed = |j: usize| -> bool {
        let l1 = cons_len(j);
        if l1 == 0 {
            return false;
        }
        let k = j + l1;
        if k >= me {
            return true;
        }
        let l2 = cons_len(k);
        if l2 == 0 {
            return false;
        }
        let a = c[j];
        let kk = k + l2;
        if onset(a, c[k]) && kk < me && (is_vl(c[kk]) || c[kk] == 'ə') {
            return false;
        }
        true
    };
    let vowel_after = |j: usize| -> bool {
        // a vowel letter follows j (looking through a silent h)
        let mut k = j;
        while k < m && c[k] == 'h' {
            k += 1;
        }
        k < m && (is_vl(c[k]) || c[k] == 'ə' || c[k] == NAS_A)
    };
    let mut out: Vec<Seg> = Vec::with_capacity(n + 2);
    let mut i = 0usize;
    while i < m {
        let ch = c[i];
        if ch == NAS_A {
            out.push(vow("ɑ̃"));
            i += 1;
            continue;
        }
        if ch == 'ə' {
            out.push(Seg { ph: "ə", v: true, schwa: true });
            i += 1;
            continue;
        }
        if is_vl(ch) {
            // collect the vowel run
            let start = i;
            let mut j = i;
            while j < m && is_vl(c[j]) && (j == start || !breaks_run(c[j])) {
                j += 1;
            }
            // split off a final silent e: it belongs to no run
            let run: Vec<char> = c[start..j].to_vec();
            let next_is_vowel_after_h = vowel_after(j);
            vowel_run(&run, &c, start, j, m, me, tail_first, &closed, next_is_vowel_after_h, &mut out, &mut i, w);
            continue;
        }
        let nx = at(i + 1);
        let nx2 = at(i + 2);
        let pv = if i > 0 { c[i - 1] } else { '#' };
        let prev_vowel_letter = i > 0 && (is_vl(c[i - 1]) || c[i - 1] == 'ə' || c[i - 1] == NAS_A);
        let next_front = is_front(nx) && in_region(i + 1);
        match ch {
            'b' => {
                if nx == 'b' {
                    i += 1;
                }
                let voiceless = !w.starts_with("subsist") && matches!(at(i + 1), 't' | 's' | 'c' | 'p' | 'f' | 'k' | 'q') && in_region(i + 1);
                out.push(seg(if voiceless { "p" } else { "b" }));
            }
            'c' => {
                if nx == 'h' {
                    let k = ch_is_k(&c, i);
                    out.push(seg(if k { "k" } else { "ʃ" }));
                    i += 1;
                } else if nx == 'c' {
                    if is_front(nx2) {
                        out.push(seg("k"));
                        out.push(seg("s"));
                    } else {
                        out.push(seg("k"));
                    }
                    i += 1;
                } else if next_front || nx == 'œ' && matches!(nx2, 'l' | 'n' | 'm') {
                    out.push(seg("s"));
                } else if nx == 'k' {
                    // handled by rewrite; defensive
                } else {
                    out.push(seg("k"));
                }
            }
            'ç' => out.push(seg("s")),
            TCH => {
                out.push(seg("t"));
                out.push(seg("ʃ"));
            }
            'd' => {
                if nx == 'd' {
                    i += 1;
                }
                out.push(seg("d"));
            }
            'f' => {
                if nx == 'f' {
                    i += 1;
                }
                out.push(seg("f"));
            }
            'g' => {
                if nx == 'g' {
                    // only suggérer has /ɡʒ/ (jogger, groggy, taguer)
                    if is_front(nx2) && (matches!(nx2, 'é' | 'è') || w.contains("suggest")) {
                        out.push(seg("ɡ"));
                        // next g becomes ʒ
                    } else {
                        i += 1;
                        out.push(seg("ɡ"));
                    }
                } else if nx == 'n' && in_region(i + 1) {
                    if gn_is_hard(&c, i) {
                        out.push(seg("ɡ"));
                    } else {
                        out.push(seg("ɲ"));
                        i += 1;
                    }
                } else if next_front {
                    out.push(seg("ʒ"));
                    // silent e in ge + a/o/u
                    if nx == 'e' && matches!(nx2, 'a' | 'o' | 'â' | 'ô' | NAS_A) && in_region(i + 2) {
                        i += 1;
                    }
                } else if nx == 'u' {
                    let gueil = nx2 == 'e' && at(i + 3) == 'i' && at(i + 4) == 'l';
                    let guy = nx2 == 'y' && is_vl(at(i + 3));
                    // the u of aiguille, inguinal is sounded (TLFi: aiguillage, inguinal); Guatemala, Guadeloupe with /ɡw/
                    let sounded = nx2 == 'i' && ["aiguill", "lingui", "inguina"].iter().any(|x| w.contains(x));
                    if nx2 == 'a' && (w.contains("guat") || w.contains("guad")) && !w.starts_with("aigua") {
                        out.push(seg("ɡ"));
                        out.push(seg("w"));
                        i += 1;
                    } else if matches!(nx2, 'e' | 'i' | 'y' | 'é' | 'è' | 'ê' | 'a' | 'o' | 'â' | 'ô' | NAS_A) && in_region(i + 2) && !gueil && !guy && !sounded {
                        out.push(seg("ɡ"));
                        i += 1; // silent u
                    } else {
                        out.push(seg("ɡ"));
                    }
                } else if nx == 't' {
                    // doigt, longtemps: silent g
                } else {
                    out.push(seg("ɡ"));
                }
            }
            'h' => {}
            'j' => {
                if w.starts_with("jazz") {
                    out.push(seg("d"));
                }
                out.push(seg("ʒ"));
            }
            'k' => {
                if nx == 'k' {
                    i += 1;
                }
                out.push(seg("k"));
            }
            'l' => {
                if nx == 'l' {
                    i += 1;
                }
                out.push(seg("l"));
            }
            'm' => {
                if nx == 'm' {
                    i += 1;
                }
                out.push(seg("m"));
            }
            'n' => {
                if nx == 'n' {
                    i += 1;
                }
                if nx == 'g' && i + 2 == m && pv == 'i' && i >= 2 && !is_vl(c[i - 2]) {
                    out.push(seg("ŋ"));
                    i += 1;
                } else {
                    out.push(seg("n"));
                }
            }
            'p' => {
                if nx == 'p' {
                    i += 1;
                }
                if pv == 'm' && nx == 't' && (w.contains("compt") || w.contains("dompt") || w.contains("prompt") || (w.starts_with("exempt") && !w.contains("exempti"))) {
                    // compter, prompt: silent p
                } else if pv == 'a' && nx == 't' && w.starts_with("bapt") {
                    // baptême
                } else if pv == 'l' && nx == 't' && w.contains("sculpt") {
                    // sculpter
                } else {
                    out.push(seg("p"));
                }
            }
            'q' => {
                out.push(seg("k"));
                if nx == 'u' && in_region(i + 1) {
                    if kw_qua(&c, i) {
                        out.push(seg("w"));
                    }
                    i += 1;
                }
            }
            'r' => {
                if nx == 'r' {
                    i += 1;
                }
                // courrai, mourrait: the r of the stem and the r of the ending
                out.push(seg(if nx == 'r' && double_r(w) { "ʁʁ" } else { "ʁ" }));
            }
            's' => {
                if nx == 's' {
                    i += 1;
                    out.push(seg("s"));
                } else if nx == 'h' && !w.starts_with("désh") {
                    i += 1;
                    out.push(seg("ʃ"));
                } else if nx == 'c' && is_front(nx2) {
                    i += 1;
                    out.push(seg("s"));
                } else if prev_vowel_letter && (vowel_after(i + 1) || nx == 'y' || nx == 'ə') && in_region(i + 1) {
                    out.push(seg(if s_stays_voiceless(&c, i) { "s" } else { "z" }));
                } else if pv == 'n' && i >= 4 && c[i - 4..i] == ['t', 'r', 'a', 'n'] && vowel_after(i + 1) && !(nx == 'e' && i + 2 >= m) {
                    out.push(seg("z"));
                } else if pv == 'b' && w.starts_with("subsist") || matches!(nx, 'b') && w.starts_with("presby") {
                    out.push(seg("z")); // before a voiced consonant (TLFi: presbyte)
                } else {
                    out.push(seg("s"));
                }
            }
            't' => {
                if nx == 't' {
                    i += 1;
                }
                if nx == 'i' && ti_is_s(&c, i, m) {
                    out.push(seg("s"));
                } else if nx == 'z' {
                    out.push(seg("t"));
                    out.push(seg("s"));
                    i += 1;
                } else {
                    out.push(seg("t"));
                }
            }
            TH => out.push(seg("t")),
            'v' => out.push(seg("v")),
            'w' => out.push(seg("w")),
            'x' => {
                if i == 0 {
                    out.push(seg(if matches!(nx, 'i' | 'y') { "k" } else { "ɡ" }));
                    out.push(seg(if matches!(nx, 'i' | 'y') { "s" } else { "z" }));
                } else if pv == 'e' && (i == 1 || (i == 3 && (w.starts_with("ine") || w.starts_with("coe") || w.starts_with("pre") || w.starts_with("rée")) ) || (i == 2 && w.starts_with("he"))) && vowel_after(i + 1) || pv == 'é' && w.contains("éexist") || pv == 'e' && w.contains("éexist") {
                    out.push(seg("ɡ"));
                    out.push(seg("z"));
                } else if nx == 'c' && is_front(nx2) {
                    out.push(seg("k"));
                } else if nx == 'i' && w.contains("xième") {
                    out.push(seg("z"));
                } else if w.starts_with("soix") && i == 3 {
                    out.push(seg("s"));
                } else {
                    out.push(seg("k"));
                    out.push(seg("s"));
                }
            }
            'z' => {
                if nx == 'z' {
                    i += 1;
                }
                out.push(seg("z"));
            }
            'ñ' => out.push(seg("ɲ")),
            _ => {}
        }
        i += 1;
    }
    // a word with no nucleus at all but a final silent e ("le", "que"): ə
    if !out.iter().any(|g| g.v) && m >= 1 && c[m - 1] == 'e' {
        out.push(vow("ə"));
    }
    finish(out)
}

/// Future and conditional of courir and mourir: two r are heard (il courait, il courrait; TLFi: mourrai [muʀ(ʀ)ɛ]).
fn double_r(w: &str) -> bool {
    let Some(at) = w.find("ourr") else { return false };
    let (a, b) = (&w[..at], &w[at + 4..]);
    (a.ends_with('m') || a == "c" || a.ends_with('c')) && matches!(b, "a" | "ai" | "as" | "ais" | "ait" | "aient" | "ez" | "iez" | "ions" | "ons" | "ont")
}

/// Does `ch` read /k/ here (Greek words)?
fn ch_is_k(c: &[char], i: usize) -> bool {
    let rest: String = c[i..].iter().collect();
    let before: String = c[..i].iter().collect();
    // Greek parts: tachycardie, malachite, chiropracteur, cholestérol, mitochondrie, ichthyologie, stœchiométrie
    const START: &[&str] = &["cholé", "cholin", "choliq", "cholag", "chondro", "chirop", "chirom", "chélat", "chéloï", "chélo", "chilop", "chalcé", "chalco", "chariclé", "chénop", "chitineu", "charit$", "charites$", "charybd"];
    const AROUND: &[(&str, &str)] = &[
        ("ta", "chy"), ("ma", "chite"), ("mala", "chi"), ("mani", "ché"), ("sto", "chast"), ("bra", "chi"), ("bra", "chy"), ("bra", "chio"), ("di", "chotom"), ("di", "chog"), ("tri", "chom"), ("tri", "chop"), ("tri", "chol"), ("tri", "chotom"), ("tri", "chin"), ("mel", "chi"), ("a", "chéen"), ("a", "chémén"),
        ("caté", "chum"), ("exar", "ch"), ("ichal", "ch"), ("ori", "chal"), ("auro", "ch"), ("or", "chid"), ("or", "chit"), ("or", "chial"), ("or", "chest"), ("é", "chinod"), ("é", "chinoc"), ("ony", "cho"), ("a", "chéi"), ("tra", "chéi"), ("tra", "chéo"), ("st\u{153}", "chi"), ("i", "chty"), ("i", "chth"), ("ti", "chum"),
        ("li", "chén"), ("dia", "chyl"), ("hésy", "cha"), ("syn", "chy"), ("pa", "chyp"), ("zuri", "cho"), ("héo", "ch"), ("o", "chlo"), ("mani", "chaï"), ("mito", "cho"), ("hypo", "chon"), ("o", "chond"), ("tauro", "cho"), ("glyco", "cho"), ("méne", "ch"), ("épi", "chér"),
    ];
    let hit = |r: &str| r.strip_suffix('$').map_or(rest.starts_with(r), |x| rest == x);
    if START.iter().any(|r| hit(r)) && !before.ends_with("pi") && !["a", "î"].iter().any(|b| before.ends_with(b) && rest.starts_with("chiro")) || AROUND.iter().any(|(b, r)| rest.starts_with(r) && (before == *b || b.chars().count() > 1 && before.ends_with(b))) {
        return true;
    }
    let nx2 = c.get(i + 2).copied().unwrap_or('#');
    // psychique, psychisme, psyché (but psychiatre); chti, chtarbé, chleuh
    if before.ends_with("psy") && (rest.starts_with("chi") && !rest.starts_with("chia") || rest == "ché" || rest == "chés") || i == 0 && (nx2 == 't' && !rest.starts_with("cht\u{f4}") && !rest.starts_with("chton") || rest.starts_with("chleu")) {
        return false;
    }
    const LEARNED: &[(&str, &str)] = &[
        ("tri", "cho"), ("doli", "cho"), ("é", "chidn"), ("dia", "doch"), ("tro", "chant"), ("in", "choat"), ("tra", "ché"), ("caté", "chol"), ("cer", "chos"), ("", "chalda"), ("a", "chillée"),
    ];
    if LEARNED.iter().chain(LEARNED_DEV).any(|(b, r)| (if b.is_empty() || b.chars().count() == 1 { before == *b || b.is_empty() && i == 0 } else { before.ends_with(b) }) && rest.starts_with(r) && !(*b == "tri" && (rest.starts_with("choi") || matches!(rest.as_str(), "chons" | "chon" | "chot"))) && !(*b == "tra" && !rest.starts_with("chéi") && !rest.starts_with("chéo"))) {
        return true;
    }
    if rest.starts_with("cholest") || rest.starts_with("chianti") {
        return true;
    }
    if matches!(nx2, 'r' | 'l' | 'n' | 't') {
        return true;
    }
    for p in ["chao", "chor", "chœ", "chlo", "chrom", "chron", "chir", "chim"] {
        if rest.starts_with(p) && !rest.starts_with("chose") && !rest.starts_with("choix") && !rest.starts_with("chou") && !rest.starts_with("chois") && !rest.starts_with("chirurg") && !rest.starts_with("chimi") && !rest.starts_with("chimère") {
            return p != "chir" && p != "chim";
        }
    }
    if before.ends_with("te") && (rest.starts_with("chn") || rest == "ch") {
        return true;
    }
    if before.ends_with("psy") || before == "ar" && (rest.starts_with("ché") || rest.starts_with("cha")) && !rest.starts_with("chal") && !rest.starts_with("chan") && !rest.starts_with("char") {
        return true;
    }
    if before == "é" && rest.starts_with("cho") && !rest.starts_with("chou") || before.ends_with("or") && rest.starts_with("ch") && (rest.starts_with("che") && before == "or") {
        return true;
    }
    false
}

/// The nasal of the Greek penta- and of benz-: pentagone, benzène, cyclopentane, benjoin.
fn greek_en(c: &[char], at: usize) -> bool {
    let rest: String = c[at..].iter().collect();
    let before: String = c[..at].iter().collect();
    ["enta", "enté", "ento", "entè"].iter().any(|r| rest.starts_with(r)) && (before == "p" || ["cyclop", "néop", "isop"].iter().any(|b| before.ends_with(b)))
        || (rest.starts_with("enz") || rest.starts_with("enjoin")) && before.ends_with('b')
}

fn gn_is_hard(c: &[char], i: usize) -> bool {
    let rest: String = c[i..].iter().collect();
    let before: String = c[..i].iter().collect();
    if i == 0 {
        return true;
    }
    if before == "i" && !["gnor", "gnob", "gnom", "gnar", "gnac"].iter().any(|r| rest.starts_with(r)) {
        return true; // igné, ignifuge; but ignorer, ignoble, ignominie /iɲ/
    }
    if before.ends_with("répu") || before == "i" {
        return false;
    }
    for (b, r) in [("dia", "gn"), ("a", "gnos"), ("co", "gniti"), ("co", "gnition"), ("sta", "gn"), ("ma", "gnat"), ("ma", "gnum"),  ("pro", "gnath"), ("pu", "gna"), ("inexpu", "gn"), ("", "gnom"), ("", "gnos"), ("", "gnou")] {
        if (b.is_empty() || before.ends_with(b)) && rest.starts_with(r) && !(r == "gnos" && b.is_empty()) {
            return true;
        }
    }
    false
}

fn kw_qua(c: &[char], i: usize) -> bool {
    let rest: String = c[i..].iter().collect();
    let before: String = c[..i].iter().collect();
    rest.starts_with("qua")
        && !(["quadrill"].iter().chain(QUADR_DEV).any(|x| rest.starts_with(x)) || rest.starts_with("quarri"))
        && (before == "a" || before == "é" || before == "s" || before.ends_with("adé") || before == "iné" || rest.starts_with("quartet") || before == "é" || rest.starts_with("quadr") || rest.starts_with("quartz"))
}

/// `ti` + vowel read as /sj/ (nation, patient, initial, essentiel, ambitieux)?
fn ti_is_s(c: &[char], i: usize, m: usize) -> bool {
    let rest: String = c[i..m].iter().collect();
    let before: String = c[..i].iter().collect();
    if before.ends_with('s') || before.ends_with('x') {
        return false;
    }
    // anti- before a vowel, étiologie, étioler, petiot
    if before == "an" || before == "é" && rest.starts_with("tiol") || rest == "tio" && c.get(m) == Some(&'t') || before == "pe" {
        return false;
    }
    if (rest == "tien" || rest == "tienne") && before.ends_with(['o', 'u', 'n']) && !["sou", "main", "con", "entre", "kan"].iter().any(|x| before.ends_with(x)) {
        return true;
    }
    if rest == "tion" && before.ends_with('é') && m < c.len() && c[m] == 's' {
        return false;
    }
    if rest.starts_with("tio") && !rest.starts_with("tiot") {
        return true;
    }
    if rest.starts_with("tia") && !rest.starts_with("tiar") && !rest.starts_with("tiag") {
        return true;
    }
    if rest.starts_with("tium") {
        return true;
    }
    if rest.starts_with("tiel") || rest.starts_with("tieu") || rest.starts_with("tienc") || rest.starts_with("tiens") && false {
        return true;
    }
    let word_final = m == c.len() || c[m] == 's';
    if rest == "tie" && ["abou", "englou", "abru", "apla", "amor", "bâ", "rô"].iter().any(|x| before.ends_with(x)) {
        return false; // participles of -ir verbs
    }
    if rest == "tie" && word_final && before.chars().last().map_or(false, |l| is_vl(l) && l != 'â') {
        return true;
    }
    if rest == "tie" && !word_final {
        return before.ends_with("ini");
    }
    if rest == "tie" && (before.ends_with("cra") || before.ends_with("ma") || before.ends_with("éti") || before.ends_with("inu") || before.ends_with("iner") || before.ends_with("ine") || before.ends_with("ophé") || before.ends_with("péripé") || before.ends_with("facé") || before.ends_with("supréma") || before.ends_with("prima") || before.ends_with("iner") || before.ends_with("inep")) {
        return true;
    }
    if rest == "tien" && (before.ends_with('a') || before.ends_with('i') || before.ends_with('y')) {
        return true;
    }
    if rest.starts_with("tient") && rest.len() <= 6 && i > 0 && is_vl(c[i - 1]) && !matches!(c[i - 1], 'e' | 'é' | 'ə') {
        return true;
    }
    false
}

fn s_stays_voiceless(c: &[char], i: usize) -> bool {
    let before: String = c[..i].iter().collect();
    let rest: String = c[i..].iter().collect();
    // a second part in s-: psychosocial, milliseconde, désynchroniser, parasympathique, transsexuel, immunosuppresseur
    const FIRST: &[&str] = &["psycho", "vidéo", "liposo", "électro", "immuno", "géo", "agro", "paléo", "endo", "ortho", "extra", "para", "uni", "bi", "tri", "quadri", "octo", "déci", "dé", "équi", "infra", "métro", "tran", "tranc", "chrono", "ostéo", "radio", "thermo", "hydro", "écho", "eu", "lipo", "imparo", "impari", "iso"];
    const SECOND: &[&str] = &["seconde", "sexu", "sexe", "syn", "sym", "syll", "social", "socio", "somat", "sensib", "sensoriel", "solid", "solvat", "sulf", "ségrég", "sélect", "sism", "syst", "suppress", "surveill", "solaire", "soluble", "succion", "son$", "sons$", "sauri", "saure", "sonn", "sol$", "sols$"];
    let second = |r: &str| r.strip_suffix('$').map_or(rest.starts_with(r), |x| rest == x);
    if rest.starts_with("seconde") && before.chars().count() >= 3 && !before.ends_with("re") {
        return true;
    }
    if (FIRST.contains(&before.as_str()) || matches!(before.as_str(), "pré" | "re" | "co")) && SECOND.iter().any(|r| second(r)) && !(rest.starts_with("sonn") && matches!(before.as_str(), "re" | "dé")) && !(before == "bi" && rest.starts_with("son")) {
        return true;
    }
    if before == "aéro" && rest.starts_with("sol") || before == "pergéli" || before == "primé" || before == "prime" {
        return true;
    }
    for p in ["anti", "mono", "poly", "foto", "micro", "contre", "entre", "tourne", "vrai", "pré", "a", "re", "auto", "télé", "co", "bio", "éco", "multi", "ultra", "hyper", "super", "homo", "hétéro", "pseudo", "proto", "mi", "di"] {
        if (before == p || (p == "vrai" && before == "invrai")) && !matches!(p, "a" | "re" | "co" | "mi" | "di" | "pré") {
            return true;
        }
    }
    if before == "a" && (c.get(i + 1) == Some(&'y') || c[i + 1..].starts_with(&['o', 'c']) || c[i + 1..].starts_with(&['e', 'p']) || c[i + 1..].starts_with(&['e', 'x'])) {
        return true;
    }
    if before == "pré" && (c[i + 1..].starts_with(&['u', 'p']) || c[i + 1..].starts_with(&['é', 'a'])) {
        return true;
    }
    if before == "re" && (c[i + 1..].starts_with(&['a', 'l']) || c[i + 1..].starts_with(&['u', 'r']) || c[i + 1..].starts_with(&['o', 'u'])) {
        return true;
    }
    false
}

/// Pronounce a vowel run `run` (letters c[start..j]) and advance `i` past it
/// (and past a consumed `ll`/`l` or nasal consonant). All vowel quality
/// decisions live here.
#[allow(clippy::too_many_arguments)]
fn vowel_run(
    run_in: &[char],
    c: &[char],
    start: usize,
    j: usize,
    m: usize,
    me: usize,
    tail_first: char,
    closed: &dyn Fn(usize) -> bool,
    vowel_follows: bool,
    out: &mut Vec<Seg>,
    i: &mut usize,
    w: &str,
) {
    let n = c.len();
    let at = |k: usize| -> char { if k < n { c[k] } else { '#' } };
    let prev = if start > 0 { c[start - 1] } else { '#' };
    let prev2 = if start > 1 { c[start - 2] } else { '#' };
    // after an obstruent+liquid cluster, i/u stay vowels (client, cruel)
    let after_cluster = matches!(prev, 'l' | 'r') && matches!(prev2, 'p' | 'b' | 't' | 'd' | 'k' | 'g' | 'f' | 'v' | 'c');
    let word_initial = start == 0;
    let push_v = |out: &mut Vec<Seg>, p: &'static str| out.push(vow(p));

    // ---- ill / il: a yod closes the run (travail, soleil, fille, feuille, accueil)
    let mut run: Vec<char> = run_in.to_vec();
    let mut yod_l = 0usize;
    if j < me && c[j] == 'l' && run.last() == Some(&'i') {
        let ll = j + 1 < me && c[j + 1] == 'l';
        let l_final = j + 1 >= m;
        let stem_ok = run.len() >= 2 && !(run.len() == 2 && matches!(run[0], 'u' | 'o'));
        if ll || (l_final && stem_ok) {
            if run.len() == 1 && ill_is_l(w, start) {
                // ville, mille, illusion: plain l
            } else {
                yod_l = if ll { 2 } else { 1 };
            }
        }
    }
    if yod_l > 0 {
        if run.len() == 1 {
            push_v(out, "i");
        } else {
            run.pop();
            let stem: String = run.iter().collect();
            match stem.as_str() {
                "a" | "ai" | "â" => push_v(out, "a"),
                "e" | "ei" => push_v(out, "ɛ"),
                "eu" | "œu" | "ue" | "œ" | "oeu" => push_v(out, "œ"),
                "ou" => push_v(out, "u"),
                "u" => {
                    out.push(seg("y"));
                    push_v(out, "i");
                }
                "ie" | "iei" => {
                    out.push(seg("j"));
                    push_v(out, "ɛ");
                }
                "ia" | "ua" | "oua" => {
                    // piailler, victuaille, ouaille
                    out.push(seg(if stem == "ia" { "j" } else if stem == "ua" { "y" } else { "w" }));
                    push_v(out, "a");
                }
                "oa" => {
                    push_v(out, "ɔ");
                    push_v(out, "a");
                }
                _ => {
                    // rare: pronounce the stem then i
                    let mut dummy = start;
                    vowel_run(&run, c, start, j, m, me, tail_first, closed, false, out, &mut dummy, w);
                    push_v(out, "i");
                }
            }
        }
        out.push(seg("j"));
        *i = j + yod_l;
        return;
    }

    // nasal consonant after the run?
    let nasal_after = {
        let k = j;
        if k < m && matches!(c[k], 'n' | 'm') {
            let a = at(k + 1);
            if k + 1 >= m {
                true
            } else if a == c[k] || (c[k] == 'm' && a == 'n') {
                false
            } else if a == 'h' {
                !(k + 2 < m && is_vl(at(k + 2)))
            } else if is_vl(a) || a == 'ə' {
                false
            } else if a == 'g' && k + 2 == m && run.last() == Some(&'i') && start > 0 && !is_vl(c[start - 1]) {
                false // -ing
            } else {
                true
            }
        } else {
            false
        }
    };
    let nasal_letter = if nasal_after { c[j] } else { '#' };
    let at_end = j >= m; // the run reaches the end of the pronounced region
    let no_tail = j >= n; // nothing at all follows (not even silent letters)
    let end_after_nasal = nasal_after && j + 1 >= m;
    let closed_after = closed(j);
    let r = run.len();
    let mut k = 0usize;
    // the previous element emitted a glide (j/w/ɥ): the next e is a real vowel
    let mut prev_glide = false;
    // the previous element was i/y/é: a following en is ɛ̃
    let mut prev_front = false;
    let nvowels = w.chars().filter(|&x| is_vl(x)).count();
    // is a run-final e (at run index kpos) silent?  joue/jouent/licenciement yes; jouer/pierre no
    let e_silent = |kpos: usize| -> bool {
        kpos + 1 == r
            && run[kpos] == 'e'
            && ((at_end && !matches!(tail_first, 'r' | 'z' | 'd' | 't'))
                || (!at_end && !nasal_after && !closed_after && j < me && !(j + 1 < m && c[j + 1] == c[j])))
    };
    while k < r {
        let a = run[k];
        let b = if k + 1 < r { run[k + 1] } else { '#' };
        let c2 = if k + 2 < r { run[k + 2] } else { '#' };
        let last_elem = |k: usize, len: usize| k + len >= r;
        let more_after = |k: usize, len: usize| k + len < r;
        // ---- ay with a full a (bayou, kayak); aï, oï with a glide (thaï, samouraï, koï); a|ou (saoudien)
        if a == 'a' && b == 'y' && (more_ay(w)) {
            push_v(out, "a");
            out.push(seg("j"));
            prev_glide = true;
            k += 2;
            continue;
        }
        if a == 'a' && b == 'o' && c2 == 'u' && start > 0 && !w.contains("saoul") && w != "daoust" && !w.starts_with("caoutch") {
            push_v(out, "a");
            k += 1;
            prev_glide = false;
            prev_front = false;
            continue;
        }
        // ---- three-letter
        if a == 'e' && b == 'a' && c2 == 'u' {
            push_v(out, "o");
            prev_glide = false;
            k += 3;
            continue;
        }
        if a == 'a' && b == 'o' && (c2 == 'u' || c2 == 'û') {
            push_v(out, "u");
            prev_glide = false;
            k += 3;
            continue;
        }
        // ---- two-letter
        let mut done = true;
        match (a, b) {
            ('a', 'u') => {
                push_v(out, if at(j) == 'r' && last_elem(k, 2) { "ɔ" } else { "o" });
                k += 2;
            }
            ('a', 'i') | ('a', 'î') | ('a', 'y') | ('e', 'i') | ('e', 'y') | ('e', 'î') => {
                let is_y = b == 'y';
                let more = more_after(k, 2);
                if last_elem(k, 2) && nasal_after {
                    push_v(out, "ɛ̃");
                    k += 2;
                    continue;
                }
                if a == 'a' && b == 'i' && prev == 'f' && at(j) == 's' && j + 1 < m && (is_vl(at(j + 1)) || at(j + 1) == 'ə') {
                    out.push(Seg { ph: "ə", v: true, schwa: false });
                    k += 2;
                    continue;
                }
                // -rai (future) and ai: e
                let noun_ai = matches!(w, "balai" | "délai" | "essai" | "minerai" | "remblai" | "étai" | "vrai" | "quai" | "mai" | "gai" | "geai" | "chai" | "lai" | "rai" | "bai" | "ai");
                let ph = if last_elem(k, 2) && no_tail && a == 'a' && !is_y && ((nvowels >= 2 && !noun_ai) || w == "ai") {
                    "e"
                } else {
                    "ɛ"
                };
                push_v(out, ph);
                if is_y && (more || vowel_follows) {
                    out.push(seg("j"));
                    prev_glide = true;
                    k += 2;
                    continue;
                }
                k += 2;
            }
            ('e', 'u') | ('e', 'û') | ('œ', 'u') => {
                if last_elem(k, 2) && nasal_after {
                    push_v(out, "œ̃");
                    k += 2;
                    continue;
                }
                let more = more_after(k, 2);
                let ph = if at(j) == 'r' && !more && (w.ends_with("eurement") && !w.ends_with("heureusement") || w.ends_with("eurant")) { "œ" } else if b == 'û' || more { "ø" } else { eu_quality(c, j, m, me, closed_after) };
                push_v(out, ph);
                k += 2;
            }
            ('o', 'i') | ('o', 'î') | ('o', 'y') => {
                let is_y = b == 'y';
                let more = more_after(k, 2);
                out.push(seg("w"));
                if last_elem(k, 2) && nasal_after && !is_y {
                    push_v(out, "ɛ̃");
                    k += 2;
                    continue;
                }
                push_v(out, "a");
                if is_y && (more || vowel_follows) {
                    out.push(seg("j"));
                    prev_glide = true;
                    k += 2;
                    continue;
                }
                k += 2;
            }
            ('o', 'u') | ('o', 'û') | ('o', 'ù') => {
                let more = more_after(k, 2);
                // ou + vowel -> w (oui, jouer), but not before a final silent e (joue, jouent)
                let next_e_silent = more && e_silent(k + 2);
                if (more && !next_e_silent) || (vowel_follows && !more && !after_cluster) {
                    if after_cluster {
                        push_v(out, "u");
                        prev_glide = true;
                        prev_front = false;
                        k += 2;
                        continue;
                    } else {
                        out.push(seg("w"));
                        prev_glide = true;
                        prev_front = false;
                        k += 2;
                        continue;
                    }
                } else {
                    push_v(out, "u");
                }
                k += 2;
            }
            ('u', 'i') | ('u', 'y') | ('û', 'i') => {
                let is_y = b == 'y';
                let more = more_after(k, 2);
                if after_cluster {
                    push_v(out, "y");
                } else {
                    out.push(seg("y"));
                }
                if last_elem(k, 2) && nasal_after {
                    push_v(out, "ɛ̃");
                    k += 2;
                    continue;
                }
                push_v(out, "i");
                if is_y && (more || vowel_follows) {
                    out.push(seg("j"));
                    prev_glide = true;
                    k += 2;
                    continue;
                }
                prev_front = true;
                prev_glide = false;
                k += 2;
                continue;
            }
            ('e', 'a') if matches!(prev, 'g' | 'j') => {
                // Jean, mangeant, geai: the e is silent
                k += 1;
            }
            ('e', 'e') => {
                push_v(out, "i");
                k += 2;
            }
            ('o', 'o') => {
                let before: String = c[..start].iter().collect();
                if (before == "c" && matches!(at(j), 'p' | 'r' | 'c')) || before == "z" {
                    push_v(out, "ɔ");
                    push_v(out, "ɔ");
                } else if before == "alc" {
                    push_v(out, "ɔ");
                } else {
                    push_v(out, "u");
                }
                k += 2;
            }
            _ => done = false,
        }
        if done {
            prev_glide = false;
            prev_front = false;
            continue;
        }
        // ---- single letters
        match a {
            'a' | 'à' | 'ä' | 'â' => {
                if last_elem(k, 1) && nasal_after {
                    push_v(out, "ɑ̃");
                } else {
                    push_v(out, if a == 'â' { "aː" } else { "a" });
                }
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            'é' => {
                push_v(out, "e");
                prev_glide = false;
                prev_front = true;
                k += 1;
            }
            'è' | 'ê' | 'ë' => {
                if last_elem(k, 1) && nasal_after {
                    push_v(out, "ɛ̃");
                } else {
                    push_v(out, "ɛ");
                }
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            'e' => {
                let is_last = last_elem(k, 1);
                let after_vowel = k > 0 && !prev_glide && !matches!(run[k - 1], 'é' | 'o');
                if is_last && nasal_after {
                    let ph = if greek_en(c, start) {
                        "ɛ̃"
                    } else if prev_front || (k > 0 && matches!(run[k - 1], 'i' | 'y' | 'é')) {
                        // ien / yen / éen
                        if end_after_nasal {
                            // -ient: noun (client, patient) -> ɑ̃, verb (vient, tient) -> ɛ̃
                            let t_follows = j + 1 < n && c[j + 1] == 't';
                            if t_follows && !ient_is_tenir(w) { "ɑ̃" } else { "ɛ̃" }
                        } else if w.starts_with("bien") || w.starts_with("rien") || (at(j + 1) == 'd' && at(j + 2) == 'r') {
                            "ɛ̃"
                        } else {
                            "ɑ̃"
                        }
                    } else if end_after_nasal && !after_vowel && !prev_glide && nasal_letter == 'n' && !is_vl(prev) && prev != '#' && nvowels >= 2 && j + 1 >= n {
                        // -en after a consonant (abdomen, pollen): ɛn
                        push_v(out, "ɛ");
                        out.push(seg("n"));
                        *i = j + 1;
                        return;
                    } else {
                        "ɑ̃"
                    };
                    push_v(out, ph);
                    k += 1;
                    continue;
                }
                if after_vowel {
                    // e after a full vowel: silent (paiement, joue), unless it carries the
                    // final syllable before a silent r/z/d/t (créer, jouer, jouet)
                    if at_end {
                        match tail_first {
                            'r' | 'z' | 'd' => push_v(out, "e"),
                            't' => push_v(out, "ɛ"),
                            _ => {}
                        }
                    }
                    k += 1;
                    continue;
                }
                if !is_last {
                    // e before another vowel letter (eo, ea not after g): e
                    push_v(out, "e");
                    prev_glide = false;
                    prev_front = true;
                    k += 1;
                    continue;
                }
                if at_end {
                    // word-final e (possibly followed by silent letters)
                    let ph = match tail_first {
                        'r' | 'z' | 'd' => Some("e"),
                        't' | 'c' | 'p' => Some("ɛ"),
                        '#' | 's' | 'n' => None,
                        _ => Some("ɛ"),
                    };
                    match ph {
                        Some(p) => push_v(out, p),
                        None => {
                            // silent final e; monosyllables (le, que) get ə
                            if !out.iter().any(|g| g.v) {
                                out.push(Seg { ph: "ə", v: true, schwa: false });
                            }
                        }
                    }
                    k += 1;
                    continue;
                }
                let nx = c[j];
                if nx == 'x' {
                    push_v(out, "ɛ");
                } else if vowel_follows && !prev_glide {
                    // dehors
                    out.push(Seg { ph: "ə", v: true, schwa: true });
                } else if start == 1 && w.starts_with("desc") && is_front(at(j + 2)) {
                    push_v(out, "e"); // descendre
                } else if closed_after {
                    push_v(out, "ɛ");
                } else if j + 1 < me && c[j + 1] == nx {
                    // e before a double consonant + vowel: e (effet, cellule, intelligent),
                    // but ɛ before rr (terrain, erreur) and before ll + mute e (tellement)
                    let mute_e = j + 2 < m && c[j + 2] == 'e' && (j + 3 >= m || !is_vl(c[j + 3]));
                    // and where a mute e drops before -ment (redressement, endettement)
                    let ment = matches!(w.strip_suffix('s').unwrap_or(w).strip_suffix("ement"), Some(x) if x.ends_with(nx)) && mute_e;
                    push_v(out, if nx == 'r' || (nx == 'l' && mute_e) || ment { "ɛ" } else { "e" });
                } else if word_initial || prev_glide {
                    push_v(out, "e");
                } else if nx == 'r' && start == 3 && (w.starts_with("inter") || w.starts_with("hyper") || w.starts_with("super")) {
                    push_v(out, "ɛ");
                } else {
                    out.push(Seg { ph: "ə", v: true, schwa: true });
                }
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            'i' | 'î' | 'ï' | 'y' | 'ÿ' => {
                if a == 'ï' && r == 1 && matches!(prev, 'a' | 'o') && glide_i(w, at_end, prev) {
                    out.push(seg("j"));
                    k += 1;
                    continue;
                }
                let is_y = a == 'y';
                let more = more_after(k, 1);
                let next_e_silent = more && e_silent(k + 1);
                if last_elem(k, 1) && nasal_after {
                    push_v(out, "ɛ̃");
                    prev_front = false;
                    k += 1;
                    continue;
                }
                if (more && !next_e_silent) || (vowel_follows && !more) {
                    // glide
                    if after_cluster && !is_y {
                        push_v(out, "i");
                    }
                    out.push(seg("j"));
                    prev_glide = true;
                    prev_front = true;
                    k += 1;
                    continue;
                }
                push_v(out, "i");
                prev_glide = false;
                prev_front = true;
                k += 1;
            }
            'o' | 'ö' => {
                if last_elem(k, 1) && nasal_after {
                    push_v(out, "ɔ̃");
                } else {
                    push_v(out, o_quality(c, j, m, me, w, more_after(k, 1)));
                }
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            'ô' => {
                if last_elem(k, 1) && nasal_after {
                    push_v(out, "ɔ̃");
                } else {
                    push_v(out, "oː");
                }
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            'u' | 'û' | 'ù' | 'ü' => {
                let more = more_after(k, 1);
                let next_e_silent = more && e_silent(k + 1);
                if last_elem(k, 1) && nasal_after {
                    // um final -> ɔm
                    if nasal_letter == 'm' && end_after_nasal && j + 1 >= n {
                        push_v(out, "ɔ");
                        out.push(seg("m"));
                        *i = j + 1;
                        return;
                    }
                    push_v(out, "œ̃");
                    k += 1;
                    continue;
                }
                if (more && !next_e_silent) || (vowel_follows && !more) {
                    if after_cluster {
                        push_v(out, "y");
                    } else {
                        out.push(seg("y"));
                    }
                    prev_glide = true;
                    prev_front = false;
                    k += 1;
                    continue;
                }
                push_v(out, if a == 'û' { "yː" } else { "y" });
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            'œ' => {
                push_v(out, if j < me && !is_vl(at(j)) && at(j) != 'u' { "e" } else { "œ" });
                prev_glide = false;
                prev_front = false;
                k += 1;
            }
            _ => {
                k += 1;
            }
        }
    }
    *i = j;
    // consumed nasal consonant
    if nasal_after && out.last().map_or(false, |g| g.v && g.ph.ends_with('̃')) {
        *i = j + 1;
    }
}

/// ay read /aj/ in loans, names and regional words: bayou, kayak, cobaye.
fn more_ay(w: &str) -> bool {
    ["kayak", "bayou", "bayad", "bayonn", "mayeur", "fayot", "himalay", "sabayon", "cipay", "papaye", "maya", "biscay", "guayenn", "cacaoy", "goyav"].iter().chain(AY_DEV).any(|x| w.contains(x))
}

/// aï, oï with a glide: at the end of loans (thaï, samouraï, koï; not haï, the participle) and in a few stems.
fn glide_i(w: &str, at_end: bool, a: char) -> bool {
    if at_end {
        let s = w.strip_suffix('s').unwrap_or(w);
        return if a == 'a' { s.ends_with("aï") && !matches!(s, "haï" | "mosaï" | "hawaï" | "sinaï" | "saï" | "dalaï" | "congaï" | "haïkaï") && !w.ends_with("maïs") && w != "raïs" && s.chars().count() > 2 } else { s.ends_with("oï") && w != "loïs" };
    }
    ["thaïl", "taïg"].iter().chain(AI_DEV).any(|x| w.contains(x))
}

fn ient_is_tenir(w: &str) -> bool {
    if w.ends_with("vient") {
        return true;
    }
    if let Some(stem) = w.strip_suffix("tient") {
        return stem.is_empty()
            || ["sou", "main", "con", "ob", "re", "dé", "appar", "entre", "abs", "dis"].iter().any(|p| stem.ends_with(p));
    }
    false
}

/// ill after a consonant: /il/ in ville, mille, tranquille, million, ...
fn ill_is_l(w: &str, start: usize) -> bool {
    if start == 0 || (start == 3 && w.starts_with("dés")) {
        return true; // illusion, illégal, désillusion
    }
    // place and family names in -ville (Granville, Tréville); the common words cheville, recroqueville and Séville keep /ij/
    let sing = w.strip_suffix('s').unwrap_or(w);
    if sing.ends_with("ville") && !["cheville", "croqueville", "séville"].iter().any(|x| sing.ends_with(x)) && start + 4 == sing.chars().count() {
        return true;
    }
    // billion, trillion; the l of -illon stays a glide
    if (sing.ends_with("illion") || ILLIARD_DEV.iter().any(|x| sing.contains(x))) && ["b", "tr", "quatr", "quadr", "quint", "sext", "sept", "oct", "non", "déc"].iter().any(|x| sing.starts_with(&format!("{x}ill"))) || ["chinchilla", "papillair"].iter().any(|x| w.contains(x)) && !w.starts_with("papille") {
        return true;
    }
    for p in ["vill", "mill", "tranquill", "bacill", "oscill", "distill", "instill", "scintill" , "achill", "gill", "lill", "codicill", "pénicill", "cyrill", "capill", "pupill", "armill", "maxill", "axill", "vacill", "titill", "pusill", "imbécill"] {
        if w.starts_with(p) && !(p == "scintill" || p == "vacill" || p == "titill") {
            return true;
        }
        if let Some(pos) = w.find(p) {
            if pos > 0 && (p == "vill" || p == "mill") && (w.starts_with("vaude") || w.starts_with("deux")) {
                return true;
            }
        }
    }
    false
}

/// eu / œu: ø or œ by what follows.
fn eu_quality(c: &[char], j: usize, m: usize, _me: usize, closed_after: bool) -> &'static str {
    if j >= m {
        return "ø";
    }
    let a = c[j];
    let b = if j + 1 < m { c[j + 1] } else { '#' };
    match a {
        'z' | 'x' => return "ø",
        's' if b != 's' && (is_vl(b) || b == 'ə') => return "ø",
        't' | 'd' if j + 1 >= m || (b == 'e' && j + 2 >= m) || (b == 'r' && j + 2 < m && c[j + 2] == 'e' && j + 3 >= m) => return "ø",
        _ => {}
    }
    if closed_after {
        return "œ";
    }
    match a {
        'r' => if b == 'r' { "œ" } else { "ø" },
        'v' | 'n' | 'f' | 'b' | 'p' | 'g' | 'l' | 'j' => "œ",
        _ => "ø",
    }
}

/// o: ɔ or o by what follows.
fn o_quality(c: &[char], j: usize, m: usize, me: usize, w: &str, more_vowels: bool) -> &'static str {
    if more_vowels {
        return "ɔ";
    }
    if j >= me {
        return "o"; // final open syllable (mot, dos, trop, numéro)
    }
    let a = c[j];
    let rest: String = c[j..m].iter().collect();
    if a == 'z' || (a == 's' && j + 1 < m && (is_vl(c[j + 1]) || c[j + 1] == 'ə') && c[j + 1] != 's') {
        return "o";
    }
    if rest.starts_with("tion") || rest.starts_with("me") && j + 2 >= me && !w.ends_with("mme") && false {
        return "o";
    }
    if rest.starts_with("ss") && (w.starts_with("gross") || w.starts_with("foss")) {
        return "o";
    }
    "ɔ"
}

/// Post-processing: e-caduc deletion, geminate consonant merging.
fn finish(mut segs: Vec<Seg>) -> Vec<Seg> {
    // drop an unstable e inside the word when it follows a single consonant
    // that follows a vowel (samedi -> samdi), never in the first syllable
    let n = segs.len();
    let mut drop = vec![false; n];
    let mut first_nucleus = true;
    for i in 0..n {
        if !segs[i].v {
            continue;
        }
        if segs[i].schwa && !first_nucleus && i + 1 < n {
            // preceding consonant phones
            let mut k = i;
            let mut cons = 0;
            while k > 0 && !segs[k - 1].v {
                k -= 1;
                cons += 1;
            }
            let prev_is_vowel = k > 0 && segs[k - 1].v && !drop[k - 1];
            // following: must be a consonant then a vowel (not two consonants)
            let next_cons = !segs[i + 1].v;
            let next_next_vowel = i + 2 < n && (segs[i + 2].v || (matches!(segs[i + 2].ph, "j" | "w" | "y") && i + 3 < n && segs[i + 3].v));
            // before a liquid + yod the e stays (chanterions, donneriez, atelier): no cluster C+ʁj / C+lj
            let liquid_glide = matches!(segs[i + 1].ph, "ʁ" | "l") && i + 2 < n && segs[i + 2].ph == "j";
            if cons == 1 && prev_is_vowel && next_cons && next_next_vowel && !liquid_glide && !matches!(segs[i - 1].ph, "ɲ") {
                drop[i] = true;
            }
        }
        first_nucleus = false;
    }
    let mut out: Vec<Seg> = Vec::with_capacity(n);
    let mut dropped_before = false;
    for (i, s) in segs.drain(..).enumerate() {
        if drop[i] {
            dropped_before = true;
            continue;
        }
        if let Some(last) = out.last() {
            if !last.v && !s.v && last.ph == s.ph && !dropped_before {
                continue;
            }
        }
        dropped_before = false;
        out.push(s);
    }
    out
}

// ---------------------------------------------------------------------------
// sentence pass

fn starts_with_vowel_phone(p: &str) -> bool {
    let first = p.chars().find(|&c| c != 'ˈ' && c != 'ˌ');
    matches!(first, Some('a' | 'e' | 'ɛ' | 'i' | 'o' | 'ɔ' | 'u' | 'ø' | 'œ' | 'ə' | 'ɑ' | 'y'))
        && !p.trim_start_matches(['ˈ', 'ˌ']).starts_with("yi")
        || p.trim_start_matches(['ˈ', 'ˌ']).starts_with("yi") && false
}

fn h_aspire(src: &str) -> bool {
    let w = src.split('\'').last().unwrap_or(src);
    if !w.starts_with('h') {
        return false;
    }
    H_ASPIRE.iter().any(|h| w.starts_with(h))
}

/// Liaison consonant a word contributes before a vowel (obligatory cases only).
fn liaison(src: &str) -> Option<&'static str> {
    let w = src.rsplit(['\'', '-']).next().unwrap_or(src);
    let z = Some("z");
    let t = Some("t");
    let n = Some("n");
    match w {
        "les" | "des" | "mes" | "tes" | "ses" | "ces" | "aux" | "leurs" | "nos" | "vos" | "quelques" | "plusieurs"
        | "deux" | "trois" | "six" | "dix" | "cents" | "vingts" | "ils" | "elles" | "nous" | "vous" | "très"
        | "plus" | "chez" | "dans" | "sans" | "sous" | "pas" | "petits" | "grands" | "gros" | "autres" | "beaux"
        | "vieux" | "nouveaux" | "bons" | "mauvais" | "tous" | "moins" | "premiers"
        | "derniers" | "certains" | "quels" | "quelles" | "tels" | "telles" | "uns" | "unes" => z,
        "est" | "c'est" | "sont" | "ont" | "vont" | "font" | "vingt" | "cent" | "petit" | "grand" | "quand" | "dont"
        | "tout" | "peut"
        | "cet" | "sept" | "huit" | "fort" | "sont-ils" => t,
        "un" | "mon" | "ton" | "son" | "en" | "on" | "rien" | "bien" | "aucun" => n,
        _ => None,
    }
}

/// Adjectives that link only to the noun they stand before (`un ancien élève`, `le premier étage`), with the reading they
/// take there: the nasal vowel opens before the linking /n/, and -er gives /ɛʁ/ (Grevisse, Le bon usage, liaison).
/// `moyen` and `commun` do so in fixed phrases only: elsewhere they are nouns or follow their noun.
fn prenominal(prev: &str, src: &str, next: &str) -> Option<&'static str> {
    let det = matches!(prev, "le" | "au" | "du" | "ce" | "un" | "mon" | "ton" | "son" | "notre" | "votre" | "leur" | "en");
    if unstressed().contains(next) || matches!(next, "était" | "étaient" | "avait" | "avaient" | "ait" | "eut" | "eût" | "aura" | "aurait" | "ont" | "ai" | "as" | "hors" | "hier" | "aujourd'hui" | "ici") || next.contains('\'') {
        return None;
    }
    Some(match src {
        "bon" => "bɔn",
        "ancien" => "ɑ̃sjɛn",
        "l'ancien" => "lɑ̃sjɛn",
        "d'ancien" => "dɑ̃sjɛn",
        "certain" => "sɛʁtɛn",
        "prochain" => "pʁɔʃɛn",
        "plein" => "plɛn",
        "vilain" => "vilɛn",
        "divin" => "divin",
        "moyen" if matches!(next, "âge" | "orient" | "age") => "mwajɛn",
        "commun" if next == "accord" => "kɔmœ̃n",
        "premier" if det => "pʁəmjɛʁ",
        "dernier" if det && prev != "ce" => "dɛʁnjɛʁ",
        "saint" => "sɛ̃t",
        _ => return None,
    })
}

/// Plural nouns that `tous` takes without an article (tous droits réservés, tous types de, tous publics). A list, because
/// a participle or adjective looks the same (ils sont tous partis, tous unis).
const TOUS_NOUNS: &[&str] = &[
    "âges", "appareils", "budgets", "cas", "corps", "documents", "domaines", "droits", "feux", "formats", "frais", "genres", "horizons",
    "membres", "métiers", "milieux", "modèles", "modes", "moyens", "niveaux", "pays", "points", "produits", "profils", "publics",
    "renseignements", "secteurs", "services", "sexes", "styles", "supports", "travaux", "types", "usages", "véhicules",
];

/// `tous` is the determiner /tu/ before the rest of its noun phrase (an article, a possessive, `ceux`, a number, or a bare
/// plural noun after a preposition: `de tous côtés`, or one of [`TOUS_NOUNS`]: `tous droits réservés`); otherwise it is the pronoun /tus/ (`ils ont tous voulu`, `tous sont là`).
fn tous_is_determiner(prev: &str, next: &str) -> bool {
    if TOUS_NOUNS.contains(&next) && !matches!(prev, "sont" | "sommes" | "êtes" | "étaient" | "étions" | "étiez" | "soient" | "seront" | "furent") {
        return true;
    }
    if matches!(next, "les" | "ces" | "mes" | "tes" | "ses" | "nos" | "vos" | "leurs" | "ceux" | "deux" | "trois" | "quatre" | "autres" | "azimuts" | "terrains" | "risques") {
        return true;
    }
    if matches!(prev, "des" | "les") {
        return true; // l'un des tous meilleurs
    }
    matches!(prev, "de" | "en" | "à" | "sur" | "par" | "pour" | "contre" | "dans" | "avec" | "vers" | "sous")
        && next.ends_with(['s', 'x'])
        && !unstressed().contains(next)
}

/// Does this word end in a subject pronoun or `ne`, so that a verb must follow?
fn subject_or_ne(src: &str) -> bool {
    let w = src.rsplit(['\'', '’', '-']).next().unwrap_or(src);
    matches!(w, "il" | "elle" | "on" | "ne" | "ce" | "cela" | "ça" | "qui")
}

/// Is there a `ne` / `n'` in the same phrase before word `k`, not already closed by `pas`?
fn negated(outs: &[Out], k: usize) -> bool {
    outs[..k].iter().rev().take_while(|o| !o.pause_after && o.src != "pas").any(|o| o.src == "ne" || o.src.starts_with("n'") || o.src.starts_with("n’"))
}

/// Sentence pass: phrase-final stress on function words, number sandhi (six/dix/huit/plus/tous) by the next sound,
/// and obligatory liaison. Grammar decides three cases: `tous` (see `tous_is_determiner`), phrase-final `plus` (negative
/// /ply/ after `ne`) and `l'est` (the verb after a subject pronoun, else the compass point). A `-tions` form keeps its
/// noun reading /sjɔ̃/ (no clause cue picks the verb /tjɔ̃/).
pub fn join(outs: &mut [Out]) {
    let n = outs.len();
    for k in 0..n {
        let src = outs[k].src.clone();
        let phrase_final = k + 1 == n || outs[k].pause_after || outs[k + 1].ph.is_empty();
        let next_src = if k + 1 < n { outs[k + 1].src.clone() } else { String::new() };
        let next_ph = if k + 1 < n { outs[k + 1].ph.clone() } else { String::new() };
        // compass points read their final consonants (fr.wiktionary nord-est /nɔʁ.ɛst/): nord-est, sud-ouest, l'est
        let compass = match src.as_str() {
            "nord-est" => Some("nɔʁˈɛst"),
            "sud-est" => Some("sydˈɛst"),
            "nord-ouest" => Some("nɔʁwˈɛst"),
            "sud-ouest" => Some("sydwˈɛst"),
            // the verb after its subject or `ne` (qu'il l'est, elle ne l'est pas), else the compass point
            "l'est" | "l’est" if k == 0 || !subject_or_ne(&outs[k - 1].src) => Some("lˈɛst"),
            "d'est" | "d’est" => Some("dˈɛst"),
            _ => None,
        };
        if let Some(c) = compass {
            outs[k].ph = c.to_string();
            continue;
        }
        let next_vowel = !phrase_final && starts_with_vowel_phone(&next_ph) && !h_aspire(&next_src);
        let next_cons = !phrase_final && !next_ph.is_empty() && !next_vowel;
        // function words get their stress back at the end of a phrase
        if phrase_final && unstressed().contains(src.as_str()) && !never_stressed().contains(src.as_str()) {
            let bare: String = outs[k].ph.chars().filter(|&c| !matches!(c, 'ˌ' | 'ˈ')).collect();
            outs[k].ph = apply_stress(&bare, Stress::Primary);
        }
        // number and quantifier sandhi
        let last = src.rsplit('-').next().unwrap_or(&src).to_string();
        let stressed = outs[k].ph.contains('ˈ');
        let re = |p: &str, st: bool| if st { apply_stress(p, Stress::Primary) } else { p.to_string() };
        match last.as_str() {
            "six" | "dix" if src == last => {
                let b = if src == "six" { "si" } else { "di" };
                if next_cons && !matches!(next_src.as_str(), "et" | "ou") {
                    outs[k].ph = re(b, stressed);
                } else if next_vowel {
                    outs[k].ph = re(&format!("{b}z"), stressed);
                } else {
                    outs[k].ph = re(&format!("{b}s"), stressed);
                }
                continue;
            }
            "huit" if src == last => {
                outs[k].ph = re(if next_cons { "yi" } else { "yit" }, stressed);
                continue;
            }
            // fixed lexical sandhi (always applies, like six/dix): neuf takes /v/ before these words
            "neuf" if src == last => {
                if matches!(next_src.as_str(), "ans" | "heures" | "autres" | "hommes") {
                    outs[k].ph = re("nœv", stressed);
                }
                continue;
            }
            "plus" if src == last => {
                // the sign: deux plus deux font quatre, plus cinq degrés (il n'y a plus deux solutions, plus un bruit)
                let before = k > 0 && number_word(&outs[k - 1].src);
                if number_word(&next_src) && (before || !next_src.starts_with("un") && !negated(outs, k)) {
                    outs[k].ph = re("plys", stressed);
                } else if next_vowel {
                    outs[k].ph = re("plyz", stressed);
                } else if next_cons {
                    outs[k].ph = re("ply", stressed);
                } else {
                    // "non plus", "ne ... plus"; the superlative, "de plus" and "ne ... pas plus" (not more) keep the /s/
                    let prev = if k > 0 { outs[k - 1].src.as_str() } else { "" };
                    let neg = prev == "non" || !matches!(prev, "le" | "la" | "les" | "de" | "au") && negated(outs, k);
                    outs[k].ph = re(if neg { "ply" } else { "plys" }, stressed);
                }
                continue;
            }
            "tous" if src == last => {
                if !phrase_final {
                    let prev = if k > 0 { outs[k - 1].src.as_str() } else { "" };
                    let det = tous_is_determiner(prev, &next_src);
                    outs[k].ph = re(if !det { "tus" } else if next_vowel { "tuz" } else { "tu" }, stressed);
                }
                continue;
            }
            _ => {}
        }
        if next_vowel {
            if let Some(p) = prenominal(if k > 0 { &outs[k - 1].src } else { "" }, &src, &next_src) {
                outs[k].ph = re(p, stressed);
                continue;
            }
            // two fixed links of adverbs that otherwise never link
            if src == "quant" || src == "comment" && next_src.starts_with("allez") {
                outs[k].ph.push('t');
                continue;
            }
        }
        if next_vowel && !outs[k].ph.is_empty() {
            // (cent un, cent onze: no link)
            if let Some(cons) = liaison(&src).filter(|_| src != "cent" || !matches!(next_src.as_str(), "un" | "une" | "onze")) {
                if !(src == "et") && !next_src.starts_with("et") || next_src.len() > 2 {
                    if !outs[k].ph.ends_with(cons) {
                        if crate::fr_region::is_canadian() {
                            outs[k].ph.push(crate::fr_region::LINK);
                        }
                        outs[k].ph.push_str(cons);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// numbers and symbols

fn number_word(w: &str) -> bool {
    matches!(
        w.rsplit('-').next().unwrap_or(w),
        "zéro" | "un" | "une" | "deux" | "trois" | "quatre" | "cinq" | "six" | "sept" | "huit" | "neuf" | "dix" | "onze" | "douze" | "treize" | "quatorze" | "quinze" | "seize" | "vingt" | "vingts" | "trente"
            | "quarante" | "cinquante" | "soixante" | "septante" | "huitante" | "nonante" | "cent" | "cents" | "mille" | "million" | "millions" | "milliard" | "milliards"
    )
}

/// Number words (1990 spelling: hyphens everywhere below a million).
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zéro".into()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut rest = n;
    let big: [(u128, &str, &str); 4] = [
        (1_000_000_000_000_000_000, "trillion", "trillions"),
        (1_000_000_000_000, "billion", "billions"),
        (1_000_000_000, "milliard", "milliards"),
        (1_000_000, "million", "millions"),
    ];
    for (unit, sg, pl) in big {
        if rest >= unit {
            let q = rest / unit;
            rest %= unit;
            out.push(below_million(q, false));
            out.push(if q == 1 { sg } else { pl }.into());
        }
    }
    if rest > 0 {
        out.push(below_million(rest, true));
    }
    out
}

fn below_million(n: u128, final_part: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    let thousands = n / 1000;
    let r = n % 1000;
    if thousands > 0 {
        if thousands > 1 {
            parts.push(below_thousand(thousands, false));
        }
        parts.push("mille".into());
    }
    if r > 0 {
        parts.push(below_thousand(r, final_part));
    }
    parts.join("-")
}

fn below_thousand(n: u128, plural_ok: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    let h = n / 100;
    let r = n % 100;
    if h > 0 {
        if h > 1 {
            parts.push(unit(h));
        }
        parts.push(if h > 1 && r == 0 && plural_ok { "cents" } else { "cent" }.into());
    }
    if r > 0 {
        parts.push(below_hundred(r, plural_ok));
    }
    parts.join("-")
}

fn unit(n: u128) -> String {
    const U: [&str; 17] = ["zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize", "quatorze", "quinze", "seize"];
    if (n as usize) < U.len() {
        U[n as usize].to_string()
    } else {
        format!("dix-{}", U[n as usize - 10])
    }
}

fn below_hundred(n: u128, plural_ok: bool) -> String {
    if n < 17 {
        return unit(n);
    }
    if n < 20 {
        return unit(n);
    }
    if crate::fr_region::is_belgian() && matches!(n / 10, 7 | 9) {
        let name = if n / 10 == 7 { "septante" } else { "nonante" };
        return match n % 10 {
            0 => name.into(),
            1 => format!("{name}-et-un"),
            k => format!("{name}-{}", unit(k)),
        };
    }
    let (tens, name) = match n / 10 {
        2 => (20, "vingt"),
        3 => (30, "trente"),
        4 => (40, "quarante"),
        5 => (50, "cinquante"),
        6 | 7 => (60, "soixante"),
        _ => (80, "quatre-vingt"),
    };
    let r = n - tens;
    if r == 0 {
        return if tens == 80 && plural_ok { "quatre-vingts".into() } else { name.into() };
    }
    if tens == 80 {
        return format!("{name}-{}", unit(r));
    }
    if r == 1 || (tens == 60 && r == 11) {
        return format!("{name}-et-{}", unit(r));
    }
    format!("{name}-{}", unit(r))
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "pour cent",
        '$' => "dollars",
        '€' => "euros",
        '£' => "livres",
        '&' => "et",
        '+' => "plus",
        '@' => "arobase",
        '°' => "degrés",
        '=' => "égale",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    fn w(s: &str) -> String {
        word(s).replace(['ˈ', 'ˌ'], "")
    }

    #[test]
    fn greek_and_second_parts() {
        for (w, p) in [("tachycardie", "takikaʁdˈi"), ("malachite", "malakˈit"), ("rafraîchiront", "ʁafʁɛʃiʁˈɔ̃"), ("torchis", "tɔʁʃˈi"), ("torches", "tˈɔʁʃ"), ("écorches", "ekˈɔʁʃ"), ("trichons", "tʁiʃˈɔ̃"), ("godichon", "ɡɔdiʃˈɔ̃"), ("orchestre", "ɔʁkˈɛstʁ"), ("dichotomie", "dikɔtɔmˈi"), ("stochastique", "stɔkastˈik"), ("benzine", "bɛ̃zˈin"), ("pentathlon", "pɛ̃tatlˈɔ̃"), ("serpenta", "sɛʁpɑ̃tˈa"), ("psychosocial", "psikosɔsjˈal"), ("milliseconde", "milisəɡˈɔ̃d"), ("désignation", "deziɲasjˈɔ̃"), ("maison", "mɛzˈɔ̃")] {
            assert_eq!(super::word(w), p, "{w}");
        }
    }

    #[test]
    fn basics() {
        for (s, p) in [
            ("maison", "mɛzɔ̃"),
            ("parlent", "paʁl"),
            ("moment", "mɔmɑ̃"),
            ("vraiment", "vʁɛmɑ̃"),
            ("enfant", "ɑ̃fɑ̃"),
            ("bien", "bjɛ̃"),
            ("science", "sjɑ̃s"),
            ("client", "klijɑ̃"),
            ("vient", "vjɛ̃"),
            ("patient", "pasjɑ̃"),
            ("un", "œ̃"),
            ("brun", "bʁœ̃"),
            ("nation", "nasjɔ̃"),
            ("question", "kɛstjɔ̃"),
            ("eau", "o"),
            ("beaucoup", "boku"),
            ("chose", "ʃoz"),
            ("homme", "ɔm"),
            ("école", "ekɔl"),
            ("petit", "pəti"),
            ("samedi", "samdi"),
            ("gouvernement", "ɡuvɛʁnəmɑ̃"),
            ("fille", "fij"),
            ("ville", "vil"),
            ("travail", "tʁavaj"),
            ("soleil", "sɔlɛj"),
            ("accueil", "akœj"),
            ("œil", "œj"),
            ("cœur", "kœʁ"),
            ("deux", "dø"),
            ("peur", "pœʁ"),
            ("heureux", "øʁø"),
            ("lui", "lyi"),
            ("nuit", "nyi"),
            ("fruit", "fʁyi"),
            ("oui", "wi"),
            ("jouer", "ʒwe"),
            ("voir", "vwaʁ"),
            ("loin", "lwɛ̃"),
            ("voyage", "vwajaʒ"),
            ("payer", "pɛje"),
            ("agneau", "aɲo"),
            ("gnome", "ɡnom"),
            ("guerre", "ɡɛʁ"),
            ("langue", "lɑ̃ɡ"),
            ("quand", "kɑ̃"),
            ("chat", "ʃa"),
            ("chaos", "kao"),
            ("technique", "tɛknik"),
            ("exemple", "ɛɡzɑ̃pl"),
            ("taxi", "taksi"),
            ("prix", "pʁi"),
            ("dix", "dis"),
            ("parler", "paʁle"),
            ("fer", "fɛʁ"),
            ("premier", "pʁəmje"),
            ("hiver", "ivɛʁ"),
            ("femme", "fam"),
            ("évidemment", "evidamɑ̃"),
            ("fils", "fis"),
            ("temps", "tɑ̃"),
            ("grand", "ɡʁɑ̃"),
            ("blanc", "blɑ̃"),
            ("sac", "sak"),
            ("respect", "ʁɛspɛ"),
            ("direct", "diʁɛkt"),
            ("album", "albɔm"),
            ("parfum", "paʁfœ̃"),
            ("l'homme", "lɔm"),
            ("aujourd'hui", "oʒuʁdyi"),
            ("qu'il", "kil"),
            ("peut-être", "pøtɛtʁ"),
            ("est-ce", "ɛs"),
            ("va-t-il", "vatil"),
            ("monsieur", "məsjø"),
            ("pays", "pei"),
            ("second", "səɡɔ̃"),
            ("mettre", "mɛtʁ"),
            ("cellule", "selyl"),
            ("effet", "efɛ"),
            ("terre", "tɛʁ"),
            ("dessus", "dəsy"),
            ("ressembler", "ʁəsɑ̃ble"),
            ("transition", "tʁɑ̃zisjɔ̃"),
            ("ensemble", "ɑ̃sɑ̃bl"),
            ("poison", "pwazɔ̃"),
            ("poisson", "pwasɔ̃"),
            ("ancienne", "ɑ̃sjɛn"),
            ("européen", "øʁɔpeɛ̃"),
            ("moyen", "mwajɛ̃"),
            ("juin", "ʒyɛ̃"),
            ("point", "pwɛ̃"),
            ("faim", "fɛ̃"),
            ("plein", "plɛ̃"),
            ("pleine", "plɛn"),
            ("automne", "otɔn"),
            ("immense", "imɑ̃s"),
            ("innocent", "inɔsɑ̃"),
            ("nez", "ne"),
            ("ballet", "balɛ"),
            ("pied", "pje"),
            ("tables", "tabl"),
            ("étudient", "etydi"),
            ("étaient", "etɛ"),
            ("voient", "vwa"),
            ("jouent", "ʒu"),
            ("créer", "kʁee"),
            ("théâtre", "teaːtʁ"),
            ("mangeons", "mɑ̃ʒɔ̃"),
            ("pigeon", "piʒɔ̃"),
            ("ciel", "sjɛl"),
            ("pierre", "pjɛʁ"),
            ("dieu", "djø"),
            ("vieux", "vjø"),
            ("yeux", "jø"),
            ("aiguille", "eɡyij"),
            ("lentement", "lɑ̃tmɑ̃"),
            ("appartement", "apaʁtəmɑ̃"),
            ("médecin", "medsɛ̃"),
            ("maintenant", "mɛ̃tnɑ̃"),
            ("développement", "devlɔpmɑ̃"),
            ("cheval", "ʃəval"),
            ("gens", "ʒɑ̃"),
            ("sens", "sɑ̃s"),
            ("tous", "tus"),
            ("os", "ɔs"),
            ("fin", "fɛ̃"),
            ("fine", "fin"),
            ("bonne", "bɔn"),
            ("bon", "bɔ̃"),
            ("sept", "sɛt"),
            ("huit", "yit"),
            ("vingt", "vɛ̃"),
            ("cent", "sɑ̃"),
            ("mille", "mil"),
            ("vingt-et-un", "vɛ̃teœ̃"),
            ("dix-huit", "dizyit"),
            ("quatre-vingt-dix-neuf", "katʁəvɛ̃diznœf"),
            ("deux-cents", "døsɑ̃"),
            ("soixante-et-onze", "swasɑ̃teɔ̃z"),
        ] {
            assert_eq!(w(s), p, "{s}");
        }
    }

    #[test]
    fn stress_marks() {
        assert_eq!(word("maison"), "mɛzˈɔ̃");
        assert_eq!(word("être"), "ˈɛtʁ");
        assert_eq!(word("lui"), "lyˌi");
        assert_eq!(word("de"), "də");
        assert_eq!(word("petite"), "pətˈit");
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(21).join(" "), "vingt-et-un");
        assert_eq!(cardinal(80).join(" "), "quatre-vingts");
        assert_eq!(cardinal(81).join(" "), "quatre-vingt-un");
        assert_eq!(cardinal(71).join(" "), "soixante-et-onze");
        assert_eq!(cardinal(200).join(" "), "deux-cents");
        assert_eq!(cardinal(201).join(" "), "deux-cent-un");
        assert_eq!(cardinal(1999).join(" "), "mille-neuf-cent-quatre-vingt-dix-neuf");
        assert_eq!(cardinal(2_000_000).join(" "), "deux millions");
        assert_eq!(cardinal(1_000_000).join(" "), "un million");
        assert_eq!(w("mille-neuf-cent-quatre-vingt-dix-neuf"), "mil nœfsɑ̃ katʁəvɛ̃diznœf");
    }

    #[test]
    fn sentence() {
        let g = crate::G2p::new(None);
        let p = g.phonemize("Les enfants arrivent.", crate::Lang::Fr);
        assert_eq!(p, "lez ɑ̃fˈɑ̃ aʁˈiv.");
        let p = g.phonemize("Il est arrivé à la maison.", crate::Lang::Fr);
        assert_eq!(p, "il ɛt aʁivˈe a la mɛzˈɔ̃.");
        let p = g.phonemize("C'est un grand ami.", crate::Lang::Fr);
        assert_eq!(p, "sɛt œ̃ ɡʁˈɑ̃t amˈi.");
        let p = g.phonemize("six mois, six ans, six", crate::Lang::Fr);
        assert_eq!(p, "sˈi mwˈa, sˈiz ˈɑ̃, sˈis");
        let p = g.phonemize("25 personnes", crate::Lang::Fr);
        assert_eq!(p, "vɛ̃tsˈɛ̃k pɛʁsˈɔn");
    }
}
