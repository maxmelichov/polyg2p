# Japanese (`ja`)

A Rust port of the Open JTalk 1.11 front end (`src/ja.rs`, `src/ja_mecab.rs`, `src/ja_njd.rs`,
`src/ja_tables.rs`). Needs the Open JTalk dictionary (`open_jtalk_dic_utf_8-1.11`) as `ja-dic/`
in the data directory. Without it, or with a missing or damaged file, `g2p ja` exits with status 2
and Python raises, naming the file (`G2p::phonemize` returns an empty string; `G2p::japanese_status`
gives the reason).

1. `text2mecab`: ASCII and half-width katakana to full width.
2. MeCab tokenizer and Viterbi search over the compiled dictionary (`sys.dic`, `unk.dic`,
   `matrix.bin`, `char.bin`), including MeCab's unknown-word grouping and tie order.
3. NJD passes: readings of kana fillers and symbols, numbers and counters (`njd_set_digit`:
   place values, decimal points, rendaku of counters, days of the month, people), accent phrase
   boundaries (18 part-of-speech rules) and accent combination inside a phrase (the dictionary's
   `F1-F5`, `C1-C5`, `P1/P2/P6/P14` rules, number accents).
4. Two passes that are not in Open JTalk (2026-12-22). `fix_readings`: 何 before の な だ です とか でも なら is ナン, 他の is ホカノ.
   `join_accent_phrases`: する after a noun (終了した), an auxiliary verb after て (探していた), の こと ため まま とき after a
   verb or adjective, という, による, なくなる continue the phrase before them; the joined phrase keeps its accent, and an
   unaccented one takes the accent of the added word.
   Suffixes (`fix_suffixes` in `src/ja.rs`): 人 is ニン after the noun of an action (相続人, 受取人; also 受取人払い) and ジン after the noun of a quality
   (自由人), as Nomura (1977) found for Sino-Japanese words, in the papers on 〜人 of Osaka Ohtani University; ジン stays where the noun is a field and not a role (読書人 in the same papers; 放送人, 報道人, 出版人, 教育人, 生活人, 組織人 ...). 山 after a foreign name is サン (アララト山 アララトさん, as the
   Japanese Wikipedia gives the names of mountains abroad); 中 after a place is ジュー (日本中 にほんじゅう, JMdict); 角形 after a number is カッケー (3角形 as 三角形), with ロッ ハッ ジュッ ヒャッ before it as before the counters in k (6角形 as 六角形 ロッカッケー; 八角形 is はっかっけい in the 精選版 日本国語大辞典, not the ハチカッケー of the dictionary file). 停まる is read as 止まる.
   日本 is ニホン when no model chooses: speakers say ニッポン in about 5% of the cases (Maekawa 2006); compounds the dictionary has (日本銀行) keep theirs, and names that are officially ニッポン (日本放送協会, 日本郵便, 日本維新の会) have it.
5. Accent phrases as Open JTalk's label stage builds them, written as IPA.

Not ported: vowel devoicing marks (`njd_set_unvoiced_vowel`). A word that Open JTalk would chain
to the previous phrase across a pause starts a new phrase here (8 of the 5,000 JSUT sentences,
all around a character the dictionary cannot read).

## Notation

Accent phrases are separated by a space. `↓` follows the accent nucleus; a heavy syllable keeps
the mark at its end (`ɕɯː↓`, `hoɴ↓`), and before a geminate the mark sits before the doubled
consonant (`ka↓tta`). Unaccented phrases and phrases accented on their last mora carry no mark (the
fall is not realised inside the phrase; Open JTalk's labels treat the two alike). Vowels `a i ɯ e o`,
length `ː`, `ɕ tɕ dʑ ts ɸ ç ɾ j w ɲ`, palatalised `Cʲ`, moraic nasal `m n ŋ ɴ` by the following
consonant, geminates doubled (`ʔ` before a vowel or a pause). Pauses keep `,` `.` `?` `!`.

    箸を持って橋を渡る   ha↓ɕio mo↓tte haɕi↓o wataɾɯ
    雨が降る           a↓meɡa ɸɯ↓ɾɯ
    飴を舐める         ameo name↓ɾɯ

`g2p ja-kana` writes the same analysis in the notation of the JSUT labels
(`^ハ]シヲ#モ]ッテ#ハ[シ]ヲ#ワ[タル$`); `g2p ja-words` prints the word chain.

## Agreement with Open JTalk

Measured before the two passes of step 4 were added; with them the accent and chain fields differ on purpose.
Word chain (surface, reading, accent, mora count, chain flag) against pyopenjtalk 0.4.1
`run_frontend`, devoicing marks removed: identical on 6,171 unique sentences (JSUT basic5000,
4,995 distinct; the JVS kana benchmark, 2,999 distinct, 1,838 of them also in JSUT; 15
number/counter/half-width cases). This is agreement with Open JTalk, not accuracy.

## Accuracy

Readings, JVS kana benchmark (Koriyama 2026; 3,000 hand-checked readings, kana CER after
long-vowel expansion, `を` read `オ`): **1.05%** (pyopenjtalk 1.06%).

Accent, JSUT basic5000 hand labels (jsut-label, evaluation only), on the 3,806 sentences whose
mora sequence matches the label:

| | this port | pyopenjtalk |
|---|---|---|
| mora H/L accuracy | 86.9% | 86.9% |
| accent phrase boundary P / R / F1 | 80.6 / 95.6 / 87.5 | 80.6 / 95.6 / 87.5 |
| nucleus correct, on phrases whose span matches | 80.6% | 80.6% |
| gold phrases matched in span | 76.2% | 76.2% |
| whole sentence exact | 6.5% | 6.5% |

Boundary precision was the weak point: the phrase rules split more than speakers do.

### After joining phrases (2026-12-22)

`tools/ja_accent_eval.py`, even-numbered JSUT sentences only (the odd ones are a locked test set), split by
sha256(id) % 5: 2 019 development sentences, on which the joining rules were chosen, and 481 test sentences scored once.
Only sentences whose morae equal the label's are scored for accent.

| | dev before | dev after | test before | test after |
|---|---|---|---|---|
| sentences with the label's morae | 1 484 | 1 498 | 371 | 373 |
| accent phrase boundary P / R / F1 | 80.4 / 95.7 / 87.4 | 92.1 / 92.3 / 92.2 | 78.8 / 95.1 / 86.2 | **91.6 / 91.8 / 91.7** |
| gold phrases matched in span | 76.1% | 81.5% | 74.0% | **80.6%** |
| nucleus correct, on phrases whose span matches | 80.1% | 79.6% | 79.4% | 78.6% |
| mora H/L accuracy | 86.8% | 88.1% | 86.4% | **87.8%** |
| whole sentence exact | 5.5% | 11.4% | 6.2% | **11.5%** |

The nucleus share is taken over more phrases after the change (the joined ones now match), so the two columns do not
compare the same phrases. 

The rules of step 4 for suffixes, 日本, 角形, 停まる and 何な (2026-12-23) on the odd lines of the JVS kana benchmark (1st, 3rd, ...: 1,500 sentences, the half looked at): CER 1.00% before, 0.91% after; with a model of readings (`ja-reader.g2p`, format in `src/ja_reader.rs`; the file is not in the repository or the wheel, so the figures without it are the ones to expect) 0.86% before, 0.82% after. On the other 1,500, read once at the end: 0.82% before, **0.74%** after; with the model 0.69% and 0.68%.

## Counters corrected (2026-12-23)

Classes of Open JTalk that gave wrong forms, changed in `tools/ja_gen_tables.py` (`DROP`, `ADD`):

| written | before | now | source |
|---|---|---|---|
| 3件, 1000件 | サンゲン センゲン | サンケン センケン | the readings さんけん of three example sentences (https://jisho.org/search/さんけん%20%23sentences, Jreibun); 三軒 stays サンゲン |
| 1箱 | ヒトパコ | ヒトハコ | https://www.tkgje.jp (一箱: ひとはこ, ふたはこ, さんはこ) |
| 1組 | イックミ | イチクミ | https://www.tkgje.jp (一組: the class いちくみ, a set ひとくみ; the set is not told apart) |
| 8棟, 10棟 | ハッムネ ジュッムネ | ハチムネ ジュームネ | https://ja.wiktionary.org/wiki/棟 (むね); no geminate stands before ム |

3羽 is サンワ or サンバ in the sources and was left. 一部屋 is read イチヘヤ (ヒトヘヤ expected); no source was opened.

## 2026-12-25: frequent words

- っていう is `tte jɯː`; この間 konoaida, 明後日 asatte, 方 after あの the person `kata`; 被る is kabuɾu but for harm (損害を被る); 空く is aku of a seat, room or time.

## 2026-12-31: accents of joined words

`joined_accent` in `src/ja_njd.rs` places the accent of forms that Open JTalk's chain rules get wrong: negatives (なかった, なければ), volitionals, だった でした, なさい ください,
ても ては, verb + auxiliary verb, への との, nouns in 者 車 会社 家 用 法 語 品 役, numbers with counters, 主義 and other second nouns; `move_accents` keeps the mark off ー ン ッ.
`data/ja_accents.tsv` (1,774 words, `tools/ja_accents.py`) corrects single accents after UniDic 2.1.2 where ours is not among those it lists.
Readings: 今 is イマ outside 今回 今年 and the like, 不足 after a noun is ブソク, 絵を描く is エヲカク.

The same 2,019 JSUT development sentences as above. The rules were chosen on them, so these are not held-out figures; the test sentences were not scored.

| | before | after |
|---|---|---|
| sentences with the label's morae | 1,506 | 1,515 |
| nucleus correct, on phrases whose span matches | 84.4% | 89.2% |
| mora H/L accuracy | 89.6% | 91.4% |
| whole sentence exact | 16.1% | 23.2% |
| accent phrase boundary F1 | 92.5% | 92.5% |

Readings on the odd lines of the JVS kana benchmark: CER 0.87% before, 0.84% after.

## 2026-12-31: readings

`data/ja_readings.tsv` (404 words, `tools/ja_readings.py`) holds words that the dictionary route cuts in two (宮+殿 ミヤドノ, now キューデン) or reads another
way (白髪 ハクハツ, now シラガ), each with the reading and accent of UniDic 2.1.2. `fix_alone` in `src/ja.rs` gives a kanji that stands alone its native
reading (好きな人がいない ヒト, was ジン) and reads some words by their neighbours: 雨が降る フル, お腹が空く スク, 店が開く アク, 筋が通る トール, この種 シュ, この辺 ヘン.
The words were found where the engine and UniDic disagree on Tatoeba, ROHAN and Common Voice sentences, and in the JSUT development sentences.

| | before | after |
|---|---|---|
| Tatoeba furigana, development sentences (their text was part of the search for words, their readings were not used): blocks read right | 97.02% | 97.34% |
| the same, whole sentences | 94.13% | 94.91% |
| JVS kana benchmark, odd lines: CER | 0.84% | 0.69% |
| JSUT development sentences with a wrong reading (used to choose some words) | 308 | 267 |

## 2027-01-01: phrases by accent

`rephrase` in `src/ja_njd.rs`, a second pass after the accents are known. A phrase with an accent no longer takes in ある ない after で (駅で ある), という + three morae
and more, or an auxiliary verb of four morae and more after て (待って ください); 詳しく 話す is two phrases. A phrase without an accent takes in a short formal
noun (送るつもりだ), において and できる. Eleven adverbs of four morae and more (たくさん, せっかく, とうとう) have the accent that UniDic gives the adverb.

The JSUT development sentences were cut in two halves by the hash of the text: the rules were chosen on the first; the counts of a class on the second half were seen
when a class was accepted, so its figures are a check, not a held-out result. ITA: 375 sentences with the accent labels of amitaro-ita-corpus, another annotator.
Before is the engine with the readings of 2026-12-31. 95% intervals of the gain in brackets (bootstrap over sentences).

| | first half | second half | ITA |
|---|---|---|---|
| boundary F1 | 92.4 -> 92.9 [+0.3, +0.8] | 92.6 -> 93.2 [+0.4, +0.9] | 90.3 -> 90.8 [+0.1, +0.9] |
| phrases with the right span and nucleus | 73.5 -> 75.0 [+1.0, +2.1] | 72.6 -> 74.1 [+1.0, +2.1] | 62.8 -> 63.9 [+0.3, +1.9] |
| whole sentence exact | 22.7 -> 24.6 [+0.7, +3.2] | 22.6 -> 22.8 [-0.9, +1.3] | 23.7 -> 24.3 [-0.8, +1.9] |

By class of word the connection rules of UniDic beat the engine only on those adverbs (17 phrases to 0). JSUT writes no fall in a final ます or です in about 40 phrases where the
engine and mostly the ITA labels have one; that was left.

## 2027-01-01: accents measured from recordings, tried and dropped

Idea: label accent phrases and nuclei from the pitch of free recordings, to train a model on them. Labeller: F0 of each mora after forced alignment, a small recurrent network.
Training: the engine's own labels (never the accent labels of ITA) on 2,994 clips (3.8 h) of Kokoro-Speech-Dataset (LibriVox, public domain) and, in five folds, the ITA recordings.
Check: 376 ITA sentences (voice: あみたろの声素材工房, https://amitaro.net/). Boundary F1 86.1 against 90.4 for the engine at the best weight of the engine's labels [-5.2, -3.4]; nucleus 83.1 against 83.8 [-2.0, +0.8].
The confident part is no better: boundaries 93.9% against 95.8% at 58% coverage, falls 96.1% against 95.9% at 65% [-0.2, +0.7]. About 3.8 h of Kokoro added little to the 300 ITA clips alone.
74 of 1,436 ITA falls look one mora off by the pitch, the engine sides with the label in 35 and with the pitch in 12; without them the result is the same. The audio was deleted.
