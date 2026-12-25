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
    /// Into the characters a reader sees ([`graphemes`]): a text's
    /// `numCharacters` (#2988). No `splitBy` names it.
    Character,
    /// A text's `words` (#2988): what the white space separates, no
    /// empty word; the empty text none.
    TextWord,
    /// A text's `list` (#2988): what the commas outside balanced brackets
    /// separate, each trimmed ([`list_items`]); the empty text none.
    ListItem,
    /// A list of texts or booleans written as a whole (#4107): its items
    /// as [`SplitBy::ListItem`] reads them where a comma is written, else
    /// what the white space separates; the empty text none.
    ListEntry,
    /// The entries a list of texts held as one text is joined from
    /// ([`Sep::Entries`](super::texts::Sep::Entries)); the empty text none.
    Entry,
}

impl SplitBy {
    /// Its code, as a cell holds it ([`SplitBy::from_code`]).
    pub fn code(self) -> f64 {
        match self {
            SplitBy::Letter => 0.0,
            SplitBy::Word => 1.0,
            SplitBy::Comma => 2.0,
            SplitBy::Character => 3.0,
            SplitBy::TextWord => 4.0,
            SplitBy::ListItem => 5.0,
            SplitBy::ListEntry => 6.0,
            SplitBy::Entry => 7.0,
        }
    }

    /// The way code `v` names; a letter's for any other.
    pub fn from_code(v: f64) -> SplitBy {
        if v == 1.0 {
            SplitBy::Word
        } else if v == 2.0 {
            SplitBy::Comma
        } else if v == 3.0 {
            SplitBy::Character
        } else if v == 4.0 {
            SplitBy::TextWord
        } else if v == 5.0 {
            SplitBy::ListItem
        } else if v == 6.0 {
            SplitBy::ListEntry
        } else if v == 7.0 {
            SplitBy::Entry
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

/// Whether `c` joins the character before it: a combining mark, a
/// variation selector, an emoji's skin tone, a tag, or a zero-width
/// joiner.
fn extends(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A
        | 0x064B..=0x065F | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E
        | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x200C | 0x200D | 0x20D0..=0x20FF
        | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF
        | 0xE0020..=0xE007F | 0xE0100..=0xE01EF)
}

/// Whether `c` is a regional indicator, two of which make a flag.
fn regional(c: char) -> bool {
    (0x1F1E6..=0x1F1FF).contains(&(c as u32))
}

/// The characters a reader sees in `text`, in order: each a character
/// with the marks, selectors, skin tones and tags that follow it, a
/// zero-width joiner joining the next character too, and two regional
/// indicators one flag. A close approximation of Unicode's extended
/// grapheme clusters, without their tables.
pub fn graphemes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut join_next = false;
    let mut open_flag = false;
    for c in text.chars() {
        let attach = match out.last() {
            None => false,
            Some(_) if join_next || extends(c) => true,
            Some(_) if regional(c) && open_flag => true,
            _ => false,
        };
        if attach {
            out.last_mut().expect("a character before").push(c);
            open_flag = false;
        } else {
            out.push(c.to_string());
            open_flag = regional(c);
        }
        join_next = c == '\u{200d}';
    }
    out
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
        SplitBy::Character => graphemes(text),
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
        SplitBy::TextWord => text
            .split(js_space)
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect(),
        SplitBy::ListItem => list_items(text),
        SplitBy::ListEntry if text.contains(',') => list_items(text),
        SplitBy::ListEntry => split(text, SplitBy::TextWord),
        SplitBy::Entry => text
            .split('\u{1e}')
            .filter(|e| !e.is_empty())
            .map(str::to_string)
            .collect(),
    }
}

/// What `text` gives a list of texts it is joined into: a list's items,
/// each trimmed, or itself, one item.
pub(crate) fn joined_items(text: &str, list: bool) -> Vec<String> {
    match list {
        true => split(text, SplitBy::ListEntry)
            .iter()
            .map(|item| item.trim().to_string())
            .collect(),
        false => vec![text.trim().to_string()],
    }
}

/// The items of `text` as a text's `list` reads them (#2988, text.list):
/// split at each comma outside brackets (`( [ {` and `⟨`, any closer
/// closing any opener), each trimmed; when the brackets don't balance,
/// at every comma. The empty text has none; an empty item between two
/// commas is one.
pub fn list_items(text: &str) -> Vec<String> {
    if text.trim_matches(js_space).is_empty() {
        return Vec::new();
    }
    let opens = |c: char| matches!(c, '(' | '[' | '{' | '⟨');
    let closes = |c: char| matches!(c, ')' | ']' | '}' | '⟩');
    let mut depth: i64 = 0;
    let mut balanced = true;
    for c in text.chars() {
        if opens(c) {
            depth += 1;
        } else if closes(c) {
            depth -= 1;
            if depth < 0 {
                balanced = false;
            }
        }
    }
    balanced &= depth == 0;
    let mut out = Vec::new();
    let mut piece = String::new();
    let mut depth = 0;
    for c in text.chars() {
        if balanced && opens(c) {
            depth += 1;
        } else if balanced && closes(c) {
            depth -= 1;
        }
        if c == ',' && depth == 0 {
            out.push(piece.trim_matches(js_space).to_string());
            piece.clear();
        } else {
            piece.push(c);
        }
    }
    out.push(piece.trim_matches(js_space).to_string());
    out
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

/// A size as a number and its unit, `px`, `%` or `em`: a bare number is
/// pixels, and `in`, `cm`, `mm` and `pt` are converted to pixels at CSS's
/// ratios. None for one that can't be read or is negative.
pub fn read_size(text: &str) -> Option<(f64, &'static str)> {
    let text = text.trim();
    let b = text.as_bytes();
    // A number, in scientific notation too (`1e2px`), as in CSS.
    let mut end = usize::from(matches!(b.first(), Some(b'-' | b'+')));
    while end < b.len() && (b[end].is_ascii_digit() || b[end] == b'.') {
        end += 1;
    }
    if end < b.len() && matches!(b[end], b'e' | b'E') {
        let mut k = end + 1;
        if k < b.len() && matches!(b[k], b'-' | b'+') {
            k += 1;
        }
        if k < b.len() && b[k].is_ascii_digit() {
            while k < b.len() && b[k].is_ascii_digit() {
                k += 1;
            }
            end = k;
        }
    }
    let v: f64 = text[..end].parse().ok()?;
    if !v.is_finite() || v < 0.0 {
        return None;
    }
    let px = |k: f64| Some((v * k, "px"));
    // A unit in any case, spelled short or out, after a space or not.
    match text[end..].trim().to_ascii_lowercase().as_str() {
        "" | "px" | "pixel" | "pixels" => px(1.0),
        "%" => Some((v, "%")),
        "em" => Some((v, "em")),
        "in" | "inch" | "inches" => px(96.0),
        "cm" | "centimeter" | "centimeters" => px(96.0 / 2.54),
        "mm" | "millimeter" | "millimeters" => px(96.0 / 25.4),
        "pt" => px(96.0 / 72.0),
        _ => None,
    }
}

/// A size's number as text, rounded past what a conversion's floating
/// point leaves (`2.54cm` is `96`).
pub fn size_number_text(v: f64) -> String {
    let r = (v * 1e9).round() / 1e9;
    format!("{r}")
}

/// Size text `text` in its normal form (`192px` for `2in`, `100%` for
/// `150%`), as a size written with a reference is read where the document
/// runs (textInput.size, VALUES-1.1): `None` for one that can't be read,
/// or a percentage where `percent` is false, a share of nothing.
pub fn normal_size(text: &str, percent: bool) -> Option<String> {
    let (v, unit) = read_size(text)?;
    if unit == "%" {
        if !percent {
            return None;
        }
        if v > 100.0 {
            return Some("100%".into());
        }
    }
    Some(format!("{}{unit}", size_number_text(v)))
}

/// `latex` as math in a label's text, between `\(` and `\)`: nothing where
/// it is empty (an empty `<m>`, INHERITANCE-1.9).
pub(crate) fn delimited_latex(latex: &str) -> String {
    match latex.trim() {
        "" => String::new(),
        latex => format!("\\({latex}\\)"),
    }
}

/// A name made a label (`labelIsName`, INHERITANCE-1.9): split into words
/// as camel case is, a word starting before a capital that follows a
/// lowercase letter or a digit and before the last capital of a run of
/// capitals that a lowercase letter follows; `_` and `-` separate words and
/// are not shown; letter case is kept (`AnInput` is `An Input`, `ABCdef`
/// `AB Cdef`, `x2Go` `x2 Go`, #3621). A name the author did not give (one
/// starting `_`) is none.
pub fn name_as_label(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() || name.starts_with('_') {
        return String::new();
    }
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' || c == '-' {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            continue;
        }
        if c.is_ascii_uppercase() && i > 0 && !out.is_empty() && !out.ends_with(' ') {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if prev.is_ascii_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_ascii_uppercase() && next_lower)
            {
                out.push(' ');
            }
        }
        out.push(c);
    }
    out.trim_end().to_string()
}

/// Whether a label holds LaTeX: `\(`, then `\)` on the same line.
pub fn label_has_latex(text: &str) -> bool {
    text.split('\n').any(|line| {
        line.find("\\(")
            .is_some_and(|open| line[open + 2..].contains("\\)"))
    })
}

/// The byte ranges of the words of `text`, split at whitespace.
pub(crate) fn word_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, ch) in text.char_indices() {
        match (ch.is_whitespace(), start) {
            (true, Some(s)) => {
                out.push(s..i);
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push(s..text.len());
    }
    out
}

/// The number the words spell: one numeral (`2`, `-1`, `0.5`, `1,000`) or
/// English number words (`one thousand`, `twenty-one`); none for anything
/// else.
pub(crate) fn number_of(words: &[&str]) -> Option<f64> {
    if let [word] = words
        && word.contains(|c: char| c.is_ascii_digit())
    {
        let read = |s: &str| s.replace(',', "").parse::<f64>().ok();
        return match word.split_once('/') {
            Some((a, b)) => Some(read(a)? / read(b)?),
            None => read(word),
        };
    }
    let (mut total, mut current) = (0.0, 0.0);
    for word in words.iter().flat_map(|w| w.split('-')) {
        let word = word.to_lowercase();
        if word == "and" {
            continue;
        }
        let units = [
            "zero",
            "one",
            "two",
            "three",
            "four",
            "five",
            "six",
            "seven",
            "eight",
            "nine",
            "ten",
            "eleven",
            "twelve",
            "thirteen",
            "fourteen",
            "fifteen",
            "sixteen",
            "seventeen",
            "eighteen",
            "nineteen",
        ];
        let tens = [
            "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
        ];
        let scales = [
            ("thousand", 1e3),
            ("million", 1e6),
            ("billion", 1e9),
            ("trillion", 1e12),
        ];
        if let Some(k) = units.iter().position(|&u| u == word) {
            current += k as f64;
        } else if let Some(k) = tens.iter().position(|&t| t == word) {
            current += 10.0 * (k as f64 + 2.0);
        } else if word == "hundred" {
            current = current.max(1.0) * 100.0;
        } else if let Some(&(_, scale)) = scales.iter().find(|(s, _)| *s == word) {
            total += current.max(1.0) * scale;
            current = 0.0;
        } else {
            return None;
        }
    }
    Some(total + current)
}

/// The noun the word at `word` of `text` is: the word without the
/// punctuation around it (`mouse.`), or as it is when it is nothing else.
pub(crate) fn noun_in(text: &str, word: &std::ops::Range<usize>) -> std::ops::Range<usize> {
    let around = |c: char| !c.is_alphanumeric();
    let (whole, end) = (&text[word.clone()], word.end);
    let from_start = whole.trim_start_matches(around);
    if from_start.is_empty() {
        return word.clone();
    }
    let start = end - from_start.len();
    start..start + from_start.trim_end_matches(around).len()
}

/// `text` with its last word, a noun, made `plural` where the number says
/// so: `given`, else the one the words before it spell; as it is where they
/// spell none.
pub(crate) fn noun_by_number(text: &str, plural: &str, given: Option<f64>) -> String {
    let words = word_ranges(text);
    let Some((noun, before)) = words.split_last() else {
        return text.to_string();
    };
    let noun = noun_in(text, noun);
    let before: Vec<&str> = before.iter().map(|r| &text[r.clone()]).collect();
    let spelled = || (!before.is_empty()).then(|| number_of(&before)).flatten();
    match given.or_else(spelled) {
        Some(n) if n != 1.0 => format!("{}{plural}{}", &text[..noun.start], &text[noun.end..]),
        _ => text.to_string(),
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
    fn characters_are_what_a_reader_sees() {
        assert_eq!(graphemes("👍🏽a"), ["👍🏽", "a"]);
        assert_eq!(graphemes("e\u{301}!"), ["e\u{301}", "!"]);
        assert_eq!(
            graphemes("👨\u{200d}👩\u{200d}👧x"),
            ["👨\u{200d}👩\u{200d}👧", "x"]
        );
        assert_eq!(graphemes("🇫🇷🇩🇪"), ["🇫🇷", "🇩🇪"]);
        assert_eq!(graphemes("Hello there").len(), 11);
        assert!(graphemes("").is_empty());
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

/// `text` with the decimal number it begins with (`-?\d+(\.\d+)?`)
/// grouped in threes by commas, every digit kept, the rest as written, as
/// the current core's `<intComma>` (`IntComma.js`, `formatDecimalString`
/// in English): `1234567.50 m` is `1,234,567.50 m`; text that begins with
/// no number is itself.
pub(crate) fn group_leading_number(text: &str) -> String {
    let bytes = text.as_bytes();
    let sign = usize::from(bytes.first() == Some(&b'-'));
    // The fraction digits after a point are kept as written, so only the
    // integer digits are read.
    let whole = bytes[sign..]
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if whole == 0 {
        return text.to_string();
    }
    let integer = &text[sign..sign + whole];
    let mut grouped = String::with_capacity(text.len() + whole / 3);
    grouped.push_str(&text[..sign]);
    for (i, d) in integer.char_indices() {
        if i > 0 && (whole - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(d);
    }
    grouped.push_str(&text[sign + whole..]);
    grouped
}

#[cfg(test)]
mod group_tests {
    use super::group_leading_number as g;

    /// As the current core's `<intComma>` in English: the number a text
    /// begins with grouped, every digit and the rest kept.
    #[test]
    fn the_leading_number_is_grouped() {
        assert_eq!(g("1234567"), "1,234,567");
        assert_eq!(g("-1234567.25"), "-1,234,567.25");
        assert_eq!(g("1000.50"), "1,000.50");
        assert_eq!(g("1234567 89"), "1,234,567 89");
        assert_eq!(g("123"), "123");
        assert_eq!(g("007"), "007");
        assert_eq!(g("not a number"), "not a number");
        assert_eq!(g("-"), "-");
        assert_eq!(g("＿"), "＿");
        assert_eq!(g(""), "");
    }
}
