//! Math text: tokenizing it, planning its `$ref`s and parsing it.

use crate::compile::*;
use crate::program::TextRead;
use crate::sym::Shape;

/// What a reference in a math's content may name, for
/// `PlanCtx::ref_content_one_number`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Numbers {
    /// Anything but an input (ADR 0141): the math may still be symbolic.
    Exact,
    /// No reference (`<math>2</math>`), or one alone, to a math of the same
    /// kind (`<math>$m</math>`): a math the build lowers whatever else,
    /// whose value is a number written in a math.
    Literal,
    /// A number, or a math of the same kind: a math the build lowers to a
    /// chain of numbers.
    Lowered,
}

/// Reading the source, math text: tokenized, its `$ref`s planned, parsed. Run
/// by outlining (tokenizing), parsing, and the planners that read math
/// themselves; writes only the reference and expression arenas.
/// The message of a component of type `ty`, written where math is read,
/// that has no value it reads.
pub(in crate::compile) fn no_value_in_math(ty: ComponentType) -> String {
    format!(
        "a <{}> has no value math can read. To read one of its properties, name it and write $name.prop",
        ty.tag()
    )
}

/// The tokens of text in an interval, added to `toks`: `∞` a word.
fn interval_tokens(text: &str, toks: &mut Vec<Token>) -> std::result::Result<(), String> {
    expr::tokenize(&text.replace('\u{221e}', " infinity "), toks)
}

/// The infinity an endpoint of an interval writes (`-inf`); None for any
/// other endpoint.
fn infinite_end(toks: &[Token]) -> Option<f64> {
    let (sign, name) = match toks {
        [Token::Ident(name)] | [Token::Op('+'), Token::Ident(name)] => (1.0, name),
        [Token::Op('-'), Token::Ident(name)] => (-1.0, name),
        _ => return None,
    };
    matches!(
        name.to_ascii_lowercase().as_str(),
        "infinity" | "inf" | "oo"
    )
    .then_some(sign * f64::INFINITY)
}

/// [`infinite_end`] of an endpoint's text.
pub(in crate::compile) fn infinite_end_written(text: &str) -> Option<f64> {
    let mut toks = Vec::new();
    interval_tokens(text, &mut toks).ok()?;
    infinite_end(&toks)
}

impl SourceReader<'_> {
    /// Tokenize math text with `$ref` children as cell leaves holding plan
    /// ids; with where the text came from, for an error.
    pub(in crate::compile) fn math_tokens<'n>(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &'n [NodeId],
    ) -> Result<(Vec<Token>, MathSrc<'n>)> {
        let (toks, macros) = self.tokenize_math(nodes)?;
        let (toks, _) = self.resolve_tokens(ar, t, scope, &toks, &macros)?;
        Ok((toks, MathSrc(nodes)))
    }

    /// Whether the `<math>` written at `node`, element `scope` of template `rt`, writes
    /// one number as its content (`PlanCtx::ref_content_one_number`), at
    /// most `depth` references deep.
    pub(in crate::compile) fn content_one_number(
        &self,
        rt: TemplateId,
        scope: ElemId,
        node: NodeId,
        numbers: Numbers,
        depth: u32,
    ) -> bool {
        let d = self.dast;
        if node == NodeId::NONE || depth == 0 {
            return false;
        }
        // Its value is that of the `<math>` it extends or copies, named
        // alone, where it adds no content.
        if let Some(a) = d.attr_peek(node, "extend").or(d.attr_peek(node, "copy")) {
            let blank = |&n: &NodeId| d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty();
            let &[of] = d.attr_children(a) else {
                return false;
            };
            if d.kind(of) != NodeKind::Macro || !d.children(node).iter().all(blank) {
                return false;
            }
            let &[name] = d.macro_path(of) else {
                return false;
            };
            let Ok(Some((hops, e))) = self.lookup(rt, scope, name) else {
                return false;
            };
            let t = self.template_up(rt, hops);
            let source = self.elem(t, e).node;
            return source != NodeId::NONE
                && d.str(source) == "math"
                && self.content_one_number(t, e, source, numbers, depth - 1);
        }
        self.nodes_one_number(rt, scope, d.children(node), numbers, depth)
    }

    /// [`content_one_number`](Self::content_one_number) of content `nodes`,
    /// its names looked up from `scope`.
    pub(in crate::compile) fn nodes_one_number(
        &self,
        rt: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        numbers: Numbers,
        depth: u32,
    ) -> bool {
        use crate::compile::expr::{Token, named_constant};
        let (rd, d) = (self, self.dast);
        let Ok(mt) = self.math_text(nodes) else {
            return false;
        };
        // What a reference in it names.
        let names_ok = |m: NodeId| {
            // A tag written there, `3+<number>4</number>`: a number, or a
            // math of the same kind.
            if d.kind(m) == NodeKind::Element && numbers == Numbers::Lowered {
                let kind = ComponentType::from_tag(d.str(m))
                    .and_then(|ty| crate::components::PropType::Is(ty).value_kind());
                return kind == Some(crate::compile::api::ValueKind::Number)
                    || d.str(m) == "math"
                        && self.content_one_number(rt, scope, m, numbers, depth - 1);
            }
            if d.kind(m) != NodeKind::Macro {
                return false;
            }
            let names = d.macro_path(m);
            let Some(&first) = names.first() else {
                return false;
            };
            let Ok(Some((hops, e))) = rd.lookup(rt, scope, first) else {
                return false;
            };
            let t = rd.template_up(rt, hops);
            let row = rd.elem(t, e);
            let ty = row.component_type;
            match numbers {
                Numbers::Literal => {
                    names.len() == 1
                        && mt.tokens().len() == 1
                        && row.node != NodeId::NONE
                        && d.str(row.node) == "math"
                        && self.content_one_number(t, e, row.node, numbers, depth - 1)
                }
                // An input's value is the expression entered: a math, not a
                // number.
                Numbers::Exact => !ty.def().flags.worked,
                // A number, or a math the build lowers in its turn.
                Numbers::Lowered => {
                    names.len() == 1
                        && (crate::components::PropType::Is(ty).value_kind()
                            == Some(crate::compile::api::ValueKind::Number)
                            || (row.node != NodeId::NONE
                                && d.str(row.node) == "math"
                                && self.content_one_number(t, e, row.node, numbers, depth - 1)))
                }
            }
        };
        if !mt.macros.iter().all(|&m| names_ok(m)) {
            return false;
        }
        let toks = mt.tokens().to_vec();
        // Nothing written is the blank, no number, and so is a formula
        // holding one (`2+()`): that shows its formula, not a number.
        !toks.is_empty()
            && !crate::compile::ir::expr::holds_blank(&toks)
            && toks.iter().enumerate().all(|(i, t)| match t {
                Token::Comma
                | Token::Opaque(_)
                | Token::Latex(_)
                | Token::Open(_)
                | Token::Close(_) => false,
                Token::Ident(name) => {
                    named_constant(name).is_some() || toks.get(i + 1) == Some(&Token::LParen)
                }
                _ => true,
            })
    }

    /// Math text tokenized, its `$ref`s placeholders; reads no other
    /// element, so it may run while outlining.
    pub(in crate::compile) fn math_text(&self, nodes: &[NodeId]) -> Result<MathText> {
        let (toks, macros) = self.tokenize_math(nodes)?;
        Ok(MathText {
            toks,
            macros,
            nodes: self.math_nodes(nodes),
            read: None,
        })
    }

    /// [`Self::math_text`], a number in scientific notation one literal
    /// (`<number parseScientificNotation>`, VALUES-2.8).
    pub(in crate::compile) fn scientific_math_text(&self, nodes: &[NodeId]) -> Result<MathText> {
        let (toks, macros) = self.tokenize_math_with(nodes, false, true)?;
        Ok(MathText {
            toks,
            macros,
            nodes: self.math_nodes(nodes),
            read: None,
        })
    }

    /// A `<math>`'s own text, as [`Self::math_text`], read as `read` says
    /// (ADR 0083): a run of text the tokenizer does not read is one
    /// [`Token::Opaque`], for the engine to read when the math is parsed.
    pub(in crate::compile) fn own_math_text(
        &self,
        nodes: &[NodeId],
        read: MathRead,
    ) -> Result<MathText> {
        let scientific = read.opts.as_ref().is_some_and(|o| o.scientific);
        let (mut toks, macros) = self.tokenize_math_with(nodes, true, scientific)?;
        // A tuple of LaTeX the tokenizer does not read, beside a reference:
        // each entry its own (INTERACTION-1.3, #5597).
        if read.opts.as_ref().is_some_and(|o| o.latex)
            && !macros.is_empty()
            && toks.iter().any(|t| matches!(t, Token::Opaque(_)))
        {
            let d = self.dast;
            let content = spliced(d, nodes);
            let pieces: Vec<Option<&str>> = (content.iter())
                .filter(|&&n| match d.kind(n) {
                    NodeKind::Other => false,
                    NodeKind::Element => !self.is_presentation_child(n),
                    _ => true,
                })
                .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
                .collect();
            if let Some(tuple) = expr::latex_tuple(&pieces) {
                toks = tuple;
            }
        }
        Ok(MathText {
            toks,
            macros,
            nodes: self.math_nodes(nodes),
            read: Some(read),
        })
    }

    /// `nodes` as [`Self::tokenize_math`] reads them, without a `<label>`
    /// or a description written among them: the engine's text has a plan
    /// for each element left.
    fn math_nodes(&self, nodes: &[NodeId]) -> Box<[NodeId]> {
        let presentation =
            |n: NodeId| self.dast.kind(n) == NodeKind::Element && self.is_presentation_child(n);
        let content = spliced(self.dast, nodes);
        if content.iter().any(|&n| presentation(n)) {
            content
                .iter()
                .copied()
                .filter(|&n| !presentation(n))
                .collect()
        } else {
            nodes.into()
        }
    }

    /// The tokens of `nodes`, each `$ref` a placeholder, and the `$ref`
    /// nodes in order.
    fn tokenize_math(&self, nodes: &[NodeId]) -> Result<(Vec<Token>, Vec<NodeId>)> {
        self.tokenize_math_as(nodes, false)
    }

    /// [`Self::tokenize_math`]; a run of text the tokenizer does not read
    /// is one [`Token::Opaque`] when `lenient`, else an error.
    fn tokenize_math_as(
        &self,
        nodes: &[NodeId],
        lenient: bool,
    ) -> Result<(Vec<Token>, Vec<NodeId>)> {
        self.tokenize_math_with(nodes, lenient, false)
    }

    /// [`Self::tokenize_math_as`], with `scientific` as
    /// [`expr::tokenize_with`] reads it.
    fn tokenize_math_with(
        &self,
        nodes: &[NodeId],
        lenient: bool,
        scientific: bool,
    ) -> Result<(Vec<Token>, Vec<NodeId>)> {
        let _s = crate::trace::tally("math text");
        let mut toks = Vec::new();
        let mut macros = Vec::new();
        let d = self.dast;
        // A group written in the math is its content there; a setup
        // holds what other elements read, nothing shown (PLACEMENT-1.1).
        let nodes = &spliced(d, nodes)[..];
        let mut read_to = 0;
        for (i, &n) in nodes.iter().enumerate() {
            match d.kind(n) {
                NodeKind::Text if i < read_to => {}
                NodeKind::Text => {
                    // Text that a case or a group wrote beside other text is
                    // one text with it: `4` and `2` are `42`.
                    let run = (nodes[i..].iter())
                        .take_while(|&&k| matches!(d.kind(k), NodeKind::Text | NodeKind::Other))
                        .count();
                    read_to = i + run;
                    let texts = (nodes[i..read_to].iter().copied())
                        .filter(|&k| d.kind(k) == NodeKind::Text);
                    let text: std::borrow::Cow<str> = match texts.clone().count() {
                        1 => d.str(n).into(),
                        _ => texts.map(|k| d.str(k)).collect::<String>().into(),
                    };
                    // A word spelled as a reference's leaf is refused even
                    // in text only the engine reads (`Token::Opaque`).
                    if let Some(word) = crate::sym::engine::reserved_leaf(&text) {
                        return Err(Error::BadMath {
                            text: spell_math(d, &nodes[..read_to]),
                            reason: crate::sym::engine::reserved_leaf_reason(word),
                        });
                    }
                    // After what is before it: the `!` of `$n!` is a
                    // factorial.
                    let before = toks.len();
                    match expr::tokenize_with(&text, &mut toks, scientific) {
                        Ok(()) => {}
                        Err(reason) if lenient => {
                            toks.truncate(before);
                            toks.push(Token::Opaque(reason));
                        }
                        Err(reason) => {
                            return Err(Error::BadMath {
                                // The text up to where tokenizing failed.
                                text: spell_math(d, &nodes[..read_to]),
                                reason,
                            });
                        }
                    }
                }
                NodeKind::Macro => {
                    macros.push(n);
                    toks.push(Token::Cell(RefId::NONE));
                }
                // A label or description is presentation, not content.
                NodeKind::Element if self.is_presentation_child(n) => {}
                // An evaluation, as a function macro `$$f(x)` is read: a
                // placeholder, its function's formula at its inputs once
                // planned (`inline_evaluation`, ADR 0088).
                NodeKind::Element if d.str(n) == "evaluate" => {
                    macros.push(n);
                    toks.push(Token::Cell(RefId::NONE));
                }
                // Any other element is its value written there, as a
                // reference to it would be (ADR 0113, PLACEMENT-1.1): a
                // placeholder, the element built for it once planned. One
                // with no value of its own (a `<group>`) is refused when
                // planned, rather than dropped.
                NodeKind::Element => {
                    macros.push(n);
                    toks.push(Token::Cell(RefId::NONE));
                }
                NodeKind::Other => {}
            }
        }
        Ok((toks, macros))
    }

    /// The type of what reference `p` of math text names whole, where it is
    /// content that shows its text (a `<label>`, a `<title>`) and the text
    /// is no condition's, which compares texts. Not one named as a part of
    /// what it labels (`$P.label`), which is a property, a text.
    pub(in crate::compile) fn names_what_shows_its_text(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ComponentType> {
        let plan = &ar.refs[p.index()];
        if ar.booleans_in_math
            || plan.prop.is_some()
            || plan.then.is_some()
            || !plan.entries.is_empty()
        {
            return None;
        }
        (self.ref_target_type(ar, t, p).ok().flatten())
            .filter(|&ty| crate::components::values::boolean::shows_its_text(ty))
            .filter(|ty| {
                let d = self.dast;
                let path = match plan.node {
                    NodeId::NONE => &[][..],
                    n => d.macro_path(n),
                };
                !matches!(path, [_, .., last] if d.strings.get(*last) == ty.tag())
            })
    }

    /// The brackets, commas and references of LaTeX `nodes`, as
    /// [`Around`] reads where a reference sits (#4768): `\{` and
    /// `\langle` brackets, `\left` and spacing nothing, a grouping `{` and
    /// anything else no bracket. A placeholder each reference, as
    /// [`Self::tokenize_math`] makes them.
    fn latex_brackets(&self, nodes: &[NodeId]) -> Vec<Token> {
        let d = self.dast;
        let mut toks = Vec::new();
        for &n in spliced(d, nodes).iter() {
            match d.kind(n) {
                NodeKind::Text => latex_bracket_tokens(d.str(n), &mut toks),
                NodeKind::Macro => toks.push(Token::Cell(RefId::NONE)),
                NodeKind::Element if self.is_presentation_child(n) => {}
                NodeKind::Element => toks.push(Token::Cell(RefId::NONE)),
                NodeKind::Other => {}
            }
        }
        toks
    }

    /// The tokens of `mt` with its `$ref`s planned from `scope`, and the
    /// plan of each `$ref`, in order (what its symbolic text spells).
    pub(in crate::compile) fn resolve_math(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        mt: &MathText,
    ) -> Result<(Vec<Token>, Vec<RefId>)> {
        let binds = ar.formula_binds.clone();
        // A `<math>`'s own text is one value, where a list outside
        // brackets is a type mismatch (LISTS-1.7).
        let one_value = mt.read.is_some() || ar.one_value_math;
        // One holding an input and nothing else has no value of its own to
        // show: it is the error box, marked at the input (REFERENCES-1.11).
        if one_value
            && let ([_], &[m]) = (&mt.toks[..], &mt.macros[..])
            && self.dast.kind(m) == NodeKind::Element
            && self.value_elem(t, m).is_none()
            && let Some(error) = self.input_in_value(m)
        {
            return Err(Error::AtNode {
                mark: m,
                error: Box::new(error),
            });
        }
        // The brackets a list sits in are LaTeX's own in LaTeX (#4768).
        let opts = mt.read.as_ref().and_then(|r| r.opts.as_ref());
        let around = match opts {
            Some(o) if o.latex => Some(self.latex_brackets(&mt.nodes)),
            _ => None,
        };
        let around = Around {
            toks: around.as_deref().unwrap_or(&mt.toks),
            functions: opts.and_then(|o| o.function_symbols.as_deref()),
        };
        self.resolve_tokens_at(
            ar, t, scope, &mt.toks, &mt.macros, 0, &binds, one_value, around,
        )
    }

    /// `toks` with each placeholder the plan of its `$ref` in `macros`,
    /// planned from `scope`, or the formula an evaluation there inlines
    /// (ADR 0088); and the plans, in the order the tokens read them.
    fn resolve_tokens(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        toks: &[Token],
        macros: &[NodeId],
    ) -> Result<(Vec<Token>, Vec<RefId>)> {
        let binds = ar.formula_binds.clone();
        let around = Around::of(toks);
        self.resolve_tokens_at(ar, t, scope, toks, macros, 0, &binds, false, around)
    }

    /// [`Self::resolve_tokens`], `depth` evaluations deep, in text that
    /// binds `binds` ([`Arenas::formula_binds`]); `one_value` where the
    /// text is a `<math>`'s own, one value.
    #[allow(clippy::too_many_arguments)]
    fn resolve_tokens_at(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        toks: &[Token],
        macros: &[NodeId],
        depth: u32,
        binds: &Binds,
        one_value: bool,
        around: Around<'_>,
    ) -> Result<(Vec<Token>, Vec<RefId>)> {
        let _s = crate::trace::tally("resolve math");
        let mut plans = Vec::with_capacity(macros.len());
        let mut pieces: Vec<Vec<Token>> = Vec::with_capacity(macros.len());
        // The placeholders that name a list written with nothing in it.
        let mut empty: Vec<usize> = Vec::new();
        let mut may_empty: Vec<usize> = Vec::new();
        for (k, &m) in macros.iter().enumerate() {
            // In a copied award's `<when>` (ADR 0130), a plain `<math>` is
            // its content, in parentheses, its references read under the
            // copy; any other element there is its source's, refused.
            if ar.copied_when && self.dast.kind(m) == NodeKind::Element {
                if !self.transparent_in_copied_when(m) {
                    return Err(Error::Unsupported(
                        "a copy of an award whose <when> holds an element other than a plain <math>"
                            .into(),
                    ));
                }
                let (inner, inner_macros) = match self.extend_macro(m) {
                    Some(x) => (vec![Token::Cell(RefId::NONE)], vec![x]),
                    None => self.tokenize_math(self.dast.children(m))?,
                };
                let (inner, read) = self.resolve_tokens_at(
                    ar,
                    t,
                    scope,
                    &inner,
                    &inner_macros,
                    depth,
                    binds,
                    false,
                    Around::of(&inner),
                )?;
                plans.extend(read);
                let mut piece = Vec::with_capacity(inner.len() + 2);
                piece.push(Token::LParen);
                piece.extend(inner);
                piece.push(Token::RParen);
                pieces.push(piece);
                continue;
            }
            // An evaluation of a plain function is inlined; any other
            // was built as an `<evaluate>`, read as the value it is (ADR
            // 0088, amended).
            if self.dast.kind(m) == NodeKind::Element
                && self.dast.str(m) == "evaluate"
                && self.value_elem(t, m).is_none()
            {
                let (inlined, read) = self.inline_evaluation(ar, t, scope, m, depth, binds)?;
                ar.inlined_refs.extend(read.iter().copied());
                plans.extend(read);
                pieces.push(inlined);
                continue;
            }
            // A group of several written here, an extend of one
            // (`<group extend="$n"/>`), is its content (PLACEMENT-1.1).
            if self.dast.kind(m) == NodeKind::Element
                && self.dast.str(m) == "group"
                && let Some(x) = self
                    .outlined(t)
                    .elems
                    .iter()
                    .position(|el| el.node == m)
                    .map(ElemId::from_index)
            {
                let p = ar.push_ref(RefPlan {
                    then: None,
                    hops: 0,
                    steps: vec![Step::Elem(x)],
                    prop: None,
                    entries: Vec::new(),
                    display: RefDisplay::Spelled("<group>".into()),
                    node: m,
                });
                if let Some((toks, read)) = self.group_content_tokens(ar, t, p) {
                    ar.group_refs.extend(read.iter().copied());
                    plans.extend(read);
                    pieces.push(toks);
                    continue;
                }
            }
            // An input, which stands for no value, an error at it
            // (REFERENCES-1.11), or an unknown tag, in error where it is
            // written (NAMES-1.1): the blank where it is read, nothing more
            // reported (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, #5080).
            let unknown = || {
                !self.dast.str(m).starts_with('_')
                    && crate::components::ComponentType::from_tag(self.dast.str(m)).is_none()
            };
            if self.dast.kind(m) == NodeKind::Element
                && ((self.value_elem(t, m).is_none() && self.report_input_in_value(ar, m))
                    || unknown())
            {
                let nothing = ar.push_ref(RefPlan {
                    then: None,
                    hops: 0,
                    steps: vec![Step::Nothing],
                    prop: None,
                    entries: Vec::new(),
                    display: RefDisplay::Spelled(format!("<{}>", self.dast.str(m)).into()),
                    node: m,
                });
                plans.push(nothing);
                pieces.push(vec![Token::Cell(nothing)]);
                continue;
            }
            // A component with no value a math reads, written here (a
            // `<line>`): a warning at it, and the math made as if it were
            // not written, the blank (VALUES-1.3, #4513).
            if self.dast.kind(m) == NodeKind::Element
                && self.value_elem(t, m).is_none()
                && let Some(ty) = crate::components::ComponentType::from_tag(self.dast.str(m))
                && ((ty.def().default_prop.is_none()
                    && crate::components::values::boolean::valueless(ty.tag()))
                    // A label alone, its text no math's (#4976).
                    || self.settled.content_labels.contains(&m))
            {
                ar.type_mix(m, &no_value_in_math(ty));
                // Its attributes are read, as it is: they make nothing here.
                for a in self.dast.attrs(m) {
                    self.dast.attr(m, self.dast.attr_name(a));
                }
                let nothing = ar.push_ref(RefPlan {
                    then: None,
                    hops: 0,
                    steps: vec![Step::Nothing],
                    prop: None,
                    entries: Vec::new(),
                    display: RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
                    node: m,
                });
                plans.push(nothing);
                pieces.push(vec![Token::Cell(nothing)]);
                continue;
            }
            // A select that picks several, named whole where one value is
            // read, is a list there: a type mismatch (LISTS-1.7, #3015).
            if one_value
                && !ar.booleans_in_math
                && !placeholder_an_entry(toks, k)
                && let Some(p) = self.several_picks(ar, t, scope, m)
            {
                let display = self.dast.macro_display(m);
                let nothing = ar.mix_ref(p, &list_in_math(&display));
                plans.push(nothing);
                pieces.push(vec![Token::Cell(nothing)]);
                continue;
            }
            // One written there likewise.
            if one_value
                && !ar.booleans_in_math
                && !placeholder_an_entry(around.toks, k)
                && let Some(picks) = self.written_select_picks(ar, t, m)
            {
                let display = self.dast.macro_display(m);
                let nothing = ar.mix_ref(picks[0], &list_in_math(&display));
                plans.push(nothing);
                pieces.push(vec![Token::Cell(nothing)]);
                continue;
            }
            // A select that picks several, each option holding one
            // component, named whole or written here: the list of its
            // picks (#3668).
            if let Some(picks) = self
                .select_picks(ar, t, scope, m)
                .or_else(|| self.written_select_picks(ar, t, m))
            {
                let mut toks = Vec::with_capacity(2 * picks.len());
                for (k, &q) in picks.iter().enumerate() {
                    if k > 0 {
                        toks.push(Token::Comma);
                    }
                    toks.push(Token::Cell(q));
                }
                plans.extend(picks);
                pieces.push(toks);
                continue;
            }
            let p = self.plan_value_ref(
                ar,
                t,
                scope,
                m,
                "math: write its content there, or name it and write its value as a reference",
            )?;
            // An answer's record of several responses in brackets is its
            // responses there; outside them it is a mismatch, below
            // (LISTS-1.7, #3706).
            if placeholder_an_entry(around.toks, k)
                && let Some((made, _)) = self.record_responses(ar, t, p)
            {
                let mut toks = Vec::with_capacity(2 * made.len());
                for k in 1..=made.len() {
                    let one = self
                        .record_entry(ar, t, p, k)
                        .expect("a response of the record");
                    let q = ar.push_ref(one);
                    if k > 1 {
                        toks.push(Token::Comma);
                    }
                    toks.push(Token::Cell(q));
                    plans.push(q);
                }
                pieces.push(toks);
                continue;
            }
            // Notation written in math (an `<me>`) is the math its LaTeX
            // writes, though it shows its text elsewhere (#3666).
            let p = self.notation_as_math(ar, t, m, p).unwrap_or(p);
            // A group of one stands in as its component, read as its
            // value here as in a text (ADR 0076 §5, LISTS-2.4); not a
            // `<when>`, which an award reads as its condition.
            // In a condition, a conditional of words alone is the math they
            // write (#5628).
            let words = match ar.booleans_in_math {
                true => self.word_cases_math(ar, t, p),
                false => None,
            };
            let words = words.or_else(|| self.function_cases_in_math(ar, t, p));
            // One of a latex or a text in each case: the math each is
            // (#5615), not the text they are together.
            let words = words.or_else(|| {
                let q = self.stand_in_plan(ar, t, p)?;
                crate::components::types::latex_among_texts(&self.chosen_types(ar, t, q))
                    .then(|| self.cases_in_math(ar, t, p))?
            });
            let p = match words.or_else(|| self.stand_in_plan(ar, t, p)) {
                Some(q)
                    if !self.read_target(ar, t, q).is_some_and(|(qt, qe)| {
                        self.elem(qt, qe).component_type.plays(Role::When)
                    }) =>
                {
                    q
                }
                _ => p,
            };
            // A group of one reference stands for what it names
            // (LISTS-2.4): `<group name="g">$s</group>`, `$g` (#3668).
            let p = self.group_of_one_ref(ar, t, p).unwrap_or(p);
            // A conditional whose cases each hold one, with no else: the
            // shown case's value, the missing value while none is (#3668).
            let p = self.cases_in_math(ar, t, p).unwrap_or(p);
            if let Some(error) = self.latex_beside_text(ar, t, p) {
                return Err(error);
            }
            // A repeat whose iterations each hold several is, in math, the
            // list of their products (ADR 0136).
            let products = self.read_products(ar, t, p);
            // Several components given to a function are no value it takes:
            // a blank in its place, with a warning at them (LISTS-1.7).
            if self.dast.kind(m) == NodeKind::Macro
                && placeholder_argument(around, k)
                && let Some(what) = self
                    .argument_not_a_value(ar, t, p)
                    .filter(|what| what.item_type == "several")
            {
                let source = format!("${}", self.dast.macro_written(m));
                let q = ar.mix_ref(p, &what.message(&source));
                plans.push(q);
                pieces.push(vec![Token::Cell(q)]);
                continue;
            }
            // A group of several is read as its content where it is read
            // (PLACEMENT-1.1): `2$s` of `<number>3</number> + <number>4</number>`
            // is `2 3 + 4`.
            if let Some((toks, read)) = self.group_content_tokens(ar, t, p) {
                ar.group_refs.extend(read.iter().copied());
                plans.extend(read);
                pieces.push(toks);
                continue;
            }
            // A text is the expression it writes, which the build parses in
            // the tick in symbolic math (`SymKind::TextAsMath`); the type
            // pass refuses one in math lowered to numbers, which would read
            // its string id (`check_leaves`).
            // A boolean read as a number is a type mix, unless a
            // condition or `convertBoolean` reads it (VALUES-1.4).
            let p = if !ar.booleans_in_math
                && self.ref_value_kind(ar, t, p) == Some(ValueKind::Boolean)
            {
                let display = self.dast.macro_display(m);
                ar.mix_ref(p, &boolean_as_number(&display))
            } else if let Some(ty) = self.names_what_shows_its_text(ar, t, p) {
                // A label's text is a text's where a text is read and
                // nowhere else: no value math reads (REFERENCES-2.2, #4976).
                let message = if self.dast.is_macro(m) {
                    let reader = self.read_in(m).map_or("math", |n| self.dast.str(n));
                    let shown = format!("${}", self.dast.macro_display(m));
                    format!(
                        "{shown} is a <{}>, which has no value a <{reader}> can read. To read one of its properties, name it, as {shown}.prop",
                        ty.tag()
                    )
                } else {
                    no_value_in_math(ty)
                };
                ar.mix_ref(p, &message)
            } else if let Some(p) = ar.own_hide_as_number(p) {
                p
            } else if one_value
                && !ar.booleans_in_math
                // A reference, or a list written there (`2<sequence/>`,
                // #4315), a repeat among them (CORE-REQUESTS row 3).
                && matches!(self.dast.kind(m), NodeKind::Macro | NodeKind::Element)
                && (products
                    || self.names_a_list_value(ar, t, p)
                    || self.names_a_list_prop(ar, t, p)
                    || self.names_a_repeat(ar, t, p)
                    || self.names_iterations(ar, t, p, true)
                    || (toks.len() > 1 && self.names_a_collect(ar, t, p)))
                && !placeholder_an_entry(around.toks, k)
            {
                // By its index too (`$r[2]`), where a list is one item.
                let display = match self.dast.is_macro(m) && self.dast.macro_has_index(m) {
                    true => self.dast.macro_written(m).to_string(),
                    false => self.dast.macro_display(m).to_string(),
                };
                ar.mix_ref(p, &list_in_math(&display))
            } else {
                p
            };
            // An empty list among an interval's endpoints: a blank in its
            // place, with the info as alone in brackets (LISTS-2.9).
            if placeholder_endpoint(around.toks, k)
                && self.names_empty_list(ar, t, p)
                && matches!(self.dast.kind(m), NodeKind::Macro | NodeKind::Element)
            {
                let display = self.dast.macro_display(m);
                ar.warn(
                    m,
                    "doenet-i0064",
                    &format!(
                        "`{}` is an empty list: among an interval's endpoints it leaves a blank in its place",
                            written(&display)
                    ),
                );
            }
            // A list whose count a reader enters among an interval's
            // endpoints: none leaves a blank endpoint, and two or more make
            // the interval a blank, so an info at load at the list and at
            // the math (DIAGNOSTICS-2.9, #3798).
            if placeholder_endpoint(around.toks, k)
                && matches!(self.dast.kind(m), NodeKind::Macro | NodeKind::Element)
                && !self.names_empty_list(ar, t, p)
                && self.names_list_an_input_may_empty(ar, t, p)
            {
                let display = self.dast.macro_display(m);
                let shown = written(&display).to_string();
                ar.info_with(
                    m,
                    "doenet-i0064",
                    &format!(
                        "`{shown}` has no items while what a reader enters makes it none: among an interval's endpoints it then leaves a blank in its place"
                    ),
                    Vec::from([
                        ("hasReference", "yes".to_string()),
                        ("reference", shown.clone()),
                    ]),
                );
                // At the `<math>` or `<interval>` that writes it, found by
                // a scan, as this info is rare; else at the list.
                let d = self.dast;
                let at = (0..d.len() as u32)
                    .map(NodeId::new)
                    .find(|&n| {
                        d.kind(n) == NodeKind::Element
                            && matches!(d.str(n), "math" | "interval")
                            && d.children(n).contains(&m)
                    })
                    .unwrap_or(m);
                ar.info_with(
                    at,
                    "doenet-w0225",
                    &format!(
                        "`{shown}` is among this interval's endpoints, and what a reader enters decides how many items it has: while it has two or more, the interval has more than two endpoints and is a blank"
                    ),
                    Vec::new(),
                );
            }
            if let Some(bracket) = placeholder_bracket(around, k) {
                // A list input, or, by a path through an iteration            if let Some(bracket) = placeholder_bracket(around, k) {
                // A list input, or, by a path through an iteration
                // (`$o[2].r`), a repeat in it.
                if self.names_list_input(ar, t, p)
                    || self.names_a_list_math(ar, t, p)
                    || (self.static_target(ar, t, p).is_none()
                        && self.names_what_holds_several(ar, t, p))
                {
                    ar.list_maths.insert(p);
                }
                ar.list_brackets.insert(p, bracket);
            } else if placeholder_endpoint(around.toks, k)
                && (self.names_iterations(ar, t, p, false) || self.names_a_collect(ar, t, p))
            {
                // An endpoint of an interval, whose items the engine
                // counts: one is the endpoint.
                ar.list_brackets.insert(p, Bracketed::Entry);
            }
            if matches!(self.dast.kind(m), NodeKind::Macro | NodeKind::Element) {
                if self.names_empty_list(ar, t, p) {
                    empty.push(k);
                } else if self.names_list_an_input_may_empty(ar, t, p) {
                    empty.push(k);
                    may_empty.push(k);
                }
            }
            plans.push(p);
            pieces.push(vec![Token::Cell(p)]);
        }
        // Lists written with nothing in them, all a pair of round, square
        // or angle brackets holds: no tuple of no entries, the blank, with
        // an info at each (doenet-i0064, LISTS-2.9).
        for &k in &empty {
            if around.holds_only(k, &empty) {
                let display = self.dast.macro_display(macros[k]);
                // One whose count a reader enters is an info at load,
                // whatever it holds then (DIAGNOSTICS-2.9, #3798).
                let message = match may_empty.contains(&k) {
                    true => format!(
                        "`{}` has no items while what a reader enters makes it none: in brackets it then gives no entries there",
                        written(&display)
                    ),
                    false => format!(
                        "`{}` is an empty list: in brackets it gives no entries there",
                        written(&display)
                    ),
                };
                ar.warn_with(
                    macros[k],
                    "doenet-i0064",
                    &message,
                    Vec::from([
                        ("hasReference", "yes".to_string()),
                        ("reference", written(&display).to_string()),
                    ]),
                );
            }
        }
        let mut next = pieces.into_iter();
        let mut out = Vec::with_capacity(toks.len());
        for tok in toks {
            match tok {
                Token::Cell(p) if *p == RefId::NONE => {
                    out.extend(next.next().expect("a plan per placeholder"));
                }
                other => out.push(other.clone()),
            }
        }
        Ok((out, plans))
    }

    /// The group reference `p`, planned from `t`, names, when it is a
    /// group of several, one component or reference with text beside it
    /// included, whose content is read where it is read (PLACEMENT-1.1).
    pub(in crate::compile) fn group_of_several(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (gt, ge) = self.read_target(ar, t, p)?;
        let el = &self.outlined(gt).elems[ge.index()];
        // An extend of one holds its clones, read as the original's are.
        if !el.component_type.plays(Role::Group) {
            return None;
        }
        let (mut elems, mut text, mut aside) = (0, false, false);
        for c in &el.children {
            match c {
                // A setup is no component of it (LISTS-2.4).
                c if self.uncounted(gt, c) => aside = true,
                // In a copy of one, a name may be known only where the
                // original is (`$v` of a repeat).
                Child::Macro(_) if el.extend.is_some() && !el.cloned => return None,
                Child::Elem(_) | Child::Macro(_) => elems += 1,
                Child::Text(s) => text |= !self.dast.strings.get(*s).trim().is_empty(),
            }
        }
        (elems >= 2 || (elems == 1 || aside) && text).then_some((gt, ge))
    }

    /// The group reference `p`, planned from `t`, names, when it holds
    /// text alone (`<group>1, 2</group>`): read where it is read as that
    /// text (PLACEMENT-1.1, #3668).
    pub(in crate::compile) fn group_of_text(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (gt, ge) = self.read_target(ar, t, p)?;
        let el = &self.outlined(gt).elems[ge.index()];
        if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
            return None;
        }
        let mut text = false;
        for c in &el.children {
            match *c {
                Child::Text(s) => text |= !self.dast.strings.get(s).trim().is_empty(),
                _ => return None,
            }
        }
        text.then_some((gt, ge))
    }

    /// The reference that stands for `toks[i]`, a list beside an operator
    /// or a value in an entry of a list or an operand (`$l + 1`): a list
    /// where one value is read, an error at it and a blank in its place, as
    /// in a `<math>` (LISTS-1.7, #5845). None for any other token.
    pub(in crate::compile) fn list_beside(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        toks: &[Token],
        i: usize,
    ) -> Option<RefId> {
        let Token::Cell(p) = toks[i] else {
            return None;
        };
        let entry = toks.len() == 1 || (alone_at(toks, i) && enclosing(toks, i).is_some());
        let node = ar.refs[p.index()].node;
        if entry
            || node == NodeId::NONE
            || !(self.names_a_list_value(ar, t, p)
                || self.names_a_list_prop(ar, t, p)
                || self.names_a_repeat(ar, t, p)
                || self.names_iterations(ar, t, p, true)
                || self.names_a_collect(ar, t, p))
        {
            return None;
        }
        let d = self.dast;
        let display = match d.is_macro(node) && d.macro_has_index(node) {
            true => d.macro_written(node).to_string(),
            false => d.macro_display(node).to_string(),
        };
        Some(ar.mix_ref(p, &list_in_math(&display)))
    }

    /// What reference `p`, planned from `t`, names, when it is a group of
    /// several, as math tokens: its text tokenized, each element and each
    /// reference to one value a cell read through the group, and the plans
    /// of those cells in order (PLACEMENT-1.1). None for anything else: a
    /// group of one stands in as its component.
    fn group_content_tokens(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(Vec<Token>, Vec<RefId>)> {
        let (gt, ge) = self
            .group_of_several(ar, t, p)
            .or_else(|| self.group_of_text(ar, t, p))?;
        let el = self.outlined(gt).elems[ge.index()].clone();
        let mut toks = Vec::new();
        let mut read = Vec::new();
        for c in &el.children {
            match *c {
                Child::Text(s) => {
                    crate::compile::ir::expr::tokenize(self.dast.strings.get(s), &mut toks).ok()?;
                }
                Child::Elem(_) | Child::Macro(_) => {
                    if let Child::Elem(x) = *c {
                        let row = &self.outlined(gt).elems[x.index()];
                        if row.component_type.plays(Role::Group) || !matches!(row.body, Body::Plain)
                        {
                            return None;
                        }
                    }
                    let mut q = self.part_of_group(ar, p, (gt, ge), c)?;
                    // A reference to one value, as what is written is.
                    if matches!(c, Child::Macro(_)) {
                        q = self.through_groups_of_one(ar, t, q).ok()?;
                        let kind = self.ref_value_kind(ar, t, q)?;
                        if matches!(kind, ValueKind::List | ValueKind::Point)
                            || self.names_a_list_value(ar, t, q)
                        {
                            return None;
                        }
                    }
                    // A boolean in it is no number (VALUES-1.4, #2854).
                    if !ar.booleans_in_math
                        && self.ref_value_kind(ar, t, q) == Some(ValueKind::Boolean)
                    {
                        let shown = written(&ar.ref_display(self.dast, q));
                        q = ar.mix_ref(
                            q,
                            &format!("`{shown}` holds a `<boolean>`, which is true or false, not a number. To count it as 1 or 0, write it there inside `<number convertBoolean>`"),
                        );
                    }
                    read.push(q);
                    toks.push(Token::Cell(q));
                }
            }
        }
        Some((toks, read))
    }

    /// For each entry of tuple text `nodes`, whether it holds an
    /// evaluation (`$$f(2)`): a value the current core computes and a drag
    /// can't write through, though inlined (ADR 0088) it may read as a
    /// literal. Empty when the text is no tuple.
    pub(in crate::compile) fn evaluated_entries(&self, nodes: &[NodeId]) -> Vec<bool> {
        let d = self.dast;
        let is_evaluation = |m: NodeId| d.kind(m) == NodeKind::Element && d.str(m) == "evaluate";
        if !nodes.iter().any(|&n| is_evaluation(n)) {
            return Vec::new();
        }
        let Ok((toks, macros)) = self.tokenize_math(nodes) else {
            return Vec::new();
        };
        let Some(entries) = expr::tuple_entries(&toks) else {
            return Vec::new();
        };
        let mut next = macros.into_iter();
        entries
            .iter()
            .map(|entry| {
                entry
                    .iter()
                    .filter(|tok| matches!(tok, Token::Cell(_)))
                    .fold(false, |any, _| {
                        next.next().is_some_and(is_evaluation) || any
                    })
            })
            .collect()
    }

    /// Evaluation `ev` (an `<evaluate>`, as a function macro `$$f(a, b)`
    /// is read) in math text planned from `scope`, inlined (ADR 0088): the
    /// formula of the `<function>` it names, read where the function
    /// sits, its references rebased to here, each of its variables
    /// replaced by the input in its place, all in parentheses; and the
    /// plans the tokens read. Only a plain formula is inlined: a
    /// `<function>` of literal variables with no domain, not interpolated,
    /// symbolic, whose formula reads numbers alone (a math it read could
    /// hold its variable). Anything else is refused, as the evaluation
    /// would have to be a leaf of the expression.
    fn inline_evaluation(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        ev: NodeId,
        depth: u32,
        binds: &Binds,
    ) -> Result<(Vec<Token>, Vec<RefId>)> {
        let d = self.dast;
        let refuse = |why: String| {
            Error::Unsupported(format!(
                "an evaluation inside math (`$$f(x)`, an <evaluate>) {why}: name an \
                 <evaluate> and write its value as a reference"
            ))
        };
        if depth >= MAX_INLINED_DEPTH {
            return Err(refuse(format!(
                "nested more than {MAX_INLINED_DEPTH} deep, or of a function that evaluates itself"
            )));
        }
        if let Some(a) = d
            .attrs(ev)
            .find(|&a| !matches!(d.attr_name(a), "function" | "input"))
        {
            return Err(refuse(format!("with '{}'", d.attr_name(a))));
        }
        let m = d
            .attr(ev, "function")
            .and_then(|a| self.single_macro(a))
            .ok_or_else(|| refuse("naming no function".into()))?;
        let path = self.plan_ref(ar, t, scope, m)?;
        let named = format!("${}", d.macro_display(m));
        let not_plain = |what: &str| refuse(format!("of {named}, {what}"));
        let (ft, fe) = match self.read_target(ar, t, path) {
            Some(target) if ar.refs[path.index()].prop.is_none() => target,
            _ => return Err(not_plain("which names no <function> by name")),
        };
        let row = &self.outlined(ft).elems[fe.index()];
        let fnode = row.node;
        if !row.component_type.plays(Role::Function)
            || !row.planned_as.plays(Role::Function)
            || row.cloned
            || fnode == NodeId::NONE
        {
            return Err(not_plain("which is no <function> written with a formula"));
        }
        // A module's attribute (ADR 0117): its formula as written is not
        // its value where a copy gives it other content.
        if self.declared_by_module(fnode) {
            return Err(not_plain("a module's attribute"));
        }
        for name in NOT_PLAIN_ATTRS {
            if d.attr_peek(fnode, name).is_some() {
                return Err(not_plain(&format!("a function with '{name}'")));
            }
        }
        if let Some(a) = d.attr_peek(fnode, "symbolic") {
            let text = self.attr_text(a);
            if !text.is_some_and(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "" | "true"))
            {
                return Err(not_plain("a function not symbolic"));
            }
        }
        // Its variables as written, else `x`.
        let vars: Vec<String> = match d
            .attr_peek(fnode, "variables")
            .or_else(|| d.attr_peek(fnode, "variable"))
        {
            Some(a) => self
                .attr_text(a)
                .ok_or_else(|| not_plain("whose variables are a reference"))?
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .collect(),
            None => vec!["x".into()],
        };
        if vars.is_empty() {
            return Err(not_plain("with no variable"));
        }
        // Its formula, read where it sits.
        let nodes: Vec<NodeId> = d
            .children(fnode)
            .iter()
            .copied()
            .filter(|&n| !self.is_not_content(n))
            .collect();
        if nodes.is_empty() {
            return Err(not_plain("which has no formula"));
        }
        let (ftoks, fmacros) = self.tokenize_math(&nodes)?;
        let inner = Some(Some(vars.clone()));
        let (ftoks, fplans) = {
            let around = Around::of(&ftoks);
            self.resolve_tokens_at(
                ar,
                ft,
                fe,
                &ftoks,
                &fmacros,
                depth + 1,
                &inner,
                false,
                around,
            )?
        };
        for &p in &fplans {
            if self.ref_value_kind(ar, ft, p) != Some(ValueKind::Number) {
                return Err(not_plain(&format!(
                    "whose formula reads {}, which is no number",
                    ar.ref_display(d, p)
                )));
            }
        }
        // A name the engine would split into letters, one a variable.
        if let Some(name) = ftoks.iter().find_map(|tok| match tok {
            Token::Ident(name)
                if !vars.contains(name)
                    && expr::Func::named(name).is_none()
                    && vars.iter().any(|v| name.contains(v.as_str())) =>
            {
                Some(name.clone())
            }
            _ => None,
        }) {
            return Err(not_plain(&format!(
                "whose formula writes '{name}', which holds a variable's letters"
            )));
        }
        // A free symbol of its formula stays free where it lands: the
        // variables of a function it lands in would capture it (`t + x`
        // inlined in a function of `x`), where the current core keeps
        // the two apart.
        let free = |tok: &Token| match tok {
            Token::Ident(name)
                if !vars.contains(name)
                    && expr::Func::named(name).is_none()
                    && expr::named_constant(name).is_none() =>
            {
                Some(name.clone())
            }
            _ => None,
        };
        let captured = match binds {
            None => None,
            Some(None) => ftoks.iter().find_map(free),
            Some(Some(names)) => ftoks
                .iter()
                .filter_map(free)
                .find(|name| names.contains(name)),
        };
        if let Some(name) = captured {
            return Err(not_plain(&format!(
                "whose formula's free symbol '{name}' the function it is in would take as \
                 its variable"
            )));
        }
        // Its references as read from here.
        let rebased = ar.refs[path.index()].hops > 0;
        let ftoks: Vec<Token> = ftoks
            .into_iter()
            .map(|tok| match tok {
                Token::Cell(p) if rebased => Token::Cell(self.rebase_ref(ar, path, 0, p)),
                other => other,
            })
            .collect();
        // Its inputs, each one expression.
        let a = d
            .attr(ev, "input")
            .ok_or_else(|| refuse(format!("of {named} at no input")))?;
        let entries = self.evaluation_inputs(
            ar,
            t,
            scope,
            ev,
            d.attr_children(a),
            vars.len(),
            depth,
            binds,
        )?;
        // One group of several given for several variables is no value
        // of them: a type mismatch, the blank (LISTS-1.7).
        if entries.len() != vars.len()
            && let [m] = d
                .attr_children(a)
                .iter()
                .copied()
                .filter(|&n| !(d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty()))
                .collect::<Vec<_>>()[..]
            && d.kind(m) == NodeKind::Macro
            && let Ok(g) = self.plan_ref(ar, t, scope, m)
            && self.group_of_several(ar, t, g).is_some()
        {
            let display = d.macro_display(m);
            let q = ar.mix_ref(
                g,
                &format!(
                    "`${display}` is a group of several values, not one: {named} takes one value for each of its variables"
                ),
            );
            return Ok((vec![Token::Cell(q)], vec![q]));
        }
        // Too few or too many, each one input whatever it is worth: a blank
        // there, with the count's diagnostic at the evaluation (LISTS-1.7,
        // DIAGNOSTICS-2.5, #5353). A list written gives as many as it holds;
        // one that may hold any number, or a conditional, a count this
        // can't say.
        let given: Option<usize> = (entries.iter())
            .map(|entry| match entry[..] {
                [Token::Cell(p)] if !self.one_input(ar, t, p) => self.list_written_len(ar, t, p),
                _ => (entry.iter())
                    .all(|tok| !matches!(tok, Token::Cell(p) if !self.one_input(ar, t, *p)))
                    .then_some(1),
            })
            .sum();
        if let Some(given) = given.filter(|&n| n != vars.len()) {
            let tuple = matches!(&entries[..], [one] if expr::tuple_entries(one).is_some());
            self.miscounted_evaluation(ar, ev, (given, tuple), vars.len());
            let nothing = ar.push_ref(RefPlan {
                then: None,
                hops: 0,
                steps: vec![Step::Nothing],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Spelled(format!("$${}", d.macro_display(m)).into()),
                node: ev,
            });
            return Ok((vec![Token::Cell(nothing)], vec![nothing]));
        }
        if entries.len() != vars.len() {
            return Err(refuse(format!(
                "of {named} at {} inputs, where it takes {}",
                entries.len(),
                vars.len()
            )));
        }
        let mut out = vec![Token::LParen];
        for tok in ftoks {
            match &tok {
                Token::Ident(name) if vars.contains(name) => {
                    let k = vars.iter().position(|v| v == name).expect("a variable");
                    out.push(Token::LParen);
                    out.extend(entries[k].iter().cloned());
                    out.push(Token::RParen);
                }
                _ => out.push(tok),
            }
        }
        out.push(Token::RParen);
        let plans = out
            .iter()
            .filter_map(|tok| match tok {
                Token::Cell(p) => Some(*p),
                _ => None,
            })
            .collect();
        Ok((out, plans))
    }

    /// Whether reference `p`, in an evaluation's input, is one input
    /// whatever its value is: no list, and nothing that may be none.
    fn one_input(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        matches!(
            self.ref_value_kind(ar, t, p),
            Some(ValueKind::Number | ValueKind::Math)
        ) && !self.names_a_list_value(ar, t, p)
    }

    /// `doenet-w0249` (LISTS-1.7) for evaluation `ev`, inlined in math,
    /// given `given` inputs, one of them alone a tuple where `tuple`, where
    /// its function takes `takes`: an error at a call, or at the `input` an
    /// `<evaluate>` writes, as for one that is not inlined.
    fn miscounted_evaluation(
        &self,
        ar: &mut Arenas,
        ev: NodeId,
        (given, tuple): (usize, bool),
        takes: usize,
    ) {
        let call = self.dast.call_written(ev);
        let at = call.is_none().then(|| "input".to_string());
        let (message, args) =
            crate::components::values::evaluate::argument_count_words(given, takes, tuple, call);
        let mut d = crate::diagnostics::Diagnostic::warning("doenet-w0249", Some(ev), message);
        d.args = crate::diagnostics::texts(args);
        d.kind = crate::diagnostics::Kind::Error;
        d.attribute = at;
        ar.report(d);
    }

    /// The inputs evaluation `ev`, inlined in math, writes (`nodes`, its
    /// `input`), planned from `scope`: split at its top-level commas (a
    /// function macro writes `input="a, b"`), else, for a function of
    /// several variables, at its top-level spaces (`input="x 0 1"`), as
    /// an `<evaluate>` reads its entries (ADR 0081). One tuple is one input
    /// (LISTS-1.7). Each entry is its tokens, planned.
    #[allow(clippy::too_many_arguments)]
    fn evaluation_inputs(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        ev: NodeId,
        nodes: &[NodeId],
        n_vars: usize,
        depth: u32,
        binds: &Binds,
    ) -> Result<Vec<Vec<Token>>> {
        let d = self.dast;
        let mut entries = split_input(d, nodes, false);
        if entries.len() == 1 && n_vars > 1 && !d.is_from_function_macro(ev) {
            let spaced = split_input(d, nodes, true);
            if spaced.len() == n_vars {
                entries = spaced;
            }
        }
        let mut out = Vec::with_capacity(entries.len());
        for entry in entries {
            let mut toks = Vec::new();
            let mut macros = Vec::new();
            for item in entry {
                match item {
                    InputItem::Text(text) => {
                        expr::tokenize(&text, &mut toks).map_err(|reason| Error::BadMath {
                            text: text.clone(),
                            reason,
                        })?;
                    }
                    InputItem::Node(n) => {
                        macros.push(n);
                        toks.push(Token::Cell(RefId::NONE));
                    }
                }
            }
            let (toks, _) = {
                let around = Around::of(&toks);
                self.resolve_tokens_at(
                    ar,
                    t,
                    scope,
                    &toks,
                    &macros,
                    depth + 1,
                    binds,
                    false,
                    around,
                )?
            };
            out.push(toks);
        }
        // A list (`$$f($l)`, `$$f(x, $l)`) is spread over several variables:
        // its entries, one an argument (LISTS-1.7), as many as the DoenetML
        // fixes (#5353), else, for one given alone, as many as are taken.
        if n_vars < 2 {
            return Ok(out);
        }
        let alone = (out.len() == 1).then_some(n_vars);
        let mut spread = Vec::with_capacity(out.len());
        for one in out {
            match one[..] {
                [Token::Cell(p)] if let Some(entries) = self.list_entry_refs(ar, t, p, alone) => {
                    spread.extend(entries.into_iter().map(|q| vec![Token::Cell(q)]));
                }
                _ => spread.push(one),
            }
        }
        Ok(spread)
    }

    /// `mt` parsed as one expression, its `$ref`s planned from `scope`,
    /// its text kept for the symbolic engine in case it is symbolic.
    pub(in crate::compile) fn parse_math_text(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        mt: &MathText,
    ) -> Result<ExprId> {
        let (toks, plans) = self.resolve_math(ar, t, scope, mt)?;
        // A reference naming whole a component a math reads as its `math`
        // (`Flags::math_in_math`): an atom or an ion, its symbol
        // (REFERENCES-2.2, #4654); a cell, its content read as math
        // (tabular.md, #4034).
        for &p in &plans {
            let plan = &ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
                continue;
            }
            if let Ok(Some(ty)) = self.ref_target_type(ar, t, p)
                && ty.def().default_prop.is_none()
                && ty.def().flags.math_in_math
                && let Some(prop) = RefProp::named(ty, "math")
            {
                ar.ref_mut(p).prop = Some(prop);
            }
        }
        // Each reference is an input of the operator the math lowers to,
        // which counts them in a byte (#3016).
        let leaves = toks.iter().filter(|t| matches!(t, Token::Cell(_))).count();
        if leaves > crate::limits::MAX_REFERENCES {
            return Err(Error::TooLarge(format!(
                "this math holds {leaves} references, more than the {} one math reads; split it into several maths",
                crate::limits::MAX_REFERENCES
            )));
        }
        let opts = mt.read.as_ref().and_then(|r| r.opts.clone());
        // A text read as LaTeX (VALUES-2.7): a reference, or an element
        // written in it (a `<text isLatex>`, #4336).
        let latex = opts.as_ref().is_some_and(|o| o.latex);
        // By the math's own settings, as if written there (#4049).
        let settings = match &opts {
            Some(o) => ar.text_read(self.dast, o),
            None => TextRead::default(),
        };
        for &p in &plans {
            let read = TextRead {
                latex: self.reads_latex(ar, t, p, latex),
                ..settings
            };
            if read != TextRead::default() {
                ar.text_reads.insert(p, read);
            }
        }
        // Text holding an evaluation is its inlined tokens (ADR 0088),
        // spelled for the engine as the compile reads them.
        // So is text holding a group of several, read as its content
        // (PLACEMENT-1.1): more leaves than references.
        // Read with options, an element that is one value (a `<math>`
        // inside) is its plan, as a reference is, in the text the engine
        // reads with them (#3473): every macro one plan, none inlined.
        let d = self.dast;
        let elements_are_plans = opts.is_some()
            && plans.len() == mt.macros.len()
            && !plans
                .iter()
                .any(|p| ar.group_refs.contains(p) || ar.inlined_refs.contains(p))
            && mt.macros.iter().all(|&m| {
                d.kind(m) != NodeKind::Element
                    || self.value_elem(t, m).is_some()
                    || !(d.str(m) == "evaluate" || splices_in_math(d, m))
            })
            && spliced(d, &mt.nodes)
                .iter()
                .filter(|&&n| matches!(d.kind(n), NodeKind::Macro | NodeKind::Element))
                .count()
                == plans.len();
        if !elements_are_plans
            && (mt
                .macros
                .iter()
                .any(|&m| self.dast.kind(m) == NodeKind::Element)
                || plans.iter().any(|p| ar.group_refs.contains(p))
                // A reference read as text it inlines (a group of text,
                // #3668): not one plan per reference written.
                || plans.len()
                    != mt
                        .macros
                        .iter()
                        .filter(|&&m| self.dast.kind(m) == NodeKind::Macro)
                        .count())
        {
            if opts.is_some() {
                return Err(Error::Unsupported(
                    "an evaluation inside math read with `format`, `splitSymbols` or \
                     `functionSymbols`"
                        .into(),
                ));
            }
            // A `<math>` keeps `mod(a, b)` as written here too, over the
            // values of the elements in it (`mod(<number>17</number>, 3)`),
            // as the current core does (CORE-REQUESTS row 190).
            if mt.read.is_some() && calls_kept_as_written(&toks) {
                let leaves = toks
                    .iter()
                    .filter_map(|t| match t {
                        Token::Cell(p) => Some(ar.arena.push(expr::Expr::Cell(*p))),
                        _ => None,
                    })
                    .collect();
                let id = ar.arena.push(expr::Expr::Written(leaves));
                ar.sym_text.insert(id, SymText::Spelled(spelled(&toks)));
                return Ok(id);
            }
            let id = self.parse_tokens(ar, &toks, mt.src())?;
            ar.sym_text.insert(id, SymText::Spelled(spelled(&toks)));
            return Ok(id);
        }
        // A LaTeX math that is one reference is the value it names, a
        // text read as LaTeX unless it says otherwise (VALUES-2.7).
        if latex && let [Token::Cell(_)] = toks.as_slice() {
            let id = self.parse_tokens(ar, &toks, mt.src())?;
            ar.sym_text.insert(id, SymText::Spelled(spelled(&toks)));
            return Ok(id);
        }
        let constant = plans.is_empty();
        // One item of a list's text (`variances="$a+1 $b"`) has not all the
        // references of its nodes: spelled as its tokens.
        let is_whole = mt.read.is_some()
            || spliced(d, &mt.nodes)
                .iter()
                .filter(|&&n| matches!(d.kind(n), NodeKind::Macro | NodeKind::Element))
                .count()
                == plans.len();
        let text = if is_whole {
            SymText::Nodes {
                nodes: mt.nodes.clone(),
                plans: plans.clone().into(),
                opts: opts.clone().map(Box::new),
            }
        } else {
            SymText::Spelled(spelled(&toks))
        };
        // A `<math>` keeps `mod(a, b)` as written, as the current core does
        // (`mod(17, 3)`, no number): the engine's to read; where a number
        // is read, it lowers (CORE-REQUESTS row 190).
        let keeps_as_written = mt.read.is_some() && calls_kept_as_written(&toks);
        let parsed = if keeps_as_written {
            Err(Error::BadMath {
                text: mt.src().text(self.dast),
                reason: "kept as written".into(),
            })
        } else {
            self.parse_tokens(ar, &toks, mt.src())
        };
        // Text too deep to parse is not handed to the engine, whose walks
        // recurse as deep.
        if let Err(Error::BadMath { reason, .. }) = &parsed
            && expr::is_too_deep(reason)
        {
            return parsed;
        }
        let id = match parsed {
            // Text read with options other than the default is the
            // engine's to read, but for a number as written (ADR 0083).
            // But a lone `-0`, which a number would show as 0: the engine
            // keeps it as written (#3479).
            Ok(id)
                if (opts.is_none() || matches!(ar.arena.get(id), expr::Expr::Num(_)))
                    && !matches!(toks[..], [Token::Op('-'), Token::Num(z)] if z == 0.0) =>
            {
                id
            }
            // Text this parser does not read but the symbolic engine does
            // (ADR 0041 decision 8, ADR 0083): a relation, `4 < x <= 5`; a
            // `<math>`'s own text, `\frac{x}{z}` as LaTeX, `x^()` with the
            // blank for its missing operand, with references in it but
            // for LaTeX, which spells none. Its leaves are its references.
            parsed => {
                let mut engine = crate::sym::Engine::new();
                let spelled = text.spell(self.dast);
                // A call to a function the engine does not read (`clamp`)
                // that does not parse is the author's error, not the
                // engine's text.
                let numeric_call = toks.windows(2).any(|w| {
                    matches!(&w[0], Token::Ident(f)
                        if expr::Func::named(f).is_some_and(|f| !f.engine_reads()))
                        && w[1] == Token::LParen
                });
                let reads = match mt.read {
                    Some(_) => {
                        !numeric_call && engine.reads(&spelled, text.opts().as_deref(), constant)
                    }
                    None => constant && engine.is_written(&spelled),
                };
                if !reads {
                    return Err(match parsed {
                        Err(e) if !latex => e,
                        // This core's limit, not the author's mistake.
                        _ if !constant => Error::Unsupported(format!(
                            "LaTeX math holding a reference ({})",
                            mt.src().text(self.dast)
                        )),
                        _ => Error::BadMath {
                            text: mt.src().text(self.dast),
                            reason: "the LaTeX does not parse".into(),
                        },
                    });
                }
                let leaves = plans
                    .iter()
                    .map(|&p| ar.arena.push(expr::Expr::Cell(p)))
                    .collect();
                ar.arena.push(expr::Expr::Written(leaves))
            }
        };
        ar.sym_text.insert(id, text);
        Ok(id)
    }

    /// Whether the text reference `p` names, read inside math read as
    /// LaTeX when `reader_latex`, is read as LaTeX (VALUES-2.7): a `.latex`
    /// property is; a type that reads `isLatex` (a `<text>`) with it
    /// written is as it says; any other text takes the reader's notation.
    pub(in crate::compile) fn reads_latex(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
        reader_latex: bool,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if let Some(rp) = plan.prop
            && let PropSel::At(PropAt::Position(i)) = rp.sel
            && rp.of.prop_defs().get(i).is_some_and(|def| {
                def.name == "latex"
                    || def.name == "value" && crate::components::values::text::holds_latex(rp.of)
            })
        {
            return true;
        }
        // One that doesn't say takes what it extends or copies (#4336).
        let mut at = self.read_target(ar, t, p);
        for _ in 0..8 {
            let Some((ct, e)) = at else { break };
            let el = &self.outlined(ct).elems[e.index()];
            let mut reads = el.component_type.def().attributes.iter();
            if !reads.any(|k| k.name == "isLatex") {
                break;
            }
            if let Some(a) = (self.dast).attr_peek(el.attr_node(self.dast, "isLatex"), "isLatex") {
                let written = self.attr_text(a).unwrap_or_default();
                return !written.trim().eq_ignore_ascii_case("false");
            }
            at = (el.extend)
                .filter(|q| ar.refs[q.index()].prop.is_none())
                .and_then(|q| self.read_target(ar, ct, q));
        }
        reader_latex
    }

    /// A `<math>`'s text parsed as the type outlining settled for it: one
    /// expression, or a tuple's entries.
    pub(in crate::compile) fn parse_math(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        (component_type, node): (ComponentType, NodeId),
        mt: &MathText,
    ) -> Result<ParsedMath> {
        if let Some(parts) = self.bracketed_lists(ar, t, scope, (component_type, node), mt)? {
            return Ok(parts);
        }
        // One expression; written as a tuple, the entries of a math that
        // holds them (ADR 0064 §1), unless it makes its tuples vectors or
        // intervals, which its one expression is made into.
        let entries = component_type.resolve_prop("entries").is_some()
            && !self.shapes_tuples(node)
            && expr::tuple_entries(mt.tokens())
                .is_some_and(|e| crate::components::values::math::holds_entries(e.len()));
        if !entries {
            return Ok(ParsedMath::Expr(self.parse_math_text(ar, t, scope, mt)?));
        }
        let (toks, _) = self.resolve_math(ar, t, scope, mt)?;
        let parts = expr::tuple_entries(&toks).expect("a tuple's entries, resolved");
        // A list among the entries, or in brackets in one, gives its items
        // there (LISTS-2.9), so how many entries the tuple has is the
        // build's to know: one expression. So is one with a blank a type
        // mismatch leaves beside values (`5 ＿ 1`), which shows as written.
        if parts
            .iter()
            .any(|part| {
                part.iter().any(|tok| {
                    matches!(tok, Token::Cell(p) if ar.list_brackets.contains_key(p)
                        && (self.names_a_list(ar, t, *p)
                            || self.names_a_list_value(ar, t, *p)
                            || self.names_a_collect(ar, t, *p)
                            || self.names_iterations(ar, t, *p, false)
                            || self.names_cases_with_a_list(ar, *p)))
                }) || (part.len() > 1
                    && part.iter().any(|tok| matches!(tok, Token::Cell(p) if ar.refs[p.index()].steps[..] == [Step::Nothing])))
            })
        {
            return Ok(ParsedMath::Expr(self.parse_math_text(ar, t, scope, mt)?));
        }
        let mut entries = Vec::with_capacity(parts.len());
        // The references in the entries before.
        let mut before = 0;
        for part in &parts {
            let id = match self.parse_tokens(ar, part, mt.src()) {
                // An entry with an operand missing (`(1+, 2)`) is one the
                // engine reads, with a blank there, in the whole.
                Err(Error::BadMath { reason, .. })
                    if reason == crate::compile::ir::lower::MISSING =>
                {
                    return Ok(ParsedMath::Expr(self.parse_math_text(ar, t, scope, mt)?));
                }
                // LaTeX the engine reads, over its references.
                Err(_) if part.iter().any(|tok| matches!(tok, Token::Latex(_))) => {
                    let opts = mt.read.as_ref().and_then(|r| r.opts.clone());
                    if !crate::sym::Engine::new().reads(&spelled(part), opts.as_ref(), false) {
                        return Ok(ParsedMath::Expr(self.parse_math_text(ar, t, scope, mt)?));
                    }
                    let leaves = (part.iter())
                        .filter_map(|tok| match tok {
                            Token::Cell(p) => Some(ar.arena.push(expr::Expr::Cell(*p))),
                            _ => None,
                        })
                        .collect();
                    ar.arena.push(expr::Expr::Written(leaves))
                }
                parsed => parsed?,
            };
            // A symbolic entry is read by its text, spelled as the compile
            // reads it, with the math's settings; its references that are
            // function symbols by their place in it.
            let text = spelled(part);
            let named = (part.iter())
                .filter(|tok| matches!(tok, Token::Cell(_)))
                .count() as u32;
            let text = match mt.read.as_ref().and_then(|r| r.opts.clone()) {
                Some(mut opts) => {
                    opts.ref_functions = (opts.ref_functions.iter())
                        .filter_map(|&i| i.checked_sub(before).filter(|&i| i < named))
                        .collect();
                    SymText::SpelledAs(text, Box::new(opts))
                }
                None => SymText::Spelled(text),
            };
            before += named;
            ar.sym_text.insert(id, text);
            entries.push(id);
        }
        if !expr::names_anything(mt.tokens()) {
            let whole = self.parse_math_text(ar, t, scope, mt)?;
            return Ok(ParsedMath::Held(whole, entries));
        }
        Ok(ParsedMath::Entries(entries))
    }

    /// A `<math>` written as brackets of several parts, one at least a
    /// list (`($l, x)`), each part apart: the list gives its items there,
    /// and a value beside it is held where it stands (LISTS-2.9,
    /// INTERACTION-1.3). None for any other, and for one read with settings
    /// its one expression takes (vectors, intervals, assumptions, a value
    /// for the blank).
    fn bracketed_lists(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        (component_type, node): (ComponentType, NodeId),
        mt: &MathText,
    ) -> Result<Option<ParsedMath>> {
        if component_type.resolve_prop("entries").is_none()
            || self.shapes_tuples(node)
            || (node != NodeId::NONE
                && ["assumptions", "valueOnBlank"]
                    .iter()
                    .any(|a| self.dast.attr_peek(node, a).is_some()))
            || mt.macros.is_empty()
            || expr::bracket_parts(mt.tokens()).is_none_or(|(_, parts)| parts.len() < 2)
        {
            return Ok(None);
        }
        // Looked at first, and dropped where no part is a list.
        let n = ar.refs.len();
        let warned = ar.warnings.len();
        let (toks, _) = self.resolve_math(ar, t, scope, mt)?;
        let parts = expr::bracket_parts(&toks);
        let list_of = |ar: &Arenas, part: &[Token]| match part {
            [Token::Cell(p)]
                if self.names_a_list_anywhere(ar, t, *p)
                    || self.names_a_collect(ar, t, *p)
                    || self.names_cases_with_a_list(ar, *p)
                    || self.names_live_list(ar, t, *p)
                    || self.names_a_list_math(ar, t, *p)
                    // Points: a list of them, a shape's.
                    || matches!(self.array_items_of_plan(ar, t, *p), Ok(Some(_))) =>
            {
                Some(*p)
            }
            _ => None,
        };
        let Some((brackets, parts)) =
            parts.filter(|(_, parts)| parts.iter().any(|part| list_of(ar, part).is_some()))
        else {
            ar.truncate_refs(n);
            ar.warnings.truncate(warned);
            return Ok(None);
        };
        let mut out = Vec::with_capacity(parts.len());
        for part in &parts {
            let list = list_of(ar, part);
            let id = self.parse_tokens(ar, part, mt.src())?;
            ar.sym_text.insert(id, SymText::Spelled(spelled(part)));
            out.push(match list {
                Some(p) => {
                    // Read apart, it is the list of its items, which the
                    // brackets' operator joins.
                    ar.list_brackets.remove(&p);
                    BracketPart::List(p, id)
                }
                None => BracketPart::Value(id),
            });
        }
        Ok(Some(ParsedMath::Bracketed(brackets, out)))
    }

    /// Whether plan `p` names what a conditional shows, a list in one case.
    fn names_cases_with_a_list(&self, ar: &Arenas, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        plan.entries.is_empty()
            && matches!(plan.steps.last(), Some(Step::Iface(cid, path))
                if path.is_empty() && self.a_case_holds_a_list(*cid))
    }

    /// Whether plan `p` names, whole, a list whose length changes (ADR 0041
    /// decision 2): a `<sequence length="$n"/>`, a sampler's draws, what a
    /// repeat's iterations hold.
    fn names_live_list(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() {
            return false;
        }
        // Through an iteration (`$o[2].r`), a repeat or a list input in it.
        let Some((rt, re)) = self.static_target(ar, t, p) else {
            return self.names_what_holds_several(ar, t, p);
        };
        let el = self.elem(rt, re);
        match plan.prop {
            None => {
                el.component_type.live_len().is_some() || matches!(el.body, Body::Repeat { .. })
            }
            // A repeat whose iterations each hold several, read as their
            // products (ADR 0136).
            Some(prop) => {
                matches!(el.body, Body::Repeat { .. })
                    && RefProp::named(el.component_type, "products") == Some(prop)
            }
        }
    }

    /// Whether the `<math>` at `node` makes its tuples vectors or
    /// intervals (`createVectors`, `createIntervals`), so holds no entries
    /// of its own: its value is one expression, shaped.
    pub(in crate::compile) fn shapes_tuples(&self, node: NodeId) -> bool {
        node != NodeId::NONE
            && (self.attr_flag(node, "createVectors") || self.attr_flag(node, "createIntervals"))
    }

    /// Math text written as intervals, `[a, b)` (ADR 0049), one after
    /// another (`(-4, 2] [1, 3)`, a domain per variable, ADR 0081): each
    /// one's endpoints planned from `scope` and whether each end is
    /// closed. `None` when the text is not such intervals of two endpoints
    /// each (a reference to one, anything else), which the planner warns
    /// about.
    pub(in crate::compile) fn plan_intervals(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<Option<Vec<IntervalAttr>>> {
        let d = self.dast;
        // The text as tokens, `∞` spelled as a word, its brackets kept.
        let mut toks = Vec::new();
        let mut macros = Vec::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    if interval_tokens(d.str(n), &mut toks).is_err() {
                        return Ok(None);
                    }
                }
                NodeKind::Macro => {
                    macros.push(n);
                    toks.push(Token::Cell(RefId::NONE));
                }
                NodeKind::Element if self.is_presentation_child(n) => {}
                _ => return Ok(None),
            }
        }
        let (toks, _) = self.resolve_tokens(ar, t, scope, &toks, &macros)?;
        self.intervals_of_tokens(ar, &toks, MathSrc(nodes))
    }

    /// [`Self::plan_intervals`] of tokens, each reference planned; `src` is
    /// for the error.
    pub(in crate::compile) fn intervals_of_tokens(
        &self,
        ar: &mut Arenas,
        toks: &[Token],
        src: MathSrc<'_>,
    ) -> Result<Option<Vec<IntervalAttr>>> {
        // Each interval: an opening bracket, its text, and the bracket that
        // closes it, which need not match (`[1, 2)`).
        let mut groups: Vec<(bool, &[Token], bool)> = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            let lo_closed = match &toks[i] {
                Token::LParen => false,
                Token::Open('[') => true,
                _ => return Ok(None),
            };
            let start = i + 1;
            let mut depth = 0usize;
            let mut end = None;
            for (j, tok) in toks.iter().enumerate().skip(i) {
                if tok.opens() {
                    depth += 1;
                } else if tok.closes() {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(j);
                        break;
                    }
                }
            }
            let Some(end) = end else {
                return Ok(None);
            };
            let hi_closed = match &toks[end] {
                Token::RParen => false,
                Token::Close(']') => true,
                _ => return Ok(None),
            };
            groups.push((lo_closed, &toks[start..end], hi_closed));
            i = end + 1;
        }
        if groups.is_empty() {
            return Ok(None);
        }
        let mut endpoint = |toks: &[Token]| -> Result<Source> {
            Ok(match infinite_end(toks) {
                Some(end) => Source::constant(end),
                None => {
                    let id = self.parse_tokens(ar, toks, src)?;
                    // Its text for the engine, for a reader that keeps it
                    // as written (ADR 0043) and evaluates it.
                    ar.sym_text.insert(id, SymText::Spelled(spelled(toks)));
                    self.plan_from_expr(ar, id)
                }
            })
        };
        let mut out = Vec::with_capacity(groups.len());
        for (lo_closed, inner, hi_closed) in groups {
            let [lo, hi] = &expr::split_top(inner, &Token::Comma)[..] else {
                return Ok(None);
            };
            out.push(IntervalAttr {
                lo: endpoint(lo)?,
                hi: endpoint(hi)?,
                lo_closed,
                hi_closed,
            });
        }
        Ok(Some(out))
    }

    /// Parse math tokens into the arena; `src` is for the error.
    pub(in crate::compile) fn parse_tokens(
        &self,
        ar: &mut Arenas,
        toks: &[Token],
        src: MathSrc<'_>,
    ) -> Result<ExprId> {
        let _s = crate::trace::tally("parse");
        crate::compile::ir::lower::parse(toks, &mut ar.arena).map_err(|reason| {
            let mut text = src.text(self.dast);
            // Text too deep to read is long: its start says which it is.
            if expr::is_too_deep(&reason)
                && let Some((cut, _)) = text.char_indices().nth(40)
            {
                text.truncate(cut);
                text.push('…');
            }
            Error::BadMath { text, reason }
        })
    }
}

impl SourceReader<'_> {
    /// What the conditional reference `p`, planned from `t`, names bare
    /// stands for, every case holding one component of types that join:
    /// the shown case's (CHOICES-1.8, #3015). None for anything else.
    pub(in crate::compile) fn shown_by_choice(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        let (rt, re) = self.read_target(ar, t, p)?;
        if !matches!(self.outlined(rt).elems[re.index()].body, Body::Choice(c) if self.choice(c).reactive)
        {
            return None;
        }
        self.stand_in_plan(ar, t, p)
            .or_else(|| self.cases_in_math(ar, t, p))
    }

    /// What a setting of words reads through reference `p`, planned from
    /// `t`: of a conditional, the text or the boolean its case shows, none
    /// while it shows none (CHOICES-1.8, #5713); else `p`.
    pub(in crate::compile) fn word_shown(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> RefId {
        if !self.names_reactive_choice(ar, t, p) {
            return p;
        }
        let words = [Some(ValueKind::Text), Some(ValueKind::Boolean)];
        match self.shown_by_choice(ar, t, p) {
            Some(q) if words.contains(&self.ref_value_kind(ar, t, q)) => q,
            _ => p,
        }
    }

    /// Whether reference `p`, planned from `t`, names a conditional whole.
    pub(in crate::compile) fn names_reactive_choice(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && self.read_target(ar, t, p).is_some_and(|(rt, re)| {
                matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re)
                    && matches!(self.outlined(rt).elems[re.index()].body,
                        Body::Choice(c) if self.choice(c).reactive)
            })
    }

    /// `source`, given to an attribute read from `t`, or `default` while
    /// it is one reference to a conditional with no else that shows nothing:
    /// the attribute is then read as not written (ATTRIBUTES-1.2, #5716). A
    /// change still goes to what it references (ATTRIBUTES-2.2).
    pub(in crate::compile) fn or_default(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        source: Source,
        default: Arg,
    ) -> Source {
        match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
                if self.shows_nothing_at_times(ar, t, p) =>
            {
                let shown = Arg::Ref(self.word_shown(ar, t, p), Sel::Whole);
                Source::op(OpSpec::NanTo, vec![shown, default])
            }
            source => source,
        }
    }

    /// Whether `p`, planned from `t`, names a conditional with no else, or
    /// something in one by its name.
    pub(in crate::compile) fn shows_nothing_at_times(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let no_else = |cid: ChoiceId| {
            let def = self.choice(cid);
            def.reactive && def.conditions.last().is_some_and(|c| c.is_some())
        };
        let plan = &ar.refs[p.index()];
        plan.steps
            .iter()
            .any(|s| matches!(s, Step::Iface(cid, _) if no_else(*cid)))
            || self.read_target(ar, t, p).is_some_and(|(rt, re)| {
                match self.outlined(rt).elems[re.index()].body {
                    Body::Choice(cid) => no_else(cid),
                    _ => false,
                }
            })
    }

    /// Whether the document has a conditional of words alone.
    pub(in crate::compile) fn has_word_cases(&self) -> bool {
        !self.settled.word_cases.is_empty()
    }

    /// Whether choice `cid` is one of them.
    pub(in crate::compile) fn of_words_alone(&self, cid: ChoiceId) -> bool {
        self.settled.word_cases.contains(&cid)
    }

    /// The conditional of words alone reference `p`, planned from `t`,
    /// names whole ([`Settled::word_cases`]).
    pub(in crate::compile) fn names_word_cases(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ChoiceId> {
        if self.settled.word_cases.is_empty() || !self.names_reactive_choice(ar, t, p) {
            return None;
        }
        let (rt, re) = self.read_target(ar, t, p)?;
        match self.outlined(rt).elems[re.index()].body {
            Body::Choice(cid) => self.settled.word_cases.contains(&cid).then_some(cid),
            _ => None,
        }
    }

    /// Whether reference `p`, planned from `t`, names whole a conditional
    /// of words alone that has no else.
    pub(in crate::compile) fn words_at_times(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        self.names_word_cases(ar, t, p).is_some_and(|cid| {
            self.choice(cid)
                .conditions
                .last()
                .is_some_and(|c| c.is_some())
        })
    }

    /// The math the case shown writes, of the conditional of words alone
    /// `p` names.
    fn word_cases_math(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> Option<RefId> {
        self.names_word_cases(ar, t, p)?;
        self.cases_in_math(ar, t, p)
    }

    /// The formula of the function the case shown holds, the blank for one
    /// with none, of the conditional `p` names bare, with an else, each of its
    /// cases holding a function (VALUES-1.2, #5205). A function made of it
    /// reads the function itself from this ([`Self::function_of_a_case`]).
    fn function_cases_in_math(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> Option<RefId> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, re) = self.read_target(ar, t, p)?;
        if !matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re) {
            return None;
        }
        let Body::Choice(cid) = self.outlined(rt).elems[re.index()].body else {
            return None;
        };
        self.holds_functions(cid)
            .then(|| self.case_values(ar, p, cid))?
    }

    /// Whether choice `cid` is a conditional each of whose cases holds one
    /// `<function>`.
    fn holds_functions(&self, cid: ChoiceId) -> bool {
        let def = self.choice(cid);
        def.reactive
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| {
                self.one_elem(b).is_some_and(|x| {
                    self.outlined(b).elems[x.index()].component_type.tag() == "function"
                })
            })
    }

    /// The variables the function `p` is the formula of writes, where a
    /// conditional's case holds it ([`Self::function_of_a_case`]): the ones
    /// every case's writes. Refused where one has several and another writes
    /// others, whose places would not be the same (#5205).
    pub(in crate::compile) fn case_variables(
        &self,
        ar: &Arenas,
        p: RefId,
    ) -> Result<Option<Vec<String>>> {
        let Some(Step::Iface(cid, path)) = ar.refs[p.index()].steps.last() else {
            return Ok(None);
        };
        if !path.is_empty() || !self.holds_functions(*cid) {
            return Ok(None);
        }
        let mut of_cases = (self.choice(*cid).branches.iter()).map(|&b| {
            self.one_elem(b)
                .and_then(|x| self.written_function_variables(b, x))
        });
        let first = of_cases.next().flatten();
        let several = |names: &Option<Vec<String>>| names.as_ref().is_some_and(|n| n.len() > 1);
        let mut differ = false;
        let mut any = several(&first);
        for names in of_cases {
            differ |= names != first;
            any |= several(&names);
        }
        match (differ, any) {
            (true, true) => Err(Error::Unsupported(
                "a function of a conditional whose cases hold functions of different variables"
                    .into(),
            )),
            (true, false) => Ok(None),
            _ => Ok(first),
        }
    }

    /// Of `p`, the formula of the function a conditional's case shown holds:
    /// that function, read by its props alone, and the conditional
    /// (function.from-function, #5205). None for any other reference.
    pub(in crate::compile) fn function_of_a_case(
        &self,
        ar: &mut Arenas,
        p: RefId,
    ) -> Option<(RefId, RefId)> {
        let plan = &ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        if !path.is_empty()
            || plan.prop.is_none()
            || !plan.entries.is_empty()
            || !self.holds_functions(*cid)
        {
            return None;
        }
        let mut function = plan.clone();
        function.prop = None;
        let mut conditional = function.clone();
        conditional.steps.pop();
        let function = ar.push_ref(function);
        ar.evaluated_refs.insert(function);
        Some((function, ar.push_ref(conditional)))
    }

    /// The conditional reference `p`, planned from `t`, names bare, with
    /// no else and every case holding one element of types that join:
    /// the shown case's value, read through its interface by its default
    /// prop (no whole component, ADR 0076 §5, amended).
    pub(in crate::compile) fn cases_in_math(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, re) = self.read_target(ar, t, p)?;
        let Body::Choice(cid) = self.outlined(rt).elems[re.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        // Of a math or a text in each case: the math made in each, which
        // reads the text as a math (#5017).
        if matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re)
            && let Some(id) =
                (self.settled.made_in_branches).id(cid, |of| matches!(of, MadeFor::Math))
        {
            let ty = ComponentType::from_tag("math")?;
            let mut q = plan.clone();
            q.steps.push(Step::Iface(cid, Box::new([id])));
            q.prop = Some(RefProp::of(ty, ty.default_sel()?));
            return Some(ar.push_ref(q));
        }
        if !matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re)
            || !def.reactive
            || def.branches.is_empty()
            || def.conditions.last().is_none_or(|c| c.is_none())
            || !def.branches.iter().all(|&b| self.one_elem(b).is_some())
        {
            return None;
        }
        self.case_values(ar, p, cid)
    }

    /// The value of what the case shown holds, of conditional `cid`, which
    /// `p` names: its default prop, read through its interface.
    fn case_values(&self, ar: &mut Arenas, p: RefId, cid: ChoiceId) -> Option<RefId> {
        let ty = self.branches_type(&self.choice(cid).branches)?;
        let sel = ty.default_sel()?;
        let mut q = ar.refs[p.index()].clone();
        q.steps.push(Step::Iface(cid, Box::new([])));
        q.prop = Some(RefProp::of(ty, sel));
        Some(ar.push_ref(q))
    }

    /// The picks of select element `n`, written where a value is read in
    /// template `t`, when it picks a literal number of options, more than
    /// one, each holding one component.
    pub(in crate::compile) fn written_select_picks(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        n: NodeId,
    ) -> Option<Vec<RefId>> {
        if self.dast.kind(n) != NodeKind::Element || self.dast.str(n) != "select" {
            return None;
        }
        let x = self.value_elem(t, n)?;
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        if self.choice(cid).num_to_select.is_none() {
            let r = *self.settled.pick_repeats.get(&(t, x))?;
            let mut q = RefPlan::made(
                0,
                vec![Step::Elem(r)],
                None,
                RefDisplay::Spelled("<select>".into()),
            );
            q.node = n;
            return Some(vec![ar.push_ref(q)]);
        }
        let k = self.choice(cid).num_to_select.filter(|&k| k > 1)?;
        if self.option_types(cid).iter().any(Option::is_none) {
            return None;
        }
        Some(
            (1..=k)
                .map(|i| {
                    let mut steps = vec![
                        Step::Elem(x),
                        Step::Item(
                            crate::components::Collection::Picks,
                            IndexPlan::constant(i64::from(i)),
                        ),
                    ];
                    self.join_pick(t, &mut steps);
                    ar.push_ref(RefPlan {
                        then: None,
                        hops: 0,
                        steps,
                        prop: None,
                        entries: Vec::new(),
                        display: RefDisplay::Spelled("<select>".into()),
                        node: n,
                    })
                })
                .collect(),
        )
    }

    /// The select macro `m` names whole, planned from `scope` of `t`, when
    /// it may pick other than one.
    pub(in crate::compile) fn several_picks(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<RefId> {
        if self.dast.kind(m) != NodeKind::Macro || self.dast.macro_ends_in_index(m) {
            return None;
        }
        let (p, cid) = self.plan_whole_select(ar, t, scope, m)?;
        (self.choice(cid).num_to_select != Some(1)).then_some(p)
    }

    /// Whether reference `p`, planned from `t`, names a repeat whole: a
    /// list, whatever its count (LISTS-1.2).
    fn names_a_repeat(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        plan.entries.is_empty()
            && self.read_target(ar, t, p).is_some_and(|(rt, re)| {
                let el = &self.outlined(rt).elems[re.index()];
                let ty = el.component_type;
                // One value built as a repeat, a matrix input's matrix over
                // its rows of boxes, is no list.
                let one = ty.default_prop().is_some_and(|d| {
                    ty.prop_type(d).and_then(|p| p.value_kind()) != Some(ValueKind::List)
                });
                matches!(el.body, Body::Repeat { .. })
                    && !one
                    && match plan.prop {
                        None => true,
                        // The property a bare reference reads.
                        Some(_) => {
                            el.name != StrId::NONE
                                && plan.node != NodeId::NONE
                                && self.dast.macro_path(plan.node).last() == Some(&el.name)
                        }
                    }
            })
    }

    /// Whether an option of select `cid` holds text of its own.
    pub(in crate::compile) fn options_hold_text(&self, cid: ChoiceId) -> bool {
        self.choice(cid).branches.iter().any(|&b| {
            self.outlined(b).children.iter().any(
                |c| matches!(c, Child::Text(s) if !self.dast.strings.get(*s).trim().is_empty()),
            )
        })
    }

    /// The picks of the select macro `m` names whole, planned from
    /// `scope` of `t`, when it picks a literal number of options, more
    /// than one, each holding one component: a reference to each pick.
    pub(in crate::compile) fn select_picks(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<Vec<RefId>> {
        if self.dast.kind(m) != NodeKind::Macro || self.dast.macro_ends_in_index(m) {
            return None;
        }
        let (p, cid) = self.plan_whole_select(ar, t, scope, m)?;
        self.picks_of(ar, t, p, cid)
    }

    /// The picks of the select that reference `p` of template `t` names
    /// whole ([`Self::select_picks`]).
    pub(in crate::compile) fn picks_written(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<Vec<RefId>> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        let (rt, _) = self.read_target(ar, t, p).filter(|&(_, e)| e == x)?;
        let Body::Choice(cid) = self.elem(rt, x).body else {
            return None;
        };
        if self.choice(cid).reactive || self.options_hold_text(cid) {
            return None;
        }
        self.picks_of(ar, t, p, cid)
    }

    /// The first pick of select `cid`, which `p` names whole, when only the
    /// check knows how many it picks and each option holds one list: picks
    /// that can't be items of a list, whose error is at the first
    /// (LISTS-2.11).
    pub(in crate::compile) fn first_listed_pick(
        &self,
        ar: &mut Arenas,
        p: RefId,
        cid: ChoiceId,
    ) -> Option<RefId> {
        let types = self.option_types(cid);
        let lists = |ty: &Option<ComponentType>| {
            ty.is_some_and(|ty| ty.entry_row().is_some() || ty.lists_items())
        };
        if self.choice(cid).num_to_select.is_some() || !types.iter().all(lists) {
            return None;
        }
        let mut q = ar.refs[p.index()].clone();
        q.steps.push(Step::Item(
            crate::components::Collection::Picks,
            IndexPlan::constant(1),
        ));
        Some(ar.push_ref(q))
    }

    /// A reference to each pick of select `cid`, which `p` names whole, when
    /// it picks a literal number of options, more than one, each holding one
    /// component. Of a count only the check knows, one reference, to the
    /// repeat over its picks.
    fn picks_of(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        cid: ChoiceId,
    ) -> Option<Vec<RefId>> {
        // As many as only the check knows: the repeat over them (#4531).
        if self.choice(cid).num_to_select.is_none() {
            let plan = &ar.refs[p.index()];
            let &Step::Elem(x) = plan.steps.last()? else {
                return None;
            };
            let at = self.read_target(ar, t, p).filter(|at| at.1 == x)?;
            let r = *self.settled.pick_repeats.get(&at)?;
            let mut q = plan.clone();
            *q.steps.last_mut()? = Step::Elem(r);
            return Some(vec![ar.push_ref(q)]);
        }
        let n = self.choice(cid).num_to_select.filter(|&n| n > 1)?;
        if self.option_types(cid).iter().any(Option::is_none) {
            return None;
        }
        let at = self.ref_target(ar, t, p).ok()?.1?.0;
        let base = ar.refs[p.index()].clone();
        Some(
            (1..=n)
                .map(|k| {
                    let mut q = base.clone();
                    q.steps.push(Step::Item(
                        crate::components::Collection::Picks,
                        IndexPlan::constant(i64::from(k)),
                    ));
                    self.join_pick(at, &mut q.steps);
                    ar.push_ref(q)
                })
                .collect(),
        )
    }

    /// What the group reference `p`, planned from `t`, names stands for
    /// when it holds one reference and nothing else: that reference,
    /// planned where it is written. Within one template only.
    pub(in crate::compile) fn group_of_one_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.hops != 0 {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        if plan.steps.len() != 1 {
            return None;
        }
        let el = &self.outlined(t).elems[x.index()];
        if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
            return None;
        }
        let id = self.lone_ref(t, &el.children)?;
        let node = self.outlined(t).ref_children[id.index()].node;
        let q = self.plan_ref(ar, t, x, node).ok()?;
        (ar.refs[q.index()].hops == 0).then_some(q)
    }

    /// Reference `p` of template `t`, or, where it names a group that holds
    /// one reference and nothing else, that reference as read from `t`, and
    /// so on through the groups it names. A response not made yet is the
    /// error; another reference in error leaves the group.
    pub(in crate::compile) fn through_groups_of_a_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        mut p: RefId,
    ) -> Result<RefId> {
        for _ in 0..64 {
            let plan = &ar.refs[p.index()];
            let hops = plan.hops;
            if plan.prop.is_some() || !plan.entries.is_empty() {
                break;
            }
            // An iteration whole, by an index written, is the one component
            // it holds.
            if let Some(Step::Iter(_)) = plan.steps.last() {
                if !plan
                    .steps
                    .iter()
                    .all(crate::compile::read::refs::written_step)
                {
                    break;
                }
                let Some((_, x)) = self.target_in_iterations(ar, t, p) else {
                    break;
                };
                let mut plan = ar.refs[p.index()].clone();
                plan.steps.push(Step::Elem(x));
                p = ar.push_ref(plan);
                continue;
            }
            let Some(&Step::Elem(mut x)) = plan.steps.last() else {
                break;
            };
            // By names alone, or after an iteration or a pick (`$r[2].g`).
            let by_names = plan.steps.iter().all(|s| matches!(s, Step::Elem(_)));
            let rt = match by_names {
                true => self.template_up(t, hops),
                false => match self.ref_target(ar, t, p) {
                    Ok((_, Some((rt, at)))) if at == x => rt,
                    _ => break,
                },
            };
            // A group of one stands for it.
            while let Some(k) = self.one_held(rt, x) {
                x = k;
            }
            let el = &self.outlined(rt).elems[x.index()];
            if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
                break;
            }
            let Some(id) = self.lone_ref(rt, &el.children) else {
                break;
            };
            p = match self.ref_in_group(ar, p, (rt, x), id) {
                Ok(Some(q)) => q,
                Err(error @ Error::NoResponse(_)) => return Err(error),
                Ok(None) | Err(_) => break,
            };
        }
        Ok(p)
    }

    /// Reference `id` written in group `x` of template `rt`, which `p`
    /// names, as read from where `p` is. None where it can't be read from
    /// there.
    fn ref_in_group(
        &self,
        ar: &mut Arenas,
        p: RefId,
        (rt, x): (TemplateId, ElemId),
        id: RefChildId,
    ) -> Result<Option<RefId>> {
        let node = self.outlined(rt).ref_children[id.index()].node;
        let q = self.plan_ref(ar, rt, x, node)?;
        let from = &ar.refs[p.index()];
        let hops = from.hops;
        if !from.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            let plan = read_from_the_end(from, &ar.refs[q.index()]);
            return Ok(plan.map(|plan| ar.push_ref(plan)));
        }
        if hops == 0 {
            return Ok(Some(q));
        }
        let mut plan = ar.refs[q.index()].clone();
        plan.hops += hops;
        Ok(Some(ar.push_ref(plan)))
    }

    /// Child `c` of the group of several that `p` names
    /// ([`Self::group_of_several`]), a component or a reference, as read
    /// from where `p` is.
    pub(in crate::compile) fn part_of_group(
        &self,
        ar: &mut Arenas,
        p: RefId,
        at: (TemplateId, ElemId),
        c: &Child,
    ) -> Option<RefId> {
        match *c {
            Child::Elem(x) => {
                let mut through = ar.refs[p.index()].clone();
                through.steps.push(Step::Elem(x));
                Some(ar.push_ref(through))
            }
            Child::Macro(id) => self.ref_in_group(ar, p, at, id).ok()?,
            Child::Text(_) => None,
        }
    }

    /// Reference `p` of template `t`, or, where it ends at the pick of a
    /// select that picks one, not by a reader, among options that each hold
    /// one component, what that pick shows (CHOICES-1.8, #5015): read
    /// through the one option, or, where every option holds one reference
    /// to the same component and nothing else, that reference as read from
    /// `t`. And so on through the picks and groups that names.
    pub(in crate::compile) fn through_picks_of_one(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        mut p: RefId,
    ) -> Result<RefId> {
        for _ in 0..16 {
            p = self.through_groups_of_a_ref(ar, t, p)?;
            let plan = ar.refs[p.index()].clone();
            if plan.prop.is_some() || !plan.entries.is_empty() {
                break;
            }
            let n = plan.steps.len();
            let [.., Step::Elem(x), Step::Item(Collection::Picks, ref ip)] = plan.steps[..] else {
                break;
            };
            if ip.constant_value() != Some(1) {
                break;
            }
            // The select's template: through the options read so far.
            let mut st = self.template_up(t, plan.hops);
            let mut plain = true;
            for s in &plan.steps[..n - 1] {
                match s {
                    Step::Elem(_) | Step::Item(Collection::Picks, _) => {}
                    Step::InOption(b) => {
                        st = *b;
                        plain = false;
                    }
                    _ => return Ok(p),
                }
            }
            let Body::Choice(cid) = self.outlined(st).elems[x.index()].body else {
                break;
            };
            let def = self.choice(cid);
            if def.reactive || def.num_to_select != Some(1) || def.branches.is_empty() {
                break;
            }
            // One option holding one component: that component, read
            // through the option.
            // Only a choice there: a plain component is the pick the select
            // already stands for, its `hide` the select's.
            if let [b] = def.branches[..]
                && let Some(y) = self.one_elem(b)
                && matches!(self.outlined(b).elems[y.index()].body, Body::Choice(_))
            {
                let mut q = plan.clone();
                q.steps.push(Step::InOption(b));
                q.steps.push(Step::Elem(y));
                // A select there that picks one: its pick, read on.
                let inner = match self.outlined(b).elems[y.index()].body {
                    Body::Choice(c) => {
                        let d = self.choice(c);
                        !d.reactive && d.num_to_select == Some(1)
                    }
                    _ => false,
                };
                if inner {
                    q.steps
                        .push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
                }
                p = ar.push_ref(q);
                if inner {
                    continue;
                }
                break;
            }
            // A reference in an option is read from the option's template,
            // which a path through options doesn't reach.
            if !plain {
                break;
            }
            // Each option one reference to the same component.
            let mut same: Option<RefPlan> = None;
            let mut all = true;
            for &b in &def.branches {
                let read = self.option_ref(ar, b).and_then(|qp| {
                    (qp.hops >= 1
                        && qp.prop.is_none()
                        && qp.entries.is_empty()
                        && qp.steps.iter().all(|s| match s {
                            Step::Elem(_) => true,
                            Step::Item(Collection::Picks, ix) => ix.constant_value().is_some(),
                            _ => false,
                        }))
                    .then_some(qp)
                });
                match (read, &same) {
                    (Some(qp), None) => same = Some(qp),
                    (Some(qp), Some(s)) if qp.hops == s.hops && qp.steps == s.steps => {}
                    _ => {
                        all = false;
                        break;
                    }
                }
            }
            let (true, Some(mut q)) = (all, same) else {
                break;
            };
            // Read from the option, one level below the select's template.
            q.hops = q.hops - 1 + plan.hops;
            p = ar.push_ref(q);
        }
        Ok(p)
    }

    /// The reference element `n`, a `<group>` that writes nothing of its own
    /// but a `name`, is made from by one of the attributes `by`.
    pub(in crate::compile) fn bare_group_of(&self, n: NodeId, by: &[&str]) -> Option<NodeId> {
        let d = self.dast;
        if n == NodeId::NONE || d.kind(n) != NodeKind::Element || d.str(n) != "group" {
            return None;
        }
        let mut attrs = d.attrs(n).filter(|&a| d.attr_name(a) != "name");
        let (Some(a), None) = (attrs.next(), attrs.next()) else {
            return None;
        };
        let bare = (d.children(n).iter())
            .all(|&c| d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty());
        (bare && by.contains(&d.attr_name(a)))
            .then(|| self.single_macro(a))
            .flatten()
    }

    /// The one reference option `b` holds, nothing else beside it, as
    /// planned from the option.
    fn option_ref(&self, ar: &Arenas, b: TemplateId) -> Option<RefPlan> {
        let mut kids = self.components(b, &self.outlined(b).children);
        let node = match (kids.next(), kids.next()) {
            (Some(&Child::Macro(id)), None) => {
                let child = self.outlined(b).ref_children[id.index()];
                if child.owner.is_some() {
                    return None;
                }
                child.node
            }
            // A group that only extends another is what that is, linked.
            (Some(&Child::Elem(x)), None) => {
                self.bare_group_of(self.outlined(b).elems[x.index()].node, &["extend"])?
            }
            _ => return None,
        };
        // Planned apart: the option's own plan reports it.
        let mut apart = ar.apart();
        let q = self.plan_ref(&mut apart, b, ROOT_SCOPE, node).ok()?;
        Some(apart.refs[q.index()].clone())
    }

    /// Reference `p`, planned from `t`, naming a repeat bare whose
    /// iterations each hold several components, made to read its
    /// `products` (ADR 0136).
    fn read_products(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((rt, re)) = self.read_target(ar, t, p) else {
            return false;
        };
        let el = &self.outlined(rt).elems[re.index()];
        let Body::Repeat { template } = el.body else {
            return false;
        };
        let several = (self.beside_text(template, &self.outlined(template).children)).count() > 1;
        if several && let Some(prop) = RefProp::named(el.component_type, "products") {
            ar.ref_mut(p).prop = Some(prop);
            return true;
        }
        false
    }

    /// How many entries list `x` of template `t` has, where it is written as
    /// text or as tags of one value each, or is a literal sequence.
    fn fixed_length(&self, t: TemplateId, x: ElemId) -> Option<usize> {
        if let Some(n) = self.list_written(self.elem(t, x).node) {
            return Some(n);
        }
        let el = self.elem(t, x);
        if el.node == NodeId::NONE || el.extend.is_some() {
            return None;
        }
        if self.dast.str(el.node) == "sequence" {
            return self.literal_sequence_count(el).map(|n| n as usize);
        }
        if self.dast.str(el.node) != "list" || self.dast.attr_peek(el.node, "maxNumber").is_some() {
            return None;
        }
        (self.list_items(t, x).iter())
            .map(|c| {
                let Child::Elem(y) = *c else { return None };
                let node = self.elem(t, y).node;
                match (node != NodeId::NONE).then(|| self.dast.str(node))? {
                    "number" | "integer" | "math" => Some(1),
                    _ => self.fixed_length(t, y),
                }
            })
            .sum::<Option<usize>>()
            .filter(|&n| n > 0)
    }

    /// How many entries the list reference `p` names whole is written with
    /// ([`Self::fixed_length`]).
    fn list_written_len(&self, ar: &Arenas, t: TemplateId, p: RefId) -> Option<usize> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.static_target(ar, t, p)?;
        self.fixed_length(rt, x)
    }

    /// References to each entry of the value list reference `p`, planned
    /// from `t`, names whole, or to the first `n` where the DoenetML fixes
    /// no count: none where it names no such list.
    fn list_entry_refs(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        n: Option<usize>,
    ) -> Option<Vec<RefId>> {
        let plan = ar.refs[p.index()].clone();
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.read_target(ar, t, p)?;
        let ty = self.outlined(rt).elems[x.index()].component_type;
        let sel @ PropSel::At(PropAt::List) = ty.default_sel()? else {
            return None;
        };
        if ty.list_width() != 1 {
            return None;
        }
        let n = self.fixed_length(rt, x).or(n)?;
        Some(
            (1..=n)
                .map(|k| {
                    let mut q = plan.clone();
                    q.prop = Some(RefProp::of(ty, sel));
                    q.entries = vec![EntryIndex {
                        index: IndexPlan::constant(k as i64),
                        width: 1,
                    }];
                    ar.push_ref(q)
                })
                .collect(),
        )
    }

    /// Whether reference `p` names, whole, a list sure to have no items: one
    /// that makes nothing as written, not merely one that holds nothing.
    fn names_empty_list(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        self.read_target(ar, t, p)
            .is_some_and(|(rt, x)| self.is_empty_list(rt, x, 0))
    }

    /// Whether element `x` of template `rt` is a list sure to have no
    /// items ([`Self::names_empty_list`]), `depth` lists read from.
    /// Whether `p` names, whole, a list whose count a reader can make 0:
    /// a sequence whose count reads an input, a repeat for one, or a
    /// collect from a group holding only such repeats (DIAGNOSTICS-2.9,
    /// #3798).
    fn names_list_an_input_may_empty(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        self.read_target(ar, t, p)
            .is_some_and(|(rt, x)| self.may_be_empty_list(ar, rt, x, 0))
    }

    fn may_be_empty_list(&self, ar: &Arenas, rt: TemplateId, x: ElemId, depth: u32) -> bool {
        let el = &self.outlined(rt).elems[x.index()];
        if el.node == NodeId::NONE || el.extend.is_some() || depth > 32 {
            return false;
        }
        let named = |attr: &str| {
            let kids = self.dast.attr_children(self.dast.attr_peek(el.node, attr)?);
            let [m] = kids else { return None };
            let [name] = (self.dast.kind(*m) == NodeKind::Macro && !self.dast.macro_has_index(*m))
                .then(|| self.dast.macro_path(*m))?
            else {
                return None;
            };
            let (hops, e) = self
                .lookup_in_doc(rt, el.name_scope, *name, 0, *m)
                .ok()
                .flatten()?;
            Some((self.template_up(rt, hops), e))
        };
        // A list input a reader may leave empty (LISTS-2.9, DIAGNOSTICS-2.9).
        if self.is_list_input(ar, rt, x) {
            return true;
        }
        match self.dast.str(el.node) {
            "repeat" => {
                named("for").is_some_and(|(t, e)| self.may_be_empty_list(ar, t, e, depth + 1))
            }
            "collect" => named("from").is_some_and(|(t, e)| {
                let kids = self.elem_children(t, e);
                self.dast.str(self.outlined(t).elems[e.index()].node) == "group"
                    && !kids.is_empty()
                    && kids
                        .iter()
                        .all(|&k| self.may_be_empty_list(ar, t, k, depth + 1))
            }),
            _ if el.component_type.live_len().is_some()
                && el.component_type.def().structural.is_none() =>
            {
                // A list operator over one a reader can empty
                // (`<searchSorted target="$draws">` of a sequence counted by
                // an input): as many results as it has, none with it.
                let one_named = |kids: &[NodeId]| {
                    let [m] = kids else { return None };
                    let [name] = (self.dast.kind(*m) == NodeKind::Macro
                        && !self.dast.macro_has_index(*m))
                    .then(|| self.dast.macro_path(*m))?
                    else {
                        return None;
                    };
                    let (hops, e) = self
                        .lookup_in_doc(rt, el.name_scope, *name, 0, *m)
                        .ok()
                        .flatten()?;
                    Some((self.template_up(rt, hops), e))
                };
                let d = self.dast;
                let children: Vec<NodeId> = d
                    .children(el.node)
                    .iter()
                    .copied()
                    .filter(|&n| !(d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty()))
                    .collect();
                std::iter::once(one_named(&children))
                    .chain(d.attrs(el.node).map(|a| one_named(d.attr_children(a))))
                    .flatten()
                    .any(|(t, e)| self.may_be_empty_list(ar, t, e, depth + 1))
            }
            _ => self
                .count_attrs(el.component_type)
                .is_some_and(|count| self.length_from_input(rt, x, count).is_some()),
        }
    }

    fn is_empty_list(&self, rt: TemplateId, x: ElemId, depth: u32) -> bool {
        let el = &self.outlined(rt).elems[x.index()];
        if el.node == NodeId::NONE || depth > 32 {
            return false;
        }
        let blank = |nodes: &[NodeId]| {
            nodes
                .iter()
                .all(|&n| self.dast.kind(n) == NodeKind::Text && self.dast.str(n).trim().is_empty())
        };
        // The one element attribute `attr` names, whole, by a name.
        let named = |attr: &str| {
            let kids = self.dast.attr_children(self.dast.attr_peek(el.node, attr)?);
            let [m] = kids else { return None };
            let [name] = (self.dast.kind(*m) == NodeKind::Macro && !self.dast.macro_has_index(*m))
                .then(|| self.dast.macro_path(*m))?
            else {
                return None;
            };
            let (hops, e) = self
                .lookup_in_doc(rt, el.name_scope, *name, 0, *m)
                .ok()
                .flatten()?;
            Some((self.template_up(rt, hops), e))
        };
        // Made from what they read: a repeat of an empty list, a collect
        // from a tag that holds nothing, an order of nothing (#4577, #3847).
        match self.dast.str(el.node) {
            "repeat" if el.extend.is_none() => {
                return named("for").is_some_and(|(t, e)| self.is_empty_list(t, e, depth + 1));
            }
            "collect" if el.extend.is_none() => {
                return named("from").is_some_and(|(t, e)| {
                    let from = &self.outlined(t).elems[e.index()];
                    from.node != NodeId::NONE
                        && self.dast.str(from.node) == "group"
                        && from.extend.is_none()
                        && blank(self.dast.children(from.node))
                });
            }
            "sort" | "shuffle" if el.extend.is_none() => {
                return blank(self.dast.children(el.node));
            }
            _ => {}
        }
        let written = |attr: &str| {
            let a = self.dast.attr_peek(el.node, attr)?;
            Some(self.attr_text(a).map(|v| v.trim().to_string()))
        };
        // A sequence of a literal length 0 (LISTS-2.9), and a sampler or a
        // selection that draws a literal 0: no other is, though it holds
        // nothing.
        let count = if crate::components::values::sequence::is_static_sequence(el.component_type) {
            Some("length")
        } else {
            crate::components::structure::one_draw_count_attr(el.component_type)
        };
        if let Some(count) = count {
            return matches!(written(count), Some(Some(v)) if v == "0");
        }
        // One its attribute makes the entries of (`<tally categories>`).
        if let Some(attr) = crate::components::structure::entries_attr(el.component_type)
            && written(attr).is_some_and(|v| v.as_deref() != Some(""))
        {
            return false;
        }
        (crate::components::values::list::is_list(el.component_type)
            || matches!(
                el.component_type.type_decl(),
                crate::components::TypeDecl::ListOf(_)
            ))
            && el.extend.is_none()
            && blank(self.dast.children(el.node))
    }
}

/// Where the references of math text sit: its brackets.
#[derive(Clone, Copy)]
struct Around<'a> {
    /// The text's tokens, a placeholder each reference in order; LaTeX's
    /// as [`SourceReader::latex_brackets`] reads them.
    toks: &'a [Token],
    /// Its `functionSymbols`, where they are not the default `f` and `g`.
    functions: Option<&'a [String]>,
}

impl<'a> Around<'a> {
    fn of(toks: &'a [Token]) -> Self {
        Around {
            toks,
            functions: None,
        }
    }

    /// Whether all that the round, square or angle brackets directly
    /// around placeholder `k` hold are the placeholders `these`, between
    /// commas: not braces, a set of none, nor the arguments of a function
    /// of numbers (`max($l)`).
    fn holds_only(&self, k: usize, these: &[usize]) -> bool {
        let toks = self.toks;
        let is_cell = |t: &Token| matches!(t, Token::Cell(p) if *p == RefId::NONE);
        let Some((i, _)) = toks.iter().enumerate().filter(|(_, t)| is_cell(t)).nth(k) else {
            return false;
        };
        let Some((open, close)) = enclosing(toks, i) else {
            return false;
        };
        let paired = matches!(
            (&toks[open], &toks[close]),
            (Token::LParen, Token::RParen)
                | (Token::Open('['), Token::Close(']'))
                | (Token::Open('⟨'), Token::Close('⟩'))
        );
        let called = toks[open] == Token::LParen
            && open > 0
            && matches!(&toks[open - 1], Token::Ident(f)
                if expr::Func::named(f).is_some() || matches!(f.as_str(), "sum" | "prod"));
        let mut n = toks[..open].iter().filter(|t| is_cell(t)).count();
        paired
            && !called
            && toks[open + 1..close].iter().enumerate().all(|(j, t)| {
                // Entries and commas in turn.
                if j % 2 == 1 {
                    return *t == Token::Comma;
                }
                n += 1;
                is_cell(t) && these.contains(&(n - 1))
            })
    }

    /// Whether `f(` is a function's arguments, not a product.
    fn is_function(&self, f: &str) -> bool {
        expr::Func::named(f).is_some()
            || matches!(
                f,
                "sum" | "prod" | "mean" | "median" | "variance" | "std" | "count" | "gcd" | "lcm"
            )
            || match self.functions {
                Some(names) => names.iter().any(|n| n == f),
                None => matches!(f, "f" | "g"),
            }
    }
}

/// Records where each reference of the planned tokens `toks` sits among
/// brackets, as resolving math text does ([`placeholder_bracket`]).
pub(in crate::compile) fn note_brackets(ar: &mut Arenas, toks: &[Token]) {
    let mut plans = Vec::new();
    let held: Vec<Token> = toks
        .iter()
        .map(|tok| match tok {
            Token::Cell(p) => {
                plans.push(*p);
                Token::Cell(RefId::NONE)
            }
            tok => tok.clone(),
        })
        .collect();
    for (k, &p) in plans.iter().enumerate() {
        if let Some(bracket) = placeholder_bracket(Around::of(&held), k) {
            ar.list_brackets.insert(p, bracket);
        }
    }
}

/// Whether placeholder `k` (0-based, in order) of math tokens `toks` sits
/// inside brackets, where a list is its items (LISTS-2.9); outside them it
/// is a type mismatch (LISTS-1.7).
fn placeholder_bracketed(toks: &[Token], k: usize) -> bool {
    let mut open = 0u32;
    let mut seen = 0;
    for tok in toks {
        if tok.opens() {
            open += 1;
        } else if tok.closes() {
            open = open.saturating_sub(1);
        } else if matches!(tok, Token::Cell(p) if *p == RefId::NONE) {
            if seen == k {
                return open > 0;
            }
            seen += 1;
        }
    }
    true
}

/// The tokens [`SourceReader::latex_brackets`] reads LaTeX `text` as,
/// appended to `out`.
fn latex_bracket_tokens(text: &str, out: &mut Vec<Token>) {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let tok = match c {
            c if c.is_whitespace() || c == '~' => continue,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '[' => Token::Open('['),
            ']' => Token::Close(']'),
            ',' => Token::Comma,
            '⟨' => Token::Open('⟨'),
            '⟩' => Token::Close('⟩'),
            '\\' => {
                let mut word = String::new();
                while let Some(&c) = chars.peek()
                    && c.is_ascii_alphabetic()
                {
                    word.push(c);
                    chars.next();
                }
                match word.as_str() {
                    // `\{`, or spacing: `\,`, `\;`, `\ `.
                    "" => match chars.next() {
                        Some('{') => Token::Open('{'),
                        Some('}') => Token::Close('}'),
                        _ => continue,
                    },
                    "left" | "right" | "big" | "Big" | "bigl" | "bigr" | "Bigl" | "Bigr"
                    | "quad" | "qquad" => continue,
                    "lbrace" => Token::Open('{'),
                    "rbrace" => Token::Close('}'),
                    "langle" => Token::Open('⟨'),
                    "rangle" => Token::Close('⟩'),
                    _ => Token::Ident(word),
                }
            }
            c if c.is_alphabetic() => Token::Ident(c.to_string()),
            c => Token::Opaque(c.to_string()),
        };
        out.push(tok);
    }
}

/// Whether placeholder `k` (0-based, in order) of math tokens `toks` is
/// an entry directly inside a pair of brackets, of any kinds (an
/// interval's too): alone between them or between commas, `($l, 7]`, as
/// a list gives its items (LISTS-2.9). Beside an operator or a value in
/// them, `($l + 1)`, it is not (LISTS-1.7).
fn placeholder_an_entry(toks: &[Token], k: usize) -> bool {
    let Some(i) = toks
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t, Token::Cell(p) if *p == RefId::NONE))
        .nth(k)
        .map(|(i, _)| i)
    else {
        return true;
    };
    alone_at(toks, i) && placeholder_bracketed(toks, k)
}

/// Whether token `i` of `toks` stands between brackets or commas, with
/// nothing beside it.
fn alone_at(toks: &[Token], i: usize) -> bool {
    let before = i > 0 && (toks[i - 1].opens() || toks[i - 1] == Token::Comma);
    let after = toks
        .get(i + 1)
        .is_some_and(|t| t.closes() || *t == Token::Comma);
    before && after
}

/// Where placeholder `k` (0-based, in order) of math tokens `toks` sits
/// among brackets, when directly inside a pair (LISTS-2.9): alone between
/// them, `($l)`, or one entry among others, `($l, 7)`. `None` elsewhere,
/// and between brackets of an interval's mixed kinds, `[$l)`.
fn placeholder_bracket(around: Around<'_>, k: usize) -> Option<Bracketed> {
    let toks = around.toks;
    let i = toks
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t, Token::Cell(p) if *p == RefId::NONE))
        .nth(k)?
        .0;
    let (open, close) = enclosing(toks, i)?;
    let kind = match (&toks[open], &toks[close]) {
        (Token::LParen, Token::RParen) => Shape::Tuple,
        (Token::Open('['), Token::Close(']')) => Shape::Array,
        (Token::Open('{'), Token::Close('}')) => Shape::Set,
        (Token::Open('⟨'), Token::Close('⟩')) => Shape::AltVector,
        _ => return None,
    };
    // Alone in a function's parentheses (`max($l)`): its arguments, as
    // among other arguments (#4315).
    let called = kind == Shape::Tuple
        && open > 0
        && matches!(&toks[open - 1], Token::Ident(f) if around.is_function(f));
    // Alone in braces the engine reads a set of it, which the build
    // splices its items into, as among other entries.
    if open + 1 == i && i + 1 == close && kind != Shape::Set && !called {
        return Some(Bracketed::Alone(kind));
    }
    let before = (open + 1 == i) || toks[i - 1] == Token::Comma;
    let after = (i + 1 == close) || toks[i + 1] == Token::Comma;
    (before && after).then_some(Bracketed::Entry)
}

/// Whether placeholder `k` (0-based, in order) of the math tokens of
/// `around` is an argument by itself of a function of several values:
/// `sum($g)`, `mean(5, $g)`. One of one value (`sin($g)`) reads a group's
/// content, as any brackets do (math.content).
fn placeholder_argument(around: Around<'_>, k: usize) -> bool {
    let toks = around.toks;
    let hole = |t: &Token| matches!(t, Token::Cell(p) if *p == RefId::NONE);
    let Some(i) = (0..toks.len()).filter(|&i| hole(&toks[i])).nth(k) else {
        return false;
    };
    let Some((open, close)) = enclosing(toks, i) else {
        return false;
    };
    open > 0
        && toks[open] == Token::LParen
        && matches!(&toks[open - 1], Token::Ident(f)
            if expr::Func::named(f).is_none_or(|f| {
                matches!(f, expr::Func::Min | expr::Func::Max | expr::Func::Mod)
            }) && Around::of(toks).is_function(f)
                && !matches!(f.as_str(), "f" | "g"))
        && (open + 1 == i || toks[i - 1] == Token::Comma)
        && (i + 1 == close || toks[i + 1] == Token::Comma)
}

/// Whether placeholder `k` (0-based, in order) of math tokens `toks` is
/// an endpoint of an interval, between a round and a square bracket,
/// `($l, 7]`: an empty list there leaves a blank in its place.
fn placeholder_endpoint(toks: &[Token], k: usize) -> bool {
    let Some(i) = toks
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t, Token::Cell(p) if *p == RefId::NONE))
        .nth(k)
        .map(|(i, _)| i)
    else {
        return false;
    };
    enclosing(toks, i).is_some_and(|(open, close)| {
        matches!(
            (&toks[open], &toks[close]),
            (Token::LParen, Token::Close(']')) | (Token::Open('['), Token::RParen)
        )
    })
}

/// The brackets that open and close the group token `i` of `toks` sits
/// in, directly.
fn enclosing(toks: &[Token], i: usize) -> Option<(usize, usize)> {
    let mut depth = 0u32;
    let mut open = None;
    for j in (0..i).rev() {
        if toks[j].closes() {
            depth += 1;
        } else if toks[j].opens() {
            if depth == 0 {
                open = Some(j);
                break;
            }
            depth -= 1;
        }
    }
    let open = open?;
    let mut depth = 0u32;
    let mut close = None;
    for (j, tok) in toks.iter().enumerate().skip(i + 1) {
        if tok.opens() {
            depth += 1;
        } else if tok.closes() {
            if depth == 0 {
                close = Some(j);
                break;
            }
            depth -= 1;
        }
    }
    Some((open, close?))
}

/// The warning for list `$display` read as one value in math, outside
/// brackets (LISTS-1.7).
pub(in crate::compile) fn list_in_math(display: &str) -> String {
    let w = written(display);
    format!(
        "`{w}` is a list, not one value: in math, write it inside brackets, `({w})`, for a tuple of its items"
    )
}

/// The warning for list `$display` read as one value outside math: an
/// attribute's, an index, a `<boolean>`'s content (LISTS-1.7, #4458).
pub(in crate::compile) fn list_as_one_value(display: &str) -> String {
    let w = written(display);
    if display.starts_with('<') {
        format!("`{w}` is a list, not one value: name it, and read one of its items by its index")
    } else {
        format!(
            "`{w}` is a list, not one value: to read one of its items, write its index, `{w}[1]`"
        )
    }
}

/// The warning for boolean `$display` read as a number (VALUES-1.4).
pub(in crate::compile) fn boolean_as_number(display: &str) -> String {
    let w = written(display);
    let ask = if display.starts_with('<') {
        "write it inside `<number convertBoolean>`".to_string()
    } else {
        format!("write `<number convertBoolean>{w}</number>`")
    };
    format!("`{w}` is true or false, not a number. To count it as 1 or 0, {ask}")
}

/// The warning for `$display`, a value of another type, read as true or
/// false (VALUES-1.4), suggesting the comparison meant.
pub(in crate::compile) fn not_a_boolean(display: &str, kind: ValueKind) -> String {
    let w = written(display);
    let (what, test) = match kind {
        ValueKind::Text => ("a text", format!("{w} = true")),
        ValueKind::List => return format!("`{w}` is a list, not true or false"),
        _ => ("a number", format!("{w} != 0")),
    };
    format!("`{w}` is {what}, not true or false. To test it, write a comparison such as `{test}`")
}

/// A reference's display as written: `$display`, or an element in a value
/// position (`<boolean>`, ADR 0113) as it is.
pub(super) fn written(display: &str) -> String {
    if display.starts_with('<') {
        display.to_string()
    } else {
        format!("${display}")
    }
}

/// The names math text binds ([`Arenas::formula_binds`]).
type Binds = Option<Option<Vec<String>>>;

/// How deep evaluations inlined in math may nest (ADR 0088): a function
/// that evaluates itself is refused at this depth.
const MAX_INLINED_DEPTH: u32 = 8;

/// The attributes that make a `<function>` other than a plain formula an
/// evaluation in math inlines (ADR 0088): a domain, interpolation, a
/// count of inputs or outputs, an extend.
pub(super) const NOT_PLAIN_ATTRS: [&str; 11] = [
    "domain",
    "through",
    "minima",
    "maxima",
    "extrema",
    "throughSlopes",
    "numInputs",
    "numOutputs",
    "extend",
    "copy",
    "copyWithState",
];

/// One piece of an evaluation's input: text, or a reference or element.
enum InputItem {
    Text(String),
    Node(NodeId),
}

/// An evaluation's input `nodes` split at its top-level commas, or, with
/// `spaces`, at its top-level white space too: each entry its pieces.
fn split_input(d: &Dast, nodes: &[NodeId], spaces: bool) -> Vec<Vec<InputItem>> {
    let mut entries: Vec<Vec<InputItem>> = vec![Vec::new()];
    let mut text = String::new();
    let mut depth = 0i32;
    let flush = |text: &mut String, entries: &mut Vec<Vec<InputItem>>| {
        if !text.trim().is_empty() {
            entries
                .last_mut()
                .expect("an entry")
                .push(InputItem::Text(std::mem::take(text)));
        }
        text.clear();
    };
    for &n in nodes {
        match d.kind(n) {
            NodeKind::Text => {
                for c in d.str(n).chars() {
                    match c {
                        '(' | '[' | '{' => depth += 1,
                        ')' | ']' | '}' => depth -= 1,
                        _ => {}
                    }
                    if depth <= 0 && (c == ',' || (spaces && c.is_whitespace())) {
                        flush(&mut text, &mut entries);
                        if !entries.last().expect("an entry").is_empty() {
                            entries.push(Vec::new());
                        }
                    } else {
                        text.push(c);
                    }
                }
            }
            NodeKind::Macro | NodeKind::Element => {
                flush(&mut text, &mut entries);
                entries
                    .last_mut()
                    .expect("an entry")
                    .push(InputItem::Node(n));
            }
            NodeKind::Other => {}
        }
    }
    flush(&mut text, &mut entries);
    entries.retain(|e| !e.is_empty());
    entries
}

/// Whether math text calls `mod`, `min` or `max`, which a `<math>` keeps
/// as written, as the current core does (CORE-REQUESTS row 190, #4740).
fn calls_kept_as_written(toks: &[Token]) -> bool {
    toks.windows(2).any(|w| {
        matches!(&w[0], Token::Ident(f) if matches!(f.as_str(), "mod" | "min" | "max"))
            && w[1] == Token::LParen
    })
}

impl SourceReader<'_> {
    /// Plan `p` of element `n`, written where math is read, read as the
    /// `math` of notation that shows its text elsewhere (an `<me>`,
    /// #3666): None for anything else, or a plan that names a prop.
    fn notation_as_math(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        n: NodeId,
        p: RefId,
    ) -> Option<RefId> {
        let d = self.dast;
        if d.kind(n) != NodeKind::Element {
            return None;
        }
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.read_target(ar, t, p)?;
        let ty = self.elem(rt, x).component_type;
        if ty.def().encloses.is_none() || ty.def().default_prop == Some("math") {
            return None;
        }
        let math = RefProp::named(ty, "math")?;
        let mut plan = plan.clone();
        plan.prop = Some(math);
        Some(ar.push_ref(plan))
    }
}

/// Plan `q`, of a reference written in what plan `from` ends at, as read
/// from where `from` is: up from there through the iterations and picks
/// `from` enters, then on from `from`'s own template. None where either
/// goes another way, or `q` says an iteration's position.
fn read_from_the_end(from: &RefPlan, q: &RefPlan) -> Option<RefPlan> {
    let enters = |s: &Step| matches!(s, Step::Iter(_) | Step::Item(Collection::Picks, _));
    let known = |s: &Step| match s {
        Step::Elem(_) => true,
        Step::Iter(ix) | Step::Item(Collection::Picks, ix) => {
            ix.terms.iter().all(|t| matches!(t, IndexTerm::Const(_)))
        }
        _ => false,
    };
    let whole =
        (q.entries.iter().flat_map(|e| &e.index.terms)).all(|t| matches!(t, IndexTerm::Const(_)));
    if !whole
        || !q.steps.iter().all(known)
        || !(from.steps.iter()).all(|s| enters(s) || matches!(s, Step::Elem(_)))
    {
        return None;
    }
    let mut plan = q.clone();
    let entered: Vec<usize> = (0..from.steps.len())
        .filter(|&i| enters(&from.steps[i]))
        .collect();
    let up = q.hops as usize;
    plan.hops = from.hops + up.saturating_sub(entered.len()) as u32;
    if up < entered.len() {
        let last = entered[entered.len() - 1 - up];
        plan.steps = from.steps[..=last].to_vec();
        plan.steps.extend(q.steps.iter().cloned());
    }
    Some(plan)
}
