#!/usr/bin/env python3
"""Write data/ipa/symbols.tsv, the table of atomic IPA symbols that src/ipa.rs compiles in.

    uv run tools/ipa_symbols.py            # rewrite the table (existing ids are kept, new symbols get the next id)
    uv run tools/ipa_symbols.py --check    # fail when the table on disk is not what this script writes

The rows below are written by hand from the published charts: the IPA chart (2020 revision), the extIPA chart (2015,
with the two diacritics changed in 2024) and the VoQS chart (2016). Unicode names come from UnicodeData.txt
(Unicode 18.0, downloaded on demand to --ucd DIR). No phoneme database is read here.
"""
import argparse
import os
import sys
import unicodedata as ud
import urllib.request

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OUT = os.path.join(ROOT, "data", "ipa", "symbols.tsv")
UCD = "https://www.unicode.org/Public/18.0.0/ucd/UnicodeData.txt"
FIRST_ID = 4  # 0 pad, 1 unknown, 2 begin, 3 end
DROP = "\0"  # the espeak form is empty

sys.path.insert(0, os.path.join(ROOT, "bindings", "python", "python", "polyg2p"))
from vocab import CONTROL, VOCAB  # noqa: E402

# One block per (type, status). A line is `symbol | description | canonical | espeak | note`; everything after the
# description may be left out. canonical "" = the symbol itself. espeak "" = worked out: the symbol when it is in the
# vocabulary, else its canonical form folded, else (superscripts) its base letter folded. espeak "-" = dropped.
# SPACE, BAR and HYPHEN stand for the characters the notation itself uses.
BLOCKS = [
    ("consonant", "current", """
p | voiceless bilabial plosive
b | voiced bilabial plosive
t | voiceless alveolar plosive
d | voiced alveolar plosive
ʈ | voiceless retroflex plosive
ɖ | voiced retroflex plosive
c | voiceless palatal plosive
ɟ | voiced palatal plosive
k | voiceless velar plosive
ɡ | voiced velar plosive
q | voiceless uvular plosive
ɢ | voiced uvular plosive
ʔ | voiceless glottal plosive
m | voiced bilabial nasal
ɱ | voiced labiodental nasal
n | voiced alveolar nasal
ɳ | voiced retroflex nasal
ɲ | voiced palatal nasal
ŋ | voiced velar nasal
ɴ | voiced uvular nasal
ʙ | voiced bilabial trill
r | voiced alveolar trill
ʀ | voiced uvular trill
ⱱ | voiced labiodental tap
ɾ | voiced alveolar tap
ɽ | voiced retroflex tap
ɸ | voiceless bilabial fricative
β | voiced bilabial fricative
f | voiceless labiodental fricative
v | voiced labiodental fricative
θ | voiceless dental fricative
ð | voiced dental fricative
s | voiceless alveolar fricative
z | voiced alveolar fricative
ʃ | voiceless postalveolar fricative
ʒ | voiced postalveolar fricative
ʂ | voiceless retroflex fricative
ʐ | voiced retroflex fricative
ç | voiceless palatal fricative | ç | ç | written c + U+0327 (NFD)
ʝ | voiced palatal fricative
x | voiceless velar fricative
ɣ | voiced velar fricative
χ | voiceless uvular fricative
ʁ | voiced uvular fricative
ħ | voiceless pharyngeal fricative
ʕ | voiced pharyngeal fricative
h | voiceless glottal fricative
ɦ | voiced glottal fricative | | | breathy voiced
ɬ | voiceless alveolar lateral fricative
ɮ | voiced alveolar lateral fricative
ʋ | voiced labiodental approximant
ɹ | voiced alveolar approximant
ɻ | voiced retroflex approximant
j | voiced palatal approximant
ɰ | voiced velar approximant
l | voiced alveolar lateral approximant
ɭ | voiced retroflex lateral approximant
ʎ | voiced palatal lateral approximant
ʟ | voiced velar lateral approximant
ʘ | bilabial click
ǀ | dental click
ǃ | postalveolar click
ǂ | palatal click
ǁ | alveolar lateral click
ɓ | voiced bilabial implosive
ɗ | voiced alveolar implosive
ʄ | voiced palatal implosive
ɠ | voiced velar implosive
ʛ | voiced uvular implosive
ʍ | voiceless labial-velar fricative
w | voiced labial-velar approximant
ɥ | voiced labial-palatal approximant
ʜ | voiceless epiglottal fricative
ʢ | voiced epiglottal fricative
ʡ | voiceless epiglottal plosive
ɕ | voiceless alveolo-palatal fricative
ʑ | voiced alveolo-palatal fricative
ɺ | voiced alveolar lateral tap
ɧ | voiceless palatal-velar fricative
ɫ | voiced velarized alveolar lateral approximant | | | l + U+0334, the chart's example for that diacritic
"""),
    ("vowel", "current", """
i | close front unrounded vowel
y | close front rounded vowel
ɨ | close central unrounded vowel
ʉ | close central rounded vowel
ɯ | close back unrounded vowel
u | close back rounded vowel
ɪ | near-close front unrounded vowel
ʏ | near-close front rounded vowel
ʊ | near-close back rounded vowel
e | close-mid front unrounded vowel
ø | close-mid front rounded vowel
ɘ | close-mid central unrounded vowel
ɵ | close-mid central rounded vowel
ɤ | close-mid back unrounded vowel
o | close-mid back rounded vowel
ə | mid central vowel
ɛ | open-mid front unrounded vowel
œ | open-mid front rounded vowel
ɜ | open-mid central unrounded vowel
ɞ | open-mid central rounded vowel
ʌ | open-mid back unrounded vowel
ɔ | open-mid back rounded vowel
æ | near-open front unrounded vowel
ɐ | near-open central vowel
a | open front unrounded vowel
ɶ | open front rounded vowel
ɑ | open back unrounded vowel
ɒ | open back rounded vowel
ɚ | rhotacized mid central vowel | | | ə + ˞
ɝ | rhotacized open-mid central unrounded vowel | | | ɜ + ˞
"""),
    ("diacritic", "current", """
U+0325 | voiceless
U+030A | voiceless | U+0325 | | the ring placed above a descender
U+032C | voiced
U+0324 | breathy-voiced
U+0330 | creaky-voiced
U+033C | linguolabial
U+032A | dental
U+033A | apical
U+033B | laminal
U+031F | advanced
U+0320 | retracted
U+0308 | centralized
U+033D | mid-centralized | | U+0308
U+0353 | mid-centralized | | U+0308 | U+033D placed below; PHOIBLE writes it for a fricated release, so it keeps its own token
U+031D | raised
U+031E | lowered
U+0339 | more rounded
U+031C | less rounded
U+0357 | more rounded | U+0339 | | placed above
U+0351 | less rounded | U+031C | | placed above
U+0318 | advanced-tongue-root
U+0319 | retracted-tongue-root
U+0334 | velarized or pharyngealized
U+0303 | nasalized
U+0329 | syllabic
U+030D | syllabic | U+0329 | | placed above
U+032F | non-syllabic
U+0311 | non-syllabic | U+032F | | placed above
U+031A | unreleased
ʼ | ejective
˞ | rhotacized
U+0327 | palatal fricative (cedilla of ç) | | | only as part of ç
U+1AE5 | linguolabial | U+033C | | placed above (Unicode 17)
U+1AE3 | apical | U+033A | | placed above (Unicode 17)
U+1AE4 | laminal | U+033B | | placed above (Unicode 17)
U+1AC8 | advanced | U+031F | | placed above (Unicode 14)
U+1AE2 | retracted | U+0320 | | placed above (Unicode 17)
U+1DF5 | raised | U+031D | | placed above
U+1ADB | lowered | U+031E | | placed above (Unicode 17)
U+1AE0 | advanced-tongue-root | U+0318 | | placed above (Unicode 17)
U+1AE1 | retracted-tongue-root | U+0319 | | placed above (Unicode 17)
"""),
    ("superscript", "current", """
ʰ | aspirated
ʱ | breathy-aspirated
ʷ | labialized
ʲ | palatalized
ˠ | velarized
ˤ | pharyngealized
ⁿ | with nasal release or onset
ˡ | with lateral release or onset
ᶿ | with dental fricative release
ˣ | with velar fricative release
ᵊ | with mid central vowel release
ˀ | glottalized
ᶣ | labio-palatalized | | ʲʷ
ʳ | with trilled release or onset
ʴ | r-coloured
ʶ | uvularized
ᵝ | with bilabial compression
"""),
    ("tie", "current", """
U+0361 | tie bar
U+035C | tie bar | U+0361 | | placed below; the two are free variants
"""),
    ("length", "current", """
ː | long
ˑ | half-long
U+0306 | extra-short
U+032E | extra-short | U+0306 | | placed below
"""),
    ("stress", "current", """
ˈ | primary stress
ˌ | secondary stress
"""),
    ("tone", "current", """
˥ | extra-high tone
˦ | high tone
˧ | mid tone
˨ | low tone
˩ | extra-low tone
꜒ | extra-high tone (sandhi or intonation) | | ˥ | right-facing letter
꜓ | high tone (sandhi or intonation) | | ˦ | right-facing letter
꜔ | mid tone (sandhi or intonation) | | ˧ | right-facing letter
꜕ | low tone (sandhi or intonation) | | ˨ | right-facing letter
꜖ | extra-low tone (sandhi or intonation) | | ˩ | right-facing letter
U+030B | extra-high tone | | U+0301 U+0301
U+0301 | high tone
U+0304 | mid tone
U+0300 | low tone
U+030F | extra-low tone | | U+0300 U+0300
U+030C | rising tone
U+0302 | falling tone
U+1DC4 | high-rising tone | | U+0304 U+0301 | macron + acute
U+1DC5 | low-rising tone | | U+0300 U+0304 | grave + macron
U+1DC7 | high-falling tone | | U+0301 U+0304 | acute + macron
U+1DC6 | low-falling tone | | U+0304 U+0300 | macron + grave
U+1DC8 | rising-falling tone | | U+0300 U+0301 U+0300 | grave + acute + grave
U+1DC9 | falling-rising tone | | U+0301 U+0300 U+0301 | acute + grave + acute
ꜛ | upstep | | ↑
ꜜ | downstep | | ↓
↗ | global rise
↘ | global fall
"""),
    ("boundary", "current", """
. | syllable break
BAR | minor (foot) group | | ,
‖ | major (intonation) group | | .
‿ | linking (absence of a break) | | -
"""),
    # ------------------------------------------------ letters outside the chart that sources use for real segments
    ("consonant", "non-IPA", """
ᶑ | voiced retroflex implosive | | ɗ U+0320 | implicit in the chart, named in the Handbook
ꞎ | voiceless retroflex lateral fricative | | ɬ U+0320 | implicit in the chart; on the extIPA chart
𝼈 | voiced retroflex lateral tap | | ɺ U+0320 | implicit in the chart
𝼊 | retroflex click | | ǃ U+0320 | implicit in the chart
ȶ | voiceless alveolo-palatal plosive | t U+0320 ʲ | | Sinological
ȡ | voiced alveolo-palatal plosive | d U+0320 ʲ | | Sinological
ȵ | voiced alveolo-palatal nasal | n U+0320 ʲ | | Sinological
ȴ | voiced alveolo-palatal lateral approximant | l U+0320 ʲ | | Sinological
ȸ | voiced labiodental plosive | b U+032A | | Bantuist
ȹ | voiceless labiodental plosive | p U+032A | | Bantuist
ⱳ | voiced bilabial tap | ⱱ U+031F | | Africanist
ⱴ | voiced labiodental tap | ⱱ | | before 2005
ƴ | voiced glottalized palatal approximant | j U+0330 | | African orthographies
ȿ | voiceless whistled alveolar fricative | s U+034E | | Doke, Shona
ɀ | voiced whistled alveolar fricative | z U+034E | | Doke, Shona
𝼍 | nasalized dental click | ᵑ ǀ | | Beach 1938
𝼏 | nasalized postalveolar click | ᵑ ǃ | | Beach 1938
𝼎 | nasalized alveolar lateral click | ᵑ ǁ | | Beach 1938
𝼌 | nasalized palatal click | ᵑ ǂ | | Beach 1938
𝼋 | fricated palatal click | | ǂ | Ekoka !Kung
‼ | retroflex click | 𝼊 | | typewriter form (PHOIBLE); after a VoQS letter it is ventricular phonation
𝼑 | voiced alveolar lateral tap | ɺ | | Anthropos
𝼞 | voiceless alveolo-palatal fricative | ɕ
𝼧 | voiced retroflex nasal | ɳ | | mid-height left hook, Dravidian studies
𝼥 | voiced retroflex plosive | ɖ | | mid-height left hook
𝼪 | voiceless retroflex plosive | ʈ | | mid-height left hook
𝼦 | voiced retroflex lateral approximant | ɭ | | mid-height left hook
𝼨 | voiced retroflex approximant | ɻ | | mid-height left hook
𝼩 | voiceless retroflex fricative | ʂ | | mid-height left hook
ᴅ | voiced alveolar tap | ɾ | | Americanist
ƀ | voiced bilabial fricative | β | | Americanist, Hispanist
đ | voiced dental fricative | ð | | Americanist, Hispanist
ǥ | voiced velar fricative | ɣ | | Americanist; IPA until 1931
ŧ | voiceless dental fricative | θ
þ | voiceless dental fricative | θ | | Germanic philology
ᵽ | voiceless bilabial fricative | ɸ | | Americanist
ꝁ | voiceless velar fricative | x
ꜧ | voiced alveolar lateral fricative | ɮ
ƹ | voiced pharyngeal fricative | ʕ | | Semitic studies
ʾ | voiceless glottal plosive | ʔ | ʔ | Semitic romanization
ʿ | voiced pharyngeal fricative | ʕ | ʕ | Semitic romanization
ꜫ | uvular ejective plosive | q ʼ | | tresillo, Mayan studies
ꜭ | velar ejective plosive | k ʼ | | cuatrillo, Mayan studies
ᴘ | voiceless bilabial trill | ʙ U+0325
ᴃ | voiceless bilabial fricative | β U+0325 | | Uralicist
ᴊ | voiceless palatal approximant | j U+0325 | | Uralicist
ᴌ | voiceless velarized alveolar lateral approximant | ɫ U+0325 | | Uralicist
ᴎ | voiceless velar nasal | ŋ U+0325 | | Uralicist
ᴩ | voiceless uvular trill | ʀ U+0325 | | Uralicist
ᶘ | voiceless laminal retroflex fricative | ʂ U+033B
ᶚ | voiced laminal retroflex fricative | ʐ U+033B
ꭓ | voiceless uvular fricative | χ | | Latin chi
ꞵ | voiced bilabial fricative | β | | Latin beta
ꟛ | voiced palatal lateral approximant | ʎ | | Latin lambda
"""),
    ("vowel", "non-IPA", """
ᵻ | near-close central unrounded vowel | ɪ U+0308 | | espeak-ng, OED
ᵿ | near-close central rounded vowel | ʊ U+0308 | | espeak-ng, OED
ɿ | syllabic alveolar approximant | ɹ U+0329 | | Sinological apical vowel (Mandarin si)
ʅ | syllabic retroflex approximant | ɻ U+0329 | | Sinological apical vowel (Mandarin shi)
ʮ | labialized syllabic alveolar approximant | ɹ U+0329 ʷ | | Sinological apical vowel
ʯ | labialized syllabic retroflex approximant | ɻ U+0329 ʷ | | Sinological apical vowel
ᴀ | open central unrounded vowel | a U+0308 | | Sinological
ᴇ | mid front unrounded vowel | e U+031E | | Sinological, Koreanist
ꭥ | mid back rounded vowel | o U+031E | | Bloch and Trager
ꬳ | close-mid central unrounded vowel | ɘ | | Teuthonista
ꬰ | open central unrounded vowel | a U+0308
ᵼ | near-close central unrounded vowel | ɪ U+0308 | | Slavicist
ᵾ | near-close central rounded vowel | ʊ U+0308 | | Americanist
ᴜ | near-close back rounded vowel | ʊ | | Americanist; IPA before 1921
ᴏ | voiceless close-mid back rounded vowel | o U+0325 | | Uralicist
ᴐ | voiceless open-mid back rounded vowel | ɔ U+0325 | | Uralicist
ᴁ | voiceless near-open front unrounded vowel | æ U+0325 | | Uralicist
ⱻ | voiceless mid central vowel | ə U+0325 | | Uralicist
ᵫ | close front rounded vowel | y | | English dictionaries
ɏ | centralized close front rounded vowel | y U+0308
ꞷ | near-close back rounded vowel | ʊ
ь | extra-short near-close front unrounded vowel | ɪ U+0306 | | the front jer of Proto-Slavic
ъ | extra-short near-close back rounded vowel | ʊ U+0306 | | the back jer of Proto-Slavic
"""),
    ("consonant", "obsolete", """
ʇ | dental click | ǀ | | withdrawn 1989
ʗ | postalveolar click | ǃ | | withdrawn 1989
ʖ | alveolar lateral click | ǁ | | withdrawn 1989
ʞ | velar click | | k | withdrawn 1979; velodorsal plosive in extIPA 2008-2015
ƥ | voiceless bilabial implosive | ɓ U+0325 | | withdrawn 1993
ƭ | voiceless alveolar implosive | ɗ U+0325 | | withdrawn 1993
𝼉 | voiceless retroflex implosive | ᶑ U+0325 | | never official, analogous to ƭ
ƈ | voiceless palatal implosive | ʄ U+0325 | | withdrawn 1993
ƙ | voiceless velar implosive | ɠ U+0325 | | withdrawn 1993
ʠ | voiceless uvular implosive | ʛ U+0325 | | withdrawn 1993
ɼ | voiced alveolar fricative trill | r U+031D | | withdrawn 1989
ʆ | voiceless palatalized postalveolar fricative | ʃ ʲ | | withdrawn 1989
ʓ | voiced palatalized postalveolar fricative | ʒ ʲ | | withdrawn 1989
ƍ | voiced labialized alveolar fricative | z ʷ | | withdrawn 1976
ƺ | voiced labialized postalveolar fricative | ʒ ʷ | | withdrawn 1976
ƪ | voiceless labialized postalveolar fricative | ʃ ʷ | | withdrawn 1976
ƞ | syllabic nasal | n U+0329 | | withdrawn 1976; moraic nasal of Japanese
ƕ | voiceless labial-velar fricative | ʍ | | 1921 chart
ꜰ | voiceless bilabial fricative | ɸ | | replaced 1928
"""),
    ("vowel", "obsolete", """
ɩ | near-close front unrounded vowel | ɪ | | withdrawn 1989
ɷ | near-close back rounded vowel | ʊ | | withdrawn 1989
ʚ | open-mid central rounded vowel | ɞ | | a misprint for ɞ, corrected 1996
"""),
    ("affricate", "obsolete", """
ʦ | voiceless alveolar affricate | t U+0361 s | | ligature, withdrawn 1989; kept by espeak-ng
ʣ | voiced alveolar affricate | d U+0361 z | | ligature, withdrawn 1989
ʧ | voiceless postalveolar affricate | t U+0361 ʃ | | ligature, withdrawn 1989; kept by espeak-ng
ʤ | voiced postalveolar affricate | d U+0361 ʒ | | ligature, withdrawn 1989; kept by espeak-ng
ʨ | voiceless alveolo-palatal affricate | t U+0361 ɕ | | ligature, withdrawn 1989
ʥ | voiced alveolo-palatal affricate | d U+0361 ʑ | | ligature, withdrawn 1989
ƻ | voiced alveolar affricate | d U+0361 z | | withdrawn 1976
ƾ | voiceless alveolar affricate | t U+0361 s | | withdrawn 1976
"""),
    ("affricate", "non-IPA", """
ꭧ | voiceless retroflex affricate | ʈ U+0361 ʂ | | ligature
ꭦ | voiced retroflex affricate | ɖ U+0361 ʐ | | ligature
𝼜 | voiceless retroflex affricate | ʈ U+0361 ʂ | | ligature
𝼙 | voiced retroflex affricate | ɖ U+0361 ʐ | | ligature
𝼝 | voiceless retroflex affricate | ʈ U+0361 ʂ
𝼗 | voiceless palatalized postalveolar affricate | t U+0361 ʃ ʲ | | ligature with palatal hook
𝼒 | voiced palatalized postalveolar affricate | d U+0361 ʒ ʲ | | ligature with palatal hook
U+1DF24 | voiceless dental affricate | t U+0361 θ | | ligature (Unicode 18)
U+1DF1F | voiced dental affricate | d U+0361 ð | | ligature (Unicode 18)
U+1DF22 | voiceless alveolar lateral affricate | t U+0361 ɬ | | ligature (Unicode 18)
U+1DF20 | voiced alveolar lateral affricate | d U+0361 ɮ | | ligature (Unicode 18)
U+1DF23 | voiceless retroflex lateral affricate | ʈ U+0361 ꞎ | | ligature (Unicode 18)
U+1DF21 | voiced retroflex lateral affricate | ɖ U+0361 𝼅 | | ligature (Unicode 18)
U+1DF2C | voiceless alveolo-palatal affricate | t U+0361 ɕ | | ligature (Unicode 18)
U+1DF2B | voiced alveolo-palatal affricate | d U+0361 ʑ | | ligature (Unicode 18)
U+1DF38 | voiceless palatalized alveolar affricate | t U+0361 s ʲ | | ligature (Unicode 18)
U+1DF2E | voiced palatalized alveolar affricate | d U+0361 z ʲ | | ligature (Unicode 18)
ƛ | voiceless alveolar lateral affricate | t U+0361 ɬ | | Americanist barred lambda
ȼ | voiceless alveolar affricate | t U+0361 s | | Americanist
"""),
    ("diacritic", "obsolete", """
U+0321 | palatalized | ʲ | | palatal hook, withdrawn 1989
U+0322 | retroflex | | U+0320 | retroflex hook; joined to its letter where one exists (t: ʈ), ˞ on vowels
U+032B | labialized | ʷ | | replaced by ʷ in 1989
˔ | raised | U+031D | | spacing form, retired 1989
˕ | lowered | U+031E | | spacing form, retired 1989
˖ | advanced | U+031F | | spacing form, retired 1989
˗ | retracted | U+0320 | | spacing form, retired 1989
ʻ | weakly aspirated | ʰ | ʰ | IPA until 1979; also the Hawaiian ʻokina
ʽ | weakly aspirated | ʰ
U+0314 | breathy-voiced | U+0324 | | 1949 only
"""),
    ("superscript", "obsolete", """
ˁ | pharyngealized | ˤ | ˤ | the glyph variant U+02C1
"""),
    ("tone", "obsolete", """
ˉ | high level pitch | | | staveless letter, before 1989
ˊ | rising pitch | | | staveless letter, before 1989
ˋ | falling pitch | | | staveless letter, before 1989
ˆ | rising-falling pitch | | | staveless letter, before 1989
ˇ | falling-rising pitch | | ˋˊ | staveless letter, before 1989
ˍ | low level pitch | | ˩ | staveless letter, before 1989
ˏ | low rising pitch | | ˩˧ | staveless letter, before 1989
ˎ | low falling pitch | | ˧˩ | staveless letter, before 1989
˴ | mid falling pitch | | ˧˨ | staveless letter, before 1989
˙ | neutral tone | | ˧ | staveless letter, before 1989
U+0316 | low falling tone | | U+0304 U+0300 | before 1989
U+0317 | low rising tone | | U+0300 U+0304 | before 1989
"""),
    # ------------------------------------------------------------------------------------------------- extIPA
    ("consonant", "extIPA", """
𝼅 | voiced retroflex lateral fricative | | ɮ U+0320
𝼆 | voiceless palatal lateral fricative | | ʎ U+0325
𝼄 | voiceless velar lateral fricative | | ʟ U+0325
ʪ | voiceless grooved lateral alveolar fricative | | ɬ s | lateral lisp
ʫ | voiced grooved lateral alveolar fricative | | ɮ z | lateral lisp
ʩ | voiceless velopharyngeal fricative | | x U+0303
𝼀 | voiceless velopharyngeal trill | | ʀ U+0303
𝼃 | voiceless velodorsal plosive | | k
𝼁 | voiced velodorsal plosive | | ɡ
𝼇 | voiced velodorsal nasal | | ŋ
ꞯ | voiceless upper-pharyngeal plosive | | q U+0320
𝼂 | voiced upper-pharyngeal plosive | | ɢ U+0320
ʬ | bilabial percussive | | ʘ
ʭ | bidental percussive | | ǀ
¡ | sublaminal lower-alveolar percussive
"""),
    ("diacritic", "extIPA", """
U+0346 | dentolabial or interdental | | U+032A
U+0347 | alveolar | | - | the letters s t n mean alveolar without it
U+034D | lip-spread | | U+031C
U+034E | whistled | | ʷ
U+0348 | strong
U+0349 | weak | | -
U+034A | denasalized | | -
U+033E | with nareal friction | | U+0303
U+034B | with nareal friction | U+033E | | the sign before 2024
U+034C | with velopharyngeal friction | 𐞐 | | the sign before 2024
U+0354 | offset to the left | | -
U+0355 | offset to the right | | -
˭ | unaspirated | | -
ˬ | voiced (displaced) | | U+032C | before the letter: voicing starts early, after it: late
˳ | voiceless (displaced) | | U+0325
˷ | creaky (displaced) | | U+0330
↓ | ingressive airflow
↑ | egressive airflow
U+1ABD | partially (sign below) | | - | parentheses around the diacritic below
U+1ABB | partially (sign above) | | - | parentheses around the diacritic above
U+1AC1 | initially (sign above) | | -
U+1AC2 | finally (sign above) | | -
U+1AC3 | initially (sign below) | | -
U+1AC4 | finally (sign below) | | -
⁽ | partially (opening) | | - | parenthesis around a superscript
⁾ | partially (closing) | | -
U+20DD | unidentified sound (circled) | | -
"""),
    ("tie", "extIPA", """
U+0362 | sliding articulation | | U+0361
"""),
    ("superscript", "extIPA", """
𐞐 | with velopharyngeal friction | | U+0303
ꜞ | with sublaminal percussive release | | ¡
𐞪 | with uvular trill
"""),
    ("wildcard", "extIPA", """
◯ | unidentified segment | | -
Ⓒ | unidentified consonant | | -
Ⓕ | unidentified fricative | | -
Ⓖ | unidentified glide | | -
Ⓛ | unidentified liquid | | -
Ⓝ | unidentified nasal | | -
Ⓟ | unidentified plosive | | -
Ⓡ | unidentified rhotic or resonant | | -
Ⓢ | unidentified sibilant | | -
Ⓣ | unidentified tone or accent | | -
Ⓥ | unidentified vowel | | -
"""),
    ("bracket", "extIPA", """
⸨ | sound obscured by noise (opening) | | (
⸩ | sound obscured by noise (closing) | | )
{ | start of a prosodic or voice-quality span | | -
} | end of a prosodic or voice-quality span | | -
"""),
    ("voqs", "extIPA", """
𝆑 | loud speech (forte) | | -
𝆏 | quiet speech (piano) | | -
"""),
    # --------------------------------------------------------------------------------------------------- VoQS
    ("voqs", "VoQS", """
V | modal voice; cover symbol: any vowel
F | falsetto; cover symbol: any fricative
W | whisper; cover symbol: any glide
C | creak; cover symbol: any consonant
L | larynx setting; cover symbol: any liquid or lateral
J | jaw setting; cover symbol: any glide
Œ | oesophageal speech | | -
Ю | tracheo-oesophageal speech | | -
ↀ | buccal speech | | -
И | electrolarynx speech | | -
ꟿ | spasmodic dysphonia | | -
Θ | protruded-tongue voice | | θ
"""),
    ("diacritic", "VoQS", """
U+0323 | whispery | | U+0325 | dot below; in philology retroflex or emphatic, closer vowel before 1989
"""),
    ("superscript", "VoQS", """
ꟹ | open-rounded | | ʷ
ᶹ | labiodentalized
ꟸ | faucalized | | ˤ
𐞀 | with aryepiglottic phonation | | ˤ
"""),
    # -------------------------------------------------------------------- notation used next to the IPA in sources
    ("diacritic", "non-IPA", """
U+1DFD | strident (extra-creaky) | | U+0330 | Khoisan studies
U+1AE6 | compressed | | ʷ | turned omega below, inverse of U+032B
U+1ABF | protruded | ʷ | | w below
U+1AC0 | compressed | U+1AE6 | | turned w below
˂ | implosive | | - | after a plosive letter
ˮ | strongly ejective | | ʼ
′ | palatalized | ʲ | | prime, Slavicist and Irish studies
ʹ | palatalized | ʲ | | prime, Slavicist and Irish studies
"""),
    ("superscript", "non-IPA", """
ᴱ | with epilaryngeal phonation | | ˤ | PHOIBLE
"""),
    ("wildcard", "non-IPA", """
A | cover symbol: open or harmonic vowel
B | cover symbol: labial consonant
D | cover symbol: coronal stop
E | cover symbol: front or harmonic vowel
G | cover symbol: glide or dorsal
H | cover symbol: laryngeal consonant, high tone, or length
I | cover symbol: close harmonic vowel
K | cover symbol: dorsal stop
M | cover symbol: nasal, or mid tone
N | cover symbol: any nasal
O | cover symbol: rounded or harmonic vowel
P | cover symbol: any plosive
Q | cover symbol: uvular, or first half of a geminate
R | cover symbol: rhotic or resonant
S | cover symbol: sibilant or stop
T | cover symbol: stop, or tone
U | cover symbol: close or rounded harmonic vowel
X | cover symbol: any sound
Y | cover symbol: any sound
Z | cover symbol: voiced sibilant
∅ | no sound (zero) | | -
σ | any syllable | | - | from 1949 to 1976 a labialized s in the IPA
μ | any mora | | -
◌ | placeholder letter | | -
"""),
    ("index", "non-IPA", """
₀ | index 0 | | 0
₁ | index 1 | | 1 | with h: the first laryngeal of Proto-Indo-European
₂ | index 2 | | 2 | with h: the second laryngeal
₃ | index 3 | | 3 | with h: the third laryngeal
₄ | index 4 | | 4
₅ | index 5 | | 5
₆ | index 6 | | 6
₇ | index 7 | | 7
₈ | index 8 | | 8
₉ | index 9 | | 9
ₓ | index x | | - | with h: a laryngeal of unknown colour
"""),
    ("tone", "non-IPA", """
¹ | Chao digit 1 (extra-low), or tone category 1 | ˩ | 1
² | Chao digit 2 (low), or tone category 2 | ˨ | 2
³ | Chao digit 3 (mid), or tone category 3 | ˧ | 3
⁴ | Chao digit 4 (high), or tone category 4 | ˦ | 4
⁵ | Chao digit 5 (extra-high), or tone category 5 | ˥ | 5
⁰ | neutral tone, or tone category 0 | | 0
⁶ | tone category 6 | | 6
⁷ | tone category 7 | | 7
⁸ | tone category 8 | | 8
⁹ | tone category 9 | | 9
ꞏ | neutral tone | | 0 | Sinological dot
˟ | second word accent | | 2 | Scandinavian accent 2
⁻ | becomes (between citation and sandhi tone) | | HYPHEN
→ | level pitch, or becomes
꜀ | yin ping tone category | | 1
꜁ | yang ping tone category | | 2
꜂ | yin shang tone category | | 3
꜃ | yang shang tone category | | 4
꜄ | yin qu tone category | | 5
꜅ | yang qu tone category | | 6
꜆ | yin ru tone category | | 7
꜇ | yang ru tone category | | 8
꜈ | neutral extra-high tone | | ˥ | dotted
꜉ | neutral high tone | | ˦ | dotted
꜊ | neutral mid tone | | ˧ | dotted
꜋ | neutral low tone | | ˨ | dotted
꜌ | neutral extra-low tone | | ˩ | dotted
꜍ | neutral extra-high tone (sandhi) | | ˥ | dotted, right-facing
꜎ | neutral high tone (sandhi) | | ˦ | dotted, right-facing
꜏ | neutral mid tone (sandhi) | | ˧ | dotted, right-facing
꜐ | neutral low tone (sandhi) | | ˨ | dotted, right-facing
꜑ | neutral extra-low tone (sandhi) | | ˩ | dotted, right-facing
꜠ | stress and high tone | | ˈ ˥
꜡ | stress and low tone | | ˈ ˩
U+0307 | dotted (in vowels: centralized; in tone notation: mid) | | | not IPA
"""),
    ("boundary", "non-IPA", """
· | syllable or morpheme break | | . | also half-long in older sources
"""),
    ("bracket", "non-IPA", """
⟨ | spelling (opening) | | -
⟩ | spelling (closing) | | -
⫽ | morphophonemic transcription | | /
"""),
    ("digit", "non-IPA", """
0 | tone or category number 0
1 | tone or category number 1
2 | tone or category number 2
3 | tone or category number 3
4 | tone or category number 4
5 | tone or category number 5
6 | tone or category number 6
7 | tone or category number 7
8 | tone or category number 8
9 | tone or category number 9
"""),
    ("punctuation", "non-IPA", """
SPACE | word space
, | comma
? | question mark
! | exclamation mark
; | semicolon
: | colon
- | hyphen
– | dash | | HYPHEN
— | long dash | | HYPHEN
… | ellipsis
" | quotation mark
“ | opening quotation mark | | "
” | closing quotation mark | | "
« | opening quotation mark
» | closing quotation mark
‘ | opening quotation mark | | '
’ | closing quotation mark | | '
' | apostrophe
¿ | opening question mark
( | opening parenthesis
) | closing parenthesis
[ | opening bracket | | -
] | closing bracket | | -
/ | slash
\\ | backslash; extIPA: reiterated articulation
* | asterisk; reconstructed form
~ | tilde; alternation
& | ampersand
# | number sign; word boundary
+ | plus; morpheme boundary | | -
= | equals sign; clitic boundary | | -
% | percent sign; prosodic boundary | | -
< | less-than sign | | -
> | greater-than sign | | -
"""),
]

# Letters whose value is another letter plus one mark, by the mark. Withdrawn with the palatal hook (1989) or never
# official; the last group is the r-coloured vowels of the charts before 1989.
PALATAL_HOOK = ("ᶀb ꞔc ᶁd ᶂf ᶃɡ ꞕh ᶄk ᶅl ᶆm ᶇn ᶈp ᶉr ᶊs ᶋʃ ƫt ᶌv ᶍx ᶎz 𝼓ɬ 𝼔ŋ 𝼕ɹ 𝼖ɾ 𝼘ʒ \U0001DF2Dɗ \U0001DF2Fð \U0001DF30ɢ "
                "\U0001DF31ɣ \U0001DF32ħ \U0001DF33ɸ \U0001DF34q \U0001DF35ʀ \U0001DF36ʁ \U0001DF37ɽ \U0001DF39ʋ \U0001DF3Aʕ "
                "\U0001DF3Bβ \U0001DF3Cθ \U0001DF3Dχ").split()
MIDDLE_TILDE = "ᵬb ᵭd ᵮf ᵯm ᵰn ᵱp ᵲr ᵳɾ ᵴs ᵵt ᵶz ꭨɹ".split()
RETROFLEX_HOOK = "ᶏa ᶐɑ ᶒe ᶓɛ ᶔɜ ᶕə ᶖi ᶗɔ ᶙu 𝼚ɨ 𝼛o".split()


def unescape(s):
    words = {"SPACE": " ", "BAR": "|", "HYPHEN": "-"}
    return "".join(words.get(t) or (chr(int(t[2:], 16)) if t.startswith("U+") else t) for t in s.split())


def rows(names, decomp):
    """The table in order: (symbol, type, description, status, canonical, espeak, note)."""
    out = []
    for kind, status, block in BLOCKS:
        for line in block.strip("\n").split("\n"):
            f = [x.strip() for x in line.split("|")] + [""] * 4
            out.append((unescape(f[0]), kind, f[1], status, unescape(f[2]), DROP if f[3] == "-" else unescape(f[3]), f[4]))
    desc = {r[0]: r[2] for r in out}
    for hooked, mark, what, note in ((PALATAL_HOOK, "ʲ", "palatalized", "palatal hook, withdrawn 1989"), (MIDDLE_TILDE, "̴", "velarized or pharyngealized", "middle tilde"), (RETROFLEX_HOOK, "˞", "rhotacized", "retroflex hook, withdrawn 1989")):
        for p in hooked:
            canon = {"ə˞": "ɚ", "ɜ˞": "ɝ"}.get(p[1] + mark, p[1] + mark)
            d = desc[p[1]]
            voice, _, rest = d.partition(" ")
            d = f"{voice} {what} {rest}" if voice in ("voiced", "voiceless") else f"{what} {d}"
            out.append((p[0], "vowel" if mark == "˞" else "consonant", d, "obsolete", canon, "", note))
    # every superscript letter Unicode has whose base letter is a segment above
    have = {r[0]: r for r in out}
    base = dict(have)
    for cp in sorted(decomp):
        c, b = chr(cp), decomp[cp]
        if cp < 0x100 or c in have or b not in base or base[b][1] not in ("consonant", "vowel", "affricate", "wildcard", "voqs"):
            continue
        r = base[b]
        d = r[2] if r[2].split()[0] not in ("voiced", "voiceless") or r[1] == "vowel" else r[2]
        out.append((c, "superscript", f"with {d} release, onset or colouring", r[3], "", "", f"superscript {b}"))
    for cp, d, e in ((0x10781, "long (of a superscript)", "ː"), (0x10782, "half-long (of a superscript)", "ˑ")):
        out.append((chr(cp), "length", d, "non-IPA", "", e, "Unicode 14"))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ucd", default=os.path.expanduser("~/.cache/polyg2p-wt/bench/ipa/ucd"), help="folder for UnicodeData.txt")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    path = os.path.join(a.ucd, "UnicodeData-18.txt")
    if not os.path.exists(path):
        os.makedirs(a.ucd, exist_ok=True)
        urllib.request.urlretrieve(UCD, path)
    names, decomp = {}, {}
    with open(path, encoding="utf8") as f:
        for line in f:
            p = line.split(";")
            names[int(p[0], 16)] = p[1]
            t = p[5].split()
            if len(t) == 2 and t[0] == "<super>":
                decomp[int(p[0], 16)] = chr(int(t[1], 16))
    # the IPA gives U+01C3 the alveolar click and Unicode's superscript of it another character
    decomp[0xA71D] = "ǃ"
    table = rows(names, decomp)
    ids, old = {}, []
    if os.path.exists(OUT):
        with open(OUT, encoding="utf8") as f:
            for line in f:
                p = line.rstrip("\n").split("\t")
                if p[0].isdigit():
                    ids[chr(int(p[2][2:], 16))] = int(p[0])
                    old.append(line)
    by = {}
    for r in table:
        assert len(r[0]) == 1, r
        assert r[0] not in by, f"listed twice: {r[0]!r} {ord(r[0]):04X}"
        by[r[0]] = r
    canonical = {c: (ud.normalize("NFD", r[4]) if r[4] else c) for c, r in by.items()}
    ok = VOCAB - CONTROL

    def fold(c, depth=0):
        assert depth < 6, c
        e = by[c][5] if c in by else ""
        if e == DROP:
            return ""
        if e:
            return "".join(x if x in ok else fold(x, depth + 1) for x in ud.normalize("NFD", e))
        if canonical.get(c, c) != c and c not in ok:
            return "".join(x if x in ok else fold(x, depth + 1) for x in canonical[c])
        if c in ok:
            return c
        if ord(c) in decomp:
            return fold(decomp[ord(c)], depth + 1)
        raise SystemExit(f"no espeak form for {c!r} U+{ord(c):04X}")

    nxt = max(ids.values(), default=FIRST_ID - 1) + 1
    lines = []
    for c, r in by.items():
        if c not in ids:
            ids[c] = nxt
            nxt += 1
        for x in canonical[c]:
            assert x in by or c == "ç", f"canonical form of {c!r} uses {x!r} U+{ord(x):04X}, which has no row"
            assert canonical[x] == x or c == "ç", f"canonical form of {c!r} is not canonical: {x!r}"
        f = fold(c)
        lines.append((ids[c], "\t".join((str(ids[c]), c, f"U+{ord(c):04X}", names[ord(c)], r[1], r[2], r[3], canonical[c], "y" if c in ok else "n", f, r[6]))))
    gone = [l for l in old if chr(int(l.split("\t")[2][2:], 16)) not in by]
    assert not gone, f"symbols may not be removed (ids are stable): {gone}"
    text = "id\tsymbol\tcodepoint\tname\ttype\tdescription\tstatus\tcanonical\tin_espeak_vocab\tespeak\tnote\n" + "".join(l + "\n" for _, l in sorted(lines))
    if a.check:
        with open(OUT, encoding="utf8") as f:
            if f.read() != text:
                sys.exit("data/ipa/symbols.tsv is out of date: run tools/ipa_symbols.py")
        return
    with open(OUT, "w", encoding="utf8", newline="\n") as f:
        f.write(text)
    print(f"{len(lines)} symbols, {sum(canonical[c] == c for c in by)} canonical, {len(text.encode())} bytes")


if __name__ == "__main__":
    main()
