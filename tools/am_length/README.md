# Long consonants of Amharic from recordings

Makes `data/am_heard.tsv` (words whose recordings decide) and `data/am_length.bin` (a small net for the other words). Run in an empty work folder, in this order; the
scripts read and write there. Sources, versions and licences: NOTICE. Scores: `docs/results/am.md`.

| script | does |
|---|---|
| `feats.py` | MFCC of every clip, with its prompt. No other column is kept; speakers become running numbers |
| `align.py` | a GMM-HMM aligner trained from a flat start on the clips themselves; it does not know consonant length |
| `pca.py`, `shard.py` | states of w2v-BERT 2.0 (layer 16, frozen) over the vowel before, the consonant and the vowel after it; 384 components |
| `labels.py`, `labels2.py` | the consonants whose length the grammar gives: templates of `src/am_verbs.tsv`, endings |
| `train1.py`, `train2.py` | a head on those labels; every word is scored by a head that has not seen it |
| `text.py`, `text2.py` | one score for each letter of a word over its recordings, calibrated; a recurrent net that learns them from the spelling |
| `student.py` | the net that ships, taught by the recurrent one on 267,000 words of free text |
| `export.py` | both files, with the limits: recordings 1.76 (log-odds, three recordings or more; 3.0 for n or m next to b d g ʤ), net 3.0 |
| `geez.py`, `score.py` | score against the hand-marked lists of geezorg/data (CC BY-SA 4.0, measuring only: no script trains on them). Words with sha256 % 5 = 0 need `--final` |

`g2p_base` in the scripts is the command-line program built without the two files. Needs the word counts of free text (`../amtext/freq.pkl`) and the hand-marked lists (`GEEZ`).
