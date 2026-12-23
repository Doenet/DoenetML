//! What a student types into a `<mathInput>` as LaTeX (MathQuill's), made
//! ready for the LaTeX parser as the current core makes it (#3359,
//! `calculateMathExpressionFromLatex` in the JavaScript core's
//! `MathInput.js`, its helpers in `utils/math.ts`):
//!
//! 1. the input's `removeStrings` taken out ([`remove_strings`]);
//! 2. Unicode symbols and spellings normalized ([`normalize`],
//!    `normalizeLatexString`);
//! 3. words kept whole by wrapping them in `\operatorname{..}`
//!    ([`wrap_words`], `wrapWordIncludingNumberWithVar` and
//!    `wrapWordWithVar`): with `splitSymbols` (the default) only a word
//!    holding a digit (`x2` one symbol, `xy` two), without it every word of
//!    two or more letters and digits.
//!
//! Each is a port, kept close to the original so the two cores read the
//! same LaTeX the same way.

/// `latex` with each of `strings` taken out. `$` and `%` go in their
/// escaped form too (`\$`, what the renderer writes) (`removeStrings`).
pub(crate) fn remove_strings(latex: &str, strings: &[String]) -> String {
    let mut latex = latex.to_string();
    for s in strings.iter().filter(|s| !s.is_empty()) {
        if s == "$" || s == "%" {
            latex = latex.replace(&format!("\\{s}"), "");
        }
        latex = latex.replace(s.as_str(), "");
    }
    latex
}

/// Unicode letters and operators as LaTeX, and the current core's other
/// spellings (`normalizeLatexString`).
const SUBSTITUTIONS: &[(&str, &str)] = &[
    ("\u{03B1}", "\\alpha "),
    ("\u{03B2}", "\\beta "),
    ("\u{03D0}", "\\beta "),
    ("\u{0393}", "\\Gamma "),
    ("\u{03B3}", "\\gamma "),
    ("\u{0394}", "\\Delta "),
    ("\u{03B4}", "\\delta "),
    ("\u{03B5}", "\\epsilon "),
    ("\u{03F5}", "\\epsilon "),
    ("\u{03B6}", "\\zeta "),
    ("\u{03B7}", "\\eta "),
    ("\u{0398}", "\\Theta "),
    ("\u{03F4}", "\\Theta "),
    ("\u{03B8}", "\\theta "),
    ("\u{1DBF}", "\\theta "),
    ("\u{03D1}", "\\theta "),
    ("\u{03B9}", "\\iota "),
    ("\u{03BA}", "\\kappa "),
    ("\u{039B}", "\\Lambda "),
    ("\u{03BB}", "\\lambda "),
    ("\u{03BC}", "\\mu "),
    ("\u{00B5}", "\\mu "),
    ("\u{03BD}", "\\nu "),
    ("\u{039E}", "\\Xi "),
    ("\u{03BE}", "\\xi "),
    ("\u{03A0}", "\\Pi "),
    ("\u{03C0}", "\\pi "),
    ("\u{03D6}", "\\pi "),
    ("\u{03C1}", "\\rho "),
    ("\u{03F1}", "\\rho "),
    ("\u{03A3}", "\\Sigma "),
    ("\u{03C3}", "\\sigma "),
    ("\u{03C2}", "\\sigma "),
    ("\u{03C4}", "\\tau "),
    ("\u{03A5}", "\\Upsilon "),
    ("\u{03C5}", "\\upsilon "),
    ("\u{03A6}", "\\Phi "),
    ("\u{03C6}", "\\phi "),
    ("\u{03D5}", "\\phi "),
    ("\u{03A8}", "\\Psi "),
    ("\u{03C8}", "\\psi "),
    ("\u{03A9}", "\\Omega "),
    ("\u{03C9}", "\\omega "),
    ("\u{2212}", "-"),
    ("\u{22C5}", " \\cdot "),
    ("\u{00B7}", " \\cdot "),
    ("\u{00D7}", " \\times "),
    ("\u{222A}", " \\cup "),
    ("\u{2229}", " \\cap "),
    ("\u{221E}", " \\infty "),
    ("\u{2205}", " \\emptyset "),
    ("\u{2032}", "'"),
    ("\u{2061}", " "),
    ("\u{2062}", " "),
    // `\text{..}` reads as a name (`\\text(?=\{)`).
    ("\\text{", "\\operatorname{"),
];

/// `latex` normalized as the current core's `normalizeLatexString`: the
/// [`SUBSTITUTIONS`]; a leading or trailing `\ldots` (or `...`) made an
/// entry of a list; the words `or` and `and` as `\lor` and `\land`, and,
/// with `union_from_u`, `U` as `\cup`; and a script of a script of the
/// same kind written once (`x^{^{2}}` is `x^{2}`).
pub(crate) fn normalize(latex: &str, union_from_u: bool) -> String {
    let mut s = latex.to_string();
    for (from, to) in SUBSTITUTIONS {
        s = s.replace(from, to);
    }
    s = ldots_at_start(&s);
    s = ldots_at_end(&s);
    s = replace_word(&s, "or", "\\lor");
    s = replace_word(&s, "and", "\\land");
    if union_from_u {
        s = replace_word(&s, "U", "\\cup");
    }
    s = remove_repeated_scripts(&s, '^');
    remove_repeated_scripts(&s, '_')
}

/// `s` past any number of `\ ` (an escaped space).
fn skip_spaces(s: &str) -> &str {
    let mut s = s;
    while let Some(rest) = s.strip_prefix("\\ ") {
        s = rest;
    }
    s
}

/// `s` before any number of trailing `\ `.
fn skip_spaces_back(s: &str) -> &str {
    let mut s = s;
    while let Some(rest) = s.strip_suffix("\\ ") {
        s = rest;
    }
    s
}

/// `s` past `\ldots`, or `.` `.` `.` with escaped spaces between, if it
/// starts with one.
fn after_ldots(s: &str) -> Option<&str> {
    if let Some(rest) = s.strip_prefix("\\ldots") {
        return Some(rest);
    }
    let mut rest = s.strip_prefix('.')?;
    for _ in 0..2 {
        rest = skip_spaces(rest).strip_prefix('.')?;
    }
    Some(rest)
}

/// `s` before a trailing `\ldots`, or `.` `.` `.` with escaped spaces
/// between, if it ends with one.
fn before_ldots(s: &str) -> Option<&str> {
    if let Some(rest) = s.strip_suffix("\\ldots") {
        return Some(rest);
    }
    let mut rest = s.strip_suffix('.')?;
    for _ in 0..2 {
        rest = skip_spaces_back(rest).strip_suffix('.')?;
    }
    Some(rest)
}

/// A list that starts with dots: `\ldots` then a comma, unless one follows.
fn ldots_at_start(s: &str) -> String {
    match after_ldots(skip_spaces(s)) {
        Some(rest) => {
            let rest = skip_spaces(rest);
            if rest.starts_with(',') {
                format!("\\ldots{rest}")
            } else {
                format!("\\ldots,{rest}")
            }
        }
        None => s.to_string(),
    }
}

/// A list that ends with dots: a comma, unless one precedes, then
/// `\ldots`.
fn ldots_at_end(s: &str) -> String {
    match before_ldots(skip_spaces_back(s)) {
        Some(before) => {
            let before = skip_spaces_back(before);
            if before.ends_with(',') {
                format!("{before}\\ldots")
            } else {
                format!("{before},\\ldots")
            }
        }
        None => s.to_string(),
    }
}

/// A character a JavaScript `\b` counts as part of a word.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `s` with `word` replaced by `with` wherever it stands alone: no word
/// character just before or after it (`(\b|\\ )word(\b|\\ )`).
fn replace_word(s: &str, word: &str, with: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    let mut prev: Option<char> = None;
    while let Some(at) = rest.find(word) {
        let before = rest[..at].chars().next_back().or(prev);
        let after = rest[at + word.len()..].chars().next();
        out.push_str(&rest[..at]);
        if !before.is_some_and(is_word) && !after.is_some_and(is_word) {
            out.push_str(with);
        } else {
            out.push_str(word);
        }
        prev = word.chars().next_back();
        rest = &rest[at + word.len()..];
    }
    out.push_str(rest);
    out
}

/// The index of the `}` closing the `{` at `open`.
fn matching_brace(s: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, &b) in s.iter().enumerate().skip(open) {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// `x^{^{2}}` as `x^{2}`, with `^` the script `c`, whitespace allowed
/// between the parts (`removeRepeatedSuperSubScripts`).
fn remove_repeated_scripts(latex: &str, c: char) -> String {
    let script = c as u8;
    let mut s = latex.as_bytes().to_vec();
    let ws = |b: u8| b.is_ascii_whitespace();
    let mut changed = true;
    while changed {
        changed = false;
        let mut i = 0;
        while i < s.len() {
            if s[i] != script {
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < s.len() && ws(s[j]) {
                j += 1;
            }
            if s.get(j) != Some(&b'{') {
                i += 1;
                continue;
            }
            let Some(outer_close) = matching_brace(&s, j) else {
                i += 1;
                continue;
            };
            let mut k = j + 1;
            while k < outer_close && ws(s[k]) {
                k += 1;
            }
            if s[k] != script {
                i = outer_close + 1;
                continue;
            }
            let mut l = k + 1;
            while l < outer_close && ws(s[l]) {
                l += 1;
            }
            if s[l] != b'{' {
                i = outer_close + 1;
                continue;
            }
            let inner_close = match matching_brace(&s, l) {
                Some(close) if close <= outer_close => close,
                _ => {
                    i = outer_close + 1;
                    continue;
                }
            };
            let mut trailing = inner_close + 1;
            while trailing < outer_close && ws(s[trailing]) {
                trailing += 1;
            }
            if trailing != outer_close {
                i = outer_close + 1;
                continue;
            }
            let inner = s[l + 1..inner_close].to_vec();
            let mut next = s[..i].to_vec();
            next.push(script);
            next.push(b'{');
            next.extend_from_slice(&inner);
            next.push(b'}');
            next.extend_from_slice(&s[outer_close + 1..]);
            s = next;
            changed = true;
            i += 1 + inner.len() + 2;
        }
    }
    // Only ASCII bytes were moved, around whole UTF-8 sequences.
    String::from_utf8(s).unwrap_or_else(|_| latex.to_string())
}

/// `latex` with its words kept whole, each wrapped in `\operatorname{..}`,
/// except inside one already: with `split`, only a word holding a digit
/// (`x2`); without, every word of two or more letters and digits. A
/// command's name (`\frac`) is no word. With `scientific`, the exponent of
/// a number in scientific notation (`E5` in `1E5`) is no word either.
pub(crate) fn wrap_words(latex: &str, split: bool, scientific: bool) -> String {
    let mut out = String::with_capacity(latex.len());
    let mut rest = latex;
    while let Some((start, end)) = operatorname(rest) {
        out.push_str(&wrap_words_in(&rest[..start], split, scientific));
        out.push_str(&rest[start..end]);
        rest = &rest[end..];
    }
    out.push_str(&wrap_words_in(rest, split, scientific));
    out
}

/// Where the first `\operatorname{..}` (no braces inside) is in `s`.
fn operatorname(s: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(at) = s[from..].find("\\operatorname") {
        let start = from + at;
        let after = s[start + "\\operatorname".len()..].trim_start();
        let open = s.len() - after.len();
        if after.starts_with('{')
            && let Some(close) = s[open + 1..].find(['{', '}'])
            && s.as_bytes()[open + 1 + close] == b'}'
        {
            return Some((start, open + close + 2));
        }
        from = start + 1;
    }
    None
}

/// [`wrap_words`] where no `\operatorname` is.
fn wrap_words_in(s: &str, split: bool, scientific: bool) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 16);
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_alphanumeric() {
            let c = s[i..].chars().next().unwrap_or('\0');
            out.push(c);
            i += c.len_utf8().max(1);
            continue;
        }
        // A run of letters and digits; its word starts at its first letter.
        let run_start = i;
        let mut run_end = i;
        while run_end < b.len() && b[run_end].is_ascii_alphanumeric() {
            run_end += 1;
        }
        let first_letter = (run_start..run_end).find(|&k| b[k].is_ascii_alphabetic());
        let Some(word_start) = first_letter else {
            out.push_str(&s[run_start..run_end]);
            i = run_end;
            continue;
        };
        let word = &s[word_start..run_end];
        let command = word_start == run_start && run_start > 0 && b[run_start - 1] == b'\\';
        // With `split`, a word right after `^` or `_`, spaces between
        // allowed, is a script's first letter and what follows it (`x^a2`
        // is `x^a 2`), as the current core leaves it.
        let script = split
            && word_start == run_start
            && s[..run_start]
                .trim_end_matches(char::is_whitespace)
                .ends_with(['^', '_']);
        let exponent = scientific
            && word_start > run_start
            && word.starts_with('E')
            && word.len() > 1
            && word[1..].bytes().all(|d| d.is_ascii_digit());
        let wraps = if split {
            word.bytes().any(|d| d.is_ascii_digit())
        } else {
            word.len() >= 2
        };
        out.push_str(&s[run_start..word_start]);
        if wraps && !command && !exponent && !script {
            out.push_str("\\operatorname{");
            out.push_str(word);
            out.push('}');
        } else {
            out.push_str(word);
        }
        i = run_end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_wrapped_as_the_current_core_wraps_them() {
        assert_eq!(wrap_words("xy+x2", true, false), "xy+\\operatorname{x2}");
        assert_eq!(
            wrap_words("xy+x2", false, false),
            "\\operatorname{xy}+\\operatorname{x2}"
        );
        assert_eq!(
            wrap_words("\\frac{ab}{2}", false, false),
            "\\frac{\\operatorname{ab}}{2}"
        );
        assert_eq!(
            wrap_words("\\operatorname{ab}c", false, false),
            "\\operatorname{ab}c"
        );
        assert_eq!(wrap_words("3x2", true, false), "3\\operatorname{x2}");
        assert_eq!(wrap_words("1E5", true, true), "1E5");
        assert_eq!(wrap_words("1E5", true, false), "1\\operatorname{E5}");
    }

    /// What the current core's `wrapWordIncludingNumberWithVar` (split)
    /// and `wrapWordWithVar` make of each, run on it (`utils/math.ts`,
    /// 2026-12-23): a word with a digit after its first letter is one
    /// symbol (`x2x`, CORE-REQUESTS row 65), except a script's (`x^a2`).
    #[test]
    fn words_wrap_as_the_current_core_wraps_them_case_by_case() {
        for (latex, split, unsplit) in [
            (
                r"\frac{x2x^{2}}{3}",
                r"\frac{\operatorname{x2x}^{2}}{3}",
                r"\frac{\operatorname{x2x}^{2}}{3}",
            ),
            ("2x2x", r"2\operatorname{x2x}", r"2\operatorname{x2x}"),
            ("x^a2", "x^a2", r"x^\operatorname{a2}"),
            ("x^ a2", "x^ a2", r"x^ \operatorname{a2}"),
            ("x_a1", "x_a1", r"x_\operatorname{a1}"),
            ("x_{a1}", r"x_{\operatorname{a1}}", r"x_{\operatorname{a1}}"),
            ("x^{a2}", r"x^{\operatorname{a2}}", r"x^{\operatorname{a2}}"),
            ("x^2a2", r"x^2\operatorname{a2}", r"x^2\operatorname{a2}"),
            (r"\alpha2", r"\alpha2", r"\alpha2"),
            (
                r"\operatorname{ab}c2",
                r"\operatorname{ab}\operatorname{c2}",
                r"\operatorname{ab}\operatorname{c2}",
            ),
            (
                "a2^{b3}",
                r"\operatorname{a2}^{\operatorname{b3}}",
                r"\operatorname{a2}^{\operatorname{b3}}",
            ),
            (
                "x2_y3",
                r"\operatorname{x2}_y3",
                r"\operatorname{x2}_\operatorname{y3}",
            ),
            (r"\ a2", r"\ \operatorname{a2}", r"\ \operatorname{a2}"),
            ("(a2)", r"(\operatorname{a2})", r"(\operatorname{a2})"),
        ] {
            assert_eq!(wrap_words(latex, true, false), split, "{latex}");
            assert_eq!(wrap_words(latex, false, false), unsplit, "{latex}");
            // Wrapping what is wrapped changes nothing: an input's LaTeX,
            // wrapped as it is read, is parsed by a parse that wraps too.
            assert_eq!(wrap_words(split, true, false), split, "{split}");
            assert_eq!(wrap_words(unsplit, false, false), unsplit, "{unsplit}");
        }
    }

    #[test]
    fn latex_is_normalized_as_the_current_core_normalizes_it() {
        assert_eq!(normalize("\u{03B1}+1", false), "\\alpha +1");
        assert_eq!(normalize("x\\ or\\ y", false), "x\\ \\lor\\ y");
        assert_eq!(normalize("A U B", true), "A \\cup B");
        assert_eq!(normalize("A U B", false), "A U B");
        assert_eq!(normalize("color", false), "color");
        assert_eq!(normalize("1,2,\\ldots", false), "1,2,\\ldots");
        assert_eq!(normalize("1,2...", false), "1,2,\\ldots");
        assert_eq!(normalize("\\ldots 3", false), "\\ldots, 3");
        assert_eq!(normalize("x^{^{2}}", false), "x^{2}");
        assert_eq!(normalize("\\text{ab}", false), "\\operatorname{ab}");
    }

    #[test]
    fn strings_are_removed_with_their_escapes() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(remove_strings("\\$5", &s(&["$"])), "5");
        assert_eq!(remove_strings("5 m", &s(&["m"])), "5 ");
    }
}
