# Pashto (`ps`)

Southwestern (Kandahar) standard: ښ ʂ, ږ ʐ, څ t͡s, ځ d͡z. For the northeast (x ɡ s z) see [pbu](pbu.md). The script hides a ə and often i u: a reading model (`ps.g2p`, 818 KB)
and a list of words it misreads (`ps-read.tsv`) write the sentence in a sounded spelling with stress; `data/rules/ps.rules` reads that. Marks of the author win.
Source of the readings: Open Pashto-English Dictionary (CC BY 4.0), its given and regular inflected forms (`tools/ps_rows.py`), function and some frequent words by hand (`tools/ps_readings.txt`).

| Score | n | phones right | with stress | phone errors |
|---|---|---|---|---|
| dictionary words never trained, tuning part | 1 066 | 60.2% | 53.7% | 8.9% |
| **the same, test part (sha256 % 5 = 0, one look, 2026-12-23)** | 7 292 | **58.6%** | 53.2% | 9.6% |
| WikiPron `pus_arab_broad` dev with `tools/collapse_ps.py` (50.2% without) | 848 | 64.7% | | 9.0% |

The first two rows were measured with the shipped model and a list without the held-out words. Since then the list is made from all dictionary words (`ps_rows.py --all`), so
these rows tell how words outside the dictionary are read; words of the dictionary are now read as it has them, except a regular form that rests on an entry with fewer than three
senses and examples or that two words share. 36 of the test words (0.5%) and 76 of the tuning words (7%) were in the training rows in another spelling (ي ی ې typed for each other):
at most 0.5 points of the test score, more of the tuning score. `ps_rows.py` now removes them, which gives other rows than the ones the model was trained on. 103 spellings
of hand-written words have a hash of the test part; they were trained and are not in the test set.

Without model and list the WikiPron score is 30.2%. The dictionary itself agrees with WikiPron on 75.5% of the 674 dev words they share: the reference mixes dialects.
What each part gives on those 848 words: the rules alone 30.2%, with the model 63.7%, with the list too 64.7%. Of the wrong phones about a third are `a` for `ə` or the other way round. No place in the word and no neighbour
decides between them (before ړ the reference has ə 11 of 15 times in one part of the words and once in 8 in the other): it has `taɽəl` and `təɽəl` forms side by side. No rule was added for it.
Years: ۱۹۷۹م is nulas sawa nəawjɑjəm, in hundreds and with the ending of the ordinal, as in texts that write the year out (نولس سوه شپږ اتيايم کال); the signs ز and ل are not read.
سوه is the hundred of the standard, not the Kandahar form of شوه; زره is the thousand. کوم is kawəm at the end of a clause, else kum.
Gaps: a / ə and o / u in words outside the dictionary; homographs without context get the frequent reading; numbers are not inflected for case.
