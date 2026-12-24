//! Rules of the rule files of Assamese, Javanese, Sundanese, Guarani, Quechua and Philippine languages, one word or number each.
//! The source of every rule is in docs/results/<code>.md.
use polyg2p::{G2p, Lang};

#[test]
fn words_and_numbers() {
    let g = G2p::new(None);
    for (l, t, ipa) in [
        ("as", "১১ ১২ ১০০ ২০", "ˈɛɡʱaɹɔ bˈaɹɔ ˈɛxɔ bˈis"),
        ("as", "স্বাধীন নামঘৰ আনন্দ বান্ধ", "sˈadʱin nˈamɡʱɔɹ ˈanɔndɔ bˈandʱ"),
        ("jv", "dipunkersani dipungelar diiloni", "dipunkərsˈani dipunɡəlˈar diilˈɔni"),
        ("jv", "kompa kopi arya aritmatika", "kˈompɔ kˈɔpi ˈarjɔ aritmatˈika"),
        ("jv", "3 km", "təlˈʊŋ kilomˈetər"),
        ("jv", "5 kucing", "lˈimɔ kˈuʧɪŋ"),
        ("su", "ngajalankeun nunjukkeun", "ŋaʤalˈankɤn nuɲʤˈukɤn"),
        ("gn", "ñe'ẽryru mitãme", "ɲẽʔẽɾɨɾˈu mĩtˈãmẽ"),
        ("qu", "ñuqanchik llamk'ay", "ɲoqˈanʧis ʎˈaŋkʼaj"),
        ("quy", "ñuqanchik llamk'ay", "ɲoχˈanʧik ʎˈamkaj"),
        ("ceb", "3 km", "tulˈo ka kilomˈetɾo"),
        ("pag", "talo labintalo presidente 3 km", "talˈo labintalˈo pɾesidˈente talˈo kilomˈetɾo"),
        ("min", "anak-anak duduak-duduak", "anaʔˈanaʔ duduəʔdˈuduəʔ"),
        ("bin", "200 3", "uɾi eha"),
    ] {
        assert_eq!(g.phonemize(t, Lang::parse(l).unwrap()), ipa, "{l} {t}");
    }
}
