//! Long consonants of Amharic and Tigrinya verbs ([`polyg2p::eth_verbs`]).
use polyg2p::eth_verbs::EthVerbs;

fn marked(v: &EthVerbs, w: &str) -> String {
    let l: Vec<char> = w.chars().collect();
    let m = v.marks(&l).unwrap_or_default();
    l.iter().enumerate().flat_map(|(i, &c)| std::iter::once(c).chain(m.get(i).copied().unwrap_or(false).then_some('\u{135F}'))).collect()
}

/// Forms of verbs of every type, as the grammars give them (Leslau, Armbruster).
#[test]
fn amharic_types() {
    let v = EthVerbs::amharic();
    for w in [
        // type A: long in the perfect only; B: everywhere
        "ነገ፟ረ", "ይነግራል", "መንገር", "ፈለ፟ገ", "ይፈል፟ጋል", "መፈለ፟ግ", "ጨመ፟ረ", "ይጨም፟ራል",
        // passive, causative
        "ተነገ፟ረ", "ይነ፟ገ፟ራል", "መነ፟ገር", "አስጀመ፟ረ", "ያስፈል፟ጋል", "ማስጀመ፟ር",
        // C, four radicals, reduplicated
        "ማረ፟ከ", "ይማር፟ካል", "ተመለከ፟ተ", "ይመ፟ለከ፟ታል", "ሰባበ፟ረ", "ይሰባብ፟ራል",
        // last radical lost
        "መጣ፟", "ገባ፟ች", "ይገባል", "ሰጠ፟ው", "ተለየ፟", "የተሰጠ፟",
        // prefixes, endings
        "የሚፈል፟ጉ", "እፈል፟ጋለ፟ሁ", "ይሰብራሉ፟", "ሰጠ፟ን", "ደረ፟ሰባቸ፟ው", "እንዲፈል፟ግ", "የነገ፟ረችው", "አልፈለ፟ገም",
    ] {
        assert_eq!(marked(v, &w.replace('\u{135F}', "")), w);
    }
}

/// The conjugation tables: A `ይፈልጥ` *yəfällət*, `ይፈልጡ` *yəfältu*; B `ይቕጽል` *yəqəṣṣəl*, long in every form.
#[test]
fn tigrinya_types() {
    let v = EthVerbs::tigrinya();
    for w in [
        "ፈለጠ", "ይፈል፟ጥ", "ይፈልጡ", "ፈሊጡ", "ዝፍለ፟ጥ", "ይፈ፟ለጥ", "ምፍላጥ", "ኣፍለጠ", "ዘፍል፟ጥ", "ተፈልጠ",
        "ቀጸ፟ለ", "ይቕጽ፟ል", "ይቕጽ፟ሉ", "ቀጺ፟ሉ", "ምቕጻ፟ል", "ተወሰ፟ኸ", "ጀሚ፟ሩ", "ኣይፈል፟ጥን", "ፈለጠኒ፟", "ይነግረካ፟", "ይቕጽ፟ሉኒ",
    ] {
        assert_eq!(marked(v, &w.replace('\u{135F}', "")), w);
    }
}

/// Words that only look like a verb form keep the plain reading.
#[test]
fn not_verbs() {
    for w in ["መልሳቸውን", "መስከረም", "ኢትዮጵያ", "አዲስ", "ሰላም", "ነገርን", "ቀናት", "ነገሩን", "ከነሱ"] {
        assert_eq!(marked(EthVerbs::amharic(), w), w);
    }
    for w in ["ሰለሙን", "በረኻ", "ኤርትራ"] {
        assert_eq!(marked(EthVerbs::tigrinya(), w), w);
    }
}

/// The vowel next to a long consonant is read, the one the plain syllables would put elsewhere is not.
#[test]
fn vowels_beside_a_long_consonant() {
    let p = polyg2p::G2p::new(None);
    for (lang, w, want) in [
        (polyg2p::Lang::Am, "ይፈልጋል", "jɨfəlːɨɡal"),
        (polyg2p::Lang::Am, "ይሰብራል", "jɨsəbral"),
        (polyg2p::Lang::Ti, "ይፈልጥ", "jɨfɐlːɨtʼ"),
        (polyg2p::Lang::Ti, "ይፈልጡ", "jɨfɐltʼu"),
        (polyg2p::Lang::Ti, "ይቕጽል", "jɨxʼɨsʼːɨl"),
        (polyg2p::Lang::Ti, "ምውሳኽ", "mɨwɨsːax"),
    ] {
        assert_eq!(p.phonemize(w, lang).trim(), want, "{w}");
    }
}
