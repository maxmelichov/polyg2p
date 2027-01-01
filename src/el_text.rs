//! Greek text pass that runs before tokenizing: abbreviations (κ.ά., π.Χ., χλμ.), acronyms written in
//! Greek capitals (ΔΝΤ, ΠΑΣΟΚ, ΓΓΠΣ), number ranges, small fractions and °C.
//!
//! Known acronyms are read as their full name, in the case the word before them asks for; acronyms that
//! Greeks say as a word get that word with its stress; unknown acronyms without a vowel (or of two
//! letters) are read letter by letter; other unknown ones are left to the word rules.

use unicode_normalization::UnicodeNormalization;

/// Lower case without accents: the form the small word lists below are written in.
fn bare(w: &str) -> String {
    w.to_lowercase().nfd().filter(|c| !('\u{0300}'..='\u{036F}').contains(c)).collect::<String>().replace('ς', "σ")
}

#[derive(Clone, Copy, PartialEq)]
enum When {
    Any,
    /// directly after a number: `500 χλμ.`
    AfterNum,
    /// before a number: `σελ. 45`, `άρθρ. 3`
    BeforeNum,
    /// before a capitalized word: `κ. Παπαδόπουλος`
    BeforeCap,
}

/// Abbreviations: written form, spoken form, context. A single space may follow an inner period
/// (`κ. ά.`); the first letter may be a capital. Longer forms are tried first.
const ABBR: &[(&str, &str, When)] = &[
    ("χλμ./ώρα", "χιλιόμετρα την ώρα", When::Any),
    ("χλμ/ώρα", "χιλιόμετρα την ώρα", When::Any),
    ("τετρ.χλμ.", "τετραγωνικά χιλιόμετρα", When::Any),
    ("τ.χλμ.", "τετραγωνικά χιλιόμετρα", When::Any),
    ("κ.ο.κ.", "και ούτω καθεξής", When::Any),
    ("κ.τ.λ.", "και τα λοιπά", When::Any),
    ("κ.λ.π.", "και λοιπά", When::Any),
    ("κ.τ.ό.", "και τα όμοια", When::Any),
    ("κ.λπ.", "και λοιπά", When::Any),
    ("κλπ.", "και λοιπά", When::Any),
    ("κλπ", "και λοιπά", When::Any),
    ("κτλ.", "και τα λοιπά", When::Any),
    ("κτλ", "και τα λοιπά", When::Any),
    ("κ.ά.", "και άλλα", When::Any),
    ("κ.ε.", "και εξής", When::Any),
    ("Υ.Γ.", "υστερόγραφο", When::Any),
    ("π.χ.", "παραδείγματος χάρη", When::Any),
    ("λ.χ.", "λόγου χάρη", When::Any),
    ("π.Χ.", "προ Χριστού", When::Any),
    ("μ.Χ.", "μετά Χριστόν", When::Any),
    ("π.μ.", "προ μεσημβρίας", When::Any),
    ("μ.μ.", "μετά μεσημβρίας", When::Any),
    ("ό.π.", "όπου παραπάνω", When::Any),
    ("μ.ο.", "μέσος όρος", When::Any),
    ("π.δ.", "προεδρικό διάταγμα", When::BeforeNum),
    ("ν.δ.", "νομοθετικό διάταγμα", When::BeforeNum),
    ("δηλ.", "δηλαδή", When::Any),
    ("πρβλ.", "παράβαλε", When::Any),
    ("βλ.", "βλέπε", When::Any),
    ("σσ.", "σελίδες", When::Any),
    ("εκδ.", "εκδόσεις", When::Any),
    ("έκδ.", "έκδοση", When::Any),
    ("κεφ.", "κεφάλαιο", When::Any),
    ("τηλ.", "τηλέφωνο", When::Any),
    // before a number only: Τομ is also a name
    ("τόμ.", "τόμος", When::BeforeNum),
    ("τομ.", "τόμος", When::BeforeNum),
    ("σημ.", "σημείωση", When::Any),
    ("μτφρ.", "μετάφραση", When::Any),
    ("μτφ.", "μετάφραση", When::Any),
    ("αγγλ.", "αγγλικά", When::Any),
    ("γερμ.", "γερμανικά", When::Any),
    ("γαλλ.", "γαλλικά", When::Any),
    ("ιταλ.", "ιταλικά", When::Any),
    ("ισπ.", "ισπανικά", When::Any),
    ("λατ.", "λατινικά", When::Any),
    ("ρωσ.", "ρωσικά", When::Any),
    ("αραβ.", "αραβικά", When::Any),
    ("ελλ.", "ελληνικά", When::Any),
    ("γενν.", "γεννήθηκε", When::Any),
    ("απεβ.", "απεβίωσε", When::Any),
    ("αι.", "αιώνας", When::Any),
    ("χλστ.", "χιλιοστά", When::Any),
    ("δρχ.", "δραχμές", When::Any),
    ("χλμ.", "χιλιόμετρα", When::Any),
    ("παρ.", "παράγραφος", When::BeforeNum),
    ("άρθρ.", "άρθρο", When::BeforeNum),
    ("άρθ.", "άρθρο", When::BeforeNum),
    ("αριθ.", "αριθμός", When::BeforeNum),
    ("αρ.", "αριθμός", When::BeforeNum),
    ("περ.", "περίπου", When::BeforeNum),
    ("σ.", "σελίδα", When::BeforeNum),
    ("Δρ.", "δόκτωρ", When::BeforeCap),
    ("Δρ", "δόκτωρ", When::BeforeCap),
    ("καθ.", "καθηγητής", When::BeforeCap),
    ("κ.κ.", "κύριοι", When::BeforeCap),
    ("κα.", "κυρία", When::BeforeCap),
    ("κα", "κυρία", When::BeforeCap),
    // units and scale words, only after a number
    ("τ.μ.", "τετραγωνικά μέτρα", When::AfterNum),
    // Latin unit symbols after a number
    ("km/h", "χιλιόμετρα την ώρα", When::AfterNum),
    ("km", "χιλιόμετρα", When::AfterNum),
    ("cm", "εκατοστά", When::AfterNum),
    ("mm", "χιλιοστά", When::AfterNum),
    ("kg", "κιλά", When::AfterNum),
    ("ml", "χιλιοστόλιτρα", When::AfterNum),
    ("gr", "γραμμάρια", When::AfterNum),
    ("m", "μέτρα", When::AfterNum),
    ("g", "γραμμάρια", When::AfterNum),
    ("l", "λίτρα", When::AfterNum),
    ("χλμ", "χιλιόμετρα", When::AfterNum),
    ("χμ.", "χιλιόμετρα", When::AfterNum),
    ("δισεκ.", "δισεκατομμύρια", When::AfterNum),
    ("δισ.", "δισεκατομμύρια", When::AfterNum),
    ("τρισ.", "τρισεκατομμύρια", When::AfterNum),
    ("εκατ.", "εκατομμύρια", When::AfterNum),
    ("χιλ.", "χιλιάδες", When::AfterNum),
    ("χιλιογρ.", "κιλά", When::AfterNum),
    ("χλγρ.", "κιλά", When::AfterNum),
    ("γρ.", "γραμμάρια", When::AfterNum),
    ("λτ.", "λίτρα", When::AfterNum),
    ("λεπ.", "λεπτά", When::AfterNum),
    ("δευτ.", "δευτερόλεπτα", When::AfterNum),
];

/// Full names: acronym, nominative, genitive, accusative (empty = as the nominative).
const FULL: &[(&str, &str, &str, &str)] = &[
    ("ΔΝΤ", "Διεθνές Νομισματικό Ταμείο", "Διεθνούς Νομισματικού Ταμείου", ""),
    ("ΕΚΤ", "Ευρωπαϊκή Κεντρική Τράπεζα", "Ευρωπαϊκής Κεντρικής Τράπεζας", ""),
    ("ΕΕ", "Ευρωπαϊκή Ένωση", "Ευρωπαϊκής Ένωσης", ""),
    ("ΗΠΑ", "Ηνωμένες Πολιτείες", "Ηνωμένων Πολιτειών", ""),
    ("ΟΗΕ", "Οργανισμός Ηνωμένων Εθνών", "Οργανισμού Ηνωμένων Εθνών", "Οργανισμό Ηνωμένων Εθνών"),
    ("ΟΑΣΕ", "Οργανισμός για την Ασφάλεια και τη Συνεργασία στην Ευρώπη", "Οργανισμού για την Ασφάλεια και τη Συνεργασία στην Ευρώπη", "Οργανισμό για την Ασφάλεια και τη Συνεργασία στην Ευρώπη"),
    ("ΟΟΣΑ", "Οργανισμός Οικονομικής Συνεργασίας και Ανάπτυξης", "Οργανισμού Οικονομικής Συνεργασίας και Ανάπτυξης", "Οργανισμό Οικονομικής Συνεργασίας και Ανάπτυξης"),
    ("ΠΟΥ", "Παγκόσμιος Οργανισμός Υγείας", "Παγκόσμιου Οργανισμού Υγείας", "Παγκόσμιο Οργανισμό Υγείας"),
    ("ΑΔΑΕ", "Αρχή Διασφάλισης του Απορρήτου των Επικοινωνιών", "Αρχής Διασφάλισης του Απορρήτου των Επικοινωνιών", ""),
    ("ΝΔ", "Νέα Δημοκρατία", "Νέας Δημοκρατίας", ""),
    ("ΚΚΕ", "Κομμουνιστικό Κόμμα Ελλάδας", "Κομμουνιστικού Κόμματος Ελλάδας", ""),
    ("ΤΝ", "τεχνητή νοημοσύνη", "τεχνητής νοημοσύνης", ""),
    ("ΓΓΠΣ", "Γενική Γραμματεία Πληροφοριακών Συστημάτων", "Γενικής Γραμματείας Πληροφοριακών Συστημάτων", ""),
    ("ΑΠΕ-ΜΠΕ", "Αθηναϊκό Μακεδονικό Πρακτορείο Ειδήσεων", "Αθηναϊκού Μακεδονικού Πρακτορείου Ειδήσεων", ""),
    ("ΥΠΟΙΚ", "Υπουργείο Οικονομικών", "Υπουργείου Οικονομικών", ""),
    ("ΥΠΕΞ", "Υπουργείο Εξωτερικών", "Υπουργείου Εξωτερικών", ""),
    ("ΕΣΡ", "Εθνικό Συμβούλιο Ραδιοτηλεόρασης", "Εθνικού Συμβουλίου Ραδιοτηλεόρασης", ""),
    ("ΕΣΥ", "Εθνικό Σύστημα Υγείας", "Εθνικού Συστήματος Υγείας", ""),
    ("ΑΕΠ", "Ακαθάριστο Εγχώριο Προϊόν", "Ακαθάριστου Εγχώριου Προϊόντος", ""),
    ("ΦΕΚ", "Φύλλο Εφημερίδας της Κυβερνήσεως", "Φύλλου Εφημερίδας της Κυβερνήσεως", ""),
    ("ΜΜΕ", "Μέσα Μαζικής Ενημέρωσης", "Μέσων Μαζικής Ενημέρωσης", ""),
    ("ΜΜΜ", "Μέσα Μαζικής Μεταφοράς", "Μέσων Μαζικής Μεταφοράς", ""),
    ("ΜΚΟ", "Μη Κυβερνητική Οργάνωση", "Μη Κυβερνητικής Οργάνωσης", ""),
    ("ΑΠΘ", "Αριστοτέλειο Πανεπιστήμιο Θεσσαλονίκης", "Αριστοτελείου Πανεπιστημίου Θεσσαλονίκης", ""),
    ("ΕΜΠ", "Εθνικό Μετσόβιο Πολυτεχνείο", "Εθνικού Μετσόβιου Πολυτεχνείου", ""),
    ("ΕΚΠΑ", "Εθνικό και Καποδιστριακό Πανεπιστήμιο Αθηνών", "Εθνικού και Καποδιστριακού Πανεπιστημίου Αθηνών", ""),
    ("ΤΕΕ", "Τεχνικό Επιμελητήριο Ελλάδας", "Τεχνικού Επιμελητηρίου Ελλάδας", ""),
    ("ΓΣΕΕ", "Γενική Συνομοσπονδία Εργατών Ελλάδας", "Γενικής Συνομοσπονδίας Εργατών Ελλάδας", ""),
    ("ΣΕΒ", "Σύνδεσμος Επιχειρήσεων και Βιομηχανιών", "Συνδέσμου Επιχειρήσεων και Βιομηχανιών", "Σύνδεσμο Επιχειρήσεων και Βιομηχανιών"),
    ("ΕΛΣΤΑΤ", "Ελληνική Στατιστική Αρχή", "Ελληνικής Στατιστικής Αρχής", ""),
    ("ΤτΕ", "Τράπεζα της Ελλάδος", "Τράπεζας της Ελλάδος", ""),
    ("ΣτΕ", "Συμβούλιο της Επικρατείας", "Συμβουλίου της Επικρατείας", ""),
    ("ΕΣΣΔ", "Ένωση Σοβιετικών Σοσιαλιστικών Δημοκρατιών", "Ένωσης Σοβιετικών Σοσιαλιστικών Δημοκρατιών", ""),
    ("ΠΓΔΜ", "Πρώην Γιουγκοσλαβική Δημοκρατία της Μακεδονίας", "Πρώην Γιουγκοσλαβικής Δημοκρατίας της Μακεδονίας", ""),
    ("ΑΟΖ", "Αποκλειστική Οικονομική Ζώνη", "Αποκλειστικής Οικονομικής Ζώνης", ""),
    ("ΔΣ", "Διοικητικό Συμβούλιο", "Διοικητικού Συμβουλίου", ""),
    ("ΑΕ", "Ανώνυμη Εταιρεία", "Ανώνυμης Εταιρείας", ""),
    ("ΕΠΕ", "Εταιρεία Περιορισμένης Ευθύνης", "Εταιρείας Περιορισμένης Ευθύνης", ""),
    ("ΚΥΑ", "Κοινή Υπουργική Απόφαση", "Κοινής Υπουργικής Απόφασης", ""),
    ("ΠΔ", "Προεδρικό Διάταγμα", "Προεδρικού Διατάγματος", ""),
    ("ΜΕΘ", "Μονάδα Εντατικής Θεραπείας", "Μονάδας Εντατικής Θεραπείας", ""),
    ("ΤΚ", "ταχυδρομικός κώδικας", "ταχυδρομικού κώδικα", "ταχυδρομικό κώδικα"),
    ("Η/Υ", "ηλεκτρονικός υπολογιστής", "ηλεκτρονικού υπολογιστή", "ηλεκτρονικό υπολογιστή"),
];
/// Plural full names (after οι, των, τις, στις ...): nominative, genitive, accusative.
const PLURAL_FULL: &[(&str, &str, &str, &str)] = &[
    ("Η/Υ", "ηλεκτρονικοί υπολογιστές", "ηλεκτρονικών υπολογιστών", "ηλεκτρονικούς υπολογιστές"),
    ("ΜΚΟ", "Μη Κυβερνητικές Οργανώσεις", "Μη Κυβερνητικών Οργανώσεων", "Μη Κυβερνητικές Οργανώσεις"),
    ("ΜΕΘ", "Μονάδες Εντατικής Θεραπείας", "Μονάδων Εντατικής Θεραπείας", "Μονάδες Εντατικής Θεραπείας"),
    ("ΚΥΑ", "Κοινές Υπουργικές Αποφάσεις", "Κοινών Υπουργικών Αποφάσεων", "Κοινές Υπουργικές Αποφάσεις"),
];

/// Acronyms said as a word, written with the stress they carry.
const WORD: &[(&str, &str)] = &[
    ("ΠΑΣΟΚ", "Πασόκ"), ("ΣΥΡΙΖΑ", "Σύριζα"), ("ΕΣΠΑ", "Εσπά"), ("ΕΝΦΙΑ", "Ενφιά"), ("ΕΦΚΑ", "Εφκά"), ("ΙΚΑ", "Ίκα"),
    ("ΟΤΕ", "Οτέ"), ("ΔΕΗ", "Δεή"), ("ΑΕΙ", "Αεί"), ("ΤΕΙ", "Τεί"), ("ΙΕΚ", "Ιέκ"), ("ΕΡΤ", "Ερτ"), ("ΝΑΤΟ", "Νάτο"),
    ("ΕΟΠΥΥ", "Εοπύ"), ("ΟΑΕΔ", "Οαέντ"), ("ΔΥΠΑ", "Δυπά"), ("ΚΤΕΛ", "Κτελ"), ("ΟΣΕ", "Οσέ"), ("ΕΛΤΑ", "Ελτά"),
    ("ΕΥΔΑΠ", "Ευδάπ"), ("ΟΠΑΠ", "Οπάπ"), ("ΑΜΚΑ", "Άμκα"), ("ΚΕΠ", "Κεπ"), ("ΚΤΕΟ", "Κτέο"), ("ΕΛΑΣ", "Ελάς"),
    ("ΕΚΑΒ", "Εκάβ"), ("ΑΕΚ", "Άεκ"), ("ΠΑΟΚ", "Πάοκ"), ("ΑΣΕΠ", "Ασέπ"), ("ΑΑΔΕ", "Ααδέ"), ("ΚΙΝΑΛ", "Κινάλ"),
    ("ΛΑΟΣ", "Λάος"), ("ΔΕΘ", "Δεθ"), ("ΕΛΓΑ", "Ελγά"), ("ΟΑΚΑ", "Οάκα"), ("ΗΣΑΠ", "Ησάπ"), ("ΟΑΣΑ", "Οασά"),
    ("ΔΕΔΔΗΕ", "Δεδιέ"), ("ΑΔΜΗΕ", "Αδμιέ"), ("ΕΟΦ", "Εόφ"), ("ΕΟΤ", "Εότ"), ("ΕΥΠ", "Ευπ"), ("ΟΚ", "οκέι"),
    ("ΟΥΝΕΣΚΟ", "Ουνέσκο"), ("ΟΠΕΚ", "Οπέκ"), ("ΦΙΦΑ", "Φίφα"), ("ΟΥΕΦΑ", "Ουέφα"), ("ΑΠΕ", "Απέ"), ("ΜΠΕ", "Μπε"),
    ("ΦΠΑ", "φι πι α"), ("ΑΦΜ", "α φι μι"), ("ΔΟΥ", "Δου"),
];

fn letter_name(c: char) -> Option<&'static str> {
    Some(match c {
        'Α' => "άλφα", 'Β' => "βήτα", 'Γ' => "γάμα", 'Δ' => "δέλτα", 'Ε' => "έψιλον", 'Ζ' => "ζήτα", 'Η' => "ήτα", 'Θ' => "θήτα",
        'Ι' => "γιώτα", 'Κ' => "κάπα", 'Λ' => "λάμδα", 'Μ' => "μι", 'Ν' => "νι", 'Ξ' => "ξι", 'Ο' => "όμικρον", 'Π' => "πι",
        'Ρ' => "ρο", 'Σ' => "σίγμα", 'Τ' => "ταυ", 'Υ' => "ύψιλον", 'Φ' => "φι", 'Χ' => "χι", 'Ψ' => "ψι", 'Ω' => "ωμέγα",
        _ => return None,
    })
}

fn cap(c: char) -> bool {
    ('Α'..='Ω').contains(&c) && c != '\u{03A2}'
}

fn is_num_char(c: char) -> bool {
    c.is_ascii_digit()
}

/// The last `n` words (bare form) of `cs[..i]`.
fn prev_words(cs: &[char], i: usize, n: usize) -> Vec<String> {
    // only the text just before `i` matters; a bounded window keeps long lines linear
    let s: String = cs[i.saturating_sub(64 * n.max(1))..i].iter().collect();
    let mut ws: Vec<String> = s.split(|c: char| !crate::chars::letter(c)).filter(|w| !w.is_empty()).map(bare).collect();
    let k = ws.len().saturating_sub(n);
    ws.drain(..k);
    ws
}

const GEN: &[&str] = &["του", "τησ", "των", "μεσω", "λογω", "υπερ", "εναντιον", "κατα", "περι"];
const ACC: &[&str] = &["τον", "την", "τη", "τουσ", "τισ", "στον", "στην", "στη", "στο", "στα", "στουσ", "στισ", "απο", "με", "για", "σε", "προσ", "εωσ", "ωσ", "παρα"];
const NOM: &[&str] = &["ο", "η", "το", "οι", "τα", "ενασ", "μια", "ενα"];
const PLURAL: &[&str] = &["οι", "των", "τουσ", "τισ", "τα", "στουσ", "στισ", "στα", "συγχρονοι", "πολλοι", "πολλεσ", "πολλα"];

/// 0 nominative, 1 genitive, 2 accusative, from what stands before position `i`. After `και` the case of the
/// previous acronym carries on; after a bracket, comma or the sentence start it is the nominative; after a bare
/// noun the genitive (`προγράμματα ΕΣΠΑ`); after a verb the accusative.
fn case_at(cs: &[char], i: usize, last: usize) -> usize {
    let mut k = i;
    while k > 0 && cs[k - 1].is_whitespace() {
        k -= 1;
    }
    if k == 0 || "(,;:«\"[–-".contains(cs[k - 1]) {
        return 0;
    }
    let Some(p) = prev_words(cs, i, 1).pop() else { return 0 };
    let p = p.as_str();
    if matches!(p, "και" | "ειτε" | "ουτε" | "αλλα") {
        return last;
    }
    // ή (or) loses its accent in the bare form and would read as the article η
    let raw_or = cs[..k].iter().rev().take_while(|c| c.is_alphabetic()).collect::<String>() == "ή";
    if raw_or {
        return last;
    }
    if NOM.contains(&p) {
        0
    } else if GEN.contains(&p) {
        1
    } else if ACC.contains(&p) {
        2
    } else if ["ουν", "ει", "αν", "ε", "ται", "ω"].iter().any(|e| p.ends_with(e)) {
        2
    } else {
        1
    }
}

/// A line written in capitals holds no acronyms.
fn headline(cs: &[char]) -> bool {
    let al = cs.iter().filter(|c| c.is_alphabetic()).count();
    let up = cs.iter().filter(|c| c.is_uppercase()).count();
    // mostly capitals, or several words and not one lower-case letter (ΤΟ ΝΕΟ ΒΙΒΛΙΟ)
    al >= 20 && up * 10 > al * 6 || al >= 6 && up == al && cs.iter().any(|c| c.is_whitespace())
}

/// Does `pat` stand at `cs[i..]`? A single space may follow an inner period; the first letter may be a capital.
/// Returns the end position.
fn match_at(cs: &[char], i: usize, pat: &str) -> Option<usize> {
    // most patterns fail at the first letter
    let (c, first) = (*cs.get(i)?, pat.chars().next()?);
    if c != first && c.to_lowercase().next() != Some(first) {
        return None;
    }
    let p: Vec<char> = crate::chars::vec(&pat);
    // Δηλ., Σελ., Λεωφ. may be capitalized anywhere; Π.χ., Βλ. only where a sentence starts; a capital Κ. or Μ. Χ. is
    // an initial, not κύριος / μετά Χριστόν
    let letters = p.iter().filter(|c| c.is_alphabetic()).count();
    let parts = p.iter().filter(|c| **c == '.').count();
    let own_cap = p.iter().any(|c| c.is_uppercase());
    let cap_ok = !own_cap && letters >= 2 && (letters >= 3 && parts <= 1 || sentence_start(cs, i));
    let mut j = i;
    for (k, &pc) in p.iter().enumerate() {
        let c = *cs.get(j)?;
        let same = c == pc || k == 0 && cap_ok && c.is_uppercase() && c.to_lowercase().next() == Some(pc);
        if !same {
            return None;
        }
        j += 1;
        if pc == '.' && k + 1 < p.len() && cs.get(j) == Some(&' ') && cs.get(j + 1) == Some(&p[k + 1]) {
            j += 1;
        }
    }
    Some(j)
}

/// Does a sentence start at `i`? (start of the text, or after . ! ? ; : and brackets or quotes)
fn sentence_start(cs: &[char], i: usize) -> bool {
    prev_non_space(cs, i).is_none_or(|p| ".!?;:·([«\"“".contains(p))
}

fn next_non_space(cs: &[char], mut j: usize) -> Option<(usize, char)> {
    while cs.get(j).is_some_and(|c| c.is_whitespace()) {
        j += 1;
    }
    cs.get(j).map(|&c| (j, c))
}

fn prev_non_space(cs: &[char], mut i: usize) -> Option<char> {
    while i > 0 && cs[i - 1].is_whitespace() {
        i -= 1;
    }
    if i == 0 { None } else { Some(cs[i - 1]) }
}

fn digits(cs: &[char], i: usize, max: usize) -> Option<(u32, usize)> {
    let mut j = i;
    while j < cs.len() && is_num_char(cs[j]) && j - i < max + 1 {
        j += 1;
    }
    if j == i || j - i > max {
        return None;
    }
    cs[i..j].iter().collect::<String>().parse().ok().map(|n| (n, j))
}

/// May a number that ends at `j` end there? (not inside a longer number, date, clock time or decimal)
fn num_end_ok(cs: &[char], j: usize) -> bool {
    match cs.get(j) {
        Some(c) if c.is_ascii_digit() || "/:-–".contains(*c) => false,
        Some('.') | Some(',') => !cs.get(j + 1).is_some_and(|c| c.is_ascii_digit()),
        _ => true,
    }
}

fn num_start_ok(cs: &[char], i: usize) -> bool {
    i == 0 || !(cs[i - 1].is_ascii_digit() || ".,/:-–".contains(cs[i - 1]))
}

/// Is the number at `i` part of a phone number? (a `+`, or a closing bracket after digits, shortly before it)
fn phone_like(cs: &[char], i: usize) -> bool {
    let from = i.saturating_sub(12);
    let before: String = cs[from..i].iter().collect();
    before.contains('+') || before.trim_end().ends_with(')') && before.chars().any(|c| c.is_ascii_digit())
}

/// Is the pair of numbers at `i..e` a score? (έληξε 85-90, σκορ 1-2, 0-2 υπέρ του ...)
fn score_like(cs: &[char], i: usize, e: usize) -> bool {
    let before = prev_words(cs, i, 1);
    let after: String = cs[e..].iter().skip_while(|c| c.is_whitespace()).take_while(|c| c.is_alphabetic()).collect();
    before.iter().any(|w| matches!(w.as_str(), "εληξε" | "σκορ" | "εχασε" | "κερδισε" | "νικησε" | "επικρατησε" | "ηττηθηκε" | "αποτελεσμα" | "ισοπαλια" | "προηγηθηκε" | "νικη" | "ηττα"))
        || bare(&after) == "υπερ"
}

fn fraction(a: u32, b: u32) -> Option<String> {
    if !(1 <= a && a < b && b <= 10) {
        return None;
    }
    const CARD: [&str; 10] = ["", "ένα", "δύο", "τρία", "τέσσερα", "πέντε", "έξι", "επτά", "οκτώ", "εννέα"];
    const SG: [&str; 11] = ["", "", "δεύτερο", "τρίτο", "τέταρτο", "πέμπτο", "έκτο", "έβδομο", "όγδοο", "ένατο", "δέκατο"];
    const PL: [&str; 11] = ["", "", "δεύτερα", "τρίτα", "τέταρτα", "πέμπτα", "έκτα", "έβδομα", "όγδοα", "ένατα", "δέκατα"];
    Some(format!("{} {}", CARD[a as usize], if a == 1 { SG[b as usize] } else { PL[b as usize] }))
}

/// An abbreviation that ends the text took the sentence's period with it: give it back. With `can_end` (κ.λπ., π.Χ.,
/// units: abbreviations a sentence often ends with) also before a new sentence, that is a capitalized word.
fn give_back_period(cs: &[char], i: usize, j: usize, can_end: bool, out: &mut String) {
    if j <= i || cs[j - 1] != '.' {
        return;
    }
    let ends = cs[j..].iter().all(|c| c.is_whitespace() || ")]»\"".contains(*c));
    let new_sentence = can_end && next_non_space(cs, j).is_some_and(|(k, c)| k > j && c.is_uppercase());
    if ends || new_sentence {
        out.push('.');
    }
}

/// Abbreviations a sentence often ends with.
fn can_end(pat: &str, when: When) -> bool {
    when == When::AfterNum || pat.starts_with("κ.") && pat.len() > "κ.".len() || matches!(pat, "κλπ." | "κτλ." | "π.Χ." | "μ.Χ." | "π.μ." | "μ.μ." | "χλμ." | "αι.")
}

/// The acronym that starts at `i` (after a non-letter): its written key, without periods, and its end.
fn acronym_at(cs: &[char], i: usize) -> Option<(String, usize)> {
    for lit in ["ΑΠΕ-ΜΠΕ", "Η/Υ", "ΤτΕ", "ΣτΕ"] {
        if let Some(j) = match_lit(cs, i, lit) {
            return Some((lit.to_string(), j));
        }
    }
    // dotted: Α.Ε., Δ.Σ.
    let mut j = i;
    let mut key = String::new();
    while cs.get(j).copied().is_some_and(cap) && cs.get(j + 1) == Some(&'.') {
        key.push(cs[j]);
        j += 2;
    }
    if key.chars().count() >= 2 && !cs.get(j).is_some_and(|c| c.is_alphabetic()) {
        return Some((key, j));
    }
    let mut j = i;
    while cs.get(j).copied().is_some_and(cap) {
        j += 1;
    }
    // a keraia after capitals is a Greek numeral (ΙΔ΄), a following letter makes it a word
    if j - i >= 2 && !cs.get(j).is_some_and(|c| c.is_alphabetic() || "'΄ʹ’".contains(*c)) {
        return Some((cs[i..j].iter().collect(), j));
    }
    None
}

fn match_lit(cs: &[char], i: usize, lit: &str) -> Option<usize> {
    let p: Vec<char> = crate::chars::vec(&lit);
    if cs.len() < i + p.len() || cs[i..i + p.len()] != p[..] {
        return None;
    }
    let j = i + p.len();
    if cs.get(j).is_some_and(|c| c.is_alphabetic()) { None } else { Some(j) }
}

/// A number written with letters and the sign ʹ or ΄ after them (κεʹ 25, ͵αωκγʹ 1823, στʹ 6), and where it ends. One letter
/// alone (Αʹ) is more often an ordinal or a label and stays.
fn letter_number(cs: &[char], i: usize) -> Option<(u32, usize)> {
    let low = |k: usize| cs.get(k).and_then(|c| c.to_lowercase().next());
    let value = |k: usize| -> Option<(u32, usize)> {
        let c = low(k)?;
        if c == 'σ' && low(k + 1) == Some('τ') {
            return Some((6, 2));
        }
        let at = |s: &str| s.chars().position(|x| x == c).map(|p| p as u32 + 1);
        let v = at("αβγδεϛζηθ").or(if c == 'ς' { Some(6) } else { None }).or(at("ικλμνξοπϟ").map(|v| v * 10)).or(at("ρστυφχψωϡ").map(|v| v * 100))?;
        Some((v, 1))
    };
    let (mut k, mut n, mut last) = (i, 0, u32::MAX);
    if cs.get(k) == Some(&'͵') {
        let (v, l) = value(k + 1)?;
        (k, n, last) = (k + 1 + l, v * 1000, 1000);
    }
    while let Some((v, l)) = value(k) {
        // hundreds, then tens, then units
        let size = if v >= 100 { 100 } else if v >= 10 { 10 } else { 1 };
        if size >= last {
            return None;
        }
        (k, n, last) = (k + l, n + v, size);
    }
    let end = cs.get(k).is_some_and(|c| matches!(c, 'ʹ' | '΄')) && !cs.get(k + 1).is_some_and(|c| c.is_alphanumeric());
    (end && k > i + 1).then_some((n, k + 1))
}

fn acronym(cs: &[char], i: usize, key: &str, dotted: bool, last: &mut usize) -> Option<String> {
    if let Some(&(_, nom, gen_, acc)) = FULL.iter().find(|f| f.0 == key) {
        let pv = prev_words(cs, i, 2);
        // ΠΟΥ is the WHO only with its article; otherwise it is the word που in capitals
        if key == "ΠΟΥ" && !pv.last().is_some_and(|p| matches!(p.as_str(), "ο" | "του" | "τον" | "στον")) {
            return None;
        }
        let plural_forms = PLURAL_FULL.iter().find(|f| f.0 == key).filter(|_| pv.iter().any(|p| PLURAL.contains(&p.as_str())));
        let plural = plural_forms.is_some();
        let mut c = if matches!(key, "ΑΕ" | "ΕΠΕ") { 0 } else { case_at(cs, i, *last) };
        if plural {
            // an adjective before it: agree with the adjective
            if let Some(p) = pv.last().filter(|p| !GEN.contains(&p.as_str()) && !ACC.contains(&p.as_str()) && !NOM.contains(&p.as_str())) {
                c = if p.ends_with("οι") { 0 } else if p.ends_with("ων") { 1 } else if p.ends_with("ουσ") { 2 } else { c };
            }
        }
        *last = c;
        let forms = if let Some(f) = plural_forms { [f.1, f.2, f.3] } else { [nom, gen_, if acc.is_empty() { nom } else { acc }] };
        return Some(forms[c].to_string());
    }
    if let Some(&(_, w)) = WORD.iter().find(|w| w.0 == key) {
        return Some(w.to_string());
    }
    if key.contains(['-', '/', 'τ']) || key.chars().all(|c| "ΙΧΜ".contains(c)) {
        return None; // ΙΙ, ΧΙ: Roman numerals typed with Greek capitals
    }
    // two capitals with a vowel are far more often a word in capitals (ΤΟ, ΤΑ, ΣΕ, ΜΕ) than an unknown acronym
    if dotted || !key.chars().any(|c| "ΑΕΗΙΟΥΩ".contains(c)) {
        return Some(key.chars().filter_map(letter_name).collect::<Vec<_>>().join(" "));
    }
    None
}

/// Letter numerals that are ordinals: after a name (`Λουδοβίκος ΙΔʹ` 14ος, `του Γεωργίου Αʹ` 1ου) and before a noun in -ος (`Βʹ Παγκόσμιος Πόλεμος`)
/// the numeral takes the ending of that word. `None` when the text has none.
fn letter_ordinals(text: &str) -> Option<String> {
    if !text.contains(['\u{374}', 'ʹ', '΄']) {
        return None;
    }
    let c: Vec<char> = text.nfc().collect();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut changed) = (0, false);
    let mut prev = String::new();
    while i < c.len() {
        // (the numeral sign ʹ is a letter in Unicode; a word ends before it)
        if !crate::chars::letter(c[i]) || c[i] == 'ʹ' {
            if !c[i].is_whitespace() {
                prev.clear();
            }
            out.push(c[i]);
            i += 1;
            continue;
        }
        let e = (i..c.len()).find(|&k| !crate::chars::letter(c[k]) || c[k] == 'ʹ').unwrap_or(c.len());
        let w: String = c[i..e].iter().collect();
        let sign = c.get(e).is_some_and(|x| matches!(x, 'ʹ' | '΄')) && !c.get(e + 1).is_some_and(|x| x.is_alphanumeric());
        // (letter_number leaves one letter alone)
        let n = letter_number(&c, i).map(|n| n.0).or_else(|| {
            let one = sign && e == i + 1;
            "αβγδεϛζηθ".chars().position(|x| one && Some(x) == c[i].to_lowercase().next()).map(|p| p as u32 + 1)
        });
        if let Some(n) = n.filter(|_| sign) {
            let next: String = c[e + 1..].iter().skip_while(|x| **x == ' ').take_while(|x| x.is_alphabetic()).collect();
            let p = bare(&prev);
            let ends = |e: &[&str]| prev.starts_with(char::is_uppercase) && p.chars().count() > 3 && e.iter().any(|x| p.ends_with(x));
            let end = if ends(&["οσ", "ησ", "ασ", "ευσ"]) || bare(&next).ends_with("οσ") {
                "ος"
            } else if ends(&["ου"]) {
                "ου"
            } else if ends(&["ο"]) {
                "ο"
            } else if ends(&["α", "η"]) {
                "η"
            } else {
                ""
            };
            if !end.is_empty() {
                out.push_str(&format!("{n}{end}"));
                (i, changed) = (e + 1, true);
                prev.clear();
                continue;
            }
        }
        out.push_str(&w);
        prev = w;
        i = e;
    }
    changed.then_some(out)
}

/// After the feminine article (στις, τις, στη, την) 1, 3 and 4 are feminine whatever is counted, hours or days: στις 14:30, τις 4 Ιουλίου, μετά τις 3.
/// So are they after ώρα (ώρα 3:00), where the `η ώρα` of the full hour (data/signs/el.tsv) is not said again. In `στις 3 και 4 Ιουλίου` the article goes for both numbers.
fn feminine_after_article(text: &str) -> Option<String> {
    if !crate::chars::has_digit(text) {
        return None;
    }
    let c: Vec<char> = crate::chars::vec(&text);
    let run = |i: usize| c[i.min(c.len())..].iter().take_while(|x| x.is_ascii_digit()).count();
    let word = |i: usize| c[i.min(c.len())..].iter().take_while(|x| x.is_alphabetic()).collect::<String>();
    // a whole number below 100, in the feminine; `None` where it is part of a longer one or has a sign
    let number = |i: usize| -> Option<(String, usize)> {
        let e = i + run(i);
        let more = matches!(c.get(e), Some('.' | ',' | '/')) && run(e + 1) > 0 || c.get(e).is_some_and(|x| x.is_alphabetic() || matches!(x, '%' | '°' | '€' | '$'));
        let n: u128 = c[i..e].iter().collect::<String>().parse().ok()?;
        if more || e - i > 2 || c[i] == '0' {
            return None;
        }
        let mut w = crate::num::cardinal(n, crate::Lang::El);
        let last = w.last_mut()?;
        *last = match last.as_str() { "ένα" => "μία", "τρία" => "τρεις", "τέσσερα" => "τέσσερις", "δεκατρία" => "δεκατρείς", "δεκατέσσερα" => "δεκατέσσερις", _ => return None }.into();
        Some((w.join(" "), e))
    };
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut done, mut changed) = (0, 0, false);
    while i < c.len() {
        if !c[i].is_ascii_digit() || i < 2 || c[i - 1] != ' ' {
            i += 1;
            continue;
        }
        let b = c[..i - 1].iter().rposition(|x| !x.is_alphabetic()).map_or(0, |k| k + 1);
        let article = c[b..i - 1].iter().collect::<String>().to_lowercase();
        let singular = matches!(article.as_str(), "στη" | "στην" | "τη" | "την");
        let hour = article == "ώρα";
        if !(hour || matches!(article.as_str(), "στις" | "τις") || singular && run(i) == 1 && c[i] == '1') {
            i += run(i);
            continue;
        }
        let (first, e) = match number(i) {
            Some((w, e)) => (Some(w), e),
            None => (None, i + run(i)),
        };
        // 3 και 4 Ιουλίου, 3-4 Ιουλίου
        let sep = [" και ", " έως ", " ως ", "-", "–", " - ", " – ", ", "].iter().find(|s| s.chars().enumerate().all(|(k, x)| c.get(e + k) == Some(&x))).map_or(0, |s| s.chars().count());
        let second = (sep > 0 && run(e + sep) > 0).then(|| number(e + sep)).flatten().filter(|(_, z)| c.get(*z) == Some(&' ') && MONTHS_OF.contains(&bare(&word(z + 1)).as_str()));
        // the full hour: στις 7:00
        let full = if first.is_none() { 0 } else { [":00", " η ώρα"][..1 + usize::from(hour)].iter().find(|s| s.chars().enumerate().all(|(k, x)| c.get(e + k) == Some(&x)) && !c.get(e + s.chars().count()).is_some_and(|x| x.is_alphanumeric() || *x == ':')).map_or(0, |s| s.chars().count()) };
        if first.is_none() && second.is_none() {
            i = e;
            continue;
        }
        out.extend(&c[done..i]);
        match first {
            Some(w) => out.push_str(&w),
            None => out.extend(&c[i..e]),
        }
        (i, done, changed) = (e, e, true);
        if full > 0 {
            (i, done) = (e + full, e + full);
        } else if c.get(e) == Some(&':') && run(e + 1) == 2 {
            out.push_str(" και ");
            (i, done) = (e + 3, e + 1);
        } else if let Some((w, z)) = second {
            out.extend(&c[e..e + sep]);
            out.push_str(&w);
            (i, done) = (z, z);
        }
    }
    out.extend(&c[done..]);
    changed.then_some(out)
}

/// The months in the genitive, without accents (`bare`).
const MONTHS_OF: &[&str] = &["ιανουαριου", "φεβρουαριου", "μαρτιου", "απριλιου", "μαιου", "ιουνιου", "ιουλιου", "αυγουστου", "σεπτεμβριου", "οκτωβριου", "νοεμβριου", "δεκεμβριου"];

/// The text with abbreviations, Greek-capital acronyms, ranges, small fractions and °C written out.
pub fn prenormalize(text: &str) -> String {
    let numerals = letter_ordinals(text);
    let hours = feminine_after_article(numerals.as_deref().unwrap_or(text)).or(numerals);
    let text = hours.as_deref().unwrap_or(text);
    let cs: Vec<char> = text.nfc().collect();
    let head = headline(&cs);
    let mut out = String::with_capacity(text.len() + 16);
    let mut last_case = 0usize;
    let mut i = 0;
    'scan: while i < cs.len() {
        let c = cs[i];
        let boundary = i == 0 || !cs[i - 1].is_alphabetic();
        // numbers: range, fraction, degrees
        if c.is_ascii_digit() && num_start_ok(&cs, i) {
            if let Some((a, j)) = digits(&cs, i, 4) {
                // 2/3
                if cs.get(j) == Some(&'/') {
                    if let Some((b, e)) = digits(&cs, j + 1, 2) {
                        if num_end_ok(&cs, e) {
                            if let Some(f) = fraction(a, b) {
                                out.push_str(&f);
                                i = e;
                                continue;
                            }
                        }
                    }
                }
                // 45-67, 2008–2018
                let mut k = j;
                if cs.get(k) == Some(&' ') {
                    k += 1;
                }
                if cs.get(k).is_some_and(|c| "-–".contains(*c)) {
                    k += 1;
                    if cs.get(k) == Some(&' ') {
                        k += 1;
                    }
                    if let Some((b, e)) = digits(&cs, k, 4) {
                        if a < b && b >= 10 && b <= a.max(1) * 20 && num_end_ok(&cs, e) && !phone_like(&cs, i) && !score_like(&cs, i, e) {
                            out.extend(&cs[i..j]);
                            out.push_str(" έως ");
                            out.extend(&cs[k..e]);
                            i = e;
                            continue;
                        }
                    }
                }
            }
        }
        if c == '°' && prev_non_space(&cs, i).is_some_and(|p| p.is_ascii_digit()) {
            if let Some((j, 'C')) = next_non_space(&cs, i + 1) {
                if !cs.get(j + 1).is_some_and(|c| c.is_alphabetic()) {
                    if !out.ends_with(' ') {
                        out.push(' ');
                    }
                    out.push_str("βαθμούς Κελσίου");
                    i = j + 1;
                    continue;
                }
            }
        }
        // κεʹ, ͵αωκγʹ, ΙΔ΄
        if boundary && (c == '͵' || c.is_alphabetic()) {
            if let Some((n, e)) = letter_number(&cs, i) {
                out.push_str(&n.to_string());
                i = e;
                continue;
            }
        }
        if boundary && c.is_alphabetic() {
            // (not a letter glued to a dotted name: 802.11g)
            let after_num = prev_non_space(&cs, i).is_some_and(|p| p.is_ascii_digit()) && !crate::norm::dotted_name_before(&cs, i);
            // σελ. 45-67 -> σελίδες, σελ. 45 -> σελίδα
            if let Some(j) = match_at(&cs, i, "σελ.") {
                let range = next_non_space(&cs, j).and_then(|(k, _)| digits(&cs, k, 4)).and_then(|(_, e)| next_non_space(&cs, e)).is_some_and(|(_, c)| "-–".contains(c));
                out.push_str(if range { "σελίδες" } else { "σελίδα" });
                give_back_period(&cs, i, j, false, &mut out);
                i = j;
                continue;
            }
            // κ. Παπαδόπουλος, του κ. Γεωργίου
            if let Some(j) = match_at(&cs, i, "κ.") {
                if next_non_space(&cs, j).is_some_and(|(k, c)| k > j && c.is_uppercase() && cs.get(k + 1).is_some_and(|d| d.is_alphabetic() && d != &'.')) && !cs.get(j).is_some_and(|c| c.is_alphabetic()) {
                    let p = prev_words(&cs, i, 1).pop().unwrap_or_default();
                    out.push_str(match p.as_str() { "του" => "κυρίου", "τον" => "κύριο", _ => "κύριος" });
                    i = j;
                    continue;
                }
            }
            if let Some(j) = match_at(&cs, i, "λεωφ.") {
                let p = prev_words(&cs, i, 1).pop().unwrap_or_default();
                out.push_str(match p.as_str() { "τησ" => "λεωφόρου", "τη" | "την" | "στη" | "στην" => "λεωφόρο", _ => "λεωφόρος" });
                i = j;
                continue;
            }
            if after_num {
                // 10,5 εκ. (million) / ύψος 30 εκ. (centimetres)
                if let Some(j) = match_at(&cs, i, "εκ.") {
                    let len = prev_words(&cs, i, 6).iter().any(|w| matches!(w.as_str(), "υψοσ" | "μηκοσ" | "πλατοσ" | "βαθοσ" | "διαμετρο" | "διαμετροσ" | "παχοσ" | "ακτινα"));
                    out.push_str(if len { "εκατοστά" } else { "εκατομμύρια" });
                    give_back_period(&cs, i, j, true, &mut out);
                    i = j;
                    continue;
                }
                // 12 μ. (metres), but not μ.μ. / μ.Χ.
                if let Some(j) = match_at(&cs, i, "μ.") {
                    let more = next_non_space(&cs, j).is_some_and(|(k, c)| k <= j + 1 && c.is_alphabetic() && cs.get(k + 1) == Some(&'.'));
                    if !more {
                        out.push_str("μέτρα");
                        give_back_period(&cs, i, j, true, &mut out);
                        i = j;
                        continue;
                    }
                }
            }
            for &(pat, rep, when) in ABBR {
                let Some(j) = match_at(&cs, i, pat) else { continue };
                if cs.get(j).is_some_and(|c| c.is_alphabetic()) {
                    continue;
                }
                let ok = match when {
                    When::Any => true,
                    When::AfterNum => after_num,
                    When::BeforeNum => next_non_space(&cs, j).is_some_and(|(_, c)| c.is_ascii_digit()),
                    When::BeforeCap => next_non_space(&cs, j).is_some_and(|(k, c)| k > j && c.is_uppercase() && cs.get(k + 1).is_some_and(|d| d.is_alphabetic())),
                };
                if ok {
                    out.push_str(rep);
                    give_back_period(&cs, i, j, can_end(pat, when), &mut out);
                    i = j;
                    continue 'scan;
                }
            }
            if !head && (cap(c) || c == 'Η') {
                if let Some((key, j)) = acronym_at(&cs, i) {
                    let dotted = cs[i..j].contains(&'.');
                    if let Some(rep) = acronym(&cs, i, &key, dotted, &mut last_case) {
                        out.push_str(&rep);
                        give_back_period(&cs, i, j, false, &mut out);
                        i = j;
                        continue;
                    }
                    out.extend(&cs[i..j]);
                    i = j;
                    continue;
                }
            }
        }
        out.push(c);
        i += 1;
    }
    if out.chars().eq(cs.iter().copied()) {
        return text.to_string();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::prenormalize as p;

    #[test]
    fn numbers_in_letters() {
        for (a, b) in [("κεφάλαιο κεʹ", "κεφάλαιο 25"), ("το ͵αωκγʹ,", "το 1823,"), ("ΙΔ΄ και στʹ", "14 και 6"), ("Αʹ και εκʹ", "Αʹ και εκʹ"), ("και", "και")] {
            assert_eq!(p(a), b);
        }
    }

    #[test]
    fn abbreviations() {
        assert_eq!(p("καλλιτέχνες κ.ά. στην εκδήλωση"), "καλλιτέχνες και άλλα στην εκδήλωση");
        assert_eq!(p("το 438 π.Χ. και το 476 μ.Χ."), "το 438 προ Χριστού και το 476 μετά Χριστόν.");
        assert_eq!(p("στις 7:00 μ.μ. στην αίθουσα"), "στις 7:00 μετά μεσημβρίας στην αίθουσα");
        assert_eq!(p("περίπου 500 χλμ. μέσω"), "περίπου 500 χιλιόμετρα μέσω");
        assert_eq!(p("στα 50 χλμ./ώρα εντός"), "στα 50 χιλιόμετρα την ώρα εντός");
        assert_eq!(p("Λουδοβίκος ΙΔʹ, του Γεωργίου Αʹ, κεφάλαιο ιγʹ, Βʹ Παγκόσμιος Πόλεμος, σελ. κεʹ"), "Λουδοβίκος 14ος, του Γεωργίου 1ου, κεφάλαιο 13, 2ος Παγκόσμιος Πόλεμος, σελίδα 25");
        assert_eq!(p("στις 14:30"), "στις δεκατέσσερις και 30");
        assert_eq!(p("εμβαδόν 80 τ.μ. και βάθος 12 μ. εδώ"), "εμβαδόν 80 τετραγωνικά μέτρα και βάθος 12 μέτρα εδώ");
        assert_eq!(p("περίπου 10,5 εκ. κατοίκους, ύψος 30 εκ."), "περίπου 10,5 εκατομμύρια κατοίκους, ύψος 30 εκατοστά.");
        assert_eq!(p("βλ. σελ. 45-67 της έκδοσης"), "βλέπε σελίδες 45 έως 67 της έκδοσης");
        assert_eq!(p("Ο κ. Παπαδόπουλος με τον κ. Γεωργίου"), "Ο κύριος Παπαδόπουλος με τον κύριο Γεωργίου");
        assert_eq!(p("Στη Λεωφ. Αθηνών"), "Στη λεωφόρο Αθηνών");
    }

    #[test]
    fn acronyms() {
        assert_eq!(p("Το ΔΝΤ και η ΕΚΤ"), "Το Διεθνές Νομισματικό Ταμείο και η Ευρωπαϊκή Κεντρική Τράπεζα");
        assert_eq!(p("βουλευτών της ΝΔ του ΣΥΡΙΖΑ και του ΚΚΕ"), "βουλευτών της Νέας Δημοκρατίας του Σύριζα και του Κομμουνιστικού Κόμματος Ελλάδας");
        assert_eq!(p("με τον ΟΗΕ και τον ΟΑΣΕ"), "με τον Οργανισμό Ηνωμένων Εθνών και τον Οργανισμό για την Ασφάλεια και τη Συνεργασία στην Ευρώπη");
        assert_eq!(p("Οι σύγχρονοι Η/Υ με αλγορίθμους ΤΝ"), "Οι σύγχρονοι ηλεκτρονικοί υπολογιστές με αλγορίθμους τεχνητής νοημοσύνης");
        assert_eq!(p("Η ΓΣΒΚ και το ΝΠΔΔ είναι οργανισμοί του δημοσίου"), "Η γάμα σίγμα βήτα κάπα και το νι πι δέλτα δέλτα είναι οργανισμοί του δημοσίου");
        assert_eq!(p("η Δέλτα Συμμετοχών Α.Ε., της ΝΔ"), "η Δέλτα Συμμετοχών Ανώνυμη Εταιρεία, της Νέας Δημοκρατίας");
        // left alone: Greek numerals, Roman numerals in Greek capitals, headlines, ordinary capitalized words
        assert_eq!(p("Ο Λουδοβίκος ΙΔ' και ο Παύλος ΙΙ"), "Ο Λουδοβίκος ΙΔ' και ο Παύλος ΙΙ");
        assert_eq!(p("ΑΝΑΚΟΙΝΩΣΗ ΤΗΣ ΚΥΒΕΡΝΗΣΗΣ ΓΙΑ ΤΟ ΔΝΤ"), "ΑΝΑΚΟΙΝΩΣΗ ΤΗΣ ΚΥΒΕΡΝΗΣΗΣ ΓΙΑ ΤΟ ΔΝΤ");
        assert_eq!(p("Η Αθήνα είναι πρωτεύουσα"), "Η Αθήνα είναι πρωτεύουσα");
        assert_eq!(p("ΤΟ ΝΕΟ ΒΙΒΛΙΟ"), "ΤΟ ΝΕΟ ΒΙΒΛΙΟ");
        assert_eq!(p("ΤΑ ΝΕΑ ΤΗΣ ΗΜΕΡΑΣ"), "ΤΑ ΝΕΑ ΤΗΣ ΗΜΕΡΑΣ");
        assert_eq!(p("Ήρθε ΣΕ λίγο, ΤΟ είπε"), "Ήρθε ΣΕ λίγο, ΤΟ είπε");
        assert_eq!(p("Το ΦΠΑ, το ΑΦΜ και η ΚΚ"), "Το φι πι α, το α φι μι και η κάπα κάπα");
        // case and number after the article
        assert_eq!(p("προσέφυγε στο ΔΝΤ και στα ΜΜΕ"), "προσέφυγε στο Διεθνές Νομισματικό Ταμείο και στα Μέσα Μαζικής Ενημέρωσης");
        assert_eq!(p("Οι ΜΚΟ διαμαρτύρονται, στις ΜΕΘ, των ΜΚΟ"), "Οι Μη Κυβερνητικές Οργανώσεις διαμαρτύρονται, στις Μονάδες Εντατικής Θεραπείας, των Μη Κυβερνητικών Οργανώσεων");
        assert_eq!(p("Το βιβλίο ΠΟΥ διάβασα, ο ΠΟΥ ανακοίνωσε"), "Το βιβλίο ΠΟΥ διάβασα, ο Παγκόσμιος Οργανισμός Υγείας ανακοίνωσε");
        // capital letters with a period are initials
        assert_eq!(p("Ο Κ. Μητσοτάκης δήλωσε"), "Ο Κ. Μητσοτάκης δήλωσε");
        assert_eq!(p("Ο Μ. Χ. Παπαδόπουλος και ο Π. Χ. Ιωάννου"), "Ο Μ. Χ. Παπαδόπουλος και ο Π. Χ. Ιωάννου");
        assert_eq!(p("Π.χ. αυτό. Βλ. εκεί, Δηλ. ναι"), "παραδείγματος χάρη αυτό. βλέπε εκεί, δηλαδή ναι");
    }

    #[test]
    fn ranges_fractions_degrees() {
        assert_eq!(p("η κρίση (2008-2018) και τα 2/3"), "η κρίση (2008 έως 2018) και τα δύο τρίτα");
        assert_eq!(p("από -2°C έως +8°C"), "από -2 βαθμούς Κελσίου έως +8 βαθμούς Κελσίου");
        assert_eq!(p("5 km και 100 km/h, 2 kg, 30cm"), "5 χιλιόμετρα και 100 χιλιόμετρα την ώρα, 2 κιλά, 30εκατοστά");
        // a new sentence after the abbreviation keeps its stop; scores are not ranges; small pairs stay as written
        assert_eq!(p("300 άτομα κ.λπ. Μετά τελείωσε. Το 438 π.Χ. Ο ναός"), "300 άτομα και λοιπά. Μετά τελείωσε. Το 438 προ Χριστού. Ο ναός");
        assert_eq!(p("έληξε 1-2 υπέρ του ΠΑΟΚ, έχασε 0-2, έληξε 85-90, 2-3 φορές, 5-10 λεπτά"), "έληξε 1-2 υπέρ του Πάοκ, έχασε 0-2, έληξε 85-90, 2-3 φορές, 5 έως 10 λεπτά");
        // a name that looks like an abbreviation stays a name
        assert_eq!(p("Γειάσου, Τομ. Αυτή αγαπάει τον Τομ."), "Γειάσου, Τομ. Αυτή αγαπάει τον Τομ.");
        assert_eq!(p("τόμ. 3 και Υ.Γ. Είναι εδώ"), "τόμος 3 και υστερόγραφο Είναι εδώ");
        // an abbreviation at the end keeps the sentence's period
        assert_eq!(p("η περίμετρος είναι 40 χλμ."), "η περίμετρος είναι 40 χιλιόμετρα.");
        assert_eq!(p("το πρωτάθλημα της Ε.Π.Σ."), "το πρωτάθλημα της έψιλον πι σίγμα.");
        assert_eq!(p("ποτάμια, λίμνες κ.ά. (βλ. χάρτη)"), "ποτάμια, λίμνες και άλλα (βλέπε χάρτη)");
        assert_eq!(p("στο +1 (555) 123-4567 καλέστε"), "στο +1 (555) 123-4567 καλέστε");
        // dates, scores and document numbers stay
        assert_eq!(p("12/5/2020, 2022-12-13, σκορ 3-1, ΦΕΚ 150/2022"), "12/5/2020, 2022-12-13, σκορ 3-1, Φύλλο Εφημερίδας της Κυβερνήσεως 150/2022");
    }
}
