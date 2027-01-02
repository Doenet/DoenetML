//! Math text: tokenized once while outlining ([`MathText`]), parsed once
//! by parsing ([`ParsedMath`]), and kept as text for the symbolic engine
//! ([`SymText`]).

use crate::compile::*;

/// Math text tokenized once: its `$ref`s are placeholders,
/// `Token::Cell(RefId::NONE)`, until planned.
#[derive(Default)]
pub(crate) struct MathText {
    pub(in crate::compile) toks: Vec<Token>,
    /// The `$ref` nodes, one per placeholder, in order, and the
    /// evaluations (`<evaluate>` elements, a function macro `$$f(x)`)
    /// inlined there once planned (ADR 0088).
    pub(in crate::compile) macros: Vec<NodeId>,
    /// The nodes the text was read from.
    pub(in crate::compile) nodes: Box<[NodeId]>,
    /// How the engine reads the text, when it is a `<math>`'s own (ADR
    /// 0083); text the tokenizer does not read is then the engine's
    /// (`Token::Opaque`).
    pub(in crate::compile) read: Option<MathRead>,
}

/// How a `<math>`'s own text is read (ADR 0083): text the compile's
/// tokenizer and parser do not read may be the engine's, with the options
/// the math's literal attributes give.
#[derive(Debug, Clone, Default)]
pub(crate) struct MathRead {
    /// The engine's options, none for text read by default.
    pub(in crate::compile) opts: Option<crate::sym::ParseOpts>,
}

impl MathText {
    pub(crate) fn tokens(&self) -> &[Token] {
        &self.toks
    }

    /// Where the text came from, for an error.
    pub(in crate::compile) fn src(&self) -> MathSrc<'_> {
        MathSrc(&self.nodes)
    }
}

/// The nodes math text was read from, spelled only when an error shows it.
#[derive(Clone, Copy)]
pub(crate) struct MathSrc<'n>(pub(in crate::compile) &'n [NodeId]);

impl MathSrc<'_> {
    /// The text, each `$ref` as written, trimmed.
    pub(crate) fn text(self, dast: &Dast) -> String {
        spell_math(dast, self.0).trim().to_string()
    }
}

/// Math text from `nodes` as written: its text, and `$` with each
/// reference's path. Other elements are skipped, as tokenizing skips them.
pub(in crate::compile) fn spell_math(dast: &Dast, nodes: &[NodeId]) -> String {
    let mut text = String::new();
    for &n in spliced(dast, nodes).iter() {
        match dast.kind(n) {
            NodeKind::Text => text.push_str(dast.str(n)),
            NodeKind::Macro => {
                text.push('$');
                text.push_str(&dast.macro_display(n));
            }
            _ => {}
        }
    }
    text
}

/// `nodes` with each `<group>` among them its children, as math text reads
/// a group written in it (PLACEMENT-1.1), and each `<setup>` nothing.
/// Text with neither is borrowed as it is.
pub(in crate::compile) fn spliced<'n>(
    dast: &'n Dast,
    nodes: &'n [NodeId],
) -> std::borrow::Cow<'n, [NodeId]> {
    if !nodes.iter().any(|&n| splices_in_math(dast, n)) {
        return std::borrow::Cow::Borrowed(nodes);
    }
    let mut out = Vec::with_capacity(nodes.len());
    for &n in nodes {
        if !splices_in_math(dast, n) {
            out.push(n);
        } else if dast.str(n) == "group" {
            out.extend_from_slice(&spliced(dast, dast.children(n)));
        }
    }
    std::borrow::Cow::Owned(out)
}

/// Whether node `n`, written in math text, is read as its content there, a
/// `<group>`'s, or as nothing, a `<setup>`'s (PLACEMENT-1.1).
pub(in crate::compile) fn splices_in_math(dast: &Dast, n: NodeId) -> bool {
    dast.kind(n) == NodeKind::Element
        && match dast.str(n) {
            // An extend of one is read through its clones, where it is planned.
            "group" => dast.attr_peek(n, "extend").is_none(),
            "setup" => true,
            _ => false,
        }
}

/// The symbolic engine's text of a math template, spelled only when the
/// math is symbolic.
#[derive(Debug, Clone)]
pub(crate) enum SymText {
    /// Math text from the DAST: its nodes, and the plan of each `$ref` among
    /// them, in order, which the text spells as its leaf.
    Nodes {
        nodes: Box<[NodeId]>,
        plans: Box<[RefId]>,
        /// How the engine reads it, when not as text by default: a
        /// `<math>`'s `format`, `splitSymbols` and `functionSymbols`
        /// (ADR 0083).
        opts: Option<Box<crate::sym::ParseOpts>>,
    },
    /// One reference's leaf alone.
    Leaf(RefId),
    /// One reference's leaf alone, a value of a repeat's `for` read as math
    /// beside others: a change to the value goes through it.
    Piece(RefId),
    /// Text the compile spelled already (a condition's operand).
    Spelled(String),
    /// Spelled text with no reference, its decimals held exactly and not as
    /// the floats a tree holds: a side of a comparison that allows less
    /// than roundoff (`allowedErrorInNumbers="0"`, `boolean.allowed-error`).
    Exact(String),
    /// Spelled text read with options (a math list's entry mixing text
    /// and references, read as its list's `functionSymbols` and
    /// `referencesAreFunctionSymbols` say, #2986): the references named
    /// function symbols by their place among the text's references.
    SpelledAs(String, Box<crate::sym::ParseOpts>),
}

impl SymText {
    /// The references the text reads, in order: what the seal checks as
    /// the build will bind them (a spelled operand's `cellN<plan>` leaves).
    pub(crate) fn plans(&self) -> Vec<RefId> {
        match self {
            SymText::Nodes { plans, .. } => plans.to_vec(),
            SymText::Leaf(p) | SymText::Piece(p) => vec![*p],
            SymText::Exact(_) => Vec::new(),
            SymText::Spelled(text) | SymText::SpelledAs(text, _) => text
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter_map(|w| w.strip_prefix("cellN").or_else(|| w.strip_prefix("cellM")))
                .filter_map(|n| n.parse().ok())
                .map(RefId::new)
                .collect(),
        }
    }

    /// The text, each `$ref` written `cellN<plan>`.
    pub(crate) fn spell(&self, dast: &Dast) -> String {
        let leaf = |p: RefId| crate::sym::engine::leaf_name(p.get(), false);
        match self {
            SymText::Nodes { nodes, plans, .. } => {
                let mut text = String::new();
                let mut plans = plans.iter();
                for &n in spliced(dast, nodes).iter() {
                    match dast.kind(n) {
                        NodeKind::Text => text.push_str(dast.str(n)),
                        // Spaces keep `2$a` from reading as one token.
                        // An element is the value it stands for, one
                        // plan, as a reference is (#3473).
                        NodeKind::Macro | NodeKind::Element => {
                            let p = *plans.next().expect("a plan per reference");
                            text.push(' ');
                            text.push_str(&leaf(p));
                            text.push(' ');
                        }
                        _ => {}
                    }
                }
                text
            }
            SymText::Leaf(p) | SymText::Piece(p) => leaf(*p),
            SymText::Spelled(text) | SymText::Exact(text) | SymText::SpelledAs(text, _) => {
                text.clone()
            }
        }
    }

    /// How the engine reads the text: `None` as text by default. The
    /// references read as function symbols are named by their leaves.
    pub(crate) fn opts(&self) -> Option<std::borrow::Cow<'_, crate::sym::ParseOpts>> {
        match self {
            SymText::Nodes { opts, plans, .. } => {
                let opts = opts.as_deref()?;
                if opts.ref_functions.is_empty() {
                    return Some(std::borrow::Cow::Borrowed(opts));
                }
                let leaves: Vec<String> = plans
                    .iter()
                    .map(|p| crate::sym::engine::leaf_name(p.get(), false))
                    .collect();
                Some(std::borrow::Cow::Owned(opts.with_function_leaves(&leaves)))
            }
            SymText::SpelledAs(_, opts) => {
                let leaves: Vec<String> = self
                    .plans()
                    .iter()
                    .map(|p| crate::sym::engine::leaf_name(p.get(), false))
                    .collect();
                Some(std::borrow::Cow::Owned(opts.with_function_leaves(&leaves)))
            }
            _ => None,
        }
    }

    /// The text parsed by `engine` as a builder tree, as its options say
    /// ([`crate::sym::Engine::parse_tree`]).
    pub(crate) fn parse_tree<L: crate::sym::Leaf>(
        &self,
        dast: &Dast,
        engine: &mut crate::sym::Engine,
    ) -> std::result::Result<crate::sym::Tree<L>, String> {
        if let SymText::Exact(text) = self {
            return Err(format!("'{text}' is read as a constant alone"));
        }
        engine.parse_tree_as(&self.spell(dast), self.opts().as_deref())
    }

    /// The text parsed by `engine` as a constant, as its options say
    /// ([`crate::sym::Engine::parse_constant`]).
    pub(crate) fn parse_constant(
        &self,
        dast: &Dast,
        engine: &mut crate::sym::Engine,
    ) -> std::result::Result<crate::sym::Handle, String> {
        engine.parse_constant_as(&self.spell(dast), self.opts().as_deref())
    }
}

/// A `<math>`'s text parsed once, as the type outlining settled.
#[derive(Debug, Clone)]
pub(crate) enum ParsedMath {
    /// A math: one expression.
    Expr(ExprId),
    /// A tuple of what it names: an expression per entry.
    Entries(Vec<ExprId>),
    /// A tuple whose text names nothing: one expression, which takes any
    /// value (#3480), and one per entry, as written.
    Held(ExprId, Vec<ExprId>),
    /// Lists and values in brackets, `($l, x)` (LISTS-2.9): the brackets,
    /// and an expression per part, the lists as the references they are.
    Bracketed(crate::sym::Brackets, Vec<BracketPart>),
}

/// A part of math text in brackets ([`ParsedMath::Bracketed`]).
#[derive(Debug, Clone, Copy)]
pub(crate) enum BracketPart {
    /// One value.
    Value(ExprId),
    /// A list, whose items are entries there: the reference to it, and
    /// its expression.
    List(RefId, ExprId),
}
