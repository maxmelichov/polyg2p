# Malay in Arabic letters, Jawi (`ms-arab`)

`data/rules/ms-arab.rules` respells the word in Latin letters, and `ms` reads the result with its numbers and stress. A text that is wholly in Arabic
letters is read this way in `ms` too, when it has a letter that Arabic does not have (چ ڠ ڤ ݢ ڽ ک) or one of the common words under `shown_by` in the
file (ساي, تيدق, اداله). Other lines, and Arabic words inside a text in Latin letters, are read as Arabic.

The spelling leaves out most of the schwas and the *a* of the last closed syllable (بسر *besar*), and و is *u* or *o*, ي is *i* or *e*. Rules put the
vowels back; about 640 frequent words, names and loans that they cannot get right are listed. اوبت٢ن is *ubat-ubatan*.

**Score.** Compared with what `ms` says for the Latin spelling of the same word, without the stress mark. The pairs of spellings are Wiktionary's;
the package does not hold that list. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-26): **60.1%** of 1,355 words have the same sounds, 78.1% when
words are weighted by their frequency, and 11.1% of the sounds are wrong. 73.5% are right when *u* for *o* and *i* or *ə* for *e* are not counted. On
the other 5,164 words (development part, whose misses showed which words to list): 68.1%, by frequency 98.2%. After the score of the
test words some endings were changed, words from running text and about 160 names and loans (Selangor, universiti) were added, and whole words that made no difference were taken out.

Left: *o* and *e* in words that are not listed (سوبت *sobat* is read *subat*), loans with two consonants at the start (ڤلاتون *platun*), and *a* in a first
closed syllable (بلدو *baldu*).
