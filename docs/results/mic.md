# Mi'kmaq (`mic`)

Reads the Listuguj spelling (g, gw, ' for length or schwa) and the Francis-Smith one (k, kw, ' or an acute accent for length, ɨ or î for schwa). The obstruents are voiced between sonorants and voiceless elsewhere; q is x / ɣ. The unwritten schwas are added: before a word-initial cluster (gta'n əktaːn) and between a stop or s and l, m, n. Word stress is not described consistently and not marked.

Notation (`tools/collapse_mic.py`): the broad gold writes the single obstruent row voiceless, the narrow one voiced or aspirated.

Numbers: after Wikipedia, in Francis-Smith letters (newtiska'q jel ne'wt 11, kask'ptnnaqan 100, pituimtlnaqn 1000, jel between all parts). No word for a million was
found: from 1,000,000 on digits are read. Zero is moqwe "no", ours.

Sources: Wikipedia (Miꞌkmaq language: letters, number system); French Wikipedia "Micmac (langue)" (letters of both spellings); Chan, "Micmac" (D. Cyr), numbers.

## Scores

Gold: mic_latn_broad mic_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 168 | polyg2p | 86.3% / 2.6% | 94.6% / 1.0% |
| test | 35 | polyg2p | 80.0% / 2.8% | 85.7% / 2.1% |
