//! Unit symbols after a number (`5 km`, `20 °C`, `3 m²`), one table per language.
//!
//! A table line is `symbol=form,form[,form]`: the symbol as it is written, then the words to say. Which form follows a
//! number is the language's `form` function: [`one_many`] (form 0 after 1, form 1 otherwise), [`slavic`] (one / few /
//! many), [`invariant`] (always form 0) or a function of its own. Symbols are case-sensitive and the longest one that
//! matches wins; in the text `²` and `³` may also be written `2` and `3` (`m2`), and `µ` as the Greek `μ`.
//! Compound symbols (`km/h`, `m/s²`, `l/100 km`) are listed as they are written; nothing is composed.
//! A form with `{}` puts the number inside it (`km/h=గంటకు {} కిలోమీటర్లు`).
//! A form that starts with `*` is the whole phrase, number included: `h=*eine Stunde,Stunden` reads `1 h` as
//! `eine Stunde` (the word for "one" depends on the unit's gender) and `2 h` as `2 Stunden`; when another number
//! picks that form (fr `1,5 h`), the first word of the phrase is dropped: `1,5 heure`.
//!
//! A unit is read only directly after a number, with one space, a no-break space or nothing between them, and only when
//! the symbol ends there (no letter or digit follows). One-letter symbols are refused in the places `norm.rs` lists
//! (`2021 l'Italia`, `20 с лишним`, `$5 m`).
//!
//! The words for speeds, bytes, watt-hours and degrees that the tables of the smaller languages lacked are those of the Unicode
//! CLDR (common/main, units, long forms; Unicode-3.0).
//!
//! Families: `germanic.rs`, `romance.rs`, `slavic.rs`, `asia_africa.rs` (South and East Asian and African
//! languages), `other.rs` (everything else).
//!
//! `range` is the word between the two numbers of a range in front of a unit, a percent sign or a currency sign
//! (`5–10 km` -> `5 bis 10 Kilometer`); empty when the language has no table entry for it. Written with a leading
//! hyphen it is a suffix on the first number (ko `-에서`: `5~10 km` -> `5에서 10 킬로미터`).
use crate::Lang;

mod asia_africa;
mod germanic;
mod other;
mod romance;
mod slavic;

pub struct UnitLang {
    pub units: &'static [&'static str],
    pub range: &'static str,
    /// the word for `×` between two numbers (`2×3`, `5x10 cm`): `mal`, `times`; empty when not listed
    pub times: &'static str,
    pub form: fn(num: &str, forms: usize) -> usize,
}

/// The unit table of a language, by its base language (`en-gb` -> `en`).
pub fn lang(l: Lang) -> Option<&'static UnitLang> {
    if let Some(e) = l.rule_file() {
        return e.rules().measures.as_ref();
    }
    germanic::lang(l).or_else(|| romance::lang(l)).or_else(|| slavic::lang(l)).or_else(|| other::lang(l)).or_else(|| asia_africa::lang(l))
}

/// Languages that say the unit before the number (`5 km` -> sw `kilomita tano`).
pub fn unit_first(l: Lang) -> bool {
    if let Some(e) = l.rule_file() {
        return e.rules().unit_first;
    }
    matches!(l.base(), Lang::Sw | Lang::Ha | Lang::Om | Lang::Zu | Lang::Xh | Lang::Rw | Lang::Sn | Lang::Si)
}

/// Form 0 after `1`, form 1 after every other number (decimals included).
pub fn one_many(num: &str, forms: usize) -> usize {
    usize::from(num != "1").min(forms.saturating_sub(1))
}

/// The forms of a rule file. Form 0 after `1`; form 1 after every other number, or, when a third form is given, after 2 to 10
/// and numbers over 100 that end in 02 to 10 (and decimals); form 2 after the rest (mt `5 kilometri`, `105 kilometri`, `11-il kilometru`).
pub fn counted(num: &str, forms: usize) -> usize {
    let few = |n: u128| n == 0 || (2..=10).contains(&(n % 100));
    if forms > 2 && num != "1" && num.parse().is_ok_and(|n| !few(n)) {
        return 2;
    }
    one_many(num, forms)
}

/// Always form 0 (languages where the noun does not change after a number).
pub fn invariant(_num: &str, _forms: usize) -> usize {
    0
}

/// Form 0 below 2 (`1,5 kilomètre`), form 1 from 2 up.
pub fn below_two(num: &str, forms: usize) -> usize {
    let int: u128 = num.split(['.', ',']).next().and_then(|d| d.parse().ok()).unwrap_or(2);
    usize::from(int >= 2).min(forms.saturating_sub(1))
}

/// East Slavic / Polish: form 0 after 1, 21, 31 ...; form 1 after 2-4, 22-24 ... and after a decimal; form 2 otherwise.
/// With two forms: form 0 after 1 only.
pub fn slavic(num: &str, forms: usize) -> usize {
    if forms < 3 {
        return one_many(num, forms);
    }
    if num.contains(['.', ',']) {
        return 1;
    }
    let n: u128 = num.parse().unwrap_or(0);
    if (11..=14).contains(&(n % 100)) {
        2
    } else {
        match n % 10 {
            1 => 0,
            2..=4 => 1,
            _ => 2,
        }
    }
}
