"""Does an installed wheel work? Run with its Python from anywhere: no packages needed."""
from polyg2p import Phonemizer, ipa_to_raw_espeak, unknown_symbols

g2p = Phonemizer()
WANT = {
    "en": ("I have read the record, and I will record it again.", "aɪ hæv ɹˈɛd ðə ɹˈɛkɚd, ænd aɪ wɪl ɹᵻkˈɔːɹd ɪt ɐɡˈɛn."),
    "de": ("Die Bundesregierung hat am 3. Oktober entschieden.", "diː bˈʊndəsreːɡˌiːrʊŋ hat am dɾˈɪtən ɔktˈoːbɜ ɛnʧˈiːdən."),
    "ru": ("Всё хорошо, дверь закрыта.", "fsʲˈɵ xərɐʂˈo, dvʲerʲ zɐkrˈɨtə."),
}
for lang, (text, want) in WANT.items():
    got = g2p(text, lang)
    assert got == want, (lang, got, want)
    assert not unknown_symbols(got), got
assert g2p.phonemize_batch(["Hola.", "Hola."], "es") == ["ˈola."] * 2
for lang, text in {"zh": "你好", "ar": "مرحبا بالعالم", "fa": "سلام دنیا", "hi": "नमस्ते", "th": "สวัสดี", "tt": "Сәлам"}.items():
    assert g2p(text, lang).strip(), lang
assert ipa_to_raw_espeak("ʧˈɑːɹlz") == "tʃˈɑːɹlz"
assert ipa_to_raw_espeak("t̺ʃˈɨ") == "tʃˈɨ"
print("ok")
