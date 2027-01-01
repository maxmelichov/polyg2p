//! Italian grapheme-to-phoneme rules, espeak-style notation.
//!
//! Italian spelling fixes almost everything except stress and the open/closed
//! quality of stressed e/o. Those come from, in order: a written accent, the
//! optional lexicon (`it.lex`), and ending-based statistics (`data/it_*.tsv`).
//!
//! Rules and words with no page named beside them rest on development words. The entries added to the lists on 2027-01-01 were checked on page images of Petrocchi's dictionary
//! (docs/results/it-petrocchi.tsv); the marked blocks rest on development words, or on nothing but our own reading. Older entries were not looked up there.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use crate::lexicon::Lexicon;
use crate::memo::{Seed, endings, listed, paired};

const SUFFIX_TSV: &str = include_str!("../data/it_suffix.tsv");
const OPEN_TSV: &str = include_str!("../data/it_open.tsv");
/// Words whose printed accent in Petrocchi's dictionary (1887-1891, public domain, `tools/it_petrocchi.py`) differs from the rules and
/// endings: stress as vowel letters from the end, open e, o. The lists written by hand win over it.
const PRINTED_TSV: &str = include_str!("../data/it_petrocchi.tsv");
static OPEN_LEFT: crate::endings::Endings = crate::endings::Endings::new(include_str!("../data/it_open_left.tsv"));

const UNSTRESSED: &[&str] = &[
    "il", "lo", "la", "i", "gli", "le", "un", "di", "a", "da", "in", "con", "su", "per", "tra", "fra", "e",
    "ed", "o", "od", "ma", "che", "non", "mi", "ti", "si", "ci", "vi", "ne", "del", "al", "dal", "nel", "sul",
    "col", "se", "è", "ha", "hai", "hanno", "dei", "ai", "dai", "nei", "sui", "coi", "me", "te", "ce", "ve",
];
/// Short words whose u before a final vowel is the stressed nucleus (sˈuo), not a glide.
/// Open stressed vowel where the ending statistics say closed.
const OPEN_WORDS: &[&str] = &["scopo", "scopi", "devono", "ennesima", "competono", "bocce", "ceca", "bonus", "chiesa", "chiese", "rosa", "rose", "vecchie", "portano", "provano", "benevole", "benevoli", "malevole", "malevoli"];
/// Closed stressed vowel where the ending statistics say open (articulated prepositions).
const CLOSED_WORDS: &[&str] = &["schifosi", "collego", "collegano", "eccome", "averi", "crederci", "fuorilegge", 
    "della", "delle", "dello", "degli", "nella", "nelle", "nello", "negli", "stella", "stelle", "nascosto", "nascosta",
    "nascosti", "nascoste", "veloce", "veloci", "venti", "tre", "sereno", "sereni", "veleno", "veleni", "almeno", "perlomeno", "quantomeno", "tantomeno", "nientemeno", "reggiseno",
    "segreto", "segreta", "segreti", "segrete", "insomma", "siccome", "mosca", "mela",
    // forms of words that are read so: pianeta, torni, quello
    "pianeti", "dintorni", "quell",
];
/// Stems whose stressed e/o is open in every form (giòco, chièdere) or closed (scégliere).
const OPEN_STEMS: &[&str] = &[
    "gioc", "chied", "richied", "preg", "lev", "accett", "proiett", "progett", "invecchi", "pistol", "nicol",
    "ingegner",
];

/// Frequent words with their open/closed e and o and stress, for use without
/// `it.lex` (function words, -ìa hiatus nouns, 3rd-person verbs). Hand-written.
const FIXED: &[(&str, &str)] = &[
    ("abita", "ˈabita"),
    ("abitano", "ˈabitano"),
    ("accedere", "aʧːˈɛdere"),
    ("accordi", "akːˈɔrdɪ"),
    ("accordo", "akːˈɔrdo"),
    ("addio", "adːˈio"),
    ("agente", "aʤˈɛnte"),
    ("agenzia", "aʤentsˈia"),
    ("agita", "ˈaʤita"),
    ("agosto", "aɡˈosto"),
    ("allora", "allˈora"),
    ("altrove", "altrˈove"),
    ("amatori", "amatˈorɪ"),
    ("ambiente", "ambjˈɛnte"),
    ("ancora", "ankˈora"),
    ("anni", "ˈannɪ"),
    ("anno", "ˈanno"),
    ("appena", "apːˈena"),
    ("area", "ˈarea"),
    ("aree", "ˈaree"),
    ("argento", "arʤˈɛnto"),
    ("aspetta", "aspˈɛtːa"),
    ("aspetti", "aspˈɛtːɪ"),
    ("aspetto", "aspˈɛtːo"),
    ("averla", "avˈerla"),
    ("avessi", "avˈessɪ"),
    ("avevate", "avevˈate"),
    ("azienda", "aʣjˈɛnda"),
    ("aziende", "aʣjˈɛnde"),
    ("be", "bˈe"),
    ("bel", "bˈɛl"),
    ("bella", "bˈɛlla"),
    ("belle", "bˈɛlle"),
    ("belli", "bˈɛllɪ"),
    ("bello", "bˈɛllo"),
    ("bene", "bˈɛne"),
    ("bere", "bˈere"),
    ("bocca", "bˈokːa"),
    ("bordo", "bˈordo"),
    ("buio", "bˈujo"),
    ("buon", "bwˈɔn"),
    ("buona", "bwˈɔna"),
    ("buone", "bwˈɔne"),
    ("buoni", "bwˈɔnɪ"),
    ("buono", "bwˈɔno"),
    ("capelli", "kapˈellɪ"),
    ("capita", "kˈapita"),
    ("capitano", "kapitˈano"),
    ("carabinieri", "karabinjˈɛrɪ"),
    ("categoria", "kateɡorˈia"),
    ("categorie", "kateɡorˈie"),
    ("catena", "katˈena"),
    ("celebre", "ʧˈɛlebre"),
    ("cena", "ʧˈena"),
    ("cento", "ʧˈɛnto"),
    ("cerca", "ʧˈerka"),
    ("cercano", "ʧˈerkano"),
    ("cerchi", "ʧˈerkɪ"),
    ("cerco", "ʧˈerko"),
    ("certa", "ʧˈɛrta"),
    ("certe", "ʧˈɛrte"),
    ("certi", "ʧˈɛrtɪ"),
    ("certo", "ʧˈɛrto"),
    ("chiede", "kjˈɛde"),
    ("chiedo", "kjˈɛdo"),
    ("chiesto", "kjˈɛsto"),
    ("cielo", "ʧˈɛlo"),
    ("cinema", "ʧˈinema"),
    ("coda", "kˈoda"),
    ("codice", "kˈɔdiʧe"),
    ("coloro", "kolˈoro"),
    ("come", "kˈome"),
    ("comma", "kˈɔmma"),
    ("compagnia", "kompaɲˈia"),
    ("completo", "komplˈɛto"),
    ("concetto", "konʧˈɛtːo"),
    ("condotta", "kondˈotːa"),
    ("condotto", "kondˈotːo"),
    ("conferma", "konfˈerma"),
    ("conosce", "konˈoʃe"),
    ("conosci", "konˈoʃɪ"),
    ("conosco", "konˈosko"),
    ("contenta", "kontˈɛnta"),
    ("contento", "kontˈɛnto"),
    ("continua", "kontˈinua"),
    ("continuano", "kontˈinuano"),
    ("contro", "kˈontro"),
    ("corpo", "kˈɔrpo"),
    ("corretta", "korɾˈɛtːa"),
    ("corretto", "korɾˈɛtːo"),
    ("corte", "kˈorte"),
    ("cosa", "kˈɔza"),
    ("cose", "kˈɔze"),
    ("cosi", "kozˈi"),
    ("costi", "kˈɔstɪ"),
    ("costo", "kˈɔsto"),
    ("crede", "krˈede"),
    ("credi", "krˈedɪ"),
    ("credito", "krˈedito"),
    ("credo", "krˈedo"),
    ("credono", "krˈedono"),
    ("cuore", "kwˈɔre"),
    ("de", "dˈe"),
    ("debole", "dˈebole"),
    ("decenni", "deʧˈɛnnɪ"),
    ("decennio", "deʧˈɛnnio"),
    ("democrazia", "demokratsˈia"),
    ("desidero", "dezˈidero"),
    ("detta", "dˈetːa"),
    ("dettagli", "detːˈaʎɪ"),
    ("dettaglio", "detːˈaʎo"),
    ("detto", "dˈetːo"),
    ("deve", "dˈeve"),
    ("devo", "dˈevo"),
    ("dio", "dˈio"),
    ("diretta", "dirˈɛtːa"),
    ("diretto", "dirˈɛtːo"),
    ("diversa", "divˈɛrsa"),
    ("diverse", "divˈɛrse"),
    ("diversi", "divˈɛrsɪ"),
    ("diverso", "divˈɛrso"),
    ("dobbiamo", "dobːjˈamo"),
    ("dollari", "dˈɔllarɪ"),
    ("dollaro", "dˈɔllaro"),
    ("domani", "domˈanɪ"),
    ("domenica", "domˈenika"),
    ("donna", "dˈɔnna"),
    ("donne", "dˈɔnne"),
    ("dopo", "dˈopo"),
    ("doppia", "dˈopːia"),
    ("doppio", "dˈopːio"),
    ("dove", "dˈove"),
    ("dover", "dovˈer"),
    ("dovere", "dovˈere"),
    ("duemila", "duemˈila"),
    ("ecco", "ˈɛkːo"),
    ("economia", "ekonomˈia"),
    ("effetti", "effˈɛtːɪ"),
    ("effetto", "effˈɛtːo"),
    ("eletto", "elˈɛtːo"),
    ("energia", "enerʤˈia"),
    ("enrico", "enrˈiko"),
    ("era", "ˈɛra"),
    ("erano", "ˈɛrano"),
    ("eri", "ˈɛrɪ"),
    ("ero", "ˈɛro"),
    ("esiste", "ezˈiste"),
    ("esistono", "ezˈistono"),
    ("esita", "ˈɛzita"),
    ("essa", "ˈessa"),
    ("esse", "ˈesse"),
    ("essersi", "ˈɛssersɪ"),
    ("essi", "ˈessɪ"),
    ("esso", "ˈesso"),
    ("et", "ˈet"),
    ("euro", "ˈɛuro"),
    ("eventi", "evˈɛntɪ"),
    ("evento", "evˈɛnto"),
    ("evidente", "evidˈɛnte"),
    ("evita", "ˈɛvita"),
    ("farei", "farˈɛi"),
    ("fatiche", "fatˈike"),
    ("fatto", "fˈatːo"),
    ("fece", "fˈeʧe"),
    ("felice", "felˈiʧe"),
    ("felici", "felˈiʧɪ"),
    ("fenomeno", "fenˈɔmeno"),
    ("ferma", "fˈerma"),
    ("fermo", "fˈermo"),
    ("ferro", "fˈɛrɾo"),
    ("festa", "fˈɛsta"),
    ("feste", "fˈɛste"),
    ("filosofia", "filozofˈia"),
    ("forse", "fˈorse"),
    ("forte", "fˈɔrte"),
    ("forza", "fˈɔrtsa"),
    ("fotografia", "fotoɡrafˈia"),
    ("fuori", "fwˈɔrɪ"),
    ("garanzia", "ɡarantsˈia"),
    ("genere", "ʤˈɛnere"),
    ("gente", "ʤˈɛnte"),
    ("giorni", "ʤˈornɪ"),
    ("giorno", "ʤˈorno"),
    ("giovane", "ʤˈovane"),
    ("giovani", "ʤˈovanɪ"),
    ("giovedì", "ʤovedˈi"),
    ("gregge", "ɡrˈeʤːe"),
    ("greggi", "ɡrˈeʤːɪ"),
    ("guerra", "ɡwˈɛrɾa"),
    ("imita", "ˈimita"),
    ("incidente", "inʧidˈɛnte"),
    ("indipendente", "indipendˈɛnte"),
    ("intelligente", "intelliʤˈɛnte"),
    ("interessa", "interˈɛssa"),
    ("interesse", "interˈɛsse"),
    ("interessi", "interˈɛssɪ"),
    ("intervento", "intervˈɛnto"),
    ("invece", "invˈeʧe"),
    ("io", "ˈio"),
    ("israele", "izraˈɛle"),
    ("laurea", "lˈaʊrea"),
    ("lavori", "lavˈorɪ"),
    ("lavoro", "lavˈoro"),
    ("legge", "lˈɛʤːe"),
    ("leggi", "lˈɛʤːɪ"),
    ("legno", "lˈeɲɲo"),
    ("letto", "lˈɛtːo"),
    ("limita", "lˈimita"),
    ("linea", "lˈinea"),
    ("linee", "lˈinee"),
    ("lombardia", "lombardˈia"),
    ("loro", "lˈoro"),
    ("lunedì", "lunedˈi"),
    ("malattia", "malatːˈia"),
    ("malattie", "malatːˈie"),
    ("male", "mˈale"),
    ("manca", "mˈanka"),
    ("mancano", "mˈankano"),
    ("maria", "marˈia"),
    ("materia", "matˈɛria"),
    ("medici", "mˈɛdiʧɪ"),
    ("medico", "mˈɛdiko"),
    ("meno", "mˈeno"),
    ("mentre", "mˈentre"),
    ("mercoledì", "merkoledˈi"),
    ("merita", "mˈɛrita"),
    ("merito", "mˈɛrito"),
    ("mese", "mˈese"),
    ("mesi", "mˈesɪ"),
    ("messa", "mˈessa"),
    ("messe", "mˈesse"),
    ("messo", "mˈesso"),
    ("metodi", "mˈɛtodɪ"),
    ("metodo", "mˈɛtodo"),
    ("mette", "mˈetːe"),
    ("metto", "mˈetːo"),
    ("mezza", "mˈɛʣːa"),
    ("mezzo", "mˈɛʣːo"),
    ("mia", "mˈia"),
    ("michele", "mikˈɛle"),
    ("mie", "mˈie"),
    ("mille", "mˈille"),
    ("ministero", "ministˈɛro"),
    ("mio", "mˈio"),
    ("modi", "mˈɔdɪ"),
    ("modo", "mˈɔdo"),
    ("moglie", "mˈoʎe"),
    ("molta", "mˈolta"),
    ("molte", "mˈolte"),
    ("molti", "mˈoltɪ"),
    ("molto", "mˈolto"),
    ("mondo", "mˈondo"),
    ("morte", "mˈɔrte"),
    ("mostra", "mˈostra"),
    ("neanche", "neˈanke"),
    ("nemmeno", "nemmˈeno"),
    ("nera", "nˈera"),
    ("nero", "nˈero"),
    ("nessun", "nessˈun"),
    ("nessuno", "nessˈuno"),
    ("niente", "njˈɛnte"),
    ("noi", "nˈoi"),
    ("nome", "nˈome"),
    ("nomi", "nˈɔmɪ"),
    ("nord", "nˈɔrd"),
    ("norma", "nˈɔrma"),
    ("norme", "nˈɔrme"),
    ("notevole", "notˈevole"),
    ("notte", "nˈɔtːe"),
    ("nove", "nˈɔve"),
    ("nuova", "nwˈɔva"),
    ("nuove", "nwˈɔve"),
    ("nuovi", "nwˈɔvɪ"),
    ("nuovo", "nwˈɔvo"),
    ("obbligo", "ˈɔbːliɡo"),
    ("occhi", "ˈɔkːɪ"),
    ("occhio", "ˈɔkːio"),
    ("occupa", "ˈɔkːʊpa"),
    ("occupano", "ˈɔkːʊpano"),
    ("occupi", "ˈɔkːʊpɪ"),
    ("occupo", "ˈɔkːʊpo"),
    ("oddio", "odːˈio"),
    ("oggetti", "oʤːˈɛtːɪ"),
    ("oggetto", "oʤːˈɛtːo"),
    ("oh", "ˈo"),
    ("oltre", "ˈoltre"),
    ("ora", "ˈora"),
    ("ordine", "ˈordine"),
    ("ordini", "ˈordinɪ"),
    ("ore", "ˈore"),
    ("organi", "ˈɔrɡanɪ"),
    ("organo", "ˈɔrɡano"),
    ("oriente", "oriˈɛnte"),
    ("ortiche", "ortˈike"),
    ("oscar", "ˈɔskar"),
    ("ossia", "ossˈia"),
    ("ottima", "ˈɔtːima"),
    ("ottimo", "ˈɔtːimo"),
    ("otto", "ˈɔtːo"),
    ("ottobre", "otːˈobre"),
    ("ovest", "ˈɔvest"),
    ("palermo", "palˈɛrmo"),
    ("parola", "parˈɔla"),
    ("parole", "parˈɔle"),
    ("paziente", "patsjˈɛnte"),
    ("pena", "pˈena"),
    ("pensiero", "pensjˈɛro"),
    ("perché", "perkˈe"),
    ("perdita", "pˈɛrdita"),
    ("perfetta", "perfˈɛtːa"),
    ("perfetto", "perfˈɛtːo"),
    ("periodo", "perˈiodo"),
    ("permesso", "permˈesso"),
    ("permettere", "permˈetːere"),
    ("però", "perˈɔ"),
    ("pesca", "pˈeska"),
    ("pesce", "pˈeʃe"),
    ("pianeta", "pjanˈeta"),
    ("piede", "pjˈɛde"),
    ("piedi", "pjˈɛdɪ"),
    ("pietra", "pjˈɛtra"),
    ("pio", "pˈio"),
    ("poesia", "poezˈia"),
    ("poi", "pˈɔi"),
    ("polizia", "politsˈia"),
    ("ponga", "pˈoŋɡa"),
    ("pongo", "pˈoŋɡo"),
    ("porta", "pˈɔrta"),
    ("porte", "pˈɔrte"),
    ("posso", "pˈɔsso"),
    ("possono", "pˈɔssono"),
    ("posti", "pˈostɪ"),
    ("posto", "pˈosto"),
    ("potente", "potˈɛnte"),
    ("poter", "potˈer"),
    ("potere", "potˈere"),
    ("precedente", "preʧedˈɛnte"),
    ("preferito", "preferˈito"),
    ("prego", "prˈɛɡo"),
    ("prende", "prˈɛnde"),
    ("prendo", "prˈɛndo"),
    ("prendono", "prˈɛndono"),
    ("presente", "prezˈɛnte"),
    ("presidente", "prezidˈɛnte"),
    ("prestito", "prˈɛstito"),
    ("prevede", "prevˈede"),
    ("prima", "prˈima"),
    ("prodotti", "prodˈotːɪ"),
    ("prodotto", "prodˈotːo"),
    ("profilo", "profˈilo"),
    ("progetti", "proʤˈɛtːɪ"),
    ("progetto", "proʤˈɛtːo"),
    ("prossima", "prˈɔssima"),
    ("prossime", "prˈɔssime"),
    ("prossimi", "prˈɔssimɪ"),
    ("prossimo", "prˈɔssimo"),
    ("puoi", "pwˈɔi"),
    ("può", "pwˈɔ"),
    ("qualcosa", "kwalkˈɔza"),
    ("quartiere", "kwartjˈɛre"),
    ("quei", "kwˈei"),
    ("quel", "kwˈel"),
    ("quella", "kwˈella"),
    ("quelle", "kwˈelle"),
    ("quelli", "kwˈellɪ"),
    ("quello", "kwˈello"),
    ("questa", "kwˈesta"),
    ("queste", "kwˈeste"),
    ("questi", "kwˈestɪ"),
    ("questo", "kwˈesto"),
    ("razzi", "rˈaʣːɪ"),
    ("record", "rˈɛkord"),
    ("reddito", "rˈɛdːito"),
    ("resti", "rˈɛstɪ"),
    ("resto", "rˈɛsto"),
    ("rete", "rˈete"),
    ("reti", "rˈetɪ"),
    ("ricerca", "riʧˈerka"),
    ("ricerche", "riʧˈerke"),
    ("ricetta", "riʧˈɛtːa"),
    ("ricevere", "riʧˈevere"),
    ("ricorda", "rikˈɔrda"),
    ("ricordi", "rikˈɔrdɪ"),
    ("ricordo", "rikˈɔrdo"),
    ("riesce", "riˈɛʃe"),
    ("riesco", "riˈɛsko"),
    ("riescono", "riˈɛskono"),
    ("rimane", "rimˈane"),
    ("rimangono", "rimˈaŋɡono"),
    ("rimani", "rimˈanɪ"),
    ("rio", "rˈio"),
    ("rispetto", "rispˈɛtːo"),
    ("romani", "romˈanɪ"),
    ("romano", "romˈano"),
    ("rossa", "rˈossa"),
    ("rossi", "rˈossɪ"),
    ("rosso", "rˈosso"),
    ("rotto", "rˈotːo"),
    ("rubrica", "rʊbrˈika"),
    ("rubriche", "rʊbrˈike"),
    ("sabato", "sˈabato"),
    ("saremo", "sarˈemo"),
    ("scelta", "ʃˈelta"),
    ("scelte", "ʃˈelte"),
    ("scena", "ʃˈɛna"),
    ("scene", "ʃˈɛne"),
    ("sebbene", "sebːˈɛne"),
    ("seguente", "seɡwˈɛnte"),
    ("sei", "sˈɛi"),
    ("sembra", "sˈembra"),
    ("sembrano", "sˈembrano"),
    ("semplice", "sˈempliʧe"),
    ("semplici", "sˈempliʧɪ"),
    ("sempre", "sˈɛmpre"),
    ("sente", "sˈɛnte"),
    ("sento", "sˈɛnto"),
    ("sera", "sˈera"),
    ("serve", "sˈɛrve"),
    ("servono", "sˈɛrvono"),
    ("sette", "sˈɛtːe"),
    ("sia", "sˈia"),
    ("siamo", "sjˈamo"),
    ("siete", "sjˈɛte"),
    ("soggetti", "soʤːˈɛtːɪ"),
    ("soggetto", "soʤːˈɛtːo"),
    ("sole", "sˈole"),
    ("sono", "sˈono"),
    ("sopra", "sˈopra"),
    ("sotto", "sˈotːo"),
    ("spagnolo", "spaɲˈɔlo"),
    ("spero", "spˈɛro"),
    ("sport", "spˈɔrt"),
    ("sposa", "spˈɔza"),
    ("sposo", "spˈɔzo"),
    ("stasera", "stazˈera"),
    ("stato", "stˈato"),
    ("stessa", "stˈessa"),
    ("stesse", "stˈesse"),
    ("stessi", "stˈessɪ"),
    ("stesso", "stˈesso"),
    ("stia", "stˈia"),
    ("storia", "stˈɔria"),
    ("storie", "stˈɔrie"),
    ("stranieri", "stranjˈɛrɪ"),
    ("straniero", "stranjˈɛro"),
    ("strategia", "strateʤˈia"),
    ("studente", "stʊdˈɛnte"),
    ("studenti", "stʊdˈɛntɪ"),
    ("subita", "subˈita"),
    ("subite", "subˈite"),
    ("subiti", "subˈiti"),
    ("sufficiente", "sʊffiʧˈɛnte"),
    ("svizzera", "zvˈitːsera"),
    ("tecnologia", "teknoloʤˈia"),
    ("tecnologie", "teknoloʤˈie"),
    ("telefono", "telˈɛfono"),
    ("tempi", "tˈɛmpɪ"),
    ("tempo", "tˈɛmpo"),
    ("teoria", "teorˈia"),
    ("terra", "tˈɛrɾa"),
    ("terreno", "terɾˈeno"),
    ("testa", "tˈɛsta"),
    ("testi", "tˈɛstɪ"),
    ("testo", "tˈɛsto"),
    ("torna", "tˈorna"),
    ("torno", "tˈorno"),
    ("tre", "trˈe"),
    ("tremila", "tremˈila"),
    ("trenta", "trˈenta"),
    ("tutela", "tʊtˈɛla"),
    ("tuttavia", "tʊtːavˈia"),
    ("ue", "ˈue"),
    ("uomini", "wˈɔminɪ"),
    ("uomo", "wˈɔmo"),
    ("usa", "ˈuza"),
    ("usano", "ˈuzano"),
    ("utente", "ʊtˈɛnte"),
    ("utenti", "ʊtˈɛntɪ"),
    ("vecchia", "vˈɛkːia"),
    ("vecchio", "vˈɛkːio"),
    ("vede", "vˈede"),
    ("vedere", "vedˈere"),
    ("vedi", "vˈedɪ"),
    ("vedo", "vˈedo"),
    ("vedono", "vˈedono"),
    ("vendere", "vˈendere"),
    ("venerdì", "venerdˈi"),
    ("veneto", "vˈɛneto"),
    ("venne", "vˈenne"),
    ("venti", "vˈentɪ"),
    ("vento", "vˈɛnto"),
    ("vera", "vˈera"),
    ("verde", "vˈerde"),
    ("verdi", "vˈerdɪ"),
    ("vere", "vˈere"),
    ("veri", "vˈerɪ"),
    ("vero", "vˈero"),
    ("verso", "vˈɛrso"),
    ("vesciche", "veʃˈike"),
    ("vescovo", "vˈeskovo"),
    ("vetro", "vˈetro"),
    ("via", "vˈia"),
    ("vie", "vˈie"),
    ("visita", "vˈizita"),
    ("visitano", "vˈizitano"),
    ("voce", "vˈoʧe"),
    ("voci", "vˈoʧɪ"),
    ("voglio", "vˈɔʎo"),
    ("voi", "vˈoi"),
    ("vomita", "vˈɔmita"),
    ("vuoi", "vwˈɔi"),
    ("vuole", "vwˈɔle"),
    ("zero", "ʣˈɛro"),
    ("zia", "ʣˈia"),
    ("zio", "ʣˈio"),
    ("zona", "ʣˈɔna"),
    ("zone", "ʣˈɔne"),
];
const CLOSED_STEMS: &[&str] = &[
    "scegli", "scelg", "mett", "immett", "annett", "connett", "permett", "smett", "scommett", "commett",
    "emett", "dimett", "ammett", "promett", "rimett", "trasmett", "sottomett", "compromett", "fott", "sfott",
    "ricev", "scaten", "sorg", "risorg", "insorg", "partecip", "collegh", "collega", "svegli", "sorvegli",
    "risvegli", "rientr",
];
/// Stems (before -ia/-ie) of the learned suffixes stressed on the i: -logìa, -grafìa, -nomìa, -terapìa, … . Only
/// endings without unstressed -ia words: not -opia (còpia, Etiòpia), -odia (custòdia), -demia (accadèmia), -mania (Germània).
const STRESSED_IA: &[&str] = &[
    "log", "graf", "fon", "sof", "pat", "terap", "scop", "nom", "tom", "metr", "craz", "arch", "fob", "fil", "erg", "urg",
    "alg", "pleg", "gnos", "trof", "card", "fag", "rrag", "gam", "trop", "tip", "lod", "sod", "rod", "oman", "nem", "cem", "rem", "hem", "top",
];
/// Enclitic pronouns that attach to imperatives, infinitives and gerunds (smettila, parlatemi).
const ENCLITIC: &[&str] = &[
    "glielo", "gliela", "glieli", "gliele", "gliene", "melo", "mela", "meli", "mele", "mene", "telo", "tela", "teli",
    "tele", "tene", "celo", "cela", "celi", "cele", "cene", "velo", "vela", "veli", "vele", "vene", "selo", "sela",
    "seli", "sele", "sene", "gli", "lo", "la", "li", "le", "mi", "ti", "ci", "vi", "si", "ne",
];
const GLIELO: &[&str] = &["glielo", "gliela", "glieli", "gliele", "gliene"];
/// togliere, cogliere, sciogliere, scegliere and their compounds, without -gliere.
const GLIERE: &[&str] = &["to", "disto", "rito", "co", "acco", "racco", "rico", "scio", "discio", "proscio", "sce", "presce", "trasce"];
/// toglilo, sceglimi, raccoglila, coglielo; tagliala, svegliami, pigliane: the verb in an imperative of -gliere or -gliare with a pronoun.
/// Not the plural tagliatela, svegliati (also the participle), the imperfect svegliavi and the nouns castigliane, fogliami, sfogline.
fn gli_verb(lw: &str) -> Option<&str> {
    const ARE: &[&str] = &["ta", "rita", "inta", "pi", "ripi", "sve", "risve"];
    const ARE_NE: &[&str] = &["consi", "spo", "sfo"];
    const NOT: &[&str] = &["foglia", "figlia", "trifoglia", "glia"];
    ENCLITIC.iter().filter(|cl| !GLIELO.contains(cl)).filter_map(|cl| Some((lw.strip_suffix(cl)?, *cl))).find_map(|(verb, cl)| {
        let stem = |e: &str| verb.strip_suffix(e);
        let ok = if let Some(st) = stem("glia") {
            match cl {
                "ti" | "vi" | "si" => false,
                "ne" => ARE.contains(&st) || ARE_NE.contains(&st),
                "le" | "li" | "mi" => !NOT.contains(&verb),
                _ => !cl.starts_with('t') && !st.is_empty(),
            }
        } else if let Some(st) = stem("glie") {
            !matches!(cl, "ti" | "vi" | "si") && !cl.starts_with('t') && (GLIERE.contains(&st) || ARE.contains(&st))
        } else {
            stem("gli").is_some_and(|st| GLIERE.contains(&st))
        };
        ok.then_some(verb)
    })
}
const IMPERFECT: &[&str] = &["evo", "evi", "eva", "evamo", "evate", "evano"];
const U_NUCLEUS: &[&str] = &["suo", "sua", "sue", "tuo", "tua", "tue", "due", "bue", "lui", "cui", "fui"];
/// zz that is voiced (mèzzo, azzurro); the default for zz is voiceless.
const VOICED_ZZ: &[&str] = &["mezz", "azzurr", "rozz", "brezz", "bizzarr", "razzo", "zizzan", "gazz", "olezz", "orzz", "azzard", "dozzin", "magazzin", "lazzar", "amazzon",
    "buzzurr", "azzer", "frizz", "azzim", "ghiribizz"];
/// ... and in any part of the word (dimezzare, battezzo, nerazzurro).
const VOICED_ZZ_IN: &[&str] = &["azzurr", "battezz", "dimezz", "ammezz", "smezz", "automezz", "termezz", "dirozz", "ribrezz", "aguzzin", "azzorr", "tramezz", "intramezz", "sbizzarr", "bazzott", "nazzaren"];
const VOICED_ZZ_WORDS: &[&str] = &["orezzo", "bizza", "bizzoco", "bazza", "bazze", "zuzzurullone", "zozza"];
/// zz that is voiceless although the word ends in -izzare / -izzo.
const VOICELESS_ZZ: &[&str] = &["raddrizz", "addirizz", "indirizz", "drizz", "guizz", "avvizz", "misirizz", "schizz", "pizzic"];
/// z between vowels or after n that is voiced in any part of the word.
const VOICED_Z_IN: &[&str] = &["azienda", "aziende", "aziendal", "arzigogol", "gironzol", "fronzol", "spenzol", "benzol", "elzevir"];
/// z after n or r that is voiced (pranzo, orzo); it is voiceless in the others (stanza, forza).
const VOICED_Z: &[&str] = &["pranz", "bronz", "abbronz", "sbronz", "bonz", "romanz", "manz", "ronz", "gonz", "donzell", "garz", "benzin", "arzill", "barzellett",
    "gorgonzol", "penzol", "melanzan", "verz", "orz", "zanzar", "zenzer"];
/// English and other loanwords in everyday Italian (hand-written).
const LOAN: &[(&str, &str)] = &[
    ("paolo", "pˈaolo"), ("paola", "pˈaola"), ("glielo", "ʎˈelo"), ("glieli", "ʎˈelɪ"), ("gliele", "ʎˈele"), ("cliché", "kliʃˈe"), 
    ("quiz", "kwiʦ"), ("coupé", "kupˈe"), 
    
    ("debora", "dˈɛbora"), 
    ("laddove", "laddˈove"), ("ove", "ˈove"), ("costui", "kostˈui"), ("confraternita", "konfratˈɛrnita"),
    
    
    
    ("polizza", "pˈɔlittsa"), ("polizze", "pˈɔlittse"), ("élite", "elˈit"), 
    
    
    ("castel", "kastˈɛl"), 
    
    ("chef", "ʃɛf"), 
    
    
    
    
    
    ("lord", "lɔrd"), 
    ("paige", "pɛiʤ"), ("beige", "bɛʒ"), 
    
    
    
    
    ("computer", "kompjˈuter"), ("internet", "ˈinternet"), ("john", "ʤɔn"), ("york", "jˈɔrk"),     ("sushi", "sˈuʃi"), ("weekend", "wˈikɛnd"), ("baseball", "bˈɛizbol"), ("sandwich", "sˈɛndwiʧ"),
    ("halloween", "ˈallowin"), ("roma", "rˈoma"), ("europa", "eʊrˈɔpa"), ("hotel", "otˈɛl"), ("bangladesh", "baŋɡladˈɛʃ"), ("facebook", "fˈeɪsbuk"), ("son", "sˈon"), ("autobus", "ˈaʊtobʊs"), ("mary", "mˈɛri"), ("new", "njˈu"), ("motel", "motˈɛl"), ("privacy", "prˈaivasi"), ("garage", "ɡarˈaʒ"), ("champagne", "ʃampˈaɲ"), ("george", "ʤˈɔrʤ"), ("judo", "ʤˈudo"), ("routine", "rutˈin"), ("detective", "detˈɛktiv"), ("bush", "bˈuʃ"), ("shanghai", "ʃaŋɡˈai"), ("souvenir", "suvenˈir"), ("chicago", "ʧikˈaɡo"), ("jackson", "ʤˈɛkson"), ("dessert", "dessˈɛr"), ("laptop", "lˈaptop"), ("bill", "bˈil"), ("sciare", "ʃiˈare"),
    ("sydney", "sˈidnei"), ("leadership", "lˈiderʃip"), ("chopin", "ʃopˈɛn"), ("croissant", "kruassˈan"), ("design", "dizˈain"), ("designer", "dizˈainer"),
    ("ninja", "nˈinʤa"), ("maine", "mˈɛin"), ("baby", "bˈɛbi"), ("scout", "skˈaut"), ("pullman", "pˈulman"), ("musical", "mjˈuzikal"), ("scotch", "skˈɔʧ"),
    ("buffet", "buffˈɛ"), ("bouquet", "bukˈɛ"), ("piercing", "pˈirsiŋ"), ("stage", "stˈɛiʤ"), ("tournée", "turnˈe"), ("tournee", "turnˈe"), ("walter", "vˈalter"),
    ("wafer", "vˈafer"), ("bricolage", "brikolˈaʒ"), ("buonasera", "bwɔnasˈera"), ("buongiorno", "bwɔnʤˈorno"), ("leucemia", "leʊʧemˈia"),
    ("negligenza", "negliʤˈɛntsa"), ("negligenze", "negliʤˈɛntse"), ("negligente", "negliʤˈɛnte"), ("negligenti", "negliʤˈɛnti"), ("sciatore", "ʃiatˈore"), ("sciatori", "ʃiatˈori"), ("sciatrice", "ʃiatrˈiʧe"), ("sciato", "ʃiˈato"), ("sciava", "ʃiˈava"), ("scio", "ʃˈio"),
    ("ok", "okˈɛi"), ("okay", "okˈɛi"), ("jeans", "ʤins"), ("club", "klab"), ("email", "imˈɛil"), ("web", "wɛb"),
    ("online", "onlˈain"), ("smartphone", "zmartfˈon"), ("party", "pˈarti"), ("leader", "lˈider"),
    ("manager", "mˈɛneʤer"), ("meeting", "mˈitinɡ"), ("marketing", "mˈarketinɡ"), ("business", "bˈiznes"),
    ("show", "ʃɔ"), ("team", "tim"), ("test", "tɛst"), ("toast", "tost"), ("whisky", "wˈiski"), ("hobby", "ˈɔbbi"),
    ("shopping", "ʃˈɔppinɡ"), ("stress", "strɛs"), ("mouse", "mˈaus"), ("jazz", "ʤɛz"), ("rock", "rɔk"),
    ("blues", "bluz"), ("cowboy", "kˈauboi"), ("bye", "bai"), ("hamburger", "ambˈurɡer"), ("ketchup", "kˈɛʧap"),
    ("pub", "pab"), ("puzzle", "pˈazol"), ("quiz", "kwiz"), ("relax", "rilˈaks"), ("sexy", "sˈɛksi"), ("shock", "ʃɔk"),
    ("spray", "sprɛi"), ("staff", "staf"), ("standard", "stˈandard"), ("ticket", "tˈiket"), ("trend", "trɛnd"),
    ("yacht", "jɔt"), ("tv", "tivˈu"), ("wifi", "wˈaifai"), ("video", "vˈideo"), ("software", "sˈɔftwer"),
    ("hardware", "ˈardwer"), ("killer", "kˈiller"), ("look", "luk"), ("boss", "bɔs"), ("camper", "kˈamper"),
    ("cocktail", "kˈɔktɛil"), ("college", "kˈɔlleʤ"), ("design", "dizˈain"), ("fitness", "fˈitnes"),
    ("gay", "ɡɛi"), ("hostess", "ˈɔstes"), ("jogging", "ʤˈɔɡɡinɡ"), ("jungle", "ʤˈanɡol"),
    ("nylon", "nˈailon"), ("outlet", "ˈautlet"), ("playboy", "plˈɛiboi"), ("rugby", "rˈaɡbi"), ("scooter", "skˈuter"),
    ("shampoo", "ʃampˈo"), ("skateboard", "skˈɛitbord"), ("snowboard", "znˈɔubord"), ("surf", "sɛrf"),
    ("teenager", "tinˈɛiʤer"), ("thriller", "trˈiller"), ("tunnel", "tˈunnel"), ("welfare", "wˈɛlfer"),
    ("yogurt", "jˈɔɡurt"), ("jet", "ʤɛt"), ("jolly", "ʤˈɔlli"), ("junior", "ʤˈunior"), ("gol", "ɡɔl"), ("goal", "ɡɔl"),
];

/// Endings with fixed antepenultimate stress (Italian morphology; hand-written).
const SDRUCCIOLE: &[&str] = &[
    "abile", "abili", "ibile", "ibili", "evole", "evoli", "issimo", "issima", "issimi", "issime", "esimo",
    "esima", "esimi", "esime", "agine", "agini", "igine", "igini", "udine", "udini", "logo", "loga", "logi",
    "loghe", "grafo", "grafa", "grafi", "grafe", "fono", "fona", "foni", "metro", "metri", "ico", "ica",
    "ici", "iche", "fugo", "fuga", "colo", "cola", "coli", "cole", "avano", "evano", "ivano", "ebbero",
    "arono", "erono", "irono", "sero", "gliere",
    // third person plural of -izzare (organizzano)
    "izzano",
];
/// Common proparoxytone words not covered by an ending rule (hand-written).
const SDRUCCIOLE_WORDS: &[&str] = &["volano", "proroga", "proroghe", "gasperi", "italo", "stefano", "caddero", "diedero", "goditi",
    "virgola", "sciopero",
    "alveo", "alvei", "ceruleo", "cerulea", "niveo", "nivea", "igneo", "ignea", "plumbeo", "plumbea", "carneo", "carnea", "nettareo", "acqueo", "acquea", "acquei", "acquee",
    "autobus", "togliti", "alzati", "sbrigati", "siediti", "muoviti", "fermati", "calmati", "svegliati",
    "vogliono", "devono", "debbono", "sogliono", "muoiono", "siano", "vadano", "facciano", "dicano", "vengano",
    "abbiano", "sappiano", "possano", "vogliano", "debbano", "diano", "stiano", "decimo", "decima", "decimi", "decime", "ultimo", "ultima", "ultimi",
    "ultime", "utile", "utili", "facile", "facili", "difficile", "difficili", "simile", "simili", "debole",
    "deboli", "nobile", "nobili", "mobile", "mobili", "stupido", "stupida", "rapido", "rapida", "solido",
    "timido", "lucido", "umido", "valido", "valida", "pallido", "tiepido", "limpido", "splendido", "splendida",
    "candido", "morbido", "morbida", "tavolo", "tavoli", "popolo", "popoli", "secolo", "secoli", "titolo",
    "titoli", "angolo", "angoli", "numero", "numeri", "camera", "camere", "opera", "opere", "epoca", "epoche",
    "pagina", "pagine", "macchina", "macchine", "monaco", "napoli", "genova", "padova", "modena", "taranto",
    "brindisi", "essere", "prendere", "vendere", "credere", "scrivere", "leggere", "chiudere", "perdere",
    "vivere", "ridere", "decidere", "chiedere", "rispondere", "correre", "muovere", "nascere", "piangere",
    "scegliere", "cogliere", "togliere", "spegnere", "mettere", "battere", "permettere", "promettere",
    "conoscere", "crescere", "piovere", "rompere", "scendere", "spendere", "accendere", "attendere",
    "difendere", "dipendere", "offendere", "pretendere", "rendere", "sorridere", "uccidere", "dividere",
    "giungere", "aggiungere", "raggiungere", "spingere", "dipingere", "fingere", "vincere", "convincere",
    "torcere", "cuocere", "nuocere", "tessere", "mungere", "ungere", "parlano", "mangiano", "lavorano",
    "abitano", "amano", "cantano", "giocano", "pensano", "guardano", "aspettano", "cercano", "trovano",
    "portano", "chiamano", "lasciano", "prendono", "vendono", "credono", "scrivono", "leggono", "vivono",
    "dormono", "partono", "sentono", "aprono", "offrono", "seguono", "vengono", "tengono", "dicono", "fanno",
    "vanno", "sanno", "conoscono", "mettono", "chiedono", "perdono", "erano", "furono", "ebbero", "fecero",
    "vennero", "videro", "vollero", "estero", "estera", "esteri", "estere", "sabato", "domenica", "lunedì",
    "medico", "medici", "tecnico", "tecnici", "subito", "abito", "abiti", "merito", "debito", "spirito",
    "limite", "limiti", "ospite", "ospiti", "giovane", "giovani", "ordine", "ordini", "immagine", "immagini",
    "origine", "margine", "termine", "termini", "polvere", "cenere", "lettera", "lettere", "regola", "regole",
    "favola", "isola", "isole", "nuvola", "parola", "tavola", "fragola", "pentola", "scatola", "vipera",
    "zucchero", "albero", "alberi", "fegato", "orfano", "sindaco", "stomaco", "cronaca", "dialogo", "catalogo",
    "monologo", "prologo", "piccolo", "piccola", "piccoli", "piccole", "povero", "povera", "poveri", "libero",
    "libera", "liberi", "tenero", "tenera", "celebre", "lacrima", "lacrime", "anima", "anime", "musica",
    "musiche", "fabbrica", "fabbriche", "replica", "unico", "unica", "pubblico", "pubblica", "politico",
    "politica", "economico", "economica", "storico", "storica", "pratico", "pratica", "classico", "classica",
    "magico", "magica", "tragico", "comico", "critico", "critica", "fisico", "fisica", "chimico", "chimica",
    "logico", "logica", "udine", "editor", "resina", "resine", "vetroresina", "grandine", "rondine", "rondini",
    "tendine", "tendini", "culmine", "culmini", "glicine", "glicini", "ricino", "acino", "acini", "polline",
    "pollini", "libidine", "libidini", "salsedine", "raucedine", "torpedine", "pinguedine", "putredine",
    "acredine", "lesina", "lesine", "pristina", "pristino", "pristini", "elemosina", "elemosine", "carpino",
    "carpini", "endocrino", "endocrina", "endocrini", "endocrine", "salvemini", "console", "consoli",
    "proconsole", "proconsoli", "viceconsole", "viceconsoli", "patina", "patine", "giovine", "pettine",
    "pettini", "diamine", "nocciolo", "noccioli", "inquina", "lamina", "lamine", "intercapedine", "canederlo",
    "canederli", "torpedini", "intercapedini", "rimini", "redine", "redini", "serotino", "serotina", "serotini",
    "serotine", "razzola", "razzolo", "razzoli", "altera", "tirannide", "tirannidi", "rieccoci", "rieccomi",
    "rieccolo", "rieccola",
];
/// Stems whose u is stressed after a (paùra, baùle, balaùstra, bautta, cadaùno, centoùndici), against the falling diphthong of càusa.
const HIATUS_U: &[&str] = &[
    "ciausc", "bausc", "monous", "aungh", "paur", "spaur", "baul", "balaustr", "bautt", "cadaun", "undic",
    "centoun",
];

/// Verbs stressed on the third syllable from the end, also before -ano, -ino: recuperano, considerino.
const VERB_SDR: &[&str] = &["recuper", "desider", "gener", "consider", "disput", "reput", "determin"];
/// Stems (the word without its last vowel) stressed on the third syllable from the end (hand-written, frequent words).
const STEM_SDR: &[&str] = &["zazzer", "intrinsec", "nomignol", "super", "determin", "recuper", "desider", "gener", "consider", "disput", "reput", "adig", "carcer", "semafor", "tessil", "inedit", "dedit", "jacop", "ippolit", "anomal", "miser", "incredul", "limitrof", "liban",
    "reddit", "steril", "orfan", "venet", "comod", "proposit", "edit", "profug", "esprimon", "aristotel", "tenebr", "apposit", "nomad", "parentes", "vertic", "stereotip", "testimonian", "sintom", "liber", "svizzer", "molteplic", "mantov",
    "funebr", "antidot", "atom", "zatter", "reciproc", 
    "diavol", "cavol", "capezzol", "spazzol", "puzzol", "bozzol", "corbezzol", "cazzol", "gozzol", "tavol",
    "favol", "bambol", "simbol", "bussol", "pentol", "gondol", "mensol", "penisol", "nespol", "tegol",
    "pettegol", "angel", "princip", "lampad", "crimin", "giudic", "complic", "pollic", "cimic", "calic",
    "duplic", "triplic", "forbic", "lattic", "farmac", "sigar", "tartar", "bulgar", "inutil", "util", "fragil",
    "umil", "agil", "vigil", "abil", "futil", "volatil", "versatil", "fertil", "missil", "fossil", "verosimil",
    "inverosimil", "vendit", "nascit", "crescit", "perdit", "rendit", "bibit", "orbit", "incognit", "ipocrit",
    "cartilagin", "fulmin", "domin", "platin", "frassin", "mascher", "coller", "tesser", "ulcer", "camer",
    "gamber", "zenzer", "suocer", "papaver", "passer", "cerber", "burber", "lazzar", "baratr", "rabarbar",
    "biscar", "vertebr", "cattedr", "algebr", "veneral", "gaspar", "lecit", "illecit", "esplicit", "implicit",
    "esercit", "solit", "insolit", "debit", "addebit", "dibattit", "prestit", "stomac", "sindac", "vicesindac",
    "cronac", "tonac", "monac", "parroc", "equivoc", "centim", "attim", "intim", "infim", "cosim", "biasim",
    "balsam", "sesam", "talam", "cinnamom", "cinam", "arbitr", "sandal", "scandal", "mandal", "cabal",
    "amigdal", "metafor", "porpor", "forfor", "formul", "cellul", "capsul", "molecol", "autonom", "aureol",
    "ocean", "origan", "evoc", "caric", "incaric", "scaric", "dimentic", "indic", "modific", "signific",
    "specific", "valic", "analis", "psicanalis", "estas", "oas", "enfas", "eside", "elen", "pilol", "pillol",
    "cucciol", "lucciol", "donnol", "sogliol", "fragol", "nuvol", "briciol", "ricciol", "pargol", "scricciol",
    "ciondol", "embol", "rotol", "scivol", "sagom", "panam", "aure", "canap", "zingar", "araba", "arab",
    "acrobat", "dispar", "partecip", "coniug", "spiffer", "capper", "rimprover", "nause", "cune", "nucle",
    "osse", "mete", "corpore", "calibr", "macabr", "lugubr", "integr", "microb", "martir", "prote",
    "metamorfos", "fenomen", "meteor", "inaugur", "augur", "naufrag", "depauper", "alib", "esod", "revoc",
    "deleg", "vener", "penetr", "polizz", "celib", "decad", "termit", "interpret", "canon", "letton", "demon",
    "senap", "forcip", "antilop", "incit", "vincit", "incolum", "annibal", "cannibal", "pulpit", "veget",
    "impet", "tacit", "lascit", "fremit", "decrepit", "aneddot", "scorbut", "sugher", "acer", "icar",
    "ippopotam", "giacom", "regol", "sudici", "fradici", "filosof", "subacque", "tetan", "oner", "eter",
    "cener", "paper", "agat", "fegat", "sabat", "gemin", "sinod", "metod", "zigom", "vomit", "satellit",
    "tramit", "superstit", "caspit", "incub", "macedon", "abit", "agit", "evit", "imit", "limit", "merit",
    "occup", "preoccup", "visit", "medit", "esit", "deposit", "indag", "telefon", "comunic", "pubblic",
    "applic", "vescov", "monic", "clausol", "stimol", "valvol", "idol", "prezzemol", "ebol", "lucertol",
    "spigol", "subdol", "chiocciol", "manipol", "cedol", "bossol", "gocciol", "semol", "spicciol", "lucignol",
    "bertol", "seggiol", "amarognol", "cordol", "raperonzol", "nugol", "bietol", "giallognol", "ugol",
    "giuggiol", "miagol", "tremol", "isol", "truciol", "codol", "pantofol", "casupol", "mussol", "rigagnol",
    "pergol", "sagol", "cenerentol", "scrofol", "allodol", "mutol", "tomol", "temol", "zigol", "pizzicagnol",
    "romol", "apostol", "imol", "iperbol", "cupol", "ossol", "provol", "scapol", "discepol", "scrupol",
    "trespol", "fiesol", "termol", "mobilit", "milit", "auspic", "androgin", "riordin", "preordin", "lentiggin",
    "lungaggin", "stronzaggin", "ruggin", "coglionaggin", "sfacciataggin", "timpan", "argan", "stupidaggin",
    "propaggin", "cardin", "sventol", "arzigogol", "sdrucciol", "turacciol", "fronzol", "gironzol", "pegol",
    "pampin", "neurolog", "autodrom", "nautil", "abbever", "riabilit", "debilit", "acceler", "amalgam",
    "annover", "blater", "celebr", "chiacchier", "coabit", "colloc", "commiser", "confeder", "cumul", "accumul",
    "decapit", "deliber", "digit", "dubit", "eccit", "emul", "cogit", "escogit", "esager", "estrapol",
    "facilit", "felicit", "gravit", "iter", "reiter", "lacer", "latit", "lievit", "litig", "macer", "mitig",
    "mutil", "navig", "necessit", "numer", "obblig", "obliter", "ospit", "palpit", "persever", "precipit",
    "postul", "pullul", "recit", "refriger", "remuner", "suscit", "ricover", "riverber", "scalpit", "sgomber",
    "sgretol", "specul", "stritol", "strepit", "simul", "toller", "transit", "irrit", "dissip", "assimil",
    "legittim", "fustig", "astronom", "agronom", "gastronom", "egemon", "anemon",
];

/// Stems stressed on the last but one syllable although an ending rule or the ending statistics say otherwise.
const STEM_PIANE: &[&str] = &[
    "seguit", "superfic", "esprim", "abolit", "aggredit", "fornit", "riferit",
    "impedit",
    "opal", "afragol", "sorvol", "rivol", "invol", "immol", "mentol", "ombelic", "bolscevic", "houdin", "amic",
    "nemic", "antic", "fic", "pudic", "impudic", "mendic", "lombric", "formic", "vescic", "ortic", "fatic",
    "mollic", "rubric", "lettic", "federic", "enric", "ludovic", "portoric", "benedic", "maledic", "cammin",
    "vitamin", "cortil", "sottil", "porcil", "lumac", "amac", "malvag", "randag", "presag", "orolog", "parol",
    "pistol", "nicol", "tritol", "pianol", "girasol", "pallavol", "assol", "paracetamol", "cupid", "sigfrid",
    "anidrid", "aid", "carmel", "decan", "urban", "profan", "baul", "sultan", "spartan", "castellan", "uman",
    "roman", "poder", "clister", "quesit", "acquisit", "perit", "motoscaf", "ingegner", "affog", "propag",
    "approd", "tifon", "scansafatic", "sanguisug", "evangel", "vangel", "spedit", "squisit", "asil", "soggol",
    "mannitol", "sorbitol", "inositol", "xilitol", "maltitol", "eritritol", "lattitol", "salbutamol",
    "pirazzol", "moscardin", "claudin", "caudin", "comacin", "forbit", "svolazzar", "sollazzar", "appag",
    "allag", "ripag", "genocid", "armen",
];

/// Endings stressed on their first vowel.
const PIANE_ENDS: &[&str] = &["zzole", "ibito", "ibita", "ibiti", "ibite", "evevo", "ivevo",
    "eno", "ena", "eni", "ellino", "ellina", "ellini", "elline", "ettino", "ettina", "ettini", "ettine", "nome",
    "nomi", "one", "oni", "ace", "aci", "oce", "oci", "atrice", "atrici", "itrice", "itrici", "utrice",
    "utrici", "ottrice", "ottrici",
];

/// Endings of words stressed on the third syllable from the end.
const SDR_ENDS: &[&str] = &[
    "aceo", "acea", "acei", "acee",
    "aneo", "anea", "anei", "anee", "ineo", "inea", "inei", "inee", "oneo", "onea", "onei", "onee", "ssimo",
    "ssima", "ssimi", "ssime", "ttimo", "ttima", "ttimi", "ttime", "ifero", "ifera", "iferi", "ifere", "ettero",
    "nnero", "ppero", "cquero", "ndero", "idero", "plice", "plici", "efice", "efici", "geno", "gena", "geni",
    "gene", "aggine", "iggine", "uggine", "agine",
];

/// Endings that are nearly always a third person plural in -ano (aspettano, mandano, sognano): it keeps the stress of the
/// singular (Fornaciari 1882, part 1, chapter 8: sémino, séminano). Unlike -iano, -cano, -dano, -tano, which are adjectives too.
const PL3_ENDS: &[&str] = &[
    "ettano", "attano", "uttano", "ittano", "iccano", "occano", "eccano", "accano", "uccano", "ppano", "endano",
    "ondano", "andano", "erdano", "mbiano", "ischiano", "icchiano", "ecchiano", "ancano", "uncano", "ercano",
    "iscano", "escano", "ergano", "olgano", "ungano", "ompano", "ampano", "olvano", "ervano", "entano",
    "ontano", "antano", "untano", "izzano", "eggiano", "onano", "ificano", "nnano", "ordano", "ultano",
    "altano", "oltano", "ottano",
];

/// Adjectives, nouns and places with one of those endings.
const PL3_NOT: &[&str] = &[
    "mondano", "lontano", "montano", "artigliano", "giordano", "lanciano", "colombiano", "bolzano", "insano",
    "pantano", "hawaiano", "marano", "veterano", "luterano", "soprano", "estrano", "urano", "murano",
    "zafferano", "villano", "romagnano", "ottano", "americano", "africano", "messicano", "domenicano",
    "repubblicano", "vaticano", "anglicano", "gallicano", "sudafricano", "nordamericano", "sudamericano",
    "dominicano", "panamericano", "afroamericano", "latinoamericano", "italoamericano", "padovano", "mantovano",
    "germano", "birmano", "ortolano", "portolano", "milano", "catalano", "alano", "capitano", "palermitano",
    "napolitano", "samaritano", "metropolitano", "salernitano", "puritano", "amalfitano", "anconitano",
    "tripolitano", "gitano", "toledano", "lucano", "urbano", "suburbano", "pagano", "uragano", "tulipano",
    "sciamano", "floridano", "venezolano", "toscano", "isolano", "fulano", "pellicano", "arcano", "nostrano",
    "pastrano", "campano", "reggiano", "silvano", "montesilvano", "balzano", "mezzano", "carcano", "gargano",
    "baccano", "pacchiano", "marchiano", "laterano", "merano", "verano", "celentano", "cusano", "ercolano",
    "popolano", "grossolano", "angolano", "ergastolano", "cagliaritano", "carmelitano", "occitano", "lusitano",
    "gaditano", "portoricano", "armoricano", "danzicano", "corsicano", "venezuelano", "friulano", "teramano",
    "cubano", "talebano", "galano", "extraurbano", "interurbano", "bresciano", "cappellano", "magnano",
    "mignano", "cordovano", "musulmano", "catamarano", "casertano", "ozzano", "rozzano", "bazzano", "lizzano",
    "gavorrano", "ceprano", "casarano", "ceccano", "brentano", "ascolano", "marsicano", "galvano", "burano",
    "beneventano", "nordafricano", "filoamericano", "antiamericano", "frentano", "valentano", "regiomontano",
    "pedemontano", "oltremontano", "ultramontano", "parrocchiano", "vecchiano", "rizzano", "sizzano",
    "casalbuttano", "barlettano", "puttano", "nietzschiano", "precolombiano", "marrano", "caspiano",
    "correggiano", "cordano", "altano", "baraccano",
];

/// More third persons plural stressed on the third syllable from the end, with endings that are mostly not verbs.
const PL3_WORDS: &[&str] = &[
    
    "cadano", "accadano", "pesano", "indichino", "giudichino", "dedichino", "studiano", "odiano", "copiano",
    "soffiano", "scoppiano", "invidiano", "variano", "raddoppiano", "gonfiano", "chiamino", "usino", "alzino",
    "parlino", "tornino", "trovino", "pensino", "lascino", "sembrino", "diventino", "aspettino", "preparino",
    "attacchino", "guardino", "mandino", "cerchino", "ascoltino", "portino", "restino", "integrano",
    "effettuano", "adeguano", "finanziano", "ringraziano", "distanziano", "divorano", "scaldano", "cavalcano",
    "trapano", "allarghino", "divorino", "votino", "fermino", "formino", "osservino", "abbino", "confermino",
    "trasformino", "risultino", "guadagnino", "desiderino", "assicurino", "derivino", "saltino", "soddisfino",
    "sveglino", "taglino", "sparino", "pattino", "imparino", "ripristino", "seguano", "vivano", "vergognano",
    "abbaiano", "degradano", "abituano", "rallegrano", "abbiano", "arrabbiano", "muoiano", "incazzano",
    "scagliano", "mozzano", "davano", "bevano", "devano",
];

/// The other verbs in -are whose plural is read as one (lavorano, considerano): stems before -ano. The endings alone do not tell
/// them from names and adjectives (Triggiano, Camerano, toscano).
const PL3_ARE: &[&str] = &[
    "abbagli", "abbai", "abbandon", "abbass", "abbever", "abbi", "abbin", "abbracci", "abdic", "aberr",
    "abilit", "abit", "abitu", "abrog", "abus", "accad", "accalc", "accarezz", "accartocci", "accasci",
    "acceler", "accentr", "accentu", "acclam", "accomod", "accompagn", "accoppi", "accost", "accredit",
    "accumul", "accus", "addebit", "addens", "addestr", "addit", "addorm", "adegu", "adocchi", "ador",
    "affacci", "affascin", "afferm", "afferr", "affid", "affin", "affog", "affumic", "agevol", "agghiacci",
    "aggir", "aggrad", "aggrav", "aggrovigli", "agit", "aguzz", "aiut", "alien", "allacci", "allag", "allarg",
    "allarm", "alleg", "allen", "allev", "alloggi", "allontan", "allud", "allung", "alter", "alz", "am",
    "amalgam", "ammal", "ammass", "ammazz", "amministr", "ammir", "ampli", "amput", "analis", "anel", "anim",
    "annas", "annid", "annod", "annoi", "annot", "annover", "annus", "anticip", "appag", "appai", "apparecchi",
    "appian", "applaud", "applic", "appoggi", "apprezz", "approcci", "approv", "apr", "arbitr", "archiv",
    "argin", "arm", "arrabbi", "arrampic", "arrangi", "arrec", "arred", "arrest", "arretr", "arricci", "arriv",
    "arrog", "arrotol", "articol", "asciug", "ascolt", "aspett", "aspir", "asport", "assaggi", "assalt",
    "assapor", "assassin", "assegn", "assicur", "assill", "assimil", "associ", "assomigli", "assorb",
    "assottigli", "assum", "attanagli", "atterr", "attest", "attir", "attiv", "attorcigli", "attu", "augur",
    "autentic", "avanz", "avvall", "avvelen", "avventur", "avver", "avvicin", "avvis", "azzard", "azzer",
    "baci", "bad", "bagn", "ball", "balz", "barcoll", "bas", "bast", "bazzic", "biforc", "bilanci", "bisbigli",
    "bisticci", "blater", "bombard", "bonific", "boss", "bram", "brancol", "brill", "bruci", "brulic", "cacci",
    "cad", "cal", "calc", "calci", "calcol", "calm", "calz", "cambi", "cammin", "cant", "carezz", "caric",
    "casc", "castig", "cattur", "cav", "cavalc", "ced", "cel", "celebr", "cen", "censur", "centr", "cerc",
    "cess", "chiacchier", "chiam", "chiud", "cib", "ciondol", "circol", "cit", "coabit", "coccol", "cogit",
    "coincid", "collabor", "colleg", "collid", "colloc", "colp", "combaci", "combin", "cominci", "commiser",
    "commuov", "compai", "compar", "compass", "compens", "compil", "complic", "comport", "compr", "comprov",
    "comput", "comunic", "conced", "concentr", "concili", "conclud", "condens", "condivid", "condon", "conduc",
    "confeder", "conferm", "confess", "conficci", "confid", "configur", "confin", "conform", "confut", "congel",
    "congiur", "coniug", "consegn", "consegu", "consider", "consigli", "consol", "consolid", "constat",
    "consum", "cont", "contamin", "contest", "continu", "contrassegn", "controll", "conturb", "convalid",
    "convoc", "convogli", "cooper", "coordin", "copi", "copr", "coric", "corred", "corrod", "corrucci",
    "cospir", "cost", "costum", "cov", "cred", "critic", "croll", "cucin", "culmin", "cumul", "cuoc", "cur",
    "curv", "danneggi", "danz", "decapit", "decid", "declam", "declin", "decor", "decret", "dedic", "deduc",
    "deform", "degener", "degn", "degrad", "deleg", "deliber", "delimit", "delir", "delud", "denomin", "depil",
    "deposit", "depred", "depur", "derid", "deriv", "derog", "descriv", "desider", "design", "desol", "destin",
    "dichiar", "diffam", "differenzi", "diffid", "digit", "dilag", "dilat", "dilegu", "dimen", "dimentic",
    "dimostr", "dirad", "disapprov", "disarm", "disciplin", "discrimin", "disdegn", "disegn", "disintegr",
    "dispens", "disprezz", "disput", "dissemin", "dissip", "dissoci", "distanzi", "distill", "distingu",
    "disturb", "divag", "divid", "divor", "divulg", "domin", "don", "doppi", "dorm", "dren", "dubit", "duplic",
    "dur", "eccit", "educ", "effettu", "eguagli", "elabor", "elenc", "elev", "elid", "elimin", "elud", "eman",
    "emancip", "emargin", "emul", "entr", "equipaggi", "equipar", "equivalg", "eredit", "erod", "err", "esager",
    "esal", "esalt", "esamin", "esclam", "esclud", "escogit", "esercit", "esib", "esit", "esoner", "esplic",
    "esplicit", "esplod", "esplor", "esport", "esprim", "estingu", "estirp", "estrapol", "esult", "evacu",
    "evad", "evapor", "evit", "evoc", "fabbric", "facci", "facilit", "fasci", "fatic", "fattur", "felicit",
    "ferm", "fid", "figur", "fil", "filtr", "finanz", "finanzi", "firm", "fiss", "fluttu", "form", "formicol",
    "formul", "forn", "fotocopi", "freg", "fregi", "fren", "fum", "gel", "gener", "germin", "germogli", "gest",
    "ghiacci", "giacci", "gioc", "giov", "gir", "giudic", "giur", "god", "gonfi", "gongol", "gravit", "guadagn",
    "guid", "gust", "ignor", "illud", "illumin", "illustr", "imbarazz", "imbarc", "imbottigli", "imbrogli",
    "imit", "immagin", "impar", "impazz", "impegn", "impiant", "impicci", "impieg", "implic", "implor",
    "import", "impost", "imput", "inal", "inaugur", "incalz", "incant", "incaric", "incasin", "incass",
    "incazz", "incens", "incentr", "inchin", "incid", "incit", "inclin", "includ", "incoll", "incontr",
    "incoraggi", "incorpor", "incrimin", "incrin", "incroci", "incub", "inculc", "incurv", "indag", "indebit",
    "indic", "individu", "indoss", "indovin", "induc", "indulg", "inebri", "inerpic", "infam", "infil",
    "influenz", "inforc", "inform", "ingabbi", "ingaggi", "ingess", "inginocchi", "ingoi", "ingrazi", "ingross",
    "inizi", "innalz", "innov", "inquiet", "inquin", "inscen", "insegn", "insemin", "insinu", "inspir",
    "install", "instaur", "insult", "intan", "intas", "integr", "interess", "interrog", "intim", "intitol",
    "intossic", "intrecci", "introduc", "invad", "invalid", "invecchi", "investig", "invidi", "invit", "invoc",
    "invogli", "invol", "irrad", "irrig", "irrit", "iscriv", "ispir", "iter", "lacer", "lagn", "lasci", "latit",
    "laud", "lav", "lavor", "leg", "legittim", "lev", "liber", "licenzi", "lievit", "lim", "limit", "liquid",
    "lisci", "litig", "lubric", "luccic", "macchi", "macer", "macin", "mand", "mang", "mangi", "manifest",
    "manipol", "marc", "marit", "massaggi", "mastic", "medic", "medit", "men", "meravigli", "merit", "mescol",
    "miagol", "miglior", "milit", "min", "minacci", "mir", "misur", "mitig", "mobilit", "moder", "modific",
    "modul", "moll", "moltiplic", "mont", "mostr", "motiv", "mozz", "muoi", "muov", "mut", "mutil", "narr",
    "navig", "necessit", "neg", "negozi", "nevic", "noleggi", "nomin", "not", "numer", "nuot", "nutr", "obblig",
    "obliter", "occup", "odi", "olezz", "oltraggi", "omaggi", "ondul", "onor", "oper", "orbit", "ordin",
    "origin", "os", "oscill", "oscur", "ospit", "ostacol", "ostin", "palp", "palpit", "paragon", "paralis", "parl",
    "partecip", "pass", "pedal", "peggior", "penetr", "pens", "perdon", "perdur", "perfor", "pericol", "permut",
    "perpetu", "persegu", "persever", "perturb", "pes", "pesc", "pettin", "piacci", "piant", "piazz", "picchi",
    "pieg", "pigli", "pilot", "pisci", "pizzic", "poggi", "ponder", "port", "pos", "poss", "posticip", "postul",
    "potenzi", "pranz", "pratic", "preced", "precipit", "precis", "preclud", "predic", "predomin", "prefigur",
    "preg", "prelev", "prem", "prenot", "preoccup", "prepar", "presenzi", "prest", "presum", "prevalg",
    "prevaric", "priv", "procacci", "proced", "proclam", "procur", "produc", "profan", "profess", "profil",
    "profum", "prolifer", "prolung", "promuov", "propag", "propal", "propin", "prosciug", "prosegu", "protest",
    "prov", "provoc", "pubblic", "pullul", "puzz", "querel", "quiet", "racchiud", "raccont", "rad", "raddoppi",
    "radic", "raffigur", "raffin", "raffredd", "raggir", "ragion", "rammaric", "rapin", "rassegn", "rassicur",
    "rassomigli", "razzol", "rec", "recit", "reclam", "reclut", "recuper", "refriger", "regal", "registr",
    "regn", "regol", "reiter", "releg", "remuner", "replic", "reput", "respir", "rest", "restaur", "resuscit",
    "revoc", "riabilit", "riafferm", "riallacci", "rialz", "rianim", "riapr", "riassum", "riattiv", "ricad",
    "ricalc", "ricam", "ricaric", "ricav", "ricerc", "ricev", "richiam", "ricolleg", "ricompens", "riconcili",
    "riconferm", "ricopr", "ricover", "ricus", "rid", "riduc", "rientr", "rievoc", "rifiut", "riform", "rigir",
    "riguard", "rilanci", "rilass", "rileg", "rilev", "rimarc", "rimargin", "rimbalz", "rimescol", "rimir",
    "rimont", "rimpiazz", "rimprover", "rimuov", "rinchiud", "rincontr", "rinfacci", "ringrazi", "rinneg",
    "rinnov", "rintracci", "rintuzz", "ripag", "ripar", "ripass", "ripes", "ripieg", "riport", "ripos",
    "ripristin", "riproduc", "riprov", "risan", "riscald", "riscontr", "rispecchi", "rispett", "ristagn",
    "risult", "risuon", "risuscit", "risvegli", "risvolt", "ritagli", "ritard", "ritir", "ritrov", "rivalut",
    "rivel", "rivendic", "riverber", "rivol", "rod", "ronz", "rosic", "rotol", "rovesci", "rovin", "rub",
    "ruot", "sal", "sald", "salg", "salp", "salt", "salut", "salv", "san", "sanguin", "sazi", "sbagli",
    "sbandier", "sbarazz", "sbarc", "sbarr", "sbilanci", "sbracci", "sbran", "sbriciol", "scacci", "scad",
    "scagli", "scal", "scalc", "scald", "scalp", "scalpit", "scalz", "scans", "scarabocchi", "scaric", "scaten",
    "scav", "scelg", "schiacci", "schiar", "schier", "schiv", "scintill", "sciup", "scivol", "scocci",
    "scompai", "scompigli", "scomunic", "sconfin", "sconsigli", "scont", "scontr", "scoppi", "scopr",
    "scoraggi", "scorrazz", "scov", "scricchiol", "scriv", "scroll", "scrut", "scus", "sdegn", "sdrai", "seduc",
    "seg", "segn", "segnal", "segu", "seguit", "sembr", "semin", "separ", "serr", "setacci", "sfald", "sfam",
    "sfasci", "sferr", "sfid", "sfigur", "sfil", "sfog", "sfoggi", "sfogli", "sfrecci", "sfregi", "sfum",
    "sgam", "sgomber", "sgozz", "sgretol", "sgrid", "sguazz", "sied", "simul", "situ", "slanci", "sleg",
    "sloggi", "smont", "snod", "sobbalz", "sofferm", "soffi", "soffoc", "soggiog", "sogn", "solc", "sollecit",
    "solletic", "sollev", "somigli", "sopport", "sopravviv", "sorg", "sorpass", "sorrid", "sorvegli", "sorvol",
    "sospir", "sostanzi", "sotterr", "sottovalut", "spacci", "spalm", "spar", "sparpagli", "spazz", "specul",
    "sper", "spettegol", "spezz", "spian", "spiant", "spiazz", "spicci", "spieg", "spir", "spogli", "spos",
    "sprec", "spruzz", "sput", "squagli", "sradic", "srotol", "stagli", "stanzi", "starnazz", "starnut",
    "sternut", "stil", "stim", "stimol", "stir", "stracci", "strangol", "strapacci", "strapazz", "strazi",
    "strepit", "stress", "strill", "strisci", "stritol", "strofin", "studi", "stuzzic", "sublim", "subordin",
    "succed", "sud", "suon", "super", "supplic", "support", "surriscald", "surrog", "suscit", "sussurr",
    "svalut", "svegli", "svel", "sven", "sventol", "svincol", "svuot", "tacci", "tagli", "tard", "tass",
    "telefon", "tem", "temper", "termin", "test", "tir", "titol", "toller", "tortur", "toss", "tost", "traduc",
    "traffic", "trafor", "tralasci", "tram", "tramut", "transit", "trapass", "trascin", "trascur", "trasfigur",
    "trasform", "trasmut", "traspir", "trasport", "travalic", "trem", "tremol", "tribut", "triplic", "tronc",
    "trov", "trucid", "turb", "uccid", "uguagli", "umili", "urin", "url", "us", "usurp", "vaccin", "vacill",
    "vagli", "valg", "valic", "valut", "vant", "var", "varc", "vari", "veget", "vegli", "veicol", "vendic",
    "vener", "vergogn", "viaggi", "viet", "vigil", "vincol", "vir", "visit", "vituper", "viv", "vogli", "volt",
    "vomit", "vot", "zoppic",
];

/// Third persons plural in -ino follow their singular; -ino is mostly a noun ending (telefonino), so only these verbs.
const PL3_INO: &[&str] = &[
    "partecip", "merit", "evit", "limit", "visit", "esit", "deposit", "occup", "preoccup", "medit", "agit",
    "imit",
];

/// What stands before an unstressed -olo, -ola (tavola, muscolo, gomitolo); not -zz, -nz, -s (gorgonzola, piazzola, casola).
const OLO: &[&str] = &[
    "ic", "ev", "nd", "cc", "ac", "uf", "ng", "gg", "tt", "it", "ab", "sc", "op", "av", "am", "mb", "nc", "at",
    "rc", "uc", "ib", "pp", "bb", "iv", "ff",
];

/// Words that end like an infinitive with a pronoun (vederci) and are none.
const NOT_CLITIC: &[&str] = &[
    "concerne", "discerne", "scerne", "cisterne", "autocisterne", "concerti", "sconcerti", "incerti", "asserti",
    "lamperti", "osservi", "zamperla",
];

/// Words in -óre without their e (maggior, signor); names in -or (Connor, Victor) are not stressed there.
const APOCOPE_OR: &[&str] = &[
    "amor", "cuor", "fior", "onor", "dolor", "color", "valor", "calor", "rumor", "favor", "sapor", "odor",
    "umor", "timor", "terror", "error", "motor", "autor", "tenor", "dottor", "signor", "ancor", "allor",
    "maggior", "miglior", "peggior", "ascensor", "professor", "senator", "direttor", "fattor", "splendor",
    "vigor", "furor", "tremor", "pastor", "cantor", "attor", "lettor", "scrittor",
];

/// Stems of STEM_SDR and others whose stressed e / o is closed; the rest of STEM_SDR has an open one.
const STEM_CLOSED: &[&str] = &[
    "molteplic",
    "vendit", "crescit", "vergin", "disordin", "debit", "indebit", "addebit", "lecit", "illecit", "partecip",
    "zenzer", "ciondol", "porpor", "forfor", "cener", "vescov", "semin", "insemin", "ordin", "subordin",
    "contrordin", "giovin", "pentol", "prezzemol", "gondol", "tegol", "gocciol", "semol", "raperonzol",
    "giallognol", "pettegol", "corbezzol", "codol", "tomol", "boccol", "gironzol", "fronzol", "pegol",
    "dimentic", "vendic", "rivendic", "solletic", "mozzic",
];

/// Words in -ono that are not a third person plural.
const ONO_NOT: &[&str] = &[
    "abbandono", "perdono", "condono", "patrono", "colono", "ozono", "intono",
];

/// Stems of the closed class of verbs in stressed -ére (avere, vedere, tacere); all others are stressed on the stem (leggere).
const ERE_PIANE: &[&str] = &[
    "av", "sap", "pot", "dov", "vol", "ved", "sed", "ten", "val", "par", "cad", "god", "tem", "tac", "piac",
    "giac", "riman", "persuad", "dissuad", "dol", "sol", "cal", "suad",
];

/// How the stems of the other verbs in -ere end (leggere, mettere, prendere, nascere, vincere, correre, scrivere).
const ERE_STEMS: &[&str] = &[
    "gg", "tt", "nd", "ng", "nc", "sc", "gli", "gn", "mp", "lg", "rg", "rr", "rd", "ist", "ss", "cid", "lv",
    "scriv", "viv", "uov", "cev", "chied", "cred", "sied", "ced", "vid", "uoc", "ipet", "rt", "pi", "uot",
    "lud", "clud", "chiud", "rig", "im", "ig", "mpi", "sum", "rid", "rad", "rod", "vad", "torc", "cut", "lid",
    "prem", "ngu", "compet",
];

/// Stems in -id- stressed on the i (uccide, divide, omicida, fida); the adjectives are not (rapido, timida).
const IDO_PIANE: &[&str] = &[
    "uccid", "decid", "incid", "icid", "divid", "rrid", "derid", "assid", "collid", "fid", "guid", "grid",
    "annid", "corrid", "eclid", "euclid",
];

/// Ends of stems in -in- stressed before the i (termine, pagina, elimina); -ino is a suffix otherwise (bambino, cucina).
const IN_SDR: &[&str] = &[
    "culmin", "contamin", "disamin", "germin", "macin", "stamin", "vimin", "termin", "nomin", "domin", "esamin",
    "semin", "elimin", "illumin", "crimin", "femmin", "disordin", "subordin", "coordin", "margin", "origin",
    "vertigin", "caligin", "immagin", "pagin", "macchin", "pettin", "fulmin", "uomin", "frassin", "platin",
    "glutin", "turbin", "fascin", "sanguin", "tudin", "vergin", "argin", "contrordin", "indagin", "voragin",
    "compagin", "cartilagin", "propagin", "incardin", "scardin", "centellin",
];

/// Words in stressed -ìa outside the suffixes of STRESSED_IA; the plural in -ìe follows.
const IA_WORDS: &[&str] = &[
    "teoria", "farmacia", "poesia", "strategia", "agenzia", "lucia",
    "epidemia", "anestesia", "fattoria", "ironia", "pedagogia", "demagogia", "miopia", "omelia", "imprenditoria", "friggitoria", "teogonia", "caloria", "allegoria", "elegia", "baronia", "sagrestia", "vossignoria", "messia", "leucemia", "anemia",
    "eutanasia", "neuropsichiatria", "autoironia", "invia", "avvia", "devia", "rinvia", "travia", "mania",
    "fantasia", "pazzia", "follia", "bugia", "signoria", "maestria", "sartoria", "avaria", "bulgaria",
    "editoria", "euforia", "armonia", "agonia", "tirannia", "malinconia", "albania", "scrivania", "pulizia",
    "diplomazia", "abbazia", "supremazia", "profezia", "amnesia", "afasia", "frenesia", "borghesia",
    "schizofrenia", "psichiatria", "alchimia", "aritmia", "didascalia", "turchia", "microspia", "foschia",
    "malia", "cortesia", "gelosia", "ipocrisia", "autopsia", "eresia", "dinastia", "carestia", "amnistia",
    "garantia", "ferrovia", "crocevia", "suvvia", "arpia", "enciclopedia",
];

/// Words in -eria that are not the suffix -erìa.
const IA_SDR: &[&str] = &[
    "maceria", "valeria", 
    "miseria", "arteria", "liberia", "siberia", "materia",
];

/// Words in stressed -ìo.
const IO_WORDS: &[&str] = &[
    "mormorio", "brusio", "fruscio", "luccichio", "formicolio", "ronzio", "leggio", "pendio", "oblio", "rinvio",
    "invio", "avvio", "calpestio", "tintinnio", "scintillio", "cigolio", "restio", "natio", "stantio", "iddio",
    "riavvio",
];
/// Words that look like they take an antepenultimate ending but are paroxytone.
const PIANE: &[&str] = &["ungheresi", "regimi", "pagani", "mantovano", "mantovani", "enea", "portali", "averi", "metterei",
    "monastero", "anteprima", "spostato",
    "amico", "amica", "amici", "amiche", "nemico", "nemica", "nemici", "nemiche", "antico", "antica", "antichi",
    "antiche", "fico", "fichi", "pudico", "mendico", "lombrico", "formica", "formiche", "vescica", "ortica",
    "fatica", "fatiche", "lettica", "ciascuno", "avere", "dopodomani", "veloce", "veloci", "edifici",
    "uffici", "sacrifici", "artifici", "orifici", "catene", "concerti", "sincere", "auguri", "guinea",
    "universi", "turbina", "vagina", "georgina", "consola", "consolo", "indiano", "alici", "direttrici",
    "stamani", "stamane", "indomani", "immane", "immani", "coreano", "sudcoreano", "nordcoreano", "selvaggina",
    "messaggini", "formaggini", "vagine", "birrifici", "panifici", "caseifici", "pastifici", "fascine",
    "fascina", "macchini", "fenici", "cementifici", "oleifici", "mobilifici", "cotonifici", "calzaturifici",
    "lanifici", "offici", "pernici", "disdici", "disdico", "contraddico", "contraddici", "intrico",
    "trombamico", "trombamica", "scopamico", "neuropeptide", "neuropeptidi", "movida", "patemi", "patema",
    "perineo", "peritoneo",
];

pub struct Italian {
    lex: Option<Lexicon>,
    suffix: HashMap<String, u8, Seed>,
    open: HashMap<String, f32, Seed>,
    /// word -> stress, open: `PRINTED_TSV`
    printed: HashMap<&'static str, (Option<usize>, bool), Seed>,
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'à' | 'è' | 'é' | 'ì' | 'ò' | 'ó' | 'ù' | 'í' | 'ú')
}
fn base(c: char) -> char {
    match c {
        'à' => 'a',
        'è' | 'é' => 'e',
        'ì' | 'í' => 'i',
        'ò' | 'ó' => 'o',
        'ù' | 'ú' => 'u',
        _ => c,
    }
}
fn accented(c: char) -> bool {
    matches!(c, 'à' | 'è' | 'é' | 'ì' | 'ò' | 'ó' | 'ù' | 'í' | 'ú')
}

impl Italian {
    pub fn load(lex: Option<&Path>) -> Self {
        let mut suffix = HashMap::default();
        for line in SUFFIX_TSV.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() >= 2 {
                if let Ok(st) = f[1].parse() {
                    suffix.insert(f[0].to_string(), st);
                }
            }
        }
        let mut printed = HashMap::default();
        for line in PRINTED_TSV.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() == 3 {
                printed.insert(f[0], (f[1].parse().ok(), f[2] == "o"));
            }
        }
        let mut open = HashMap::default();
        for line in OPEN_TSV.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() >= 2 {
                if let Ok(p) = f[1].parse() {
                    open.insert(f[0].to_string(), p);
                }
            }
        }
        Italian { lex: lex.and_then(|p| Lexicon::open(p).ok()), suffix, open, printed }
    }

    pub fn word(&self, w: &str) -> String {
        let lw: String = w.to_lowercase().chars().filter(|c| crate::chars::letter(*c)).collect();
        if lw.is_empty() {
            return String::new();
        }
        // ventitre, centotre, typed without the accent
        if let Some(h) = lw.strip_suffix("tre").filter(|h| h.ends_with("cento") || matches!(*h, "venti" | "trenta" | "quaranta" | "cinquanta" | "sessanta" | "settanta" | "ottanta" | "novanta")) {
            return self.word(&format!("{h}tré"));
        }
        if !w.contains('\'') {
            if let Some(p) = paired!(&lw, &'static str, LOAN, LOAN_DEV, LOAN_OWN) {
                return p.to_string();
            }
            if let Ok(k) = FIXED.binary_search_by(|(k, _)| (*k).cmp(lw.as_str())) {
                let p = FIXED[k].1;
                return if UNSTRESSED.contains(&lw.as_str()) { p.replace('ˈ', "") } else { p.to_string() };
            }
        }
        // polysyllabic articles and articulated prepositions (della, alla, una) take the ordinary primary mark, as
        // Wiktionary's IPA writes them (/ˈdal.la/, /ˈu.na/); only the monosyllabic clitics in UNSTRESSED are bare
        let level = if UNSTRESSED.contains(&lw.as_str()) { 0 } else { 2 };
        // l'uomo, dell'anno: apostrophe-joined words come in as one token
        if let Some((a, b)) = w.split_once('\'') {
            if !a.is_empty() && !b.is_empty() {
                let al = a.to_lowercase();
                let right = self.word(b);
                if !al.chars().any(is_v) {
                    // c'era, c'è, sc'è: the elided ce/ci/sce keeps its soft consonant
                    let front = b.chars().next().is_some_and(|ch| matches!(base(ch.to_lowercase().next().unwrap_or(ch)), 'e' | 'i'));
                    let left = match (al.as_str(), front) {
                        ("c", true) => "ʧ",
                        ("c", false) => "k",
                        ("g", true) => "ʤ",
                        ("g", false) => "ɡ",
                        ("sc", true) => "ʃ",
                        ("sc", false) => "sk",
                        ("gl", _) => "ʎ",
                        ("gn", _) => "ɲ",
                        ("z", _) => "ʦ",
                        ("ch", _) => "k",
                        ("gh", _) => "ɡ",
                        ("qu", _) => "kw",
                        _ => al.as_str(),
                    };
                    // c'è, v'è: the verb keeps its stress even though è alone is a clitic
                    let right = if b.to_lowercase() == "è" { "ˈɛ".to_string() } else { right };
                    return format!("{left}{right}");
                }
                let mut left = self.realize(&al, 0);
                let bl = b.to_lowercase();
                // cos'hai, com'è, dov'è: the verb is stressed; cosa's s is intervocalic (kozˈai)
                let right = if UNSTRESSED.contains(&bl.as_str()) { self.realize(&bl, 2) } else { right };
                if left.ends_with('s') && bl.chars().next().is_some_and(|ch| is_v(ch) || ch == 'h') {
                    left.pop();
                    left.push('z');
                }
                return format!("{left}{right}");
            }
        }
        // biologia, geografia, anatomia: the learned (mostly Greek) suffixes in -ìa / -ìe are stressed on the i, and after
        // g/c that i is a vowel, not a spelling of ʤ/ʧ (bioloʤˈia, not bjolˈɔʤa). A lexicon entry still wins.
        if self.lex.as_ref().is_none_or(|l| !l.contains(&lw)) {
            if let Some(stem) = lw.strip_suffix("ia").or_else(|| lw.strip_suffix("ie")) {
                if stem.chars().filter(|&c| is_v(c)).count() >= 2 && STRESSED_IA.iter().any(|s| stem.ends_with(s)) {
                    let last = if lw.ends_with('a') { 'a' } else { 'e' };
                    return self.realize(&format!("{stem}ì{last}"), level);
                }
            }
        }
        self.realize(&lw, level)
    }

    /// (stress index from the end, open vowel, voiced z) from the lexicon.
    fn lex_info(&self, lw: &str) -> (Option<u8>, Option<bool>, Option<bool>) {
        let Some(l) = &self.lex else { return (None, None, None) };
        // proper nouns are capitalized in the lexicon (Roma, Europa)
        let cap: String = lw.chars().next().map(|c| c.to_uppercase().chain(lw.chars().skip(1)).collect()).unwrap_or_default();
        let parse = |v: &str| -> (Option<u8>, Option<bool>, Option<bool>) {
            let mut it = v.split('|');
            let st = it.next().and_then(|s| s.parse().ok());
            let op = match it.next() {
                Some("o") => Some(true),
                Some("c") => Some(false),
                _ => None,
            };
            let z = match it.next() {
                Some("v") => Some(true),
                Some("u") => Some(false),
                _ => None,
            };
            (st, op, z)
        };
        let cs: Vec<char> = crate::chars::vec(&lw);
        let n = cs.len();
        // giocano, pensano: a 3pl verb has the vowel quality of its 3sg (gioca), not its stress
        let sg3 = |op: Option<bool>| -> Option<bool> {
            if op.is_some() || n < 5 {
                return op;
            }
            let s3: String = cs[..n - 3].iter().collect();
            let sg = if lw.ends_with("ano") { Some(format!("{s3}a")) } else if lw.ends_with("ono") { Some(format!("{s3}e")) } else { None };
            sg.and_then(|k| l.get(&k).or_else(|| l.get(&format!("{s3}o")))).and_then(|v| parse(&v).1)
        };
        if let Some(v) = l.get(lw).or_else(|| l.get(&cap)) {
            let (st, op, z) = parse(&v);
            return (st, sg3(op), z);
        }
        let (mut op, mut z) = (None, None);
        // an inflected form that Wiktionary lacks takes stress and vowel quality from the
        // form it has: dollari -> dollaro, felici -> felice, fattorie -> fattoria, ricorda -> ricordo
        if n >= 3 {
            let stem: String = cs[..n - 1].iter().collect();
            let alts: &[char] = match cs[n - 1] {
                'i' if n >= 4 => &['o', 'e', 'a'],
                'e' if n >= 4 => &['a', 'o'],
                'e' => &['a'],
                'a' if n >= 4 => &['o', 'e'],
                'o' if n >= 4 => &['a'],
                _ => &[],
            };
            for &a in alts {
                if let Some(v) = l.get(&format!("{stem}{a}")) {
                    let (st2, op2, z2) = parse(&v);
                    op = op.or(op2);
                    z = z.or(z2);
                    // the stressed vowel must not be the one that changed
                    if let Some(s) = st2.filter(|&s| s >= 1) {
                        return (Some(s), op, z);
                    }
                }
            }
            return (None, sg3(op), z);
        }
        (None, op, z)
    }

    /// smettila, parlatemi, vederlo: a verb form with an enclitic pronoun keeps its own stress.
    fn enclitic(&self, c: &[char], lw: &str, vp: &[usize]) -> Option<(usize, String)> {
        let l = self.lex.as_ref()?;
        if vp.len() < 3 {
            return None;
        }
        // dammelo, fallo, dicci, vattene: a monosyllabic imperative doubles the clitic's consonant
        for pre in ["da", "fa", "di", "va", "sta"] {
            let k = pre.len();
            if lw.starts_with(pre) && c.len() > k + 2 && c[k] == c[k + 1] && !is_v(c[k]) {
                let tail: String = c[k + 2..].iter().collect();
                let with: String = c[k + 1..].iter().collect();
                if ENCLITIC.contains(&tail.as_str()) || ENCLITIC.contains(&with.as_str()) {
                    return Some((vp[0], lw.to_string()));
                }
            }
        }
        let known = l.contains(lw);
        for cl in ENCLITIC {
            let Some(base) = lw.strip_suffix(cl) else { continue };
            let bc: Vec<char> = crate::chars::vec(&base);
            // gerunds, plural imperatives and infinitives are unmistakable; a 2sg imperative
            // plus -le/-ne is only read into a word Wiktionary doesn't know (generale, animale
            // are not genera+le, anima+le), mi/lo/la/ci/gli also into known ones (scusami),
            // and ti/si/vi never (amavi, finiti)
            let unambiguous = base.ends_with('r') || ["ndo", "ate", "ete", "ite"].iter().any(|e| base.ends_with(e));
            let safe_clitic = matches!(*cl, "mi" | "lo" | "la" | "ci" | "gli");
            if !unambiguous && ((known && !safe_clitic) || matches!(*cl, "ti" | "si" | "vi")) {
                continue;
            }
            if bc.len() < 3 {
                continue;
            }
            let bvp: Vec<usize> = (0..bc.len()).filter(|&i| is_v(bc[i])).collect();
            if bvp.len() < 2 {
                continue;
            }
            // infinitives drop the e (far-lo, veder-lo); imperatives and gerunds are verb forms
            // only if their infinitive exists (guarda -> guardare, but settima-ne is not one)
            let key = if base.ends_with('r') { format!("{base}e") } else { base.to_string() };
            if base.ends_with('r') {
                if !l.contains(&key) {
                    continue;
                }
            } else {
                let inf = |suf: &str, ends: &[&str]| -> Vec<String> {
                    base.strip_suffix(suf).map_or(vec![], |st| ends.iter().map(|e| format!("{st}{e}")).collect())
                };
                let mut cands = vec![];
                cands.extend(inf("ando", &["are"]));
                cands.extend(inf("endo", &["ere", "ire"]));
                cands.extend(inf("ate", &["are"]));
                cands.extend(inf("ete", &["ere"]));
                cands.extend(inf("ite", &["ire"]));
                cands.extend(inf("iamo", &["are", "ere", "ire"]));
                cands.extend(inf("isci", &["ire"]));
                cands.extend(inf("a", &["are"]));
                cands.extend(inf("i", &["ere", "ire"]));
                if !cands.iter().any(|i| l.contains(i)) {
                    continue;
                }
            }
            let kc: Vec<char> = crate::chars::vec(&key);
            let kvp: Vec<usize> = (0..kc.len()).filter(|&i| is_v(kc[i])).collect();
            let (st, _, _) = if l.contains(&key) { self.lex_info(&key) } else { (None, None, None) };
            let p = match st {
                Some(s) if (s as usize) < kvp.len() => kvp[kvp.len() - 1 - s as usize],
                _ => {
                    if base.ends_with('r') {
                        // -are/-ire infinitives stress the vowel before the r (parlar-lo, finir-la);
                        // an -ere infinitive of unknown stress (scriver-ci, annetter-si) is
                        // stressed the way the rules stress the infinitive itself
                        if base.ends_with("er") {
                            let (kst, kop, _) = self.lex_info(&key);
                            let kp = self.stress_pos(&kc, &key, &kvp, kst, kop == Some(false));
                            if kp >= bc.len() {
                                continue;
                            }
                            kp
                        } else {
                            *bvp.last().unwrap()
                        }
                    } else {
                        let syl: Vec<usize> = bvp.iter().copied().filter(|&p| syllabic(&bc, p)).collect();
                        if syl.len() >= 2 { syl[syl.len() - 2] } else { continue }
                    }
                }
            };
            if p < bc.len() && c.get(p) == bc.get(p) {
                return Some((p, base.to_string()));
            }
        }
        None
    }

    /// Index (into `c`) of the stressed vowel letter.
    fn stress_pos(&self, c: &[char], lw: &str, vp: &[usize], lex_st: Option<u8>, lex_closed: bool) -> usize {
        let nv = vp.len();
        if let Some(&p) = vp.iter().rev().find(|&&p| accented(c[p])) {
            return p;
        }
        if nv == 1 {
            return vp[0];
        }
        // suo, tuo, due: the u is the stressed nucleus, not a glide (unlike buono, può)
        if U_NUCLEUS.contains(&lw) {
            return vp[0];
        }
        if let Some(st) = lex_st {
            if (st as usize) < nv {
                return vp[nv - 1 - st as usize];
            }
        }
        // perdonagliela, telefonaglielo, rieccoglielo, proporglielo: the stress of perdona, telefona, riecco, proporre
        // (Petrocchi: Perdónagliela, Ripòrtagliele, pàrlagliene)
        if let Some(verb) = before_glielo(lw) {
            let (vc, _, at) = self.alone(&verb);
            if at < c.len() && c[at] == vc[at] {
                return at;
            }
        }
        if let Some((p, _)) = self.enclitic(c, lw, vp) {
            return p;
        }
        let n = c.len();
        let syl: Vec<usize> = vp.iter().copied().filter(|&p| syllabic(c, p)).collect();
        // the singular imperative of -ere too, with te or ti: mettitela, prenditelo, toglitele (apritela is the plural of -ire)
        const ERE: &[&str] = &["mett", "prend", "tien", "togl", "ved", "god", "legg", "scriv", "chiud", "chied", "romp"];
        if syl.len() > 3 && ["itela", "itele", "itelo", "iteli", "itene"].iter().any(|e| lw.strip_suffix(e).is_some_and(|s| ends(s, ERE))) {
            return syl[syl.len() - 4];
        }
        if let Some(verb) = gli_verb(lw) {
            return vp.iter().rev().copied().find(|&p| p + 3 < verb.chars().count()).unwrap_or(vp[0]);
        }
        // the plural imperative keeps its stress before a pronoun: mettetela, lasciatele, apritela as mettetelo (not the nouns ragnatela, curatela)
        if syl.len() > 3 && !ends(lw, &["taglialatela", "ragnatela", "ragnatele", "curatela", "curatele", "mezzatela", "mezzetele"]) && ["atela", "atele", "etela", "etele", "itela", "itele", "etetelo", "eteteli", "etetene"].iter().any(|e| lw.ends_with(e)) {
            return syl[syl.len() - 3];
        }
        if listed!(lw, PIANE, PIANE_OWN) {
            return if syl.len() >= 2 { syl[syl.len() - 2] } else { vp[nv - 1] };
        }
        if let Some(p) = self.by_word(c, lw, &syl) {
            return p;
        }
        if nv >= 3 && listed!(lw, SDRUCCIOLE_WORDS, SDRUCCIOLE_WORDS_OWN) {
            return if syl.len() >= 3 { syl[syl.len() - 3] } else { vp[nv - 3] };
        }
        if nv >= 3 && endings!(lw, SDRUCCIOLE).any(|e| lw.len() > e.len() + 1) {
            return if syl.len() >= 3 { syl[syl.len() - 3] } else { vp[nv - 3] };
        }
        if let Some(p) = self.verb_3pl(c, lw, vp) {
            return p;
        }
        if let Some(p) = self.by_ending(c, lw, &syl) {
            return p;
        }
        // pizzeria, birrerie, pasticceria: the productive -eria suffix is stressed on its i;
        // the few -eria words stressed on the e (serie, materie) are in the lexicon
        if nv >= 4 && (lw.ends_with("eria") || lw.ends_with("erie")) && self.lex.as_ref().is_none_or(|l| !l.contains(lw)) {
            return vp[nv - 2];
        }
        // attacca, capisci, tempesta: a closed last but one syllable is stressed (Fornaciari, part 1, chapter 8; the exceptions
        // Taranto, polizza are listed)
        if let Some(&p) = syl.iter().rev().nth(1).filter(|&&p| is_v(c[n - 1]) && closed_syllable(c, p)) {
            return p;
        }
        // andar, signor, nessun, ragion, voler: the last vowel has dropped, the stress stays
        if !is_v(c[n - 1]) {
            if ["radar", "sponsor", "monitor", "kashmir", "vladimir"].contains(&lw) {
                return syl[0];
            }
            if ["edgar", "nascar", "nectar", "hangar", "ines"].contains(&lw) {
                return syl[0];
            }
            if ["nordest", "sudest", "april"].contains(&lw) {
                return vp[nv - 1];
            }
            let or = APOCOPE_OR.iter().any(|e| lw == *e || (e.len() > 3 && lw.ends_with(e)));
            if or || ends(lw, &["ar", "ir", "cun", "sun", "gion", "zion"]) || lw.strip_suffix("er").is_some_and(ere_piana) {
                return vp[nv - 1];
            }
        }
        if let Some(st) = self.printed.get(lw).and_then(|x| x.0).filter(|&st| st < nv) {
            return vp[nv - 1 - st];
        }
        for k in (2..=9.min(n - 1)).rev() {
            let start = lw.char_indices().nth(n - k).map_or(0, |(b, _)| b);
            if let Some(&st) = self.suffix.get(&lw[start..]) {
                if (st as usize) < nv {
                    let p = vp[nv - 1 - st as usize];
                    // ending statistics come from open-vowel words; a word known to have
                    // no open vowel can't be stressed on an e/o there by that evidence
                    if st >= 2 && lex_closed && matches!(c[p], 'e' | 'o') {
                        break;
                    }
                    // a glide can't carry the stress (pieno, fieno: -eno counts letters)
                    if !syllabic(c, p) {
                        break;
                    }
                    return p;
                }
            }
        }
        // default: penultimate syllabic vowel (skip glide / silent letters)
        if syl.len() >= 2 {
            syl[syl.len() - 2]
        } else {
            *syl.last().unwrap_or(&vp[nv - 1])
        }
    }

    /// Stressed letter of the words whose stress follows from a small class: the listed stems, -ìa / -ìo / -ìaco, a verb with an
    /// enclitic pronoun. `syl` holds the syllabic vowels. Classes after R. Fornaciari, Grammatica italiana dell'uso moderno
    /// (1882), which prints the accent of every example, and C. Trabalza, Dal dialetto alla lingua (1917).
    fn by_word(&self, c: &[char], lw: &str, syl: &[usize]) -> Option<usize> {
        let n = c.len();
        let pen = *syl.iter().rev().nth(1).or(syl.last())?;
        let ant = syl.iter().rev().nth(2).copied();
        let nv = c.iter().filter(|&&x| is_v(x)).count();
        // direttrici, attrici; conduce, produci (not elettrici, psichiatrici)
        if (ends(lw, &["atrici", "itrici", "utrici", "otrici", "attrici", "ittrici", "uttrici", "ottrici"]) && !ends(lw, &["chiatrici", "pediatrici", "geriatrici", "toiatrici", "foniatrici"]))
            || (ends(lw, &["duca", "duce", "duci", "duco"]) && !["educa", "educo", "reduci"].contains(&lw.strip_prefix("ri").unwrap_or(lw)))
        {
            return Some(pen);
        }
        // doveri, pareri, piaceri: the nouns from the verbs in -ére (not teneri)
        if noun_of_ere(lw) {
            return Some(pen);
        }
        if lw.strip_prefix("ecco").is_some_and(|cl| ENCLITIC.contains(&cl)) {
            return Some(0);
        }
        if let Some(stem) = lw.strip_suffix(['a', 'e', 'i', 'o']) {
            let stem = stem.strip_suffix('h').unwrap_or(stem);
            if listed!(stem, STEM_PIANE, STEM_PIANE_OWN) {
                return Some(pen);
            }
            if ant.is_some() && endings!(stem, STEM_SDR, STEM_SDR_DEV, STEM_SDR_OWN).any(|e| e == stem || e.len() > 4 && !stem.ends_with("vangel")) {
                return ant;
            }
            // considerano, generino: the vowel of considera, genera
            if let Some(verb) = lw.strip_suffix("ano").or_else(|| lw.strip_suffix("ino")).filter(|_| syl.len() > 3) {
                if VERB_SDR.iter().chain(VERB_SDR_DEV).any(|e| verb.ends_with(e)) || ["educ", "rieduc"].contains(&verb.strip_suffix('h').unwrap_or(verb)) {
                    return syl.iter().rev().nth(3).copied();
                }
            }
        }
        if let Some(stem) = lw.strip_suffix(['a', 'e']) {
            let sg = format!("{stem}a");
            if IA_SDR.contains(&sg.as_str()) || IA_SDR_DEV.contains(&sg.as_str()) {
                return Some(pen);
            }
            if listed!(&sg, IA_WORDS, IA_WORDS_DEV) {
                return Some(n - 2);
            }
        }
        // pia, trio, prua, scia: the only full vowel is the last, the i / u before it is stressed (not in qua, chi-, gli-, nor in più, può
        // typed without their accent)
        if syl == [n - 1] && nv == 2 && !["piu", "puo"].contains(&lw) && matches!(c[n - 2], 'i' | 'u') && !ends(lw, &["glia", "glie", "glio"]) {
            if n == 2 || !matches!(c[n - 3], 'c' | 'g' | 'q' | 'h') || lw.starts_with("sci") {
                return Some(n - 2);
            }
        }
        // colui, costui, altrui, casomai: the last but one letter is stressed
        if matches!(lw, "colui" | "costui" | "altrui" | "casomai") {
            return Some(n - 2);
        }
        // Uruguay, Paraguay
        if lw.ends_with("guay") {
            return Some(n - 2);
        }
        // zii, addii; buio, alleluia (not reliquia); ambedue, trentadue
        if n > 3 && lw.ends_with("ii") && !is_v(c[n - 3]) {
            return Some(n - 2);
        }
        if n > 3 && ends(lw, &["uia", "uio", "uie"]) && c[n - 4] != 'q' {
            return Some(n - 3);
        }
        if lw.ends_with("due") || IO_WORDS.contains(&lw) {
            return Some(n - 2);
        }
        // maniaco, cardiaca, austriache
        if nv >= 4 && !lw.starts_with("ubriac") {
            for e in ["iaco", "iaca", "iaci", "iache"] {
                if lw.strip_suffix(e).is_some_and(|s| !s.ends_with(['c', 'g'])) {
                    return Some(n - e.len());
                }
            }
        }
        for cl in ENCLITIC {
            let Some(verb) = lw.strip_suffix(cl) else { continue };
            let k = verb.chars().count();
            // andiamocene; andandosene, dicendolo; aiutatemi, prendetevi
            if ant.is_some() && verb.ends_with("iamo") {
                return Some(k - 3);
            }
            if nv >= 3 && n > 5 && (!ends(lw, &["tela", "tele"]) || ends(lw, &["etetela", "etetele"])) {
                if ends(verb, &["ando", "endo"]) {
                    return Some(k - 4);
                }
                if ends(verb, &["ate", "ete", "ite"]) {
                    return Some(k - 3);
                }
            }
            // andarsene, portarglielo, dormirsela
            if cl.len() > 3 && ends(verb, &["ar", "ir"]) {
                return Some(k - 2);
            }
            // vederlo, averne; prenderlo, esserci, mettertelo
            if let Some(stem) = verb.strip_suffix("er").filter(|s| s.chars().any(is_v) && !NOT_CLITIC.contains(&lw)) {
                if ere_piana(stem) {
                    return Some(k - 2);
                }
                if ends(stem, ERE_STEMS) {
                    if let Some(&p) = syl.iter().rev().find(|&&p| p + 2 < k) {
                        return Some(p);
                    }
                }
            }
        }
        // dammelo, fattela, vattene, diglielo
        for pre in ["da", "fa", "di", "va", "sta", "rida", "rifa", "ridi", "riva", "rista"] {
            let Some(rest) = lw.strip_prefix(pre) else { continue };
            let two = |s: &str| ENCLITIC.contains(&s) && s.len() > 3;
            let mut r = rest.chars();
            if two(rest) || (r.next() == r.next() && two(&rest[rest.chars().next().map_or(0, char::len_utf8)..])) {
                return Some(pre.len() - 1);
            }
        }
        if ["zaino", "zaini", "daino", "daini", "daina", "traino", "traini", "traina", "trainano"].contains(&lw) {
            return c.iter().position(|&x| x == 'a');
        }
        // periodo, miope, etiope, triade: the i before a vowel is stressed
        if ["periodo", "periodi", "miope", "miopi", "etiope", "etiopi", "triade", "triadi", "miriade", "miriadi"].contains(&lw)
            || ["inviano", "avviano", "deviano", "rinviano", "traviano", "sciano", "spiano"].contains(&lw)
        {
            return Some(n - 4);
        }
        // circuito, gratuito, fortuito, fluido
        if ends(lw, &["circuito", "circuiti", "gratuito", "gratuita", "gratuiti", "gratuite", "fortuito", "fortuita", "fortuiti", "fortuite",
            "fluido", "fluida", "fluidi", "fluide", "druido", "druidi"])
        {
            return Some(n - 4);
        }
        // consigliere, bersagliere (not togliere, scegliere, svegliere)
        if lw.ends_with("gliere") && !ends(lw, &["ogliere", "scegliere", "svegliere"]) {
            return Some(pen);
        }
        None
    }

    /// Stressed letter from the ending. Same sources as `by_word`.
    fn by_ending(&self, c: &[char], lw: &str, syl: &[usize]) -> Option<usize> {
        let pen = *syl.iter().rev().nth(1)?;
        let ant = syl.iter().rev().nth(2).copied();
        if let Some(ant) = ant {
            if ends(lw, &["iscono", "iscano"]) {
                return Some(ant);
            }
            let root = lw.strip_suffix("ano").unwrap_or("");
            // causano, restaurano, applaudano
            let after_au = root.trim_end_matches(|x: char| !matches!(x, 'a' | 'e' | 'i' | 'o' | 'u'));
            let after_au = after_au.len() < root.len() && after_au.ends_with("au");
            if listed!(lw, PL3_NOT) {
                return Some(pen);
            }
            // partecipino, funzionino, colleghino, organizzino
            if let Some(root) = lw.strip_suffix("ino") {
                if PL3_INO.contains(&root) || ends(root, &["ion", "legh", "regh", "agh"]) || (root.ends_with("izz") && syl.len() > 3) {
                    return Some(self.singular(c, lw, 'a').unwrap_or(ant));
                }
            }
            if listed!(lw, PL3_WORDS, PL3_WORDS_OWN) || listed!(root, PL3_ARE) {
                return Some(self.singular(c, lw, 'a').unwrap_or(ant));
            }
            if endings!(lw, PL3_ENDS).next().is_some() || after_au {
                return Some(self.singular(c, lw, 'a').unwrap_or(ant));
            }
            // prendono, piacciono, scompaiono, vogliono (not ragiono, suono, abbandono)
            if ONO_NOT.contains(&lw) {
                return Some(pen);
            }
            let noun = lw.ends_with("uono") && !lw.ends_with("eguono")
                || (lw.ends_with("iono") && !ends(lw, &["cciono", "gliono", "aiono", "oiono", "uciono", "iaciono"]));
            if lw.ends_with("ono") && !noun {
                return Some(self.singular(c, lw, 'e').unwrap_or(ant));
            }
            if endings!(lw, SDR_ENDS).next().is_some() {
                return Some(ant);
            }
        }
        if ends(lw, PIANE_ENDS) || lw.ends_with("iano") {
            return Some(pen);
        }
        let ant = ant?;
        // omogeneo, arboreo, marmorea, venerea, etereo (not corteo, europeo)
        if ends(lw, &["geneo", "genea", "genee", "genei"]) || lw.strip_suffix(['a', 'e', 'i', 'o']).is_some_and(|s| ends(s, &["arbore", "marmore", "sculture", "scultore", "stentore", "venere", "etere", "ciner", "purpure", "funere", "corpore", "idone", "momentane", "bore"]) && s.ends_with('e') && lw != "eteree" && !(lw.ends_with("eterei") && lw != "eterei")) && lw != "cerei" {
            return Some(ant);
        }
        let stem = lw.strip_suffix(['a', 'e', 'i', 'o'])?;
        if stem.ends_with("in") {
            let sdr = ["ordin", "asin", "inguin"].contains(&stem) || (ends(stem, IN_SDR) && !stem.ends_with("cammin"));
            return Some(if sdr { ant } else { pen });
        }
        // angolo, tavola, muscoli, ciondolo (not parola, viola, spagnolo, controllo)
        if let Some(s) = stem.strip_suffix("ol") {
            if ends(s, OLO) {
                return Some(ant);
            }
        }
        if stem.ends_with("id") {
            return Some(if stem == "elid" || ends(stem, IDO_PIANE) { pen } else { ant });
        }
        if let Some(s) = lw.strip_suffix("ere") {
            let iere = lw.ends_with("iere") && !["empiere", "adempiere", "riempiere", "compiere"].contains(&lw);
            if !iere && ere_piana(s) {
                return Some(pen);
            }
            if !iere && ends(s, ERE_STEMS) {
                return Some(ant);
            }
        }
        None
    }

    /// causano, inaugurano: the stressed letter of the singular the third person plural is made from (causa, inaugura).
    fn singular(&self, c: &[char], lw: &str, last: char) -> Option<usize> {
        let root = &lw[..lw.len() - 3];
        // indichino, indica
        let root = if last == 'a' { root.strip_suffix('h').unwrap_or(root) } else { root };
        let sg = format!("{root}{last}");
        let sc: Vec<char> = crate::chars::vec(&sg);
        let vp: Vec<usize> = (0..sc.len()).filter(|&i| is_v(sc[i])).collect();
        let (st, op, _) = self.lex_info(&sg);
        Some(self.stress_pos(&sc, &sg, &vp, st, op == Some(false))).filter(|&p| p + 3 < c.len())
    }

    /// Third-person-plural present forms (ricordano, prendono, finiscono) are
    /// proparoxytone; recognise them by finding their infinitive in the lexicon.
    fn verb_3pl(&self, c: &[char], lw: &str, vp: &[usize]) -> Option<usize> {
        let l = self.lex.as_ref()?;
        if vp.len() < 3 {
            return None;
        }
        let infs: Vec<String> = if let Some(stem) = lw.strip_suffix("ano") {
            vec![format!("{stem}are")]
        } else if let Some(stem) = lw.strip_suffix("iscono") {
            vec![format!("{stem}ire")]
        } else if let Some(stem) = lw.strip_suffix("ono") {
            let mut v = vec![format!("{stem}ere"), format!("{stem}ire")];
            if let Some(s) = stem.strip_suffix("lg") {
                v.push(format!("{s}gliere"));
            }
            if let Some(s) = stem.strip_suffix("ng") {
                v.push(format!("{s}nere"));
            }
            v
        } else {
            return None;
        };
        if !infs.iter().any(|i| l.contains(i)) {
            return None;
        }
        // the plural keeps the stress of the singular (inaugura, inaugurano; desidera, desiderano)
        if !lw.ends_with("iscono") {
            let last = if lw.ends_with("ano") { 'a' } else { 'e' };
            if let Some(p) = self.singular(c, lw, last) {
                return Some(p);
            }
        }
        let syl: Vec<usize> = vp.iter().copied().filter(|&p| syllabic(c, p)).collect();
        if syl.len() >= 3 { Some(syl[syl.len() - 3]) } else { None }
    }

    /// The letters of a word, the lexicon's word on its vowel and the place of its stress, as it stands alone.
    fn alone(&self, w: &str) -> (Vec<char>, Option<bool>, usize) {
        let c: Vec<char> = w.chars().collect();
        let vp: Vec<usize> = (0..c.len()).filter(|&i| is_v(c[i])).collect();
        let (st, op, _) = self.lex_info(w);
        let at = self.stress_pos(&c, w, &vp, st, op == Some(false));
        (c, op, at)
    }

    /// The plural in -ette has the vowel of its -etta: barzellette, cavallette, fossette closed, infette open. Not the verbs (riflette), the numbers (ventisette)
    /// and the French words (toilette, open also in Petrocchi).
    fn as_etta(&self, c: &[char], sp: usize, tail: &str) -> Option<bool> {
        // Petrocchi: toilètte, tresètte, diciasètte; palette and musette have no accent with him, they are the plurals of paletta and musetta
        const NOT: &[&str] = &["flette", "tasette", "tisette", "tosette", "zasette", "ciassette", "ciasette", "tressette", "tresette", "toilette", "omelette", "tartiflette", "roulette", "raclette", "cyclette", "colette"];
        // French names and loans; no source beyond the French vowel
        const FRENCH: &[&str] = &["arlette", "ciclette", "croisette", "galette", "gillette", "josette", "lisette", "morissette", "noisette", "paillette", "paulette", "starlette"];
        if tail != "ette" || sp < 2 || !matches!(c[sp - 1], 'l' | 's' | 'f') || ends(&c.iter().collect::<String>(), NOT) || FRENCH.iter().any(|w| w.chars().eq(c.iter().copied())) {
            return None;
        }
        let mut one = c.to_vec();
        one[c.len() - 1] = 'a';
        Some(self.is_open(&one, sp, None))
    }

    fn is_open(&self, c: &[char], sp: usize, lex_op: Option<bool>) -> bool {
        match c[sp] {
            'è' | 'ò' => return true,
            'é' | 'ó' => return false,
            _ => {}
        }
        let lw: String = c.iter().collect();
        // hand-written word lists settle what Wiktionary leaves ambiguous
        if listed!(&lw, OPEN_WORDS, OPEN_WORDS_DEV, OPEN_WORDS_OWN) {
            return true;
        }
        if listed!(&lw, CLOSED_WORDS, CLOSED_WORDS_DEV, CLOSED_WORDS_OWN) {
            return false;
        }
        if let Some(o) = lex_op {
            return o;
        }
        let tail: String = c[sp..].iter().collect();
        // the plural imperative with a pronoun has the e of its ending: mettetela, chiedetemi
        if sp > 0 && tail.strip_prefix("ete").is_some_and(|r| ENCLITIC.contains(&r)) {
            return false;
        }
        // gliela, gliene as glielo
        if c[..sp].ends_with(&['g', 'l', 'i']) && matches!(tail.as_str(), "elo" | "ela" | "eli" | "ele" | "ene") {
            return false;
        }
        // toglilo, distogli, svegliala: the vowel of togliere, sveglia (Petrocchi: Tògli, Cògli, Accògli, Distògliere, Prosciògliere,
        // Scégliere, Svéglio, Invòglio); cogli alone is con gli
        let verb = gli_verb(&lw).filter(|v| sp + 1 < v.chars().count());
        if let Some(st) = verb.or(Some(lw.as_str()).filter(|w| *w != "cogli")).and_then(|v| v.strip_suffix("gli").or_else(|| v.strip_suffix("glie"))).filter(|st| GLIERE.contains(st)) {
            return st.ends_with('o');
        }
        if let Some(verb) = verb {
            return self.is_open(&verb.strip_suffix('e').unwrap_or(verb).chars().collect::<Vec<_>>(), sp, None);
        }
        // perdonagliela, prendigliele: the vowel of perdona, prendi
        if let Some(verb) = before_glielo(&lw) {
            if let Ok(k) = FIXED.binary_search_by(|(k, _)| (*k).cmp(verb.as_str())) {
                return FIXED[k].1.split('ˈ').nth(1).and_then(|r| r.chars().find(|x| "aeiouɛɔɪʊ".contains(*x))).is_some_and(|x| matches!(x, 'ɛ' | 'ɔ'));
            }
            let (vc, op, at) = self.alone(&verb);
            if at == sp {
                return self.is_open(&vc, sp, op);
            }
        }
        // posto, risposto, proposta, imposte, rispose, propose: the p-os- participle family is closed
        if sp >= 2 && c[sp - 1] == 'p' && matches!(tail.as_str(), "osto" | "osta" | "osti" | "oste" | "ose") {
            return false;
        }
        // petrolio, gasolio, rosolio
        if tail == "olio" {
            return true;
        }
        // fermano, controllano: the vowel of ferma, controlla
        if let Some(o) = by_stem(&lw).or_else(|| lw.strip_suffix("no").and_then(by_stem)).or_else(|| self.as_etta(c, sp, &tail)).or_else(|| self.printed.get(lw.as_str()).filter(|_| !crate::endings::off()).and_then(|x| x.1.then_some(true))).or_else(|| OPEN_LEFT.find(c, sp, base)) {
            return o;
        }
        // the stressed vowel sits inside a stem of fixed quality (gioc-ano, chied-erlo, scegli-erne)
        if let Some(st) = OPEN_STEMS.iter().find(|st| lw.starts_with(*st)) {
            if sp < st.chars().count() {
                return true;
            }
        }
        if let Some(st) = CLOSED_STEMS.iter().find(|st| lw.starts_with(*st)) {
            if sp < st.chars().count() {
                return false;
            }
        }
        // the uo diphthong is always open (buona, nuovo, scuola)
        if base(c[sp]) == 'o' && sp > 0 && c[sp - 1] == 'u' {
            return true;
        }
        if let Some(o) = quality_by_class(c, &lw, sp, &tail) {
            return o;
        }
        // indelebile, flebile
        if matches!(tail.as_str(), "ebile" | "ebili") {
            return true;
        }
        // passato remoto in -ette/-ettero (bevette, dovette, sedettero) and -ette nouns are closed
        if sp >= 2 && matches!(tail.as_str(), "ette" | "ettero") {
            return false;
        }
        // the -mento suffix has a closed e (allevamenti, movimento); vento/cento are too short to be it
        if sp >= 3 && c[sp - 1] == 'm' && matches!(tail.as_str(), "ento" | "enti") {
            return false;
        }
        // imperfect indicative of -ere verbs keeps a closed e (vedevano, credeva, dovevi)
        if sp > 0 && IMPERFECT.iter().any(|e| tail == *e) {
            return false;
        }
        // the adjective suffix -évole is closed (piacevole, favorevole, ragionevole); the plurals of benèvolo and
        // malèvolo (benevole, benevoli, malevole, malevoli) are not that suffix and keep the open ɛ
        if sp >= 2 && matches!(tail.as_str(), "evole" | "evoli") && !matches!(lw.as_str(), "benevole" | "benevoli" | "malevole" | "malevoli") {
            return false;
        }
        // the derivational -éggio/-éggia (-eggiare verbs and their nouns: parcheggio, festeggia, noleggio) is closed;
        // a bare stem before it keeps the open root vowel (sèggio, pèggio, règgia)
        if c[..sp].iter().any(|&x| is_v(x)) && matches!(tail.as_str(), "eggio" | "eggia" | "eggiano" | "eggino") {
            return false;
        }
        // stressed -iòlo/-iòla (fagiolo, figliola, boscaiolo, carriola, viola) is open, like -uòlo
        if sp >= 2 && c[sp - 1] == 'i' && matches!(tail.as_str(), "olo" | "ola" | "oli" | "ole") {
            return true;
        }
        let full = format!("{tail}#");
        if let Some(&p) = self.open.get(&full) {
            return p >= 0.5;
        }
        let tc: Vec<char> = crate::chars::vec(&tail);
        for k in (2..tc.len()).rev() {
            let key: String = tc[..k].iter().collect();
            if let Some(&p) = self.open.get(&key) {
                return p >= 0.5;
            }
        }
        let key = format!("{}*", base(c[sp]));
        self.open.get(&key).map_or(false, |&p| p >= 0.5)
    }

    fn realize(&self, lw: &str, level: u8) -> String {
        let c: Vec<char> = crate::chars::vec(&lw);
        let n = c.len();
        let vp: Vec<usize> = (0..n).filter(|&i| is_v(c[i])).collect();
        if vp.is_empty() {
            return spell(lw);
        }
        let (lex_st, lex_op, lex_z) = self.lex_info(lw);
        let sp = self.stress_pos(&c, lw, &vp, lex_st, lex_op == Some(false));
        // smettila, vedetelo: vowel quality comes from the verb, not from the clitic ending
        let (oc, oop) = match self.enclitic(&c, lw, &vp) {
            Some((_, b)) if lex_st.is_none() => (b.chars().collect::<Vec<char>>(), lex_op.or(self.lex_info(&b).1)),
            _ => (c.clone(), lex_op),
        };
        // a grave accent spells the open vowel even on an unstressed clitic (è, c'è, ciò)
        let open = matches!(c[sp], 'è' | 'ò')
            || (level > 0 && matches!(base(c[sp]), 'e' | 'o') && crate::endings::said(sp, self.is_open(&oc, sp, oop)));
        let at = |i: isize| -> char { if i < 0 || i as usize >= n { '#' } else { c[i as usize] } };
        let first_part = open_first_part(lw, sp);
        let mut out = String::with_capacity(n * 2);
        let mut i = 0usize;
        while i < n {
            let ch = c[i];
            let nx = at(i as isize + 1);
            let pv = at(i as isize - 1);
            let front = matches!(base(nx), 'e' | 'i');
            if is_v(ch) {
                let stressed = i == sp;
                if stressed && level > 0 {
                    out.push(if level == 2 { 'ˈ' } else { 'ˌ' });
                }
                let b = base(ch);
                match b {
                    'a' => out.push('a'),
                    'e' => out.push(if stressed && open || first_part == Some(i) { 'ɛ' } else { 'e' }),
                    'o' => out.push(if stressed && open || first_part == Some(i) { 'ɔ' } else { 'o' }),
                    'i' => {
                        if !stressed && is_v(nx) {
                            let silent = matches!(pv, 'c' | 'g') || (pv == 'l' && at(i as isize - 2) == 'g' && !hard_gli(lw))
                                || (pv == 'c' && at(i as isize - 2) == 's');
                            if !silent {
                                // espeak: a glide before the stress, a full vowel after it;
                                // reversed after z (violazione / grazie); ri- prefix keeps i
                                let before = i < sp;
                                let zion = pv == 'z' && base(nx) == 'o' && at(i as isize + 2) == 'n';
                                let glide = if before {
                                    !matches!(pv, 'r' | 'l') && !zion
                                } else {
                                    pv == 'z'
                                };
                                out.push(if glide { 'j' } else { 'i' });
                            }
                        } else if !stressed && i + 1 == n && vp.len() > 1 && !is_v(pv) {
                            // final unstressed i is reduced (amici), but not a diphthong offglide (sei, poi)
                            out.push('ɪ');
                        } else if i + 1 == n && level == 0 && n > 1 {
                            // ci, si, di, mi: an unstressed clitic ends in the reduced vowel (the article i keeps i)
                            out.push('ɪ');
                        } else {
                            out.push('i');
                        }
                    }
                    _ => {
                        // u
                        if pv == 'q' || (pv == 'g' && is_v(nx) && !stressed) {
                            out.push('w');
                        } else if !stressed && is_v(nx) && i == 0 {
                            out.push('w');
                        } else if level < 2 || (!stressed && !(i + 1 == n && vp.len() == 1)) {
                            // un, una, su, sul: espeak writes the reduced vowel in unstressed function words
                            out.push('ʊ');
                        } else {
                            out.push('u');
                        }
                    }
                }
                i += 1;
                continue;
            }
            let double = nx == ch && ch != 'h';
            match ch {
                'c' => {
                    if nx == 'h' {
                        out.push('k');
                        i += 2;
                        continue;
                    }
                    if nx == 'q' {
                        out.push_str("kː");
                        i += 2;
                        continue;
                    }
                    if double {
                        let f = matches!(base(at(i as isize + 2)), 'e' | 'i');
                        out.push_str(if f { "ʧː" } else { "kː" });
                        if at(i as isize + 2) == 'h' {
                            i += 1;
                        }
                        i += 2;
                        continue;
                    }
                    if front {
                        out.push('ʧ');
                    } else {
                        out.push('k');
                    }
                }
                'g' => {
                    if nx == 'h' {
                        out.push('ɡ');
                        i += 2;
                        continue;
                    }
                    if nx == 'n' {
                        // espeak writes intervocalic gn long
                        out.push_str(if i > 0 && i == sp + 1 { "ɲɲ" } else { "ɲ" });
                        i += 2;
                        continue;
                    }
                    if nx == 'l' && base(at(i as isize + 2)) == 'i' && !hard_gli(lw) {
                        out.push('ʎ');
                        // "gli" + vowel: the i is silent; "gli" alone keeps it
                        i += 2;
                        continue;
                    }
                    if double {
                        let f = matches!(base(at(i as isize + 2)), 'e' | 'i');
                        out.push_str(if f { "ʤː" } else { "ɡː" });
                        if at(i as isize + 2) == 'h' {
                            i += 1;
                        }
                        i += 2;
                        continue;
                    }
                    out.push(if front { 'ʤ' } else { 'ɡ' });
                }
                's' => {
                    if nx == 'c' && matches!(base(at(i as isize + 2)), 'e' | 'i') {
                        out.push('ʃ');
                        // sciare, sciita: the i is a vowel
                        // no source: our own reading; once compared with the DiPI
                        if i == 0 && (["sciita", "sciiti", "sciist", "sciabil", "sciare", "sciator"].iter().chain(SCI_DEV).any(|x| lw.starts_with(x)) || matches!(lw, "sciata" | "sciate" | "sciato" | "sciati")) {
                            out.push('i');
                        }
                        i += 2;
                        continue;
                    }
                    if nx == 's' {
                        out.push_str("ss");
                        i += 2;
                        continue;
                    }
                    let voiced_next = matches!(nx, 'b' | 'd' | 'g' | 'l' | 'm' | 'n' | 'r' | 'v');
                    let intervocalic = is_v(pv) && is_v(nx);
                    out.push(if voiced_next || intervocalic { 'z' } else { 's' });
                }
                'z' => {
                    if double {
                        // -izzare verbs are voiced in espeak
                        let vowels_before = c[..i].iter().filter(|&&x| is_v(x)).count();
                        let voiced = !VOICELESS_ZZ.iter().any(|z| lw.contains(z)) && !["aizz", "attizza", "attizzo", "stizz"].iter().any(|z| lw.starts_with(z)) && lex_z.unwrap_or_else(|| {
                            (pv == 'i' && vowels_before >= 2 && !lw.starts_with("indirizz"))
                                || VOICED_ZZ.iter().any(|z| lw.starts_with(z)) || VOICED_ZZ_IN.iter().chain(VOICED_ZZ_IN_DEV).any(|z| lw.contains(z)) || VOICED_ZZ_WORDS.contains(&lw) || VOICED_ZZ_WORDS_DEV.contains(&lw)
                        });
                        out.push_str(if voiced { "ʣː" } else { "tsː" });
                        i += 2;
                        continue;
                    }
                    // negozi, servizi, grazie: a single z before i is voiceless
                    let before_i = base(nx) == 'i';
                    let voiced = lex_z.unwrap_or_else(|| i == 0 || (is_v(pv) && is_v(nx) && !before_i) || VOICED_Z.iter().chain(VOICED_Z_DEV).any(|z| lw.starts_with(z)) || VOICED_Z_IN.iter().chain(VOICED_Z_IN_DEV).any(|z| lw.contains(z)));
                    out.push_str(if voiced { "ʣ" } else { "ts" });
                }
                'h' => {}
                'q' => out.push('k'),
                'x' => out.push_str("ks"),
                'j' | 'y' => out.push(if is_v(nx) { 'j' } else { 'i' }),
                'k' => out.push('k'),
                'w' => out.push('w'),
                'p' | 't' | 'b' | 'd' => {
                    if double {
                        out.push(ch);
                        out.push('ː');
                        i += 2;
                        continue;
                    }
                    out.push(ch);
                }
                'n' if matches!(nx, 'p' | 'b') || nx == 'm' && (lw.starts_with("gianm") || INM_DEV.iter().any(|x| lw.starts_with(x))) => out.push('m'),
                'n' => out.push(if nx == 'g' && !front_after(&c, i + 1) && at(i as isize + 2) != 'n' { 'ŋ' } else { 'n' }),
                'r' => {
                    if nx == 'r' {
                        out.push_str("rɾ");
                        i += 2;
                        continue;
                    }
                    out.push('r');
                }
                'f' | 'l' | 'm' | 'v' => out.push(ch),
                _ => {}
            }
            i += 1;
        }
        out
    }
}

/// `subito` after avere is the participle of subire (ho subito un danno), the adverb where a participle follows (ha subito detto).
pub fn join(outs: &mut [crate::Out]) {
    const AVERE: &[&str] = &["ho", "hai", "ha", "abbiamo", "avete", "hanno", "avevo", "avevi", "aveva", "avevamo", "avevate", "avevano", "abbia", "abbiano", "avrà", "avranno", "avrebbe", "avrebbero", "avere", "aver", "avendo", "avesse", "avessero"];
    for i in 1..outs.len() {
        // in seguito, il seguito: the noun; averci seguito, è seguito: the participle
        if outs[i].src == "seguito" {
            match outs[i - 1].src.as_str() {
                "in" | "di" | "a" | "al" | "il" | "un" | "del" | "nel" | "dal" => outs[i].ph = "sˈɛɡwito".into(),
                x if x.starts_with("aver") || matches!(x, "avendo" | "è" | "era" | "stato") => outs[i].ph = "seɡwˈito".into(),
                _ => {}
            }
        }
        if outs[i].src != "subito" || !AVERE.contains(&outs[i - 1].src.as_str()) {
            continue;
        }
        let next = outs.get(i + 1).filter(|_| !outs[i].pause_after).map_or("", |o| o.src.as_str());
        if !["ato", "uto", "ito", "tto", "sto", "so", "rto", "nto", "lto"].iter().any(|e| next.ends_with(e)) {
            outs[i].ph = "subˈito".into();
        }
    }
}

/// Is the c/g at `p` soft (followed by e/i)?
fn front_after(c: &[char], p: usize) -> bool {
    c.get(p + 1).map_or(false, |&x| matches!(base(x), 'e' | 'i'))
}

/// Can vowel letter at p carry stress by default (not a glide / silent letter)?
fn syllabic(c: &[char], p: usize) -> bool {
    let b = base(c[p]);
    let next_v = c.get(p + 1).map_or(false, |&x| is_v(x));
    if accented(c[p]) {
        return true;
    }
    if !next_v {
        // au eu ou before a consonant are falling diphthongs, the u is no syllable of its own (càusa, làurea, nèutro;
        // Fornaciari 1882: "dittonghi distesi"), except in a few stems (paùra) and in -ùccio (reùccio)
        let after_vowel = p > 0 && matches!(base(c[p - 1]), 'a' | 'e' | 'o');
        return !(b == 'u' && after_vowel && p + 1 < c.len()) || hiatus_u(c, p);
    }
    match b {
        'i' => false,
        'u' => p > 0 && base(c[p - 1]) == 'e',
        _ => true,
    }
}

/// Is the u at p the stressed second vowel of paura, baule, reuccio?
fn hiatus_u(c: &[char], p: usize) -> bool {
    let w: String = c.iter().collect();
    let tail: String = c[p..].iter().collect();
    tail.starts_with("ucci")
        || HIATUS_U.iter().any(|h| w.find(h).is_some_and(|b| {
            let k = w[..b].chars().count();
            k <= p && p < k + h.len()
        }))
}

/// The verb before glielo, gliela, gliene where it keeps its own stress: perdona, prendi, riecco, proporre (from proporgliela). Infinitives in -are, -ere, -ire
/// and gerunds have their own rules.
fn before_glielo(lw: &str) -> Option<String> {
    let verb = GLIELO.iter().find_map(|e| lw.strip_suffix(e)).filter(|v| v.chars().filter(|&x| is_v(x)).count() > 1)?;
    if verb.ends_with("por") {
        return Some(format!("{verb}re"));
    }
    (verb.ends_with(['a', 'i']) || verb.ends_with("ecco")).then(|| verb.to_string())
}

fn ends(w: &str, list: &[&str]) -> bool {
    list.iter().any(|e| w.ends_with(e))
}

/// The first part of a compound keeps the open vowel it has alone: mezzanotte, elettrodomestico, fuorilegge,
/// portacenere, novecento. The letter that is open there, when the stress (`sp`) is in the second part
/// (Petrocchi prints cèntomila, mèzzogiorno, pòrtalèttere, elèttromagnètico with both accents, but ottocènto, novecènto with one).
fn open_first_part(lw: &str, sp: usize) -> Option<usize> {
    const PARTS: &[&str] = &["cEnto", "elEttro", "mEzza", "mEzzo", "pOrta", "tErracot", "tErranov", "vOltasto", "vOltagab", "sEicent", "sEttemil"];
    let p = PARTS.iter().chain(OPEN_PARTS_DEV).chain(PARTS_OWN).find(|p| p.len() <= lw.len() && lw.is_char_boundary(p.len()) && lw[..p.len()].eq_ignore_ascii_case(p))?;
    let at = p.find(|x: char| x.is_ascii_uppercase())?;
    let rest = &lw[p.len()..];
    let no = match *p {
        // portare, portale: endings, not second parts
        "pOrta" => rest.len() < 4 || ["t", "re", "ron", "rs", "rl", "rm", "rc", "rv", "rti", "va", "vi", "vo", "nd", "nt", "ss", "bil", "le", "li", "men", "ns", "rglie"].iter().any(|x| rest.starts_with(x)) && !["voce", "vas", "lettere", "vivande", "tessere"].iter().any(|x| rest.starts_with(x)),
        "nOrdi" => rest.starts_with("st") || rest.starts_with("c"),
        "Eco" => rest.len() < 5 || ["no", "log", "loc", "lal", "gra"].iter().any(|x| rest.starts_with(x)) && !rest.starts_with("gra") && !rest.starts_with("lal"),
        "mEzza" => rest.starts_with("dr") || rest.len() < 4,
        "elEttro" => rest.len() < 4 || ["n", "lit", "liz", "log", "metr", "termic", "dinamic", "metall"].iter().any(|x| rest.starts_with(x)),
        // adjectives of one learned word: neuropatico, elettrolitico, novecentistico
        "nEuro" => ["n", "pat", "pleg", "trof"].iter().any(|x| rest.starts_with(x)),
        "sEttecent" | "Ottocent" | "nOvecent" | "sEicent" => rest.starts_with("ist"),
        "cEnto" => rest.len() < 3,
        _ => rest.len() < 2,
    };
    (!no && sp >= p.len()).then_some(at)
}

/// Greek and English words with a hard g before li: glicemia, geroglifico, anglicano (Petrocchi marks the gl of neglìgere, negligènza, glifo with a bar).
fn hard_gli(lw: &str) -> bool {
    !lw.contains("aglific") && ["glicem", "glicer", "glicog", "glicos", "glicop", "glicol", "glicid", "glifo", "glifi", "glitto", "glittic", "anglic", "anglis", "ganglio", "gangli", "neglig"].iter().any(|x| lw.contains(x)) && !lw.starts_with("ingangli") || lw.starts_with("glic") || lw.starts_with("gliom") || lw.starts_with("glissa") && !lw.starts_with("maglif")
}

/// Open (true) or closed e / o where a class decides it. Classes after Fornaciari 1882, part 1, chapter 2, paragraphs 4 to 17.
fn quality_by_class(c: &[char], lw: &str, sp: usize, tail: &str) -> Option<bool> {
    // abbandonano, funzionino; the 3rd person of -onare
    if matches!(tail, "onano" | "onino") {
        return Some(false);
    }
    if let Some(st) = lw.strip_suffix(|x: char| x.is_alphabetic()) {
        let of = |e: &'static str| st == e || e.len() > 4;
        if endings!(st, STEM_CLOSED).any(of) {
            return Some(false);
        }
        if ends(lw, &["a", "e", "i", "o"]) && endings!(st, STEM_SDR, STEM_SDR_DEV, STEM_SDR_OWN).any(of) && !st.ends_with("vangel") {
            return Some(true);
        }
    }
    // signor(e), feroce, artefice (not benefici, malefici); volessimo (not pessimo)
    let efice = matches!(tail, "efice" | "efici") && !ends(lw, &["benefici", "malefici", "venefici"]);
    if tail == "or" || (sp >= 2 && matches!(tail, "oce" | "oci")) || efice || (tail == "essimo" && !lw.starts_with("pess")) {
        return Some(false);
    }
    // avere, aver, vederci
    if let Some(cl) = tail.strip_prefix("er") {
        let stem: String = c[..sp].iter().collect();
        if (cl.is_empty() || cl == "e" || ENCLITIC.contains(&cl)) && ere_piana(&stem) {
            return Some(false);
        }
    }
    // piede, siedono, pieno (the i of cielo, consigliera is only a spelling), not vecchietto, ateniese; the suffix -iere always
    if c[sp] == 'e' && sp > 0 && c[sp - 1] == 'i' {
        let silent = sp >= 2 && (matches!(c[sp - 2], 'c' | 'g') || (sp >= 3 && c[sp - 2] == 'l' && c[sp - 3] == 'g'));
        let ese = sp >= 3 && matches!(tail, "ese" | "esi") && c[sp - 2] != 'h';
        if (!silent && !ese && !tail.starts_with("ett") && !tail.starts_with("ezz")) || matches!(tail, "ere" | "eri" | "era" | "ero") {
            return Some(true);
        }
    }
    None
}

// ==== dev-only block: no second source, or two that disagree (centro-); backed only by development words. Empty the lists to take them out ====
// Petrocchi prints another reading of some: Trèvi, avèna, tòrvo, Adòlfo, camarlèngo, pandèmia, palpèbra, edùca (also èduca), dàrsena, aurora, tubercolosi, Pistoia without a mark, zz
// unvoiced in uzza, zàzzera and Zanzibàr, and no mark on the first part of ottocènto, novecènto, settecènto, tossicologia, economia (docs/results/it-petrocchi.tsv).
/// More of [`VOICED_ZZ_IN`].
const VOICED_ZZ_IN_DEV: &[&str] = &["motomezz", "passamezz", "bazzoff", "ghiazzerin", "zazzer"];
/// More of [`VOICED_ZZ_WORDS`].
const VOICED_ZZ_WORDS_DEV: &[&str] = &["orezza", "uzza", "uzzolo"];
/// More of [`VOICED_Z_IN`].
const VOICED_Z_IN_DEV: &[&str] = &["tiazid", "benzil", "benzoe", "balzac", "rinzel", "eczem", "enzim", "zanzib"];
/// More of [`LOAN`].
const LOAN_DEV: &[(&str, &str)] = &[("museum", "mʊzˈɛʊm"), ("videoclip", "videoklˈip"), ("videogame", "videoɡˈeim"), ("peugeot", "peʒˈɔ"), ("equipe", "ekˈip"), ("boxe", "bɔks"), ("forfait", "forfˈɛ"), ("water", "vˈater"), ("laser", "lˈazer"), ("appeal", "appˈil"), ("atelier", "atelˈje"), ("bike", "baik"), ("bluetooth", "blutˈut"), ("bordeaux", "bordˈo"), ("boutique", "butˈik"), ("bridge", "briʤ"), ("brioche", "briˈɔʃ"), ("browser", "brˈauzer"), ("bruxelles", "bruksˈɛl"), ("budget", "bˈadʤet"), ("cabaret", "kabarˈɛ"), ("chance", "ʃans"), ("chef", "ʃɛf"), ("chic", "ʃik"), ("chip", "ʧip"), ("choc", "ʃɔk"), ("cia", "ʧˈia"), ("city", "sˈiti"), ("clou", "klu"), ("coach", "kɔʧ"), ("copyright", "kˈɔpirait"), ("cross", "krɔs"), ("diesel", "dˈizel"), ("entourage", "anturˈaʒ"), ("escamotage", "eskamotˈaʒ"), ("eva", "ˈɛva"), ("flash", "flɛʃ"), ("hawaii", "awˈai"), ("hockey", "ˈɔkei"), ("home", "om"), ("jean", "ʒan"), ("joel", "ʤˈɔel"), ("liberty", "lˈiberti"), ("line", "lain"), ("lingerie", "lɛnʒrˈi"), ("machete", "maʧˈɛte"), ("macho", "mˈaʧo"), ("madame", "madˈam"), ("magazine", "maɡazˈin"), ("management", "mˈɛnaʤment"), ("marijuana", "mariwˈana"), ("menu", "menˈu"), ("moquette", "mokˈɛt"), ("nepal", "nepˈal"), ("newsletter", "njuzlˈɛtter"), ("onlus", "ˈɔnlus"), ("onu", "ˈɔnu"), ("overdose", "ˌoverdˈɔze"), ("performance", "perfˈɔrmans"), ("play", "plɛi"), ("provider", "provˈaider"), ("reportage", "reportˈaʒ"), ("roulotte", "rulˈɔt"), ("round", "raund"), ("single", "sˈinɡol"), ("sound", "saund"), ("speaker", "spˈiker"), ("spoiler", "spˈɔiler"), ("spread", "sprɛd"), ("telefilm", "telefˈilm"), ("touch", "taʧ"), ("trust", "trast"), ("vietnam", "vietnˈam")];
/// More first parts with an open vowel ([`open_first_part`]).
const OPEN_PARTS_DEV: &[&str] = &["cEntro", "psEudo", "Onnipot", "nOrda", "nOrdc", "nOrdo", "nOrdi", "nOrde", "tErrafer", "nOvemil", "sEimil", "Eco", "Ottocent", "fuOri", "nEuro", "nOvecent", "sEttecent", "tOssico"];
/// sci- with a vowel i.
const SCI_DEV: &[&str] = &["scialpin"];
/// n before m is m (Gianmaria). No source: our own reading; once compared with the DiPI.
const INM_DEV: &[&str] = &["inm"];
/// More of [`WORD_OPEN`].
const WORD_OPEN_DEV: &str = " segu consegu insegu prosegu persegu esegu ettor bosni osl venezuel algeri bong coli vigevan segre cazziaton ponto unesc rugger cong idiolett obtett acatalett idrogett arizon auror azer bora fantozz moquett pistoi porn simbios trombos tubercolos ";
/// More of [`WORD_CLOSED`].
const WORD_CLOSED_DEV: &str = " spolet pancreas mediceo sermonet magellan televide chicchessi capofil sillog romit diod catod rosci anod lorica fobi adolf aven camerleng darsen torv ";
/// More of [`OPEN_WORDS`]. Icona and Teresa are written with both vowels.
const OPEN_WORDS_DEV: &[&str] = &["alghero", "begli", "bora", "ciclope", "cosmesi", "dresda", "etti", "etto", "fresa", "gnomi", "gregori", "maratoneta", "micheli", "pignola", "premo", "riassetto", "rifletto", "sciogli", "sombrero", "sorrento", "stremo", "torero", "vogli", "vote", "icona", "teresa", "obbligatori", "est"];
/// More of [`CLOSED_WORDS`]. Of two readings the more frequent one: volto the face, fosse the verb.
const CLOSED_WORDS_DEV: &[&str] = &["bancarotta", "asciugacapelli", "cembalo", "clavicembalo", "crespo", "elli", "feudalesimo", "folgore", "foste", "ghezzi", "infrarosso", "ingordo", "ininterrotta", "leccio", "lesso", "menti", "nondimeno", "pei", "pellerossa", "rena", "rivedo", "roggia", "segale", "sfocia", "teco", "volto", "volti", "fosse", "fossi", "superman", "trevi"];
/// More of [`VOICED_Z`].
const VOICED_Z_DEV: &[&str] = &["enzim"];
/// More of [`VERB_SDR`].
const VERB_SDR_DEV: &[&str] = &["eredit"];
/// More of [`STEM_SDR`].
const STEM_SDR_DEV: &[&str] = &["educ", "eredit", "palpebr", "sindrom"];
/// More of [`IA_WORDS`].
const IA_WORDS_DEV: &[&str] = &["etnia", "pandemia", "psichedelia", "sintonia"];
/// More of [`IA_SDR`].
const IA_SDR_DEV: &[&str] = &["nigeria"];
// ==== end of the dev-only block ====

// ==== no source: our own reading of names and loans; once compared with IFD, STRESYL or DiPI ====
// Petrocchi prints another reading of these: Fatìma, reclùta, Rodòlfo, Stèlvio, Bretone; ottomila and voltafàccia have no mark on their first part.
/// More of [`OPEN_WORDS`].
const OPEN_WORDS_OWN: &[&str] = &["nordest"];
/// More of [`CLOSED_WORDS`].
const CLOSED_WORDS_OWN: &[&str] = &["dome"];
/// More of [`LOAN`].
const LOAN_OWN: &[(&str, &str)] = &[("account", "akkˈaunt"), ("alpha", "ˈalfa"), ("andrew", "ˈɛndriu"), ("bancomat", "bˈankomat"), ("bond", "bɔnd"), ("boom", "bum"), ("brian", "brˈaian"), ("british", "brˈitiʃ"), ("brochure", "broʃˈyr"), ("bruce", "brus"), ("by", "bai"), ("cachet", "kaʃˈɛ"), ("cell", "ʧɛl"), ("chalet", "ʃalˈɛ"), ("champions", "ʧˈɛmpions"), ("chan", "ʧan"), ("change", "ʧɛinʤ"), ("charles", "ʧarls"), ("charlotte", "ʃarlˈɔt"), ("chelsea", "ʧˈɛlsi"), ("christopher", "krˈistofer"), ("chuck", "ʧak"), ("company", "kˈɔmpani"), ("concept", "kˈɔnsept"), ("cost", "kɔst"), ("dance", "dɛns"), ("day", "dɛi"), ("dj", "diʤˈɛi"), ("dossier", "dossjˈɛ"), ("driver", "drˈaiver"), ("eddie", "ˈɛddi"), ("edition", "edˈiʃon"), ("elite", "elˈit"), ("elizabeth", "elˈizabet"), ("english", "ˈinɡliʃ"), ("erdogan", "erdoɡˈan"), ("eric", "ˈɛrik"), ("folk", "fɔlk"), ("follower", "fˈɔllower"), ("font", "fɔnt"), ("ford", "fɔrd"), ("format", "fˈɔrmat"), ("france", "frans"), ("freud", "frɔid"), ("front", "frɔnt"), ("full", "ful"), ("game", "ɡɛim"), ("gossip", "ɡˈɔssip"), ("grace", "ɡrɛis"), ("hardcore", "ardkˈɔr"), ("hill", "il"), ("horror", "ˈɔrror"), ("impasse", "ampˈas"), ("international", "internˈɛʃonal"), ("james", "ʤɛims"), ("jane", "ʤɛin"), ("javier", "xavjˈɛr"), ("jeremy", "ʤˈɛremi"), ("jerry", "ʤˈɛrri"), ("jesse", "ʤˈɛssi"), ("jim", "ʤim"), ("jin", "ʤin"), ("joan", "ʤɔn"), ("jordan", "ʤˈɔrdan"), ("jorge", "xˈorxe"), ("josé", "xosˈɛ"), ("julia", "ʤˈulia"), ("julian", "ʤˈulian"), ("kate", "kɛit"), ("kong", "kɔnɡ"), ("leonard", "lˈɛonard"), ("lewis", "lˈuis"), ("liberal", "lˈiberal"), ("light", "lait"), ("lost", "lɔst"), ("low", "lou"), ("machine", "maʃˈin"), ("made", "mɛid"), ("marcel", "marsˈɛl"), ("march", "marʧ"), ("marshall", "mˈarʃal"), ("mediaset", "medjasˈɛt"), ("mike", "maik"), ("my", "mai"), ("newton", "njˈuton"), ("norman", "nˈɔrman"), ("out", "aut"), ("page", "pɛiʤ"), ("percy", "pˈɛrsi"), ("phil", "fil"), ("philip", "fˈilip"), ("player", "plˈɛier"), ("port", "pɔrt"), ("rafael", "rafaˈɛl"), ("ray", "rɛi"), ("service", "sˈɛrvis"), ("simon", "sˈaimon"), ("sky", "skai"), ("song", "sɔnɡ"), ("sorry", "sˈɔrri"), ("steven", "stˈiven"), ("suspense", "sˈuspens"), ("system", "sˈistem"), ("technology", "teknˈɔloʤi"), ("telecom", "tˈɛlekom"), ("time", "taim"), ("times", "taims"), ("torres", "tˈɔrres"), ("unesco", "unˈesko"), ("unisex", "ˈuniseks"), ("update", "apdˈɛit"), ("vincent", "vˈinsent"), ("will", "wil"), ("work", "wɔrk"), ("world", "wɔrld"), ("équipe", "ekˈip")];
/// More of [`SDRUCCIOLE_WORDS`].
const SDRUCCIOLE_WORDS_OWN: &[&str] = &["fatima"];
/// More of [`STEM_SDR`].
const STEM_SDR_OWN: &[&str] = &["rieduc"];
/// More of [`STEM_PIANE`].
const STEM_PIANE_OWN: &[&str] = &["autostim"];
/// More of [`PL3_WORDS`].
const PL3_WORDS_OWN: &[&str] = &["soddisfano"];
/// More of [`PIANE`].
const PIANE_OWN: &[&str] = &["museum"];
/// More of [`PARTS`].
const PARTS_OWN: &[&str] = &["Ottomil", "vOltafac"];
/// More of [`WORD_OPEN`].
const WORD_OPEN_OWN: &str = " bretone erice helen reclut verst ";
/// More of [`WORD_CLOSED`].
const WORD_CLOSED_OWN: &str = " lesc rodolf sintoni stelv stelvi ";
// ==== end of the block without a source ====

/// Words without their last vowel whose stressed e / o is open (petto, perla, brevi) ...
const WORD_OPEN: &str = " sper michel os offr soffr controll spieg troi elenc spos regol croll annoi preg apoll vortic imperi rebecc ceca cech orest reput vogher gettit perfid perenn strem pezzent ress coev deleteri convess rifless rogit torrid oraf canor stol copul colon noli postum tols introit panace celeberrim atomic deplor porfid poggiatest fodero inett provett dirimpett doppiopett neglett piuccheperfett membr dirett esploder dormon togli concett ricett seri dipendon tendon comprendon pretendon accorg aspettan rispettan mezzanott tutel specchi rispecchi ripos brev pett spagnol pret accademi vest testimon rett petroli dialett concret dos compless medioev lett difett cord cimiter forest eccett celest non esplod clement inclement dement \
    veement protett segg perl parentes eg regg prefett cross sever sett protegg flor assett mol diabet gett bon mor cess indirett mezz con fet cet cos alfabet erett insett crater long prest esplor torci sonor esplos \
    compress centr pent fosfor mors intellett addom gasoli rigett affett rifless spor gor dimor chimer gorgonzol svev magnet apoteos patron press strateg sedan emisfer merl esul congru abnorm parapett necros por \
    cosc gest contest test vers manifest arrest success concess elett corrett perfett corsic millenn minorenn onest protest laborator territor elisabett terr ent dipend tend comprend pretend ripet invest rivest espress mer dorm norm colleg \
    sorrett spol etern longev pos ebet stagnol fon remor fodero chios poli pecch sest spett aspett rispett effett sospett oggett soggett progett ";
/// ... or closed (solo, nipote, pesce).
const WORD_CLOSED: &str = " sonn selv afferm colleg neg assol mel tortor piacer poter cognom soprannom vol parer disordin biciclett cassett virgolett tavolett puglies prescelt pols infedel gonfi accors allegr fermat colm ner ravenn bollett manfred gaet goffred casett verg tancred riconferm schegg cest puledr endoven cotenn vec nevic freghi cartapest pianterren semicerchi ferragost conc popp acquedott dirott cocomer insort balord contagocc mozz rov disott gorg scolt fog autobott sozz elettrodott aspirapolver spess cenci battezz ribattezz paret dimentic domenic corrott tradott condott noc preser alfred tett vett fosser fossim arezz votan preved prevedon medesim commess terren cresc cipoll malapen venner tenner divenn divenner tifos dimostr temon aumentan candel lord scelt ascolt vetr colonn fett gomm besti inter dispost aument ador tocc ritorn torn fedel rott ferm conferm decret forn compromess ammess trasmess introdott interrott francoboll monet fattori \
    ghiott gozz mosci fec sol nipot scherz sen pesc ross debol cort mostr credit cerchi vel tel seren cristianesim pel cod ven scem set gocc gocci scop penn sem tonn cer boll maddalen incroci toss doppi vot midoll capell sord gomit \
    costor balen felp soffi pest maremm somm sgomber sepolt rover bocc malafed comet sbocc per fermezz greggi folt pozz most attrezz schern ribrezz singhiozz rozz scol losc cedr ritocc cov ragnatel sovr feltr torbid cetr tremor fosc vezz \
    pec pom balen sord cec polver dodic sedic tredic vedov ";

/// Is the stem in the open lists (true) or the closed ones (false)?
fn stem_quality(s: &str) -> Option<bool> {
    static STEMS: OnceLock<HashMap<&'static str, bool, Seed>> = OnceLock::new();
    let stems = STEMS.get_or_init(|| {
        let mut m = HashMap::default();
        for (list, open) in [(WORD_OPEN, true), (WORD_OPEN_DEV, true), (WORD_OPEN_OWN, true), (WORD_CLOSED, false), (WORD_CLOSED_DEV, false), (WORD_CLOSED_OWN, false)] {
            for s in list.split(' ').filter(|s| s.len() > 1) {
                m.entry(s).or_insert(open);
            }
        }
        m
    });
    stems.get(s).copied()
}

/// The words of [`WORD_OPEN`] and [`WORD_CLOSED`] in their forms: singular and plural, both genders (specchio, specchi, bocche).
fn by_stem(lw: &str) -> Option<bool> {
    // verbs: faremo (not estremo, tremo), volevo and volesse, conoscono, fecero
    const VERBS: &[&str] = &["val", "vol", "dov", "pot", "av", "sap", "fac", "dic", "ved", "cred", "ten", "god", "viv"];
    if lw.ends_with("remo") && !ends(lw, &["estremo", "supremo"]) && !matches!(lw, "remo" | "tremo")
        || lw.ends_with("essero") && !ends(lw, &["ccessero", "ncessero"])
        || VERBS.iter().any(|v| lw.strip_prefix(v).is_some_and(|e| ["ev", "ess"].iter().any(|x| e.starts_with(x))))
        || lw.contains("conosc") && !lw.contains("conoscen") || lw == "fecero"
    {
        return Some(false);
    }
    // doveri, saperi: closed as in the verb
    if noun_of_ere(lw) {
        return Some(false);
    }
    let st = lw.strip_suffix(['a', 'e', 'i', 'o'])?;
    // tenne, mantennero, antenne (not trentenne)
    const TENNE: &[&str] = &["", "ot", "at", "as", "con", "de", "intrat", "man", "ri", "sos", "trat", "an"];
    if lw.strip_suffix("tenne").or_else(|| lw.strip_suffix("tennero")).is_some_and(|v| TENNE.contains(&v)) {
        return Some(false);
    }
    // the participles of -durre and the nouns in -dotto: prodotta, ridotte, acquedotto (not dotto, edotto, bardotto)
    if st.strip_suffix("dott").is_some_and(|p| ends(p, &["pro", "ri", "con", "tra", "intro", "in", "se", "de", "ad", "ab", "acque", "via"])) {
        return Some(false);
    }
    // ordinals: ventesima, centesimi as ventesimo, centesimo (not cristianesimo, medesimo, incantesimo)
    const NUMBERS: &[&str] = &["vent", "trent", "quarant", "cinquant", "sessant", "settant", "ottant", "novant", "cent", "mill", "milion", "miliard", "undic", "dodic", "tredic", "quattordic", "quindic",
        "sedic", "diciass", "diciott", "diciann", "duecent", "duemill", "decim", "diecim", "trecent", "quattrocent", "cinquecent", "seicent", "settecent", "ottocent", "novecent", "enn"];
    if st.strip_suffix("esim").is_some_and(|n| NUMBERS.iter().any(|x| n.starts_with(x))) {
        return Some(true);
    }
    let hard = st.strip_suffix('h').filter(|s| s.ends_with(['c', 'g']));
    // specchi, doppi, incroci: the i of the stem is the plural ending too
    let whole = lw.ends_with('i').then_some(lw);
    [Some(st), hard, whole].into_iter().flatten().find_map(stem_quality)
}

/// doveri, pareri, not teneri
fn noun_of_ere(lw: &str) -> bool {
    lw.strip_suffix("eri").is_some_and(|v| ere_piana(v) && !v.ends_with("ten"))
}

/// avere, vedere, possedere: a verb of the closed class in stressed -ére
fn ere_piana(stem: &str) -> bool {
    ERE_PIANE.iter().any(|e| stem == *e || (e.len() > 2 && stem.ends_with(e)))
}

/// Does the syllable of the vowel at p end in a consonant (a double one, or a cluster other than stop / f / v + l r)?
fn closed_syllable(c: &[char], p: usize) -> bool {
    let k: String = c[p + 1..].iter().take_while(|&&x| !is_v(x)).collect();
    if p + 1 + k.chars().count() == c.len() || k.chars().count() < 2 {
        return false;
    }
    let mut it = k.chars();
    let (a, b, more) = (it.next().unwrap_or('#'), it.next().unwrap_or('#'), it.next().is_some());
    let liquid = !more && matches!(a, 'b' | 'c' | 'd' | 'f' | 'g' | 'p' | 't' | 'v') && matches!(b, 'l' | 'r');
    !liquid && !matches!(k.as_str(), "ch" | "gh" | "ph" | "th" | "chr" | "ghr" | "phr" | "chl")
}

fn spell(w: &str) -> String {
    // vowel-less tokens (tv, mp) are passed through; foreign letters and symbols are dropped
    w.chars().filter(|c| c.is_ascii_alphabetic()).collect()
}

#[cfg(test)]
crate::memo::agree!(
    paired[&'static str](LOAN, LOAN_DEV, LOAN_OWN),
    listed(PIANE, PIANE_OWN),
    listed(SDRUCCIOLE_WORDS, SDRUCCIOLE_WORDS_OWN),
    endings(SDRUCCIOLE),
    listed(STEM_PIANE, STEM_PIANE_OWN),
    endings(STEM_SDR, STEM_SDR_DEV, STEM_SDR_OWN),
    listed(IA_WORDS, IA_WORDS_DEV),
    listed(PL3_NOT),
    listed(PL3_WORDS, PL3_WORDS_OWN),
    listed(PL3_ARE),
    endings(PL3_ENDS),
    endings(SDR_ENDS),
    listed(OPEN_WORDS, OPEN_WORDS_DEV, OPEN_WORDS_OWN),
    listed(CLOSED_WORDS, CLOSED_WORDS_DEV, CLOSED_WORDS_OWN),
    endings(STEM_CLOSED),
);

#[cfg(test)]
mod tests {
    use super::Italian;
    #[test]
    fn evole_suffix_closed_benevolo_open() {
        let it = Italian::load(None);
        for w in ["piacevole", "favorevoli", "ragionevole"] {
            assert!(it.word(w).contains("ˈevol"), "{w}: {}", it.word(w));
        }
        for w in ["benevole", "benevoli", "malevole", "malevoli"] {
            assert!(it.word(w).contains("ˈɛvol"), "{w}: {}", it.word(w));
        }
    }
    #[test]
    fn stressed_ia_suffixes() {
        let it = Italian::load(None);
        for (w, p) in [
            ("biologia", "bjoloʤˈia"),
            ("biologie", "bjoloʤˈie"),
            ("nostalgia", "nostalʤˈia"),
            ("anatomia", "anatomˈia"),
            ("melodia", "melodˈia"),
            ("anemia", "anemˈia"),
            // unstressed -ia stays on the stem
            ("copia", "kˈɔpia"),
            ("custodia", "kʊstˈɔdia"),
            ("accademia", "akːadˈɛmia"),
            ("storia", "stˈɔria"),
        ] {
            assert_eq!(it.word(w), p, "{w}");
        }
    }
    /// `p`: the stress mark with its neighbours
    fn at(w: &str, p: &str) {
        let o = Italian::load(None).word(w);
        assert!(o.contains(p), "{w}: {o}, wanted {p}");
    }
    #[test]
    fn au_eu_are_falling_diphthongs() {
        for (w, p) in [
            ("causa", "kˈaʊ"), ("Laura", "lˈaʊ"), ("pausa", "pˈaʊ"), ("aula", "ˈaʊla"), ("auto", "ˈaʊto"), ("fauna", "fˈaʊ"),
            ("Mauro", "mˈaʊ"), ("cauto", "kˈaʊ"), ("restauro", "restˈaʊ"), ("causano", "kˈaʊ"), ("pausano", "pˈaʊ"),
            ("restaurano", "restˈaʊ"), ("inaugurano", "inˈaʊ"), ("inaugura", "inˈaʊ"), ("applaudono", "lˈaʊ"),
            ("nausea", "nˈaʊ"), ("naufrago", "nˈaʊ"), ("causava", "zˈava"), ("astronauta", "nˈaʊ"),
        ] {
            at(w, p);
        }
        // the u is stressed
        for w in ["paura", "paure", "baule", "bauli", "balaustra", "reuccio", "auguri", "centoundici"] {
            at(w, "ˈu");
        }
        at("esaudiscono", "dˈisk");
        at("impaurito", "rˈito");
        for w in ["cocaina", "eroina", "proibito", "egoista", "ateismo"] {
            at(w, "ˈi");
        }
        for w in ["zaino", "daini", "laico"] {
            at(w, "ˈa");
        }
    }
    #[test]
    fn third_syllable_from_the_end() {
        for (w, p) in [
            ("lampada", "lˈam"), ("angelo", "ˈan"), ("principe", "prˈin"), ("diavolo", "djˈa"), ("singolo", "sˈi"),
            ("distruggere", "strˈu"), ("smettere", "zmˈ"), ("aspettano", "aspˈ"), ("mandano", "mˈan"), ("finiscono", "nˈisk"),
            ("chiederti", "kjˈ"), ("dammelo", "dˈam"), ("andarsene", "dˈar"), ("acido", "ˈa"), ("fragile", "frˈa"),
            ("estraneo", "strˈa"), ("maniaco", "nˈi"), ("circuito", "kˈu"),
        ] {
            at(w, p);
        }
        // the stress stays on the last but one syllable
        for (w, p) in [
            ("lontano", "tˈano"), ("italiano", "ˈano"), ("abbandono", "dˈ"), ("vedere", "dˈere"),
            ("consigliere", "ʎˈ"), ("divide", "vˈide"), ("parola", "rˈ"), ("cucina", "ʧˈina"), ("attacca", "tːˈakː"),
            ("fantasia", "zˈia"), ("vederlo", "dˈ"), ("signor", "ɲˈ"), ("pacifica", "ʧˈi"),
        ] {
            at(w, p);
        }
    }
    #[test]
    fn plural_of_verbs_and_quality() {
        for (w, p) in [
            ("partecipano", "tˈeʧ"), ("partecipino", "tˈeʧ"), ("funzionino", "iˈonino"), ("complicano", "kˈ"), ("invitano", "vˈi"),
            ("trovano", "trˈ"), ("Milano", "lˈa"), ("toscano", "kˈa"), ("americano", "kˈa"), ("capitano", "tˈa"), ("bambino", "bˈi"),
            ("aver", "vˈer"), ("maggior", "ʤːˈor"), ("almeno", "mˈeno"), ("mettere", "mˈetː"), ("piede", "pjˈɛ"), ("vecchietto", "ˈetːo"),
        ] {
            at(w, p);
        }
    }
    /// The letter in capitals carries the stress.
    fn stressed_letter(words: &[&str]) {
        let it = Italian::load(None);
        for w in words {
            let c: Vec<char> = w.to_lowercase().chars().collect();
            let lw: String = c.iter().collect();
            let vp: Vec<usize> = (0..c.len()).filter(|&i| super::is_v(c[i])).collect();
            let want = w.chars().position(char::is_uppercase).unwrap();
            assert_eq!(it.stress_pos(&c, &lw, &vp, None, false), want, "{w}");
        }
    }
    /// Words the rules for -in-, -ol-, -ano, a verb with a pronoun, a dropped last vowel and au must leave alone
    #[test]
    fn words_no_stress_rule_may_touch() {
        stressed_letter(&[
            "cAmion", "sEnior", "Editor", "tUtor", "hOrror", "vIctor", "Igor", "omAr", "fIction", "fAshion",
            "stAtion", "Union", "sEnsor", "hEctor", "rImini", "vagIna", "turbIna", "telefonIno", "selvaggIna",
            "medicIna", "cucIna", "giardIno", "bambIno", "messaggIni", "mattIna", "gorgonzOla", "piazzOla",
            "sorvOla", "consOla", "viOla", "pistOla", "spagnOla", "cortisOlo", "mentOlo", "piazzOle", "scuOla",
            "teresIna", "sorpresIna", "regIna", "concErne", "cistErne", "ossErvi", "incErti", "concErti",
            "supErni", "toscAno", "ocEano", "indiAno", "balzAno", "campAno", "gabbiAno", "metAno", "divAno",
            "vulcAno", "sultAno", "nostrAno", "triggiAno", "celentAno", "mezzAno", "autOnomo", "monoUso",
            "paUra", "fenIci", "uffIci", "sacrifIci", "amIci", "antIchi", "stupEndo", "stabilIto",
            "prestabilIto", "uscIta", "altEro", "movIda", "condUce", "genocIdi",
        ]);
    }
    #[test]
    fn listed_stems_and_verbs() {
        stressed_letter(&[
            "cUlmina", "contAmina", "gErmina", "disAmina", "grAndine", "rOndine", "mAcina", "riOrdina", "Udine",
            "Acino", "rIdersi", "rAdersi", "rOdersi", "tOrcersi", "discUterne", "prEmerlo", "invAderlo",
            "distInguersi", "lavOrano", "consIderano", "trOvano", "aspEttano", "Indicano", "consIgliano",
            "cAmbiano", "stUdiano", "Indichino", "vAlvola", "prezzEmolo", "stImolo", "capEzzolo", "tOllerano",
            "Ospitano", "rEcitano", "dAvano", "adOttano", "Obbligano", "nAvigano", "cOllocano", "allAgano",
            "Inquinano", "Educano", "astrOnomi",
        ]);
    }
    /// FIXED is read by binary search: an entry out of order is silently never found
    #[test]
    fn fixed_table_is_sorted() {
        assert!(super::FIXED.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn basics() {
        let it = Italian::load(None);
        for (w, p) in [
            ("casa", "kˈaza"),
            ("pizza", "pˈitsːa"),
            ("città", "ʧitːˈa"),
            ("gnocchi", "ɲˈɔkːɪ"),
            ("figlio", "fˈiʎo"),
            ("ciao", "ʧˈao"),
            ("chiave", "kjˈave"),
            ("quando", "kwˈando"),
            ("acqua", "ˈakːwa"),
            ("università", "ʊniversitˈa"), ("amici", "amˈiʧɪ"), ("telefono", "telˈɛfono"),
            ("perché", "perkˈe"),
            ("sbaglio", "zbˈaʎo"),
            ("bello", "bˈɛllo"),
            ("nessun", "nessˈun"), ("rimane", "rimˈane"), ("rimani", "rimˈanɪ"), ("averla", "avˈerla"), ("messe", "mˈesse"), ("fatiche", "fatˈike"), ("ricerche", "riʧˈerke"), ("occupa", "ˈɔkːʊpa"),
        ] {
            assert_eq!(it.word(w), p, "{w}");
        }
    }

    #[test]
    fn stems_agree_with_their_lists() {
        let open = [super::WORD_OPEN, super::WORD_OPEN_DEV, super::WORD_OPEN_OWN];
        let closed = [super::WORD_CLOSED, super::WORD_CLOSED_DEV, super::WORD_CLOSED_OWN];
        for s in open.iter().chain(&closed).flat_map(|l| l.split(' ')) {
            for s in [s, s.get(1..).unwrap_or("")].into_iter().filter(|s| s.len() > 1) {
                let has = |l: &[&str]| l.iter().any(|l| l.contains(&format!(" {s} ")));
                assert_eq!(super::stem_quality(s), if has(&open) { Some(true) } else { has(&closed).then_some(false) }, "{s}");
            }
        }
    }
}
