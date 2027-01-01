//! Rules of the Romance languages, Hungarian and Finnish that hold for a class of words. One or more members of each class.
use polyg2p::{G2p, Lang};

fn all(lang: &str, cases: &[(&str, &str)]) {
    let (g, l) = (G2p::new(None), Lang::parse(lang).unwrap());
    let bad: Vec<String> = cases
        .iter()
        .filter_map(|(t, want)| {
            let got = g.phonemize(t, l).trim().to_string();
            (got != *want).then(|| format!("{t}: want {want}, got {got}"))
        })
        .collect();
    assert!(bad.is_empty(), "{lang}\n{}", bad.join("\n"));
}

#[test]
fn french() {
    all("fr", &[
        ("cosinus", "kozinˈys"),
        ("suggérer", "syɡʒeʁˈe"),
        ("psychiatre", "psikjˈatʁ"),
        ("psychisme", "psiʃˈism"),
        ("orchidée", "ɔʁkidˈe"),
        ("adéquat", "adekwˈa"),
        ("courrait", "kuʁʁˈɛ"),
        ("mourait", "muʁˈɛ"),
        ("redressement", "ʁədʁɛsmˈɑ̃"),
        ("aiguille", "eɡyˈij"),
        ("presbytère", "pʁɛzbitˈɛʁ"),
        ("billion", "biljˈɔ̃"),
    ]);
}

#[test]
fn italian() {
    all("it", &[
        ("prodotte", "prodˈotːe"),
        ("ventesima", "ventˈɛzima"),
        ("mantenne", "mantˈenne"),
        ("trentenne", "trentˈɛnne"),
        ("mettetela", "metːˈetela"),
        ("mettitela", "mˈetːitela"),
        ("lasciatela", "laʃˈatela"),
        ("ragnatela", "raɲatˈela"),
        ("toilette", "toilˈɛtːe"),
        ("scopo", "skˈɔpo"),
        ("michela", "mikˈɛla"),
        ("zazzere", "ʣˈaʣːere"),
        ("gallette", "ɡallˈetːe"),
        ("cavallette", "kavallˈetːe"),
        ("infette", "infˈɛtːe"),
        ("perdonagliela", "perdˈonaʎela"),
        ("prendigliele", "prˈɛndiʎele"),
        ("toglilo", "tˈɔʎilo"),
        ("toglielo", "tˈɔʎelo"),
        ("coglila", "kˈɔʎila"),
        ("sciogliti", "ʃˈɔʎitɪ"),
        ("distogli", "distˈɔʎɪ"),
        ("sceglilo", "ʃˈeʎilo"),
        ("svegliami", "zvˈeʎamɪ"),
        ("pigliane", "pˈiʎane"),
        ("tagliatela", "taʎˈatela"),
        ("svegliati", "zvˈeʎatɪ"),
        ("fogliami", "foʎˈamɪ"),
        ("diglielo", "dˈiʎelo"),
        ("mandaglielo", "mˈandaʎelo"),
        ("telefonaglielo", "telˈɛfonaʎelo"),
        ("dimenticaglielo", "dimˈentikaʎelo"),
        ("ordinaglielo", "ˈordinaʎelo"),
        ("leggiglielo", "lˈɛʤːiʎelo"),
        ("rieccoglielo", "riˈɛkːoʎelo"),
        ("proporgliela", "propˈorʎela"),
        ("gillette", "ʤillˈɛtːe"),
        ("galette", "ɡalˈɛtːe"),
        ("tresette", "trezˈɛtːe"),
        ("diciasette", "diʧazˈɛtːe"),
        ("scopa", "skˈopa"),
        ("sperano", "spˈɛrano"),
        ("sonno", "sˈonno"),
        ("ungheresi", "ʊŋɡerˈezɪ"),
        ("volano", "vˈolano"),
        ("beige", "bɛʒ"),
        ("centrocampo", "ʧɛntrokˈampo"),
        ("glicemia", "ɡliʧemˈia"),
        ("geroglifico", "ʤeroɡlˈifiko"),
        ("conseguono", "konsˈɛɡwono"),
        ("omogeneo", "omoʤˈɛneo"),
        ("conoscendo", "konoʃˈɛndo"),
        ("mezzo", "mˈɛʣːo"),
        ("pizza", "pˈitsːa"),
        ("terremoto", "terɾemˈɔto"),
    ]);
}

#[test]
fn brazilian_portuguese() {
    all("pt", &[
        ("festinha", "fɛsʧˈiɲæ"),
        ("certinho", "sˌɛɾəʧˈiɲʊ"),
        ("cafezinho", "kˌafɛzˈiɲʊ"),
        ("emprego", "eɪmprˈeɡʊ"),
        ("endereço", "ˌeɪŋdeɾˈesʊ"),
        ("venderam", "veɪŋdˈeɾɐ̃ʊ̃"),
        ("comesse", "komˈesy"),
        ("fizeram", "fizˈɛɾɐ̃ʊ̃"),
        ("coxinha", "koʃˈiɲæ"),
        ("sequestro", "sekwˈɛstrʊ"),
        ("bilíngue", "bilˈiŋɡwy"),
        ("sogra", "sˈɔɡræ"),
        ("o emprego", "ʊ eɪmprˈeɡʊ"),
        ("eu emprego", "ˈeʊ eɪmprˈɛɡʊ"),
    ]);
}

#[test]
fn european_portuguese() {
    all("pt-pt", &[
        ("download", "dˈaʊnlˌowd"),
        ("strike", "stɾˈaɪkɨ"),
        ("chips", "ʧˈipʃ"),
        ("sand", "sˈɐ̃ŋd"),
        ("software", "sˈɔftwɛɾ"),
        ("controle", "koŋtɾˈɔlɨ"),
        ("comboio", "kombˈɔɪʊ"),
        ("atração", "ˌɐtɾasˈɐ̃ʊ̃"),
        ("fascista", "faʃsˈiʃtɐ"),
        ("interação", "ˌiŋtɛɾasˈɐ̃ʊ̃"),
        ("elétrico", "ilˈɛtɾikʊ"),
        ("eletricidade", "ˌilɛtɾˌisidˈadɨ"),
        ("televisão", "tˌɨlɨvizˈɐ̃ʊ̃"),
        ("telefone", "tˌɨlɨfˈɔnɨ"),
        ("automático", "ˌaʊtumˈatikʊ"),
        ("preocupar", "pɾˌiukupˈaɾ"),
        ("república", "ʁɛpˈublikɐ"),
    ]);
}

#[test]
fn romanian() {
    all("ro", &[
        ("rachiu", "rakˈiʊ"),
        ("burghiu", "burɡˈiʊ"),
        ("voință", "voˈintsə"),
        ("voinic", "vojnˈik"),
        ("considerăm", "kˌonsideɾˈəm"),
        ("fuserăm", "fusˈeɾəm"),
        ("chinezoaică", "kˌinezˈɔaɪkə"),
        ("prozaic", "prozˈaɪk"),
        ("laparoplastie", "lˌapaɾˌoplastˈie"),
        ("făcu", "fəkˈu"),
        ("a formula", "a fˌormulˈa"),
        ("formula", "fˈormulˌa"),
        ("a doua", "a dˈowa"),
    ]);
}

#[test]
fn catalan() {
    all("ca", &[
        ("migdia", "miʤdˈiə"),
        ("migjorn", "miʤˈorn"),
        ("puigcerdà", "puʧsərðˈa"),
        ("postgrau", "pɔzɡɾˈaw"),
        ("fongs", "fˈoŋs"),
        ("trencaclosques", "tɾɛŋkəklˈɔskəs"),
        ("saltamartí", "saltəmərtˈi"),
        ("contrasenya", "kontɾəsˈɛɲə"),
        ("antisemita", "antisəmˈitə"),
        ("mamífer", "məmˈifər"),
        ("bipolar", "bipulˈar"),
        ("sobrepassat", "suβɾəpəsˈat"),
        ("sobretaula", "soβɾətˈawlə"),
        ("talment", "tˈalmˈen"),
        ("lliurement", "ʎˈiwɾəmˈen"),
        ("matalàs", "mətəlˈas"),
    ]);
}

#[test]
fn hungarian() {
    all("hu", &[
        ("cseh", "ʧˈɛ"),
        ("Csehország", "ʧˈɛorsaːɡ"),
        ("éhség", "ˈeːʃeːɡ"),
        ("éhes", "ˈeːhɛʃ"),
        ("harminchat", "hˈɑrmintshɑt"),
        ("lánchíd", "lˈaːntshiːd"),
        ("technika", "tˈɛhnikɑ"),
        ("Schmidt", "ʃmˈitː"),
        ("Athén", "ˈɑteːn"),
        ("láthat", "lˈaːthɑt"),
    ]);
}

#[test]
fn finnish() {
    all("fi", &[
        ("tshekki", "ʧˈekːɪ"),
        ("uushallitus", "ˈuːshalːɪtus"),
        ("yuma", "jˈuma"),
        ("maya", "mˈaja"),
        ("dieselmoottori", "dˈiːselmˌoːtːorɪ"),
        ("wieniläinen", "vˈiːnɪlˌæinen"),
        ("Guinea", "ɡˈinea"),
    ]);
}

#[test]
fn spanish() {
    all("es", &[
        ("subrayar", "sˌuβraʝˈaɾ"),
        ("subregional", "sˌuβrexjonˈal"),
        ("subrepticio", "sˌuβɾeptˈiθjo"),
        ("abrazo", "aβɾˈaθo"),
    ]);
}
