# Gheg Albanian (`aln`)

Rules in `data/rules/aln.rules`: the Albanian alphabet, circumflex or tilde for nasal vowels, `q gj` tʃ dʒ as in Kosovo, final ë silent. Stress on the last syllable of the
stem: not on inflected endings (`-et -it -in -at -es -em -a -e -i -u`), not on ë; `-ni -itet -ushtet -logji` are stressed (a short form of the rules in `src/sq.rs`). Numbers are
the standard ones with `nji` and `nândë`, in the compounds too (`njizet`, `nândëqind`).

**Score.** Not measured: no word list.

Sources: Wikipedia "Gheg Albanian", "Albanian language", "Albanian alphabet"; lexilogos.com, Albanian keyboard (circumflex); F. Ollomani, "E folmja e Lumës, pasuri e gegërishtes verilindore" (long vowels); A. Osmani, thesis on Gheg writers, University of Shkodër (the acute).

The vowel before a silent final ë is long (`rrugë` rˈuːɡ), as Albanian Wikipedia "Gegërishtja" says.

## Known gaps

* Long vowels are given at the end of a word under stress, before a final `ë` that is lost, and where the acute is written (`puntorí`). The others are not written and not given; names such as `Ali`, `Avni` have a short final i but are read long. Nasal vowels are given only when the circumflex is written; most texts leave it out.
* Stress: an ending and a stem that look alike are not told apart beyond a few words (`planet`, `legen`, `pasi` come out wrong); participles in -u (`me punu`) are read like nouns in -u.
* Shkodër has palatal stops for q gj.
