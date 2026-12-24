# Mapudungun (`arn`)

Alfabeto Mapuche Unificado (ü ɨ, ng ŋ, g ɣ, d θ, tr ʈʂ). Raguileo and Azümchefe letters are read in words that show them (z v x q c; g is then ŋ); a word of those alphabets with only g is read with ɣ. Stress by syllable weight.

Indicative only: 17 public words. Notation (`tools/collapse_arn.py`): exact vowel quality, ʐ/ɻ, ð/θ.

Numbers to 999,999,999 (decimal; mijon is a loan).

The stress rule is the same in F. Zúñiga, *Mapudungun. El habla mapuche* (2006, in Spanish).

Sources: Wikipedia (Mapudungun, vowels after Sadowsky et al. 2013), Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), Wiktionary (mijon); the zero is the Spanish word.

## Scores

Gold: arn_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 15 | polyg2p | 60.0% / 13.4% | 86.7% / 3.0% |
| test | 2 | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
