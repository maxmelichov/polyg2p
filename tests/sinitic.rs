//! Gan, Xiang and Jin in Chinese characters (`gan`, `hsn`, `cjy`), with the lexicon the wheel ships.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    G2p::new(Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data")))
}

fn check(lang: Lang, cases: &[(&str, &str)]) {
    let g = engine();
    let bad: Vec<String> = cases.iter().map(|(t, w)| (t, w, g.phonemize(t, lang).replace(' ', ""))).filter(|(_, w, p)| p != *w).map(|(t, w, p)| format!("{t}: {p} (expected {w})")).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn nanchang() {
    // the tone of a level syllable goes by its aspiration (铜, 农); voiced stops have the light entering tone (毒)
    check(Lang::Gan, &[("铜。农。", "tʰuŋ˨˦.luŋ˦˥."), ("百。毒。", "pak˥.tʰuk˨˩."), ("狗", "kiɛu˨˩˧"), ("好人", "hau˩˧lən˦˥"), ("古老", "ku˨˦lau˨˩˧"),
        // the voiced stops of Middle Chinese are aspirated (直, 朋); a character has the reading of its word (核, 校)
        ("直。朋。宏。", "tsʰət˨˩.pʰuŋ˨˦.fɛn˦˥."), ("核心", "hɛt˨˩ɕin˦˨"), ("学校", "hɔk˨˩hau˨˩"), ("渠", "tɕʰiɛ˨˦"), ("外。出。", "uai˨˩.tsʰət˥."),
        // the book stands where the rules for a class go against it (白 实 或 dark, 跌 笨 plain); 眉 and 霉 have one reading; 给 is ji
        ("白。实。或。", "pɛt˥.sət˥.fɛt˥."), ("跌。笨。", "tiɛt˥.pən˨˩."), ("眉。霉。", "məi˦˥.məi˦˥."), ("给。醒。茸。论。", "tɕi˨˩˧.ɕin˨˩˧.luŋ˦˥.lən˨˩."), ("呢", "lɛ")]);
}

#[test]
fn changsha() {
    check(Lang::Hsn, &[("长沙", "ʈʂan˩˧sa˧"), ("地。帝。", "ti˨˩.ti˥."), ("他的", "tʰa˧ti"), ("天", "tʰie\u{303}˧"), ("才。唐。", "tsai˩˧.tan˩˧."), ("和。下。饭。", "xo˩˧.ɕia˨˩.fan˥."), ("展", "ʈʂə\u{303}˦˩"), ("学校", "ɕio˨˦ɕiau˥"), ("么子", "mo˦˩tsɹ\u{329}"), ("九。久。", "tɕiɤu˦˩.tɕiɤu˦˩."), ("鼻。塑。", "pi˨˦.so˨˦."), ("漂亮", "pʰiau˥lian˥"), ("铅", "ye\u{303}˩˧")]);
}

#[test]
fn taiyuan() {
    // sandhi of two-syllable words: rising before rising is low, a doubled character has its own tones
    check(Lang::Cjy, &[("工。人。", "kuŋ˩.zəŋ˩."), ("表演", "piau˩iɛ˥˧"), ("星星", "ɕiŋ˩ɕiŋ˧˥"), ("学习", "ɕiəʔ˧˥ɕiəʔ˥˦"), ("文。争。", "vəŋ˩.tsəŋ˩."), ("对。和。", "tuei˦˥.xuə˩."), ("学校", "ɕiəʔ˥˦ɕiau˦˥"), ("快乐", "kʰuai˦˥luaʔ˨")]);
}

#[test]
fn every_character_has_a_reading() {
    // one that is left out would also move the tones of its word; the particles are light
    let g = engine();
    for l in [Lang::Gan, Lang::Hsn, Lang::Cjy] {
        for p in ["龘龘", "嘢", "哒", "呢", "吗", "吧"] {
            assert!(!g.phonemize(p, l).is_empty(), "{l:?} {p}");
        }
        for p in ["呢", "吗", "吧"] {
            assert!(!g.phonemize(p, l).contains(['˥', '˦', '˧', '˨', '˩']), "{l:?} {p}");
        }
        let all: String = (0x4e00..0xa000).filter_map(char::from_u32).flat_map(|c| [c, '。']).collect();
        let n = g.phonemize(&all, l).split('.').filter(|s| s.trim().is_empty()).count();
        assert!(n <= 1, "{l:?}: {n} characters without a reading");
    }
}

#[test]
fn readings_follow_the_word() {
    let g = engine();
    for l in [Lang::Gan, Lang::Hsn, Lang::Cjy] {
        // 长 long and to grow, 乐 joy and music
        for (a, b) in [("长江", "长子"), ("快乐", "音乐")] {
            let part = |t: &str| g.phonemize(t, l);
            assert_ne!(part(a), part(b), "{l:?}");
        }
        assert_eq!(g.phonemize("我們學習音樂", l), g.phonemize("我们学习音乐", l), "{l:?}");
        // numbers are written out, nothing is dropped, a rare character is read by its Mandarin syllable
        assert_eq!(g.phonemize("25%", l), g.phonemize("百分之二十五", l), "{l:?}");
        assert!(!g.phonemize("龘", l).is_empty(), "{l:?}");
        assert_eq!(Lang::parse(l.code()), Some(l));
        assert!(G2p::new(None).missing_data(l).unwrap().contains("zh.lex"));
    }
}
