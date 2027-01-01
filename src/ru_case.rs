//! Russian: the case of a noun that the text writes short (`в г. Москве`, `на ул. Ленина`, `см. стр. 5`, `к № 5`), and prices
//! (`около $15`, `12,50 руб.`).
//!
//! The table of prepositions is a simplification of Русская грамматика 1980, §§ 1657-1658. By § 1657 по and с take three cases, в за
//! между на о под two and the other simple ones one. Left out here: по with the prepositional (по приезде), and with the accusative
//! except in с № 5 по № 10; с with the accusative (с версту); между with the genitive (между двух огней); о with the accusative
//! (о стену). For the pairs that stay (в на, за под, с) the ending of the name decides, since a town name agrees with its `город`
//! (в городе Москве, из города Киева: gramota.ru, Письмовник, "Как склонять географические названия"), then a verb of going in the
//! clause; else в and на say where something is, за and под too, and с where it comes from. A noun without a preposition is the
//! object of a verb before it or depends on a noun before it; all else keeps the nominative.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum C {
    N,
    G,
    D,
    A,
    I,
    L,
}
use C::*;

/// The abbreviated nouns: nominative, genitive, dative, accusative, instrumental, prepositional.
const NOUNS: &[[&str; 6]] = &[
    ["город", "города", "городу", "город", "городом", "городе"],
    ["улица", "улицы", "улице", "улицу", "улицей", "улице"],
    ["площадь", "площади", "площади", "площадь", "площадью", "площади"],
    ["проспект", "проспекта", "проспекту", "проспект", "проспектом", "проспекте"],
    ["переулок", "переулка", "переулку", "переулок", "переулком", "переулке"],
    ["набережная", "набережной", "набережной", "набережную", "набережной", "набережной"],
    ["область", "области", "области", "область", "областью", "области"],
    ["дом", "дома", "дому", "дом", "домом", "доме"],
    ["квартира", "квартиры", "квартире", "квартиру", "квартирой", "квартире"],
    ["страница", "страницы", "странице", "страницу", "страницей", "странице"],
    ["глава", "главы", "главе", "главу", "главой", "главе"],
    ["статья", "статьи", "статье", "статью", "статьёй", "статье"],
    ["пункт", "пункта", "пункту", "пункт", "пунктом", "пункте"],
    ["рисунок", "рисунка", "рисунку", "рисунок", "рисунком", "рисунке"],
    ["таблица", "таблицы", "таблице", "таблицу", "таблицей", "таблице"],
    ["параграф", "параграфа", "параграфу", "параграф", "параграфом", "параграфе"],
    ["номер", "номера", "номеру", "номер", "номером", "номере"],
    ["профессор", "профессора", "профессору", "профессора", "профессором", "профессоре"],
    ["академик", "академика", "академику", "академика", "академиком", "академике"],
    ["генерал", "генерала", "генералу", "генерала", "генералом", "генерале"],
    ["посёлок", "посёлка", "посёлку", "посёлок", "посёлком", "посёлке"],
    ["озеро", "озера", "озеру", "озеро", "озером", "озере"],
    ["река", "реки", "реке", "реку", "рекой", "реке"],
    ["станция", "станции", "станции", "станцию", "станцией", "станции"],
    ["корпус", "корпуса", "корпусу", "корпус", "корпусом", "корпусе"],
    ["телефон", "телефона", "телефону", "телефон", "телефоном", "телефоне"],
];

/// The cases a preposition (or `смотри`) takes, the one of rest or origin first.
fn cases(w: &str) -> &'static [C] {
    match w {
        "из" | "от" | "до" | "у" | "без" | "для" | "около" | "после" | "кроме" | "против" | "вокруг" | "возле" | "вдоль" | "близ" | "вблизи" | "мимо" | "среди" | "вместо" | "внутри" | "вне"
        | "напротив" | "ради" | "изо" | "ото" => &[G],
        "к" | "ко" | "по" | "согласно" | "благодаря" | "вопреки" => &[D],
        "про" | "через" | "сквозь" | "смотри" => &[A],
        "над" | "перед" | "между" => &[I],
        "при" | "о" | "об" | "обо" => &[L],
        "в" | "во" | "на" => &[L, A],
        "за" | "под" => &[I, A],
        "с" | "со" => &[G, I],
        _ => &[],
    }
}

fn space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}')
}

/// The word that ends right before `i` (spaces between them only), as written, and where it starts.
fn before(c: &[char], i: usize) -> (String, usize) {
    let mut e = i;
    while e > 0 && space(c[e - 1]) {
        e -= 1;
    }
    let mut a = e;
    while a > 0 && crate::chars::letter(c[a - 1]) {
        a -= 1;
    }
    // см. стр. 5
    if e > 2 && c[e - 1] == '.' {
        let k = e - 1;
        if c[k - 2..k].iter().collect::<String>().to_lowercase() == "см" && !(k > 2 && crate::chars::letter_or_number(c[k - 3])) {
            return ("смотри".into(), k - 2);
        }
    }
    // из-за г. Тулы: the genitive
    if a >= 3 && c[a - 1] == '-' && matches!(c[a - 3], 'и' | 'И') && matches!(c[a - 2], 'з' | 'З') {
        return ("из".into(), a - 3);
    }
    (c[a..e].iter().collect(), a)
}

/// The name after `i`: the first word in a capital, past initials (`проф. А. И. Иванов`).
fn name(c: &[char], mut i: usize) -> String {
    loop {
        while c.get(i).is_some_and(|&x| space(x)) {
            i += 1;
        }
        let e = i + c[i.min(c.len())..].iter().take_while(|x| x.is_alphabetic() || **x == '-').count();
        if e == i + 1 && c[i].is_uppercase() && c.get(e) == Some(&'.') {
            i = e + 1;
            continue;
        }
        return if e > i && c[i].is_uppercase() { c[i..e].iter().collect::<String>().to_lowercase() } else { String::new() };
    }
}

fn ends(w: &str, e: &[&str]) -> bool {
    e.iter().any(|x| w.ends_with(x))
}

/// Moscow in the accusative: a name in -у -ю, except those that never change.
fn accusative(name: &str) -> bool {
    ends(name, &["у", "ю"]) && !ends(name, &["ау", "оу"]) && !matches!(name, "баку" | "тарту" | "пярну" | "порту" | "катманду" | "чэнду" | "ченду" | "аксу" | "сан-паулу")
}

/// в Москве, в Казани, в Грозном: a name that shows the prepositional itself.
fn prepositional(name: &str) -> bool {
    ends(name, &["е", "ани", "яни", "ени", "ери", "рми", "рчи", "ом", "ах", "ых"]) && !matches!(name, "душанбе" | "кале" | "сан-хосе")
}

/// What the ending of the name in apposition says when the preposition takes either of two cases.
fn by_name(noun: &str, name: &str, two: &'static [C]) -> Option<C> {
    let instrumental = two.contains(&I);
    // в Ростове-на-Дону
    let name = name.split("-на-").next().unwrap_or(name);
    match noun {
        // Москвой, Омском; Тверью
        "город" if instrumental && ends(name, &["ой", "ей", "ом", "ем", "ём", "ым", "ью"]) => Some(I),
        "город" if two.contains(&A) && accusative(name) => Some(A),
        "город" if two.contains(&L) && prepositional(name) => Some(L),
        // на Тверскую; Ленина says nothing
        "улица" | "площадь" | "набережная" if two.contains(&A) && ends(name, &["ую", "юю"]) => Some(A),
        "улица" | "площадь" | "набережная" if two == [I, A] && ends(name, &["ой", "ей"]) => Some(I),
        "профессор" | "академик" | "генерал" if instrumental && ends(name, &["ым", "им", "ом", "ем"]) => Some(I),
        "профессор" | "академик" | "генерал" if instrumental && ends(name, &["ого", "его", "а", "я"]) => Some(two[if two[0] == G { 0 } else { 1 }]),
        _ => None,
    }
}

/// Where the clause with `i` begins, at most 200 letters back: after a comma, a colon, a bracket or the end of a sentence. The point of
/// an abbreviation (из г. Сочи в г. Тверь) ends nothing.
fn clause(c: &[char], i: usize) -> usize {
    let far = i.saturating_sub(200);
    let mut k = i;
    while k > far {
        match c[k - 1] {
            ',' | ';' | ':' | '!' | '?' | '(' | ')' | '—' | '\n' => return k,
            '.' => {
                let a = c[far..k - 1].iter().rposition(|x| !x.is_alphabetic()).map_or(far, |x| far + x + 1);
                let w = lower(&c[a..k - 1]);
                if w.chars().count() != 1 && !matches!(w.as_str(), "ул" | "пл" | "пр" | "просп" | "пер" | "наб" | "бул" | "обл" | "стр" | "ст" | "гл" | "кв" | "рис" | "табл" | "проф" | "акад" | "см" | "им") {
                    return k;
                }
            }
            _ => {}
        }
        k -= 1;
    }
    far
}

fn lower(c: &[char]) -> String {
    c.iter().collect::<String>().to_lowercase()
}

/// идти and ходить in the forms that take a prefix.
const WALKING: &[&str] = &[
    "идти", "йти", "иду", "идёшь", "идешь", "идёт", "идет", "идём", "идем", "идёте", "идете", "идут", "иди", "идите", "йду", "йдёшь", "йдешь", "йдёт", "йдет", "йдём", "йдем", "йдёте", "йдете", "йдут", "йди", "йдите", "йдя", "шёл", "шел", "шла", "шло", "шли",
    "ходил", "ходила", "ходило", "ходили", "ходит", "ходят", "ходить", "хожу", "ходишь", "ходим", "ходите", "ходя",
];

/// The same for ехать, лететь, бежать, плыть, везти, вести, нести and ездить, летать ...; whole, since выплавка, самолёт and побережье only
/// begin like one.
const RIDING: &[&str] = &[
    "ехал", "ехала", "ехало", "ехали", "ехать", "ехав", "еду", "едешь", "едет", "едем", "едете", "едут", "ездил", "ездила", "ездили", "ездит", "ездят", "ездить", "езжу",
    "летел", "летела", "летело", "летели", "лететь", "лечу", "летишь", "летит", "летим", "летите", "летят", "летев", "летая", "летал", "летала", "летало", "летали", "летает", "летают", "летать", "летаю", "летаем",
    "бежал", "бежала", "бежало", "бежали", "бежать", "бегу", "бежишь", "бежит", "бежим", "бежите", "бегут", "бежав", "бегал", "бегала", "бегали", "бегает", "бегают", "бегать", "бегаю",
    "плыл", "плыла", "плыло", "плыли", "плыть", "плыву", "плывёшь", "плывешь", "плывёт", "плывет", "плывём", "плывем", "плывёте", "плывете", "плывут", "плывал", "плывала", "плывали", "плывает", "плывают", "плывать",
    "вёз", "вез", "везла", "везло", "везли", "везти", "везу", "везёшь", "везешь", "везёт", "везет", "везём", "везем", "везёте", "везете", "везут", "везите", "везя", "возил", "возила", "возили", "возит", "возят", "возить", "вожу",
    "вёл", "вел", "вела", "вело", "вели", "вести", "веду", "ведёшь", "ведешь", "ведёт", "ведет", "ведём", "ведем", "ведёте", "ведете", "ведут", "ведя", "водил", "водила", "водили", "водит", "водят", "водить",
    "нёс", "нес", "несла", "несло", "несли", "нести", "несу", "несёшь", "несешь", "несёт", "несет", "несём", "несем", "несёте", "несете", "несут", "неся", "носил", "носила", "носили", "носит", "носят", "носить", "ношу",
];

/// The beginning of a word, after its prefix.
const GOING_STEMS: &[&str] = &["езжа", "шедш", "ехавш", "летевш", "бежавш", "плывш", "везш", "вёзш", "ведш", "несш", "нёсш", "слал", "слат", "верну", "направ", "отправ", "спуска", "спусти"];

/// The same for participles: привезён, приведена; the nouns in -ение (поведение) are others.
const TAKEN: &[&str] = &["везён", "везен", "ведён", "веден", "несён", "несен", "слан", "преобразован"];

/// Other words of going, sending, moving and entering, by their beginning.
const MOVING: &[&str] = &[
    "поезд", "приезд", "отъезд", "въезд", "выезд", "заезд", "переезд", "полет", "полёт", "прилет", "прилёт", "вылет", "вылёт", "отлет", "отлёт", "перелет", "перелёт", "налет", "налёт", "наезжа", "наехал", "влет", "вплы", "вбеж", "ввез", "ввёз", "ввоз", "вывоз", "привоз", "завоз", "поход",
    "езда", "рейс", "визит", "бегств", "прибыл", "прибыт", "прибыв", "прибуд", "отбыл", "отбыти", "отбыть", "приду", "придё", "приде", "придя", "приди", "попал", "попада", "попаст", "попав", "напал", "напада", "нападени", "возврат", "возвращ", "преврат", "превращ", "внес", "внёс", "вступи",
    "вступл", "вступа", "вторг", "вторж", "ворвал", "ворват", "врыва", "прорвал", "прорыва", "пересел", "перемест", "перемещ", "переимен", "перебра", "переброс", "переброш", "перевод", "перенесени", "принесени", "эвакуир", "эвакуац", "этапир", "депортир", "командирова", "командировк", "достав", "двинул",
    "двинут", "двигал", "двигае", "двигаю", "выдвинулся", "выдвинулась", "выдвинулись", "звони", "звонок", "звонк", "позвон", "дозвон", "поставк", "поставля", "экспорт", "путешеств", "призван", "отозва", "высадк", "высади", "проник", "угна", "заброш", "поступил", "поступа", "пригласи", "приглаш",
];

/// Words that begin like one of these: a meeting, a gate, profit; what is only said of a house, a loss, a case, a road or the state of things.
const NOT_GOING: &[&str] = &[
    "повезло", "свело", "съезжа", "носи", "снес", "снёс", "понес", "понёс", "отведен", "отведён", "заведен", "заведён", "сведен", "сведён", "выездн", "прибыль", "путешественник", "вступит", "приделы", "придела",
];

/// A verb or noun of going, sending or putting (приехал, поезд, отправлен): в and на after it ask where to.
fn motion(w: &str) -> bool {
    const PREFIXES: &[&str] = &["", "по", "при", "у", "вы", "до", "за", "пере", "про", "от", "ото", "с", "со", "съ", "въ", "подъ", "подо", "во"];
    if NOT_GOING.iter().any(|s| w.starts_with(s)) {
        return false;
    }
    let mut r = w;
    if let Some(b) = w.strip_suffix("ся").or_else(|| w.strip_suffix("сь")) {
        // приходится, пришлось, доводилось, относится, ведётся are not going
        if ["ход", "вод", "нос", "шл", "шё", "шел", "ид", "йд", "йт", "вед", "вел"].iter().any(|s| b.contains(s)) {
            return false;
        }
        r = b;
    }
    let taken = |r: &str| TAKEN.iter().any(|s| r.strip_prefix(s).is_some_and(|e| !e.starts_with('и')));
    MOVING.iter().any(|s| w.starts_with(s)) || PREFIXES.iter().filter_map(|p| r.strip_prefix(p)).any(|r| WALKING.contains(&r) || RIDING.contains(&r) || GOING_STEMS.iter().any(|s| r.starts_with(s)) || taken(r))
}

/// A verb or participle of being somewhere (живёт, находится, прошла: a meeting).
fn rest(w: &str) -> bool {
    ["жив", "жил", "прожи", "находи", "находя", "найд", "нашёл", "нашел", "нашл", "был", "будет", "будут", "родил", "работал", "работает", "работают", "работающ", "учил", "учит", "располож", "состо", "остал", "остан", "остае", "остаё", "умер", "погиб", "сконча", "стоит", "стоял",
        "провел", "провёл", "провест", "провод", "провед", "проход", "прошёл", "прошел", "прошла", "прошло", "прошли", "прошедш", "пройдёт", "пройдет", "пройдут", "откры", "постро", "служил", "служит", "выступ", "встре", "посели"]
        .iter()
        .any(|s| w.starts_with(s))
}

/// What goes on or comes out and does not go to a place, without its ending: занятия идут, бои шли, речь идёт, газета выходила.
const EVENTS: &[&str] = &[
    "занят", "сражен", "битв", "войн", "съёмк", "съемк", "торг", "работ", "ремонт", "строительств", "стройк", "реконструкц", "реставрац", "раскопк", "выставк", "спектакл", "пьес", "фильм", "сериал", "концерт", "гастрол", "показ", "премьер", "репетиц", "суд", "процесс", "следств",
    "расследован", "переговор", "дискусс", "спор", "дебат", "голосован", "выбор", "набор", "приём", "прием", "обучен", "подготовк", "урок", "лекц", "экзамен", "курс", "игр", "матч", "турнир", "чемпионат", "соревнован", "конкурс", "фестивал", "праздник", "праздничн", "акц", "митинг",
    "протест", "забастовк", "волнен", "реч", "дел", "дожд", "снег", "ливн", "торговл", "продаж", "производств", "разработк", "исследован", "испытан", "проверк", "борьб", "жизн", "врем", "сбор", "запис", "сезон", "сесс", "заседан", "совещан", "конференц", "форум", "служб", "богослужен",
    "отбор", "кастинг", "эпидем", "уборк", "газет", "журнал", "книг", "альбом", "сборник", "роман", "развит", "процедур", "мероприят",
];

/// Is one of [`EVENTS`] the subject of the clause `c`? After a preposition it is not (после занятий идёт).
fn event(c: &[char]) -> bool {
    let mut free = true;
    c.split(|x| !x.is_alphabetic()).filter(|w| !w.is_empty()).any(|w| {
        let w = lower(w);
        let hit = free && (matches!(w.as_str(), "бои" | "бой") || EVENTS.contains(&w.trim_end_matches(['а', 'е', 'и', 'о', 'у', 'ы', 'ю', 'я', 'й', 'ь'])));
        free = cases(&w).is_empty();
        hit
    })
}

/// Is a place named in `c`, the words after a verb of going (переехали в новую квартиру на ул. Мира, поступил в школу в г. Омск)? Then that
/// is where to. Not a purpose or a time (в командировку, в среду), nor a word that shows the prepositional (на поезде, в этом).
fn goal(c: &[char]) -> bool {
    let words: Vec<&[char]> = c.split(|x| !x.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    words.windows(2).any(|p| {
        let (at, w) = (lower(p[0]), lower(p[1]));
        matches!(at.as_str(), "в" | "во" | "на") && p[1][0].is_lowercase() && w.chars().count() > 2 && !ends(&w, &["а", "е", "ё", "и", "о", "ы", "э", "я", "м", "х", "й"])
            && !["командировк", "работ", "учёб", "учеб", "отпуск", "служб", "охот", "ссылк", "экспедиц", "эвакуац", "разведк", "отдых", "день", "час", "раз", "год", "недел", "минут", "сред", "суббот", "пятниц", "путь"].iter().any(|s| w.starts_with(s))
    })
}

/// Do в and на at `i` say where to? The nearest verb of going, being or doing before them in the clause decides (приехал из Омска в г. Сочи), or
/// a place of departure right before them (поезд из г. Сочи в г. Тверь). An infinitive of purpose decides nothing (уехал работать в г. Омск).
fn goes(c: &[char], i: usize) -> bool {
    let mut start = clause(c, i);
    // уехал в Казахстан, в г. Чимкент
    let mut i = i;
    if start > 1 && matches!(c[start - 1], ',' | '—') && !c[start..i].iter().any(|x| x.is_alphabetic()) {
        i = start - 1;
        start = clause(c, i);
    }
    let (mut k, mut names, mut short, mut next) = (i, true, false, String::new());
    for d in 0..40 {
        while k > start && !crate::chars::letter(c[k - 1]) {
            k -= 1;
        }
        let e = k;
        while k > start && crate::chars::letter(c[k - 1]) {
            k -= 1;
        }
        if k == e {
            break;
        }
        let w = lower(&c[k..e]);
        let purpose = ends(&w, &["ть", "ться", "ти", "тись"]);
        let at = rest(&w);
        if at && !purpose {
            return false;
        }
        if names && d > 0 && (w == "из" || w == "с" && short) || d == 0 && matches!(w.as_str(), "обратно" | "назад" | "путь" | "пути" | "дорога" | "дороге" | "дорогу") {
            return true;
        }
        if !at && motion(&w) && !(w == "бегу" && matches!(before(c, k).0.as_str(), "по" | "к")) {
            // вступил в партию, пришли к выводу, попал под суд: that is where to
            let there = ["вступ", "вош", "вой", "вход", "внес", "внёс", "попа", "приве", "приво", "приш", "прид", "прих", "подо", "поступ", "пригла"].iter().any(|s| w.starts_with(s)) && matches!(next.as_str(), "в" | "во" | "на" | "к" | "ко" | "под");
            // ведёт приём; занятия идут, книга вышла
            let leads = d > 0 && matches!(w.as_str(), "ведёт" | "ведет" | "ведут" | "вёл" | "вел" | "вела" | "вели");
            let runs = w.strip_prefix("вы").unwrap_or(&w);
            let on = WALKING.contains(&runs) && event(&c[start..i]);
            return !there && !leads && !on && !goal(&c[e..i]);
        }
        // приехал и купил дом
        if !purpose && c[k].is_lowercase() && w.chars().count() > 4 && !like_verb(w.trim_end_matches('а')) && ends(&w, &["ал", "ил", "ел", "ял", "ала", "ила", "ела", "яла", "али", "или", "ели", "яли", "лся", "лась", "лись", "лось", "ован", "ована", "ованы"]) {
            return false;
        }
        let abbreviated = matches!(w.as_str(), "г" | "ул" | "пл");
        short |= abbreviated;
        names &= abbreviated || c[k].is_uppercase();
        next = w;
    }
    false
}

/// Nouns that look like a form of a verb (отдел, часть, маршрут, строители).
fn like_verb(w: &str) -> bool {
    ends(w, &["стрел", "ители", "атели", "итет", "овет", "юджет", "титут", "шрут", "школа", "начало", "отдел", "раздел", "предел", "журнал", "материал", "филиал", "портал", "вокзал", "квартал", "мемориал", "терминал", "капитал", "подвал", "интервал", "число", "депутат", "результат", "формат", "чемпионат",
        "кандидат", "сертификат", "комбинат", "штат", "сенат", "аппарат", "мандат", "приют", "салют", "ость"])
        || matches!(w, "канал" | "финал" | "зал" | "угол" | "посол" | "генерал" | "персонал" | "адмирал" | "тыл" | "стул" | "село" | "адвокат" | "плакат" | "дебют" | "недели" | "модели" | "цели" | "детали" | "медали" | "отели" | "панели" | "тоннели" | "мили" | "автомобили"
            | "часть" | "область" | "власть" | "память" | "печать" | "мать" | "кровать" | "сеть" | "нить" | "путь" | "суть" | "смерть" | "минут" | "ребят")
}

/// A form of a verb whose subject cannot be the feminine singular noun after it (откройте стр. 5, нарушил ст. 5, перекрыли ул. Мира), so that
/// noun is its object. Not нарушила, действует: the noun may be the subject.
fn object(w: &str) -> bool {
    ends(w, &["йте", "ите", "ать", "ять", "ить", "еть", "уть", "ыть", "ал", "ил", "ел", "ял", "ыл", "ёл", "али", "или", "ели", "яли", "ыли", "ули", "ут", "ют", "ят", "жат", "чат", "шат", "щат"])
        && !like_verb(w)
        && !matches!(w, "был" | "были" | "быть" | "стал" | "стали" | "стать" | "или" | "пять" | "девять" | "десять" | "опять" | "тут")
}

/// The second limit of с № 5 по № 10: a number or the same sign after с in the clause.
fn limit(c: &[char], po: usize, sign: &[char]) -> bool {
    (clause(c, po)..po).any(|k| {
        matches!(c[k], 'с' | 'С') && (k == 0 || !crate::chars::letter_or_number(c[k - 1])) && {
            let e = k + 1 + usize::from(c.get(k + 1) == Some(&'о'));
            c.get(e).is_some_and(|&x| space(x)) && (c[e + 1..po].starts_with(sign) || c.get(e + 1).is_some_and(|x| x.is_ascii_digit()))
        }
    })
}

/// The case an adjective or participle right before the noun shows (в немецком г. Ульм, современной ул. Мира); `lead` is the word before it.
fn by_adjective(w: &str, lead: &str, feminine: bool) -> Option<C> {
    if feminine {
        return if ends(w, &["ая", "яя"]) {
            Some(N)
        } else if ends(w, &["ую", "юю"]) {
            Some(A)
        } else {
            ends(w, &["ой", "ей"]).then(|| cases(lead).first().copied().unwrap_or(G))
        };
    }
    if ends(w, &["ый", "кий", "гий", "хий", "щий", "жий", "ший", "чий", "ний", "ой"]) {
        Some(N)
    } else if ends(w, &["ого", "его"]) {
        Some(G)
    } else if ends(w, &["ому", "ему"]) {
        Some(D)
    } else if ends(w, &["ым", "им"]) {
        Some(I)
    } else {
        // в немецком, в любом другом; not с центром and not в дом № 5
        (ends(w, &["ом", "ем"]) && w.chars().count() > 4 && (cases(lead).contains(&L) || ends(lead, &["ом", "ем"]))).then_some(L)
    }
}

/// Is the word before the noun one it depends on, so that it stands in the genitive (мэр г. Омск, начало ул. Мира)? Not a verb (посетил г. Сочи)
/// and not a conjunction.
fn depends(w: &str) -> bool {
    like_verb(w) || w.chars().count() > 2
        && !ends(w, &["л", "ла", "ло", "ли", "ть", "ти", "чь", "ся", "сь", "ет", "ёт", "ит", "ут", "ют", "ат", "ят", "йте", "ите", "уя", "ая", "ен", "ён", "ена", "ено", "ены"])
        && !matches!(w, "или" | "либо" | "это" | "чем" | "что" | "как" | "так" | "также" | "есть" | "где" | "уже" | "ещё" | "еще" | "там" | "тут" | "был" | "только" | "затем" | "потом" | "через" | "вскоре" | "ныне" | "теперь" | "году" | "года" | "годах" | "веке")
}

/// The case of an abbreviation or noun of [`NOUNS`] that и at `i` joins to the next one (с акад. Сахаровым и проф. Петровой): between them
/// stand only its name, in capitals, or its number.
fn joined(c: &[char], i: usize) -> Option<C> {
    let mut k = i;
    for _ in 0..5 {
        while k > 0 && (space(c[k - 1]) || c[k - 1] == '.') {
            k -= 1;
        }
        let e = k;
        while k > 0 && (crate::chars::letter_or_number(c[k - 1]) || matches!(c[k - 1], '-' | '–')) {
            k -= 1;
        }
        if k == e {
            return None;
        }
        if c[k].is_uppercase() || c[k].is_ascii_digit() {
            continue;
        }
        let w = lower(&c[k..e]);
        let noun = match w.as_str() {
            "г" => "город",
            "ул" => "улица",
            "пл" => "площадь",
            "проф" => "профессор",
            "акад" => "академик",
            "стр" => "страница",
            "рис" => "рисунок",
            "табл" => "таблица",
            "гл" => "глава",
            "ст" => "статья",
            "п" => "пункт",
            _ => {
                // already in full: a form that is of one case only
                let f = NOUNS.iter().find(|f| f.contains(&w.as_str()))?;
                let mut at = (0..6).filter(|&n| f[n] == w);
                return at.next().filter(|_| at.next().is_none()).map(|n| [N, G, D, A, I, L][n]);
            }
        };
        return (c.get(e) == Some(&'.')).then(|| case(noun, c, k, e + 1)).flatten();
    }
    None
}

/// `noun`, written short at `i..end`, in the case of the sentence. A word that is not in the table comes back as it is.
pub(crate) fn agree(noun: String, c: &[char], i: usize, end: usize) -> String {
    let Some(forms) = NOUNS.iter().find(|f| f[0] == noun) else { return noun };
    if noun == "страница" && before(c, i).0.is_empty() && !c[end.min(c.len())..].iter().find(|x| !space(**x)).is_some_and(|x| x.is_ascii_digit()) {
        // 5 стр.
        let digits: String = c[..i].iter().rev().skip_while(|x| space(**x)).take_while(|x| x.is_ascii_digit()).collect();
        if let Ok(n) = digits.chars().rev().collect::<String>().parse::<u64>() {
            return count(n, ["страница", "страницы", "страниц"]).into();
        }
    }
    forms[case(&noun, c, i, end).unwrap_or(N) as usize].into()
}

/// The case of `noun`, written short at `i..end`, when the sentence shows one.
fn case(noun: &str, c: &[char], i: usize, end: usize) -> Option<C> {
    let (raw, a) = before(c, i);
    let mut prev = raw.to_lowercase();
    if prev == "также" {
        prev = before(c, a).0.to_lowercase();
    }
    let name = name(c, end);
    let mut case = None;
    if noun == "область" && !prev.is_empty() {
        // the adjective before it: Тульская; Тульскую; Тульской is any of three cases with the one form области
        if ends(&prev, &["ая", "яя"]) {
            return None;
        }
        if ends(&prev, &["ой", "ей"]) {
            prev = before(c, a).0.to_lowercase();
            case = Some(if matches!(prev.as_str(), "с" | "со" | "за" | "под" | "над" | "перед" | "между") { I } else { G });
        }
    }
    // the nouns with a number after them
    let numbered = matches!(noun, "страница" | "глава" | "статья" | "пункт" | "рисунок" | "таблица" | "параграф" | "номер" | "дом" | "квартира");
    let street = matches!(noun, "улица" | "площадь" | "набережная");
    let person = matches!(noun, "профессор" | "академик" | "генерал");
    let two = cases(&prev);
    // с акад. Сахаровым и проф. Петровой; см. стр. 5, рис. 2
    if matches!(prev.as_str(), "и" | "или") {
        case = case.or_else(|| joined(c, a));
    } else if raw.is_empty() && numbered && a > 0 && c[a - 1] == ',' {
        case = joined(c, a - 1).filter(|k| *k == A);
    }
    case.or_else(|| match two {
        // с № 5 по № 10
        [D] if prev == "по" && numbered && limit(c, a, &c[i..end]) => Some(A),
        [one] => Some(*one),
        [I, A] if noun == "номер" => Some(I),
        [L, A] => by_name(noun, &name, two).or_else(|| {
            let near = before(c, a).0.to_lowercase();
            // изменения в ст. 65, but приведены в табл. 3; посмотрите на ул. Мира
            let changed = numbered && ["изменени", "дополнени", "поправк", "внес", "внёс", "ссыл", "сослал", "сошл"].iter().any(|s| near.starts_with(s));
            let seen = !numbered && prev == "на" && (near.starts_with("смотр") || near.starts_with("посмотр"));
            Some(if changed || seen || !numbered && goes(c, a) { A } else { L })
        }),
        [I, A] => by_name(noun, &name, two).or_else(|| Some(if !numbered && goes(c, a) { A } else { I })),
        [_, _] => by_name(noun, &name, two).or_else(|| {
            // в соответствии со ст. 5, рядом с д. 5 (§§ 1658-1659)
            let near = before(c, a).0.to_lowercase();
            let with = matches!(near.as_str(), "соответствии" | "связи" | "сравнению" | "вместе" | "рядом" | "совместно" | "наряду" | "наравне" | "согласно" | "сообразно" | "соответственно" | "вровень");
            Some(if with { I } else { two[0] })
        }),
        _ => {
            let lead = before(c, a).0.to_lowercase();
            // the town, street or article that a noun before it is about; a flat or page only follows (Мира д. 5)
            let owned = matches!(noun, "город" | "улица" | "площадь" | "проспект" | "переулок" | "набережная" | "статья" | "пункт" | "глава" | "параграф");
            // a small letter, or the capital of a new sentence; День г. Новосибирска: a capital is a noun too when the name is in the genitive
            let common = prev == raw || c[..a].iter().rev().find(|x| !space(**x)).is_none_or(|x| !x.is_alphanumeric() && *x != ',');
            let opens = common || ends(&name, &["а", "я", "ы", "и"]);
            let feminine = noun.ends_with(['а', 'я', 'ь']);
            by_adjective(&prev, &lead, feminine).filter(|k| noun != "номер" || *k != L).or(if street && ends(&name, &["ую", "юю"]) {
                // перекрыла ул. Тверскую
                Some(A)
            } else if street && ends(&name, &["ая", "яя"]) {
                // в Омске ул. Советская
                Some(N)
            } else if (street || numbered && feminine) && common && object(&prev) {
                // откройте стр. 15
                Some(A)
            } else if noun == "город" && !prev.is_empty() && ends(&name, &["ы", "ска", "цка", "бурга", "града", "города"]) {
                // г. Тулы, г. Омска can only be the genitive
                Some(G)
            } else if lead == "по" && matches!(prev.as_str(), "величине" | "численности" | "значению" | "площади" | "населению") {
                // второй по величине г. Германии
                Some(N)
            } else if owned && depends(&prev) && opens && !accusative(&name) {
                Some(G)
            } else if person && ends(&name, &["овым", "евым", "ёвым", "иным", "ыным", "ским", "цким"]) {
                Some(I)
            } else if person && ends(&name, &["ову", "еву", "ину", "скому", "цкому"]) {
                Some(D)
            } else if person && (depends(&prev) || common && object(&prev)) && ends(&name, &["а", "я", "ого", "его"]) {
                Some(G)
            } else {
                None
            })
        }
    })
}

fn count<'a>(n: u64, f: [&'a str; 3]) -> &'a str {
    match (n % 10, n % 100) {
        (_, 11..=14) => f[2],
        (1, _) => f[0],
        (2..=4, _) => f[1],
        _ => f[2],
    }
}

/// The signs of `text` that the sentence inflects, in words.
pub(crate) fn pass(text: &str) -> Option<String> {
    let t = clock(text);
    let t = list(t.as_deref().unwrap_or(text)).or(t);
    let t = number_sign(t.as_deref().unwrap_or(text)).or(t);
    let t = decades(t.as_deref().unwrap_or(text)).or(t);
    prices(t.as_deref().unwrap_or(text)).or(t)
}

/// `до 18:30`, `к 9:00`: a time in the case of its preposition, до восемнадцати тридцати, к девяти часам, and in the accusative with both nouns,
/// в восемнадцать часов тридцать минут. What a dash, a comma or и joins to it has its case too (между 9:00 и 10:00). Not a scale or a score.
fn clock(text: &str) -> Option<String> {
    if !text.contains(':') {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let digit = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
    // the hour, the minutes and the end of a time at `i`
    let time = |i: usize| -> Option<(u64, u64, usize)> {
        let e = i + c[i.min(c.len())..].iter().take(3).take_while(|x| x.is_ascii_digit()).count();
        if !(1..=2).contains(&(e - i)) || i > 0 && (crate::chars::letter_or_number(c[i - 1]) || matches!(c[i - 1], ':' | '.' | ',' | '/')) || c.get(e) != Some(&':') || !digit(e + 1) || !digit(e + 2) {
            return None;
        }
        let end = c.get(e + 3).copied();
        if end.is_some_and(|x| x.is_alphanumeric() || matches!(x, '/' | '%')) || matches!(end, Some(':' | ',' | '.')) && digit(e + 4) {
            return None;
        }
        let n = |a: usize, b: usize| c[a..b].iter().collect::<String>().parse::<u64>().ok();
        let (h, m) = (n(i, e)?, n(e + 1, e + 3)?);
        (h < 24 && m < 60 || h == 24 && m == 0).then_some((h, m, e + 3))
    };
    let (mut out, mut i, mut from) = (String::new(), 0, 0);
    // the case of the last time and where it ended
    let mut last: Option<(C, usize)> = None;
    while i < c.len() {
        let Some((h, m, e)) = c[i].is_ascii_digit().then(|| time(i)).flatten() else {
            i += 1;
            continue;
        };
        let (prev, a) = before(&c, i);
        let case = match prev.to_lowercase().as_str() {
            "до" | "от" | "с" | "со" | "около" | "после" | "позднее" | "позже" | "раньше" | "ранее" | "без" => Some(G),
            "к" | "ко" => Some(D),
            "между" | "перед" => Some(I),
            "в" | "во" | "на" | "по" | "ровно" => Some(A),
            // the score is another number: от 1:10 до 1:50
            _ => last.filter(|&(k, z)| k != A && matches!(c[z..i].iter().collect::<String>().trim(), "и" | "или" | "," | "-" | "–" | "—")).map(|l| l.0),
        };
        let sentence = c[..a].iter().rposition(|x| matches!(x, '.' | '!' | '?' | ';' | '\n')).map_or(0, |x| x + 1);
        let ratio = c[sentence..a].split(|x| !x.is_alphabetic()).any(|w| {
            let w = lower(w);
            ["масштаб", "соотношени", "пропорци", "разведени"].iter().any(|s| w.starts_with(s))
        });
        // с девяти до восемнадцати часов: the noun stands after the last one, or in the text
        let next = lower(&c[e..c.len().min(e + 12)]);
        let next = next.trim_start();
        let Some(k) = case.filter(|k| !(ratio && *k != A) && !next.starts_with("мин") && !next.starts_with("сек")) else {
            i = e;
            continue;
        };
        let shared = m == 0 && h != 1 && k != A && c[e..].iter().position(|x| x.is_ascii_digit()).is_some_and(|p| {
            time(e + p).is_some_and(|t| t.1 == 0) && matches!(c[e..e + p].iter().collect::<String>().to_lowercase().trim(), "до" | "и" | "или" | "-" | "–" | "—")
        });
        let bare = matches!(next.split(|x: char| !x.is_alphabetic()).next(), Some("час" | "часа" | "часу" | "часов" | "часам" | "часами")) || shared;
        out.extend(&c[from..i]);
        out.push_str(&spoken(h, m, k, bare));
        last = Some((k, e));
        i = e;
        from = e;
    }
    last?;
    out.extend(&c[from..]);
    Some(out)
}

/// A time in words; `bare` without the noun of a full hour.
fn spoken(h: u64, m: u64, k: C, bare: bool) -> String {
    const HOURS: [&str; 6] = ["часов", "часов", "часам", "часов", "часами", "часах"];
    const HOUR: [&str; 6] = ["час", "часа", "часу", "час", "часом", "часе"];
    const MINUTES: [&str; 6] = ["минут", "минут", "минутам", "минут", "минутами", "минутах"];
    const MINUTE: [&str; 6] = ["минута", "минуты", "минуте", "минуту", "минутой", "минуте"];
    let at = k as usize;
    let word = |n: u64, feminine: bool| {
        let w = crate::slavic_num::russian(n, [0, 1, 2, 0, 3, 4][at], feminine).unwrap_or_else(|| ["ноль", "ноля", "нолю", "ноль", "нолём", "ноле"][at].into());
        // в двадцать одну минуту
        if k == A && w.ends_with("одна") { w.replace("одна", "одну") } else { w }
    };
    let noun = |n: u64, one: &[&str; 6], many: &[&str; 6], few: &'static str| {
        if n % 10 == 1 && n % 100 != 11 {
            one[at].to_string()
        } else if k == A && (2..=4).contains(&(n % 10)) && !(12..=14).contains(&n) {
            few.to_string()
        } else {
            many[at].to_string()
        }
    };
    let hours = noun(h, &HOUR, &HOURS, "часа");
    if m == 0 && bare {
        return word(h, false);
    }
    // до часа, к часу; в один час
    let full = if h == 1 && k != A { hours.clone() } else { format!("{} {hours}", word(h, false)) };
    if m == 0 {
        full
    } else if k == A || m < 10 || h == 0 {
        format!("{full} {} {}", word(m, true), noun(m, &MINUTE, &MINUTES, "минуты"))
    } else if h == 1 {
        format!("{hours} {}", word(m, true))
    } else {
        format!("{} {}", word(h, false), word(m, true))
    }
}

/// `пункты 1,2,3`: a comma that another one follows after a number is no decimal comma. Not `1,234,567`: the groups of a number.
fn list(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    let mut changed = false;
    while let Some(a) = rest.find(|c: char| c.is_ascii_digit()) {
        let e = a + rest[a..].find(|c: char| !c.is_ascii_digit() && c != ',').unwrap_or(rest.len() - a);
        let run = rest[a..e].trim_end_matches(',');
        out.push_str(&rest[..a]);
        let parts: Vec<&str> = run.split(',').collect();
        let bound = !rest[..a].ends_with(['.', ':', '/', '-']) && !rest[e..].starts_with(['.', ':', '/', '-']) || rest[e..].starts_with(". ") || &rest[e..] == ".";
        if bound && parts.len() > 2 && parts.iter().all(|p| (1..=3).contains(&p.len())) && !parts[1..].iter().all(|p| p.len() == 3) {
            out.push_str(&parts.join(", "));
            changed = true;
        } else {
            out.push_str(run);
        }
        rest = &rest[a + run.len()..];
    }
    changed.then(|| out + rest)
}

/// `1920—1930-х`: the ending belongs to both decades, `1920-х—1930-х`.
fn decades(text: &str) -> Option<String> {
    if !text.contains("0-") && !text.contains("0\u{2011}") {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let run = |k: usize| c[k.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count();
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut done) = (0, 0);
    while i < c.len() {
        let n = run(i);
        if n == 0 {
            i += 1;
            continue;
        }
        let (a, e) = (i, i + n);
        i = e;
        if !matches!(n, 2 | 4) || c[e - 1] != '0' || a > 0 && (crate::chars::letter_or_number(c[a - 1]) || matches!(c[a - 1], '.' | ',' | '-' | '–' | '—' | '/')) {
            continue;
        }
        let gap = |k: usize| k + usize::from(c.get(k).is_some_and(|&x| space(x)));
        let k = gap(e);
        if !matches!(c.get(k), Some('-' | '–' | '—')) {
            continue;
        }
        let b = gap(k + 1);
        let z = b + run(b);
        if z - b != n || c[z - 1] != '0' || !matches!(c.get(z), Some('-' | '\u{2011}')) {
            continue;
        }
        let end: String = c[z + 1..].iter().take_while(|x| x.is_alphabetic()).collect();
        if !matches!(end.as_str(), "х" | "ых" | "е" | "ые" | "м" | "ым" | "ми" | "ыми") {
            continue;
        }
        out.extend(&c[done..e]);
        out.push('-');
        out.push_str(&end);
        out.push('—');
        done = b;
        i = z;
    }
    (done > 0).then(|| {
        out.extend(&c[done..]);
        out
    })
}

/// `№` and `§` right after a preposition: в № 5, к § 5; a noun before it leaves it in the nominative (школа № 5).
fn number_sign(text: &str) -> Option<String> {
    if !text.contains(['№', '§']) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() + 16);
    let mut changed = false;
    for (i, &x) in c.iter().enumerate() {
        if let Some(noun) = match x { '№' => Some("номер"), '§' => Some("параграф"), _ => None } {
            let w = agree(noun.into(), &c, i, i + 1);
            if w != noun {
                out.push_str(&w);
                if !c.get(i + 1).is_some_and(|&x| space(x)) {
                    out.push(' ');
                }
                changed = true;
                continue;
            }
        }
        out.push(x);
    }
    changed.then_some(out)
}

// ----- prices --------------------------------------------------------------------------------------------------------

/// A currency word: after 1 in the cases N G D I L, after 2-4, after 5 in G D I L.
type Money = [&'static str; 10];
const DOLLAR: Money = ["доллар", "доллара", "доллару", "долларом", "долларе", "доллара", "долларов", "долларам", "долларами", "долларах"];
const CENT: Money = ["цент", "цента", "центу", "центом", "центе", "цента", "центов", "центам", "центами", "центах"];
const POUND: Money = ["фунт", "фунта", "фунту", "фунтом", "фунте", "фунта", "фунтов", "фунтам", "фунтами", "фунтах"];
const PENNY: Money = ["пенс", "пенса", "пенсу", "пенсом", "пенсе", "пенса", "пенсов", "пенсам", "пенсами", "пенсах"];
const ROUBLE: Money = ["рубль", "рубля", "рублю", "рублём", "рубле", "рубля", "рублей", "рублям", "рублями", "рублях"];
const KOPECK: Money = ["копейка", "копейки", "копейке", "копейкой", "копейке", "копейки", "копеек", "копейкам", "копейками", "копейках"];
const EURO: Money = ["евро"; 10];

fn money(sign: char) -> Option<(&'static Money, &'static Money)> {
    Some(match sign {
        '$' => (&DOLLAR, &CENT),
        '€' => (&EURO, &CENT),
        '£' => (&POUND, &PENNY),
        '₽' => (&ROUBLE, &KOPECK),
        _ => return None,
    })
}

/// The word after `n` in case `k` (N G D I L).
fn after(m: &Money, n: u64, k: usize) -> &'static str {
    let one = n % 10 == 1 && n % 100 != 11;
    match k {
        _ if one => m[k],
        0 => count(n, [m[0], m[5], m[6]]),
        _ => m[5 + k],
    }
}

struct Amount {
    n: u64,
    /// the digits after the decimal sign
    part: String,
    end: usize,
}

/// 15; 1 250; 12,50; with `sign` before it $1,250 too. `None` for a version, a date and the like.
fn amount(c: &[char], i: usize, sign: bool) -> Option<Amount> {
    let dig = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
    let mut e = i;
    while dig(e) {
        e += 1;
    }
    if e == i || e - i > 9 {
        return None;
    }
    if e - i <= 3 && c[i] != '0' {
        while c.get(e).is_some_and(|&x| space(x) || sign && x == ',') && dig(e + 1) && dig(e + 2) && dig(e + 3) && !dig(e + 4) && e - i < 11 {
            e += 4;
        }
    }
    let n = c[i..e].iter().filter(|x| x.is_ascii_digit()).collect::<String>().parse().ok()?;
    let mut part = String::new();
    if matches!(c.get(e), Some(',' | '.')) && dig(e + 1) {
        let k = e + 1 + c[e + 1..].iter().take_while(|x| x.is_ascii_digit()).count();
        if k > e + 3 {
            return None;
        }
        part = c[e + 1..k].iter().collect();
        e = k;
        if matches!(c.get(e), Some(',' | '.')) && dig(e + 1) {
            return None;
        }
    }
    Some(Amount { n, part, end: e })
}

/// `n` and its currency word, with the hundredths as a number of their own (12 рублей 50 копеек), in case `k`. The nominative
/// stays in digits for the number pass.
fn say(a: &Amount, m: (&Money, &Money), k: usize) -> Option<String> {
    let one = |n: u64, m: &Money| {
        let w = if k == 0 { n.to_string() } else { crate::slavic_num::russian(n, k, m[0].ends_with('а'))? };
        Some(format!("{w} {}", after(m, n, k)))
    };
    match a.part.len() {
        0 => one(a.n, m.0),
        // 1,5 доллара
        1 => Some(format!("{},{} {}", a.n, a.part, m.0[1])),
        _ => {
            let small: u64 = a.part.parse().ok()?;
            match (a.n, small) {
                (_, 0) => one(a.n, m.0),
                (0, _) => one(small, m.1),
                _ => Some(format!("{} {}", one(a.n, m.0)?, one(small, m.1)?)),
            }
        }
    }
}

/// Prices with the number first: `$15` пятнадцать долларов, `около $15` около пятнадцати долларов, `$5 млн` 5 млн долларов,
/// `12,50 руб.` 12 рублей 50 копеек. `None` when the text has none.
fn prices(text: &str) -> Option<String> {
    let sign = || crate::chars::any_byte(text, |b| matches!(b, b'$' | 0xC2 | 0xE2)) && text.contains(['$', '€', '£', '₽']);
    if !text.contains("руб") && !sign() {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut done) = (0, 0);
    while i < c.len() {
        let sign = money(c[i]);
        let free = i == 0 || !(crate::chars::letter_or_number(c[i - 1]) || matches!(c[i - 1], '.' | ',' | ':' | '/' | '№' | '$' | '€' | '£' | '₽'));
        if !free || sign.is_none() && !c[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = if sign.is_some() { i + 1 + usize::from(c.get(i + 1).is_some_and(|&x| space(x))) } else { i };
        let Some(mut a) = amount(&c, start, sign.is_some()) else {
            i += 1 + c[i + 1..].iter().take_while(|x| x.is_ascii_digit()).count();
            continue;
        };
        // of -5 and 3-5 the number pass reads the sign and the range
        let range = |k: usize| matches!(c.get(k), Some('-' | '–' | '—')) && c.get(k + 1).is_some_and(|x| x.is_ascii_digit() || Some(*x) == sign.map(|_| c[i]));
        let mut digits: Option<String> = None;
        if sign.is_some() && range(a.end) {
            let k = a.end + 1 + usize::from(!c[a.end + 1].is_ascii_digit());
            let Some(b) = amount(&c, k, true) else {
                i = a.end;
                continue;
            };
            let text = |a: &Amount| if a.part.is_empty() { a.n.to_string() } else { format!("{},{}", a.n, a.part) };
            digits = Some(format!("{}–{}", text(&a), text(&b)));
            a = b;
        }
        let k = a.end + usize::from(c.get(a.end).is_some_and(|&x| space(x)));
        let word: String = c[k.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect();
        let e = k + word.chars().count();
        let rest = |k: usize| c[k.min(c.len())..].iter().find(|x| !space(**x));
        // the point of an abbreviation also ends the sentence
        let stop = |e: usize| if c.get(e) == Some(&'.') { (e + 1, if rest(e + 1).is_none_or(|x| x.is_uppercase()) { "." } else { "" }) } else { (e, "") };
        let (p, _) = before(&c, i);
        let case = crate::slavic_num::russian_government(&p.to_lowercase());
        let scale = matches!(word.as_str(), "тыс" | "млн" | "млрд" | "трлн") || ["тысяч", "миллион", "миллиард", "триллион"].iter().any(|s| word.starts_with(s));
        let (said, end) = match sign {
            Some(m) if scale => {
                let (end, dot) = if word == "тыс" { stop(e) } else { (e, "") };
                // $30,665 млрд: the comma before a scale word is the decimal one
                let raw: String = c[start..a.end].iter().collect();
                let n = digits.unwrap_or_else(|| if a.part.is_empty() && raw.matches(',').count() == 1 { raw } else if a.part.is_empty() { a.n.to_string() } else { format!("{},{}", a.n, a.part) });
                // $5 млрд долл.: the currency is written twice and said once
                let next: String = c[end.min(c.len())..].iter().skip_while(|x| space(**x)).take_while(|x| x.is_alphabetic()).collect();
                let twice = dot.is_empty() && ["долл", "евро", "фунт", "руб"].iter().any(|s| next.starts_with(s));
                (Some(format!("{n} {word}{}{}{}{dot}", if word == "тыс" { "." } else { "" }, if twice { "" } else { " " }, if twice { "" } else { m.0[6] })), end)
            }
            Some(m) => (digits.map(|d| format!("{d} {}", if a.part.len() == 1 { m.0[1] } else { after(m.0, a.n, case) })).or_else(|| say(&a, m, case)), a.end),
            None => {
                let joined = i > 0 && matches!(c[i - 1], '-' | '–' | '—' | '−' | '+');
                match c.get(k).and_then(|&s| money(s)) {
                    Some(m) if !c.get(k + 1).is_some_and(|x| x.is_alphanumeric()) => {
                        // a range has its sign once, and a minus its own reader: only the word is put in
                        let said = if joined && a.part.is_empty() { Some(format!("{} {}", a.n, after(m.0, a.n, case))) } else { say(&a, m, case) };
                        (said, k + 1)
                    }
                    // 12,50 руб.
                    _ if word == "руб" && a.part.len() == 2 && !joined => {
                        let (end, dot) = stop(e);
                        (say(&a, (&ROUBLE, &KOPECK), case).map(|s| s + dot), end)
                    }
                    _ => (None, 0),
                }
            }
        };
        let Some(said) = said else {
            i = a.end;
            continue;
        };
        out.extend(&c[done..i]);
        out.push_str(&said);
        if c.get(end).is_some_and(|x| x.is_alphanumeric()) {
            out.push(' ');
        }
        done = end;
        i = end;
    }
    (done > 0).then(|| {
        out.extend(&c[done..]);
        out
    })
}

/// Short forms that messages write in small letters (сша, мвд): the capitals are read by the names of the letters. Not the ones that are also
/// a word, a name or a unit (гру is read as a word, мг, ск, вс).
const SMALL: &str = "сша рф ссср рсфср усср бсср мвд фсб нквд кгб сбу цру фбр мчс тв мтс дтп ввс пво вмф снг днр лнр кнр кндр фрг гдр ввп ндс ндфл нло рпц ржд мгу спбгу цска \
кпсс лгбт днк рнк экг мрт ээг гибдд смс пдд мкс жкх мфц вто мвф нхл кхл рпл нба тнт нтв рбк тц врп цб фнс фссп рфс рпг";

/// The text with those in capitals.
pub fn small_capitals(text: &str) -> Option<String> {
    static KNOWN: std::sync::OnceLock<std::collections::HashSet<&'static str, crate::memo::Seed>> = std::sync::OnceLock::new();
    let known = KNOWN.get_or_init(|| SMALL.split_whitespace().collect());
    // everything before `done` is in `out`; a word begins at `start`
    let mut out = String::new();
    let (mut done, mut start) = (0, 0);
    for (i, c) in text.char_indices().chain([(text.len(), '\n')]) {
        if crate::chars::letter_or_number(c) {
            continue;
        }
        let word = &text[start..i];
        if (4..=10).contains(&word.len()) && known.contains(word) {
            out.push_str(&text[done..start]);
            out.push_str(&word.to_uppercase());
            done = i;
        }
        start = i + c.len_utf8();
    }
    if done == 0 {
        return None;
    }
    out.push_str(&text[done..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn prices() {
        for (a, b) in [
            ("около $15", "около пятнадцати долларов"),
            ("около $21", "около двадцати одного доллара"),
            ("к $15", "к пятнадцати долларам"),
            ("за $2", "за 2 доллара"),
            ("от $5 до $10.", "от пяти долларов до десяти долларов."),
            ("около $8 млрд, в том числе", "около 8 млрд долларов, в том числе"),
            ("$65,1 млрд", "65,1 млрд долларов"),
            ("$30,665 млрд", "30,665 млрд долларов"),
            ("$498 млрд долл. за", "498 млрд долл. за"),
            ("Он дал $5 тыс. Потом ушёл.", "Он дал 5 тыс. долларов. Потом ушёл."),
            ("$1.5", "1,5 доллара"),
            ("$1,250", "1250 долларов"),
            ("$5–10 млн", "5–10 млн долларов"),
            ("€20 и £3", "20 евро и 3 фунта"),
            ("264 $, в Канаде", "264 доллара, в Канаде"),
            ("1 250,50 руб.", "1250 рублей 50 копеек."),
            ("до 72,15 руб. за штуку", "до семидесяти двух рублей пятнадцати копеек за штуку"),
            ("12,51 ₽", "12 рублей 51 копейка"),
            ("0,50 $", "50 центов"),
        ] {
            assert_eq!(super::prices(a).as_deref(), Some(b), "{a}");
        }
        for t in ["347 млрд $.", "5 руб.", "1,5 руб.", "$", "US$ 5", "2.0.1 $", "рубль"] {
            assert_eq!(super::prices(t), None, "{t}");
        }
    }

    #[test]
    fn short_forms_in_small_letters() {
        // (a word of more than ten bytes, or fewer than four, is not looked up: every one of the list must be found)
        for w in super::SMALL.split_whitespace() {
            assert_eq!(super::small_capitals(&format!("из {w}, и")), Some(format!("из {}, и", w.to_uppercase())));
            assert_eq!(super::small_capitals(&format!("из {w}ж, и")).is_some(), super::SMALL.split_whitespace().any(|x| x == format!("{w}ж")));
        }
    }
}
