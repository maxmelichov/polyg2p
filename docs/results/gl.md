# Galician (`gl`, also `glg`)

Rule file `data/rules/gl.rules`: the standard of the Real Academia Galega (θ and s distinguished, no gheada, `ʎ` for ll).
Phonemes: `b d ɡ` also where they are spirants, final *e o a* as `e o a` (phonetically ɪ ʊ ɐ); `ŋ` at the end of a word and in *unha*.

Letter values written from general knowledge; open and closed vowels compared with English Wikipedia "Galician phonology" (after Freixeiro Mato 2006); checked against the dev part of glg_latn_broad and
glg_latn_narrow.

**Open and closed e/o** are not written. The `[final]` section opens the stressed vowel by the ending (*-el -elo -erra -eca -ega
-ol -ote -oca -orta -oria*, learned words stressed on the antepenult) and leaves the rest closed (*-eiro -ello -eza -edo -mento
-mente -oso -or*). The endings were chosen on the dev words and from general knowledge.

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and Chan's "Numeral Systems of the World's
Languages" (Numeralbank copy), "Galician" (X. L. Regueira).

x is `ʃ` in *exemplo, exército, exercer, executar, exección, exector, exipcio, exiptólogo* and their families (so also *Exipto, exerzo*) and
`ks` in *exame, exacto, existir, éxito, éxodo, exótico, exilio, execrar*: Dicionario de pronuncia da lingua galega (Instituto da Lingua Galega). Ordinals (*1.ª, 15.º*): Wiktionary, number module; a bare º above ten (*30º*) is a
degree sign and the number stays a cardinal.
Roman numerals of two letters and more are numbers.

## Score (WikiPron `glg_latn_broad` + `narrow`, `tools/eval_rules.py`; espeak-ng has no Galician voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 8 533 | 59.2% / 8.7% | 87.3% / 2.1% |
| test (once, 2026-12-22) | 2 148 | 58.7% / 8.5% | 85.9% / 2.3% |

`tools/collapse_gl.py` folds the phonetic vowels of the narrow file (ɐ ʊ ɪ), spirants, glides, yeísmo (ɟ) and gheada (ħ).
On dev 96.5% of the words are right when open and closed e/o count as the same; the quality of a stressed e/o is right in
86.2% of 3 480 words.

## Known gaps

* e/o quality in words outside the ending rules, and before the stress, where the gold opens some
  learned words (*equipo, organizar*).
* x is `ʃ` between vowels; `ks` in the other words with ex-, in xc, xt and a few listed ones (*taxi, próximo, taxista*), so *asfixia, elixir* are wrong.

## 2026-12-23

- `taxista prefixo sufixo paradoxo axioma marxismo xilófono plexo galaxia sintaxe boxeo saxofón saxón xerografía hexágono` have ks (marked [ks] in the dictionary of the Real Academia Galega); `xeroglífico, Xerome` keep ʃ.
* The present of *-er* and *-ir* verbs opens e and o in *-es, -e, -en* (*bebe, come, dorme*); *querer, poder, esquecer* always. Source: Real Academia Galega / ILG,
  "Normas ortográficas e morfolóxicas", 17.2.5. Dev 58.8 -> 58.7% broad, 86.8% unchanged.

## 2026-12-23, second round

* Source: English Wikipedia, "Galician phonology" (after X. R. Freixeiro Mato 2006). A written accent stands on an open vowel (*présa, polémico, fémur*), but for *-és -ón -ór* and before a nasal in the coda. Metaphony: final -o closes (*-olo*), final -a opens (*-osa*); *-dora -tora -sora* keep the o of *-or*. Strong preterites have open e (*coubeches, soubera, fixese*). Plurals of *-el -ol* stay open (*hoteis, españois*). *galego, galega* have closed e.
* g before n is `ŋ` (*digno, significar*): all 11 words that were looked at; no source found.
* *-queza* is closed (*riqueza*).
* Development words, two thirds looked at: lang 86.6 -> 87.1%; the third kept apart: 87.2 -> 87.7% (26 words gained, 12 lost).
* Left, of 739 wrong words looked at: 304 have the other aperture of the stressed e or o, 245 that of another e or o, mostly before the stress in learned words (*organizar, equipo*), 190 something else (Portuguese spellings, single transcriptions). Both are lexical; a list with a licence that allows its use would be needed.
