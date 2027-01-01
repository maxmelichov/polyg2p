# European Portuguese (`pt-pt`)

> **Note, 2027-01-01.** The scores on this page from before this date were made with
> a table of open and closed e, o (`data/pt_open.tsv`) counted on all words, the test words included, so
> they can be too high and none of them is a held-out score. The program still ships
> with tables that know every word; scores on test words now come from a build without them (`tools/held_out_build.py`); see
> [data-files.md](../data-files.md#what-ships-and-what-is-scored).

A variant of `pt` (`src/pt_pt.rs`), selected with the code `pt-pt`. It shares with
Brazil the reading of letters into segments, stress, nasal vowels, `x`, the
open/closed statistics of stressed e/o, abbreviations, units and dates. Its own:

* **Unstressed vowels**: a → `ɐ`, e → `ɨ` (`i` at the word start and before a
  vowel), o → `u` (`ɔ` at the word start, before a coda l and after `des-`). They stay
  full in learned compounds (telemóvel `tˌɛlɛmˈɔvɛl`), but not before -logia, -grafia,
  -nomia; before a stop that closes the syllable (técnico, conexão); in -iedade,
  -eção, -etor and the stems that lost a written c (objeto, projetar); and in a
  short list (padeiro, esquecer, aquecer).
* **Sibilants** at the end of a syllable: `ʃ`, `ʒ` before a voiced consonant, `z`
  before a vowel of the next word. Initial es-, ex- + consonant start with `ʃ`
  (estado `ʃtˈadʊ`); nascer, exceto have `ʃs`.
* t and d stay stops before i, coda l stays `l`, strong r is `ʁ`, every other r
  `ɾ`, clusters get no extra vowel (advogado, ritmo).
* é/ó stay open before m, n (António, económico); final -ie is one `i` (série).
* **Numbers**: dezasseis, dezassete, dezanove, and the long scale (10^9 = mil milhões,
  10^12 = um bilião).

Notation is that of `pt` (`ɐ̃ŋ eɪŋ iŋ oŋ ũŋ`, `ɐ̃ʊ̃`, `eɪ`, final `ʊ`), so ei is `eɪ`
(Lisbon `ɐj`) and e before lh, nh, ch, j is `e` (Lisbon `ɐ`). espeak-ng's `pt` voice
writes these two the same way.

## Accuracy (2026-12-22)

| set | measure | polyg2p | espeak |
|---|---|---|---|
| WikiPron `por_latn_po_broad`, frequent words | segments, by frequency | **98.5%** | 86.0% |
| WikiPron, all 56 982 words | segments | **89.7%** | 69.0% |
| Wiktionary Portugal, dev (47 741) | segments | **89.5%** | 68.8% |
| Wiktionary Portugal, dev (47 741) | stress | **94.5%** | 93.5% |
| Wiktionary Portugal, dev (47 741) | both | **85.5%** | 65.5% |
| Wiktionary Portugal, dev (47 741) | segments, by frequency | **98.0%** | 80.2% |
| Wiktionary Portugal, test (12 021) | segments | **88.9%** | 68.7% |
| Wiktionary Portugal, test (12 021) | stress | **94.5%** | 93.5% |
| Wiktionary Portugal, test (12 021) | both | **85.0%** | 65.5% |
| Wiktionary Portugal, test (12 021) | segments, by frequency | **96.0%** | 69.7% |

`tools/collapse_ptpt.py` folds spelling differences only (spirants, dark l, r symbols,
off-glides, ei/ɐj, nasal spellings, e/ɐ before a palatal, the lost first vowel of
es-); a/ɐ, e/ɛ/ɨ/i, o/ɔ/u and ʃ/ʒ are scored. WikiPron comes from the same Wiktionary
entries, so its two rows are development scores. The Wiktionary list (Portuguese entries of
the kaikki.org extract labelled Portugal, CC BY-SA, evaluation only) is split by
sha256(word) % 5; bucket 0 is the test part, scored once. The shared `data/pt_open.tsv`
was counted on Brazilian transcriptions of words from both parts.

## Known gaps

* Pretonic e/o/a that are full for historical reasons (nordeste, solidariedade,
  ganhar) beyond the lists: the largest group of errors, lexical.
* Open/closed e/o uses the Brazilian ending statistics.
* `ele`-type homographs (almoço, jogo) follow `pt`.
* No elision of `ɨ` or of final vowels before vowels in running text.
* No second benchmark: running text was only checked for crashes and unread symbols.

## 2026-12-23

* ONG is spelled. Source: Ciberdúvidas, question 25109, after the dictionary of the Academia das Ciências. Brazilian `pt` keeps the word (manual of the Senate: "ongue").

## Open and closed vowels by family (2027-01-01)

Inflected forms keep the vowel their class has: *-eram -esse -ermos* of verbs in *-er* closed, *tivemos, quiser, fizermos* open, *-teve* closed, *-eça* of *-ecer* closed, the third person plural
with the vowel of the singular (*carregam*), plurals with that of the singular (*medos*), *-osos -osa* open.

## 2027-01-01: English words

Portugal has its own sounds for English words (`pt-pt` in `src/english_in.rs`), read off the development words of WikiPron: a mute *e* is ɨ (*strike* `stɾˈaɪkɨ`), other last consonants
have no vowel after them (*feedback*), *-s* is ʃ (*chips*), *-er* ɛɾ, the vowel of *cup* ɐ, of *back* ɛ, h is silent. The words are those of `data/english_in.tsv` marked `pt` or `pt-pt`; the latter were
chosen by their spelling (`tools/english_in/portugal.py`: k w y, sh, th, ck, ee, oo ..., last consonants that Portuguese does not have). Of the 77 listed words with a
reading among the development words, 24 were right before and 64 are now. That is a fit, not a test: the sounds and the rules were read off these same words, no second source backs them (dev-only), and nothing is known about other words.
