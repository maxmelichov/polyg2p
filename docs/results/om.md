# Oromo (`om`)

Rules only (`src/om.rs`). **Accuracy unmeasured against gold**: WikiPron has no Oromo list. espeak-ng has an `om` voice, so the
output was compared with it by eye on 14 frequent words (`tools/espeak_words.py`-style probe): the stress position and length
agree on all 14; the differences are deliberate notation: ejectives `x q c ph` are `tʼ kʼ tʃʼ pʼ` (espeak writes `` t` k` ``), `dh` is `ɗ`
(espeak `ð`; the retroflex implosive `ᶑ` is not in the shared vocabulary), `j` `dʒ`, and no secondary stress marks.

Rules from the Wikipedia article "Oromo language" (CC BY-SA, documentation only): doubled vowel long (`aa` `aː`), doubled
consonant long (`kk` `kː`), doubled digraph long, `ch sh ny` `tʃ ʃ ɲ`, `'` `ʔ` between vowels. Stress: penultimate syllable, or the last
when it is long and the penult short. Pitch accent is not written and not predicted. Numbers: `cardinal` reads 0 to 999,999,999 as juxtaposed words (`kudha tokko`, `digdama tokko`, `dhibba lama`, `kuma shan`, `miliyoona`), larger numbers digit by digit. Written from a reference grammar from memory, not checked against a native speaker: the forms are standard but unverified here.
