"""The Tashelhit gold writes a long emphatic consonant as a doubled letter with two marks or with one length mark, and ɣ
for the sound that its descriptions call uvular (ʁ)."""
import re


def collapse(s):
    s = s.replace("ɣ", "ʁ")
    return re.sub(r"(.)ˤ\1ˤ", r"\1ˤː", s)
