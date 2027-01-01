//! English of messages and search boxes, in small letters: short forms said letter by letter (`gpa`, `hdmi`, `msnbc`), words without
//! their apostrophe (`dont`, `shouldnt`), and names and new words that CMUdict does not have and the letter rules miss
//! (`data/en_words.tsv`, written by hand).

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Said letter by letter like their capitals. Units (cm, kg), titles (mr, st), interjections (hmm, shh), short forms of a word (pls, txt)
/// and what is also a word or a name (est, ng, eff) are not here.
const LETTERS: &str = "acl adhd afaik apa api atm aws bbc bbe bbq bca bcci bce bdo bfa bfi bma bmi bmo bmw bpa bpi bpo bsa bse bsi btc btu btw \
cba cbe cbi cbo cbse cca ccs cda cdc cdi cdma cdna cdo cdu ceo cfo cia cma cme cmi cmo cna cnn cpa cpc cpe cpi cpo cpr cpu csa csgo csi cso css csu csv \
cta cti cto cve cwa dba dca dci dcu ddr dha diy dla dma dmca dme dmv dna doj dpa dpi dsa dva dvd dvi echr edm edt efi etf fbi fca fco fda fdi fdny fha \
fma fmla fmri fpga fsa fsu fta fte ftp fyi gba gcse gdi gdp gma gmo gop gpa gpo gps gpu gsa gte gtfo gti gto hbo hca hci hdmi hdtv hgv hiv hla hmo hpa hpv hsa hse hsi html \
http https ibm icu idk iis imf imho ipa ipcc iptv irc irs isp itv jpg jsa kda kde kfc kgb ksa ksi lapd lca lga lgbt lgbti lgbtq lma lmfao lpga lsa lsd lse lsi lsu lte ltte lcd \
mba mbe mbta mca mda mdma mfa mha mla mlb mls mma mmo mmorpg mna mri mrna msa mse msi msnbc msu mtdna mtv mva nba nbc nca nci ncis nco nda nfa nfl nfpa nhl nhs nme nmda npc npr nra nsa nse nsfw ntsb nwa nwo nyc nypd nyse nyt \
ocd ocr oem omg osx otr pbs pca pci pcie pcos pda pde pdf phd php pka pma pmi pmo pms png ppa ppe ppi ppm ppv psa psu ptsd pva pvc pvp rba rda rfid rko rna rnc rpa rpg rpi rpm rsvp rta rti rv \
sbi sda sdi sdk sdsu seo sfa sfo sga sla sms spca ssa ssd sse ssi ssl sso std stfu suv svp svu tba tbe tbi tca tcu tdi tfa tga tko tlc tma tmi tmo tna tpa tsa tva ucl ucla ucs udp ufc ufo uhd unhcr upc url usa usb utc \
vba vcr vcu vga vip vma vpn wba wbo wma wnba wpa wsu wta wto wvu wwe wwf xfl xl xml ie cny nyu mlk jfk nd ny bba pba tbh smh irl ftw ldl hdl ecg ekg mvp ipo ngo";

const APOSTROPHE: &[(&str, &str)] = &[
    ("dont", "don't"), ("doesnt", "doesn't"), ("didnt", "didn't"), ("cant", "can't"), ("wont", "won't"), ("isnt", "isn't"), ("wasnt", "wasn't"),
    ("arent", "aren't"), ("werent", "weren't"), ("hasnt", "hasn't"), ("havent", "haven't"), ("hadnt", "hadn't"), ("wouldnt", "wouldn't"),
    ("couldnt", "couldn't"), ("shouldnt", "shouldn't"), ("aint", "ain't"), ("youre", "you're"), ("theyre", "they're"), ("weve", "we've"),
    ("youve", "you've"), ("theyve", "they've"), ("ive", "i've"), ("im", "i'm"), ("thats", "that's"), ("whats", "what's"), ("heres", "here's"),
    ("theres", "there's"), ("hes", "he's"), ("shes", "she's"), ("youll", "you'll"), ("theyll", "they'll"), ("itll", "it'll"), ("yall", "y'all"),
    ("whos", "who's"), ("youd", "you'd"), ("theyd", "they'd"), ("cmon", "c'mon"), ("mustnt", "mustn't"), ("neednt", "needn't"),
];

/// Is `w` (small letters) a short form said letter by letter?
pub fn lettered(w: &str) -> bool {
    static T: OnceLock<HashSet<&'static str, crate::memo::Seed>> = OnceLock::new();
    w.len() <= 6 && T.get_or_init(|| LETTERS.split_whitespace().collect()).contains(w)
}

/// The word with its apostrophe.
pub fn apostrophe(w: &str) -> Option<&'static str> {
    APOSTROPHE.iter().find(|x| x.0 == w).map(|x| x.1)
}

/// The reading of a listed word, in small letters.
pub fn word(w: &str) -> Option<&'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str, crate::memo::Seed>> = OnceLock::new();
    T.get_or_init(|| include_str!("../data/en_words.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect()).get(w).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_letters() {
        assert!(lettered("gpa") && lettered("msnbc") && !lettered("est") && !lettered("cm"));
        assert_eq!(apostrophe("shouldnt"), Some("shouldn't"));
        assert_eq!(apostrophe("were"), None);
        assert_eq!(word("webpage"), Some("wˈɛbpˌeɪʤ"));
    }

    #[test]
    fn the_tables_are_the_lists() {
        let file = include_str!("../data/en_words.tsv").lines().filter(|l| !l.starts_with('#'));
        crate::memo::check::table(&file.filter_map(|l| l.split_once('\t')).collect::<Vec<_>>(), word);
        // (`lettered` looks at no word of more than six letters: a longer one in the list would never be found)
        let list: Vec<&str> = LETTERS.split_whitespace().collect();
        crate::memo::check::listed(&[&list], lettered);
    }
}
