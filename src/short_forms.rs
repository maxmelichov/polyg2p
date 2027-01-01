//! Short forms that stand before or after a name, where the text shows what they mean: `R. Augusta, 500` (rua), `14 r. de Rivoli` (rue),
//! `D. João` (dom), `S. Maria` (santa), `na ul. Długiej` (ulicy), `св. Анны` (святой). `norm::abbrev_ctx` and `norm::bare_pass` ask here
//! after their own rules; the forms with one meaning are in the tables of norm.rs.
//!
//! A form that is also an initial, a unit or an ordinary word is read only with what the comment beside it names, and stays as it is
//! elsewhere. A noun or adjective that declines takes the case of the preposition before it or of the name after it.
//!
//! Meanings: the Wiktionary entry of each short form (its own language's, else the English one), the lists of the French and Italian Wiktionary and
//! of the Portuguese Wikipedia; 129 of 177 forms are there with this meaning. The others are plain spellings of streets, titles and floors that
//! those pages do not have: fr imp. ét., es pl. gta. urb. Ilmo. ud. Pº, it gen. col. P.za, nl gen. -str. -pl., sv S:t tr., da Sct. tv. th., hr cca d.o.o.,
//! uk св. пл. просп., ro șos. B-dul, tr Sk. Bulv. and the like.

use crate::cursor::Cursor;
use crate::Lang;

/// The languages whose tables are read word by word (lib.rs); of the text pass they take only the rules of this file.
pub(crate) fn only_here(lang: Lang) -> bool {
    matches!(lang.base(), Lang::Fr | Lang::Pt | Lang::Es | Lang::It | Lang::De | Lang::Sv | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Bg | Lang::Mk)
}

/// Titles, streets and firms before a name: `key=word`. A small particle may stand between them (Pç. da Sé, rte de Lyon).
#[rustfmt::skip]
fn before_name(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "pl=place rte=route imp=impasse chem=chemin fg=faubourg fbg=faubourg gal=général gén=général cdt=commandant sté=société mgr=monseigneur sts=saints stes=saintes mlles=mesdemoiselles drs=docteurs",
        Lang::Pt => "pç=praça pça=praça rod=rodovia trav=travessa tv=travessa estr=estrada lgo=largo eng=engenheiro enga=engenheira exmo=excelentíssimo exma=excelentíssima ilmo=ilustríssimo ilma=ilustríssima dna=dona pe=padre gen=general cel=coronel srs=senhores sras=senhoras drs=doutores dras=doutoras cia=companhia",
        Lang::Es => "pza=plaza plza=plaza pl=plaza ctra=carretera gta=glorieta urb=urbanización excmo=excelentísimo excma=excelentísima ilmo=ilustrísimo ilma=ilustrísima dres=doctores dras=doctoras sras=señoras cnel=coronel",
        Lang::It => "sta=santa spett=spettabile gen=generale col=colonnello cav=cavalier mons=monsignor rev=reverendo",
        Lang::De => "fam=Familie fa=Firma",
        Lang::Nl => "ds=dominee fam=familie",
        Lang::Sv => "ing=ingenjör",
        Lang::Da => "sct=sankt ing=ingeniør kgl=kongelige",
        Lang::Nb => "ing=ingeniør kgl=kongelige",
        Lang::Pl => "inż=inżynier płk=pułkownik kpt=kapitan abp=arcybiskup kard=kardynał",
        Lang::Cs => "plk=plukovník mudr=doktor judr=doktor phdr=doktor rndr=doktor mvdr=doktor thdr=doktor paeddr=doktor",
        Lang::Sk => "plk=plukovník prof=profesor doc=docent ing=inžinier mgr=magister mudr=doktor judr=doktor phdr=doktor rndr=doktor mvdr=doktor thdr=doktor paeddr=doktor",
        Lang::Hu => "özv=özvegy",
        Lang::Ro => "șos=șoseaua şos=șoseaua col=colonel gen=general",
        Lang::Tr => "hz=hazreti müh=mühendis",
        Lang::Id => "gg=gang hj=hajah ny=nyonya tn=tuan",
        _ => "",
    }
}

/// Small words between a street and its name.
fn particle(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Fr => matches!(w, "de" | "du" | "des" | "d" | "la" | "le" | "les"),
        Lang::Pt => matches!(w, "de" | "da" | "do" | "das" | "dos"),
        Lang::Es => matches!(w, "de" | "del"),
        _ => false,
    }
}

struct Place<'a> {
    c: &'a [char],
    i: usize,
    after: usize,
}

impl Place<'_> {
    fn raw(&self) -> char {
        self.c[self.i]
    }
    /// The word before, in small letters, when only a space, a hyphen or an apostrophe is between.
    fn prev(&self) -> String {
        let mut k = self.i;
        while k > 0 && self.c[k - 1] == ' ' {
            k -= 1;
        }
        self.c[Cursor(self.c).letters_start(k)..k].iter().flat_map(|c| c.to_lowercase()).collect()
    }
    /// The last sign before that is no space.
    fn before(&self) -> Option<char> {
        self.c[..self.i].iter().rev().find(|c| **c != ' ').copied()
    }
    /// Novák s.r.o.; Novák, s.r.o.
    fn after_name(&self) -> bool {
        let w: Vec<char> = self.c[..self.i].iter().rev().skip_while(|c| matches!(c, ' ' | ',')).take_while(|c| c.is_alphabetic()).copied().collect();
        w.len() > 1 && w.last().is_some_and(|c| c.is_uppercase())
    }
    /// in Köln, bei Wien: the name before is a place.
    fn in_place(&self) -> bool {
        let t: String = self.c[self.i.saturating_sub(60)..self.i].iter().collect();
        matches!(t.split_whitespace().rev().nth(1), Some("in" | "bei" | "nahe" | "aus"))
    }
    /// J. S. Bach
    fn after_initial(&self) -> bool {
        let mut t = self.c[..self.i].iter().rev().skip_while(|c| **c == ' ');
        t.next() == Some(&'.') && t.next().is_some_and(|c| c.is_alphabetic()) && !t.next().is_some_and(|c| c.is_alphabetic())
    }
    fn after_number(&self) -> bool {
        self.before().is_some_and(|c| c.is_ascii_digit())
    }
    /// 3e, 3er, 3º, 3. before the form.
    fn after_ordinal(&self) -> bool {
        let t: Vec<char> = self.c[..self.i].iter().rev().skip_while(|c| **c == ' ').take(4).copied().collect();
        let k = t.iter().position(char::is_ascii_digit);
        k.is_some_and(|k| (1..=2).contains(&k) && t[..k].iter().all(|c| matches!(c, 'e' | 'r' | '\u{1d49}' | 'º' | 'ª' | '°' | 'o' | 'a' | '.')))
    }
    fn start(&self) -> usize {
        self.after + self.c[self.after.min(self.c.len())..].iter().take_while(|c| **c == ' ').count()
    }
    fn next(&self) -> String {
        self.c[self.start().min(self.c.len())..].iter().take_while(|c| c.is_alphabetic()).collect()
    }
    fn digit_next(&self) -> bool {
        self.c.get(self.start()).is_some_and(char::is_ascii_digit)
    }
    /// de Rivoli, da Sé, de la Paix: small words, then a name (3 r. de retard is none).
    fn of_name(&self, lang: Lang) -> bool {
        let rest: String = self.c[self.start().min(self.c.len())..].iter().take(40).collect();
        let mut words = rest.split([' ', '\'', '’']);
        words.next().is_some_and(|w| particle(lang, w)) && words.find(|w| !particle(lang, w)).is_some_and(|w| w.starts_with(char::is_uppercase))
    }
    /// A name of two letters or more; an initial is none.
    fn name(&self) -> bool {
        let w = self.next();
        w.starts_with(char::is_uppercase) && w.chars().nth(1).is_some_and(char::is_lowercase)
    }
    /// gen. Anders, gen. Władysław Anders: `gen` is a word of its own too (the gene), so with a first name or the ending of a family name.
    fn general(&self) -> bool {
        let w = self.next();
        let k = self.start() + w.chars().count();
        const ENDS: &[&str] = &["ski", "skiego", "skim", "cki", "ckiego", "ckim", "icz", "icza", "ák", "áka", "ákem", "ský", "ského", "cký", "ckého", "ов", "ова", "ову", "овым", "ев", "ева", "еву", "евым", "ин", "ина", "ину", "иным", "ский", "ского", "ским", "енко"];
        self.name() && (self.c.get(k) == Some(&' ') && self.c.get(k + 1).is_some_and(|c| c.is_uppercase()) && self.c.get(k + 2).is_some_and(|c| c.is_lowercase()) || w.chars().count() > 4 && ENDS.iter().any(|e| w.ends_with(e)))
    }
    /// `Augusta, 500`, `Roma 5`: a name of one to four words and a number of a house.
    fn address(&self) -> bool {
        let mut k = self.start();
        for _ in 0..4 {
            let e = k + self.c[k.min(self.c.len())..].iter().take_while(|c| c.is_alphabetic()).count();
            if e == k {
                return false;
            }
            let mut z = e + usize::from(self.c.get(e) == Some(&','));
            z += self.c[z.min(self.c.len())..].iter().take_while(|c| **c == ' ').count();
            if self.c.get(z).is_some_and(char::is_ascii_digit) {
                // R. Souza, 45 anos
                let w: String = self.c[z..].iter().skip_while(|c| c.is_ascii_digit() || **c == ' ').take(4).collect();
                return !matches!(w.as_str(), "anos" | "anni");
            }
            if self.c.get(e) != Some(&' ') {
                return false;
            }
            k = e + 1;
        }
        false
    }
    /// The word itself, as written.
    fn written(&self) -> String {
        self.c[self.i..self.after].iter().filter(|c| **c != '.').collect()
    }
}

/// Goethepl. 5, Kerkstr. 5, Storg. 5: the short form of the street is the end of a name before the number of a house.
fn ending(lang: Lang, p: &Place) -> Option<String> {
    let w = p.written();
    if !p.digit_next() && !(lang == Lang::Nl && w.ends_with("pl")) || !w.starts_with(char::is_uppercase) || w.chars().count() < 5 {
        return None;
    }
    let (short, full) = match lang {
        Lang::De if w.ends_with("pl") => ("pl", "platz"),
        Lang::Nl if w.ends_with("str") => ("str", "straat"),
        Lang::Nl if w.ends_with("pl") => ("pl", "plein"),
        // (Göteborg. 5 personer ends a sentence)
        Lang::Sv if w == "Storg" || w.ends_with("sg") || w.ends_with("ngg") => ("g", "gatan"),
        Lang::Nb if w.ends_with("gt") => ("gt", "gata"),
        _ => return None,
    };
    Some(format!("{}{full}", w.strip_suffix(short)?))
}

#[derive(Clone, Copy)]
enum Case {
    N,
    G,
    D,
    A,
    I,
    L,
}

/// The case the preposition asks for; `next` decides between place and direction where an adjective shows it.
fn case(lang: Lang, prev: &str, next: &str) -> Option<Case> {
    use Case::*;
    let (genitive, dat, acc, ins, loc): (&str, &str, &str, &str, &str) = match lang {
        Lang::Pl => ("do od z ze u obok koło dla wzdłuż spod znad naprzeciw", "ku", "przez", "przed nad pod za między", "na w we przy po o"),
        Lang::Cs => ("do od z ze u vedle kolem podél", "k ke proti", "přes", "před za nad pod mezi", "na v ve po o při"),
        Lang::Sk => ("do od z zo u vedľa okolo pozdĺž", "k ku proti", "cez", "pred za nad pod medzi", "na v vo po o pri"),
        Lang::Sl => ("do od iz z s blizu okoli", "k proti", "čez", "pred za nad pod med", "na v po o pri"),
        Lang::Uk => ("до від з із зі біля коло вздовж", "", "через", "перед за над під між", "на в у по при"),
        _ => ("do od iz s sa kod oko preko blizu duž", "prema k ka", "kroz niz uz", "pred nad pod", "na u po o pri"),
    };
    let has = |l: &str| l.split(' ').any(|x| x == prev) && !prev.is_empty();
    // na ulicę Długą, na ulici Dlouhou
    let to = match lang { Lang::Pl => "ą", Lang::Cs => "ou", Lang::Sk => "ú", _ => "\n" };
    if has(genitive) { Some(G) } else if has(dat) { Some(D) } else if has(acc) { Some(A) } else if has(ins) { Some(I) } else if has(loc) { Some(if next.ends_with(to) { A } else { L }) } else { None }
}

/// Streets, squares and the like, in the order of `Case`.
#[rustfmt::skip]
fn street(lang: Lang, key: &str) -> Option<[&'static str; 6]> {
    Some(match (lang, key) {
        (Lang::Pl, "ul") => ["ulica", "ulicy", "ulicy", "ulicę", "ulicą", "ulicy"],
        (Lang::Pl, "al") => ["aleja", "alei", "alei", "aleję", "aleją", "alei"],
        (Lang::Pl, "pl") => ["plac", "placu", "placowi", "plac", "placem", "placu"],
        (Lang::Pl, "os") => ["osiedle", "osiedla", "osiedlu", "osiedle", "osiedlem", "osiedlu"],
        (Lang::Pl, "woj") => ["województwo", "województwa", "województwu", "województwo", "województwem", "województwie"],
        (Lang::Cs, "ul") => ["ulice", "ulice", "ulici", "ulici", "ulicí", "ulici"],
        (Lang::Cs, "nám") => ["náměstí", "náměstí", "náměstí", "náměstí", "náměstím", "náměstí"],
        (Lang::Cs, "tř") => ["třída", "třídy", "třídě", "třídu", "třídou", "třídě"],
        (Lang::Sk, "ul") => ["ulica", "ulice", "ulici", "ulicu", "ulicou", "ulici"],
        (Lang::Sk, "nám") => ["námestie", "námestia", "námestiu", "námestie", "námestím", "námestí"],
        (Lang::Sl, "ul") => ["ulica", "ulice", "ulici", "ulico", "ulico", "ulici"],
        (Lang::Hr | Lang::Sr | Lang::Bs, "ul") => ["ulica", "ulice", "ulici", "ulicu", "ulicom", "ulici"],
        (Lang::Hr | Lang::Bs, "av") => ["avenija", "avenije", "aveniji", "aveniju", "avenijom", "aveniji"],
        (Lang::Uk, "вул") => ["вулиця", "вулиці", "вулиці", "вулицю", "вулицею", "вулиці"],
        (Lang::Uk, "просп") => ["проспект", "проспекту", "проспекту", "проспект", "проспектом", "проспекті"],
        (Lang::Uk, "пл") => ["площа", "площі", "площі", "площу", "площею", "площі"],
        (Lang::Uk, "бульв") => ["бульвар", "бульвару", "бульвару", "бульвар", "бульваром", "бульварі"],
        _ => return None,
    })
}

/// `saint` in the gender and case of the name after it: masculine then feminine, in the order of `Case`; the names of women by their stems,
/// and the names of men that end like those of women.
struct Saint {
    forms: [&'static str; 12],
    women: &'static str,
    men: &'static str,
}

#[rustfmt::skip]
fn saint(lang: Lang) -> Option<Saint> {
    Some(match lang {
        Lang::Pl => Saint {
            forms: ["święty", "świętego", "świętemu", "świętego", "świętym", "świętym", "święta", "świętej", "świętej", "świętą", "świętą", "świętej"],
            women: "ann barbar mari katarzyn elżbiet teres jadwig king faustyn rit łucj agnieszk małgorzat klar urszul zofi helen weronik monik cecyli rozali agat dorot brygid joann magdalen rodzin trójc",
            men: "jerzy antoni idzi ignacy walenty wincenty bonifacy hilary",
        },
        Lang::Cs => Saint {
            forms: ["svatý", "svatého", "svatému", "svatého", "svatým", "svatém", "svatá", "svaté", "svaté", "svatou", "svatou", "svaté"],
            women: "ann barbor mari kateřin ludmil anežk alžbět terezi veronik markét voršil uršul luci zdislav cecíli helen magdalén trojic rodin", men: "jiří",
        },
        Lang::Sk => Saint {
            forms: ["svätý", "svätého", "svätému", "svätého", "svätým", "svätom", "svätá", "svätej", "svätej", "svätú", "svätou", "svätej"],
            women: "ann barbor mári katarín ľudmil alžbet terézi veronik margarét uršul luci cecíli helen magdalén trojic rodin", men: "juraj",
        },
        Lang::Sl => Saint {
            forms: ["sveti", "svetega", "svetemu", "svetega", "svetim", "svetem", "sveta", "svete", "sveti", "sveto", "sveto", "sveti"],
            women: "an barbar marij katarin elizabet terezij uršul lucij cecilij helen neaž marjet trojic družin", men: "luka matija",
        },
        Lang::Hr | Lang::Bs | Lang::Sr => Saint {
            forms: ["sveti", "svetog", "svetom", "svetog", "svetim", "svetom", "sveta", "svete", "svetoj", "svetu", "svetom", "svetoj"],
            women: "an marij katarin barbar lucij jelen klar magdalen cecilij agat eufemij nedjelj nedelj petk marin terez trojic obitelj", men: "luka nikola ilija sava toma",
        },
        Lang::Uk => Saint {
            forms: ["святий", "святого", "святому", "святого", "святим", "святому", "свята", "святої", "святій", "святу", "святою", "святій"],
            women: "анн марі варвар катерин софі ольг параскев олен тетян терез трійц", men: "ілля лука хома микита сава",
        },
        Lang::Ru => Saint {
            forms: ["святой", "святого", "святому", "святого", "святым", "святом", "святая", "святой", "святой", "святую", "святой", "святой"],
            women: "анн мари марин варвар екатерин софи ольг параскев елен татьян нин ксени матрон терез троиц", men: "илья лука фома никита савва",
        },
        _ => return None,
    })
}

fn saint_before(lang: Lang, name: &str) -> Option<&'static str> {
    use Case::*;
    let s = saint(lang)?;
    // Св. Писание: neither
    if name.ends_with("ние") {
        return None;
    }
    let w = if matches!(lang, Lang::Hr | Lang::Bs | Lang::Sr) { crate::dates::latin(name).to_lowercase() } else { name.to_lowercase() };
    let ends = |l: &str| l.split(' ').any(|e| w.ends_with(e));
    let woman = s.women.split(' ').filter_map(|x| w.strip_prefix(x)).find(|r| r.chars().count() <= 2 && r.starts_with(|c: char| "aeiouyąęěéíúäôаяеиіїоуюыє".contains(c)));
    if let Some(r) = woman {
        let k = match r {
            "a" | "а" | "я" => N,
            "ą" | "ою" | "ею" | "єю" | "ou" | "om" => I,
            "ę" | "u" | "у" | "ю" => A,
            "o" => A,
            // sl hr: i is the dative
            "i" if matches!(lang, Lang::Sl | Lang::Hr | Lang::Bs | Lang::Sr) => D,
            "і" => D,
            "е" | "ie" | "ě" => L,
            _ => G,
        };
        return Some(s.forms[6 + k as usize]);
    }
    let k = if s.men.split(' ').any(|m| m == w) {
        N
    } else if ends(match lang { Lang::Pl => "em ym im", Lang::Cs => "em ím", Lang::Uk => "ом ем єм", Lang::Ru => "ом ем ём", _ => "om em" }) {
        I
    } else if ends(match lang { Lang::Pl => "owi emu", Lang::Cs => "ovi", Lang::Sk => "ovi", Lang::Uk => "ові еві єві у ю", Lang::Ru => "у ю", _ => "u" }) {
        D
    } else if ends(match lang { Lang::Pl => "a ego", Lang::Cs => "a e ho", Lang::Sk => "a", Lang::Uk | Lang::Ru => "а я и ы", _ => "a e" }) {
        G
    } else if ends("е і ie") {
        L
    } else {
        N
    };
    Some(s.forms[k as usize])
}

/// Does the form stand after its name or number, so that a capital after its period can open a sentence?
pub(crate) fn closes(lang: Lang, key: &str, c: &[char], i: usize) -> bool {
    let p = Place { c, i, after: i };
    let small = c[i].is_lowercase();
    // 5 os. (persons), os. Piastów; tem uma cia. Pedro também; je suis au chem. Paul aussi
    p.after_number() && (lang, key) == (Lang::Pl, "os")
        || small && (lang, key) == (Lang::Pt, "cia") && p.prev() == "uma"
        || small && (lang, key) == (Lang::Fr, "chem") && p.prev() == "au"
        || matches!((lang.base(), key), (Lang::Fr, "éd" | "ét" | "ex") | (Lang::Pt, "and") | (Lang::Es, "ud" | "uds") | (Lang::De, "e.v") | (Lang::Sv, "tr") | (Lang::Da, "tv" | "th") | (Lang::Nb, "etg")
        | (Lang::Pl, "o.o" | "p" | "tel") | (Lang::Hu, "u" | "o") | (Lang::Tr, "sok" | "sk" | "bulv" | "mah" | "şti" | "a.ş") | (_, "s.r.o" | "d.o.o"))
}

/// What a single letter names: taglia S, grupo S.
const LABELS: &[&str] = &["taglia", "gruppo", "lettera", "classe", "tipo", "tamanho", "grupo", "letra", "talla", "clase", "vitamina", "punto", "ponto", "serie", "série"];

/// san, santa, santo, sant' before the given name of a saint (small letters), as churches and towns are named after them; `None` before any
/// other name. Names that are more often those of families (Romano, Leone, Martín) are left out.
#[rustfmt::skip]
fn saint_name(lang: Lang, w: &str) -> Option<&'static str> {
    let (women, men) = match lang {
        Lang::It => (
            "maria anna lucia chiara caterina cecilia agata agnese barbara rita rosalia teresa elisabetta margherita marta maddalena monica giulia giustina cristina prassede pudenziana sabina susanna croce sofia \
             eufemia elena felicita irene marina orsola brigida veronica francesca",
            "marco pietro paolo giovanni giuseppe antonio agostino andrea luca matteo mattia tommaso giacomo filippo bartolomeo simone stefano lorenzo francesco domenico benedetto bernardo bernardino ambrogio martino \
             nicola nicolò giorgio michele gabriele raffaele gennaro gaetano vito rocco sebastiano biagio carlo luigi ignazio leonardo silvestro gregorio girolamo clemente callisto vincenzo vitale zeno donato siro \
             pancrazio pantaleone cristoforo cosimo damiano gimignano petronio apollinare ilario eustorgio bonaventura alfonso ivo isidoro angelo ubaldo eligio elia onofrio egidio alessandro marino remo daniele severo \
             severino salvatore felice giusto spirito",
        ),
        Lang::Pt => (
            "maria ana inês isabel luzia clara catarina rita teresa bárbara cecília marta margarida helena mónica mônica cruz apolónia apolônia eulália quitéria",
            "joão paulo pedro josé bento vicente tomé tomás tiago miguel francisco sebastião jorge martinho mateus marcos lucas luís bernardo bernardino domingos gonçalo lourenço mamede nicolau roque salvador cristóvão \
             caetano carlos brás bartolomeu filipe félix gabriel rafael gregório jerónimo jerônimo julião cosme simão antónio antônio agostinho andré amaro inácio estêvão elias onofre expedito tirso",
        ),
        _ => (
            "ana maría isabel lucía clara catalina rita teresa bárbara cecilia marta margarita elena mónica cruz eulalia inés águeda",
            "juan pedro pablo josé antonio agustín andrés mateo marcos lucas luis miguel francisco sebastián jorge vicente isidro fernando lorenzo nicolás roque salvador cristóbal carlos blas bartolomé felipe félix \
             gabriel rafael gregorio jerónimo julián cosme simón ignacio ildefonso esteban benito bernardo pancracio valentín millán telmo javier fermín domingo tomás toribio",
        ),
    };
    let has = |l: &str| l.split_whitespace().any(|x| x == w);
    let vowel = w.starts_with(['a', 'e', 'i', 'o', 'u', 'á', 'é', 'í', 'ó', 'ú', 'â', 'ê']);
    if has(women) {
        return Some(if lang == Lang::It && vowel { "sant'" } else { "santa" });
    }
    has(men).then_some(match lang {
        Lang::It if vowel => "sant'",
        Lang::It if matches!(w, "stefano" | "spirito") => "santo",
        Lang::Pt if vowel || matches!(w, "tirso" | "tomás") => "santo",
        Lang::Pt => "são",
        Lang::Es if matches!(w, "domingo" | "tomás" | "toribio") => "santo",
        _ => "san",
    })
}

/// `р.` after `w` is a river, in the case that `w` asks for; `None` after anything else: 5 млн р. is money.
fn river(w: &str) -> Option<&'static str> {
    const PART: [&str; 14] = ["длин", "ширин", "глубин", "берег", "долин", "бассейн", "усть", "исток", "приток", "русл", "мост", "течени", "пойм", "дельт"];
    Some(match w {
        "на" | "в" | "по" | "к" => "реке",
        "через" | "за" => "реку",
        "у" | "вдоль" | "от" | "до" | "из" | "с" => "реки",
        "над" => "рекой",
        "и" => "река",
        _ if PART.iter().any(|s| w.starts_with(s)) => "реки",
        _ => return None,
    })
}

/// The short form `key` (small letters, without its last period) at `i..after`.
pub(crate) fn read(lang: Lang, key: &str, c: &[char], i: usize, after: usize) -> Option<String> {
    let lang = lang.base();
    let p = Place { c, i, after };
    let some = |w: &str| Some(w.to_string());
    // onet.pl.
    if i > 0 && matches!(c[i - 1], '.' | '/' | '@' | '_') {
        return None;
    }
    if let Some(w) = ending(lang, &p) {
        return Some(w);
    }
    let name = p.name();
    let small = p.next();
    let street_of = p.of_name(lang);
    if (name || street_of) && !p.after_number()
        || name && matches!((lang, key), (Lang::Fr | Lang::Es, "pl" | "pza" | "rte" | "imp" | "chem"))
        || street_of && lang == Lang::Fr
    {
        if let Some((_, w)) = before_name(lang).split(' ').filter_map(|x| x.split_once('=')).find(|x| x.0 == key) {
            // it "col", ro "gen": also words, so only as a title before the name: il col. Rossi; pt "pe" is a foot elsewhere
            let word = matches!((lang, key), (Lang::It, "col" | "sta") | (Lang::Ro, "gen" | "col") | (Lang::Pt, "pe" | "tv")) && !p.raw().is_uppercase() && !matches!(p.prev().as_str(), "il" | "al" | "del" | "dal");
            // au pl. is the plural, le gal the unit: place is feminine, a general has an article before him
            let word = word
                || matches!((lang, key), (Lang::Fr | Lang::Es, "pl")) && !p.raw().is_uppercase() && !p.after_number() && p.before() != Some(',') && !matches!(p.prev().as_str(), "la" | "une" | "una")
                || (lang, key) == (Lang::Fr, "gal") && !p.raw().is_uppercase() && !matches!(p.prev().as_str(), "le" | "du" | "au");
            if !word && (name || !matches!(lang, Lang::Fr) || !matches!(key, "gal" | "gén" | "mgr")  || small == "de") {
                return some(w);
            }
        }
    }
    let prev = p.prev();
    let (prev, upper) = (prev.as_str(), p.raw().is_uppercase());
    match (lang, key) {
        // 14 r. de Rivoli
        (Lang::Fr, "r") if !upper && p.after_number() && (name || street_of) => some("rue"),
        // la 2e éd.; éd. Gallimard
        (Lang::Fr, "éd") => some(if name && !p.after_ordinal() && !p.after_number() { "éditions" } else { "édition" }),
        (Lang::Fr, "ét") if p.after_ordinal() => some("étage"),
        // 3 ex. du livre; par ex. is in the table
        (Lang::Fr, "ex") if p.after_number() => some(if c[..i].iter().rev().skip_while(|c| **c == ' ').nth(1).is_some_and(char::is_ascii_digit) || p.before() != Some('1') { "exemplaires" } else { "exemplaire" }),
        // na R. Augusta, R. Augusta, 500; R. Souza is a person
        (Lang::Pt, "r" | "al") if upper && (name || street_of) && (matches!(prev, "na" | "da" | "à" | "pela" | "nesta" | "nessa" | "a") && key == "al" || matches!(prev, "na" | "da" | "à" | "pela" | "nesta" | "nessa") || p.address()) => {
            some(if key == "r" { "rua" } else { "alameda" })
        }
        // D. João, D. Maria, a D. Rosa; D. Silva is a person, vitamina D. ends a sentence
        (Lang::Pt, "d")
            if upper && name && !p.after_initial()
                && (prev.is_empty()
                    || matches!(
                        prev,
                        "o" | "a" | "os" | "as" | "de" | "do" | "da" | "ao" | "à" | "com" | "por" | "pelo" | "pela" | "e" | "que" | "para" | "em" | "no" | "na" | "sobre" | "entre" | "segundo" | "rei" | "rainha" | "imperador"
                            | "imperatriz" | "príncipe" | "princesa" | "infante" | "infanta" | "bispo" | "arcebispo" | "filho" | "filha" | "irmão" | "irmã" | "pai" | "mãe"
                    )) =>
        {
            const DOM: &[&str] = &["joão", "pedro", "manuel", "afonso", "henrique", "sebastião", "dinis", "fernando", "luís", "carlos", "josé", "miguel", "duarte", "sancho", "antónio", "antônio"];
            const DONA: &[&str] = &["maria", "teresa", "leopoldina", "inês", "amélia", "carlota", "isabel", "leonor", "beatriz", "catarina", "filipa", "luísa", "ana", "joana", "rosa", "estefânia"];
            let w = small.to_lowercase();
            if DOM.contains(&w.as_str()) || matches!(prev, "rei" | "imperador" | "príncipe" | "infante" | "bispo" | "arcebispo") {
                some("dom")
            } else if DONA.contains(&w.as_str()) || matches!(prev, "rainha" | "imperatriz" | "princesa" | "infanta") || matches!(prev, "a" | "à" | "da" | "na" | "pela") && w.ends_with('a') {
                some("dona")
            } else {
                None
            }
        }
        (Lang::Pt, "ap" | "apto") if p.digit_next() => some("apartamento"),
        (Lang::Pt, "and") if p.after_ordinal() || p.after_number() => some("andar"),
        // 3 uds.
        (Lang::Es, "ud" | "uds") if p.after_number() => some(if key == "ud" { "unidad" } else { "unidades" }),
        // S. Marco, S. João, S. Juan, in V. S. Marco; S. Rossi is a person, 5 s. are seconds
        (Lang::It | Lang::Pt | Lang::Es, "s") if name && (upper || !p.after_number()) && (!p.after_initial() || lang == Lang::It && c[..i].ends_with(&['V', '.', ' '])) && !LABELS.contains(&prev) => saint_name(lang, &small.to_lowercase()).map(String::from),
        // in V. Roma, V. Roma 5; V. Rossi is a person
        (Lang::It, "v") if upper && name && p.address() => some("via"),
        // v. sopra, v. p. 12, V. Art. 5; Marco V. ha detto is an initial, 220 V. are volts
        (Lang::It, "v")
            if (p.digit_next() || small.starts_with(char::is_lowercase) || matches!(small.as_str(), "Pag" | "Cap" | "Art" | "Fig" | "Nota" | "Sopra"))
                && !(upper && (p.after_name() || p.after_number())) && !p.after_initial() && !(upper && LABELS.contains(&prev)) =>
        {
            some("vedi")
        }
        // l'Ing. Rossi
        (Lang::It, "ing" | "avv" | "arch") if name && p.before().is_some_and(|c| matches!(c, '\'' | '’')) => some(match key { "ing" => "ingegner", "avv" => "avvocato", _ => "architetto" }),
        (Lang::De, "hl") if name => some(match prev { "des" | "dem" | "den" | "vom" | "zum" | "beim" | "am" | "im" | "zur" => "heiligen", _ => "heilige" }),
        (Lang::De, "e.v") => some("eingetragener Verein"),
        // Goethe-Str. 5, Berliner Pl. 5
        (Lang::De, "str") if p.before() == Some('-') => some("Straße"),
        (Lang::De, "pl") if upper && p.digit_next() && prev.chars().count() > 3 => some("Platz"),
        // Müller, geb. Schmidt; in Köln geb. Seine Mutter is the end of a sentence; geb. 1950 is in the table
        (Lang::De, "geb") if name && (matches!(p.before(), Some(',' | '(')) || p.after_name() && !p.in_place() && !matches!(small.as_str(), "Er" | "Sie" | "Es" | "Der" | "Die" | "Das" | "Sein" | "Seine" | "Ihr" | "Ihre" | "Ein" | "Eine" | "In" | "Im" | "Am" | "Nach" | "Dort" | "Als" | "Mit" | "Wir" | "Ich")) && !(1..=12).any(|m| crate::norm::month_name(Lang::De, m) == Some(small.as_str())) => some("geborene"),
        (Lang::Nl, "st") if upper && (name || c.get(after) == Some(&'-')) => some("sint"),
        // de H. Maria; H. Jansen is a person
        (Lang::Nl, "h") if upper && name && matches!(prev, "de" | "den" | "der") => some("heilige"),
        // mr. (meester in de rechten); Mr. is also the English one
        (Lang::Nl, "mr") if name => (!upper || !prev.is_empty()).then(|| if upper { "mister" } else { "meester" }.into()),
        // het gen is a word
        (Lang::Nl, "gen") if name && (upper || prev == "de") => some("generaal"),
        (Lang::Sv, "st") if upper && name => some("sankt"),
        // 3 tr. upp
        (Lang::Sv, "tr") if p.after_number() => some("trappor"),
        // Gl. Kongevej
        (Lang::Da, "gl") if upper && name => some("gammel"),
        (Lang::Da, "tv" | "th") if matches!(prev, "sal" | "stuen") => some(if key == "tv" { "til venstre" } else { "til højre" }),
        (Lang::Nb, "etg") => some("etasje"),
        (Lang::Pl, "os") if p.after_number() => some(match c[..i].iter().rev().skip_while(|c| **c == ' ').take(2).collect::<Vec<_>>()[..] {
            ['1', x] if !x.is_ascii_digit() => "osoba",
            ['2'..='4', x] if *x != '1' => "osoby",
            _ => "osób",
        }),
        (Lang::Pl, "hab") if prev == "dr" || prev == "doktor" => some("habilitowany"),
        (Lang::Pl, "sp") if small == "z" => some("spółka"),
        (Lang::Pl, "o.o") if prev == "z" => some("ograniczoną odpowiedzialnością"),
        (Lang::Pl, "tel") if matches!(prev, "nr" | "numer" | "numeru") => some("telefonu"),
        (Lang::Pl, "gen") if p.general() => some("generał"),
        (Lang::Cs | Lang::Sk, "gen") if p.general() => some("generál"),
        (Lang::Ru, "ген") if p.general() => some("генерал"),
        // na III p.
        (Lang::Pl, "p") if !upper && p.before().is_some_and(|c| matches!(c, 'I' | 'V' | 'X')) && {
            let k = c[..i].iter().rposition(|c| !matches!(c, 'I' | 'V' | 'X' | ' ')).map_or(0, |k| k + 1);
            Place { c, i: k, after: k }.prev() == "na"
        } => some("piętrze"),
        (Lang::Pl | Lang::Cs | Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Uk, _) if p.next().chars().count() > 1 && (name || key == "woj") && street(lang, &if lang == Lang::Sr { crate::dates::latin(key) } else { key.to_string() }).is_some() => {
            let w = small.to_lowercase();
            // Al. Jerozolimskie, w Al. Jerozolimskich
            let forms = if (lang, key) == (Lang::Pl, "al") && ["kich", "skie", "ckie", "wych"].iter().any(|e| w.ends_with(e)) {
                ["aleje", "alei", "alejom", "aleje", "alejami", "alejach"]
            } else {
                street(lang, &if lang == Lang::Sr { crate::dates::latin(key) } else { key.to_string() })?
            };
            // mieszkańcy ul. Długiej, woj. śląskiego
            let by_name = || match lang {
                Lang::Pl if w.ends_with("ej") || w.ends_with("ego") => Case::G,
                Lang::Cs if w.ends_with("ho") => Case::G,
                Lang::Sk if w.ends_with("ej") || w.ends_with("ho") => Case::G,
                _ => Case::N,
            };
            some(forms[case(lang, prev, &w).unwrap_or_else(by_name) as usize])
        }
        (_, "sv" | "св" | "św") if name && saint(lang).is_some() => saint_before(lang, &small).map(String::from),
        (Lang::Cs, "s.r.o") if p.after_name() => some("společnost s ručením omezeným"),
        (Lang::Sk, "s.r.o") if p.after_name() => some("spoločnosť s ručením obmedzeným"),
        (Lang::Hr | Lang::Bs, "d.o.o") if p.after_name() => some("društvo s ograničenom odgovornošću"),
        // св. Анна, св. София
        (Lang::Bg | Lang::Mk, "св") if name && small.ends_with(['а', 'я']) && !matches!(small.as_str(), "Никола" | "Илия" | "Лука" | "Тома" | "Сава" | "Козма" | "Наума") => some("света"),
        // театр им. Горького: им is also the pronoun, so only after an institution
        (Lang::Ru, "им") if name || small.chars().count() == 1 => {
            const NAMED: &[&str] = &[
                "театр", "музе", "институт", "университет", "академи", "завод", "школ", "библиотек", "парк", "площад", "улиц", "дворец", "дворц", "центр", "больниц", "госпитал", "консерватори", "филармони", "стадион",
                "фабрик", "колхоз", "совхоз", "обществ", "училищ", "гимнази", "лице", "конкурс", "преми", "медал", "цирк", "клуб", "зал", "фонд", "станци", "шахт", "комбинат", "обсерватори", "студи", "киностуди",
                "ансамбл", "хор", "оркестр", "кафедр", "лаборатори", "аэропорт",
            ];
            NAMED.iter().any(|n| prev.starts_with(n)).then(|| "имени".into())
        }
        // в пос. Мирный, оз. Байкал, р. Волга (5 р. is money), на ст. Лесная
        (Lang::Ru, "пос") if name => some("посёлок"),
        (Lang::Ru, "оз") if name => some("озеро"),
        (Lang::Ru, "р") if name && !upper => river(prev).map(|w| if matches!(prev, "в" | "на") && small.ends_with(['у', 'ю']) { "реку" } else { w }.into()),
        (Lang::Ru, "ст") if name && !upper && matches!(prev, "на" | "до" | "от" | "из" | "со" | "у") => some("станция"),
        (Lang::Ru, "корп") if p.digit_next() => some("корпус"),
        // корп. 2, стр. 1
        (Lang::Ru, "стр") if p.digit_next() && c[i.saturating_sub(12)..i].windows(4).any(|w| w == ['к', 'о', 'р', 'п']) => some("строение"),
        // Biserica Sf. Nicolae, Sf. Maria
        (Lang::Ro, "sf") if name => some(if small.ends_with('a') && !matches!(small.as_str(), "Toma" | "Luca" | "Sava" | "Mina" | "Nicodima") { "sfânta" } else { "sfântul" }),
        (Lang::Ro, "sc") if p.digit_next() => some("scara"),
        // a Kossuth Lajos u. mellett
        (Lang::Hu, "u") if !upper && !name && {
            let k = c[..i].iter().rposition(|c| *c != ' ').unwrap_or(0);
            let s = Cursor(c).letters_start(k + 1);
            c.get(s).is_some_and(|c| c.is_uppercase()) && k > s
        } => some("utca"),
        // 25. o.; 3. o. is also a class of a school
        (Lang::Hu, "o") if p.after_ordinal() && c[..i].iter().rev().filter(|c| !matches!(c, ' ' | '.')).take_while(|c| c.is_ascii_digit()).count() > 1 && !matches!(c[..i].iter().rev().filter(|c| !matches!(c, ' ' | '.')).take(2).collect::<Vec<_>>()[..], ['0'..='3', '1']) => some("oldal"),
        // Gül Sok., Atatürk Bulv.
        (Lang::Tr, "sok" | "sk") if upper && !prev.is_empty() => some("sokağı"),
        (Lang::Tr, "bulv") => some("bulvarı"),
        (Lang::Tr, "mah") if upper && !prev.is_empty() => some("mahallesi"),
        (Lang::Tr, "ltd") => some("limitet"),
        (Lang::Tr, "şti") => some("şirketi"),
        (Lang::Tr, "a.ş") => some("anonim şirketi"),
        // Bapak H. Ahmad (haji); elsewhere H. can be an initial
        (Lang::Id, "h") if upper && name && matches!(prev, "bapak" | "pak" | "ustaz" | "ustadz" | "almarhum" | "gubernur" | "bupati" | "kiai") => some("haji"),
        (Lang::Id, "telp") => some("telepon"),
        _ => None,
    }
}

/// Forms written without a period: `St Denis`, `Dupont & Cie`, `Pº de la Castellana`, `S:t Eriksplan`, `im 2. OG`. `word` is `c[i..e]`; the
/// words and where the form ends.
pub(crate) fn bare(lang: Lang, word: &str, c: &[char], i: usize, e: usize) -> Option<(&'static str, usize)> {
    let p = Place { c, i, after: e };
    if !matches!(lang.base(), Lang::Fr | Lang::It | Lang::Es | Lang::Sv | Lang::De | Lang::Ro) {
        return None;
    }
    let name = || p.name() && matches!(c.get(e), Some(' ' | '\u{a0}'));
    let hyphen = c.get(e) == Some(&'-') && c.get(e + 1).is_some_and(|x| x.is_uppercase());
    let end = !matches!(c.get(e), Some('-' | '\'' | '’'));
    Some(match (lang.base(), word) {
        (Lang::Fr, "St") if name() || hyphen => ("Saint", e),
        (Lang::Fr, "Ste") if name() || hyphen => ("Sainte", e),
        (Lang::Fr, "Sts") if name() => ("Saints", e),
        (Lang::Fr, "Cie") if end => ("compagnie", e),
        (Lang::Fr, "Sté") if name() => ("société", e),
        (Lang::Fr, "Me") if name() && p.next() != "Too" => ("maître", e),
        (Lang::Fr, "Mgr") if name() => ("monseigneur", e),
        (Lang::Fr, "Pr") if name() => ("professeur", e),
        (Lang::Fr, "Mmes") if end => ("mesdames", e),
        (Lang::Fr, "Mlles") if end => ("mesdemoiselles", e),
        (Lang::Fr, "Drs") if name() => ("docteurs", e),
        (Lang::Fr, "rte") if name() || p.of_name(Lang::Fr) => ("route", e),
        (Lang::Fr, "fg" | "fbg") if name() || p.of_name(Lang::Fr) => ("faubourg", e),
        // i SS. Pietro e Paolo; la SS. Trinità, il SS. Sacramento
        (Lang::It, "SS") if c.get(e) == Some(&'.') => {
            let p = Place { c, i, after: e + 1 };
            let w = p.next();
            let k = p.start() + w.chars().count();
            match w.as_str() {
                "Trinità" | "Annunziata" | "Vergine" | "Concezione" => ("santissima", e + 1),
                "Sacramento" | "Salvatore" | "Crocifisso" | "Redentore" | "Rosario" | "Nome" => ("santissimo", e + 1),
                _ if saint_name(Lang::It, &w.to_lowercase()).is_some() && c[k..].starts_with(&[' ', 'e', ' ']) && c.get(k + 3).is_some_and(|x| x.is_uppercase()) => ("santi", e + 1),
                _ => return None,
            }
        }
        (Lang::Es, "Pº") if name() || p.next() == "de" || p.next() == "del" => ("paseo", e),
        (Lang::Sv, "S" | "s") if c.get(e) == Some(&':') && c.get(e + 1) == Some(&'t') => match c.get(e + 2) {
            Some('a') if !c.get(e + 3).is_some_and(|x| x.is_alphanumeric()) => ("sankta", e + 3),
            Some(' ') | None => ("sankt", e + 2),
            _ => return None,
        },
        // im 2. OG, im EG; die EG is another word
        (Lang::De, "OG" | "EG" | "UG") if p.after_ordinal() || p.prev() == "im" && end && !(c.get(e) == Some(&' ') && c.get(e + 1).is_some_and(|x| x.is_uppercase())) => (match word { "OG" => "Obergeschoss", "EG" => "Erdgeschoss", _ => "Untergeschoss" }, e),
        (Lang::Ro, "B" | "b") if c[e..].starts_with(&['-', 'd', 'u', 'l']) => ("bulevardul", e + 4),
        (Lang::Ro, "P" | "p") if c[e..].starts_with(&['-', 'ț', 'a']) || c[e..].starts_with(&['-', 'ţ', 'a']) => ("piața", e + 3),
        _ => return None,
    })
}
