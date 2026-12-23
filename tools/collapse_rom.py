"""Folds for Romani against the Wiktionary list: some transcribers write the one r of the first series as ɾ, others as r (rat has both kinds of entry), and the
hook vowels ǎ ě ǐ ǒ ǔ, "palatalisation" in the source, as ʲ or as j before the vowel."""


def collapse(s):
    return s.replace("ɾ", "r").replace("ʲ", "j")
