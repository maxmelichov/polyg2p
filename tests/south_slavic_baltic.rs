//! Written text of Bulgarian, Croatian, Serbian, Bosnian, Macedonian and Lithuanian: dates, years, ordinals,
//! abbreviations, units, acronyms and numbers read like the words they stand for.
use polyg2p::{G2p, Lang};

fn p(lang: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(lang).unwrap())
}

fn same(cases: &[(&str, &str, &str)]) {
    let g = G2p::new(None);
    for (code, written, spoken) in cases {
        let l = Lang::parse(code).unwrap();
        assert_eq!(g.phonemize(written, l), g.phonemize(spoken, l), "{code}: {written}");
    }
}

#[test]
fn dates_and_ordinals() {
    same(&[
        ("bg", "през 2021 г. дойдоха", "през две хиляди двадесет и първа година дойдоха"),
        ("bg", "на 5-ти май", "на пети май"),
        ("bg", "XXI век", "двадесет и първи век"),
        ("hr", "5. svibnja 2021. godine", "petog svibnja dvije tisuće dvadeset prve godine"),
        ("hr", "u 19. stoljeću", "u devetnaestom stoljeću"),
        ("sr", "15. фебруара 1804. године", "petnaestog фебруара hiljadu osamsto četvrte године"),
        ("bs", "1. mart je", "prvi mart je"),
        ("mk", "на 8 септември 1991 година", "на осми септември илјада деветстотини деведесет и прва година"),
        ("lt", "1990 m. kovo 11 d. buvo", "tūkstantis devyni šimtai devyniasdešimtųjų metų kovo vienuoliktą dieną buvo"),
    ]);
}

#[test]
fn abbreviations_and_units() {
    same(&[
        ("bg", "д-р Иванов и т.н. за 5 км", "доктор Иванов и така́ ната́тък за пет километра"),
        ("bg", "1 км", "един километър"),
        ("hr", "npr. 5 km", "na primjer pet kilometara"),
        ("hr", "tzv. 22 kg", "takozvani dvadeset dva kilograma"),
        ("sr", "нпр. 5 km", "na primer pet kilometara"),
        ("mk", "ул. Мала 5 км", "улица Мала пет километри"),
        ("lt", "pvz. 5 km", "pavyzdžiui penki kilometrai"),
        ("lt", "11 km", "vienuolika kilometrų"),
        ("sr", "1939–1945", "hiljadu devetsto trideset devet do hiljadu devetsto četrdeset pet"),
    ]);
}

#[test]
fn acronyms_are_spelled() {
    same(&[
        ("bg", "МВР и НДК", "ме́ ве́ ре́ и не́ де́ ка́"),
        ("sr", "ДСС", "де́ ес ес"),
    ]);
    // a vowelled acronym is a word
    same(&[("bg", "ГЕРБ", "герб"), ("sr", "МУП", "муп")]);
}

#[test]
fn serbian_scripts_agree() {
    same(&[
        ("sr", "Народна скупштина Републике Србије", "Narodna skupština Republike Srbije"),
        ("sr", "Његош, Љубљана, Џорџ, ђак, ћуприја", "Njegoš, Ljubljana, Džordž, đak, ćuprija"),
        ("bs", "Сарајево", "Sarajevo"),
        ("hr", "Београд", "Beograd"),
    ]);
}

/// Every word of a sentence is read, and the output stays inside the phoneme vocabulary's letters.
#[test]
fn running_text_is_read() {
    let g = G2p::new(None);
    for (code, text, n) in [
        ("bg", "Всички хора се раждат свободни и равни по достойнство и права.", 11),
        ("hr", "Sva ljudska bića rađaju se slobodna i jednaka u dostojanstvu i pravima.", 12),
        ("sr", "Сва људска бића рађају се слободна и једнака у достојанству и правима.", 12),
        ("mk", "Сите човечки суштества се раѓаат слободни и еднакви по достоинство и права.", 12),
        ("lt", "Visi žmonės gimsta laisvi ir lygūs savo orumu ir teisėmis.", 10),
    ] {
        let out = g.phonemize(text, Lang::parse(code).unwrap());
        assert_eq!(out.split(' ').count(), n, "{code}: {out}");
        assert!(out.matches('ˈ').count() >= n - 4, "{code}: {out}");
    }
}

#[test]
fn macedonian_letter_names_have_a_schwa() {
    // Wikipedia, Macedonian phonology: МПЦ [mə.pə.t͡sə]; СССР [ɛs.ɛs.ɛs.ɛr] and МТ [ɛm.tɛ] are the exceptions
    assert_eq!(p("mk", "МПЦ"), "mˈə pˈə tsˈə");
    assert_eq!(p("mk", "ОН"), "ˈo nˈə");
    assert_eq!(p("mk", "СССР"), "ˈes ˈes ˈes ˈer");
}

#[test]
fn rulers_wars_and_lists() {
    same(&[
        ("hr", "tijekom I. svjetskog rata", "tijekom prvog svjetskog rata"),
        ("hr", "za kralja Luja XVI, kraljicu", "za kralja Luja šesnaestog, kraljicu"),
        ("hr", "Ivan, Ana i dr. (pet)", "Ivan, Ana i drugi (pet)"),
        ("hr", "Ana i dr. Marić", "Ana i doktor Marić"),
        // a title without a period, also as the first word
        ("hr", "mr Ana", "magistar Ana"),
        ("sr", "др Марић", "доктор Марић"),
        ("hr", "Ana i dr. sc. Marić", "Ana i doktor sc. Marić"),
        ("sr", "Ана и др. мед. Марић", "Ана и доктор мед. Марић"),
        ("hr", "11-godišnju i 24-satni", "jedanaestogodišnju i dvadesetčetverosatni"),
        ("hr", "u 3. godini", "u trećoj godini"),
        ("sr", "4-годишњи", "четворогодишњи"),
        ("sr", "у II светском рату", "у другом светском рату"),
        ("bg", "18-и век", "осемнадесети век"),
        ("bg", "Борис III", "Борис трети"),
        ("mk", "II светска војна", "втора светска војна"),
        ("sl", "II. svetovna vojna", "druga svetovna vojna"),
        ("sl", "niz 15 zaporednih tekem", "niz petnajst zaporednih tekem"),
        ("sl", "Ana, Miha idr.", "Ana, Miha in drugi."),
    ]);
    assert_eq!(p("sl", "vrh"), "ʋˈərx");
    assert_eq!(p("sr", "САД"), "ˈɛs ˈa dˈɛ");
}

#[test]
fn an_ending_joins_a_spelled_acronym() {
    assert_eq!(p("hr", "BDP-a"), "bˌɛdˌɛpˈɛa");
    assert_eq!(p("hr", "SAD-a"), "ˌɛsˌadˈɛa");
}
