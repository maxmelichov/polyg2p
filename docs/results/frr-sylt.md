# North Frisian (Sylt) (`frr-sylt`)

Rule file `data/rules/frr-sylt.rules`, on top of `frr.rules`: Söl'ring. `aa` oː, `ia ua` ɛɐ̯ ɔɐ̯, final `-i` ə, `đ` [l], v and d voiceless at the end, p t k between vowels
as lax [b d ɡ]. Letter values written from general knowledge, no source opened; checked against the dev part of
wikt_frr (rows of this dialect).

Numbers: the Wiktionary entries marked Sylt: fif, soks, soowen, elev, twelev, trötain … niigentain, twuntig … neegentig, hönert, düüsend,
and jenentwuntig 21 for the compounds. nul and miljoon are those of frr.rules.

## Accuracy

Gold: Wiktionary `wikt_frr`, the rows tagged with this dialect only (a small set: mark as indicative), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 119 | 58.0% | 15.8% | 91.6% | 2.9% |
| test (scored once) | 28 | 46.4% | 19.6% | 85.7% | 3.5% |

## Known gaps

* `đ` is [ð] for the oldest speakers, [l] or [r] for the others; [l] is used, after uu it is silent.
* p t k in stressed syllables after a long vowel can stay voiceless in careful speech.
