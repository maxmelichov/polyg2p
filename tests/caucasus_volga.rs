//! Rule files of the Caucasus, Aramaic, the Volga and Siberia.
use polyg2p::{G2p, Lang};

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

#[test]
fn words() {
    for (l, w, ph) in [
        // aii: a yodh keeps e long, short a before a closing waw, v, a silent last yodh, the ten of the teens, 100
        ("aii", "ܒܹܝܬ", "bˈeːt"),
        ("aii", "ܝܵܘܡܵܐ", "jˈawmɑː"),
        ("aii", "ܗܵܘܝܼ", "hˈɑːwiː"),
        ("aii", "ܒ̮ܵܝܪܘܿܣ", "vˈɑːjroːs"),
        ("aii", "ܐܲܢ݇ܬܝ", "ʔˈat"),
        ("aii", "ܬܠܵܬ݂ܲܥܸܣܪܹܐ", "tlɑːθaʕˈɪsreː"),
        ("aii", "100", "ʔˈɪmmɑː"),
        // syc: a long hard t behind a silent n
        ("syc", "ܡܕ݂ܝܼܢ݇ܬܵܐ", "məðˈittɑ"),
        ("syc", "ܫܲܢ݇ܬܵܐ", "ʃˈattɑ"),
        // ab: ы beside ҩ, и between a consonant and a vowel
        ("ab", "арҵаҩы", "arʦʼˈaɥʏ"),
        ("ab", "аҩны", "aɥnˈə"),
        ("ab", "ақьаҳиа", "akʲʰaħˈəja"),
        // bua: the stressed vowel of a Russian loan is long
        ("bua", "фонд", "fˈɔːnd"),
        ("bua", "федераци", "fʲˈedʲeraːʦi"),
        ("bua", "республикын", "rʲespʊːblikˈɨːŋ"),
        ("bua", "хони", "χˈɔni"),
        // gld kpy: a long nasal vowel, a long m
        ("gld", "амба̄н", "ambãː"),
        ("kpy", "гыммо", "ɣˈəmːo"),
        // myv: the ones after a ten are written with it
        ("myv", "21", "kˈomsʲvejkeje"),
        ("myv", "200", "kˈavto sʲˈatː"),
        ("myv", "2000", "kˈavto tʲˈoʒa"),
        // koi sjd: number words are one word with one stress
        ("koi", "14", "dˈaɕɲoʎ"),
        ("koi", "25", "kˈɨɡdas ʋˈit"),
        ("sjd", "20", "kˈuːhtlɒɡʲkʲ"),
        // mhr
        ("mhr", "Йошкар-Ола", "joʃkɑɾolˈɑ"),
        // Latin letters typed inside a Cyrillic word are read, a Latin word stays Latin
        ("kv", "вöлi", "ʋˈɘli"),
        ("koi", "Öврам", "ˈɘʋram"),
        ("mhr", "кöн", "kˈøn"),
        ("bua", "xэлэн", "xˈeleŋ"),
        ("os", "æмæ", "ɐmɐ"),
        ("ady", "aдыгэбзэ", "aːdəɣˈabza"),
        ("av", "the", "ðə"),
    ] {
        assert_eq!(p(l, w), ph, "{l} {w}");
    }
}
