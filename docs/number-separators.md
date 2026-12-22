# Thousands and decimal signs of the rule files

Written by `tools/number_separators.py`; do not edit by hand.

A number with two or more separators of one kind between groups of three (1,250,000 or 1.250.000) is a whole number in every
language. A single one follows the convention of the file: where the thousands sign is the comma (`thousands = ,` in the header)
1,250 is a thousand two hundred and fifty and 1.250 a decimal; where it is the point it is the other way round. 1,5 and 1.5 are
decimals everywhere.

210 files take the comma, 165 the point (or a space). Source: the number symbols of the Unicode CLDR (decimal sign point: comma
file). Where CLDR has no data for the language it is the CLDR locale of its country, in the language most text is written in
there; a language that is no longer spoken takes the comma. The last column has the thousands and the decimal sign of the CLDR
locale. A second script of a language (`spelling_of`) is read by that language and is not listed.

| code | language | thousands | why | CLDR signs |
|---|---|---|---|---|
| aa | Afar | comma | ET: CLDR `am` | comma / point |
| ab | Abkhaz | point | CLDR `ab` | space / comma |
| abq | Abaza | point | RU: CLDR `ru` | space / comma |
| ace | Acehnese | point | ID: CLDR `id` | point / comma |
| ady | Adyghe | point | CLDR `ady` | space / comma |
| ae | Avestan | comma | no longer spoken |  |
| agx | Aghul | point | RU: CLDR `ru` | space / comma |
| aii | Assyrian Neo-Aramaic | comma | CLDR `syr` | comma / point |
| ak | Akan | comma | CLDR `ak` | comma / point |
| akk | Akkadian | comma | no longer spoken |  |
| ale | Aleut | comma | US: CLDR `en_US` | comma / point |
| alr | Alutor | point | RU: CLDR `ru` | space / comma |
| alt | Southern Altai | point | RU: CLDR `ru` | space / comma |
| amf | Hamer | comma | ET: CLDR `am` | comma / point |
| ami | Amis | comma | TW: CLDR `zh_Hant` | comma / point |
| an | Aragonese | point | CLDR `an` | point / comma |
| ang | Old English | comma | no longer spoken |  |
| apw | Western Apache | comma | US: CLDR `en_US` | comma / point |
| arc | Aramaic (Jewish, pointed) | comma | no longer spoken |  |
| arn | Mapudungun | point | CL: CLDR `es_CL` | point / comma |
| art-x-navi | Na'vi | comma | as CLDR `en` | comma / point |
| as | Assamese | comma | CLDR `as` | comma / point |
| ast | Asturian | point | CLDR `ast` | point / comma |
| av | Avar | point | RU: CLDR `ru` | space / comma |
| awa | Awadhi | comma | IN: CLDR `en_IN` | comma / point |
| ay | Aymara | point | BO: CLDR `es_BO` | point / comma |
| ba | Bashkir | point | CLDR `ba` | space / comma |
| ban | Balinese | point | ID: CLDR `id` | point / comma |
| bbc | Toba Batak | point | ID: CLDR `id` | point / comma |
| bbl | Bats | point | GE: CLDR `ka` | space / comma |
| bcl | Central Bikol | comma | PH: CLDR `en_PH` | comma / point |
| bho | Bhojpuri | comma | CLDR `bho` | comma / point |
| bin | Edo | comma | NG: CLDR `en_NG` | comma / point |
| bjn | Banjarese | point | ID: CLDR `id` | point / comma |
| bm | Bambara | point | ML: CLDR `fr_ML` | space / comma |
| bnt-pro | Proto-Bantu | comma | no longer spoken |  |
| bo | Tibetan | comma | CN: CLDR `zh` | comma / point |
| br | Breton | point | CLDR `br` | space / comma |
| brx | Bodo | comma | CLDR `brx` | comma / point |
| bua | Buryat | point | CLDR `bua` | space / comma |
| bug | Buginese | point | ID: CLDR `id` | point / comma |
| byn | Blin | comma | ER: CLDR `ti` | comma / point |
| cab | Garifuna | comma | HN: CLDR `es_HN` | comma / point |
| car | Kali'na | point | VE: CLDR `es_VE` | point / comma |
| cbi | Cha'palaa | point | EC: CLDR `es_EC` | point / comma |
| cbk | Chavacano | comma | PH: CLDR `en_PH` | comma / point |
| ce | Chechen | point | RU: CLDR `ru` | space / comma |
| ceb | Cebuano | comma | CLDR `ceb` | comma / point |
| cel-pro | Proto-Celtic | comma | no longer spoken |  |
| ch | Chamorro | comma | GU: CLDR `en_GU` | comma / point |
| cho | Choctaw | comma | US: CLDR `en_US` | comma / point |
| chr | Cherokee | comma | CLDR `chr` | comma / point |
| cic | Chickasaw | comma | US: CLDR `en_US` | comma / point |
| ckb | Kurdish (Sorani) | comma | CLDR `ckb` | comma / point |
| ckt | Chukchi | point | RU: CLDR `ru` | space / comma |
| cmg | Classical Mongolian | comma | no longer spoken |  |
| cni | Asháninka | comma | PE: CLDR `es_PE` | comma / point |
| cnk | Khumi | comma | MM: CLDR `my` | comma / point |
| co | Corsican | point | CLDR `co` | space / comma |
| cop | Coptic (Bohairic, church) | comma | no longer spoken |  |
| crh-cyrl | Crimean Tatar (Cyrillic) | point | UA: CLDR `uk` | space / comma |
| crh | Crimean Tatar | point | UA: CLDR `uk` | space / comma |
| crk | Plains Cree | comma | CLDR `csw` | comma / point |
| crx | Carrier | comma | CA: CLDR `en_CA` | comma / point |
| csb | Kashubian | point | PL: CLDR `pl` | space / comma |
| ctd | Tedim Chin | comma | MM: CLDR `my` | comma / point |
| cu | Old Church Slavonic | point | CLDR `cu` | space / comma |
| cv | Chuvash | point | CLDR `cv` | space / comma |
| cy-south | Welsh (South) | comma | CLDR `cy` | comma / point |
| cy | Welsh | comma | CLDR `cy` | comma / point |
| dak | Dakota | comma | US: CLDR `en_US` | comma / point |
| dar | Dargwa | point | RU: CLDR `ru` | space / comma |
| ddo | Tsez | point | RU: CLDR `ru` | space / comma |
| dlm | Dalmatian (Vegliote) | comma | no longer spoken |  |
| doi | Dogri | comma | CLDR `doi` | comma / point |
| dsb | Lower Sorbian | point | CLDR `dsb` | point / comma |
| dum | Middle Dutch | comma | no longer spoken |  |
| dv | Dhivehi | comma | MV: CLDR `en_MV` | comma / point |
| dz | Dzongkha | comma | BT: CLDR `en_BT` | comma / point |
| ee | Ewe | comma | CLDR `ee` | comma / point |
| egl | Emilian | point | IT: CLDR `it` | point / comma |
| egy | Egyptian | comma | no longer spoken |  |
| emy | Classic Maya | comma | no longer spoken |  |
| enm | Middle English | comma | no longer spoken |  |
| ett | Etruscan | comma | no longer spoken |  |
| eu | Basque | point | CLDR `eu` | point / comma |
| evn | Evenki | point | RU: CLDR `ru` | space / comma |
| fa | Persian | comma | CLDR `fa` | comma / point |
| ff | Fula | point | CLDR `ff` | space / comma |
| fj | Fijian | comma | FJ: CLDR `en_FJ` | comma / point |
| fo | Faroese | point | CLDR `fo` | point / comma |
| fro | Old French | comma | no longer spoken |  |
| frr-mooring | North Frisian (Mooring) | point | CLDR `frr` | point / comma |
| frr-sylt | North Frisian (Sylt) | point | CLDR `frr` | point / comma |
| frr | North Frisian | point | CLDR `frr` | point / comma |
| fur | Friulian | point | CLDR `fur` | point / comma |
| fy | West Frisian | point | CLDR `fy` | point / comma |
| ga | Irish | comma | CLDR `ga` | comma / point |
| gag | Gagauz | point | MD: CLDR `ro_MD` | point / comma |
| gd | Scottish Gaelic | comma | CLDR `gd` | comma / point |
| gem-pro | Proto-Germanic | comma | no longer spoken |  |
| gez | Ge'ez | comma | no longer spoken |  |
| gil | Gilbertese | comma | KI: CLDR `en_KI` | comma / point |
| gl | Galician | point | CLDR `gl` | space / comma |
| gld | Nanai | point | RU: CLDR `ru` | space / comma |
| gmh | Middle High German | comma | no longer spoken |  |
| gml | Middle Low German | comma | no longer spoken |  |
| gmq-pro | Proto-Norse | comma | no longer spoken |  |
| gmy | Mycenaean Greek | comma | no longer spoken |  |
| gn | Guarani | point | CLDR `gn` | point / comma |
| goh | Old High German | comma | no longer spoken |  |
| got | Gothic | comma | no longer spoken |  |
| grc-byz | Byzantine Greek (10th century) | comma | no longer spoken |  |
| grc-koine | Koine Greek (1st century) | comma | no longer spoken |  |
| grc-koine4 | Koine Greek (4th century) | comma | no longer spoken |  |
| grc | Ancient Greek (Attic) | comma | no longer spoken |  |
| guc | Wayuu | point | CO: CLDR `es_CO` | point / comma |
| guw | Gun | point | BJ: CLDR `fr_BJ` | space / comma |
| hai | Haida | comma | CA: CLDR `en_CA` | comma / point |
| haw | Hawaiian | comma | US: CLDR `en_US` | comma / point |
| hil | Hiligaynon | comma | PH: CLDR `en_PH` | comma / point |
| hit | Hittite | comma | no longer spoken |  |
| hne | Chhattisgarhi | comma | IN: CLDR `en_IN` | comma / point |
| hop | Hopi | comma | US: CLDR `en_US` | comma / point |
| hsb | Upper Sorbian | point | CLDR `hsb` | point / comma |
| ht | Haitian Creole | point | CLDR `ht` | space / comma |
| ia | Interlingua | point | CLDR `ia` | point / comma |
| iba | Iban | comma | MY: CLDR `ms` | comma / point |
| ie | Interlingue | point | CLDR `ie` | space / comma |
| ig | Igbo | comma | CLDR `ig` | comma / point |
| ii | Nuosu | comma | CLDR `ii` | comma / point |
| ilo | Ilocano | comma | PH: CLDR `en_PH` | comma / point |
| ine-pro | Proto-Indo-European | comma | no longer spoken |  |
| inh | Ingush | point | RU: CLDR `ru` | space / comma |
| io | Ido | point | as CLDR `eo` | space / comma |
| is | Icelandic | point | CLDR `is` | point / comma |
| itc-ola | Old Latin | comma | no longer spoken |  |
| iu | Inuktitut | comma | CA: CLDR `en_CA` | comma / point |
| izh | Ingrian | point | RU: CLDR `ru` | space / comma |
| jbo | Lojban | comma | as CLDR `en` | comma / point |
| jv-java | Javanese (Aksara Jawa) | point | CLDR `jv` | point / comma |
| jv | Javanese | point | CLDR `jv` | point / comma |
| kaa-cyrl | Karakalpak (Cyrillic) | point | CLDR `kaa` | space / comma |
| kaa | Karakalpak | point | CLDR `kaa` | space / comma |
| kab | Kabyle | point | CLDR `kab` | space / comma |
| kac | Jingpho | comma | MM: CLDR `my` | comma / point |
| kaw | Old Javanese | comma | no longer spoken |  |
| kbd | Kabardian | point | CLDR `kbd` | space / comma |
| kea | Cape Verdean Creole | point | CLDR `kea` | space / comma |
| kgp | Kaingang | point | CLDR `kgp` | point / comma |
| ki | Kikuyu | comma | CLDR `ki` | comma / point |
| kjh | Khakas | point | RU: CLDR `ru` | space / comma |
| kl | Kalaallisut | point | CLDR `kl` | point / comma |
| klj | Khalaj | comma | IR: CLDR `fa` | comma / point |
| koi | Komi-Permyak | point | RU: CLDR `ru` | space / comma |
| kok | Konkani | comma | CLDR `kok` | comma / point |
| kpy | Koryak | point | RU: CLDR `ru` | space / comma |
| krc | Karachay-Balkar | point | RU: CLDR `ru` | space / comma |
| kri | Krio | comma | SL: CLDR `en_SL` | comma / point |
| krl | Karelian | point | RU: CLDR `ru` | space / comma |
| kru | Kurukh | comma | IN: CLDR `en_IN` | comma / point |
| ks | Kashmiri | comma | CLDR `ks` | ، / point |
| ksw | S'gaw Karen | comma | MM: CLDR `my` | comma / point |
| ku | Kurdish (Kurmanji) | point | CLDR `ku` | point / comma |
| kum | Kumyk | point | RU: CLDR `ru` | space / comma |
| kv | Komi-Zyrian | point | RU: CLDR `ru` | space / comma |
| kwk | Kwak'wala | comma | CA: CLDR `en_CA` | comma / point |
| ky | Kyrgyz | point | CLDR `ky` | space / comma |
| kyu | Kayah | comma | MM: CLDR `my` | comma / point |
| la-eccl | Ecclesiastical Latin | comma | no longer spoken |  |
| lad | Ladino | comma | IL: CLDR `he` | comma / point |
| lbe | Lak | point | RU: CLDR `ru` | space / comma |
| lep | Lepcha | comma | IN: CLDR `en_IN` | comma / point |
| lez | Lezgian | point | RU: CLDR `ru` | space / comma |
| lfn | Lingua Franca Nova | point | as CLDR `eo` | space / comma |
| lg | Luganda | comma | UG: CLDR `en_UG` | comma / point |
| lhu | Lahu | comma | CN: CLDR `zh` | comma / point |
| li | Limburgish | point | NL: CLDR `nl` | point / comma |
| lif | Limbu | comma | NP: CLDR `ne` | comma / point |
| lij | Ligurian | point | CLDR `lij` | point / comma |
| lis | Lisu | comma | CN: CLDR `zh` | comma / point |
| liv | Livonian | point | LV: CLDR `lv` | space / comma |
| lkt | Lakota | comma | US: CLDR `en_US` | comma / point |
| lmo | Lombard | point | CLDR `lmo` | apostrophe / comma |
| ln | Lingala | point | CLDR `ln` | point / comma |
| ltg | Latgalian | point | CLDR `ltg` | space / comma |
| lut | Lushootseed | comma | US: CLDR `en_US` | comma / point |
| lzz | Laz | point | TR: CLDR `tr` | point / comma |
| mad | Madurese | point | ID: CLDR `id` | point / comma |
| mag | Magahi | comma | IN: CLDR `en_IN` | comma / point |
| mai | Maithili | comma | CLDR `mai` | comma / point |
| mak | Makassarese | point | ID: CLDR `id` | point / comma |
| map-pro | Proto-Austronesian | comma | no longer spoken |  |
| mch | Ye'kwana | point | VE: CLDR `es_VE` | point / comma |
| mdf | Moksha | point | RU: CLDR `ru` | space / comma |
| mdh | Maguindanaon | comma | PH: CLDR `en_PH` | comma / point |
| mfe | Mauritian Creole | comma | MU: CLDR `en_MU` | comma / point |
| mg | Malagasy | point | MG: CLDR `fr_MG` | space / comma |
| mhr | Meadow Mari | point | RU: CLDR `ru` | space / comma |
| mi | Māori | comma | CLDR `mi` | comma / point |
| mic | Mi'kmaq | comma | CA: CLDR `en_CA` | comma / point |
| min | Minangkabau | point | ID: CLDR `id` | point / comma |
| miq | Miskito | comma | NI: CLDR `es_NI` | comma / point |
| mni | Meitei | comma | CLDR `mni` | comma / point |
| mns | Northern Mansi | point | RU: CLDR `ru` | space / comma |
| moh | Mohawk | comma | CA: CLDR `en_CA` | comma / point |
| mos | Mooré | point | BF: CLDR `fr_BF` | space / comma |
| mrj | Hill Mari | point | RU: CLDR `ru` | space / comma |
| mt | Maltese | comma | CLDR `mt` | comma / point |
| mus | Muscogee | comma | US: CLDR `en_US` | comma / point |
| myv | Erzya | point | RU: CLDR `ru` | space / comma |
| nap | Neapolitan | point | IT: CLDR `it` | point / comma |
| nci | Classical Nahuatl | comma | no longer spoken |  |
| nds | Low German | point | CLDR `nds` | point / comma |
| new | Newar | comma | NP: CLDR `ne` | comma / point |
| nhg | Tetelcingo Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhn | Central Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhx | Isthmus Nahuatl (Mecayapan) | comma | MX: CLDR `es_MX` | comma / point |
| nia | Nias | point | ID: CLDR `id` | point / comma |
| niu | Niuean | comma | NU: CLDR `en_NU` | comma / point |
| niv | Nivkh | point | RU: CLDR `ru` | space / comma |
| nn | Norwegian Nynorsk | point | CLDR `nn` | space / comma |
| nog | Nogai | point | RU: CLDR `ru` | space / comma |
| non-runr | Old Norse (Younger Futhark) | comma | no longer spoken |  |
| non | Old Norse | comma | no longer spoken |  |
| nov | Novial | point | as CLDR `eo` | space / comma |
| nr | Southern Ndebele | point | CLDR `nr` | space / comma |
| nso | Northern Sotho | comma | CLDR `nso` | comma / point |
| nup | Nupe | comma | NG: CLDR `en_NG` | comma / point |
| nv | Navajo | comma | US: CLDR `en_US` | comma / point |
| ny | Chichewa | comma | MW: CLDR `en_MW` | comma / point |
| oc | Occitan | point | CLDR `oc` | space / comma |
| ofs | Old Frisian | comma | no longer spoken |  |
| oj | Ojibwe | comma | CA: CLDR `en_CA` | comma / point |
| ojp | Old Japanese | comma | no longer spoken |  |
| okm | Middle Korean | comma | no longer spoken |  |
| olo | Livvi | point | RU: CLDR `ru` | space / comma |
| one | Oneida | comma | CA: CLDR `en_CA` | comma / point |
| or | Odia | comma | CLDR `or` | comma / point |
| orv | Old East Slavic | comma | no longer spoken |  |
| os | Ossetian | point | CLDR `os` | space / comma |
| osa | Osage | comma | US: CLDR `en_US` | comma / point |
| osc | Oscan | comma | no longer spoken |  |
| osp | Old Spanish | comma | no longer spoken |  |
| osx | Old Saxon | comma | no longer spoken |  |
| pag | Pangasinan | comma | PH: CLDR `en_PH` | comma / point |
| pal | Middle Persian | comma | no longer spoken |  |
| pam | Kapampangan | comma | PH: CLDR `en_PH` | comma / point |
| pap | Papiamento | point | CW: CLDR `nl_CW` | point / comma |
| pau | Palauan | comma | PW: CLDR `en_PW` | comma / point |
| pbb | Nasa Yuwe | point | CO: CLDR `es_CO` | point / comma |
| peo | Old Persian | comma | no longer spoken |  |
| pgd | Gandhari | comma | no longer spoken |  |
| pms | Piedmontese | point | CLDR `pms` | point / comma |
| pon | Pohnpeian | comma | FM: CLDR `en_FM` | comma / point |
| pox | Polabian | comma | no longer spoken |  |
| poz-pro | Proto-Malayo-Polynesian | comma | no longer spoken |  |
| ppl | Nawat (Pipil) | comma | SV: CLDR `es_SV` | comma / point |
| pqm | Maliseet-Passamaquoddy | comma | CA: CLDR `en_CA` | comma / point |
| pwn | Paiwan | comma | TW: CLDR `zh_Hant` | comma / point |
| pwo | Pwo Karen | comma | MM: CLDR `my` | comma / point |
| qu | Quechua | comma | CLDR `qu` | comma / point |
| quc | K'iche' | comma | CLDR `quc` | comma / point |
| qui | Quileute | comma | US: CLDR `en_US` | comma / point |
| quy | Ayacucho Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qya | Quenya | comma | as CLDR `en` | comma / point |
| raj | Rajasthani | comma | CLDR `raj` | comma / point |
| rap | Rapa Nui | point | CL: CLDR `es_CL` | point / comma |
| rar | Cook Islands Māori | comma | CK: CLDR `en_CK` | comma / point |
| rgn | Romagnol | point | IT: CLDR `it` | point / comma |
| rif | Tarifit | point | CLDR `rif` | space / comma |
| rm | Romansh | point | CLDR `rm` | space / comma |
| rsk | Pannonian Rusyn | point | RS: CLDR `sr` | point / comma |
| rue | Rusyn | point | UA: CLDR `uk` | space / comma |
| rup | Aromanian | point | RO: CLDR `ro` | point / comma |
| rut | Rutul | point | RU: CLDR `ru` | space / comma |
| sa | Sanskrit | comma | CLDR `sa` | comma / point |
| sah | Yakut | point | CLDR `sah` | space / comma |
| sat | Santali | comma | CLDR `sat` | comma / point |
| sc | Sardinian | point | CLDR `sc` | point / comma |
| scn | Sicilian | point | CLDR `scn` | point / comma |
| se | Northern Sámi | point | CLDR `se` | space / comma |
| sem-pro | Proto-Semitic | comma | no longer spoken |  |
| sg | Sango | point | CLDR `sg` | point / comma |
| sgs | Samogitian | point | LT: CLDR `lt` | space / comma |
| shi | Tashelhit | point | CLDR `shi` | space / comma |
| sid | Sidaama | comma | ET: CLDR `am` | comma / point |
| sjd | Kildin Sámi | point | RU: CLDR `ru` | space / comma |
| sjn | Sindarin | comma | as CLDR `en` | comma / point |
| sla-pro | Proto-Slavic | comma | no longer spoken |  |
| slr | Salar | comma | CN: CLDR `zh` | comma / point |
| sm | Samoan | comma | WS: CLDR `en_WS` | comma / point |
| sma | South Sámi | point | SE: CLDR `sv` | space / comma |
| smj | Lule Sámi | point | SE: CLDR `sv` | space / comma |
| smn | Inari Sámi | point | CLDR `smn` | space / comma |
| sms | Skolt Sámi | point | FI: CLDR `fi` | space / comma |
| so | Somali | comma | CLDR `so` | comma / point |
| sog | Sogdian | comma | no longer spoken |  |
| srs | Tsuut'ina | comma | CA: CLDR `en_CA` | comma / point |
| ss | Swati | point | CLDR `ss` | space / comma |
| st | Southern Sotho | comma | CLDR `st` | comma / point |
| stq | Saterland Frisian | point | DE: CLDR `de` | point / comma |
| su | Sundanese | point | CLDR `su` | point / comma |
| sux | Sumerian | comma | no longer spoken |  |
| sva | Svan | point | GE: CLDR `ka` | space / comma |
| syc | Classical Syriac | comma | no longer spoken |  |
| syl | Sylheti | comma | BD: CLDR `bn` | comma / point |
| szl | Silesian | point | CLDR `szl` | space / comma |
| szy | Sakizaya | comma | TW: CLDR `zh_Hant` | comma / point |
| tab | Tabasaran | point | RU: CLDR `ru` | space / comma |
| tay | Atayal | comma | TW: CLDR `zh_Hant` | comma / point |
| tet | Tetum | point | TL: CLDR `pt_TL` | space / comma |
| tew | Tewa | comma | US: CLDR `en_US` | comma / point |
| tg | Tajik | point | CLDR `tg` | space / comma |
| tig | Tigre | comma | ER: CLDR `ti` | comma / point |
| tk | Turkmen | point | CLDR `tk` | space / comma |
| tkl | Tokelauan | comma | TK: CLDR `en_TK` | comma / point |
| tkr | Tsakhur | point | AZ: CLDR `az` | point / comma |
| tlh | Klingon | comma | as CLDR `en` | comma / point |
| tli | Tlingit | comma | US: CLDR `en_US` | comma / point |
| tly | Talysh | point | AZ: CLDR `az` | point / comma |
| tn | Tswana | comma | CLDR `tn` | comma / point |
| to | Tongan | comma | CLDR `to` | space / point |
| tok | Toki Pona | point | CLDR `tok` | space / comma |
| tpw | Old Tupi | comma | no longer spoken |  |
| trk-pro | Proto-Turkic | comma | no longer spoken |  |
| tru | Turoyo | point | TR: CLDR `tr` | point / comma |
| ts | Tsonga | point | CLDR `ts` | space / comma |
| tt-latn | Tatar (Latin script) | point | CLDR `tt` | space / comma |
| tt | Tatar | point | CLDR `tt` | space / comma |
| ttj | Tooro | comma | UG: CLDR `en_UG` | comma / point |
| tvl | Tuvaluan | comma | TV: CLDR `en_TV` | comma / point |
| txb | Tocharian B | comma | no longer spoken |  |
| ty | Tahitian | point | PF: CLDR `fr_PF` | space / comma |
| tyv | Tuvan | comma | CLDR `tyv` | space / point |
| tzm | Central Atlas Tamazight | point | CLDR `tzm` | space / comma |
| uby | Ubykh | comma | no longer spoken |  |
| udi | Udi | point | RU: CLDR `ru` | space / comma |
| udm | Udmurt | point | RU: CLDR `ru` | space / comma |
| ug-latn | Uyghur (Latin script) | comma | CLDR `ug` | comma / point |
| ug | Uyghur | comma | CLDR `ug` | comma / point |
| ur | Urdu | comma | CLDR `ur` | comma / point |
| urj-fin-pro | Proto-Finnic | comma | no longer spoken |  |
| urj-pro | Proto-Uralic | comma | no longer spoken |  |
| ve | Venda | point | CLDR `ve` | space / comma |
| vec | Venetian | point | CLDR `vec` | space / comma |
| vep | Veps | point | RU: CLDR `ru` | space / comma |
| vo | Volapük | point | as CLDR `eo` | space / comma |
| vot | Votic | point | RU: CLDR `ru` | space / comma |
| wa | Walloon | point | BE: CLDR `fr_BE` | space / comma |
| war | Waray | comma | PH: CLDR `en_PH` | comma / point |
| wo | Wolof | point | CLDR `wo` | point / comma |
| xal | Kalmyk | point | RU: CLDR `ru` | space / comma |
| xbc | Bactrian | comma | no longer spoken |  |
| xcl | Classical Armenian | comma | no longer spoken |  |
| xkz | Kurtöp | comma | BT: CLDR `en_BT` | comma / point |
| xlc | Lycian | comma | no longer spoken |  |
| xld | Lydian | comma | no longer spoken |  |
| xlu | Luwian | comma | no longer spoken |  |
| xmf | Mingrelian | point | GE: CLDR `ka` | space / comma |
| xsl | Slavey | comma | CA: CLDR `en_CA` | comma / point |
| xtg | Gaulish | comma | no longer spoken |  |
| xto | Tocharian A | comma | no longer spoken |  |
| xum | Umbrian | comma | no longer spoken |  |
| yo | Yoruba | comma | CLDR `yo` | comma / point |
| yrk | Tundra Nenets | point | RU: CLDR `ru` | space / comma |
| yrl | Nheengatu | point | CLDR `yrl` | point / comma |
| yua | Yucatec Maya | comma | MX: CLDR `es_MX` | comma / point |
| yux | Southern Yukaghir | point | RU: CLDR `ru` | space / comma |
| za | Zhuang | comma | CLDR `za` | comma / point |
| zai | Isthmus Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zgh | Standard Moroccan Amazigh | point | CLDR `zgh` | space / comma |
| zlw-opl | Old Polish | comma | no longer spoken |  |
| zun | Zuni | comma | US: CLDR `en_US` | comma / point |
| zza | Zazaki | point | TR: CLDR `tr` | point / comma |
