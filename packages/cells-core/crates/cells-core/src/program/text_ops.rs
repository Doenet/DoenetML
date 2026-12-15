//! What `<substitute type="text">` and `<split>` do to a text, as the
//! current core's `Substitute.js` and `Split.js` do it with JavaScript's
//! `String.prototype.replace` and `split`.

/// How a `<split>` breaks its text (`splitBy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SplitBy {
    /// Into its characters (the default).
    #[default]
    Letter,
    /// At each run of white space (`/\s+/`).
    Word,
    /// At each comma and the white space around it (`/\s*,\s*/`).
    Comma,
}

impl SplitBy {
    /// Its code, as a cell holds it ([`SplitBy::from_code`]).
    pub fn code(self) -> f64 {
        match self {
            SplitBy::Letter => 0.0,
            SplitBy::Word => 1.0,
            SplitBy::Comma => 2.0,
        }
    }

    /// The way code `v` names; a letter's for any other.
    pub fn from_code(v: f64) -> SplitBy {
        if v == 1.0 {
            SplitBy::Word
        } else if v == 2.0 {
            SplitBy::Comma
        } else {
            SplitBy::Letter
        }
    }

    /// The way `text` (trimmed, lower-cased) names; a letter's for any
    /// other, as the current core reads an invalid one.
    pub fn of(text: Option<&str>) -> SplitBy {
        match text.map(|t| t.trim().to_lowercase()).as_deref() {
            Some("word") => SplitBy::Word,
            Some("comma") => SplitBy::Comma,
            _ => SplitBy::Letter,
        }
    }
}

/// White space as JavaScript's `\s` reads it.
fn js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// The pieces of `text` split as `by` says, as JavaScript splits a string:
/// a letter's each character (`[...text]`), the empty text no piece; a
/// word's and a comma's at each match of their pattern, the empty text
/// one empty piece, and a separator at an end leaves an empty piece there.
pub fn split(text: &str, by: SplitBy) -> Vec<String> {
    match by {
        SplitBy::Letter => text.chars().map(String::from).collect(),
        SplitBy::Word => {
            let mut out = Vec::new();
            let mut piece = String::new();
            let mut chars = text.chars().peekable();
            while let Some(c) = chars.next() {
                if js_space(c) {
                    while chars.peek().is_some_and(|&d| js_space(d)) {
                        chars.next();
                    }
                    out.push(std::mem::take(&mut piece));
                } else {
                    piece.push(c);
                }
            }
            out.push(piece);
            out
        }
        SplitBy::Comma => text
            .split(',')
            .map(|p| p.trim_matches(js_space).to_string())
            .collect(),
    }
}

/// How a `<substitute type="text">` finds its match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ReplaceOpts {
    /// Only where its case matches (`matchCase`); else regardless of case.
    pub match_case: bool,
    /// Only as a whole word (`matchWholeWord`, `\b` on each side).
    pub whole_word: bool,
    /// The replacement in the case of what it replaces (`preserveCase`).
    pub preserve_case: bool,
}

/// A word character as JavaScript's `\b` reads one: `[A-Za-z0-9_]`.
fn word_char(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Whether `a` and `b` are the same character, regardless of case unless
/// `match_case`.
fn same(a: char, b: char, match_case: bool) -> bool {
    a == b || (!match_case && a.to_lowercase().eq(b.to_lowercase()))
}

/// `text` with every match of `pattern` (literal text) replaced by
/// `replacement`, as `Substitute.js` replaces with a global regular
/// expression of the escaped match: regardless of case unless
/// `match_case`, a word boundary on each side for `whole_word`, and with
/// `preserve_case` the replacement in the case of what it replaces;
/// otherwise the replacement's `$&`, `` $` ``, `$'` and `$$` read as
/// JavaScript reads them.
pub fn replace(text: &str, pattern: &str, replacement: &str, opts: ReplaceOpts) -> String {
    let chars: Vec<char> = text.chars().collect();
    let pat: Vec<char> = pattern.chars().collect();
    let boundary = |i: usize| {
        let before = i.checked_sub(1).map(|k| chars[k]);
        word_char(before) != word_char(chars.get(i).copied())
    };
    let matches_at = |i: usize| {
        i + pat.len() <= chars.len()
            && (!opts.whole_word || boundary(i))
            && pat
                .iter()
                .zip(&chars[i..])
                .all(|(&p, &c)| same(p, c, opts.match_case))
            && (!opts.whole_word || boundary(i + pat.len()))
    };
    let mut out = String::new();
    let mut i = 0;
    while i <= chars.len() {
        if matches_at(i) {
            let found: String = chars[i..i + pat.len()].iter().collect();
            if opts.preserve_case {
                out.push_str(&preserved(&found, replacement));
            } else {
                let before: String = chars[..i].iter().collect();
                let after: String = chars[i + pat.len()..].iter().collect();
                out.push_str(&expanded(replacement, &found, &before, &after));
            }
            if pat.is_empty() {
                // An empty match moves on one character, as JavaScript's.
                if let Some(&c) = chars.get(i) {
                    out.push(c);
                }
                i += 1;
            } else {
                i += pat.len();
            }
        } else {
            if let Some(&c) = chars.get(i) {
                out.push(c);
            }
            i += 1;
        }
    }
    out
}

/// The replacement string's patterns for one match, as JavaScript's
/// `replace` reads them; `$` before anything else stays.
fn expanded(replacement: &str, found: &str, before: &str, after: &str) -> String {
    let mut out = String::new();
    let mut chars = replacement.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '$' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            Some('$') => out.push('$'),
            Some('&') => out.push_str(found),
            Some('`') => out.push_str(before),
            Some('\'') => out.push_str(after),
            _ => {
                out.push('$');
                continue;
            }
        }
        chars.next();
    }
    out
}

/// `replacement` in the case of `found`, as `Substitute.js`'s
/// `returnPreserveCaseReplacer`: all upper case, all lower case, or its
/// first character's case.
pub fn preserved(found: &str, replacement: &str) -> String {
    if found.to_uppercase() == found {
        return replacement.to_uppercase();
    }
    if found.to_lowercase() == found {
        return replacement.to_lowercase();
    }
    let mut rest = replacement.chars();
    let Some(first) = rest.next() else {
        return String::new();
    };
    let rest = rest.as_str();
    match found.chars().next() {
        Some(c) if c.is_ascii_lowercase() => format!("{}{rest}", first.to_lowercase()),
        Some(c) if c.is_ascii_uppercase() => format!("{}{rest}", first.to_uppercase()),
        _ => replacement.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_as_javascript() {
        assert_eq!(split("abc,def ghi", SplitBy::Letter).len(), 11);
        assert_eq!(split("abc,def ghi", SplitBy::Word), ["abc,def", "ghi"]);
        assert_eq!(split("abc,def ghi", SplitBy::Comma), ["abc", "def ghi"]);
        assert_eq!(split("a , b,", SplitBy::Comma), ["a", "b", ""]);
        assert_eq!(split(" a  b", SplitBy::Word), ["", "a", "b"]);
        assert_eq!(split("", SplitBy::Word), [""]);
        assert!(split("", SplitBy::Letter).is_empty());
    }

    #[test]
    fn replaces_as_substitute() {
        let o = |match_case, whole_word, preserve_case| ReplaceOpts {
            match_case,
            whole_word,
            preserve_case,
        };
        let text = "Big banana BerAtes brown bErry.";
        assert_eq!(
            replace(text, "Be", "cHe", o(false, false, false)),
            "Big banana cHerAtes brown cHerry."
        );
        assert_eq!(
            replace(text, "Be", "cHe", o(true, false, false)),
            "Big banana cHerAtes brown bErry."
        );
        assert_eq!(
            replace(text, "Be", "cHe", o(false, false, true)),
            "Big banana CHerAtes brown cHerry."
        );
        assert_eq!(
            replace("a cat concat", "cat", "dog", o(false, true, false)),
            "a dog concat"
        );
        assert_eq!(replace("ab", "", "-", o(false, false, false)), "-a-b-");
        assert_eq!(replace("ab", "a", "[$&]", o(false, false, false)), "[a]b");
    }
}
