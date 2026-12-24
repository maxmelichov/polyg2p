# South Sámi (`sma`)

Rule file `data/rules/sma.rules`. Variety: northern dialect values, spelling of 1978 (æ/ä and ø/ö both read). b d g are
voiceless, p t k aspirated at the start of a word, o = [u], u = [ʉ], å = [o], ae = [aː], ï = [ɨ], öö/øø = [øː], infinitive -dh = [t], bp dt gk = long stops, gn = [ŋː], final mh lh rh voiceless.
Stress on the first syllable, secondary on the last but one in longer words.
Sources: Norwegian (nynorsk) Wikipedia "Uttale av sørsamisk skriftspråk"; sound and number tables of Giellatekno, Tromsø; Wikipedia "Southern Sámi", Ylikoski 2017 for -dh (read only as a search extract), Wiktionary number list, Chan.

**Score.** Reference: [NorthEuraLex](https://github.com/lexibank/northeuralex) (Dellert et al. 2020, CC BY 4.0). Its IPA was made from the
spelling by the authors' own rules, so this is agreement with another reading of the grammars, not with a speaker. Words with sha256 % 5 = 0
were kept apart and scored once (2026-12-22): **94.2%** of 208 words, 1.2% phone errors (without the folds of `tools/collapse_sma.py`:
0.5%). That is with the rules of 2026-12-22; on the other 837 (development part) they had 93.5%
(91.6% at first), the rules of today have **93.0%**, 1.6% phone errors (2026-12-23): six words with final gh lh rh, spelled out with [h] in the reference, and with gn, [kn] there. Corrected from it, with the vowel table of Wikipedia: öö
and øø are [øː] (was [oe]). Folded and therefore not tested: the voicing of b d g and the infinitive ending -dh, which the reference spells
out as [dh].

Known gaps: i for [ɨ] is read [i] where the text does not write ï; -dh is [jh] in the southernmost dialects.
`tåvsene` 1000 and `miljona` are the words of Giellatekno's number table. Not made: e as [ə] after the first syllable. Only the sound table of Giellatekno has it; NorthEuraLex writes a full vowel in the same words, and Trosterud's number list too (*akte*, *guokte*). With [ə] 37.9% of the development words agree instead of 93.0%. Not made either: long a in some second
syllables (nynorsk page). From Giellatekno's repository `giellalt/lang-sma` (GPL 3) only letter values were read, nothing was copied.

**2026-12-23.** Development figures in two parts: the errors were read in the first two thirds only (read / not read), but both parts were scored while the rules were tuned, so neither is an unseen figure. Rules: 92.4% / 94.1% to 95.0% / 96.7%; with one notation of the long affricate ([tːs] or [tsː]) 96.8% / 97.8%; all 837 words: 97.1%.
p t k have breath at the start of every word, before l r too: "i byrjinga av ord uttala som i norsk" (nynorsk page); `dtj dts` are long affricates (`dtj` was read [tːj]).
Left: `yö`, `nng` and -gh, which the reference spells out letter by letter.
