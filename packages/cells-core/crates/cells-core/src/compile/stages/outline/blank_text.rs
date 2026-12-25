//! Which elements keep the whitespace-only text among their children,
//! and which show an error among their contents, and the elements a parser
//! error boxes (ADR 0096).
//!
//! The current core keeps a whitespace-only string among the children of a
//! type whose class sets `includeBlankStringChildren`, as written, and drops
//! it among any other type's children (`removeBlankStringChildren`); a type
//! that also sets `removeBlankStringChildrenPostSugar` (a list, an answer, a
//! select) reads them for its sugar and then drops them. So the newline
//! between two inline items of a paragraph (`<p>$a\n$b</p>`) is part of its
//! text, as are the newlines before its first item and after its last, and
//! a browser shows each run as one space.

use crate::fx::HashSet;

use crate::dast::{Dast, NodeId, NodeKind};

/// Whether an element with tag `tag` keeps the whitespace-only text among
/// its children as written: the current core's types that include blank
/// string children and do not drop them after their sugar.
pub(super) fn keeps_blank_text(tag: &str) -> bool {
    KEEPS_BLANK_TEXT.iter().any(|t| t.eq_ignore_ascii_case(tag))
}

/// The author tags of the current core's types that keep whitespace-only
/// children (`includeBlankStringChildren` without
/// `removeBlankStringChildrenPostSugar`).
const KEEPS_BLANK_TEXT: &[&str] = &[
    "activity",
    "alert",
    "aside",
    "attr",
    "blockQuote",
    "c",
    "caption",
    "cascadeMessage",
    "case",
    "cell",
    "choice",
    "conclusion",
    "definition",
    "delete",
    "description",
    "displayDoenetML",
    "div",
    "document",
    "else",
    "em",
    "example",
    "exercise",
    "exercises",
    "externalContent",
    "extractMathOperator",
    "footnote",
    "givenAnswer",
    "group",
    "h",
    "hint",
    "insert",
    "intComma",
    "introduction",
    "label",
    "latex",
    "li",
    "module",
    "note",
    "objectives",
    "option",
    "p",
    "page",
    "paragraphs",
    "part",
    "pluralize",
    "pre",
    "problem",
    "problems",
    "proof",
    "q",
    "question",
    "repeat",
    "repeatForSequence",
    "section",
    "shortDescription",
    "solution",
    "span",
    "sq",
    "stack",
    "statement",
    "subsection",
    "subsubsection",
    "tag",
    "tagc",
    "tage",
    "task",
    "term",
    "text",
    "theorem",
    "title",
    "topic",
    "xLabel",
    "yLabel",
];

/// Whether an element with tag `tag` stands as its children among its
/// parent's (the current core's composites): what blank text it keeps
/// reaches a parent only one that keeps blank text itself
/// (`CompositeExpander`'s filter of a composite's replacements).
pub(super) fn stands_as_children(tag: &str) -> bool {
    STANDS_AS_CHILDREN
        .iter()
        .any(|t| t.eq_ignore_ascii_case(tag))
}

/// The author tags of the current core's composites, and of the branches a
/// choice stands as.
const STANDS_AS_CHILDREN: &[&str] = &[
    "case",
    "conditionalContent",
    "else",
    "group",
    "module",
    "option",
    "repeat",
    "repeatForSequence",
    "select",
];

/// Whether an element with tag `tag` shows an error among its contents
/// where it stands: the current core's types with
/// `canDisplayChildErrors`. Any other element holding one of the parser's
/// error nodes is boxed as an `_error` itself (ADR 0096).
pub(super) fn shows_child_errors(tag: &str) -> bool {
    SHOWS_CHILD_ERRORS
        .iter()
        .any(|t| t.eq_ignore_ascii_case(tag))
}

/// The author tags of the current core's types with
/// `canDisplayChildErrors`.
const SHOWS_CHILD_ERRORS: &[&str] = &[
    "activity",
    "asList",
    "aside",
    "blockQuote",
    "caption",
    "cascade",
    "cascadeMessage",
    "conclusion",
    "definition",
    "description",
    "div",
    "document",
    "example",
    "exercise",
    "exercises",
    "externalContent",
    "figure",
    "hint",
    "introduction",
    "li",
    "note",
    "objectives",
    "ol",
    "p",
    "page",
    "paginator",
    "panel",
    "paragraphs",
    "part",
    "problem",
    "problems",
    "proof",
    "question",
    "sbsGroup",
    "section",
    "sideBySide",
    "span",
    "stack",
    "statement",
    "subsection",
    "subsubsection",
    "task",
    "theorem",
    "ul",
];

/// The elements holding one of the parser's error nodes of severity error,
/// among their children or their attributes' children, at any depth, short
/// of an element that stands as its children: the current core keeps a
/// composite's contents unbuilt until it expands them, and then moves an
/// error among them to the nearest ancestor that shows it, boxing nothing
/// (`CompositeExpander`).
pub(super) fn parse_holders(dast: &Dast) -> HashSet<NodeId> {
    let mut out = HashSet::default();
    if dast
        .parse_errors()
        .iter()
        .any(|e| dast.is_parse_error(e.node))
    {
        collect_holders(dast, Dast::ROOT, &mut out);
    }
    out
}

/// Whether an element with tag `tag` is made without a child in error,
/// which is shown below it: the current core's types with
/// `leavesOutChildErrors`.
fn leaves_out_child_errors(tag: &str) -> bool {
    matches!(tag, "graph" | "point")
}

/// Whether an element with tag `tag` keeps its children as the text it
/// edits, never as components: one whose content is another document's
/// source (`source_content`, a `<codeEditor>`'s, ADR 0118) or source to
/// show (`shows_source`, a `<displayDoenetML>`'s, ADR 0119).
fn keeps_children_as_text(tag: &str) -> bool {
    crate::components::ComponentType::from_tag(tag).is_some_and(|t| {
        let flags = &t.def().flags;
        flags.source_content || flags.shows_source
    })
}

/// Whether node `n` is or holds, as [`parse_holders`] counts, an error node
/// of severity error, adding each element that holds one to `out`.
fn collect_holders(dast: &Dast, n: NodeId, out: &mut HashSet<NodeId>) -> bool {
    match dast.kind(n) {
        // One whose children are the text it edits (a `<codeEditor>`, the
        // current core's `keepChildrenSerialized`) holds no error of
        // theirs: they are never components, and it shows them as text
        // (CORE-REQUESTS row 84).
        NodeKind::Element if keeps_children_as_text(dast.str(n)) => false,
        NodeKind::Element => {
            let mut holds = false;
            for &c in dast.children(n) {
                holds |= collect_holders(dast, c, out);
            }
            // A `<graph>` or a `<point>` leaves a child in error out and
            // is made without it, so the error goes no further up (the
            // current core's `leavesOutChildErrors`, DIAGNOSTICS-2.5,
            // CORE-REQUESTS row 61); one in an attribute boxes it all the
            // same.
            if leaves_out_child_errors(dast.str(n)) {
                holds = false;
            }
            for a in dast.attrs(n) {
                for &c in dast.attr_children(a) {
                    holds |= collect_holders(dast, c, out);
                }
            }
            if holds {
                out.insert(n);
            }
            holds && (n == Dast::ROOT || !stands_as_children(dast.str(n)))
        }
        _ => dast.is_parse_error(n),
    }
}
