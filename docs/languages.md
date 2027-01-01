# Languages read by rule files

1646 languages and scripts are plain-text rule files in `data/rules/` ([format](rule-files.md)). The languages with their own Rust module are on [their own page](built-in-languages.md).

The score is word accuracy on a fifth of the words of a list, chosen by a hash, which was kept apart while the rules were written and scored once. The list is that of Wiktionary, mostly through WikiPron, or another published word list. Differences that are only notation do not count. All words count the same. No number means that the list was too small to keep words apart. How espeak-ng does is in [a table of its own](#against-espeak-ng).

² Scored more than once (the same words again after a change, or another word list): the first score on the latest list.

## Measured (187)

At least 50 test words.

| Language | Code | Test words | polyg2p | Phone errors |
|---|---|---|---|---|
| Abkhaz | `ab` | 208 | 84.6% | 3.3% |
| Adyghe | `ady` | 1021 | 79.6% | 4.4% |
| Afar | `aa` | 334 | 99.1% ² | 0.3% |
| Ancient Greek (Attic) | `grc` | 11252 | 99.3% | 0.3% |
| Aragonese | `an` | 179 | 99.4% | 0.1% |
| Assamese | `as` | 576 | 92.4% | 2.4% |
| Assyrian Neo-Aramaic | `aii` | 1129 | 72.9% | 6.0% |
| Asturian | `ast` | 822 | 99.1% | 0.1% |
| Balinese | `ban` | 61 | 93.4% | 1.7% |
| Bashkir | `ba` | 428 | 88.6% | 2.9% |
| Basque | `eu` | 2334 | 98.6% | 0.2% |
| Bats | `bbl` | 92 | 92.4% | 2.2% |
| Bavarian | `bar` | 284 | 70.8% | 8.3% |
| Brunei Malay | `kxd` | 56 | 94.6% | 1.0% |
| Byzantine Greek (10th century) | `grc-byz` | 11568 | 98.8% | 0.3% |
| Cebuano | `ceb` | 787 | 87.0% | 2.9% |
| Central Atlas Tamazight | `tzm` | 126 | 98.4% ² | 0.4% |
| Central Bikol | `bcl` | 931 | 96.0% | 0.7% |
| Chavacano | `cbk` | 110 | 78.2% | 5.0% |
| Chichewa | `ny` | 295 | 98.0% | 0.3% |
| Chickasaw | `cic` | 69 | 92.8% | 1.8% |
| Classical Nahuatl | `nci` | 453 | 91.2% | 1.7% |
| Cornish | `cor` | 211 | 69.7% | 6.7% |
| Dhivehi | `dv` | 328 | 97.6% | 1.0% |
| Dungan | `dng` | 52 | 90.4% | 2.2% |
| Eastern Lawa | `lwl` | 50 | 90.0% | 3.2% |
| Ecclesiastical Latin | `la-eccl` | 8289 | 97.8% | 0.3% |
| Egyptian | `egy` | 420 | 92.6% | 2.0% |
| Emilian | `egl` | 502 | 95.6% | 1.1% |
| Erzya | `myv` | 61 | 80.3% | 4.3% |
| Etruscan | `ett` | 50 | 84.0% | 3.9% |
| Fala | `fax` | 128 | 99.2% | 0.1% |
| Gagauz | `gag` | 97 | 93.8% | 1.2% |
| Galician | `gl` | 2148 | 85.9% | 2.3% |
| Gamilaraay | `kld` | 108 | 88.0% | 3.3% |
| Ge'ez | `gez` | 94 | 94.7% | 1.3% |
| Gothic | `got` | 360 | 91.1% | 1.4% |
| Guarani | `gn` | 93 | 80.6% | 5.8% |
| Gun | `guw` | 124 | 83.1% | 3.3% |
| Hadza | `hts` | 58 | 93.1% | 2.0% |
| Haitian Creole | `ht` | 329 | 97.3% | 0.6% |
| Hamer | `amf` | 123 | 99.2% | 0.1% |
| Hawaiian | `haw` | 411 | 99.5% | 0.1% |
| Hiligaynon | `hil` | 88 | 100.0% | 0.0% |
| Hunsrik | `hrx` | 371 | 73.9% | 6.7% |
| Iban | `iba` | 122 | 84.4% | 3.8% |
| Icelandic | `is` | 8767 | 88.3% ² | 1.6% |
| Ido | `io` | 1365 | 99.6% | 0.1% |
| Ilocano | `ilo` | 175 | 86.3% | 2.9% |
| Ingrian | `izh` | 1566 | 95.7% | 1.0% |
| Interlingua | `ia` | 86 | 95.3% | 1.1% |
| Jamaican Creole | `jam` | 75 | 70.7% | 12.3% |
| Javanese | `jv` | 988 | 84.4% | 3.3% |
| Javanese (Aksara Jawa) | `jv-java` | 258 | 88.4% | 2.9% |
| Jejueo | `jje` | 215 | 95.3% | 0.9% |
| Kabardian | `kbd` | 176 | 84.7% | 3.9% |
| Kabyle | `kab` | 58 | 87.9% ² | 2.4% |
| Kalaallisut | `kl` | 271 | 98.5% | 0.2% |
| Kalmyk | `xal` | 56 | 85.7% | 3.6% |
| Kapampangan | `pam` | 184 | 97.8% | 0.9% |
| Karelian | `krl` | 120 | 94.2% | 1.5% |
| Kashmiri | `ks` | 146 | 93.8% | 2.0% |
| Kashubian | `csb` | 535 | 99.6% | 0.1% |
| Khalaj | `klj` | 182 | 75.3% | 5.6% |
| Khiamniungan Naga | `kix` | 835 | 85.9% | 2.7% |
| Kikuyu | `ki` | 242 | 96.7% | 0.5% |
| Kildin Sámi | `sjd` | 149 | 87.2% | 3.4% |
| Klingon | `tlh` | 51 | 97.6% | 0.6% |
| Koine Greek (1st century) | `grc-koine` | 11492 | 99.6% | 0.1% |
| Koine Greek (4th century) | `grc-koine4` | 11554 | 98.9% | 0.3% |
| Komi-Permyak | `koi` | 60 | 93.3% | 2.6% |
| Komi-Zyrian | `kv` | 187 | 95.2% | 2.5% |
| Konkani | `kok` | 164 | 82.3% | 4.3% |
| Kurdish (Kurmanji) | `ku` | 428 | 96.5% | 0.7% |
| Kurdish (Sorani) | `ckb` | 1646 | 94.4% ² | 0.8% |
| Kyrgyz | `ky` | 162 | 94.4% | 1.4% |
| Latgalian | `ltg` | 87 | 88.5% | 2.8% |
| Laz | `lzz` | 58 | 94.8% | 1.2% |
| Ligurian | `lij` | 149 | 87.9% | 2.7% |
| Limburgish | `li` | 187 | 66.3% | 8.4% |
| Livonian | `liv` | 522 | 85.2% | 3.1% |
| Livvi | `olo` | 65 | 83.1% | 2.9% |
| Lojban | `jbo` | 314 | 99.4% | 0.2% |
| Louisiana Creole | `lou` | 52 | 92.3% | 3.1% |
| Lower Sorbian | `dsb` | 368 | 96.7% | 0.7% |
| Lü | `khb` | 115 | 96.5% | 0.8% |
| Makassarese | `mak` | 152 | 99.3% | 0.1% |
| Maltese | `mt` | 3179 | 91.3% | 1.6% |
| Manchu | `mnc` | 267 | 98.9% | 0.4% |
| Manx | `glv` | 145 | 56.6% | 15.8% |
| Marshallese | `mah` | 190 | 78.4% | 5.6% |
| Meadow Mari | `mhr` | 150 | 92.0% | 1.4% |
| Meitei | `mni` | 74 | 91.9% | 2.2% |
| Middle English | `enm` | 1230 | 58.9% | 9.2% |
| Middle High German | `gmh` | 372 | 82.0% | 3.7% |
| Middle Irish | `mga` | 51 | 72.5% | 6.8% |
| Middle Korean | `okm` | 102 | 96.1% | 2.7% |
| Middle Welsh | `wlm` | 84 | 84.5% | 4.0% |
| Moksha | `mdf` | 65 | 78.5% | 5.2% |
| Mon | `mnw` | 152 | 54.6% | 22.6% |
| Murui Huitoto | `huu` | 83 | 97.6% | 0.7% |
| Māori | `mi` | 194 | 100.0% | 0.0% |
| Namuyi | `nmy` | 71 | 83.1% | 4.2% |
| Navajo | `nv` | 199 | 90.5% | 2.0% |
| Newar | `new` | 88 | 96.6% | 1.2% |
| Nivkh | `niv` | 134 | 100.0% | 0.0% |
| Northern Mansi | `mns` | 177 | 88.7% | 2.6% |
| Northern Sotho | `nso` | 3001 | 98.9% | 0.1% |
| Northern Sámi | `se` | 866 | 87.0% | 2.3% |
| Norwegian Nynorsk | `nn` | 755 | 62.9% | 10.5% |
| Nupe | `nup` | 77 | 93.5% | 1.1% |
| Occitan | `oc` | 192 | 81.2% | 4.1% |
| Odia | `or` | 418 | 98.6% | 0.5% |
| Old East Slavic | `orv` | 126 | 95.2% | 0.8% |
| Old English | `ang` | 5841 | 75.0% | 4.0% |
| Old High German | `goh` | 50 | 76.0% | 6.9% |
| Old Irish | `sga` | 709 | 73.8% | 6.6% |
| Old Javanese | `kaw` | 194 | 94.3% | 1.6% |
| Old Norse | `non` | 64 | 84.4% | 3.2% |
| Old Polish | `zlw-opl` | 608 | 97.5% | 0.5% |
| Old Saxon | `osx` | 55 | 69.1% | 6.8% |
| Old Spanish | `osp` | 145 | 91.0% | 1.7% |
| Old Tupi | `tpw` | 169 | 92.3% | 1.8% |
| Palula | `phl` | 402 | 90.8% | 2.5% |
| Pannonian Rusyn | `rsk` | 1296 | 99.0% | 0.2% |
| Pennsylvania German | `pdc` | 77 | 75.3% | 4.8% |
| Persian | `fa` | 1801 | 70.0% | 6.6% |
| Pichi | `fpe` | 55 | 100.0% | 0.0% |
| Piedmontese | `pms` | 169 | 94.7% | 1.0% |
| Proto-Germanic | `gem-pro` | 909 | 93.1% | 1.3% |
| Proto-Malayo-Polynesian | `poz-pro` | 51 | 96.1% | 1.6% |
| Quenya | `qya` | 409 | 99.0% | 0.3% |
| Sakizaya | `szy` | 124 | 98.4% | 0.3% |
| Salar | `slr` | 198 | 72.7% | 8.5% |
| Sanskrit | `sa` | 1977 | 99.7% | 0.1% |
| Santali | `sat` | 88 | 92.0% | 2.6% |
| Saraiki | `skr` | 61 | 47.5% | 12.6% |
| Sardinian | `sc` | 152 | 96.1% | 0.7% |
| Sassarese | `sdc` | 61 | 90.2% | 1.9% |
| Saterland Frisian | `stq` | 153 | 88.9% | 2.4% |
| Scots | `sco` | 192 | 60.4% | 13.8% |
| Senhaja de Srair | `sjs` | 171 | 97.1% | 0.5% |
| Shan | `shn` | 524 | 97.3% | 1.3% |
| Sicilian | `scn` | 299 | 88.0% | 2.4% |
| Sidaama | `sid` | 63 | 95.2% ² | 0.9% |
| Silesian | `szl` | 503 | 98.4% | 0.3% |
| Sindhi | `snd` | 112 | 63.4% | 13.0% |
| Southern Ndebele | `nr` | 3057 | 98.1% | 0.2% |
| Southern Sotho | `st` | 2987 | 99.2% | 0.1% |
| Southern Yukaghir | `yux` | 53 | 90.6% | 1.8% |
| Sranan Tongo | `srn` | 131 | 87.8% | 3.8% |
| Standard Moroccan Amazigh | `zgh` | 126 | 99.2% | 0.2% |
| Sundanese | `su` | 675 | 81.5% | 4.9% |
| Swati | `ss` | 2947 | 98.0% | 0.4% |
| Swiss German | `gsw` | 94 | 72.3% | 6.8% |
| Sylheti | `syl` | 72 | 84.7% | 5.4% |
| Tajik | `tg` | 656 | 98.2% | 0.4% |
| Tarifit | `rif` | 351 | 80.1% ² | 6.8% |
| Tashelhit | `shi` | 100 | 95.0% ² | 1.2% |
| Ternate | `tft` | 229 | 99.6% | 0.1% |
| Tetelcingo Nahuatl | `nhg` | 65 | 96.9% | 0.4% |
| Tooro | `ttj` | 104 | 96.2% | 0.6% |
| Tsonga | `ts` | 3056 | 98.3% | 0.3% |
| Tswana | `tn` | 3027 | 98.8% | 0.2% |
| Tundra Nenets | `yrk` | 72 | 93.1% | 1.3% |
| Turkmen | `tk` | 108 | 65.7% | 7.9% |
| Tuvan | `tyv` | 111 | 87.4% | 3.2% |
| Ubykh | `uby` | 257 | 91.8% | 2.5% |
| Udmurt | `udm` | 246 | 100.0% | 0.0% |
| Upper Sorbian | `hsb` | 223 | 97.3% | 0.7% |
| Urak Lawoi' | `urk` | 135 | 99.3% | 0.2% |
| Urdu | `ur` | 1256 | 69.5% | 8.0% |
| Uyghur | `ug` | 508 | 99.0% | 0.2% |
| Venda | `ve` | 3057 | 99.6% | 0.1% |
| Volapük | `vo` | 93 | 97.8% | 0.4% |
| Votic | `vot` | 555 | 94.8% | 1.1% |
| Walloon | `wa` | 474 | 82.1% | 4.0% |
| Waray | `war` | 69 | 95.7% | 1.0% |
| Welsh | `cy` | 2849 | 90.5% | 2.0% |
| Welsh (South) | `cy-south` | 2842 | 88.0% | 2.5% |
| West Frisian | `fy` | 207 | 74.4% | 7.0% |
| West Makian | `mqs` | 142 | 97.9% | 0.7% |
| White Hmong | `mww` | 106 | 99.1% | 0.2% |
| Yakut | `sah` | 53 | 75.5% | 5.8% |
| Ye'kwana | `mch` | 335 | 97.9% | 0.3% |
| Yoruba | `yo` | 897 | 96.4% | 0.7% |
| Zhuang | `za` | 339 | 90.9% | 3.4% |

## Indicative (235)

Fewer than 50 test words, or a reference that mixes dialects, was itself made from the spelling (NorthEuraLex) or is not independent of the rules. Treat the number as a hint.

| Language | Code | Test words | polyg2p | Phone errors |
|---|---|---|---|---|
| Abaza | `abq` | 10 | 30.0% | 16.1% |
| Acehnese | `ace` | 44 | 93.2% | 2.4% |
| Akan | `ak` | 4 | 50.0% | 12.5% |
| Akkadian | `akk` | 133 | 100.0% | 0.0% |
| Aleut | `ale` | 16 | 93.8% | 1.3% |
| Alutor | `alr` | 21 | 100.0% | 0.0% |
| Amis | `ami` | 2 | 100.0% | 0.0% |
| Angika | `anp` |  |  |  |
| Aramaic (Jewish, pointed) | `arc` | 79 | 60.8% ² | 9.7% |
| Aromanian | `rup` | 35 | 91.4% | 2.5% |
| Arpitan | `frp` | 45 | 80.0% | 5.8% |
| Atayal | `tay` | 15 | 80.0% | 6.3% |
| Atong | `aot` | 39 | 97.4% | 0.5% |
| Avar | `av` | 16 | 81.2% | 3.1% |
| Avestan | `ae` | 21 | 81.0% | 11.8% |
| Awadhi | `awa` |  |  |  |
| Ayacucho Quechua | `quy` | 11 | 72.7% | 5.7% |
| Aymara | `ay` | 43 | 100.0% | 0.0% |
| Azerbaijani (Cyrillic) | `az-cyrl` | 77 | 94.8% | 0.9% |
| Bactrian | `xbc` | 29 | 72.4% | 6.2% |
| Bahnar | `bdq` | 26 | 84.6% | 4.0% |
| Bambara | `bm` | 22 | 81.8% | 7.1% |
| Banjarese | `bjn` | 4 | 75.0% | 5.3% |
| Barngarla | `bjb` | 26 | 96.2% | 0.7% |
| Bhojpuri | `bho` | 45 | 91.1% | 1.8% |
| Blin | `byn` | 12 | 83.3% | 3.6% |
| Bodo | `brx` |  |  |  |
| Bouyei | `pcc` | 27 | 100.0% | 0.0% |
| Breton | `br` | 173 | 70.5% | 6.5% |
| Buginese | `bug` | 4 | 75.0% | 2.9% |
| Buryat | `bua` | 44 | 70.5% | 8.0% |
| Cape Verdean Creole | `kea` | 4 | 75.0% | 3.3% |
| Carrier | `crx` | 37 | 100.0% | 0.0% |
| Central Nahuatl | `nhn` | 39 | 79.5% | 4.8% |
| Cha'palaa | `cbi` | 47 | 93.6% | 1.4% |
| Chamorro | `ch` | 5 | 80.0% | 7.1% |
| Chechen | `ce` | 99 | 79.8% | 5.3% |
| Cherokee | `chr` | 33 | 78.8% | 7.5% |
| Chibcha | `chb` | 19 | 89.5% | 2.9% |
| Choctaw | `cho` | 30 | 80.0% | 5.7% |
| Chukchi | `ckt` | 7 | 57.1% | 12.8% |
| Chuvash | `cv` | 39 | 71.8% | 7.0% |
| Classical Armenian | `xcl` | 35 | 91.4% | 2.4% |
| Classical Mongolian | `cmg` |  |  |  |
| Classical Syriac | `syc` | 12 | 66.7% | 12.5% |
| Cook Islands Māori | `rar` | 60 | 98.3% | 0.7% |
| Coptic (Bohairic, church) | `cop` | 18 | 83.3% | 6.0% |
| Corsican | `co` | 110 | 71.8% | 6.2% |
| Crimean Tatar | `crh` | 4 | 75.0% | 10.0% |
| Crimean Tatar (Cyrillic) | `crh-cyrl` |  |  |  |
| Dakota | `dak` | 14 | 92.9% | 1.4% |
| Dalmatian (Vegliote) | `dlm` | 30 | 80.0% | 3.9% |
| Dargwa | `dar` | 2 | 100.0% | 0.0% |
| Dongxiang | `sce` | 27 | 100.0% | 0.0% |
| Drung | `duu` |  |  |  |
| Dzongkha | `dz` | 45 | 68.9% | 9.5% |
| Edo | `bin` | 8 | 75.0% | 8.9% |
| Evenki | `evn` | 25 | 96.0% | 0.7% |
| Ewe | `ee` | 41 | 95.1% | 0.8% |
| Farefare | `gur` | 17 | 94.1% | 3.2% |
| Faroese | `fo` | 637 | 64.5% | 9.3% |
| Fijian | `fj` | 10 | 100.0% | 0.0% |
| Friulian | `fur` | 34 | 97.1% | 0.7% |
| Fula | `ff` | 16 | 75.0% | 12.3% |
| Gandhari | `pgd` |  |  |  |
| Garifuna | `cab` | 10 | 100.0% | 0.0% |
| Gawri | `gwc` | 35 | 57.1% | 13.0% |
| Gilbertese | `gil` | 4 | 50.0% | 20.0% |
| Haida | `hai` | 3 | 100.0% | 0.0% |
| Hill Mari | `mrj` | 30 | 100.0% | 0.0% |
| Hopi | `hop` | 2 | 50.0% | 22.2% |
| Igbo | `ig` | 14 | 85.7% | 6.0% |
| Inari Sámi | `smn` | 217 | 99.5% | 0.1% |
| Ingush | `inh` | 62 | 82.3% | 6.2% |
| Inuktitut | `iu` |  |  |  |
| Irish | `ga` | 1917 | 66.8% | 11.2% |
| Isthmus Nahuatl (Mecayapan) | `nhx` | 30 | 100.0% | 0.0% |
| Isthmus Zapotec | `zai` | 4 | 50.0% | 9.5% |
| Jingpho | `kac` | 45 | 97.8% | 0.6% |
| Juba Arabic | `pga` | 14 | 100.0% | 0.0% |
| Juǀʼhoan | `ktz` | 28 | 92.9% | 12.2% |
| Jèrriais | `nrf` | 24 | 25.0% | 25.5% |
| K'iche' | `quc` | 18 | 94.4% | 0.9% |
| Kaingang | `kgp` | 25 | 88.0% | 8.1% |
| Kali'na | `car` | 41 | 82.9% | 3.6% |
| Karachay-Balkar | `krc` | 9 | 100.0% | 0.0% |
| Karakalpak | `kaa` | 3 | 66.7% | 12.5% |
| Karakalpak (Cyrillic) | `kaa-cyrl` |  |  |  |
| Kayah | `kyu` | 27 | 66.7% | 11.8% |
| Kazakh (Arabic) | `kk-arab` | 308 | 51.9% | 14.6% |
| Kazakh (Latin) | `kk-latn` | 322 | 58.4% | 11.2% |
| Khakas | `kjh` | 6 | 100.0% | 0.0% |
| Khumi | `cnk` | 66 | 95.5% | 0.9% |
| Koryak | `kpy` | 12 | 58.3% | 8.0% |
| Krio | `kri` | 5 | 100.0% | 0.0% |
| Kumyk | `kum` | 27 | 88.9% | 7.8% |
| Kurtöp | `xkz` | 72 | 97.2% | 0.5% |
| Kurukh | `kru` | 37 | 91.9% | 1.8% |
| Kwak'wala | `kwk` | 26 | 100.0% | 0.0% |
| Kyrgyz (Arabic) | `ky-arab` | 147 | 93.9% | 1.5% |
| Lacid | `lsi` | 16 | 81.2% | 5.9% |
| Ladino | `lad` | 31 | 93.5% | 1.1% |
| Lak | `lbe` | 4 | 100.0% | 0.0% |
| Lakota | `lkt` | 17 | 100.0% | 0.0% |
| Lamboya | `lmy` | 31 | 87.1% | 2.6% |
| Lepcha | `lep` | 42 | 92.9% | 2.3% |
| Lezgian | `lez` | 1 | 0.0% | 50.0% |
| Limbu | `lif` | 21 | 100.0% | 0.0% |
| Lingala | `ln` | 3 | 100.0% | 0.0% |
| Lingua Franca Nova | `lfn` | 20 | 100.0% | 0.0% |
| Lisu | `lis` | 10 | 100.0% | 0.0% |
| Lombard | `lmo` | 46 | 67.4% | 9.9% |
| Low German | `nds` | 45 | 62.2% | 9.8% |
| Luganda | `lg` | 19 | 84.2% | 2.2% |
| Lule Sámi | `smj` | 235 | 100.0% | 0.0% |
| Lushootseed | `lut` | 30 | 86.7% | 4.2% |
| Madurese | `mad` |  |  |  |
| Magahi | `mag` | 32 | 68.8% | 9.4% |
| Maguindanaon | `mdh` | 36 | 94.4% | 1.4% |
| Maithili | `mai` | 43 | 58.1% ² | 14.2% |
| Malagasy | `mg` | 36 | 88.9% | 4.0% |
| Malay (Arabic) | `ms-arab` |  |  |  |
| Maliseet-Passamaquoddy | `pqm` | 24 | 100.0% | 0.0% |
| Mapudungun | `arn` | 2 | 100.0% | 0.0% |
| Mauritian Creole | `mfe` | 57 | 78.9% ² | 7.0% |
| Mi'kmaq | `mic` | 35 | 85.7% | 2.1% |
| Middle Dutch | `dum` | 38 | 94.7% | 1.1% |
| Middle Low German | `gml` | 26 | 76.9% | 4.8% |
| Middle Persian | `pal` | 28 | 100.0% | 0.0% |
| Minangkabau | `min` | 10 | 70.0% | 5.3% |
| Mingrelian | `xmf` | 8 | 100.0% | 0.0% |
| Miskito | `miq` |  |  |  |
| Mohawk | `moh` | 6 | 83.3% | 4.3% |
| Mooré | `mos` | 14 | 100.0% | 0.0% |
| Muong | `mtq` | 42 | 95.2% | 2.0% |
| Muscogee | `mus` | 36 | 91.7% | 1.4% |
| Mycenaean Greek | `gmy` | 18 | 83.3% | 12.5% |
| Nanai | `gld` | 21 | 71.4% | 7.8% |
| Nasa Yuwe | `pbb` | 39 | 100.0% | 0.0% |
| Nawat (Pipil) | `ppl` | 34 | 85.3% | 3.4% |
| Neapolitan | `nap` | 108 | 67.6% | 8.4% |
| Nheengatu | `yrl` | 36 | 88.9% | 3.3% |
| Nias | `nia` | 9 | 88.9% | 2.9% |
| Niuean | `niu` | 1 | 100.0% | 0.0% |
| Nogai | `nog` | 21 | 100.0% | 0.0% |
| North Frisian | `frr` | 18 | 94.4% | 2.7% |
| North Frisian (Mooring) | `frr-mooring` | 19 | 100.0% | 0.0% |
| North Frisian (Sylt) | `frr-sylt` | 28 | 85.7% | 3.5% |
| Northern Tiwa | `twf` | 25 | 84.0% | 2.0% |
| Nuosu | `ii` | 26 | 84.6% | 7.3% |
| Nyah Kur | `cbn` | 29 | 96.6% | 1.0% |
| Nǀuu | `ngh` | 58 | 82.8% | 5.5% |
| Ojibwe | `oj` | 32 | 75.0% | 6.2% |
| Old Church Slavonic | `cu` | 32 | 78.1% | 4.1% |
| Old French | `fro` | 129 | 68.2% | 7.9% |
| Old Frisian | `ofs` | 43 | 51.2% | 14.7% |
| Old Persian | `peo` | 12 | 100.0% | 0.0% |
| Oneida | `one` | 24 | 79.2% | 3.0% |
| Osage | `osa` | 20 | 100.0% | 0.0% |
| Ossetian | `os` | 16 | 93.8% | 3.4% |
| Paiwan | `pwn` | 4 | 100.0% | 0.0% |
| Palauan | `pau` | 15 | 46.7% | 12.9% |
| Pangasinan | `pag` | 41 | 78.0% | 5.3% |
| Papiamento | `pap` |  |  |  |
| Pashto | `ps` |  |  |  |
| Pitjantjatjara | `pjt` | 26 | 100.0% | 0.0% |
| Plains Cree | `crk` | 31 | 100.0% | 0.0% |
| Pnar | `pbv` | 18 | 100.0% | 0.0% |
| Pohnpeian | `pon` | 44 | 84.1% | 4.5% |
| Polabian | `pox` | 73 | 89.0% | 2.4% |
| Proto-Austronesian | `map-pro` | 32 | 90.6% | 3.8% |
| Pwo Karen | `pwo` | 23 | 78.3% | 15.1% |
| Quechua | `qu` | 16 | 56.2% | 11.0% |
| Quileute | `qui` | 47 | 91.5% | 1.9% |
| Rajasthani | `raj` |  |  |  |
| Rapa Nui | `rap` | 27 | 100.0% | 0.0% |
| Romagnol | `rgn` | 102 | 82.4% | 4.1% |
| Romani | `rom` | 35 | 88.6% | 10.1% |
| Romansh | `rm` | 4 | 25.0% | 15.8% |
| Rusyn | `rue` | 20 | 85.0% | 4.1% |
| Rutul | `rut` |  |  |  |
| S'gaw Karen | `ksw` | 42 | 69.0% | 15.7% |
| Samoan | `sm` | 4 | 100.0% | 0.0% |
| Sango | `sg` | 16 | 87.5% | 1.9% |
| Scottish Gaelic | `gd` | 740 | 56.1% | 13.6% |
| Sindarin | `sjn` | 1 | 100.0% | 0.0% |
| Skolt Sámi | `sms` | 32 | 100.0% | 0.0% |
| Slavey | `xsl` | 26 | 92.3% | 2.8% |
| Sogdian | `sog` | 29 | 100.0% | 0.0% |
| Somali | `so` | 36 | 94.4% | 1.7% |
| South Sámi | `sma` | 208 | 94.2% | 1.2% |
| Southern Altai | `alt` | 13 | 92.3% | 3.0% |
| Sumerian | `sux` | 32 | 100.0% | 0.0% |
| Svan | `sva` | 8 | 62.5% | 13.6% |
| Tabasaran | `tab` |  |  |  |
| Tahitian | `ty` | 3 | 66.7% | 7.1% |
| Tai Dam | `blt` | 44 | 100.0% | 0.0% |
| Talysh | `tly` | 6 | 83.3% | 3.8% |
| Tatar | `tt` | 11 | 27.3% | 14.7% |
| Tatar (Latin script) | `tt-latn` |  |  |  |
| Tedim Chin | `ctd` |  |  |  |
| Tetum | `tet` | 20 | 90.0% | 2.3% |
| Tewa | `tew` | 22 | 100.0% | 0.0% |
| Tibetan | `bo` | 260 | 35.4% | 21.2% |
| Tigre | `tig` | 7 | 71.4% | 10.0% |
| Tlingit | `tli` | 36 | 91.7% | 3.7% |
| Toba Batak | `bbc` | 3 | 33.3% | 18.8% |
| Tocharian A | `xto` | 26 | 96.2% | 0.9% |
| Tocharian B | `txb` | 25 | 88.0% | 2.0% |
| Tokelauan | `tkl` | 46 | 100.0% | 0.0% |
| Toki Pona | `tok` | 39 | 97.4% | 0.6% |
| Tongan | `to` | 37 | 100.0% | 0.0% |
| Tsez | `ddo` | 3 | 66.7% | 8.3% |
| Tsuut'ina | `srs` | 24 | 91.7% | 2.8% |
| Turoyo | `tru` | 29 | 82.8% ² | 23.5% |
| Tuvaluan | `tvl` | 2 | 100.0% | 0.0% |
| Udi | `udi` |  |  |  |
| Ulwa | `ulw` | 23 | 100.0% | 0.0% |
| Uneapa | `bbn` | 32 | 100.0% | 0.0% |
| Uyghur (Cyrillic) | `ug-cyrl` | 545 | 98.9% | 0.2% |
| Uyghur (Latin script) | `ug-latn` | 532 | 100.0% | 0.0% |
| Venetian | `vec` | 32 | 68.8% | 5.9% |
| Veps | `vep` | 179 | 98.3% | 0.6% |
| Waigali | `wbk` | 32 | 90.6% | 2.0% |
| Wauja | `wau` | 28 | 89.3% | 1.8% |
| Wayuu | `guc` | 53 | 98.1% | 0.3% |
| Western Apache | `apw` | 27 | 48.1% | 22.8% |
| Western Punjabi | `pnb` |  |  |  |
| Wiyot | `wiy` | 18 | 94.4% | 1.0% |
| Wolof | `wo` | 16 | 100.0% | 0.0% |
| Yamphu | `ybi` | 33 | 100.0% | 0.0% |
| Yucatec Maya | `yua` | 31 | 93.5% | 1.6% |
| Zazaki | `zza` | 44 | 86.4% | 4.6% |
| Zou | `zom` | 25 | 100.0% | 0.0% |
| Zuni | `zun` | 18 | 83.3% | 7.3% |

## Unmeasured (1224)

No usable transcriptions were found, or fewer than ten words. The rules follow published descriptions, and nobody has checked the output.

| Language | Code |
|---|---|
| 'Auhelawa | `kud` |
| A-Hmao | `hmd` |
| Abau | `aau` |
| Abellen Ayta | `abp` |
| Abidji | `abi` |
| Aborlan Tagbanwa | `tbw` |
| Acatepec Me'phaa | `tpx` |
| Achagua | `aca` |
| Achi | `acr` |
| Acholi | `ach` |
| Achuar-Shiwiar | `acu` |
| Aché | `guq` |
| Adangme | `ada` |
| Adioukrou | `adj` |
| Adnyamathanha | `adt` |
| Adzera | `adz` |
| Agarabi | `agd` |
| Aghem | `agq` |
| Aghul | `agx` |
| Agusan Manobo | `msm` |
| Agutaynen | `agn` |
| Ainu | `ain` |
| Aja | `ajg` |
| Ajyíninka Apurucayali | `cpc` |
| Akatek | `knj` |
| Akoose | `bss` |
| Alaba | `alw` |
| Alacatlatzala Mixtec | `mim` |
| Alekano | `gah` |
| Algonquin | `alq` |
| Alyawarr | `aly` |
| Amahuaca | `amc` |
| Amanab | `amn` |
| Amarakaeri | `amr` |
| Amarasi | `aaz` |
| Ambai | `amk` |
| Ambo-Pasco Quechua | `qva` |
| Ambonese Malay | `abs` |
| Ambulas | `abt` |
| Amele | `aey` |
| Aneme Wake | `aby` |
| Angor | `agg` |
| Anii | `blo` |
| Anindilyakwa | `aoi` |
| Anjam | `boj` |
| Ankave | `aak` |
| Anmatyerr | `amx` |
| Anuak | `anu` |
| Anufo | `cko` |
| Anuki | `aui` |
| Anyin | `any` |
| Ao Naga | `njo` |
| Apma | `app` |
| Apurinã | `apu` |
| Arabela | `arl` |
| Araona | `aro` |
| Arapaho | `arp` |
| Arbëresh | `aae` |
| Aringa | `luc` |
| Arosi | `aia` |
| Arpitan (ORB spelling) | `frp-orb` |
| Asháninka | `cni` |
| Ashéninka (Pichis) | `cpu` |
| Ashéninka Pajonal | `cjo` |
| Ashéninka Perené | `prq` |
| Asu | `asa` |
| Atikamekw | `atj` |
| Attié | `ati` |
| Au | `avt` |
| Avokaya | `avu` |
| Awa | `awb` |
| Awa Pit | `kwi` |
| Awabakal | `awk` |
| Awajún | `agr` |
| Awakateko | `agu` |
| Awara | `awx` |
| Awngi | `awn` |
| Ayautla Mazatec | `vmy` |
| Ayizo | `ayb` |
| Ayoreo | `ayo` |
| Ayutla Mixtec | `miy` |
| Baatonum | `bba` |
| Badaga | `bfq` |
| Bade | `bde` |
| Bafia | `ksf` |
| Bafut | `bfd` |
| Bagheli | `bfy` |
| Bagirmi Fulfulde | `fui` |
| Baikeno | `bkx` |
| Bakairi | `bkq` |
| Bakumpai | `bkr` |
| Balanta-Ganja | `bjt` |
| Balantak | `blz` |
| Balinese (Aksara Bali) | `ban-bali` |
| Balkan Romani | `rmn` |
| Balti | `bft` |
| Bambalang | `bmo` |
| Bambam | `ptu` |
| Bamum | `bax` |
| Bana | `bcw` |
| Bandi | `bza` |
| Bangka Malay | `mfb` |
| Bantawa | `bap` |
| Bantoanon | `bno` |
| Baoulé | `bci` |
| Barai | `bbb` |
| Barasana | `bsn` |
| Bargam | `mlp` |
| Bari | `bfa` |
| Bariai | `bch` |
| Barok | `bjk` |
| Baruga | `bjz` |
| Baruya | `byr` |
| Barwe | `bwg` |
| Basaa | `bas` |
| Bassa | `bsq` |
| Bassari | `bsc` |
| Batad Ifugao | `ifb` |
| Bedjond | `bjv` |
| Beja | `bej` |
| Belize Kriol | `bzj` |
| Bemba | `bem` |
| Bena | `bez` |
| Benabena | `bef` |
| Bench | `bcq` |
| Berom | `bom` |
| Betawi | `bew` |
| Bhadarwahi | `bhd` |
| Bhattiyali | `bht` |
| Bhilali | `bhi` |
| Bhili | `bhb` |
| Biali | `beh` |
| Biangai | `big` |
| Bimoba | `bim` |
| Binandere | `bhg` |
| Bine | `bon` |
| Bininj Kunwok | `gup` |
| Binukid | `bkd` |
| Binumarien | `bjr` |
| Bishnupriya | `bpy` |
| Bislama | `bis` |
| Bissa | `bib` |
| Bisu | `bzi` |
| Blackfoot | `bla` |
| Blagar | `beu` |
| Boko | `bqc` |
| Bokobaru | `bus` |
| Bola | `bnp` |
| Bole | `bol` |
| Bolinao | `smk` |
| Bomu | `bmq` |
| Bora | `boa` |
| Border Guna | `kvn` |
| Borgu Fulfulde | `fue` |
| Borong | `ksr` |
| Bororo | `bor` |
| Botolan Sambal | `sbl` |
| Bouna Kulango | `nku` |
| Brahui | `brh` |
| Braj | `bra` |
| Bribri | `bzd` |
| Brooke's Point Palawano | `plw` |
| Bughotu | `bgt` |
| Buginese (Lontara) | `bug-bugi` |
| Buhi'non Bikol | `ubl` |
| Bukawa | `buk` |
| Bukusu | `bxk` |
| Buli | `bwu` |
| Bulu | `bum` |
| Bunama | `bdd` |
| Bura-Pabir | `bwr` |
| Burarra | `bvr` |
| Burunge | `bds` |
| Burushaski | `bsk` |
| Busa | `bqp` |
| Bushi | `buc` |
| Bwaidoka | `bwd` |
| Cacua | `cbv` |
| Caddo | `cad` |
| Cajamarca Quechua | `qvc` |
| Calamian Tagbanwa | `tbk` |
| Cameroon Mambila | `mcu` |
| Candoshi-Shapra | `cbu` |
| Canela | `ram` |
| Capiznon | `cps` |
| Caquinte | `cot` |
| Carapana | `cbc` |
| Caribbean Hindustani | `hns` |
| Caribbean Javanese | `jvn` |
| Carpathian Romani | `rmc` |
| Cashinahua | `cbs` |
| Casiguran Dumagat Agta | `dgc` |
| Cavineña | `cav` |
| Cebaara Senoufo | `sef` |
| Central Bai | `bca` |
| Central Bontok | `lbk` |
| Central Cagayan Agta | `agt` |
| Central Huasteca Nahuatl | `nch` |
| Central Mazahua | `maz` |
| Central Melanau | `mel` |
| Central Sama | `sml` |
| Central Tarahumara | `tar` |
| Central Tunebo | `tuf` |
| Central Yup'ik | `esu` |
| Central-Eastern Niger Fulfulde | `fuq` |
| Cerma | `cme` |
| Ch'ol | `ctu` |
| Ch'orti' | `caa` |
| Chakma | `ccp` |
| Chamacoco | `ceg` |
| Cherepon | `cpn` |
| Cheyenne | `chy` |
| Chhattisgarhi | `hne` |
| Chichicapan Zapotec | `zpv` |
| Chiga | `cgg` |
| Chilcotin | `clc` |
| Chimborazo Kichwa | `qug` |
| Chipewyan | `chp` |
| Chiquitano | `cax` |
| Chiripá | `nhd` |
| Chokwe | `cjk` |
| Chopi | `cce` |
| Chru | `cje` |
| Chuanqiandian Miao | `cqd` |
| Chuave | `cjv` |
| Chuj | `cac` |
| Chumburung | `ncu` |
| Chuukese | `chk` |
| Chuwabu | `chw` |
| Chácobo | `cao` |
| Cia-Cia | `cia` |
| Classic Maya | `emy` |
| Cofán | `con-new` |
| Cofán (Borman spelling) | `con-old` |
| Comaltepec Chinantec | `cco` |
| Cotabato Manobo | `mta` |
| Cubeo | `cub` |
| Cuiba | `cui` |
| Culina | `cul` |
| Daai Chin | `dao` |
| Dadibi | `mps` |
| Daga | `dgz` |
| Dagaare | `dga` |
| Dagbani | `dag` |
| Dan | `dnj` |
| Dangaléat | `daa` |
| Dangaura Tharu | `thl` |
| Dari | `prs` |
| Dawro | `dwr` |
| Dazaga | `dzg` |
| Deccani | `dcc` |
| Dedua | `ded` |
| Dela-Oenale | `row` |
| Dendi | `ddn` |
| Desano | `des` |
| Desia | `dso` |
| Dhao | `nfa` |
| Dhaŋu-Djaŋu | `dhg` |
| Dhuwal | `dwu` |
| Dhuwaya | `dwy` |
| Dibabawon Manobo | `mbd` |
| Dieri | `dif` |
| Digo | `dig` |
| Dimasa | `dis` |
| Dinka | `din` |
| Ditammari | `tbz` |
| Djambarrpuyŋu | `djr` |
| Djimini Senoufo | `dyi` |
| Djinang | `dji` |
| Dobu | `dob` |
| Dogri | `doi` |
| Doromu-Koki | `kqc` |
| Doteli | `dty` |
| Duala | `dua` |
| Dyula | `dyu` |
| Dza | `jen` |
| East Ambae | `omb` |
| East Frisian Low Saxon | `frs` |
| East Futunan | `fud` |
| East Kewa | `kjs` |
| Eastern Arrernte | `aer` |
| Eastern Cham | `cjm` |
| Eastern Highland Otomi | `otm` |
| Eastern Huasteca Nahuatl | `nhe` |
| Eastern Karaboro | `xrb` |
| Eastern Maninkakan | `emk` |
| Eastern Maroon Creole | `djk` |
| Eastern Tamang | `taj` |
| Ebira | `igb` |
| Ebrié | `ebr` |
| Efik | `efi` |
| Ejagham | `etu` |
| El Nayar Cora | `crn` |
| Ende | `end` |
| Enga | `enq` |
| Enlhet | `enl` |
| Epena | `sja` |
| Esan | `ish` |
| Ese (Managalasi) | `mcq` |
| Ese Ejja | `ese` |
| Eteocypriot | `ecy` |
| Even | `eve` |
| Ewage-Notu | `nou` |
| Ewondo | `ewo` |
| Extremaduran | `ext` |
| Falam Chin | `cfm` |
| Fang | `fan` |
| Fasu | `faa` |
| Fe'fe' | `fmp` |
| Fiji Hindi | `hif` |
| Finnish Romani | `rmf` |
| Finongan | `fag` |
| Folopa | `ppo` |
| Fon | `fon` |
| Fordata | `frd` |
| Fore | `for` |
| Francisco León Zoque | `zos` |
| Fulah (Adlam) | `ff-adlm` |
| Fuliiru | `flr` |
| Fur | `fvr` |
| Ga | `gaa` |
| Gallurese | `sdn` |
| Gamale Kham | `kgj` |
| Gamit | `gbl` |
| Gamo | `gmv` |
| Gapapaiwa | `pwg` |
| Garhwali | `gbm` |
| Garo | `grt` |
| Garrwa | `wrk` |
| Gaulish | `xtg` |
| Gayo | `gay` |
| Gela | `nlg` |
| Gen | `gej` |
| Ghayavi | `bmk` |
| Gheg Albanian | `aln` |
| Ghomala' | `bbj` |
| Gilaki | `glk` |
| Gitonga | `toh` |
| Goemai | `ank` |
| Gofa | `gof` |
| Golin | `gvf` |
| Gondi | `gon` |
| Gonja | `gjn` |
| Gorontalo | `gor` |
| Gourmanchéma | `gux` |
| Green Hmong | `hnj` |
| Gronings | `gos` |
| Gtaʔ | `gaq` |
| Guadeloupean Creole | `gcf` |
| Guahibo | `guh` |
| Guajajara | `gub` |
| Guambiano | `gum` |
| Guaná | `gva` |
| Guarayu | `gyr` |
| Guayabero | `guo` |
| Gude | `gde` |
| Guerrero Amuzgo | `amu` |
| Guerrero Nahuatl | `ngu` |
| Guhu-Samane | `ghs` |
| Guianese Creole | `gcr` |
| Guibian Zhuang | `zgn` |
| Guinea Kpelle | `gkp` |
| Gulay | `gvl` |
| Gumatj | `gnn` |
| Gumawana | `gvs` |
| Gungu | `rub` |
| Gupapuyŋu | `guf` |
| Gurindji | `gue` |
| Guro | `goa` |
| Gurr-goni | `gge` |
| Gurung | `gvr` |
| Gusii | `guz` |
| Guugu Yimidhirr | `kky` |
| Gwahatike | `dah` |
| Gwere | `gwr` |
| Gwich'in | `gwi` |
| Güilá Zapotec | `ztu` |
| Hadiyya | `hdy` |
| Hainyaxo Bozo | `bzx` |
| Hakha Chin | `cnh` |
| Hakka | `hak` |
| Halbi | `hlb` |
| Halia | `hla` |
| Halkomelem | `hur` |
| Hani | `hni` |
| Hanunoo | `hnn` |
| Harauti | `hoj` |
| Haryanvi | `bgc` |
| Hassaniyya Arabic | `mey` |
| Hawrami | `hac` |
| Hawu | `hvn` |
| Haya | `hay` |
| Hdi | `xed` |
| Helong | `heg` |
| Herero | `her` |
| Highland Oaxaca Chontal | `chd` |
| Highland Popoluca | `poi` |
| Highland Puebla Nahuatl | `azz` |
| Highland Totonac | `tos` |
| Hiri Motu | `hmo` |
| Hittite | `hit` |
| Ho | `hoc` |
| Hote | `hot` |
| Huallaga Quechua | `qub` |
| Huamalíes Quechua | `qvh` |
| Huastec | `hus` |
| Huautla Mazatec | `mau` |
| Huaylas Quechua | `qwh` |
| Huaylla Wanca Quechua | `qvw` |
| Huehuetla Tepehua | `tee` |
| Huichol | `hch` |
| Huli | `hui` |
| Iatmul | `ian` |
| Ibaloi | `ibl` |
| Ibani | `iby` |
| Ibibio | `ibb` |
| Idoma | `idu` |
| Iduna | `viv` |
| Ifè | `ife` |
| Igala | `igl` |
| Igede | `ige` |
| Ignaciano | `ign` |
| Ika | `ikk` |
| Ikposso | `kpo` |
| Ikwerre | `ikw` |
| Ilianen Manobo | `mbi` |
| Inabaknon | `abx` |
| Inga | `inb` |
| Innu | `moe` |
| Interlingue | `ie` |
| Interslavic | `isv` |
| Intha | `int` |
| Ipili | `ipi` |
| Iraqw | `irk` |
| Isan | `tts` |
| Itunyoso Triqui | `trq` |
| Itzaʼ | `itz` |
| Iu Mien | `ium` |
| Ivatan | `ivv` |
| Iwaidja | `ibd` |
| Iwal | `kbm` |
| Ixcatlán Mazatec | `mzi` |
| Ixil | `ixl` |
| Izii | `izz` |
| Izon | `ijc` |
| Iñupiaq | `ipk` |
| Jalapa Mazatec | `maj` |
| Jamamadí | `jaa` |
| Jambi Malay | `jax` |
| Jamiltepec Mixtec | `mxt` |
| Jarai | `jra` |
| Jenaama Bozo | `bze` |
| Jibu | `jib` |
| Jiiddu | `jii` |
| Jju | `kaj` |
| Jola-Fonyi | `dyo` |
| Jumli | `jml` |
| Jur Modo | `bex` |
| Kabiyè | `kbp` |
| Kachhi | `kfr` |
| Kadazandusun | `dtp` |
| Kadiwéu | `kbc` |
| Kafa | `kbr` |
| Kagayanen | `cgc` |
| Kaitag | `xdq` |
| Kakabai | `kqf` |
| Kakataibo | `cbr` |
| Kako | `kkj` |
| Kala Lagaw Ya | `mwp` |
| Kalabari | `ijn` |
| Kalagan | `kqe` |
| Kalam | `kmh` |
| Kalanga | `kck` |
| Kalenjin | `kln` |
| Kaluli | `bco` |
| Kamano | `kbq` |
| Kamba | `kam` |
| Kambaata | `ktb` |
| Kanasi | `soq` |
| Kanembu | `kbl` |
| Kangri | `xnr` |
| Kaninuwa | `wat` |
| Kankanaey | `kne` |
| Kannauji | `bjj` |
| Kanuri | `knc` |
| Kaonde | `kqn` |
| Kapanawa | `kaq` |
| Kapingamarangi | `kpg` |
| Kaqchikel | `cak` |
| Kara (Papua New Guinea) | `leu` |
| Karajá | `kpj` |
| Karamojong | `kdj` |
| Karekare | `kai` |
| Karkar-Yuri | `yuj` |
| Karo Batak | `btx` |
| Kasem | `xsm` |
| Kasua | `khs` |
| Kayabí | `kyz` |
| Kayapó | `txu` |
| Kaʼapor | `urb` |
| Keapara | `khz` |
| Kenga | `kyq` |
| Kenyang | `ken` |
| Kerinci | `kvr` |
| Kham (Western Parbate) | `kjl` |
| Khamti | `kht` |
| Khandeshi | `khn` |
| Khanty | `kca` |
| Kharia | `khr` |
| Khasi | `kha` |
| Khmu | `kjg` |
| Khoekhoe | `naq` |
| Khün | `kkh` |
| Kilivila | `kij` |
| Kimbundu | `kmb` |
| Kinaray-a | `krj` |
| Kirike | `okr` |
| Kisar | `kje` |
| Kituba | `ktu` |
| Kobon | `kpw` |
| Kochila Tharu | `thq` |
| Kogi | `kog` |
| Kohistani Shina | `plk` |
| Kokborok | `trp` |
| Kom | `bkm` |
| Komba | `kpf` |
| Komering | `kge` |
| Konai | `kxw` |
| Konda-Dora | `kfc` |
| Kongo | `kon` |
| Konkomba | `xon` |
| Konni | `kma` |
| Konso | `kxc` |
| Konzo | `koo` |
| Koorete | `kqy` |
| Korafe | `kpr` |
| Koreguaje | `coe` |
| Koromfe | `kfz` |
| Koronadal Blaan | `bpr` |
| Kosraean | `kos` |
| Kotafon Gbe | `kqk` |
| Kotava | `avk` |
| Koti | `eko` |
| Kouya | `kyf` |
| Koya | `kff` |
| Koyra Chiini | `khq` |
| Koyraboro Senni | `ses` |
| Kriol | `rop` |
| Kuanua (Tolai) | `ksd` |
| Kuanyama | `kua` |
| Kubu | `kvb` |
| Kukatja | `kux` |
| Kuku | `ukv` |
| Kuku-Yalanji | `gvn` |
| Kuman | `kue` |
| Kumaoni | `kfy` |
| Kunbarlang | `wlg` |
| Kuni-Boazi | `kvg` |
| Kunigami | `xug` |
| Kunimaipa | `kup` |
| Kunjen | `kjn` |
| Kuo | `xuo` |
| Kupang Malay | `mkn` |
| Kupsabiny | `kpz` |
| Kurdish (Kurmanji, Cyrillic) | `ku-cyrl` |
| Kuria | `kuj` |
| Kusaal | `kus` |
| Kuuk Thaayorre | `thd` |
| Kuvi | `kxv` |
| Kuy | `kdt` |
| Kven | `fkv` |
| Kwaio | `kwd` |
| Kwamera | `tnk` |
| Kwara'ae | `kwf` |
| Kwoma | `kmo` |
| Kyaka | `kyc` |
| Kâte | `kmg` |
| Kölsch | `ksh` |
| Lacandon | `lac` |
| Ladin | `lld` |
| Lahu | `lhu` |
| Lala | `nrz` |
| Lala-Bisa | `leb` |
| Lama | `las` |
| Lambayeque Quechua | `quf` |
| Lamnso' | `lns` |
| Lampung Api | `ljp` |
| Lampung Nyo | `abl` |
| Lango | `laj` |
| Lau | `llu` |
| Lawangan | `lbx` |
| Lealao Chinantec | `cle` |
| Ledo Kaili | `lew` |
| Lendu | `led` |
| Lewo | `lww` |
| Liberia Kpelle | `kpe` |
| Libido | `liq` |
| Liko | `lik` |
| Lillooet | `lil` |
| Limbum | `lmp` |
| Lobi | `lob` |
| Logooli | `rag` |
| Loko | `lok` |
| Lole | `llg` |
| Lomwe | `ngl` |
| Lowland Tarahumara | `tac` |
| Lozi | `loz` |
| Luba-Katanga | `lub` |
| Luba-Lulua | `lua` |
| Luchazi | `lch` |
| Lugbara | `lgg` |
| Lukpa | `dop` |
| Lumun | `lmd` |
| Lunda | `lun` |
| Luo | `luo` |
| Luvale | `lue` |
| Luwian | `xlu` |
| Luyana | `lyn` |
| Luyia | `luy` |
| Lycian | `xlc` |
| Lydian | `xld` |
| Ma'di | `mhi` |
| Maale | `mdy` |
| Maasai | `mas` |
| Maasina Fulfulde | `ffm` |
| Maay | `ymm` |
| Maba | `mde` |
| Machiguenga | `mcb` |
| Macuxi | `mbc` |
| Madak | `mmx` |
| Mafa | `maf` |
| Mag-Indi Ayta | `blx` |
| Magdalena Peñasco Mixtec | `xtm` |
| Mahasu Pahari | `bfz` |
| Makaa | `mcp` |
| Makasae | `mkz` |
| Makhuwa | `vmw` |
| Makhuwa-Meetto | `mgh` |
| Makonde | `kde` |
| Maká | `mca` |
| Malba Birifor | `bfo` |
| Malila | `mgq` |
| Malvi | `mup` |
| Mam | `mam` |
| Mamanwa | `mmn` |
| Mamara Senoufo | `myk` |
| Mamasa | `mqj` |
| Mambila | `mzk` |
| Manam | `mva` |
| Manambu | `mle` |
| Mandailing | `btm` |
| Mandar | `mdr` |
| Mandinka | `mnk` |
| Mandjak | `mfv` |
| Manga Kanuri | `kby` |
| Mangbetu | `mdj` |
| Mangga Buang | `mmo` |
| Mango | `mge` |
| Mangseng | `mbh` |
| Mankanya | `knf` |
| Mano | `mev` |
| Mansaka | `msk` |
| Manyika | `mxc` |
| Maore Comorian | `swb` |
| Mapos Buang | `bzh` |
| Mara | `mrh` |
| Marba | `mpg` |
| Margos-Yarowilca-Lauricocha Quechua | `qvm` |
| Martu Wangka | `mpj` |
| Masaba | `myx` |
| Masalit | `mls` |
| Masbatenyo | `msb` |
| Maskelynes | `klv` |
| Matal | `mfh` |
| Matengo | `mgv` |
| Matigsalug Manobo | `mbt` |
| Matsés | `mcf` |
| Mauwake | `mhl` |
| Mawng | `mph` |
| Maxakalí | `mbl` |
| Maybrat | `ayz` |
| Mayo | `mfy` |
| Mbembe (Cross River) | `mfn` |
| Mbuko | `mqb` |
| Mbula | `mna` |
| Mbunda | `mck` |
| Me'phaa of Malinaltepec | `tcf` |
| Medumba | `byv` |
| Mekeo | `mek` |
| Melpa | `med` |
| Mende | `men` |
| Mentawai | `mwv` |
| Menya | `mcr` |
| Merey | `meq` |
| Meriam Mir | `ulk` |
| Meru | `mer` |
| Metaʼ | `mgo` |
| Metlatónoc Mixtec | `mxv` |
| Mewari | `mtr` |
| Mezquital Otomi | `ote` |
| Meänkieli | `fit` |
| Miahuatlán Zapotec | `zam` |
| Mian | `mpt` |
| Michoacán Nahuatl | `ncl` |
| Migabac | `mpp` |
| Min Dong | `cdo` |
| Min Nan | `nan` |
| Minica Huitoto | `hto` |
| Mirandese | `mwl` |
| Misima | `mpx` |
| Miyako | `mvi` |
| Miyobe | `soy` |
| Mizo | `lus` |
| Moba | `mfq` |
| Mofu-Gudur | `mif` |
| Mokilese | `mkj` |
| Mokole | `mkl` |
| Mongo | `lol` |
| Monguor | `mjg` |
| Mono | `mnh` |
| Mopan Maya | `mop` |
| Mori Atas | `mzq` |
| Moro | `mor` |
| Moru | `mgd` |
| Motu | `meu` |
| Mountain Koiali | `kpx` |
| Mru | `mro` |
| Muinane | `bmr` |
| Mukulu | `moz` |
| Muna | `mnb` |
| Munda | `unx` |
| Mundang | `mua` |
| Mundari | `unr` |
| Mundurukú | `myu` |
| Munukutuba | `mkw` |
| Murle | `mur` |
| Murrinh-Patha | `mwf` |
| Mussau-Emira | `emi` |
| Muyang | `muy` |
| Muyuw | `myw` |
| Mwaghavul | `sur` |
| Mwali Comorian | `wlc` |
| Mwan | `moa` |
| Mwani | `wmw` |
| Ménik | `tnr` |
| Mòcheno | `mhn` |
| N'Ko | `nqo` |
| Na'vi | `art-x-navi` |
| Na-kara | `nck` |
| Naasioi | `nas` |
| Nabak | `naf` |
| Nagamese | `nag` |
| Nakanai | `nak` |
| Nalik | `nal` |
| Nambikuara | `nab` |
| Nande | `nnb` |
| Napo Kichwa | `qvo` |
| Naro | `nhr` |
| Naskapi | `nsk` |
| Nateni | `ntm` |
| Natügu | `ntu` |
| Nawdm | `nmz` |
| Naxi | `nxq` |
| Ndau | `ndc` |
| Ndjébbana | `djj` |
| Ndonga | `ndo` |
| Ndzwani Comorian | `wni` |
| Negeri Sembilan Malay | `zmi` |
| Nehan | `nsn` |
| Nend | `anh` |
| Ngaanyatjarra | `ntj` |
| Ngaju | `nij` |
| Nganasan | `nio` |
| Ngangam | `gng` |
| Ngas | `anc` |
| Ngazidja Comorian | `zdj` |
| Ngiemboon | `nnh` |
| Ngizim | `ngi` |
| Ngäbere | `gym` |
| Nigerian Fulfulde | `fuv` |
| Nigerian Pidgin | `pcm` |
| Nii | `nii` |
| Nimadi | `noe` |
| Nivaclé | `cag` |
| Nobiin | `fia` |
| Nobonob | `gaw` |
| Nomatsiguenga | `not` |
| Nong Zhuang | `zhn` |
| Noon | `snf` |
| Noone | `nhu` |
| Nopala Chatino | `cya` |
| North Bolivian Quechua | `qul` |
| North Junín Quechua | `qvn` |
| North Tanna | `tnn` |
| Northeast Kiwai | `kiw` |
| Northern Conchucos Quechua | `qxn` |
| Northern Dagara | `dgi` |
| Northern Hindko | `hno` |
| Northern Kankanay | `xnn` |
| Northern Khmer | `kxm` |
| Northern Kissi | `kqs` |
| Northern Luri | `lrc` |
| Northern Ndebele | `nde` |
| Northern Ngbandi | `ngb` |
| Northern Oaxaca Nahuatl | `nhy` |
| Northern Pashto | `pbu` |
| Northern Pastaza Quichua | `qvz` |
| Northern Qiandong Miao | `hea` |
| Northern Tepehuan | `ntp` |
| Northern Thai | `nod` |
| Northern Tlaxiaco Mixtec | `xtn` |
| Northern Tujia | `tji` |
| Northern Wè | `wob` |
| Novial | `nov` |
| Nsenga | `nse` |
| Ntcham | `bud` |
| Nuer | `nus` |
| Nukna | `klt` |
| Nukuoro | `nkr` |
| Numanggang | `nop` |
| Nung | `nut` |
| Nyabwa | `nwb` |
| Nyakyusa | `nyy` |
| Nyamwezi | `nym` |
| Nyangumarta | `nna` |
| Nyankole | `nyn` |
| Nyemba | `nba` |
| Nyindrou | `lid` |
| Nyole | `nuj` |
| Nyoro | `nyo` |
| Nyungwe | `nyu` |
| Nzema | `nzi` |
| O'odham | `ood` |
| Obolo | `ann` |
| Ocotepec Mixtec | `mie` |
| Ogea (Erima) | `eri` |
| Ojitlán Chinantec | `chj` |
| Okanagan | `oka` |
| Okiek | `oki` |
| Okinawan | `ryu` |
| Oksapmin | `opm` |
| Old Japanese | `ojp` |
| Old Latin | `itc-ola` |
| Old Norse (Younger Futhark) | `non-runr` |
| Olo | `ong` |
| Ono | `ons` |
| Orizaba Nahuatl | `nlv` |
| Orokaiva | `okv` |
| Oscan | `osc` |
| Otuho | `lot` |
| Ozumacín Chinantec | `chz` |
| Pa'O | `blk` |
| Paamese | `pma` |
| Pacoh | `pac` |
| Pakpak Batak | `btd` |
| Palatine German | `pfl` |
| Pali | `pli` |
| Palya Bareli | `bpx` |
| Pana | `pnz` |
| Pangutaran Sama | `slm` |
| Papantla Totonac | `top` |
| Papuan Malay | `pmy` |
| Paranan | `prf` |
| Paresi | `pab` |
| Patani Malay | `mfa` |
| Patep | `ptp` |
| Paĩ Tavyterã | `pta` |
| Pele-Ata | `ata` |
| Pengo | `peg` |
| Piapoco | `pio` |
| Picard | `pcd` |
| Pijin | `pis` |
| Pintupi-Luritja | `piu` |
| Piratapuyo | `pir` |
| Pisaflores Tepehua | `tpp` |
| Plapo Krumen | `ktj` |
| Plautdietsch | `pdt` |
| Pontic | `pnt` |
| Popti' | `jac` |
| Poqomam | `poc` |
| Poqomchi' | `poh` |
| Powari | `pwr` |
| Proto-Bantu | `bnt-pro` |
| Proto-Celtic | `cel-pro` |
| Proto-Finnic | `urj-fin-pro` |
| Proto-Indo-European | `ine-pro` |
| Proto-Norse | `gmq-pro` |
| Proto-Semitic | `sem-pro` |
| Proto-Slavic | `sla-pro` |
| Proto-Turkic | `trk-pro` |
| Proto-Uralic | `urj-pro` |
| Prussian | `prg` |
| Pular | `fuf` |
| Punu | `puu` |
| Purepecha | `tsz` |
| Pökoot | `pko` |
| Q'anjob'al | `kjb` |
| Q'eqchi' | `kek` |
| Qaqet | `byx` |
| Querétaro Otomi | `otq` |
| Quioquitani Zapotec | `ztq` |
| Rajbanshi | `rjs` |
| Rakhine | `rki` |
| Rana Tharu | `thr` |
| Rangi | `lag` |
| Rangpuri | `rkt` |
| Rawa | `rwo` |
| Rawang | `raw` |
| Rejang | `rej` |
| Rembarrnga | `rmb` |
| Rendille | `rel` |
| Rennellese | `mnv` |
| Rikbaktsa | `rkb` |
| Rinconada Bikol | `bto` |
| Ringgou | `rgu` |
| Rohingya | `rhg` |
| Romblomanon | `rol` |
| Ronga | `rng` |
| Rotokas | `roo` |
| Rotuman | `rtm` |
| Roviana | `rug` |
| Rundi | `run` |
| Réunion Creole | `rcf` |
| Sa'a | `apb` |
| Saafi-Saafi | `sav` |
| Saamia | `lsm` |
| Sabaot | `spy` |
| Sadri | `sck` |
| Safaliba | `saf` |
| Safeyoka | `apz` |
| Saho | `ssy` |
| Saint Lucian Creole | `acf` |
| Sakapulteko | `quv` |
| Saliba | `sbe` |
| Salt-Yui | `sll` |
| Sam | `snx` |
| Sambal | `xsb` |
| Samburu | `saq` |
| Samogitian | `sgs` |
| San Blas Guna | `cuk` |
| San Juan Atzingo Popoloca | `poe` |
| San Juan Colorado Mixtec | `mjc` |
| San Luis Temalacayuca Popoloca | `pps` |
| San Marcos Tlacoyalco Popoloca | `pls` |
| San Mateo del Mar Huave | `huv` |
| San Pedro Amuzgos Amuzgo | `azg` |
| Sanapaná | `spn` |
| Saniyo-Hiyewe | `sny` |
| Sankaran Maninka | `msc` |
| Santa Teresa Cora | `cok` |
| Sar | `mwm` |
| Saramaccan | `srm` |
| Sarangani Blaan | `bps` |
| Sarangani Manobo | `mbs` |
| Sasak | `sas` |
| Saurashtra | `saz` |
| Sebat Bet Gurage | `sgw` |
| Secoya | `sey` |
| Seediq | `trv` |
| Seimat | `ssg` |
| Selaru | `slu` |
| Selayarese | `sly` |
| Selee | `snw` |
| Selepet | `spl` |
| Sena | `seh` |
| Sepik Iwam | `iws` |
| Serer | `srr` |
| Seri | `sei` |
| Seychelles Creole | `crs` |
| Shambala | `ksb` |
| Sharanahua | `mcd` |
| Shatt | `shj` |
| Shawi | `cbt` |
| Shekhawati | `swv` |
| Sherpa | `xsr` |
| Shilluk | `shk` |
| Shina (Gilgiti) | `scl` |
| Shipibo-Konibo | `shp` |
| Shor | `cjs` |
| Shuar | `jiv` |
| Shughni | `sgh` |
| Shwe Palaung | `pll` |
| Siberian Tatar | `sty` |
| Silt'e | `stv` |
| Sinaugoro | `snc` |
| Sinte Romani | `rmo` |
| Sio | `xsi` |
| Siona | `snn` |
| Sipakapense | `qum` |
| Siriano | `sri` |
| Sirionó | `srq` |
| Siroi | `ssd` |
| Siwu | `akp` |
| Soga | `xog` |
| Somba-Siawari | `bmu` |
| Somrai | `sor` |
| Soninke | `snk` |
| South Azerbaijani | `azb` |
| South Bolivian Quechua | `quh` |
| South Bolivian Quechua (spelling before 1984) | `quh-old` |
| South Tairora | `omw` |
| South Ucayali Ashéninka | `cpy` |
| Southeastern Kolami | `nit` |
| Southeastern Puebla Nahuatl | `npl` |
| Southeastern Tepehuan | `stp` |
| Southern Bai | `bfs` |
| Southern Balochi | `bcc` |
| Southern Birifor | `biv` |
| Southern Conchucos Quechua | `qxo` |
| Southern Hindko | `hnd` |
| Southern Kam | `kmc` |
| Southern Kisi | `kss` |
| Southern Kurdish | `sdh` |
| Southern Nuni | `nnw` |
| Southern Oromo | `gax` |
| Southern Thai | `sou` |
| Southern Toussian | `wib` |
| Southwest Tanna | `nwi` |
| Suau | `swp` |
| Suba | `sxb` |
| Subiya | `sbs` |
| Suena | `sue` |
| Sui | `swi` |
| Sukuma | `suk` |
| Sundanese (Aksara Sunda) | `su-sund` |
| Sunuwar | `suz` |
| Supyire | `spp` |
| Sursurunga | `sgz` |
| Susu | `sus` |
| Sápara | `zro` |
| Sãotomense | `cri` |
| Taabwa | `tap` |
| Tabasco Chontal | `chf` |
| Tacana | `tna` |
| Tae' | `rob` |
| Tagin | `tgj` |
| Tai Nüa | `tdd` |
| Taita | `dav` |
| Takia | `tbc` |
| Takuu | `nho` |
| Tamashek | `tmh` |
| Tangale | `tan` |
| Tangoa | `tgp` |
| Tarok | `yer` |
| Tat | `ttt` |
| Tataltepec Chatino | `cta` |
| Tatuyo | `tav` |
| Taupota | `tpa` |
| Tausug | `tsg` |
| Tavoyan | `tvn` |
| Tawala | `tbo` |
| Tawellemmet | `ttq` |
| Tboli | `tbl` |
| Tecóatl Mazatec | `maa` |
| Tektiteko | `ttc` |
| Telefol | `tlf` |
| Tem | `kdh` |
| Temne | `tem` |
| Tenango Otomi | `otn` |
| Tenango Otomi (letters of 1979) | `otn-old` |
| Tenharim | `pah` |
| Tepeuxila Cuicatec | `cux` |
| Tepo Krumen | `ted` |
| Terena | `ter` |
| Teso | `teo` |
| Tetun Dili | `tdt` |
| Tewe | `twx` |
| Tezoatlán Mixtec | `mxb` |
| Ticuna | `tca` |
| Tifal | `tif` |
| Tii | `txq` |
| Tinputz | `tpz` |
| Tiruray | `tiy` |
| Tiv | `tiv` |
| Tiwi | `tiw` |
| Tlachichilco Tepehua | `tpt` |
| Tlicho | `dgr` |
| Toba | `tob` |
| Tojolabal | `toj` |
| Tok Pisin | `tpi` |
| Tol | `jic` |
| Tolaki | `lbw` |
| Tonga (Malawi) | `tog` |
| Tonga (Zambia) | `toi` |
| Toposa | `toq` |
| Torres Strait Creole | `tcs` |
| Totontepec Mixe | `mto` |
| Trinitario | `trn` |
| Tsafiki | `cof` |
| Tsakhur | `tkr` |
| Tsakonian | `tsd` |
| Tsimaneʼ | `cas` |
| Tsishingini | `tsw` |
| Tswa | `tsc` |
| Tucano | `tuo` |
| Tulu | `tcy` |
| Tumbuka | `tum` |
| Tumulung Sisaala | `sil` |
| Tumzabt | `mzb` |
| Tundra Yukaghir | `ykg` |
| Tungag | `lcm` |
| Tupuri | `tui` |
| Turkana | `tuv` |
| Tuwali Ifugao | `ifk` |
| Tuyuca | `tue` |
| Tyap | `kcg` |
| Tz'utujil | `tzj` |
| Tzeltal | `tzh` |
| Tzotzil | `tzo` |
| Tày | `tyz` |
| Tẹẹ | `tkq` |
| Uab Meto | `aoz` |
| Uare | `ksj` |
| Uduk | `udu` |
| Uilta | `oaa` |
| Umbrian | `xum` |
| Umbu-Ungu | `ubu` |
| Umbundu | `umb` |
| Upper Guinea Crioulo | `pov` |
| Ura | `uro` |
| Urarina | `ura` |
| Urhobo | `urh` |
| Uri | `uvh` |
| Urim | `uri` |
| Usan | `wnu` |
| Usarufa | `usa` |
| Uspanteko | `usp` |
| U̠t-Ma'in | `gel` |
| Vai | `vai` |
| Vitu | `wiv` |
| Vlax Romani | `rmy` |
| Vunjo | `vun` |
| Vwanji | `wbi` |
| Võro | `vro` |
| Wa | `prk` |
| Waama | `wwa` |
| Waffa | `waj` |
| Wagi (Madang) | `fad` |
| Waima | `rro` |
| Waimaha | `bao` |
| Wallisian | `wls` |
| Walmajarri | `wmt` |
| Walser German | `wae` |
| Wampis | `hub` |
| Wandala | `mfi` |
| Wantoat | `wnc` |
| Waorani | `auc` |
| Warlpiri | `wbp` |
| Warwar Feni | `hrw` |
| Waskia | `wsk` |
| Wedau | `wed` |
| Weenhayek | `mtp` |
| Weri | `wer` |
| West Albay Bikol | `fbl` |
| West Coast Bajau | `bdr` |
| West Flemish | `vls` |
| West Kewa | `kew` |
| West-Central Limba | `lia` |
| Western Balochi | `bgn` |
| Western Bolivian Guaraní | `gnw` |
| Western Dani | `dnw` |
| Western Huasteca Nahuatl | `nhw` |
| Western Lawa | `lcp` |
| Western Niger Fulfulde | `fuh` |
| Western Subanon | `suc` |
| Whitesands | `tnp` |
| Wik-Mungkan | `wim` |
| Wiru | `wiu` |
| Wolaytta | `wal` |
| Wolio | `wlo` |
| Worrorra | `wro` |
| Wounaan | `noa` |
| Wu | `wuu` |
| Wuvulu-Aua | `wuv` |
| Xamtanga | `xan` |
| Xavante | `xav` |
| Xicotepec Totonac | `too` |
| Xinka | `xin` |
| Xong | `mmr` |
| Yabem | `jae` |
| Yaeyama | `rys` |
| Yagua | `yad` |
| Yakan | `yka` |
| Yakkha | `ybh` |
| Yale | `nce` |
| Yalunka | `yal` |
| Yamba | `yam` |
| Yaminahua | `yaa` |
| Yan-nhaŋu | `jay` |
| Yanesha' | `ame` |
| Yangben | `yav` |
| Yanomamö | `guu` |
| Yanyuwa | `jao` |
| Yao | `yao` |
| Yaouré | `yre` |
| Yapese | `yap` |
| Yaqui | `yaq` |
| Yareba | `yrb` |
| Yatzachi Zapotec | `zav` |
| Yau | `yuw` |
| Yawa | `yva` |
| Yeli Dnye | `yle` |
| Yemba | `ybb` |
| Yemsa | `jnj` |
| Yine | `pib` |
| Yoloxóchitl Mixtec | `xty` |
| Yom | `pil` |
| Yombe | `yom` |
| Yonaguni | `yoi` |
| Yongbei Zhuang | `zyb` |
| Yopno | `yut` |
| Yosondúa Mixtec | `mpm` |
| Yucuna | `ycn` |
| Yurakaré | `yuz` |
| Zacatepec Mixtec | `mza` |
| Zacatlán-Ahuacatlán-Tepetzintla Nahuatl | `nhi` |
| Zaghawa | `zag` |
| Zaiwa | `atb` |
| Zande | `zne` |
| Zarma | `dje` |
| Zeelandic | `zea` |
| Zia | `zia` |
| Zinza | `zin` |
| Ömie | `aom` |

## The weakest files

Files under 70% with at least 50 test words, and what holds them back. The words are those that the rules were written on, notation folded; the last column leaves out, on both sides, the feature that the spelling does not show.

| Language | Code | Score | Without the feature | What is missing |
|---|---|---|---|---|
| Turkmen | `tk` | 70.6% | 94.2% | The spelling does not write vowel length. No open word list with Turkmen length was found. |
| Old Saxon | `osx` | 81.0% | 92.8% | The manuscripts do not write vowel length. |
| Urdu | `ur` | 24.6% | 66.1% | Short vowels are not written; the rule file is scored alone here. With the lexicon and the model of the package it is 71.2%. |
| Tibetan | `bo` | 50.5% | 71.9% | No aspiration is written in a second syllable, after the textbooks; the reference mostly has it. Tones: the reference leaves the tone of the last syllable out in many words, and the script does not show where a word ends. |
| Norwegian Nynorsk | `nn` | 61.0% | 75.5% | Vowel length and silent d are only partly shown; the reference mixes dialects and transcribers. |
| Middle English | `enm` | 58.0% | 67.6% | Vowel length is not shown, nor whether a final e was spoken. |
| Saraiki | `skr` | 57.7% |  | Short vowels are not written, and there is no reading model as for Urdu. |
| Sindhi | `snd` | 58.5% |  | Short vowels are not written; most errors are ə for ɪ or ʊ. |
| Mon | `mnw` | 59.7% |  | The reference mixes transcribers and dialects; many words have two or more forms. |
| Scots | `sco` | 69.5% |  | Scots has no standard spelling and the dialects differ. |
| Cornish | `cor` | 67.9% |  | The reference mixes the middle and the late variety without labels. |
| Limburgish | `li` | 59.5% | 66.5% | Much of the reference is in a private spelling (s for z, uu for uː); the file follows the standard one. |
| Faroese | `fo` | 64.1% | 70.9% | Faroese has no spoken standard and the reference is small and mixed; most errors are in vowel length and in glides. |
| Irish | `ga` | 68.4% |  | The reference mixes three dialects without labels, and 55% of the words have a transcription from one of them only. |
| Scottish Gaelic | `gd` | 59.4% |  | The reference gives most words in one dialect only (ə or a in -an, iə or ia, ɔ or ɤ in oi). |
| Neapolitan | `nap` | 72.1% |  | Open and closed e and o are not written; the final vowel is ə in the file and partly full in the reference. |
| Old French | `fro` | 72.1% |  | Open and closed e and o are not written, nor whether u is y, o or u. |
| Aramaic (Jewish, pointed) | `arc` | 68.7% |  | The reference mixes academic, Sephardi and Ashkenazi readings. |
| Kazakh (Latin) | `kk-latn` | 54.5% |  | As the Cyrillic file on the same words (55.0%): the errors are in the vowels. |
| Kazakh (Arabic) | `kk-arab` | 52.8% |  | As the Cyrillic file on the same words (56.2%). |

## Against espeak-ng

The scores above fold what polyg2p's notation and the reference write differently, language by language. For espeak-ng, which has conventions of its own, such a score measures notation: 1.9% for Icelandic, 40% for Maori. So the two are compared by one coarse fold that is the same for every language and both systems (no stress, length, tone or diacritics, one letter for neighbouring vowels, one r, one l, and so on). It says how often the same sounds are read, not how finely, and it hides real mistakes of both. The words are those that the rules were written on, so polyg2p's figures are high. Faroese, Konkani and Cherokee are missing because espeak-ng 1.52 has a voice but reads letter names or nothing.

| Language | Code | Words | polyg2p | espeak-ng | Phone errors, polyg2p | Phone errors, espeak-ng |
|---|---|---|---|---|---|---|
| Aragonese | `an` | 723 | **98.1%** | 70.1% | 0.3% | 5.5% |
| Assamese | `as` | 2406 | **91.5%** | 43.3% | 1.9% | 20.8% |
| Bashkir | `ba` | 1860 | **89.0%** | 34.2% | 2.6% | 18.3% |
| Chuvash | `cv` | 146 | **76.7%** | 36.3% | 5.9% | 17.2% |
| Welsh | `cy` | 11962 | **93.0%** | 47.3% | 1.2% | 11.8% |
| Welsh (South) | `cy-south` | 11885 | **91.9%** | 35.1% | 1.5% | 15.8% |
| Basque | `eu` | 9688 | **99.4%** | 93.7% | 0.1% | 0.8% |
| Persian | `fa` | 8729 | 47.7% | **55.8%** | 11.5% | 9.9% |
| Irish | `ga` | 7704 | **73.0%** | 25.9% | 7.7% | 25.8% |
| Scottish Gaelic | `gd` | 2980 | **59.6%** | 32.6% | 11.5% | 21.9% |
| Guarani | `gn` | 329 | **68.1%** | 44.1% | 6.8% | 16.6% |
| Ancient Greek (Attic) | `grc` | 46499 | **98.2%** | 74.4% | 0.4% | 3.9% |
| Hawaiian | `haw` | 1734 | **99.5%** | 96.1% | 0.1% | 1.1% |
| Haitian Creole | `ht` | 1362 | **98.4%** | 42.5% | 0.3% | 16.6% |
| Interlingua | `ia` | 357 | **95.8%** | 88.2% | 0.7% | 1.8% |
| Ido | `io` | 5450 | **99.5%** | 98.9% | 0.1% | 0.2% |
| Icelandic | `is` | 8120 | **93.1%** | 20.4% | 1.1% | 20.5% |
| Lojban | `jbo` | 1289 | 98.7% | 98.7% | 0.4% | 0.4% |
| Kalaallisut | `kl` | 1190 | **99.2%** | 22.2% | 0.1% | 18.1% |
| Kurdish (Kurmanji) | `ku` | 1723 | **98.5%** | 94.1% | 0.3% | 1.7% |
| Kyrgyz | `ky` | 705 | **91.5%** | 49.1% | 1.7% | 20.8% |
| Lingua Franca Nova | `lfn` | 132 | 98.5% | 98.5% | 0.3% | 0.3% |
| Latgalian | `ltg` | 395 | **92.7%** | 46.6% | 1.4% | 12.6% |
| Māori | `mi` | 811 | **99.9%** | 95.9% | 0.0% | 1.6% |
| Maltese | `mt` | 12658 | **98.8%** | 43.8% | 0.2% | 17.4% |
| Classical Nahuatl | `nci` | 1797 | **91.2%** | 82.0% | 1.3% | 2.7% |
| Norwegian Nynorsk | `nn` | 3074 | **62.6%** | 44.3% | 9.6% | 14.9% |
| Nogai | `nog` | 88 | **97.7%** | 88.6% | 1.8% | 4.3% |
| Odia | `or` | 1596 | **97.1%** | 86.1% | 0.7% | 14.4% |
| Quechua | `qu` | 156 | **85.9%** | 78.8% | 3.7% | 7.9% |
| K'iche' | `quc` | 56 | **83.9%** | 48.2% | 3.3% | 17.8% |
| Quenya | `qya` | 1554 | **86.4%** | 81.3% | 2.6% | 4.1% |
| Lule Sámi | `smj` | 948 | **33.4%** | 22.5% | 16.1% | 20.1% |
| Turkmen | `tk` | 381 | **93.2%** | 70.3% | 1.5% | 7.8% |
| Tswana | `tn` | 11973 | **99.9%** | 7.8% | 0.0% | 31.2% |
| Tatar | `tt` | 68 | **60.3%** | 47.1% | 13.6% | 19.3% |
| Uyghur | `ug` | 2137 | **98.5%** | 57.7% | 0.3% | 10.4% |
| Urdu | `ur` | 5040 | **56.7%** | 40.0% | 10.7% | 16.0% |
