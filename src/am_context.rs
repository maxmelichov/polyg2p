//! Amharic words with two readings of one spelling: `ይሰጣል` *yɨsäṭal* "he gives" and *yɨssäṭṭal* "it is given", `ያለ` *yalä* "without" (also "who said") and *yallä*
//! "which is there".

use std::collections::HashSet;
use std::ops::Range;
use std::sync::OnceLock;

use crate::Out;

const SAID: [&str; 4] = ["አለ", "አሉ", "አለች", "ያለ"];
const PREFIXES: [&str; 11] = ["የሚ", "እንደሚ", "ስለሚ", "በሚ", "ከሚ", "ለሚ", "እንዲ", "ሊ", "ይ", "ት", "አይ"];
/// `ያለ` behind a word of place, or of likeness, is "which is there"; elsewhere it is "without", or the verb of ከፍ ያለ "high".
const PLACE: [&str; 22] = ["መሀል", "በውስጡ", "ውስጡ", "ከላይ", "ከታች", "ታች", "በውስጧ", "ላይ", "ውስጥ", "አካባቢ", "ዘንድ", "ስር", "ጋር", "አጠገብ", "በኩል", "መካከል", "ዙሪያ", "ፊት", "ጎን", "ከጎኑ", "እንዲህ", "እንደዚህ"];

/// Words that make a verb with አለ "say": ከፍ አለ "rose", ዝም አለ "was silent"; and the answers that are said.
const SAY: [&str; 57] = [
    "ከፍ", "ዝቅ", "ብቅ", "ዝም", "ደስ", "ቀስ", "ቁጭ", "ጭር", "ቀጥ", "ላቅ", "ሞቅ", "ቀለል", "ደመቅ", "ሰፋ", "ፈጠን", "ጠንከር", "ዘና", "ፈቀቅ", "ጎላ", "ከተፍ", "እሺ", "እምቢ", "አዎ", "አይ", "እንዲህ", "ፈገግ", "ጸጥ", "ፀጥ", "ዘንበል", "ጎንበስ", "ቀና", "ጠጋ", "ቸል", "እንደዚህ", "በርከት", "ለየት", "ጠቆር", "አነስ", "ነጣ", "ፈካ", "ጥቅጥቅ", "ጥርት", "ፍንትው", "ረዘም", "ሻል", "ጠበቅ", "ራቅ",
    // commands: ና አለው "come, he said to him"
    "ና", "ነይ", "ኑ", "ሂድ", "ሂጂ", "ሂዱ", "ተመለስ", "ቁም", "ተው",
    "ዘለግ",
];
/// The copula, "there is" and "have to": what stands behind them is a new clause.
const CLAUSE: [&str; 31] = [
    "ነው", "ነች", "ነውም", "ነዉ", "ናቸው", "ናት", "ነኝ", "ነን", "ናችሁ", "ነበር", "ነበሩ", "ነበረች", "አለ", "አሉ", "አለው", "አላቸው", "አለኝ", "አለን", "አላት", "አለበት", "አለባቸው", "አለብን", "አለብኝ", "አለባት", "የለም", "የለውም", "የላቸውም",
    "የለበትም", "የለባቸውም", "የለንም", "የሉም",
];

/// A plural with -m "also" (አይነቶችም "kinds, too") is no negative verb (አልመጣችም "she did not come").
fn kinds(w: &str) -> bool {
    let l: Vec<char> = w.chars().rev().collect();
    l.len() > 3 && l[1] == 'ች' && l[2] as u32 % 8 == 6
}

/// Verbs of the simple perfect in -a and some plurals; the others end in -ə.
const CAME: [&str; 17] = ["መጣ", "ወጣ", "ሰማ", "በላ", "ገባ", "ጠጣ", "ረሳ", "ፈራ", "ሰራ", "ተነሳ", "አመጣ", "አወጣ", "መጡ", "ወጡ", "ሄዱ", "ገቡ", "ሞቱ"];

/// The simple perfect, "he came, she went": hardly any noun ends in -ə (ነገ "tomorrow"), and with these prefixes it is no main verb.
fn perfect(w: &str) -> bool {
    let l: Vec<char> = w.chars().rev().collect();
    let first = |i: usize| l.get(i).is_some_and(|&c| (c as u32).is_multiple_of(8) && !matches!(c, 'ሀ' | 'አ'));
    CAME.contains(&w)
        || l.len() > 1
            && (first(0) || l.len() > 2 && l[0] == 'ች' && first(1) && l[1] != 'ወ')
            && !["የ", "ያ", "በ", "ባ", "ለ", "ላ", "ከ", "ካ", "እየ", "እያ", "ሲ", "ስለ", "ስላ", "እንደ", "እንዳ", "እስከ", "እስ", "ወደ", "ሳ", "ብ", "ቢ", "ነገ", "ወዘተ"].iter().any(|p| w.starts_with(p))
}

/// Does a clause end with this word? Then አለ, አለች behind it is "said" (ይገባል አለ "it must be, he said"), behind a noun "there is" (ነገር አለ).
fn ends_clause(w: &str) -> bool {
    if CLAUSE.contains(&w) || perfect(w) || w.starts_with("የለ") && w.ends_with('ም') || w.starts_with("ነበራ") || w.chars().count() > 3 && w.ends_with('ም') && !kinds(w) && ["አል", "አይ", "አት", "አን"].iter().any(|p| w.starts_with(p)) {
        return true;
    }
    // ይገባልም, ነበርም: with -m "also"
    let w = w.strip_suffix('ም').unwrap_or(w);
    if CLAUSE.contains(&w) {
        return true;
    }
    let l: Vec<char> = w.chars().rev().collect();
    let order = |i: usize| l.get(i).map_or(9, |&c| c as u32 % 8);
    // -ዋል -ቷል -ጓል, -ናል -ኛል, -ቶታል -ዋታል of the perfect (not ሆስፒታል)
    if l.len() >= 3 && l[0] == 'ል' && (order(1) == 7 || matches!(l[1], 'ዋ' | 'ጓ' | 'ኳ' | 'ቋ') || l.len() > 3 && (matches!(l[1], 'ና' | 'ኛ') || l[1] == 'ታ' && (matches!(order(2), 6 | 7) || l[2] == 'ዋ'))) {
        return true;
    }
    if l.len() < 4 {
        return false;
    }
    // ሆናለች, እናደርጋለን; ይላል, ትችላላችሁ; let us: እናድርግ
    order(2) == 3 && ["ለች", "ለሁ", "ለን"].iter().any(|e| w.ends_with(e))
        || w.starts_with(['ይ', 'ያ']) && (w.ends_with('ል') || w.ends_with("ሉ")) || w.ends_with("ላችሁ") || w.ends_with("ባችሁ")
        || w.starts_with("እና") && order(0) == 5
}

/// አለ, አለኝ, አለው … behind a word of [`SAY`] are "say": ደስ አለው "he was pleased".
const TO_ME: [&str; 7] = ["አለው", "አላት", "አለኝ", "አላቸው", "አለን", "አለህ", "አለሽ"];
/// "Who said" behind the end of a clause or a word of [`SAY`] (ነው ያሉት ሚኒስትሩ "it is, said the minister", ከፍ ያለው "the high one"), elsewhere "who has, who are there".
const WHO: [&str; 7] = ["ያለው", "ያሉት", "ያሉ", "ያለች", "ያለችው", "ያላት", "ያላቸው"];
/// A person with a title is spoken of in the plural: ዶክተር … አሉ "Doctor … said", አሉ አቶ … "said Mr …".
const TITLES: [&str; 40] = [
    "ጠቅላይ", "ምክትል",
    "አቶ", "ወይዘሮ", "ወይዘሪት", "ወሮ", "ዶክተር", "ዶር", "ፕሮፌሰር", "ኢንጂነር", "ሚኒስትር", "ሚኒስትሩ", "ሚኒስትሯ", "ፕሬዚዳንት", "ፕሬዚዳንቱ", "ፕሬዝዳንት", "ፕሬዝዳንቱ", "ጄኔራል", "ኮሎኔል", "ኮማንደር", "ኢንስፔክተር", "ሼህ",
    "ሼክ", "ቄስ", "መምህር", "አቡነ", "ፓትርያርክ", "አምባሳደር", "ዳይሬክተር", "ዳይሬክተሩ", "ሀላፊው", "ሀላፊዋ", "ከንቲባ", "ከንቲባው", "ሚስተር", "አሰልጣኝ", "መስተዳድር", "አፈጉባኤ", "ኮሚሽነር", "ክቡር",
];

/// Is somebody with a title named right before word `i`, or right behind it?
fn titled(outs: &[Out], i: usize) -> bool {
    let word = |o: &Out| -> String { o.src.chars().filter(|&c| crate::am::fidel(c).is_some()).map(crate::am::fold).collect() };
    let title = |o: &Out| TITLES.contains(&word(o).as_str());
    outs[i.saturating_sub(4)..i].iter().any(title) || outs.get(i + 1).is_some_and(title)
}

/// An object with the article or "his, their" cannot be there: መሆኑን አሉ "they said that it is" (not ብርሃን "light", ዙሪያውን "around").
fn object(w: &str) -> bool {
    let l: Vec<char> = w.chars().rev().collect();
    l.len() > 3 && l[0] == 'ን' && (l[1] as u32 % 8 == 1 || l[1] == 'ው') && !w.starts_with("ዙሪያ")
}

/// What can be there in the plural: ሰዎች, አካላት.
fn many(w: &str) -> bool {
    let w = w.trim_end_matches(['ም', 'ና']);
    let l: Vec<char> = w.chars().rev().collect();
    w.ends_with(['ች', 'ቹ']) && !["ለች", "ነች", "ላች"].iter().any(|e| w.ends_with(e)) || l.len() > 3 && l[0] == 'ት' && l[1] as u32 % 8 == 3 && !w.starts_with("አለ")
}

fn words() -> &'static HashSet<&'static str> {
    static W: OnceLock<HashSet<&'static str>> = OnceLock::new();
    W.get_or_init(|| include_str!("../data/am_context.tsv").lines().filter(|l| !l.starts_with('#')).collect())
}

fn prefix(w: &str) -> &'static str {
    PREFIXES.iter().find(|p| w.starts_with(**p)).copied().unwrap_or("")
}

/// For every word with two readings: its index, the letters that differ, and whether they are long here.
pub fn decide(outs: &[Out]) -> Vec<(usize, Range<usize>, bool)> {
    let mut found = Vec::new();
    let mut before: Option<String> = None;
    let mut earlier: Option<String> = None;
    let mut stopped = false;
    for (i, o) in outs.iter().enumerate() {
        let w: String = o.src.chars().filter(|&c| crate::am::fidel(c).is_some()).map(crate::am::fold).collect();
        let stop = o.punct.contains(['.', '።', '?', '!']);
        if w.is_empty() {
            stopped |= stop;
            continue;
        }
        if words().contains(w.as_str()) {
            if SAID.contains(&w.as_str()) {
                // a word alone keeps its usual reading
                if w != "ያለ" {
                    let titled = w == "አሉ" && titled(outs, i);
                    // መጣ። አለ ነገር "he came. There is something", but “መጣ።” አለ። "'he came', he said"
                    let opens = stopped && !stop && i + 1 < outs.len();
                    let there = |b: &str| opens && perfect(b) || !SAY.contains(&b) && !ends_clause(b) && !matches!(b, "ይህን" | "ይህንን") && (many(b) || !titled && (w != "አሉ" || !object(b)));
                    // እሷ ምን አለች? "what did she say?", but ምን አለ? "what is there?"
                    let asked = before.as_deref() == Some("ምን") && earlier.as_deref().is_some_and(|e| ["እሱ", "እሷ", "እነሱ", "እሳቸው"].contains(&e));
                    found.push((i, 1..2, !asked && before.as_deref().map_or(!titled, there)));
                } else if let Some(b) = &before {
                    // እየፈታ ያለ "which is solving"
                    found.push((i, 1..2, PLACE.contains(&b.as_str()) || (b.starts_with("እየ") || b.starts_with("እያ")) && b.chars().count() > 3));
                } else if outs.len() > 1 {
                    found.push((i, 1..2, false));
                }
            } else {
                // "is called" and "is closed" are more frequent than "calls" and "closes"; the other verbs are active
                let at = prefix(&w);
                let n = at.chars().count();
                found.push((i, n..n + 2, w[at.len()..].starts_with(['ጠ', 'ዘ'])));
            }
        }
        // ቤት ውስጥ ነው ያለው, ተይዞ ነው ያለው "it is in the house, it is held", ይገባል ነው ያለው "it must be, he said"
        let of = |w: &str| ends_clause(w) && !CLAUSE.contains(&w);
        let next = outs.get(i + 1).map_or("", |n| n.src.as_str());
        let is = w == "ያለው"
            && (["ነገር", "ሁሉ", "ስለዚህ", "እንግዲህ"].contains(&next)
                || matches!(before.as_deref(), Some("ነው" | "ናቸው"))
                    && earlier.as_deref().is_some_and(|e| {
                        PLACE.contains(&e) || ["እዚህ", "እዚያ", "እዛ"].contains(&e) || e.chars().last().is_some_and(|c| c as u32 % 8 == 6) || !of(e) && (next.is_empty() || o.punct.contains(['.', '።']))
                    }));
        // የት ነው ያለው? "where is it?"
        let asks = o.src.contains('?') || o.punct.contains('?') || i > 1 && outs[i - 2].src == "የት";
        let said = |b: &str| SAY.contains(&b) && !b.starts_with("እን") || ends_clause(b) && !TO_ME.contains(&w.as_str());
        if (TO_ME.contains(&w.as_str()) || WHO.contains(&w.as_str())) && before.as_deref().is_some_and(said) && !asks && !is && !(stopped && WHO.contains(&w.as_str())) {
            found.push((i, 1..2, false));
        }
        earlier = before.replace(w);
        stopped = stop;
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    #[test]
    fn context_decides() {
        let g = G2p::new(None);
        assert!(g.phonemize("ሰው መጣ። አለ ነገር።", Lang::Am).contains("alːə"));
        for (s, p) in [("ቦታው ቦሌ ተብሎ ይጠራል።", "jɨtʼːərːal"), ("ከፍ ያለ።", "jalə"), ("ላይ ያለ።", "jalːə"), ("ገንዘቡን ለእናቱ ይሰጣል።", "jɨsətʼal"), ("በቤቱ ውስጥ ውሃ አለ።", "alːə"), ("ይሰጣል", "jɨsətʼal"), ("አለ", "alːə"), ("“ሰው መጣ።” አለ።", "alə"), ("እሺ አለ", "alə"), ("ከፍ አለ", "alə"), ("ጥሩ ነው አሉ", "alu"), ("ብዙ ሰዎች አሉ", "alːu"), ("ማድረግ ይገባል አሉ", "alu"), ("ተደርጓል አለ", "alə"), ("አይቻልም አለ", "alə"), ("የለውም አለ", "alə"), ("ሀገር ነች አሉ", "alu"), ("ዶክተር አሉ", "alu"), ("አሉ አቶ", "alu ato"), ("መሆኑን አሉ", "alu"), ("አሁን አሉ", "alːu"), ("በፀሐይ ብርሃን አሉ", "alːu"), ("ጥሩ ነው። ያሉት", "jalːut"), ("የት ነው ያለው", "jalːəw"), ("ቤት ውስጥ ነው ያለው", "jalːəw"), ("ተይዞ ነው ያለው", "jalːəw"), ("ምልክት ነው ያለው", "jalːəw"), ("ያስፈልጋል ነው ያለው", "jaləw"), ("መጣ አለ", "alə"), ("ሞተ አሉ", "alu"), ("ሄደች አለ", "alə"), ("የለኝም አለ", "alə"), ("ና አለው", "aləw"), ("እሷ ምን አለች", "aləʧː"), ("ምን አለ", "alːə"), ("ምን አሉ", "alːu"), ("ነገ አለ", "alːə"), ("የተለያዩ አይነቶችም አሉ", "alːu"), ("አልመጣችም አሉ", "alu"), ("ቤት ውስጥ አሉ", "alːu"), ("ብዙ አካላት አሉ", "alːu"), ("የሚሉ አሉ", "alːu"), ("እንዲህ አሉ", "alu"), ("ልብሶች ተደርድረው አሉ", "alːu"), ("ነጭ ልብስ የለበሰ ሰው አሉ", "alːu"), ("እንቁላል አለ", "alːə"), ("ደስ አለው", "aləw"), ("ገንዘብ አለው", "alːəw"), ("እያገለገለ ያለ", "jalːə"), ("ጥሩ ነው ያሉት", "jalut"), ("ይገባል ያለው", "jaləw"), ("ከፍ ያሉ", "jalu"), ("እንዲህ ያሉ", "jalːu"), ("ውስጥ ያሉት", "jalːut"), ("አቅም ያለው", "jalːəw"), ("ሆስፒታል አለ", "alːə"), ("ሆናለች አለ", "alə"), ("ነገር አለ", "alːə"), ("አልመጣም አለች", "aləʧː"), ("ችግሩን እየፈታ ያለ", "jalːə"), ("ገና", "ɡəna"), ("የገና በዓል", "bəʔal")] {
            assert!(g.phonemize(s, Lang::Am).trim_end_matches('.').ends_with(p), "{s}: {}", g.phonemize(s, Lang::Am));
        }
    }
}
