//! Turkish words whose pronunciation the spelling does not show, written from general knowledge of the language
//! (no dictionary was copied): `:` after a vowel that is long in an open syllable (Arabic and Persian loans), and `'`
//! before the letters of the stressed syllable of a word not stressed on its last one. `^` in front limits an entry to
//! words written with a capital (Mısır Egypt, mısır corn), `=` at the end to the bare word (the adverb tekrar).
//!
//! The vowel is long only where its syllable is open: zaman `zamˈan`, zamanı `zamaːnˈɯ`. A final p ç t k of a root also
//! matches b c d ğ before a vowel (kitap, kitabı). Stress of a root stays in place before any suffix (lokantada).

#[rustfmt::skip]
pub const ROOTS: &[&str] = &[
    // adverbs, conjunctions, question and place words
    "'şimdi", "'belki", "'yarın", "'ancak", "'ba:zen", "'bazı", "'lütfen", "'za:ten", "muh'temelen", "'na:diren", "'hangi", "'hani=", "'nasıl", "'ni:çin", "'niye", "'neden",
    "ne'dense", "'neredeyse", "'nere", "'ora", "'bura", "'şura", "'henüz", "'hâlâ", "'eyvallah", "a'çıkçası", "'doğrusu", "kı'sacası", "'çabucak", "olarak", "'nerde", "'nerden", "'orda", "'ordan", "'burda", "'burdan", "'şurda", "'şurdan", "'fakat", "'acaba", "'ama", "'sanki", "'keşke", "'asla",
    "'evet", "'hayır", "'haydi", "'hadi", "'aynen", "'cidden", "'kasten", "'resmen", "'şahsen", "'aslen", "'fiilen", "ta'ma:men", "a:'niden", "'derhal", "'herhalde", "'yine", "'gene",
    "'sonra", "'önce", "ay'rıca", "'oysa", "'oysaki", "'halbuki", "'mademki", "'meğer", "'eğer", "'yoksa", "'yalnız", "'sa:dece", "'böyle", "'şöyle", "'öyle", "'sa:hi",
    "'sa:hiden", "'pardon", "'alo", "'aferin", "'merhaba", "'inşallah", "'maşallah", "'eyvah", "'vallahi", "'billahi", "'elbet", "el'bette", "'mutlaka", "'ga:liba:", "'çünkü",
    "'artık", "'tekrar=", "'ga:yet", "'bizzat", "'bilhassa", "'nitekim", "'neyse", "'peki=", "'işte", "'tabii", "'bugün", "'hatta", "ha'ki:katen", "tesa:'düfen",
    "'a:cilen", "'ya:hu", "'ya:ni", "'hiçbir", "'herkes", "'birkaç", "'birçok=", "'tıpkı=", "'aynı", "'hoşça", "'hele", "'naber=", "'vesaire", "'şayet", "gü:ya:", "'epey", "'illa", "'adeta=",
    "'nihayet=", "'kocaman=", "'azıcık=", "'daracık=", "'incecik=", "'küçücük=", "'yemyeşil", "'bembeyaz", "'simsiyah", "'kıpkırmızı", "'masmavi", "'bambaşka", "'upuzun", "'dümdüz", "'büsbütün",
    "'bomboş", "'sapsarı", "'kapkara", "'sımsıkı", "'apaçık", "'çırılçıplak", "'dosdoğru", "'tertemiz", "'yepyeni",
    // kinship
    "'ise=", "'idi=", "'imiş=", "'anne", "'abla", "'teyze", "'amca", "'hala",
    // loans from Italian, Greek, French and other languages, stressed on the penult or as in the source
    "'banka", "lo'kanta", "fab'rika", "ka'mera", "sa'lata", "ma'karna", "'pasta", "'pizza", "'posta", "'çanta", "'şapka", "'marka", "'votka", "'bira", "'lise", "ki'lise", "'kopya", "'dosya",
    "'moda", "'soda", "'firma", "ga'zete", "si'nema", "ti'yatro", "o'pera", "propa'ganda", "a'genda", "'metre", "'litre", "'şifre", "'filtre", "'villa", "'rampa", "'tabla", "'pompa", "'bomba",
    "'mafya", "'fobi", "'lobi", "'hobi", "'zombi", "'taksi", "'parti", "'kanka", "'pudra", "san'dalye", "is'kemle", "is'kele", "kam'panya", "ba'lina", "ba'raka", "pa'lavra", "ta'banca", "te'neke",
    "tar'hana", "la'hana", "a'tölye", "ma'rina", "fa'sulye", "pa'patya", "man'zara", "'pencere", "fır'tına", "ka'rides", "do'mates", "pa'tates", "may'danoz", "la'vanta", "limo'nata",
    "çiko'lata", "re'çete", "'kukla", "an'tika", "ka'nepe", "'gala", "'salça", "roma'tizma", "'şema", "'tema", "'drama", "'klima", "'cunta", "'lamba", "si'gorta", "a'vanta", "pi'jama", "pi'yasa",
    "'sandviç", "ham'burger", "'hentbol", "'futbol", "vo'leybol", "'basketbol", "'tenis", "'poker", "'miting", "'market", "sü'permarket", "'internet", "torna'vida", "kar'yola", "mo'bilya", "tom'bala",
    "pa'çavra", "kun'dura", "'alfa", "'beta", "'delta", "'karma", "'panda", "ko'ala", "go'rilla", "or'kide", "manda'lina", "'vişne", "kiraz", "ku'manda", "a'kademi", "poli'tika", "'fizik", "'müzik",
    "'vanilya", "'vida", "'kasa", "'maske", "'mayo", "'sauna", "a'rena", "ab'luka", "ka'tana", "'bilye", "'kakule", "'müze", "'jüri", "'blöf", "'sprey", "'direkt",
    "bale'rina", "kra'liçe", "impara'toriçe", "'prenses", "'mola", "'palto", "a'ğustos", "ey'lül", "'mayıs", "'mart", "a'cente", "şam'panya", "kan'guru", "pa'nama", "sa'fari", "'ateşe", "ka'rate", "ka'fetarya",
    // names of days with a pre-stressing compound
    "cu'martesi", "pa'zartesi", "çar'şamba", "per'şembe",
    // countries, regions, cities (Sezer's rule: the penult, or a heavy antepenult before a light one)
    "'ankara", "is'tanbul", "'izmir", "'bursa", "'konya", "a'dana", "'mersin", "an'talya", "'trabzon", "'erzurum", "di'yarbakır", "es'kişehir", "ga'ziantep", "'kayseri", "'sivas", "e'dirne", "'bodrum", "a'lanya",
    "'marmara", "ma'latya", "ma'nisa", "'muğla", "ya'lova", "'yozgat", "zon'guldak", "te'kirdağ", "'tunceli", "'şırnak", "'siirt", "'sinop", "sa'karya", "'rize", "os'ma:niye", "'niğde", "'nevşehir", "'mardin",
    "kü'tahya", "ko'caeli", "kır'klareli", "kas'tamonu", "ka'rabük", "kahra'manmaraş", "'ısparta", "'ığdır", "'hatay", "gi'resun", "er'zincan", "e'lazığ", "'düzce", "de'nizli", "'çorum", "'çankırı", "ça'nakkale",
    "'burdur", "'bolu", "'bitlis", "'bingöl", "bi'lecik", "'bayburt", "ba'lıkesir", "'artvin", "'ardahan", "a'masya", "'aksaray", "'ağrı", "a'dıyaman", "'uşak", "şan'lıurfa", "'urfa", "'antep", "üs'küdar", "ka'dıköy", "'taksim",
    "'beşiktaş", "ga'lata", "'beyoğlu", "kapa'dokya", "'efes", "'truva", "ka'radeniz", "'akdeniz", "'ege", "'trakya", "'türkiye", "av'rupa", "a'merika", "af'rika", "'asya", "avust'ralya", "al'manya", "'fransa",
    "i'talya", "in'giltere", "'rusya", "'suriye", "'ıra:k", "'i:ra:n", "is'panya", "'portekiz", "'belçika", "ho'llanda", "is'viçre", "a'vusturya", "macaristan", "bulgaristan", "ro'manya", "sırbistan", "hırvatistan",
    "'bosna", "arna'vutluk", "ko'sova", "make'donya", "uk'rayna", "mol'dova", "gürcistan", "ermenistan", "is'rail", "fi'listin", "'lübnan", "'ürdün", "^'mısır", "'libya", "'tunus", "ce'zayir", "^'fas", "'sudan", "eti'yopya",
    "so'mali", "'kenya", "ni'jerya", "^'çin", "'japonya", "'kore", "hindistan", "pakistan", "'kanada", "mek'sika", "bre'zilya", "arjan'tin", "'küba", "'şili", "^'peru", "'norveç", "'isveç", "fin'landiya", "dani'marka", "po'lonya",
    "'çekya", "slo'vakya", "slo'venya", "lit'vanya", "le'tonya", "es'tonya", "is'koçya", "ir'landa", "'londra", "'pa:ris", "'berlin", "'moskova", "^'roma", "a'tina", "vi'yana", "'madrid", "bar'selona", "'brüksel", "'lahey",
    "vaşing'ton", "'tokyo", "'pekin", "'kahire", "'bağdat", "'tahran", "^'şam", "'halep", "'beyrut", "'kudüs", "'mekke", "me'di:ne", "'gazze", "av'rasya", "'kıbrıs", "lef'koşa", "se'lanik", "'sofya", "'belgrad", "kali'forniya",
    "'teksas", "flo'rida", "ne'vada", "a'laska", "ha'waii", "'sibirya", "mal'ezya", "ende'nezya", "singa'pur", "jü'piter", "'satürn", "'merkür", "'venüs", "'neptün", "u'ranüs", "'plüton",
    // place names that are common words too, stressed so with a capital only
    "^'bebek", "^'kartal", "^'batman", "^'çeşme", "^av'cılar", "^bağ'cılar", "^e'senler", "^si'livri", "^'sirkeci", "^'torbalı", "^o'vacık", "^ku'laksız", "^ka'vaklı", "^kuz'guncuk", "^ay'rancı", "^kan'dilli", "^'ordu", "^gün'gören", "^'şile", "^'ayvalık",
    "^'izmit", "^'batum", "^ka'raköy", "^o'regon", "^mon'tana", "^ar'kansas", "^hiro'şima", "^hel'sinki", "^çer'nobil", "^yugos'lavya", "^viet'nam", "^'tiflis", "^'varna",
    "'negatif", "'penaltı", "'buzdolabı", "ka'sımpatı", "de'reotu", "'ufacık", "ak'varyum", "belediye", "şa'mandıra",
    // long vowels of Arabic and Persian loans, stressed on the last syllable
    "a:bide", "a:ciz", "a:dil", "a:fet", "a:ile", "a:kıbet", "a:lem", "a:lim", "a:let", "a:mir", "a:rıza", "a:si:", "a:şık", "a:tıl", "a:yet", "a:yin", "a:za:", "a:di:", "a:ni:", "a:bi", "ada:let", "ala:ka", "ara:zi", "akra:ba",
    "baha:ne", "baha:r", "ba:riz", "ba:tıl", "ba:kire", "ba:ki:", "bela:", "bera:ber", "bera:t", "beda:va", "bi:ra:der", "bina:", "ca:hil", "ca:mi", "ca:zip", "ca:sus", "ca:iz", "ca:ni:", "cena:ze", "cesa:ret", "ceva:p", "ceza:", "cina:yet",
    "ciha:n", "cuma:", "cumhu:riyet", "ciddi:", "ça:re", "da:hil", "da:ima:", "da:ire", "da:va:", "da:vet", "defa:", "deva:m", "deha:", "deva:sa:", "dua:", "'dünya:", "ebedi:", "eda:", "ema:net", "emi:n", "ena:yi", "esa:ret", "esa:s", "esra:r", "efsa:ne",
    "eşya:", "evla:t", "eya:let", "ecza:ne", "ejderha:", "fa:iz", "fa:ni:", "fa:hişe", "feda:", "fela:ket", "fela:h", "fena:", "feci:", "ga:zi", "ga:ye", "gıda:", "güna:h", "ga:rip", "hakika:t", "haki:ki:", "ha:dise", "ha:fız", "ha:in", "ha:kim",
    "haka:ret", "ha:l", "ha:mile", "ha:riç", "ha:rika", "hara:m", "hara:p", "hata:", "ha:tıra", "haya:t", "haya:l", "ha:zır", "hazi:ne", "hazi:ran", "heyeca:n", "hita:p", "huku:k", "hudu:t", "husu:s", "huzu:r", "hücu:m", "hükü:met",
    "iba:det", "iba:ret", "i:ca:t", "i:da:m", "ida:re", "iddia:", "ifa:de", "ifla:s", "ifşa:", "ihma:l", "ihra:ç", "ihsa:n", "ihtima:l", "ihtiya:ç", "ihtiya:r", "ihtila:l", "ihla:l", "ikna:", "ila:ç", "i:la:n", "ila:hi:", "i:ma:", "ima:m", "i:ma:n", "imda:t", "imha:",
    "imka:n", "imla:", "imtiha:n", "ina:t", "insa:n", "insa:f", "inşa:at", "intiha:r", "intika:m", "ira:de", "isa:bet", "iska:n", "isla:m", "isra:f", "ispa:t", "istikba:l", "istikla:l", "istifa:", "istila:", "istisna:", "isya:n", "işa:ret", "i:tiba:ren",
    "i:tiba:r", "i:tira:f", "i:tira:z", "ittifa:k", "i:za:h", "itaa:t", "kabi:le", "ka:bu:s", "ka:fir", "ka:fi", "ka:il", "kana:at", "ka:nu:n", "kara:r", "ka:til", "kema:l", "kena:r", "kıya:fet", "kıya:met", "kıya:s", "kira:", "kita:p", "kimya:", "kusu:r",
    "kura:biye", "kütüpha:ne", "la:kin", "la:le", "la:net", "la:yık", "la:zım", "lisa:n", "liya:kat", "maa:ş", "ma:cera:", "ma:dem", "ma:den", "ma:hir", "mahsu:l", "mahku:m", "maka:le", "maka:m", "ma:ku:l", "ma:lik", "ma:lu:m", "ma:li:", "ma:na:",
    "ma:ni:", "ma:nevi:", "ma:ruz", "ma:su:m", "ma:tem", "ma:vi", "ma:zeret", "ma:zi:", "ma:zur", "maddi:", "me:mu:r", "me:zun", "mera:k", "mera:m", "mesa:i", "mesa:fe", "mesela:", "mesu:t", "mesu:l", "meyda:n", "meza:r", "meza:t", "mi:de", "mi:ma:r", "mi:ra:s",
    "misa:fir", "misa:l", "miza:h", "miza:ç", "mu:cize", "mu:sa:", "muha:fız", "muha:sebe", "muha:bir", "muka:vele", "muka:vemet", "mura:t", "musi:bet", "muva:fık", "muhta:ç", "müca:dele", "müda:faa", "müda:hale", "müka:fat", "müna:kaşa", "müna:sebet", "müna:sip",
    "müraca:at", "müsa:baka", "müsa:ade", "müsa:de", "müsa:it", "müta:laa", "müteva:zı", "müza:kere", "na:dir", "na:hoş", "nama:z", "na:mu:s", "na:ne", "na:zik", "neza:ket", "neza:ret", "nişa:n", "niza:m", "netice", "pa:dişa:h", "pera:kende", "peri:şa:n", "pişma:n",
    "piya:de", "ra:hip", "raki:p", "ra:zı", "reka:bet", "reza:let", "rica:", "rıza:", "riva:yet", "ru:h", "rüya:", "rüzga:r", "sa:bık", "sa:bit", "sa:de", "sa:dık", "sa:ha:", "sa:hil", "sa:hip", "sa:kin", "sa:lih", "sana:yi:", "sa:niye", "sara:y", "sa:ye", "seda:",
    "sefa:", "sefa:let", "seya:hat", "sela:m", "sera:p", "serma:ye", "seva:p", "sipa:riş", "siya:h", "siya:set", "siya:si:", "samimi:", "suika:st", "sulta:n", "su:ret", "süku:n", "süku:t", "şa:ha:ne", "şa:hit", "şa:ir", "şa:h", "şa:hin", "şara:p", "şa:ban", "şeyta:n", "şika:yet",
    "şika:r", "şifa:", "şu:be", "ta:ciz", "ta:dil", "ta:kat", "ta:kip", "ta:lih", "ta:lim", "ta:lip", "ta:mi:r", "ta:ne", "ta:rif", "ta:rih", "ta:til", "ta:viz", "ta:ze", "tazmi:na:t", "tabi:at", "tasdi:k", "tasvi:r", "tesli:m", "teca:vüz", "teda:rik", "teda:vi",
    "tehdi:t", "tekli:f", "tela:fi", "tela:ş", "tema:s", "te:mi:na:t", "teori", "tera:zi", "tesa:düf", "te:sir", "te:sis", "teşvi:k", "teva:zu", "tica:ret", "tica:ri:", "tu:fa:n", "tarla", "umu:m", "umu:mi:", "usu:l", "ümi:t", "va:de", "va:di:", "va:kıf", "va:li", "va:ris",
    "va:sıta", "vazi:fe", "vazi:yet", "veda:", "vefa:", "vefa:t", "veka:let", "veya:", "vicda:n", "vila:yet", "vi:ra:n", "vücu:t", "ya:r", "ya:ver", "yaku:t", "ya:semin", "za:lim", "zama:n", "zara:fet", "zara:r", "za:viye", "zeka:", "zeva:l", "zinda:n", "zira:at", "ziya:ret",
    "ziya:fet", "ziya:n", "leyla:", "süleyma:n", "i:sa:", "fa:tih", "ka:zım", "na:zım", "ca:hit", "sa:mi", "ra:şit", "mustafa:", "osma:n", "ramaza:n", "üm'ra:niye", "mısra:", "mua:f", "kavga", "ziya:", "medeni:", "di:ni:", "milli:", "resmi:", "asli:", "adli:", "şahsi:", "taari:f",
    // more loans stressed on the penult or on a heavy antepenult
    "üni'forma", "o'pera", "'krema", "'kredi", "'piknik", "'medyum", "ka'sırga", "kar'gaşa", "'kova", "ma'ğara", "'tuğla", "'sıfır", "'malzeme", "'akciğer", "'balayı", "'sonbahar", "'ilkbahar", "te'reyağı", "'çiftlik", "'arzu",
    // more of them
    "zeki:", "ucu:be", "a:fiyet", "siya:hi:", "efsa:nevi:", "şahi:ka", "tahmi:nen", "tahmi:n", "hava:le", "tesi:sat", "teşki:la:t", "icra:", "veki:l", "ga:fil", "ka:ide", "müba:rek", "nedi:me", "duyu:n",
    "veli:", "ala:met", "azra:il", "na:il", "ba:dem", "dosta:ne", "müla:kat", "keza:", "kefa:ret", "ika:met", "ta:dilat", "ücra:", "mimari:", "fa:il", "mecbu:ren", "alela:de", "di:van", "müda:hil", "zürafa:",
    "beyhu:de", "meta:", "masu:miyet", "fizi:ki:", "vesi:le", "müza:yede", "şela:le", "ta:mirat", "müna:zara", "refa:kat", "da:vut", "deva:", "eşkıya:", "posta:ne", "muta:bakat", "alevi:", "süra:hi", "saa:det",
    "cila:", "felsefi:", "iltica:", "zehra:", "i:timat", "iha:net", "yahya:", "ma:liyet", "ha:ne", "haki:miyet", "kimyager", "mera:sim", "aki:l", "mu:cit", "ka:mus", "itfa:iye", "suni:", "vela:yet", "havada:r",
    "matematik", "manita", "ziya:de", "mezuniyet", "ebediyet", "teka:mül", "tesa:nüt", "süla:le", "sela:met", "şeca:at", "şefa:at", "zahi:re", "zani:", "zuhu:r", "ihtira:s", "ihya:", "isna:t", "ka:ina:t",
    "kerva:n", "leva:zım", "maha:ret", "mahsu:s", "maka:mat", "maşu:k", "meca:z", "mefku:re", "melu:l", "meşa:le", "mevzu:", "muha:beret", "muha:rip", "muha:lif", "muha:vere", "muka:vim", "musa:hip", "muta:bık",
    "müba:lağa", "müba:şir", "müca:hit", "müda:vim", "müha:cir", "mümta:z", "müteva:zi", "mütema:diyen", "müza:hir", "na:çar", "na:hiye", "na:me", "na:ra", "na:zır", "neba:t", "neca:t", "neda:met", "neha:ri:",
    "neza:fet", "niha:i:", "niha:l", "nika:h", "nura:ni:", "pa:re", "pa:ye", "pi:r", "piya:z", "ra:kım", "ra:mi", "rasa:t", "reha:vet", "rüba:i:", "rüsva:", "sada:ka", "sada:kat", "sa:kıt", "sa:bun", "sala:h",
    "sala:hiyet", "sa:ri:", "seca:de", "sefi:l", "sela:sel", "seya:h", "şifa:hen", "ta:bi", "ta:bir", "ta:biye", "tahli:l", "tahri:p", "takvi:ye", "tali:mat", "ta:mim", "tanzi:m", "tatbi:k", "tavsi:ye",
    "tedri:s", "tefri:k", "telki:n", "tenvi:r", "tenzi:lat", "terki:p", "teşhi:r", "teşhi:s", "teşri:f", "teva:fuk", "te:vil", "tezga:h", "ulema:", "ulvi:", "uzvi:", "va:kıa", "vasi:yet", "vesi:ka", "vuku:f",
    "yega:ne", "zaa:f", "za:hiri:", "za:bıta", "za:bit", "bela:gat", "bi:çare", "bi:taraf", "ca:zibe", "ca:nip", "ceza:i:", "ciha:d", "cüzda:n", "da:im", "deru:n", "divi:t", "edebi:", "edi:p",
    "emla:k", "eza:", "ezeli:", "fera:h", "fera:gat", "fa:tiha", "fila:n", "ga:lip", "ga:vur", "hama:m", "haya:", "hika:ye", "hi:le", "hila:l", "hima:ye", "hisa:r", "hita:be", "kabaha:t", "ka:mil", "kıra:at",
    "kıya:m", "kürsi:", "la:dini:", "la:netli", "lüzu:m",
    // compounds: the last syllable of the first member
    "'gökyüzü", "'yeryüzü", "de'nizaltı", "bi'linçaltı", "'yeraltı", "'gözaltı", "ola'ğanüstü", "do'ğaüstü", "in'sanüstü", "a'yaküstü", "'suçüstü", "ak'şamüstü", "'dizüstü", "ya'sadışı", "'yurtdışı", "'yurtiçi",
    "'yılbaşı", "'binbaşı", "'yüzbaşı", "'onbaşı", "e'lebaşı", "ulus'lararası", "millet'lerarası", "şehir'lerarası", "ha'nımefendi", "be'yefendi", "bü'yükbaba", "bü'yükanne", "kah'verengi", "de'likanlı", "bir'denbire", "'gözyaşı",
    "a'yakkabı", "hava'alanı", "kı'zılderili", "kap'lumbağa", "'rastgele", "i'pucu", "'başbakan", "'başkent", "cum'hurbaşkanı", "'eşcinsel", "'içgüdü", "'önyargı", "a'naokulu", "'ilkokul", "or'taokul", "'önsöz", "a'tasözü", "'başparmak", "ka'rabiber",
    "'erken=", "'derken=", "'kimse", "'birlikte", "'kaptan",
    // final stress and no long vowel: words the rules for suffixes would misread
    "önceki", "sonraki", "bazısı", "kimisi", "erkenden", "aşama", "kesme", "deneme", "yarışma", "çalışma", "açıklama", "uygulama", "araştırma", "anlaşma",
    "düşünce", "eğlence", "güvence", "iş'kence", "sakınca", "ka'rınca", "bilmece", "bulmaca", "yaklaşma", "tekme", "çeşme", "çekme", "basma", "sarma", "dolma", "dondurma", "kavurma", "elma", "hurma", "arma", "forma", "kırma", "muamma", "yayla", "kışla", "^'tuzla",
    "damla", "cümle", "hamle", "nafile", "şule", "değişken", "çalışken", "sivilce", "pekmez", "yılmaz", "kaçınılmaz", "gonca", "kanca", "pençe", "bahçe", "gece", "hece", "yüce", "ince", "hoca", "baca", "koca", "loca", "bohça", "parça", "'nice", "akçe", "lehçe", "bütçe", "fıçı",
    "serçe", "'tuğla", "kabala", "tekerleme", "sebze", "diken", "yelken", 
    // read against marked stress, 2026-12-31
    "jan'darma", "fa'külte", "coğ'rafya", "a'nayasa", "mil'letvekil", "ha'valiman", "ya'yınev", "ki'tabev", "ce'zaev", "'gökkuşak", "de'vekuş", "in'sanoğlu", "'başörtü", "ma'saüstü=", "gü'nebatım=", "kı'zılötesi=", "'morötesi=", "'akbaba", "'akkuş", "'başhekim", "'başsavcı", "'başkomutan", "me'kanizma", "ba'tarya", "ka'narya", "o'murga", "fa'milya", "ka'dırga", "ni'şasta", "an'garya", "iş'kembe", "med'rese", "'palmiye", "sö'mürge", "ka'davra", "pı'rasa", "pır'lanta", "'tencere", "me'nekşe", "'zebra", "'büfe", "'sera=", "'vale=", "'samba=", "'zona=", "'mera=", "'fanta=", "'kombi=", "'pirzola", "us'tura", "a'roma=", "'manto", "ta'bela", "a'lenen=", "'ma:nen=", "e'sa:sen=", "ka:'nu:nen=", "be'denen=", "ema:'neten=", "'nispeten=", "isti'na:den=", "'vicdanen=", "'hukuken=", "'şeklen=", "'ismen=", "'kalben=", "'dinen=", "'ilmen=", "'neslen=", "'tıbben=", "'peşinen=", "'kısmen=", "'zihnen=", "'erdoğan=", "bo'ğaziçi=", "'veyahut=", "'velhasıl=", "'gitgide=", "'koskoca=", "gü'naydın=", "ila:'ve:ten=", "'midye", "'gökkuşağı=",
];

/// Verbs in -la/-le (their bare form is the imperative, stressed on the last syllable: başla, söyle); any other word in a
/// consonant + -la/-le is a noun with the unstressed instrumental (trenle, kitapla).
#[rustfmt::skip]
pub const LA_VERBS: &[&str] = &[
    "başla", "söyle", "dinle", "izle", "bekle", "ekle", "anla", "sakla", "topla", "katla", "patla", "ağla", "işle", "özle", "gizle", "temizle", "hazırla", "kutla", "yolla", "suçla", "destekle", "engelle", "hatırla", "parla", "atla", "zorla", "yokla",
    "bağla", "sağla", "damgala", "kokla", "yasakla", "kontrolle", "belirle", "etkile", "ilerle", "listele", "yükle", "indirle", "tamamla", "açıkla", "doğrula", "onayla", "ayarla", "kapla", "taşla", "tuzla", "ütüle", "gözle", "besle", "seslen", "birle", "ağırla", "uygula",
    "kurula", "yakala", "kovala", "arala", "sırala", "incele", "tekmele", "itele", "ertele", "tazele", "sürükle", "iple", "denetle", "güncelle", "yenile", "örnekle", "özetle", "yargıla", "sorgula", "yaprakla", "avla", "tokatla", "bıçakla", "yumrukla", "haşla", "fırçala", "programla",
    "planla", "kopyala", "yapıştırla", "yazdırla", "selamla", "azarla", "aşağıla", "cezala", "paketle", "sigortala", "yavaşla", "hızla", "alkışla", "bağışla", "ıslatla", "kucakla", "yuvarla", "fısılda", "tırmala", "yala", "ovala", "çiğle", "süsle", "rastla", "sınırla", "netle", "niyetle", "gürle",
];
