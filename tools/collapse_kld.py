"""Folds for Gamilaraay (reference: WikiPron, English Wiktionary). Spelling writes one letter for each of these and the reference two or three signs, by
word: w as v or w (the language has no v), dh as d̪ or d and nh as n̪ or n (nothing marks the two groups: dhaadhaa d̪, dhiil d), dj as d͡ʒ, d͡z
or ɟ, r as ɻ or ɽ; n before ɡ for the ŋ of ngg. Not folded: r against ɻ, ng as nɡ, ny as nj, the length of vowels."""
import re


def collapse(s):
    s = s.replace('͡', '').replace('̪', '').replace('v', 'w').replace('ɽ', 'ɻ').replace('ɡ̊', 'ɡ')
    s = re.sub('dʒ|dz|ʤ|ʣ', 'ɟ', s)
    return re.sub('ŋ(?=ɡ)', 'n', s)
