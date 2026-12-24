//! German digit strings that are not quantities, before the numbers of a text are read: telephone numbers
//! (`Tel. 089 1234567`, `089/1234-567`, `+49 89 1234567`) and postcodes (`80336 München`) are said digit by digit.

const DIGITS: [&str; 10] = ["null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"];

/// Towns of more than 100,000 people and others that the endings below do not cover.
const TOWNS: &[&str] = &[
    "Aachen", "Aalen", "Ansbach", "Bautzen", "Berlin", "Bielefeld", "Bochum", "Bonn", "Bottrop", "Braunschweig", "Bremen", "Celle", "Chemnitz", "Cottbus",
    "Dessau", "Dortmund", "Dresden", "Duisburg", "Emden", "Erfurt", "Erlangen", "Essen", "Esslingen", "Flensburg", "Frankfurt", "Fulda",
    "Fürth", "Gera", "Gießen", "Goslar", "Gotha", "Gütersloh", "Göttingen", "Hagen", "Halle", "Hameln", "Hamm", "Hanau", "Hannover", "Heilbronn", "Herne",
    "Jena", "Karlsruhe", "Kassel", "Kempten", "Kiel", "Koblenz", "Konstanz", "Krefeld", "Köln", "Landau", "Leipzig", "Leverkusen", "Lübeck", "Mainz", "Minden", "Moers",
    "München", "Münster", "Neuss", "Nürnberg", "Offenbach", "Paderborn", "Passau", "Plauen", "Potsdam", "Regensburg", "Remscheid", "Reutlingen",
    "Rosenheim", "Rostock", "Saarbrücken", "Schwerin", "Siegen", "Solingen", "Speyer", "Stralsund", "Stuttgart", "Suhl", "Trier", "Tübingen", "Ulm", "Unna", "Velbert", "Weiden", "Weimar",
    "Wesel", "Wetzlar", "Wismar", "Witten", "Worms", "Wuppertal", "Zwickau",
];
const TOWN_ENDS: &[&str] = &[
    "burg", "stadt", "städt", "dorf", "heim", "hausen", "berg", "furt", "bach", "kirchen", "ingen", "brück", "haven", "hafen", "münde", "rode", "leben",
    "hofen", "gladbach", "kirch", "itz", "weiler", "scheid", "büttel", "born", "stedt", "gitter", "lautern",
];

fn town(w: &str) -> bool {
    w.starts_with(char::is_uppercase) && (TOWNS.contains(&w) || matches!(w, "Bad" | "Sankt") || w.chars().count() > 5 && TOWN_ENDS.iter().any(|e| w.ends_with(e)))
}

fn say(digits: &str) -> String {
    digits.bytes().filter(u8::is_ascii_digit).map(|b| DIGITS[(b - b'0') as usize]).collect::<Vec<_>>().join(" ")
}

struct Text<'a> {
    c: &'a [char],
}

impl Text<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\n')
    }
    fn run(&self, i: usize) -> usize {
        i + self.c.get(i..).map_or(0, |r| r.iter().take_while(|c| c.is_ascii_digit()).count())
    }
    fn word(&self, i: usize) -> String {
        self.c.get(i..).into_iter().flatten().take_while(|c| c.is_alphabetic()).collect()
    }

    /// The label right before `i`: 2 for one that only a telephone number follows (`Tel.`, `Fax:`), 1 for a word that may
    /// stand before a quantity too (`Handy 5`), 0 for none.
    fn label(&self, i: usize) -> u8 {
        let mut k = i;
        while k > 0 && matches!(self.c[k - 1], ' ' | '\u{a0}' | '(' | '+') {
            k -= 1;
        }
        let mark = k > 0 && matches!(self.c[k - 1], '.' | ':');
        while k > 0 && matches!(self.c[k - 1], '.' | ':' | ' ') {
            k -= 1;
        }
        let from = (0..k).rev().take(24).take_while(|&j| self.c[j].is_alphabetic()).last().unwrap_or(k);
        match self.c[from..k].iter().collect::<String>().to_lowercase().as_str() {
            "tel" | "telefon" | "telefonnummer" | "fon" | "fax" | "faxnummer" | "telefax" | "mobil" | "mobiltelefon" | "mobilfunk" | "mobilnummer" | "handy" | "handynummer" | "rufnummer"
            | "hotline" | "durchwahl" => 1 + u8::from(mark),
            _ => 0,
        }
    }

    /// A telephone number at `i`, with the label or by its shape: a country code (`+49 89 ...`) or an area code with its
    /// 0 and a second group (`089 1234567`, `0800 330 1000`).
    fn phone(&self, i: usize) -> Option<(String, usize)> {
        let plus = self.at(i) == '+';
        let mut k = i + usize::from(plus);
        let mut groups: Vec<String> = Vec::new();
        let mut end = k;
        loop {
            let open = self.at(k) == '(';
            let a = k + usize::from(open);
            let e = self.run(a);
            let total: usize = groups.iter().map(String::len).sum();
            if e == a || total + (e - a) > 15 || open && self.at(e) != ')' {
                break;
            }
            groups.push(self.c[a..e].iter().collect());
            end = e + usize::from(open);
            // one separator, with a space on either side or none: `089 / 12 34-0`
            k = end;
            k += usize::from(matches!(self.at(k), ' ' | '\u{a0}'));
            if matches!(self.at(k), '/' | '-' | '–') || self.at(k) == '.' && k == end {
                k += 1;
                k += usize::from(self.at(k) == ' ' && self.at(k - 1) != '.');
            }
        }
        let (first, total) = (groups.first()?, groups.iter().map(String::len).sum::<usize>());
        let after = self.at(end);
        if after.is_alphanumeric() || matches!(after, ',' | '.' | ':' | '/' | '-') && self.at(end + 1).is_ascii_digit() || matches!(after, '%' | '€' | '°') {
            return None;
        }
        let ok = match self.label(i) {
            l @ 1.. => crate::codes::telephone(self.c, crate::Lang::De, &groups, end, l == 2, plus),
            _ if plus => (8..=15).contains(&total) && first.len() <= 3 || groups.len() == 1 && total >= 10,
            // (not the tail of a number written with spaces: 2 432 902 008 176)
            _ if i > 1 && matches!(self.c[i - 1], ' ' | '\u{a0}') && self.c[i - 2].is_ascii_digit() => false,
            _ => groups.len() >= 2 && first.starts_with('0') && first.len() >= 3 && total >= 7,
        };
        ok.then(|| (format!("{}{}", if plus { "plus " } else { "" }, groups.iter().map(|g| say(g)).collect::<Vec<_>>().join(" ")), end))
    }

    /// Five digits and a town: after `D-` or a house number and a comma or line break any capitalised word will do.
    fn postcode(&self, i: usize) -> Option<(String, usize)> {
        let e = self.run(i);
        if e - i != 5 || !matches!(self.at(e), ' ' | '\u{a0}') {
            return None;
        }
        let w = self.word(e + 1);
        let country = i >= 2 && self.c[i - 1] == '-' && self.c[i - 2] == 'D';
        let house = {
            let k = self.c[..i].iter().rposition(|c| *c != ' ').filter(|&k| matches!(self.c[k], ',' | '\n' | '|'));
            // `Lindwurmstr. 5, 80336`, `5a, 80336`
            k.is_some_and(|k| {
                let k = if k > 1 && self.c[k - 1].is_ascii_lowercase() { k - 1 } else { k };
                k > 0 && self.c[k - 1].is_ascii_digit()
            })
        };
        let round = self.at(e - 1) == '0' && self.at(e - 2) == '0';
        let ok = country && w.starts_with(char::is_uppercase) || (house || !round) && town(&w);
        ok.then(|| (say(&self.c[i..e].iter().collect::<String>()), e))
    }
}

/// The text with these numbers written as digit words; `None` when there are none.
pub fn digit_strings(text: &str) -> Option<String> {
    if !text.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let t = Text { c: &c };
    let (mut out, mut i, mut changed) = (String::with_capacity(text.len() + 32), 0, false);
    while i < c.len() {
        let before = i.checked_sub(1).map_or(' ', |k| c[k]);
        let starts = c[i].is_ascii_digit() || matches!(c[i], '+' | '(') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit() || *d == '(');
        let free = !before.is_alphanumeric() && !(matches!(before, '.' | ',' | '/' | ':' | '-' | '€' | '$' | '£') && i > 1 && c[i - 2].is_alphanumeric());
        let country = before == '-' && i > 1 && c[i - 2] == 'D' && (i < 3 || !c[i - 3].is_alphanumeric());
        let found = if !starts { None } else if free { t.phone(i).or_else(|| t.postcode(i)) } else if country { t.postcode(i) } else { None };
        if let Some((w, e)) = found {
            if country {
                // the hyphen joins the letter to the number
                out.pop();
                out.push(' ');
            }
            out.push_str(&w);
            (i, changed) = (e, true);
        } else if c[i].is_ascii_digit() {
            let e = t.run(i);
            out.extend(&c[i..e]);
            i = e;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::digit_strings;

    #[test]
    fn telephone_numbers_and_postcodes() {
        let nr = "null acht neun eins zwei drei vier fünf sechs sieben";
        for (a, b) in [
            ("Tel. 089 1234567", format!("Tel. {nr}")),
            ("Fax: 089/1234-567, bitte", format!("Fax: {nr}, bitte")),
            ("Telefon (089) 123 45 67.", format!("Telefon {nr}.")),
            ("089 1234567", nr.into()),
            ("+49 89 1234567", "plus vier neun acht neun eins zwei drei vier fünf sechs sieben".into()),
            ("Mobil: +49 (0) 171 123456", "Mobil: plus vier neun null eins sieben eins eins zwei drei vier fünf sechs".into()),
            ("Tel. 110", "Tel. eins eins null".into()),
            ("Lindwurmstr. 5, 80336 München", "Lindwurmstr. 5, acht null drei drei sechs München".into()),
            ("in 10115 Berlin", "in eins null eins eins fünf Berlin".into()),
            ("D-61348 Bad Homburg", "D sechs eins drei vier acht Bad Homburg".into()),
        ] {
            assert_eq!(digit_strings(a).as_deref(), Some(b.as_str()), "{a}");
        }
        for t in [
            "10000 Menschen in München", "12500 Euro", "15234 Einwohner", "am 3.10.2021 um 14:30 Uhr", "0,5 bis 10 Meter", "2023 kamen 5 Leute", "ein Handy mit 5000 Bildern",
            "Handy 300 Euro", "1939-1945", "von 100 000 Euro", "12000 Hamburger", "2 432 902 008 176 640 000",
        ] {
            assert_eq!(digit_strings(t), None, "{t}");
        }
    }
}
