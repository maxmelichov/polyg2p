"""Khumi: the orthography does not write the tones, so they are left out of the comparison."""
import re


def collapse(s):
    return re.sub("[˥˦˧˨˩]", "", s)
