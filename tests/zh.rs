//! Mandarin (`zh`, `zh-tw`): readings, tone sandhi, written text and the notation of docs/results/zh.md, with the
//! lexicon the wheel ships. Every expected line is written by hand from the rules of standard Putonghua.
use polyg2p::{G2p, Lang};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")
}

fn engine() -> G2p {
    G2p::new(Some(&data()))
}

/// Pinyin with surface tones, without word boundaries and punctuation.
fn py(g: &G2p, text: &str, lang: Lang) -> String {
    let s = g.mandarin_status().unwrap().pinyin(&polyg2p::text_pass_digits(text, lang), lang == Lang::ZhTw, true, false);
    s.split(' ').filter(|w| w.ends_with(|c: char| c.is_ascii_digit())).collect::<Vec<_>>().join(" ")
}

fn check(cases: &[(&str, &str)]) {
    let g = engine();
    let bad: Vec<String> = cases.iter().filter_map(|(t, want)| Some(py(&g, t, Lang::Zh)).filter(|p| p != want).map(|p| format!("{t}: {p} (expected {want})"))).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn codes() {
    for (c, l) in [("zh", Lang::Zh), ("cmn", Lang::Zh), ("zh-CN", Lang::Zh), ("zh-tw", Lang::ZhTw), ("zh-hk", Lang::Yue), ("yue", Lang::Yue)] {
        assert_eq!(Lang::parse(&c.to_lowercase()), Some(l), "{c}");
        assert!(l.implemented() && Lang::ALL.contains(&l));
    }
}

/// Without its lexicon the language is refused by name, never read as empty lines.
#[test]
fn missing_lexicon_is_reported() {
    for d in [None, Some(Path::new("/nonexistent"))] {
        let g = G2p::new(d);
        assert!(g.missing_data(Lang::Zh).unwrap().contains("zh.lex"));
        assert!(g.missing_data(Lang::Yue).unwrap().contains("yue.lex"));
        assert_eq!(g.phonemize("你好", Lang::Zh), "");
    }
    assert_eq!(engine().missing_data(Lang::ZhTw), None);
}

#[test]
fn third_tone_sandhi_follows_the_words() {
    check(&[
        ("你好", "ni2 hao3"),
        ("老虎很懒", "lao2 hu3 hen2 lan3"),
        ("小老虎", "xiao3 lao2 hu3"),
        ("展览馆", "zhan2 lan2 guan3"),
        // no sandhi across a pause
        ("好，买", "hao3 mai3"),
    ]);
}

#[test]
fn yi_and_bu() {
    check(&[
        ("一天一年一起一次", "yi4 tian1 yi4 nian2 yi4 qi3 yi2 ci4"),
        ("第一名", "di4 yi1 ming2"),
        ("一月一号", "yi1 yue4 yi1 hao4"),
        ("看一看", "kan4 yi5 kan4"),
        ("不去，不来", "bu2 qu4 bu4 lai2"),
        ("统一", "tong3 yi1"),
        // the distributive is not the doubled verb
        ("一层一层", "yi4 ceng2 yi4 ceng2"),
    ]);
}

#[test]
fn neutral_tone_and_erhua() {
    check(&[
        ("妈妈的孩子", "ma1 ma5 de5 hai2 zi5"),
        ("便宜的东西", "pian2 yi5 de5 dong1 xi5"),
        ("他们去玩儿", "ta1 men5 qu4 wan2 r5"),
        // here 儿 is a syllable
        ("女儿", "nv3 er2"),
        ("儿童", "er2 tong2"),
    ]);
}

#[test]
fn readings_by_word_and_context() {
    check(&[
        ("银行行长", "yin2 hang2 hang2 zhang3"),
        ("音乐很快乐", "yin1 yue4 hen3 kuai4 le4"),
        ("重要和重复", "zhong4 yao4 he2 chong2 fu4"),
        ("为了你成为朋友", "wei4 le5 ni3 cheng2 wei2 peng2 you5"),
        ("慢慢地走", "man4 man4 de5 zou3"),
        ("地上有水", "di4 shang4 you2 shui3"),
        ("我得走了", "wo2 dei2 zou3 le5"),
        ("跑得快", "pao3 de5 kuai4"),
        ("一只猫，只有", "yi4 zhi1 mao1 zhi2 you3"),
    ]);
}

#[test]
fn numbers_dates_and_units() {
    check(&[
        ("2个2岁", "liang3 ge5 liang3 sui4"),
        ("第2名", "di4 er4 ming2"),
        ("2024年3月5日", "er4 ling2 er4 si4 nian2 san1 yue4 wu3 ri4"),
        ("3.14", "san1 dian3 yi1 si4"),
        ("25%", "bai3 fen1 zhi1 er4 shi2 wu3"),
        ("1/2", "er4 fen1 zhi1 yi1"),
        ("10km", "shi2 gong1 li3"),
        ("２５％", "bai3 fen1 zhi1 er4 shi2 wu3"),
    ]);
}

/// Traditional text is read like the simplified text it stands for; a form with fewer readings keeps to its own.
#[test]
fn traditional_characters() {
    let g = engine();
    for (t, s) in [("頭髮和發展", "头发和发展"), ("銀行行長說話", "银行行长说话"), ("看著他", "看着他"), ("這個孩子為了學習", "这个孩子为了学习")] {
        assert_eq!(g.phonemize(t, Lang::Zh), g.phonemize(s, Lang::Zh), "{t}");
    }
    assert_eq!(py(&g, "隻身", Lang::Zh), "zhi1 shen1");
    assert_eq!(py(&g, "乾淨", Lang::Zh), "gan1 jing4");
}

#[test]
fn taiwan_readings() {
    let g = engine();
    assert_eq!(py(&g, "星期", Lang::ZhTw), "xing1 qi2");
    assert_eq!(py(&g, "星期", Lang::Zh), "xing1 qi1");
    assert_eq!(py(&g, "垃圾", Lang::ZhTw), "le4 se4");
    assert_eq!(py(&g, "我們", Lang::ZhTw), "wo3 men5");
    for t in ["俄国", "俄國"] {
        assert_eq!((py(&g, t, Lang::Zh), py(&g, t, Lang::ZhTw)), ("e2 guo2".into(), "e4 guo2".into()), "{t}");
    }
    for t in ["说服", "說服"] {
        assert_eq!((py(&g, t, Lang::Zh), py(&g, t, Lang::ZhTw)), ("shuo1 fu2".into(), "shui4 fu2".into()), "{t}");
    }
}

#[test]
fn notation() {
    let g = engine();
    // ˨˩˦ before a pause, ˨˩ elsewhere; the neutral tone is one letter that depends on the tone before it
    assert_eq!(g.phonemize("我好。", Lang::Zh), "wo˧˥ xɑu˨˩˦.");
    assert_eq!(g.phonemize("妈妈，爷爷，姐姐，爸爸", Lang::Zh), "ma˥ma˨, jɛ˧˥jɛ˧, tɕjɛ˨˩tɕjɛ˦, pa˥˩pa˩");
    assert_eq!(g.phonemize("四十", Lang::Zh), "sɹ̩˥˩ʂɻ̩˧˥");
    // a Latin word is read by the English engine, punctuation is mapped, a tag stays
    let s = g.phonemize("我用iPhone。", Lang::Zh);
    assert!(s.contains("fˌoʊn") && s.ends_with('.'), "{s}");
    assert!(g.phonemize("你好[laugh]好的？", Lang::Zh).contains("[laugh]"));
}

/// Mixed Chinese, digits, marks and other scripts never panic and never give a character back.
#[test]
fn odd_input() {
    let g = engine();
    let parts = ["你", "好", "一", "不", "儿", "，", "。", "1", "2024", "年", "%", "-", "/", ":", "$", "é", "ひ", "한", "ж", "a", " ", "\u{301}", "😀", "𠮷", "〇", "两", "点", "第", "¥", "℃", "「", "（", "km"];
    let mut x = 12345u64;
    for _ in 0..4000 {
        let mut t = String::new();
        for _ in 0..1 + x % 12 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            t.push_str(parts[(x >> 33) as usize % parts.len()]);
        }
        for l in [Lang::Zh, Lang::ZhTw, Lang::Yue] {
            let o = g.phonemize(&t, l);
            assert!(!o.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)), "{t:?} -> {o:?}");
        }
    }
}

/// 觉 after 睡 in the same clause is jiao4; words of packs/zh-words.tsv.
#[test]
fn sleep_and_words() {
    check(&[
        ("睡了个好觉", "shui4 le5 ge4 hao3 jiao4"),
        ("睡觉", "shui4 jiao4"),
        ("我睡得好，感觉不错", "wo3 shui4 de5 hao3 gan3 jue2 bu2 cuo4"),
        ("我觉得", "wo3 jue2 de5"),
        ("血管", "xue4 guan3"),
        ("尽快", "jin3 kuai4"),
        ("差劲", "cha4 jin4"),
    ]);
    // Taiwan keeps its own readings of them
    let g = engine();
    for (t, want) in [("光柵", "guang1 zha4"), ("抹布", "mo3 bu4"), ("巷道", "xiang4 dao4"), ("數不勝數", "shu3 bu4 sheng1 shu3")] {
        assert_eq!(g.mandarin_status().unwrap().pinyin(t, true, true, false), want, "{t}");
    }
}
