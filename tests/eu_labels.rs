//! European label fixes: whole-sentence cases for the rule fixes of this branch (no data directory needed).
use polyg2p::{G2p, Lang};

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

/// A sentence-initial capital one-letter preposition is the word (Wiktionary pl `w`, `z`; cs `s`, `z`, `k`, `v`):
/// the text reads exactly as its lower-case spelling; a lone capital elsewhere stays a letter name.
#[test]
fn capital_prepositions() {
    for (l, a, b) in [
        ("pl", "W tej chwili.", "w tej chwili."), ("pl", "Z tego.", "z tego."),
        ("cs", "S tebou.", "s tebou."), ("cs", "Z toho.", "z toho."), ("cs", "K domu.", "k domu."), ("cs", "V domě.", "v domě."),
        ("cs", "Byl tam. S cizími věcmi.", "Byl tam. s cizími věcmi."),
    ] {
        assert_eq!(p(l, a), p(l, b), "{a}");
    }
    assert!(p("cs", "Je to vitamín K.").ends_with("kˈaː."));
    assert!(p("pl", "To jest punkt Z.").ends_with("zˈɛt."));
}

/// Pre-1934 Dutch spelling: sch after a consonant (end / -e / -en) and ssch read s; real sch words are untouched.
#[test]
fn dutch_old_spelling() {
    for (a, b) in [
        ("menschen", "mensen"), ("mensch", "mens"), ("Duitsche", "Duitse"), ("Haagsche", "Haagse"), ("versch", "vers"),
        ("tusschen", "tussen"), ("wasschen", "wassen"), ("frissche", "frisse"), ("Vlaamsche", "Vlaamse"), ("Fransche", "Franse"),
    ] {
        assert_eq!(p("nl", a), p("nl", b), "{a}");
    }
    for w in ["school", "handschoen", "misschien", "geschenk", "schenen", "schip"] {
        assert!(p("nl", w).contains("sx"), "{w}: {}", p("nl", w));
    }
    // archaic articles are unstressed; 't / 's without the apostrophe; Den Haag keeps its full vowel
    assert_eq!(p("nl", "eene"), "ənə");
    assert!(p("nl", "der man").starts_with("dɛr "));
    assert_eq!(p("nl", "t is dat"), p("nl", "'t is dat"));
    assert_eq!(p("nl", "s avonds"), p("nl", "'s avonds"));
    assert!(p("nl", "Den Haag").starts_with("dɛn "));
}

/// Abbreviations are expanded and their own period is dropped mid-sentence (sv, cs); sv `Tom` the name.
#[test]
fn abbreviations_sv_cs() {
    assert_eq!(p("sv", "T.ex. kan man det."), p("sv", "Till exempel kan man det."));
    assert_eq!(p("sv", "Vi kom, d.v.s. vi gick."), p("sv", "Vi kom, det vill säga vi gick."));
    assert_eq!(p("sv", "Det finns bl.a. katter."), p("sv", "Det finns bland annat katter."));
    assert_eq!(p("cs", "Tzv. nové věci."), p("cs", "Takzvaný nové věci."));
    assert_eq!(p("cs", "Koupil chleba, mléko atd. Pak šel."), p("cs", "Koupil chleba, mléko a tak dále. Pak šel."));
    assert!(p("sv", "Tom är här.").starts_with("tˈɔm "));
    assert!(p("sv", "en tom flaska").contains("tˈuːm"));
}

/// Turkish -ca/-ce takes no stress, -ınca/-ince stresses its own first vowel; stems that merely end in them keep final stress.
#[test]
fn turkish_ce_stress() {
    assert_eq!(p("tr", "güzelce"), "ɟyzˈælʤɛ");
    assert_eq!(p("tr", "gelince"), "ɟelˈɪnʤɛ");
    assert!(p("tr", "İngilizce").contains("lˈɪzʤɛ"));
    for (w, ph) in [("gece", "ɟeʤˈɛ"), ("hoca", "hoʤˈa"), ("bahçe", "bahʧˈɛ"), ("karınca", "kaɾˈɯnʤa"), ("Türkçe", "tˈʏrkʧɛ"), ("bence", "bˈænʤɛ")] {
        assert_eq!(p("tr", w), ph, "{w}");
    }
}

/// French compass points (fr.wiktionary nord-est). `-tions` has no context rule: the noun reading /sjɔ̃/ everywhere.
#[test]
fn french_compass_and_tions() {
    assert!(p("fr", "le nord-est").ends_with("nɔʁˈɛst"));
    assert!(p("fr", "le sud-ouest.").contains("sydwˈɛst"));
    assert!(p("fr", "à l'est").ends_with("lˈɛst"));
    assert!(p("fr", "nous portions des sacs").contains("pɔʁsjˈɔ̃"));
    assert!(p("fr", "les portions sont petites").contains("pɔʁsjˈɔ̃"));
}

/// Ordinals written with a digit: cs/hu `N.` before a lower-case word, el digits + ending.
#[test]
fn digit_ordinals() {
    assert_eq!(p("cs", "5. května"), p("cs", "pátého května"));
    assert_eq!(p("cs", "21. ledna"), p("cs", "dvacátého prvního ledna"));
    assert_eq!(p("cs", "3. patro"), p("cs", "třetí patro"));
    assert_eq!(p("hu", "5. napon"), p("hu", "ötödik napon"));
    assert_eq!(p("hu", "21. század"), p("hu", "huszonegyedik század"));
    assert_eq!(p("hu", "32. nap"), p("hu", "harminckettedik nap"));
    // a sentence-ending number keeps its period and stays a cardinal
    assert_eq!(p("cs", "Je to 5."), p("cs", "Je to pět."));
    assert_eq!(p("el", "21ου αιώνα"), p("el", "εικοστού πρώτου αιώνα"));
    assert_eq!(p("el", "1η Μαΐου"), p("el", "πρώτη Μαΐου"));
    assert_eq!(p("el", "4ο"), p("el", "τέταρτο"));
    assert_eq!(p("el", "4ου"), p("el", "τετάρτου"));
}

/// Romanian final -i after a consonant: one palatal offglide.
#[test]
fn romanian_single_palatal() {
    assert_eq!(p("ro", "buni"), "bˈunʲ");
    for w in ["pomi", "oameni", "faceți", "nu-mi"] {
        assert!(!p("ro", w).contains("ʲʲ"), "{w}");
    }
    assert_eq!(p("ro", "aici"), "aˈiʧʲ");
    assert_eq!(p("ro", "lupii"), "lˈupiɪ");
}

/// Greek: a secondary stress after the primary survives only before an enclitic.
#[test]
fn greek_final_secondary() {
    assert_eq!(p("el", "άνθρωπος"), "ˈanθropos");
    assert_eq!(p("el", "αυτοκίνητο"), "ˌaftocˈinito");
    assert!(p("el", "άνθρωπος μου").contains("ˈanθropˌos") || p("el", "άνθρωπος μου").contains("ˈanθropˌoz"));
}

/// Hungarian articles a/az carry no stress before their noun phrase; `egy` keeps its dictionary stress (no next-word rule).
#[test]
fn hungarian_articles() {
    assert_eq!(p("hu", "az ember"), "ɑz ˈɛmbɛr");
    assert_eq!(p("hu", "a ház"), "ɑ hˈaːz");
    assert_eq!(p("hu", "egy ház"), "ˈɛcː hˈaːz");
    assert_eq!(p("hu", "Ez az."), "ˈɛz ˈɑz.");
    assert_eq!(p("hu", "egy kettő"), "ˈɛcː kˈɛtːøː");
}

/// Swedish long u carries its length mark like the other long vowels.
#[test]
fn swedish_long_u() {
    assert_eq!(p("sv", "hus"), "hˈʉːs");
    assert_eq!(p("sv", "ful"), "fˈʉːl");
    assert!(!p("sv", "huset sjuk nu").contains("ʉ ") && !p("sv", "huset sjuk nu").replace("ʉː", "").contains('ʉ'));
}

/// Review fixes: l'est verb vs compass, Dutch place names, German Straßburg, Czech ordinal agreement, Greek clitics.
#[test]
fn review_fixes_1128() {
    assert!(p("fr", "vers l'est").ends_with("lˈɛst"));
    for t in ["Den Bosch", "Den Helder", "Den Haag"] {
        assert!(p("nl", t).starts_with("dɛn "), "{t}");
    }
    assert!(p("de", "Straßburg").contains("ˈɑːs"), "{}", p("de", "Straßburg"));
    assert_eq!(p("cs", "5. května"), p("cs", "pátého května"));
    assert_eq!(p("cs", "3. patro"), p("cs", "třetí patro"));
}

#[test]
fn hungarian_demonstrative_az_a() {
    // no demonstrative exception: `az` is the article before any word
    assert_eq!(p("hu", "az a ház"), "ɑz ɑ hˈaːz");
    assert_eq!(p("hu", "az ember"), "ɑz ˈɛmbɛr");
}

/// Czech `se` stays the unstressed pronoun clitic and is not joined to the next word (the cue rule lost to the plain reading on the UD test).
#[test]
fn cs_se_not_joined() {
    assert_eq!(p("cs", "Šel se mnou domů."), "ʃˈel se mnˈoʊ dˈomuː.");
    assert_eq!(p("cs", "Smál se se sestrou."), "smˈaːl se se sˈestroʊ.");
}

/// French `l'est` after a subject pronoun or `ne` is the verb, else the compass point; `tous` before its noun phrase is
/// the determiner /tu/, else the pronoun /tus/; `neuf` /nœv/ before ans/heures/autres/hommes is fixed sandhi.
#[test]
fn fr_est_tous_neuf() {
    assert_eq!(p("fr", "Il l'est aussi."), "il lɛt osˈi.");
    assert!(p("fr", "Je crois qu'il l'est.").ends_with("kil lɛ."), "{}", p("fr", "Je crois qu'il l'est."));
    assert!(p("fr", "Le vent vient de l'est.").ends_with("lˈɛst."));
    assert_eq!(p("fr", "Ils sont tous partis."), "il sˈɔ̃ tus paʁtˈi.");
    assert!(p("fr", "Ils ont tous voulu.").contains(" tus "));
    assert!(p("fr", "Ils sont tous ensemble.").contains("tus "));
    assert!(p("fr", "tous les jours").starts_with("tu "));
    assert!(p("fr", "de tous côtés").contains(" tu "));
    assert!(p("fr", "Tous droits réservés.").starts_with("tu dʁ"), "{}", p("fr", "Tous droits réservés."));
    assert!(p("fr", "Nous acceptons tous types de paiement.").contains(" tu tˈip"));
    assert!(p("fr", "Un film tous publics.").contains(" tu pybl"));
    assert!(p("fr", "Ils sont tous membres du club.").contains(" tus "));
    // not more /plys/, no longer /ply/
    assert!(p("fr", "Je n'en veux pas plus.").ends_with("plˈys."));
    assert!(p("fr", "Je n'en veux plus.").ends_with("plˈy."));
    assert!(p("fr", "Je n'en veux pas non plus.").ends_with("plˈy."));
    // neuf is fixed lexical sandhi (/v/ before ans, heures, autres, hommes), not a sense decision
    assert!(p("fr", "neuf heures").starts_with("nˈœv "), "{}", p("fr", "neuf heures"));
    assert!(p("fr", "neuf euros").starts_with("nˈœf "), "{}", p("fr", "neuf euros"));
}

/// Liaison and the forms adjectives take before a vowel, inverted verbs, negative `plus`, silent -ent.
#[test]
fn fr_liaison_forms() {
    for (t, x) in [
        ("dit-il", "dit"), ("les États-Unis", "etazyn"), ("un bon ami", "bɔn"), ("son ancien élève", "ɑ̃sjɛn"),
        ("le premier homme", "pʁəmjɛʁ"), ("quant à lui", "kɑ̃t"), ("il ne veut plus rien", "ply "),
        ("Louis XIV", "katˈɔʁz"), ("au XIXe siècle", "diznœvjɛm"), ("louis xviii", "dizyˈit"), ("chapitre vi", "sˈis"),
    ] {
        let got = p("fr", t);
        assert!(got.contains(x) || got.replace(['ˈ', 'ˌ'], "").contains(&x.replace(['ˈ', 'ˌ'], "")), "{t} -> {got}");
    }
    assert!(p("fr", "Ce sera son dernier vol.").ends_with("vˈɔl."), "{}", p("fr", "Ce sera son dernier vol."));
    assert!(p("fr", "Il aime son art. Nous aussi.").contains("aʁ. "), "{}", p("fr", "Il aime son art. Nous aussi."));
    assert!(p("fr", "vol. 3").starts_with("vɔlˈym"));
    // plain words that look like numerals stay words
    assert!(p("fr", "la vie est belle").contains("vˈi"));
    assert_eq!(p("fr", "le ver"), "lə vˈɛʁ");
    assert!(p("fr", "un film classé ixe").ends_with("ˈiks"), "{}", p("fr", "un film classé ixe"));
    assert!(p("fr", "au ixe siècle").contains("nœvjˈɛm"));
    assert!(p("fr", "la ixe olympiade").contains("nœvjˈɛm"));
    assert_eq!(p("fr", "Séville"), "sevˈij");
    assert_eq!(p("fr", "Belleville"), "bɛlvˈil");
}

/// Spanish: `Mr.` is a title (no pause), `rio` without its accent is the river except after a clitic pronoun.
#[test]
fn es_mr_and_rio() {
    assert_eq!(p("es", "Mr. Smith"), "mˈisteɾ esmˈiθ");
    assert!(p("es", "El rio es largo.").contains("rˈio"));
    assert!(p("es", "Juan se rio mucho.").contains("riˈo"));
}
