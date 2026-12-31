//! The parser's error nodes (`type: "error"`), kept beside the tree
//! (ADR 0096). Each stands in the tree as a node of kind
//! [`NodeKind::Other`](super::NodeKind::Other), where the parser wrote it;
//! this table holds what it says, for lint to report and outlining to box.
//! The binary wire format carries none.

use super::{Dast, DastWriter, NodeId};

/// How serious a parser's error node is: its `error_type`, an error when
/// it has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// Markup that could not be read; it stands in the document as an
    /// `_error` component.
    Error,
    /// A note on markup that was read (a deprecated attribute, say); it
    /// leaves nothing in the document.
    Warning,
    /// As a warning, for what is not a mistake.
    Info,
}

impl Severity {
    /// The severity an `error_type` names; an error for any other.
    pub fn of(error_type: Option<&str>) -> Severity {
        match error_type {
            Some("warning") => Severity::Warning,
            Some("info") => Severity::Info,
            _ => Severity::Error,
        }
    }
}

/// What one of the parser's error nodes says.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParseError {
    /// The node it is, of kind [`NodeKind::Other`](super::NodeKind::Other).
    pub node: NodeId,
    /// Its `error_type`.
    pub severity: Severity,
    /// The i18n registry's code, where the parser named one.
    pub code: Option<String>,
    /// The parser's English sentence.
    pub message: String,
    /// The values that fill the code's blanks, in the order written.
    pub args: Vec<(String, String)>,
}

impl Dast {
    /// The parser's error nodes, in node order.
    pub fn parse_errors(&self) -> &[ParseError] {
        self.rare.as_ref().map_or(&[], |r| &r.parse_errors)
    }

    /// What node `n` says, if it is one of the parser's error nodes.
    pub fn parse_error(&self, n: NodeId) -> Option<&ParseError> {
        let errors = self.parse_errors();
        errors
            .binary_search_by_key(&n, |e| e.node)
            .ok()
            .map(|i| &errors[i])
    }

    /// Whether node `n` is one of the parser's error nodes of severity
    /// error, which stands as an `_error` component.
    pub fn is_parse_error(&self, n: NodeId) -> bool {
        self.parse_error(n)
            .is_some_and(|e| e.severity == Severity::Error)
    }
}

impl DastWriter {
    /// Records `error` beside the tree. Nodes are written in order, so the
    /// table stays sorted by node.
    pub(crate) fn parse_error(&mut self, error: ParseError) {
        debug_assert!(
            self.dast
                .parse_errors()
                .last()
                .is_none_or(|e| e.node < error.node)
        );
        self.dast.rare_mut().parse_errors.push(error);
    }

    /// Records `e` as the `<evaluate>` of a function macro written with no
    /// parentheses ([`Dast::is_bare_call`]). Written in node order.
    pub(crate) fn bare_call(&mut self, e: NodeId) {
        if self.in_index > 0 {
            return;
        }
        self.dast.rare_mut().bare_calls.push(e);
    }
}
