// The header of a rule file. Shared by build.rs, which reads the built-in files once, and ruleset.rs, for `POLYG2P_RULES`.

/// `//` starts a comment at the beginning of a line or after white space.
fn strip_comment(l: &str) -> &str {
    let l = l.trim_start_matches('\u{FEFF}');
    let cut = l.match_indices("//").find(|(i, _)| *i == 0 || l[..*i].ends_with(char::is_whitespace)).map(|(i, _)| i);
    l[..cut.unwrap_or(l.len())].trim()
}

/// The value of a header line, `key = value` before the first section.
fn header<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    src.lines().map(strip_comment).take_while(|l| !l.starts_with('[')).find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then(|| v.trim())
    })
}
