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
    /// Only as a whole word (`matchWholeWord`).
    pub whole_word: bool,
    /// The replacement in the case of what it replaces (`preserveCase`).
    pub preserve_case: bool,
}

/// A character of a word (substitute.whole-word): a letter of any script,
/// with an accent of its own or one written after it, a digit or `_`
/// (#5371).
fn word_char(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == '_' || matches!(c, '\u{300}'..='\u{36f}'))
}

/// Whether `a` and `b` are the same character, regardless of case unless
/// `match_case`.
fn same(a: char, b: char, match_case: bool) -> bool {
    a == b || (!match_case && a.to_lowercase().eq(b.to_lowercase()))
}

/// `text` with every match of `pattern` (literal text) replaced by
/// `replacement`, as `Substitute.js` replaces with a global regular
/// expression of the escaped match: regardless of case unless
/// `match_case`, the edge of a word on each side for `whole_word`, and with
/// `preserve_case` the replacement in the case of what it replaces. A `$`
/// in the replacement is itself (substitute.text, #5370).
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
            if opts.preserve_case {
                let found: String = chars[i..i + pat.len()].iter().collect();
                out.push_str(&preserved(&found, replacement));
            } else {
                out.push_str(replacement);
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

/// Whether `text` holds a match of `pattern`, as JavaScript's `search`
/// finds one with the regular expression [`replace`] uses: regardless of
/// case unless `match_case`, at a word boundary on each side for
/// `whole_word`.
pub fn finds(text: &str, pattern: &str, match_case: bool, whole_word: bool) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let pat: Vec<char> = pattern.chars().collect();
    let boundary = |i: usize| {
        let before = i.checked_sub(1).map(|k| chars[k]);
        word_char(before) != word_char(chars.get(i).copied())
    };
    (0..=chars.len()).any(|i| {
        i + pat.len() <= chars.len()
            && (!whole_word || boundary(i))
            && pat
                .iter()
                .zip(&chars[i..])
                .all(|(&p, &c)| same(p, c, match_case))
            && (!whole_word || boundary(i + pat.len()))
    })
}

/// The text a `<substitute type="text">` of `original` is given back when
/// a reader asks for `desired` (substitute.change, #5360), as
/// `Substitute.js`'s inverse: `desired` with every replacement made
/// `pattern` again. None where a replacement in `original` could not be
/// told from one it made, or `desired` holds a match it would replace.
/// With `match_case` and `preserve_case`, the replacement looked for is
/// the one made of `pattern` as written.
pub fn unreplace(
    original: &str,
    desired: &str,
    pattern: &str,
    replacement: &str,
    opts: ReplaceOpts,
) -> Option<String> {
    let made = if opts.match_case && opts.preserve_case {
        preserved(pattern, replacement)
    } else {
        replacement.to_string()
    };
    let (case, word) = (opts.match_case, opts.whole_word);
    if finds(original, &made, case, word) || finds(desired, pattern, case, word) {
        return None;
    }
    let back = ReplaceOpts {
        preserve_case: false,
        ..opts
    };
    Some(replace(desired, &made, pattern, back))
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
        // A `$` is itself, there and back (#5370).
        assert_eq!(replace("ab", "a", "[$&]", o(false, false, false)), "[$&]b");
        let dollars = o(false, false, false);
        assert_eq!(
            unreplace("axb", "a$$b", "x", "$$", dollars).as_deref(),
            Some("axb")
        );
        assert_eq!(
            unreplace("a$$b", "axb", "$$", "x", dollars).as_deref(),
            Some("a$$b")
        );
        // An accented letter is a letter (#5371).
        for cafe in ["café", "cafe\u{301}"] {
            let (word, text) = (o(false, true, false), format!("{cafe} caf cafe"));
            assert_eq!(replace(&text, "caf", "Z", word), format!("{cafe} Z cafe"));
            assert_eq!(replace(&text, "cafe", "Z", word), format!("{cafe} caf Z"));
        }
    }
}

/// English's samples for [`group_leading_number`].
pub(crate) const ENGLISH_NUMBERS: &str = "1,111,111.1\n-1,111,111.1";

/// `text` with the decimal number it begins with (`-?\d+(\.\d+)?`)
/// grouped as `samples` is, every digit kept, the rest as written, as the
/// current core's `<intComma>` (`IntComma.js`, `formatDecimalString`):
/// `1234567.50 m` is `1,234,567.50 m`; text that begins with no number is
/// itself. `samples` is a number of ones as the document's language writes
/// it, two separators in its whole part at least and one digit after its
/// point, and on a second line the same number negative: what stands
/// before its digits, between its groups and at its point, and how long
/// its last group and the others are, is read off it. One that is not
/// that leaves the text as written.
pub(crate) fn group_leading_number(text: &str, samples: &str) -> String {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let sample = (samples.split('\n')).nth(usize::from(unsigned.len() < text.len()));
    let (whole, rest) = unsigned.split_at(digits(unsigned));
    let pattern = sample.and_then(|sample| {
        let (start, end) = (sample.find('1')?, sample.rfind('1')?);
        let number = &sample[start..end];
        let whole = &number[..number.rfind('1')? + 1];
        let last = whole.len() - whole.trim_end_matches('1').len();
        let before = &whole[..whole.len() - last];
        let between = &before[before.rfind('1')? + 1..];
        let before = before.strip_suffix(between)?;
        let others = before.len() - before.trim_end_matches('1').len();
        Some((
            &sample[..start],
            between,
            &number[whole.len()..],
            last,
            others,
        ))
    });
    let Some((prefix, between, point, last, others)) = pattern.filter(|_| !whole.is_empty()) else {
        return text.to_string();
    };
    let mut grouped = String::with_capacity(text.len() + whole.len());
    grouped.push_str(prefix);
    for (i, d) in whole.char_indices() {
        let left = whole.len() - i;
        if i > 0 && left >= last && (left - last) % others == 0 {
            grouped.push_str(between);
        }
        grouped.push(d);
    }
    match rest.strip_prefix('.').filter(|r| digits(r) > 0) {
        Some(fraction) => {
            grouped.push_str(point);
            grouped.push_str(fraction);
        }
        None => grouped.push_str(rest),
    }
    grouped
}

/// Which of `texts` an item of `text`, split at its commas, names, letter
/// case and the spaces around each ignored, by index: the choices a text
/// names in a choice input of several (choiceInput.bind).
pub(crate) fn items_named(text: &str, texts: &[&str]) -> Vec<usize> {
    let plain = |s: &str| s.trim().to_lowercase();
    let items: Vec<String> = text.split(',').map(plain).collect();
    (texts.iter().enumerate())
        .filter(|(_, t)| {
            let t = plain(t);
            !t.is_empty() && items.contains(&t)
        })
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod group_tests {
    use super::{ENGLISH_NUMBERS, group_leading_number};

    fn g(text: &str) -> String {
        group_leading_number(text, ENGLISH_NUMBERS)
    }

    /// As other languages write it, from a sample of each: Spanish, Hindi,
    /// Swedish, whose minus is not `-`, and Arabic, with a mark before it.
    #[test]
    fn a_language_writes_its_own_separators() {
        let es = "1.111.111,1\n-1.111.111,1";
        assert_eq!(group_leading_number("25236501.35 m", es), "25.236.501,35 m");
        assert_eq!(group_leading_number("-1000.", es), "-1.000.");
        let hi = "11,11,111.1\n-11,11,111.1";
        assert_eq!(group_leading_number("25236501.35", hi), "2,52,36,501.35");
        assert_eq!(group_leading_number("100", hi), "100");
        let sv = "1\u{a0}111\u{a0}111,1\n\u{2212}1\u{a0}111\u{a0}111,1";
        assert_eq!(
            group_leading_number("-1234.50", sv),
            "\u{2212}1\u{a0}234,50"
        );
        let ar = "1,111,111.1\n\u{200e}-1,111,111.1";
        assert_eq!(group_leading_number("-1234", ar), "\u{200e}-1,234");
        // No sample at all: as written.
        assert_eq!(group_leading_number("-1234.5", "x"), "-1234.5");
    }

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
