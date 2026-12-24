//! Ordinary Ukrainian and Belarusian lines that two rules must leave alone: the stress of a noun after 2, 3, 4, and the names of single
//! letters before a period.
use polyg2p::{G2p, Lang};

fn words(g: &G2p, t: &str, l: Lang) -> Vec<String> {
    g.phonemize(t, l).split_whitespace().map(|w| w.trim_matches(|c| ".,!?:;".contains(c)).to_string()).collect()
}

/// `*` marks a word that is no counted noun: it is read as it is alone.
#[test]
fn no_counted_noun() {
    let g = G2p::new(None);
    let lines = "Ці два *завжди разом. | Ми два *туди не підемо. | Ці чотири *куди поділися? | Їх два *навпаки радіють. | Обидва *якби знали. | Ми три *завдяки тобі тут. | Обидва *сиди вдома. |
        Нас два *сюди не пустять. | Їх було три *восени. | Ці два *таки прийшли. | Обидва *вони мовчали. | Усі три *вони мої. | Обидва *були вдома. | Ці три *були порожні. | Обидві *мали рацію. |
        Обидва *пішли додому. | Обидва *прийшли пізно. | Ці три *взяли з собою. | Обидві *могли чекати. | Обидва *сказали правду. | Обидва *хотіли їсти. | Їх два *коли треба. | Вас два *скажи їм. |
        Обидва *мовчи про це. | Обидва *пиши листа. | Ви два *ходи зі мною. | Обидва *бережи себе. | Ці два *принести треба. | Їм два *допомогти важко. | Їм три *провести дні. | Обидві *втекти хотіли. |
        Між два *новими домами. | З чотири *добрими друзями. | Обидва *ідучи співали. | Обидва *сидячи спали. | Обидві *стоячи чекали. | Обидва *мовчки пішли. | Два *нові будинки. |
        Три *основні причини. | Дві *великі кімнати. | Чотири *старі дерева. | Обидва *молоді й дужі. | Дві *золоті каблучки. | Три *живі душі. | Ці два *такі схожі. | Обидва *самі винні. |
        Ці три *наші. | Обидві *твої. | Три *метра кабелю. | Обидва *знання важливі. | Два *життя тому. | Обидва *людьми стали. | Їх три *вельми цікаві. | Обидва *говори тихіше.";
    let mut n = 0;
    for t in lines.split('|').map(str::trim) {
        let i = t.split_whitespace().position(|w| w.starts_with('*')).unwrap();
        let w = t.split_whitespace().nth(i).unwrap().trim_matches(|c| "*.,!?".contains(c));
        assert_eq!(words(&g, &t.replace('*', ""), Lang::Uk)[i], words(&g, w, Lang::Uk)[0], "{t}");
        n += 1;
    }
    assert!(n >= 40, "{n}");
}

#[test]
fn counted_nouns() {
    let g = G2p::new(None);
    for (t, p) in [
        ("два роки", "rˈokɪ"), ("три рази", "rˈazɪ"), ("дві жінки", "ʒˈiːnkɪ"), ("дві книжки", "knˈɪʒkɪ"), ("три чоловіки", "ʧolowˈiːkɪ"), ("два сини", "sˈɪnɪ"), ("дві руки", "rukˈɪ"),
        ("два села", "sɛlˈa"), ("чотири вовки", "wˈowkɪ"),
    ] {
        let q = words(&g, t, Lang::Uk).pop().unwrap();
        assert_eq!(q.replace('β', "w"), p, "{t}");
    }
}

/// The particles and prepositions of one letter at the end of a sentence are words, as before any other mark.
#[test]
fn a_letter_that_is_a_word() {
    let g = G2p::new(None);
    for (l, lines) in [
        (Lang::Uk, "Я хотіла б. | Вони не прийшли б. | Ну що ж. | Ну що ж. Ходімо. | Ну що ж. Я піду. | Ну що ж. 20 років минуло. | Він і сам би зробив, якби міг б. | Хто й. | Він пішов в. | Разом з. | Це ж. | Якби ж. |
            Було б. Але ні. | Я казав ж. | «Я хотіла б.» | Так само ж. Що далі? | Хотіла б... | Та ж. І все."),
        (Lang::Be, "Я хацеў б. | Ну што ж. | Ну што ж. Хадзем. | Яна прыйшла б. | Разам з. | Ён быў ў. | Гэта ж. | Калі б. Але не."),
    ] {
        for t in lines.split('|').map(str::trim) {
            assert_eq!(words(&g, t, l), words(&g, &t.replace('.', "!"), l), "{t}");
        }
    }
}

/// Др before a name is доктор also where др. is други; a Russian Г. before a name is an initial like the others.
#[test]
fn doctor_and_initials() {
    let g = G2p::new(None);
    for l in [Lang::Bg, Lang::Mk] {
        assert!(g.phonemize("Др Иванов", l).starts_with("dˈoktor "), "{l:?}");
        assert!(g.phonemize("и др. неща", l).contains("drˈuɡi"), "{l:?}");
    }
    for (t, p) in [("Г. Гейне писал.", "ɡ"), ("Поэт Г. Гейне.", "ɡ"), ("В. Гюго писал.", "v"), ("М. Горький писал.", "m")] {
        assert!(words(&g, t, Lang::Ru).iter().any(|w| w == p), "{t}");
    }
}

/// `*` marks a letter that is named: initials, shortened words, signs of a list.
#[test]
fn a_letter_that_is_named() {
    let g = G2p::new(None);
    let uk = "*Б. Хмельницький | *В. Стус | *З. Красівський | А. *Б. Шевченко | І. *Я. Франко | М. *Б. Коваль | поет *В. Симоненко | пан *Б. Гмиря | *Ж. Верн | Ґ. *Й. Кант | *в. о. директора | *в. о. ректора |
        наказ *в. о. міністра | *т. *з. права | *б. текст | *в. третій пункт | *ж. останній | вулиця Лесі, *б. 5 | *р. і. *н. | Іван *Б. | Петро *В. | Леся *Ж.";
    let be = "*Б. Іваноў | *В. Быкаў | *З. Бядуля | Я. *Б. Колас | *Ж. Верн | *в. а. дырэктара | загад *в. а. міністра | *ж. *д. | *б. тэкст | *в. трэці пункт | *ж. апошні | паэт *Б. Тарас | Іван *Б. | Пятро *В. | Леся *Ж. |
        вуліца Лесі, *б. 5 | *б. *р. | К. *В. Каліноўскі | У. *В. Дубоўка | *З. Азгур";
    let mut n = 0;
    for (l, lines) in [(Lang::Uk, uk), (Lang::Be, be)] {
        for t in lines.split('|').map(str::trim) {
            let q = words(&g, &t.replace('*', ""), l);
            for (i, w) in t.split_whitespace().enumerate().filter(|(_, w)| w.starts_with('*')) {
                assert!(q[i].contains('ˈ') && q[i].chars().count() > 2, "{t}: {w} {q:?}");
                n += 1;
            }
        }
    }
    assert!(n >= 40, "{n}");
}
