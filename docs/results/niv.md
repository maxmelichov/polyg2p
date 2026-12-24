# Nivkh (`niv`)

Rule file `data/rules/niv.rules`. Cyrillic spelling of 1979 (Sakhalin and Amur letters, also the variants қ ң ҳ р̆ рш, and къ пъ тъ ɧ ⱨ of the dictionary of 1970). т д н are
[c ɟ ɲ] before и е ё ю я ь, ч is [cʰ], ʼ is aspiration, р̌ the voiceless trill [r̥], ы [ɤ]. Stress on the first syllable (the usual
place; it moves and can tell words apart: Груздева 1997).
Sources: Wikipedia "Nivkh languages", "Nivkh alphabets". Gold: WikiPron `niv_cyrl_broad`; no language fold. espeak-ng has no Nivkh
voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 493 | polyg2p | 99.4% | 0.2% | 99.4% | 0.2% |
| test (one look) | 134 | polyg2p | 100.0% | 0.0% | 100.0% | 0.0% |

Numbers: the set with the general classifier (Amur dialect), 1 to 100, 200, 1000 and 2000 from E. Gruzdeva's list in Chan, Numeral Systems of the World's Languages; 300 to
900 and the joining after a hundred are built the same way. The 25 other sets, by the class of the thing counted, are not given; no word for 0.
Known gaps: stops become voiced after nasals and l in speech, read only where it is written.

0 is read in Russian; this is our choice, no source for the language says so.
