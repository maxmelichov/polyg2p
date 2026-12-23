# Isan, Northeastern Thai (`tts`)

Rules in `data/rules/tts.rules`: Thai letters in the Isan Spelling Standard of 2024, a proposal of SCB 10X and Khon Kaen University. Six tones (˨˦ ˨˩ ˧˥˨ ˦ ˨ ˧˩) from the class of
the letter, the tone mark and the kind of syllable; no r and no clusters with r or l; `ญ` ɲ, `ช ซ` s. Syllables are found from the letters alone, also in text without spaces.

**Score.** Reference: the Isan Phonetic Dictionary of the same project (Apache 2.0, evaluation only). Words with sha256 % 5 = 0 were kept apart. Development part, 3126 words in Thai
letters: **73.8%** right with the tones, 84.8% without them; the 2099 words of one syllable: 82.1%. A variant given by the dictionary counts as right. No fold.

The tones of stopped syllables with a tone mark (`เค้ก` ˦, `จ้ะ` ˧˩, `ค่ะ` ˧˥˨) follow the table of Khon Kaen Isan in Thai, thep.blogspot.com/2019/05/esaan-tones.html: six words of the development part
more, none fewer, not in the figures above. The dictionary has ˨ in `ค่ะ น่ะ ล่ะ`.

Sources: Isan Spelling Standard; Isan Phonetic Transcription Guidelines; Wikipedia "Isan language" (numbers, letters of the finals).

## Known gaps

* Learned words of several syllables need a dictionary (`สนทนา`, `อดิเรก`, `กรมธรรม์`, `เกษตร`), and a run without spaces can be cut in the wrong place (`ไปยก` loses its second syllable).
* The dictionary gives many low-class words with ` ่` the tone ˧˩ (`เพื่อน`); the standard says ˦, which is written here. A written ` ๊` is ˦˥ as in the guidelines (`โต๊ะ`); the dictionary has ˦ in most stopped syllables (`กิ๊ก`).
  `ย` is ɲ in some words, `ญ` is j in Thai loans (`ญาติ`, `ญี่ปุ่น`; ɲ here), and vowels that the spelling writes long are short in some.
* `ๆ` is dropped instead of saying the word twice. There is no word for the decimal point: 3.5 is read "three five". Older and private texts follow other spellings.
