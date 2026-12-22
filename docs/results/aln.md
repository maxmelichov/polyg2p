# Gheg Albanian (`aln`)

Rules in `data/rules/aln.rules`: the Albanian alphabet, circumflex or tilde for nasal vowels, `q gj` tʃ dʒ as in Kosovo, final ë silent. Stress on the last syllable of the
stem: not on inflected endings (`-et -it -in -at -es -em -a -e -i -u`), not on ë; `-ni -itet -ushtet -logji` are stressed (a short form of the rules in `src/sq.rs`). Numbers are
the standard ones with `nji` and `nândë`, in the compounds too (`njizet`, `nândëqind`).

**Score.** Not measured: no word list.

Sources: Wikipedia "Gheg Albanian", "Albanian language", "Albanian alphabet"; lexilogos.com, Albanian keyboard (circumflex).

## Known gaps

* Vowel length is not written and not given. Nasal vowels are given only when the circumflex is written; most texts leave it out.
* Stress: an ending and a stem that look alike are not told apart beyond a few words (`planet`, `legen`, `pasi` come out wrong); participles in -u (`me punu`) are read like nouns in -u.
* Shkodër has palatal stops for q gj.
