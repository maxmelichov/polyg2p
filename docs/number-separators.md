# Thousands and decimal signs of the rule files

Written by `tools/number_separators.py`; do not edit by hand.

A number with two or more separators of one kind between groups of three (1,250,000 or 1.250.000) is a whole number in every
language. A single one follows the convention of the file: where the thousands sign is the comma (`thousands = ,` in the header)
1,250 is a thousand two hundred and fifty and 1.250 a decimal; where it is the point it is the other way round. 1,5 and 1.5 are
decimals everywhere.

1056 files take the comma, 577 the point (or a space). Source: the number symbols of the Unicode CLDR (decimal sign point: comma
file). Where CLDR has no data for the language it is the CLDR locale of its country, in the language most text is written in
there; a language that is no longer spoken takes the comma. The last column has the thousands and the decimal sign of the CLDR
locale. A second script of a language (`spelling_of`) is read by that language and is not listed.

| code | language | thousands | why | CLDR signs |
|---|---|---|---|---|
| aa | Afar | comma | ET: CLDR `am` | comma / point |
| aae | Arbëresh | point | IT: CLDR `it` | point / comma |
| aak | Ankave | comma | PG: CLDR `en_PG` | comma / point |
| aau | Abau | comma | PG: CLDR `en_PG` | comma / point |
| aaz | Amarasi | point | ID: CLDR `id` | point / comma |
| ab | Abkhaz | point | CLDR `ab` | space / comma |
| abi | Abidji | point | CI: CLDR `fr_CI` | space / comma |
| abl | Lampung Nyo | point | ID: CLDR `id` | point / comma |
| abp | Abellen Ayta | comma | PH: CLDR `en_PH` | comma / point |
| abq | Abaza | point | RU: CLDR `ru` | space / comma |
| abs | Ambonese Malay | point | ID: CLDR `id` | point / comma |
| abt | Ambulas | comma | PG: CLDR `en_PG` | comma / point |
| abx | Inabaknon | comma | PH: CLDR `en_PH` | comma / point |
| aby | Aneme Wake | comma | PG: CLDR `en_PG` | comma / point |
| aca | Achagua | point | CO: CLDR `es_CO` | point / comma |
| ace | Acehnese | point | ID: CLDR `id` | point / comma |
| acf | Saint Lucian Creole | comma | LC: CLDR `en_LC` | comma / point |
| ach | Acholi | comma | UG: CLDR `en_UG` | comma / point |
| acr | Achi | comma | GT: CLDR `es_GT` | comma / point |
| acu | Achuar-Shiwiar | point | EC: CLDR `es_EC` | point / comma |
| ada | Adangme | comma | GH: CLDR `en_GH` | comma / point |
| adj | Adioukrou | point | CI: CLDR `fr_CI` | space / comma |
| adt | Adnyamathanha | comma | AU: CLDR `en_AU` | comma / point |
| ady | Adyghe | point | CLDR `ady` | space / comma |
| adz | Adzera | comma | PG: CLDR `en_PG` | comma / point |
| ae | Avestan | comma | no longer spoken |  |
| aer | Eastern Arrernte | comma | AU: CLDR `en_AU` | comma / point |
| aey | Amele | comma | PG: CLDR `en_PG` | comma / point |
| agd | Agarabi | comma | PG: CLDR `en_PG` | comma / point |
| agg | Angor | comma | PG: CLDR `en_PG` | comma / point |
| agn | Agutaynen | comma | PH: CLDR `en_PH` | comma / point |
| agq | Aghem | point | CLDR `agq` | space / comma |
| agr | Awajún | comma | PE: CLDR `es_PE` | comma / point |
| agt | Central Cagayan Agta | comma | PH: CLDR `en_PH` | comma / point |
| agu | Awakateko | comma | GT: CLDR `es_GT` | comma / point |
| agx | Aghul | point | RU: CLDR `ru` | space / comma |
| aia | Arosi | comma | SB: CLDR `en_SB` | comma / point |
| aii | Assyrian Neo-Aramaic | comma | CLDR `syr` | comma / point |
| ain | Ainu | comma | JP: CLDR `ja` | comma / point |
| ajg | Aja | point | BJ: CLDR `fr_BJ` | space / comma |
| ak | Akan | comma | CLDR `ak` | comma / point |
| akk | Akkadian | comma | no longer spoken |  |
| akp | Siwu | comma | GH: CLDR `en_GH` | comma / point |
| ale | Aleut | comma | US: CLDR `en_US` | comma / point |
| aln | Gheg Albanian | point | XK: CLDR `sq_XK` | space / comma |
| alq | Algonquin | comma | CA: CLDR `en_CA` | comma / point |
| alr | Alutor | point | RU: CLDR `ru` | space / comma |
| alt | Southern Altai | point | RU: CLDR `ru` | space / comma |
| alw | Alaba | comma | ET: CLDR `am` | comma / point |
| aly | Alyawarr | comma | AU: CLDR `en_AU` | comma / point |
| amc | Amahuaca | comma | PE: CLDR `es_PE` | comma / point |
| ame | Yanesha' | comma | PE: CLDR `es_PE` | comma / point |
| amf | Hamer | comma | ET: CLDR `am` | comma / point |
| ami | Amis | comma | TW: CLDR `zh_Hant` | comma / point |
| amk | Ambai | point | ID: CLDR `id` | point / comma |
| amn | Amanab | comma | PG: CLDR `en_PG` | comma / point |
| amr | Amarakaeri | comma | PE: CLDR `es_PE` | comma / point |
| amu | Guerrero Amuzgo | comma | MX: CLDR `es_MX` | comma / point |
| amx | Anmatyerr | comma | AU: CLDR `en_AU` | comma / point |
| an | Aragonese | point | CLDR `an` | point / comma |
| anc | Ngas | comma | NG: CLDR `en_NG` | comma / point |
| ang | Old English | comma | no longer spoken |  |
| anh | Nend | comma | PG: CLDR `en_PG` | comma / point |
| ank | Goemai | comma | NG: CLDR `en_NG` | comma / point |
| ann | Obolo | comma | NG: CLDR `en_NG` | comma / point |
| anp | Angika | comma | IN: CLDR `en_IN` | comma / point |
| anu | Anuak | comma | ET: CLDR `am` | comma / point |
| any | Anyin | point | CI: CLDR `fr_CI` | space / comma |
| aoi | Anindilyakwa | comma | AU: CLDR `en_AU` | comma / point |
| aom | Ömie | comma | PG: CLDR `en_PG` | comma / point |
| aot | Atong | comma | BD: CLDR `bn` | comma / point |
| aoz | Uab Meto | point | ID: CLDR `id` | point / comma |
| apb | Sa'a | comma | SB: CLDR `en_SB` | comma / point |
| app | Apma | comma | VU: CLDR `en_VU` | comma / point |
| apu | Apurinã | point | BR: CLDR `pt_BR` | point / comma |
| apw | Western Apache | comma | US: CLDR `en_US` | comma / point |
| apz | Safeyoka | comma | PG: CLDR `en_PG` | comma / point |
| arc | Aramaic (Jewish, pointed) | comma | no longer spoken |  |
| arl | Arabela | comma | PE: CLDR `es_PE` | comma / point |
| arn | Mapudungun | point | CL: CLDR `es_CL` | point / comma |
| aro | Araona | point | BO: CLDR `es_BO` | point / comma |
| arp | Arapaho | comma | US: CLDR `en_US` | comma / point |
| art-x-navi | Na'vi | comma | as CLDR `en` | comma / point |
| as | Assamese | comma | CLDR `as` | comma / point |
| asa | Asu | comma | TZ: CLDR `en_TZ` | comma / point |
| ast | Asturian | point | CLDR `ast` | point / comma |
| ata | Pele-Ata | comma | PG: CLDR `en_PG` | comma / point |
| atb | Zaiwa | comma | CN: CLDR `zh` | comma / point |
| ati | Attié | point | CI: CLDR `fr_CI` | space / comma |
| atj | Atikamekw | comma | CA: CLDR `en_CA` | comma / point |
| auc | Waorani | point | EC: CLDR `es_EC` | point / comma |
| aui | Anuki | comma | PG: CLDR `en_PG` | comma / point |
| av | Avar | point | RU: CLDR `ru` | space / comma |
| avk | Kotava | point | as CLDR `fr` | space / comma |
| avt | Au | comma | PG: CLDR `en_PG` | comma / point |
| avu | Avokaya | comma | SS: CLDR `en_SS` | comma / point |
| awa | Awadhi | comma | IN: CLDR `en_IN` | comma / point |
| awb | Awa | comma | PG: CLDR `en_PG` | comma / point |
| awk | Awabakal | comma | AU: CLDR `en_AU` | comma / point |
| awn | Awngi | comma | ET: CLDR `am` | comma / point |
| awx | Awara | comma | PG: CLDR `en_PG` | comma / point |
| ay | Aymara | point | BO: CLDR `es_BO` | point / comma |
| ayb | Ayizo | point | BJ: CLDR `fr_BJ` | space / comma |
| ayo | Ayoreo | point | PY: CLDR `es_PY` | point / comma |
| ayz | Maybrat | point | ID: CLDR `id` | point / comma |
| azg | San Pedro Amuzgos Amuzgo | comma | MX: CLDR `es_MX` | comma / point |
| azz | Highland Puebla Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| ba | Bashkir | point | CLDR `ba` | space / comma |
| ban | Balinese | point | ID: CLDR `id` | point / comma |
| bao | Waimaha | point | CO: CLDR `es_CO` | point / comma |
| bap | Bantawa | comma | NP: CLDR `ne` | comma / point |
| bar | Bavarian | point | AT: CLDR `de_AT` | space / comma |
| bas | Basaa | point | CLDR `bas` | space / comma |
| bax | Bamum | point | CM: CLDR `fr_CM` | space / comma |
| bba | Baatonum | point | BJ: CLDR `fr_BJ` | space / comma |
| bbb | Barai | comma | PG: CLDR `en_PG` | comma / point |
| bbc | Toba Batak | point | ID: CLDR `id` | point / comma |
| bbj | Ghomala' | point | CM: CLDR `fr_CM` | space / comma |
| bbl | Bats | point | GE: CLDR `ka` | space / comma |
| bbn | Uneapa | comma | PG: CLDR `en_PG` | comma / point |
| bca | Central Bai | comma | CN: CLDR `zh` | comma / point |
| bcc | Southern Balochi | comma | PK: CLDR `en_PK` | comma / point |
| bch | Bariai | comma | PG: CLDR `en_PG` | comma / point |
| bci | Baoulé | point | CI: CLDR `fr_CI` | space / comma |
| bcl | Central Bikol | comma | PH: CLDR `en_PH` | comma / point |
| bco | Kaluli | comma | PG: CLDR `en_PG` | comma / point |
| bcq | Bench | comma | ET: CLDR `am` | comma / point |
| bcw | Bana | point | CM: CLDR `fr_CM` | space / comma |
| bdd | Bunama | comma | PG: CLDR `en_PG` | comma / point |
| bde | Bade | comma | NG: CLDR `en_NG` | comma / point |
| bdq | Bahnar | point | VN: CLDR `vi` | point / comma |
| bdr | West Coast Bajau | comma | MY: CLDR `ms` | comma / point |
| bds | Burunge | comma | TZ: CLDR `en_TZ` | comma / point |
| bef | Benabena | comma | PG: CLDR `en_PG` | comma / point |
| beh | Biali | point | BJ: CLDR `fr_BJ` | space / comma |
| bej | Beja | comma | SD: CLDR `ar_SD` | comma / point |
| bem | Bemba | comma | ZM: CLDR `en_ZM` | comma / point |
| beu | Blagar | point | ID: CLDR `id` | point / comma |
| bew | Betawi | point | CLDR `bew` | point / comma |
| bex | Jur Modo | comma | SS: CLDR `en_SS` | comma / point |
| bez | Bena | comma | TZ: CLDR `en_TZ` | comma / point |
| bfa | Bari | comma | SS: CLDR `en_SS` | comma / point |
| bfd | Bafut | point | CM: CLDR `fr_CM` | space / comma |
| bfo | Malba Birifor | point | BF: CLDR `fr_BF` | space / comma |
| bfq | Badaga | comma | IN: CLDR `en_IN` | comma / point |
| bfs | Southern Bai | comma | CN: CLDR `zh` | comma / point |
| bft | Balti | comma | PK: CLDR `en_PK` | comma / point |
| bfy | Bagheli | comma | IN: CLDR `en_IN` | comma / point |
| bfz | Mahasu Pahari | comma | IN: CLDR `en_IN` | comma / point |
| bgc | Haryanvi | comma | CLDR `bgc` | comma / point |
| bgn | Western Balochi | point | CLDR `bgn` | ، / momayyez |
| bgt | Bughotu | comma | SB: CLDR `en_SB` | comma / point |
| bhb | Bhili | comma | IN: CLDR `en_IN` | comma / point |
| bhd | Bhadarwahi | comma | IN: CLDR `en_IN` | comma / point |
| bhg | Binandere | comma | PG: CLDR `en_PG` | comma / point |
| bhi | Bhilali | comma | IN: CLDR `en_IN` | comma / point |
| bho | Bhojpuri | comma | CLDR `bho` | comma / point |
| bht | Bhattiyali | comma | IN: CLDR `en_IN` | comma / point |
| bib | Bissa | point | BF: CLDR `fr_BF` | space / comma |
| big | Biangai | comma | PG: CLDR `en_PG` | comma / point |
| bim | Bimoba | comma | GH: CLDR `en_GH` | comma / point |
| bin | Edo | comma | NG: CLDR `en_NG` | comma / point |
| bis | Bislama | comma | VU: CLDR `en_VU` | comma / point |
| biv | Southern Birifor | comma | GH: CLDR `en_GH` | comma / point |
| bjb | Barngarla | comma | AU: CLDR `en_AU` | comma / point |
| bjj | Kannauji | comma | IN: CLDR `en_IN` | comma / point |
| bjk | Barok | comma | PG: CLDR `en_PG` | comma / point |
| bjn | Banjarese | point | ID: CLDR `id` | point / comma |
| bjr | Binumarien | comma | PG: CLDR `en_PG` | comma / point |
| bjt | Balanta-Ganja | point | SN: CLDR `fr_SN` | space / comma |
| bjv | Bedjond | point | TD: CLDR `fr_TD` | space / comma |
| bjz | Baruga | comma | PG: CLDR `en_PG` | comma / point |
| bkd | Binukid | comma | PH: CLDR `en_PH` | comma / point |
| bkm | Kom | point | CM: CLDR `fr_CM` | space / comma |
| bkq | Bakairi | point | BR: CLDR `pt_BR` | point / comma |
| bkr | Bakumpai | point | ID: CLDR `id` | point / comma |
| bkx | Baikeno | point | TL: CLDR `pt_TL` | space / comma |
| bla | Blackfoot | comma | CA: CLDR `en_CA` | comma / point |
| blk | Pa'O | comma | MM: CLDR `my` | comma / point |
| blo | Anii | point | CLDR `blo` | space / comma |
| blt | Tai Dam | point | VN: CLDR `vi` | point / comma |
| blx | Mag-Indi Ayta | comma | PH: CLDR `en_PH` | comma / point |
| blz | Balantak | point | ID: CLDR `id` | point / comma |
| bm | Bambara | point | ML: CLDR `fr_ML` | space / comma |
| bmk | Ghayavi | comma | PG: CLDR `en_PG` | comma / point |
| bmo | Bambalang | point | CM: CLDR `fr_CM` | space / comma |
| bmq | Bomu | point | ML: CLDR `fr_ML` | space / comma |
| bmr | Muinane | point | CO: CLDR `es_CO` | point / comma |
| bmu | Somba-Siawari | comma | PG: CLDR `en_PG` | comma / point |
| bno | Bantoanon | comma | PH: CLDR `en_PH` | comma / point |
| bnp | Bola | comma | PG: CLDR `en_PG` | comma / point |
| bnt-pro | Proto-Bantu | comma | no longer spoken |  |
| bo | Tibetan | comma | CN: CLDR `zh` | comma / point |
| boa | Bora | comma | PE: CLDR `es_PE` | comma / point |
| boj | Anjam | comma | PG: CLDR `en_PG` | comma / point |
| bol | Bole | comma | NG: CLDR `en_NG` | comma / point |
| bom | Berom | comma | NG: CLDR `en_NG` | comma / point |
| bon | Bine | comma | PG: CLDR `en_PG` | comma / point |
| bor | Bororo | point | BR: CLDR `pt_BR` | point / comma |
| bpr | Koronadal Blaan | comma | PH: CLDR `en_PH` | comma / point |
| bps | Sarangani Blaan | comma | PH: CLDR `en_PH` | comma / point |
| bpx | Palya Bareli | comma | IN: CLDR `en_IN` | comma / point |
| bpy | Bishnupriya | comma | IN: CLDR `en_IN` | comma / point |
| bqc | Boko | point | BJ: CLDR `fr_BJ` | space / comma |
| bqp | Busa | comma | NG: CLDR `en_NG` | comma / point |
| br | Breton | point | CLDR `br` | space / comma |
| bra | Braj | comma | IN: CLDR `en_IN` | comma / point |
| brh | Brahui | comma | PK: CLDR `en_PK` | comma / point |
| brx | Bodo | comma | CLDR `brx` | comma / point |
| bsc | Bassari | point | SN: CLDR `fr_SN` | space / comma |
| bsk | Burushaski | comma | PK: CLDR `en_PK` | comma / point |
| bsn | Barasana | point | CO: CLDR `es_CO` | point / comma |
| bsq | Bassa | comma | LR: CLDR `en_LR` | comma / point |
| bss | Akoose | point | CM: CLDR `fr_CM` | space / comma |
| btd | Pakpak Batak | point | ID: CLDR `id` | point / comma |
| btm | Mandailing | point | ID: CLDR `id` | point / comma |
| bto | Rinconada Bikol | comma | PH: CLDR `en_PH` | comma / point |
| btx | Karo Batak | point | ID: CLDR `id` | point / comma |
| bua | Buryat | point | CLDR `bua` | space / comma |
| buc | Bushi | point | YT: CLDR `fr_YT` | space / comma |
| bud | Ntcham | point | TG: CLDR `fr_TG` | space / comma |
| bug | Buginese | point | ID: CLDR `id` | point / comma |
| buk | Bukawa | comma | PG: CLDR `en_PG` | comma / point |
| bum | Bulu | point | CM: CLDR `fr_CM` | space / comma |
| bus | Bokobaru | comma | NG: CLDR `en_NG` | comma / point |
| bvr | Burarra | comma | AU: CLDR `en_AU` | comma / point |
| bwd | Bwaidoka | comma | PG: CLDR `en_PG` | comma / point |
| bwg | Barwe | point | MZ: CLDR `pt_MZ` | space / comma |
| bwr | Bura-Pabir | comma | NG: CLDR `en_NG` | comma / point |
| bwu | Buli | comma | GH: CLDR `en_GH` | comma / point |
| bxk | Bukusu | comma | KE: CLDR `en_KE` | comma / point |
| byn | Blin | comma | ER: CLDR `ti` | comma / point |
| byr | Baruya | comma | PG: CLDR `en_PG` | comma / point |
| byv | Medumba | point | CM: CLDR `fr_CM` | space / comma |
| byx | Qaqet | comma | PG: CLDR `en_PG` | comma / point |
| bza | Bandi | comma | LR: CLDR `en_LR` | comma / point |
| bzd | Bribri | point | CR: CLDR `es_CR` | space / comma |
| bze | Jenaama Bozo | point | ML: CLDR `fr_ML` | space / comma |
| bzh | Mapos Buang | comma | PG: CLDR `en_PG` | comma / point |
| bzi | Bisu | comma | TH: CLDR `th` | comma / point |
| bzj | Belize Kriol | comma | BZ: CLDR `en_BZ` | comma / point |
| bzx | Hainyaxo Bozo | point | ML: CLDR `fr_ML` | space / comma |
| caa | Ch'orti' | comma | GT: CLDR `es_GT` | comma / point |
| cab | Garifuna | comma | HN: CLDR `es_HN` | comma / point |
| cac | Chuj | comma | GT: CLDR `es_GT` | comma / point |
| cad | Caddo | comma | US: CLDR `en_US` | comma / point |
| cag | Nivaclé | point | PY: CLDR `es_PY` | point / comma |
| cak | Kaqchikel | comma | GT: CLDR `es_GT` | comma / point |
| cao | Chácobo | point | BO: CLDR `es_BO` | point / comma |
| car | Kali'na | point | VE: CLDR `es_VE` | point / comma |
| cas | Tsimaneʼ | point | BO: CLDR `es_BO` | point / comma |
| cav | Cavineña | point | BO: CLDR `es_BO` | point / comma |
| cax | Chiquitano | point | BO: CLDR `es_BO` | point / comma |
| cbc | Carapana | point | CO: CLDR `es_CO` | point / comma |
| cbi | Cha'palaa | point | EC: CLDR `es_EC` | point / comma |
| cbk | Chavacano | comma | PH: CLDR `en_PH` | comma / point |
| cbn | Nyah Kur | comma | TH: CLDR `th` | comma / point |
| cbr | Kakataibo | comma | PE: CLDR `es_PE` | comma / point |
| cbs | Cashinahua | comma | PE: CLDR `es_PE` | comma / point |
| cbt | Shawi | comma | PE: CLDR `es_PE` | comma / point |
| cbu | Candoshi-Shapra | comma | PE: CLDR `es_PE` | comma / point |
| cbv | Cacua | point | CO: CLDR `es_CO` | point / comma |
| cce | Chopi | point | MZ: CLDR `pt_MZ` | space / comma |
| cco | Comaltepec Chinantec | comma | MX: CLDR `es_MX` | comma / point |
| ccp | Chakma | comma | BD: CLDR `bn` | comma / point |
| cdo | Min Dong | comma | CN: CLDR `zh` | comma / point |
| ce | Chechen | point | RU: CLDR `ru` | space / comma |
| ceb | Cebuano | comma | CLDR `ceb` | comma / point |
| ceg | Chamacoco | point | PY: CLDR `es_PY` | point / comma |
| cel-pro | Proto-Celtic | comma | no longer spoken |  |
| cfm | Falam Chin | comma | MM: CLDR `my` | comma / point |
| cgc | Kagayanen | comma | PH: CLDR `en_PH` | comma / point |
| cgg | Chiga | comma | UG: CLDR `en_UG` | comma / point |
| ch | Chamorro | comma | GU: CLDR `en_GU` | comma / point |
| chb | Chibcha | point | CO: CLDR `es_CO` | point / comma |
| chd | Highland Oaxaca Chontal | comma | MX: CLDR `es_MX` | comma / point |
| chf | Tabasco Chontal | comma | MX: CLDR `es_MX` | comma / point |
| chj | Ojitlán Chinantec | comma | MX: CLDR `es_MX` | comma / point |
| chk | Chuukese | comma | FM: CLDR `en_FM` | comma / point |
| cho | Choctaw | comma | US: CLDR `en_US` | comma / point |
| chp | Chipewyan | comma | CA: CLDR `en_CA` | comma / point |
| chr | Cherokee | comma | CLDR `chr` | comma / point |
| chw | Chuwabu | point | MZ: CLDR `pt_MZ` | space / comma |
| chy | Cheyenne | comma | US: CLDR `en_US` | comma / point |
| chz | Ozumacín Chinantec | comma | MX: CLDR `es_MX` | comma / point |
| cia | Cia-Cia | point | ID: CLDR `id` | point / comma |
| cic | Chickasaw | comma | US: CLDR `en_US` | comma / point |
| cje | Chru | point | VN: CLDR `vi` | point / comma |
| cjk | Chokwe | point | AO: CLDR `pt_AO` | space / comma |
| cjm | Eastern Cham | point | VN: CLDR `vi` | point / comma |
| cjo | Ashéninka Pajonal | comma | PE: CLDR `es_PE` | comma / point |
| cjs | Shor | point | RU: CLDR `ru` | space / comma |
| cjv | Chuave | comma | PG: CLDR `en_PG` | comma / point |
| ckb | Kurdish (Sorani) | comma | CLDR `ckb` | comma / point |
| cko | Anufo | comma | GH: CLDR `en_GH` | comma / point |
| ckt | Chukchi | point | RU: CLDR `ru` | space / comma |
| clc | Chilcotin | comma | CA: CLDR `en_CA` | comma / point |
| cle | Lealao Chinantec | comma | MX: CLDR `es_MX` | comma / point |
| cme | Cerma | point | BF: CLDR `fr_BF` | space / comma |
| cmg | Classical Mongolian | comma | no longer spoken |  |
| cnh | Hakha Chin | comma | MM: CLDR `my` | comma / point |
| cni | Asháninka | comma | PE: CLDR `es_PE` | comma / point |
| cnk | Khumi | comma | MM: CLDR `my` | comma / point |
| co | Corsican | point | CLDR `co` | space / comma |
| coe | Koreguaje | point | CO: CLDR `es_CO` | point / comma |
| cof | Tsafiki | point | EC: CLDR `es_EC` | point / comma |
| cok | Santa Teresa Cora | comma | MX: CLDR `es_MX` | comma / point |
| con-old | Cofán (Borman spelling) | point | EC: CLDR `es_EC` | point / comma |
| con-new | Cofán | point | EC: CLDR `es_EC` | point / comma |
| cop | Coptic (Bohairic, church) | comma | no longer spoken |  |
| cor | Cornish | comma | GB: CLDR `en_GB` | comma / point |
| cot | Caquinte | comma | PE: CLDR `es_PE` | comma / point |
| cpc | Ajyíninka Apurucayali | comma | PE: CLDR `es_PE` | comma / point |
| cpn | Cherepon | comma | GH: CLDR `en_GH` | comma / point |
| cps | Capiznon | comma | PH: CLDR `en_PH` | comma / point |
| cpu | Ashéninka (Pichis) | comma | PE: CLDR `es_PE` | comma / point |
| cpy | South Ucayali Ashéninka | comma | PE: CLDR `es_PE` | comma / point |
| cqd | Chuanqiandian Miao | comma | CN: CLDR `zh` | comma / point |
| crh-cyrl | Crimean Tatar (Cyrillic) | point | UA: CLDR `uk` | space / comma |
| crh | Crimean Tatar | point | UA: CLDR `uk` | space / comma |
| cri | Sãotomense | point | ST: CLDR `pt_ST` | space / comma |
| crk | Plains Cree | comma | CLDR `csw` | comma / point |
| crn | El Nayar Cora | comma | MX: CLDR `es_MX` | comma / point |
| crs | Seychelles Creole | point | SC: CLDR `fr_SC` | space / comma |
| crx | Carrier | comma | CA: CLDR `en_CA` | comma / point |
| csb | Kashubian | point | PL: CLDR `pl` | space / comma |
| cta | Tataltepec Chatino | comma | MX: CLDR `es_MX` | comma / point |
| ctd | Tedim Chin | comma | MM: CLDR `my` | comma / point |
| ctu | Ch'ol | comma | MX: CLDR `es_MX` | comma / point |
| cu | Old Church Slavonic | point | CLDR `cu` | space / comma |
| cub | Cubeo | point | CO: CLDR `es_CO` | point / comma |
| cui | Cuiba | point | CO: CLDR `es_CO` | point / comma |
| cuk | San Blas Guna | comma | PA: CLDR `es_PA` | comma / point |
| cul | Culina | comma | PE: CLDR `es_PE` | comma / point |
| cux | Tepeuxila Cuicatec | comma | MX: CLDR `es_MX` | comma / point |
| cv | Chuvash | point | CLDR `cv` | space / comma |
| cy-south | Welsh (South) | comma | CLDR `cy` | comma / point |
| cy | Welsh | comma | CLDR `cy` | comma / point |
| cya | Nopala Chatino | comma | MX: CLDR `es_MX` | comma / point |
| daa | Dangaléat | point | TD: CLDR `fr_TD` | space / comma |
| dag | Dagbani | comma | GH: CLDR `en_GH` | comma / point |
| dah | Gwahatike | comma | PG: CLDR `en_PG` | comma / point |
| dak | Dakota | comma | US: CLDR `en_US` | comma / point |
| dao | Daai Chin | comma | MM: CLDR `my` | comma / point |
| dar | Dargwa | point | RU: CLDR `ru` | space / comma |
| dav | Taita | comma | KE: CLDR `en_KE` | comma / point |
| dcc | Deccani | comma | IN: CLDR `en_IN` | comma / point |
| ddn | Dendi | point | BJ: CLDR `fr_BJ` | space / comma |
| ddo | Tsez | point | RU: CLDR `ru` | space / comma |
| ded | Dedua | comma | PG: CLDR `en_PG` | comma / point |
| des | Desano | point | BR: CLDR `pt_BR` | point / comma |
| dga | Dagaare | comma | GH: CLDR `en_GH` | comma / point |
| dgc | Casiguran Dumagat Agta | comma | PH: CLDR `en_PH` | comma / point |
| dgi | Northern Dagara | point | BF: CLDR `fr_BF` | space / comma |
| dgr | Tlicho | comma | CA: CLDR `en_CA` | comma / point |
| dgz | Daga | comma | PG: CLDR `en_PG` | comma / point |
| dhg | Dhaŋu-Djaŋu | comma | AU: CLDR `en_AU` | comma / point |
| dif | Dieri | comma | AU: CLDR `en_AU` | comma / point |
| dig | Digo | comma | KE: CLDR `en_KE` | comma / point |
| din | Dinka | comma | SS: CLDR `en_SS` | comma / point |
| dis | Dimasa | comma | IN: CLDR `en_IN` | comma / point |
| dje | Zarma | point | NE: CLDR `fr_NE` | space / comma |
| dji | Djinang | comma | AU: CLDR `en_AU` | comma / point |
| djj | Ndjébbana | comma | AU: CLDR `en_AU` | comma / point |
| djk | Eastern Maroon Creole | point | SR: CLDR `nl_SR` | point / comma |
| djr | Djambarrpuyŋu | comma | AU: CLDR `en_AU` | comma / point |
| dlm | Dalmatian (Vegliote) | comma | no longer spoken |  |
| dng | Dungan | point | KG: CLDR `ky` | space / comma |
| dnj | Dan | point | CI: CLDR `fr_CI` | space / comma |
| dnw | Western Dani | point | ID: CLDR `id` | point / comma |
| dob | Dobu | comma | PG: CLDR `en_PG` | comma / point |
| doi | Dogri | comma | CLDR `doi` | comma / point |
| dop | Lukpa | point | BJ: CLDR `fr_BJ` | space / comma |
| dsb | Lower Sorbian | point | CLDR `dsb` | point / comma |
| dso | Desia | comma | IN: CLDR `en_IN` | comma / point |
| dtp | Kadazandusun | comma | MY: CLDR `ms` | comma / point |
| dty | Doteli | comma | NP: CLDR `ne` | comma / point |
| dua | Duala | point | CLDR `dua` | space / comma |
| dum | Middle Dutch | comma | no longer spoken |  |
| duu | Drung | comma | CN: CLDR `zh` | comma / point |
| dv | Dhivehi | comma | MV: CLDR `en_MV` | comma / point |
| dwr | Dawro | comma | ET: CLDR `am` | comma / point |
| dwu | Dhuwal | comma | AU: CLDR `en_AU` | comma / point |
| dwy | Dhuwaya | comma | AU: CLDR `en_AU` | comma / point |
| dyi | Djimini Senoufo | point | CI: CLDR `fr_CI` | space / comma |
| dyo | Jola-Fonyi | point | CLDR `dyo` | space / comma |
| dyu | Dyula | point | BF: CLDR `fr_BF` | space / comma |
| dz | Dzongkha | comma | BT: CLDR `en_BT` | comma / point |
| dzg | Dazaga | point | TD: CLDR `fr_TD` | space / comma |
| ebr | Ebrié | point | CI: CLDR `fr_CI` | space / comma |
| ecy | Eteocypriot | comma | no longer spoken |  |
| ee | Ewe | comma | CLDR `ee` | comma / point |
| efi | Efik | comma | NG: CLDR `en_NG` | comma / point |
| egl | Emilian | point | IT: CLDR `it` | point / comma |
| egy | Egyptian | comma | no longer spoken |  |
| eko | Koti | point | MZ: CLDR `pt_MZ` | space / comma |
| emi | Mussau-Emira | comma | PG: CLDR `en_PG` | comma / point |
| emk | Eastern Maninkakan | point | GN: CLDR `fr_GN` | space / comma |
| emy | Classic Maya | comma | no longer spoken |  |
| end | Ende | point | ID: CLDR `id` | point / comma |
| enl | Enlhet | point | PY: CLDR `es_PY` | point / comma |
| enm | Middle English | comma | no longer spoken |  |
| enq | Enga | comma | PG: CLDR `en_PG` | comma / point |
| eri | Ogea (Erima) | comma | PG: CLDR `en_PG` | comma / point |
| ese | Ese Ejja | point | BO: CLDR `es_BO` | point / comma |
| esu | Central Yup'ik | comma | US: CLDR `en_US` | comma / point |
| ett | Etruscan | comma | no longer spoken |  |
| etu | Ejagham | comma | NG: CLDR `en_NG` | comma / point |
| eu | Basque | point | CLDR `eu` | point / comma |
| eve | Even | point | RU: CLDR `ru` | space / comma |
| evn | Evenki | point | RU: CLDR `ru` | space / comma |
| ewo | Ewondo | point | CLDR `ewo` | space / comma |
| ext | Extremaduran | point | ES: CLDR `es` | point / comma |
| fa | Persian | comma | CLDR `fa` | comma / point |
| faa | Fasu | comma | PG: CLDR `en_PG` | comma / point |
| fad | Wagi (Madang) | comma | PG: CLDR `en_PG` | comma / point |
| fag | Finongan | comma | PG: CLDR `en_PG` | comma / point |
| fan | Fang | point | GQ: CLDR `es_GQ` | point / comma |
| fax | Fala | point | ES: CLDR `es` | point / comma |
| fbl | West Albay Bikol | comma | PH: CLDR `en_PH` | comma / point |
| ff | Fula | point | CLDR `ff` | space / comma |
| ffm | Maasina Fulfulde | point | ML: CLDR `fr_ML` | space / comma |
| fia | Nobiin | comma | SD: CLDR `ar_SD` | comma / point |
| fit | Meänkieli | point | SE: CLDR `sv` | space / comma |
| fj | Fijian | comma | FJ: CLDR `en_FJ` | comma / point |
| fkv | Kven | point | NO: CLDR `nb` | space / comma |
| flr | Fuliiru | point | CD: CLDR `fr_CD` | space / comma |
| fmp | Fe'fe' | point | CM: CLDR `fr_CM` | space / comma |
| fo | Faroese | point | CLDR `fo` | point / comma |
| fon | Fon | point | BJ: CLDR `fr_BJ` | space / comma |
| for | Fore | comma | PG: CLDR `en_PG` | comma / point |
| fpe | Pichi | point | GQ: CLDR `es_GQ` | point / comma |
| frd | Fordata | point | ID: CLDR `id` | point / comma |
| fro | Old French | comma | no longer spoken |  |
| frp-orb | Arpitan (ORB spelling) | point | FR: CLDR `fr` | space / comma |
| frp | Arpitan | point | FR: CLDR `fr` | space / comma |
| frr-mooring | North Frisian (Mooring) | point | CLDR `frr` | point / comma |
| frr-sylt | North Frisian (Sylt) | point | CLDR `frr` | point / comma |
| frr | North Frisian | point | CLDR `frr` | point / comma |
| frs | East Frisian Low Saxon | point | DE: CLDR `de` | point / comma |
| fud | East Futunan | point | WF: CLDR `fr_WF` | space / comma |
| fue | Borgu Fulfulde | point | BJ: CLDR `fr_BJ` | space / comma |
| fuf | Pular | point | GN: CLDR `fr_GN` | space / comma |
| fuh | Western Niger Fulfulde | point | NE: CLDR `fr_NE` | space / comma |
| fui | Bagirmi Fulfulde | point | TD: CLDR `fr_TD` | space / comma |
| fuq | Central-Eastern Niger Fulfulde | point | NE: CLDR `fr_NE` | space / comma |
| fur | Friulian | point | CLDR `fur` | point / comma |
| fuv | Nigerian Fulfulde | comma | NG: CLDR `en_NG` | comma / point |
| fvr | Fur | comma | SD: CLDR `ar_SD` | comma / point |
| fy | West Frisian | point | CLDR `fy` | point / comma |
| ga | Irish | comma | CLDR `ga` | comma / point |
| gaa | Ga | comma | CLDR `gaa` | comma / point |
| gag | Gagauz | point | MD: CLDR `ro_MD` | point / comma |
| gah | Alekano | comma | PG: CLDR `en_PG` | comma / point |
| gaq | Gtaʔ | comma | IN: CLDR `en_IN` | comma / point |
| gaw | Nobonob | comma | PG: CLDR `en_PG` | comma / point |
| gax | Southern Oromo | comma | ET: CLDR `am` | comma / point |
| gay | Gayo | point | ID: CLDR `id` | point / comma |
| gbl | Gamit | comma | IN: CLDR `en_IN` | comma / point |
| gbm | Garhwali | comma | IN: CLDR `en_IN` | comma / point |
| gcf | Guadeloupean Creole | point | GP: CLDR `fr_GP` | space / comma |
| gcr | Guianese Creole | point | GF: CLDR `fr_GF` | space / comma |
| gd | Scottish Gaelic | comma | CLDR `gd` | comma / point |
| gde | Gude | comma | NG: CLDR `en_NG` | comma / point |
| gej | Gen | point | TG: CLDR `fr_TG` | space / comma |
| gel | U̠t-Ma'in | comma | NG: CLDR `en_NG` | comma / point |
| gem-pro | Proto-Germanic | comma | no longer spoken |  |
| gez | Ge'ez | comma | no longer spoken |  |
| gge | Gurr-goni | comma | AU: CLDR `en_AU` | comma / point |
| ghs | Guhu-Samane | comma | PG: CLDR `en_PG` | comma / point |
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
| gmv | Gamo | comma | ET: CLDR `am` | comma / point |
| gmy | Mycenaean Greek | comma | no longer spoken |  |
| gn | Guarani | point | CLDR `gn` | point / comma |
| gng | Ngangam | point | TG: CLDR `fr_TG` | space / comma |
| gnn | Gumatj | comma | AU: CLDR `en_AU` | comma / point |
| gnw | Western Bolivian Guaraní | point | BO: CLDR `es_BO` | point / comma |
| goa | Guro | point | CI: CLDR `fr_CI` | space / comma |
| gof | Gofa | comma | ET: CLDR `am` | comma / point |
| goh | Old High German | comma | no longer spoken |  |
| gon | Gondi | comma | IN: CLDR `en_IN` | comma / point |
| gor | Gorontalo | point | ID: CLDR `id` | point / comma |
| gos | Gronings | point | NL: CLDR `nl` | point / comma |
| got | Gothic | comma | no longer spoken |  |
| grc-byz | Byzantine Greek (10th century) | comma | no longer spoken |  |
| grc-koine | Koine Greek (1st century) | comma | no longer spoken |  |
| grc-koine4 | Koine Greek (4th century) | comma | no longer spoken |  |
| grc | Ancient Greek (Attic) | comma | no longer spoken |  |
| grt | Garo | comma | IN: CLDR `en_IN` | comma / point |
| gsw | Swiss German | comma | CH: CLDR `de_CH` | apostrophe / point |
| gub | Guajajara | point | BR: CLDR `pt_BR` | point / comma |
| guc | Wayuu | point | CO: CLDR `es_CO` | point / comma |
| gue | Gurindji | comma | AU: CLDR `en_AU` | comma / point |
| guf | Gupapuyŋu | comma | AU: CLDR `en_AU` | comma / point |
| guh | Guahibo | point | CO: CLDR `es_CO` | point / comma |
| gum | Guambiano | point | CO: CLDR `es_CO` | point / comma |
| guo | Guayabero | point | CO: CLDR `es_CO` | point / comma |
| gup | Bininj Kunwok | comma | AU: CLDR `en_AU` | comma / point |
| guq | Aché | point | PY: CLDR `es_PY` | point / comma |
| gur | Farefare | comma | GH: CLDR `en_GH` | comma / point |
| guu | Yanomamö | point | VE: CLDR `es_VE` | point / comma |
| guw | Gun | point | BJ: CLDR `fr_BJ` | space / comma |
| gux | Gourmanchéma | point | BF: CLDR `fr_BF` | space / comma |
| guz | Gusii | comma | KE: CLDR `en_KE` | comma / point |
| gva | Guaná | point | PY: CLDR `es_PY` | point / comma |
| gvf | Golin | comma | PG: CLDR `en_PG` | comma / point |
| gvl | Gulay | point | TD: CLDR `fr_TD` | space / comma |
| gvn | Kuku-Yalanji | comma | AU: CLDR `en_AU` | comma / point |
| gvr | Gurung | comma | NP: CLDR `ne` | comma / point |
| gvs | Gumawana | comma | PG: CLDR `en_PG` | comma / point |
| gwc | Gawri | comma | PK: CLDR `en_PK` | comma / point |
| gwi | Gwich'in | comma | CA: CLDR `en_CA` | comma / point |
| gwr | Gwere | comma | UG: CLDR `en_UG` | comma / point |
| gym | Ngäbere | comma | PA: CLDR `es_PA` | comma / point |
| gyr | Guarayu | point | BO: CLDR `es_BO` | point / comma |
| hac | Hawrami | comma | IR: CLDR `fa` | comma / point |
| hai | Haida | comma | CA: CLDR `en_CA` | comma / point |
| hak | Hakka | comma | CN: CLDR `zh` | comma / point |
| haw | Hawaiian | comma | US: CLDR `en_US` | comma / point |
| hay | Haya | comma | TZ: CLDR `en_TZ` | comma / point |
| hch | Huichol | comma | MX: CLDR `es_MX` | comma / point |
| hdy | Hadiyya | comma | ET: CLDR `am` | comma / point |
| hea | Northern Qiandong Miao | comma | CN: CLDR `zh` | comma / point |
| heg | Helong | point | ID: CLDR `id` | point / comma |
| her | Herero | comma | NA: CLDR `en_NA` | comma / point |
| hif | Fiji Hindi | comma | FJ: CLDR `en_FJ` | comma / point |
| hil | Hiligaynon | comma | PH: CLDR `en_PH` | comma / point |
| hit | Hittite | comma | no longer spoken |  |
| hla | Halia | comma | PG: CLDR `en_PG` | comma / point |
| hlb | Halbi | comma | IN: CLDR `en_IN` | comma / point |
| hmd | A-Hmao | comma | CN: CLDR `zh` | comma / point |
| hmo | Hiri Motu | comma | PG: CLDR `en_PG` | comma / point |
| hnd | Southern Hindko | comma | PK: CLDR `en_PK` | comma / point |
| hne | Chhattisgarhi | comma | IN: CLDR `en_IN` | comma / point |
| hni | Hani | comma | CN: CLDR `zh` | comma / point |
| hnj | Green Hmong | comma | US: CLDR `en_US` | comma / point |
| hnn | Hanunoo | comma | PH: CLDR `en_PH` | comma / point |
| hno | Northern Hindko | comma | PK: CLDR `en_PK` | comma / point |
| hns | Caribbean Hindustani | point | SR: CLDR `nl_SR` | point / comma |
| hoc | Ho | comma | IN: CLDR `en_IN` | comma / point |
| hoj | Harauti | comma | IN: CLDR `en_IN` | comma / point |
| hop | Hopi | comma | US: CLDR `en_US` | comma / point |
| hot | Hote | comma | PG: CLDR `en_PG` | comma / point |
| hrw | Warwar Feni | comma | PG: CLDR `en_PG` | comma / point |
| hrx | Hunsrik | point | CLDR `hrx` | point / comma |
| hsb | Upper Sorbian | point | CLDR `hsb` | point / comma |
| ht | Haitian Creole | point | CLDR `ht` | space / comma |
| hto | Minica Huitoto | point | CO: CLDR `es_CO` | point / comma |
| hts | Hadza | comma | TZ: CLDR `en_TZ` | comma / point |
| hub | Wampis | comma | PE: CLDR `es_PE` | comma / point |
| hui | Huli | comma | PG: CLDR `en_PG` | comma / point |
| hur | Halkomelem | comma | CA: CLDR `en_CA` | comma / point |
| hus | Huastec | comma | MX: CLDR `es_MX` | comma / point |
| huu | Murui Huitoto | comma | PE: CLDR `es_PE` | comma / point |
| huv | San Mateo del Mar Huave | comma | MX: CLDR `es_MX` | comma / point |
| hvn | Hawu | point | ID: CLDR `id` | point / comma |
| ia | Interlingua | point | CLDR `ia` | point / comma |
| ian | Iatmul | comma | PG: CLDR `en_PG` | comma / point |
| iba | Iban | comma | MY: CLDR `ms` | comma / point |
| ibb | Ibibio | comma | NG: CLDR `en_NG` | comma / point |
| ibd | Iwaidja | comma | AU: CLDR `en_AU` | comma / point |
| ibl | Ibaloi | comma | PH: CLDR `en_PH` | comma / point |
| iby | Ibani | comma | NG: CLDR `en_NG` | comma / point |
| idu | Idoma | comma | NG: CLDR `en_NG` | comma / point |
| ie | Interlingue | point | CLDR `ie` | space / comma |
| ifb | Batad Ifugao | comma | PH: CLDR `en_PH` | comma / point |
| ife | Ifè | point | TG: CLDR `fr_TG` | space / comma |
| ifk | Tuwali Ifugao | comma | PH: CLDR `en_PH` | comma / point |
| ig | Igbo | comma | CLDR `ig` | comma / point |
| igb | Ebira | comma | NG: CLDR `en_NG` | comma / point |
| ige | Igede | comma | NG: CLDR `en_NG` | comma / point |
| igl | Igala | comma | NG: CLDR `en_NG` | comma / point |
| ign | Ignaciano | point | BO: CLDR `es_BO` | point / comma |
| ii | Nuosu | comma | CLDR `ii` | comma / point |
| ijc | Izon | comma | NG: CLDR `en_NG` | comma / point |
| ijn | Kalabari | comma | NG: CLDR `en_NG` | comma / point |
| ikk | Ika | comma | NG: CLDR `en_NG` | comma / point |
| ikw | Ikwerre | comma | NG: CLDR `en_NG` | comma / point |
| ilo | Ilocano | comma | PH: CLDR `en_PH` | comma / point |
| inb | Inga | point | CO: CLDR `es_CO` | point / comma |
| ine-pro | Proto-Indo-European | comma | no longer spoken |  |
| inh | Ingush | point | RU: CLDR `ru` | space / comma |
| int | Intha | comma | MM: CLDR `my` | comma / point |
| io | Ido | point | as CLDR `eo` | space / comma |
| ipi | Ipili | comma | PG: CLDR `en_PG` | comma / point |
| ipk | Iñupiaq | comma | US: CLDR `en_US` | comma / point |
| irk | Iraqw | comma | TZ: CLDR `en_TZ` | comma / point |
| is | Icelandic | point | CLDR `is` | point / comma |
| ish | Esan | comma | NG: CLDR `en_NG` | comma / point |
| isv | Interslavic | point | as CLDR `pl` | space / comma |
| itc-ola | Old Latin | comma | no longer spoken |  |
| itz | Itzaʼ | comma | GT: CLDR `es_GT` | comma / point |
| iu | Inuktitut | comma | CA: CLDR `en_CA` | comma / point |
| ium | Iu Mien | comma | CN: CLDR `zh` | comma / point |
| ivv | Ivatan | comma | PH: CLDR `en_PH` | comma / point |
| iws | Sepik Iwam | comma | PG: CLDR `en_PG` | comma / point |
| ixl | Ixil | comma | GT: CLDR `es_GT` | comma / point |
| izh | Ingrian | point | RU: CLDR `ru` | space / comma |
| izz | Izii | comma | NG: CLDR `en_NG` | comma / point |
| jaa | Jamamadí | point | BR: CLDR `pt_BR` | point / comma |
| jac | Popti' | comma | GT: CLDR `es_GT` | comma / point |
| jae | Yabem | comma | PG: CLDR `en_PG` | comma / point |
| jam | Jamaican Creole | comma | JM: CLDR `en_JM` | comma / point |
| jao | Yanyuwa | comma | AU: CLDR `en_AU` | comma / point |
| jax | Jambi Malay | point | ID: CLDR `id` | point / comma |
| jay | Yan-nhaŋu | comma | AU: CLDR `en_AU` | comma / point |
| jbo | Lojban | comma | as CLDR `en` | comma / point |
| jen | Dza | comma | NG: CLDR `en_NG` | comma / point |
| jib | Jibu | comma | NG: CLDR `en_NG` | comma / point |
| jic | Tol | comma | HN: CLDR `es_HN` | comma / point |
| jii | Jiiddu | comma | SO: CLDR `so` | comma / point |
| jiv | Shuar | point | EC: CLDR `es_EC` | point / comma |
| jje | Jejueo | comma | KR: CLDR `ko` | comma / point |
| jml | Jumli | comma | NP: CLDR `ne` | comma / point |
| jnj | Yemsa | comma | ET: CLDR `am` | comma / point |
| jra | Jarai | point | VN: CLDR `vi` | point / comma |
| jv-java | Javanese (Aksara Jawa) | point | CLDR `jv` | point / comma |
| jv | Javanese | point | CLDR `jv` | point / comma |
| jvn | Caribbean Javanese | point | SR: CLDR `nl_SR` | point / comma |
| kaa-cyrl | Karakalpak (Cyrillic) | point | CLDR `kaa` | space / comma |
| kaa | Karakalpak | point | CLDR `kaa` | space / comma |
| kab | Kabyle | point | CLDR `kab` | space / comma |
| kac | Jingpho | comma | MM: CLDR `my` | comma / point |
| kai | Karekare | comma | NG: CLDR `en_NG` | comma / point |
| kaj | Jju | comma | NG: CLDR `en_NG` | comma / point |
| kam | Kamba | comma | KE: CLDR `en_KE` | comma / point |
| kaq | Kapanawa | comma | PE: CLDR `es_PE` | comma / point |
| kaw | Old Javanese | comma | no longer spoken |  |
| kbc | Kadiwéu | point | BR: CLDR `pt_BR` | point / comma |
| kbd | Kabardian | point | CLDR `kbd` | space / comma |
| kbl | Kanembu | point | TD: CLDR `fr_TD` | space / comma |
| kbm | Iwal | comma | PG: CLDR `en_PG` | comma / point |
| kbp | Kabiyè | point | TG: CLDR `fr_TG` | space / comma |
| kbq | Kamano | comma | PG: CLDR `en_PG` | comma / point |
| kbr | Kafa | comma | ET: CLDR `am` | comma / point |
| kby | Manga Kanuri | point | NE: CLDR `fr_NE` | space / comma |
| kca | Khanty | point | RU: CLDR `ru` | space / comma |
| kcg | Tyap | comma | NG: CLDR `en_NG` | comma / point |
| kck | Kalanga | comma | ZW: CLDR `en_ZW` | comma / point |
| kde | Makonde | comma | TZ: CLDR `en_TZ` | comma / point |
| kdh | Tem | point | TG: CLDR `fr_TG` | space / comma |
| kdj | Karamojong | comma | UG: CLDR `en_UG` | comma / point |
| kdt | Kuy | comma | TH: CLDR `th` | comma / point |
| kea | Cape Verdean Creole | point | CLDR `kea` | space / comma |
| kek | Q'eqchi' | comma | CLDR `kek` | comma / point |
| ken | Kenyang | point | CM: CLDR `fr_CM` | space / comma |
| kew | West Kewa | comma | PG: CLDR `en_PG` | comma / point |
| kfc | Konda-Dora | comma | IN: CLDR `en_IN` | comma / point |
| kff | Koya | comma | IN: CLDR `en_IN` | comma / point |
| kfr | Kachhi | comma | IN: CLDR `en_IN` | comma / point |
| kfy | Kumaoni | comma | IN: CLDR `en_IN` | comma / point |
| kfz | Koromfe | point | BF: CLDR `fr_BF` | space / comma |
| kge | Komering | point | ID: CLDR `id` | point / comma |
| kgj | Gamale Kham | comma | NP: CLDR `ne` | comma / point |
| kgp | Kaingang | point | CLDR `kgp` | point / comma |
| kha | Khasi | comma | IN: CLDR `en_IN` | comma / point |
| khb | Lü | comma | CN: CLDR `zh` | comma / point |
| khn | Khandeshi | comma | IN: CLDR `en_IN` | comma / point |
| khq | Koyra Chiini | point | ML: CLDR `fr_ML` | space / comma |
| khr | Kharia | comma | IN: CLDR `en_IN` | comma / point |
| khs | Kasua | comma | PG: CLDR `en_PG` | comma / point |
| kht | Khamti | comma | IN: CLDR `en_IN` | comma / point |
| khz | Keapara | comma | PG: CLDR `en_PG` | comma / point |
| ki | Kikuyu | comma | CLDR `ki` | comma / point |
| kij | Kilivila | comma | PG: CLDR `en_PG` | comma / point |
| kiw | Northeast Kiwai | comma | PG: CLDR `en_PG` | comma / point |
| kix | Khiamniungan Naga | comma | IN: CLDR `en_IN` | comma / point |
| kjb | Q'anjob'al | comma | GT: CLDR `es_GT` | comma / point |
| kje | Kisar | point | ID: CLDR `id` | point / comma |
| kjg | Khmu | point | LA: CLDR `lo` | point / comma |
| kjh | Khakas | point | RU: CLDR `ru` | space / comma |
| kjl | Kham (Western Parbate) | comma | NP: CLDR `ne` | comma / point |
| kjn | Kunjen | comma | AU: CLDR `en_AU` | comma / point |
| kjs | East Kewa | comma | PG: CLDR `en_PG` | comma / point |
| kkh | Khün | comma | MM: CLDR `my` | comma / point |
| kkj | Kako | point | CLDR `kkj` | point / comma |
| kky | Guugu Yimidhirr | comma | AU: CLDR `en_AU` | comma / point |
| kl | Kalaallisut | point | CLDR `kl` | point / comma |
| kld | Gamilaraay | comma | AU: CLDR `en_AU` | comma / point |
| klj | Khalaj | comma | IR: CLDR `fa` | comma / point |
| kln | Kalenjin | comma | KE: CLDR `en_KE` | comma / point |
| klt | Nukna | comma | PG: CLDR `en_PG` | comma / point |
| klv | Maskelynes | comma | VU: CLDR `en_VU` | comma / point |
| kma | Konni | comma | GH: CLDR `en_GH` | comma / point |
| kmb | Kimbundu | point | AO: CLDR `pt_AO` | space / comma |
| kmc | Southern Kam | comma | CN: CLDR `zh` | comma / point |
| kmg | Kâte | comma | PG: CLDR `en_PG` | comma / point |
| kmh | Kalam | comma | PG: CLDR `en_PG` | comma / point |
| kmo | Kwoma | comma | PG: CLDR `en_PG` | comma / point |
| knc | Kanuri | comma | NG: CLDR `en_NG` | comma / point |
| kne | Kankanaey | comma | PH: CLDR `en_PH` | comma / point |
| knf | Mankanya | point | GW: CLDR `pt_GW` | space / comma |
| knj | Akatek | comma | GT: CLDR `es_GT` | comma / point |
| kog | Kogi | point | CO: CLDR `es_CO` | point / comma |
| koi | Komi-Permyak | point | RU: CLDR `ru` | space / comma |
| kok | Konkani | comma | CLDR `kok` | comma / point |
| kon | Kongo | point | CD: CLDR `fr_CD` | space / comma |
| koo | Konzo | comma | UG: CLDR `en_UG` | comma / point |
| kos | Kosraean | comma | FM: CLDR `en_FM` | comma / point |
| kpe | Liberia Kpelle | comma | LR: CLDR `en_LR` | comma / point |
| kpf | Komba | comma | PG: CLDR `en_PG` | comma / point |
| kpg | Kapingamarangi | comma | FM: CLDR `en_FM` | comma / point |
| kpj | Karajá | point | BR: CLDR `pt_BR` | point / comma |
| kpo | Ikposso | point | TG: CLDR `fr_TG` | space / comma |
| kpr | Korafe | comma | PG: CLDR `en_PG` | comma / point |
| kpw | Kobon | comma | PG: CLDR `en_PG` | comma / point |
| kpx | Mountain Koiali | comma | PG: CLDR `en_PG` | comma / point |
| kpy | Koryak | point | RU: CLDR `ru` | space / comma |
| kpz | Kupsabiny | comma | UG: CLDR `en_UG` | comma / point |
| kqc | Doromu-Koki | comma | PG: CLDR `en_PG` | comma / point |
| kqe | Kalagan | comma | PH: CLDR `en_PH` | comma / point |
| kqf | Kakabai | comma | PG: CLDR `en_PG` | comma / point |
| kqk | Kotafon Gbe | point | BJ: CLDR `fr_BJ` | space / comma |
| kqn | Kaonde | comma | ZM: CLDR `en_ZM` | comma / point |
| kqs | Northern Kissi | point | GN: CLDR `fr_GN` | space / comma |
| kqy | Koorete | comma | ET: CLDR `am` | comma / point |
| krc | Karachay-Balkar | point | RU: CLDR `ru` | space / comma |
| kri | Krio | comma | SL: CLDR `en_SL` | comma / point |
| krj | Kinaray-a | comma | PH: CLDR `en_PH` | comma / point |
| krl | Karelian | point | RU: CLDR `ru` | space / comma |
| kru | Kurukh | comma | IN: CLDR `en_IN` | comma / point |
| ks | Kashmiri | comma | CLDR `ks` | ، / point |
| ksb | Shambala | comma | TZ: CLDR `en_TZ` | comma / point |
| ksd | Kuanua (Tolai) | comma | PG: CLDR `en_PG` | comma / point |
| ksf | Bafia | point | CLDR `ksf` | space / comma |
| ksh | Kölsch | point | CLDR `ksh` | space / comma |
| ksj | Uare | comma | PG: CLDR `en_PG` | comma / point |
| ksr | Borong | comma | PG: CLDR `en_PG` | comma / point |
| kss | Southern Kisi | comma | LR: CLDR `en_LR` | comma / point |
| ksw | S'gaw Karen | comma | MM: CLDR `my` | comma / point |
| ktb | Kambaata | comma | ET: CLDR `am` | comma / point |
| ktj | Plapo Krumen | point | CI: CLDR `fr_CI` | space / comma |
| ktu | Kituba | point | CD: CLDR `fr_CD` | space / comma |
| ktz | Juǀʼhoan | comma | NA: CLDR `en_NA` | comma / point |
| ku | Kurdish (Kurmanji) | point | CLDR `ku` | point / comma |
| kua | Kuanyama | comma | NA: CLDR `en_NA` | comma / point |
| kud | 'Auhelawa | comma | PG: CLDR `en_PG` | comma / point |
| kue | Kuman | comma | PG: CLDR `en_PG` | comma / point |
| kuj | Kuria | comma | TZ: CLDR `en_TZ` | comma / point |
| kum | Kumyk | point | RU: CLDR `ru` | space / comma |
| kup | Kunimaipa | comma | PG: CLDR `en_PG` | comma / point |
| kus | Kusaal | comma | GH: CLDR `en_GH` | comma / point |
| kux | Kukatja | comma | AU: CLDR `en_AU` | comma / point |
| kv | Komi-Zyrian | point | RU: CLDR `ru` | space / comma |
| kvb | Kubu | point | ID: CLDR `id` | point / comma |
| kvg | Kuni-Boazi | comma | PG: CLDR `en_PG` | comma / point |
| kvn | Border Guna | point | CO: CLDR `es_CO` | point / comma |
| kvr | Kerinci | point | ID: CLDR `id` | point / comma |
| kwd | Kwaio | comma | SB: CLDR `en_SB` | comma / point |
| kwf | Kwara'ae | comma | SB: CLDR `en_SB` | comma / point |
| kwi | Awa Pit | point | CO: CLDR `es_CO` | point / comma |
| kwk | Kwak'wala | comma | CA: CLDR `en_CA` | comma / point |
| kxc | Konso | comma | ET: CLDR `am` | comma / point |
| kxd | Brunei Malay | point | BN: CLDR `ms_BN` | point / comma |
| kxm | Northern Khmer | comma | TH: CLDR `th` | comma / point |
| kxv | Kuvi | comma | CLDR `kxv` | comma / point |
| kxw | Konai | comma | PG: CLDR `en_PG` | comma / point |
| ky | Kyrgyz | point | CLDR `ky` | space / comma |
| kyc | Kyaka | comma | PG: CLDR `en_PG` | comma / point |
| kyf | Kouya | point | CI: CLDR `fr_CI` | space / comma |
| kyq | Kenga | point | TD: CLDR `fr_TD` | space / comma |
| kyu | Kayah | comma | MM: CLDR `my` | comma / point |
| kyz | Kayabí | point | BR: CLDR `pt_BR` | point / comma |
| la-eccl | Ecclesiastical Latin | comma | no longer spoken |  |
| lac | Lacandon | comma | MX: CLDR `es_MX` | comma / point |
| lad | Ladino | comma | IL: CLDR `he` | comma / point |
| lag | Rangi | comma | TZ: CLDR `en_TZ` | comma / point |
| laj | Lango | comma | UG: CLDR `en_UG` | comma / point |
| las | Lama | point | TG: CLDR `fr_TG` | space / comma |
| lbe | Lak | point | RU: CLDR `ru` | space / comma |
| lbk | Central Bontok | comma | PH: CLDR `en_PH` | comma / point |
| lbw | Tolaki | point | ID: CLDR `id` | point / comma |
| lbx | Lawangan | point | ID: CLDR `id` | point / comma |
| lch | Luchazi | point | AO: CLDR `pt_AO` | space / comma |
| lcm | Tungag | comma | PG: CLDR `en_PG` | comma / point |
| lcp | Western Lawa | comma | CN: CLDR `zh` | comma / point |
| leb | Lala-Bisa | comma | ZM: CLDR `en_ZM` | comma / point |
| led | Lendu | point | CD: CLDR `fr_CD` | space / comma |
| lep | Lepcha | comma | IN: CLDR `en_IN` | comma / point |
| leu | Kara (Papua New Guinea) | comma | PG: CLDR `en_PG` | comma / point |
| lew | Ledo Kaili | point | ID: CLDR `id` | point / comma |
| lez | Lezgian | point | RU: CLDR `ru` | space / comma |
| lfn | Lingua Franca Nova | point | as CLDR `eo` | space / comma |
| lg | Luganda | comma | UG: CLDR `en_UG` | comma / point |
| lgg | Lugbara | comma | UG: CLDR `en_UG` | comma / point |
| lhu | Lahu | comma | CN: CLDR `zh` | comma / point |
| li | Limburgish | point | NL: CLDR `nl` | point / comma |
| lia | West-Central Limba | comma | SL: CLDR `en_SL` | comma / point |
| lid | Nyindrou | comma | PG: CLDR `en_PG` | comma / point |
| lif | Limbu | comma | NP: CLDR `ne` | comma / point |
| lij | Ligurian | point | CLDR `lij` | point / comma |
| lik | Liko | point | CD: CLDR `fr_CD` | space / comma |
| lil | Lillooet | comma | CA: CLDR `en_CA` | comma / point |
| liq | Libido | comma | ET: CLDR `am` | comma / point |
| lis | Lisu | comma | CN: CLDR `zh` | comma / point |
| liv | Livonian | point | LV: CLDR `lv` | space / comma |
| ljp | Lampung Api | point | ID: CLDR `id` | point / comma |
| lkt | Lakota | comma | US: CLDR `en_US` | comma / point |
| lld | Ladin | point | CLDR `lld` | point / comma |
| llg | Lole | point | ID: CLDR `id` | point / comma |
| llu | Lau | comma | SB: CLDR `en_SB` | comma / point |
| lmd | Lumun | comma | SD: CLDR `ar_SD` | comma / point |
| lmo | Lombard | point | CLDR `lmo` | apostrophe / comma |
| lmp | Limbum | comma | CLDR `en_CM` | comma / point |
| lmy | Lamboya | point | ID: CLDR `id` | point / comma |
| ln | Lingala | point | CLDR `ln` | point / comma |
| lns | Lamnso' | point | CM: CLDR `fr_CM` | space / comma |
| lob | Lobi | point | BF: CLDR `fr_BF` | space / comma |
| lok | Loko | comma | SL: CLDR `en_SL` | comma / point |
| lol | Mongo | point | CD: CLDR `fr_CD` | space / comma |
| lot | Otuho | comma | SS: CLDR `en_SS` | comma / point |
| lou | Louisiana Creole | comma | US: CLDR `en_US` | comma / point |
| loz | Lozi | comma | ZM: CLDR `en_ZM` | comma / point |
| lrc | Northern Luri | comma | IR: CLDR `fa` | comma / point |
| lsi | Lacid | comma | MM: CLDR `my` | comma / point |
| lsm | Saamia | comma | UG: CLDR `en_UG` | comma / point |
| ltg | Latgalian | point | CLDR `ltg` | space / comma |
| lua | Luba-Lulua | point | CD: CLDR `fr_CD` | space / comma |
| lub | Luba-Katanga | point | CLDR `lu` | point / comma |
| luc | Aringa | comma | UG: CLDR `en_UG` | comma / point |
| lue | Luvale | comma | ZM: CLDR `en_ZM` | comma / point |
| lun | Lunda | comma | ZM: CLDR `en_ZM` | comma / point |
| luo | Luo | comma | KE: CLDR `en_KE` | comma / point |
| lus | Mizo | comma | IN: CLDR `en_IN` | comma / point |
| lut | Lushootseed | comma | US: CLDR `en_US` | comma / point |
| luy | Luyia | comma | KE: CLDR `en_KE` | comma / point |
| lwl | Eastern Lawa | comma | TH: CLDR `th` | comma / point |
| lww | Lewo | comma | VU: CLDR `en_VU` | comma / point |
| lyn | Luyana | comma | ZM: CLDR `en_ZM` | comma / point |
| lzz | Laz | point | TR: CLDR `tr` | point / comma |
| maa | Tecóatl Mazatec | comma | MX: CLDR `es_MX` | comma / point |
| mad | Madurese | point | ID: CLDR `id` | point / comma |
| maf | Mafa | point | CM: CLDR `fr_CM` | space / comma |
| mag | Magahi | comma | IN: CLDR `en_IN` | comma / point |
| mah | Marshallese | comma | MH: CLDR `en_MH` | comma / point |
| mai | Maithili | comma | CLDR `mai` | comma / point |
| maj | Jalapa Mazatec | comma | MX: CLDR `es_MX` | comma / point |
| mak | Makassarese | point | ID: CLDR `id` | point / comma |
| mam | Mam | comma | GT: CLDR `es_GT` | comma / point |
| map-pro | Proto-Austronesian | comma | no longer spoken |  |
| mas | Maasai | comma | KE: CLDR `en_KE` | comma / point |
| mau | Huautla Mazatec | comma | MX: CLDR `es_MX` | comma / point |
| maz | Central Mazahua | comma | MX: CLDR `es_MX` | comma / point |
| mbc | Macuxi | point | BR: CLDR `pt_BR` | point / comma |
| mbd | Dibabawon Manobo | comma | PH: CLDR `en_PH` | comma / point |
| mbh | Mangseng | comma | PG: CLDR `en_PG` | comma / point |
| mbi | Ilianen Manobo | comma | PH: CLDR `en_PH` | comma / point |
| mbl | Maxakalí | point | BR: CLDR `pt_BR` | point / comma |
| mbs | Sarangani Manobo | comma | PH: CLDR `en_PH` | comma / point |
| mbt | Matigsalug Manobo | comma | PH: CLDR `en_PH` | comma / point |
| mca | Maká | point | PY: CLDR `es_PY` | point / comma |
| mcb | Machiguenga | comma | PE: CLDR `es_PE` | comma / point |
| mcd | Sharanahua | comma | PE: CLDR `es_PE` | comma / point |
| mcf | Matsés | comma | PE: CLDR `es_PE` | comma / point |
| mch | Ye'kwana | point | VE: CLDR `es_VE` | point / comma |
| mck | Mbunda | point | AO: CLDR `pt_AO` | space / comma |
| mcp | Makaa | point | CM: CLDR `fr_CM` | space / comma |
| mcq | Ese (Managalasi) | comma | PG: CLDR `en_PG` | comma / point |
| mcr | Menya | comma | PG: CLDR `en_PG` | comma / point |
| mcu | Cameroon Mambila | point | CM: CLDR `fr_CM` | space / comma |
| mde | Maba | point | TD: CLDR `fr_TD` | space / comma |
| mdf | Moksha | point | RU: CLDR `ru` | space / comma |
| mdh | Maguindanaon | comma | PH: CLDR `en_PH` | comma / point |
| mdj | Mangbetu | point | CD: CLDR `fr_CD` | space / comma |
| mdr | Mandar | point | ID: CLDR `id` | point / comma |
| mdy | Maale | comma | ET: CLDR `am` | comma / point |
| med | Melpa | comma | PG: CLDR `en_PG` | comma / point |
| mek | Mekeo | comma | PG: CLDR `en_PG` | comma / point |
| mel | Central Melanau | comma | MY: CLDR `ms` | comma / point |
| men | Mende | comma | SL: CLDR `en_SL` | comma / point |
| meq | Merey | point | CM: CLDR `fr_CM` | space / comma |
| mer | Meru | comma | KE: CLDR `en_KE` | comma / point |
| meu | Motu | comma | PG: CLDR `en_PG` | comma / point |
| mev | Mano | comma | LR: CLDR `en_LR` | comma / point |
| mey | Hassaniyya Arabic | point | DZ: CLDR `fr_DZ` | space / comma |
| mfa | Patani Malay | comma | TH: CLDR `th` | comma / point |
| mfb | Bangka Malay | point | ID: CLDR `id` | point / comma |
| mfe | Mauritian Creole | comma | MU: CLDR `en_MU` | comma / point |
| mfh | Matal | point | CM: CLDR `fr_CM` | space / comma |
| mfi | Wandala | point | CM: CLDR `fr_CM` | space / comma |
| mfn | Mbembe (Cross River) | comma | NG: CLDR `en_NG` | comma / point |
| mfq | Moba | point | TG: CLDR `fr_TG` | space / comma |
| mfv | Mandjak | point | SN: CLDR `fr_SN` | space / comma |
| mfy | Mayo | comma | MX: CLDR `es_MX` | comma / point |
| mg | Malagasy | point | MG: CLDR `fr_MG` | space / comma |
| mga | Middle Irish | comma | no longer spoken |  |
| mgd | Moru | comma | SS: CLDR `en_SS` | comma / point |
| mge | Mango | point | TD: CLDR `fr_TD` | space / comma |
| mgh | Makhuwa-Meetto | point | CLDR `mgh` | point / comma |
| mgo | Metaʼ | point | CM: CLDR `fr_CM` | space / comma |
| mgq | Malila | comma | TZ: CLDR `en_TZ` | comma / point |
| mgv | Matengo | comma | TZ: CLDR `en_TZ` | comma / point |
| mhi | Ma'di | comma | UG: CLDR `en_UG` | comma / point |
| mhl | Mauwake | comma | PG: CLDR `en_PG` | comma / point |
| mhn | Mòcheno | point | IT: CLDR `it` | point / comma |
| mhr | Meadow Mari | point | RU: CLDR `ru` | space / comma |
| mi | Māori | comma | CLDR `mi` | comma / point |
| mic | Mi'kmaq | comma | CA: CLDR `en_CA` | comma / point |
| mie | Ocotepec Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mif | Mofu-Gudur | point | CM: CLDR `fr_CM` | space / comma |
| mim | Alacatlatzala Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| min | Minangkabau | point | ID: CLDR `id` | point / comma |
| miq | Miskito | comma | NI: CLDR `es_NI` | comma / point |
| miy | Ayutla Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mjc | San Juan Colorado Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mjg | Monguor | comma | CN: CLDR `zh` | comma / point |
| mkj | Mokilese | comma | FM: CLDR `en_FM` | comma / point |
| mkl | Mokole | point | BJ: CLDR `fr_BJ` | space / comma |
| mkn | Kupang Malay | point | ID: CLDR `id` | point / comma |
| mkw | Munukutuba | point | CG: CLDR `fr_CG` | space / comma |
| mkz | Makasae | point | TL: CLDR `pt_TL` | space / comma |
| mle | Manambu | comma | PG: CLDR `en_PG` | comma / point |
| mlp | Bargam | comma | PG: CLDR `en_PG` | comma / point |
| mls | Masalit | comma | SD: CLDR `ar_SD` | comma / point |
| mmn | Mamanwa | comma | PH: CLDR `en_PH` | comma / point |
| mmo | Mangga Buang | comma | PG: CLDR `en_PG` | comma / point |
| mmr | Xong | comma | CN: CLDR `zh` | comma / point |
| mmx | Madak | comma | PG: CLDR `en_PG` | comma / point |
| mna | Mbula | comma | PG: CLDR `en_PG` | comma / point |
| mnb | Muna | point | ID: CLDR `id` | point / comma |
| mnc | Manchu | comma | CN: CLDR `zh` | comma / point |
| mnh | Mono | point | CD: CLDR `fr_CD` | space / comma |
| mni | Meitei | comma | CLDR `mni` | comma / point |
| mnk | Mandinka | point | SN: CLDR `fr_SN` | space / comma |
| mns | Northern Mansi | point | RU: CLDR `ru` | space / comma |
| mnv | Rennellese | comma | SB: CLDR `en_SB` | comma / point |
| mnw | Mon | comma | MM: CLDR `my` | comma / point |
| moa | Mwan | point | CI: CLDR `fr_CI` | space / comma |
| moe | Innu | comma | CA: CLDR `en_CA` | comma / point |
| moh | Mohawk | comma | CA: CLDR `en_CA` | comma / point |
| mop | Mopan Maya | comma | BZ: CLDR `en_BZ` | comma / point |
| mor | Moro | comma | SD: CLDR `ar_SD` | comma / point |
| mos | Mooré | point | BF: CLDR `fr_BF` | space / comma |
| moz | Mukulu | point | TD: CLDR `fr_TD` | space / comma |
| mpg | Marba | point | TD: CLDR `fr_TD` | space / comma |
| mph | Mawng | comma | AU: CLDR `en_AU` | comma / point |
| mpj | Martu Wangka | comma | AU: CLDR `en_AU` | comma / point |
| mpm | Yosondúa Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mpp | Migabac | comma | PG: CLDR `en_PG` | comma / point |
| mps | Dadibi | comma | PG: CLDR `en_PG` | comma / point |
| mpt | Mian | comma | PG: CLDR `en_PG` | comma / point |
| mpx | Misima | comma | PG: CLDR `en_PG` | comma / point |
| mqb | Mbuko | point | CM: CLDR `fr_CM` | space / comma |
| mqj | Mamasa | point | ID: CLDR `id` | point / comma |
| mqs | West Makian | point | ID: CLDR `id` | point / comma |
| mrh | Mara | comma | IN: CLDR `en_IN` | comma / point |
| mrj | Hill Mari | point | RU: CLDR `ru` | space / comma |
| mro | Mru | comma | BD: CLDR `bn` | comma / point |
| msb | Masbatenyo | comma | PH: CLDR `en_PH` | comma / point |
| msc | Sankaran Maninka | point | GN: CLDR `fr_GN` | space / comma |
| msk | Mansaka | comma | PH: CLDR `en_PH` | comma / point |
| msm | Agusan Manobo | comma | PH: CLDR `en_PH` | comma / point |
| mt | Maltese | comma | CLDR `mt` | comma / point |
| mta | Cotabato Manobo | comma | PH: CLDR `en_PH` | comma / point |
| mto | Totontepec Mixe | comma | MX: CLDR `es_MX` | comma / point |
| mtp | Weenhayek | point | BO: CLDR `es_BO` | point / comma |
| mtq | Muong | point | VN: CLDR `vi` | point / comma |
| mtr | Mewari | comma | IN: CLDR `en_IN` | comma / point |
| mua | Mundang | point | CLDR `mua` | point / comma |
| mup | Malvi | comma | IN: CLDR `en_IN` | comma / point |
| mur | Murle | comma | SS: CLDR `en_SS` | comma / point |
| mus | Muscogee | comma | US: CLDR `en_US` | comma / point |
| muy | Muyang | point | CM: CLDR `fr_CM` | space / comma |
| mva | Manam | comma | PG: CLDR `en_PG` | comma / point |
| mvi | Miyako | comma | JP: CLDR `ja` | comma / point |
| mwf | Murrinh-Patha | comma | AU: CLDR `en_AU` | comma / point |
| mwl | Mirandese | point | PT: CLDR `pt_PT` | space / comma |
| mwm | Sar | point | TD: CLDR `fr_TD` | space / comma |
| mwp | Kala Lagaw Ya | comma | AU: CLDR `en_AU` | comma / point |
| mwv | Mentawai | point | ID: CLDR `id` | point / comma |
| mww | White Hmong | comma | US: CLDR `en_US` | comma / point |
| mxb | Tezoatlán Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mxc | Manyika | comma | ZW: CLDR `en_ZW` | comma / point |
| mxt | Jamiltepec Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mxv | Metlatónoc Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| myk | Mamara Senoufo | point | ML: CLDR `fr_ML` | space / comma |
| myu | Mundurukú | point | BR: CLDR `pt_BR` | point / comma |
| myv | Erzya | point | RU: CLDR `ru` | space / comma |
| myw | Muyuw | comma | PG: CLDR `en_PG` | comma / point |
| myx | Masaba | comma | UG: CLDR `en_UG` | comma / point |
| mza | Zacatepec Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| mzb | Tumzabt | point | DZ: CLDR `fr_DZ` | space / comma |
| mzi | Ixcatlán Mazatec | comma | MX: CLDR `es_MX` | comma / point |
| mzk | Mambila | comma | NG: CLDR `en_NG` | comma / point |
| mzq | Mori Atas | point | ID: CLDR `id` | point / comma |
| nab | Nambikuara | point | BR: CLDR `pt_BR` | point / comma |
| naf | Nabak | comma | PG: CLDR `en_PG` | comma / point |
| nag | Nagamese | comma | IN: CLDR `en_IN` | comma / point |
| nak | Nakanai | comma | PG: CLDR `en_PG` | comma / point |
| nal | Nalik | comma | PG: CLDR `en_PG` | comma / point |
| nan | Min Nan | comma | CN: CLDR `zh` | comma / point |
| nap | Neapolitan | point | IT: CLDR `it` | point / comma |
| naq | Khoekhoe | comma | NA: CLDR `en_NA` | comma / point |
| nas | Naasioi | comma | PG: CLDR `en_PG` | comma / point |
| nba | Nyemba | point | AO: CLDR `pt_AO` | space / comma |
| nce | Yale | comma | PG: CLDR `en_PG` | comma / point |
| nch | Central Huasteca Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nci | Classical Nahuatl | comma | no longer spoken |  |
| nck | Na-kara | comma | AU: CLDR `en_AU` | comma / point |
| ncl | Michoacán Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| ncu | Chumburung | comma | GH: CLDR `en_GH` | comma / point |
| ndc | Ndau | point | MZ: CLDR `pt_MZ` | space / comma |
| nde | Northern Ndebele | comma | ZW: CLDR `en_ZW` | comma / point |
| ndo | Ndonga | comma | NA: CLDR `en_NA` | comma / point |
| nds | Low German | point | CLDR `nds` | point / comma |
| new | Newar | comma | NP: CLDR `ne` | comma / point |
| nfa | Dhao | point | ID: CLDR `id` | point / comma |
| ngb | Northern Ngbandi | point | CD: CLDR `fr_CD` | space / comma |
| ngh | Nǀuu | point | ZA: CLDR `en_ZA` | space / comma |
| ngi | Ngizim | comma | NG: CLDR `en_NG` | comma / point |
| ngl | Lomwe | point | MZ: CLDR `pt_MZ` | space / comma |
| ngu | Guerrero Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhd | Chiripá | point | PY: CLDR `es_PY` | point / comma |
| nhe | Eastern Huasteca Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhg | Tetelcingo Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhi | Zacatlán-Ahuacatlán-Tepetzintla Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhn | Central Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nho | Takuu | comma | PG: CLDR `en_PG` | comma / point |
| nhr | Naro | comma | BW: CLDR `en_BW` | comma / point |
| nhu | Noone | point | CM: CLDR `fr_CM` | space / comma |
| nhw | Western Huasteca Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nhx | Isthmus Nahuatl (Mecayapan) | comma | MX: CLDR `es_MX` | comma / point |
| nhy | Northern Oaxaca Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nia | Nias | point | ID: CLDR `id` | point / comma |
| nii | Nii | comma | PG: CLDR `en_PG` | comma / point |
| nij | Ngaju | point | ID: CLDR `id` | point / comma |
| nio | Nganasan | point | RU: CLDR `ru` | space / comma |
| nit | Southeastern Kolami | comma | IN: CLDR `en_IN` | comma / point |
| niu | Niuean | comma | NU: CLDR `en_NU` | comma / point |
| niv | Nivkh | point | RU: CLDR `ru` | space / comma |
| njo | Ao Naga | comma | IN: CLDR `en_IN` | comma / point |
| nkr | Nukuoro | comma | FM: CLDR `en_FM` | comma / point |
| nku | Bouna Kulango | point | CI: CLDR `fr_CI` | space / comma |
| nlg | Gela | comma | SB: CLDR `en_SB` | comma / point |
| nlv | Orizaba Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nmy | Namuyi | comma | CN: CLDR `zh` | comma / point |
| nmz | Nawdm | point | TG: CLDR `fr_TG` | space / comma |
| nn | Norwegian Nynorsk | point | CLDR `nn` | space / comma |
| nna | Nyangumarta | comma | AU: CLDR `en_AU` | comma / point |
| nnb | Nande | point | CD: CLDR `fr_CD` | space / comma |
| nnh | Ngiemboon | point | CLDR `nnh` | point / comma |
| nnw | Southern Nuni | point | BF: CLDR `fr_BF` | space / comma |
| noa | Wounaan | point | CO: CLDR `es_CO` | point / comma |
| nod | Northern Thai | comma | TH: CLDR `th` | comma / point |
| noe | Nimadi | comma | IN: CLDR `en_IN` | comma / point |
| nog | Nogai | point | RU: CLDR `ru` | space / comma |
| non-runr | Old Norse (Younger Futhark) | comma | no longer spoken |  |
| non | Old Norse | comma | no longer spoken |  |
| nop | Numanggang | comma | PG: CLDR `en_PG` | comma / point |
| not | Nomatsiguenga | comma | PE: CLDR `es_PE` | comma / point |
| nou | Ewage-Notu | comma | PG: CLDR `en_PG` | comma / point |
| nov | Novial | point | as CLDR `eo` | space / comma |
| npl | Southeastern Puebla Nahuatl | comma | MX: CLDR `es_MX` | comma / point |
| nqo | N'Ko | comma | CLDR `nqo` | ، / point |
| nr | Southern Ndebele | point | CLDR `nr` | space / comma |
| nrf | Jèrriais | comma | JE: CLDR `en_JE` | comma / point |
| nrz | Lala | comma | PG: CLDR `en_PG` | comma / point |
| nse | Nsenga | comma | ZM: CLDR `en_ZM` | comma / point |
| nsk | Naskapi | comma | CA: CLDR `en_CA` | comma / point |
| nsn | Nehan | comma | PG: CLDR `en_PG` | comma / point |
| nso | Northern Sotho | comma | CLDR `nso` | comma / point |
| ntj | Ngaanyatjarra | comma | AU: CLDR `en_AU` | comma / point |
| ntm | Nateni | point | BJ: CLDR `fr_BJ` | space / comma |
| ntp | Northern Tepehuan | comma | MX: CLDR `es_MX` | comma / point |
| ntu | Natügu | comma | SB: CLDR `en_SB` | comma / point |
| nuj | Nyole | comma | UG: CLDR `en_UG` | comma / point |
| nup | Nupe | comma | NG: CLDR `en_NG` | comma / point |
| nus | Nuer | comma | SS: CLDR `en_SS` | comma / point |
| nut | Nung | point | VN: CLDR `vi` | point / comma |
| nv | Navajo | comma | US: CLDR `en_US` | comma / point |
| nwb | Nyabwa | point | CI: CLDR `fr_CI` | space / comma |
| nwi | Southwest Tanna | comma | VU: CLDR `en_VU` | comma / point |
| nxq | Naxi | comma | CN: CLDR `zh` | comma / point |
| ny | Chichewa | comma | MW: CLDR `en_MW` | comma / point |
| nym | Nyamwezi | comma | TZ: CLDR `en_TZ` | comma / point |
| nyn | Nyankole | comma | UG: CLDR `en_UG` | comma / point |
| nyo | Nyoro | comma | UG: CLDR `en_UG` | comma / point |
| nyu | Nyungwe | point | MZ: CLDR `pt_MZ` | space / comma |
| nyy | Nyakyusa | comma | TZ: CLDR `en_TZ` | comma / point |
| nzi | Nzema | comma | GH: CLDR `en_GH` | comma / point |
| oaa | Uilta | point | RU: CLDR `ru` | space / comma |
| oc | Occitan | point | CLDR `oc` | space / comma |
| ofs | Old Frisian | comma | no longer spoken |  |
| oj | Ojibwe | comma | CA: CLDR `en_CA` | comma / point |
| ojp | Old Japanese | comma | no longer spoken |  |
| oka | Okanagan | comma | CA: CLDR `en_CA` | comma / point |
| oki | Okiek | comma | KE: CLDR `en_KE` | comma / point |
| okm | Middle Korean | comma | no longer spoken |  |
| okr | Kirike | comma | NG: CLDR `en_NG` | comma / point |
| okv | Orokaiva | comma | PG: CLDR `en_PG` | comma / point |
| olo | Livvi | point | RU: CLDR `ru` | space / comma |
| omb | East Ambae | comma | VU: CLDR `en_VU` | comma / point |
| omw | South Tairora | comma | PG: CLDR `en_PG` | comma / point |
| one | Oneida | comma | CA: CLDR `en_CA` | comma / point |
| ong | Olo | comma | PG: CLDR `en_PG` | comma / point |
| ons | Ono | comma | PG: CLDR `en_PG` | comma / point |
| ood | O'odham | comma | US: CLDR `en_US` | comma / point |
| opm | Oksapmin | comma | PG: CLDR `en_PG` | comma / point |
| or | Odia | comma | CLDR `or` | comma / point |
| orv | Old East Slavic | comma | no longer spoken |  |
| os | Ossetian | point | CLDR `os` | space / comma |
| osa | Osage | comma | US: CLDR `en_US` | comma / point |
| osc | Oscan | comma | no longer spoken |  |
| osp | Old Spanish | comma | no longer spoken |  |
| osx | Old Saxon | comma | no longer spoken |  |
| ote | Mezquital Otomi | comma | MX: CLDR `es_MX` | comma / point |
| otm | Eastern Highland Otomi | comma | MX: CLDR `es_MX` | comma / point |
| otn-old | Tenango Otomi (letters of 1979) | comma | MX: CLDR `es_MX` | comma / point |
| otn | Tenango Otomi | comma | MX: CLDR `es_MX` | comma / point |
| otq | Querétaro Otomi | comma | MX: CLDR `es_MX` | comma / point |
| pab | Paresi | point | BR: CLDR `pt_BR` | point / comma |
| pac | Pacoh | point | VN: CLDR `vi` | point / comma |
| pag | Pangasinan | comma | PH: CLDR `en_PH` | comma / point |
| pah | Tenharim | point | BR: CLDR `pt_BR` | point / comma |
| pal | Middle Persian | comma | no longer spoken |  |
| pam | Kapampangan | comma | PH: CLDR `en_PH` | comma / point |
| pap | Papiamento | point | CW: CLDR `nl_CW` | point / comma |
| pau | Palauan | comma | PW: CLDR `en_PW` | comma / point |
| pbb | Nasa Yuwe | point | CO: CLDR `es_CO` | point / comma |
| pbu | Northern Pashto | point | AF: CLDR `ps` | point / comma |
| pbv | Pnar | comma | IN: CLDR `en_IN` | comma / point |
| pcc | Bouyei | comma | CN: CLDR `zh` | comma / point |
| pcd | Picard | point | FR: CLDR `fr` | space / comma |
| pcm | Nigerian Pidgin | comma | CLDR `pcm` | comma / point |
| pdc | Pennsylvania German | comma | US: CLDR `en_US` | comma / point |
| pdt | Plautdietsch | comma | CA: CLDR `en_CA` | comma / point |
| peg | Pengo | comma | IN: CLDR `en_IN` | comma / point |
| peo | Old Persian | comma | no longer spoken |  |
| pfl | Palatine German | point | DE: CLDR `de` | point / comma |
| pga | Juba Arabic | comma | SS: CLDR `en_SS` | comma / point |
| pgd | Gandhari | comma | no longer spoken |  |
| phl | Palula | comma | PK: CLDR `en_PK` | comma / point |
| pib | Yine | comma | PE: CLDR `es_PE` | comma / point |
| pil | Yom | point | BJ: CLDR `fr_BJ` | space / comma |
| pio | Piapoco | point | CO: CLDR `es_CO` | point / comma |
| pir | Piratapuyo | point | BR: CLDR `pt_BR` | point / comma |
| pis | Pijin | comma | SB: CLDR `en_SB` | comma / point |
| piu | Pintupi-Luritja | comma | AU: CLDR `en_AU` | comma / point |
| pjt | Pitjantjatjara | comma | AU: CLDR `en_AU` | comma / point |
| pko | Pökoot | comma | KE: CLDR `en_KE` | comma / point |
| pli | Pali | comma | GB: CLDR `en_GB` | comma / point |
| plk | Kohistani Shina | comma | PK: CLDR `en_PK` | comma / point |
| pll | Shwe Palaung | comma | MM: CLDR `my` | comma / point |
| pls | San Marcos Tlacoyalco Popoloca | comma | MX: CLDR `es_MX` | comma / point |
| plw | Brooke's Point Palawano | comma | PH: CLDR `en_PH` | comma / point |
| pma | Paamese | comma | VU: CLDR `en_VU` | comma / point |
| pms | Piedmontese | point | CLDR `pms` | point / comma |
| pmy | Papuan Malay | point | ID: CLDR `id` | point / comma |
| pnb | Western Punjabi | comma | PK: CLDR `en_PK` | comma / point |
| pnt | Pontic | point | GR: CLDR `el` | point / comma |
| pnz | Pana | point | CF: CLDR `fr_CF` | space / comma |
| poc | Poqomam | comma | GT: CLDR `es_GT` | comma / point |
| poe | San Juan Atzingo Popoloca | comma | MX: CLDR `es_MX` | comma / point |
| poh | Poqomchi' | comma | GT: CLDR `es_GT` | comma / point |
| poi | Highland Popoluca | comma | MX: CLDR `es_MX` | comma / point |
| pon | Pohnpeian | comma | FM: CLDR `en_FM` | comma / point |
| pov | Upper Guinea Crioulo | point | GW: CLDR `pt_GW` | space / comma |
| pox | Polabian | comma | no longer spoken |  |
| poz-pro | Proto-Malayo-Polynesian | comma | no longer spoken |  |
| ppl | Nawat (Pipil) | comma | SV: CLDR `es_SV` | comma / point |
| ppo | Folopa | comma | PG: CLDR `en_PG` | comma / point |
| pps | San Luis Temalacayuca Popoloca | comma | MX: CLDR `es_MX` | comma / point |
| pqm | Maliseet-Passamaquoddy | comma | CA: CLDR `en_CA` | comma / point |
| prf | Paranan | comma | PH: CLDR `en_PH` | comma / point |
| prg | Prussian | point | CLDR `prg` | space / comma |
| prk | Wa | comma | MM: CLDR `my` | comma / point |
| prq | Ashéninka Perené | comma | PE: CLDR `es_PE` | comma / point |
| prs | Dari | comma | CLDR `fa_AF` | comma / point |
| ps | Pashto | point | CLDR `ps` | point / comma |
| pta | Paĩ Tavyterã | point | PY: CLDR `es_PY` | point / comma |
| ptp | Patep | comma | PG: CLDR `en_PG` | comma / point |
| ptu | Bambam | point | ID: CLDR `id` | point / comma |
| puu | Punu | point | GA: CLDR `fr_GA` | space / comma |
| pwg | Gapapaiwa | comma | PG: CLDR `en_PG` | comma / point |
| pwn | Paiwan | comma | TW: CLDR `zh_Hant` | comma / point |
| pwo | Pwo Karen | comma | MM: CLDR `my` | comma / point |
| pwr | Powari | comma | IN: CLDR `en_IN` | comma / point |
| qu | Quechua | comma | CLDR `qu` | comma / point |
| qub | Huallaga Quechua | comma | PE: CLDR `es_PE` | comma / point |
| quc | K'iche' | comma | CLDR `quc` | comma / point |
| quf | Lambayeque Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qug | Chimborazo Kichwa | point | EC: CLDR `es_EC` | point / comma |
| quh | South Bolivian Quechua | point | BO: CLDR `es_BO` | point / comma |
| qui | Quileute | comma | US: CLDR `en_US` | comma / point |
| qul | North Bolivian Quechua | point | BO: CLDR `es_BO` | point / comma |
| qum | Sipakapense | comma | GT: CLDR `es_GT` | comma / point |
| quv | Sakapulteko | comma | GT: CLDR `es_GT` | comma / point |
| quy | Ayacucho Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qva | Ambo-Pasco Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvc | Cajamarca Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvh | Huamalíes Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvm | Margos-Yarowilca-Lauricocha Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvn | North Junín Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvo | Napo Kichwa | comma | PE: CLDR `es_PE` | comma / point |
| qvw | Huaylla Wanca Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qvz | Northern Pastaza Quichua | point | EC: CLDR `es_EC` | point / comma |
| qwh | Huaylas Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qxn | Northern Conchucos Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qxo | Southern Conchucos Quechua | comma | PE: CLDR `es_PE` | comma / point |
| qya | Quenya | comma | as CLDR `en` | comma / point |
| rag | Logooli | comma | KE: CLDR `en_KE` | comma / point |
| raj | Rajasthani | comma | CLDR `raj` | comma / point |
| ram | Canela | point | BR: CLDR `pt_BR` | point / comma |
| rap | Rapa Nui | point | CL: CLDR `es_CL` | point / comma |
| rar | Cook Islands Māori | comma | CK: CLDR `en_CK` | comma / point |
| raw | Rawang | comma | MM: CLDR `my` | comma / point |
| rcf | Réunion Creole | point | RE: CLDR `fr_RE` | space / comma |
| rej | Rejang | point | ID: CLDR `id` | point / comma |
| rel | Rendille | comma | KE: CLDR `en_KE` | comma / point |
| rgn | Romagnol | point | IT: CLDR `it` | point / comma |
| rgu | Ringgou | point | ID: CLDR `id` | point / comma |
| rhg | Rohingya | comma | MM: CLDR `my` | comma / point |
| rif | Tarifit | point | CLDR `rif` | space / comma |
| rjs | Rajbanshi | comma | NP: CLDR `ne` | comma / point |
| rkb | Rikbaktsa | point | BR: CLDR `pt_BR` | point / comma |
| rki | Rakhine | comma | MM: CLDR `my` | comma / point |
| rkt | Rangpuri | comma | BD: CLDR `bn` | comma / point |
| rm | Romansh | point | CLDR `rm` | space / comma |
| rmb | Rembarrnga | comma | AU: CLDR `en_AU` | comma / point |
| rmc | Carpathian Romani | point | SK: CLDR `sk` | space / comma |
| rmf | Finnish Romani | point | FI: CLDR `fi` | space / comma |
| rmn | Balkan Romani | point | RS: CLDR `sr` | point / comma |
| rmo | Sinte Romani | comma | CH: CLDR `de_CH` | apostrophe / point |
| rmy | Vlax Romani | point | RO: CLDR `ro` | point / comma |
| rng | Ronga | point | MZ: CLDR `pt_MZ` | space / comma |
| rob | Tae' | point | ID: CLDR `id` | point / comma |
| rol | Romblomanon | comma | PH: CLDR `en_PH` | comma / point |
| rom | Romani | point | RO: CLDR `ro` | point / comma |
| roo | Rotokas | comma | PG: CLDR `en_PG` | comma / point |
| rop | Kriol | comma | AU: CLDR `en_AU` | comma / point |
| row | Dela-Oenale | point | ID: CLDR `id` | point / comma |
| rro | Waima | comma | PG: CLDR `en_PG` | comma / point |
| rsk | Pannonian Rusyn | point | RS: CLDR `sr` | point / comma |
| rtm | Rotuman | comma | FJ: CLDR `en_FJ` | comma / point |
| rub | Gungu | comma | UG: CLDR `en_UG` | comma / point |
| rue | Rusyn | point | UA: CLDR `uk` | space / comma |
| rug | Roviana | comma | SB: CLDR `en_SB` | comma / point |
| run | Rundi | point | CLDR `rn` | point / comma |
| rup | Aromanian | point | RO: CLDR `ro` | point / comma |
| rut | Rutul | point | RU: CLDR `ru` | space / comma |
| rwo | Rawa | comma | PG: CLDR `en_PG` | comma / point |
| rys | Yaeyama | comma | JP: CLDR `ja` | comma / point |
| ryu | Okinawan | comma | JP: CLDR `ja` | comma / point |
| sa | Sanskrit | comma | CLDR `sa` | comma / point |
| saf | Safaliba | comma | GH: CLDR `en_GH` | comma / point |
| sah | Yakut | point | CLDR `sah` | space / comma |
| saq | Samburu | comma | KE: CLDR `en_KE` | comma / point |
| sas | Sasak | point | ID: CLDR `id` | point / comma |
| sat | Santali | comma | CLDR `sat` | comma / point |
| sav | Saafi-Saafi | point | SN: CLDR `fr_SN` | space / comma |
| saz | Saurashtra | comma | IN: CLDR `en_IN` | comma / point |
| sbe | Saliba | comma | PG: CLDR `en_PG` | comma / point |
| sbl | Botolan Sambal | comma | PH: CLDR `en_PH` | comma / point |
| sbs | Subiya | comma | NA: CLDR `en_NA` | comma / point |
| sc | Sardinian | point | CLDR `sc` | point / comma |
| sce | Dongxiang | comma | CN: CLDR `zh` | comma / point |
| sck | Sadri | comma | IN: CLDR `en_IN` | comma / point |
| scl | Shina (Gilgiti) | comma | PK: CLDR `en_PK` | comma / point |
| scn | Sicilian | point | CLDR `scn` | point / comma |
| sco | Scots | comma | GB: CLDR `en_GB` | comma / point |
| sdc | Sassarese | point | IT: CLDR `it` | point / comma |
| sdh | Southern Kurdish | comma | IR: CLDR `fa` | comma / point |
| sdn | Gallurese | point | IT: CLDR `it` | point / comma |
| se | Northern Sámi | point | CLDR `se` | space / comma |
| sef | Cebaara Senoufo | point | CI: CLDR `fr_CI` | space / comma |
| seh | Sena | point | CLDR `seh` | point / comma |
| sei | Seri | comma | MX: CLDR `es_MX` | comma / point |
| sem-pro | Proto-Semitic | comma | no longer spoken |  |
| ses | Koyraboro Senni | point | ML: CLDR `fr_ML` | space / comma |
| sey | Secoya | point | EC: CLDR `es_EC` | point / comma |
| sg | Sango | point | CLDR `sg` | point / comma |
| sga | Old Irish | comma | no longer spoken |  |
| sgh | Shughni | point | TJ: CLDR `tg` | space / comma |
| sgs | Samogitian | point | LT: CLDR `lt` | space / comma |
| sgw | Sebat Bet Gurage | comma | ET: CLDR `am` | comma / point |
| sgz | Sursurunga | comma | PG: CLDR `en_PG` | comma / point |
| shi | Tashelhit | point | CLDR `shi` | space / comma |
| shj | Shatt | comma | SD: CLDR `ar_SD` | comma / point |
| shk | Shilluk | comma | SS: CLDR `en_SS` | comma / point |
| shn | Shan | comma | CLDR `shn` | comma / point |
| shp | Shipibo-Konibo | comma | PE: CLDR `es_PE` | comma / point |
| sid | Sidaama | comma | ET: CLDR `am` | comma / point |
| sil | Tumulung Sisaala | comma | GH: CLDR `en_GH` | comma / point |
| sja | Epena | point | CO: CLDR `es_CO` | point / comma |
| sjd | Kildin Sámi | point | RU: CLDR `ru` | space / comma |
| sjn | Sindarin | comma | as CLDR `en` | comma / point |
| sjs | Senhaja de Srair | point | MA: CLDR `fr_MA` | point / comma |
| skr | Saraiki | comma | PK: CLDR `en_PK` | comma / point |
| sla-pro | Proto-Slavic | comma | no longer spoken |  |
| sll | Salt-Yui | comma | PG: CLDR `en_PG` | comma / point |
| slm | Pangutaran Sama | comma | PH: CLDR `en_PH` | comma / point |
| slr | Salar | comma | CN: CLDR `zh` | comma / point |
| slu | Selaru | point | ID: CLDR `id` | point / comma |
| sly | Selayarese | point | ID: CLDR `id` | point / comma |
| sm | Samoan | comma | WS: CLDR `en_WS` | comma / point |
| sma | South Sámi | point | SE: CLDR `sv` | space / comma |
| smj | Lule Sámi | point | SE: CLDR `sv` | space / comma |
| smk | Bolinao | comma | PH: CLDR `en_PH` | comma / point |
| sml | Central Sama | comma | PH: CLDR `en_PH` | comma / point |
| smn | Inari Sámi | point | CLDR `smn` | space / comma |
| sms | Skolt Sámi | point | FI: CLDR `fi` | space / comma |
| snc | Sinaugoro | comma | PG: CLDR `en_PG` | comma / point |
| snd | Sindhi | comma | CLDR `sd` | comma / point |
| snf | Noon | point | SN: CLDR `fr_SN` | space / comma |
| snk | Soninke | point | ML: CLDR `fr_ML` | space / comma |
| snn | Siona | point | CO: CLDR `es_CO` | point / comma |
| snw | Selee | comma | GH: CLDR `en_GH` | comma / point |
| snx | Sam | comma | PG: CLDR `en_PG` | comma / point |
| sny | Saniyo-Hiyewe | comma | PG: CLDR `en_PG` | comma / point |
| so | Somali | comma | CLDR `so` | comma / point |
| sog | Sogdian | comma | no longer spoken |  |
| soq | Kanasi | comma | PG: CLDR `en_PG` | comma / point |
| sor | Somrai | point | TD: CLDR `fr_TD` | space / comma |
| sou | Southern Thai | comma | TH: CLDR `th` | comma / point |
| soy | Miyobe | point | BJ: CLDR `fr_BJ` | space / comma |
| spl | Selepet | comma | PG: CLDR `en_PG` | comma / point |
| spn | Sanapaná | point | PY: CLDR `es_PY` | point / comma |
| spp | Supyire | point | ML: CLDR `fr_ML` | space / comma |
| spy | Sabaot | comma | KE: CLDR `en_KE` | comma / point |
| sri | Siriano | point | CO: CLDR `es_CO` | point / comma |
| srm | Saramaccan | point | SR: CLDR `nl_SR` | point / comma |
| srn | Sranan Tongo | point | SR: CLDR `nl_SR` | point / comma |
| srq | Sirionó | point | BO: CLDR `es_BO` | point / comma |
| srr | Serer | point | SN: CLDR `fr_SN` | space / comma |
| srs | Tsuut'ina | comma | CA: CLDR `en_CA` | comma / point |
| ss | Swati | point | CLDR `ss` | space / comma |
| ssd | Siroi | comma | PG: CLDR `en_PG` | comma / point |
| ssg | Seimat | comma | PG: CLDR `en_PG` | comma / point |
| ssy | Saho | comma | ER: CLDR `ti` | comma / point |
| st | Southern Sotho | comma | CLDR `st` | comma / point |
| stp | Southeastern Tepehuan | comma | MX: CLDR `es_MX` | comma / point |
| stq | Saterland Frisian | point | DE: CLDR `de` | point / comma |
| stv | Silt'e | comma | ET: CLDR `am` | comma / point |
| sty | Siberian Tatar | point | RU: CLDR `ru` | space / comma |
| su | Sundanese | point | CLDR `su` | point / comma |
| suc | Western Subanon | comma | PH: CLDR `en_PH` | comma / point |
| sue | Suena | comma | PG: CLDR `en_PG` | comma / point |
| suk | Sukuma | comma | TZ: CLDR `en_TZ` | comma / point |
| sur | Mwaghavul | comma | NG: CLDR `en_NG` | comma / point |
| sus | Susu | point | GN: CLDR `fr_GN` | space / comma |
| sux | Sumerian | comma | no longer spoken |  |
| suz | Sunuwar | comma | NP: CLDR `ne` | comma / point |
| sva | Svan | point | GE: CLDR `ka` | space / comma |
| swb | Maore Comorian | point | YT: CLDR `fr_YT` | space / comma |
| swi | Sui | comma | CN: CLDR `zh` | comma / point |
| swp | Suau | comma | PG: CLDR `en_PG` | comma / point |
| swv | Shekhawati | comma | IN: CLDR `en_IN` | comma / point |
| sxb | Suba | comma | KE: CLDR `en_KE` | comma / point |
| syc | Classical Syriac | comma | no longer spoken |  |
| syl | Sylheti | comma | BD: CLDR `bn` | comma / point |
| szl | Silesian | point | CLDR `szl` | space / comma |
| szy | Sakizaya | comma | TW: CLDR `zh_Hant` | comma / point |
| tab | Tabasaran | point | RU: CLDR `ru` | space / comma |
| tac | Lowland Tarahumara | comma | MX: CLDR `es_MX` | comma / point |
| taj | Eastern Tamang | comma | NP: CLDR `ne` | comma / point |
| tan | Tangale | comma | NG: CLDR `en_NG` | comma / point |
| tap | Taabwa | point | CD: CLDR `fr_CD` | space / comma |
| tar | Central Tarahumara | comma | MX: CLDR `es_MX` | comma / point |
| tav | Tatuyo | point | CO: CLDR `es_CO` | point / comma |
| tay | Atayal | comma | TW: CLDR `zh_Hant` | comma / point |
| tbc | Takia | comma | PG: CLDR `en_PG` | comma / point |
| tbk | Calamian Tagbanwa | comma | PH: CLDR `en_PH` | comma / point |
| tbl | Tboli | comma | PH: CLDR `en_PH` | comma / point |
| tbo | Tawala | comma | PG: CLDR `en_PG` | comma / point |
| tbw | Aborlan Tagbanwa | comma | PH: CLDR `en_PH` | comma / point |
| tbz | Ditammari | point | BJ: CLDR `fr_BJ` | space / comma |
| tca | Ticuna | point | BR: CLDR `pt_BR` | point / comma |
| tcf | Me'phaa of Malinaltepec | comma | MX: CLDR `es_MX` | comma / point |
| tcs | Torres Strait Creole | comma | AU: CLDR `en_AU` | comma / point |
| tcy | Tulu | comma | IN: CLDR `en_IN` | comma / point |
| tdd | Tai Nüa | comma | CN: CLDR `zh` | comma / point |
| tdt | Tetun Dili | point | TL: CLDR `pt_TL` | space / comma |
| ted | Tepo Krumen | point | CI: CLDR `fr_CI` | space / comma |
| tee | Huehuetla Tepehua | comma | MX: CLDR `es_MX` | comma / point |
| tem | Temne | comma | SL: CLDR `en_SL` | comma / point |
| teo | Teso | comma | UG: CLDR `en_UG` | comma / point |
| ter | Terena | point | BR: CLDR `pt_BR` | point / comma |
| tet | Tetum | point | TL: CLDR `pt_TL` | space / comma |
| tew | Tewa | comma | US: CLDR `en_US` | comma / point |
| tft | Ternate | point | ID: CLDR `id` | point / comma |
| tg | Tajik | point | CLDR `tg` | space / comma |
| tgj | Tagin | comma | IN: CLDR `en_IN` | comma / point |
| tgp | Tangoa | comma | VU: CLDR `en_VU` | comma / point |
| thd | Kuuk Thaayorre | comma | AU: CLDR `en_AU` | comma / point |
| thl | Dangaura Tharu | comma | NP: CLDR `ne` | comma / point |
| thq | Kochila Tharu | comma | NP: CLDR `ne` | comma / point |
| thr | Rana Tharu | comma | NP: CLDR `ne` | comma / point |
| tif | Tifal | comma | PG: CLDR `en_PG` | comma / point |
| tig | Tigre | comma | ER: CLDR `ti` | comma / point |
| tiv | Tiv | comma | NG: CLDR `en_NG` | comma / point |
| tiw | Tiwi | comma | AU: CLDR `en_AU` | comma / point |
| tiy | Tiruray | comma | PH: CLDR `en_PH` | comma / point |
| tji | Northern Tujia | comma | CN: CLDR `zh` | comma / point |
| tk | Turkmen | point | CLDR `tk` | space / comma |
| tkl | Tokelauan | comma | TK: CLDR `en_TK` | comma / point |
| tkq | Tẹẹ | comma | NG: CLDR `en_NG` | comma / point |
| tkr | Tsakhur | point | AZ: CLDR `az` | point / comma |
| tlf | Telefol | comma | PG: CLDR `en_PG` | comma / point |
| tlh | Klingon | comma | as CLDR `en` | comma / point |
| tli | Tlingit | comma | US: CLDR `en_US` | comma / point |
| tly | Talysh | point | AZ: CLDR `az` | point / comma |
| tmh | Tamashek | point | NE: CLDR `fr_NE` | space / comma |
| tn | Tswana | comma | CLDR `tn` | comma / point |
| tna | Tacana | point | BO: CLDR `es_BO` | point / comma |
| tnk | Kwamera | comma | VU: CLDR `en_VU` | comma / point |
| tnn | North Tanna | comma | VU: CLDR `en_VU` | comma / point |
| tnp | Whitesands | comma | VU: CLDR `en_VU` | comma / point |
| tnr | Ménik | point | SN: CLDR `fr_SN` | space / comma |
| to | Tongan | comma | CLDR `to` | space / point |
| tob | Toba | point | AR: CLDR `es_AR` | point / comma |
| tog | Tonga (Malawi) | comma | MW: CLDR `en_MW` | comma / point |
| toh | Gitonga | point | MZ: CLDR `pt_MZ` | space / comma |
| toi | Tonga (Zambia) | comma | ZM: CLDR `en_ZM` | comma / point |
| toj | Tojolabal | comma | MX: CLDR `es_MX` | comma / point |
| tok | Toki Pona | point | CLDR `tok` | space / comma |
| too | Xicotepec Totonac | comma | MX: CLDR `es_MX` | comma / point |
| top | Papantla Totonac | comma | MX: CLDR `es_MX` | comma / point |
| toq | Toposa | comma | SS: CLDR `en_SS` | comma / point |
| tos | Highland Totonac | comma | MX: CLDR `es_MX` | comma / point |
| tpa | Taupota | comma | PG: CLDR `en_PG` | comma / point |
| tpi | Tok Pisin | comma | PG: CLDR `en_PG` | comma / point |
| tpp | Pisaflores Tepehua | comma | MX: CLDR `es_MX` | comma / point |
| tpt | Tlachichilco Tepehua | comma | MX: CLDR `es_MX` | comma / point |
| tpw | Old Tupi | comma | no longer spoken |  |
| tpx | Acatepec Me'phaa | comma | MX: CLDR `es_MX` | comma / point |
| tpz | Tinputz | comma | PG: CLDR `en_PG` | comma / point |
| trk-pro | Proto-Turkic | comma | no longer spoken |  |
| trn | Trinitario | point | BO: CLDR `es_BO` | point / comma |
| trp | Kokborok | comma | IN: CLDR `en_IN` | comma / point |
| trq | Itunyoso Triqui | comma | MX: CLDR `es_MX` | comma / point |
| tru | Turoyo | point | TR: CLDR `tr` | point / comma |
| trv | Seediq | comma | TW: CLDR `zh_Hant` | comma / point |
| ts | Tsonga | point | CLDR `ts` | space / comma |
| tsc | Tswa | point | MZ: CLDR `pt_MZ` | space / comma |
| tsd | Tsakonian | point | GR: CLDR `el` | point / comma |
| tsg | Tausug | comma | PH: CLDR `en_PH` | comma / point |
| tsw | Tsishingini | comma | NG: CLDR `en_NG` | comma / point |
| tsz | Purepecha | comma | MX: CLDR `es_MX` | comma / point |
| tt-latn | Tatar (Latin script) | point | CLDR `tt` | space / comma |
| tt | Tatar | point | CLDR `tt` | space / comma |
| ttc | Tektiteko | comma | GT: CLDR `es_GT` | comma / point |
| ttj | Tooro | comma | UG: CLDR `en_UG` | comma / point |
| ttq | Tawellemmet | point | NE: CLDR `fr_NE` | space / comma |
| tts | Isan | comma | TH: CLDR `th` | comma / point |
| ttt | Tat | point | AZ: CLDR `az` | point / comma |
| tue | Tuyuca | point | CO: CLDR `es_CO` | point / comma |
| tuf | Central Tunebo | point | CO: CLDR `es_CO` | point / comma |
| tui | Tupuri | point | CM: CLDR `fr_CM` | space / comma |
| tum | Tumbuka | comma | MW: CLDR `en_MW` | comma / point |
| tuo | Tucano | point | BR: CLDR `pt_BR` | point / comma |
| tuv | Turkana | comma | KE: CLDR `en_KE` | comma / point |
| tvl | Tuvaluan | comma | TV: CLDR `en_TV` | comma / point |
| tvn | Tavoyan | comma | MM: CLDR `my` | comma / point |
| twf | Northern Tiwa | comma | US: CLDR `en_US` | comma / point |
| twx | Tewe | point | MZ: CLDR `pt_MZ` | space / comma |
| txb | Tocharian B | comma | no longer spoken |  |
| txq | Tii | point | ID: CLDR `id` | point / comma |
| txu | Kayapó | point | BR: CLDR `pt_BR` | point / comma |
| ty | Tahitian | point | PF: CLDR `fr_PF` | space / comma |
| tyv | Tuvan | comma | CLDR `tyv` | space / point |
| tyz | Tày | point | VN: CLDR `vi` | point / comma |
| tzh | Tzeltal | comma | MX: CLDR `es_MX` | comma / point |
| tzj | Tz'utujil | comma | GT: CLDR `es_GT` | comma / point |
| tzm | Central Atlas Tamazight | point | CLDR `tzm` | space / comma |
| tzo | Tzotzil | comma | MX: CLDR `es_MX` | comma / point |
| ubl | Buhi'non Bikol | comma | PH: CLDR `en_PH` | comma / point |
| ubu | Umbu-Ungu | comma | PG: CLDR `en_PG` | comma / point |
| uby | Ubykh | comma | no longer spoken |  |
| udi | Udi | point | RU: CLDR `ru` | space / comma |
| udm | Udmurt | point | RU: CLDR `ru` | space / comma |
| udu | Uduk | comma | SD: CLDR `ar_SD` | comma / point |
| ug-latn | Uyghur (Latin script) | comma | CLDR `ug` | comma / point |
| ug | Uyghur | comma | CLDR `ug` | comma / point |
| ukv | Kuku | comma | SS: CLDR `en_SS` | comma / point |
| ulk | Meriam Mir | comma | AU: CLDR `en_AU` | comma / point |
| ulw | Ulwa | comma | NI: CLDR `es_NI` | comma / point |
| umb | Umbundu | point | AO: CLDR `pt_AO` | space / comma |
| unr | Mundari | comma | IN: CLDR `en_IN` | comma / point |
| unx | Munda | comma | IN: CLDR `en_IN` | comma / point |
| ur | Urdu | comma | CLDR `ur` | comma / point |
| ura | Urarina | comma | PE: CLDR `es_PE` | comma / point |
| urb | Kaʼapor | point | BR: CLDR `pt_BR` | point / comma |
| urh | Urhobo | comma | NG: CLDR `en_NG` | comma / point |
| uri | Urim | comma | PG: CLDR `en_PG` | comma / point |
| urj-fin-pro | Proto-Finnic | comma | no longer spoken |  |
| urj-pro | Proto-Uralic | comma | no longer spoken |  |
| urk | Urak Lawoi' | comma | TH: CLDR `th` | comma / point |
| uro | Ura | comma | PG: CLDR `en_PG` | comma / point |
| usa | Usarufa | comma | PG: CLDR `en_PG` | comma / point |
| usp | Uspanteko | comma | GT: CLDR `es_GT` | comma / point |
| uvh | Uri | comma | PG: CLDR `en_PG` | comma / point |
| vai | Vai | comma | LR: CLDR `en_LR` | comma / point |
| ve | Venda | point | CLDR `ve` | space / comma |
| vec | Venetian | point | CLDR `vec` | space / comma |
| vep | Veps | point | RU: CLDR `ru` | space / comma |
| viv | Iduna | comma | PG: CLDR `en_PG` | comma / point |
| vls | West Flemish | point | BE: CLDR `fr_BE` | space / comma |
| vmw | Makhuwa | point | CLDR `vmw` | point / comma |
| vmy | Ayautla Mazatec | comma | MX: CLDR `es_MX` | comma / point |
| vo | Volapük | point | as CLDR `eo` | space / comma |
| vot | Votic | point | RU: CLDR `ru` | space / comma |
| vro | Võro | point | EE: CLDR `et` | space / comma |
| vun | Vunjo | comma | TZ: CLDR `en_TZ` | comma / point |
| wa | Walloon | point | BE: CLDR `fr_BE` | space / comma |
| wae | Walser German | point | CLDR `wae` | apostrophe / comma |
| waj | Waffa | comma | PG: CLDR `en_PG` | comma / point |
| wal | Wolaytta | comma | ET: CLDR `am` | comma / point |
| war | Waray | comma | PH: CLDR `en_PH` | comma / point |
| wat | Kaninuwa | comma | PG: CLDR `en_PG` | comma / point |
| wau | Wauja | point | BR: CLDR `pt_BR` | point / comma |
| wbi | Vwanji | comma | TZ: CLDR `en_TZ` | comma / point |
| wbk | Waigali | point | AF: CLDR `ps` | point / comma |
| wbp | Warlpiri | comma | AU: CLDR `en_AU` | comma / point |
| wed | Wedau | comma | PG: CLDR `en_PG` | comma / point |
| wer | Weri | comma | PG: CLDR `en_PG` | comma / point |
| wib | Southern Toussian | point | BF: CLDR `fr_BF` | space / comma |
| wim | Wik-Mungkan | comma | AU: CLDR `en_AU` | comma / point |
| wiu | Wiru | comma | PG: CLDR `en_PG` | comma / point |
| wiv | Vitu | comma | PG: CLDR `en_PG` | comma / point |
| wiy | Wiyot | comma | US: CLDR `en_US` | comma / point |
| wlc | Mwali Comorian | point | KM: CLDR `fr_KM` | space / comma |
| wlg | Kunbarlang | comma | AU: CLDR `en_AU` | comma / point |
| wlm | Middle Welsh | comma | no longer spoken |  |
| wlo | Wolio | point | ID: CLDR `id` | point / comma |
| wls | Wallisian | point | WF: CLDR `fr_WF` | space / comma |
| wmt | Walmajarri | comma | AU: CLDR `en_AU` | comma / point |
| wmw | Mwani | point | MZ: CLDR `pt_MZ` | space / comma |
| wnc | Wantoat | comma | PG: CLDR `en_PG` | comma / point |
| wni | Ndzwani Comorian | point | KM: CLDR `fr_KM` | space / comma |
| wnu | Usan | comma | PG: CLDR `en_PG` | comma / point |
| wo | Wolof | point | CLDR `wo` | point / comma |
| wob | Northern Wè | point | CI: CLDR `fr_CI` | space / comma |
| wrk | Garrwa | comma | AU: CLDR `en_AU` | comma / point |
| wro | Worrorra | comma | AU: CLDR `en_AU` | comma / point |
| wsk | Waskia | comma | PG: CLDR `en_PG` | comma / point |
| wuu | Wu | comma | CN: CLDR `zh` | comma / point |
| wuv | Wuvulu-Aua | comma | PG: CLDR `en_PG` | comma / point |
| wwa | Waama | point | BJ: CLDR `fr_BJ` | space / comma |
| xal | Kalmyk | point | RU: CLDR `ru` | space / comma |
| xan | Xamtanga | comma | ET: CLDR `am` | comma / point |
| xav | Xavante | point | BR: CLDR `pt_BR` | point / comma |
| xbc | Bactrian | comma | no longer spoken |  |
| xcl | Classical Armenian | comma | no longer spoken |  |
| xdq | Kaitag | point | RU: CLDR `ru` | space / comma |
| xed | Hdi | point | CM: CLDR `fr_CM` | space / comma |
| xin | Xinka | comma | GT: CLDR `es_GT` | comma / point |
| xkz | Kurtöp | comma | BT: CLDR `en_BT` | comma / point |
| xlc | Lycian | comma | no longer spoken |  |
| xld | Lydian | comma | no longer spoken |  |
| xlu | Luwian | comma | no longer spoken |  |
| xmf | Mingrelian | point | GE: CLDR `ka` | space / comma |
| xnn | Northern Kankanay | comma | PH: CLDR `en_PH` | comma / point |
| xnr | Kangri | comma | CLDR `xnr` | comma / point |
| xog | Soga | comma | UG: CLDR `en_UG` | comma / point |
| xon | Konkomba | comma | GH: CLDR `en_GH` | comma / point |
| xrb | Eastern Karaboro | point | BF: CLDR `fr_BF` | space / comma |
| xsb | Sambal | comma | PH: CLDR `en_PH` | comma / point |
| xsi | Sio | comma | PG: CLDR `en_PG` | comma / point |
| xsl | Slavey | comma | CA: CLDR `en_CA` | comma / point |
| xsm | Kasem | comma | GH: CLDR `en_GH` | comma / point |
| xsr | Sherpa | comma | NP: CLDR `ne` | comma / point |
| xtg | Gaulish | comma | no longer spoken |  |
| xtm | Magdalena Peñasco Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| xtn | Northern Tlaxiaco Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| xto | Tocharian A | comma | no longer spoken |  |
| xty | Yoloxóchitl Mixtec | comma | MX: CLDR `es_MX` | comma / point |
| xug | Kunigami | comma | JP: CLDR `ja` | comma / point |
| xum | Umbrian | comma | no longer spoken |  |
| xuo | Kuo | point | TD: CLDR `fr_TD` | space / comma |
| yaa | Yaminahua | comma | PE: CLDR `es_PE` | comma / point |
| yad | Yagua | comma | PE: CLDR `es_PE` | comma / point |
| yal | Yalunka | point | GN: CLDR `fr_GN` | space / comma |
| yam | Yamba | point | CM: CLDR `fr_CM` | space / comma |
| yao | Yao | point | MZ: CLDR `pt_MZ` | space / comma |
| yap | Yapese | comma | FM: CLDR `en_FM` | comma / point |
| yaq | Yaqui | comma | MX: CLDR `es_MX` | comma / point |
| yav | Yangben | point | CLDR `yav` | space / comma |
| ybb | Yemba | point | CM: CLDR `fr_CM` | space / comma |
| ybh | Yakkha | comma | NP: CLDR `ne` | comma / point |
| ybi | Yamphu | comma | NP: CLDR `ne` | comma / point |
| ycn | Yucuna | point | CO: CLDR `es_CO` | point / comma |
| yer | Tarok | comma | NG: CLDR `en_NG` | comma / point |
| yka | Yakan | comma | PH: CLDR `en_PH` | comma / point |
| ykg | Tundra Yukaghir | point | RU: CLDR `ru` | space / comma |
| yle | Yeli Dnye | comma | PG: CLDR `en_PG` | comma / point |
| ymm | Maay | comma | SO: CLDR `so` | comma / point |
| yo | Yoruba | comma | CLDR `yo` | comma / point |
| yoi | Yonaguni | comma | JP: CLDR `ja` | comma / point |
| yom | Yombe | point | CD: CLDR `fr_CD` | space / comma |
| yrb | Yareba | comma | PG: CLDR `en_PG` | comma / point |
| yre | Yaouré | point | CI: CLDR `fr_CI` | space / comma |
| yrk | Tundra Nenets | point | RU: CLDR `ru` | space / comma |
| yrl | Nheengatu | point | CLDR `yrl` | point / comma |
| yua | Yucatec Maya | comma | MX: CLDR `es_MX` | comma / point |
| yuj | Karkar-Yuri | comma | PG: CLDR `en_PG` | comma / point |
| yut | Yopno | comma | PG: CLDR `en_PG` | comma / point |
| yuw | Yau | comma | PG: CLDR `en_PG` | comma / point |
| yux | Southern Yukaghir | point | RU: CLDR `ru` | space / comma |
| yuz | Yurakaré | point | BO: CLDR `es_BO` | point / comma |
| yva | Yawa | point | ID: CLDR `id` | point / comma |
| za | Zhuang | comma | CLDR `za` | comma / point |
| zag | Zaghawa | comma | SD: CLDR `ar_SD` | comma / point |
| zai | Isthmus Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zam | Miahuatlán Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zav | Yatzachi Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zdj | Ngazidja Comorian | point | KM: CLDR `fr_KM` | space / comma |
| zea | Zeelandic | point | NL: CLDR `nl` | point / comma |
| zgh | Standard Moroccan Amazigh | point | CLDR `zgh` | space / comma |
| zgn | Guibian Zhuang | comma | CN: CLDR `zh` | comma / point |
| zhn | Nong Zhuang | comma | CN: CLDR `zh` | comma / point |
| zia | Zia | comma | PG: CLDR `en_PG` | comma / point |
| zin | Zinza | comma | TZ: CLDR `en_TZ` | comma / point |
| zlw-opl | Old Polish | comma | no longer spoken |  |
| zmi | Negeri Sembilan Malay | comma | MY: CLDR `ms` | comma / point |
| zne | Zande | point | CD: CLDR `fr_CD` | space / comma |
| zom | Zou | comma | IN: CLDR `en_IN` | comma / point |
| zos | Francisco León Zoque | comma | MX: CLDR `es_MX` | comma / point |
| zpv | Chichicapan Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zro | Sápara | point | EC: CLDR `es_EC` | point / comma |
| ztq | Quioquitani Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| ztu | Güilá Zapotec | comma | MX: CLDR `es_MX` | comma / point |
| zun | Zuni | comma | US: CLDR `en_US` | comma / point |
| zyb | Yongbei Zhuang | comma | CN: CLDR `zh` | comma / point |
| zza | Zazaki | point | TR: CLDR `tr` | point / comma |
