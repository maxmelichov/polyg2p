# Galician (`gl`, also `glg`)

Rule file `data/rules/gl.rules`: the standard of the Real Academia Galega (θ and s distinguished, no gheada, `ʎ` for ll).
Phonemes: `b d ɡ` also where they are spirants, final *e o a* as `e o a` (phonetically ɪ ʊ ɐ); `ŋ` at the end of a word and in *unha*.

Letter values and number words written from general knowledge, no source opened; checked against the dev part of glg_latn_broad and
glg_latn_narrow. Further reading (not consulted): RAG/ILG, *Normas ortográficas e morfolóxicas do idioma galego*; Regueira, "Galician"
(JIPA 26, 1996); Freixeiro Mato, *Gramática da lingua galega*. No word list is shipped.

**Open and closed e/o** are not written. The `[final]` section opens the stressed vowel by the ending (*-el -elo -erra -eca -ega
-ol -ote -oca -orta -oria*, learned words stressed on the antepenult) and leaves the rest closed (*-eiro -ello -eza -edo -mento
-mente -oso -or*). The endings were chosen on the dev words and from general knowledge.

## Score (WikiPron `glg_latn_broad` + `narrow`, `tools/eval_rules.py`; espeak-ng has no Galician voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 8 533 | 58.7% / 8.8% | 86.7% / 2.2% |
| test (once, 2026-12-22) | 2 148 | 58.7% / 8.5% | 85.9% / 2.3% |

`tools/collapse_gl.py` folds the phonetic vowels of the narrow file (ɐ ʊ ɪ), spirants, glides, yeísmo (ɟ) and gheada (ħ).
On dev 96.5% of the words are right when open and closed e/o count as the same; the quality of a stressed e/o is right in
86.2% of 3 480 words.

## Known gaps

* e/o quality in words outside the ending rules, in verb forms (*bebe, come*), and before the stress, where the gold opens some
  learned words (*equipo, organizar*).
* x is `ʃ` between vowels; `ks` in words with ex-, xc, xt and a few listed ones (*taxi, próximo*), so *xilófono, asfixia* are wrong.
