//! The DoenetML of an element's children, written back from the source
//! (`<displayDoenetML>`, ADR 0119): the slice of the source it was written
//! as, as the current core's, or, where that isn't at hand
//! ([`Dast::content_source`](crate::dast::Dast)), made here from the
//! normalized DAST.

use crate::compile::*;

impl SourceReader<'_> {
    /// The DoenetML of element `n`'s children as the current core's
    /// `requestComponentDoenetML` shows it: as written, or each written
    /// back ([`write_doenetml`]), a leading line break and a
    /// trailing one (with the spaces after it) dropped, and the indent
    /// every line after the first shares taken off every line.
    pub(in crate::compile) fn children_doenetml(&self, n: NodeId) -> String {
        if let Some(source) = self.dast.content_source(n) {
            return dedent(source);
        }
        let nodes = self.dast.children(n);
        let mut text = String::new();
        for &n in nodes {
            write_doenetml(self.dast, n, &mut text);
        }
        dedent(&text)
    }
}

/// The DoenetML element `n` is written as (PROPERTIES-2.3): the source the
/// host gives ([`Dast::written`]), else written back ([`write_doenetml`]),
/// the indentation its lines after the first share taken off them.
pub(crate) fn written_doenetml(d: &Dast, n: NodeId) -> String {
    let text = d.written(n).unwrap_or_else(|| {
        let mut text = String::new();
        write_doenetml(d, n, &mut text);
        text
    });
    let Some((first, rest)) = text.split_once('\n') else {
        return text;
    };
    let blank = |c: char| c == ' ' || c == '\t';
    let shared = (rest.split('\n').filter(|l| !l.trim().is_empty()))
        .map(|l| l.len() - l.trim_start_matches(blank).len())
        .min()
        .unwrap_or(0);
    let mut out = first.to_string();
    for line in rest.split('\n') {
        let own = line.len() - line.trim_start_matches(blank).len();
        out.push('\n');
        out.push_str(&line[shared.min(own)..]);
    }
    out
}

/// Node `n` written as DoenetML into `out`: text as it is, a reference
/// with its `$`, an element as a tag with its attributes in double
/// quotes (an attribute with no value bare), `<tag />` with no
/// children. What the normalizer changed (a sugar's expansion, a name
/// it made) is written as it left it; a comment it removed is gone.
fn write_doenetml(d: &Dast, n: NodeId, out: &mut String) {
    match d.kind(n) {
        NodeKind::Text => out.push_str(d.str(n)),
        NodeKind::Macro => {
            out.push('$');
            out.push_str(&d.macro_written(n));
        }
        NodeKind::Other => {}
        // What the normalizer made that the author never wrote: a
        // `<graph>`'s `_dynamicChildren`, a `<repeat>`'s `_repeatSetup`.
        NodeKind::Element if d.str(n).starts_with('_') => {}
        NodeKind::Element => {
            out.push('<');
            out.push_str(d.str(n));
            for a in d.attrs(n) {
                out.push(' ');
                out.push_str(d.attr_name(a));
                let value = d.attr_children(a);
                if !value.is_empty() {
                    out.push_str("=\"");
                    for &c in value {
                        write_doenetml(d, c, out);
                    }
                    out.push('"');
                }
            }
            let children = d.children(n);
            if children.is_empty() {
                out.push_str(" />");
                return;
            }
            out.push('>');
            for &c in children {
                write_doenetml(d, c, out);
            }
            out.push_str("</");
            out.push_str(d.str(n));
            out.push('>');
        }
    }
}

/// `text` trimmed as a `<displayDoenetML>`'s content is: a leading line
/// break dropped, a last line break and the spaces or tabs after it at
/// the end dropped, then the indentation its lines share taken off every
/// line: the fewest leading spaces of the lines that aren't blank, the
/// first and lines of one character included (#5572), so each keeps its
/// place under the others.
fn dedent(text: &str) -> String {
    let mut text = text.strip_prefix('\n').unwrap_or(text);
    if let Some(k) = text.rfind('\n')
        && text[k + 1..].chars().all(|c| c == ' ' || c == '\t')
    {
        text = &text[..k];
    }
    let lines: Vec<&str> = text.split('\n').collect();
    // In characters, as JavaScript counts them.
    let indent = |s: &str| s.chars().take_while(|c| c.is_whitespace()).count();
    let min = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| indent(l))
        .min();
    match min {
        Some(m) if m > 0 => lines
            .iter()
            .map(|l| {
                let k = m.min(indent(l));
                l.char_indices().nth(k).map_or("", |(b, _)| &l[b..])
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => lines.join("\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::dedent;

    #[test]
    fn the_indent_the_lines_share_is_taken_off() {
        assert_eq!(
            dedent(
                "\n          <p>A</p>\n\n          <graph>\n            <point />\n          </graph>\n        "
            ),
            "<p>A</p>\n\n<graph>\n  <point />\n</graph>"
        );
        assert_eq!(dedent("String with no space."), "String with no space.");
        assert_eq!(dedent("$f"), "$f");
    }

    /// Lines of one character, and the first line, count toward the
    /// indentation they share (#5572).
    #[test]
    fn short_lines_and_the_first_count() {
        assert_eq!(dedent("\n      x\n        y\n    "), "x\n  y");
        assert_eq!(dedent("\n      xx\n        yy\n    "), "xx\n  yy");
        assert_eq!(dedent("\n    a\n\n      b\n"), "a\n\n  b");
    }
}
