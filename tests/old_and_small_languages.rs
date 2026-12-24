//! Rules of languages with a low score on their word lists: Old English, Hunsrik, Marshallese, Sámi and others.
use polyg2p::{G2p, Lang};

#[test]
fn readings() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    let g = G2p::new(Some(&dir));
    for (l, w, e) in [
        // Old English: seams of compounds, g and c, vowel length
        ("ang", "manigfeald colsweart gesiehþ uncuþ hengest", "mˈɑnijfæɑld kˈolswæɑrt jesˈiyçθ ˈunkuːθ hˈenʤest"),
        ("ang", "sprecan hergian werian fiftigoþa lichama swa hu", "sprˈekɑn hˈerɣiɑn wˈerjɑn fˈiːftiɣoθɑ lˈiːkhɑmɑ swˈɑː hˈuː"),
        ("ang", "þin min wæron oþþe wolde", "θˈiːn mˈiːn wˈæːron ˈoθθe wˈolde"),
        ("ang", "isceald morgengifu forgifan beran", "ˈiːsʧæɑld mˈorɣenjivu forjˈivɑn bˈerɑn"),
        // Hunsrik: loanwords, monosyllables
        ("hrx", "Spitaal Bananne Papier politisch Prinzessin", "ʃpitˈɔːl panˈanə pʰapˈiːɐ pʰolˈiːtiʃ pɾˈinʦesin"),
        ("hrx", "Schlof Ruf Worte kleenest Manga", "ʃlˈoːf ɾˈuːf vˈɔtə klˈeːnəʃt mˈaŋka"),
        ("ang", "middangeard orsorg modgeþanc fulfremman forstas aþum", "mˈiddɑnjæɑrd ˈorsorɣ mˈoːdjeθɑŋk fˈulfremmɑn fˈorstɑs ˈɑːθum"),
        ("hrx", "Mexiko Mulunguh Handschuh Liebesbrief", "mˈeksiko muluŋkˈuː hˈanʧˌuː lˈipespɾˌiːf"),
        ("hrx", "Amigo Terreno Maniok massiv sibzen", "amˈiːko tʰɛɾˈeːno mˈaniok masˈiːf sˈipʦn̩"),
        // Marshallese: -in, ua, kk
        ("mah", "jojoin abbain jain Kuajleen jakkūramen otem", "tʲozʲounʲ ɑppˠɑɯnʲ tʲɑinʲ kʷuwɑzʲlʲeːnʲ tʲɑkkɯrˠɑmʲɛnʲ wʌdˠʌmʲ"),
        // Sámi
        ("sma", "plaave åadtjodh vaedtsedh", "pʰlˈɑːve ˈoɑtʧut vˈaːtʦet"),
        ("se", "livččiide negatiiva autoritehta", "lˈivtʧijte nˈekatˌijːva ˈauːtʰˌoriːtʰeːhta"),
        // Gothic, Aramaic, Western Apache
        ("got", "laisareis þus þusundi hauhjan", "lˈɛːsaːriːs θˈus θˈuːsundi hˈɔːxjan"),
        ("arc", "רוּמָּנָא", "rummɑnˈɑ"),
        ("apw", "tlʼizh", "tɬʼɪʒ˩"),
    ] {
        assert_eq!(g.phonemize(w, Lang::parse(l).unwrap()), e, "{l} {w}");
    }
}
