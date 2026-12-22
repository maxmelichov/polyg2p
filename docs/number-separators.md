# Thousands and decimal signs of the rule files

Written by `tools/number_separators.py`; do not edit by hand.

A number with two or more separators of one kind between groups of three (1,250,000 or 1.250.000) is a whole number in every
language. A single one follows the convention of the file: where the thousands sign is the comma (`thousands = ,` in the header)
1,250 is a thousand two hundred and fifty and 1.250 a decimal; where it is the point it is the other way round. 1,5 and 1.5 are
decimals everywhere.

421 files take the comma, 288 the point (or a space). Source: the number symbols of the Unicode CLDR (decimal sign point: comma
file). Where CLDR has no data for the language it is the CLDR locale of its country, in the language most text is written in
there; a language that is no longer spoken takes the comma. The last column has the thousands and the decimal sign of the CLDR
locale. A second script of a language (`spelling_of`) is read by that language and is not listed.

| code | language | thousands | why | CLDR signs |
|---|---|---|---|---|
| aa | Afar | comma | ET: CLDR `am` | comma / point |
| ab | Abkhaz | point | CLDR `ab` | space / comma |
| abq | Abaza | point | RU: CLDR `ru` | space / comma |
| abs | Ambonese Malay | point | ID: CLDR `id` | point / comma |
| ace | Acehnese | point | ID: CLDR `id` | point / comma |
| acf | Saint Lucian Creole | comma | LC: CLDR `en_LC` | comma / point |
| ach | Acholi | comma | UG: CLDR `en_UG` | comma / point |
| acu | Achuar-Shiwiar | point | EC: CLDR `es_EC` | point / comma |
| ada | Adangme | comma | GH: CLDR `en_GH` | comma / point |
| ady | Adyghe | point | CLDR `ady` | space / comma |
| ae | Avestan | comma | no longer spoken |  |
| agr | Awajún | comma | PE: CLDR `es_PE` | comma / point |
| agx | Aghul | point | RU: CLDR `ru` | space / comma |
| aii | Assyrian Neo-Aramaic | comma | CLDR `syr` | comma / point |
| ajg | Aja | point | BJ: CLDR `fr_BJ` | space / comma |
| ak | Akan | comma | CLDR `ak` | comma / point |
| akk | Akkadian | comma | no longer spoken |  |
| ale | Aleut | comma | US: CLDR `en_US` | comma / point |
| aln | Gheg Albanian | point | XK: CLDR `sq_XK` | space / comma |
| alr | Alutor | point | RU: CLDR `ru` | space / comma |
| alt | Southern Altai | point | RU: CLDR `ru` | space / comma |
| amc | Amahuaca | comma | PE: CLDR `es_PE` | comma / point |
| ame | Yanesha' | comma | PE: CLDR `es_PE` | comma / point |
| amf | Hamer | comma | ET: CLDR `am` | comma / point |
| ami | Amis | comma | TW: CLDR `zh_Hant` | comma / point |
| an | Aragonese | point | CLDR `an` | point / comma |
| ang | Old English | comma | no longer spoken |  |
| ann | Obolo | comma | NG: CLDR `en_NG` | comma / point |
| aot | Atong | comma | BD: CLDR `bn` | comma / point |
| apw | Western Apache | comma | US: CLDR `en_US` | comma / point |
| arc | Aramaic (Jewish, pointed) | comma | no longer spoken |  |
| arl | Arabela | comma | PE: CLDR `es_PE` | comma / point |
| arn | Mapudungun | point | CL: CLDR `es_CL` | point / comma |
| art-x-navi | Na'vi | comma | as CLDR `en` | comma / point |
| as | Assamese | comma | CLDR `as` | comma / point |
| ast | Asturian | point | CLDR `ast` | point / comma |
| atj | Atikamekw | comma | CA: CLDR `en_CA` | comma / point |
| auc | Waorani | point | EC: CLDR `es_EC` | point / comma |
| av | Avar | point | RU: CLDR `ru` | space / comma |
| avk | Kotava | point | as CLDR `fr` | space / comma |
| awa | Awadhi | comma | IN: CLDR `en_IN` | comma / point |
| ay | Aymara | point | BO: CLDR `es_BO` | point / comma |
| ayo | Ayoreo | point | PY: CLDR `es_PY` | point / comma |
| ba | Bashkir | point | CLDR `ba` | space / comma |
| ban | Balinese | point | ID: CLDR `id` | point / comma |
| bar | Bavarian | point | AT: CLDR `de_AT` | space / comma |
| bba | Baatonum | point | BJ: CLDR `fr_BJ` | space / comma |
| bbc | Toba Batak | point | ID: CLDR `id` | point / comma |
| bbl | Bats | point | GE: CLDR `ka` | space / comma |
| bbn | Uneapa | comma | PG: CLDR `en_PG` | comma / point |
| bci | Baoulé | point | CI: CLDR `fr_CI` | space / comma |
| bcl | Central Bikol | comma | PH: CLDR `en_PH` | comma / point |
| bdq | Bahnar | point | VN: CLDR `vi` | point / comma |
| bdr | West Coast Bajau | comma | MY: CLDR `ms` | comma / point |
| bej | Beja | comma | SD: CLDR `ar_SD` | comma / point |
| bem | Bemba | comma | ZM: CLDR `en_ZM` | comma / point |
| bew | Betawi | point | CLDR `bew` | point / comma |
| bez | Bena | comma | TZ: CLDR `en_TZ` | comma / point |
| bfa | Bari | comma | SS: CLDR `en_SS` | comma / point |
| bgc | Haryanvi | comma | CLDR `bgc` | comma / point |
| bho | Bhojpuri | comma | CLDR `bho` | comma / point |
| bin | Edo | comma | NG: CLDR `en_NG` | comma / point |
| bis | Bislama | comma | VU: CLDR `en_VU` | comma / point |
| bjj | Kannauji | comma | IN: CLDR `en_IN` | comma / point |
| bjn | Banjarese | point | ID: CLDR `id` | point / comma |
| blk | Pa'O | comma | MM: CLDR `my` | comma / point |
| blt | Tai Dam | point | VN: CLDR `vi` | point / comma |
| bm | Bambara | point | ML: CLDR `fr_ML` | space / comma |
| bnt-pro | Proto-Bantu | comma | no longer spoken |  |
| bo | Tibetan | comma | CN: CLDR `zh` | comma / point |
| boa | Bora | comma | PE: CLDR `es_PE` | comma / point |
| bol | Bole | comma | NG: CLDR `en_NG` | comma / point |
| bpy | Bishnupriya | comma | IN: CLDR `en_IN` | comma / point |
| br | Breton | point | CLDR `br` | space / comma |
| brh | Brahui | comma | PK: CLDR `en_PK` | comma / point |
| brx | Bodo | comma | CLDR `brx` | comma / point |
| btm | Mandailing | point | ID: CLDR `id` | point / comma |
| bua | Buryat | point | CLDR `bua` | space / comma |
| buc | Bushi | point | YT: CLDR `fr_YT` | space / comma |
| bug | Buginese | point | ID: CLDR `id` | point / comma |
| bum | Bulu | point | CM: CLDR `fr_CM` | space / comma |
| bxk | Bukusu | comma | KE: CLDR `en_KE` | comma / point |
| byn | Blin | comma | ER: CLDR `ti` | comma / point |
| cab | Garifuna | comma | HN: CLDR `es_HN` | comma / point |
| cak | Kaqchikel | comma | GT: CLDR `es_GT` | comma / point |
| car | Kali'na | point | VE: CLDR `es_VE` | point / comma |
| cas | Tsimaneʼ | point | BO: CLDR `es_BO` | point / comma |
| cbi | Cha'palaa | point | EC: CLDR `es_EC` | point / comma |
| cbk | Chavacano | comma | PH: CLDR `en_PH` | comma / point |
| cbn | Nyah Kur | comma | TH: CLDR `th` | comma / point |
| cbr | Kakataibo | comma | PE: CLDR `es_PE` | comma / point |
| cbs | Cashinahua | comma | PE: CLDR `es_PE` | comma / point |
| cbt | Shawi | comma | PE: CLDR `es_PE` | comma / point |
| cbu | Candoshi-Shapra | comma | PE: CLDR `es_PE` | comma / point |
| cdo | Min Dong | comma | CN: CLDR `zh` | comma / point |
| ce | Chechen | point | RU: CLDR `ru` | space / comma |
| ceb | Cebuano | comma | CLDR `ceb` | comma / point |
| cel-pro | Proto-Celtic | comma | no longer spoken |  |
| cfm | Falam Chin | comma | MM: CLDR `my` | comma / point |
| cgg | Chiga | comma | UG: CLDR `en_UG` | comma / point |
| ch | Chamorro | comma | GU: CLDR `en_GU` | comma / point |
| chj | Ojitlán Chinantec | comma | MX: CLDR `es_MX` | comma / point |
| chk | Chuukese | comma | FM: CLDR `en_FM` | comma / point |
| cho | Choctaw | comma | US: CLDR `en_US` | comma / point |
| chr | Cherokee | comma | CLDR `chr` | comma / point |
| chy | Cheyenne | comma | US: CLDR `en_US` | comma / point |
| cic | Chickasaw | comma | US: CLDR `en_US` | comma / point |
| cjk | Chokwe | point | AO: CLDR `pt_AO` | space / comma |
| cjs | Shor | point | RU: CLDR `ru` | space / comma |
| ckb | Kurdish (Sorani) | comma | CLDR `ckb` | comma / point |
| ckt | Chukchi | point | RU: CLDR `ru` | space / comma |
| cmg | Classical Mongolian | comma | no longer spoken |  |
| cnh | Hakha Chin | comma | MM: CLDR `my` | comma / point |
| cni | Asháninka | comma | PE: CLDR `es_PE` | comma / point |
| cnk | Khumi | comma | MM: CLDR `my` | comma / point |
| co | Corsican | point | CLDR `co` | space / comma |
| cof | Tsafiki | point | EC: CLDR `es_EC` | point / comma |
| cop | Coptic (Bohairic, church) | comma | no longer spoken |  |
| cor | Cornish | comma | GB: CLDR `en_GB` | comma / point |
| cot | Caquinte | comma | PE: CLDR `es_PE` | comma / point |
| cpu | Ashéninka (Pichis) | comma | PE: CLDR `es_PE` | comma / point |
| crh-cyrl | Crimean Tatar (Cyrillic) | point | UA: CLDR `uk` | space / comma |
| crh | Crimean Tatar | point | UA: CLDR `uk` | space / comma |
| cri | Sãotomense | point | ST: CLDR `pt_ST` | space / comma |
| crk | Plains Cree | comma | CLDR `csw` | comma / point |
| crs | Seychelles Creole | point | SC: CLDR `fr_SC` | space / comma |
| crx | Carrier | comma | CA: CLDR `en_CA` | comma / point |
| csb | Kashubian | point | PL: CLDR `pl` | space / comma |
| ctd | Tedim Chin | comma | MM: CLDR `my` | comma / point |
| cu | Old Church Slavonic | point | CLDR `cu` | space / comma |
| cv | Chuvash | point | CLDR `cv` | space / comma |
| cy-south | Welsh (South) | comma | CLDR `cy` | comma / point |
| cy | Welsh | comma | CLDR `cy` | comma / point |
| dag | Dagbani | comma | GH: CLDR `en_GH` | comma / point |
| dak | Dakota | comma | US: CLDR `en_US` | comma / point |
| dar | Dargwa | point | RU: CLDR `ru` | space / comma |
| ddn | Dendi | point | BJ: CLDR `fr_BJ` | space / comma |
| ddo | Tsez | point | RU: CLDR `ru` | space / comma |
| dga | Dagaare | comma | GH: CLDR `en_GH` | comma / point |
| din | Dinka | comma | SS: CLDR `en_SS` | comma / point |
| dje | Zarma | point | NE: CLDR `fr_NE` | space / comma |
| dlm | Dalmatian (Vegliote) | comma | no longer spoken |  |
| dng | Dungan | point | KG: CLDR `ky` | space / comma |
| dnj | Dan | point | CI: CLDR `fr_CI` | space / comma |
| doi | Dogri | comma | CLDR `doi` | comma / point |
| dsb | Lower Sorbian | point | CLDR `dsb` | point / comma |
| dtp | Kadazandusun | comma | MY: CLDR `ms` | comma / point |
| dty | Doteli | comma | NP: CLDR `ne` | comma / point |
| dum | Middle Dutch | comma | no longer spoken |  |
| dv | Dhivehi | comma | MV: CLDR `en_MV` | comma / point |
| dyo | Jola-Fonyi | point | CLDR `dyo` | space / comma |
| dyu | Dyula | point | BF: CLDR `fr_BF` | space / comma |
| dz | Dzongkha | comma | BT: CLDR `en_BT` | comma / point |
| ee | Ewe | comma | CLDR `ee` | comma / point |
| efi | Efik | comma | NG: CLDR `en_NG` | comma / point |
| egl | Emilian | point | IT: CLDR `it` | point / comma |
| egy | Egyptian | comma | no longer spoken |  |
| emk | Eastern Maninkakan | point | GN: CLDR `fr_GN` | space / comma |
| emy | Classic Maya | comma | no longer spoken |  |
| enm | Middle English | comma | no longer spoken |  |
| ese | Ese Ejja | point | BO: CLDR `es_BO` | point / comma |
| ett | Etruscan | comma | no longer spoken |  |
| eu | Basque | point | CLDR `eu` | point / comma |
| eve | Even | point | RU: CLDR `ru` | space / comma |
| evn | Evenki | point | RU: CLDR `ru` | space / comma |
| ext | Extremaduran | point | ES: CLDR `es` | point / comma |
| fa | Persian | comma | CLDR `fa` | comma / point |
| fax | Fala | point | ES: CLDR `es` | point / comma |
| ff | Fula | point | CLDR `ff` | space / comma |
| ffm | Maasina Fulfulde | point | ML: CLDR `fr_ML` | space / comma |
| fj | Fijian | comma | FJ: CLDR `en_FJ` | comma / point |
| fkv | Kven | point | NO: CLDR `nb` | space / comma |
| fo | Faroese | point | CLDR `fo` | point / comma |
| fon | Fon | point | BJ: CLDR `fr_BJ` | space / comma |
| fpe | Pichi | point | GQ: CLDR `es_GQ` | point / comma |
| fro | Old French | comma | no longer spoken |  |
| frp | Arpitan | point | FR: CLDR `fr` | space / comma |
| frr-mooring | North Frisian (Mooring) | point | CLDR `frr` | point / comma |
| frr-sylt | North Frisian (Sylt) | point | CLDR `frr` | point / comma |
| frr | North Frisian | point | CLDR `frr` | point / comma |
| fuq | Central-Eastern Niger Fulfulde | point | NE: CLDR `fr_NE` | space / comma |
| fur | Friulian | point | CLDR `fur` | point / comma |
| fvr | Fur | comma | SD: CLDR `ar_SD` | comma / point |
| fy | West Frisian | point | CLDR `fy` | point / comma |
| ga | Irish | comma | CLDR `ga` | comma / point |
| gaa | Ga | comma | CLDR `gaa` | comma / point |
| gag | Gagauz | point | MD: CLDR `ro_MD` | point / comma |
| gbm | Garhwali | comma | IN: CLDR `en_IN` | comma / point |
| gcr | Guianese Creole | point | GF: CLDR `fr_GF` | space / comma |
| gd | Scottish Gaelic | comma | CLDR `gd` | comma / point |
| gej | Gen | point | TG: CLDR `fr_TG` | space / comma |
| gem-pro | Proto-Germanic | comma | no longer spoken |  |
| gez | Ge'ez | comma | no longer spoken |  |
| gil | Gilbertese | comma | KI: CLDR `en_KI` | comma / point |
| gjn | Gonja | comma | GH: CLDR `en_GH` | comma / point |
| gkp | Guinea Kpelle | point | GN: CLDR `fr_GN` | space / comma |
| gl | Galician | point | CLDR `gl` | space / comma |
| gld | Nanai | point | RU: CLDR `ru` | space / comma |
| glk | Gilaki | comma | IR: CLDR `fa` | comma / point |
| glv | Manx | comma | IM: CLDR `en_IM` | comma / point |
| gmh | Middle High German | comma | no longer spoken |  |
| gml | Middle Low German | comma | no longer spoken |  |
| gmq-pro | Proto-Norse | comma | no longer spoken |  |
| gmy | Mycenaean Greek | comma | no longer spoken |  |
| gn | Guarani | point | CLDR `gn` | point / comma |
| gnw | Western Bolivian Guaraní | point | BO: CLDR `es_BO` | point / comma |
| goh | Old High German | comma | no longer spoken |  |
| gon | Gondi | comma | IN: CLDR `en_IN` | comma / point |
| gor | Gorontalo | point | ID: CLDR `id` | point / comma |
| got | Gothic | comma | no longer spoken |  |
| grc-byz | Byzantine Greek (10th century) | comma | no longer spoken |  |
| grc-koine | Koine Greek (1st century) | comma | no longer spoken |  |
| grc-koine4 | Koine Greek (4th century) | comma | no longer spoken |  |
| grc | Ancient Greek (Attic) | comma | no longer spoken |  |
| gsw | Swiss German | comma | CH: CLDR `de_CH` | apostrophe / point |
| guc | Wayuu | point | CO: CLDR `es_CO` | point / comma |
| gur | Farefare | comma | GH: CLDR `en_GH` | comma / point |
| guu | Yanomamö | point | VE: CLDR `es_VE` | point / comma |
| guw | Gun | point | BJ: CLDR `fr_BJ` | space / comma |
| guz | Gusii | comma | KE: CLDR `en_KE` | comma / point |
| gwc | Gawri | comma | PK: CLDR `en_PK` | comma / point |
| gyr | Guarayu | point | BO: CLDR `es_BO` | point / comma |
| hai | Haida | comma | CA: CLDR `en_CA` | comma / point |
| hak | Hakka | comma | CN: CLDR `zh` | comma / point |
| haw | Hawaiian | comma | US: CLDR `en_US` | comma / point |
| hea | Northern Qiandong Miao | comma | CN: CLDR `zh` | comma / point |
| hif | Fiji Hindi | comma | FJ: CLDR `en_FJ` | comma / point |
| hil | Hiligaynon | comma | PH: CLDR `en_PH` | comma / point |
| hit | Hittite | comma | no longer spoken |  |
| hnd | Southern Hindko | comma | PK: CLDR `en_PK` | comma / point |
| hne | Chhattisgarhi | comma | IN: CLDR `en_IN` | comma / point |
| hni | Hani | comma | CN: CLDR `zh` | comma / point |
| hnj | Green Hmong | comma | US: CLDR `en_US` | comma / point |
| hno | Northern Hindko | comma | PK: CLDR `en_PK` | comma / point |
| hns | Caribbean Hindustani | point | SR: CLDR `nl_SR` | point / comma |
| hoj | Harauti | comma | IN: CLDR `en_IN` | comma / point |
| hop | Hopi | comma | US: CLDR `en_US` | comma / point |
| hrx | Hunsrik | point | CLDR `hrx` | point / comma |
| hsb | Upper Sorbian | point | CLDR `hsb` | point / comma |
| ht | Haitian Creole | point | CLDR `ht` | space / comma |
| hts | Hadza | comma | TZ: CLDR `en_TZ` | comma / point |
| hus | Huastec | comma | MX: CLDR `es_MX` | comma / point |
| huu | Murui Huitoto | comma | PE: CLDR `es_PE` | comma / point |
| ia | Interlingua | point | CLDR `ia` | point / comma |
| iba | Iban | comma | MY: CLDR `ms` | comma / point |
| ibb | Ibibio | comma | NG: CLDR `en_NG` | comma / point |
| idu | Idoma | comma | NG: CLDR `en_NG` | comma / point |
| ie | Interlingue | point | CLDR `ie` | space / comma |
| ig | Igbo | comma | CLDR `ig` | comma / point |
| igl | Igala | comma | NG: CLDR `en_NG` | comma / point |
| ii | Nuosu | comma | CLDR `ii` | comma / point |
| ilo | Ilocano | comma | PH: CLDR `en_PH` | comma / point |
| ine-pro | Proto-Indo-European | comma | no longer spoken |  |
| inh | Ingush | point | RU: CLDR `ru` | space / comma |
| io | Ido | point | as CLDR `eo` | space / comma |
| ipk | Iñupiaq | comma | US: CLDR `en_US` | comma / point |
| is | Icelandic | point | CLDR `is` | point / comma |
| isv | Interslavic | point | as CLDR `pl` | space / comma |
| itc-ola | Old Latin | comma | no longer spoken |  |
| iu | Inuktitut | comma | CA: CLDR `en_CA` | comma / point |
| izh | Ingrian | point | RU: CLDR `ru` | space / comma |
| jam | Jamaican Creole | comma | JM: CLDR `en_JM` | comma / point |
| jbo | Lojban | comma | as CLDR `en` | comma / point |
| jii | Jiiddu | comma | SO: CLDR `so` | comma / point |
| jiv | Shuar | point | EC: CLDR `es_EC` | point / comma |
| jje | Jejueo | comma | KR: CLDR `ko` | comma / point |
| jv-java | Javanese (Aksara Jawa) | point | CLDR `jv` | point / comma |
| jv | Javanese | point | CLDR `jv` | point / comma |
| kaa-cyrl | Karakalpak (Cyrillic) | point | CLDR `kaa` | space / comma |
| kaa | Karakalpak | point | CLDR `kaa` | space / comma |
| kab | Kabyle | point | CLDR `kab` | space / comma |
| kac | Jingpho | comma | MM: CLDR `my` | comma / point |
| kai | Karekare | comma | NG: CLDR `en_NG` | comma / point |
| kaj | Jju | comma | NG: CLDR `en_NG` | comma / point |
| kam | Kamba | comma | KE: CLDR `en_KE` | comma / point |
| kaw | Old Javanese | comma | no longer spoken |  |
| kbd | Kabardian | point | CLDR `kbd` | space / comma |
| kbp | Kabiyè | point | TG: CLDR `fr_TG` | space / comma |
| kcg | Tyap | comma | NG: CLDR `en_NG` | comma / point |
| kde | Makonde | comma | TZ: CLDR `en_TZ` | comma / point |
| kdh | Tem | point | TG: CLDR `fr_TG` | space / comma |
| kea | Cape Verdean Creole | point | CLDR `kea` | space / comma |
| kek | Q'eqchi' | comma | CLDR `kek` | comma / point |
| kfr | Kachhi | comma | IN: CLDR `en_IN` | comma / point |
| kfy | Kumaoni | comma | IN: CLDR `en_IN` | comma / point |
| kge | Komering | point | ID: CLDR `id` | point / comma |
| kgp | Kaingang | point | CLDR `kgp` | point / comma |
| kha | Khasi | comma | IN: CLDR `en_IN` | comma / point |
| khb | Lü | comma | CN: CLDR `zh` | comma / point |
| khn | Khandeshi | comma | IN: CLDR `en_IN` | comma / point |
| ki | Kikuyu | comma | CLDR `ki` | comma / point |
| kix | Khiamniungan Naga | comma | IN: CLDR `en_IN` | comma / point |
| kjh | Khakas | point | RU: CLDR `ru` | space / comma |
| kkh | Khün | comma | MM: CLDR `my` | comma / point |
| kl | Kalaallisut | point | CLDR `kl` | point / comma |
| kld | Gamilaraay | comma | AU: CLDR `en_AU` | comma / point |
| klj | Khalaj | comma | IR: CLDR `fa` | comma / point |
| kln | Kalenjin | comma | KE: CLDR `en_KE` | comma / point |
| kmb | Kimbundu | point | AO: CLDR `pt_AO` | space / comma |
| koi | Komi-Permyak | point | RU: CLDR `ru` | space / comma |
| kok | Konkani | comma | CLDR `kok` | comma / point |
| kon | Kongo | point | CD: CLDR `fr_CD` | space / comma |
| koo | Konzo | comma | UG: CLDR `en_UG` | comma / point |
| kpe | Liberia Kpelle | comma | LR: CLDR `en_LR` | comma / point |
| kpy | Koryak | point | RU: CLDR `ru` | space / comma |
| kqn | Kaonde | comma | ZM: CLDR `en_ZM` | comma / point |
| kqs | Northern Kissi | point | GN: CLDR `fr_GN` | space / comma |
| krc | Karachay-Balkar | point | RU: CLDR `ru` | space / comma |
| kri | Krio | comma | SL: CLDR `en_SL` | comma / point |
| krl | Karelian | point | RU: CLDR `ru` | space / comma |
| kru | Kurukh | comma | IN: CLDR `en_IN` | comma / point |
| ks | Kashmiri | comma | CLDR `ks` | ، / point |
| ksb | Shambala | comma | TZ: CLDR `en_TZ` | comma / point |
| ksh | Kölsch | point | CLDR `ksh` | space / comma |
| ksw | S'gaw Karen | comma | MM: CLDR `my` | comma / point |
| ktu | Kituba | point | CD: CLDR `fr_CD` | space / comma |
| ku | Kurdish (Kurmanji) | point | CLDR `ku` | point / comma |
| kum | Kumyk | point | RU: CLDR `ru` | space / comma |
| kus | Kusaal | comma | GH: CLDR `en_GH` | comma / point |
| kv | Komi-Zyrian | point | RU: CLDR `ru` | space / comma |
| kwi | Awa Pit | point | CO: CLDR `es_CO` | point / comma |
| kwk | Kwak'wala | comma | CA: CLDR `en_CA` | comma / point |
| kxd | Brunei Malay | point | BN: CLDR `ms_BN` | point / comma |
| kxm | Northern Khmer | comma | TH: CLDR `th` | comma / point |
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
| lia | West-Central Limba | comma | SL: CLDR `en_SL` | comma / point |
| lif | Limbu | comma | NP: CLDR `ne` | comma / point |
| lij | Ligurian | point | CLDR `lij` | point / comma |
| lis | Lisu | comma | CN: CLDR `zh` | comma / point |
| liv | Livonian | point | LV: CLDR `lv` | space / comma |
| ljp | Lampung Api | point | ID: CLDR `id` | point / comma |
| lkt | Lakota | comma | US: CLDR `en_US` | comma / point |
| lld | Ladin | point | CLDR `lld` | point / comma |
| lmo | Lombard | point | CLDR `lmo` | apostrophe / comma |
| ln | Lingala | point | CLDR `ln` | point / comma |
| lns | Lamnso' | point | CM: CLDR `fr_CM` | space / comma |
| lob | Lobi | point | BF: CLDR `fr_BF` | space / comma |
| lot | Otuho | comma | SS: CLDR `en_SS` | comma / point |
| lou | Louisiana Creole | comma | US: CLDR `en_US` | comma / point |
| loz | Lozi | comma | ZM: CLDR `en_ZM` | comma / point |
| lsi | Lacid | comma | MM: CLDR `my` | comma / point |
| lsm | Saamia | comma | UG: CLDR `en_UG` | comma / point |
| ltg | Latgalian | point | CLDR `ltg` | space / comma |
| lua | Luba-Lulua | point | CD: CLDR `fr_CD` | space / comma |
| lub | Luba-Katanga | point | CLDR `lu` | point / comma |
| lue | Luvale | comma | ZM: CLDR `en_ZM` | comma / point |
| lun | Lunda | comma | ZM: CLDR `en_ZM` | comma / point |
| luo | Luo | comma | KE: CLDR `en_KE` | comma / point |
| lus | Mizo | comma | IN: CLDR `en_IN` | comma / point |
| lut | Lushootseed | comma | US: CLDR `en_US` | comma / point |
| luy | Luyia | comma | KE: CLDR `en_KE` | comma / point |
| lwl | Eastern Lawa | comma | TH: CLDR `th` | comma / point |
| lzz | Laz | point | TR: CLDR `tr` | point / comma |
| mad | Madurese | point | ID: CLDR `id` | point / comma |
| mag | Magahi | comma | IN: CLDR `en_IN` | comma / point |
| mah | Marshallese | comma | MH: CLDR `en_MH` | comma / point |
| mai | Maithili | comma | CLDR `mai` | comma / point |
| mak | Makassarese | point | ID: CLDR `id` | point / comma |
| mam | Mam | comma | GT: CLDR `es_GT` | comma / point |
| map-pro | Proto-Austronesian | comma | no longer spoken |  |
| mas | Maasai | comma | KE: CLDR `en_KE` | comma / point |
| maz | Central Mazahua | comma | MX: CLDR `es_MX` | comma / point |
| mcd | Sharanahua | comma | PE: CLDR `es_PE` | comma / point |
| mcf | Matsés | comma | PE: CLDR `es_PE` | comma / point |
| mch | Ye'kwana | point | VE: CLDR `es_VE` | point / comma |
| mdf | Moksha | point | RU: CLDR `ru` | space / comma |
| mdh | Maguindanaon | comma | PH: CLDR `en_PH` | comma / point |
| men | Mende | comma | SL: CLDR `en_SL` | comma / point |
| mer | Meru | comma | KE: CLDR `en_KE` | comma / point |
| mey | Hassaniyya Arabic | point | DZ: CLDR `fr_DZ` | space / comma |
| mfe | Mauritian Creole | comma | MU: CLDR `en_MU` | comma / point |
| mfq | Moba | point | TG: CLDR `fr_TG` | space / comma |
| mg | Malagasy | point | MG: CLDR `fr_MG` | space / comma |
| mga | Middle Irish | comma | no longer spoken |  |
| mgh | Makhuwa-Meetto | point | CLDR `mgh` | point / comma |
| mhr | Meadow Mari | point | RU: CLDR `ru` | space / comma |
| mi | Māori | comma | CLDR `mi` | comma / point |
| mic | Mi'kmaq | comma | CA: CLDR `en_CA` | comma / point |
| min | Minangkabau | point | ID: CLDR `id` | point / comma |
| miq | Miskito | comma | NI: CLDR `es_NI` | comma / point |
| mnc | Manchu | comma | CN: CLDR `zh` | comma / point |
| mni | Meitei | comma | CLDR `mni` | comma / point |
| mns | Northern Mansi | point | RU: CLDR `ru` | space / comma |
| mnw | Mon | comma | MM: CLDR `my` | comma / point |
| moh | Mohawk | comma | CA: CLDR `en_CA` | comma / point |
| mor | Moro | comma | SD: CLDR `ar_SD` | comma / point |
| mos | Mooré | point | BF: CLDR `fr_BF` | space / comma |
| mqs | West Makian | point | ID: CLDR `id` | point / comma |
| mrj | Hill Mari | point | RU: CLDR `ru` | space / comma |
| mt | Maltese | comma | CLDR `mt` | comma / point |
| mto | Totontepec Mixe | comma | MX: CLDR `es_MX` | comma / point |
| mtq | Muong | point | VN: CLDR `vi` | point / comma |
| mtr | Mewari | comma | IN: CLDR `en_IN` | comma / point |
| mus | Muscogee | comma | US: CLDR `en_US` | comma / point |
| mwl | Mirandese | point | PT: CLDR `pt_PT` | space / comma |
| mww | White Hmong | comma | US: CLDR `en_US` | comma / point |
| mxc | Manyika | comma | ZW: CLDR `en_ZW` | comma / point |
| mxv | Metlatónoc Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| myv | Erzya | point | RU: CLDR `ru` | space / comma |
| myx | Masaba | comma | UG: CLDR `en_UG` | comma / point |
| mzi | Ixcatlán Mazatec | comma | MX: CLDR `es_MX` | comma / point |
| nan | Min Nan | comma | CN: CLDR `zh` | comma / point |
| nap | Neapolitan | point | IT: CLDR `it` | point / comma |
| nba | Nyemba | point | AO: CLDR `pt_AO` | space / comma |
| nci | Classical Nahuatl | comma | no longer spoken |  |
| ndc | Ndau | point | MZ: CLDR `pt_MZ` | space / comma |
| nde | Northern Ndebele | comma | ZW: CLDR `en_ZW` | comma / point |
| ndo | Ndonga | comma | NA: CLDR `en_NA` | comma / point |
| nds | Low German | point | CLDR `nds` | point / comma |
| new | Newar | comma | NP: CLDR `ne` | comma / point |
| ngh | Nǀuu | point | ZA: CLDR `en_ZA` | space / comma |
| ngl | Lomwe | point | MZ: CLDR `pt_MZ` | space / comma |
| nhg | Tetelcingo Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhi | Zacatlán-Ahuacatlán-Tepetzintla Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhn | Central Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhx | Isthmus Nahuatl (Mecayapan) | comma | MX: CLDR `es_MX` | comma / point |
| nia | Nias | point | ID: CLDR `id` | point / comma |
| nij | Ngaju | point | ID: CLDR `id` | point / comma |
| nio | Nganasan | point | RU: CLDR `ru` | space / comma |
| niu | Niuean | comma | NU: CLDR `en_NU` | comma / point |
| niv | Nivkh | point | RU: CLDR `ru` | space / comma |
| njo | Ao Naga | comma | IN: CLDR `en_IN` | comma / point |
| nku | Bouna Kulango | point | CI: CLDR `fr_CI` | space / comma |
| nmy | Namuyi | comma | CN: CLDR `zh` | comma / point |
| nn | Norwegian Nynorsk | point | CLDR `nn` | space / comma |
| nod | Northern Thai | comma | TH: CLDR `th` | comma / point |
| noe | Nimadi | comma | IN: CLDR `en_IN` | comma / point |
| nog | Nogai | point | RU: CLDR `ru` | space / comma |
| non-runr | Old Norse (Younger Futhark) | comma | no longer spoken |  |
| non | Old Norse | comma | no longer spoken |  |
| not | Nomatsiguenga | comma | PE: CLDR `es_PE` | comma / point |
| nov | Novial | point | as CLDR `eo` | space / comma |
| nqo | N'Ko | comma | CLDR `nqo` | ، / point |
| nr | Southern Ndebele | point | CLDR `nr` | space / comma |
| nrf | Jèrriais | comma | JE: CLDR `en_JE` | comma / point |
| nso | Northern Sotho | comma | CLDR `nso` | comma / point |
| nup | Nupe | comma | NG: CLDR `en_NG` | comma / point |
| nv | Navajo | comma | US: CLDR `en_US` | comma / point |
| ny | Chichewa | comma | MW: CLDR `en_MW` | comma / point |
| nym | Nyamwezi | comma | TZ: CLDR `en_TZ` | comma / point |
| nyn | Nyankole | comma | UG: CLDR `en_UG` | comma / point |
| nzi | Nzema | comma | GH: CLDR `en_GH` | comma / point |
| oaa | Uilta | point | RU: CLDR `ru` | space / comma |
| oc | Occitan | point | CLDR `oc` | space / comma |
| ofs | Old Frisian | comma | no longer spoken |  |
| oj | Ojibwe | comma | CA: CLDR `en_CA` | comma / point |
| ojp | Old Japanese | comma | no longer spoken |  |
| oki | Okiek | comma | KE: CLDR `en_KE` | comma / point |
| okm | Middle Korean | comma | no longer spoken |  |
| olo | Livvi | point | RU: CLDR `ru` | space / comma |
| one | Oneida | comma | CA: CLDR `en_CA` | comma / point |
| ood | O'odham | comma | US: CLDR `en_US` | comma / point |
| or | Odia | comma | CLDR `or` | comma / point |
| orv | Old East Slavic | comma | no longer spoken |  |
| os | Ossetian | point | CLDR `os` | space / comma |
| osa | Osage | comma | US: CLDR `en_US` | comma / point |
| osc | Oscan | comma | no longer spoken |  |
| osp | Old Spanish | comma | no longer spoken |  |
| osx | Old Saxon | comma | no longer spoken |  |
| ote | Mezquital Otomi | comma | MX: CLDR `es_MX` | comma / point |
| pag | Pangasinan | comma | PH: CLDR `en_PH` | comma / point |
| pal | Middle Persian | comma | no longer spoken |  |
| pam | Kapampangan | comma | PH: CLDR `en_PH` | comma / point |
| pap | Papiamento | point | CW: CLDR `nl_CW` | point / comma |
| pau | Palauan | comma | PW: CLDR `en_PW` | comma / point |
| pbb | Nasa Yuwe | point | CO: CLDR `es_CO` | point / comma |
| pcc | Bouyei | comma | CN: CLDR `zh` | comma / point |
| pcd | Picard | point | FR: CLDR `fr` | space / comma |
| pcm | Nigerian Pidgin | comma | CLDR `pcm` | comma / point |
| pdc | Pennsylvania German | comma | US: CLDR `en_US` | comma / point |
| peo | Old Persian | comma | no longer spoken |  |
| pfl | Palatine German | point | DE: CLDR `de` | point / comma |
| pga | Juba Arabic | comma | SS: CLDR `en_SS` | comma / point |
| pgd | Gandhari | comma | no longer spoken |  |
| phl | Palula | comma | PK: CLDR `en_PK` | comma / point |
| pis | Pijin | comma | SB: CLDR `en_SB` | comma / point |
| piu | Pintupi-Luritja | comma | AU: CLDR `en_AU` | comma / point |
| pli | Pali | comma | GB: CLDR `en_GB` | comma / point |
| pms | Piedmontese | point | CLDR `pms` | point / comma |
| pmy | Papuan Malay | point | ID: CLDR `id` | point / comma |
| pnb | Western Punjabi | comma | PK: CLDR `en_PK` | comma / point |
| pnt | Pontic | point | GR: CLDR `el` | point / comma |
| pon | Pohnpeian | comma | FM: CLDR `en_FM` | comma / point |
| pov | Upper Guinea Crioulo | point | GW: CLDR `pt_GW` | space / comma |
| pox | Polabian | comma | no longer spoken |  |
| poz-pro | Proto-Malayo-Polynesian | comma | no longer spoken |  |
| ppl | Nawat (Pipil) | comma | SV: CLDR `es_SV` | comma / point |
| pqm | Maliseet-Passamaquoddy | comma | CA: CLDR `en_CA` | comma / point |
| pwn | Paiwan | comma | TW: CLDR `zh_Hant` | comma / point |
| pwo | Pwo Karen | comma | MM: CLDR `my` | comma / point |
| qu | Quechua | comma | CLDR `qu` | comma / point |
| quc | K'iche' | comma | CLDR `quc` | comma / point |
| qug | Chimborazo Kichwa | point | EC: CLDR `es_EC` | point / comma |
| qui | Quileute | comma | US: CLDR `en_US` | comma / point |
| qul | North Bolivian Quechua | point | BO: CLDR `es_BO` | point / comma |
| quy | Ayacucho Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qva | Ambo-Pasco Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvc | Cajamarca Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvh | Huamalíes Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvm | Margos-Yarowilca-Lauricocha Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvn | North Junín Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qwh | Huaylas Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qxn | Northern Conchucos Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qya | Quenya | comma | as CLDR `en` | comma / point |
| raj | Rajasthani | comma | CLDR `raj` | comma / point |
| rap | Rapa Nui | point | CL: CLDR `es_CL` | point / comma |
| rar | Cook Islands Māori | comma | CK: CLDR `en_CK` | comma / point |
| rej | Rejang | point | ID: CLDR `id` | point / comma |
| rgn | Romagnol | point | IT: CLDR `it` | point / comma |
| rhg | Rohingya | comma | MM: CLDR `my` | comma / point |
| rif | Tarifit | point | CLDR `rif` | space / comma |
| rki | Rakhine | comma | MM: CLDR `my` | comma / point |
| rm | Romansh | point | CLDR `rm` | space / comma |
| rmn | Balkan Romani | point | RS: CLDR `sr` | point / comma |
| rmy | Vlax Romani | point | RO: CLDR `ro` | point / comma |
| rng | Ronga | point | MZ: CLDR `pt_MZ` | space / comma |
| rsk | Pannonian Rusyn | point | RS: CLDR `sr` | point / comma |
| rue | Rusyn | point | UA: CLDR `uk` | space / comma |
| run | Rundi | point | CLDR `rn` | point / comma |
| rup | Aromanian | point | RO: CLDR `ro` | point / comma |
| rut | Rutul | point | RU: CLDR `ru` | space / comma |
| sa | Sanskrit | comma | CLDR `sa` | comma / point |
| sah | Yakut | point | CLDR `sah` | space / comma |
| sas | Sasak | point | ID: CLDR `id` | point / comma |
| sat | Santali | comma | CLDR `sat` | comma / point |
| sc | Sardinian | point | CLDR `sc` | point / comma |
| sce | Dongxiang | comma | CN: CLDR `zh` | comma / point |
| sck | Sadri | comma | IN: CLDR `en_IN` | comma / point |
| scn | Sicilian | point | CLDR `scn` | point / comma |
| sco | Scots | comma | GB: CLDR `en_GB` | comma / point |
| sdc | Sassarese | point | IT: CLDR `it` | point / comma |
| sdh | Southern Kurdish | comma | IR: CLDR `fa` | comma / point |
| se | Northern Sámi | point | CLDR `se` | space / comma |
| sef | Cebaara Senoufo | point | CI: CLDR `fr_CI` | space / comma |
| seh | Sena | point | CLDR `seh` | point / comma |
| sem-pro | Proto-Semitic | comma | no longer spoken |  |
| sey | Secoya | point | EC: CLDR `es_EC` | point / comma |
| sg | Sango | point | CLDR `sg` | point / comma |
| sga | Old Irish | comma | no longer spoken |  |
| sgs | Samogitian | point | LT: CLDR `lt` | space / comma |
| shi | Tashelhit | point | CLDR `shi` | space / comma |
| shk | Shilluk | comma | SS: CLDR `en_SS` | comma / point |
| shn | Shan | comma | CLDR `shn` | comma / point |
| shp | Shipibo-Konibo | comma | PE: CLDR `es_PE` | comma / point |
| sid | Sidaama | comma | ET: CLDR `am` | comma / point |
| sjd | Kildin Sámi | point | RU: CLDR `ru` | space / comma |
| sjn | Sindarin | comma | as CLDR `en` | comma / point |
| sjs | Senhaja de Srair | point | MA: CLDR `fr_MA` | point / comma |
| skr | Saraiki | comma | PK: CLDR `en_PK` | comma / point |
| sla-pro | Proto-Slavic | comma | no longer spoken |  |
| slr | Salar | comma | CN: CLDR `zh` | comma / point |
| sm | Samoan | comma | WS: CLDR `en_WS` | comma / point |
| sma | South Sámi | point | SE: CLDR `sv` | space / comma |
| smj | Lule Sámi | point | SE: CLDR `sv` | space / comma |
| smn | Inari Sámi | point | CLDR `smn` | space / comma |
| sms | Skolt Sámi | point | FI: CLDR `fi` | space / comma |
| snd | Sindhi | comma | CLDR `sd` | comma / point |
| snk | Soninke | point | ML: CLDR `fr_ML` | space / comma |
| so | Somali | comma | CLDR `so` | comma / point |
| sog | Sogdian | comma | no longer spoken |  |
| srn | Sranan Tongo | point | SR: CLDR `nl_SR` | point / comma |
| srq | Sirionó | point | BO: CLDR `es_BO` | point / comma |
| srr | Serer | point | SN: CLDR `fr_SN` | space / comma |
| srs | Tsuut'ina | comma | CA: CLDR `en_CA` | comma / point |
| ss | Swati | point | CLDR `ss` | space / comma |
| st | Southern Sotho | comma | CLDR `st` | comma / point |
| stq | Saterland Frisian | point | DE: CLDR `de` | point / comma |
| su | Sundanese | point | CLDR `su` | point / comma |
| suk | Sukuma | comma | TZ: CLDR `en_TZ` | comma / point |
| sus | Susu | point | GN: CLDR `fr_GN` | space / comma |
| sux | Sumerian | comma | no longer spoken |  |
| sva | Svan | point | GE: CLDR `ka` | space / comma |
| swb | Maore Comorian | point | YT: CLDR `fr_YT` | space / comma |
| swv | Shekhawati | comma | IN: CLDR `en_IN` | comma / point |
| syc | Classical Syriac | comma | no longer spoken |  |
| syl | Sylheti | comma | BD: CLDR `bn` | comma / point |
| szl | Silesian | point | CLDR `szl` | space / comma |
| szy | Sakizaya | comma | TW: CLDR `zh_Hant` | comma / point |
| tab | Tabasaran | point | RU: CLDR `ru` | space / comma |
| taj | Eastern Tamang | comma | NP: CLDR `ne` | comma / point |
| tay | Atayal | comma | TW: CLDR `zh_Hant` | comma / point |
| tbz | Ditammari | point | BJ: CLDR `fr_BJ` | space / comma |
| tca | Ticuna | point | BR: CLDR `pt_BR` | point / comma |
| tcy | Tulu | comma | IN: CLDR `en_IN` | comma / point |
| tdd | Tai Nüa | comma | CN: CLDR `zh` | comma / point |
| tdt | Tetun Dili | point | TL: CLDR `pt_TL` | space / comma |
| tem | Temne | comma | SL: CLDR `en_SL` | comma / point |
| teo | Teso | comma | UG: CLDR `en_UG` | comma / point |
| tet | Tetum | point | TL: CLDR `pt_TL` | space / comma |
| tew | Tewa | comma | US: CLDR `en_US` | comma / point |
| tft | Ternate | point | ID: CLDR `id` | point / comma |
| tg | Tajik | point | CLDR `tg` | space / comma |
| tig | Tigre | comma | ER: CLDR `ti` | comma / point |
| tiv | Tiv | comma | NG: CLDR `en_NG` | comma / point |
| tji | Northern Tujia | comma | CN: CLDR `zh` | comma / point |
| tk | Turkmen | point | CLDR `tk` | space / comma |
| tkl | Tokelauan | comma | TK: CLDR `en_TK` | comma / point |
| tkr | Tsakhur | point | AZ: CLDR `az` | point / comma |
| tlh | Klingon | comma | as CLDR `en` | comma / point |
| tli | Tlingit | comma | US: CLDR `en_US` | comma / point |
| tly | Talysh | point | AZ: CLDR `az` | point / comma |
| tmh | Tamashek | point | NE: CLDR `fr_NE` | space / comma |
| tn | Tswana | comma | CLDR `tn` | comma / point |
| tna | Tacana | point | BO: CLDR `es_BO` | point / comma |
| to | Tongan | comma | CLDR `to` | space / point |
| tob | Toba | point | AR: CLDR `es_AR` | point / comma |
| toi | Tonga (Zambia) | comma | ZM: CLDR `en_ZM` | comma / point |
| toj | Tojolabal | comma | MX: CLDR `es_MX` | comma / point |
| tok | Toki Pona | point | CLDR `tok` | space / comma |
| top | Papantla Totonac | comma | MX: CLDR `es_MX` | comma / point |
| tpi | Tok Pisin | comma | PG: CLDR `en_PG` | comma / point |
| tpw | Old Tupi | comma | no longer spoken |  |
| trk-pro | Proto-Turkic | comma | no longer spoken |  |
| tru | Turoyo | point | TR: CLDR `tr` | point / comma |
| trv | Seediq | comma | TW: CLDR `zh_Hant` | comma / point |
| ts | Tsonga | point | CLDR `ts` | space / comma |
| tsg | Tausug | comma | PH: CLDR `en_PH` | comma / point |
| tsz | Purepecha | comma | MX: CLDR `es_MX` | comma / point |
| tt-latn | Tatar (Latin script) | point | CLDR `tt` | space / comma |
| tt | Tatar | point | CLDR `tt` | space / comma |
| ttj | Tooro | comma | UG: CLDR `en_UG` | comma / point |
| tum | Tumbuka | comma | MW: CLDR `en_MW` | comma / point |
| tvl | Tuvaluan | comma | TV: CLDR `en_TV` | comma / point |
| twf | Northern Tiwa | comma | US: CLDR `en_US` | comma / point |
| txb | Tocharian B | comma | no longer spoken |  |
| ty | Tahitian | point | PF: CLDR `fr_PF` | space / comma |
| tyv | Tuvan | comma | CLDR `tyv` | space / point |
| tzh | Tzeltal | comma | MX: CLDR `es_MX` | comma / point |
| tzm | Central Atlas Tamazight | point | CLDR `tzm` | space / comma |
| tzo | Tzotzil | comma | MX: CLDR `es_MX` | comma / point |
| uby | Ubykh | comma | no longer spoken |  |
| udi | Udi | point | RU: CLDR `ru` | space / comma |
| udm | Udmurt | point | RU: CLDR `ru` | space / comma |
| udu | Uduk | comma | SD: CLDR `ar_SD` | comma / point |
| ug-latn | Uyghur (Latin script) | comma | CLDR `ug` | comma / point |
| ug | Uyghur | comma | CLDR `ug` | comma / point |
| umb | Umbundu | point | AO: CLDR `pt_AO` | space / comma |
| unr | Mundari | comma | IN: CLDR `en_IN` | comma / point |
| ur | Urdu | comma | CLDR `ur` | comma / point |
| ura | Urarina | comma | PE: CLDR `es_PE` | comma / point |
| urj-fin-pro | Proto-Finnic | comma | no longer spoken |  |
| urj-pro | Proto-Uralic | comma | no longer spoken |  |
| urk | Urak Lawoi' | comma | TH: CLDR `th` | comma / point |
| vai | Vai | comma | LR: CLDR `en_LR` | comma / point |
| ve | Venda | point | CLDR `ve` | space / comma |
| vec | Venetian | point | CLDR `vec` | space / comma |
| vep | Veps | point | RU: CLDR `ru` | space / comma |
| vls | West Flemish | point | BE: CLDR `fr_BE` | space / comma |
| vmw | Makhuwa | point | CLDR `vmw` | point / comma |
| vo | Volapük | point | as CLDR `eo` | space / comma |
| vot | Votic | point | RU: CLDR `ru` | space / comma |
| vro | Võro | point | EE: CLDR `et` | space / comma |
| wa | Walloon | point | BE: CLDR `fr_BE` | space / comma |
| wal | Wolaytta | comma | ET: CLDR `am` | comma / point |
| war | Waray | comma | PH: CLDR `en_PH` | comma / point |
| wau | Wauja | point | BR: CLDR `pt_BR` | point / comma |
| wiy | Wiyot | comma | US: CLDR `en_US` | comma / point |
| wlm | Middle Welsh | comma | no longer spoken |  |
| wo | Wolof | point | CLDR `wo` | point / comma |
| wwa | Waama | point | BJ: CLDR `fr_BJ` | space / comma |
| xal | Kalmyk | point | RU: CLDR `ru` | space / comma |
| xbc | Bactrian | comma | no longer spoken |  |
| xcl | Classical Armenian | comma | no longer spoken |  |
| xkz | Kurtöp | comma | BT: CLDR `en_BT` | comma / point |
| xlc | Lycian | comma | no longer spoken |  |
| xld | Lydian | comma | no longer spoken |  |
| xlu | Luwian | comma | no longer spoken |  |
| xmf | Mingrelian | point | GE: CLDR `ka` | space / comma |
| xnr | Kangri | comma | CLDR `xnr` | comma / point |
| xog | Soga | comma | UG: CLDR `en_UG` | comma / point |
| xsl | Slavey | comma | CA: CLDR `en_CA` | comma / point |
| xsm | Kasem | comma | GH: CLDR `en_GH` | comma / point |
| xtg | Gaulish | comma | no longer spoken |  |
| xto | Tocharian A | comma | no longer spoken |  |
| xty | Yoloxóchitl Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| xum | Umbrian | comma | no longer spoken |  |
| yad | Yagua | comma | PE: CLDR `es_PE` | comma / point |
| yao | Yao | point | MZ: CLDR `pt_MZ` | space / comma |
| yap | Yapese | comma | FM: CLDR `en_FM` | comma / point |
| ybi | Yamphu | comma | NP: CLDR `ne` | comma / point |
| ykg | Tundra Yukaghir | point | RU: CLDR `ru` | space / comma |
| ymm | Maay | comma | SO: CLDR `so` | comma / point |
| yo | Yoruba | comma | CLDR `yo` | comma / point |
| yrk | Tundra Nenets | point | RU: CLDR `ru` | space / comma |
| yrl | Nheengatu | point | CLDR `yrl` | point / comma |
| yua | Yucatec Maya | comma | MX: CLDR `es_MX` | comma / point |
| yux | Southern Yukaghir | point | RU: CLDR `ru` | space / comma |
| yuz | Yurakaré | point | BO: CLDR `es_BO` | point / comma |
| za | Zhuang | comma | CLDR `za` | comma / point |
| zai | Isthmus Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zdj | Ngazidja Comorian | point | KM: CLDR `fr_KM` | space / comma |
| zea | Zeelandic | point | NL: CLDR `nl` | point / comma |
| zgh | Standard Moroccan Amazigh | point | CLDR `zgh` | space / comma |
| zlw-opl | Old Polish | comma | no longer spoken |  |
| zro | Sápara | point | EC: CLDR `es_EC` | point / comma |
| ztu | Güilá Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zun | Zuni | comma | US: CLDR `en_US` | comma / point |
| zyb | Yongbei Zhuang | comma | CN: CLDR `zh` | comma / point |
| zza | Zazaki | point | TR: CLDR `tr` | point / comma |
