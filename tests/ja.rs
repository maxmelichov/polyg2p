//! Japanese: readings, accent phrases and accent nuclei. Needs the dictionary of the data pack
//! (`<data>/ja-dic/`); the data directory is taken from `POLYG2P_JA_DATA`, else `POLYG2P_DATA`.
//! The tests that need it say so on stderr and pass when it is absent; the tests of a missing or
//! damaged dictionary build their own and always run.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Once;

use polyg2p::{G2p, Lang};

fn data_dir() -> Option<std::ffi::OsString> {
    std::env::var_os("POLYG2P_JA_DATA").or_else(|| std::env::var_os("POLYG2P_DATA"))
}

/// Written straight to stderr (not through `eprintln!`, which the test harness swallows on success),
/// once per run.
fn skip(why: &str) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = writeln!(std::io::stderr(), "tests/ja.rs: SKIPPED the Japanese output tests: {why}");
    });
}

fn engine() -> Option<G2p> {
    let Some(dir) = data_dir() else {
        skip("set POLYG2P_JA_DATA (or POLYG2P_DATA) to a data directory with ja-dic/");
        return None;
    };
    let g = G2p::new(Some(Path::new(&dir)));
    if let Err(why) = g.japanese_status() {
        skip(why);
        return None;
    }
    Some(g)
}

/// A fresh directory under the system temp dir (removed by `Drop`).
struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Scratch {
        let p = std::env::temp_dir().join(format!("polyg2p-ja-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("ja-dic")).unwrap();
        Scratch(p)
    }
    fn file(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.0.join("ja-dic").join(name), bytes).unwrap();
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The first 72 bytes of a MeCab dictionary whose magic number claims `size` bytes.
fn dic_header(size: u32) -> Vec<u8> {
    let mut h = vec![0u8; 72];
    h[..4].copy_from_slice(&(size ^ 0xef71_8f77).to_le_bytes());
    h[40..45].copy_from_slice(b"UTF-8");
    h
}

/// Pseudo-random bytes (xorshift), so the garbage is the same on every run.
fn garbage(n: usize) -> Vec<u8> {
    let mut x = 0x2545_f491_4f6c_dd1du64;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

/// `g2p <mode> --data dir` on one line: exit code, stdout, stderr.
fn cli(mode: &str, dir: &Path) -> (Option<i32>, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_g2p"))
        .args([mode, "--data"])
        .arg(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // the CLI may exit before reading stdin
    let _ = c.stdin.take().unwrap().write_all("東京は三時です。\n".as_bytes());
    let o = c.wait_with_output().unwrap();
    (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// A missing, partial, truncated or garbage dictionary is an error that names the directory or file:
/// `japanese_status` gives it, the CLI prints it and exits 2 with no output, never empty lines and 0.
fn assert_refused(dir: &Path, names: &[&str]) {
    let g = G2p::new(Some(dir));
    let why = g.japanese_status().err().unwrap_or_else(|| panic!("{dir:?} loaded")).to_string();
    for n in names {
        assert!(why.contains(n), "{dir:?}: {why:?} does not name {n}");
    }
    assert_eq!(g.phonemize("東京", Lang::Ja), "");
    for mode in ["ja", "ja-kana", "ja-words"] {
        let (code, out, err) = cli(mode, dir);
        assert_eq!(code, Some(2), "g2p {mode} on {dir:?}: exit {code:?}, stdout {out:?}, stderr {err:?}");
        assert!(out.is_empty(), "g2p {mode} on {dir:?} wrote {out:?}");
        assert!(err.contains(&why), "g2p {mode} on {dir:?}: stderr {err:?} lacks {why:?}");
    }
}

#[test]
fn no_data_directory_is_refused() {
    let why = G2p::new(None).japanese_status().err().unwrap().to_string();
    assert!(why.contains("ja-dic"), "{why}");
}

#[test]
fn empty_data_directory_is_refused() {
    let d = Scratch::new("empty");
    std::fs::remove_dir(d.0.join("ja-dic")).unwrap();
    assert_refused(&d.0, &["ja-dic", "not found"]);
}

#[test]
fn partial_dictionary_is_refused() {
    let d = Scratch::new("partial");
    d.file("sys.dic", &dic_header(72));
    assert_refused(&d.0, &["missing unk.dic, matrix.bin, char.bin"]);
    d.file("unk.dic", &dic_header(72));
    d.file("char.bin", b"");
    assert_refused(&d.0, &["missing matrix.bin"]);
}

#[test]
fn truncated_dictionary_is_refused() {
    let d = Scratch::new("trunc");
    // the header of a 1 MB dictionary, cut to 4 KB
    let mut sys = dic_header(1 << 20);
    sys.resize(4096, 0);
    d.file("sys.dic", &sys);
    for f in ["unk.dic", "matrix.bin", "char.bin"] {
        d.file(f, b"");
    }
    assert_refused(&d.0, &["sys.dic", "truncated"]);
    // an empty file
    d.file("sys.dic", b"");
    assert_refused(&d.0, &["sys.dic", "too short"]);
}

#[test]
fn garbage_dictionary_is_refused() {
    let d = Scratch::new("garbage");
    for f in ["sys.dic", "unk.dic", "matrix.bin", "char.bin"] {
        d.file(f, &garbage(1 << 16));
    }
    assert_refused(&d.0, &["sys.dic", "not a MeCab dictionary"]);
}

/// With the real dictionary: a damaged copy of each file is caught and named (the real files are linked).
#[test]
fn damaged_file_next_to_a_real_dictionary_is_refused() {
    let Some(g) = engine() else { return };
    drop(g);
    let real = PathBuf::from(data_dir().unwrap()).join("ja-dic");
    let files = ["sys.dic", "unk.dic", "matrix.bin", "char.bin"];
    for bad in files {
        for (kind, bytes) in [("truncated", std::fs::read(real.join(bad)).unwrap()[..1000].to_vec()), ("garbage", garbage(1 << 16))] {
            let d = Scratch::new(&format!("{kind}-{bad}"));
            for f in files {
                if f == bad {
                    d.file(f, &bytes);
                } else {
                    std::os::unix::fs::symlink(real.join(f), d.0.join("ja-dic").join(f)).unwrap();
                }
            }
            let g = G2p::new(Some(&d.0));
            let why = g.japanese_status().err().unwrap_or_else(|| panic!("{kind} {bad} loaded")).to_string();
            assert!(why.contains(bad), "{kind} {bad}: {why}");
        }
    }
}

/// `ja` is a listed language (`Lang::ALL`, so the Python package accepts it).
#[test]
fn ja_is_listed() {
    assert!(Lang::Ja.implemented() && Lang::ALL.contains(&Lang::Ja));
}

#[test]
fn accent_minimal_pairs() {
    let Some(g) = engine() else { return };
    let cases = [
        // chopsticks (accent on the first mora) vs bridge (on the last; the fall shows on the particle)
        ("箸を持って橋を渡る", "ha↓ɕio mo↓tte haɕi↓o wataɾɯ"),
        // rain (first mora) vs candy (unaccented)
        ("雨が降る", "a↓meɡa ɸɯ↓ɾɯ"),
        ("飴を舐める", "ameo name↓ɾɯ"),
    ];
    for (text, want) in cases {
        assert_eq!(g.phonemize(text, Lang::Ja), want, "{text}");
    }
}

#[test]
fn phrases_numbers_and_counters() {
    let Some(g) = engine() else { return };
    let cases = [
        ("東京の大学で日本語を勉強しています。", "toːkʲoːno daiɡakɯde nihoŋɡoo beŋkʲoːɕiteima↓sɯ."),
        // tsuitachi after a month, the counter reading of 20 people, question mark kept
        ("３月１日に２０人が来た？", "saŋ↓ɡatsɯ tsɯitatɕi↓ni nidʑɯː↓niŋɡa ki↓ta?"),
        ("１２３４５円です。", "itɕimaɴ↓ niseɴ↓ sam↓bʲakɯ jon↓dʑɯː ɡo↓endesɯ."),
        // the mark of a heavy syllable goes after its second mora; geminates and the moraic nasal assimilate
        ("１箱", "c\u{327}ito↓hako"),
        ("８棟", "hatɕi↓mɯne"),
        ("本を読んだ。", "hoɴ↓o jon↓da."),
        ("シューズを買った。", "ɕɯː↓zɯo katta."),
        ("学校に行った。", "ɡakkoːni itta."),
        // 言う is spoken ユー (its dictionary pronunciation is the spelling イウ); 言った keeps i
        ("彼は何も言う気がなかった。", "ka↓ɾewa nanimo jɯː kiɡa na↓katta."),
        ("それは猫という動物だ。", "soɾewa ne↓kotojɯː doːbɯtsɯda."),
        ("猫っていう動物", "ne↓kotte jɯː doːbɯtsɯ"),
    ];
    for (text, want) in cases {
        assert_eq!(g.phonemize(text, Lang::Ja), want, "{text}");
    }
}

/// Phrases that speakers do not separate (after Open JTalk's own rules), and two readings.
#[test]
fn joined_phrases_and_readings() {
    let Some(g) = engine() else { return };
    let ja = g.japanese().unwrap();
    for (text, want) in [
        ("女の子は母親を探していた。", "^オ[ンナ]ノコワ#ハ[ハオヤヲ#サ[ガシテイタ$"),
        ("会議が終了した。", "^カ]イギガ#シュ[ーリョーシタ$"),
        ("何の本ですか。", "^ナ]ンノ#ホ]ンデスカ$"),
        ("これは何なのか。", "^コ[レワ#ナ]ンナノカ$"),
        ("他の人に聞く。", "^ホ[カノ#ヒ[ト]ニ#キ[ク$"),
    ] {
        assert_eq!(ja.prosody_kana(text), want, "{text}");
    }
}

/// Suffixes read by the word before them, 日本 without a model, shapes, 停まる.
#[test]
fn suffixes_and_written_forms() {
    let Some(g) = engine() else { return };
    let ja = g.japanese().unwrap();
    let kana = |t: &str| ja.prosody_kana(t).replace(['^', '[', ']', '#', '$'], "");
    for (text, want) in [
        ("相続人", "ソーゾクニン"),
        ("受取人払い", "ウケトリニンバライ"),
        ("自由人", "ジユージン"),
        ("外国人", "ガイコクジン"),
        ("読書人", "ドクショジン"),
        ("放送人", "ホーソージン"),
        ("この人", "コノヒト"),
        ("三人", "サンニン"),
        ("ヴィンソン山", "ビンソンサン"),
        ("富士山", "フジサン"),
        ("日本中", "ニホンジュー"),
        ("日本人は日本で", "ニホンジンワニホンデ"),
        ("日本銀行", "ニッポンギンコー"),
        ("日本放送協会", "ニッポンホーソーキョーカイ"),
        ("日本郵便", "ニッポンユービン"),
        ("日本大学", "ニホンダイガク"),
        ("5角形と4角形", "ゴカッケートシカッケー"),
        ("正四角形の面積と正四角形", "セーシカッケーノメンセキトセーシカッケー"),
        ("6角形と六角形", "ロッカッケートロッカッケー"),
        ("8角形と八角形", "ハッカッケートハッカッケー"),
        ("10角形", "ジュッカッケー"),
        ("100角形", "ヒャッカッケー"),
        ("バス停まで", "バステーマデ"),
    ] {
        assert_eq!(kana(text), want, "{text}");
    }
    // rewritten before the analysis
    assert_eq!(g.phonemize("駅に停まる", Lang::Ja), g.phonemize("駅に止まる", Lang::Ja));
}

#[test]
fn prosody_kana_notation() {
    let Some(g) = engine() else { return };
    let ja = g.japanese().unwrap();
    assert_eq!(ja.prosody_kana("箸を持って橋を渡る"), "^ハ]シヲ#モ]ッテ#ハ[シ]ヲ#ワ[タル$");
    assert_eq!(ja.prosody_kana("飴を舐める"), "^ア[メヲ#ナ[メ]ル$");
}

#[test]
fn closed_symbol_inventory() {
    let Some(g) = engine() else { return };
    // every symbol the Japanese engine writes (after NFD folding: ç = c + U+0327)
    let allowed: Vec<char> = " !,.?abcdehijkmnopstvwzŋɕɡɯɲɴɸɾʑʔʲː\u{0327}↓".chars().collect();
    let text = "ヴァイオリンとティーカップ、ファイルを１０，０００円で買ったよ！「ｶﾀｶﾅ」もABCも3.14もOK？";
    let out = g.phonemize(text, Lang::Ja);
    assert!(!out.is_empty());
    for c in out.chars() {
        assert!(allowed.contains(&c), "unexpected symbol {c:?} in {out}");
    }
}

/// Accents that the chain rules of the dictionary do not give (`joined_accent`, `move_accents`, `data/ja_accents.tsv`), 今 不足 描く.
#[test]
fn accents_of_joined_words() {
    let Some(g) = engine() else { return };
    let ja = g.japanese_status().unwrap();
    let bad: Vec<String> = [
        // negatives, volitional, copula, ざる, ず
        ("使わなかった", "^ツ[カワナ]カッタ$"),
        ("使わなければ", "^ツ[カワナ]ケレバ$"),
        ("行こう", "^イ[コ]ー$"),
        ("学生だった", "^ガ[クセーダ]ッタ$"),
        ("止まらざるを得ない", "^ト[マラザ]ルヲ#エ]ナイ$"),
        ("吸わずに", "^ス[ワ]ズニ$"),
        // two verbs, a verb with an accent before て, たり, しまう
        ("知り始めて", "^シ[リハジ]メテ$"),
        ("持っています", "^モ]ッテイマス$"),
        ("動いたり", "^ウ[ゴ]イタリ$"),
        ("食べてしまう", "^タ]ベテシマウ$"),
        ("使ってしまう", "^ツ[カッテシマウ$"),
        // particles
        ("家には", "^イ[エ]ニワ$"),
        ("乗っても", "^ノ[ッテ]モ$"),
        ("部屋への", "^ヘ[ヤ]エノ$"),
        ("利用するが", "^リ[ヨースル]ガ$"),
        ("行くと", "^イ[ク]ト$"),
        // adjectives, 一番
        ("高い", "^タ[カ]イ$"),
        ("高く", "^タ]カク$"),
        ("高かった", "^タ[カ]カッタ$"),
        ("一番高い", "^イ[チバン#タ[カ]イ$"),
        // nouns
        ("共産主義", "^キョ[ーサンシュ]ギ$"),
        ("交通事故", "^コ[ーツージ]コ$"),
        ("自動車会社", "^ジ[ドーシャガ]イシャ$"),
        ("日本語", "^ニ[ホンゴ$"),
        ("芸術家", "^ゲ[ージュツカ$"),
        ("千円", "^セ[ンエン$"),
        ("お座りください", "^オ[スワリクダサ]イ$"),
        // never on ー ン ッ
        ("何度も", "^ナ]ンドモ$"),
        // readings
        ("今", "^イ]マ$"),
        ("今は", "^イ]マワ$"),
        ("今年度", "^コ[ンネ]ンド$"),
        ("睡眠不足", "^ス[イミンブ]ソク$"),
        ("不足する", "^フ[ソクスル$"),
        ("絵を描く", "^エ]ヲ#カ]ク$"),
        ("小説を描く", "^ショ[ーセツヲ#エ[ガ]ク$"),
    ]
    .into_iter()
    .filter_map(|(t, want)| Some(ja.prosody_kana(t)).filter(|p| p != want).map(|p| format!("{t}: {p} (expected {want})")))
    .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Words that the dictionary cuts in two or reads another way (`data/ja_readings.tsv`), kanji that stand alone, readings that follow
/// from the words around them.
#[test]
fn readings_in_context() {
    let Some(g) = engine() else { return };
    let ja = g.japanese().unwrap();
    let kana = |t: &str| ja.prosody_kana(t).chars().filter(|c| !"^$?[]#_".contains(*c)).collect::<String>();
    let bad: Vec<String> = [
        ("新しい宮殿", "アタラシイキューデン"),
        ("一万人", "イチマンニン"),
        ("万人の自由", "バンニンノジユー"),
        ("白髪が増えた", "シラガガフエタ"),
        ("黄色い花と黄色の花", "キイロイハナトキイロノハナ"),
        ("老犬と小猫", "ローケントコネコ"),
        ("好きな人がいない", "スキナヒトガイナイ"),
        ("日本人がいない", "ニホンジンガイナイ"),
        ("高級車", "コーキューシャ"),
        ("三つ上の人", "ミッツウエノヒト"),
        ("雨が降りそうだ", "アメガフリソーダ"),
        ("バスを降りた", "バスヲオリタ"),
        ("お腹が空いている", "オナカガスイテイル"),
        ("席が空いている", "セキガアイテイル"),
        ("店が開いている", "ミセガアイテイル"),
        ("筋が通っている", "スジガトーッテイル"),
        ("学校に通っている", "ガッコーニカヨッテイル"),
        ("放っておいて", "ホーッテオイテ"),
        ("この辺に", "コノヘンニ"),
        ("この種の猫", "コノシュノネコ"),
        ("そんな風に", "ソンナフーニ"),
        ("風に吹かれて", "カゼニフカレテ"),
        ("金を借りる", "カネヲカリル"),
        ("金の指輪", "キンノユビワ"),
        ("お米", "オコメ"),
        ("稼ぎ手", "カセギテ"),
    ]
    .into_iter()
    .filter_map(|(t, want)| Some(kana(t)).filter(|p| p != want).map(|p| format!("{t}: {p} (expected {want})")))
    .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Whether a phrase takes in the word after it depends on its accent.
#[test]
fn phrases_by_accent() {
    let Some(g) = engine() else { return };
    let ja = g.japanese().unwrap();
    let bad: Vec<String> = [
        ("駅である。", "^エ]キデ#ア]ル$"),
        ("空港である。", "^ク[ーコーデア]ル$"),
        ("静かではありません。", "^シ]ズカデワ#ア[リマセ]ン$"),
        ("詳しく話した。", "^ク[ワシ]ク#ハ[ナ]シタ$"),
        ("高くなった。", "^タ]カクナッタ$"),
        ("送るつもりだ。", "^オ[クルツモリダ$"),
        ("分析において", "^ブ[ンセキニオ]イテ$"),
        ("解決できる問題", "^カ[イケツデキ]ル#モ[ンダイ$"),
        ("たくさん食べる。", "^タ[クサン#タ[ベ]ル$"),
        ("せっかく来た。", "^セ[ッカク#キ]タ$"),
        ("そのままにする。", "^ソ[ノママ]ニ#ス[ル$"),
        ("待ってください。", "^マ]ッテ#ク[ダサ]イ$"),
        ("言ってください。", "^イ[ッテクダサ]イ$"),
    ]
    .into_iter()
    .filter_map(|(t, want)| Some(ja.prosody_kana(t)).filter(|p| p != want).map(|p| format!("{t}: {p} (expected {want})")))
    .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}
