"""The Afar gold writes a long consonant with a length mark or as a double letter, by editor."""
import re


def collapse(s):
    return re.sub(r"([bdɖtkɡfshħʕmnlrɾwjzʃ])\1", r"\1ː", s)
