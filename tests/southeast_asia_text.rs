//! Text of the languages that write no spaces between words: signs, units, thousands and hyphens end to end.
use polyg2p::{G2p, Lang};

fn p(l: &str, t: &str) -> String {
    G2p::new(None).phonemize(t, Lang::parse(l).unwrap())
}

#[test]
fn burmese_signs_reach_the_reader() {
    for (t, s) in [("သူ၏ စာအုပ်", "ʔḭ˥˧"), ("ကွင်းများ၌", "n̥aɪʔ"), ("ပို၍", "jwḛ˥˧"), ("၎င်းက", "ləɡaʊɴ˥")] {
        assert!(p("my", t).contains(s), "{t}: {}", p("my", t));
    }
}

#[test]
fn burmese_signs_beside_other_letters() {
    for w in ["Google", "WHO", "iPhone"] {
        assert_eq!(p("my", &format!("{w}၏ စာ")), p("my", &format!("{w} ၏ စာ")));
    }
    // the signs are no letters of Shan: the word before one keeps its last tone
    assert_eq!(p("shn", "သူ၏ စာအုပ်"), p("shn", "သူ စာအုပ်"));
}

#[test]
fn unit_symbols_are_words() {
    for (l, sym, w) in [("th", "5 km", "5 กิโลเมตร"), ("lo", "5 km", "5 ກິໂລແມັດ"), ("km", "5 km", "5 គីឡូម៉ែត្រ"), ("my", "5 km", "5 ကီလိုမီတာ"), ("my", "၅ km", "5 ကီလိုမီတာ"), ("my", "၁၀၀m", "100 မီတာ"), ("hi", "५ km", "5 km"), ("th", "5 Hz", "5 เฮิด"), ("th", "5 GHz", "5 กิกะเฮิด"), ("th", "5 TB", "5 เทราไบต์")] {
        assert_eq!(p(l, sym), p(l, w), "{l} {sym}");
    }
}

#[test]
fn lao_and_khmer_take_either_thousands_sign() {
    for l in ["lo", "km"] {
        assert_eq!(p(l, "7,000"), p(l, "7000"));
        assert_eq!(p(l, "400,000"), p(l, "400000"));
        assert_eq!(p(l, "7.000"), p(l, "7000"));
        assert_ne!(p(l, "3,14"), p(l, "314"));
        assert_ne!(p(l, "0,125"), p(l, "125"));
    }
}

#[test]
fn both_words_around_a_hyphen_are_read() {
    for (l, a, b) in [("th", "ไทย", "ลาว"), ("th", "บัฟฟาโล", "พิตส์เบิร์ก"), ("lo", "ລາວ", "ໄທ"), ("km", "ថៃ", "ឡាវ")] {
        assert_eq!(p(l, &format!("{a}-{b}")), format!("{} {}", p(l, a), p(l, b)), "{l}");
    }
}

#[test]
fn pao_rimes() {
    for (w, r) in [("လုံး", "loŋ˦"), ("သွံ", "som˨˩"), ("လစ်", "lit˧˥"), ("သွစ်", "sɔt˧˥"), ("ဆွတ်", "cʰut˧˥"), ("ကွတ်ꩻ", "kut˨˩"), ("နွိတ်ꩻ", "nɯt˨˩"), ("နွတ်", "nɯt˧˥"), ("တွမ်ႏ", "tɔm˧"), ("ပွုံႏ", "pɯŋ˧"), ("ဟွဥ်", "hən˨˩"), ("မဲဥ်း", "mɛn˦"), ("ပင်လယ်", "paŋ˨˩lɛ˨˩"), ("ခမ်း", "kʰam˦")] {
        assert_eq!(p("blk", w), r, "{w}");
    }
}

#[test]
fn tibetan_silent_nasals_between_syllables() {
    // Sung and Lha Byams Rgyal, lesson 4.3.3: silent མ འ ལ are heard after a vowel; not འ before an aspirate, and not after ག
    for (w, r) in [("དགའ་ལྡན", "kan˩˨tɛ̃˥˥"), ("བོད་ལྗོངས", "pʰø̃˩˨tɕoŋ˥˨"), ("ཨ་མདོ", "ʔam˥˥to˥˥"), ("ས་འགུལ", "saŋ˥˥kyː˥˥"), ("ལ་མགོ", "laŋ˩˨ko˥˥"), ("གཟའ་འཁོར", "sa˩˨koː˥˥"), ("ལྷག་མཐོང", "ɬaʔ˥˥toŋ˥˥"), ("སྐྱིད", "ci˥˨")] {
        assert_eq!(p("bo", w), r, "{w}");
    }
    // the genitive འི ends a word
    assert!(p("bo", "རྒྱ་མཚོའི་ངོས").starts_with("cam˩˨"));
}

#[test]
fn mon_rimes() {
    for (w, r) in [("အခိၚ်", "ʔəkʰoiŋ"), ("ဥပမာ", "ʔuʔpəma"), ("ဥ", "ʔu"), ("ဖရာပ်", "hərap")] {
        assert_eq!(p("mnw", w), r, "{w}");
    }
}

#[test]
fn malay_in_arabic_letters() {
    // read as the same words in Latin letters
    for (a, l) in [
        ("اداکه اندا تاهو دمان رومه ساي؟", "Adakah anda tahu di mana rumah saya?"),
        ("کامي ڤرݢي ک سکوله ڤد هاري اين", "Kami pergi ke sekolah pada hari ini"),
        ("ڤمبڠونن کبودايان دان ڤنديديقن", "pembangunan kebudayaan dan pendidikan"),
        ("بوکو٢ يڠ باڽق", "buku-buku yang banyak"),
        ("بکرجا برورنا ممبنتوق ڤراوبتن مڠالمي", "bekerja berwarna membentuk perubatan mengalami"),
        ("ڤد ١٥ ۏيديو", "pada 15 video"),
        ("اوبت٢ن دان بواه٢نڽ يڠ باڽق", "ubat-ubatan dan buah-buahannya yang banyak"),
        ("دري سلاڠور ک جوهر دان ڤيراق", "dari Selangor ke Johor dan Perak"),
        ("کومڤوتر، اورݢانيساسي دان ڤروتيس", "komputer, organisasi dan protes"),
        // only letters that Arabic has too: ساي and اداله show that it is Malay
        ("ساي تيدق ماهو.", "Saya tidak mahu."),
        ("اداله 3 بولن", "adalah 3 bulan"),
    ] {
        assert_eq!(p("ms", a).replace(' ', ""), p("ms", l).replace(' ', ""), "{a}");
        assert_eq!(p("ms", a), p("ms-arab", a), "{a}");
    }
    // Arabic in a Malay text stays Arabic
    for t in ["السلام عليكم", "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ", "قال رسول الله ﷺ", "ﻻ إله إلا الله", "جماعة بوكو حرام"] {
        for l in ["ms", "pa", "ku", "kk"] {
            assert_eq!(p(l, t), p("ar", t), "{l} {t}");
        }
    }
    // the digits of a text in a second script
    assert_eq!(p("kk", "٣ سالەم"), p("kk", "3 сәлем"));
}
