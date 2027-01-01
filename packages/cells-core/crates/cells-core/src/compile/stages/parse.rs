//! Parsing: every `<math>`'s text, parsed once as the type outlining
//! settled, and every element's record.

use crate::compile::*;

/// What parsing makes: each `<math>`'s text parsed once, as the type
/// outlining settled, or the error parsing it met.
#[derive(Default)]
pub(in crate::compile) struct Parsed {
    /// By (template, element).
    maths: HashMap<(TemplateId, ElemId), Result<ParsedMath>>,
    /// How a `<math>`'s text is read, where not by default.
    reads: HashMap<(TemplateId, ElemId), MathRead>,
    /// Every element's attribute record, by (template, element), or the
    /// error parsing it met.
    records: HashMap<(TemplateId, ElemId), Result<record::Record>>,
}

impl Parsed {
    /// `<math>` `e`'s parse, or the error parsing it met; `None` for an
    /// element that is no math, or one boxed before it was parsed.
    /// How the `<math>`'s text is read, none by default.
    pub(in crate::compile) fn math_read(&self, t: TemplateId, e: ElemId) -> Option<&MathRead> {
        self.reads.get(&(t, e))
    }

    pub(in crate::compile) fn math(&self, t: TemplateId, e: ElemId) -> Option<&Result<ParsedMath>> {
        self.maths.get(&(t, e))
    }

    /// Element `e`'s record, or the error parsing it met; an empty record
    /// for an element not parsed (a box, a clone).
    pub(in crate::compile) fn record(&self, t: TemplateId, e: ElemId) -> Result<record::Record> {
        match self.records.get(&(t, e)) {
            Some(Ok(r)) => Ok(r.clone()),
            Some(Err(e)) => Err(e.clone()),
            None => Ok(record::Record::default()),
        }
    }
}

impl Parsed {
    /// Element `e`'s record, borrowed; none for one whose record did not
    /// parse or was never parsed.
    pub(in crate::compile) fn record_ref(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<&record::Record> {
        self.records.get(&(t, e))?.as_ref().ok()
    }
}

/// Parse every `<math>`'s text once, as outlining settled its type, and
/// the record of every element in `to_plan`, each where it sits, appending
/// their references to `ar`.
pub(in crate::compile) fn parse<'p>(
    rd: Reader<'p>,
    tables: &'p [Tables],
    ar: &'p mut Arenas,
    math_texts: Vec<((TemplateId, ElemId), Result<MathText>)>,
    to_plan: &[(TemplateId, ElemId)],
) -> Parsed {
    let mut parsing = Parsing { rd, tables, ar };
    let mut parsed = crate::trace::span("parse maths").run(|| parsing.parse_maths(math_texts));
    parsing.check_latex_read_as_math();
    crate::trace::span("parse records").run(|| parsing.parse_records(to_plan, &mut parsed));
    parsed
}

/// Parsing's view: what outlining settled and the box table, read-only, and
/// the arenas the math's and records' references are planned into.
struct Parsing<'p> {
    /// The source and what outlining settled.
    rd: Reader<'p>,
    /// Boxing's and planning's tables, read for the boxes outlining made.
    tables: &'p [Tables],
    /// What parsing appends to.
    ar: &'p mut Arenas,
}

/// Parsing: every `<math>`'s text, once, as outlining settled its type, and
/// every element's record. Reads outlining's rows; writes [`Parsed`].
impl Parsing<'_> {
    /// Parse every `<math>`'s text once as the type outlining settled, its
    /// `$ref`s planned where the math sits.
    fn parse_maths(&mut self, math_texts: Vec<((TemplateId, ElemId), Result<MathText>)>) -> Parsed {
        let mut parsed = Parsed::default();
        // The maths whose text holds a blank (#3509), for the `<number>`
        // they are the content of.
        let mut blank: HashMap<(TemplateId, ElemId), String> = HashMap::default();
        for ((t, e), mt) in &math_texts {
            if let Ok(mt) = mt
                && self
                    .rd
                    .elem(*t, *e)
                    .component_type
                    .def()
                    .flags
                    .warns_at_dangling_operator
                && mt
                    .read
                    .as_ref()
                    .is_none_or(|r| r.opts.as_ref().is_none_or(|o| !o.latex))
                && expr::holds_blank(mt.tokens())
            {
                blank.insert((*t, *e), mt.src().text(self.rd.dast));
            }
        }
        if !blank.is_empty() {
            self.warn_numbers_of_blanks(&blank);
            self.ar.blank_maths = blank.into_keys().collect();
        }
        for ((t, e), mt) in math_texts {
            if self.tables[t.index()].is_box(e) {
                continue;
            }
            let Elem {
                name_scope,
                component_type,
                node,
                ..
            } = *self.rd.elem(t, e);
            // A module's attribute that is its text (ADR 0117) is read
            // where the attribute is written: from the module's parent.
            let scope = match self.rd.module_attr(self.ar, t, e) {
                Some(_) => self.rd.module_attr_scope(self.ar, t, e),
                None => name_scope,
            };
            // An operator written with nothing on one side (`8/`) is likely
            // a typo (#3509): the text, quoted in the warning.
            let dangles = match &mt {
                Ok(mt)
                    if node != NodeId::NONE
                        && component_type.def().flags.warns_at_dangling_operator
                        && mt
                            .read
                            .as_ref()
                            .is_none_or(|r| r.opts.as_ref().is_none_or(|o| !o.latex))
                        && expr::dangling_operator(mt.tokens()) =>
                {
                    Some(mt.src().text(self.rd.dast))
                }
                _ => None,
            };
            if let Some(read) = mt.as_ref().ok().and_then(|mt| mt.read.as_ref())
                && read.opts.is_some()
            {
                parsed.reads.insert((t, e), read.clone());
            }
            let math = mt.and_then(|mt| {
                self.rd
                    .parse_math(self.ar, t, scope, (component_type, node), &mt)
            });
            // The author's math that doesn't parse is a warning, and the
            // math is the blank (VALUES-1.2, DIAGNOSTICS-2.2).
            let math = match math {
                Err(error @ Error::BadMath { .. }) if node != NodeId::NONE => {
                    if !piece_of_unbalanced(self.rd.dast, node) {
                        self.ar
                            .warn_with(node, error.code(), &error.to_string(), error.args());
                    }
                    let blank = self
                        .ar
                        .arena
                        .push(crate::compile::ir::expr::Expr::Written(Vec::new()));
                    self.ar
                        .sym_text
                        .insert(blank, SymText::Spelled(String::new()));
                    Ok(ParsedMath::Expr(blank))
                }
                // An operator written with nothing on one side is a warning,
                // and the math holds its blank (#3509, DIAGNOSTICS-2.2).
                // Empty brackets are a blank on purpose.
                Ok(parsed) if let Some(text) = &dangles => {
                    self.ar.warn_with(
                        node,
                        expr::MISSING_OPERAND,
                        &expr::missing_operand(text),
                        [("text", text.trim().to_string())].into(),
                    );
                    Ok(parsed)
                }
                other => other,
            };
            parsed.maths.insert((t, e), math);
        }
        parsed
    }

    /// Math notation read as math, written in a `<math>`, a `<number>` or a
    /// `<boolean>` or named by a bare reference there, is a blank where its
    /// LaTeX is no math (VALUES-1.2, #5767): a warning at the notation, or,
    /// where a reader gives the LaTeX, an info for good (DIAGNOSTICS-2.9).
    /// Notation only shown is as it is written, and one that holds a value
    /// other than text says nothing.
    fn check_latex_read_as_math(&mut self) {
        let d = self.rd.dast;
        let mut told = HashSet::default();
        for ti in 0..self.tables.len() {
            let t = TemplateId::from_index(ti);
            for ei in 0..self.rd.outlined(t).elems.len() {
                let e = ElemId::from_index(ei);
                let el = self.rd.elem(t, e);
                let node = el.node;
                if node == NodeId::NONE
                    || el.cloned
                    || d.kind(node) != NodeKind::Element
                    || !matches!(d.str(node), "math" | "number" | "integer" | "boolean")
                    || self.tables[ti].is_box(e)
                {
                    continue;
                }
                let scope = el.name_scope;
                for &c in d.children(node) {
                    if let Some((at, notation)) = self.notation_read(t, scope, c)
                        && told.insert(notation)
                    {
                        self.check_latex(at, notation);
                    }
                }
            }
        }
    }

    /// The math notation content `c` is, or names bare, and where it sits.
    fn notation_read(
        &self,
        t: TemplateId,
        scope: ElemId,
        c: NodeId,
    ) -> Option<((TemplateId, ElemId), NodeId)> {
        let d = self.rd.dast;
        match d.kind(c) {
            NodeKind::Element => {
                let ty = ComponentType::from_tag(d.str(c))?;
                ty.is_notation().then_some(((t, scope), c))
            }
            NodeKind::Macro => {
                let &[name] = d.macro_path(c) else {
                    return None;
                };
                if d.macro_has_index(c) {
                    return None;
                }
                let (hops, x) = self.rd.lookup_in_doc(t, scope, name, 0, c).ok()??;
                let at = self.rd.template_up(t, hops);
                let row = self.rd.elem(at, x);
                (row.component_type.is_notation() && row.node != NodeId::NONE)
                    .then_some(((at, row.name_scope), row.node))
            }
            _ => None,
        }
    }

    /// See [`Self::check_latex_read_as_math`]: notation `node`, whose names
    /// are read from `scope`.
    fn check_latex(&mut self, (t, scope): (TemplateId, ElemId), node: NodeId) {
        let d = self.rd.dast;
        let tag = d.str(node).to_string();
        let children = d.children(node);
        if children.iter().all(|&c| d.kind(c) == NodeKind::Text) {
            let latex: String = children.iter().map(|&c| d.str(c)).collect();
            let latex = latex.trim();
            if latex.is_empty() || crate::sym::Engine::new().latex_is_math(latex) {
                return;
            }
            self.ar.warn_with(
                node,
                "doenet-w0196",
                &format!(
                    "The LaTeX of this `<{tag}>`, `{latex}`, can't be read as math, so the math made from it is a blank."
                ),
                [
                    ("component", tag.clone()),
                    ("latex", latex.to_string()),
                ]
                .into(),
            );
            return;
        }
        // Text a reader enters, as LaTeX; a value's LaTeX is always math.
        let of_text = |c: NodeId| {
            d.kind(c) == NodeKind::Macro
                && matches!(d.macro_path(c), &[name] if self
                .rd
                .lookup_in_doc(t, scope, name, 0, c)
                .ok()
                .flatten()
                .is_some_and(|(hops, x)| {
                    let row = self.rd.elem(self.rd.template_up(t, hops), x);
                    {
                        let ty = row.component_type;
                        (ty.default_prop().and_then(|p| ty.prop_type(p)))
                            .unwrap_or(crate::components::PropType::Is(ty))
                            .held_as_text() == Some(true)
                    }
                }))
        };
        let entered: Vec<NodeId> = children.iter().copied().filter(|&c| of_text(c)).collect();
        if !entered.is_empty() && self.rd.reads_an_input(t, scope, &entered) {
            let mut info = Diagnostic::info(
                "cells-latex-from-input",
                Some(node),
                format!(
                    "If a reader enters text that isn't math in LaTeX, the math made from this `<{tag}>` is a blank."
                ),
            );
            info.args = crate::diagnostics::texts(vec![("component", tag)]);
            self.ar.report(info);
        }
    }

    /// A blank in a `<math>` written as a `<number>`'s content warns at
    /// the number, whose value can't hold one (#3509): each number whose
    /// one child is a math of `blank`.
    fn warn_numbers_of_blanks(&mut self, blank: &HashMap<(TemplateId, ElemId), String>) {
        let d = self.rd.dast;
        for ti in 0..self.tables.len() {
            let t = TemplateId::from_index(ti);
            let elems = &self.rd.outlined(t).elems;
            for (ei, el) in elems.iter().enumerate() {
                if !el.component_type.def().flags.warns_at_blank_content
                    || el.node == NodeId::NONE
                    || self.tables[ti].is_box(ElemId::from_index(ei))
                {
                    continue;
                }
                let mut written = el.children.iter().filter(|c| match c {
                    Child::Text(s) => !d.strings.get(*s).trim().is_empty(),
                    _ => true,
                });
                if let (Some(Child::Elem(k)), None) = (written.next(), written.next())
                    && let Some(text) = blank.get(&(t, *k))
                {
                    self.ar.warn_with(
                        el.node,
                        expr::NUMBER_OF_BLANK,
                        &format!(
                            "a number can't hold a blank, and '{}' written in it holds one; write what is missing",
                            text.trim()
                        ),
                        [("text", text.trim().to_string())].into(),
                    );
                }
            }
        }
    }

    /// Parse every element's record: each attribute its type declares and
    /// its children as the type reads them, parsed where the element sits.
    fn parse_records(&mut self, to_plan: &[(TemplateId, ElemId)], parsed: &mut Parsed) {
        for &(t, e) in to_plan {
            if self.tables[t.index()].is_box(e) {
                continue;
            }
            // A clone has its original's record, unless a module's
            // attribute is its content (ADR 0117), or a copy's count read
            // through a reference is its own (ADR 0028 as amended).
            if self.rd.elem(t, e).cloned {
                if self.rd.module_attr(self.ar, t, e).is_some() {
                    let record = self.rd.parse_record(self.ar, t, e);
                    parsed.records.insert((t, e), record);
                } else if let Some(record) = self.rd.clone_counted_record(self.ar, t, e) {
                    parsed.records.insert((t, e), record);
                }
                continue;
            }
            let def = self.rd.elem(t, e).planned_as.def();
            // The `<choiceInput>` an answer makes of its `<choice>`s,
            // which the answer plans, has the record it reads off the
            // answer (ADR 0088).
            if def.machinery == Some(Machinery::Answer) {
                for k in self.rd.elem_children(t, e) {
                    let row = self.rd.elem(t, k);
                    if row.node == NodeId::NONE
                        && row.component_type.plays(Role::ImplicitChoiceInput)
                    {
                        let record = self.rd.parse_record(self.ar, t, k);
                        parsed.records.insert((t, k), record);
                    }
                }
            }
            if def.attributes.is_empty() && def.children.built() {
                continue;
            }
            let mut record = self.rd.parse_record(self.ar, t, e);
            // The attributes the component shown gives a tag that holds what
            // it holds (#5918).
            for (name, p) in self.rd.attrs_of_cases(t, e) {
                let at = def.attributes.iter().position(|a| a.name == name);
                let value = self.rd.shown_attr(t, e, *p);
                record = match at {
                    Some(at)
                        if matches!(
                            def.attributes[at].kind,
                            crate::components::AttrKind::FlagOrWords(_)
                        ) =>
                    {
                        record.map(|r| r.reading_attr(at, record::AttrValue::Held(value)))
                    }
                    Some(at) => {
                        record.map(|r| r.reading_attr(at, record::AttrValue::Scalar(value)))
                    }
                    None => record,
                };
            }
            parsed.records.insert((t, e), record);
        }
    }
}

/// Whether math `node`, which doesn't parse, is a piece of a list split
/// ignoring its brackets (a `<select>`'s options written as text): the
/// parser's warning of that at the list is the one thing said (LISTS-1.6,
/// #4691).
fn piece_of_unbalanced(d: &crate::dast::Dast, node: NodeId) -> bool {
    fn holds(d: &crate::dast::Dast, n: NodeId, node: NodeId) -> bool {
        n == node
            || d.kind(n) == crate::dast::NodeKind::Element
                && d.children(n).iter().any(|&c| holds(d, c, node))
    }
    d.kind(node) == crate::dast::NodeKind::Element
        && crate::components::values::list::brackets_ignored(d, d.children(node))
        && d.parse_errors()
            .iter()
            .filter(|e| e.code.as_deref() == Some("doenet-i0058"))
            .any(|e| {
                NodeId::below(d.len()).any(|list| {
                    d.kind(list) == crate::dast::NodeKind::Element
                        && d.children(list).contains(&e.node)
                        && holds(d, list, node)
                })
            })
}
