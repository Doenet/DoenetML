//! Where a type's math is one value (LISTS-1.7): its content, or an
//! attribute, read as one math, in which a comma outside brackets is
//! `doenet-e0098` at load, decided from the text written (TYPES-2.1). Several
//! values are a `<list>`, one object's coordinates go in brackets, and a
//! number holds one number. A list's own `<math>` children are the list's
//! check (ADR 0041); text (`<text>`, `<m>`) keeps its commas.

use super::ComponentType;

/// What a comma in a type's one math suggests, as the current core's
/// `list-math-child-with-commas` says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommaFix {
    /// A `<math>` or a `<function>`: several values are a `<list>`.
    List,
    /// A `<number>` or an `<integer>`: a `<list>` in its place, or the
    /// number without a thousands separator.
    Number,
    /// A point, a vector, an interval, a matrix or a coords, and their
    /// coordinates: one value
    /// in brackets.
    Brackets,
    /// A `<mathInput>`: an input that takes a list is `<mathInput list>`.
    ListInput,
    /// An `assumptions`: several are one, joined with `and`.
    And,
}

impl ComponentType {
    /// What a comma in this type's content suggests, where its content is
    /// one math value; `None` where it is not (a list, a text, `<m>`).
    pub fn content_one_value(self) -> Option<CommaFix> {
        use ComponentType as C;
        Some(match self {
            C::Math | C::Function => CommaFix::List,
            C::Number | C::Integer => CommaFix::Number,
            C::Point | C::Vector | C::Interval | C::Matrix | C::Coords => CommaFix::Brackets,
            C::MathInput => CommaFix::ListInput,
            _ => return None,
        })
    }

    /// What a comma in this type's attribute `name` suggests, where the
    /// attribute holds one math value.
    pub fn attr_one_value(self, name: &str) -> Option<CommaFix> {
        use ComponentType as C;
        match (self, name) {
            (_, "assumptions") => Some(CommaFix::And),
            (C::MathInput, "prefill") => Some(CommaFix::ListInput),
            (C::Point, "x" | "y" | "z" | "coords") => Some(CommaFix::Brackets),
            (C::Circle, "center")
            | (C::MatrixInput, "prefill" | "defaultEntry")
            | (C::FractionInput, "prefillNumerator" | "prefillDenominator") => {
                Some(CommaFix::Brackets)
            }
            (C::Vector, "x" | "y" | "z" | "head" | "tail" | "displacement") => {
                Some(CommaFix::Brackets)
            }
            _ => None,
        }
    }
}

impl ComponentType {
    /// What attribute `attr` of this type is when it isn't written, a number
    /// or a point's two, where that is one value whatever else is written:
    /// what it is read as while the conditional it names shows nothing
    /// (VALUES-1.7, #5822). An attribute of true or false is false then,
    /// unless its own default says otherwise.
    pub(crate) fn unwritten(self, attr: &str) -> Option<&'static [f64]> {
        use ComponentType as C;
        Some(match (self, attr) {
            (C::Graph, "xmin" | "ymin") => &[-10.0],
            (C::Graph, "xmax" | "ymax") => &[10.0],
            (C::Graph, "aspectRatio") => &[1.0],
            (C::Circle | C::RegularPolygon, "center") | (_, "coords") => &[0.0, 0.0],
            (C::Parabola, "vertex") | (C::Vector, "tail") => &[0.0, 0.0],
            (C::Circle | C::Angle | C::RegularPolygon, "radius") => &[1.0],
            (C::Rectangle, "width" | "height") => &[1.0],
            // One below 0 is read as not written (#5485).
            (
                C::RegularPolygon,
                "circumradius" | "inradius" | "apothem" | "sideLength" | "perimeter" | "area",
            ) => &[-1.0],
            (C::SetSmallToZero, "threshold") => &[1e-14],
            (_, "threshold") => &[0.5],
            (_, "generateParagraphs" | "generateSentences" | "generateWords") => &[0.0],
            (_, "maxNumColumns") => &[2.0],
            (C::MatrixInput, "numRows" | "numColumns") => &[1.0],
            (_, "dx" | "dy" | "dz" | "numSamples") => &[1.0],
            (_, "xOffset" | "yOffset" | "xoffset" | "yoffset" | "zoffset") => &[0.0],
            (_, "rotate" | "x" | "y") => &[0.0],
            (_, "lowerValue") => &[0.0],
            (_, "upperValue") => &[1.0],
            (_, "maxMarks") => &[2500.0],
            (_, "numDecimals" | "population" | "extrapolateBackward" | "extrapolateForward") => {
                &[0.0]
            }
            (C::Aside, "includeParentNumber") | (_, "labelIsName") => &[0.0],
            _ => return None,
        })
    }
}

/// Whether `text`, a math's text as written (its references left out, as
/// opaque as a list's splitting reads them), has a comma outside every
/// bracket: `(`, `[`, `{`, `⟨` and LaTeX's `\langle`, an unmatched opener
/// holding the rest. A LaTeX control symbol is no comma: `\,` is a thin
/// space (`\int x\,dx`, `1\,000`), and `\\` a line break.
pub fn comma_outside_brackets(text: &str) -> bool {
    // No comma at all, the usual case, without the rewrites below.
    if !text.contains(',') {
        return false;
    }
    let text = text
        .replace("\\langle", "⟨")
        .replace("\\rangle", "⟩")
        .replace("\\\\", " ");
    let mut depth = 0i32;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                // `\,`, `\;`, `\:`, `\!` and `\ ` are spaces.
                if matches!(chars.peek(), Some(',' | ';' | ':' | '!' | ' ')) {
                    chars.next();
                }
            }
            '(' | '[' | '{' | '⟨' => depth += 1,
            ')' | ']' | '}' | '⟩' => depth -= 1,
            ',' if depth <= 0 => return true,
            _ => {}
        }
    }
    false
}

/// The message for a comma in a one math value (`doenet-e0098`), as the
/// current core's `list-math-child-with-commas` says it: in the content of
/// a `<tag>`, or in its attribute `attr`, written as `items`.
pub fn comma_message(tag: &str, attr: Option<&str>, fix: CommaFix, items: &str) -> String {
    let brackets = "Write one value, or put a tuple in brackets, as `(1, 2)`.";
    let list_input = format!("For an input that takes a list, write `<{tag} list>`.");
    if let Some(attr) = attr {
        let fix = match fix {
            CommaFix::ListInput => list_input,
            CommaFix::And => {
                let joined: Vec<String> = super::values::list::split_pieces(items);
                return format!(
                    "`{attr}` on a `<{tag}>` is one value, so it can't hold several values separated by commas (`{attr}=\"{items}\"`). To give several, join them with `and`, as `{attr}=\"{}\"`.",
                    joined.join(" and ")
                );
            }
            _ => brackets.to_string(),
        };
        return format!(
            "`{attr}` on a `<{tag}>` is one value, so it can't hold several values separated by commas (`{attr}=\"{items}\"`). {fix}"
        );
    }
    match fix {
        CommaFix::List if tag == "math" => format!(
            "A `<math>` is one value, so it can't hold several values separated by commas. For several values, write a `<list>`, as `<list>{items}</list>`; for one value such as a tuple, put it in brackets."
        ),
        CommaFix::List => format!(
            "A `<{tag}>` holds one value, so what is written in it can't be several values separated by commas (`{items}`). For several values, write a `<list>`, as `<list>{items}</list>`; for one value such as a tuple, put it in brackets."
        ),
        CommaFix::Brackets | CommaFix::And => format!(
            "A `<{tag}>` holds one value, so what is written in it can't be several values separated by commas (`{items}`). {brackets}"
        ),
        CommaFix::ListInput => format!(
            "A `<{tag}>` holds one value, so what is written in it can't be several values separated by commas (`{items}`). {list_input}"
        ),
        CommaFix::Number => {
            let several = format!(
                "For several numbers, write a `<list>` in place of the `<{tag}>`, as `<list>{items}</list>`, or `<list type=\"number\">{items}</list>`."
            );
            let start = format!(
                "A `<{tag}>` is one number, so it can't hold several values separated by commas (`{items}`)."
            );
            match thousands(items) {
                Some(plain) => format!(
                    "{start} For the number {plain}, write it without the comma, as `<{tag}>{plain}</{tag}>`. {several}"
                ),
                None => format!("{start} {several}"),
            }
        }
    }
}

/// `items` without its commas, where they may be thousands separators: an
/// optional sign, one to three digits, then groups of exactly three, and
/// an optional decimal part (`1,000`, `-12,345.5`).
fn thousands(items: &str) -> Option<String> {
    let s = items.trim();
    let (sign, rest) = match s.strip_prefix(['-', '+']) {
        Some(r) => (&s[..1], r),
        None => ("", s),
    };
    let (int, frac) = match rest.split_once('.') {
        Some((i, f)) if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => (i, Some(f)),
        Some(_) => return None,
        None => (rest, None),
    };
    let groups: Vec<&str> = int.split(',').collect();
    let ok = groups.len() > 1
        && (1..=3).contains(&groups[0].len())
        && groups.iter().all(|g| g.bytes().all(|b| b.is_ascii_digit()))
        && groups[1..].iter().all(|g| g.len() == 3);
    ok.then(|| match frac {
        Some(f) => format!("{sign}{}.{f}", groups.concat()),
        None => format!("{sign}{}", groups.concat()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_outside_brackets() {
        for yes in ["1, 2", "1,000", "\\frac{1}{2}, 3", ", 2", "(1,2),(3,4)"] {
            assert!(comma_outside_brackets(yes), "{yes}");
        }
        for no in [
            "(1, 2)",
            "[1, 2)",
            "{1, 2}",
            "f(1, 2)",
            "⟨1, 2⟩",
            "\\{1, 2\\}",
            "\\left(1, 2\\right)",
            "\\langle 1, 2 \\rangle",
            "x_{1, 2}",
            "(1, 2",
            "\\int x\\,dx",
            "1\\,000",
        ] {
            assert!(!comma_outside_brackets(no), "{no}");
        }
    }

    #[test]
    fn a_thousands_separator() {
        assert_eq!(thousands("1,000").as_deref(), Some("1000"));
        assert_eq!(thousands("-12,345").as_deref(), Some("-12345"));
        assert_eq!(thousands("1,234,567.5").as_deref(), Some("1234567.5"));
        for no in ["1, 2", "3,4", "1,00", "1000", "a,bcd"] {
            assert_eq!(thousands(no), None, "{no}");
        }
    }
}
