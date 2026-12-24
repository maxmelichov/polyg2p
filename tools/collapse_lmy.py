"""Folds for Lamboya. The word list writes a double consonant as a long one (bannu banːu); Verdizade (2019), the source of the rules, has a single consonant
after a short vowel there (tallu ˈtalu) and calls the double letter a sign of the short vowel. The list also marks the preglottalization of some implosives
between vowels (laˀɗːo), which Verdizade calls a coarticulation of careful speech. Vowel length is not folded."""
import re


def collapse(s):
    return re.sub(r"(?<=[^aeiou])ː", "", s.replace("ˀ", ""))
