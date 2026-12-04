# Armenian, Eastern (`hy`)

Rules only (`src/hy.rs`). The script is close to phonemic; the module is a letter table plus the
Eastern readings of word-initial ե ո, ու, և, a few devoicings, epenthetic schwa in word-initial
and word-final clusters, and espeak's stress. Notation is espeak-ng's `hy` voice (`a`, aspirates
`tʰ kʰ pʰ tsʰ tʃʰ`, `ʀ` for ղ, `ɹ` for ր before a vowel and `r` elsewhere, `ɪ` for յ after a vowel).

## Accuracy vs Wiktionary (WikiPron `hye_armn_e_broad.tsv`)

`tools/eval_acc.py hy --words` on every all-Armenian headword (14 864, uniform), with
`tools/collapse_hy.py` (folds ɑ/a, the r symbols, ʁ/ʀ, ɪ/j). `wordfreq` has no Armenian list, so no
frequency-weighted row.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all Armenian-script gold headwords (14 864, uniform) | **84.6%** | 2.5% | 81.4% | 3.0% |

The gain over espeak is small. What is missing is unwritten schwa: Armenian never writes the vowel
that breaks a cluster and the gold has it in many medial clusters (`ազնվական` aznəvakan,
`ակնաբուժություն` akənabuʒ..., `ադրբեջան` adərbedʒ), which depends on syllabification and on
the word, not on any simple context. Rules for initial clusters (`քնար` kʰənˈar) and final stop + r
(`ազդր` azdər) are in; medial insertion was tried (stop + n) and lowered accuracy. Other known
losses:

* devoicing before voiceless consonants is lexical in the gold: only before խ ս and after ղ is it
  applied (`աբխազ` apχaz, `աղբ` aχp); final `գ դ ձ ջ բ` are voiced here, the gold lists both
  variants for many words;
* the glide in `իա` / `եի` hiatus (`ագրեսիա` aɡresja vs aɡresia in the gold) differs between entries;
* loan words.

## Stress

espeak's placement, measured on 3 000 headwords: `ˈ` on the last syllable, `ˌ` on every odd syllable
(1st, 3rd, ...) before the penultimate. The epenthetic schwa does not count as a syllable.
