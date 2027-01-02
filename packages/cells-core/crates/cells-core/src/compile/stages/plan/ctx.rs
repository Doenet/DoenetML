//! [`PlanCtx`]: what every component planner is given.

use super::LiveCount;
use super::may_hold::{Together, hold_together};
use super::{ListEntry, Planning, Splice};
use crate::compile::ir::record::ListPiece;
use crate::compile::*;
use crate::components::ConstrainTarget;
use crate::dast::choice_cases::ChoiceCase;

mod table;
pub(crate) use table::{ColumnSetting, LayoutGiven, LayoutSetting};

/// What an equation written for a line says of it
/// ([`PlanCtx::linear_equation`]).
pub(crate) enum LineEquation {
    /// The coefficients `[a, b, c]` of `a x + b y + c = 0`, numbers, and
    /// whether it reads math, which may give symbols.
    Coeffs { of: [Source; 3], math: bool },
    /// Linear, with symbols besides its variables: its coefficients are math
    /// (#4066).
    Symbolic,
    /// Not linear in its variables.
    NoLine,
}

/// A choice input a written text chooses in
/// ([`PlanCtx::choices_written`]).
pub(crate) struct ChoicesWritten {
    /// It, whole.
    pub(crate) input: RefId,
    /// Whether it selects several, so a text names a choice an item.
    pub(crate) several: bool,
    /// The text to write, that of the choices chosen.
    pub(crate) texts: Source,
}

/// What a planner is given: the element's record (its own attributes and
/// children merged over its `extend` referent's), the planning of what the
/// record holds, the port makers' facts, and `warn`; never the DAST, a
/// node, or `extend`. What comes from the referent is planned where the
/// referent sits; what the element writes itself, where the element sits.
/// No planner applies `fixed`.
pub(crate) struct PlanCtx<'c, 'a> {
    /// Planning's view: what the planner reaches, through the methods below.
    p: &'c mut Planning<'a>,
    t: TemplateId,
    e: ElemId,
    /// The element's record: its own, merged under its `extend` referent's
    /// for a copy with overrides.
    record: record::Record,
    /// The `extend` referents of a copy with overrides in this template,
    /// the chain it stands on, nearest first: what the record holds from
    /// each is planned where it sits.
    referents: Vec<Base>,
    /// For a `<math>` that writes no text, its referents' nearest text
    /// (`Planning::inherit`).
    inherited_math: Option<ParsedMath>,
    /// What a selection's count reads, as written, where the planner took
    /// its number ([`PlanCtx::check_count`]).
    count_read: Option<Source>,
    /// The lists whose entries' dimensions are being read: one whose entry
    /// is an entry of itself decides none.
    dims_of: Vec<(TemplateId, ElemId)>,
}

/// An `extend` referent of a `Plan` type planned with overrides: an
/// element of the same template.
struct Base {
    /// Its node.
    node: NodeId,
    /// Where its children are planned.
    scope: ElemId,
    /// Every node under it: what a planner reads from it rather than from
    /// the element.
    subtree: HashSet<NodeId>,
}

/// `node`, and every node under it, its attributes' too, added to `out`.
pub(in crate::compile) fn nodes_under(
    d: &crate::dast::Dast,
    node: NodeId,
    out: &mut HashSet<NodeId>,
) {
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if !out.insert(n) {
            continue;
        }
        stack.extend(d.children(n).iter().copied());
        if d.kind(n) == NodeKind::Element {
            for a in d.attrs(n) {
                stack.extend(d.attr_children(a).iter().copied());
            }
        }
    }
}

impl<'c, 'a> PlanCtx<'c, 'a> {
    pub(super) fn new(
        p: &'c mut Planning<'a>,
        t: TemplateId,
        e: ElemId,
        record: record::Record,
        referents: Vec<ElemId>,
        inherited_math: Option<ParsedMath>,
    ) -> Self {
        let referents = referents.into_iter().map(|b| {
            let Elem {
                node, name_scope, ..
            } = *p.rd.referent_row(t, b);
            let mut subtree = HashSet::default();
            nodes_under(p.rd.dast, node, &mut subtree);
            Base {
                node,
                scope: name_scope,
                subtree,
            }
        });
        let referents = referents.collect();
        PlanCtx {
            p,
            t,
            e,
            record,
            referents,
            inherited_math,
            count_read: None,
            dims_of: Vec::new(),
        }
    }

    /// Has the check make sure that attribute `attr`, a selection's count
    /// whose number the planner took, reads nothing that can change
    /// (CHOICES-2.1, #5345).
    pub(crate) fn check_count(&mut self, attr: &str) -> Result<()> {
        if let Some(nodes) = self.written_attr_nodes(attr)
            && (nodes.iter()).any(|&n| self.p.rd.dast.kind(n) == NodeKind::Macro)
        {
            self.count_read = Some(self.scalar_of(&nodes)?);
        }
        Ok(())
    }

    /// `wiring` with the port [`Self::check_count`] asked for.
    pub(super) fn with_count_read(&mut self, mut wiring: ElemWiring) -> Result<ElemWiring> {
        wiring.count_read = self.count_read.take().map(|read| wiring.hidden(read));
        self.done_while(&mut wiring)?;
        Ok(wiring)
    }

    /// Where a reference gives the element's `expand`
    /// ([`AttrKind::OnOrRef`](crate::components::AttrKind::OnOrRef)) or its `simplify`
    /// ([`simplifies_after`](crate::components::operators::over_math::simplifies_after)):
    /// the expression planned in `wiring` without them, simplified as the
    /// word named says and expanded while the boolean named is true
    /// (ATTRIBUTES-1.2, #3010).
    fn done_while(&mut self, wiring: &mut ElemWiring) -> Result<()> {
        use crate::components::AttrKind;
        use crate::components::operators::over_math::simplifies_after;
        use crate::components::values::math::simplified_by;
        use crate::program::{OpSpec, Simplify, SymKind, VecOp, simplify_level};
        let ty = self.component_type();
        let attributes = ty.def().attributes;
        let declared = |i: usize| Attr::declared(attributes[i].name, i as u8);
        let expand = (attributes.iter())
            .position(|a| matches!(a.kind, AttrKind::OnOrRef))
            .map(declared);
        let on = expand.and_then(|a| self.record.scalar(a));
        let after = (attributes.iter().position(|a| simplifies_after(ty, a))).and_then(|i| {
            match self.record.text_or_ref(declared(i)) {
                Some(crate::components::OrRef::Ref(p)) => Some(p),
                _ => None,
            }
        });
        if on.is_none() && after.is_none() {
            return Ok(());
        }
        let Some(expr) = ty.expression_prop().map(Port::table) else {
            return Ok(());
        };
        let assumptions = (attributes.iter().position(|a| a.name == "assumptions"))
            .and_then(|i| self.record.math(declared(i)));
        let simplify = (attributes.iter().position(|a| a.name == "simplify"))
            .and_then(|i| self.record.text_or_ref(declared(i)));
        let planned = wiring.take(expr);
        if matches!(planned, Source::Leaf(Leaf::Const(v)) if v.to_bits() == crate::compile::NO_VALUE.to_bits())
        {
            wiring.replace(expr, planned);
            return Ok(());
        }
        // A number where what it is over is all numbers, as with the word
        // written, which none of them change.
        let (held, planned) = match planned {
            Source::Flow(Flow::MathHandle(id, post)) => {
                let held = wiring.hidden(Source::math_handle(id, post));
                (Some(held), Source::sym_expr(id, post))
            }
            other => (None, other),
        };
        let plain = wiring.hidden(planned);
        let simplified = |ctx: &mut Self, wiring: &mut ElemWiring, p: RefId, expand: bool| {
            let assumptions = assumptions.as_deref();
            let expr = Wire::own(plain);
            let simplified = simplified_by(ctx, wiring, expr, p, expand, assumptions)?;
            Ok::<Port, Error>(wiring.hidden(simplified.source))
        };
        let off = match after {
            Some(p) => {
                let expand = on.is_none() && expand.is_some_and(|a| self.record.bool(a, false));
                simplified(self, wiring, p, expand)?
            }
            None => plain,
        };
        let done = match on {
            None => off,
            Some(on) => {
                let expanded = match simplify {
                    Some(crate::components::OrRef::Ref(p)) => simplified(self, wiring, p, true)?,
                    written => {
                        let level = match written {
                            Some(crate::components::OrRef::Literal(text)) => simplify_level(&text),
                            _ => None,
                        };
                        let level = level.unwrap_or(Simplify::None);
                        let post = crate::program::Post::normalized(level, true);
                        let op = OpSpec::Sym(SymKind::Normalize { post });
                        wiring.hidden(Source::computed(op, vec![plain]))
                    }
                };
                let on = wiring.hidden(on);
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, on, 1.0));
                let choose = OpSpec::Vec(VecOp::Choose { n: 2 });
                wiring.hidden(Source::computed(choose, vec![pick, off, expanded]))
            }
        };
        let source = match held {
            Some(held) => Source::held_by(held, done, held),
            None => Source::own(done),
        };
        wiring.replace(expr, source);
        Ok(())
    }
}

/// A capped list a reference names whole ([`PlanCtx::names_capped`]).
#[derive(Debug, Clone, Copy)]
pub(crate) struct NamesCapped {
    /// Whether it is a named sequence, not the component's own list.
    pub sequence: bool,
    /// How many entries it has, live or not, where the records tell.
    pub entries: Option<usize>,
    /// Whether it is of a choice input that selects several.
    pub several: bool,
    /// Whether it is named in every branch of a choice (`$cc.x`), its
    /// length the shown one's.
    pub in_cases: bool,
}

/// What gives how many inputs a function takes
/// ([`PlanCtx::referent_num_inputs`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputsGiven {
    /// Its tag, as written.
    Written,
    /// A reference to a fixed value (`variables="$v"`).
    ByReference,
    /// A reference to what a reader enters.
    ByReader,
}

impl<'a> PlanCtx<'_, 'a> {
    fn elem(&self) -> &Elem {
        self.p.rd.own_row(self.t, self.e)
    }

    fn scope(&self) -> ElemId {
        self.elem().name_scope
    }

    /// Where nodes are planned: a referent's scope for nodes under that
    /// referent (its children); the scope a module attribute is read in
    /// for the attribute that is the element's content (ADR 0117), so a
    /// reference there is read where it is written, even past the edge of
    /// content another document gave (NAMES-1.6); else the element's.
    fn scope_for(&self, nodes: &[NodeId]) -> ElemId {
        let Some(&first) = nodes.first() else {
            return self.scope();
        };
        if let Some(b) = self.referents.iter().find(|b| b.subtree.contains(&first)) {
            return b.scope;
        }
        let d = self.p.rd.dast;
        if let Some(g) = (self.p.given_here).filter(|g| g.pasted && g.clone.0 == self.t)
            && d.attr_children(g.attr).contains(&first)
        {
            return (self.p.rd).module_attr_scope(&self.p.ar, g.clone.0, g.clone.1);
        }
        match self.p.rd.module_attr(&self.p.ar, self.t, self.e) {
            Some((_, a)) if d.attr_children(a).contains(&first) => {
                self.p.rd.module_attr_scope(&self.p.ar, self.t, self.e)
            }
            _ => self.scope(),
        }
    }

    /// The string id of the element's children when they are one literal
    /// text and nothing else (`<label>A</label>`), interned: a value a
    /// student's change may write, as a `<text>`'s literal is.
    /// [`sole_literal_text`](Self::sole_literal_text) with the white
    /// space at either end trimmed: an `<m>`'s LaTeX.
    pub(crate) fn sole_literal_trimmed(&mut self) -> Option<crate::dast::StrId> {
        let d = self.p.rd.dast;
        match self.elem().children[..] {
            [Child::Text(s)] => Some(self.p.ar.intern_literal(d, d.strings.get(s).trim())),
            // Nothing in it: what a change writes is its own too, and a
            // reload restores it (#5859).
            [] if self.elem().extend.is_none() => Some(self.p.ar.intern_literal(d, "")),
            _ => None,
        }
    }

    /// The string id of the one literal text the element holds inside a
    /// chain of inline markup tags, each the only child of the one around
    /// it (`<label><em>Hello</em></label>`), interned, and whether one is a
    /// `<q>` (`Some(false)`) or an `<sq>` (`Some(true)`), which quotes it: a
    /// value a change to the element writes, landing in the markup
    /// (INHERITANCE-1.9, #5791). None without such a tag, or with another
    /// that adds delimiters, or with two quotes.
    pub(crate) fn sole_marked_text(&mut self) -> Option<(crate::dast::StrId, Option<bool>)> {
        use crate::components::ComponentType as C;
        let d = self.p.rd.dast;
        let (mut at, mut through, mut quote) = (self.e, 0, None);
        loop {
            match self.p.rd.own_row(self.t, at).children[..] {
                [Child::Text(s)] if through > 0 => {
                    return Some((self.p.ar.intern_literal(d, d.strings.get(s)), quote));
                }
                [Child::Elem(x)] => {
                    let ty = self.p.rd.own_row(self.t, x).component_type;
                    if !ty.is_inline_markup() || through > 8 {
                        return None;
                    }
                    match ty {
                        C::Q | C::Sq if quote.is_none() => quote = Some(ty == C::Sq),
                        _ if ty.text_kind().is_some() => return None,
                        _ => {}
                    }
                    (at, through) = (x, through + 1);
                }
                _ => return None,
            }
        }
    }

    pub(crate) fn sole_literal_text(&mut self) -> Option<crate::dast::StrId> {
        let d = self.p.rd.dast;
        match self.elem().children[..] {
            [Child::Text(s)] => Some(self.p.ar.intern_literal(d, d.strings.get(s))),
            _ => None,
        }
    }

    /// The one child of the element that is a value named whole, a number, a
    /// math, a text or a boolean, by a reference or an element written in
    /// it, blanks around it aside: what a text typed into it changes. None
    /// where it is hidden, or may be, or is an input.
    pub(crate) fn sole_value_child(&mut self) -> Result<Option<RefId>> {
        let d = self.p.rd.dast;
        let children = self.elem().children.clone();
        let mut shown = children
            .iter()
            .filter(|c| !matches!(c, Child::Text(s) if d.strings.get(*s).trim().is_empty()));
        let (Some(child), None) = (shown.next(), shown.next()) else {
            return Ok(None);
        };
        let p = match child {
            Child::Text(_) => return Ok(None),
            Child::Macro(id) => self.p.plan_ref_child(self.t, *id)?,
            &Child::Elem(k) => {
                let row = self.p.rd.own_row(self.t, k);
                if !matches!(row.body, Body::Plain)
                    || row.node != NodeId::NONE && d.attr_peek(row.node, "hide").is_some()
                {
                    return Ok(None);
                }
                self.p.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(k)],
                    None,
                    RefDisplay::Spelled("(a child)".into()),
                ))
            }
        };
        let value = matches!(
            self.entry_kind(&ListEntry::Ref(p)),
            Some(ValueKind::Number | ValueKind::Math | ValueKind::Text | ValueKind::Boolean)
        );
        let named = self.ref_prop_name(p).is_none()
            && !self.names_hidden(p)
            && self.bare_ref_hide(p).is_none()
            && (self.ref_elem_type(p))
                .is_some_and(|ty| !ty.is_input() && ty.default_prop().is_some());
        Ok((value && named).then_some(p))
    }

    /// The text of the element's children, as they are built, joined
    /// (ADR 0053, ADR 0075): a text piece as written, a reference's and an
    /// element child's value as `Join` writes it (a number as shown, a
    /// boolean as `true` or `false`, an expression as printed, a text as
    /// it is), in hidden ports of `wiring`; an element child with no value
    /// of its own as it shows in text (an `<em>` its children's text, a
    /// `<q>` that between its quotes, a character itself). None when an
    /// element child has no value to join and is no such tag (an `<m>`).
    pub(crate) fn children_joined(&mut self, wiring: &mut ElemWiring) -> Result<Option<Source>> {
        self.children_joined_as(wiring, Joined::Plain)
    }

    /// The text an attribute's `nodes` write, text and references
    /// together, a number as it shows: a hidden port of `wiring`.
    pub(crate) fn text_of_nodes(
        &mut self,
        wiring: &mut ElemWiring,
        nodes: &[NodeId],
    ) -> Result<Port> {
        let (t, e) = (self.t, self.e);
        let scope = self.p.rd.own_row(t, e).name_scope;
        self.p.plan_text_of(t, e, scope, wiring, nodes, true)
    }

    /// [`children_joined`](Self::children_joined), an element child as it
    /// shows in a label's text (INHERITANCE-1.9): `<em>` its children's
    /// text, an `<m>` of written text that LaTeX in `\(` and `\)`.
    pub(crate) fn children_shown(&mut self, wiring: &mut ElemWiring) -> Result<Option<Source>> {
        self.children_joined_as(wiring, Joined::Shown)
    }

    /// A label's children as plain text (`latex` false) or as LaTeX:
    /// as [`children_shown`](Self::children_shown) joins them, but an
    /// element child with a `text` (a `latex`) its own, an `<m>` or a
    /// `<math>` its math so written (#4614).
    pub(crate) fn children_as_text(
        &mut self,
        wiring: &mut ElemWiring,
        latex: bool,
    ) -> Result<Option<Source>> {
        self.children_joined_as(wiring, Joined::Text { latex })
    }

    /// A reference to prop `name` of element child `k` where it is a
    /// `<math>` or an `<m>` written, shown: what a label of one reads
    /// (#4375).
    fn sole_math_prop(&mut self, k: ElemId, name: &str) -> Option<RefId> {
        let row = self.p.rd.own_row(self.t, k);
        let d = self.p.rd.dast;
        if !crate::components::containers::label::labels_with_latex(row.component_type)
            || row.node == NodeId::NONE
            || d.attr_peek(row.node, "hide").is_some()
        {
            return None;
        }
        self.child_prop(k, name)
    }

    /// A reference to element child `k`'s prop `name`, if its type has one.
    fn child_prop(&mut self, k: ElemId, name: &str) -> Option<RefId> {
        let ty = self.p.rd.own_row(self.t, k).component_type;
        let sel = ty.resolve_prop(name)?;
        Some(self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            Some(crate::compile::ir::RefProp::of(ty, sel)),
            RefDisplay::Spelled("(a child)".into()),
        )))
    }

    /// Element `k` as it shows in a label's text: an `<m>` its LaTeX in
    /// `\(` and `\)`, else as
    /// [`elem_shown`](Self::elem_shown) shows it, a value as a `<text>` of
    /// it.
    fn label_shown(&mut self, k: ElemId, wiring: &mut ElemWiring) -> Result<Option<Source>> {
        let d = self.p.rd.dast;
        let row = self.p.rd.own_row(self.t, k);
        if row.node != NodeId::NONE && d.str(row.node) == "m" {
            let mut latex = String::new();
            for ch in &row.children {
                match *ch {
                    Child::Text(s) => latex.push_str(d.strings.get(s)),
                    // One holding a value (`<m>$n/2</m>`): its LaTeX, as it
                    // is now.
                    _ => {
                        let Some(p) = self.child_prop(k, "latex") else {
                            return Ok(None);
                        };
                        let latex = wiring.hidden(Source::reference(p));
                        return Ok(Some(Source::computed(
                            OpSpec::Sym(SymKind::DelimitedLatex),
                            vec![latex],
                        )));
                    }
                }
            }
            let id = self
                .p
                .ar
                .intern_literal(d, &crate::program::text_ops::delimited_latex(&latex));
            return Ok(Some(Source::Leaf(Leaf::GivenText(Some(id)))));
        }
        let show = |ctx: &mut Self, w: &mut ElemWiring, p: RefId| {
            crate::components::values::text::text_of(ctx, w, p)
        };
        self.elem_shown(k, wiring, &show)
    }

    /// Reference `p` to one math, in a text: read as that math's text or
    /// LaTeX (`x²`, as `$m.text`), as an element child is
    /// (CORE-REQUESTS row 181).
    fn read_as_text(&mut self, p: RefId, latex: bool) {
        let plan = &self.p.ar.refs[p.index()];
        if plan.then.is_some()
            || !plan.entries.is_empty()
            || self.reference_entries(p).is_some()
            || self.entry_kind(&ListEntry::Ref(p)) != Some(ValueKind::Math)
        {
            return;
        }
        use crate::compile::ir::{RefProp, ValueText};
        let (prop, then) = match self.p.ar.refs[p.index()].prop {
            Some(prop) => (
                prop,
                Some(ValueText {
                    latex,
                    boolean: false,
                    number: false,
                    hide: false,
                    entry_hide: None,
                    words: None,
                    whether: None,
                }),
            ),
            None => {
                let Some(ty) = self.reference_type(p).ok().flatten() else {
                    return;
                };
                // Its own text where it has one (a `<math>`'s, rounded as
                // it shows), else its value's (a `<function>`'s formula).
                let own = if latex {
                    RefProp::named(ty, "latex")
                } else {
                    shown_text(ty)
                };
                match own {
                    Some(own) => (own, None),
                    None => match ty.def().default_prop.and_then(|d| RefProp::named(ty, d)) {
                        Some(prop) => (
                            prop,
                            Some(ValueText {
                                latex,
                                boolean: false,
                                number: false,
                                hide: false,
                                entry_hide: None,
                                words: None,
                                whether: None,
                            }),
                        ),
                        None => return,
                    },
                }
            }
        };
        let plan = &mut self.p.ar.refs[p.index()];
        plan.prop = Some(prop);
        plan.then = then;
    }

    fn children_joined_as(
        &mut self,
        wiring: &mut ElemWiring,
        mode: Joined,
    ) -> Result<Option<Source>> {
        let (t, e) = (self.t, self.e);
        let d = self.p.rd.dast;
        let children = read_in_its_text(self, self.elem().children.clone());
        // A label of one text element is that text, which a change
        // written to the label sets (`$ti.label` of
        // `<label><text>Hello</text></label>`, INHERITANCE-1.9, #2984).
        if mode == Joined::Shown
            && let [Child::Elem(k)] = children[..]
        {
            let p = self.p.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(k)],
                None,
                RefDisplay::Spelled("(a child)".into()),
            ));
            if self.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Text)
                && self.p.rd.own_row(t, k).node != NodeId::NONE
                && d.attr_peek(self.p.rd.own_row(t, k).node, "hide").is_none()
            {
                return Ok(Some(Source::reference(p)));
            }
            // A label of one `<math>` is its LaTeX between `\(` and `\)`,
            // and a change written to the label sets the math's LaTeX, its
            // delimiters taken off (#4375), as the current core has it.
            if let Some(latex) = self.sole_math_prop(k, "latex") {
                let latex = wiring.hidden(Source::reference(latex));
                return Ok(Some(Source::computed(
                    OpSpec::Sym(SymKind::DelimitedLatex),
                    vec![latex],
                )));
            }
        }
        // Its text or LaTeX is the math's, which a change sets (#4375).
        if let Joined::Text { latex } = mode
            && let [Child::Elem(k)] = children[..]
            && let Some(p) = self.sole_math_prop(k, if latex { "latex" } else { "text" })
        {
            return Ok(Some(Source::reference(p)));
        }
        let mut parts = Vec::with_capacity(children.len());
        for ch in children {
            let source = match ch {
                Child::Text(s) => {
                    let id = self.p.ar.intern_literal(d, d.strings.get(s));
                    Source::Leaf(Leaf::GivenText(Some(id)))
                }
                Child::Macro(id) => {
                    let p = self.p.plan_ref_child(t, id)?;
                    if mode == Joined::Plain && self.names_hidden(p) {
                        continue;
                    }
                    if let Joined::Text { latex } = mode {
                        self.read_as_text(p, latex);
                    }
                    let source = self.joined_ref(wiring, p);
                    // One to a component hidden by its own `hide` adds
                    // nothing, as it shows (INHERITANCE-2.4).
                    match (mode == Joined::Plain)
                        .then(|| self.bare_ref_hide(p))
                        .flatten()
                    {
                        Some(h) => self.unless_hidden(wiring, source, h),
                        None => source,
                    }
                }
                // One written hidden adds nothing, whatever it holds
                // (LISTS-1.5).
                Child::Elem(k) if mode == Joined::Plain && self.written_hide(k) == Some(true) => {
                    continue;
                }
                Child::Elem(k)
                    if let Joined::Text { latex } = mode
                        && let Some(p) =
                            self.child_prop(k, if latex { "latex" } else { "text" }) =>
                {
                    self.joined_ref(wiring, p)
                }
                Child::Elem(k) if mode != Joined::Plain => match self.label_shown(k, wiring)? {
                    Some(source) => source,
                    None => return Ok(None),
                },
                // A bare reference to a group written hidden, built as an
                // extend of it, the same (INHERITANCE-2.4).
                Child::Elem(k)
                    if mode == Joined::Plain
                        && let row = self.p.rd.own_row(t, k)
                        && row.component_type.plays(Role::Group)
                        && row.node == NodeId::NONE
                        && let Some(x) = row.extend
                        && self.names_hidden(x) =>
                {
                    continue;
                }
                // Math notation (`<m>`, `<me>`) is its text, its LaTeX
                // read as math and written as text (`f(ξ) = sin(ξ)`), as
                // a choice's text writes it (#3723).
                Child::Elem(k)
                    if self.p.rd.owned_row(t, e, k).component_type.is_notation()
                        && let Some(p) = self.child_prop(k, "text") =>
                {
                    self.joined_ref(wiring, p)
                }
                Child::Elem(k) => {
                    let ty = self.p.rd.owned_row(t, e, k).component_type;
                    // One whose items show separated (a `<lorem>`): their
                    // texts so joined, its `text` (CORE-REQUESTS row 79).
                    if ty.def().default_prop.is_none()
                        && matches!(
                            ty.text_kind(),
                            Some(crate::components::TextKind::Separated(_))
                        )
                        && let Some(sel) = ty.resolve_prop("text")
                    {
                        let p = self.p.ar.push_ref(RefPlan::made(
                            0,
                            vec![Step::Elem(k)],
                            Some(crate::compile::ir::RefProp::of(ty, sel)),
                            RefDisplay::Spelled("(a child)".into()),
                        ));
                        let source = self.joined_ref(wiring, p);
                        parts.push(wiring.hidden(source));
                        continue;
                    }
                    // One with no value of its own as it shows in text:
                    // an `<em>` its children's text, a `<q>` that between
                    // its quotes (a choice of `dark <em>blue</em>` is
                    // `dark blue`, as it shows).
                    if ty.def().default_prop.is_none() {
                        // Any other (an `<m>`) has no text to join; a
                        // `<conditionalContent>` the text of the case it
                        // shows (a choice's, #3745).
                        let reactive = matches!(self.p.rd.own_row(t, k).body, Body::Choice(_));
                        if !reactive
                            && !ty.is_inline_markup()
                            && !matches!(
                                ty.text_kind(),
                                Some(crate::components::TextKind::Delimited(..))
                            )
                        {
                            return Ok(None);
                        }
                        let show =
                            |ctx: &mut Self, w: &mut ElemWiring, p: RefId| ctx.joined_ref(w, p);
                        match self.elem_shown(k, wiring, &show)? {
                            Some(source) => {
                                let source = match self.written_child_hide(k) {
                                    Some(h) => self.unless_hidden(wiring, source, h),
                                    None => source,
                                };
                                parts.push(wiring.hidden(source));
                                continue;
                            }
                            None => return Ok(None),
                        }
                    }
                    let p = self.p.ar.push_ref(RefPlan::made(
                        0,
                        vec![Step::Elem(k)],
                        None,
                        RefDisplay::Spelled("(a child)".into()),
                    ));
                    let source = self.joined_ref(wiring, p);
                    // One that writes its `hide` adds nothing while it is
                    // hidden, as it shows (LISTS-1.5, #2982).
                    match self.written_child_hide(k) {
                        Some(h) => self.unless_hidden(wiring, source, h),
                        None => source,
                    }
                }
            };
            parts.push(wiring.hidden(source));
        }
        if parts.is_empty() {
            let id = self.p.ar.intern_literal(d, "");
            return Ok(Some(Source::Leaf(Leaf::GivenText(Some(id)))));
        }
        if parts.len() > usize::from(u8::MAX) {
            return Ok(None);
        }
        let join = SymKind::JoinWith {
            n: byte(parts.len()),
            kinds: 0,
            sep: crate::program::texts::Sep::Empty,
        };
        Ok(Some(Source::computed(OpSpec::Sym(join), parts)))
    }

    /// The `hide` of element child `k`, where it writes one or extends what
    /// may.
    pub(crate) fn written_child_hide(&mut self, k: ElemId) -> Option<RefId> {
        self.may_hide(self.t, k)
            .then(|| self.child_prop(k, "hide"))
            .flatten()
    }

    /// Whether element `k` of `t` writes its `hide`, or extends a component
    /// that does; so taken where what it extends is not known here.
    fn may_hide(&self, mut t: TemplateId, mut k: ElemId) -> bool {
        let d = self.p.rd.dast;
        for _ in 0..16 {
            let row = self.p.rd.own_row(t, k);
            let written =
                |name: &str| row.node != NodeId::NONE && d.attr_peek(row.node, name).is_some();
            if written("hide") {
                return true;
            }
            let list = || (self.p.rd.held_copy(t, k)).or_else(|| self.p.rd.linked_list(t, k));
            let Some(x) = row.extend.or_else(list) else {
                return written("extend");
            };
            let plan = &self.p.ar.refs[x.index()];
            // A part of a component: an entry may hide, a prop's value
            // doesn't.
            if !plan.entries.is_empty() {
                return true;
            }
            let Some((rt, re)) = self.p.rd.read_target(&self.p.ar, t, x) else {
                return true;
            };
            (t, k) = (rt, re);
        }
        true
    }

    /// Whether reference `p` names whole, by a path of names alone, a
    /// component written hidden, which a reference is too
    /// (INHERITANCE-2.4).
    fn names_hidden(&self, p: RefId) -> bool {
        let d = self.p.rd.dast;
        self.ref_written_row(p).is_some_and(|row| {
            let node = row.attr_node(d, "hide");
            node != NodeId::NONE
                && d.attr_peek(node, "hide")
                    .and_then(|a| self.p.rd.attr_text(a))
                    .is_some_and(|text| ["", "true"].contains(&&*text.trim().to_lowercase()))
        })
    }

    /// The `hide` of the component reference `p` names whole, by a path of
    /// names alone, where its own can hide it (INHERITANCE-2.4).
    fn bare_ref_hide(&mut self, p: RefId) -> Option<RefId> {
        let plan = &self.p.ar.refs[p.index()];
        let d = self.p.rd.dast;
        if !plan.entries.is_empty()
            || plan.node == NodeId::NONE
            || d.kind(plan.node) != NodeKind::Macro
        {
            return None;
        }
        // A prop written out (`$x.value`) is that value, shown.
        if plan.prop.is_some() {
            let (rt, x) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
            let name = self.p.rd.referent_row(rt, x).name;
            if name == StrId::NONE || d.macro_path(plan.node).last() != Some(&name) {
                return None;
            }
        }
        // Nothing to read where neither it nor what it extends writes one.
        let (rt, x) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
        self.may_hide(rt, x)
            .then(|| self.path_hides(p))
            .flatten()?
            .1
    }

    /// `source`, a text, while `hide` doesn't hold, else the empty text.
    fn unless_hidden(&mut self, wiring: &mut ElemWiring, source: Source, hide: RefId) -> Source {
        let shown = wiring.hidden(source);
        let hide = wiring.hidden(Source::reference(hide));
        let hidden = wiring.hidden(Source::computed(OpSpec::Truthy, vec![hide]));
        let one = wiring.hidden(Source::constant(1.0));
        let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, hidden]));
        let id = self.p.ar.intern_literal(self.p.rd.dast, "");
        let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))));
        Source::vector(VecOp::Choose { n: 2 }, vec![pick, shown, empty])
    }

    /// Reference `p` as a join of children reads it: as a `<text>` shows
    /// it (ADR 0053, ADR 0075): a number as shown, a boolean as `true` or
    /// `false`, an expression or a point as printed, a sequence's entries
    /// joined, a text as it is. A point read raw would hand the join two
    /// cells where it takes one.
    fn joined_ref(&mut self, wiring: &mut ElemWiring, p: RefId) -> Source {
        crate::components::values::text::shown_text_of(self, wiring, p)
    }

    /// The text of a value's content joined (ADR 0053), as
    /// [`children_joined`](Self::children_joined) joins the children: a
    /// text piece as written, a reference read through `show` (the source
    /// of its text: as `Join` writes it for an `<updateValue type="text">`,
    /// by what its referent is for a `<text>`), in hidden ports of
    /// `wiring`. An element among them is the element child built for it
    /// as it shows in text ([`elem_shown`](Self::elem_shown)); None when
    /// none was built for it (an attribute's) or it shows in no text.
    pub(crate) fn content_joined(
        &mut self,
        v: &ValueChildren,
        wiring: &mut ElemWiring,
        show: impl Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Result<Option<Source>> {
        self.content_joined_by(v, wiring, show, crate::program::texts::Sep::Empty)
    }

    /// [`Self::content_joined`], its parts joined by `sep`: a `<text>`'s
    /// by [`Sep::Spaced`](crate::program::texts::Sep::Spaced), where
    /// spaces that meet are one (VALUES-2.10).
    pub(crate) fn content_joined_by(
        &mut self,
        v: &ValueChildren,
        wiring: &mut ElemWiring,
        show: impl Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
        sep: crate::program::texts::Sep,
    ) -> Result<Option<Source>> {
        let scope = self.scope_for(&v.nodes);
        let copied =
            (self.referents.iter()).any(|b| v.nodes.first().is_some_and(|n| b.subtree.contains(n)));
        let d = self.p.rd.dast;
        let mut parts = Vec::with_capacity(v.nodes.len());
        for &n in v.nodes.iter() {
            let source = match d.kind(n) {
                NodeKind::Text => {
                    Source::Leaf(Leaf::GivenText(Some(self.p.ar.intern_literal(d, d.str(n)))))
                }
                NodeKind::Macro => {
                    let mut p = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, n)?;
                    if copied {
                        p = self.p.of_the_copy((self.t, self.e), p);
                    }
                    // A group of several is its content (PLACEMENT-1.1).
                    if self.group_parts(p, wiring, &show, &mut parts) {
                        continue;
                    }
                    show(self, wiring, p)
                }
                // Nothing of it, as anywhere (PLACEMENT-1.4).
                NodeKind::Element if d.str(n) == "setup" => continue,
                // An element the type builds (a `<text>`'s, ADR 0053):
                // as it shows in text; a group of several, written or an
                // extend of one, its content (PLACEMENT-1.1).
                NodeKind::Element => match self.built_child(n) {
                    Some(k)
                        if self
                            .p
                            .rd
                            .own_row(self.t, k)
                            .component_type
                            .plays(Role::Group)
                            && {
                                let p = self.p.ar.push_ref(RefPlan {
                                    then: None,
                                    hops: 0,
                                    steps: vec![Step::Elem(k)],
                                    prop: None,
                                    entries: Vec::new(),
                                    display: RefDisplay::Spelled("<group>".into()),
                                    node: n,
                                });
                                self.group_parts(p, wiring, &show, &mut parts)
                            } =>
                    {
                        continue;
                    }
                    Some(k) => match self.elem_text(k, wiring, &show, false)? {
                        Some(source) => source,
                        // A group made from one in an iteration, which
                        // holds nothing here: what a reference to it reads
                        // (#5386).
                        None if self.p.rd.own_row(self.t, k).extend.is_some() => {
                            let p = self.p.ar.push_ref(RefPlan {
                                then: None,
                                hops: 0,
                                steps: vec![Step::Elem(k)],
                                prop: None,
                                entries: Vec::new(),
                                display: RefDisplay::Spelled("<group>".into()),
                                node: n,
                            });
                            match self.through_groups_of_one(p) {
                                q if q == p => return Ok(None),
                                q => show(self, wiring, q),
                            }
                        }
                        None => return Ok(None),
                    },
                    None => return Ok(None),
                },
                NodeKind::Other => continue,
            };
            parts.push(wiring.hidden(source));
        }
        // A conditional alone is the text of the case it shows, which a
        // change reaches (INTERACTION-1.1).
        if let &[only] = &parts[..]
            && sep == crate::program::texts::Sep::Empty
            && self.lone_element(&v.nodes).as_deref() == Some("conditionalContent")
        {
            return Ok(Some(Source::own(only)));
        }
        Ok(self.joined_parts_by(parts, sep))
    }

    /// Whether reference `p` names a group of several written with text
    /// and elements alone, read as its content where one value is read
    /// (PLACEMENT-1.1), or a group of one that holds it (LISTS-2.4).
    pub(crate) fn group_of_several(&mut self, p: RefId) -> bool {
        let p = self.through_groups(p);
        self.p.rd.group_of_several(&self.p.ar, self.t, p).is_some()
    }

    /// What reference `p` names through groups of one.
    fn through_groups(&mut self, p: RefId) -> RefId {
        (self.p.rd.through_groups_of_one(&mut self.p.ar, self.t, p)).unwrap_or(p)
    }

    /// The picks of the select of several reference `p` names whole, each as
    /// `show` shows it, with commas between them (LISTS-1.1); of a count
    /// only the check knows, a reference to the repeat over them.
    pub(crate) fn picks_shown(
        &mut self,
        p: RefId,
        wiring: &mut ElemWiring,
        show: impl Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Option<Source> {
        let picks = (self.p.rd).picks_written(&mut self.p.ar, self.t, p)?;
        if let &[repeat] = &picks[..] {
            return Some(show(self, wiring, repeat));
        }
        let parts = (picks.into_iter())
            .map(|q| {
                let shown = show(self, wiring, q);
                wiring.hidden(shown)
            })
            .collect();
        self.joined_parts_by(parts, crate::program::texts::Sep::Commas)
    }

    /// The text of the group reference `p` names, when it holds text alone:
    /// its content, where a value reads it (REFERENCES-1.3, #5646).
    pub(crate) fn text_of_group(&self, p: RefId) -> Option<String> {
        let (gt, ge) = self.p.rd.group_of_text(&self.p.ar, self.t, p)?;
        let strings = &self.p.rd.dast.strings;
        let children = &self.p.rd.own_row(gt, ge).children;
        Some(
            (children.iter())
                .filter_map(|c| match c {
                    Child::Text(s) => Some(strings.get(*s)),
                    _ => None,
                })
                .collect(),
        )
    }

    /// Reference `p`, when it names a group of several
    /// ([`Self::group_of_several`]), pushed onto `parts` as its content:
    /// its text as written, each element as `show` shows it read through
    /// the group. False, pushing nothing, for anything else.
    fn group_parts(
        &mut self,
        p: RefId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
        parts: &mut Vec<Port>,
    ) -> bool {
        let p = self.through_groups(p);
        let rd = &self.p.rd;
        let Some((gt, ge)) = (rd.group_of_several(&self.p.ar, self.t, p))
            .or_else(|| rd.group_of_text(&self.p.ar, self.t, p))
        else {
            return false;
        };
        let children = self.p.rd.own_row(gt, ge).children.clone();
        let d = self.p.rd.dast;
        for c in children {
            if self.p.rd.never_shown(gt, &c) {
                continue;
            }
            let source = match c {
                Child::Text(s) => Source::Leaf(Leaf::GivenText(Some(
                    self.p.ar.intern_literal(d, d.strings.get(s)),
                ))),
                Child::Elem(_) | Child::Macro(_) => {
                    let at = (gt, ge);
                    let Some(q) = self.p.rd.part_of_group(&mut self.p.ar, p, at, &c) else {
                        continue;
                    };
                    show(self, wiring, q)
                }
            };
            parts.push(wiring.hidden(source));
        }
        true
    }

    /// `parts`, hidden ports, joined with no separator; the empty text
    /// for none, None for more than a join takes.
    fn joined_parts(&mut self, parts: Vec<Port>) -> Option<Source> {
        self.joined_parts_by(parts, crate::program::texts::Sep::Empty)
    }

    /// [`Self::joined_parts`], joined by `sep`.
    fn joined_parts_by(
        &mut self,
        parts: Vec<Port>,
        sep: crate::program::texts::Sep,
    ) -> Option<Source> {
        if parts.len() > usize::from(u8::MAX) {
            return None;
        }
        if parts.is_empty() {
            let d = self.p.rd.dast;
            let id = self.p.ar.intern_literal(d, "");
            return Some(Source::Leaf(Leaf::GivenText(Some(id))));
        }
        let join = SymKind::JoinWith {
            n: byte(parts.len()),
            kinds: 0,
            sep,
        };
        Some(Source::computed(OpSpec::Sym(join), parts))
    }

    /// The text of `v`, each reference in it read as `stand_in`.
    pub(crate) fn text_with_references_as(&self, v: &ValueChildren, stand_in: &str) -> String {
        let dast = self.p.rd.dast;
        let piece = |&n: &NodeId| match dast.kind(n) {
            NodeKind::Text => dast.str(n),
            NodeKind::Macro => stand_in,
            _ => "",
        };
        v.nodes.iter().map(piece).collect()
    }

    /// A reference to the one thing `v` holds, when that is a text written
    /// there (`<text><text>a</text></text>`).
    pub(crate) fn sole_text_child(&mut self, v: &ValueChildren) -> Option<RefId> {
        let &[n] = &v.nodes[..] else {
            return None;
        };
        if self.p.rd.dast.kind(n) != NodeKind::Element {
            return None;
        }
        let k = self.built_child(n)?;
        let row = self.p.rd.own_row(self.t, k);
        let ty = row.component_type;
        if !ty.plays(Role::TextValue) || !matches!(row.body, Body::Plain) {
            return None;
        }
        Some(self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            None,
            RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
        )))
    }

    /// The element child built for node `n` (a `<text>`'s element child,
    /// [`Flags::joins_elements`](crate::components::Flags::joins_elements)).
    /// In a copy, the clone of the one built for it (#4438).
    fn built_child(&self, n: NodeId) -> Option<ElemId> {
        let written = |k| {
            let row = self.p.rd.own_row(self.t, k);
            match row.cloned {
                true => self.p.rd.source_node(&self.p.clones, self.t, k),
                false => row.node,
            }
        };
        self.elem().children.iter().find_map(|ch| match *ch {
            Child::Elem(k) if written(k) == n => Some(k),
            _ => None,
        })
    }

    /// Reference `p` among a container's children, as it draws in text: one
    /// to a component hidden by its own `hide` is hidden too, and draws
    /// nothing (INHERITANCE-1.12, INHERITANCE-2.4). None for one written
    /// hidden.
    fn ref_unless_hidden(
        &mut self,
        p: RefId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Option<Source> {
        if self.names_hidden(p) {
            return None;
        }
        let source = show(self, wiring, p);
        Some(match self.bare_ref_hide(p) {
            Some(h) => self.unless_hidden(wiring, source, h),
            None => source,
        })
    }

    /// Element `k` among a container's children, as it draws in text: one
    /// hidden by its own `hide`, or made by a reference to one that is,
    /// draws nothing (INHERITANCE-1.12, INHERITANCE-2.4). `drawn` as
    /// [`Self::elem_text`] takes it.
    fn elem_unless_hidden(
        &mut self,
        k: ElemId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
        drawn: bool,
    ) -> Result<Drawn> {
        let row = self.p.rd.own_row(self.t, k);
        let made = row.node == NodeId::NONE || self.p.rd.dast.kind(row.node) == NodeKind::Macro;
        if self.written_hide(k) == Some(true)
            || made && row.extend.is_some_and(|x| self.names_hidden(x))
        {
            return Ok(Drawn::Nothing);
        }
        let Some(source) = self.elem_text(k, wiring, show, drawn)? else {
            return Ok(Drawn::Unknown);
        };
        Ok(Drawn::Text(match self.written_child_hide(k) {
            Some(h) => self.unless_hidden(wiring, source, h),
            None => source,
        }))
    }

    /// Whether group `k` puts commas between its items (`asList`), written
    /// on it or on a group it shows again or extends. None where that, or
    /// what it extends, is not known here.
    fn lists_with_commas(&self, k: ElemId) -> Option<bool> {
        let d = self.p.rd.dast;
        let (mut t, mut k) = (self.t, k);
        for _ in 0..16 {
            let row = self.p.rd.own_row(t, k);
            if row.node != NodeId::NONE && d.attr_peek(row.node, "asList").is_some() {
                return self.written_as_list(row.node)?.or(Some(false));
            }
            let Some(x) = row.extend else {
                return Some(false);
            };
            (t, k) = self.p.rd.read_target(&self.p.ar, t, x)?;
        }
        None
    }

    /// Element `k` of the template, under this element, as it shows in
    /// text (the document's `rendered_text`, ADR 0053), in hidden ports of
    /// `wiring`: a value through `show` (a number as shown, a math as its
    /// text), a delimited one (`<q>`, `<lsq/>`) its delimiters around its
    /// children's text, one that shows its children (`<em>`) their text.
    /// None for one that shows in no text a join makes (a list of items,
    /// a separated one, a value with no default prop).
    fn elem_shown(
        &mut self,
        k: ElemId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Result<Option<Source>> {
        self.elem_text(k, wiring, show, true)
    }

    /// [`elem_shown`](Self::elem_shown); of a reactive choice not `drawn`,
    /// as part of a value, with what its case holds hidden (VALUES-2.2).
    fn elem_text(
        &mut self,
        k: ElemId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
        drawn: bool,
    ) -> Result<Option<Source>> {
        use crate::components::TextKind;
        let row = self.p.rd.own_row(self.t, k);
        let ty = row.component_type;
        // A copy of a container that has a text of its own (`$m` of an
        // `<m>`) holds its content in what it copies: that text.
        if row.extend.is_some()
            && (row.node == NodeId::NONE || row.children.is_empty())
            && ty.container()
            && ty.structure_kind().is_none()
            && ty.prop_index("text").is_some()
            && let Some(text) = self.child_prop(k, "text")
        {
            return Ok(Some(Source::reference(text)));
        }
        // One the core makes, written nowhere (an answer's input): no
        // reference reads it here. What a reference shows again (`$g`, and
        // what the group holds) is written where its original is.
        // What is made to show one of several things (`$fig.caption`, where
        // each option of a select writes it), a choice among copies of them
        // and the group around it, shows that one.
        let around = ty.plays(crate::components::Role::Group) && !row.children.is_empty()
            || matches!(row.body, Body::Choice(_));
        if row.node == NodeId::NONE
            && row.source() == NodeId::NONE
            && row.extend.is_none()
            && !row.cloned
            && !around
        {
            return Ok(None);
        }
        // A graph shows no text where it is written: what it draws is no
        // part of a paragraph's text, as in the current core (#4870). Nor is
        // a footnote, a note on that text (footnote.marker).
        if ty.graph_bounds().is_some() || ty.is_a_note() {
            return Ok(Some(Source::Leaf(Leaf::GivenText(Some(
                self.p.ar.intern_literal(self.p.rd.dast, ""),
            )))));
        }
        // A reactive choice: the text of the case it shows (CHOICES-1.3,
        // #3837).
        if let Body::Choice(cid) = row.body {
            // An input written in it is no value here, but an error at the
            // input (REFERENCES-1.11).
            let written = !row.cloned && row.extend.is_none();
            if !drawn
                && written
                && self.p.rd.choice(cid).branches.iter().any(|&b| {
                    (self.p.rd.one_elem(b))
                        .is_some_and(|x| self.p.rd.own_row(b, x).component_type.is_input())
                })
            {
                return Ok(None);
            }
            let whole = RefPlan::made(
                0,
                vec![Step::Elem(k)],
                None,
                RefDisplay::Spelled("<conditionalContent>".into()),
            );
            // A select of one: its pick's value (#5350).
            if !drawn && !self.p.rd.choice(cid).reactive {
                let p = self.p.ar.push_ref(whole);
                let pick = self.pick_of(p);
                let pick = pick.filter(|&q| self.entry_kind(&ListEntry::Ref(q)).is_some());
                return Ok(pick.map(|q| show(self, wiring, q)));
            }
            let shown = self.choice_shown(&whole, cid, wiring, show, drawn)?;
            return Ok(match shown {
                None if drawn => self.case_texts_shown(k, cid, wiring),
                shown => shown,
            });
        }
        // A list, or a text's pieces, a reference among this element's
        // children makes (`$l`, `$t.words`): as that reference shows
        // (#3847).
        if row.node != NodeId::NONE
            && self.p.rd.dast.kind(row.node) == NodeKind::Macro
            && (matches!(ty.text_kind(), Some(TextKind::Separated(_)))
                || matches!(row.body, Body::Repeat { .. }))
            && self
                .elem()
                .children
                .iter()
                .any(|c| matches!(c, Child::Elem(j) if *j == k))
        {
            let node = row.node;
            let scope = self.p.rd.child_scope(self.t, self.e);
            let p = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, node)?;
            if matches!(ty.text_kind(), Some(TextKind::Separated(_)))
                || self.ref_pieces(p).is_some()
            {
                return Ok(Some(show(self, wiring, p)));
            }
        }
        // A list, a repeat of values or a select of one written here: its
        // items' values, joined as a reference to it shows them.
        if !matches!(row.body, Body::Plain)
            || matches!(ty.text_kind(), Some(TextKind::Separated(_)))
        {
            let p = self.p.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(k)],
                None,
                RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
            ));
            let cap = self.live_cap();
            // An iteration of more than one value, or of none (an `<m>`).
            if let Body::Repeat { template } = row.body
                && !self.one_value_each(template)
            {
                return self.repeat_shown(k, template, wiring, show);
            }
            if self.reference_entries(p).is_some()
                || self.names_capped(p).is_some()
                || self.collect_items_shown(p, cap, false).is_some()
                || self.entry_kind(&ListEntry::Ref(p)).is_some()
            {
                return Ok(Some(show(self, wiring, p)));
            }
            if let Body::Repeat { template } = row.body {
                return self.repeat_shown(k, template, wiring, show);
            }
        }
        let def = ty.def();
        // An object with math to show, a line its equation, shows that
        // (REFERENCES-2.2, #5187).
        if def.default_prop.is_none()
            && let Some(crate::components::types::StandsIn::Shows { prop, ty: shown }) =
                ty.typing().and_then(|t| t.stands_in)
            && crate::components::PropType::Is(shown).value_kind() == Some(ValueKind::Math)
        {
            return Ok(self.child_prop(k, prop).map(|p| show(self, wiring, p)));
        }
        let mut listed = false;
        let (before, after) = match ty.text_kind() {
            Some(TextKind::Delimited(before, after)) => (before, after),
            Some(TextKind::Separated(_)) => return Ok(None),
            // One whose text is a prop of its own, with no value a reference
            // to it shows (a `<ref>`'s `linkText`): that prop (#4870).
            Some(TextKind::Text(pi)) if def.default_prop.is_none() => {
                // Made into a text (not drawn), one that stands in as a
                // text prop is that prop: an atom its name (D69, #5526).
                let name = match ty.typing().and_then(|t| t.stands_in) {
                    Some(crate::components::types::StandsIn::Shows { prop, ty: shown })
                        if !drawn && shown.plays(Role::TextValue) =>
                    {
                        prop
                    }
                    _ => ty.prop_defs()[pi].name,
                };
                return Ok(self.child_prop(k, name).map(Source::reference));
            }
            None if def.default_prop.is_none() => {
                // A `<group>` or a `<module>` written with its content shows
                // that content (PLACEMENT-1.1), so its text is its
                // children's; one with `asList` puts commas between its
                // items (LISTS-1.1).
                let group = (ty.plays(Role::Group) || ty.plays(Role::Module))
                    && matches!(row.body, Body::Plain)
                    && !row.children.is_empty();
                if group {
                    match self.lists_with_commas(k) {
                        None => return Ok(None),
                        Some(commas) => listed = commas,
                    }
                }
                if !def.children.built()
                    || ty.lists_items()
                    || def.machinery.is_some()
                    || (def.structure_kind.is_some() && !group)
                {
                    return Ok(None);
                }
                ("", "")
            }
            Some(_) | None => {
                let p = self.p.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(k)],
                    None,
                    RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
                ));
                // A list of components (a sort of atoms by a prop) shows in
                // no text a join makes: only a build knows, and nothing
                // reads it as a <text> (#5566).
                if self.names_components_in_order(p) {
                    return Ok(None);
                }
                return Ok(Some(show(self, wiring, p)));
            }
        };
        let d = self.p.rd.dast;
        let children = row.children.clone();
        let mut parts = Vec::with_capacity(children.len() + 2);
        if !before.is_empty() {
            let id = self.p.ar.intern_literal(d, before);
            parts.push(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))));
        }
        for ch in children {
            if self.p.rd.never_shown(self.t, &ch) {
                continue;
            }
            let source = match ch {
                Child::Text(s) => {
                    let id = self.p.ar.intern_literal(d, d.strings.get(s));
                    Source::Leaf(Leaf::GivenText(Some(id)))
                }
                Child::Macro(id) => {
                    let p = self.p.plan_ref_child(self.t, id)?;
                    match self.ref_unless_hidden(p, wiring, show) {
                        Some(source) => source,
                        None => continue,
                    }
                }
                Child::Elem(j) => match self.elem_unless_hidden(j, wiring, show, drawn)? {
                    Drawn::Nothing => continue,
                    Drawn::Text(source) => source,
                    Drawn::Unknown => return Ok(None),
                },
            };
            parts.push(wiring.hidden(source));
        }
        if !after.is_empty() {
            let id = self.p.ar.intern_literal(d, after);
            parts.push(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))));
        }
        // A block among them turns the commas off.
        if listed && !parts.is_empty() && !self.shows_block(self.t, k) {
            return Ok(Self::parts_joined_by(
                parts,
                crate::program::texts::Sep::Listed,
            ));
        }
        Ok(self.joined_parts(parts))
    }

    /// What the element at `node` writes of `asList`: `Some(None)` when it
    /// writes none; None when it is no literal, which only a build reads.
    fn written_as_list(&self, node: NodeId) -> Option<Option<bool>> {
        let rd = &self.p.rd;
        if node == NodeId::NONE {
            return Some(None);
        }
        let Some(a) = rd.dast.attr_peek(node, "asList") else {
            return Some(None);
        };
        let text = rd.attr_text(a)?;
        Some(Some(!text.trim().eq_ignore_ascii_case("false")))
    }

    /// Whether each iteration of the repeat of `template` is one component
    /// or reference, blank text aside, and no content (an `<m>`).
    fn one_value_each(&self, template: TemplateId) -> bool {
        let d = self.p.rd.dast;
        let mut pieces = self
            .p
            .rd
            .template_children(template)
            .iter()
            .filter(|c| !matches!(c, Child::Text(s) if d.strings.get(*s).trim().is_empty()));
        match (pieces.next(), pieces.next()) {
            (Some(Child::Macro(_)), None) => true,
            (Some(&Child::Elem(x)), None) => {
                let ty = self.p.rd.own_row(template, x).component_type;
                !ty.container() || ty.structure_kind().is_some()
            }
            _ => false,
        }
    }

    /// Whether element `k` of template `t`, a structure, shows a block (a
    /// `<p>`, an `<me>`), or a structure in it does, as the document's text
    /// finds it.
    fn shows_block(&self, t: TemplateId, k: ElemId) -> bool {
        let row = self.p.rd.own_row(t, k);
        match row.body {
            Body::Repeat { template } => {
                self.children_show_block(template, self.p.rd.template_children(template))
            }
            Body::Plain => self.children_show_block(t, &row.children),
            _ => false,
        }
    }

    /// [`Self::shows_block`] of `children` of template `t`.
    fn children_show_block(&self, t: TemplateId, children: &[Child]) -> bool {
        children.iter().any(|ch| {
            let &Child::Elem(x) = ch else { return false };
            let row = self.p.rd.own_row(t, x);
            if row.node != NodeId::NONE && self.p.rd.attr_flag(row.node, "hide") {
                false
            } else if row.component_type.structure_kind().is_some() {
                self.shows_block(t, x)
            } else {
                row.component_type.is_block()
            }
        })
    }

    /// `parts`, texts in hidden ports, joined by `sep`; None for more than
    /// a join takes.
    fn parts_joined_by(parts: Vec<Port>, sep: crate::program::texts::Sep) -> Option<Source> {
        if parts.is_empty() || parts.len() > usize::from(u8::MAX) {
            return None;
        }
        let join = SymKind::JoinWith {
            n: byte(parts.len()),
            kinds: 0,
            sep,
        };
        Some(Source::computed(OpSpec::Sym(join), parts))
    }

    /// Reference `p`, planned in the template of repeat `k`, as this one
    /// reads it in the repeat's `nth` iteration.
    fn in_iteration(&mut self, p: RefId, k: ElemId, nth: usize) -> RefId {
        let mut plan = self.p.ar.refs[p.index()].clone();
        for step in &mut plan.steps {
            if let Step::Iter(index) | Step::Item(_, index) = step {
                self.index_in_iteration(index, k, nth);
            }
        }
        for entry in &mut plan.entries {
            self.index_in_iteration(&mut entry.index, k, nth);
        }
        match plan.hops.checked_sub(1) {
            Some(hops) => plan.hops = hops,
            None => {
                let iteration = Step::Iter(IndexPlan::constant(nth as i64));
                plan.steps.splice(0..0, [Step::Elem(k), iteration]);
            }
        }
        self.p.ar.push_ref(plan)
    }

    /// [`Self::in_iteration`], of an index's terms.
    fn index_in_iteration(&mut self, index: &mut IndexPlan, k: ElemId, nth: usize) {
        for term in &mut index.terms {
            match term {
                IndexTerm::Const(_) => {}
                IndexTerm::Iter(0) => *term = IndexTerm::Const(nth as i64),
                IndexTerm::Iter(hops) => *hops -= 1,
                IndexTerm::Holding(h) if h.hops == 0 => {
                    *term = IndexTerm::Const(h.of(nth as i64));
                }
                IndexTerm::Holding(h) => h.hops -= 1,
                IndexTerm::Cell(q, _) => *q = self.in_iteration(*q, k, nth),
            }
        }
    }

    /// Repeat `k`, of `template`, as it shows in text where an iteration is
    /// more than one value, or a list: the text of each iteration's children
    /// one item, with commas between unless it writes `asList="false"` or
    /// holds a block (LISTS-1.1); an iteration past its count, or a hidden
    /// child, nothing. None where a child has no text known here.
    fn repeat_shown(
        &mut self,
        k: ElemId,
        template: TemplateId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Result<Option<Source>> {
        use crate::components::TextKind;
        use crate::program::texts::Sep;
        let most = crate::components::operators::sort::MAX_READ_ITEMS;
        let d = self.p.rd.dast;
        let row = self.p.rd.own_row(self.t, k);
        let ty = row.component_type;
        let Some(as_list) = self.written_as_list(row.node) else {
            return Ok(None);
        };
        enum Piece {
            Text(Port),
            Elem(ElemId),
            Ref(RefId),
        }
        let mut pieces = Vec::new();
        let children = self.p.rd.template_children(template);
        for ch in children {
            pieces.push(match *ch {
                Child::Text(s) => Piece::Text(self.literal_port(wiring, d.strings.get(s))),
                Child::Elem(x) => Piece::Elem(x),
                Child::Macro(id) => {
                    let planned = self.p.plan_ref_child(template, id);
                    match planned {
                        Ok(q) if !self.p.ar.refs[q.index()].names_nothing() => Piece::Ref(q),
                        _ => return Ok(None),
                    }
                }
            });
        }
        let p = self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            None,
            RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
        ));
        let Some(count) = self.items_count(p) else {
            return Ok(None);
        };
        let written = self.written_items(p).filter(|&n| n <= most);
        let read = written.unwrap_or_else(|| self.live_cap().min(most));
        if read == 0 {
            let empty = self.p.ar.intern_literal(d, "");
            return Ok(Some(Source::Leaf(Leaf::GivenText(Some(empty)))));
        }
        let count = wiring.hidden(Source::reference(count));
        if written.is_none() {
            wiring.caps(count, read, most);
        }
        let zero = wiring.hidden(Source::constant(0.0));
        let mut items = Vec::with_capacity(read);
        for nth in 1..=read {
            let mut parts = Vec::with_capacity(pieces.len());
            for piece in &pieces {
                let x = match *piece {
                    Piece::Text(port) => {
                        parts.push(port);
                        continue;
                    }
                    Piece::Ref(q) => {
                        let q = self.in_iteration(q, k, nth);
                        if let Some(shown) = self.ref_unless_hidden(q, wiring, show) {
                            parts.push(wiring.hidden(shown));
                        }
                        continue;
                    }
                    Piece::Elem(x) => x,
                };
                let held = self.p.rd.own_row(template, x).component_type;
                let q = self.p.ar.push_ref(RefPlan::made(
                    0,
                    vec![
                        Step::Elem(k),
                        Step::Iter(IndexPlan::constant(nth as i64)),
                        Step::Elem(x),
                    ],
                    None,
                    RefDisplay::Spelled(format!("<{}>", held.tag()).into()),
                ));
                let shown = if held.container() && held.structure_kind().is_none() {
                    // Content (an `<m>`): its own text, where it has one.
                    match self.with_prop(q, "text") {
                        Ok(text) => Source::reference(text),
                        Err(_) => return Ok(None),
                    }
                } else if !matches!(held.text_kind(), Some(TextKind::Delimited(..)))
                    && (self.reference_entries(q).is_some()
                        || self.names_capped(q).is_some()
                        || self.entry_kind(&ListEntry::Ref(q)).is_some())
                {
                    show(self, wiring, q)
                } else {
                    return Ok(None);
                };
                let shown = wiring.hidden(shown);
                let Ok(hide) = self.with_prop(q, "hide") else {
                    return Ok(None);
                };
                let hide = wiring.hidden(Source::reference(hide));
                let gone = wiring.hidden(Source::computed(OpSpec::NanTo, vec![hide, zero]));
                parts.push(self.row_while(wiring, shown, gone));
            }
            if parts.is_empty() {
                parts.push(self.literal_port(wiring, ""));
            }
            let Some(item) = self.joined_parts(parts) else {
                return Ok(None);
            };
            let mut item = wiring.hidden(item);
            if written.is_none() {
                let nth = wiring.hidden(Source::constant(nth as f64));
                let past = wiring.hidden(Source::computed(OpSpec::Lt, vec![count, nth]));
                item = self.row_while(wiring, item, past);
            }
            items.push(item);
        }
        let commas = as_list.unwrap_or(true) && !self.children_show_block(template, children);
        Ok(Self::parts_joined_by(
            items,
            if commas { Sep::Items } else { Sep::Run },
        ))
    }

    /// The choice of the `<conditionalContent>` reference `p` names whole,
    /// by a path of names alone.
    fn conditional_named(&self, p: RefId) -> Option<ChoiceId> {
        let whole = &self.p.ar.refs[p.index()];
        let &Step::Elem(x) = whole.steps.last()? else {
            return None;
        };
        let at = self.p.rd.template_up(self.t, whole.hops);
        if whole.prop.is_some()
            || !whole.entries.is_empty()
            || !whole.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            || self.p.rd.static_target(&self.p.ar, self.t, p) != Some((at, x))
        {
            return None;
        }
        match self.p.rd.own_row(at, x).body {
            Body::Choice(cid) if self.p.rd.choice(cid).reactive => Some(cid),
            _ => None,
        }
    }

    /// The text of the `<conditionalContent>` reference `p` names whole, by
    /// a path of names alone, as [`Self::choice_shown`] writes it; None for
    /// anything else.
    pub(crate) fn conditional_shown(
        &mut self,
        p: RefId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Option<Source> {
        let cid = self.conditional_named(p)?;
        // Cases of one component each: the value of the one shown. Of words
        // alone: the empty text while no case is.
        if !self.p.rd.of_words_alone(cid)
            && let Some(q) = self.stand_in(p)
        {
            return Some(show(self, wiring, q));
        }
        let whole = self.p.ar.refs[p.index()].clone();
        self.choice_shown(&whole, cid, wiring, show, false)
            .ok()
            .flatten()
    }

    /// The reactive choice `whole` names (a `<conditionalContent>`) as it
    /// shows in text: the text of the case it shows, the empty text while none holds
    /// (CHOICES-1.3, #3837). Each case's text is its text pieces as
    /// written, its references' values as they show, and each `<text>`
    /// written in it with text alone, that text; a choose by the choice's
    /// `choice` picks among them. None for a load-time choice and for a
    /// case holding anything else (an element of other content, a
    /// reference to what the case itself holds).
    fn choice_shown(
        &mut self,
        whole: &RefPlan,
        cid: ChoiceId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
        drawn: bool,
    ) -> Result<Option<Source>> {
        let Some(&Step::Elem(k)) = whole.steps.last() else {
            return Ok(None);
        };
        let at = self.p.rd.template_up(self.t, whole.hops);
        let def = self.p.rd.choice(cid);
        if !def.reactive || def.branches.len() + 1 > crate::limits::MAX_VEC_IN - 1 {
            return Ok(None);
        }
        // One a case of it shows again has no text: the build reports the
        // reference.
        if self.p.showing.contains(&cid) {
            return Ok(None);
        }
        if !drawn && let Some(source) = self.text_each_case(whole, (at, k), cid, wiring, show) {
            return Ok(Some(source));
        }
        self.p.showing.push(cid);
        let shown = self.cases_shown(whole, (at, k), cid, wiring, show, drawn);
        self.p.showing.pop();
        // Of one component each with a value and no text (an input): the
        // value of the one shown, the empty text while none is (#5350).
        if !drawn && matches!(shown, Ok(None)) {
            let p = self.p.ar.push_ref(whole.clone());
            if let Some(q) = self.p.rd.shown_by_choice(&mut self.p.ar, self.t, p) {
                let value = show(self, wiring, q);
                let texts = vec![wiring.hidden(value); def.branches.len()];
                return Ok(Some(self.text_of_the_case(
                    whole,
                    (at, k),
                    texts,
                    None,
                    wiring,
                )));
            }
        }
        shown
    }

    /// [`Self::choice_shown`]'s text of choice `cid`, component `k` of
    /// template `at`, each of whose cases holds one text, not all of words
    /// alone: that text's value, the empty text while no case is shown.
    fn text_each_case(
        &mut self,
        whole: &RefPlan,
        (at, k): (TemplateId, ElemId),
        cid: ChoiceId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
    ) -> Option<Source> {
        use crate::components::TextKind;
        let (rd, d) = (&self.p.rd, self.p.rd.dast);
        if !rd.one_component_each_case(cid) {
            return None;
        }
        let def = rd.choice(cid);
        let mut words_alone = true;
        for &b in &def.branches {
            let el = rd.own_row(b, rd.one_elem(b)?);
            if !matches!(el.component_type.text_kind(), Some(TextKind::Text(_)))
                || el.node == NodeId::NONE
            {
                return None;
            }
            words_alone &= (d.children(el.node).iter()).all(|&n| d.kind(n) == NodeKind::Text);
        }
        if words_alone {
            return None;
        }
        let always_one = def.conditions.last().is_some_and(Option::is_none);
        let p = self.p.ar.push_ref(whole.clone());
        let q = self
            .p
            .rd
            .stand_in_plan_each_case(&mut self.p.ar, self.t, p)?;
        let shown = show(self, wiring, q);
        if always_one {
            return Some(shown);
        }
        let empty = self.p.ar.intern_literal(d, "");
        let empty = wiring.hidden(Source::constant_text(empty));
        let shown = wiring.hidden(shown);
        let ty = self.p.rd.own_row(at, k).component_type;
        let mut choice = whole.clone();
        choice.prop = RefProp::named(ty, "choice");
        let choice = self.p.ar.push_ref(choice);
        let pick = wiring.hidden(Source::op(
            OpSpec::Add,
            vec![Arg::Ref(choice, Sel::Whole), Arg::Const(1.0)],
        ));
        let mut args = vec![pick, empty];
        args.extend(self.p.rd.choice(cid).branches.iter().map(|_| shown));
        let n = crate::limits::byte(args.len() - 1);
        Some(Source::vector(crate::program::VecOp::Choose { n }, args))
    }

    /// [`Self::choice_shown`]'s text of choice `cid`, component `k` of
    /// template `at`, case by case.
    fn cases_shown(
        &mut self,
        whole: &RefPlan,
        (at, k): (TemplateId, ElemId),
        cid: ChoiceId,
        wiring: &mut ElemWiring,
        show: &dyn Fn(&mut Self, &mut ElemWiring, RefId) -> Source,
        drawn: bool,
    ) -> Result<Option<Source>> {
        use crate::components::TextKind;
        let def = self.p.rd.choice(cid);
        let d = self.p.rd.dast;
        let mut texts = Vec::with_capacity(def.branches.len());
        for &b in &def.branches {
            let mut parts = Vec::new();
            let mut may_be_missing = false;
            for ch in self.p.rd.template_children(b).to_vec() {
                let source = match ch {
                    Child::Text(s) => {
                        let id = self.p.ar.intern_literal(d, d.strings.get(s));
                        Source::Leaf(Leaf::GivenText(Some(id)))
                    }
                    // Planned where the case stands, read from here: one
                    // naming what the case itself holds is no text known
                    // here.
                    Child::Macro(id) => {
                        let Ok(p) = self.p.plan_ref_child(b, id) else {
                            return Ok(None);
                        };
                        let Some(p) = self.lifted(p, whole.hops) else {
                            return Ok(None);
                        };
                        may_be_missing |= self.may_be_missing(p);
                        if drawn {
                            match self.ref_unless_hidden(p, wiring, show) {
                                Some(source) => source,
                                None => continue,
                            }
                        } else {
                            show(self, wiring, p)
                        }
                    }
                    Child::Elem(j) => {
                        let el = self.p.rd.own_row(b, j);
                        // The text a case of words alone is (#5628).
                        if el.node == NodeId::NONE
                            && matches!(el.component_type.text_kind(), Some(TextKind::Text(_)))
                            && let [Child::Text(s)] = el.children[..]
                        {
                            let id = self.p.ar.intern_literal(d, d.strings.get(s));
                            parts.push(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))));
                            continue;
                        }
                        if !self.p.rd.is_words_alone(el) {
                            return Ok(None);
                        }
                        let text: String = d.children(el.node).iter().map(|&n| d.str(n)).collect();
                        let id = self.p.ar.intern_literal(d, &text);
                        Source::Leaf(Leaf::GivenText(Some(id)))
                    }
                };
                parts.push(wiring.hidden(source));
            }
            // A case of one text is that text, which a change reaches
            // (INTERACTION-1.1); one that may be missing is joined, to be
            // the empty text then.
            if let &[only] = &parts[..]
                && !may_be_missing
            {
                texts.push(only);
                continue;
            }
            let Some(joined) = self.joined_parts(parts) else {
                return Ok(None);
            };
            texts.push(wiring.hidden(joined));
        }
        Ok(Some(self.text_of_the_case(
            whole,
            (at, k),
            texts,
            None,
            wiring,
        )))
    }

    /// `value`, of what the conditional reference `p` reads shows whole, or
    /// while it shows no case what port `none` holds, with none the empty
    /// text (VALUES-1.7). `value` itself where `p` is read no such way.
    pub(crate) fn or_with_no_case(
        &mut self,
        p: RefId,
        value: Wire,
        none: Option<Port>,
        wiring: &mut ElemWiring,
    ) -> Wire {
        let Some((cid, k)) = self.case_read_whole(p) else {
            return value;
        };
        let mut whole = self.p.ar.refs[p.index()].clone();
        whole.steps.pop();
        whole.prop = None;
        // Of the conditional, in an iteration too (`$r[2].c`).
        let q = self.p.ar.push_ref(whole.clone());
        let Some((at, _)) = self.p.rd.target_in_iterations(&self.p.ar, self.t, q) else {
            return value;
        };
        let n = self.p.rd.choice(cid).branches.len();
        let values = vec![wiring.hidden(value.source); n];
        self.text_of_the_case(&whole, (at, k), values, none, wiring)
            .into()
    }

    /// The choice whose shown case reference `p` reads whole, and the
    /// element it is.
    fn case_read_whole(&self, p: RefId) -> Option<(ChoiceId, ElemId)> {
        let plan = &self.p.ar.refs[p.index()];
        let [.., Step::Elem(k), Step::Iface(cid, path)] = &plan.steps[..] else {
            return None;
        };
        let fits = self.p.rd.choice(*cid).branches.len() + 1 < crate::limits::MAX_VEC_IN;
        (path.is_empty() && plan.entries.is_empty() && fits).then_some((*cid, *k))
    }

    /// Whether the conditional reference `p` names whole at times shows no
    /// case, which an input bound to it has its own entry while
    /// (INTERACTION-1.1, #5970). None where it names none.
    pub(crate) fn case_may_be_none(&self, p: RefId) -> Option<bool> {
        // The default prop is what a name alone reads.
        let whole = (self.p.ar.refs[p.index()].prop)
            .is_none_or(|rp| rp.of.default_prop() == Some(&*rp.name()));
        let (cid, _) = self.case_read_whole(p).filter(|_| whole)?;
        Some(self.p.rd.choice(cid).may_show_none())
    }

    /// The conditional this list input is written bound to, where it is
    /// bound to the list of what that shows
    /// ([`Dast::bound_to_cases`](crate::dast::Dast::bound_to_cases)).
    pub(crate) fn bound_to_cases(&mut self) -> Option<RefId> {
        let m = self.p.rd.dast.bound_to_cases(self.node())?;
        let scope = self.elem().name_scope;
        let p = (self.p.rd.plan_ref_naming(&mut self.p.ar, self.t, scope, m)).ok()?;
        let p = self.p.shown_list(self.t, p);
        // What it shows whole, not the list made in each case of that.
        let mut plan = self.p.ar.refs[p.index()].clone();
        if let Some(Step::Iface(_, path)) = plan.steps.last_mut() {
            *path = Box::new([]);
        }
        Some(self.p.ar.push_ref(plan))
    }

    /// The one of `texts`, a text for each case of the choice `whole` names,
    /// component `k` of template `at`, of the case it shows; while it shows
    /// none, what port `none` holds, or with none the empty text.
    fn text_of_the_case(
        &mut self,
        whole: &RefPlan,
        (at, k): (TemplateId, ElemId),
        texts: Vec<Port>,
        none: Option<Port>,
        wiring: &mut ElemWiring,
    ) -> Source {
        let none = none.unwrap_or_else(|| {
            let empty = self.p.ar.intern_literal(self.p.rd.dast, "");
            // A constant: a change while it shows none lands nowhere.
            wiring.hidden(Source::constant_text(empty))
        });
        self.one_of_the_case(whole, (at, k), texts, none, wiring)
    }

    /// The one of `values`, as [`Self::text_of_the_case`]'s texts; what port
    /// `none` holds while it shows no case.
    fn one_of_the_case(
        &mut self,
        whole: &RefPlan,
        (at, k): (TemplateId, ElemId),
        values: Vec<Port>,
        none: Port,
        wiring: &mut ElemWiring,
    ) -> Source {
        // The case shown, 1-based, 0 for none: one more, to pick past
        // `none`.
        let ty = self.p.rd.own_row(at, k).component_type;
        let mut choice = whole.clone();
        choice.prop = RefProp::named(ty, "choice");
        let choice = self.p.ar.push_ref(choice);
        let pick = wiring.hidden(Source::op(
            OpSpec::Add,
            vec![Arg::Ref(choice, Sel::Whole), Arg::Const(1.0)],
        ));
        let n = values.len() + 1;
        let mut args = vec![pick, none];
        args.extend(values);
        Source::vector(
            crate::program::VecOp::Choose {
                n: crate::limits::byte(n),
            },
            args,
        )
    }

    /// Reference `p`, planned in a template one level down (a choice's
    /// case) from the one `up` levels above this, as read from here: one
    /// template level fewer and `up` more, its indices' references and
    /// iteration positions likewise. None when
    /// it or one of its indices names what that template itself holds.
    fn lifted(&mut self, p: RefId, up: u32) -> Option<RefId> {
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.hops = plan.hops.checked_sub(1)? + up;
        for step in &mut plan.steps {
            if let Step::Iter(index) | Step::Item(_, index) = step {
                self.lift_index(index, up)?;
            }
        }
        for entry in &mut plan.entries {
            self.lift_index(&mut entry.index, up)?;
        }
        Some(self.p.ar.push_ref(plan))
    }

    /// [`Self::lifted`], of an index's terms.
    fn lift_index(&mut self, index: &mut IndexPlan, up: u32) -> Option<()> {
        for term in &mut index.terms {
            match term {
                IndexTerm::Const(_) => {}
                IndexTerm::Iter(hops) => *hops = hops.checked_sub(1)? + up,
                IndexTerm::Holding(h) => h.hops = h.hops.checked_sub(1)? + up,
                IndexTerm::Cell(q, _) => *q = self.lifted(*q, up)?,
            }
        }
        Some(())
    }

    /// The element's children as they show in text (a `<p>`'s and an
    /// `<li>`'s `text`, #3837): a text piece as written, a reference's
    /// value as it shows, an element as it shows in text
    /// ([`elem_shown`](Self::elem_shown)), what is hidden by its own `hide`
    /// left out (INHERITANCE-1.12). None when only a build knows: an
    /// element that shows in no text a join makes (an input, a list of
    /// components).
    pub(crate) fn rendered_text(&mut self, wiring: &mut ElemWiring) -> Result<Option<Source>> {
        let t = self.t;
        let d = self.p.rd.dast;
        // Of the text made for a case or an option, what that holds.
        let children = match self.p.rd.holds_case_text(t, self.e) {
            true => self.p.rd.template_children(t).to_vec(),
            false => read_in_its_text(self, self.elem().children.clone()),
        };
        let show = |ctx: &mut Self, w: &mut ElemWiring, p: RefId| ctx.joined_ref(w, p);
        let mut parts = Vec::with_capacity(children.len());
        for ch in children {
            let source = match ch {
                Child::Text(s) => {
                    let id = self.p.ar.intern_literal(d, d.strings.get(s));
                    Source::Leaf(Leaf::GivenText(Some(id)))
                }
                Child::Macro(id) => {
                    let p = self.p.plan_ref_child(t, id)?;
                    match self.ref_unless_hidden(p, wiring, &show) {
                        Some(source) => source,
                        None => continue,
                    }
                }
                Child::Elem(k) => match self.elem_unless_hidden(k, wiring, &show, true)? {
                    Drawn::Nothing => continue,
                    Drawn::Text(source) => source,
                    Drawn::Unknown => return Ok(None),
                },
            };
            parts.push(wiring.hidden(source));
        }
        Ok(self.joined_parts(parts))
    }

    /// The text made for a case or an option of a choice, when the element
    /// is one ([`Settled::case_text_elems`](crate::compile::ir::Settled)):
    /// what that holds, as it shows ([`Self::rendered_text`]). Absent, with
    /// a warning at the choice where a reader may see it missing, for what
    /// only the build knows. None for any other element.
    pub(crate) fn case_text(&mut self, wiring: &mut ElemWiring) -> Result<Option<Wire>> {
        if !self.p.rd.holds_case_text(self.t, self.e) {
            return Ok(None);
        }
        if let Some(text) = self.rendered_text(wiring)? {
            return Ok(Some(Wire::from(text)));
        }
        // As the element it is read for says it, of its own content.
        let mut around = (self.t, self.e);
        let mut in_choice = false;
        while let Some(at) = self.p.rd.outlined_around(around) {
            in_choice |= self
                .p
                .rd
                .own_row(at.0, at.1)
                .component_type
                .plays(Role::Choice);
            around = at;
        }
        if in_choice || self.can_be_named() {
            self.warn(
                "cells-unsupported",
                "the text of what this shows is not known, so the text of what it is in is blank: it holds what only the document's build shows (an input, a list, or a hide that is a reference)",
            );
        }
        Ok(Some(Wire::absent()))
    }

    /// Choice `cid`, element `k` of this template, as the texts made in its
    /// cases or options have it: the one shown's, or its picks' with the
    /// commas between them that they show with (LISTS-1.1). None where none
    /// were made, and for a count of picks only the build knows.
    fn case_texts_shown(
        &mut self,
        k: ElemId,
        cid: ChoiceId,
        wiring: &mut ElemWiring,
    ) -> Option<Source> {
        use crate::program::texts::Sep;
        let id = self.p.rd.case_text_name(cid)?;
        let def = self.p.rd.choice(cid);
        let whole = RefPlan::made(
            0,
            vec![Step::Elem(k)],
            None,
            RefDisplay::Spelled("(a child)".into()),
        );
        let step = Step::Iface(cid, Box::new([id]));
        if def.reactive {
            let mut q = whole.clone();
            q.steps.push(step);
            let q = self.p.ar.push_ref(q);
            let n = def.branches.len();
            if n + 1 > crate::limits::MAX_VEC_IN - 1 {
                return None;
            }
            let shown = self.joined_ref(wiring, q);
            let texts = vec![wiring.hidden(shown); n];
            return Some(self.text_of_the_case(&whole, (self.t, k), texts, None, wiring));
        }
        let n = def.num_to_select?;
        let row = self.p.rd.own_row(self.t, k);
        let as_list = self.written_as_list(row.node)?.unwrap_or(true);
        let mut blocks = (def.branches.iter())
            .map(|&b| self.children_show_block(b, self.p.rd.template_children(b)));
        let block = blocks.next().unwrap_or(false);
        // Of options some of which show a block, only the build knows
        // which it picks.
        if n > 1 && as_list && blocks.any(|b| b != block) {
            return None;
        }
        let mut parts = Vec::new();
        for i in 1..=n {
            let mut q = whole.clone();
            let index = IndexPlan::constant(i64::from(i));
            q.steps.push(Step::Item(Collection::Picks, index));
            q.steps.push(step.clone());
            let q = self.p.ar.push_ref(q);
            let shown = self.joined_ref(wiring, q);
            parts.push(wiring.hidden(shown));
        }
        if n == 1 {
            return Some(Source::own(parts[0]));
        }
        let commas = as_list && !block;
        Self::parts_joined_by(parts, if commas { Sep::Items } else { Sep::Run })
    }

    /// Math notation's LaTeX, as the current core writes it (#4266): an
    /// `<m>`'s or an `<me>`'s children's, or, with `rows` (the row type
    /// and whether a row writing no `number` is numbered) and children of
    /// that type, an `<md>`'s rows', `\\\\` apart, each after its
    /// `\\tag{n}` when it is numbered and `\\notag ` when not; and
    /// whether it is rows. Of the children, a text piece is as written
    /// (the first's start and the last's end trimmed), a reference's value
    /// and an element's its LaTeX, a space between two side by side, and
    /// an input written there and left empty a blank to write on
    /// (`MATH_BLANK_LATEX`). In hidden ports of `wiring`. None when only a
    /// build knows: an element that has no LaTeX or text (a `<p>`), or rows
    /// a conditional or a collect gives.
    pub(crate) fn notation_latex(
        &mut self,
        wiring: &mut ElemWiring,
        rows: Option<(ComponentType, bool)>,
    ) -> Result<Option<(Source, bool)>> {
        let children = self.elem().children.clone();
        let mut places = Vec::new();
        let known = match rows {
            Some((row_type, _)) => self.row_places(&children, row_type, &mut places),
            None => true,
        };
        let Some((row_type, numbered_default)) = rows.filter(|_| !places.is_empty()) else {
            return Ok(match self.latex_parts(&children, wiring)? {
                Some(parts) => self.joined_parts(parts).map(|s| (s, false)),
                None => None,
            });
        };
        if !known {
            return Ok(None);
        }
        let mut texts = Vec::new();
        for place in places {
            let more = match place {
                RowPlace::Written(row) => self
                    .written_row_latex(wiring, row, row_type, numbered_default)?
                    .map(|text| vec![text]),
                RowPlace::Repeated(k) => {
                    self.repeated_rows_latex(wiring, k, row_type, numbered_default)
                }
            };
            match more {
                Some(more) => texts.extend(more),
                None => return Ok(None),
            }
        }
        if texts.len() > usize::from(u8::MAX) {
            return Ok(None);
        }
        let join = SymKind::JoinWith {
            n: byte(texts.len()),
            kinds: 0,
            sep: crate::program::texts::Sep::Rows,
        };
        Ok(Some((Source::computed(OpSpec::Sym(join), texts), true)))
    }

    /// Where the rows among `children` come from, in order, pushed onto
    /// `places`: those written there or in a `<group>`, and repeats. False
    /// where some come from what only a build knows (a conditional, a
    /// collect), or from what may be hidden as a whole.
    fn row_places(
        &self,
        children: &[Child],
        row_type: ComponentType,
        places: &mut Vec<RowPlace>,
    ) -> bool {
        let mut known = true;
        for ch in children {
            let &Child::Elem(k) = ch else { continue };
            let row = self.p.rd.own_row(self.t, k);
            let ty = row.component_type;
            if ty == row_type {
                places.push(RowPlace::Written(k));
                continue;
            }
            if ty.structure_kind().is_none() {
                continue;
            }
            match (&row.body, self.hide_known(self.t, k)) {
                (_, Some(true)) => {}
                (Body::Repeat { .. }, Some(false)) => places.push(RowPlace::Repeated(k)),
                (Body::Plain, Some(false)) if ty.plays(Role::Group) && row.extend.is_none() => {
                    known &= self.row_places(&row.children, row_type, places);
                }
                _ => known = false,
            }
        }
        known
    }

    /// Whether row `row` of template `t` is numbered: by the `number` it
    /// writes, or what it extends writes, else as its display numbers them.
    /// None where a value decides it as the document runs.
    fn row_numbered(&mut self, t: TemplateId, row: ElemId, default: bool) -> Option<bool> {
        let own = self.p.rd.own_row(t, row);
        if own.node != NodeId::NONE
            && let Some(a) = self.p.rd.dast.attr_peek(own.node, "number")
        {
            self.p.rd.attr_text(a)?;
            return Some(self.p.rd.attr_flag(own.node, "number"));
        }
        match own.extend.and_then(|p| self.p.number_written(t, p)) {
            Some(written) => written,
            None => Some(default),
        }
    }

    /// Whether reference `p` names a row of a display that is never
    /// numbered: by the literal `number` it or what it extends writes, else by the
    /// display it sits in.
    pub(crate) fn names_unnumbered_row(&mut self, p: RefId) -> bool {
        let Some((t, row)) = self.p.rd.read_target(&self.p.ar, self.t, p) else {
            return false;
        };
        let ty = self.p.rd.own_row(t, row).component_type;
        if ty.prop_index("countedTag").is_none() {
            return false;
        }
        let default = (self.p.enclosing_type(t, row)).is_some_and(|ty| ty.def().flags.numbers_rows);
        self.row_numbered(t, row, default) == Some(false)
    }

    /// The LaTeX a row begins with: its number's tag, read of the row `p`
    /// names, or that it has none; with `numbered` none, whichever its flag
    /// says as the document runs.
    fn row_tag(
        &mut self,
        wiring: &mut ElemWiring,
        p: RefId,
        numbered: Option<bool>,
        parts: &mut Vec<Port>,
    ) -> Option<()> {
        if numbered == Some(false) {
            parts.push(self.literal_port(wiring, "\\notag "));
            return Some(());
        }
        let tag = self.with_prop(p, "equationTag").ok()?;
        let tagged = [
            self.literal_port(wiring, "\\tag{"),
            wiring.hidden(Source::reference(tag)),
            self.literal_port(wiring, "}"),
        ];
        if numbered == Some(true) {
            parts.extend(tagged);
            return Some(());
        }
        let tagged = self.joined_parts(tagged.to_vec())?;
        let tagged = wiring.hidden(tagged);
        let flag = self.with_prop(p, "numbered").ok()?;
        let flag = wiring.hidden(Source::reference(flag));
        let untagged = self.literal_port(wiring, "\\notag ");
        parts.push(wiring.hidden(Source::vector(
            crate::program::VecOp::Follow,
            vec![flag, untagged, tagged],
        )));
        Some(())
    }

    /// `text` while `gone` is 0, else the empty text, which a join of rows
    /// leaves out.
    fn row_while(&mut self, wiring: &mut ElemWiring, text: Port, gone: Port) -> Port {
        let one = wiring.hidden(Source::constant(1.0));
        let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, gone]));
        let empty = self.literal_port(wiring, "");
        wiring.hidden(Source::vector(
            crate::program::VecOp::Choose { n: 2 },
            vec![pick, text, empty],
        ))
    }

    /// The LaTeX of row `row`, written in the display; the empty text while
    /// it is hidden, as its display leaves it out.
    fn written_row_latex(
        &mut self,
        wiring: &mut ElemWiring,
        row: ElemId,
        row_type: ComponentType,
        default: bool,
    ) -> Result<Option<Port>> {
        let t = self.t;
        let numbered = self.row_numbered(t, row, default);
        let p = self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(row)],
            None,
            RefDisplay::Spelled(format!("<{}>", row_type.tag()).into()),
        ));
        let mut parts = Vec::new();
        if self.row_tag(wiring, p, numbered, &mut parts).is_none() {
            return Ok(None);
        }
        let children = self.p.rd.own_row(t, row).children.clone();
        match self.latex_parts(&children, wiring)? {
            Some(more) => parts.extend(more),
            None => return Ok(None),
        }
        let Some(text) = self.joined_parts(parts) else {
            return Ok(None);
        };
        let text = wiring.hidden(text);
        Ok(match self.hide_known(t, row) {
            Some(false) => Some(text),
            Some(true) => Some(self.literal_port(wiring, "")),
            None => self.with_prop(p, "hide").ok().map(|hide| {
                let hide = wiring.hidden(Source::reference(hide));
                let gone = wiring.hidden(Source::computed(OpSpec::Truthy, vec![hide]));
                self.row_while(wiring, text, gone)
            }),
        })
    }

    /// The LaTeX of each row the repeat `k` makes, in order; the empty text
    /// past its count, or while the row is hidden. None for a repeat of
    /// anything but rows.
    fn repeated_rows_latex(
        &mut self,
        wiring: &mut ElemWiring,
        k: ElemId,
        row_type: ComponentType,
        default: bool,
    ) -> Option<Vec<Port>> {
        let (t, d) = (self.t, self.p.rd.dast);
        let made = self.p.rd.own_row(t, k);
        let ty = made.component_type;
        let Body::Repeat { template } = made.body else {
            return None;
        };
        let mut rows = Vec::new();
        for ch in self.p.rd.template_children(template).to_vec() {
            match ch {
                Child::Elem(x) if self.p.rd.own_row(template, x).component_type == row_type => {
                    rows.push((x, self.row_numbered(template, x, default)));
                }
                Child::Text(s) if d.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        if rows.is_empty() {
            return None;
        }
        let most = crate::components::operators::sort::MAX_READ_ITEMS / rows.len();
        let p = self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            None,
            RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
        ));
        let written = self.written_items(p).filter(|&n| n <= most);
        let read = written.unwrap_or_else(|| self.live_cap().min(most));
        let count = self.items_count(p)?;
        let count = wiring.hidden(Source::reference(count));
        if written.is_none() {
            wiring.caps(count, read, most);
        }
        let zero = wiring.hidden(Source::constant(0.0));
        let mut texts = Vec::with_capacity(read * rows.len());
        for nth in 1..=read {
            let at = wiring.hidden(Source::constant(nth as f64));
            let past = wiring.hidden(Source::computed(OpSpec::Lt, vec![count, at]));
            for &(x, numbered) in &rows {
                let row = self.p.ar.push_ref(RefPlan::made(
                    0,
                    vec![
                        Step::Elem(k),
                        Step::Iter(IndexPlan::constant(nth as i64)),
                        Step::Elem(x),
                    ],
                    None,
                    RefDisplay::Spelled(format!("<{}>", row_type.tag()).into()),
                ));
                let mut parts = Vec::new();
                self.row_tag(wiring, row, numbered, &mut parts)?;
                let latex = self.with_prop(row, "latex").ok()?;
                parts.push(wiring.hidden(Source::reference(latex)));
                let text = self.joined_parts(parts)?;
                let text = wiring.hidden(text);
                let hide = self.with_prop(row, "hide").ok()?;
                let hide = wiring.hidden(Source::reference(hide));
                let hide = wiring.hidden(Source::computed(OpSpec::NanTo, vec![hide, zero]));
                let gone = wiring.hidden(Source::computed(OpSpec::Max, vec![past, hide]));
                texts.push(self.row_while(wiring, text, gone));
            }
        }
        Some(texts)
    }

    /// The pieces of math notation's LaTeX that `children` are
    /// ([`notation_latex`](Self::notation_latex)), in hidden ports of
    /// `wiring`; None when an element among them has no LaTeX or text.
    fn latex_parts(
        &mut self,
        children: &[Child],
        wiring: &mut ElemWiring,
    ) -> Result<Option<Vec<Port>>> {
        let d = self.p.rd.dast;
        let last = children.len().saturating_sub(1);
        let mut parts = Vec::with_capacity(children.len());
        let mut after_value = false;
        for (i, ch) in children.iter().enumerate() {
            let source = match *ch {
                Child::Text(s) => {
                    let mut text = d.strings.get(s);
                    if i == 0 {
                        text = text.trim_start();
                    }
                    if i == last {
                        text = text.trim_end();
                    }
                    after_value = false;
                    if !text.is_empty() {
                        parts.push(self.literal_port(wiring, text));
                    }
                    continue;
                }
                Child::Macro(id) => {
                    let p = self.p.plan_ref_child(self.t, id)?;
                    self.ref_latex(wiring, p)
                }
                Child::Elem(k) => {
                    // A display's row takes no part while it is hidden.
                    let row = self.p.rd.own_row(self.t, k).component_type;
                    let hide = match row.prop_index("countedTag") {
                        Some(_) => self.hide_known(self.t, k),
                        None => Some(false),
                    };
                    if hide == Some(true) || self.is_block_of_choices(k) {
                        continue;
                    }
                    let Some(source) = self.elem_latex(k, wiring) else {
                        return Ok(None);
                    };
                    if hide == Some(false) {
                        source
                    } else {
                        let p = self.p.ar.push_ref(RefPlan::made(
                            0,
                            vec![Step::Elem(k)],
                            RefProp::named(row, "hide"),
                            RefDisplay::Spelled(format!("<{}>", row.tag()).into()),
                        ));
                        let text = wiring.hidden(source);
                        let hide = wiring.hidden(Source::reference(p));
                        let gone = wiring.hidden(Source::computed(OpSpec::Truthy, vec![hide]));
                        Source::Flow(Flow::Alias(Arg::Own(self.row_while(wiring, text, gone))))
                    }
                }
            };
            if after_value {
                parts.push(self.literal_port(wiring, " "));
            }
            parts.push(wiring.hidden(source));
            after_value = true;
        }
        Ok(Some(parts))
    }

    /// Whether element `k` is a choice input written as no drop-down list,
    /// which math notation has no room for (m.inputs).
    fn is_block_of_choices(&self, k: ElemId) -> bool {
        let row = self.p.rd.own_row(self.t, k);
        row.component_type.tag() == "choiceInput"
            && row.extend.is_none()
            && !matches!(self.written_flag(k, "inline"), None | Some(Some(true)))
    }

    /// The LaTeX of what reference `p` names, in math notation: its
    /// `latex` when it names an element that has one, a math value's
    /// LaTeX, else its text.
    fn ref_latex(&mut self, wiring: &mut ElemWiring, p: RefId) -> Source {
        if let Some(q) = self.ref_prop(p, "latex") {
            return Source::reference(q);
        }
        if self.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Math)
            && let Some(id) = self.entry_math(&ListEntry::Ref(p))
        {
            let math = wiring.hidden(Source::sym_expr(id, Post::None));
            return math_latex(math);
        }
        self.joined_ref(wiring, p)
    }

    /// The LaTeX of element `k` written in math notation: its `latex`, or
    /// its text; an input left empty a blank to write on. None for one
    /// with neither.
    fn elem_latex(&mut self, k: ElemId, wiring: &mut ElemWiring) -> Option<Source> {
        let ty = self.p.rd.own_row(self.t, k).component_type;
        let spelled = || RefDisplay::Spelled(format!("<{}>", ty.tag()).into());
        let source = if let Some(prop) = RefProp::named(ty, "latex") {
            let p =
                self.p
                    .ar
                    .push_ref(RefPlan::made(0, vec![Step::Elem(k)], Some(prop), spelled()));
            Source::reference(p)
        } else if ty.def().default_prop.is_some() {
            let p = self
                .p
                .ar
                .push_ref(RefPlan::made(0, vec![Step::Elem(k)], None, spelled()));
            let source = self.joined_ref(wiring, p);
            // A boolean input holds true or false, never nothing (#4030).
            if self.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Boolean) {
                return Some(source);
            }
            source
        } else {
            // A conditional: the LaTeX of the case shown.
            let p = self
                .p
                .ar
                .push_ref(RefPlan::made(0, vec![Step::Elem(k)], None, spelled()));
            return self.conditional_shown(p, wiring, &|ctx, wiring, p| ctx.ref_latex(wiring, p));
        };
        if ty.is_input() {
            let latex = wiring.hidden(source);
            let blank = self.literal_port(wiring, crate::sym::MATH_BLANK_LATEX);
            return Some(Source::computed(
                OpSpec::Sym(SymKind::TextOnBlank),
                vec![latex, blank],
            ));
        }
        Some(source)
    }

    /// `text`, a literal, in a hidden port of `wiring`.
    fn literal_port(&mut self, wiring: &mut ElemWiring, text: &str) -> Port {
        let d = self.p.rd.dast;
        let id = self.p.ar.intern_literal(d, text);
        wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))))
    }

    /// Whether element `k` of the template is hidden by the `hide` it
    /// writes, a literal (`hide`, `hide="true"`): false when it writes
    /// none; None when it is a reference, which only a build reads.
    fn written_hide(&self, k: ElemId) -> Option<bool> {
        self.written_flag(k, "hide").map(|on| on.unwrap_or(false))
    }

    /// Whether a row of a display, or what gives it rows, is hidden, as
    /// [`Self::written_hide`] tells it, one a copy or an extend of the
    /// display makes by its original. None where a value decides it, or
    /// where an extend written there may take it from what it extends.
    fn hide_known(&self, t: TemplateId, k: ElemId) -> Option<bool> {
        let rd = &self.p.rd;
        let row = rd.own_row(t, k);
        let node = row.attr_node(rd.dast, "hide");
        if node != NodeId::NONE
            && let Some(a) = rd.dast.attr_peek(node, "hide")
        {
            return match rd.attr_text(a)?.trim() {
                "" => Some(true),
                text if text.eq_ignore_ascii_case("true") => Some(true),
                text if text.eq_ignore_ascii_case("false") => Some(false),
                _ => None,
            };
        }
        let Some(p) = row.extend else {
            return Some(false);
        };
        let (rt, r) = rd.read_target(&self.p.ar, t, p)?;
        self.hide_known(rt, r).filter(|&on| row.cloned || !on)
    }

    /// Whether every one of the element's children `of` is hidden at once by
    /// its own `hide`, as far as the DoenetML shows: one an extend or a copy
    /// makes by its original's where it writes none.
    pub(crate) fn hidden_together(&self, of: &[Inner]) -> Together {
        let conditions = of.iter().map(|&k| self.hide_written(k));
        match conditions.collect::<Option<Vec<_>>>() {
            Some(conditions) => hold_together(&self.p.rd, &conditions),
            None => Together::Unknown,
        }
    }

    /// The `hide` of the element's child `child`, its own or its original's,
    /// with where it is written; none where it has none, or that isn't told.
    fn hide_written(&self, child: Inner) -> Option<super::may_hold::Written<'a>> {
        let rd = &self.p.rd;
        let d = rd.dast;
        let (mut t, mut k) = (self.t, child.0);
        for _ in 0..32 {
            let row = match k == child.0 && t == self.t {
                true => rd.owned_row(t, self.e, k),
                false => rd.referent_row(t, k),
            };
            let node = row.attr_node(d, "hide");
            if node != NodeId::NONE
                && let Some(a) = d.attr_peek(node, "hide")
            {
                return Some((t, row.name_scope, d.attr_children(a)));
            }
            (t, k) = rd.read_target(&self.p.ar, t, row.extend?)?;
        }
        None
    }

    /// The flag `name` element `k` of the template writes, a literal
    /// (`hide`, `hide="true"`, `hide="false"`): `Some(None)` when it
    /// writes none; None when it is a reference, which only a build reads.
    fn written_flag(&self, k: ElemId, name: &str) -> Option<Option<bool>> {
        let rd = &self.p.rd;
        let node = rd.own_row(self.t, k).attr_node(rd.dast, name);
        if node == NodeId::NONE {
            return Some(None);
        }
        let Some(a) = rd.dast.attr_peek(node, name) else {
            return Some(None);
        };
        let text = rd.attr_text(a)?;
        let text = text.trim();
        if text.is_empty() || text.eq_ignore_ascii_case("true") {
            Some(Some(true))
        } else if text.eq_ignore_ascii_case("false") {
            Some(Some(false))
        } else {
            None
        }
    }

    /// The element's record: every attribute its type declares and its
    /// children as the type reads them, parsed, the element's own or its
    /// referent's.
    pub(crate) fn record(&self) -> &record::Record {
        &self.record
    }

    // The element.

    /// The element's node, for a diagnostic: no planner reads it.
    fn node(&self) -> NodeId {
        self.elem().node
    }

    /// Where a diagnostic about the element goes, beside those about what
    /// it holds ([`Self::piece_written`]); none for one written nowhere.
    pub(crate) fn place_written(&self) -> Option<NodeId> {
        Some(self.node()).filter(|&n| n != NodeId::NONE)
    }

    /// What each child of the element child `p`, a chart's `<series>`,
    /// gives as a value, as the DoenetML shows it: a piece of text, a
    /// `<number>` or a `<math>` of text alone, or a reference to one or to
    /// a slider. None where `p` is written nowhere, or is made from
    /// another (#5581).
    pub(crate) fn values_written_in(
        &self,
        p: RefId,
    ) -> Option<Vec<crate::components::values::chart_diagnostics::ChartValue>> {
        use crate::components::values::chart_diagnostics::{ChartValue, Given};
        use crate::dast::NodeKind;
        let rd = &self.p.rd;
        let d = rd.dast;
        let (t, e) = rd.read_target(&self.p.ar, self.t, p)?;
        let row = rd.referent_row(t, e);
        let node = row.node;
        if node == NodeId::NONE || d.copy_kind(node).is_some() {
            return None;
        }
        // The text of a number or a math that is its text alone.
        let plain = |n: NodeId| {
            let changed = [
                "hide",
                "extend",
                "copy",
                "copyWithState",
                "format",
                "splitSymbols",
                "functionSymbols",
                "parseScientificNotation",
            ];
            (matches!(d.str(n), "number" | "integer" | "math")
                && changed.iter().all(|a| d.attr_peek(n, a).is_none()))
            .then(|| {
                (d.children(n).iter())
                    .map(|&c| (d.kind(c) == NodeKind::Text).then(|| d.str(c)))
                    .collect::<Option<String>>()
            })
            .flatten()
            .map(|text| Given::Text(text.trim().to_string()))
        };
        let mut out = Vec::new();
        for &c in d.children(node) {
            let given = match d.kind(c) {
                NodeKind::Text => {
                    out.extend(
                        crate::components::values::list::split_pieces(d.str(c))
                            .into_iter()
                            .map(|text| ChartValue {
                                node: None,
                                given: Given::Text(text),
                            }),
                    );
                    continue;
                }
                NodeKind::Element if d.str(c) == "label" => continue,
                NodeKind::Other => continue,
                NodeKind::Element => plain(c),
                NodeKind::Macro => {
                    self.p
                        .plain_reference(t, row.name_scope, c)
                        .and_then(|(ty, n)| {
                            let written = |name: &str| {
                                d.attr_peek(n, name)
                                    .map(|a| rd.attr_text(a).unwrap_or_else(|| "$".into()))
                            };
                            crate::components::inputs::slider::values_taken(ty, written)
                                .map(Given::Reader)
                                .or_else(|| plain(n))
                        })
                }
            };
            out.push(ChartValue {
                node: Some(c),
                given: given.unwrap_or(Given::Unknown),
            });
        }
        Some(out)
    }

    /// The function macro written with no parentheses (`$$s`) that the
    /// element, an `<evaluate>`, stands for, as written; None for any
    /// other (#5118).
    pub(crate) fn bare_call_written(&self) -> Option<String> {
        let d = self.p.rd.dast;
        let n = self.node();
        d.is_bare_call(n).then(|| d.bare_call_written(n))
    }

    /// The function macro (`$$f(2)`) the element, an `<evaluate>`, stands
    /// for, as `Dast::call_written` gives it; None for one written as a tag.
    pub(crate) fn written_as_call(&self) -> Option<[String; 2]> {
        let n = self.node();
        (n != NodeId::NONE).then(|| self.p.rd.dast.call_written(n))?
    }

    /// Reference `p` to an element child that is notation a math reads as
    /// math (an `<m>`, #3163), as one to its `math`; None for any other.
    pub(crate) fn notation_math(&mut self, p: RefId) -> Option<RefId> {
        let plan = &self.p.ar.refs[p.index()];
        let [Step::Elem(x)] = plan.steps[..] else {
            return None;
        };
        if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let ty = self.p.rd.own_row(self.t, x).component_type;
        if ty.def().default_prop.is_some_and(|d| d != "math") || ty.def().encloses.is_none() {
            return None;
        }
        let math = RefProp::named(ty, "math")?;
        let mut plan = plan.clone();
        plan.prop = Some(math);
        Some(self.p.ar.push_ref(plan))
    }

    /// Whether a reference to the element alone (`$m`, or an extend of
    /// it), or to the list of components it is an item of, is written
    /// anywhere: one with its name as its whole path. Over the document,
    /// not resolved, so it may plan what no one reads.
    pub(crate) fn named_by_bare_reference(&self) -> bool {
        let list = self
            .p
            .rd
            .enclosing_row(self.t, self.e)
            .map(|(_, _, row)| row)
            .filter(|row| row.component_type.plays(Role::ItemList));
        let names = [Some(self.elem().name), list.map(|row| row.name)];
        let named = |name: StrId| name != StrId::NONE && names.contains(&Some(name));
        let d = self.p.rd.dast;
        names.iter().flatten().any(|&name| name != StrId::NONE)
            && (0..d.len() as u32).map(NodeId::new).any(|n| {
                d.kind(n) == NodeKind::Macro && matches!(d.macro_path(n), [part] if named(*part))
            })
    }

    /// Whether the element is written where its parent reads a value (ADR
    /// 0113): a `<math>` reading an `<m>` written in it, say.
    pub(crate) fn written_as_value(&self) -> bool {
        self.elem().is_value()
    }

    /// The runs of a choice input's `<choice>` children written in a
    /// `<shuffle>` or a `<sort>` (#3694): where each starts and ends among
    /// the choices, and each choice's literal text (None for one with
    /// more than text). The outline makes their choices the input's own.
    pub(crate) fn choice_runs(&self) -> Vec<ChoiceRun> {
        let d = self.p.rd.dast;
        let literal = |c: NodeId| -> Option<String> {
            d.children(c)
                .iter()
                .map(|&k| (d.kind(k) == NodeKind::Text).then(|| d.str(k)))
                .collect::<Option<String>>()
                .map(|s| s.trim().to_string())
        };
        let is_choice = |k: NodeId| d.kind(k) == NodeKind::Element && d.str(k) == "choice";
        let mut runs = Vec::new();
        let mut at = 0;
        // Of a copy, its source's come first (#4426); an input an answer
        // makes has no node of its own.
        let nodes = self.p.choice_input_nodes(self.t, self.e);
        for &k in nodes.iter().flat_map(|&n| d.children(n)) {
            if d.kind(k) != NodeKind::Element {
                continue;
            }
            match d.str(k) {
                "choice" => at += 1,
                tag @ ("shuffle" | "sort") => {
                    let texts: Vec<Option<String>> = d
                        .children(k)
                        .iter()
                        .filter(|&&c| is_choice(c))
                        .map(|&c| literal(c))
                        .collect();
                    let start = at;
                    at += texts.len();
                    runs.push(ChoiceRun {
                        shuffle: tag == "shuffle",
                        start,
                        end: at,
                        texts,
                    });
                }
                // Those of its cases come between (#4447).
                "conditionalContent" => {
                    at += (d.choice_cases(k).iter().flatten())
                        .map(|c| c.choices.len())
                        .sum::<usize>();
                }
                _ => {}
            }
        }
        runs
    }

    /// The error of a choice input with a `<module>` or a `<group>` still among its choices,
    /// alone or in a `<shuffle>` or a `<sort>`. A group that is only what it
    /// holds, the load has written in its place.
    pub(crate) fn grouped_choices(&self) -> Option<Error> {
        let d = self.p.rd.dast;
        let is =
            |k: NodeId, tags: &[&str]| d.kind(k) == NodeKind::Element && tags.contains(&d.str(k));
        let nodes = self.p.choice_input_nodes(self.t, self.e);
        nodes
            .iter()
            .flat_map(|&n| d.children(n))
            .any(|&k| {
                is(k, &["group", "module"])
                    || is(k, &["shuffle", "sort"])
                        && d.children(k).iter().any(|&c| is(c, &["group", "module"]))
            })
            .then(|| {
                Error::Unsupported(
                    "a <module> among the choices of a <choiceInput>, or a <group> in a <shuffle> or a <sort> of them, or with attributes or a name that is read"
                        .into(),
                )
            })
    }

    /// Each `<conditionalContent>` among a choice input's `<choice>`s
    /// (#4447): where its choices start among them, from 0, and its cases.
    /// The outline makes their choices the input's own. An error for one
    /// that holds more than choices with no name.
    pub(crate) fn choice_conditionals(&self) -> Result<Vec<(usize, Vec<ChoiceCase>)>> {
        let (d, node) = (self.p.rd.dast, self.elem().written());
        let mut out = Vec::new();
        if node == NodeId::NONE {
            return Ok(out);
        }
        // Of a copy, its source's come first (#4426), their conditions read
        // as written there: in this template.
        let nodes = self.p.choice_input_nodes(self.t, self.e);
        if self.elem().copy != crate::dast::CopyKind::Extend
            && (self.p.choice_input_chain(self.t, self.e).iter()).any(|&(t, _)| t != self.t)
            && (nodes.iter().flat_map(|&n| d.children(n)))
                .any(|&k| d.kind(k) == NodeKind::Element && d.str(k) == "conditionalContent")
        {
            return Err(Error::Unsupported(
                "a copy, from a repeat or a choice, of a <choiceInput> with a <conditionalContent> among its choices".into(),
            ));
        }
        let mut at = 0;
        for &k in nodes.iter().flat_map(|&n| d.children(n)) {
            if d.kind(k) != NodeKind::Element {
                continue;
            }
            match d.str(k) {
                "choice" => at += 1,
                "conditionalContent" => {
                    let cases = d.choice_cases(k).ok_or_else(|| {
                        Error::Unsupported(
                            "a <conditionalContent> among the choices of a <choiceInput> that holds more than <choice>s without a name"
                                .into(),
                        )
                    })?;
                    let start = at;
                    at += cases.iter().map(|c| c.choices.len()).sum::<usize>();
                    out.push((start, cases));
                }
                "shuffle" | "sort" => {
                    at += (d.children(k).iter())
                        .filter(|&&c| d.kind(c) == NodeKind::Element && d.str(c) == "choice")
                        .count();
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// Whether some of the choices this `<choice>` is among come and go, a
    /// `<conditionalContent>` its input holds (#4447).
    pub(crate) fn among_live_choices(&self) -> bool {
        let Some((at, ae, _)) = self.p.rd.enclosing_row(self.t, self.e) else {
            return false;
        };
        let d = self.p.rd.dast;
        (self.p.choice_input_nodes(at, ae).iter())
            .flat_map(|&n| d.children(n))
            .any(|&k| d.choice_cases(k).is_some())
    }

    /// The error of an element whose written content is an input and
    /// nothing else (REFERENCES-1.11), marked at that input.
    pub(crate) fn input_as_content(&self) -> Option<Error> {
        let (d, node) = (self.p.rd.dast, self.node());
        if node == NodeId::NONE {
            return None;
        }
        let content: Vec<NodeId> = d
            .children(node)
            .iter()
            .copied()
            .filter(|&n| !self.p.rd.is_not_content(n) && !self.p.rd.is_blank(n))
            .collect();
        self.p.rd.only_an_input(&content)
    }

    /// An error about the element that boxes nothing: it is made all the
    /// same (DIAGNOSTICS-2.5, DIAGNOSTICS-2.8).
    pub(crate) fn error_not_boxing(&mut self, error: &Error) {
        let node = self.node();
        if node != NodeId::NONE {
            self.p.ar.error_at(node, error);
        }
    }

    /// An error about member `member` of the element (a point's
    /// constraint) alone, at it, boxing nothing: the element is made
    /// without it (DIAGNOSTICS-2.5).
    pub(crate) fn error_at_member(&mut self, member: &record::Member, error: &Error) {
        if member.node != NodeId::NONE {
            self.p.ar.error_at(member.node, error);
        }
    }

    /// [`Self::warn_with`] with values that are lists (`attributes`:
    /// `x` and `y`), sent as lists so a caller joins them in its own
    /// language (CORE-REQUESTS row 94), about member `member` of the
    /// element when one is given.
    pub(crate) fn warn_listing(
        &mut self,
        member: Option<&record::Member>,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
        lists: Vec<(&'static str, Vec<String>)>,
    ) -> Warned {
        let node = match member {
            Some(m) if m.node != NodeId::NONE => m.node,
            _ => self.node(),
        };
        let mut all = crate::diagnostics::texts(args.to_vec());
        all.extend(
            lists
                .into_iter()
                .map(|(k, v)| (k, crate::diagnostics::Arg::List(v))),
        );
        self.p.ar.warn_with_args(node, code, message, all)
    }

    /// [`Self::warn_listing`] as an error at the element, which is built
    /// with no value where the cause is (DIAGNOSTICS-2.8, #5234).
    pub(crate) fn error_listing(
        &mut self,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
        lists: Vec<(&'static str, Vec<String>)>,
    ) {
        let node = self.node();
        if node == NodeId::NONE {
            return;
        }
        let mut d = Diagnostic::warning(code, Some(node), message.into());
        d.kind = crate::diagnostics::Kind::Error;
        d.args = crate::diagnostics::texts(args.to_vec());
        d.args.extend(
            lists
                .into_iter()
                .map(|(k, v)| (k, crate::diagnostics::Arg::List(v))),
        );
        self.p.ar.report(d);
    }

    /// [`Self::warn_listing`] of the element as an info: what a reader's
    /// entry decides (DIAGNOSTICS-2.9).
    pub(crate) fn info_listing(
        &mut self,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
        lists: Vec<(&'static str, Vec<String>)>,
    ) {
        let node = self.node();
        if node == NodeId::NONE {
            return;
        }
        let mut d = Diagnostic::info(code, Some(node), message.into());
        d.args = crate::diagnostics::texts(args.to_vec());
        d.args.extend(
            lists
                .into_iter()
                .map(|(k, v)| (k, crate::diagnostics::Arg::List(v))),
        );
        self.p.ar.report(d);
    }

    /// That the element's content isn't used, its attributes giving all it
    /// would: a warning, or an info where the content reads an input, which
    /// decides how much it would give (VALUES-2.6, DIAGNOSTICS-2.2, #4608).
    pub(crate) fn report_unused_content(
        &mut self,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
        lists: Vec<(&'static str, Vec<String>)>,
    ) {
        let node = self.node();
        // Content that is one reference to a `<math>` is a value, which
        // decides its size (VALUES-2.6); one written in it is a constant.
        let nodes = self.content_nodes_of(None);
        let d = self.p.rd.dast;
        let one_ref = matches!(
            nodes
                .iter()
                .filter(|&&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
                .map(|&n| d.kind(n))
                .collect::<Vec<_>>()[..],
            [NodeKind::Macro]
        );
        let math = one_ref
            && match self.math_tokens(&nodes).ok().map(|toks| toks.0) {
                Some(toks) => match toks[..] {
                    [crate::compile::ir::expr::Token::Cell(p)] => {
                        self.ref_kind(p) == Some(ValueKind::Math)
                    }
                    _ => false,
                },
                None => false,
            };
        let rd = &self.p.rd;
        let scope = rd.own_row(self.t, self.e).name_scope;
        if node == NodeId::NONE
            || !math && !rd.reads_an_input(self.t, scope, rd.dast.children(node))
        {
            self.warn_listing(None, code, message, args, lists);
            return;
        }
        let mut d = Diagnostic::info(code, Some(node), message.into());
        d.args = crate::diagnostics::texts(args.to_vec());
        let lists = lists.into_iter();
        (d.args).extend(lists.map(|(k, v)| (k, crate::diagnostics::Arg::List(v))));
        self.p.ar.report(d);
    }

    /// Parameters written as literals that describe no distribution: an
    /// error with the current core's `code` at attribute `attr` when the
    /// element writes it, at the tag otherwise, boxing nothing: what it
    /// draws is blanks (DIAGNOSTICS-2.1, 2.2; #3938).
    pub(crate) fn unusable_parameters(
        &mut self,
        code: &'static str,
        attr: Option<&str>,
        message: &str,
        args: &[(&'static str, String)],
    ) -> Warned {
        let attr = attr
            .filter(|a| self.written_attr_nodes(a).is_some())
            .map(str::to_string);
        self.error_not_boxing(&Error::UnusableParameters {
            code,
            attr,
            message: message.into(),
            args: args.to_vec(),
        });
        let node = self.node();
        if node != NodeId::NONE {
            self.p.ar.draws_nothing.insert(node);
        }
        Warned::raised()
    }

    /// The element's component type.
    pub(crate) fn component_type(&self) -> ComponentType {
        self.elem().component_type
    }

    /// Whether the element is a module's attribute, or a clone of one
    /// (ADR 0117): content a copy of the module may give anew.
    pub(crate) fn is_module_attr(&self) -> bool {
        self.p.rd.declares_module_attr(&self.p.ar, self.t, self.e)
    }

    /// The prop at `port` (`graph::Props::PORTS`) of the graph the
    /// element sits in directly, if it sits in one.
    pub(crate) fn enclosing_graph_prop(&self, port: Port) -> Option<Source> {
        let graph = self.p.rd.in_graph(self.t, self.e)?;
        Some(Source::alias(Arg::Elem(graph, port)))
    }

    /// Whether the element's parent sits in a graph directly: for a
    /// constraint named in its point (`named_in_owner`), whether its point
    /// is in one.
    pub(crate) fn parent_in_graph(&self) -> bool {
        self.p
            .rd
            .enclosing_row(self.t, self.e)
            .is_some_and(|(at, ae, _)| self.p.rd.in_graph(at, ae).is_some())
    }

    /// Prop `name` of constraint `c` of the element, where a reference names
    /// it (`named_in_owner`), so that it is built.
    pub(crate) fn member_prop(
        &self,
        c: &crate::compile::api::Member,
        name: &str,
    ) -> Option<Source> {
        let kids = self.p.rd.elem_children(self.t, self.e);
        let x = kids.into_iter().find(|&x| {
            let row = self.p.rd.owned_row(self.t, self.e, x);
            row.node == c.node && row.component_type.named_in_owner()
        })?;
        let port = c.component_type.prop_index(name)?;
        Some(Source::alias(Arg::Elem(x, Port::table(port))))
    }

    // Planning.

    /// Math text in the record as a scalar: a literal, a reference or
    /// math (an angle's measure), a reference to a text left as it is.
    pub(crate) fn scalar_of(&mut self, nodes: &[NodeId]) -> Result<Source> {
        let scope = self.scope_for(nodes);
        self.p
            .rd
            .plan_scalar_as_held(&mut self.p.ar, self.t, scope, nodes)
    }

    /// `source`, a reference to a text the number the text writes.
    pub(crate) fn number_of_text(&mut self, source: Source) -> Source {
        self.p.rd.number_of_text_ref(&mut self.p.ar, self.t, source)
    }

    /// Math text that is a pair, `(a, b)`, as its two coordinates.
    pub(crate) fn tuple(&mut self, nodes: &[NodeId]) -> Result<[Source; 2]> {
        let scope = self.scope_for(nodes);
        self.p.rd.plan_tuple(&mut self.p.ar, self.t, scope, nodes)
    }

    /// Math text that is a point's coordinates: a pair as [`Self::tuple`]
    /// reads it, or one or three coordinates, `1`, `(1)`, `(1, 2, 3)`
    /// (#2989). With the maths read there as pairs whose value may be none
    /// (`(1,2)+$i`, #5868).
    pub(crate) fn coords(&mut self, nodes: &[NodeId]) -> Result<(Vec<Source>, Vec<RefId>)> {
        let scope = self.scope_for(nodes);
        if let Some(coords) = self.coords_with_lists(scope, nodes)? {
            return Ok((coords, Vec::new()));
        }
        self.p.ar.read_as_pairs.clear();
        let coords = match self.p.rd.plan_tuple(&mut self.p.ar, self.t, scope, nodes) {
            // A list in place of them is one blank coordinate.
            Ok([blank, _]) if blank.is_blank_constant() => Ok(vec![blank]),
            Ok(xy) => Ok(xy.into()),
            Err(e @ Error::BadMath { .. }) => {
                match self
                    .p
                    .rd
                    .plan_other_dims(&mut self.p.ar, self.t, scope, nodes)?
                {
                    Some(coords) => Ok(coords),
                    None => Err(e),
                }
            }
            Err(e) => Err(e),
        }?;
        Ok((coords, std::mem::take(&mut self.p.ar.read_as_pairs)))
    }

    /// The coordinates `xs` gives as planned, each list among them its
    /// items (`xs="$l 7"`). One whose count follows a value is refused.
    pub(crate) fn coords_of_items(&mut self, xs: Vec<Source>) -> Result<Vec<Source>> {
        let mut out = Vec::with_capacity(xs.len());
        for x in xs {
            let named = match &x {
                Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => Some(*p),
                Source::Flow(Flow::Math(id) | Flow::MathHandle(id, _) | Flow::Symbol(id)) => {
                    match self.p.ar.arena.get(*id) {
                        Expr::Cell(p) => Some(*p),
                        _ => None,
                    }
                }
                // A coordinate that may be math: the reference as written
                // is the last it reads (`plan_coord`).
                Source::Flow(Flow::Op(_, args)) => match args[..] {
                    [.., Arg::Ref(p, Sel::Whole)] => Some(p),
                    _ => None,
                },
                _ => None,
            };
            let Some(p) = named.filter(|&p| self.p.rd.names_a_whole_list(&self.p.ar, self.t, p))
            else {
                out.push(x);
                continue;
            };
            let Some(entries) = self.fixed_entries(p)? else {
                if !self.p.rd.names_a_list_of_no_values(&self.p.ar, self.t, p) {
                    return Err(Error::Unsupported(
                        "a list in `xs` whose count follows a value".into(),
                    ));
                }
                // A list of components has no value to read: the build says
                // so.
                out.push(x);
                continue;
            };
            for q in entries {
                out.push(match self.p.rd.coord_may_be_math(&self.p.ar, self.t, q) {
                    true => {
                        let id = self.p.ar.arena.push(Expr::Cell(q));
                        self.p.rd.plan_coord(&mut self.p.ar, self.t, id, &[])
                    }
                    false => Source::reference(q),
                });
            }
        }
        if out.is_empty() {
            out.push(Source::constant(crate::program::MISSING));
        }
        Ok(out)
    }

    /// Whether `p` names whole a math whose value is a list (a
    /// `<convertSetToList>`): one coordinate among a point's, as it is one
    /// entry of a list and one argument of a function (#4534, #4315); each of
    /// its items an operand of an operator (LISTS-1.7, #4705).
    pub(crate) fn is_a_list_valued_math(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        self.p
            .rd
            .read_target(&self.p.ar, self.t, p)
            .and_then(|(lt, le)| self.p.rd.outlined_elem(lt, le).ok())
            .is_some_and(|el| el.component_type.def().flags.value_is_list)
    }

    /// A reference to each entry of the list `p` names, where the DoenetML
    /// fixes them; none where its length follows a value.
    fn fixed_entries(&mut self, p: RefId) -> Result<Option<Vec<RefId>>> {
        let listed = self.list_entries(vec![ListPiece::Reference(p)], f64::INFINITY)?;
        Ok(listed
            .into_iter()
            .map(|le| match le {
                ListEntry::Ref(q) if q != p => Some(q),
                _ => None,
            })
            .collect())
    }

    /// [`Self::coords`] of a tuple an entry of which is a list whose
    /// entries the DoenetML fixes (`($l, 7)`, `($l)`): the list's entries
    /// spliced among the coordinates, as a math in brackets reads them
    /// (LISTS-2.9, #4315). None when no entry is such a list; the plans
    /// made to look are dropped then.
    fn coords_with_lists(
        &mut self,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<Option<Vec<Source>>> {
        let d = self.p.rd.dast;
        if !nodes
            .iter()
            .any(|&n| matches!(d.kind(n), NodeKind::Macro | NodeKind::Element))
        {
            return Ok(None);
        }
        let n_refs = self.p.ar.refs.len();
        let Ok((toks, src)) = self.p.rd.math_tokens(&mut self.p.ar, self.t, scope, nodes) else {
            self.p.ar.truncate_refs(n_refs);
            return Ok(None);
        };
        // `⟨$l, 7⟩` is a vector's coordinates, as `($l, 7)` (#4768).
        let mut toks = toks;
        if let [Token::Open('⟨'), .., Token::Close('⟩')] = toks[..] {
            *toks.first_mut().expect("an opening bracket") = Token::LParen;
            *toks.last_mut().expect("a closing bracket") = Token::RParen;
        }
        let Some(entries) = expr::tuple_entries(&toks) else {
            self.p.ar.truncate_refs(n_refs);
            return Ok(None);
        };
        let mut spliced = false;
        let mut out = vec![Token::LParen];
        let mut first = true;
        for entry in entries {
            let pieces: Vec<Vec<Token>> = match entry[..] {
                [Token::Cell(p)]
                    if (self.p.rd.names_a_list(&self.p.ar, self.t, p)
                        || self.p.rd.draws_several_written(&self.p.ar, self.t, p))
                        && !self.is_a_list_valued_math(p) =>
                {
                    let refs = self.fixed_entries(p)?;
                    match refs {
                        Some(refs) => {
                            spliced = true;
                            refs.into_iter().map(|q| vec![Token::Cell(q)]).collect()
                        }
                        // One whose length follows a value: none is spliced,
                        // rather than some, which would shift the others.
                        None => {
                            self.p.ar.truncate_refs(n_refs);
                            return Ok(None);
                        }
                    }
                }
                _ => vec![entry.clone()],
            };
            for piece in pieces {
                if !first {
                    out.push(Token::Comma);
                }
                first = false;
                out.extend(piece);
            }
        }
        out.push(Token::RParen);
        if !spliced {
            self.p.ar.truncate_refs(n_refs);
            return Ok(None);
        }
        self.p
            .rd
            .coords_from_tokens(&mut self.p.ar, self.t, &out, src)
    }

    /// Whether the coordinates `nodes` write are a tuple an entry of which
    /// is a list whose count follows a value (`($s, 7)` with `$s` a
    /// `<sequence length="$n"/>`): as many as the list has in the tick.
    fn has_live_list(&mut self, scope: ElemId, nodes: &[NodeId]) -> bool {
        let d = self.p.rd.dast;
        if !nodes
            .iter()
            .any(|&n| matches!(d.kind(n), NodeKind::Macro | NodeKind::Element))
        {
            return false;
        }
        let n_refs = self.p.ar.refs.len();
        let Ok((mut toks, _)) = self.p.rd.math_tokens(&mut self.p.ar, self.t, scope, nodes) else {
            self.p.ar.truncate_refs(n_refs);
            return false;
        };
        if let [Token::Open('⟨'), .., Token::Close('⟩')] = toks[..] {
            *toks.first_mut().expect("an opening bracket") = Token::LParen;
            *toks.last_mut().expect("a closing bracket") = Token::RParen;
        }
        let live = expr::tuple_entries(&toks).is_some_and(|entries| {
            entries.iter().any(|entry| {
                let [Token::Cell(p)] = entry[..] else {
                    return false;
                };
                let rd = &self.p.rd;
                rd.names_a_collect(&self.p.ar, self.t, p)
                    || rd.names_iterations(&self.p.ar, self.t, p, false)
            })
        });
        self.p.ar.truncate_refs(n_refs);
        live
    }

    /// Whether reference `p` names an entry of a list of maths written as
    /// text, by an index a value gives (`$ml[$i]`), where an entry may be
    /// one coordinate (`5` of `5 (4,5)`): what a reader enters decides
    /// (#4608).
    pub(crate) fn entry_may_be_one_coordinate(&self, p: RefId) -> bool {
        let r = &self.p.ar.refs[p.index()];
        let ([entry], Some(&Step::Elem(last))) = (&r.entries[..], r.steps.last()) else {
            return false;
        };
        if !entry.index.is_dynamic() || !r.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        let t = self.p.rd.template_up(self.t, r.hops);
        let (t, last) = self.written_at(t, last);
        let row = self.p.rd.referent_row(t, last);
        if !row
            .component_type
            .plays(crate::components::Role::MathValues)
        {
            return false;
        }
        self.written_content_of(row).is_some_and(|(text, _)| {
            crate::components::values::list::split_pieces(&text)
                .iter()
                .any(|piece| !piece.contains(','))
        })
    }

    /// Whether reference `p` names a `<math>` written as a tuple with a
    /// list among its entries (`($l, 7)`), whose count the list gives.
    pub(crate) fn names_a_listed_tuple(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && self
                .p
                .rd
                .read_target(&self.p.ar, self.t, p)
                .is_some_and(|(rt, re)| self.p.rd.holds_a_listed_tuple(rt, re))
    }

    /// Refuses coordinates of which more than a point has are there
    /// whatever its live lists hold (`(1, 2, 3, 4, $s)`): each entry that
    /// is no list, and the entries of a list the DoenetML fixes. An info
    /// where a reader's entry decides whether there are.
    fn refuse_too_many(&mut self, scope: ElemId, nodes: &[NodeId]) -> Result<()> {
        let n_refs = self.p.ar.refs.len();
        let (toks, _) = self
            .p
            .rd
            .math_tokens(&mut self.p.ar, self.t, scope, nodes)?;
        let mut least = 0;
        let mut live = Vec::new();
        for part in expr::bracket_parts(&toks).map_or(vec![], |(_, parts)| parts) {
            least += match part[..] {
                [Token::Cell(p)] => {
                    let rd = &self.p.rd;
                    if rd.names_a_collect(&self.p.ar, self.t, p)
                        || rd.names_iterations(&self.p.ar, self.t, p, false)
                    {
                        let node = self.p.ar.refs[p.index()].node;
                        let count = rd.count_from_input(&self.p.ar, self.t, p);
                        live.extend(count.map(|count| (node, count)));
                        0
                    } else if rd.names_a_list(&self.p.ar, self.t, p) {
                        self.fixed_entries(p)?.map_or(0, |refs| refs.len())
                    } else {
                        1
                    }
                }
                _ => 1,
            };
        }
        // A list whose count a reader gives may give more than the point
        // has, as the document runs: an info from the start (ADR 0013).
        for (node, count) in live {
            let display = self.p.rd.dast.macro_display(node);
            let shown = match display.starts_with('<') {
                true => display,
                false => format!("${display}"),
            };
            let most = crate::limits::MAX_POINT_DIMS;
            self.p.ar.report(Diagnostic::info(
                "cells-unsupported",
                Some(node),
                format!(
                    "how many items `{shown}` has is read from `${count}`, which a reader enters: while there are more than {most} coordinates, which this core does not support, each shows a blank"
                ),
            ));
        }
        self.p.ar.truncate_refs(n_refs);
        match least > crate::limits::MAX_POINT_DIMS {
            true => Err(Error::Unsupported(format!(
                "a point of {least} coordinates or more"
            ))),
            false => Ok(()),
        }
    }

    /// The coordinates `nodes` write when how many they are follows a
    /// value ([`Self::has_live_list`]): the entries of the math they are,
    /// spliced in the tick as a `<math>` of them is (LISTS-2.9, #4315),
    /// each that reads past them the blank; and that math's port. They are
    /// computed: a drag writes none.
    pub(crate) fn live_coords(
        &mut self,
        nodes: &[NodeId],
        wiring: &mut ElemWiring,
    ) -> Result<Option<([Source; crate::limits::MAX_POINT_DIMS], Port)>> {
        let scope = self.scope_for(nodes);
        if !self.has_live_list(scope, nodes) {
            return Ok(None);
        }
        self.refuse_too_many(scope, nodes)?;
        let mt = self.p.rd.own_math_text(nodes, Default::default())?;
        let id = self
            .p
            .rd
            .parse_math_text(&mut self.p.ar, self.t, scope, &mt)?;
        let expr = wiring.hidden(Source::Flow(Flow::MathHandle(
            id,
            crate::program::Post::None,
        )));
        // Past the most a point has, each is the blank, rather than the
        // first of them.
        let count = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Count), vec![expr]));
        let fits = wiring.hidden(Source::computed_k(
            OpSpec::Le,
            count,
            crate::limits::MAX_POINT_DIMS as f64,
        ));
        let coords = std::array::from_fn(|j| {
            let k = wiring.hidden(Source::computed_k(OpSpec::Mul, fits, j as f64 + 1.0));
            let entry = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Entry), vec![expr, k]));
            Source::computed(OpSpec::Sym(SymKind::Coordinate), vec![entry])
        });
        Ok(Some((coords, expr)))
    }

    /// Children or an attribute read as a value, not blank: a reference,
    /// a literal, or math text, as a table prop of `children` is planned.
    pub(crate) fn value_of(&mut self, v: &ValueChildren) -> Result<Source> {
        let scope = self.scope_for(&v.nodes);
        self.p
            .plan_value_children(self.t, self.e, scope, v, super::attrs::TextRead::default())
    }

    /// Math text written as intervals one after another, `(-4, 2] [1, 3)`:
    /// each one's endpoints and closedness (ADR 0081, a domain per
    /// variable); `None` when it is not.
    pub(crate) fn intervals(&mut self, nodes: &[NodeId]) -> Result<Option<Vec<IntervalAttr>>> {
        let scope = self.scope_for(nodes);
        self.p
            .rd
            .plan_intervals(&mut self.p.ar, self.t, scope, nodes)
    }

    /// [`Self::intervals`] of tokens (`math_tokens`).
    pub(crate) fn intervals_of(&mut self, toks: &[Token]) -> Result<Option<Vec<IntervalAttr>>> {
        self.p
            .rd
            .intervals_of_tokens(&mut self.p.ar, toks, MathSrc(&[]))
    }

    /// Whether `p` names an `<interval>`, a list of them or an entry of one,
    /// or a function's `domain`: what gives a function its domain (#4298).
    pub(crate) fn names_intervals(&self, p: RefId) -> bool {
        let entry = !self.p.ar.refs[p.index()].entries.is_empty();
        let ty = self.p.rd.ref_target_type(&self.p.ar, self.t, p);
        let gives = matches!(ty, Ok(Some(ty)) if ty.def().flags.gives_domain);
        self.ref_prop_name(p)
            .map_or(gives, |prop| prop == "domain" || gives && entry)
    }

    /// The math cell of the symbol `name`, a constant: a function's
    /// variable (ADR 0049).
    pub(crate) fn symbol(&mut self, name: &str) -> Source {
        let id = self.p.ar.arena.push(Expr::Sym(name.into()));
        self.p
            .ar
            .sym_text
            .insert(id, SymText::Spelled(name.to_string()));
        Source::sym_expr(id, crate::program::Post::None)
    }

    /// Math tokens (an entry of a tuple, `math_tokens`) as an expression
    /// that may be symbolic, a math cell: a curve's coordinate in its
    /// parameter (ADR 0049). Its text for the engine is spelled from the
    /// tokens.
    pub(crate) fn sym_tokens(&mut self, toks: &[Token]) -> Result<Source> {
        let id = self.sym_tokens_id(toks)?;
        Ok(Source::sym_expr(id, crate::program::Post::None))
    }

    /// [`Self::sym_tokens`]' expression.
    pub(crate) fn sym_tokens_id(&mut self, toks: &[Token]) -> Result<ExprId> {
        let src = MathSrc(&[]);
        let id = self.p.rd.parse_tokens(&mut self.p.ar, toks, src)?;
        self.p
            .ar
            .sym_text
            .insert(id, SymText::Spelled(crate::compile::read::spelled(toks)));
        Ok(id)
    }

    /// The objects `nodes` name, each a reference to it: an element
    /// written there, a reference, and what a `<group>` written with no
    /// attribute but a name holds, looked through (PLACEMENT-1.2: a group
    /// puts its children in its parent's). None when one is anything
    /// else (text, a group with attributes), or, when `grouped_only`,
    /// when none is in a group.
    pub(crate) fn object_refs(
        &mut self,
        nodes: &[NodeId],
        grouped_only: bool,
    ) -> Result<Option<Vec<RefId>>> {
        let d = self.p.rd.dast;
        let in_group = |n: NodeId| {
            d.kind(n) == crate::dast::NodeKind::Element
                && ComponentType::from_tag(d.str(n)).is_some_and(|k| {
                    matches!(
                        k.structure_kind(),
                        Some(crate::components::StructureKind::Transparent { choice: None })
                    )
                })
        };
        if grouped_only && !nodes.iter().any(|&n| in_group(n)) {
            return Ok(None);
        }
        let mut out = Vec::new();
        let mut stack: Vec<NodeId> = nodes.iter().rev().copied().collect();
        while let Some(n) = stack.pop() {
            match d.kind(n) {
                // Space, or commas, between objects.
                crate::dast::NodeKind::Text
                    if d.str(n).chars().all(|c| c.is_whitespace() || c == ',') => {}
                crate::dast::NodeKind::Macro => {
                    let (toks, _) = self.math_tokens(&[n])?;
                    let [Token::Cell(p)] = toks[..] else {
                        return Ok(None);
                    };
                    out.push(p);
                }
                crate::dast::NodeKind::Element => {
                    if in_group(n) {
                        if d.attrs(n).any(|a| d.attr_name(a) != "name") {
                            return Ok(None);
                        }
                        stack.extend(d.children(n).iter().rev().copied());
                        continue;
                    }
                    let Some(x) = self.built_descendant(self.e, n) else {
                        return Err(Error::Internal(format!(
                            "<{}> was never outlined",
                            d.str(n)
                        )));
                    };
                    out.push(self.p.rd.plan_value_elem(&mut self.p.ar, x, n));
                }
                _ => return Ok(None),
            }
        }
        Ok(Some(out))
    }

    /// The element built for node `n` under element `at`, its child or
    /// one inside a child.
    fn built_descendant(&self, at: ElemId, n: NodeId) -> Option<ElemId> {
        self.p
            .rd
            .own_row(self.t, at)
            .children
            .iter()
            .find_map(|ch| match *ch {
                Child::Elem(k) if self.p.rd.own_row(self.t, k).node == n => Some(k),
                Child::Elem(k) => self.built_descendant(k, n),
                _ => None,
            })
    }

    /// A reference to a prop of the element `p` names (`$l` -> `$l.x2`);
    /// an error when what it names has no such prop.
    pub(crate) fn with_prop(&mut self, p: RefId, prop: &'static str) -> Result<RefId> {
        self.p.rd.plan_with_prop(&mut self.p.ar, self.t, p, prop)
    }

    /// The named sequence `name` of the element `p` names, of type `ty`,
    /// one no reference names (a curve's `previousControls`): read by its
    /// position. None where `p` names a prop, or `ty` has no such
    /// sequence.
    pub(crate) fn with_sequence(
        &mut self,
        p: RefId,
        ty: ComponentType,
        name: &'static str,
    ) -> Option<RefId> {
        let mut plan = self.p.ar.refs[p.index()].clone();
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let at = ty.shape().sequence_position(name)?;
        plan.prop = Some(RefProp::of(
            ty,
            crate::components::PropSel::At(crate::components::PropAt::Sequence(at)),
        ));
        plan.display = RefDisplay::Prop(Box::new(plan.display), name);
        Some(self.p.ar.push_ref(plan))
    }

    /// [`with_prop`](Self::with_prop) for a prop of the element `p` names,
    /// of type `ty`, that may be private, which no reference names: read
    /// by its position. None where `p` names a prop, but for its whole list
    /// of points (`$c.throughPoints`), or `ty` has no `prop`.
    pub(crate) fn with_private_prop(
        &mut self,
        p: RefId,
        ty: ComponentType,
        prop: &'static str,
    ) -> Option<RefId> {
        let mut plan = self.p.ar.refs[p.index()].clone();
        let list = PropSel::At(PropAt::List);
        if plan.prop.is_some_and(|rp| rp.of != ty || rp.sel != list) || !plan.entries.is_empty() {
            return None;
        }
        let at = ty.prop_index(prop)?;
        plan.prop = Some(RefProp::of(
            ty,
            crate::components::PropSel::At(crate::components::PropAt::Position(at)),
        ));
        plan.display = RefDisplay::Prop(Box::new(plan.display), prop);
        Some(self.p.ar.push_ref(plan))
    }

    /// The entries of named sequence `name` of the element `p` names whole,
    /// of type `ty` with a list of `n` ([`ElemWiring::with_list`]), each by
    /// its position, as [`Self::with_private_prop`] reads a prop.
    pub(crate) fn private_sequence(
        &mut self,
        p: RefId,
        ty: ComponentType,
        n: usize,
        name: &'static str,
    ) -> Vec<Source> {
        let shape = ty.shape();
        let Some(i) = shape.sequence_position(name) else {
            return Vec::new();
        };
        let n_props = ty.prop_defs().len() + shape.list_props(n);
        let whole = self.p.ar.refs[p.index()].clone();
        (ty.sequence_slots(n_props, i))
            .map(|at| {
                let mut plan = whole.clone();
                plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(at))));
                plan.display = RefDisplay::Prop(Box::new(plan.display), name);
                Source::reference(self.p.ar.push_ref(plan))
            })
            .collect()
    }

    /// The name of the prop reference `p` reads (`$t.words`: `words`);
    /// None for one that reads no prop.
    pub(crate) fn ref_prop_name(&self, p: RefId) -> Option<std::borrow::Cow<'static, str>> {
        self.p.ar.refs[p.index()].prop.map(|rp| rp.name())
    }

    /// The words the prop reference `p` reads takes (`$m.simplify`: `none`,
    /// `full`, …); None for one that isn't a setting of words alone.
    pub(crate) fn ref_prop_words(&self, p: RefId) -> Option<&'static [&'static str]> {
        let prop = self.p.ar.refs[p.index()].prop?;
        let PropSel::At(PropAt::Position(i)) = prop.sel else {
            return None;
        };
        let words = prop.of.prop_defs().get(i)?.choices?;
        words.iter().all(|w| !w.starts_with('#')).then_some(words)
    }

    /// The type of the component reference `p` names as one entry of a list
    /// whose entries are components (`$ml[2]` of a list of maths: a math
    /// value), its index written, and the list's type (LISTS-2.6, #4695).
    /// None for any other.
    pub(crate) fn entry_component_type(&self, p: RefId) -> Option<(ComponentType, ComponentType)> {
        let plan = &self.p.ar.refs[p.index()];
        // A point of a list of points (`$pl[2]`, #3934).
        if let [before @ .., Step::Item(Collection::ListPoints, _)] = &plan.steps[..]
            && plan.prop.is_none()
            && let [.., Step::Elem(list)] = before
            && before.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            let at = self.p.rd.template_up(self.t, plan.hops);
            let list = self.p.rd.own_row(at, *list).component_type;
            return Some((list.entry_row()?, list));
        }
        let [entry] = &plan.entries[..] else {
            return None;
        };
        let rp = plan.prop.filter(|rp| {
            !entry.index.is_dynamic()
                && rp.sel == crate::components::PropSel::At(crate::components::PropAt::List)
        })?;
        Some((rp.of.entry_row()?, rp.of))
    }

    /// Whether reference `p` names one entry of a list of numbers
    /// (`$l[2]`), which holds a number alone, no expression (#5669).
    pub(crate) fn is_number_entry(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        plan.entries.len() == 1
            && plan.prop.is_some_and(|rp| {
                rp.sel == crate::components::PropSel::At(crate::components::PropAt::List)
                    && rp.of.shape().entry() == Some(crate::components::EntryKind::Number)
                    && rp.of.prop_index("expr").is_none()
            })
    }

    /// Whether the element is a `copy` (COPIES-1.1), which holds its
    /// referent's value as a seed.
    pub(crate) fn is_copy(&self) -> bool {
        self.elem().copy == crate::dast::CopyKind::Copy
    }

    /// The type whose prop reference `p` reads, and that prop's name, with
    /// no index (`$l.value`: a label's `value`); None for one that reads no
    /// prop or an entry of it.
    pub(crate) fn ref_prop_of(
        &self,
        p: RefId,
    ) -> Option<(ComponentType, std::borrow::Cow<'static, str>)> {
        let plan = &self.p.ar.refs[p.index()];
        let rp = plan
            .prop
            .filter(|_| plan.entries.is_empty() && plan.then.is_none())?;
        Some((rp.of, rp.name()))
    }

    /// Whether the single-cell prop `p` names is planned so that a 0 can't
    /// be written to it: a style number of what draws in a style's colors,
    /// where a 0 gives way to the style around it (`ZeroTo`, INHERITANCE-1.5,
    /// ADR 0126). False where its element is not planned yet.
    pub(crate) fn prop_refuses_zero(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        let Some(RefProp {
            sel: PropSel::At(PropAt::Position(pi)),
            ..
        }) = plan.prop
        else {
            return false;
        };
        if plan.hops != 0 || !plan.entries.is_empty() || plan.then.is_some() {
            return false;
        }
        let Some((rt, re)) = self.p.rd.read_target(&self.p.ar, self.t, p) else {
            return false;
        };
        let source =
            (self.p.tables[rt.index()].plans.get(re.index())).and_then(|plan| plan.props.get(pi));
        matches!(source, Some(Source::Flow(Flow::Op(op, _))) if **op == OpSpec::ZeroTo)
    }

    /// The prop of this very element that `p` names whole
    /// (`$(v.head)` on `v`).
    pub(crate) fn own_prop_named(&self, p: RefId) -> Option<std::borrow::Cow<'static, str>> {
        let plan = &self.p.ar.refs[p.index()];
        let own = plan.hops == 0
            && plan.entries.is_empty()
            && plan.then.is_none()
            && self.p.rd.static_target(&self.p.ar, self.t, p) == Some((self.t, self.e));
        self.ref_prop_name(p).filter(|_| own)
    }

    /// How a reference breaks its text when it names a text's
    /// `characters`, `words` or `list` whole, no index (#2988).
    pub(crate) fn ref_pieces(&self, p: RefId) -> Option<crate::program::text_ops::SplitBy> {
        let plan = &self.p.ar.refs[p.index()];
        let rp = plan.prop.filter(|_| plan.entries.is_empty())?;
        crate::components::operators::split::pieces::split_of(rp.of, &rp.name())
    }

    /// A prop of the element a reference names, as an operator's argument.
    pub(crate) fn reference_prop(&mut self, p: RefId, prop: &'static str) -> Result<Arg> {
        Ok(Arg::Ref(self.with_prop(p, prop)?, Sel::Whole))
    }

    /// The plan the component reference `p` stands in as (ADR 0076 §5):
    /// a group of one's element, or a reactive choice's chosen one-element
    /// case. None for any other reference.
    pub(crate) fn stand_in(&mut self, p: RefId) -> Option<RefId> {
        self.p.rd.stand_in_plan(&mut self.p.ar, self.t, p)
    }

    /// The function `p`, a formula, is of, and the conditional it is a case
    /// of ([`SourceReader::function_of_a_case`]).
    pub(crate) fn function_of_a_case(&mut self, p: RefId) -> Option<(RefId, RefId)> {
        self.p.rd.function_of_a_case(&mut self.p.ar, p)
    }

    /// The variables every case's function writes, of the function `p` is a
    /// formula of ([`SourceReader::case_variables`]).
    pub(crate) fn case_variables(&self, p: RefId) -> Result<Option<Vec<String>>> {
        self.p.rd.case_variables(&self.p.ar, p)
    }

    /// The one value the conditional reference `p` names bare shows, no
    /// list, whichever case is shown (CHOICES-1.8).
    pub(crate) fn value_shown(&mut self, p: RefId) -> Option<RefId> {
        let q = self.p.rd.shown_by_choice(&mut self.p.ar, self.t, p)?;
        self.is_one_argument(q).then_some(q)
    }

    /// The conditional with no else that `pieces`, this list's children, are
    /// alone: a reference to its `choice`, 0 while it shows nothing.
    pub(crate) fn shown_at_times(&mut self, pieces: &[ListPiece]) -> Option<RefId> {
        self.p.shown_at_times(self.t, pieces)
    }

    /// The list the conditional reference `p` names bare shows, each case
    /// holding one, all of a length; None for anything else.
    pub(crate) fn list_shown(&mut self, p: RefId) -> Option<RefId> {
        self.p.list_shown(self.t, p)
    }

    /// Whether reference `p`, given to a function, is one argument: an
    /// entry, a value or a point, no list or collection (LISTS-1.7).
    pub(crate) fn is_one_argument(&self, p: RefId) -> bool {
        let rd = &self.p.rd;
        let ar = &self.p.ar;
        matches!(
            rd.ref_value_kind(ar, self.t, p),
            Some(k) if k != ValueKind::List
        ) && !rd.names_a_list_value(ar, self.t, p)
            && !rd.names_iterations(ar, self.t, p, false)
            && !rd.names_a_collect(ar, self.t, p)
    }

    /// Whether reference `p`, given to a function, is a list: each of its
    /// items an input (LISTS-1.7).
    pub(crate) fn is_a_list_given(&mut self, p: RefId) -> bool {
        // A name in the cases of a conditional with no else is one blank
        // while it shows none (CHOICES-1.5).
        let whole = self.p.rd.whole_cases_list(&self.p.ar.refs[p.index()]);
        if whole.is_none() && self.may_show_none(p).is_some() {
            return false;
        }
        let (rd, ar) = (&self.p.rd, &self.p.ar);
        rd.names_a_list_value(ar, self.t, p)
            || rd.ref_value_kind(ar, self.t, p) == Some(ValueKind::List)
    }

    /// The items of the list of `<m>`s reference `p` names whole, each a
    /// math (REFERENCES-2.2); None for anything else.
    pub(crate) fn maths_shown_by_items(&mut self, p: RefId) -> Option<Vec<RefId>> {
        use crate::components::types::StandsIn;
        let items = self.p.item_refs(self.t, p)?;
        let mut maths = Vec::with_capacity(items.len());
        for q in items {
            let ty = self.reference_type(q).ok()??;
            let stands_in = ty.typing()?.stands_in?;
            if !matches!(stands_in, StandsIn::Shows { prop: "math", .. }) {
                return None;
            }
            maths.push(self.with_prop(q, "math").ok()?);
        }
        (!maths.is_empty()).then_some(maths)
    }

    /// For a count of what the conditional `p` names or reads shows: a
    /// reference to its `choice`, 0 while it shows nothing, and how many
    /// each case shows. None where it is one whatever is shown, or no
    /// conditional.
    pub(crate) fn count_shown(&mut self, p: RefId) -> Option<Result<(RefId, Vec<usize>)>> {
        self.p.count_shown(self.t, p)
    }

    /// Whether the conditional reference `p` names bare gives different
    /// numbers of values as its cases are shown ([`Planning::counts_vary`]).
    pub(crate) fn counts_vary(&mut self, p: RefId) -> bool {
        self.p.counts_vary(self.t, p)
    }

    /// Whether reference `p` reads what a conditional with no `<else>`
    /// shows, missing while no case is.
    pub(crate) fn shows_nothing_at_times(&self, p: RefId) -> bool {
        self.p.rd.shows_nothing_at_times(&self.p.ar, self.t, p)
    }

    /// Whether what reference `p` is written for is as not written at times
    /// (VALUES-1.7): a conditional that may show no case, itself, not what a
    /// case of it holds by name, which is a blank then (VALUES-1.2).
    pub(crate) fn gives_nothing_at_times(&self, p: RefId) -> bool {
        let in_a_case = |s: &Step| matches!(s, Step::Iface(_, path) if !path.is_empty());
        self.shows_nothing_at_times(p) && !self.p.ar.refs[p.index()].steps.iter().any(in_a_case)
    }

    /// Where reference `p` names the list each case of a conditional with no
    /// else holds, whether that is nothing while no case is shown, as the
    /// conditional whole is, or one blank, as a name in its cases is
    /// (CHOICES-1.5, CHOICES-1.8); None for any other.
    pub(crate) fn case_list_is_nothing(&self, p: RefId) -> Option<bool> {
        let Some(Step::Iface(cid, path)) = self.p.ar.refs[p.index()].steps.last() else {
            return None;
        };
        let def = self.p.rd.choice(*cid);
        let b = *def.branches.first().filter(|_| def.may_show_none())?;
        let x = self.p.rd.iface_member(b, path)?;
        let node = self.p.rd.referent_row(b, x).node;
        Some(node != NodeId::NONE && self.p.rd.dast.is_whole_case_list(node))
    }

    /// Whether reference `p` names bare a conditional that never shows a
    /// case: each one's condition is written `false`.
    pub(crate) fn never_shows(&self, p: RefId) -> bool {
        self.p.never_shows(self.t, p)
    }

    /// Whether reference `p` names nothing or a component in error
    /// ([`Planning::names_error`]).
    pub(crate) fn names_error(&self, p: RefId) -> bool {
        self.p.names_error(self.t, p)
    }

    /// Whether reference `p` may name nothing ([`Planning::may_be_missing`]).
    pub(crate) fn may_be_missing(&self, p: RefId) -> bool {
        self.p.may_be_missing(p)
    }

    /// The case the `<conditionalContent>` written at `node` in this
    /// element shows: a reference to its `choice` (1-based, 0 for none),
    /// and its cases' templates. An error when no such choice was built
    /// there.
    pub(crate) fn case_shown(&mut self, node: NodeId) -> Result<(RefId, Vec<TemplateId>)> {
        let unsupported = || Error::Unsupported("a <conditionalContent> here".into());
        let x = self
            .built_descendant(self.e, node)
            .ok_or_else(unsupported)?;
        let row = self.p.rd.own_row(self.t, x);
        let Body::Choice(cid) = row.body else {
            return Err(unsupported());
        };
        let ty = row.component_type;
        let def = self.p.rd.choice(cid);
        if !def.reactive {
            return Err(unsupported());
        }
        let branches = def.branches.clone();
        let shown = self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(x)],
            RefProp::named(ty, "choice"),
            RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
        ));
        Ok((shown, branches))
    }

    /// The `<conditionalContent>` among `nodes`, children written in this
    /// element: the other nodes, the case it shows ([`Self::case_shown`]),
    /// and what each case names, read from here: its references, each an
    /// object (`<case condition="$b">$l</case>`). None when there is no
    /// such choice among them; an error for more than one, a case that
    /// holds anything else, or a reference to what a case holds itself.
    #[allow(
        clippy::type_complexity,
        reason = "the nodes left, the case shown, each case's objects"
    )]
    pub(crate) fn case_objects(
        &mut self,
        nodes: &[NodeId],
    ) -> Result<Option<(Vec<NodeId>, RefId, Vec<Vec<RefId>>)>> {
        let is_case_choice = |this: &Self, n: NodeId| {
            this.built_descendant(this.e, n).is_some_and(|x| {
                matches!(this.p.rd.own_row(this.t, x).body,
                    Body::Choice(cid) if this.p.rd.choice(cid).reactive)
            })
        };
        let (choices, rest): (Vec<NodeId>, Vec<NodeId>) =
            nodes.iter().partition(|&&n| is_case_choice(self, n));
        let node = match choices[..] {
            [] => return Ok(None),
            [node] => node,
            _ => {
                return Err(Error::Unsupported(
                    "a constraint's objects in more than one <conditionalContent>".into(),
                ));
            }
        };
        let (shown, branches) = self.case_shown(node)?;
        let d = self.p.rd.dast;
        let mut cases = Vec::with_capacity(branches.len());
        for b in branches {
            let mut objects = Vec::new();
            for ch in self.p.rd.template_children(b).to_vec() {
                let p = match ch {
                    Child::Text(s)
                        if d.strings
                            .get(s)
                            .chars()
                            .all(|c| c.is_whitespace() || c == ',') =>
                    {
                        continue;
                    }
                    Child::Macro(id) => {
                        let node = self.p.rd.ref_children(b)[id.index()].node;
                        let p = self.p.rd.plan_ref(&mut self.p.ar, b, ROOT_SCOPE, node)?;
                        self.lifted(p, 0).ok_or_else(|| {
                            Error::Unsupported(
                                "a constraint's object named in a case, of what the case holds"
                                    .into(),
                            )
                        })?
                    }
                    _ => {
                        return Err(Error::Unsupported(
                            "a case of a constraint's objects holding other than references to them"
                                .into(),
                        ));
                    }
                };
                objects.push(p);
            }
            cases.push(objects);
        }
        Ok(Some((rest, shown, cases)))
    }

    /// The component type of the element a reference names, when it
    /// names one by names alone (`$l`, not `$l.x` or `$r[2]`), in this
    /// template or up the template nesting (a function outside a repeat
    /// evaluated in it), as outlining settled it (a `<math>` may be a
    /// point).
    pub(crate) fn reference_type(&mut self, p: RefId) -> Result<Option<ComponentType>> {
        match self.p.rd.plan_elem_target(&self.p.ar, self.t, p) {
            // Recorded as read unless it names a box already: an element
            // that passes that error on is boxed by it, and one that makes
            // itself without what names it (a point's constraint) is not
            // boxed for it after (DIAGNOSTICS-2.5, #5077).
            Some(_) => {
                let read = self.p.rd.read_referent(
                    &self.p.ar,
                    self.p.boxes.visible(&self.p.tables),
                    self.t,
                    p,
                );
                if !matches!(read, Err(Error::BoxedReferent(_))) {
                    crate::compile::read::record_read(&mut self.p.planned.reads, self.t, self.e, p);
                }
                read
            }
            None => Ok(self
                .p
                .rd
                .read_target(&self.p.ar, self.t, p)
                .filter(|_| self.p.ar.refs[p.index()].prop.is_none())
                // In an iteration, a conditional is read as what it shows.
                .filter(|&(rt, x)| {
                    self.p.rd.static_target(&self.p.ar, self.t, p).is_some()
                        || !matches!(self.p.rd.referent_row(rt, x).body, Body::Choice(_))
                })
                .map(|(rt, re)| self.p.rd.referent_row(rt, re).component_type)),
        }
    }

    /// The element's reference to the count of the children it adds to
    /// its target, where a path of names reaches that, and its digit, for an
    /// adder whose target is known (ADR 0138).
    pub(crate) fn added_count_ref(&self) -> Option<(Option<RefId>, u32)> {
        self.p.rd.added_count_ref(&self.p.ar, self.t, self.e)
    }

    /// What the element, an `_addedChildren`, is (ADR 0138, as amended).
    pub(crate) fn added_part(&self) -> Option<AddedPart> {
        self.p.rd.added_part(self.t, self.e)
    }

    /// Bare reference `p`, an action's target, to a wrapper of one (or a
    /// conditional content of cases of one each) as a reference to the
    /// component it stands for (ACTIONS-1.6, LISTS-2.4); None for any other.
    pub(crate) fn through_one(&mut self, p: RefId) -> Option<RefId> {
        self.p.target_through_one(self.t, p)
    }

    /// Whether `p` names whole what holds several maths, one value here: a
    /// list input, or a repeat or a collect (the reader's
    /// `names_what_holds_several`).
    pub(crate) fn reads_as_list(&self, p: RefId) -> bool {
        self.p.rd.names_what_holds_several(&self.p.ar, self.t, p)
    }

    /// Reference `p` to a select of one whose pick is one list written
    /// whole, as that list; None for any other.
    pub(crate) fn one_pick_whole(&mut self, p: RefId) -> Option<RefId> {
        self.p.one_pick_whole(self.t, p)
    }

    /// How a point is constrained to what `p` names: its type's
    /// `constrain_target` declaration; an error when it names
    /// no component in this template or one of a type that is no target.
    pub(crate) fn constrain_target(&mut self, p: RefId) -> Result<ConstrainTarget> {
        let target = self.reference_type(p)?.ok_or_else(|| {
            Error::Unsupported("a constraint's object must name a component by its names".into())
        })?;
        // A function of pieces is ridden as its evaluation reads it
        // (`evalExpr`), no one formula.
        let pieces = target
            .def()
            .flags
            .evaluated_numerically
            .then_some(ConstrainTarget::Graph {
                expr: "expr",
                function: true,
                flipped: crate::components::Flipped::No,
            });
        let declared = target
            .def()
            .constrain_target
            .or(pieces)
            .ok_or_else(|| Error::Unsupported(format!("constrainTo a <{}>", target.tag())))?;
        // Where the type's record decides otherwise (a function returning a
        // pair, #5258).
        if let Some(refine) = target.def().refine_target
            && let Some((_, record)) = self.target_record(p)?
        {
            return (refine.0)(self, p, &record);
        }
        let ConstrainTarget::ByElement(decide) = declared else {
            return Ok(declared);
        };
        // Decided by what the element is (ADR 0087), from its record.
        let Some((mut rt, mut re)) = self.p.rd.read_target(&self.p.ar, self.t, p) else {
            return Err(Error::Unsupported(format!(
                "constrainTo a <{}>",
                target.tag()
            )));
        };
        // A copy written with nothing of its own (`<curve extend="$c"
        // nearestPointAsCurve/>` in the constraint, #5258) is what it
        // copies; one writing its shape anew is refused.
        for _ in 0..32 {
            let el = self.p.rd.own_row(rt, re);
            let Some(q) = el.extend else { break };
            let d = self.p.rd.dast;
            let node = el.node;
            let writes = node != NodeId::NONE
                && (d.children(node).iter().any(|&k| {
                    d.kind(k) != crate::dast::NodeKind::Text || !d.str(k).trim().is_empty()
                }) || EXTEND_SHAPE_ATTRS
                    .iter()
                    .any(|a| d.attr_peek(node, a).is_some()));
            if writes {
                return Err(Error::Unsupported(format!(
                    "constrainTo a <{}> that copies another and writes more of its shape",
                    target.tag()
                )));
            }
            let Some(source) = self.p.rd.read_target(&self.p.ar, rt, q) else {
                break;
            };
            (rt, re) = source;
        }
        let record = self.p.parsed.record(rt, re)?;
        (decide.0)(self, p, &record)
    }

    /// The type and the record of the element `p` names, None where it
    /// names none by its names alone.
    pub(crate) fn target_record(
        &mut self,
        p: RefId,
    ) -> Result<Option<(ComponentType, record::Record)>> {
        let Some((rt, re)) = self.p.rd.read_target(&self.p.ar, self.t, p) else {
            return Ok(None);
        };
        let ty = self.p.rd.referent_row(rt, re).component_type;
        Ok(Some((ty, self.p.parsed.record(rt, re)?)))
    }

    /// Whether the element `p` names, or a source it extends or copies,
    /// writes setting `name`, a number: the nearest that writes it, one
    /// whose text is no number read as not written (`refuse_untaken`).
    pub(crate) fn target_writes_number(&self, p: RefId, name: &str) -> bool {
        let rd = &self.p.rd;
        let (mut t, mut p) = (self.t, p);
        for _ in 0..32 {
            let Some((rt, re)) = rd.read_target(&self.p.ar, t, p) else {
                return false;
            };
            let row = rd.referent_row(rt, re);
            let node = row.attr_node(rd.dast, name);
            if node != NodeId::NONE
                && let Some(a) = rd.dast.attr(node, name)
            {
                return rd
                    .fixed_text(rt, row.name_scope, rd.dast.attr_children(a))
                    .is_none_or(|text| {
                        crate::compile::constant_math(text.trim()).is_some_and(|v| !v.is_nan())
                    });
            }
            match row.extend {
                Some(q) => (t, p) = (rt, q),
                None => return false,
            }
        }
        false
    }

    /// Math text as tokens, `$ref`s as cell leaves, and where its text came
    /// from, for an error.
    pub(crate) fn math_tokens<'n>(
        &mut self,
        nodes: &'n [NodeId],
    ) -> Result<(Vec<Token>, MathSrc<'n>)> {
        let scope = self.scope_for(nodes);
        self.p.rd.math_tokens(&mut self.p.ar, self.t, scope, nodes)
    }

    /// [`Self::math_tokens`] of `nodes`, the content of what `p` names: its
    /// `$ref`s read where that content is written, which may be a place
    /// whose names aren't seen here (a module's attribute, NAMES-1.6), and
    /// each then a reference of this element's template.
    pub(crate) fn target_tokens(&mut self, p: RefId, nodes: &[NodeId]) -> Result<Vec<Token>> {
        let d = self.p.rd.dast;
        let first = nodes.first().copied().unwrap_or(NodeId::NONE);
        let mut target = self.p.rd.static_target(&self.p.ar, self.t, p);
        // What it extends, where that one writes them.
        for _ in 0..32 {
            let Some((rt, re)) = target else { break };
            let el = self.p.rd.own_row(rt, re);
            let here = match el.node {
                NodeId::NONE => el.cloned,
                node => first == NodeId::NONE || d.holds(node, first),
            };
            let Some(q) = el.extend.filter(|_| !here) else {
                break;
            };
            target = self.p.rd.static_target(&self.p.ar, rt, q);
        }
        let up = target.and_then(|(rt, re)| Some((rt, re, self.p.rd.hops_to(self.t, rt)?)));
        let Some((rt, re, up)) = up else {
            return Ok(self.math_tokens(nodes)?.0);
        };
        let given = self
            .p
            .rd
            .module_attr(&self.p.ar, rt, re)
            .filter(|&(_, a)| d.attr_children(a).contains(&first));
        let scope = match given {
            Some(_) => self.p.rd.module_attr_scope(&self.p.ar, rt, re),
            None => self.p.rd.child_scope(rt, re),
        };
        let (mut toks, _) = (self.p.rd).math_tokens(&mut self.p.ar, rt, scope, nodes)?;
        if up > 0 {
            for tok in &mut toks {
                if let Token::Cell(q) = tok {
                    let mut plan = self.p.ar.refs[q.index()].clone();
                    plan.hops += up;
                    *q = self.p.ar.push_ref(plan);
                }
            }
        }
        Ok(toks)
    }

    /// An expression as a source: lowered to numeric operators when it is
    /// numeric, else symbolic.
    pub(crate) fn plan_expr(&mut self, id: ExprId) -> Source {
        self.p.rd.plan_from_expr(&self.p.ar, id)
    }

    /// `source`, planned of the text `id`: a number written as more than a
    /// decimal, `1/3`, has its exact number beside it (ADR 0141).
    pub(crate) fn exact_entry(&mut self, source: Source, id: ExprId) -> Source {
        match self.source_text(&Source::math(id)) {
            Some(text) => self.p.rd.exact_text(&mut self.p.ar, source, &text),
            None => source,
        }
    }

    /// Whether math text `id` has no free symbols, so the build lowers it
    /// to numbers.
    pub(crate) fn expr_is_numeric(&self, id: ExprId) -> bool {
        self.p.ar.arena.is_numeric(id)
    }

    /// Whether math text `id` is a number once `i` is read as the
    /// imaginary unit (`i^2`), which only the engine evaluates.
    pub(crate) fn expr_is_complex(&self, id: ExprId) -> bool {
        self.p.ar.arena.is_complex(id)
    }

    /// Math text `id` that is one reference naming, whole, a component
    /// with no value a math reads (`<math>$ion</math>`): a warning at it,
    /// and it names nothing, the blank (VALUES-1.3, #4513), as a
    /// `<number>` or a `<boolean>` reads one.
    pub(crate) fn blank_valueless_leaf(&mut self, id: ExprId) {
        let Expr::Cell(p) = *self.p.ar.arena.get(id) else {
            return;
        };
        let what = self.component_type().tag();
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return;
        }
        let Some(ty) = self
            .p
            .rd
            .ref_target_type(&self.p.ar, self.t, p)
            .ok()
            .flatten()
        else {
            return;
        };
        if self.read_as_its_equation(p) {
            return;
        }
        // What a math, a number or an integer reads no value of, as one
        // with none (VALUES-1.3, #4513): a label's text, and a function's
        // formula, which a number is not.
        let reads_a_number = matches!(what, "number" | "integer");
        let label = matches!(what, "math" | "number" | "integer")
            && (self.p.rd)
                .names_what_shows_its_text(&self.p.ar, self.t, p)
                .is_some();
        let function = reads_a_number && ty.plays(crate::components::Role::Function);
        if !crate::components::values::boolean::valueless_in_math(ty) && !label && !function {
            return;
        }
        let shown = self.ref_shown(p);
        let message = format!(
            "{shown} is a <{}>, which has no value a <{what}> can read. To read one of its properties, name it, as {shown}.prop",
            ty.tag()
        );
        self.type_mix(Some(p), &message);
        let plan = self.p.ar.ref_mut(p);
        plan.steps = vec![Step::Nothing];
        plan.hops = 0;
    }

    /// Whether math text `id` reads no cell: written alone, with no
    /// reference.
    pub(crate) fn expr_reads_nothing(&self, id: ExprId) -> bool {
        self.p.ar.arena.no_cells(id)
    }

    /// Whether one of `nodes` is an element written there of a type `is`
    /// says: an input, drawn where it is written, which stands for no value
    /// (a `<cell>` holding a `<mathInput>`, REFERENCES-1.11).
    pub(crate) fn holds_any_of(
        &self,
        nodes: &[NodeId],
        is: impl Fn(ComponentType) -> bool,
    ) -> bool {
        let d = self.p.rd.dast;
        nodes.iter().any(|&n| {
            d.kind(n) == crate::dast::NodeKind::Element
                && ComponentType::from_tag(d.str(n)).is_some_and(&is)
        })
    }

    /// For a `<cell>` that extends a place of a spreadsheet's grid, the
    /// reference to that place's text, its content.
    pub(crate) fn place_text(&self) -> Option<RefId> {
        self.p.place_texts.get(&(self.t, self.e)).copied()
    }

    /// Whether content `nodes` are the element's own, written in it, not
    /// what a copy or an extend takes of its source's: what is said of
    /// them is said at the source (#4855).
    pub(crate) fn writes_these(&self, nodes: &[NodeId]) -> bool {
        let node = self.node();
        node != NodeId::NONE && (nodes.iter()).all(|n| self.p.rd.dast.children(node).contains(n))
    }

    /// Whether the element is written with a `name`, or isn't written: a
    /// reference may then read an entry of it.
    pub(crate) fn has_a_name(&self) -> bool {
        let node = self.node();
        node == NodeId::NONE || self.p.rd.dast.attr_peek(node, "name").is_some()
    }

    /// Whether a graph above the element may draw and drag what it makes,
    /// or a reference names an `anchor`: else where it is drawn costs no
    /// state, as an anchor's doesn't (ADR 0019, 0047).
    pub(crate) fn draws_in_graph(&self) -> bool {
        self.p.anchor_named || self.p.rd.under_graph(self.t, self.e)
    }

    /// Whether a reference to a property or an entry (`$m.value`, `$l[2]`)
    /// makes a value whose place the element, a graph, keeps.
    pub(crate) fn keeps_a_value_s_place(&self) -> bool {
        self.p.rd.keeps_a_value_s_place(self.t, self.e)
    }

    /// Whether the element's children as written are spaces or line
    /// breaks alone, one at least (`<text>   </text>`, VALUES-2.10).
    pub(crate) fn writes_only_spaces(&self) -> bool {
        let node = self.node();
        let d = self.p.rd.dast;
        node != NodeId::NONE
            && !d.children(node).is_empty()
            && d.children(node).iter().all(|&c| {
                d.kind(c) == NodeKind::Text && !d.str(c).is_empty() && d.str(c).trim().is_empty()
            })
    }

    /// The children written at `member`, a member the element plans, else
    /// at the element, blanks left out: what a container's value props read
    /// as its content (a `<cell>`'s `text`, `math`). None written for a
    /// clone.
    pub(crate) fn content_nodes_of(&self, member: Option<NodeId>) -> Vec<NodeId> {
        let node = member.unwrap_or_else(|| self.node());
        if node == NodeId::NONE {
            return Vec::new();
        }
        let rd = &self.p.rd;
        rd.dast
            .children(node)
            .iter()
            .copied()
            .filter(|&c| !rd.is_blank(c))
            .collect()
    }

    /// The element's `draggable`: `own`, as its record reads it, where it
    /// writes one; else the nearest container's that does, nearest winning
    /// (INHERITANCE-1.5, #3214), a constant; else `own`, the default. A
    /// container's written with a reference is refused: no element of it
    /// would follow the reference.
    /// One that names a conditional is the container's while that shows
    /// nothing (#5716).
    pub(crate) fn draggable(&mut self, own: Source) -> Result<Source> {
        let shown = match &own {
            _ if self.written_attr_nodes("draggable").is_none() => None,
            Source::Flow(Flow::Op(op, args)) if matches!(**op, OpSpec::NanTo) => Some(args[0]),
            _ => return Ok(own),
        };
        let rd = &self.p.rd;
        let Some((at, ae, _)) = rd.enclosing_row(self.t, self.e) else {
            return Ok(own);
        };
        let Some(giver) = rd.nearest_attr(at, ae, "draggable", true) else {
            return Ok(own);
        };
        let tag = giver.row.component_type.tag();
        let node = giver.case.unwrap_or(giver.row.node);
        // What is inside a constraint is only where to go, never drawn: no
        // dragging applies to it (point.constraints, #5222).
        if in_constraint(rd.dast, node, self.node()) {
            return Ok(own);
        }
        match rd.attr_text(giver.attr) {
            Some(_) => {
                let v = f64::from(u8::from(rd.attr_flag(node, "draggable")));
                Ok(match shown {
                    Some(own) => Source::op(OpSpec::NanTo, vec![own, Arg::Const(v)]),
                    None => Source::constant(v),
                })
            }
            None if shown.is_some() => Ok(own),
            None => Err(Error::Unsupported(format!(
                "'draggable' written with a reference on a <{tag}>: write it on each object it should hold"
            ))),
        }
    }

    /// The attribute's `source`, or `default` while the conditional it
    /// names shows nothing ([`SourceReader::or_default`]).
    pub(crate) fn or_default(&mut self, source: Option<Source>, default: Arg) -> Option<Source> {
        let t = self.t;
        source.map(|s| self.p.rd.or_default(&mut self.p.ar, t, s, default))
    }

    /// The nodes of attribute `name` as the element writes it, or None.
    /// The text `nodes` write, when every one of them is text.
    pub(crate) fn written_text(&self, nodes: &[NodeId]) -> Option<String> {
        let d = self.p.rd.dast;
        let mut out = String::new();
        for &n in nodes {
            if d.kind(n) != NodeKind::Text {
                return None;
            }
            out.push_str(d.str(n));
        }
        Some(out)
    }

    /// The nodes of attribute `name` when it is written as a condition: a
    /// comparison (`$animal=cat`) or logic (`$t and not $f`), which reads
    /// as the boolean it is, 1 or 0 (a credit, #3759).
    pub(crate) fn condition_attr_nodes(&self, name: &str) -> Option<Vec<NodeId>> {
        let nodes = self.written_attr_nodes(name)?;
        let d = self.p.rd.dast;
        nodes
            .iter()
            .any(|&n| d.kind(n) == NodeKind::Text && reads_as_condition(d.str(n)))
            .then_some(nodes)
    }

    /// Whether attribute `name` is written as one tuple of several entries,
    /// `(2, 3)` or `($a, $b)`, a reference or an element in it standing
    /// for one value (LISTS-1.7: a tuple is one input, #4759).
    pub(crate) fn attr_written_tuple(&self, name: &str) -> bool {
        let Some(nodes) = self.written_attr_nodes(name) else {
            return false;
        };
        let d = self.p.rd.dast;
        let mut text = String::new();
        for &n in &nodes {
            match d.kind(n) {
                NodeKind::Text => text.push_str(d.str(n)),
                NodeKind::Macro | NodeKind::Element => text.push('$'),
                NodeKind::Other => {}
            }
        }
        let text = text.trim();
        let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) else {
            return false;
        };
        // One bracket pair around it all, with a comma at its top level.
        let mut depth = 0i32;
        let mut comma = false;
        for c in inner.chars() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => comma = true,
                _ => {}
            }
            if depth < 0 {
                return false;
            }
        }
        depth == 0 && comma
    }

    /// The live count (`numItems`) of the element of its own type that
    /// this one, writing no `attr` of its own, extends or copies: a count
    /// its referent reads from a value, which this one's record holds as
    /// the error reading it met (a `copyWithState` of a sampler whose
    /// count a conditional gives, #3011).
    pub(crate) fn copied_live_count(&self, attr: &str) -> Option<Source> {
        if self.written_attr_nodes(attr).is_some() {
            return None;
        }
        let x = self.elem().extend?;
        let plan = &self.p.ar.refs[x.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let ty = self.elem().component_type;
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, x)?;
        if self.p.rd.referent_row(rt, re).component_type != ty {
            return None;
        }
        Some(Source::port_of(x, ty.prop_index("numItems")?))
    }

    /// The nodes of attribute `name` as written on the element itself.
    pub(crate) fn written_attr_nodes(&self, name: &str) -> Option<Vec<NodeId>> {
        let node = self.node();
        if node == NodeId::NONE {
            return None;
        }
        let d = self.p.rd.dast;
        d.attr_peek(node, name).map(|a| d.attr_children(a).to_vec())
    }

    /// Whether a reference in an attribute written `names` is a type mix
    /// already in error at it (VALUES-1.4).
    pub(crate) fn has_a_mix(&self, names: &[&str]) -> bool {
        (names.iter())
            .filter_map(|name| self.written_attr_nodes(name))
            .flatten()
            .any(|n| {
                (self.p.ar.warnings.iter()).any(|d| d.node == Some(n) && d.code == "doenet-w0203")
            })
    }

    /// The function reference `p`, an evaluation's, reads by its props
    /// alone, and its type: where `p` names a group of one or a conditional
    /// whose cases each hold one, that one; of any choice (`$s`, `$s.f`), the
    /// type its options or cases share. None for the type of anything that is
    /// no function named through a choice.
    pub(crate) fn function_chosen(&mut self, p: RefId) -> Result<(RefId, Option<ComponentType>)> {
        let rd = self.p.rd;
        let p = rd
            .stand_in_plan_each_case(&mut self.p.ar, self.t, p)
            .unwrap_or(p);
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return Ok((p, None));
        }
        let types = rd.chosen_types(&self.p.ar, self.t, p);
        let function = |ty: &ComponentType| ty.prop_index("evalExpr").is_some();
        let Some(&first) = types.first().filter(|_| types.iter().any(function)) else {
            return Ok((p, None));
        };
        if types.iter().any(|&ty| ty != first) {
            // Each is evaluated by props of its own type.
            let tags: std::collections::BTreeSet<_> = types.iter().map(|ty| ty.tag()).collect();
            let tags: Vec<String> = tags.into_iter().map(|t| format!("<{t}>")).collect();
            return Err(Error::Unsupported(format!(
                "an evaluation of a function that is {} by the choice made",
                tags.join(" or ")
            )));
        }
        self.p.ar.evaluated_refs.insert(p);
        Ok((p, Some(first)))
    }

    /// The type every case or option of the choice reference `p`'s path
    /// ends at holds there, where they share one (`$cc.n`, a line in each
    /// case): None where they differ, or `p` names through no choice.
    pub(crate) fn chosen_type(&self, p: RefId) -> Option<ComponentType> {
        let types = self.p.rd.chosen_types(&self.p.ar, self.t, p);
        let &first = types.first()?;
        types.iter().all(|&ty| ty == first).then_some(first)
    }

    /// The conditional with no else whose shown case reference `p`'s path
    /// ends in: while it shows none, `p` names nothing. None for any other.
    pub(crate) fn may_show_none(&mut self, p: RefId) -> Option<RefId> {
        let mut plan = self.p.ar.refs[p.index()].clone();
        let Some(Step::Iface(cid, _)) = plan.steps.pop() else {
            return None;
        };
        let def = self.p.rd.choice(cid);
        let no_else = def.reactive && def.conditions.iter().all(Option::is_some);
        plan.prop = None;
        (no_else && matches!(plan.steps.last(), Some(Step::Elem(_))))
            .then(|| self.p.ar.push_ref(plan))
    }

    /// Whether reference `p` is a `<conditionalContent>` whole that has no
    /// else, and so shows nothing while none of its conditions holds.
    pub(crate) fn names_a_conditional_without_else(&self, p: RefId) -> bool {
        self.conditional_named(p).is_some_and(|cid| {
            let conditions = &self.p.rd.choice(cid).conditions;
            conditions.iter().all(Option::is_some)
        })
    }

    /// The reference attribute `name` of the element holds, as written
    /// (`$r[2].n`), for a message: None when it holds none.
    pub(crate) fn attr_ref_written(&self, name: &str) -> Option<String> {
        let d = self.p.rd.dast;
        let a = d.attr_peek(self.node(), name)?;
        d.attr_children(a)
            .iter()
            .find(|&&n| d.kind(n) == NodeKind::Macro)
            .map(|&n| format!("${}", d.macro_written(n)))
    }

    /// Whether reference `p` names an element whole, with no property.
    pub(crate) fn ref_prop_is_none(&self, p: RefId) -> bool {
        self.p.ar.refs[p.index()].prop.is_none()
    }

    /// Whether the point or vector reference `p` names takes its
    /// coordinates from a value that can change (`coords="$mi"` of a
    /// `<mathInput>`, or of a `<math>`): its dimension is that value's
    /// (#5179).
    pub(crate) fn dims_from_a_value(&self, p: RefId) -> bool {
        let Some(row) = self.ref_written_row(p) else {
            return false;
        };
        let (rd, node) = (&self.p.rd, row.node);
        if node == NodeId::NONE {
            return false;
        }
        let d = rd.dast;
        ["coords", "displacement", "head", "tail"]
            .iter()
            .any(|name| {
                d.attr_peek(node, name).is_some_and(|a| {
                    (d.attr_children(a).iter()).any(|&n| d.kind(n) == NodeKind::Macro)
                })
            })
    }

    /// The entry `[k]` reference `p` names of a list written in it, as text,
    /// with fewer entries at load than `k`, and how many it has (#5179): an
    /// entry that is not there until the list grows. None for any other.
    pub(crate) fn ref_entry_past_end(&self, p: RefId) -> Option<(i64, usize)> {
        let plan = &self.p.ar.refs[p.index()];
        let rd = &self.p.rd;
        let d = rd.dast;
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        // The entry, or the one component it is.
        let ([Step::Elem(e), Step::Iter(index)]
        | [Step::Elem(e), Step::Iter(index), Step::Elem(_)]) = &plan.steps[..]
        else {
            return None;
        };
        let k = index.constant_value()?;
        let t = rd.template_up(self.t, plan.hops);
        let node = rd.referent_row(t, *e).node;
        if node == NodeId::NONE || d.str(node) != "list" {
            return None;
        }
        let mut text = String::new();
        for &c in d.children(node) {
            match d.kind(c) {
                NodeKind::Text => text.push_str(d.str(c)),
                _ => return None,
            }
        }
        // Entries at depth zero, white space between them.
        let (mut count, mut depth, mut inside) = (0usize, 0i32, false);
        for ch in text.chars() {
            match ch {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
            let space = ch.is_whitespace() && depth == 0;
            if !space && !inside {
                count += 1;
            }
            inside = !space;
        }
        (k > count as i64).then_some((k, count))
    }

    /// Whether what reference `p` names may not be shown at some time, as
    /// a value that can change decides (#5179, ACTIONS-1.5): it is in a
    /// conditional with no else whose condition reads a value, or in an
    /// iteration `[k]` of a repeat whose length a value gives, or past the
    /// length written. An action on it does nothing meanwhile.
    pub(crate) fn ref_may_be_hidden(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        let rd = &self.p.rd;
        let d = rd.dast;
        let literal = |a: Option<AttrId>| a.is_some_and(|a| rd.attr_text(a).is_some());
        let number = |node: NodeId, name: &str| {
            d.attr_peek(node, name)
                .and_then(|a| rd.attr_text(a))
                .and_then(|t| t.trim().parse::<f64>().ok())
        };
        let mut t = Some(rd.template_up(self.t, plan.hops));
        let mut prev: Option<ElemId> = None;
        for step in &plan.steps {
            match step {
                Step::Elem(e) => prev = Some(*e),
                Step::Iface(cid, _) => {
                    let def = rd.choice(*cid);
                    let no_else = def.conditions.iter().all(Option::is_some);
                    if def.reactive && no_else && !def.conditions.iter().all(|&c| literal(c)) {
                        return true;
                    }
                    return false;
                }
                Step::Iter(index) => {
                    let (Some(tt), Some(r), Some(k)) = (t, prev, index.constant_value()) else {
                        return false;
                    };
                    let node = rd.referent_row(tt, r).node;
                    if node == NodeId::NONE {
                        return false;
                    }
                    // A length a value gives; a sequence's ends and a
                    // repeat's `for` are taken as the DoenetML's count.
                    if !matches!(d.str(node), "repeat" | "repeatForSequence")
                        || d.attr_peek(node, "length").is_none()
                    {
                        return false;
                    }
                    let count = number(node, "length");
                    if count.is_none_or(|n| (k as f64) > n) {
                        return true;
                    }
                    // Into the repeat's template: a later step is not followed.
                    t = None;
                }
                _ => return false,
            }
        }
        false
    }

    /// How many inputs the function reference `p` names takes, where its
    /// DoenetML fixes it (LISTS-1.7, #4759): a `<function>` or a
    /// `<derivative>` written with no extend, copy or `derivVariables` and
    /// its content as text, its literal `numInputs`,
    /// else its `variables` (or `variable`) written as literal names, else
    /// one. None where a reference or a value may decide it, but for
    /// `variables` that are one reference (`variables="$v"`, #5354), to a
    /// text or a math written as one symbol or to an input of one value:
    /// one. And what gives it.
    pub(crate) fn referent_num_inputs(&self, p: RefId) -> Option<(usize, InputsGiven)> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let rd = &self.p.rd;
        let (rt, re) = rd.read_target(&self.p.ar, self.t, p)?;
        let row = rd.referent_row(rt, re);
        let node = row.node;
        if node == NodeId::NONE || !row.component_type.plays(crate::components::Role::Function) {
            return None;
        }
        let d = rd.dast;
        let written = |name: &str| d.attr_peek(node, name);
        // A derivative's `derivVariables` decide its inputs too.
        if ["extend", "copy", "derivVariables", "derivVariable"]
            .iter()
            .any(|a| written(a).is_some())
        {
            return None;
        }
        // Its content written as text alone: a reference or an element
        // there may bring its variables.
        if d.children(node)
            .iter()
            .any(|&c| d.kind(c) != NodeKind::Text)
        {
            return None;
        }
        let names = |a| {
            rd.attr_text(a).map(|t| {
                t.split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|s| !s.is_empty())
                    .count()
            })
        };
        // A count a value gives may change (#5383): none known here.
        if written("numInputs").is_some_and(|a| rd.attr_text(a).is_none()) {
            return None;
        }
        // A count written stands, with fewer variables named (#5206).
        let count = written("numInputs")
            .and_then(|a| rd.attr_text(a))
            .and_then(|t| crate::components::values::curve::whole_inputs(&t));
        match (count, written("variables").or(written("variable"))) {
            (Some(n), _) => Some((n, InputsGiven::Written)),
            (None, Some(a)) if rd.attr_text(a).is_some() => names(a)
                .filter(|&n| n > 0)
                .map(|n| (n, InputsGiven::Written)),
            (None, Some(a)) => {
                let m = rd.single_macro(a)?;
                let &[name] = d.macro_path(m) else {
                    return None;
                };
                let (hops, x) = rd.lookup(rt, row.name_scope, name).ok()??;
                let given = rd.referent_row(rd.template_up(rt, hops), x);
                if d.macro_has_index(m) || given.node == NodeId::NONE {
                    return None;
                }
                if given.component_type.response().is_some() {
                    let list = rd.is_list_input(&self.p.ar, rd.template_up(rt, hops), x);
                    return (!list).then_some((1, InputsGiven::ByReader));
                }
                let (text, _) = self.written_content_of(given)?;
                crate::components::values::curve::is_variable_name(text.trim())
                    .then_some((1, InputsGiven::ByReference))
            }
            (None, None) => Some((1, InputsGiven::Written)),
        }
    }

    /// The variables of the function reference `p` names, by name, where
    /// its DoenetML writes them (#2998): a `<function>` or a
    /// `<derivative>`'s literal `variables`, else, where it writes none
    /// and holds one reference alone, that referent's, followed. None
    /// where a reference, a value or nothing written decides them.
    pub(crate) fn referent_variables(&self, p: RefId) -> Option<Vec<String>> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
        self.p.rd.written_function_variables(rt, re)
    }

    /// How the number reference `p` names shows its digits, when the
    /// element it names writes `displayDecimals` or `displayDigits` as a
    /// literal (VALUES-2.1: a whole-content reference keeps its source's
    /// display): the operator that rounds it so, and the count.
    pub(crate) fn referent_rounding(&self, p: RefId) -> Option<(OpSpec, f64)> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let rd = &self.p.rd;
        let (rt, re) = rd.read_target(&self.p.ar, self.t, p)?;
        let node = rd.referent_row(rt, re).node;
        if node == NodeId::NONE {
            return None;
        }
        let literal = |name: &str| {
            let text = rd
                .dast
                .attr_peek(node, name)
                .and_then(|a| rd.attr_text(a))?;
            text.trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.fract() == 0.0 && *n >= 0.0)
        };
        if let Some(n) = literal("displayDecimals") {
            return Some((OpSpec::RoundDecimals, n));
        }
        literal("displayDigits")
            .filter(|&n| n >= 1.0)
            .map(|n| (OpSpec::RoundDigits, n))
    }

    /// Reference `p` read as the text its referent shows, its `text`,
    /// where it names a whole component of math or a number, rounded as
    /// its display settings, written or not, ask (`0.123` for
    /// `0.123456789`, `<math displayDigits="2">`'s two digits): what a
    /// `<text>` of it shows, as the current core's text reads a math's
    /// `text` (INHERITANCE-1.8, #3582); or names
    /// notation read as its math, whose own text is shown (an `<m>`,
    /// #4267). None for any other reference, read as its value.
    pub(crate) fn referent_display_text(&mut self, p: RefId) -> Option<RefId> {
        let plan = &self.p.ar.refs[p.index()];
        if !plan.entries.is_empty() {
            return None;
        }
        let plan_prop_none = plan.prop.is_none();
        // A number's math keeps its display settings (PROPERTIES-1.1):
        // `$n.math` and `$n.value` are shown as `$n` is.
        let p = match plan.prop {
            None => p,
            Some(rp) if matches!(&*rp.name(), "math" | "value") => {
                let mut owner = plan.clone();
                owner.prop = None;
                self.p.ar.push_ref(owner)
            }
            Some(_) => return None,
        };
        let rd = &self.p.rd;
        let (rt, re) = rd.read_target(&self.p.ar, self.t, p)?;
        let row = rd.referent_row(rt, re);
        let ty = row.component_type;
        if row.node == NodeId::NONE || ty.resolve_prop("text").is_none() {
            return None;
        }
        // A math prop is its owner's text only where the owner has display
        // settings (a number's): a text's math (`$pluralize.math`) is its
        // own.
        if !plan_prop_none && ty.prop_index("displayDigits").is_none() {
            return None;
        }
        // Notation read as its math (an `<m>`) shows its own text, the
        // text of its math (#4267).
        let notation = matches!(
            ty.typing().and_then(|t| t.stands_in),
            Some(crate::components::types::StandsIn::Shows { prop: "math", .. })
        );
        if notation && plan_prop_none {
            return self.with_prop(p, "text").ok();
        }
        let shown = shown_text(ty)?;
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = Some(shown);
        plan.display = RefDisplay::Prop(Box::new(plan.display), "text");
        Some(self.p.ar.push_ref(plan))
    }

    /// The kind of the entry `p` names in a list that orders its operands
    /// ([`Planning::operands_kind`]).
    pub(crate) fn operands_kind(&mut self, p: RefId) -> Option<ValueKind> {
        self.p.operands_kind(self.t, p)
    }

    /// Reference `p`, or, where it names a group of one or a pick of one,
    /// what that holds.
    pub(crate) fn through_groups_of_one(&mut self, p: RefId) -> RefId {
        let q = (self.p.rd.through_groups_of_one(&mut self.p.ar, self.t, p)).unwrap_or(p);
        // A select a group holds: its pick, as a reference to it names.
        let q = self.pick_of(q).unwrap_or(q);
        (self.p.rd.through_picks_of_one(&mut self.p.ar, self.t, q)).unwrap_or(q)
    }

    /// [`SourceReader::pick_of`](crate::compile::read::SourceReader::pick_of), from
    /// the element planned.
    fn pick_of(&mut self, p: RefId) -> Option<RefId> {
        self.p.rd.pick_of(&mut self.p.ar, self.t, p)
    }

    /// Whose display settings the value `p` names shows by in a text
    /// ([`Planning::shown_by`]); None for the usual ones. And what the
    /// containers around it write, where those say nothing (#3214).
    pub(crate) fn shown_by(
        &mut self,
        p: RefId,
    ) -> (
        Option<super::ShownBy>,
        Option<crate::document::Around<RefId>>,
    ) {
        let by = self.p.shown_by(self.t, p);
        (by, self.p.settings_around_named(self.t, p))
    }

    /// The display settings the math `p` names holds, by which a number
    /// read from it is rounded; None for what is no math.
    pub(crate) fn math_settings(&mut self, p: RefId) -> Option<[Option<super::Setting>; 6]> {
        if self.entry_kind(&ListEntry::Ref(p)) != Some(ValueKind::Math) {
            return None;
        }
        let ty = self.reference_type(p).ok()??;
        Some(self.p.settings_held(p, ty))
    }

    /// Whether `p` names a property of what has no value of its own (a
    /// point's `x`), not a component's value.
    pub(crate) fn names_a_part(&self, p: RefId) -> bool {
        self.p.ar.refs[p.index()]
            .prop
            .is_some_and(|rp| rp.of.prop_index("value").is_none())
    }

    /// Whether reference `p` names a list written `displayWithCommas="false"`
    /// (or `asList="false"`), whose items a text holds with nothing between
    /// them (LISTS-1.1, #4311), as the view shows them.
    pub(crate) fn referent_without_commas(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let rd = &self.p.rd;
        let Some((rt, re)) = rd.read_target(&self.p.ar, self.t, p) else {
            return false;
        };
        let node = rd.referent_row(rt, re).node;
        node != NodeId::NONE
            && rd
                .dast
                .attr_peek(node, "displayWithCommas")
                .and_then(|a| rd.attr_text(a))
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"))
    }

    /// The references in `nodes`, the element's content, by their place
    /// among them, that its `referencesAreFunctionSymbols` names, as a
    /// `<math>`'s (`Outline::ref_functions`, #2986): each one written as
    /// one of the references listed. None when it writes none. With no
    /// `nodes`, its children's.
    pub(crate) fn ref_function_symbols(&self, nodes: &[NodeId]) -> Vec<u32> {
        let node = self.node();
        let d = self.p.rd.dast;
        if node == NodeId::NONE {
            return Vec::new();
        }
        let nodes = if nodes.is_empty() {
            d.children(node)
        } else {
            nodes
        };
        d.attr(node, "referencesAreFunctionSymbols")
            .map_or_else(Vec::new, |a| self.p.rd.references_listed(a, nodes))
    }

    /// The text attribute `name` holds as it reads the element's math
    /// text: as written on it, else on the operator over math it is
    /// written in, and so on out (`over_math::gives_math_read`), as the
    /// current core's maths fall back to their parent's `splitSymbols`,
    /// `functionSymbols` and `parseScientificNotation`.
    pub(crate) fn operator_attr_text(&self, name: &str) -> Option<String> {
        use crate::components::operators::over_math;
        // `functionSymbols` is no attribute of a tag that computes with
        // maths (#5898).
        let takes = |ty| name != "functionSymbols" || !over_math::computes_with_maths(ty);
        if takes(self.component_type())
            && let Some(text) = self.written_attr_text(name)
        {
            return Some(text);
        }
        let rd = &self.p.rd;
        // In a copy, as the copy's containers read it.
        let ((mut t, mut e), placed) = self.p.sits(self.t, self.e);
        while let Some((at, ae, row)) = rd.enclosing_row(t, e) {
            if !over_math::gives_math_read(row.component_type)
                || row.node == NodeId::NONE && !placed
            {
                return None;
            }
            let writers = match placed {
                true => self.p.settings_writers(at, ae),
                false => vec![row.node],
            };
            if takes(row.component_type)
                && let Some(text) = (writers.into_iter())
                    .find_map(|node| rd.dast.attr_peek(node, name))
                    .and_then(|a| rd.attr_text(a))
            {
                return Some(text);
            }
            (t, e) = (at, ae);
        }
        None
    }

    /// The text attribute `name` holds as the element writes it, when it
    /// is text alone.
    /// Attribute `name` as written, references and all (`$R.width`), in
    /// [`Dast::source`](crate::dast::Dast::source)'s spelling.
    pub(crate) fn written_attr_source(&self, name: &str) -> Option<String> {
        let d = self.p.rd.dast;
        let nodes = self.written_attr_nodes(name)?;
        Some(d.source(&nodes))
    }

    pub(crate) fn written_attr_text(&self, name: &str) -> Option<String> {
        let node = self.node();
        if node == NodeId::NONE {
            return None;
        }
        let rd = &self.p.rd;
        rd.dast.attr_peek(node, name).and_then(|a| rd.attr_text(a))
    }

    /// The text the input that `p` names starts at: its `prefill`,
    /// `prefillLatex` or `value` as written, empty when it writes none.
    /// None where that is not known at compile: one bound to a value
    /// (`bindValueTo`), one written nowhere, or one `p` doesn't name.
    pub(crate) fn input_start_text(&mut self, p: RefId) -> Option<String> {
        let ty = self.reference_type(p).ok().flatten();
        let rd = &self.p.rd;
        let (t, e) = rd.read_target(&self.p.ar, self.t, p)?;
        let node = rd.referent_row(t, e).node;
        if node == NodeId::NONE || rd.dast.attr_peek(node, "bindValueTo").is_some() {
            return None;
        }
        // A slider starts at its initialValue, else its first value.
        let written = |name: &str| {
            rd.dast
                .attr_peek(node, name)
                .map(|a| rd.attr_text(a).unwrap_or_else(|| "$".into()))
        };
        if let Some(start) =
            ty.and_then(|ty| crate::components::inputs::slider::start_text(ty, written))
        {
            return Some(start);
        }
        match ["prefill", "prefillLatex", "value"]
            .iter()
            .find_map(|name| rd.dast.attr_peek(node, name))
        {
            Some(a) => rd.attr_text(a),
            None => Some(String::new()),
        }
    }

    /// The text the element that `p` names writes: an input's prefill,
    /// else its content, where that is text alone.
    pub(crate) fn text_written_at(&self, p: RefId) -> Option<String> {
        self.text_written_at_from(self.t, p)
    }

    /// [`Self::text_written_at`], with `p` read from template `from`.
    fn text_written_at_from(&self, from: TemplateId, p: RefId) -> Option<String> {
        let rd = &self.p.rd;
        let (t, e) = rd.read_target(&self.p.ar, from, p)?;
        let node = rd.referent_row(t, e).node;
        if node == NodeId::NONE {
            return None;
        }
        match ["prefill", "prefillLatex"]
            .iter()
            .find_map(|name| rd.dast.attr_peek(node, name))
        {
            Some(a) => rd.attr_text(a),
            None => self.written_text(rd.dast.children(node)),
        }
    }

    /// Whether the brackets in the element's own text, or in that of its
    /// attribute `name`, don't balance, so they are ignored: a piece they
    /// leave unreadable is a blank, with nothing more said than the lint
    /// does (LISTS-1.6, #4691).
    pub(crate) fn brackets_ignored(&self, name: Option<&str>) -> bool {
        use crate::components::values::list::brackets_ignored;
        let node = self.node();
        let d = self.p.rd.dast;
        match name {
            Some(name) => self
                .written_attr_nodes(name)
                .is_some_and(|nodes| brackets_ignored(d, &nodes)),
            None => node != NodeId::NONE && brackets_ignored(d, d.children(node)),
        }
    }

    /// Whether attribute `name`, which takes a number, is written as
    /// literal text that is no number and no constant (`abc`): then it
    /// is an error at the attribute, boxing nothing, and the planner reads
    /// it as not written (DIAGNOSTICS-2.8, #3072). Text written empty is
    /// left to the planner.
    pub(crate) fn literal_not_a_number(&mut self, name: &str) -> bool {
        match self.no_number_written(name) {
            None => false,
            Some((attr, text)) => {
                self.error_not_boxing(&Error::BadNumber { attr, text });
                true
            }
        }
    }

    /// Attribute `name` as it is written and its text, when that is
    /// literal and neither a number nor a constant.
    pub(crate) fn no_number_written(&self, name: &str) -> Option<(String, String)> {
        let node = self.node();
        if node == NodeId::NONE {
            return None;
        }
        let rd = &self.p.rd;
        let a = rd.dast.attr_peek(node, name)?;
        let text = rd.attr_text(a)?;
        let t = text.trim();
        let number = t.is_empty()
            || super::display::constant_math(t).is_some_and(|v| !v.is_nan())
            || crate::compile::read::scientific_literal(t).is_some();
        (!number).then(|| (rd.dast.attr_name(a).to_string(), t.to_string()))
    }

    /// The text child `k` of the element holds, white space collapsed as
    /// shown, when it is text alone and it writes no `hide`: None when a
    /// reference or an element is among its children.
    pub(crate) fn child_literal_text(&self, k: ElemId) -> Option<String> {
        let d = self.p.rd.dast;
        let node = self.p.rd.owned_row(self.t, self.e, k).node;
        if node == NodeId::NONE || d.attr_peek(node, "hide").is_some() {
            return None;
        }
        let text: String = d
            .children(node)
            .iter()
            .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
            .collect::<Option<String>>()?;
        Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    /// The `<function>`s written in a child reached by
    /// [`Self::children_through`], or the child itself when `itself`, each
    /// as its text, when it is text alone, and attribute `name`'s text
    /// for each of `attrs` it writes as text alone.
    pub(crate) fn inner_functions(
        &self,
        child: &Inner,
        itself: bool,
        attrs: &[&str],
    ) -> Vec<(Option<String>, Vec<Option<String>>)> {
        let rd = &self.p.rd;
        let d = rd.dast;
        let node = rd.owned_row(self.t, self.e, child.0).node;
        if node == NodeId::NONE {
            return Vec::new();
        }
        let nodes: Vec<NodeId> = if itself {
            vec![node]
        } else {
            (d.children(node).iter().copied())
                .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "function")
                .collect()
        };
        nodes
            .into_iter()
            .map(|n| {
                let text = d
                    .children(n)
                    .iter()
                    .map(|&k| (d.kind(k) == NodeKind::Text).then(|| d.str(k)))
                    .collect::<Option<String>>();
                let written = attrs
                    .iter()
                    .map(|a| d.attr_peek(n, a).and_then(|a| rd.attr_text(a)))
                    .collect();
                (text, written)
            })
            .collect()
    }

    /// The text of `nodes`, an attribute's children, when they are text
    /// alone (`domain="5"`, `domain=""`): None when a reference or an
    /// element is among them.
    pub(crate) fn literal_text(&self, nodes: &[NodeId]) -> Option<String> {
        let d = self.p.rd.dast;
        nodes
            .iter()
            .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
            .collect()
    }

    /// The literal text of attribute `name` of the answer the element is a
    /// child of, which an input that writes none of its own takes
    /// (`splitSymbols`, #3740).
    pub(crate) fn answer_setting(&self, name: &str) -> Option<String> {
        let (_, _, row) = self.p.rd.enclosing_row(self.t, self.e)?;
        if !row.component_type.takes_submissions() || row.node == NodeId::NONE {
            return None;
        }
        let a = self.p.rd.dast.attr(row.node, name)?;
        self.p.rd.attr_text(a)
    }

    /// The variable the `<curve>` that a function is written in gives its
    /// functions: its `variable`, as text (#5263).
    pub(crate) fn variable_from_curve(&self) -> Option<String> {
        let (_, _, row) = self.p.rd.enclosing_row(self.t, self.e)?;
        if !row.component_type.draws_functions_written_in_it() || row.node == NodeId::NONE {
            return None;
        }
        let a = self.p.rd.dast.attr(row.node, "variable")?;
        Some(self.p.rd.attr_text(a)?.trim().to_string())
    }

    /// Whether the element's parent writes flag `name` on (`<row header>`):
    /// presentation as written (ADR 0089), which a child's prop may read.
    pub(crate) fn parent_flag(&self, name: &str) -> bool {
        self.p
            .rd
            .enclosing_row(self.t, self.e)
            .map(|(_, _, row)| row.node)
            .filter(|&n| n != NodeId::NONE)
            .is_some_and(|n| self.p.rd.attr_flag(n, name))
    }

    /// The nodes of attribute `name` as the element's parent writes it.
    pub(crate) fn parent_attr_nodes(&self, name: &str) -> Option<Vec<NodeId>> {
        let (_, _, row) = self.p.rd.enclosing_row(self.t, self.e)?;
        let d = self.p.rd.dast;
        let node = Some(row.node).filter(|&n| n != NodeId::NONE)?;
        Some(d.attr_children(d.attr(node, name)?).to_vec())
    }

    /// Whether an element above the element, in its template or around
    /// it, is of a type `which` accepts: where it sits as written, no
    /// dependency (a `<cell>` in a `<spreadsheet>`, ADR 0134).
    pub(crate) fn within(&self, which: impl Fn(ComponentType) -> bool) -> bool {
        let (mut t, mut e) = (self.t, self.e);
        for _ in 0..256 {
            let Some((at, ae, row)) = self.p.rd.enclosing_row(t, e) else {
                return false;
            };
            if which(row.component_type) {
                return true;
            }
            (t, e) = (at, ae);
        }
        false
    }

    /// The element's content read as math: its one element child's value
    /// when that is all it holds, else its text and references as math
    /// text. None when it holds nothing, what it holds is no math, or it
    /// is one reference to a text, which a cell draws and no math reads
    /// (`$ci.choiceTexts`, CORE-REQUESTS row 121).
    pub(crate) fn content_math(&mut self, nodes: &[NodeId]) -> Option<ExprId> {
        let children = self.elem().children.clone();
        let mut elems = children.iter().filter_map(|c| match c {
            Child::Elem(k) => Some(*k),
            _ => None,
        });
        // White space around the one element is no content (a cell's
        // `<mathInput/>` on a line of its own).
        let d = self.p.rd.dast;
        let content: Vec<&Child> = children
            .iter()
            .filter(|c| !matches!(c, Child::Text(s) if d.strings.get(*s).trim().is_empty()))
            .collect();
        if let (Some(k), None) = (elems.next(), elems.next())
            && content.len() == 1
        {
            let ty = self.p.rd.owned_row(self.t, self.e, k).component_type;
            ty.def().default_prop?;
            let p = self.p.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(k)],
                None,
                RefDisplay::Spelled("(a child)".into()),
            ));
            let id = self.p.ar.arena.push(Expr::Cell(p));
            self.p.ar.sym_text.insert(id, SymText::Leaf(p));
            return Some(id);
        }
        if nodes.is_empty() {
            return None;
        }
        let scope = self.scope_for(nodes);
        if let [Child::Macro(id)] = content[..] {
            let (t, node) = (self.t, self.p.rd.ref_children(self.t)[id.index()].node);
            // Planned to read its type only, and let go.
            let n = self.p.ar.refs.len();
            let p = self.p.rd.plan_ref(&mut self.p.ar, t, scope, node).ok()?;
            // A text, or a list of texts, by the type its path gives.
            let text = match self.p.rd.ref_type(&self.p.ar, t, p) {
                crate::compile::read::Typed::Is(crate::components::PropType::ListOf(ty)) => {
                    crate::components::PropType::Is(ty).value_kind() == Some(ValueKind::Text)
                }
                crate::compile::read::Typed::Is(ty) => ty.value_kind() == Some(ValueKind::Text),
                _ => false,
            };
            self.p.ar.truncate_refs(n);
            if text {
                return None;
            }
        }
        self.nodes_math(nodes)
    }

    /// The nodes of an attribute read as math text with references in it
    /// (`bindValueTo="100-$a"`). None when they hold nothing or no math.
    /// The element's own children are no part of it: a label, a short
    /// description.
    pub(crate) fn nodes_math(&mut self, nodes: &[NodeId]) -> Option<ExprId> {
        if nodes.is_empty() {
            return None;
        }
        let scope = self.scope_for(nodes);
        self.p
            .rd
            .plan_math(&mut self.p.ar, self.t, scope, nodes)
            .ok()
    }

    /// Math text tokenized, its `$ref`s not yet planned: to read its
    /// shape before parsing it once (`sym_math`).
    pub(crate) fn math_text(&self, nodes: &[NodeId]) -> Result<MathText> {
        self.p.rd.math_text(nodes)
    }

    /// Math text `nodes`, read as a `<math>`'s own text is (ADR 0083):
    /// what the tokenizer does not read (`x ∈ R`) is the engine's to read.
    /// An expression that may be symbolic.
    pub(crate) fn lenient_math(&mut self, nodes: &[NodeId]) -> Result<ExprId> {
        let mt = self
            .p
            .rd
            .own_math_text(nodes, crate::compile::ir::MathRead::default())?;
        self.sym_math(nodes, &mt)
    }

    /// [`Self::math_text`] of a function's formula. One that can't be read
    /// is what a `<math>` of it is, with its warning, at the element: a
    /// blank where an operator has nothing on one side (`x^`), and one in
    /// place of what is no math (`x+(`) (function.formula).
    pub(crate) fn formula_text(&mut self, nodes: &[NodeId]) -> Result<MathText> {
        let strict = self.math_text(nodes);
        match &strict {
            Ok(mt) => {
                let mut scratch = super::expr::Arena::default();
                if super::lower::parse(mt.tokens(), &mut scratch).is_ok()
                    || self.sym_math(nodes, mt).is_ok()
                {
                    return strict;
                }
            }
            Err(Error::BadMath { .. }) => {}
            Err(_) => return strict,
        }
        let read = (self.p.rd).own_math_text(nodes, crate::compile::ir::MathRead::default())?;
        match self.sym_math(nodes, &read) {
            Err(error @ Error::BadMath { .. }) => {
                self.warn_with(error.code(), &error.to_string(), &error.args());
                Ok(MathText::default())
            }
            _ => {
                self.warn_of_missing_operand(nodes);
                Ok(read)
            }
        }
    }

    /// `f`, the math it plans read as one value, where a list outside
    /// brackets is a type mismatch (LISTS-1.7): an operator's on one.
    pub(crate) fn reading_one_value<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let was = std::mem::replace(&mut self.p.ar.one_value_math, true);
        let r = f(self);
        self.p.ar.one_value_math = was;
        r
    }

    /// Math text `nodes` read with `opts`, as a `<math>`'s own text is
    /// read with them (a math input's prefill, #2996): what the build's
    /// parse can't hold is the engine's to read when the document loads.
    pub(crate) fn math_read_with(
        &mut self,
        nodes: &[NodeId],
        opts: crate::sym::ParseOpts,
    ) -> Result<ExprId> {
        let read = crate::compile::ir::MathRead {
            opts: (!opts.is_default()).then_some(opts),
        };
        let mt = self.p.rd.own_math_text(nodes, read)?;
        self.sym_math(nodes, &mt)
    }

    /// Math text `mt` of `nodes` as an expression that may be symbolic,
    /// its text kept for the symbolic engine.
    pub(crate) fn sym_math(&mut self, nodes: &[NodeId], mt: &MathText) -> Result<ExprId> {
        let scope = self.scope_for(nodes);
        self.p.rd.parse_math_text(&mut self.p.ar, self.t, scope, mt)
    }

    /// An equation linear in `vx` and `vy`, `a vx + b vy + c = 0`, as sources
    /// of `[a, b, c]`; one with symbols of its own (`y = m x + b`), or that
    /// is not linear in them, says so.
    /// A referenced `<math>` carrying the variables is inlined first, so
    /// `$m = y` with `$m` standing for `2x` is linear. Math that is not
    /// one equation is an error.
    pub(crate) fn linear_equation(
        &mut self,
        nodes: &[NodeId],
        vx: &str,
        vy: &str,
    ) -> Result<LineEquation> {
        let (t, e) = (self.t, self.e);
        let (toks, src) = self.math_tokens(nodes)?;
        let c = &mut *self.p;
        let sides = super::expr::split_top(&toks, &Token::Eq);
        if sides.len() != 2 {
            return Err(Error::BadMath {
                text: src.text(c.rd.dast),
                reason: "a line equation needs one '='".into(),
            });
        }
        let (lhs, rhs) = (
            c.rd.parse_tokens(&mut c.ar, &sides[0], src)?,
            c.rd.parse_tokens(&mut c.ar, &sides[1], src)?,
        );
        // Everything moved to the left (`lhs - rhs`), as the current core
        // reads the equation written; a zero side orients to the other, so
        // `0 = a x + b y + c`, the form a line's equation is written in,
        // keeps its coefficients.
        let zero = |id| matches!(c.ar.arena.get(id), Expr::Num(v) if *v == 0.0);
        let diff = if zero(lhs) && !zero(rhs) {
            rhs
        } else {
            c.ar.arena.push(Expr::Sub(lhs, rhs))
        };
        let diff = c.inline_symbolic_maths(t, e, diff)?;
        let arena = &mut c.ar.arena;
        let numbers = super::expr::linear_coeffs(arena, diff, vx, vy, false);
        let symbolic = numbers.is_none();
        let Some([a, b, k]) =
            numbers.or_else(|| super::expr::linear_coeffs(arena, diff, vx, vy, true))
        else {
            return Ok(LineEquation::NoLine);
        };
        // One written with neither variable left (`1 = 2`, `x = x`) holds
        // nowhere or everywhere: no line (DIAGNOSTICS-2.2, #4164).
        let zero = |id| super::display::constant_expr(&c.ar.arena, id) == Some(0.0);
        if zero(a) && zero(b) {
            return Ok(LineEquation::NoLine);
        }
        if symbolic {
            return Ok(LineEquation::Symbolic);
        }
        let math = c.ar.arena.any_cell(diff, &|leaf| {
            matches!(*c.ar.arena.get(leaf), Expr::Cell(p) if c.rd.coord_may_be_math(&c.ar, t, p))
        });
        Ok(LineEquation::Coeffs {
            of: [a, b, k].map(|id| c.rd.plan_from_expr(&c.ar, id)),
            math,
        })
    }

    /// An equation whose math text is one reference and nothing else
    /// (`$equation`), its `=` in the value the reference names, read in
    /// the tick (ADR 0083, `SymKind::LineCoeffs`): as math cells, the
    /// expression the reference stands for (an alias of it, as a math of
    /// that reference alone is) and the symbols `vx` and `vy`. `None` for
    /// any other text.
    pub(crate) fn equation_value(
        &mut self,
        nodes: &[NodeId],
        vx: &str,
        vy: &str,
    ) -> Result<Option<[Source; 3]>> {
        let (toks, _) = self.math_tokens(nodes)?;
        let [Token::Cell(p)] = toks[..] else {
            return Ok(None);
        };
        let ar = &mut self.p.ar;
        let eq = ar.arena.push(Expr::Cell(p));
        ar.sym_text.insert(eq, SymText::Leaf(p));
        let mut symbol = |name: &str| {
            let id = ar.arena.push(Expr::Sym(name.to_string()));
            ar.sym_text.insert(id, SymText::Spelled(name.to_string()));
            Source::sym_expr(id, crate::program::Post::None)
        };
        let (x, y) = (symbol(vx), symbol(vy));
        Ok(Some([
            Source::sym_expr(eq, crate::program::Post::None),
            x,
            y,
        ]))
    }

    /// Whether a reference in the source has the part `name`
    /// (`$g.showBorder`): where none does, nothing sets a value of it.
    pub(crate) fn names_part(&self, name: &str) -> bool {
        self.p.rd.dast.mentions_part(name)
    }

    /// The canonical string id of `text`.
    pub(crate) fn intern(&mut self, text: &str) -> StrId {
        self.p.ar.intern_literal(self.p.rd.dast, text)
    }

    /// A condition over the element's content (comparisons and
    /// connectives, `=` compared under the element's compare attributes),
    /// in a hidden port of `wiring` holding 1 while it holds.
    /// A condition written as math text with references already planned
    /// (`!$p.open`, a boolean list's entry): its tokens, a
    /// [`Token::Cell`] per reference, as hidden ports of `wiring`.
    pub(crate) fn condition_of_tokens(
        &mut self,
        toks: &[Token],
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        let kinds = self.p.ref_kinds(self.t, toks);
        self.p.plan_condition_tokens(
            self.t,
            wiring,
            toks,
            MathSrc(&[]),
            super::condition::Compare::default(),
            kinds,
        )
    }

    /// The element's compare attributes ([`crate::components::COMPARE_ATTRS`])
    /// read where its content compares nothing (a `<boolean>` that is a
    /// literal or a reference): they change nothing there, as in the
    /// current core.
    pub(crate) fn compares_nothing(&self) {
        let node = self.node();
        if node == NodeId::NONE {
            return;
        }
        for name in crate::components::COMPARE_ATTRS {
            self.p.rd.dast.attr(node, name);
        }
    }

    /// The values written with commas on a side of a comparison of maths in
    /// `nodes`, which are no list (boolean.lists).
    pub(crate) fn commas_on_a_side(&mut self, nodes: &[NodeId]) -> Option<String> {
        let scope = self.scope_for(nodes);
        self.p.commas_on_a_side(self.t, scope, nodes)
    }

    pub(crate) fn condition(&mut self, nodes: &[NodeId], wiring: &mut ElemWiring) -> Result<Port> {
        let scope = self.scope_for(nodes);
        self.p
            .caps_live_items((self.t, self.e, scope), nodes, wiring)?;
        let mut compare = self
            .p
            .compare_attrs(self.t, scope, &self.extend_chain_nodes())?;
        compare.live_texts = Some(self.p.live_texts_at(self.node()));
        // Content that doesn't parse has that diagnostic alone.
        let planned = self
            .p
            .plan_condition_content(self.t, scope, nodes, compare, wiring)?;
        if let Some(text) = self.p.blank_in_condition(self.t, scope, nodes) {
            self.warn_of_blank(&text);
        }
        Ok(planned)
    }

    /// The element's node, then, along its chain of extends, each
    /// referent's, nearest first: a setting one link doesn't write is the
    /// next one's (REFERENCES-1.9, #3535).
    fn extend_chain_nodes(&self) -> Vec<NodeId> {
        self.chain_nodes_of(self.t, self.elem(), false)
    }

    /// [`Planning::word_of_text`].
    pub(crate) fn word_of_text(
        &mut self,
        wiring: &mut ElemWiring,
        p: RefId,
        choices: &'static [&'static str],
    ) -> Source {
        self.p.word_of_text(wiring, p, choices)
    }

    /// [`Planning::word_of_boolean`].
    pub(crate) fn word_of_boolean(
        &mut self,
        wiring: &mut ElemWiring,
        p: RefId,
        choices: &'static [&'static str],
    ) -> Option<Source> {
        self.p.word_of_boolean(wiring, p, choices)
    }

    /// Whether `fixed` is written on the element or on what it extends or
    /// copies, whose attributes are its own too (COPIES-1.1).
    pub(crate) fn fixed_written(&self) -> bool {
        self.chain_nodes_of(self.t, self.elem(), true)
            .iter()
            .any(|&n| self.p.rd.dast.attr_peek(n, "fixed").is_some())
    }

    /// Whether the element reference `p` names, or the nearest it extends
    /// that writes it, has attribute `name` written `false`. False where
    /// which element it names depends on a value.
    pub(crate) fn target_writes_false(&self, p: RefId, name: &str) -> bool {
        let rd = &self.p.rd;
        let d = rd.dast;
        rd.read_target(&self.p.ar, self.t, p)
            .and_then(|(rt, re)| {
                self.chain_nodes_of(rt, rd.referent_row(rt, re), false)
                    .into_iter()
                    .find_map(|n| d.attr_peek(n, name))
            })
            .and_then(|a| rd.attr_text(a))
            .is_some_and(|text| text.trim().eq_ignore_ascii_case("false"))
    }

    /// [`Self::extend_chain_nodes`], of element `row` of template `t`,
    /// through copies too with `copies`.
    fn chain_nodes_of<'e>(
        &'e self,
        mut t: TemplateId,
        mut row: &'e Elem,
        copies: bool,
    ) -> Vec<NodeId> {
        let rd = &self.p.rd;
        let mut nodes = vec![row.node];
        // So many steps, not nodes: one that extends itself adds none.
        for _ in 0..32 {
            if !copies && row.copy != crate::dast::CopyKind::Extend {
                break;
            }
            let Some((rt, re)) = (row.extend).and_then(|p| rd.read_target(&self.p.ar, t, p)) else {
                break;
            };
            row = rd.referent_row(rt, re);
            t = rt;
            if row.node != NodeId::NONE && !nodes.contains(&row.node) {
                nodes.push(row.node);
            }
        }
        nodes.retain(|&n| n != NodeId::NONE);
        nodes
    }

    /// An operator written with nothing on one side in content `nodes`
    /// (`2+ = 3`, `(1+, 2)`) is likely a typo: a warning at the element
    /// (#3509, DIAGNOSTICS-2.2).
    pub(crate) fn warn_of_missing_operand(&mut self, nodes: &[NodeId]) {
        if let Some(text) = self.dangling_text(nodes) {
            self.warn_of_blank(&text);
        }
    }

    /// The warning at the element that math `text` has an operator with
    /// nothing on one side.
    fn warn_of_blank(&mut self, text: &str) {
        self.warn_with(
            crate::compile::ir::expr::MISSING_OPERAND,
            &crate::compile::ir::expr::missing_operand(text),
            &[("text", text.trim().to_string())],
        );
    }

    /// The text of content `nodes`, when it has an operator written with
    /// nothing on one side ([`dangling_operator`]): an element or a
    /// reference among them stands for a term. None for text the
    /// tokenizer does not read.
    ///
    /// [`dangling_operator`]: crate::compile::ir::expr::dangling_operator
    fn dangling_text(&self, nodes: &[NodeId]) -> Option<String> {
        use crate::compile::ir::expr::{Token, dangling_operator, tokenize};
        use crate::dast::NodeKind;
        let d = self.p.rd.dast;
        let mut toks = Vec::new();
        let mut text = String::new();
        for &n in nodes {
            if d.kind(n) == NodeKind::Text {
                tokenize(d.str(n), &mut toks).ok()?;
                text.push_str(d.str(n));
            } else if matches!(d.kind(n), NodeKind::Element | NodeKind::Macro) {
                toks.push(Token::Ident("x".into()));
                text.push('…');
            }
        }
        dangling_operator(&toks).then_some(text)
    }

    /// Content `nodes`, text and references, read as a list's children
    /// are ([`ListPiece`]): an attribute that is a list (ACTIONS-1.4).
    pub(crate) fn list_pieces(&mut self, nodes: &[NodeId]) -> Result<Vec<ListPiece>> {
        let scope = self.scope_for(nodes);
        let tag = self.component_type().tag();
        self.p
            .rd
            .split_list_pieces(&mut self.p.ar, self.t, scope, tag, nodes, &mut |_, n| {
                Err(Error::Unsupported(format!(
                    "a <{}> in a value read as a list",
                    // The tag, for the message.
                    "element"
                )))
                .map(|_: ()| unreachable!("{n:?}"))
            })
    }

    /// The entries the children `pieces` of a list (or an operator)
    /// contribute, in order, at most `max` (ADR 0041, decision 9): each
    /// reference or element child naming a static sequence spliced into
    /// its entries, one naming an entry past such a list's end dropped,
    /// and math text with references inside its brackets parsed.
    pub(crate) fn list_entries(
        &mut self,
        pieces: Vec<ListPiece>,
        max: f64,
    ) -> Result<Vec<ListEntry>> {
        self.p.list_entries(self.t, self.e, pieces, max)
    }

    /// An operator's operands, references side by side among them split
    /// where they are no product (`Planning::split_joined`).
    pub(crate) fn split_joined(&self, pieces: Vec<ListPiece>) -> Vec<ListPiece> {
        self.p.split_joined(self.t, pieces)
    }

    /// What each list with no entries among an operator's children `pieces`
    /// is a list of: it adds no operand, but takes part in the one type they
    /// have (LISTS-1.8, #4396).
    pub(crate) fn empty_list_kinds(&mut self, pieces: &[ListPiece]) -> Vec<ValueKind> {
        use crate::components::EntryKind;
        let mut kinds = Vec::new();
        for piece in pieces {
            if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece
                && self.p.has_no_entries(self.t, p)
                && let Ok(Some(ty)) = self.reference_type(p)
            {
                kinds.extend(match ty.list_entry() {
                    Some(EntryKind::Point) => Some(ValueKind::Point),
                    Some(EntryKind::Number) => Some(ValueKind::Number),
                    Some(EntryKind::Math) => Some(ValueKind::Math),
                    Some(EntryKind::Text) => Some(ValueKind::Text),
                    Some(EntryKind::Boolean) => Some(ValueKind::Boolean),
                    Some(EntryKind::Any) | None => None,
                });
            }
        }
        kinds
    }

    /// The math the point or vector reference `p` names is, where that is
    /// all it is (`Planning::point_math`).
    pub(crate) fn point_math(&mut self, p: RefId) -> Option<RefId> {
        self.p.point_math(self.t, p)
    }

    /// The points a point list's children contribute: a pair per piece of
    /// text, the point each reference or element child names, a point
    /// list's points spliced (ADR 0041), at most `max` of them.
    pub(crate) fn point_entries(
        &mut self,
        pieces: Vec<ListPiece>,
        max: f64,
    ) -> Result<Vec<GivenPoint>> {
        self.p.point_entries(self.t, self.e, pieces, max)
    }

    /// Whether `p` names whole a list of points whose count is a cell.
    pub(crate) fn names_live_points(&self, p: RefId) -> bool {
        self.p.rd.names_live_points(&self.p.ar, self.t, p)
    }

    /// Where the element, a list, holds the points of a spreadsheet's row
    /// or column that an index a value gives names: how many it has, one
    /// blank while the index names none (LISTS-2.5), and how many of the
    /// element's pieces, its first, are those points (#2970).
    pub(crate) fn indexed_grid_line(&self) -> Option<(LiveCount, usize)> {
        let of = self.p.rd.grid_line_length(self.t, self.e)?;
        let n = self.p.rd.grid_point_list(self.t, self.e)?.len();
        let count = LiveCount {
            of,
            of_nothing: Some(1.0),
            shown: false,
            each: 1,
        };
        Some((count, n))
    }

    /// The points of the repeat `p` names whole, one or several an
    /// iteration, as [`Self::capped_items`]: its count, and one to each of
    /// the first `cap`, whole iterations of them (at least one), or as many as the DoenetML fixes. None for anything else, and
    /// for one whose count is written, whose points are read as they are.
    /// Of a conditional that shows a point at times, that one.
    pub(crate) fn repeated_points(
        &mut self,
        p: RefId,
        cap: usize,
    ) -> Option<(LiveCount, Vec<RefId>)> {
        if let Some(of) = self.p.shown_at_times(self.t, &[ListPiece::Reference(p)]) {
            let count = LiveCount {
                shown: true,
                ..LiveCount::of(of)
            };
            let p = self.p.conditional_in_groups(self.t, p).unwrap_or(p);
            return Some((count, vec![self.p.shown_item(self.t, p)?]));
        }
        if (self.p.rd).names_repeat_of_several_points(&mut self.p.ar, self.t, p) {
            let point = crate::components::Role::ListPoint.ty();
            let (st, se) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
            let points = self.p.rd.points_per_iteration(st, se, point)?;
            let each = points.len();
            // In math it reads the property that multiplies each iteration's.
            let mut plan = self.p.ar.refs[p.index()].clone();
            plan.prop = None;
            let whole = self.p.ar.push_ref(plan.clone());
            let of = self.items_count(whole)?;
            let n = (cap / each).max(1);
            let n = (self.written_items(whole)).map_or(n, |written| written.min(n));
            let items = (1..=n as i64)
                .flat_map(|k| points.iter().map(move |&x| (k, x)))
                .map(|(k, x)| {
                    let mut q = plan.clone();
                    q.steps
                        .extend([Step::Iter(IndexPlan::constant(k)), Step::Elem(x)]);
                    self.p.ar.push_ref(q)
                })
                .collect();
            let count = LiveCount {
                each,
                ..LiveCount::of(of)
            };
            return Some((count, items));
        }
        if !(self.p.rd).names_repeat_of_points(&self.p.ar, self.t, p)
            || self.p.repeat_point_refs(self.t, p).is_some()
        {
            return None;
        }
        let count = self.items_count(p)?;
        let n = (self.written_items(p)).map_or(cap, |n| n.min(cap));
        let (_, items) = self.p.first_repeat_objects(self.t, p, n)?;
        Some((LiveCount::of(count), items))
    }

    /// Record which of the element's `n` entries, from its children
    /// `pieces`, are its element children as they stand, each its own
    /// row (ADR 0041, decision 4): a value list's, whose entries are its
    /// children in order.
    /// What a bare reference to the element reads as, where its type says
    /// nothing of it: a value of `ty`'s kind (a `<selectFromSequence>` of
    /// letters that picks one is a text). Sealing types a branch
    /// interface's member by it too (CHOICES-1.5).
    pub(crate) fn reads_as(&mut self, ty: ComponentType) {
        self.p.tables[self.t.index()].plans[self.e.index()].reads_as = Some(ty);
    }

    /// `constrained`: for each row in order of a list whose own constraints
    /// apply to it, the port that says whether one did (#5309).
    pub(crate) fn element_rows(
        &mut self,
        pieces: &[ListPiece],
        n: usize,
        wide: bool,
        constrained: &[Port],
    ) {
        self.p.element_rows(self.t, self.e, pieces, n, wide);
        self.p.constrained_rows(self.t, self.e, constrained);
    }

    /// Record the operands of a list that orders them itself, whose
    /// display settings the rows that show them take (#3857).
    pub(crate) fn operand_rows(&mut self, operands: impl Iterator<Item = Option<RefId>>) {
        let rows = (0..).zip(operands);
        self.p.tables[self.t.index()].plans[self.e.index()].entry_elems = rows
            .filter_map(|(k, p)| p.map(|p| (k, EntryOf::Operand(p))))
            .collect();
    }

    /// Record what each of a list's `pieces` names, whose display settings
    /// the entries it gives take (#4658).
    pub(crate) fn piece_rows(&mut self, pieces: &[ListPiece]) {
        let rows = (0..).zip(pieces);
        self.p.tables[self.t.index()].plans[self.e.index()].entry_elems = rows
            .filter_map(|(k, piece)| match piece {
                ListPiece::Reference(p) | ListPiece::Element(p) => Some((k, EntryOf::Piece(*p))),
                ListPiece::Text(_) | ListPiece::Math(_) => None,
            })
            .collect();
    }

    /// A list of components' rows: its children as they stand, the
    /// components written in it and the copies its references make (LISTS-2.5).
    pub(crate) fn component_rows(&mut self) {
        self.p.component_rows(self.t, self.e);
    }

    /// The one component each iteration of the repeat reference `p`
    /// names holds, with its type, and a reference per iteration when its
    /// count is written literally and at most `cap`. None for anything
    /// else.
    pub(crate) fn repeat_objects(
        &mut self,
        p: RefId,
        cap: usize,
    ) -> Option<(ComponentType, Option<Vec<RefId>>)> {
        self.p.repeat_object_refs(self.t, p, cap)
    }

    /// What the composite piece `p` of a matrix holds
    /// ([`super::Planning::placed_lines`]).
    pub(crate) fn placed_lines(&mut self, p: RefId) -> Result<Option<Vec<super::Placed>>> {
        self.p.placed_lines(self.t, p)
    }

    /// The entries of the row or column `p` names in a case or an option
    /// ([`super::Planning::placed_entries`]).
    pub(crate) fn placed_entries(&mut self, p: RefId) -> Option<(Vec<ListEntry>, bool)> {
        let cap = self.live_cap();
        self.p.placed_entries(self.t, p, cap)
    }

    /// The count of the repeat of one component each that reference `p`
    /// names, and a reference to the component of each of its first `n`
    /// iterations, the missing value past its count (#3380). None for
    /// anything else.
    pub(crate) fn live_repeat_objects(
        &mut self,
        p: RefId,
        n: usize,
    ) -> Option<(RefId, Vec<RefId>)> {
        let (_, refs) = self.p.first_repeat_objects(self.t, p, n)?;
        Some((self.items_count(p)?, refs))
    }

    /// The items of the list of components reference `p` names, each a
    /// reference to it; none where it names no such list (LISTS-2.5).
    pub(crate) fn item_refs(&mut self, p: RefId) -> Option<Vec<RefId>> {
        self.p.item_refs(self.t, p)
    }

    /// A reference to each component the collect `p` names whole gathers,
    /// where its source alone says how many: a sort's operands
    /// (LISTS-2.5, #5528). So is the one component a group or a conditional
    /// always holds, in a sort (#5316). None for any other reference.
    pub(crate) fn gathered_item_refs(&mut self, p: RefId) -> Option<Vec<RefId>> {
        let drawn = self.component_type().orders_by_draw();
        self.p.gathered_item_refs(self.t, p, drawn)
    }

    /// A reference to each iteration of the repeat reference `p` names,
    /// each holding only components kept whole, where its count is written
    /// literally: a shuffle's operands (LISTS-2.5, #3163).
    pub(crate) fn iteration_refs(&mut self, p: RefId) -> Option<Vec<RefId>> {
        self.p.iteration_refs(self.t, p)
    }

    /// Whether reference `p` names whole a `<sort>` or `<shuffle>` of
    /// components, whose entries are positions, no value of theirs
    /// (LISTS-2.5).
    pub(crate) fn names_components_in_order(&self, p: RefId) -> bool {
        self.p
            .rd
            .names_an_order(&self.p.ar, self.t, p)
            .is_some_and(|(rt, x)| self.p.rd.orders_components(rt, x).is_some())
    }

    /// Whether this sort or shuffle keeps its item `p`, of type `ty`, whole:
    /// a `<group>` holding several components, or one a value can't be read
    /// of (LISTS-2.5, LISTS-2.11), or a vector, where a graph draws its items
    /// and nothing reads one as a value (`Dast::shows_its_items`, #5818).
    pub(crate) fn keeps_item_whole(&self, p: RefId, ty: ComponentType) -> bool {
        match ty.plays(Role::Group) {
            true => self.p.names_group_kept(self.t, p),
            false => {
                ty.resolve_prop("displacement").is_some()
                    && self.p.rd.dast.shows_its_items(self.node())
            }
        }
    }

    /// How many components the `<group>` of several reference `p` names,
    /// or each iteration of the repeat it names is, holds, and the tag of the first; None for anything else.
    pub(crate) fn held_by_group(&self, p: RefId) -> Option<(usize, String)> {
        self.p.held_by_group(self.t, p)
    }

    /// Whether reference `p` names values of a sort, a shuffle or a tally's
    /// `categories`, which are of the kind of its operands.
    pub(crate) fn names_ordered_value(&self, p: RefId) -> bool {
        self.p.rd.names_ordered_value(&self.p.ar, self.t, p)
    }

    /// Whether reference `p` names a repeat whose iterations each hold a
    /// component and text beside it, of which a reader of values would
    /// leave the text out.
    pub(crate) fn repeats_with_text(&self, p: RefId) -> bool {
        self.p.repeats_with_text(self.t, p)
    }

    /// How this list reads the text of its items: its literal
    /// `splitSymbols`, `functionSymbols` and `parseScientificNotation`
    /// (#2986), or for a matrix's row or column, its matrix's.
    pub(crate) fn list_read_opts(&self) -> Option<crate::sym::ParseOpts> {
        self.p.read_opts_of(self.t, self.e)
    }

    /// An entry of a list read as math: a piece of text as written
    /// (`1+1`, `pi`, `x`), none when it is no math; a reference alone, its
    /// one cell or the expression that cell stands for.
    pub(crate) fn entry_math(&mut self, entry: &ListEntry) -> Option<ExprId> {
        match entry {
            // `()` alone is a blank, `＿` (there is no empty tuple): the
            // blank expression, which no text spells.
            ListEntry::Text(_, text) => self.p.text_math(text).or_else(|| {
                let mut toks = Vec::new();
                crate::compile::ir::expr::tokenize(text, &mut toks).ok()?;
                matches!(
                    toks[..],
                    [
                        crate::compile::ir::expr::Token::LParen,
                        crate::compile::ir::expr::Token::RParen
                    ]
                )
                .then(|| self.p.text_math(""))?
            }),
            ListEntry::Math(id) => Some(*id),
            ListEntry::Ref(p) => {
                // How a text there is read; a value of another type has none.
                self.read_text_as_written(*p);
                let id = self.p.ar.arena.push(Expr::Cell(*p));
                // An iteration's value (`$v`) is written through: a number
                // has no expression of its own to write (INTERACTION-1.7).
                // So is a math of one.
                let text = match self.ref_elem_type(*p) {
                    Some(ty) if ty == crate::components::Role::MathValue.ty() => SymText::Piece(*p),
                    Some(_) if self.holds_an_iterations_value(*p) => SymText::Piece(*p),
                    _ => SymText::Leaf(*p),
                };
                self.p.ar.sym_text.insert(id, text);
                Some(id)
            }
        }
    }

    /// Whether `p` names what the case shown of a conditional holds.
    pub(crate) fn is_what_a_case_shows(&self, p: RefId) -> bool {
        let last = self.p.ar.refs[p.index()].steps.last();
        matches!(last, Some(Step::Iface(cid, _)) if self.p.rd.choice(*cid).reactive)
    }

    /// Whether `p` names an element that holds one reference alone, the
    /// `valueName` of a repeat it is in (`<math>$v</math>`).
    fn holds_an_iterations_value(&self, p: RefId) -> bool {
        let (rd, d) = (&self.p.rd, self.p.rd.dast);
        let Some((mut t, e)) = rd.read_target(&self.p.ar, self.t, p) else {
            return false;
        };
        let node = rd.own_row(t, e).node;
        if node == NodeId::NONE {
            return false;
        }
        let mut held = (d.children(node).iter()).filter(|&&k| {
            !(d.kind(k) == crate::dast::NodeKind::Text && d.str(k).trim().is_empty())
        });
        let (Some(&m), None) = (held.next(), held.next()) else {
            return false;
        };
        if d.kind(m) != crate::dast::NodeKind::Macro || d.macro_has_index(m) {
            return false;
        }
        let &[name] = d.macro_path(m) else {
            return false;
        };
        let name = d.strings.get(name).trim();
        while let Some((pt, pe)) = rd.outlined_parent(t) {
            let repeat = rd.own_row(pt, pe).node;
            if repeat != NodeId::NONE && d.word(repeat, "valueName") == Some(name) {
                return true;
            }
            t = pt;
        }
        false
    }

    /// Reads text `p`, an entry of this list or an operand, by the
    /// element's own `splitSymbols` and `functionSymbols`, as one written
    /// there is (VALUES-2.7, #4049): the operator that reads it.
    pub(crate) fn read_text_as_written(&mut self, p: RefId) -> crate::program::SymKind {
        use crate::program::SymKind;
        // One of LaTeX (a `<latex>`, `$m.latex`) is read as LaTeX.
        let latex = (self.p.ar.text_reads.get(&p)).is_some_and(|r| r.latex)
            || self.p.rd.reads_latex(&self.p.ar, self.t, p, false);
        let plain = match latex {
            true => {
                self.p.ar.text_reads.entry(p).or_default().latex = true;
                SymKind::LatexAsMath
            }
            false => SymKind::TextAsMath,
        };
        let Some(opts) = self.list_read_opts().filter(|o| !o.is_default()) else {
            return plain;
        };
        let mut read = self.p.ar.text_read(self.p.rd.dast, &opts);
        if read.is_plain() {
            return plain;
        }
        read.latex = latex;
        self.p.ar.text_reads.insert(p, read);
        SymKind::TextAsMathIn(read)
    }

    /// What an entry of a list reads, as far as the records tell (a
    /// reference's referent's type, ADR 0053): math text is math, a piece
    /// of text none (its reader decides).
    pub(crate) fn entry_kind(&self, entry: &ListEntry) -> Option<ValueKind> {
        match entry {
            ListEntry::Text(..) => None,
            ListEntry::Math(_) => Some(ValueKind::Math),
            ListEntry::Ref(p) => self.p.rd.ref_value_kind(&self.p.ar, self.t, *p),
        }
    }

    /// Reference `p`, an entry of a list, read as a number: where it may
    /// name a math cell (a math list's entry, an entry inside a handle),
    /// the number that cell holds, its expression evaluated
    /// ([`Flow::ValueOf`], picked by the type pass), through a hidden port
    /// of `wiring`; otherwise the reference itself. A cell that holds math
    /// holds a handle, which is no number to compute with.
    pub(crate) fn entry_number(&self, wiring: &mut ElemWiring, p: RefId) -> Source {
        if matches!(
            self.entry_kind(&ListEntry::Ref(p)),
            None | Some(ValueKind::Math)
        ) {
            let held = wiring.hidden(Source::reference(p));
            Source::value_of(held, held)
        } else {
            Source::reference(p)
        }
    }

    /// A value that is one reference, read as a number: a math list's
    /// entry (`($l[2], 1)`) holds a handle, the number its expression is
    /// (#3818); a text, the math it writes. A point's coordinate, a
    /// selection's exclude or combination's entry (#3892).
    pub(crate) fn as_number(&self, wiring: &mut ElemWiring, coord: Source) -> Source {
        match coord {
            // A text is the math it writes (`($t, 2)`), as math reads it.
            Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole)))
                if self.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Text) =>
            {
                let text = wiring.hidden(Source::reference(p));
                let held = wiring.hidden(Source::computed(
                    OpSpec::Sym(crate::program::SymKind::TextAsMath),
                    vec![text],
                ));
                Source::value_of(held, held)
            }
            Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole))) => {
                self.entry_number(wiring, p)
            }
            coord => coord,
        }
    }

    /// The type of the element reference `p` names by a path of names
    /// alone (no prop, no entry), as the records tell, or by a path
    /// through a repeat's iteration to an element of it (`$r[2].eq`), as
    /// outlining made it: None for any other reference.
    pub(crate) fn ref_elem_type(&self, p: RefId) -> Option<ComponentType> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        let mut last = None;
        for step in &r.steps {
            match step {
                Step::Elem(e) => last = Some(*e),
                Step::Iter(_) | Step::Item(Collection::Picks, _)
                    if matches!(step, Step::Item(..))
                        || matches!(r.steps.last(), Some(Step::Elem(_))) =>
                {
                    return self
                        .p
                        .rd
                        .ref_target_type(&self.p.ar, self.t, p)
                        .ok()
                        .flatten();
                }
                // What each case of a conditional holds.
                Step::Iface(cid, path) if path.is_empty() => {
                    return self.p.rd.iface_join(*cid, path);
                }
                _ => return None,
            }
        }
        let t = self.p.rd.template_up(self.t, r.hops);
        // Unrecorded (ADR 0050): every caller puts the reference in a
        // source of the plan (`ref_prop`, `ref_of_elem`).
        Some(self.p.rd.referent_row(t, last?).component_type)
    }

    /// The row of the element reference `p` names by a path of names
    /// alone, reading no prop: None for any other reference.
    /// The content of the element reference `p` names by a path of names
    /// alone, where it is text alone, as written: its text and its text
    /// nodes (`<m name="h">\frac{a}{b}</m>`'s LaTeX). None for content
    /// holding a reference or an element, for none, or `p` naming no
    /// element so.
    pub(crate) fn ref_written_content(&self, p: RefId) -> Option<(String, Box<[NodeId]>)> {
        self.written_content_of(self.ref_written_row(p)?)
    }

    /// The content of element `row`, where it is text alone, as
    /// [`Self::ref_written_content`]'s.
    fn written_content_of(&self, row: &Elem) -> Option<(String, Box<[NodeId]>)> {
        let node = row.node;
        let d = self.p.rd.dast;
        if node == NodeId::NONE {
            return None;
        }
        let kids = d.children(node);
        if kids.is_empty() || !kids.iter().all(|&k| d.kind(k) == NodeKind::Text) {
            return None;
        }
        Some((kids.iter().map(|&k| d.str(k)).collect(), kids.into()))
    }

    /// How many pieces the content of the element reference `p` names by a
    /// path of names alone has, a reference or an element child among them:
    /// None for content of text alone, or `p` naming no element so.
    pub(crate) fn ref_written_pieces(&self, p: RefId) -> Option<usize> {
        let node = self.ref_written_row(p)?.node;
        let d = self.p.rd.dast;
        if node == NodeId::NONE {
            return None;
        }
        let (mut elsewhere, mut own) = (0, 0);
        for &k in d.children(node) {
            match d.kind(k) {
                NodeKind::Text => {
                    own += crate::components::values::list::split_pieces(d.str(k)).len();
                }
                _ => elsewhere += 1,
            }
        }
        (elsewhere > 0).then_some(elsewhere + own)
    }

    /// How many items the content of the list over a value that `p` names
    /// writes, where a reference is in one (`(1,2) $a+1`: 2): None where a
    /// piece is a reference alone, which may stand for any number.
    pub(crate) fn ref_written_items(&self, p: RefId) -> Option<usize> {
        self.ref_written_pieces(p)?;
        // Its children are of the template it is written in, which an
        // action in a repeat is not in.
        let (rt, row) = self.ref_written_at(p)?;
        let node = row.node;
        let d = self.p.rd.dast;
        let mut elems = row.children.iter().filter_map(|c| match c {
            super::Child::Elem(e) => Some(*e),
            _ => None,
        });
        let mut text = String::new();
        for &k in d.children(node) {
            match d.kind(k) {
                NodeKind::Text => text.push_str(d.str(k)),
                NodeKind::Macro => text.push('\u{1}'),
                // A point or a vector written in it is one item of its own
                // (#2989).
                NodeKind::Element => {
                    let e = elems.next()?;
                    let own = self.p.rd.referent_row(rt, e);
                    if own.node != k
                        || !matches!(
                            own.component_type.text_kind(),
                            Some(crate::components::TextKind::Coords(..))
                        )
                    {
                        return None;
                    }
                    text.push_str(" \u{2} ");
                }
                _ => return None,
            }
        }
        let pieces = crate::components::values::list::split_pieces(&text);
        (!pieces.iter().any(|x| x.trim() == "\u{1}")).then_some(pieces.len())
    }

    /// The references written among the content of the element reference `p`
    /// names, as [`Self::ref_written_pieces`] counts them, or of the one it
    /// extends, for a message: `$a`, `$P.x`.
    pub(crate) fn ref_written_refs(&self, p: RefId) -> Vec<String> {
        let d = self.p.rd.dast;
        let r = &self.p.ar.refs[p.index()];
        let Some(&Step::Elem(last)) = r.steps.last() else {
            return Vec::new();
        };
        let mut t = self.p.rd.template_up(self.t, r.hops);
        let (at, last) = self.written_at(t, last);
        t = at;
        let mut row = self.p.rd.referent_row(t, last);
        let empty = |n: NodeId| n == NodeId::NONE || d.children(n).is_empty();
        // An extend's content is its source's, its own where it has some.
        for _ in 0..64 {
            let Some(x) = row.extend.filter(|_| empty(row.node)) else {
                break;
            };
            let of = &self.p.ar.refs[x.index()];
            let Some(&Step::Elem(last)) = of.steps.last() else {
                break;
            };
            t = self.p.rd.template_up(t, of.hops);
            row = self.p.rd.referent_row(t, last);
        }
        if row.node == NodeId::NONE {
            return Vec::new();
        }
        (d.children(row.node).iter())
            .filter(|&&k| d.kind(k) == NodeKind::Macro)
            .map(|&k| format!("${}", d.macro_written(k)))
            .collect()
    }

    /// Whether the element reference `p` names by a path of names alone
    /// is written there and extends nothing, so that what it writes is all
    /// it is: false for any other reference.
    pub(crate) fn ref_written_alone(&self, p: RefId) -> bool {
        self.ref_written_row(p)
            .is_some_and(|row| row.node != NodeId::NONE && row.extend.is_none())
    }

    /// What the `<math>` reference `p` names holds, where it is written in
    /// this element's content with no attribute and holds an element or a
    /// reference; None for any other.
    pub(crate) fn ref_plain_math(&self, p: RefId) -> Option<Vec<NodeId>> {
        let row = self.ref_written_row(p)?;
        let d = self.p.rd.dast;
        let n = row.node;
        let plain = n != NodeId::NONE
            && row.extend.is_none()
            && d.kind(n) == NodeKind::Element
            && d.str(n) == "math"
            && d.attrs(n).next().is_none()
            && d.children(self.node()).contains(&n)
            && d.children(n).iter().any(|&c| d.kind(c) != NodeKind::Text);
        plain.then(|| d.children(n).to_vec())
    }

    /// A warning at the element where the DoenetML gives it less than it
    /// needs, `needs` saying what (DIAGNOSTICS-2.1): it draws or computes
    /// nothing. One made from another needs what that lacks, told there.
    pub(crate) fn warn_content_needed(&mut self, needs: &'static str, message: &str) {
        if self.extends() || self.is_copy() {
            return;
        }
        let tag = self.component_type().tag();
        self.warn_with(
            "cells-content-needed",
            message,
            &[
                ("componentType", tag.to_string()),
                ("needs", needs.to_string()),
            ],
        );
    }

    /// What attribute `attr` of the element reference `p` names by a path
    /// of names alone is written as: `Some(None)` where it isn't written,
    /// `Some(Some(text))` where it is literal text, None where it is
    /// written otherwise or there is no element to look at.
    pub(crate) fn ref_attr_written(&self, p: RefId, attr: &str) -> Option<Option<String>> {
        let row = self.ref_written_row(p)?;
        if row.node == NodeId::NONE {
            return None;
        }
        match self.p.rd.dast.attr_peek(row.node, attr) {
            None => Some(None),
            Some(a) => self.p.rd.attr_text(a).map(Some),
        }
    }

    fn ref_written_row(&self, p: RefId) -> Option<&Elem> {
        self.ref_written_at(p).map(|(_, row)| row)
    }

    /// The element of [`Self::ref_written_row`], with the template it is
    /// written in, which its children are of.
    fn ref_written_at(&self, p: RefId) -> Option<(TemplateId, &Elem)> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some()
            || !r.entries.is_empty()
            || !r.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(last)) = r.steps.last() else {
            return None;
        };
        let t = self.p.rd.template_up(self.t, r.hops);
        let (t, last) = self.written_at(t, last);
        Some((t, self.p.rd.referent_row(t, last)))
    }

    /// Where element `e` of template `t` is written: a clone an unlinked
    /// copy holds, as what it was cloned from is (#4438).
    fn written_at(&self, t: TemplateId, e: ElemId) -> (TemplateId, ElemId) {
        self.p.written_at(t, e)
    }

    /// The plain text element `p` names writes as its content
    /// (`<number>1</number>` in a `<tally>`, or `$n` of one elsewhere),
    /// trimmed, empty for one that holds nothing, for a tag that writes
    /// nothing else but a name, and for a `<math>` how its text is read:
    /// None for other content.
    pub(crate) fn child_written_text(&self, p: RefId) -> Option<super::WrittenText> {
        let row = self.ref_written_row(p)?;
        let d = self.p.rd.dast;
        let node = row.node;
        if node == NodeId::NONE
            || !matches!(d.str(node), "number" | "math" | "text")
            || d.attrs(node).any(|a| match d.attr_name(a) {
                "name" => false,
                "splitSymbols" | "functionSymbols" | "parseScientificNotation" => {
                    d.str(node) != "math" || self.p.rd.attr_text(a).is_none()
                }
                _ => true,
            })
        {
            return None;
        }
        let kids = d.children(node);
        kids.iter()
            .all(|&k| d.kind(k) == NodeKind::Text)
            .then(|| kids.iter().map(|&k| d.str(k)).collect::<String>())
            .map(|text| super::WrittenText {
                kind: match d.str(node) {
                    "text" => ValueKind::Text,
                    "math" => ValueKind::Math,
                    _ => ValueKind::Number,
                },
                text: text.trim().to_string(),
                opts: self.p.rd.list_read_opts(&[node]),
            })
    }

    /// Whether the element reference `p` names by a path of names alone
    /// writes one number as its content, references in it or not (`2$a`):
    /// no tuple (`(2$n+1, 1)`, `$n(3,4)`), no free symbol (`y + x`), nothing
    /// the tokenizer leaves to the engine (ADR 0141). What a reference in it
    /// may name is as `numbers` says.
    pub(crate) fn ref_content_one_number(&self, p: RefId, numbers: Numbers) -> bool {
        let Some(row) = self.ref_written_row(p) else {
            return false;
        };
        let r = &self.p.ar.refs[p.index()];
        let Some(&Step::Elem(scope)) = r.steps.last() else {
            return false;
        };
        let rt = self.p.rd.template_up(self.t, r.hops);
        let (rt, scope) = self.written_at(rt, scope);
        self.p
            .rd
            .content_one_number(rt, scope, row.node, numbers, 8)
    }

    /// The `<math>` reference `p` names, as math, where the build lowers it
    /// to numbers (ADR 0005): as written (math.content), its value written
    /// by a request, run back through its formula (INTERACTION-1.3). One
    /// that is a number written takes a math that is no number too, as a
    /// symbolic number (ADR 0139, amended). None for any other referent.
    pub(crate) fn lowered_math(&mut self, p: RefId) -> Option<Source> {
        self.ref_written_row(p)?;
        let r = &self.p.ar.refs[p.index()];
        let Some(&Step::Elem(e)) = r.steps.last() else {
            return None;
        };
        // One a copy holds is lowered as the one it is a clone of (#4438).
        let at = (self.p.rd.template_up(self.t, r.hops), e);
        let (wt, we) = (self.p.clones.origin(at.0, at.1)).map_or(at, |(w, _)| w);
        let node = self.p.rd.referent_row(wt, we).node;
        if node == NodeId::NONE || self.p.rd.dast.str(node) != "math" {
            return None;
        }
        let one = |numbers| self.p.rd.content_one_number(wt, we, node, numbers, 8);
        let symbolic = one(Numbers::Literal);
        if !symbolic && !one(Numbers::Lowered) {
            return None;
        }
        let whole = |p| Arg::Ref(p, crate::compile::ir::Sel::Whole);
        let ty = self.ref_elem_type(p)?;
        // `written` is private, no name an author's reference resolves.
        let mut cell = |name: &str| {
            let at = ty.prop_defs().iter().position(|d| d.name == name)?;
            let mut plan = self.p.ar.refs[p.index()].clone();
            plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(at))));
            Some(self.p.ar.push_ref(plan))
        };
        let (written, expr) = (cell("written")?, cell("expr")?);
        Some(Source::op(
            OpSpec::Sym(SymKind::NumberAsWritten { symbolic }),
            vec![whole(p), whole(written), whole(expr)],
        ))
    }

    /// Whether the element's own content `nodes` is one number, as
    /// [`ref_content_one_number`](Self::ref_content_one_number) says of a
    /// `<math>`'s: a `<mathInput>2$n+1</mathInput>`'s formula.
    pub(crate) fn own_one_number(&self, nodes: &[NodeId], numbers: Numbers) -> bool {
        self.p
            .rd
            .nodes_one_number(self.t, self.scope_for(nodes), nodes, numbers, 8)
    }

    /// Whether the `<conditionalContent>` reference `p` names by a path of
    /// names alone shows nothing for good, as its DoenetML writes it: its
    /// `condition`, or that of each of its `<case>`s, is `false` written
    /// literally, and it has no `<else>`.
    pub(crate) fn ref_never_shown(&self, p: RefId) -> bool {
        if let Some(never) = self.named_in_cases_never_shown(p) {
            return never;
        }
        let Some(row) = self.ref_written_row(p) else {
            return false;
        };
        let (d, rd) = (self.p.rd.dast, &self.p.rd);
        let node = row.node;
        if node == NodeId::NONE || d.str(node) != "conditionalContent" {
            return false;
        }
        let literal_false = |n: NodeId| {
            d.attr_peek(n, "condition")
                .and_then(|a| rd.attr_text(a))
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"))
        };
        if literal_false(node) {
            return true;
        }
        let mut cases = 0;
        for &k in d.children(node) {
            match d.kind(k) {
                NodeKind::Element if d.str(k) == "case" && literal_false(k) => cases += 1,
                NodeKind::Text if d.str(k).trim().is_empty() => {}
                _ => return false,
            }
        }
        cases > 0
    }

    /// Whether `p` names a `<conditionalContent>` that a value that can
    /// change may make show no case: one with no `<else>` and no case
    /// whose condition is `true` as written, whose own condition, or one
    /// of whose cases', is a value (#5179, ACTIONS-1.5). An action on it
    /// does nothing while it shows none.
    pub(crate) fn ref_may_show_no_case(&self, p: RefId) -> bool {
        let Some(row) = self.ref_written_row(p) else {
            return false;
        };
        let (d, rd) = (self.p.rd.dast, &self.p.rd);
        let node = row.node;
        if node == NodeId::NONE || d.str(node) != "conditionalContent" {
            return false;
        }
        // Its condition as written: Some(Some(text)) a literal,
        // Some(None) a value, None not written.
        let condition = |n: NodeId| d.attr_peek(n, "condition").map(|a| rd.attr_text(a));
        if let Some(own) = condition(node) {
            return own.is_none();
        }
        let mut by_a_value = false;
        for &k in d.children(node) {
            if d.kind(k) != NodeKind::Element {
                continue;
            }
            match d.str(k) {
                "else" => return false,
                // A case with no condition (an `<else>`, as the tree
                // may write it) is always shown.
                "case" => match condition(k) {
                    None => return false,
                    Some(Some(t)) if t.trim().eq_ignore_ascii_case("true") => return false,
                    Some(None) => by_a_value = true,
                    Some(Some(_)) => {}
                },
                _ => {}
            }
        }
        by_a_value
    }

    /// Whether `p`, a name a `<conditionalContent>` writes in its cases
    /// (`$n` of `<case condition="false"><number name="n"/></case>`), is
    /// written only in cases whose condition is `false` as written, so
    /// never shown (#4120, ACTIONS-1.6). None where `p` is no such name.
    fn named_in_cases_never_shown(&self, p: RefId) -> Option<bool> {
        let plan = &self.p.ar.refs[p.index()];
        let [Step::Elem(_), Step::Iface(..)] = &plan.steps[..] else {
            return None;
        };
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return None;
        }
        let d = self.p.rd.dast;
        let [name] = d.macro_path(plan.node) else {
            return None;
        };
        let name = d.strings.get(*name).trim().to_string();
        let mut conditional = plan.clone();
        conditional.steps.truncate(1);
        let row = {
            let r = &conditional;
            let Some(&Step::Elem(x)) = r.steps.last() else {
                return None;
            };
            let t = self.p.rd.template_up(self.t, r.hops);
            self.p.rd.referent_row(t, x)
        };
        let node = row.node;
        if node == NodeId::NONE || d.str(node) != "conditionalContent" {
            return None;
        }
        let rd = &self.p.rd;
        let literal_false = |n: NodeId| {
            d.attr_peek(n, "condition")
                .and_then(|a| rd.attr_text(a))
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"))
        };
        fn names(d: &crate::dast::Dast, n: NodeId, name: &str, depth: u8) -> bool {
            depth < 32
                && d.children(n).iter().any(|&k| {
                    d.kind(k) == NodeKind::Element
                        && (d.attr_peek(k, "name").is_some_and(|a| {
                            (d.attr_children(a).iter())
                                .map(|&c| d.str(c))
                                .collect::<String>()
                                .trim()
                                == name
                        }) || names(d, k, name, depth + 1))
                })
        }
        let mut found = false;
        for &k in d.children(node) {
            if d.kind(k) != NodeKind::Element || !names(d, k, &name, 0) {
                continue;
            }
            if !(d.str(k) == "case" && literal_false(k)) && !literal_false(node) {
                return Some(false);
            }
            found = true;
        }
        Some(found)
    }

    /// The texts of the `<choice>` children of the `<choiceInput>` that
    /// reference `p` names by a path of names alone, white space collapsed,
    /// when it writes one or more: None for a choice whose text holds a
    /// reference (`<choice>$t</choice>`), a value that can change (#5179).
    /// None when a choice holds an element, or the input writes anything
    /// else beside its choices and a label.
    pub(crate) fn ref_written_choice_texts(&self, p: RefId) -> Option<Vec<Option<String>>> {
        let node = self.ref_written_row(p)?.node;
        let d = self.p.rd.dast;
        if node == NodeId::NONE {
            return None;
        }
        let mut texts = Vec::new();
        for &k in d.children(node) {
            match d.kind(k) {
                NodeKind::Element if d.str(k) == "choice" => {
                    let kids = d.children(k);
                    if kids.iter().all(|&n| d.kind(n) == NodeKind::Text) {
                        let text: String = kids.iter().map(|&n| d.str(n)).collect();
                        texts.push(Some(text.split_whitespace().collect::<Vec<_>>().join(" ")));
                    } else if kids
                        .iter()
                        .all(|&n| matches!(d.kind(n), NodeKind::Text | NodeKind::Macro))
                    {
                        texts.push(None);
                    } else {
                        return None;
                    }
                }
                NodeKind::Text if d.str(k).trim().is_empty() => {}
                NodeKind::Element if d.str(k) == "label" => {}
                _ => return None,
            }
        }
        (!texts.is_empty()).then_some(texts)
    }

    /// Whether reference `p` names a `<choiceInput>` that always holds a
    /// text `ok` takes: each of its choices written as such a text, one
    /// chosen at load (`preselectChoice`, or a choice's `preSelect`), and
    /// none a reader's binding writes (graph.half-axis, DIAGNOSTICS-2.9).
    pub(crate) fn choice_input_always_holds(&self, p: RefId, ok: impl Fn(&str) -> bool) -> bool {
        let Some(texts) = self.ref_written_choice_texts(p) else {
            return false;
        };
        let Some(node) = self.ref_written_row(p).map(|row| row.node) else {
            return false;
        };
        let d = self.p.rd.dast;
        let chosen = d.attr_peek(node, "preselectChoice").is_some()
            || d.children(node)
                .iter()
                .any(|&k| d.kind(k) == NodeKind::Element && d.attr_peek(k, "preSelect").is_some());
        chosen
            && d.attr_peek(node, "bindValueTo").is_none()
            && texts.iter().all(|t| t.as_deref().is_some_and(&ok))
    }

    /// The count of coordinates of each entry of the list that reference
    /// `p` names whole, as its content writes it (`<list>$P (3,4)
    /// <point>(5,6)</point></list>`): a piece of text its tuple's, a point
    /// or a vector its own, decided by the DoenetML or None. None for a
    /// list that writes anything else, or one in another template (#4120).
    /// With `own` false, a piece of text is None: the list's own, whose
    /// dimension a write may change.
    pub(crate) fn list_written_dims(&mut self, p: RefId, own: bool) -> Option<Vec<Option<usize>>> {
        if self.p.ar.refs[p.index()].hops != 0 {
            return None;
        }
        let (rt, row) = self.ref_written_at(p)?;
        let Some(&Step::Elem(x)) = self.p.ar.refs[p.index()].steps.last() else {
            return None;
        };
        let node = row.node;
        let elems: Vec<ElemId> = (row.children.iter())
            .filter_map(|c| match c {
                super::Child::Elem(e) => Some(*e),
                _ => None,
            })
            .collect();
        if node == NodeId::NONE {
            return None;
        }
        if self.dims_of.contains(&(rt, x)) {
            return None;
        }
        self.dims_of.push((rt, x));
        let out = self.entries_dims((rt, x), elems, own);
        self.dims_of.pop();
        out
    }

    /// [`Self::list_written_dims`] of the list at `(rt, x)`, which writes
    /// `elems`.
    fn entries_dims(
        &mut self,
        (rt, x): (TemplateId, ElemId),
        elems: Vec<ElemId>,
        own: bool,
    ) -> Option<Vec<Option<usize>>> {
        let d = self.p.rd.dast;
        let node = self.p.rd.referent_row(rt, x).node;
        let scope = self.p.rd.child_scope(self.t, x);
        let mut elems = elems.into_iter();
        let mut out = Vec::new();
        for &k in d.children(node) {
            match d.kind(k) {
                NodeKind::Text => out.extend(
                    crate::components::values::list::split_pieces(d.str(k))
                        .iter()
                        .map(|t| crate::compile::tuple_dims(t).filter(|_| own)),
                ),
                NodeKind::Macro => {
                    let q = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, k).ok()?;
                    if self.reference_entries(q).is_some() {
                        return None;
                    }
                    out.push(
                        (self.entry_kind(&ListEntry::Ref(q)) == Some(ValueKind::Point))
                            .then(|| self.ref_decided_dims(q))
                            .flatten(),
                    );
                }
                NodeKind::Element => {
                    let e = elems.next()?;
                    if self.p.rd.referent_row(rt, e).node != k {
                        return None;
                    }
                    out.push(self.p.rd.written_dims(rt, e));
                }
                _ => return None,
            }
        }
        Some(out)
    }

    /// As [`Self::ref_written_dims`], or else the count the DoenetML decides
    /// through the point or vector it names: its own, written as another
    /// point's or vector's (`coords="$P"`, `displacement="$V"`, or
    /// `extend="$P"` writing nothing else). None where a value decides it,
    /// as a `<math>` given as `coords` does (#4120, INTERACTION-1.6).
    pub(crate) fn ref_decided_dims(&mut self, p: RefId) -> Option<usize> {
        self.decided_dims(p, 0)
    }

    fn decided_dims(&mut self, p: RefId, depth: u8) -> Option<usize> {
        if let Some(dims) = self.ref_written_dims(p) {
            return Some(dims);
        }
        if let Some(dims) = self.planned_dims(p) {
            return Some(dims);
        }
        let mut plan = self.p.ar.refs[p.index()].clone();
        if depth > 8 || plan.hops != 0 {
            return None;
        }
        if let Some(rp) = &plan.prop
            && !matches!(
                rp.name().as_ref(),
                "coords" | "head" | "tail" | "displacement" | "xs"
            )
        {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        plan.prop = None;
        let q = self.p.ar.push_ref(plan);
        let row = self.ref_written_row(q)?;
        let (ty, extend, node) = (row.component_type, row.extend, row.node);
        if node == NodeId::NONE
            || !ty
                .def()
                .attributes
                .iter()
                .any(|a| matches!(a.name, "coords" | "displacement"))
        {
            return None;
        }
        let d = self.p.rd.dast;
        if ["xs", "x", "y", "z", "head", "tail"]
            .iter()
            .any(|a| d.attr_peek(node, a).is_some())
        {
            return None;
        }
        let given: Vec<crate::dast::AttrId> = ["coords", "displacement"]
            .iter()
            .filter_map(|a| d.attr_peek(node, a))
            .collect();
        // Its content one reference alone (`<vector>$vl[1]</vector>`): that
        // reference's (#4120, #4850).
        let kids: Vec<NodeId> = (d.children(node).iter().copied())
            .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
            .collect();
        if !d.children(node).is_empty() {
            let ([m], [], None) = (&kids[..], &given[..], extend) else {
                return None;
            };
            if d.kind(*m) != NodeKind::Macro {
                return None;
            }
            let scope = self.p.rd.child_scope(self.t, x);
            let r = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, *m).ok()?;
            return self.decided_dims(r, depth + 1);
        }
        match (&given[..], extend) {
            // `coords="$P"`: one reference alone.
            ([a], _) => {
                let &[m] = d.attr_children(*a) else {
                    return None;
                };
                // A tuple written (`displacement="(1,2,0)"`): its count.
                if d.kind(m) == NodeKind::Text {
                    return crate::compile::tuple_dims(d.str(m));
                }
                if d.kind(m) != NodeKind::Macro {
                    return None;
                }
                let scope = self.p.rd.child_scope(self.t, x);
                let r = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, m).ok()?;
                self.decided_dims(r, depth + 1)
            }
            // `extend="$P"`, read from this template only.
            ([], Some(r)) if r != p => self.decided_dims(r, depth + 1),
            _ => None,
        }
    }

    /// The dimension the plan of what `p` names fixes as a constant: a
    /// point's written with `x` and `y` (`<point x="1" y="2"/>`), or one
    /// of a shape's points (`$l.points[2]`, `$poly.vertices[2]`), whose
    /// shape plans its `numDimensions` (#4120, INTERACTION-1.6). None where
    /// a value decides it, or its element is not planned yet.
    fn planned_dims(&mut self, p: RefId) -> Option<usize> {
        let mut plan = self.p.ar.refs[p.index()].clone();
        if plan.hops != 0 || !plan.entries.is_empty() || self.dims_from_a_value(p) {
            return None;
        }
        if let Some(rp) = &plan.prop {
            let point = match rp.sel {
                PropSel::At(PropAt::Item(_)) => true,
                PropSel::Parts { list, .. } => !list,
                _ => false,
            };
            if !point {
                return None;
            }
        }
        plan.prop = None;
        let q = self.p.ar.push_ref(plan);
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, q)?;
        let row = self.p.rd.referent_row(rt, re);
        let k = row.component_type.prop_index("numDimensions")?;
        match self.p.tables[rt.index()]
            .plans
            .get(re.index())?
            .props
            .get(k)?
        {
            Source::Leaf(Leaf::Const(v)) if *v >= 1.0 => Some(*v as usize),
            _ => None,
        }
    }

    /// How many coordinates the point or vector reference `p` names (its
    /// whole, its `coords`, `head`, `tail` or `displacement`) writes
    /// literally as its content (`<point>(1,2)</point>`: 2), nothing else
    /// giving them; None otherwise (#4120, INTERACTION-1.6).
    pub(crate) fn ref_written_dims(&mut self, p: RefId) -> Option<usize> {
        if let Some(dims) = self.written_entry_dims(p) {
            return Some(dims);
        }
        let mut plan = self.p.ar.refs[p.index()].clone();
        // Its `xs` are its coordinates as a list, as many (#5419).
        let whole = match &plan.prop {
            None => true,
            Some(rp) => matches!(
                rp.name().as_ref(),
                "coords" | "head" | "tail" | "displacement" | "xs"
            ),
        };
        if !whole {
            return None;
        }
        plan.prop = None;
        let q = self.p.ar.push_ref(plan);
        let row = self.ref_written_row(q)?;
        let ty = row.component_type;
        // A point's, a vector's: a type that takes its coordinates as
        // `coords` or `displacement`.
        if !ty
            .def()
            .attributes
            .iter()
            .any(|a| matches!(a.name, "coords" | "displacement"))
        {
            return None;
        }
        let d = self.p.rd.dast;
        let node = row.node;
        if node == NodeId::NONE
            || ["coords", "xs", "x", "y", "z", "head", "displacement"]
                .iter()
                .any(|a| d.attr_peek(node, a).is_some())
            || !d
                .children(node)
                .iter()
                .all(|&n| d.kind(n) == NodeKind::Text)
        {
            return None;
        }
        let text: String = d.children(node).iter().map(|&n| d.str(n)).collect();
        crate::compile::tuple_dims(&text)
    }

    /// The count of coordinates of entry `k` of a list of points or
    /// vectors written as its own pieces of text (`$vl[1].displacement`,
    /// `$pl[2].coords` of `<list type="vector">(1,2) (3,4,5)</list>`), the
    /// index a number written: the entries of that piece, fixed at the
    /// load (#2989, ACTIONS-1.3). None for any other reference.
    fn written_entry_dims(&mut self, p: RefId) -> Option<usize> {
        let mut plan = self.p.ar.refs[p.index()].clone();
        // A vector's head or tail may be read as its coordinates' parts:
        // the property as written, then.
        let d = self.p.rd.dast;
        let written = (plan.node != NodeId::NONE)
            .then(|| d.macro_path(plan.node).last())
            .flatten()
            .map(|&s| d.strings.get(s).trim());
        let whole = |name: &str| matches!(name, "coords" | "head" | "tail" | "displacement");
        if let Some(rp) = plan.prop
            && !whole(rp.name().as_ref())
            && !written.is_some_and(whole)
        {
            return None;
        }
        // `[k]` on a list of points (a point of it), or on a list over a
        // value, an iteration and its one item.
        let n = plan.steps.len();
        let k = match (&plan.steps[n.saturating_sub(2)..], &plan.entries[..]) {
            ([.., Step::Item(_, index)], []) => {
                let k = index.constant_value()?;
                plan.steps.pop();
                k
            }
            ([Step::Iter(index), Step::Elem(_)], []) => {
                let k = index.constant_value()?;
                plan.steps.truncate(n - 2);
                k
            }
            // An iteration of a list over a value (#2989).
            ([Step::Elem(_), Step::Iter(index)], []) => {
                let k = index.constant_value()?;
                plan.steps.truncate(n - 1);
                k
            }
            _ => return None,
        };
        if k < 1 {
            return None;
        }
        plan.prop = None;
        let hops = plan.hops;
        let q = self.p.ar.push_ref(plan);
        let row = self.ref_written_row(q)?;
        // An entry of a `<collect>` of a list's points or vectors, gathering
        // nothing else: that list's entry (#4120, #4850).
        if row.component_type.gathers_components() {
            let (node, scope) = (row.node, row.name_scope);
            let d = self.p.rd.dast;
            let gathers = d.attr_peek(node, "componentType").map(|a| {
                self.p
                    .rd
                    .attr_text(a)
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase()
            })?;
            if node == NodeId::NONE
                || !d.children(node).is_empty()
                || !d
                    .attrs(node)
                    .all(|a| matches!(d.attr_name(a), "name" | "componentType" | "from"))
            {
                return None;
            }
            let &[m] = d.attr_children(d.attr_peek(node, "from")?) else {
                return None;
            };
            if d.kind(m) != NodeKind::Macro {
                return None;
            }
            let t = self.p.rd.template_up(self.t, hops);
            let r = self.p.rd.plan_ref(&mut self.p.ar, t, scope, m).ok()?;
            if self.p.ar.refs[r.index()].hops != 0 {
                return None;
            }
            let list = self.ref_written_row(r)?.component_type;
            let item = match list.tag() {
                "vectorList" => Some("vector"),
                "pointList" => Some("point"),
                _ => None,
            };
            if let Some(item) = item {
                return (gathers == item).then(|| self.list_entry_dims(r, k))?;
            }
            // Of an element's points or vectors, none in a repeat or a
            // case: the `k`th it holds, in order.
            let (rt, re) = self.p.rd.read_target(&self.p.ar, t, r)?;
            let mut found = Vec::new();
            if !self.gathered_in_order(rt, re, &gathers, &mut found) {
                return None;
            }
            let &(gt, ge) = found.get(k as usize - 1)?;
            let row = self.p.rd.referent_row(gt, ge);
            let planned = row
                .component_type
                .prop_index("numDimensions")
                .and_then(|n| {
                    match self.p.tables[gt.index()]
                        .plans
                        .get(ge.index())?
                        .props
                        .get(n)?
                    {
                        Source::Leaf(Leaf::Const(v)) if *v >= 1.0 => Some(*v as usize),
                        _ => None,
                    }
                });
            return planned.or_else(|| self.p.rd.written_dims(gt, ge));
        }
        self.list_entry_dims(q, k)
    }

    /// The elements of tag `tag` under element `e` of template `t`, in
    /// order, into `found`, as a collect gathers them; false where one may
    /// come or go (a repeat, a case, another collect) or the walk is deep.
    fn gathered_in_order(
        &self,
        t: TemplateId,
        e: ElemId,
        tag: &str,
        found: &mut Vec<(TemplateId, ElemId)>,
    ) -> bool {
        let row = self.p.rd.referent_row(t, e);
        if !matches!(row.body, Body::Plain) || found.len() > 64 {
            return false;
        }
        for child in &row.children {
            let Child::Elem(k) = child else {
                continue;
            };
            let kid = self.p.rd.referent_row(t, *k);
            if kid.component_type.tag().eq_ignore_ascii_case(tag) {
                found.push((t, *k));
            } else if !self.gathered_in_order(t, *k, tag, found) {
                return false;
            }
        }
        true
    }

    /// The count of coordinates of entry `k` (1-based) of the list of points
    /// or vectors `q` names, written as pieces of text or decided at the load.
    fn list_entry_dims(&mut self, q: RefId, k: i64) -> Option<usize> {
        let row = self.ref_written_row(q)?;
        if !(row.component_type.lists_points()
            || matches!(row.component_type.tag(), "pointList" | "vectorList"))
        {
            return None;
        }
        let d = self.p.rd.dast;
        let node = row.node;
        if node == NodeId::NONE || d.children(node).is_empty() {
            return None;
        }
        if !d
            .children(node)
            .iter()
            .all(|&n| d.kind(n) == NodeKind::Text)
        {
            // Its entries written otherwise too (`$V (3,4,5)`): each as
            // decided at the load.
            return self
                .list_written_dims(q, true)?
                .get(k as usize - 1)
                .copied()?;
        }
        let text: String = d.children(node).iter().map(|&n| d.str(n)).collect();
        let pieces = crate::components::values::list::split_pieces(&text);
        crate::compile::tuple_dims(pieces.get(k as usize - 1)?)
    }

    /// The text written for `entry` of a list of values: a piece of text; the
    /// content of a `<number>`, a `<math>` or a `<text>`, text alone; or its
    /// piece of a referenced list so written (`$l` of `<list>3 1</list>`).
    /// None where the DoenetML doesn't write it so.
    pub(crate) fn entry_written(&mut self, entry: &ListEntry) -> Option<String> {
        let p = match entry {
            ListEntry::Text(_, text) => return Some(text.trim().to_string()),
            ListEntry::Math(_) => return None,
            ListEntry::Ref(p) => *p,
        };
        let mut plan = self.p.ar.refs[p.index()].clone();
        let k = match &plan.entries[..] {
            [] => None,
            [one] => Some(usize::try_from(one.index.constant_value()?).ok()?),
            _ => return None,
        };
        let whole_list = |rp: &RefProp| matches!(rp.sel, PropSel::At(PropAt::List));
        if plan.then.is_some()
            || plan.prop.is_some_and(|rp| !whole_list(&rp))
            || plan.prop.is_some() != k.is_some()
        {
            return None;
        }
        plan.prop = None;
        plan.entries.clear();
        let q = self.p.ar.push_ref(plan);
        let node = self.ref_written_row(q)?.node;
        let (text, _) = self.ref_written_content(q)?;
        let d = self.p.rd.dast;
        // What gives it another value than its text, or reads that otherwise.
        let otherwise = [
            "extend",
            "copy",
            "format",
            "splitSymbols",
            "functionSymbols",
            "parseScientificNotation",
            "maxNumber",
        ];
        if otherwise.iter().any(|a| d.attr_peek(node, a).is_some()) {
            return None;
        }
        match (d.str(node), k) {
            ("number" | "integer" | "math" | "text", None) => Some(text.trim().to_string()),
            ("list" | "numberList" | "mathList" | "textList", Some(k)) => {
                crate::components::values::list::split_pieces(&text)
                    .into_iter()
                    .nth(k.checked_sub(1)?)
            }
            _ => None,
        }
    }

    /// Whether the list that bare reference `p` names has a count that
    /// something in the document can change: its entries are its own (no
    /// reference written in it), and an `<updateValue>` sets it, or an
    /// input is bound to it, by its name (#5179). (An input's list is left
    /// to the info about its entries' dimensions.) Names are
    /// matched as written, which may count a list of the same name
    /// elsewhere: an info too many, never one too few.
    pub(crate) fn ref_count_may_change(&self, p: RefId) -> bool {
        let Some(row) = self.ref_written_row(p) else {
            return false;
        };
        let (node, d) = (row.node, self.p.rd.dast);
        if node == NodeId::NONE {
            return false;
        }
        if !d.str(node).eq_ignore_ascii_case("list")
            || d.children(node)
                .iter()
                .any(|&k| d.kind(k) != NodeKind::Text)
        {
            return false;
        }
        let Some(name) = d
            .attr_peek(node, "name")
            .and_then(|a| match d.attr_children(a) {
                [k] if d.kind(*k) == NodeKind::Text => Some(d.str(*k).trim()),
                _ => None,
            })
        else {
            return false;
        };
        (0..d.len() as u32).map(NodeId::new).any(|n| {
            if d.kind(n) != NodeKind::Element {
                return false;
            }
            let attr = match d.str(n) {
                t if t.eq_ignore_ascii_case("updateValue") => "target",
                t if t.eq_ignore_ascii_case("mathInput") || t.eq_ignore_ascii_case("textInput") => {
                    "bindValueTo"
                }
                _ => return false,
            };
            d.attr_peek(n, attr)
                .is_some_and(|a| match d.attr_children(a) {
                    [m] if d.is_macro(*m) && !d.macro_has_index(*m) => d
                        .macro_path(*m)
                        .last()
                        .is_some_and(|&last| d.strings.get(last).trim() == name),
                    _ => false,
                })
        })
    }

    /// How many coordinates the point reference `p` names has at load where
    /// a reader decides them: its `coords` one `$name` of a `<mathInput>`,
    /// whose prefill, or content, is written as a tuple (`(1,2)`: 2). None
    /// otherwise. Names are matched as written, wherever they are (#5179,
    /// INTERACTION-1.6).
    pub(crate) fn ref_dims_at_load(&self, p: RefId) -> Option<usize> {
        let (d, rd) = (self.p.rd.dast, &self.p.rd);
        let plan = &self.p.ar.refs[p.index()];
        if plan.node == NodeId::NONE {
            return None;
        }
        let k = match &plan.entries[..] {
            [] if plan.prop.is_none() => None,
            [one] => Some(usize::try_from(one.index.constant_value()?).ok()?),
            _ => return None,
        };
        let named = |tag: &str, name: &str| {
            let mut found = (0..d.len() as u32).map(NodeId::new).filter(|&n| {
                d.kind(n) == NodeKind::Element
                    && d.str(n).eq_ignore_ascii_case(tag)
                    && d.attr_peek(n, "name")
                        .and_then(|a| rd.attr_text(a))
                        .is_some_and(|t| t.trim() == name)
            });
            // One of that name, else none: a name written twice is not
            // guessed at.
            match (found.next(), found.next()) {
                (Some(n), None) => Some(n),
                _ => None,
            }
        };
        let [last] = d.macro_path(plan.node) else {
            return None;
        };
        let written = d.strings.get(*last).trim();
        // An entry of a list (`$l[1]`) written as references
        // (`<list>$P $Q</list>`): the k-th of them.
        let point = match k {
            None => written,
            Some(k) => {
                let list = named("list", written)?;
                let mut refs = Vec::new();
                for &c in d.children(list) {
                    match d.kind(c) {
                        NodeKind::Text if d.str(c).trim().is_empty() => {}
                        _ if d.is_macro(c) && !d.macro_has_index(c) => refs.push(c),
                        _ => return None,
                    }
                }
                let m = *refs.get(k.checked_sub(1)?)?;
                let [one] = d.macro_path(m) else {
                    return None;
                };
                d.strings.get(*one).trim()
            }
        };
        let node = named("point", point)?;
        let name = match d.attr_children(d.attr_peek(node, "coords")?) {
            [m] if d.is_macro(*m) && !d.macro_has_index(*m) => match d.macro_path(*m) {
                [last] => d.strings.get(*last).trim(),
                _ => return None,
            },
            _ => return None,
        };
        let input = named("mathInput", name)?;
        if d.attr_peek(input, "bindValueTo").is_some() {
            return None;
        }
        let text = match d.attr_peek(input, "prefill") {
            Some(a) => rd.attr_text(a)?,
            None => {
                if !d
                    .children(input)
                    .iter()
                    .all(|&n| d.kind(n) == NodeKind::Text)
                {
                    return None;
                }
                d.children(input).iter().map(|&n| d.str(n)).collect()
            }
        };
        crate::compile::tuple_dims(&text)
    }

    /// Whether the element is a `copyWithState`.
    pub(crate) fn copies_state(&self) -> bool {
        self.elem().copy == crate::dast::CopyKind::CopyWithState
    }

    /// The tag of the `<vector>` or `<matrix>` this element, a matrix
    /// input, is bound to, whose size it keeps (#5249).
    pub(crate) fn matrix_input_fixed_bound(&self) -> Option<&'static str> {
        self.p.rd.matrix_input_fixed_bound(self.t, self.e)
    }

    /// The tag of the `<vector>` or `<matrix>` the matrix input that `p`
    /// names, whole or one of its props, is bound to (#5249): the size of
    /// what is bound can't change, and nor can the input's.
    pub(crate) fn ref_matrix_input_fixed_bound(&self, p: RefId) -> Option<&'static str> {
        let r = &self.p.ar.refs[p.index()];
        if !r.entries.is_empty() || !r.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let Some(&Step::Elem(last)) = r.steps.last() else {
            return None;
        };
        let t = self.p.rd.template_up(self.t, r.hops);
        let (t, last) = self.written_at(t, last);
        self.p.rd.matrix_input_fixed_bound(t, last)
    }

    /// Whether `p` names a `<matrixInput>` that keeps its size: its
    /// `showSizeControls` is `false` as written (#5179, ACTIONS-1.4).
    pub(crate) fn ref_is_fixed_size_matrix(&self, p: RefId) -> bool {
        self.ref_written_tag(p)
            .is_some_and(|t| t.eq_ignore_ascii_case("matrixInput"))
            && self
                .ref_attr_written(p, "showSizeControls")
                .flatten()
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"))
    }

    /// The dimensions of the points other `<updateValue>`s set the whole
    /// list that `p`, an entry of it (`$l[1]`), indexes into, each the
    /// first tuple of a newValue written as tuples (`(1,2,3) (4,5,6)`): a
    /// write to the entry of another dimension then changes nothing
    /// (#5179, INTERACTION-1.6). Names are matched as written, wherever
    /// they are.
    pub(crate) fn entry_dims_set_elsewhere(&self, p: RefId) -> Vec<usize> {
        let plan = &self.p.ar.refs[p.index()];
        let d = self.p.rd.dast;
        if plan.node == NodeId::NONE || !d.is_macro(plan.node) || !d.macro_has_index(plan.node) {
            return Vec::new();
        }
        let Some(&last) = d.macro_path(plan.node).last() else {
            return Vec::new();
        };
        let name = d.strings.get(last).trim();
        let rd = &self.p.rd;
        (0..d.len() as u32)
            .map(NodeId::new)
            .filter(|&n| {
                d.kind(n) == NodeKind::Element && d.str(n).eq_ignore_ascii_case("updateValue")
            })
            .filter(|&n| {
                d.attr_peek(n, "target")
                    .is_some_and(|a| match d.attr_children(a) {
                        [m] if d.is_macro(*m) && !d.macro_has_index(*m) => d
                            .macro_path(*m)
                            .last()
                            .is_some_and(|&l| d.strings.get(l).trim() == name),
                        _ => false,
                    })
            })
            .filter_map(|n| {
                let text = rd.attr_text(d.attr_peek(n, "newValue")?)?;
                let first = text.trim().split_inclusive(')').next()?.to_string();
                crate::compile::tuple_dims(&first)
            })
            .collect()
    }

    /// The tags of the elements a document writes with the name that
    /// reference `p` ends on, as written: the components a target whose
    /// type a value decides may be (`$t`, one in each case of a
    /// conditional, #5179). Names are matched as written, wherever they
    /// are.
    pub(crate) fn ref_named_tags(&self, p: RefId) -> Vec<String> {
        let plan = &self.p.ar.refs[p.index()];
        let d = self.p.rd.dast;
        let Some(&last) = d.macro_path(plan.node).last() else {
            return Vec::new();
        };
        let name = d.strings.get(last).trim();
        (0..d.len() as u32)
            .map(NodeId::new)
            .filter(|&n| {
                d.kind(n) == NodeKind::Element
                    && d.attr_peek(n, "name")
                        .is_some_and(|a| match d.attr_children(a) {
                            [k] => d.kind(*k) == NodeKind::Text && d.str(*k).trim() == name,
                            _ => false,
                        })
            })
            .map(|n| d.str(n).to_string())
            .collect()
    }

    /// The tag written for the element reference `p` names by a path of
    /// names alone (a `<subsection>` of the section type): None for any
    /// other reference, or an element written nowhere.
    pub(crate) fn ref_written_tag(&self, p: RefId) -> Option<&str> {
        let node = self.ref_written_row(p)?.node;
        (node != NodeId::NONE).then(|| self.p.rd.dast.str(node))
    }

    /// Why bare reference `p`, an action's target, names no one component:
    /// the wrapper of several it names (a `<group>` of several, a
    /// `<repeat>`, a `<repeatForSequence>`), as written, and what to write
    /// instead, where one of them has a name (ACTIONS-1.6). None when it
    /// names anything else.
    pub(crate) fn names_several(&self, p: RefId) -> Option<(String, Option<String>)> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rd, d) = (&self.p.rd, self.p.rd.dast);
        let shown = self.ref_shown(p);
        let one = if matches!(
            self.ref_written_tag(p),
            Some("repeat" | "repeatForSequence")
        ) {
            Some(format!("{shown}[1]"))
        } else {
            let (gt, ge) = rd.group_of_several(&self.p.ar, self.t, p)?;
            let name = rd.elem_children(gt, ge).iter().find_map(|&k| {
                let node = rd.referent_row(gt, k).node;
                (node != NodeId::NONE)
                    .then(|| rd.attr_text(d.attr_peek(node, "name")?))
                    .flatten()
            });
            name.map(|name| format!("{shown}.{}", name.trim()))
        };
        Some((shown, one))
    }

    /// What boolean parameter `attr` of a selection says (CHOICES-2.6):
    /// None where one other selection's pick says it. A number or a text is
    /// no boolean (VALUES-1.4): a warning at the reference, and false.
    pub(crate) fn flag_param(&mut self, attr: &str) -> Result<Option<bool>> {
        // Where it is written: here, or on what this one extends or copies.
        let (mut t, mut e) = (self.t, self.e);
        for _ in 0..32 {
            let row = self.p.rd.referent_row(t, e);
            let node = row.attr_node(self.p.rd.dast, attr);
            if node != NodeId::NONE
                && self.p.rd.dast.kind(node) == NodeKind::Element
                && let Some(a) = self.p.rd.dast.attr_peek(node, attr)
            {
                return self.p.flag_param(a, (t, e), attr);
            }
            let next = row
                .extend
                .and_then(|p| self.p.rd.read_target(&self.p.ar, t, p));
            let Some(next) = next else { break };
            (t, e) = next;
        }
        Err(Error::AttributeWrittenAsReference { attr: attr.into() })
    }

    /// The value reference `p` names, as it is written: the text of a
    /// `<number>`, `<math>`, `<text>` or `<boolean>` that writes text alone, one that
    /// extends or holds another such, or a list's entry written so. None
    /// where only a build knows it. Whether a reader can change it is not
    /// told: what is made from the text must read `p` too.
    pub(crate) fn known_text(&self, p: RefId) -> Option<String> {
        self.known_text_from(self.t, p, 0)
    }

    fn known_text_from(&self, t: TemplateId, p: RefId, depth: u8) -> Option<String> {
        if depth > 16 {
            return None;
        }
        let plan = &self.p.ar.refs[p.index()];
        if plan.then.is_some() || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let Some(&Step::Elem(e)) = plan.steps.last() else {
            return None;
        };
        let rt = self.p.rd.template_up(t, plan.hops);
        let row = self.p.rd.referent_row(rt, e);
        let ty = row.component_type;
        // A module attribute an instance writes: its text there, not the
        // default's (ADR 0117, #4944).
        if let Some((module, a)) = self.p.rd.module_attr(&self.p.ar, rt, e) {
            // One a `copyWithState` writes is not taken: not known here.
            if self.p.rd.referent_row(rt, module).copy == CopyKind::CopyWithState {
                return None;
            }
            let text = self.p.rd.attr_text(a)?;
            return match &plan.entries[..] {
                // A list's, [`Self::known_list_texts`].
                [] if plan.prop.is_none() && ty.entry_row().is_none() => {
                    Some(text.trim().to_string())
                }
                [entry] if ty.entry_row().is_some() => {
                    let k = usize::try_from(entry.index.constant_value()?).ok()?;
                    let pieces = crate::components::values::list::split_pieces(&text);
                    k.checked_sub(1)
                        .and_then(|i| pieces.get(i))
                        .map(|t| t.trim().to_string())
                }
                _ => None,
            };
        }
        let record = self.p.parsed.record_ref(rt, e)?;
        if let [entry] = &plan.entries[..] {
            let k = usize::try_from(entry.index.constant_value()?).ok()?;
            // A sort's entries are not in the order written.
            if ty.entry_row().is_none() || ty.live_len().is_some() || row.extend.is_some() {
                return None;
            }
            let pieces = record.list_pieces();
            // An entry by its place, each piece before it one entry.
            for (i, piece) in pieces.iter().take(k).enumerate() {
                let text = match piece {
                    record::ListPiece::Text(text) => Some(text.trim().to_string()),
                    record::ListPiece::Math(_) => None,
                    record::ListPiece::Reference(q) | record::ListPiece::Element(q) => {
                        Some(self.known_text_from(rt, *q, depth + 1)?)
                    }
                };
                if i + 1 == k {
                    return text;
                }
            }
            return None;
        }
        let whole = plan.prop.is_none_or(|rp| {
            (ty.def().default_prop).is_some_and(|d| ty.resolve_prop(d) == Some(rp.sel))
        });
        if !plan.entries.is_empty() || !whole || row.node == NodeId::NONE {
            return None;
        }
        let d = self.p.rd.dast;
        if d.kind(row.node) != NodeKind::Element
            || !matches!(d.str(row.node), "number" | "math" | "text" | "boolean")
            || !d
                .attrs(row.node)
                .all(|a| matches!(d.attr_name(a), "name" | "hide" | "extend" | "copy"))
        {
            return None;
        }
        let kids = d.children(row.node);
        let blank = kids
            .iter()
            .all(|&k| d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty());
        if blank {
            return self.known_text_from(rt, row.extend?, depth + 1);
        }
        if row.extend.is_some() {
            return None;
        }
        if let ChildValue::Reference(q) = record.child_value().value {
            return self.known_text_from(rt, q, depth + 1);
        }
        kids.iter()
            .map(|&k| (d.kind(k) == NodeKind::Text).then(|| d.str(k)))
            .collect::<Option<String>>()
            .map(|text| text.trim().to_string())
    }

    /// The first value, the step and the count of the `<sequence>` of
    /// numbers reference `p` names whole by a path of names alone, where
    /// each parameter is written literally. None for anything else.
    pub(crate) fn known_run(&self, p: RefId) -> Option<(f64, f64, f64)> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.then.is_some()
            || plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(e)) = plan.steps.last() else {
            return None;
        };
        let rt = self.p.rd.template_up(self.t, plan.hops);
        let row = self.p.rd.referent_row(rt, e);
        let d = self.p.rd.dast;
        let numbers = crate::components::values::sequence::is_static_sequence(row.component_type)
            && row.extend.is_none()
            && (d.attr_peek(row.attr_node(d, "type"), "type"))
                .is_none_or(|a| (self.p.rd.attr_text(a)).is_some_and(|ty| ty.trim() == "number"));
        let run = numbers.then(|| self.p.rd.literal_sequence_run(row))??;
        (run.0.is_finite() && run.1.is_finite() && run.2.is_finite()).then_some(run)
    }

    /// The text of each entry of the list reference `p` names whole by a
    /// path of names alone, where the DoenetML fixes each: the list a
    /// module attribute gives, written by the instance or its default
    /// (#4944). None for anything else, or an entry not known so.
    pub(crate) fn known_list_texts(&self, p: RefId) -> Option<Vec<String>> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.then.is_some()
            || plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(e)) = plan.steps.last() else {
            return None;
        };
        let rt = self.p.rd.template_up(self.t, plan.hops);
        let row = self.p.rd.referent_row(rt, e);
        // Capped, as a copy of its module may give it any count.
        if row.component_type.entry_row().is_none()
            || row.extend.is_some() && !row.cloned
            || !self.p.rd.declares_module_attr(&self.p.ar, rt, e)
        {
            return None;
        }
        // What the module instance writes; one a `copyWithState` writes is
        // not taken (a warning at it), as its referent's state is kept.
        // Else the default's, a clone's its original's (a list in a copy's
        // iteration).
        let (mut at, mut x) = (rt, e);
        let record = loop {
            if let Some(a) = self.given_attr(at, x) {
                let text = self.p.rd.attr_text(a)?;
                return Some(crate::components::values::list::split_pieces(&text));
            }
            let row = self.p.rd.referent_row(at, x);
            if self.p.rd.module_attr(&self.p.ar, at, x).is_none()
                && let Some(record) = self.p.parsed.record_ref(at, x)
            {
                break record;
            }
            if !row.cloned {
                return None;
            }
            (at, x) = self.p.rd.read_target(&self.p.ar, at, row.extend?)?;
        };
        record
            .list_pieces()
            .iter()
            .map(|piece| match piece {
                record::ListPiece::Text(text) => Some(text.trim().to_string()),
                record::ListPiece::Math(_) => None,
                record::ListPiece::Reference(q) | record::ListPiece::Element(q) => {
                    self.known_text_from(at, *q, 1)
                }
            })
            .collect()
    }

    /// The module attribute an instance that isn't a `copyWithState`
    /// writes for element `x` of template `at`.
    fn given_attr(&self, at: TemplateId, x: ElemId) -> Option<crate::dast::AttrId> {
        let (module, a) = self.p.rd.module_attr(&self.p.ar, at, x)?;
        (self.p.rd.referent_row(at, module).copy != CopyKind::CopyWithState).then_some(a)
    }

    /// `doenet-w0186` at each `copyWithState` of a module whose attribute
    /// reaches this element, made in an iteration in it: its picks are the
    /// state the copy keeps (COPIES-1.3, #4944). False when none reaches it.
    pub(crate) fn warn_held_module_attrs(&mut self) -> bool {
        self.p.warn_held_module_attrs(self.t, self.e, None)
    }

    /// The literal text the element reference `p` names by a path of names
    /// alone writes for attribute `name` (`includeAutoName`, a division's
    /// `type`), trimmed: None when it does not write it, writes it as a
    /// reference, or `p` names no element so.
    pub(crate) fn ref_written_text(&self, p: RefId, name: &str) -> Option<String> {
        let row = self.ref_written_row(p)?;
        let rd = &self.p.rd;
        let node = row.attr_node(rd.dast, name);
        if node == NodeId::NONE {
            return None;
        }
        let a = rd.dast.attr_peek(node, name)?;
        rd.attr_text(a).map(|text| text.trim().to_string())
    }

    /// Reference `p`, which names an element by a path of names alone
    /// ([`PlanCtx::ref_elem_type`]), reading that element's prop `name`
    /// instead, its spelling in any case (`sortByProp`): None when it
    /// names no element so, or its type has no such prop.
    /// References to the `hide` of each element on the path of operand
    /// `p`, an element written among this element's children (a `<group>`
    /// of one, then what it holds): what hides that operand here (#2982).
    /// None for one a `$ref` names, which is shown wherever its source is
    /// hidden, and for any path but one of elements. An entry of a list
    /// written there (a `<shuffle>`'s inside a `<sort>`, #4178) is hidden
    /// by that entry's hide too. Beside them, the operand's own `hide`:
    /// the last element's, or that entry's (`$s[k].hide`, #2982).
    pub(crate) fn path_hides(&mut self, p: RefId) -> Option<(Vec<RefId>, Option<RefId>)> {
        let r = &self.p.ar.refs[p.index()];
        let entry = match &r.entries[..] {
            [] => None,
            [e] if e.width == 1 => Some(e.index.constant_value()?),
            _ => return None,
        };
        if let Some(k) = entry {
            let mut whole = r.clone();
            whole.entries = Vec::new();
            let whole = self.p.ar.push_ref(whole);
            let n = self.static_entries(whole)?;
            let k = usize::try_from(k).ok().filter(|k| (1..=n).contains(k))?;
            let mut list = self.p.ar.refs[p.index()].clone();
            list.entries = Vec::new();
            list.prop = None;
            let list = self.p.ar.push_ref(list);
            // A part of a referenced list is shown though the list is
            // hidden (INHERITANCE-2.4): only its own entry's hide counts.
            let node = self.p.ar.refs[p.index()].node;
            let macro_ref =
                node != NodeId::NONE && self.p.rd.dast.kind(node) == crate::dast::NodeKind::Macro;
            let mut out = if macro_ref {
                Vec::new()
            } else {
                self.path_hides(list)?.0
            };
            let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, list)?;
            let row = self.p.rd.referent_row(rt, re);
            let capped = row.component_type.live_len().is_some();
            // Whether anything written in the list could hide an entry by
            // its own: a `hide`, an extend, a collection or a reference.
            fn may_hide(d: &crate::dast::Dast, n: NodeId) -> bool {
                d.children(n).iter().any(|&c| match d.kind(c) {
                    crate::dast::NodeKind::Element => {
                        d.attr_peek(c, "hide").is_some()
                            || d.attr_peek(c, "extend").is_some()
                            || d.str(c).eq_ignore_ascii_case("collect")
                            || may_hide(d, c)
                    }
                    crate::dast::NodeKind::Macro => true,
                    _ => false,
                })
            }
            let written = row.node != NodeId::NONE && row.extend.is_none() && !row.cloned;
            let own = if capped && macro_ref && written && !may_hide(self.p.rd.dast, row.node) {
                None
            } else if capped && macro_ref {
                // Through a reference only the entry's own hide carries:
                // an ordered list's own-hide cell for it (#2982), zero
                // where it reads none.
                ListShape::new(row.component_type, None)
                    .own_hides()
                    .then(|| {
                        let mut one = self.p.ar.refs[p.index()].clone();
                        one.then = Some(ValueText {
                            latex: false,
                            boolean: false,
                            number: false,
                            hide: false,
                            entry_hide: Some(EntryHide::Own),
                            words: None,
                            whether: None,
                        });
                        self.p.ar.push_ref(one)
                    })
            } else if capped {
                self.entry_hides(list, n)
                    .and_then(|hides| hides.get(k - 1).copied())
            } else {
                // A typed list: where its children are elements, its
                // `k`-th entry is its `k`-th child, whose own hide is the
                // entry's (#4502); where they are text, nothing hides one.
                let kids: Vec<ElemId> = row
                    .children
                    .iter()
                    .filter_map(|c| match c {
                        Child::Elem(x) => Some(*x),
                        _ => None,
                    })
                    .collect();
                if kids.is_empty() {
                    None
                } else {
                    if kids.len() != n {
                        return None;
                    }
                    let mut kid = self.p.ar.refs[list.index()].clone();
                    kid.steps.push(Step::Elem(kids[k - 1]));
                    let kid = self.p.ar.push_ref(kid);
                    Some(self.ref_prop(kid, "hide")?)
                }
            };
            out.extend(own);
            return Some((out, own));
        }
        let is_ref =
            r.node != NodeId::NONE && self.p.rd.dast.kind(r.node) == crate::dast::NodeKind::Macro;
        if !r.steps.iter().all(|s| match s {
            Step::Elem(_) => true,
            Step::Iter(_) => !is_ref,
            _ => false,
        }) {
            return None;
        }
        // A `$ref` to a component: what hides it is its source's own
        // `hide` (#4502), not what is around the source.
        if is_ref {
            let mut plan = r.clone();
            plan.prop = None;
            plan.entries = Vec::new();
            let q = self.p.ar.push_ref(plan);
            // A bare reference to an input, an answer, an award or a choice is its value,
            // which hides by nothing (REFERENCES-1.3).
            let ty = self.reference_type(q).ok()??;
            if ty.bare_reference_is_value() {
                return None;
            }
            // A source that writes no `hide` and extends nothing is never
            // hidden by its own: nothing to plan.
            let (rt, x) = self.p.rd.read_target(&self.p.ar, self.t, q)?;
            let row = self.p.rd.referent_row(rt, x);
            let d = self.p.rd.dast;
            if row.extend.is_none()
                && row.node != NodeId::NONE
                && d.attr_peek(row.node, "hide").is_none()
                && d.attr_peek(row.node, "extend").is_none()
            {
                return Some((Vec::new(), None));
            }
            let own = self.ref_prop(q, "hide");
            return Some((own.into_iter().collect(), own));
        }
        if r.hops != 0 {
            return None;
        }
        let steps = r.steps.clone();
        // An item of a repeat is hidden with it: read only where one writes
        // its `hide`, as there are as many as the repeat makes.
        let repeated = steps.iter().any(|s| matches!(s, Step::Iter(_)));
        let mut out = Vec::with_capacity(steps.len());
        let mut own = None;
        for n in 1..=steps.len() {
            let mut plan = self.p.ar.refs[p.index()].clone();
            plan.steps = steps[..n].to_vec();
            plan.prop = None;
            plan.entries = Vec::new();
            let q = self.p.ar.push_ref(plan);
            own = match repeated {
                true => self.own_hide(q),
                false => self.ref_prop(q, "hide"),
            };
            out.extend(own);
        }
        Some((out, own))
    }

    /// The `hide` of the element `q` names through elements and the
    /// iterations of repeats, an iteration named whole being its one
    /// component. None where nothing hides it by its own.
    fn own_hide(&mut self, q: RefId) -> Option<RefId> {
        let (t, x) = self.p.rd.target_in_iterations(&self.p.ar, self.t, q)?;
        if !self.may_hide(t, x) {
            return None;
        }
        let whole = matches!(self.p.ar.refs[q.index()].steps.last(), Some(Step::Iter(_)));
        let q = match whole {
            true => self.child_of(q, x),
            false => q,
        };
        self.ref_prop(q, "hide")
    }

    /// The element written for entry `p` of a list (`$vl.vectors[2]`),
    /// when the list it names by a path of names alone holds only elements
    /// of type `ty`, one an entry, and the index is a literal: a vector's
    /// own `tail`, which the list's entry, a displacement, doesn't keep
    /// (#5315). None for anything else.
    pub(crate) fn entry_element(&mut self, p: RefId, ty: ComponentType) -> Option<RefId> {
        let r = &self.p.ar.refs[p.index()];
        let [entry] = &r.entries[..] else {
            return None;
        };
        if r.hops != 0 || !r.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let k = entry.index.constant_value()?;
        let mut plan = r.clone();
        plan.prop = None;
        plan.entries = Vec::new();
        let list = self.p.ar.push_ref(plan);
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, list)?;
        let rd = &self.p.rd;
        let mut kids = Vec::new();
        for c in &rd.own_row(rt, re).children {
            match c {
                Child::Elem(x) if rd.own_row(rt, *x).component_type == ty => kids.push(*x),
                Child::Text(t) if rd.dast.strings.get(*t).trim().is_empty() => {}
                _ => return None,
            }
        }
        let kid = *kids.get(usize::try_from(k).ok()?.checked_sub(1)?)?;
        Some(self.child_of(list, kid))
    }

    /// References to the hide of each of the `n` entries of the capped
    /// list that `p` names as a whole, when one can hide but with the list
    /// (a sort's entry while its operand is hidden, #2982): what leaves an
    /// entry out of the list's text. None where none can.
    pub(crate) fn entry_hides(&mut self, p: RefId, n: usize) -> Option<Vec<RefId>> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
        let ty = self.p.rd.referent_row(rt, re).component_type;
        ty.live_len()?;
        // Whether an entry can hide but with the list: an element among
        // its children, or in one of them (a `<group>` of one), writes its
        // `hide`. Read from the rows, as the list may be planned later.
        let rd = &self.p.rd;
        let d = rd.dast;
        let writes = |t: TemplateId, k: ElemId| {
            let node = rd.own_row(t, k).node;
            node != NodeId::NONE && d.attr_peek(node, "hide").is_some()
        };
        // Its own, or that of the component each iteration of a repeat is.
        let writes_hide = |k: ElemId| {
            writes(rt, k)
                || matches!(rd.own_row(rt, k).body, Body::Repeat { template }
                    if rd.one_elem(template).is_some_and(|x| writes(template, x)))
        };
        let kids = |e: ElemId| {
            rd.own_row(rt, e)
                .children
                .iter()
                .filter_map(|c| match c {
                    Child::Elem(k) => Some(*k),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let hides = kids(re)
            .into_iter()
            .any(|k| writes_hide(k) || kids(k).into_iter().any(writes_hide));
        if !hides {
            return None;
        }
        let shape = ty.shape();
        let slots = shape.hide_slots(ty.prop_defs().len() + shape.list_props(n));
        let base = self.p.ar.refs[p.index()].clone();
        Some(
            slots
                .map(|i| {
                    let mut plan = base.clone();
                    plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(i))));
                    self.p.ar.push_ref(plan)
                })
                .collect(),
        )
    }

    /// The hide of each of the `n` entries of the list `p` names whole,
    /// None for one nothing hides, where what is written in the list can
    /// hide one: an element that writes its `hide` or extends what may, or
    /// a reference to one (LISTS-1.5, INHERITANCE-2.4, #4278). None where
    /// none can, or which entry is whose isn't known.
    pub(crate) fn child_hides(&mut self, p: RefId, n: usize) -> Option<Vec<Option<RefId>>> {
        self.child_hides_within(p, n, 0)
    }

    fn child_hides_within(&mut self, p: RefId, n: usize, depth: u8) -> Option<Vec<Option<RefId>>> {
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
        let row = self.p.rd.referent_row(rt, re);
        // A sort's or a shuffle's entries are not in the order written.
        let ty = row.component_type;
        if ty.entry_row().is_none() || ListShape::new(ty, None).own_hides() {
            return None;
        }
        let capped = ty.live_len().is_some();
        let extend = row.extend;
        let kids: Vec<ElemId> = row
            .children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(x) => Some(*x),
                _ => None,
            })
            .collect();
        let repeats = |k: ElemId| matches!(self.p.rd.own_row(rt, k).body, Body::Repeat { .. });
        if !capped && kids.len() == n && !kids.iter().any(|&k| repeats(k)) {
            if !kids.iter().any(|&k| self.may_hide(rt, k)) {
                return None;
            }
            return kids
                .into_iter()
                .map(|k| {
                    let kid = self.child_of(p, k);
                    self.ref_prop(kid, "hide").map(Some)
                })
                .collect();
        }
        let pieces = self.p.parsed.record_ref(rt, re)?.list_pieces().to_vec();
        // The same list again: its source's entries.
        if pieces.is_empty()
            && let Some(x) = extend
            && depth < 16
        {
            let x = self.seen_from(p, x)?;
            return self.child_hides_within(x, n, depth + 1);
        }
        let mut out = Vec::with_capacity(n);
        for piece in pieces {
            let (q, hide) = match piece {
                record::ListPiece::Text(_) | record::ListPiece::Math(_) => {
                    out.push(None);
                    continue;
                }
                record::ListPiece::Element(q) => {
                    let Some(&Step::Elem(k)) = self.p.ar.refs[q.index()].steps.last() else {
                        return None;
                    };
                    let kid = self.child_of(p, k);
                    let hide = match self.may_hide(rt, k) {
                        true => Some(self.ref_prop(kid, "hide")?),
                        false => None,
                    };
                    (kid, hide)
                }
                record::ListPiece::Reference(q) => {
                    let q = self.seen_from(p, q)?;
                    (q, self.bare_ref_hide(q))
                }
            };
            // As many entries as the run says: which is whose isn't known.
            let written = self.written_items(q);
            if capped
                && written.is_none()
                && (self.p.is_conditional(self.t, q)
                    || (self.p).live_piece(self.t, q, &mut Vec::new(), false, true))
            {
                return None;
            }
            // A list there gives each of its entries, hidden with it.
            let (count, own) = match self.reference_entries(q) {
                Some(entries) => (
                    entries.len(),
                    match hide {
                        None if depth < 16 => self.child_hides_within(q, entries.len(), depth + 1),
                        _ => None,
                    },
                ),
                // A repeat of a written count gives that many, each hidden
                // with it or by its own.
                None => match written {
                    Some(count) if hide.is_none() => {
                        let own = (1..=count).map(|i| {
                            let mut item = self.p.ar.refs[q.index()].clone();
                            item.steps.push(Step::Iter(IndexPlan::constant(i as i64)));
                            let item = self.p.ar.push_ref(item);
                            self.own_hide(item)
                        });
                        (count, Some(own.collect()))
                    }
                    count => (count.unwrap_or(1), None),
                },
            };
            match own {
                Some(own) => out.extend(own),
                None => out.extend(std::iter::repeat_n(hide, count)),
            }
        }
        (out.len() == n && out.iter().any(Option::is_some)).then_some(out)
    }

    /// A reference to child `k` of what `p` names whole.
    fn child_of(&mut self, p: RefId, k: ElemId) -> RefId {
        let mut kid = self.p.ar.refs[p.index()].clone();
        kid.steps.push(Step::Elem(k));
        self.p.ar.push_ref(kid)
    }

    /// Reference `q`, planned where what `p` names by a path of names alone
    /// stands, as it is read from here.
    fn seen_from(&mut self, p: RefId, q: RefId) -> Option<RefId> {
        let from = &self.p.ar.refs[p.index()];
        if !from.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let hops = from.hops;
        let mut plan = self.p.ar.refs[q.index()].clone();
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        plan.hops += hops;
        Some(self.p.ar.push_ref(plan))
    }

    pub(crate) fn ref_prop(&mut self, p: RefId, name: &str) -> Option<RefId> {
        let ty = self.ref_elem_type(p)?;
        self.prop_as(p, ty, name)
    }

    /// Property `name` of what a link leads to ([`ref_prop`](Self::ref_prop)),
    /// one named in the cases of a conditional (`to="$cc.b"`) too.
    pub(crate) fn linked_prop(&mut self, p: RefId, name: &str) -> Option<RefId> {
        let plan = &self.p.ar.refs[p.index()];
        let in_cases = match plan.steps.last() {
            Some(Step::Iface(cid, id)) if plan.prop.is_none() && plan.entries.is_empty() => {
                self.p.rd.iface_join(*cid, id)
            }
            _ => None,
        };
        let ty = in_cases.or_else(|| self.ref_elem_type(p))?;
        self.prop_as(p, ty, name)
    }

    /// Property `name` of what `p` names, of type `ty`.
    fn prop_as(&mut self, p: RefId, ty: ComponentType, name: &str) -> Option<RefId> {
        let sel = ty.resolve_prop(name).or_else(|| {
            let spelled = ty
                .prop_defs()
                .iter()
                .map(|d| d.name)
                .chain(ty.def().combined_props.iter().map(|(n, _)| *n))
                .chain(ty.alternate_names().map(|(n, _)| n))
                .find(|n| n.eq_ignore_ascii_case(name))?;
            ty.resolve_prop(spelled)
        })?;
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(ty, sel));
        Some(self.p.ar.push_ref(plan))
    }

    /// A reference to how many items the collection `p` names holds, when
    /// it names, by a path of names alone, one that lists items (LISTS-1.1): a
    /// repeat's iterations (its count) or a collect's gathered components.
    /// None for anything else.
    pub(crate) fn items_count(&mut self, p: RefId) -> Option<RefId> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        let ty = self.ref_elem_type(p)?;
        if !ty.lists_items() {
            return None;
        }
        let pi = ty.count_prop().or_else(|| {
            ty.aggregate_prop(
                crate::components::AggOp::Count,
                crate::components::Collection::Gathered,
            )
        })?;
        self.ref_prop(p, ty.prop_defs()[pi].name)
    }

    /// A reference to how many items the list of components `p` names
    /// whole holds (`numItems`): None for anything else.
    pub(crate) fn item_list_count(&mut self, p: RefId) -> Option<RefId> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        self.ref_elem_type(p)
            .filter(|ty| ty.plays(Role::ItemList))?;
        self.ref_prop(p, "numItems")
    }

    /// How many items the element reads of each collection whose count only
    /// the run knows: [`MAX_LIVE_ITEMS`], or as many as the load found there
    /// (`LiveNeeds`), up to what an operator reads.
    ///
    /// [`MAX_LIVE_ITEMS`]: crate::components::operators::sort::MAX_LIVE_ITEMS
    pub(crate) fn live_cap(&self) -> usize {
        self.live_cap_from(crate::components::operators::sort::MAX_LIVE_ITEMS)
    }

    /// [`live_cap`](Self::live_cap) for one that reads `least` where the
    /// load finds no more.
    pub(crate) fn live_cap_from(&self, least: usize) -> usize {
        let most = crate::components::operators::sort::most_read(self.component_type());
        self.live_cap_up_to(least, most)
    }

    /// [`live_cap_from`](Self::live_cap_from) for one that no operator's
    /// width bounds, but `most`.
    pub(crate) fn live_cap_up_to(&self, least: usize, most: usize) -> usize {
        self.p.live_cap_at(self.node(), least, most)
    }

    /// How many items the repeat `p` names whole makes, where the DoenetML
    /// fixes it.
    pub(crate) fn written_items(&self, p: RefId) -> Option<usize> {
        self.p.written_items(self.t, p, &mut Vec::new(), false)
    }

    /// The texts chosen in a choice input `p` names, whole or by its
    /// `selectedValues`: of one that selects several their text, joined by
    /// commas; else the one chosen, where its values are named. None for
    /// anything else.
    pub(crate) fn chosen_texts(&mut self, p: RefId) -> Option<Source> {
        Some(self.choices_written(p)?.texts)
    }

    /// The choice input whose choices a text written to `p` chooses, `p`
    /// naming the list of them: its `selectedValues`, or it whole where it
    /// selects several (choiceInput.write).
    pub(crate) fn choices_written(&mut self, p: RefId) -> Option<ChoicesWritten> {
        let seq = self.p.rd.live_sequence(&self.p.ar, self.t, p)?;
        let name = self.ref_prop_name(p);
        if !matches!(name.as_deref(), None | Some("selectedValues" | "values")) {
            return None;
        }
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = None;
        let whole = self.p.ar.push_ref(plan.clone());
        let ty = self.ref_elem_type(whole)?;
        let text = ["selectedValue", "responseValues"][usize::from(seq.several)];
        let at = PropAt::Position(ty.prop_index(text)?);
        plan.prop = Some(RefProp::of(ty, PropSel::At(at)));
        Some(ChoicesWritten {
            input: whole,
            several: seq.several,
            texts: Source::reference(self.p.ar.push_ref(plan)),
        })
    }

    /// The capped list `p` names whole, one [`Self::capped_items`] reads: a
    /// list of a live length (ADR 0129), or a named sequence of one
    /// (`$ci.selectedValues`, a bare `$ci` that selects several, #3691).
    pub(crate) fn names_capped(&mut self, p: RefId) -> Option<NamesCapped> {
        if let Some(seq) = self.p.rd.live_sequence(&self.p.ar, self.t, p) {
            return Some(NamesCapped {
                sequence: true,
                entries: seq.entries,
                several: seq.several,
                in_cases: false,
            });
        }
        if self.ref_prop_name(p).is_some() {
            return None;
        }
        let in_cases = self.names_in_cases(p);
        // In a pick of a select too. One by an index that may name nothing
        // (`$r[$i]`) is one blank there, which an operator counts.
        let picked = self.names_by_index(p)
            && !(self.p.ar.refs[p.index()].steps.iter()).any(|s| {
                matches!(
                    s,
                    Step::Iter(_) | Step::Item(crate::components::Collection::Gathered, _)
                )
            });
        if in_cases || picked {
            self.named_type(p)?.live_len()?;
        } else {
            self.reference_type(p).ok().flatten()?.live_len()?;
        }
        Some(NamesCapped {
            sequence: false,
            entries: None,
            several: false,
            in_cases,
        })
    }

    /// Whether `p` names whole what every branch of a choice declares, by
    /// that name (`$cc.x`), or the list each case holds, by the choice's.
    fn names_in_cases(&self, p: RefId) -> bool {
        let r = &self.p.ar.refs[p.index()];
        r.prop.is_none()
            && r.entries.is_empty()
            && matches!(r.steps.split_last(), Some((Step::Iface(_, path), before))
                if (!path.is_empty() || self.p.lists_in_cases(p).is_some())
                    && before.iter().all(|s| matches!(s, Step::Elem(_))))
    }

    /// Whether `p` names something whole by an index into a repeat, into
    /// what a collect gathers or into the picks of a select (`$r[$i]`,
    /// `$c[2]`, `$r[$i].l`, `$s.l`).
    fn names_by_index(&self, p: RefId) -> bool {
        use crate::components::Collection;
        let r = &self.p.ar.refs[p.index()];
        let index = |s: &Step| {
            matches!(
                s,
                Step::Iter(_) | Step::Item(Collection::Gathered | Collection::Picks, _)
            )
        };
        r.prop.is_none()
            && r.entries.is_empty()
            && r.then.is_none()
            && r.steps.iter().any(index)
            // Named in a pick by what every option declares, or in one.
            && !matches!(r.steps.last(), Some(Step::Item(Collection::Picks, _)))
            && r.steps
                .iter()
                .all(|s| index(s) || matches!(s, Step::Elem(_) | Step::Iface(..)))
    }

    /// The type of what [`Self::names_in_cases`] or
    /// [`Self::names_by_index`] finds `p` names.
    fn named_type(&self, p: RefId) -> Option<ComponentType> {
        (self.p.rd.ref_target_type(&self.p.ar, self.t, p).ok()).flatten()
    }

    /// `nodes`, written for what `p` names, as written, when a comma in
    /// their text is outside brackets and `p` takes one value (LISTS-1.7).
    pub(crate) fn several_for_one(&mut self, p: RefId, nodes: &[NodeId]) -> Option<String> {
        let several = self.p.rd.several_written(nodes)?;
        (!self.may_take_a_list(p)).then_some(several)
    }

    /// Whether what `p` names may take a list where one value is read: a
    /// `<mathInput list>`, named whole or by a property of it, or one a
    /// case or an option may hold.
    fn may_take_a_list(&mut self, p: RefId) -> bool {
        if self.reads_as_list(p)
            || self
                .ref_of_elem(p)
                .is_some_and(|e| self.names_list_input(e))
        {
            return true;
        }
        // A wrapper named whole, or what a case or a pick of it holds: any
        // list input written in it.
        let rd = &self.p.rd;
        let d = rd.dast;
        let plan = &self.p.ar.refs[p.index()];
        let node = match plan.steps.as_slice() {
            [Step::Iface(cid, _), ..] => {
                let at = rd.choice(*cid).at;
                rd.referent_row(at.0, at.1).node
            }
            [Step::Elem(e), rest @ ..] if !rest.iter().any(|s| matches!(s, Step::Elem(_))) => {
                rd.referent_row(rd.template_up(self.t, plan.hops), *e).node
            }
            _ => return false,
        };
        // A copy or a reference written there is followed to each element
        // of a name on its path.
        let mut inside = vec![node];
        let mut seen = crate::fx::HashSet::default();
        while let Some(n) = inside.pop() {
            if n == NodeId::NONE || !seen.insert(n) {
                continue;
            }
            match d.kind(n) {
                NodeKind::Element => {
                    if d.str(n) == "mathInput" && d.says_list(n) == Some(true) {
                        return true;
                    }
                    inside.extend_from_slice(d.children(n));
                    for from in ["extend", "copy"] {
                        if let Some(a) = d.attr_peek(n, from) {
                            inside.extend_from_slice(d.attr_children(a));
                        }
                    }
                }
                NodeKind::Macro => {
                    for &part in d.macro_path(n) {
                        let part = d.strings.get(part).trim();
                        inside.extend(
                            (0..d.len())
                                .map(NodeId::from_index)
                                .filter(|&k| d.kind(k) == NodeKind::Element)
                                .filter(|&k| {
                                    d.attr_peek(k, "name").is_some_and(|a| {
                                        d.attr_children(a).iter().any(|&c| d.str(c).trim() == part)
                                    })
                                }),
                        );
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Whether `p` names whole a math input holding a list.
    pub(crate) fn names_list_input(&self, p: RefId) -> bool {
        self.p.rd.names_list_input(&self.p.ar, self.t, p)
    }

    /// The capped list `p` names whole by a path of names alone (a
    /// selection of a computed count, a list operator over a collection
    /// whose count is a cell; ADR 0129, amended): a reference to its live
    /// length and one to each of its first `cap` entries (`$p[k]`), the
    /// missing value past its end. None for anything else.
    pub(crate) fn capped_items(&mut self, p: RefId, cap: usize) -> Option<(LiveCount, Vec<RefId>)> {
        let by_index = self.names_by_index(p);
        let r = &self.p.ar.refs[p.index()];
        // One every branch of a choice declares is what stands for them, by
        // the name (ADR 0143).
        // So is one list by an index into a repeat or a collect (`$r[$i]`).
        if self.names_in_cases(p) || by_index {
            let whole = self.p.rd.whole_cases_list(r).is_some();
            let ty = self.named_type(p)?;
            let mut count = r.clone();
            count.prop = Some(RefProp::of(
                ty,
                PropSel::At(PropAt::Position(ty.live_len()?)),
            ));
            let count = self.p.ar.push_ref(count);
            let items = (1..=cap).map(|k| self.p.entry_ref(self.t, p, k)).collect();
            return Some((
                LiveCount {
                    of: count,
                    of_nothing: match whole {
                        true => Some(0.0),
                        false => by_index.then_some(1.0),
                    },
                    shown: false,
                    each: 1,
                },
                items,
            ));
        }
        // The coordinates of a point (`$pl[2].xs`), as many as it has.
        if let Some((count, items)) = self.live_coordinates(p, cap) {
            return Some((LiveCount::of(count), items));
        }
        let r = &self.p.ar.refs[p.index()];
        if !r.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        if let Some((count, items)) = self.iterates_items(p, cap) {
            return Some((LiveCount::of(count), items));
        }
        if let Some(seq) = self.p.rd.live_sequence(&self.p.ar, self.t, p) {
            // More than are read is refused where it is one value.
            if cap > 0 && seq.entries.is_some_and(|n| n > cap) {
                return None;
            }
            let mut whole = self.p.ar.refs[p.index()].clone();
            let mut count = whole.clone();
            (whole.prop, count.prop) = (Some(seq.prop), Some(seq.live));
            let (whole, count) = (self.p.ar.push_ref(whole), self.p.ar.push_ref(count));
            let items = (1..=cap)
                .map(|k| self.p.entry_ref(self.t, whole, k))
                .collect();
            return Some((LiveCount::of(count), items));
        }
        // A math input holding a list, whose entries are its value's.
        if self.names_list_input(p) {
            let count = LiveCount::of(self.ref_prop(p, "numItems")?);
            return Some((count, self.entries_in_handle(p, cap)));
        }
        let ty = self.ref_elem_type(p)?;
        let live = ty.live_len()?;
        // A count no reference names (a chart's `numValues`) by its place.
        let name = ty.prop_defs()[live].name;
        let count = self
            .ref_prop(p, name)
            .or_else(|| self.with_private_prop(p, ty, name))?;
        let items = (1..=cap).map(|k| self.p.entry_ref(self.t, p, k)).collect();
        Some((LiveCount::of(count), items))
    }

    /// A reference to each of the first `cap` entries of the list value `p`
    /// names whole (`$p[k]`), the missing value past its end.
    fn entries_in_handle(&mut self, p: RefId, cap: usize) -> Vec<RefId> {
        (1..=cap)
            .map(|k| {
                let mut one = self.p.ar.refs[p.index()].clone();
                one.entries.push(EntryIndex {
                    index: IndexPlan::constant(k as i64),
                    width: EntryIndex::ITEM,
                });
                self.p.ar.push_ref(one)
            })
            .collect()
    }

    /// The coordinates `p` names whole of a point or a vector (`$P.xs` of
    /// one a math gives, `$pl[2].xs`), whose count a value gives: a reference
    /// to how many it has, and one to each of the first `cap`, a missing
    /// one past those a point can have. None for anything else.
    fn live_coordinates(&mut self, p: RefId, cap: usize) -> Option<(RefId, Vec<RefId>)> {
        let r = &self.p.ar.refs[p.index()];
        if !self.ref_list_parts(p) || r.then.is_some() {
            return None;
        }
        let rp = r.prop?;
        let mut count = r.clone();
        count.prop = Some(RefProp::named(rp.of, "numDimensions")?);
        let count = self.p.ar.push_ref(count);
        let most = rp.sel.parts().len();
        let items = (1..=cap)
            .map(|k| match k <= most {
                true => self.p.entry_ref(self.t, p, k),
                false => self.p.nothing_ref(p),
            })
            .collect();
        Some((count, items))
    }

    /// The pieces of a text `p` names whole (`$t.list`, #2988): a reference
    /// to how many there are and one to each of the first `cap`.
    pub(crate) fn piece_items(&mut self, p: RefId, cap: usize) -> Option<(LiveCount, Vec<RefId>)> {
        let name = self.p.rd.pieces_count(&self.p.ar, p)?;
        let mut count = self.p.ar.refs[p.index()].clone();
        let of = count.prop?.of;
        count.prop = Some(RefProp::of(of, of.resolve_prop(name)?));
        let count = self.p.ar.push_ref(count);
        let items = self.entries_in_handle(p, cap);
        Some((LiveCount::of(count), items))
    }

    /// The points of the list, repeat or collect of points `p` names whole,
    /// a shape's (`$pg.vertices`) among them, each as a point: with a count
    /// where only the run knows how many it has, the first `cap` of them.
    /// None where `p` names one point.
    pub(crate) fn listed_points(
        &mut self,
        p: RefId,
        cap: usize,
    ) -> Result<Option<(Option<LiveCount>, Vec<GivenPoint>)>> {
        // A shape's over a repeat's points, that shape's iterations.
        let p = if self.p.rd.names_a_shapes_vertices(&self.p.ar, self.t, p)
            && (self.p.rd.read_target(&self.p.ar, self.t, p))
                .is_some_and(|(t, e)| matches!(self.p.rd.own_row(t, e).body, Body::Repeat { .. }))
        {
            let mut shape = self.p.ar.refs[p.index()].clone();
            shape.prop = None;
            self.p.ar.push_ref(shape)
        } else {
            p
        };
        if let Some((count, items)) = self.live_points(p, cap) {
            let points = items.into_iter().map(GivenPoint::Ref).collect();
            return Ok(Some((Some(count), points)));
        }
        let points = self.point_entries(vec![ListPiece::Reference(p)], f64::INFINITY)?;
        Ok(match points[..] {
            [GivenPoint::Ref(q)] if q == p => None,
            _ => Some((None, points)),
        })
    }

    /// The first `cap` of the points `p` names whole, where only the run
    /// knows how many there are, and their count: a repeat's, a list's of a
    /// live length, a list input's, a function's `extrema`, a collect's.
    /// None for anything else.
    pub(crate) fn live_points(&mut self, p: RefId, cap: usize) -> Option<(LiveCount, Vec<RefId>)> {
        if let Some(repeated) = self.repeated_points(p, cap) {
            return Some(repeated);
        }
        if self.names_live_points(p) {
            return self.capped_items(p, cap);
        }
        if self.names_points_as_math(p) {
            let r = &self.p.ar.refs[p.index()];
            let Some(rp) = r.prop else {
                let items = (self.p.rd).list_input_entries(&mut self.p.ar, self.t, p, cap);
                return Some((LiveCount::of(self.ref_prop(p, "numItems")?), items));
            };
            let mut count = r.clone();
            count.prop = Some(RefProp::named(
                rp.of,
                crate::components::derived::maths_count(&rp)?,
            )?);
            let count = self.p.ar.push_ref(count);
            return Some((LiveCount::of(count), self.entries_in_handle(p, cap)));
        }
        // A collect's, where its source doesn't count them (#3847).
        let reader = self.node();
        match (self.p.rd).collect_points(&mut self.p.ar, self.t, p, reader) {
            crate::compile::read::CollectPoints::Live => {
                let count = self.items_count(p)?;
                let items = (1..=cap)
                    .map(|k| self.item_ref(p, k))
                    .collect::<Option<_>>()?;
                Some((LiveCount::of(count), items))
            }
            _ => None,
        }
    }

    /// Whether `p` names whole one math that is a list of points
    /// (`$f.extrema`).
    pub(crate) fn names_points_as_math(&self, p: RefId) -> bool {
        self.p.rd.names_points_as_math(&self.p.ar, self.t, p)
    }

    /// Whether `p` names, by a path of names alone, an item of a collect of
    /// numbers that is a math, one that is a number (VALUES-1.8).
    pub(crate) fn names_gathered_number(&self, p: RefId) -> bool {
        let r = &self.p.ar.refs[p.index()];
        let Some((Step::Item(Collection::Gathered, _), to)) = r.steps.split_last() else {
            return false;
        };
        let Some(&Step::Elem(x)) = to.last() else {
            return false;
        };
        let rt = self.p.rd.template_up(self.t, r.hops);
        r.prop.is_none()
            && to.iter().all(|s| matches!(s, Step::Elem(_)))
            && matches!(
                self.p.rd.referent_row(rt, x).body,
                Body::Collect { numbers: true, .. }
            )
    }

    /// Whether `p` names whole, by a path of names alone, a collect of
    /// points (#3847), whose value is the list of them.
    pub(crate) fn names_points_collect(&self, p: RefId) -> bool {
        let r = &self.p.ar.refs[p.index()];
        let Some(&Step::Elem(x)) = r.steps.last() else {
            return false;
        };
        let rt = self.p.rd.template_up(self.t, r.hops);
        matches!(
            self.p.rd.referent_row(rt, x).body,
            Body::Collect { component_type, .. }
                if component_type == crate::components::Role::ListPoint.ty()
        )
    }

    /// The `<collect>` of values, or the repeat or sequence of them, `p` names whole by a path of names alone, as a capped list's
    /// items (#3847): a reference to how many it holds; one to each of its
    /// first `cap` (`$c[k]`), the missing value past its end, or to as many
    /// as the DoenetML writes, up to what a join reads; and one to each
    /// one's `hide`, where it has one. None for anything else. With `points`
    /// a collect of points too, each item its point (`<label>$c</label>`,
    /// #5512).
    #[allow(clippy::type_complexity)]
    pub(crate) fn collect_items_shown(
        &mut self,
        p: RefId,
        cap: usize,
        points: bool,
    ) -> Option<(RefId, Vec<RefId>, Vec<RefId>)> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some()
            || !r.entries.is_empty()
            || !matches!(r.steps.last(), Some(Step::Elem(_)))
        {
            return None;
        }
        let (rt, x) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
        let component_type = match self.p.rd.referent_row(rt, x).body {
            Body::Collect { component_type, .. } => component_type,
            Body::Repeat { .. } => return self.repeat_value_items(p, cap),
            _ => return None,
        };
        if !matches!(
            crate::components::PropType::Is(component_type).value_kind(),
            Some(ValueKind::Text | ValueKind::Boolean | ValueKind::Number | ValueKind::Math)
        ) && !(points && self.names_points_collect(p))
        {
            return None;
        }
        let count = self.items_count(p)?;
        let items = (1..=cap)
            .map(|k| self.item_ref(p, k))
            .collect::<Option<Vec<_>>>()?;
        // Each item's `hide`, read as the item's own prop.
        let hide = component_type.resolve_prop("hide")?;
        let hides = items
            .iter()
            .map(|&q| {
                let mut plan = self.p.ar.refs[q.index()].clone();
                plan.prop = Some(RefProp::of(component_type, hide));
                self.p.ar.push_ref(plan)
            })
            .collect();
        Some((count, items, hides))
    }

    /// [`Self::collect_items_shown`] of a repeat or a sequence `p` whose
    /// iterations are each one value. Where each holds a conditional that may
    /// show nothing, the `choice` of each follows the hides: 0, and it is no
    /// item (VALUES-1.7).
    #[allow(clippy::type_complexity)]
    fn repeat_value_items(
        &mut self,
        p: RefId,
        cap: usize,
    ) -> Option<(RefId, Vec<RefId>, Vec<RefId>)> {
        let count = self.items_count(p)?;
        let n = self
            .written_items(p)
            .filter(|&n| n < crate::limits::MAX_VEC_IN)
            .unwrap_or(cap);
        let first = self.item_ref(p, 1)?;
        if !matches!(
            self.entry_kind(&ListEntry::Ref(first)),
            Some(ValueKind::Text | ValueKind::Boolean | ValueKind::Number | ValueKind::Math)
        ) {
            return None;
        }
        let items = (1..=n)
            .map(|k| self.item_ref(p, k))
            .collect::<Option<Vec<_>>>()?;
        // The component of each iteration, read for its `hide`.
        let hides = match self.p.first_repeat_objects(self.t, p, n) {
            Some((ty, refs)) => {
                let (rt, x) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
                let gate = (self.p.rd.iterations_may_show_none(rt, x))
                    .then(|| ty.resolve_prop("choice"))
                    .flatten();
                let read = [ty.resolve_prop("hide"), gate];
                let mut props = Vec::with_capacity(2 * n);
                for prop in read.into_iter().flatten() {
                    for q in &refs {
                        let mut plan = self.p.ar.refs[q.index()].clone();
                        plan.prop = Some(RefProp::of(ty, prop));
                        props.push(self.p.ar.push_ref(plan));
                    }
                }
                props
            }
            None => Vec::new(),
        };
        Some((count, items, hides))
    }

    /// The iterates of a `<functionIterates>` whose `numIterates` is not
    /// written as a number, which `p` names (its `iterates`, its default
    /// prop, or its `allIteratesWithInitial`): a capped list's collection,
    /// a reference to its count and one to each of its first `cap`
    /// entries, the missing value past its end (CORE-REQUESTS row 176).
    fn iterates_items(&mut self, p: RefId, cap: usize) -> Option<(RefId, Vec<RefId>)> {
        use crate::components::structure::function_iterates::{count_written, iterates_count};
        let prop = {
            let r = &self.p.ar.refs[p.index()];
            if !r.entries.is_empty() {
                return None;
            }
            r.prop
        };
        let elem = self.ref_of_elem(p)?;
        let ty = self.ref_elem_type(elem)?;
        let position = match prop {
            None => None,
            Some(rp) if rp.of == ty => match rp.sel {
                PropSel::At(PropAt::Position(k)) => Some(k),
                _ => return None,
            },
            Some(_) => return None,
        };
        let count = iterates_count(ty, position)?;
        let node = {
            let r = &self.p.ar.refs[elem.index()];
            let Some(&Step::Elem(x)) = r.steps.last() else {
                return None;
            };
            self.p
                .rd
                .referent_row(self.p.rd.template_up(self.t, r.hops), x)
                .node
        };
        let written = self
            .p
            .rd
            .dast
            .attr_peek(node, "numIterates")
            .and_then(|a| self.p.rd.attr_text(a));
        if count_written(written.as_deref()) {
            return None;
        }
        let count = self.ref_prop(elem, ty.prop_defs()[count].name)?;
        let items = (1..=cap).map(|k| self.p.entry_ref(self.t, p, k)).collect();
        Some((count, items))
    }

    /// A reference to item `k` (1-based) of the collection `p` names by a
    /// path of names alone, read whole: `$r[k]` of a repeat (a structural
    /// sequence among them), `$c[k]` of a collect, the missing value past
    /// its count; the `k`th component of a group of several elements
    /// ([`Self::held_by_group`]), None past them. None for anything else.
    pub(crate) fn item_ref(&mut self, p: RefId, k: usize) -> Option<RefId> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.p.whole_elem(self.t, p)?;
        let index = IndexPlan::constant(k as i64);
        let step = match self.p.rd.referent_row(rt, x).body {
            Body::Repeat { .. } => Step::Iter(index),
            Body::Collect { .. } => Step::Item(Collection::Gathered, index),
            _ if rt == self.p.rd.template_up(self.t, r.hops) => {
                match self.p.rd.group_components(rt, x)?.get(k.checked_sub(1)?)? {
                    Child::Elem(y) => Step::Elem(*y),
                    _ => return None,
                }
            }
            _ => return None,
        };
        let mut plan = r.clone();
        plan.steps.push(step);
        Some(self.p.ar.push_ref(plan))
    }

    /// The components of the `<group>` or the `<list>` reference `p` names
    /// whole, in order, each as a reference: one written there, or one a
    /// reference there names. None for anything else, or one holding text.
    pub(crate) fn components_held(&mut self, p: RefId) -> Option<Vec<RefId>> {
        let whole = self.p.ar.refs[p.index()].clone();
        let by_names = whole.steps.iter().all(|s| matches!(s, Step::Elem(_)));
        if whole.prop.is_some() || !whole.entries.is_empty() || !by_names {
            return None;
        }
        let (rt, x) = self.p.whole_elem(self.t, p)?;
        let (rd, d) = (self.p.rd, self.p.rd.dast);
        let row = rd.referent_row(rt, x);
        if !row.component_type.plays(Role::Group)
            && !(row.node != NodeId::NONE && d.str(row.node) == "list")
            || !matches!(row.body, Body::Plain)
        {
            return None;
        }
        let scope = row.name_scope;
        let held: Vec<Child> = rd.components(rt, &row.children).cloned().collect();
        (held.into_iter())
            .map(|child| match child {
                Child::Elem(y) => {
                    let mut plan = whole.clone();
                    plan.steps.push(Step::Elem(y));
                    Some(self.p.ar.push_ref(plan))
                }
                Child::Macro(c) => {
                    let node = self.p.rd.ref_child(rt, c).node;
                    let q = (self.p.rd)
                        .plan_ref_naming(&mut self.p.ar, rt, scope, node)
                        .ok()?;
                    self.p.ar.refs[q.index()].hops += whole.hops;
                    Some(q)
                }
                Child::Text(_) => None,
            })
            .collect()
    }

    /// The kind of value each iteration of the repeat reference `p` names
    /// (by a path of names alone, read whole) holds, where an iteration is
    /// one bare reference to what is outside it (`$ns[$j]`, row 175): what
    /// that reference reads, planned in the repeat's template. None for
    /// any other, one reading the iteration's own `valueName` (`$v.value`)
    /// among them, which is read as an entry.
    pub(crate) fn iteration_reference_kind(&mut self, p: RefId) -> Option<ValueKind> {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        if !r.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let Some(&Step::Elem(x)) = r.steps.last() else {
            return None;
        };
        let rt = self.p.rd.template_up(self.t, r.hops);
        let Body::Repeat { template } = self.p.rd.referent_row(rt, x).body else {
            return None;
        };
        let d = self.p.rd.dast;
        let mut kids = self
            .p
            .rd
            .template_children(template)
            .iter()
            .filter(|c| match c {
                Child::Text(s) => !d.strings.get(*s).trim().is_empty(),
                _ => true,
            });
        let (Some(&Child::Macro(id)), None) = (kids.next(), kids.next()) else {
            return None;
        };
        let rc = self.p.rd.ref_child(template, id);
        if rc.owner.is_some() {
            return None;
        }
        let node = rc.node;
        let n = self.p.ar.refs.len();
        let q = self
            .p
            .rd
            .plan_ref_naming(&mut self.p.ar, template, ROOT_SCOPE, node)
            .ok();
        let kind = q
            .filter(|q| self.p.ar.refs[q.index()].hops > 0)
            .and_then(|q| self.p.rd.ref_value_kind(&self.p.ar, template, q));
        self.p.ar.truncate_refs(n);
        kind.filter(|k| !matches!(k, ValueKind::List))
    }

    /// Reference `p`, naming a value list whose only content is one list
    /// (`<list><list>1 2</list></list>`), as one naming the list it holds,
    /// as deep as they nest (#4106); then, where that list's only content is
    /// one reference to an element of a type `follows` takes, as that
    /// reference. None for any other.
    pub(crate) fn through_one_list(
        &mut self,
        p: RefId,
        follows: impl Fn(ComponentType) -> bool,
    ) -> Option<RefId> {
        use crate::components::values::over_value::is_over_value;
        let mut plan = self.p.ar.refs[p.index()].clone();
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let &Step::Elem(mut x) = plan.steps.last()? else {
            return None;
        };
        let rd = &self.p.rd;
        let d = rd.dast;
        let rt = rd.template_up(self.t, plan.hops);
        // A list of a live length too (`<list>$c</list>` of a collect), and
        // one of components (of a repeat of inputs).
        let is_list = |x: ElemId| {
            let row = rd.referent_row(rt, x);
            let ty = row.component_type;
            ty.over_value().is_some()
                || is_over_value(ty)
                || (ty.live_len().is_some() || ty.plays(crate::components::Role::ItemList))
                    && row.node != NodeId::NONE
                    && d.str(row.node) == "list"
        };
        let before = plan.steps.len();
        for _ in 0..16 {
            let row = rd.referent_row(rt, x);
            if row.node == NodeId::NONE
                || row.extend.is_some()
                || !is_list(x)
                || !d
                    .attrs(row.node)
                    .all(|a| matches!(d.attr_name(a), "name" | "type"))
            {
                break;
            }
            let mut elems = 0;
            let only = d.children(row.node).iter().all(|&n| match d.kind(n) {
                NodeKind::Text => d.str(n).trim().is_empty(),
                NodeKind::Element => {
                    elems += 1;
                    elems == 1
                }
                _ => false,
            });
            let kids = rd.elem_children(rt, x);
            let (true, 1, [k]) = (only, elems, kids.as_slice()) else {
                break;
            };
            if !is_list(*k) {
                break;
            }
            x = *k;
            plan.steps.push(Step::Elem(x));
        }
        // A list whose only content is one reference to what `follows` says
        // (`<list>$s</list>` of a `<sequence>`): what it names (#3178).
        let row = rd.referent_row(rt, x);
        if row.node != NodeId::NONE
            && row.extend.is_none()
            && is_list(x)
            && d.attrs(row.node)
                .all(|a| matches!(d.attr_name(a), "name" | "type"))
        {
            let mut one = None;
            let only = d.children(row.node).iter().all(|&n| match d.kind(n) {
                NodeKind::Text => d.str(n).trim().is_empty(),
                NodeKind::Macro if one.is_none() => {
                    one = Some(n);
                    true
                }
                _ => false,
            });
            if only
                && let Some(m) = one
                && let Ok(q) = rd.plan_ref_naming(&mut self.p.ar, rt, row.name_scope, m)
            {
                self.p.ar.ref_mut(q).hops += plan.hops;
                let ty = self.reference_type(q).ok().flatten();
                if ty.is_some_and(&follows) {
                    return Some(q);
                }
            }
        }
        (plan.steps.len() > before).then(|| self.p.ar.push_ref(plan))
    }

    /// Reference `p` naming the element itself, without the prop it
    /// reads: `p` when it reads none; None when it names no element by a
    /// path of names alone, or takes an entry.
    pub(crate) fn ref_of_elem(&mut self, p: RefId) -> Option<RefId> {
        let r = &self.p.ar.refs[p.index()];
        if !r.entries.is_empty() || !r.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        if r.prop.is_none() {
            return Some(p);
        }
        let mut plan = r.clone();
        plan.prop = None;
        Some(self.p.ar.push_ref(plan))
    }

    /// The type of the row an entry of a list of points is, where
    /// reference `p` names one by an index (`$vl[1].head`): a vector of a
    /// list of vectors, else a point (#5313). None for any other.
    pub(crate) fn entry_row_type(&mut self, p: RefId) -> Option<ComponentType> {
        let r = &self.p.ar.refs[p.index()];
        let [elems @ .., Step::Item(Collection::ListPoints, _)] = &r.steps[..] else {
            return None;
        };
        if !r.entries.is_empty() || !elems.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let mut plan = r.clone();
        plan.steps.pop();
        plan.prop = None;
        let list = self.p.ar.push_ref(plan);
        let (rt, re) = self.p.rd.read_target(&self.p.ar, self.t, list)?;
        let ty = self.p.rd.referent_row(rt, re).component_type;
        ty.holds_list_points().then(|| {
            ty.points_row_type()
                .unwrap_or(crate::components::Role::ListPoint.ty())
        })
    }

    /// How many cells reference `p` reads, when its prop alone says: one
    /// for a table prop, a combined prop's parts; None for any other.
    pub(crate) fn ref_cells(&self, p: RefId) -> Option<usize> {
        let r = &self.p.ar.refs[p.index()];
        if !r.entries.is_empty() {
            return None;
        }
        match r.prop?.sel {
            PropSel::At(PropAt::Position(_)) => Some(1),
            sel @ PropSel::Parts { .. } => Some(sel.parts().len()),
            _ => None,
        }
    }

    /// How many entries reference `p` names when it names a static
    /// sequence (a select of one names one); None when it names one value.
    pub(crate) fn static_entries(&self, p: RefId) -> Option<usize> {
        self.p.static_entries(self.t, p)
    }

    /// How many points the list of points reference `p` names whole has, a
    /// shape's (`$pg.vertices`) among them, as many as the source counts.
    pub(crate) fn static_points(&self, p: RefId) -> Option<usize> {
        self.p.static_points(self.t, p)
    }

    /// `otherwise`, or the need for live lengths of the lists `p` names one
    /// of by an index only the run knows (`Planning::need_live_lists`).
    pub(crate) fn need_live_lists(&self, p: RefId, otherwise: Error) -> Error {
        self.p.need_live_lists(self.t, p, otherwise)
    }

    /// A reference to how many entries the one list `p` names by an index
    /// into a repeat or a collect has (`$r[$i]`, `$c[$i]`), missing where the index names none.
    pub(crate) fn indexed_list_count(&mut self, p: RefId) -> Option<RefId> {
        let ty = self.p.names_indexed_list(self.t, p)?;
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(ty, ty.resolve_prop("numItems")?));
        Some(self.p.ar.push_ref(plan))
    }

    /// A reference to how many points the list of points `p` names whole
    /// has, by the prop that says (`$pg.numVertices`).
    pub(crate) fn points_count(&mut self, p: RefId) -> Option<RefId> {
        let r = &self.p.ar.refs[p.index()];
        let ty = match r.prop {
            Some(rp) => rp.of,
            None => self.ref_elem_type(p)?,
        };
        let r = &self.p.ar.refs[p.index()];
        let whole = match r.prop {
            None => ty.default_sel() == Some(PropSel::At(PropAt::List)),
            Some(rp) => rp == RefProp::of(ty, PropSel::At(PropAt::List)),
        };
        if !whole || !r.entries.is_empty() || !ty.lists_points() {
            return None;
        }
        let sel = ty.resolve_prop(ty.list_len_prop()?)?;
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(ty, sel));
        Some(self.p.ar.push_ref(plan))
    }

    /// Whether reference `p` names a combined prop read as a list of its
    /// parts (a point's `xs`, #2989), with no index after it.
    pub(crate) fn ref_list_parts(&self, p: RefId) -> bool {
        let r = &self.p.ar.refs[p.index()];
        r.entries.is_empty() && r.prop.is_some_and(|rp| rp.sel.is_list_parts())
    }

    /// A reference per coordinate of the list of a point's coordinates
    /// reference `p` names whole (`$v.xs`, `$v.head.xs`, #2989), as many
    /// as the referent has dimensions, fixed at the load: each that
    /// coordinate, as `$v.xs[k]` reads it. None for any other reference,
    /// or when the count is not fixed.
    pub(crate) fn list_part_refs(&mut self, p: RefId) -> Option<Vec<RefId>> {
        if !self.ref_list_parts(p) {
            return None;
        }
        let rp = self.p.ar.refs[p.index()].prop?;
        let whole = self.ref_of_elem(p)?;
        let ty = self.reference_type(whole).ok().flatten()?;
        let dims = self.referent_dims(whole, ty)?;
        let parts = rp.sel.parts().to_vec();
        if dims == 0 || dims > parts.len() {
            return None;
        }
        let plan = self.p.ar.refs[p.index()].clone();
        Some(
            parts[..dims]
                .iter()
                .map(|&k| {
                    let mut one = plan.clone();
                    one.prop = Some(RefProp::of(
                        rp.of,
                        PropSel::At(PropAt::Position(k as usize)),
                    ));
                    self.p.ar.push_ref(one)
                })
                .collect(),
        )
    }

    /// The entries reference `p` contributes when it names a static
    /// sequence (ADR 0041, decision 5): one reference per entry (`$p[k]`);
    /// None when it names one value.
    pub(crate) fn reference_entries(&mut self, p: RefId) -> Option<Vec<ListEntry>> {
        match self.p.splice(self.t, self.e, p) {
            Splice::Entries(n) => Some(
                (1..=n)
                    .map(|k| ListEntry::Ref(self.p.entry_ref(self.t, p, k)))
                    .collect(),
            ),
            Splice::Value | Splice::Nothing => None,
        }
    }

    /// Whether reference `p` names whole a point or a vector the DoenetML
    /// gives three coordinates (#2989).
    pub(crate) fn names_three(&mut self, p: RefId) -> bool {
        self.p.rd.names_three(&mut self.p.ar, self.t, p, 0)
    }

    /// The third coordinate and the count of coordinates of the point `p`
    /// names, where that count is a value's: an entry of a list over a
    /// value (#2989). None for any other.
    pub(crate) fn live_point(&mut self, p: RefId) -> Result<Option<[Source; 2]>> {
        let (rd, ar) = (&self.p.rd, &mut self.p.ar);
        if let Some(vertex) = rd.live_vertex(ar, self.t, p, 0) {
            return Ok(Some(vertex.map(Source::reference)));
        }
        if !rd.names_live_entry(ar, self.t, p, 0) {
            return Ok(None);
        }
        // A math's third entry, and how many it has: a point that is no
        // more than a math reads the math, so its count is its shape's.
        // An entry of a list has its own props, below.
        let math = self.p.point_math(self.t, p);
        let (rd, ar) = (&self.p.rd, &mut self.p.ar);
        let math = math.filter(|q| ar.refs[q.index()].prop.is_none());
        let math = math.unwrap_or(p);
        if rd.names_live_math(ar, self.t, math) {
            return Ok(Some([Source::coord(math, 2), Source::dims(math)]));
        }
        Ok(Some([
            Source::reference(rd.plan_with_prop(ar, self.t, p, "z")?),
            Source::reference(rd.plan_with_prop(ar, self.t, p, "numDimensions")?),
        ]))
    }

    /// Whether `p` names whole a point of a shape that is in space only
    /// while a value's points are (ADR 0137).
    pub(crate) fn names_live_shape(&mut self, p: RefId) -> bool {
        self.p.rd.names_live_shape(&mut self.p.ar, self.t, p)
    }

    /// The first two entries of the math `p` names whole, where it is
    /// written with three (#2989).
    pub(crate) fn pair_of_a_triple(&mut self, p: RefId) -> Option<[RefId; 2]> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (t, rd) = (self.t, &self.p.rd);
        let (rt, e) = rd.read_target(&self.p.ar, t, p)?;
        if rd.held_entries(&self.p.ar, rt, e) != Some(3) {
            return None;
        }
        let mut entry = |k| rd.plan_entry(&mut self.p.ar, t, p, k).ok();
        Some([entry(1)?, entry(2)?])
    }

    /// Where the point `p` names whole starts, where a reader can drag it.
    pub(crate) fn dragged_from(&self, p: RefId) -> Option<[f64; 2]> {
        self.p.rd.dragged_from(&self.p.ar, self.t, p)
    }

    /// Whether `p` names one math whose value may be a point of any number
    /// of coordinates (#2989).
    pub(crate) fn names_live_math(&self, p: RefId) -> bool {
        self.p.rd.names_live_math(&self.p.ar, self.t, p)
    }

    /// Where `p` names whole a math written as a tuple that takes one of
    /// any size (`<math>(1,2)</math>`, #3480), a reference to that math as
    /// one value, not to the entries it was written with (#3444).
    pub(crate) fn held_tuple(&mut self, p: RefId) -> Option<RefId> {
        // Its `vector` is one value.
        let plan = &self.p.ar.refs[p.index()];
        if (plan.prop.as_ref()).is_some_and(|rp| rp.name() == "vector") && self.names_live_math(p) {
            return Some(p);
        }
        if !self.p.rd.names_held_tuple(&self.p.ar, self.t, p) {
            return None;
        }
        let ty = self.reference_type(p).ok().flatten()?;
        let expr = PropAt::Position(ty.prop_index("expr")?);
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(ty, PropSel::At(expr)));
        Some(self.p.ar.push_ref(plan))
    }

    /// The point or the points `p` names whole of a shape whose dimension
    /// is a value's points', as math, a reference each (ADR 0137).
    pub(crate) fn live_shape_points(&mut self, p: RefId) -> Option<Vec<RefId>> {
        let n = self.static_points(p).unwrap_or(1);
        self.p.rd.live_shape_points(&mut self.p.ar, self.t, p, n)
    }

    /// The count of coordinates of the element of type `ty` that reference
    /// `p` names as a whole, fixed at the load (#2989): its planned
    /// `numDimensions` when that is a constant, else, before it is planned,
    /// the entries of the literal tuple it writes as its content
    /// (`<point>(5,6,7)</point>`) with no attribute giving coordinates.
    pub(crate) fn referent_dims(&self, p: RefId, ty: ComponentType) -> Option<usize> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let rd = &self.p.rd;
        let (rt, re) = rd.read_target(&self.p.ar, self.t, p)?;
        let row = rd.referent_row(rt, re);
        // A vector's coordinates are a point's, and a point's a vector's.
        let coords = |ty: ComponentType| {
            matches!(
                ty.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
        };
        if row.component_type != ty && !(coords(row.component_type) && coords(ty)) {
            return None;
        }
        let planned = row
            .component_type
            .prop_index("numDimensions")
            .and_then(|k| {
                match self.p.tables[rt.index()]
                    .plans
                    .get(re.index())?
                    .props
                    .get(k)?
                {
                    Source::Leaf(Leaf::Const(v)) => Some(*v as usize),
                    _ => None,
                }
            });
        if planned.is_some() {
            return planned;
        }
        rd.written_dims(rt, re)
    }

    /// As the reader's: whether `p` names whole a point of as many
    /// coordinates as a math has as the document runs.
    pub(crate) fn names_live_dims(&mut self, p: RefId) -> bool {
        self.p.rd.names_live_dims(&mut self.p.ar, self.t, p, 0)
    }

    /// As the reader's: whether what `p` gives coordinates of may have none.
    pub(crate) fn may_have_no_coords(&mut self, p: RefId) -> bool {
        self.p.rd.may_have_no_coords(&mut self.p.ar, self.t, p)
    }

    /// The element, a point or a vector, reads coordinates from what
    /// reference `p` names whole. Where that is a point or a vector of
    /// three, or of as many as a value gives, `how` says what the element
    /// makes of it, told once every element is planned
    /// (`Planning::followed_dimensions`), so in any order (#2989).
    pub(crate) fn follow_dims(&mut self, p: RefId, how: super::Follow) {
        let at = (self.t, self.e);
        self.p.follow_dims.push(super::FollowDims { at, p, how });
    }

    /// Whether `source`, planned from one of the element's attributes,
    /// reads the element itself (`initialValue="$i.value"` on slider
    /// `i`): a cycle, an error at each such reference (NAMES-1.7,
    /// #5175), and the attribute is then as not written. With `told` false,
    /// where another part of the element may be what is read, no error, and
    /// an entry of its prop counts too.
    pub(crate) fn reads_itself(&mut self, source: &Source, told: bool) -> bool {
        let mut own = self.refs_in(source);
        if !told {
            return own.into_iter().any(|p| {
                let plan = &self.p.ar.refs[p.index()];
                plan.hops == 0 && matches!(plan.steps[..], [super::Step::Elem(e)] if e == self.e)
            });
        }
        own.retain(|&p| self.target_elem(p) == Some(self.e));
        for &p in &own {
            let m = self.p.ar.refs[p.index()].node;
            if m == NodeId::NONE {
                continue;
            }
            let label = self.p.ar.ref_display(self.p.rd.dast, p).to_string();
            let error = Error::CycleAt {
                label,
                marks: vec![m],
                boxes: Vec::new(),
            };
            self.p.ar.error_at(m, &error);
        }
        !own.is_empty()
    }

    /// The references `source` reads.
    fn refs_in(&self, source: &Source) -> Vec<RefId> {
        let mut refs = Vec::new();
        let mut of = |a: &Arg| {
            if let Arg::Ref(p, _) = *a {
                refs.push(p);
            }
        };
        match source {
            Source::Flow(Flow::Alias(a)) => of(a),
            Source::Flow(Flow::Op(_, args)) => args.iter().for_each(of),
            Source::Flow(Flow::Math(id) | Flow::MathHandle(id, _) | Flow::SymExpr(id, _)) => {
                self.p.ar.arena.cell_leaves(*id, &mut refs);
            }
            _ => {}
        }
        refs
    }

    /// The element of the element's own template that reference `p`
    /// names, if it names one.
    pub(crate) fn target_elem(&self, p: RefId) -> Option<ElemId> {
        match self.p.rd.read_target(&self.p.ar, self.t, p) {
            Some((t, e)) if t == self.t => Some(e),
            _ => None,
        }
    }

    /// Whether reference `p` names an answer's response record, missing
    /// before the first submission (ANSWERS-1.2).
    pub(crate) fn reads_response(&self, p: RefId) -> bool {
        self.p.reads_response(self.t, p)
    }

    /// What reference `p` reads, where the templates tell (a boolean, a
    /// number, a text, ...).
    pub(crate) fn ref_kind(&self, p: RefId) -> Option<ValueKind> {
        self.p.rd.ref_value_kind(&self.p.ar, self.t, p)
    }

    /// What a setting of words reads through reference `p`
    /// ([`SourceReader::word_shown`](crate::compile::read::SourceReader::word_shown)).
    pub(crate) fn word_shown(&mut self, p: RefId) -> RefId {
        self.p.rd.word_shown(&mut self.p.ar, self.t, p)
    }

    /// Why reference `p`, of `kind`, is not true or false, suggesting the
    /// comparison meant (VALUES-1.4).
    pub(crate) fn not_a_boolean(&self, p: RefId, kind: ValueKind) -> String {
        let plan = &self.p.ar.refs[p.index()];
        if plan.node == NodeId::NONE {
            // An element child, which no reference names.
            let shown = display_of(self.p.rd.dast, plan);
            let (what, test) = match kind {
                ValueKind::Text => ("a text", "$name = true"),
                _ => ("a number", "$name != 0"),
            };
            return format!(
                "{shown} is {what}, not true or false. To test it, name it and write a comparison such as `{test}`"
            );
        }
        not_a_boolean(&self.p.rd.dast.macro_display(plan.node), kind)
    }

    /// Reference `p` as an author wrote it (`$t`), or the element child it
    /// stands for (`<text>`), for a message.
    pub(crate) fn ref_shown(&self, p: RefId) -> String {
        let plan = &self.p.ar.refs[p.index()];
        let shown = display_of(self.p.rd.dast, plan);
        if plan.node == NodeId::NONE {
            shown
        } else {
            format!("${shown}")
        }
    }

    /// The address of what reference `p` names, as its html id is
    /// (ref.link): its name, after what picks it, an item or a conditional's
    /// case (`r:2.item` of `$s.r[2].item`, `cc.b`), and after what it is in
    /// where its name alone doesn't tell.
    pub(crate) fn ref_address(&self, p: RefId) -> String {
        let d = self.p.rd.dast;
        let shown = self.ref_written(p);
        let mut depth = 0;
        let path: Vec<&str> = (shown.trim_start_matches('$'))
            .split(|c| {
                depth += i32::from(c == '[') - i32::from(c == ']');
                c == '.' && depth == 0
            })
            .collect();
        let names = crate::compile::Names::default();
        let named = |step: &str| names.only(d, step.split('[').next().unwrap_or(step));
        let picks = |step: &str| {
            step.contains('[')
                || named(step)
                    .and_then(|n| ComponentType::from_tag(d.str(n)))
                    .is_some_and(|ty| ty.plays(Role::Conditional))
        };
        let last = path.len() - 1;
        let mut first = path.iter().position(|s| picks(s)).unwrap_or(last);
        while first > 0 && named(path[first]).is_none() {
            first -= 1;
        }
        let kept: Vec<String> = (path.iter().enumerate())
            .filter(|&(i, s)| i == first || i == last || i > first && picks(s))
            .map(
                |(_, s)| match s.strip_suffix(']').and_then(|s| s.split_once('[')) {
                    Some((name, k)) if k.bytes().all(|b| b.is_ascii_digit()) => {
                        format!("{name}:{k}")
                    }
                    _ => s.to_string(),
                },
            )
            .collect();
        kept.join(".")
    }

    /// Where an error about reference `p` is marked, when the author wrote
    /// it, and it as written, for its message.
    pub(crate) fn ref_mark(&self, p: RefId) -> (Option<NodeId>, String) {
        let node = self.p.ar.refs[p.index()].node;
        ((node != NodeId::NONE).then_some(node), self.ref_written(p))
    }

    /// Reference `p` as the author wrote it, its indices with it (`$l[1]`),
    /// for a message that suggests writing it elsewhere.
    pub(crate) fn ref_written(&self, p: RefId) -> String {
        let node = self.p.ar.refs[p.index()].node;
        if node == NodeId::NONE {
            return self.ref_shown(p);
        }
        format!("${}", self.p.rd.dast.macro_written(node))
    }

    /// Why reference `p`, a boolean, is not a number, suggesting
    /// `convertBoolean` (VALUES-1.4).
    pub(crate) fn boolean_as_number(&self, p: RefId) -> String {
        let plan = &self.p.ar.refs[p.index()];
        if plan.node == NodeId::NONE {
            // An element child, which no reference names.
            let shown = display_of(self.p.rd.dast, plan);
            return format!(
                "{shown} is true or false, not a number. To count it as 1 or 0, write it inside `<number convertBoolean>`"
            );
        }
        boolean_as_number(&display_of(self.p.rd.dast, plan))
    }

    /// A type mix (VALUES-1.4; ADR 0064): warned at reference `at`, or on the
    /// element for its own content (a literal `1` in a `<boolean>`), and
    /// the missing value in its place.
    /// The tag of the one element among `nodes`, when it is all they hold
    /// but white space.
    pub(crate) fn lone_element(&self, nodes: &[NodeId]) -> Option<String> {
        let d = self.p.rd.dast;
        let mut found = None;
        for &n in nodes {
            match d.kind(n) {
                crate::dast::NodeKind::Element if found.is_none() => found = Some(d.str(n)),
                crate::dast::NodeKind::Text if d.str(n).trim().is_empty() => {}
                _ => return None,
            }
        }
        found.map(str::to_string)
    }

    /// Whether the element extends or copies a referent, whose props it
    /// takes where it writes none of its own.
    pub(crate) fn extends(&self) -> bool {
        self.elem().extend.is_some()
    }

    /// The reference the element extends, when `nodes`, its content, is that
    /// reference alone: it is made from a value (REFERENCES-2.2).
    pub(crate) fn made_from(&self, nodes: &[NodeId]) -> Option<RefId> {
        let p = self.elem().extend?;
        let node = self.p.ar.refs[p.index()].node;
        (node != NodeId::NONE && nodes == [node]).then_some(p)
    }

    /// What an `extend` (not a `copy`) names: the reference, and its
    /// referent's type where it names a whole element (`<angle
    /// extend="$a"/>`), not a prop or an entry. None for any other element.
    pub(crate) fn extended_whole(&self) -> Option<(RefId, Option<ComponentType>)> {
        let p = self.elem().extend?;
        if self.elem().copy != crate::dast::CopyKind::Extend {
            return None;
        }
        let (rd, plan) = (&self.p.rd, &self.p.ar.refs[p.index()]);
        let whole = plan.prop.is_none() && plan.entries.is_empty();
        let ty = rd
            .read_target(&self.p.ar, self.t, p)
            .filter(|_| whole)
            .map(|(t, e)| rd.referent_row(t, e).component_type);
        Some((p, ty))
    }

    /// The component whose value the element is made from, by its name
    /// (`extend="$mi"`): the reference, as it is written, and the type.
    pub(crate) fn extended_value(&self) -> Option<(RefId, String, ComponentType)> {
        let p = self.elem().extend?;
        let (rd, plan) = (&self.p.rd, &self.p.ar.refs[p.index()]);
        // A math read as its expression, as one a point follows is
        // (`expr`), is its value too.
        let own = plan.entries.is_empty()
            && (plan.prop).is_none_or(|rp| {
                rp.of.default_sel() == Some(rp.sel)
                    || crate::components::values::math::reads_its_value(rp.of, rp.sel)
            });
        let (t, e) = rd.read_target(&self.p.ar, self.t, p).filter(|_| own)?;
        let (d, node) = (rd.dast, plan.node);
        (node != NodeId::NONE && d.is_macro(node)).then(|| {
            let ty = rd.referent_row(t, e).component_type;
            (p, format!("${}", d.macro_written(node)), ty)
        })
    }

    /// For an element made from a whole conditional (`extend="$cc"`), whose
    /// case shown is decided as the document runs: the reference as
    /// written, and the text each case's one math starts as, an `<else>`'s
    /// too ([`Self::starts_as`]). None where a case holds other than one
    /// math whose start is known, or there is no `<else>` (#4957).
    pub(crate) fn extended_case_starts(&self) -> Option<(String, Vec<String>)> {
        let p = self.elem().extend?;
        let (rd, plan) = (&self.p.rd, &self.p.ar.refs[p.index()]);
        // Its value, through the interface its cases share.
        let whole = plan.entries.is_empty()
            && (plan.prop).is_none_or(|rp| {
                rp.of.default_sel() == Some(rp.sel)
                    || crate::components::values::math::reads_its_value(rp.of, rp.sel)
            });
        let [.., Step::Elem(x), Step::Iface(..)] = plan.steps[..] else {
            return None;
        };
        if !whole {
            return None;
        }
        let rt = rd.template_up(self.t, plan.hops);
        let Body::Choice(cid) = rd.referent_row(rt, x).body else {
            return None;
        };
        let def = rd.choice(cid);
        if !def.reactive || def.conditions.iter().all(Option::is_some) {
            return None;
        }
        let mut starts = Vec::with_capacity(def.branches.len());
        for &b in &def.branches {
            // One math, or one reference to one (`<case>$m</case>`).
            let (mut bt, mut e) = (b, rd.one_elem(b)?);
            for _ in 0..8 {
                let Some(q) = rd.referent_row(bt, e).extend else {
                    break;
                };
                let r = &self.p.ar.refs[q.index()];
                if !r.entries.is_empty()
                    || r.prop.is_some_and(|rp| rp.of.default_sel() != Some(rp.sel))
                {
                    return None;
                }
                (bt, e) = rd.read_target(&self.p.ar, bt, q)?;
            }
            if !crate::components::values::math::is_math(rd.referent_row(bt, e).component_type) {
                return None;
            }
            starts.push(self.elem_starts_as(bt, e, 8)?);
        }
        let (d, node) = (rd.dast, plan.node);
        (node != NodeId::NONE && d.is_macro(node))
            .then(|| (format!("${}", d.macro_written(node)), starts))
    }

    /// The node of the element `p` names, where it is written with content
    /// of its own and takes nothing of another's.
    fn node_of_its_own(&self, p: RefId) -> Option<NodeId> {
        self.node_of_its_own_from(self.t, p)
    }

    /// [`Self::node_of_its_own`], with `p` read from template `from`.
    fn node_of_its_own_from(&self, from: TemplateId, p: RefId) -> Option<NodeId> {
        let rd = &self.p.rd;
        let (t, e) = rd.read_target(&self.p.ar, from, p)?;
        let row = rd.referent_row(t, e);
        let own = row.node != NodeId::NONE
            && row.extend.is_none()
            && rd.dast.attr_peek(row.node, "bindValueTo").is_none();
        own.then_some(row.node)
    }

    /// For an element made from an entry of a `<list>` (`extend="$l[1]"`),
    /// a literal index into a list whose pieces are each a reference to
    /// one math or math input: the reference as written, the type that
    /// entry names, and the text it starts as ([`Self::starts_as`]), which
    /// a point made from it reads (#4480).
    pub(crate) fn extended_entry_start(&mut self) -> Option<(String, ComponentType, String)> {
        let p = self.elem().extend?;
        let plan = self.p.ar.refs[p.index()].clone();
        let [entry] = &plan.entries[..] else {
            return None;
        };
        // The list's own entries, by its default property or none.
        let other_prop = plan
            .prop
            .is_some_and(|rp| rp.of.default_sel() != Some(rp.sel));
        if other_prop || plan.node == NodeId::NONE {
            return None;
        }
        let k = usize::try_from(entry.index.constant_value()?)
            .ok()?
            .checked_sub(1)?;
        let mut whole = plan.clone();
        whole.entries = Vec::new();
        whole.prop = None;
        let list = self.p.ar.push_ref(whole);
        let rd = &self.p.rd;
        let d = rd.dast;
        let (lt, le) = rd.read_target(&self.p.ar, self.t, list)?;
        let row = rd.referent_row(lt, le);
        if row.node == NodeId::NONE || d.str(row.node) != "list" {
            return None;
        }
        // Each piece one reference, planned in the list's template: a
        // typed list keeps what is written as its own.
        let mut pieces = Vec::new();
        for &n in d.children(row.node) {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Macro => pieces.push(
                    (0..self.p.ar.refs.len())
                        .map(RefId::from_index)
                        .find(|&q| self.p.ar.refs[q.index()].node == n && self.fits(lt, q))?,
                ),
                _ => return None,
            }
        }
        let rd = &self.p.rd;
        let one_math = |q: RefId| {
            let r = &self.p.ar.refs[q.index()];
            r.entries.is_empty()
                && r.prop.is_none()
                && rd.read_target(&self.p.ar, lt, q).is_some_and(|(t, e)| {
                    let ty = rd.referent_row(t, e).component_type;
                    ty.is_input() && ty.tag() == "mathInput"
                        || crate::components::values::math::is_math(ty)
                })
        };
        if !pieces.iter().all(|&q| one_math(q)) {
            return None;
        }
        let q = *pieces.get(k)?;
        let (t, e) = rd.read_target(&self.p.ar, lt, q)?;
        let ty = rd.referent_row(t, e).component_type;
        let start = self.starts_as_within(lt, q, 8)?;
        Some((format!("${}", d.macro_written(plan.node)), ty, start))
    }

    /// The text of the math that `p` names starts as, where it is written
    /// in the element there and nothing else gives it: empty for none.
    pub(crate) fn starts_as(&self, p: RefId) -> Option<String> {
        self.starts_as_within(self.t, p, 8)
    }

    /// [`Self::starts_as`], through at most `hops` maths written as one
    /// reference to another (`<math name="m">$mi</math>`), each of which
    /// starts as what it names does (#4957).
    /// `p` is read from template `from`, where it is planned.
    fn starts_as_within(&self, from: TemplateId, p: RefId, hops: u8) -> Option<String> {
        let (mt, me) = self.p.rd.read_target(&self.p.ar, from, p)?;
        self.elem_starts_as(mt, me, hops)
    }

    /// [`Self::starts_as_within`], of element `me` of template `mt`.
    fn elem_starts_as(&self, mt: TemplateId, me: ElemId, hops: u8) -> Option<String> {
        let rd = &self.p.rd;
        let row = rd.referent_row(mt, me);
        let own = row.node != NodeId::NONE
            && row.extend.is_none()
            && rd.dast.attr_peek(row.node, "bindValueTo").is_none();
        let node = own.then_some(row.node)?;
        let d = self.p.rd.dast;
        let blank = d.attr_peek(node, "prefill").is_none()
            && d.attr_peek(node, "prefillLatex").is_none()
            && d.children(node).is_empty();
        if blank {
            return Some(String::new());
        }
        let written = match ["prefill", "prefillLatex"]
            .iter()
            .find_map(|name| d.attr_peek(node, name))
        {
            Some(a) => rd.attr_text(a),
            None => self.written_text(d.children(node)),
        };
        if written.is_some() {
            return written;
        }
        let mut inside = d
            .children(node)
            .iter()
            .filter(|&&n| !(d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty()));
        let (Some(&lone), None) = (inside.next(), inside.next()) else {
            return None;
        };
        let math = self.p.rd.referent_row(mt, me);
        if hops == 0
            || !crate::components::values::math::is_math(math.component_type)
            || !d.is_macro(lone)
        {
            return None;
        }
        // The reference written in that math, as its own template plans
        // it: a math cloned into several templates (a setup's group, read
        // in each case) has a plan of it in each (#5300).
        let planned = math.children.iter().find_map(|c| match *c {
            Child::Macro(id) if self.p.rd.ref_children(mt)[id.index()].node == lone => {
                match self.p.tables[mt.index()].ref_child_plans.get(id.index()) {
                    Some(&RefChildPlan::Ref(q)) => Some(q),
                    _ => None,
                }
            }
            _ => None,
        });
        // Not planned there yet: a plan of the node that names rows that
        // template has, read from it.
        let q = planned.or_else(|| {
            (0..self.p.ar.refs.len())
                .map(RefId::from_index)
                .find(|q| self.p.ar.refs[q.index()].node == lone && self.fits(mt, *q))
        })?;
        let r = &self.p.ar.refs[q.index()];
        let whole =
            r.entries.is_empty() && r.prop.is_none_or(|rp| rp.of.default_sel() == Some(rp.sel));
        whole
            .then(|| self.starts_as_within(mt, q, hops - 1))
            .flatten()
    }

    /// Whether every element plan `q` names by its steps, read from template
    /// `from`, is a row of the template it is read in: a plan of a node
    /// cloned into several templates may be another's.
    fn fits(&self, from: TemplateId, q: RefId) -> bool {
        let rd = &self.p.rd;
        let plan = &self.p.ar.refs[q.index()];
        let mut at = from;
        for _ in 0..plan.hops {
            match rd.template_parent(at) {
                Some((pt, _)) => at = pt,
                None => return false,
            }
        }
        for step in &plan.steps {
            match *step {
                Step::Elem(x) if x.index() >= rd.elem_count(at) => return false,
                Step::Elem(_) => {}
                // Past an element step into another template: not followed.
                _ => break,
            }
        }
        true
    }

    /// Whether the choice input `p` names, and no property of it, starts
    /// with nothing chosen.
    pub(crate) fn nothing_chosen(&self, p: RefId) -> bool {
        let whole = self.p.names_a_component(p);
        let Some(node) = self.node_of_its_own(p).filter(|_| whole) else {
            return false;
        };
        let d = self.p.rd.dast;
        let mut inside = d.children(node).to_vec();
        while let Some(n) = inside.pop() {
            if d.kind(n) == NodeKind::Element {
                if d.attr_peek(n, "preSelect").is_some() {
                    return false;
                }
                inside.extend(d.children(n));
            }
        }
        ["preselectChoice", "prefill"]
            .iter()
            .all(|name| d.attr_peek(node, name).is_none())
    }

    /// The text of the choice the choice input `p` names, and no property
    /// of it, starts with chosen, where what is written decides it: the
    /// one `preselectChoice` gives, written as text or as one element of
    /// text alone (`<choice><math>x</math></choice>`), with no choice
    /// written by reference, nothing shuffled and nothing preselected
    /// otherwise (#4480).
    pub(crate) fn chosen_at_load(&self, p: RefId) -> Option<String> {
        let whole = self.p.names_a_component(p);
        let node = self.node_of_its_own(p).filter(|_| whole)?;
        let d = self.p.rd.dast;
        if ["shuffleOrder", "prefill"]
            .iter()
            .any(|name| d.attr_peek(node, name).is_some())
        {
            return None;
        }
        let at: usize = self
            .p
            .rd
            .attr_text(d.attr_peek(node, "preselectChoice")?)?
            .trim()
            .parse()
            .ok()?;
        let blank = |n: NodeId| d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty();
        let mut choices = Vec::new();
        for &n in d.children(node) {
            match d.kind(n) {
                NodeKind::Element if d.str(n) == "choice" => {
                    if d.attr_peek(n, "preSelect").is_some() {
                        return None;
                    }
                    choices.push(n);
                }
                NodeKind::Element if d.str(n) == "label" || d.str(n) == "shortDescription" => {}
                _ if blank(n) => {}
                _ => return None,
            }
        }
        let choice = *choices.get(at.checked_sub(1)?)?;
        let mut inside = d.children(choice).iter().copied().filter(|&n| !blank(n));
        let (Some(lone), None) = (inside.next(), inside.next()) else {
            return None;
        };
        let held = match d.kind(lone) {
            NodeKind::Element if d.str(lone) == "math" => d.children(lone).to_vec(),
            NodeKind::Text => vec![lone],
            _ => return None,
        };
        (!held.is_empty())
            .then(|| self.written_text(&held))
            .flatten()
    }

    /// Whether `p` names an entry of a list by an index, one that is a math.
    pub(crate) fn names_entry_math(&self, p: RefId) -> bool {
        !self.p.ar.refs[p.index()].entries.is_empty() && self.ref_kind(p) == Some(ValueKind::Math)
    }

    /// [`Planning::first_of_tuple`] of the value `p` names.
    pub(crate) fn first_of_tuple(&mut self, p: RefId) -> Option<Source> {
        self.p.first_of_tuple(self.t, p)
    }

    /// The text that reference `p` of [`Self::made_from`] names a component
    /// of, where that component writes text alone; none where the author
    /// wrote a property of it or an entry.
    pub(crate) fn made_from_text(&self, p: RefId) -> Option<String> {
        let r = &self.p.ar.refs[p.index()];
        let whole = r.entries.is_empty() && matches!(r.display, RefDisplay::Prop(..));
        let Some(&Step::Elem(x)) = r.steps.last().filter(|_| whole) else {
            return None;
        };
        let row = (self.p.rd).referent_row(self.p.rd.template_up(self.t, r.hops), x);
        self.written_content_of(row).map(|(text, _)| text)
    }

    /// The reference the element extends, as written, when it is an
    /// `extend` written in the source.
    pub(crate) fn extend_shown(&self) -> Option<String> {
        let p = self.elem().extend?;
        let d = self.p.rd.dast;
        if self.node() == NodeId::NONE || self.elem().copy != crate::dast::CopyKind::Extend {
            return None;
        }
        // A value's reference reads one of its props, which isn't written.
        let written = (crate::dast::EXTEND_ATTRS.iter())
            .find_map(|a| d.attr_peek(self.node(), a))
            .and_then(|a| self.p.rd.single_macro(a))
            .map(|m| d.macro_written(m));
        Some(format!(
            "${}",
            written.unwrap_or_else(|| self.p.ar.ref_display(d, p).to_string())
        ))
    }

    /// The pieces a bare `copy` of a list of its own pieces has as its own
    /// (`<list copy="$w"/>`, #4106), which outlining settled: the copied
    /// list's, read as a list's children are. None for any other element.
    pub(crate) fn copied_list_pieces(&mut self) -> Option<Result<Vec<ListPiece>>> {
        let node = self.p.rd.copied_list(self.t, self.e)?;
        let nodes = self.p.rd.dast.children(node).to_vec();
        Some(self.list_pieces(&nodes))
    }

    /// What the element copies, when it is a list holding what that loads
    /// with (`<list copy="$w"/>` of a list an input writes, COPIES-1.1).
    pub(crate) fn held_copy(&self) -> Option<RefId> {
        self.p.rd.held_copy(self.t, self.e)
    }

    /// The list over a value the element extends, or is in an extended
    /// container (COPIES-1.1, #5602): it is over that one's.
    pub(crate) fn linked_list(&self) -> Option<RefId> {
        self.p.rd.linked_list(self.t, self.e)
    }

    /// The text pieces written in list `p` names, when what it writes is
    /// text alone: a `copy` of it is that DoenetML written again
    /// (COPIES-1.1), whatever a write has made of it since, also where the
    /// copy is made after the load (in what an `addChildren` adds). None
    /// for any other list.
    pub(crate) fn written_list_text(&mut self, p: RefId) -> Option<Vec<ListPiece>> {
        // A copy with state holds what it holds when made (COPIES-1.2).
        if self.elem().copy != crate::dast::CopyKind::Copy {
            return None;
        }
        let (rt, re) = self.list_as_written(p)?;
        let row = self.p.rd.own_row(rt, re);
        let d = self.p.rd.dast;
        if row.extend.is_some()
            || row.node == NodeId::NONE
            || d.kind(row.node) != NodeKind::Element
            || d.attrs(row.node)
                .any(|a| crate::dast::is_extend_attr(d.attr_name(a)))
        {
            return None;
        }
        let nodes = d.children(row.node).to_vec();
        if !nodes.iter().all(|&n| d.kind(n) == NodeKind::Text) {
            return None;
        }
        let pieces = self.list_pieces(&nodes).ok()?;
        pieces
            .iter()
            .all(|x| matches!(x, ListPiece::Text(_)))
            .then_some(pieces)
    }

    /// The list `p` names as a whole: of one a copied or an extended
    /// container holds, the one that is of (#5602).
    fn list_as_written(&self, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let rd = &self.p.rd;
        let (mut rt, mut re) = rd.read_target(&self.p.ar, self.t, p)?;
        for _ in 0..64 {
            let row = rd.own_row(rt, re);
            if row.node != NodeId::NONE {
                break;
            }
            let Some(q) = rd.held_copy(rt, re).or_else(|| rd.linked_list(rt, re)) else {
                break;
            };
            (rt, re) = rd.read_target(&self.p.ar, rt, q)?;
        }
        Some((rt, re))
    }

    /// The `maxNumber` the list `p` names writes, a number, which a copy
    /// of it has too (COPIES-1.1).
    pub(crate) fn copied_max_number(&self, p: RefId) -> Option<f64> {
        let (rt, re) = self.list_as_written(p)?;
        let node = self.p.rd.own_row(rt, re).node;
        let a = (self.p.rd.dast).attr_peek((node != NodeId::NONE).then_some(node)?, "maxNumber")?;
        self.p.rd.attr_text(a)?.trim().parse().ok()
    }

    /// A prop of the element whose prop the element extends
    /// (`<vector extend="$v.displacement"/>` reads `$v`'s `name`): a
    /// setting the value it extends drops (#3428). None when it extends
    /// no prop, or the element has none of that name.
    pub(crate) fn extend_prop(&mut self, name: &str) -> Option<RefId> {
        let p = self.elem().extend?;
        let of = self.p.ar.refs[p.index()].prop?.of;
        let sel = of.resolve_prop(name)?;
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(of, sel));
        Some(self.p.ar.push_ref(plan))
    }

    /// The last of the element's element children written with tag `tag`
    /// (a graph's `<xLabel>`, #3000), a copy's clone as its source's tag.
    pub(crate) fn last_child_written(&self, tag: &str) -> Option<Inner> {
        let d = self.p.rd.dast;
        self.p
            .rd
            .elem_children(self.t, self.e)
            .into_iter()
            .rfind(|&x| {
                // A clone is written as what it copies, and that as what it
                // does (#6003).
                let (mut t, mut x) = (self.t, x);
                for _ in 0..32 {
                    let row = self.p.rd.referent_row(t, x);
                    let Some(of) = row.extend.filter(|_| row.cloned) else {
                        break;
                    };
                    let Some(at) = self.p.rd.static_target(&self.p.ar, t, of) else {
                        break;
                    };
                    (t, x) = at;
                }
                let node = self.p.rd.referent_row(t, x).made_from();
                node != NodeId::NONE && d.str(node).eq_ignore_ascii_case(tag)
            })
            .map(Inner)
    }

    /// Whether the element writes an element of tag `tag` among its own
    /// children.
    /// The node reference `p` was written at, or for an element child the
    /// plan names, that child as written: where a diagnostic about a
    /// value of the element goes (a chart's value, #5250). With it, the
    /// child's text when it holds text alone and writes no `hide`.
    pub(crate) fn piece_written(&self, p: RefId) -> Option<(NodeId, Option<String>)> {
        let node = self.p.ar.refs[p.index()].node;
        if node != NodeId::NONE {
            return Some((node, None));
        }
        let rd = &self.p.rd;
        let (rt, re) = rd.read_target(&self.p.ar, self.t, p)?;
        let node = rd.referent_row(rt, re).node;
        if node == NodeId::NONE {
            return None;
        }
        let d = rd.dast;
        let text = (d.attr_peek(node, "hide").is_none())
            .then(|| {
                d.children(node)
                    .iter()
                    .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
                    .collect::<Option<String>>()
            })
            .flatten();
        Some((node, text))
    }

    /// Whether the element writes attribute `name` empty, which loading
    /// took out, read as not written with a warning at it
    /// (DIAGNOSTICS-2.8): `<chart type="">` (#5250).
    pub(crate) fn attr_emptied(&self, name: &str) -> bool {
        let node = self.node();
        let d = self.p.rd.dast;
        node != NodeId::NONE
            && (d.emptied().iter().copied())
                .chain((d.rejected().iter()).filter_map(|&(n, a, why)| {
                    matches!(why, crate::dast::Rejected::NoValue).then_some((n, a))
                }))
                .any(|(n, a)| n == node && d.attr_name(a).eq_ignore_ascii_case(name))
    }

    /// The node the element's `extend` names, as written.
    fn extend_node(&self) -> Option<NodeId> {
        let p = self.elem().extend?;
        let rd = &self.p.rd;
        let (rt, re) = rd.made_from(&self.p.ar, self.t, p)?;
        Some(rd.referent_row(rt, re).node).filter(|&n| n != NodeId::NONE)
    }

    /// Attribute `name` as written on the element's `extend` referent
    /// (a presentation setting its extend takes, `inline`).
    pub(crate) fn extend_attr_text(&self, name: &str) -> Option<String> {
        let node = self.extend_node()?;
        let rd = &self.p.rd;
        rd.dast.attr_peek(node, name).and_then(|a| rd.attr_text(a))
    }

    /// Attribute `name` as written on the element's `extend` referent, or
    /// else on what that is made from, followed through its extends
    /// (`<choiceInput copy="$c3"/>` of `<choiceInput name="c3"
    /// extend="$c1"/>` takes `c1`'s `inline`).
    pub(crate) fn extend_chain_attr_text(&self, name: &str) -> Option<String> {
        let rd = &self.p.rd;
        let (mut t, mut p) = (self.t, self.elem().extend?);
        for _ in 0..32 {
            let (rt, re) = rd.made_from(&self.p.ar, t, p)?;
            let row = rd.referent_row(rt, re);
            if row.node != NodeId::NONE
                && let Some(a) = rd.dast.attr_peek(row.node, name)
            {
                return rd.attr_text(a);
            }
            (t, p) = (rt, row.extend?);
        }
        None
    }

    /// Whether the element's `extend` referent writes attribute `name`,
    /// as a literal or with a reference.
    pub(crate) fn extend_attr_written(&self, name: &str) -> bool {
        self.extend_node()
            .is_some_and(|node| self.p.rd.dast.attr_peek(node, name).is_some())
    }

    /// The tag of an input written in a `<{child}>` of what the element is
    /// made from, followed through its copies and extends to the first that
    /// writes one: what an inline copy can't show as text
    /// (REFERENCES-1.11).
    fn source_input_in(&self, child: &str) -> Option<String> {
        let rd = &self.p.rd;
        let (mut t, mut p) = (self.t, self.elem().extend?);
        for _ in 0..32 {
            let (rt, re) = rd.read_target(&self.p.ar, t, p)?;
            let row = rd.referent_row(rt, re);
            if row.node != NodeId::NONE
                && let Some((_, tag)) = input_in(rd.dast, row.node, child)
            {
                return Some(tag);
            }
            (t, p) = (rt, row.extend?);
        }
        None
    }

    /// The error of an inline copy or extend of a source with an input in a
    /// `<{child}>`, which it would show as text (REFERENCES-1.11): marked
    /// at the element as written, where one holding it (an answer it is in)
    /// would otherwise be marked.
    pub(crate) fn source_shows_no_input_in(&self, child: &'static str) -> Result<()> {
        let Some(input) = self.source_input_in(child) else {
            return Ok(());
        };
        let error = Error::InputNotShown {
            input,
            tag: child.into(),
        };
        Err(match self.node() {
            NodeId::NONE => error,
            mark => Error::AtNode {
                mark,
                error: Box::new(error),
            },
        })
    }

    /// An input written in a `<{child}>` of the element itself
    /// (`<choice><textInput/></choice>` of an inline choice input), which
    /// the `<{tag}>` shows as text and can't show: an error at the input,
    /// boxing nothing (REFERENCES-1.11). Whether there was one.
    pub(crate) fn error_at_input_in(&mut self, child: &str, tag: &str) -> bool {
        let Some((input, error)) = self.input_in_error(child, tag) else {
            return false;
        };
        self.p.ar.error_at(input, &error);
        true
    }

    /// The input written in a `<{child}>` of the element itself, and its
    /// error ([`Self::error_at_input_in`]).
    pub(crate) fn input_in_error(&self, child: &str, tag: &str) -> Option<(NodeId, Error)> {
        let mut node = self.node();
        // One an answer's choices are sugar for: they are written in the
        // answer (ADR 0088).
        if node == NodeId::NONE
            && self
                .component_type()
                .plays(crate::components::Role::ImplicitChoiceInput)
            && let Some((_, _, row)) = self.p.rd.enclosing_row(self.t, self.e)
        {
            node = row.node;
        }
        if node == NodeId::NONE {
            return None;
        }
        let (input, written) = input_in(self.p.rd.dast, node, child)?;
        Some((
            input,
            Error::InputNotShown {
                input: written,
                tag: tag.into(),
            },
        ))
    }

    /// Whether text, and whether anything else, is written in the element
    /// beside its children named by `tags`.
    pub(crate) fn writes_beside(&self, tags: &[&str]) -> (bool, bool) {
        let d = self.p.rd.dast;
        let mut found = (false, false);
        for n in self.content_nodes_of(None) {
            match d.kind(n) {
                NodeKind::Text => found.0 = true,
                NodeKind::Element if tags.contains(&d.str(n)) => {}
                _ => found.1 = true,
            }
        }
        found
    }

    pub(crate) fn writes_child(&self, tag: &str) -> bool {
        let d = self.p.rd.dast;
        self.content_nodes_of(None)
            .into_iter()
            .any(|n| d.kind(n) == crate::dast::NodeKind::Element && d.str(n) == tag)
    }

    /// Whether reference `p` is a boolean, or names a list of them whole.
    pub(crate) fn names_booleans(&self, p: RefId) -> bool {
        let rd = &self.p.rd;
        if rd.ref_value_kind(&self.p.ar, self.t, p) == Some(ValueKind::Boolean) {
            return true;
        }
        let plan = &self.p.ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && rd
                .ref_target_type(&self.p.ar, self.t, p)
                .ok()
                .flatten()
                .is_some_and(|ty| {
                    matches!(ty.type_decl(), crate::components::TypeDecl::ListOf(x) if x.tag() == "boolean")
                })
    }

    /// Reference `p`, given to a function as an argument, when it names
    /// what is no value a function takes (an object, content, a group of
    /// several, a list of those, a conditional that can show one): a
    /// warning at it, and the blank in its place (LISTS-1.7, #4581).
    pub(crate) fn argument_not_a_value(&mut self, p: RefId) -> Option<Source> {
        let node = self.p.ar.refs[p.index()].node;
        // A boolean, or a list of them, is no number a function takes
        // either (VALUES-1.4, #4581).
        if node != NodeId::NONE && self.names_booleans(p) {
            let message = match self.list_as_one_value(p) {
                Some(_) => {
                    let s = self.ref_shown(p);
                    format!(
                        "`{s}` holds values that are true or false, not numbers, so it is a blank here. To count one as 1 or 0, write it inside a `<number convertBoolean>`, such as `<number convertBoolean>{s}[1]</number>`"
                    )
                }
                None => self.boolean_as_number(p),
            };
            return Some(self.type_mix(Some(p), &message));
        }
        if node != NodeId::NONE && self.blank_label(p) {
            return Some(Source::constant(crate::program::MISSING));
        }
        let what = self.p.rd.argument_not_a_value(&self.p.ar, self.t, p)?;
        if node == NodeId::NONE {
            return None;
        }
        let source = self.ref_written(p);
        let message = what.message(&source);
        let args = Vec::from([
            ("reason", "functionGivenNotValues".to_string()),
            ("source", source),
            ("itemType", what.item_type),
            ("form", what.form.to_string()),
        ]);
        self.p.ar.warn_with(node, "doenet-w0203", &message, args);
        // Read by nothing, so no choice it goes through needs a stand-in
        // for the name.
        self.names_nothing(p);
        Some(Source::constant(crate::program::MISSING))
    }

    /// Whether reference `p` names whole a sequence of values whose count
    /// no record tells, only its referent's plan (`$f.variables`,
    /// `$m.entries`): a `<text>` joins its cells as the link finds them
    /// (`Sel::Joined`, #5184).
    pub(crate) fn names_a_whole_sequence(&self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        let Some(rp) = plan.prop else {
            return false;
        };
        matches!(rp.sel, PropSel::At(PropAt::Sequence(_)))
            && plan.entries.is_empty()
            && plan.then.is_none()
            && matches!(
                self.p.rd.ref_type(&self.p.ar, self.t, p),
                Typed::Is(crate::components::PropType::ListOf(ty))
                    if matches!(
                        crate::components::PropType::Is(ty).value_kind(),
                        Some(ValueKind::Math | ValueKind::Number | ValueKind::Text | ValueKind::Boolean)
                    )
            )
    }

    /// Why reference `p`, read where one value is, is none: it names a list
    /// (LISTS-1.7, #4458). None for anything else.
    pub(crate) fn list_as_one_value(&self, p: RefId) -> Option<String> {
        let rd = &self.p.rd;
        let ar = &self.p.ar;
        // A list property (a cobweb's `correctVertices`), and a repeat,
        // are lists too.
        (rd.names_a_list_value(ar, self.t, p)
            || rd.names_iterations(ar, self.t, p, false)
            || rd.names_a_list_prop(ar, self.t, p)
            || rd.ref_value_kind(ar, self.t, p) == Some(ValueKind::List))
        .then(|| list_as_one_value(&display_of(rd.dast, &self.p.ar.refs[p.index()])))
    }

    /// Whether reference `p` names nothing, as an item in error does.
    pub(crate) fn is_nothing(&self, p: RefId) -> bool {
        self.p.ar.refs[p.index()].names_nothing()
    }

    /// The error of the element, whose items are numbers or maths, where
    /// item `p` names a label or a `<title>`: a mix, as in a list of numbers
    /// (LISTS-2.8, #4976).
    pub(crate) fn refuse_label_item(&self, p: RefId) -> Result<()> {
        let Some(ty) = (self.p.rd).names_what_shows_its_text(&self.p.ar, self.t, p) else {
            return Ok(());
        };
        let node = self.node();
        let tag = match node == NodeId::NONE {
            true => self.component_type().tag(),
            false => self.p.rd.dast.str(node),
        };
        Err(Error::ListKindsMix {
            tag: tag.into(),
            kinds: format!("number, {}", ty.tag()),
            args: Box::new(crate::diagnostics::list_mix_args(
                tag,
                false,
                "number",
                ty.tag(),
            )),
        })
    }

    /// Whether reference `p`, read where a number or math is, names a label
    /// or a `<title>`, whose text is a text's where a text is read and
    /// nowhere else (REFERENCES-2.2, #4976): a type mix at it, and it names
    /// nothing from here on. One that is a latex in one branch and a text
    /// in another is an error there (#5615).
    pub(crate) fn blank_label(&mut self, p: RefId) -> bool {
        if let Some(error) = self.p.rd.latex_beside_text(&self.p.ar, self.t, p) {
            self.p.ar.error_at(self.p.ar.refs[p.index()].node, &error);
            self.names_nothing(p);
            return true;
        }
        let rd = &self.p.rd;
        let Some(ty) = rd.names_what_shows_its_text(&self.p.ar, self.t, p) else {
            return false;
        };
        let reader = self.component_type().tag();
        let node = self.p.ar.refs[p.index()].node;
        let message = if node == NodeId::NONE || !self.p.rd.dast.is_macro(node) {
            format!("a <{}> has no value a <{reader}> can read", ty.tag())
        } else {
            let shown = self.ref_shown(p);
            format!(
                "{shown} is a <{}>, which has no value a <{reader}> can read. To read one of its properties, name it, as {shown}.prop",
                ty.tag()
            )
        };
        self.type_mix(Some(p), &message);
        self.names_nothing(p);
        true
    }

    /// Whether reference `p` names a `<line>` whole, which is its equation
    /// where a math or a text reads it (REFERENCES-2.2, #4166, #5187): it
    /// names that prop from here on. And a name that is a `<latex>` in one
    /// branch and a text in another is read as the text, its value (#5615).
    pub(crate) fn read_as_its_equation(&mut self, p: RefId) -> bool {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        if matches!(plan.steps.last(), Some(Step::Iface(..))) {
            let types = self.p.rd.chosen_types(&self.p.ar, self.t, p);
            if crate::components::types::latex_among_texts(&types)
                && let Some(text) = crate::components::types::join(&types)
            {
                self.p.ar.ref_mut(p).prop = text.default_sel().map(|sel| RefProp::of(text, sel));
            }
            return false;
        }
        let ty = self.p.rd.ref_target_type(&self.p.ar, self.t, p);
        let Some(ty) = ty.ok().flatten() else {
            return false;
        };
        if ty.def().default_prop.is_none()
            && let Some(crate::components::types::StandsIn::Shows {
                prop: "equation", ..
            }) = ty.typing().and_then(|t| t.stands_in)
            && let Some(prop) = RefProp::named(ty, "equation")
        {
            self.p.ar.ref_mut(p).prop = Some(prop);
            return true;
        }
        false
    }

    /// Reference `p` made to name nothing: the blank wherever it is read.
    pub(crate) fn names_nothing(&mut self, p: RefId) {
        let plan = self.p.ar.ref_mut(p);
        plan.steps = vec![Step::Nothing];
        plan.hops = 0;
    }

    pub(crate) fn type_mix(&mut self, at: Option<RefId>, message: &str) -> Source {
        // A reference the compile made itself (an element child's) is
        // warned at the element.
        let node = match at.map(|p| &self.p.ar.refs[p.index()]) {
            Some(plan) if plan.node != NodeId::NONE => plan.node,
            // An element child, written in the element (a `<number>` in a
            // list of booleans): warned where it is written.
            Some(plan)
                if let [Step::Elem(x)] = plan.steps[..]
                    && plan.hops == 0
                    && self.p.rd.own_row(self.t, x).node != NodeId::NONE =>
            {
                self.p.rd.own_row(self.t, x).node
            }
            _ => self.node(),
        };
        // One written inside what it names reads itself: a cycle, an error
        // at it, before any question of its type (NAMES-1.7, #5134, #5149).
        if let Some(p) = at
            && let plan = &self.p.ar.refs[p.index()]
            && plan.node != NodeId::NONE
            && let Some((rt, re)) = self.p.rd.read_target(&self.p.ar, self.t, p)
            && self
                .p
                .rd
                .written_within(self.p.rd.referent_row(rt, re).node, plan.node)
        {
            let m = plan.node;
            let error = Error::CycleAt {
                label: format!("${}", self.p.rd.dast.macro_written(m)),
                marks: vec![m],
                boxes: Vec::new(),
            };
            self.p.ar.error_at(m, &error);
            return Source::constant(crate::program::MISSING);
        }
        // So does one whose index reads the element being planned (`$l[$i]`
        // in `<boolean name="i">`): an error at the index and at the
        // reference (NAMES-1.7, DIAGNOSTICS-2.4, #5149).
        if let Some(p) = at
            && let m = self.p.ar.refs[p.index()].node
            && m != NodeId::NONE
            && let own = self.node()
            && own != NodeId::NONE
            && let Some(name) = self.p.rd.attr_name_str(own, "name")
        {
            let d = self.p.rd.dast;
            let index = d
                .macro_parts(m)
                .flat_map(|part| d.part_indices(part))
                .find_map(|nodes| {
                    nodes.iter().copied().find(|&n| {
                        d.is_macro(n) && d.macro_path(n) == [name] && d.macro_parts(n).count() == 1
                    })
                });
            if let Some(i) = index {
                for at in [m, i] {
                    let error = Error::CycleAt {
                        label: format!("${}", d.macro_written(at)),
                        marks: vec![at],
                        boxes: Vec::new(),
                    };
                    self.p.ar.error_at(at, &error);
                }
                return Source::constant(crate::program::MISSING);
            }
        }
        self.p.ar.type_mix(node, message)
    }

    /// Warns that the element cannot be what its attributes ask, with a
    /// diagnostic code and message. What the planner cannot define is
    /// [`Wire::undefined`] of what this returns.
    pub(crate) fn warn(&mut self, code: &'static str, message: &str) -> Warned {
        let node = self.node();
        self.p.ar.warn(node, code, message)
    }

    /// Its `weight`, when it writes one, is unused while `aggregate`, its
    /// `aggregateScores`, is 0: a warning once what that references is
    /// known, where it is one reference (`Planning::warn_weight_unused`).
    pub(crate) fn weight_unused_while_zero(&mut self, aggregate: &Source) {
        if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = *aggregate
            && self.written_attr_nodes("weight").is_some()
        {
            // One a reader turns off may leave it unused: an info, there
            // for good (DIAGNOSTICS-2.9, #5180).
            if self.attr_reads_an_input("aggregateScores") {
                let message = crate::components::containers::check_work::UNUSED_WEIGHT;
                self.info_at_attribute(None, "doenet-w0254", message, &[]);
                return;
            }
            let at = (self.node(), self.t, p);
            self.p.ar.weight_refs.push(at);
        }
    }

    /// [`Self::warn`], with the values that fill the coded message's
    /// blanks, by name.
    pub(crate) fn warn_with(
        &mut self,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) -> Warned {
        let node = self.node();
        let args = args.to_vec();
        self.p.ar.warn_with(node, code, message, args)
    }

    /// Whether math text `id`, one [`Self::math_read_with`] recorded, is
    /// math that parses.
    pub(crate) fn math_parses(&self, id: ExprId) -> bool {
        self.p.ar.sym_text.get(&id).is_none_or(|sym| {
            let engine = &mut crate::sym::Engine::new();
            let d = self.p.rd.dast;
            sym.parse_tree::<RefId>(d, engine).is_ok() || sym.parse_constant(d, engine).is_ok()
        })
    }

    /// Whether the element's content, planned as `id`, holds for good what
    /// is no subset of the reals in `variable` (`(a, b)`, `y > 1` in `x`),
    /// written there or by references to what is fixed (#5543). False where
    /// it is blank, doesn't parse, or is an extend's source's, read in the
    /// source's variable: the source tells it.
    pub(crate) fn holds_no_subset(&self, id: ExprId, variable: &str) -> bool {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE {
            return false;
        }
        let Some(sym) = self.p.ar.sym_text.get(&id) else {
            return false;
        };
        let d = rd.dast;
        let written = d.children(node);
        let own = !written.is_empty();
        if !own && d.attr(node, "variable").is_none() {
            return false;
        }
        let engine = &mut crate::sym::Engine::new();
        let read = if !own || self.literal_text(written).is_some() {
            sym.parse_constant(d, engine)
        } else {
            let scope = rd.own_row(self.t, self.e).name_scope;
            match rd.fixed_text(self.t, scope, written) {
                // What a power is of reads otherwise in a reference.
                Some(text) if !text.contains('^') => {
                    engine.parse_constant_as(&text, sym.opts().as_deref())
                }
                _ => return false,
            }
        };
        read.is_ok_and(|h| !engine.is_wholly_blank(h) && !engine.names_subset(h, variable))
    }

    /// Whether what a reader enters can leave the element's content no
    /// subset of the reals: it reads an input, other than a subset input
    /// named alone, whose value always is one (DIAGNOSTICS-2.9, #5543).
    pub(crate) fn subset_may_be_none(&mut self) -> bool {
        let node = self.node();
        if node == NodeId::NONE {
            return false;
        }
        let d = self.p.rd.dast;
        let written = d.children(node).to_vec();
        if written.iter().any(|&n| d.kind(n) == NodeKind::Element) {
            return self.content_reads_an_input();
        }
        if !self.position_reads_an_input(None) {
            return false;
        }
        let mut solid = written
            .iter()
            .filter(|&&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
        let (Some(&only), None) = (solid.next(), solid.next()) else {
            return true;
        };
        let &[name] = d.macro_path(only) else {
            return true;
        };
        let rd = &self.p.rd;
        let scope = rd.own_row(self.t, self.e).name_scope;
        match rd.lookup(self.t, scope, name) {
            Ok(Some((hops, e))) => !(rd
                .referent_row(rd.template_up(self.t, hops), e)
                .component_type)
                .always_holds_a_subset(),
            _ => true,
        }
    }

    /// [`Self::warn_with`], about the element's attribute `attr`: a
    /// viewer marks the attribute, not the element.
    pub(crate) fn warn_at_attribute(
        &mut self,
        attr: &str,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) -> Warned {
        let node = self.node();
        let args = args.to_vec();
        self.p.ar.warn_at_attribute(node, attr, code, message, args)
    }

    /// An error with code `code` at the element's attribute `attr`, which
    /// is then read as not written: its box follows the element
    /// (DIAGNOSTICS-2.1, DIAGNOSTICS-2.8, #5234).
    pub(crate) fn error_at_attribute(
        &mut self,
        attr: &str,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let node = self.node();
        if node == NodeId::NONE {
            return;
        }
        let mut d = Diagnostic::warning(code, Some(node), message.into());
        d.kind = crate::diagnostics::Kind::Error;
        d.args = crate::diagnostics::texts(args.to_vec());
        d.attribute = Some(attr.to_string());
        self.p.ar.report(d);
    }

    /// A warning with code `code` at the element, whatever its code's
    /// prefix: the current core's `doenet-i…` reported as a warning where
    /// the DoenetML decides it (DIAGNOSTICS-2.2; an array written as a
    /// point, #3327).
    pub(crate) fn warn_decided(
        &mut self,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let mut d = Diagnostic::warning(code, Some(self.node()), message.into());
        d.args = crate::diagnostics::texts(args.to_vec());
        self.p.ar.report(d);
    }

    /// An info with code `code` about the element's attribute `attr`, or
    /// the element itself without one, decided at compile and present for
    /// good (DIAGNOSTICS-2.2, #3949): what a reader may enter there that
    /// the element can't use.
    pub(crate) fn info_at_attribute(
        &mut self,
        attr: Option<&str>,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let node = self.node();
        self.info_at_attribute_of(node, attr, code, message, args);
    }

    /// [`Self::error_at_attribute`] about node `node`'s attribute: a member
    /// the element plans, as a point plans its constraints (ADR 0080).
    pub(crate) fn error_at_attribute_of(
        &mut self,
        node: NodeId,
        attr: Option<&str>,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let mut d = Diagnostic::warning(code, Some(node), message.into());
        d.kind = crate::diagnostics::Kind::Error;
        d.args = crate::diagnostics::texts(args.to_vec());
        d.attribute = attr.map(str::to_string);
        self.p.ar.report(d);
    }

    /// A warning about node `node`, at its attribute `attr` or the whole
    /// of it with none: a member the element plans, as a curve plans its
    /// functions (#5193).
    pub(crate) fn warn_at_attribute_of(
        &mut self,
        node: NodeId,
        attr: Option<&str>,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let mut d = Diagnostic::warning(code, Some(node), message.into());
        d.args = crate::diagnostics::texts(args.to_vec());
        d.attribute = attr.map(str::to_string);
        self.p.ar.report(d);
    }

    /// [`Self::info_at_attribute`] about node `node`'s attribute: a member
    /// the element plans, as a point plans its constraints (ADR 0080).
    pub(crate) fn info_at_attribute_of(
        &mut self,
        node: NodeId,
        attr: Option<&str>,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let mut d = Diagnostic::info(code, Some(node), message.into());
        d.args = crate::diagnostics::texts(args.to_vec());
        d.attribute = attr.map(str::to_string);
        self.p.ar.report(d);
    }

    /// The input a value `source` reads directly, by a reference written
    /// in the attribute (`xMin="$n"` of a `<mathInput name="n">`, or in an
    /// expression there, `to="$n+3"`), as the reference shows it: what a
    /// reader enters reaches it as entered.
    pub(crate) fn input_read_by(&mut self, source: &Source) -> Option<String> {
        let refs: Vec<RefId> = match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, _))) => vec![*p],
            Source::Flow(Flow::Op(_, args)) => args
                .iter()
                .filter_map(|a| match a {
                    Arg::Ref(p, _) => Some(*p),
                    _ => None,
                })
                .collect(),
            Source::Flow(Flow::Math(id)) => {
                let mut refs = Vec::new();
                self.p.ar.arena.cell_leaves(*id, &mut refs);
                refs
            }
            _ => Vec::new(),
        };
        refs.into_iter().find_map(|p| {
            // An input named whole, or a value of it a reader sets
            // (`$mi.immediateValue`).
            let reads = match self.p.ar.refs[p.index()].prop {
                Some(prop) => {
                    prop.of.is_input() && READER_SET.contains(&&*prop.of.sel_name(prop.sel))
                }
                None => self.reference_type(p).ok().flatten()?.is_input(),
            };
            reads.then(|| self.ref_shown(p))
        })
    }

    /// The text attribute `name` holds for good, through references to
    /// elements that write literal text ([`SourceReader::fixed_text`](crate::compile::read::SourceReader::fixed_text)): known at
    /// compile, as the DoenetML fixes it (DIAGNOSTICS-2.2).
    pub(crate) fn attr_fixed_text(&self, name: &str) -> Option<String> {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE {
            return None;
        }
        let scope = rd.own_row(self.t, self.e).name_scope;
        let a = rd.dast.attr(node, name)?;
        rd.fixed_text(self.t, scope, rd.dast.attr_children(a))
    }

    /// [`Self::attr_fixed_text`] of node `node`'s attribute `name`, a
    /// member the element plans (a point's constraint), with whether it is
    /// written as literal text there.
    pub(crate) fn attr_fixed_text_of(&self, node: NodeId, name: &str) -> Option<(String, bool)> {
        let rd = &self.p.rd;
        if node == NodeId::NONE {
            return None;
        }
        let scope = rd.own_row(self.t, self.e).name_scope;
        let a = rd.dast.attr(node, name)?;
        let kids = rd.dast.attr_children(a);
        let literal = kids.iter().all(|&n| rd.dast.kind(n) == NodeKind::Text);
        Some((rd.fixed_text(self.t, scope, kids)?, literal))
    }

    /// Whether the element's attribute `name`, as written, reads an input
    /// by any chain of references: what a reader enters decides it
    /// (DIAGNOSTICS-2.9, #5180).
    pub(crate) fn attr_reads_an_input(&self, name: &str) -> bool {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE {
            return false;
        }
        let scope = rd.own_row(self.t, self.e).name_scope;
        rd.dast
            .attr(node, name)
            .is_some_and(|a| rd.reads_an_input(self.t, scope, rd.dast.attr_children(a)))
    }

    /// Whether a reader can change how many points the element's attribute
    /// `name` gives, down to none: by what they enter, or by a button
    /// (DIAGNOSTICS-2.9, #5462).
    pub(crate) fn attr_points_may_be_none(&self, name: &str) -> bool {
        let (node, rd) = (self.node(), &self.p.rd);
        node != NodeId::NONE
            && rd.dast.attr(node, name).is_some_and(|a| {
                let scope = rd.own_row(self.t, self.e).name_scope;
                let nodes = rd.dast.attr_children(a);
                rd.reads_an_input(self.t, scope, nodes)
                    || rd.action_decides_points(self.t, scope, nodes)
            })
    }

    /// Whether attribute `name` of the element reference `p` names by a
    /// path of names alone reads an input by any chain of references (a
    /// function's `numInputs="$n"`, for an evaluation of it): what a reader
    /// enters decides it (DIAGNOSTICS-2.9, #5383).
    pub(crate) fn referent_attr_reads_an_input(&self, p: RefId, name: &str) -> bool {
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some()
            || !r.entries.is_empty()
            || !r.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return false;
        }
        let Some(&Step::Elem(last)) = r.steps.last() else {
            return false;
        };
        let t = self.p.rd.template_up(self.t, r.hops);
        let (t, last) = self.written_at(t, last);
        let rd = &self.p.rd;
        let row = rd.referent_row(t, last);
        if row.node == NodeId::NONE {
            return false;
        }
        rd.dast
            .attr(row.node, name)
            .is_some_and(|a| rd.reads_an_input(t, row.name_scope, rd.dast.attr_children(a)))
    }

    /// Whether a repeat written in the content of node `node` (a member's,
    /// as a point's `<constrainTo>`), or in a group there, has a count
    /// that what a reader enters decides (`to="$n"`), so it may make
    /// nothing (DIAGNOSTICS-2.2, #3798).
    pub(crate) fn content_count_read(&self, node: NodeId) -> bool {
        let rd = &self.p.rd;
        let d = rd.dast;
        let scope = rd.own_row(self.t, self.e).name_scope;
        let mut todo: Vec<NodeId> = d.children(node).to_vec();
        while let Some(n) = todo.pop() {
            if d.kind(n) != crate::dast::NodeKind::Element || d.copy_kind(n).is_some() {
                continue;
            }
            let counts: &[&str] = match d.str(n) {
                "repeatForSequence" => &["from", "to", "length", "step"],
                "repeat" => &["for"],
                "group" => {
                    todo.extend(d.children(n));
                    continue;
                }
                _ => continue,
            };
            let read = counts.iter().any(|&name| {
                d.attr(n, name)
                    .is_some_and(|a| rd.reads_an_input(self.t, scope, d.attr_children(a)))
            });
            if read {
                return true;
            }
        }
        false
    }

    /// Whether the element's own content, as written, reads an input by
    /// any chain of references (`<mean><sequence length="$n"/></mean>`):
    /// what a reader enters decides it (DIAGNOSTICS-2.2, #4235).
    pub(crate) fn content_reads_an_input(&self) -> bool {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE {
            return false;
        }
        let scope = rd.own_row(self.t, self.e).name_scope;
        rd.reads_an_input(self.t, scope, rd.dast.children(node))
    }

    /// [`Self::content_reads_an_input`], of the values there alone, not of
    /// how many a repeat or a sequence among them makes.
    pub(crate) fn content_values_read_an_input(&self) -> bool {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE || !self.p.input_written {
            return false;
        }
        // An input written there is an error at it, not a value.
        let is_input = |&n: &NodeId| {
            rd.dast.kind(n) == NodeKind::Element
                && ComponentType::from_tag(rd.dast.str(n)).is_some_and(|ty| ty.is_input())
        };
        if rd.dast.children(node).iter().any(is_input) {
            return false;
        }
        let scope = rd.own_row(self.t, self.e).name_scope;
        rd.values_read_an_input(self.t, scope, rd.dast.children(node))
    }

    /// The references written directly in the element's content that read
    /// an input by any chain of references (`$mi` in a chart's `4 $mi`, or
    /// `$v` a repeat over one gives): each a value a reader decides
    /// (DIAGNOSTICS-2.9, #5180).
    pub(crate) fn content_refs_reading_an_input(&self) -> Vec<(NodeId, String)> {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE || !self.p.input_written {
            return Vec::new();
        }
        let scope = rd.own_row(self.t, self.e).name_scope;
        let d = rd.dast;
        // The `valueName` of a repeat around it, whose `for` reads one.
        let iteration_value_read = |m: NodeId| {
            let &[name] = d.macro_path(m) else {
                return false;
            };
            let name = d.strings.get(name).trim();
            let (mut t, mut e) = (self.t, self.e);
            for _ in 0..16 {
                let Some((at, ae, row)) = rd.enclosing_row(t, e) else {
                    return false;
                };
                let n = row.written();
                if n != NodeId::NONE
                    && d.str(n) == "repeat"
                    && d.attr_peek(n, "valueName").is_some_and(|a| {
                        matches!(d.attr_children(a), &[k]
                            if d.kind(k) == NodeKind::Text && d.str(k).trim() == name)
                    })
                {
                    return d.attr_peek(n, "for").is_some_and(|a| {
                        rd.reads_an_input(at, row.name_scope, d.attr_children(a))
                    });
                }
                (t, e) = (at, ae);
            }
            false
        };
        d.children(node)
            .iter()
            .copied()
            .filter(|&n| {
                d.kind(n) == crate::dast::NodeKind::Macro
                    && (rd.reads_an_input(self.t, scope, &[n]) || iteration_value_read(n))
            })
            .map(|n| (n, format!("${}", d.macro_written(n))))
            .collect()
    }

    /// Whether a position written at the element's attribute `attr`, or
    /// in its content with none, reads an input by any chain of
    /// references (`<point>($x,2)</point>`, `through="$A $C"`), a value a
    /// repeat or a sequence gives not followed (DIAGNOSTICS-2.9, #5180).
    pub(crate) fn position_reads_an_input(&self, attr: Option<&str>) -> bool {
        let node = self.node();
        let rd = &self.p.rd;
        if node == NodeId::NONE || !self.p.input_written {
            return false;
        }
        let d = rd.dast;
        use crate::dast::NodeKind;
        // Text reads nothing: only a reference, or an element written in
        // an attribute, a function macro's evaluation in the content
        // (`$$f(3)`), and not the tags beside the content (a `<label>`, a
        // constraint, a case of them).
        let written: &[NodeId] = match attr {
            Some(name) => match d.attr(node, name) {
                Some(a) => d.attr_children(a),
                None => return false,
            },
            None => d.children(node),
        };
        let reads = |n: NodeId| match d.kind(n) {
            NodeKind::Macro => true,
            NodeKind::Element => {
                attr.is_some()
                    || d.is_from_function_macro(n)
                    || matches!(d.str(n), "math" | "number") && d.copy_kind(n).is_none()
            }
            _ => false,
        };
        let scope = rd.own_row(self.t, self.e).name_scope;
        if !written.iter().any(|&n| reads(n)) {
            return false;
        }
        let nodes: Vec<NodeId> = written.iter().copied().filter(|&n| reads(n)).collect();
        rd.values_read_an_input(self.t, scope, &nodes)
            || rd.names_a_value_an_input_sets(self.t, scope, &nodes)
    }

    /// [`Self::info_at_attribute`] at attribute `name` where what a reader
    /// enters decides it ([`Self::attr_reads_an_input`]): an info at load,
    /// there for good, of what is used while it is no value the attribute
    /// takes (`cells-setting-default`, DIAGNOSTICS-2.9, #5180).
    pub(crate) fn info_if_reader_decides(
        &mut self,
        name: &str,
        meanwhile: crate::diagnostics::Meanwhile<'_>,
        message: &str,
    ) {
        if self.attr_reads_an_input(name) {
            self.info_at_attribute(
                Some(name),
                "cells-setting-default",
                message,
                &crate::diagnostics::meanwhile_args(name, meanwhile),
            );
        }
    }

    /// The input a value `source` reads ([`Self::input_read_by`]) where a
    /// reader could make it a value `valid` refuses; None where the
    /// DoenetML shows none can: a `<slider>` named whole, whose literal
    /// `from`, `to` and `step` give only values `valid` takes
    /// (DIAGNOSTICS-2.9).
    pub(crate) fn input_may_leave_invalid(
        &mut self,
        source: &Source,
        valid: impl Fn(f64) -> bool,
    ) -> Option<String> {
        let input = self.input_read_by(source)?;
        let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = source else {
            return Some(input);
        };
        let rd = &self.p.rd;
        let Some((t, e)) = rd.read_target(&self.p.ar, self.t, *p) else {
            return Some(input);
        };
        let node = rd.referent_row(t, e).node;
        let Some(ty) = self.reference_type(*p).ok().flatten() else {
            return Some(input);
        };
        if node == NodeId::NONE {
            return Some(input);
        }
        let rd = &self.p.rd;
        let written = |name: &str| {
            rd.dast
                .attr_peek(node, name)
                .map(|a| rd.attr_text(a).unwrap_or_else(|| "$".into()))
        };
        match crate::components::inputs::slider::values_taken(ty, written) {
            Some(values) if values.iter().all(|&v| valid(v)) => None,
            _ => Some(input),
        }
    }

    /// Every text a reader can make the input that `p` names whole hold: a
    /// slider's values, by literal settings, or a choice input's choices,
    /// one chosen from the start. None where `p` names anything else, or
    /// what can hold any text (DIAGNOSTICS-2.9).
    pub(crate) fn texts_a_reader_gives(&self, p: RefId) -> Option<Vec<String>> {
        if self.choice_input_always_holds(p, |_| true) {
            return self.ref_written_choice_texts(p)?.into_iter().collect();
        }
        let r = &self.p.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        let row = self.ref_written_row(p)?;
        let rd = &self.p.rd;
        let written = |name: &str| {
            rd.dast
                .attr_peek(row.node, name)
                .map(|a| rd.attr_text(a).unwrap_or_else(|| "$".into()))
        };
        let values = crate::components::inputs::slider::values_taken(row.component_type, written)?;
        Some(values.iter().map(f64::to_string).collect())
    }

    /// Notes that an action calls the component `p` names, which it can
    /// change though no graph draws it (#5341).
    pub(crate) fn called_by_an_action(&mut self, p: RefId) {
        let rd = &self.p.rd;
        let node = (rd.read_target(&self.p.ar, self.t, p))
            .map_or(NodeId::NONE, |(t, e)| rd.referent_row(t, e).node);
        self.p.ar.called.insert(node);
    }

    /// How a reader can set the `x` that reference `p` gives, a point named
    /// whole (`whole`) or a coordinate (DIAGNOSTICS-2.9, #5193): exactly,
    /// where it is typed, a slider's that can take a value `avoid` refuses,
    /// a value a button writes, or a point held to a grid; by free drags
    /// alone, a point written with coordinates, at its `x` at load; else
    /// not at all, or not known.
    pub(crate) fn reader_sets_x(
        &mut self,
        p: RefId,
        whole: bool,
        avoid: impl Fn(f64) -> bool,
    ) -> crate::components::XSet {
        use crate::components::XSet;
        let Some(ty) = self.reference_type(p).ok().flatten() else {
            return XSet::Unknown;
        };
        let rd = &self.p.rd;
        let Some((t, e)) = rd.read_target(&self.p.ar, self.t, p) else {
            return XSet::Unknown;
        };
        let node = rd.referent_row(t, e).node;
        if node == NodeId::NONE {
            return XSet::Unknown;
        }
        let d = rd.dast;
        if whole {
            if self.ref_kind(p) != Some(ValueKind::Point) {
                return XSet::Unknown;
            }
            let held = d.children(node).iter().any(|&c| {
                d.kind(c) == crate::dast::NodeKind::Element
                    && matches!(d.str(c), "constrainToGrid" | "attractToGrid")
            });
            if held {
                return XSet::Exact;
            }
            let kids = d.children(node).to_vec();
            let text = self.literal_text(&kids).unwrap_or_default();
            let x = text
                .trim()
                .strip_prefix('(')
                .and_then(|t| t.split(',').next())
                .and_then(|x| x.trim().parse::<f64>().ok());
            return x.map_or(XSet::Unknown, XSet::Drag);
        }
        if ty.is_input() {
            let source = Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)));
            return match self.input_may_leave_invalid(&source, avoid) {
                Some(_) => XSet::Exact,
                None => XSet::Never,
            };
        }
        // A value an action writes (`<updateValue target="$n">`): exactly,
        // unless what it writes is a number `avoid` takes.
        let shown = self.ref_shown(p);
        let d = self.p.rd.dast;
        let written = crate::dast::NodeId::below(d.len()).find_map(|n| {
            (d.kind(n) == crate::dast::NodeKind::Element
                && d.str(n) == "updateValue"
                && d.attr_peek(n, "target")
                    .is_some_and(|a| d.source(d.attr_children(a)).trim() == shown))
            .then(|| {
                d.attr_peek(n, "newValue")
                    .and_then(|a| self.p.rd.attr_text(a))
                    .and_then(|v| v.trim().parse::<f64>().ok())
            })
        });
        match written {
            Some(Some(v)) if avoid(v) => XSet::Never,
            Some(_) => XSet::Exact,
            None => XSet::Never,
        }
    }

    /// [`Self::warn_at_attribute`], with arguments `args`, and arguments
    /// that are lists (a catalog's `$attributes`, which a translation joins
    /// and counts).
    pub(crate) fn warn_listing_at_attribute(
        &mut self,
        attr: &str,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
        lists: Vec<(&'static str, Vec<String>)>,
    ) -> Warned {
        let node = self.node();
        let mut args = crate::diagnostics::texts(args.to_vec());
        args.extend(
            lists
                .into_iter()
                .map(|(k, v)| (k, crate::diagnostics::Arg::List(v))),
        );
        self.p
            .ar
            .warn_at_attribute_args(node, attr, code, message, args)
    }

    /// The text attribute `name` of the element's child `child` holds as
    /// written, when it holds text alone ([`Self::written_attr_text`] of
    /// the child).
    pub(crate) fn child_written_attr_text(&self, child: &Inner, name: &str) -> Option<String> {
        let node = self.p.rd.owned_row(self.t, self.e, child.0).node;
        if node == NodeId::NONE {
            return None;
        }
        let rd = &self.p.rd;
        rd.dast.attr_peek(node, name).and_then(|a| rd.attr_text(a))
    }

    /// How many references attribute `name` of the element's child
    /// `child` writes (`ref="$P $Q"`: 2); 0 when it isn't written.
    pub(crate) fn child_attr_references(&self, child: &Inner, name: &str) -> usize {
        let node = self.p.rd.owned_row(self.t, self.e, child.0).node;
        if node == NodeId::NONE {
            return 0;
        }
        let d = self.p.rd.dast;
        d.attr_peek(node, name).map_or(0, |a| {
            d.attr_children(a)
                .iter()
                .filter(|&&n| d.kind(n) == crate::dast::NodeKind::Macro)
                .count()
        })
    }

    /// A warning at the element's child `child`, which it is about, its
    /// message from the child's tag and written `name` (`<parabola>
    /// (p)`, `<legend>`): `message` given that subject (an element
    /// PreFigure doesn't draw, `doenet-w0084`). The subject fills the
    /// code's blank `subject`, and `more` its others.
    pub(crate) fn warn_at_child(
        &mut self,
        child: &Inner,
        code: &'static str,
        message: impl Fn(&str) -> String,
        more: &[(&'static str, String)],
    ) -> Warned {
        let node = self.p.rd.owned_row(self.t, self.e, child.0).node;
        let subject = self.child_subject(child);
        let args = [("subject", subject.clone())]
            .into_iter()
            .chain(more.iter().cloned())
            .collect();
        self.p.ar.warn_with(node, code, &message(&subject), args)
    }

    /// The element's child `child` as a message names it: `<curve> (c)`.
    pub(crate) fn child_subject(&self, child: &Inner) -> String {
        let row = self.p.rd.owned_row(self.t, self.e, child.0);
        let (node, ty) = (row.node, row.component_type);
        let rd = &self.p.rd;
        let name = (node != NodeId::NONE)
            .then(|| {
                rd.dast
                    .attr_peek(node, "name")
                    .and_then(|a| rd.attr_text(a))
            })
            .flatten();
        match name {
            Some(n) => format!("<{}> ({})", ty.tag(), n.trim()),
            None => format!("<{}>", ty.tag()),
        }
    }

    /// [`Self::warn_at_child`], with a message that names something else (a
    /// curve's label PreFigure doesn't draw, named by its curve).
    pub(crate) fn warn_at_child_about(
        &mut self,
        child: &Inner,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) -> Warned {
        let node = self.p.rd.owned_row(self.t, self.e, child.0).node;
        self.p.ar.warn_with(node, code, message, args.to_vec())
    }

    /// [`Self::warn_at_attribute`], about attribute `attr` of the
    /// element's child `child` (a `<choice>`'s `preSelect`).
    pub(crate) fn warn_at_child_attribute(
        &mut self,
        child: &Inner,
        attr: &str,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) -> Warned {
        let args = args.to_vec();
        let node = self.p.rd.owned_row(self.t, self.e, child.0).node;
        self.p.ar.warn_at_attribute(node, attr, code, message, args)
    }

    /// [`Self::error_at_attribute`], about attribute `attr` of the
    /// element's child `child` (a `<premise>`'s `matches`).
    pub(crate) fn error_at_child_attribute(
        &mut self,
        child: &Inner,
        attr: &str,
        code: &'static str,
        message: &str,
        args: &[(&'static str, String)],
    ) {
        let node = self.p.rd.owned_row(self.t, self.e, child.0).node;
        if node == NodeId::NONE {
            return;
        }
        let mut d = Diagnostic::warning(code, Some(node), message.into());
        d.kind = crate::diagnostics::Kind::Error;
        d.args = crate::diagnostics::texts(args.to_vec());
        d.attribute = Some(attr.to_string());
        self.p.ar.report(d);
    }

    /// Says the math text planned from here on binds `names` (a
    /// `<function>`'s variables; `None` for names given by reference), or
    /// with `None` nothing; returns what it bound before. An evaluation
    /// inlined in it brings no free symbol these would capture (ADR 0088).
    pub(crate) fn set_formula_binds(
        &mut self,
        binds: Option<Option<Vec<String>>>,
    ) -> Option<Option<Vec<String>>> {
        std::mem::replace(&mut self.p.ar.formula_binds, binds)
    }

    // Operators over math (ADR 0043).

    /// A scalar planned from the record as the text it was written as: a
    /// literal's number, math text with no reference as written (`c`,
    /// `3x`, `aZ`); `None` for anything else (a reference, math reading
    /// one). What a sequence of letters or math reads its parameters as
    /// (ADR 0074).
    pub(crate) fn source_text(&self, source: &Source) -> Option<String> {
        match source {
            Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => {
                Some(crate::sym::engine::number_text(*v))
            }
            Source::Flow(Flow::Math(id) | Flow::Symbol(id)) => match self.p.ar.sym_text.get(id)? {
                text @ SymText::Nodes {
                    plans, opts: None, ..
                } if plans.is_empty() => Some(text.spell(self.p.rd.dast)),
                SymText::Spelled(text) => Some(text.clone()),
                // Read with settings, a number is one still: `3` with
                // `splitSymbols="false"`, not `2E3` read as 2000.
                text if text.plans().is_empty() => Some(text.spell(self.p.rd.dast))
                    .filter(|t| crate::compile::ir::expr::number_as_math(t.trim()).is_some()),
                _ => None,
            },
            _ => None,
        }
    }

    /// An operand planned from the record (a literal, a reference, math
    /// text, as [`PlanCtx::value_of`] plans one) as an expression the
    /// symbolic engine reads: the number, the reference's leaf, or the math
    /// text. `None` for a source that is none of these.
    pub(crate) fn operand_expr(&mut self, source: &Source) -> Option<ExprId> {
        let ar = &mut self.p.ar;
        Some(match source {
            Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => ar.arena.push(Expr::Num(*v)),
            Source::Flow(Flow::Math(id) | Flow::Symbol(id)) => *id,
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => {
                let id = ar.arena.push(Expr::Cell(*p));
                ar.sym_text.insert(id, SymText::Leaf(*p));
                id
            }
            _ => return None,
        })
    }

    /// Whether operand `id` of an operator over math may hold a number as
    /// a build runs: a number as written (`3`, `-2`) or a reference's
    /// leaf, not math text that is no number as written (`6/2`, `x`;
    /// ADR 0095).
    pub(crate) fn may_be_number(&self, id: ExprId) -> bool {
        let arena = &self.p.ar.arena;
        // `6/2` is folded to its number, its text kept.
        let as_written = || {
            self.p.ar.sym_text.get(&id).is_none_or(|text| {
                let text = text.spell(self.p.rd.dast);
                text.trim().parse::<f64>().is_ok()
            })
        };
        match arena.get(id) {
            Expr::Cell(_) => true,
            Expr::Num(_) => as_written(),
            Expr::Neg(x) => matches!(arena.get(*x), Expr::Num(_)) && as_written(),
            _ => false,
        }
    }

    /// Whether math `id` is one reference to a number or a math.
    pub(crate) fn is_one_value(&self, id: ExprId) -> bool {
        matches!(self.p.ar.arena.get(id), Expr::Cell(p)
            if matches!(self.ref_kind(*p), Some(ValueKind::Number | ValueKind::Math)))
    }

    /// Whether math `id` reads a reference.
    pub(crate) fn reads_a_cell(&self, id: ExprId) -> bool {
        let mut leaves = Vec::new();
        self.p.ar.arena.cell_leaves(id, &mut leaves);
        !leaves.is_empty()
    }

    /// Whether math `id` is an expression around a reference that names
    /// nothing (a type mix's, #4315), a blank it shows in its place.
    pub(crate) fn around_nothing(&self, id: ExprId) -> bool {
        let arena = &self.p.ar.arena;
        if matches!(arena.get(id), Expr::Cell(_)) {
            return false;
        }
        let mut leaves = Vec::new();
        arena.cell_leaves(id, &mut leaves);
        leaves
            .iter()
            .any(|p| self.p.ar.refs[p.index()].names_nothing())
    }

    /// What math `id` is as written, for `valueOnBlank` (VALUES-2.5): a
    /// number (never blank), else whether it is one reference to a math
    /// value, whose cell may be the blank as a NaN.
    pub(crate) fn math_shape(&self, id: ExprId) -> (bool, bool) {
        let arena = &self.p.ar.arena;
        match arena.get(id) {
            Expr::Num(_) => (true, false),
            Expr::Neg(x) if matches!(arena.get(*x), Expr::Num(_)) => (true, false),
            Expr::Cell(p) => (false, self.ref_kind(*p) == Some(ValueKind::Math)),
            _ => (false, false),
        }
    }

    /// An operator over math `args` that only the symbolic engine computes
    /// (`Expr::Operator`): its text is `spell` of the operands' texts, each
    /// in parentheses, as the engine reads them (a number as written, a
    /// reference as its leaf).
    pub(crate) fn operator_expr(
        &mut self,
        args: &[ExprId],
        spell: impl FnOnce(&[String]) -> String,
    ) -> ExprId {
        let dast = self.p.rd.dast;
        let ar = &mut self.p.ar;
        let texts: Vec<String> = args
            .iter()
            .map(|id| {
                let text = match (ar.sym_text.get(id), ar.arena.get(*id)) {
                    (Some(sym), _) => sym.spell(dast),
                    (None, Expr::Num(v)) => crate::sym::engine::number_text(*v),
                    (None, other) => unreachable!("an operand with no text: {other:?}"),
                };
                format!("({text})")
            })
            .collect();
        let text = spell(&texts);
        let id = ar.arena.push(Expr::Operator(args.to_vec()));
        ar.sym_text.insert(id, SymText::Spelled(text));
        id
    }

    /// Math text `text` read by the engine as `opts` say (an
    /// `<evaluate>`'s input written with its `splitSymbols`,
    /// `functionSymbols` and `parseScientificNotation`, #2866): an
    /// operator over nothing, spelled as the text.
    pub(crate) fn text_math_as(&mut self, text: &str, opts: crate::sym::ParseOpts) -> ExprId {
        let ar = &mut self.p.ar;
        let id = ar.arena.push(Expr::Operator(Vec::new()));
        ar.sym_text
            .insert(id, SymText::SpelledAs(text.to_string(), Box::new(opts)));
        id
    }

    /// `text`, an operand that is half an expression (`/2`, a lone `/`), as
    /// the math it is with a blank for what is missing, and a warning at it
    /// (LISTS-1.6, #5724); None for any other text.
    pub(crate) fn half_expression(&mut self, text: &str) -> Option<ExprId> {
        if !self.warn_of_half_expression(text) {
            return None;
        }
        let ar = &mut self.p.ar;
        // As a blank is, no number.
        let id = ar.arena.push(Expr::Written(Vec::new()));
        ar.sym_text
            .insert(id, SymText::Spelled(text.trim().to_string()));
        Some(id)
    }

    /// Whether `text`, an entry or an operand among maths, is half an
    /// expression, with a warning at it if so (LISTS-1.6, #4704).
    pub(crate) fn warn_of_half_expression(&mut self, text: &str) -> bool {
        use crate::compile::ir::expr::{MISSING_OPERAND, Token, dangling_operator, tokenize};
        // Most entries are plain numbers.
        if !text.contains(['+', '-', '*', '/', '^', '<', '>', '=', '!']) {
            return false;
        }
        let mut toks = Vec::new();
        // A leading `^` starts a superscript in a math (`^14C`), and is half
        // a power alone.
        if tokenize(text, &mut toks).is_err()
            || !dangling_operator(&toks) && !matches!(toks[..], [Token::Op('^'), Token::Num(_)])
        {
            return false;
        }
        // At the text itself where a tag splits it off, else at the tag.
        let d = self.p.rd.dast;
        let node = self.node();
        let text = text.trim();
        let at = (node != NodeId::NONE)
            .then(|| d.children(node).iter().copied())
            .into_iter()
            .flatten()
            .find(|&n| d.kind(n) == NodeKind::Text && d.str(n).trim() == text)
            .unwrap_or(node);
        if at != NodeId::NONE {
            self.p.ar.warn_with(
                at,
                MISSING_OPERAND,
                &crate::compile::ir::expr::missing_operand(text),
                [("text", text.to_string())].into(),
            );
        }
        true
    }

    /// Expression `id`, an operator's spelled over its operands, read as
    /// `opts` say: the `splitSymbols`, `functionSymbols` and
    /// `parseScientificNotation` of an operator whose text operands all
    /// read so (a `<sum>`'s).
    pub(crate) fn read_as(&mut self, id: ExprId, opts: crate::sym::ParseOpts) {
        let ar = &mut self.p.ar;
        if let Some(SymText::Spelled(text)) = ar.sym_text.get(&id) {
            let text = text.clone();
            ar.sym_text
                .insert(id, SymText::SpelledAs(text, Box::new(opts)));
        }
    }

    /// Expression `id`, an operator over `operand` spelled as the operand
    /// itself (`(text)`), read as the operand's text is read: its
    /// `format`, `splitSymbols` and the like carried, where the operand
    /// has them. A no-op for an operand read as text by default.
    pub(crate) fn read_as_operand(&mut self, id: ExprId, operand: ExprId) {
        let ar = &mut self.p.ar;
        let Some(opts) = ar
            .sym_text
            .get(&operand)
            .and_then(|t| t.opts())
            .map(|o| o.into_owned())
        else {
            return;
        };
        if let Some(SymText::Spelled(text)) = ar.sym_text.get(&id) {
            let text = text.clone();
            ar.sym_text
                .insert(id, SymText::SpelledAs(text, Box::new(opts)));
        }
    }

    // The element's wiring.

    /// The element's `<math>` text as it was parsed, or the
    /// error parsing it met. An extend that writes no text of its own reads
    /// the nearest text along the chain of referents it stands on, whose
    /// references were planned where that referent sits (REFERENCES-1.5, REFERENCES-1.8):
    /// math text is no attribute, so it is not in the merged record.
    pub(crate) fn parsed_math(&self) -> Result<ParsedMath> {
        if let Some(math) = &self.inherited_math {
            return Ok(math.clone());
        }
        if let Some(placing) = &self.p.placing
            && placing.original == (self.t, self.e)
            && let Some(math) = &placing.math
        {
            return Ok(math.clone());
        }
        match self.p.parsed.math(self.t, self.e) {
            Some(parsed) => parsed.clone(),
            None => Err(Error::Internal("a <math> that was never parsed".into())),
        }
    }

    /// The element's children whose type plays `role`, in order: the
    /// pieces of a piecewise function (ADR 0049), whose ports it reads.
    pub(crate) fn children_playing(&self, role: crate::components::Role) -> Vec<Inner> {
        self.p
            .rd
            .elem_children(self.t, self.e)
            .into_iter()
            // A boxed child plays nothing: its error is its own; nor does a
            // choice made with `extend` or `copyWithState`, boxed as its
            // own error (ANSWERS-2.2).
            .filter(|&x| !self.p.tables[self.t.index()].is_box(x))
            .filter(|&x| {
                let row = self.p.rd.owned_row(self.t, self.e, x);
                !(row.component_type.plays(crate::components::Role::Choice)
                    && row.node != NodeId::NONE
                    && crate::compile::ir::record::made_by_reference(self.p.rd.dast, row.node))
            })
            .filter(|&x| {
                self.p
                    .rd
                    .owned_row(self.t, self.e, x)
                    .component_type
                    .plays(role)
            })
            .map(Inner)
            .collect()
    }

    /// The functions among the element's children, those a `<group>` there
    /// holds among them, in order: the pieces of a piecewise function (ADR
    /// 0049). Those the cases of a conditional, the options of a select and
    /// a repeat of a count the DoenetML tells hold are each in its place,
    /// the missing value where it is not there (PLACEMENT-1.1, #5210), and
    /// of one of a count a value gives, so many of its first iterations.
    pub(crate) fn functions_held(&mut self) -> Result<Vec<HeldFunction>> {
        let mut out = Vec::new();
        self.functions_in(self.e, &mut out)?;
        Ok(out)
    }

    /// The ends of the domain piece `piece` writes, or the function it
    /// extends does, and whether each is in it, where one of them has a
    /// letter and none reads a value (#5272).
    pub(crate) fn letters_of_domain(
        &mut self,
        piece: &HeldFunction,
    ) -> Option<([ExprId; 2], [bool; 2])> {
        let d = self.p.rd.dast;
        let (mut t, mut e) = piece.at;
        let mut seen = Vec::new();
        let written = loop {
            // One that extends itself is an error of its own.
            if seen.contains(&(t, e)) {
                return None;
            }
            seen.push((t, e));
            let node = self.p.rd.own_row(t, e).node;
            if node == NodeId::NONE {
                return None;
            }
            if let Some(a) = d.attr_peek(node, "domain") {
                break d.attr_children(a);
            }
            // Its pieces are planned after it, so by what is written.
            let from = (d.attrs(node))
                .find(|&a| crate::dast::is_extend_attr(d.attr_name(a)))
                .map(|a| d.attr_children(a))?;
            let &[n] = from else { return None };
            if d.kind(n) != NodeKind::Macro {
                return None;
            }
            let scope = self.p.rd.own_row(t, e).name_scope;
            let p = self.p.rd.plan_ref(&mut self.p.ar, t, scope, n).ok()?;
            (t, e) = self.p.rd.read_target(&self.p.ar, t, p)?;
        };
        let text = self.literal_text(written)?;
        let text = text.trim();
        let closed = [text.starts_with('['), text.ends_with(']')];
        let inner = text
            .strip_prefix(['(', '['])
            .and_then(|s| s.strip_suffix([')', ']']))?;
        let (lo, hi) = inner.split_once(',')?;
        if hi.contains(',') {
            return None;
        }
        // An infinite end as the domain itself reads one (`-inf`). Any other
        // with a word may be a number still (`pi`), as its value tells.
        let ends = [lo, hi].map(|x| (x.trim(), crate::compile::read::infinite_end_written(x)));
        let letters = |(x, infinite): (&str, Option<f64>)| {
            infinite.is_none() && x.contains(char::is_alphabetic)
        };
        if !ends.into_iter().any(letters) {
            return None;
        }
        let ends = ends.map(|(x, infinite)| {
            let x = match infinite {
                Some(end) if end < 0.0 => "-infinity",
                Some(_) => "infinity",
                None => x,
            };
            self.text_math_as(x, crate::sym::ParseOpts::default())
        });
        Some((ends, closed))
    }

    /// A child of a `<piecewiseFunction>` that is no function, written at
    /// `node`, is left out, with one warning at it (DIAGNOSTICS-2.1, #5211).
    fn no_piece(&mut self, node: NodeId, child: String) {
        const CODE: &str = "doenet-w0107";
        if node == NodeId::NONE
            || self
                .p
                .ar
                .warnings
                .iter()
                .any(|d| d.code == CODE && d.node == Some(node))
        {
            return;
        }
        let tag = self.component_type().tag();
        self.p.ar.warn_with(
            node,
            CODE,
            &format!("`{child}` is no function, so it is no piece of the `<{tag}>`"),
            Vec::from([
                ("componentType", tag.to_string()),
                ("children", format!("`{child}`")),
                ("rowOfTabular", "false".to_string()),
            ]),
        );
    }

    /// Prop `name` of the function `piece`; None if its type has none.
    pub(crate) fn held_prop(
        &mut self,
        piece: &HeldFunction,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let Some(at) = piece.ty.prop_index(name) else {
            return Ok(None);
        };
        Ok(Some(match piece.placed {
            None => Inner(piece.at.1).port(Port::table(at)),
            Some(p) => Source::reference(self.with_prop(p, name)?),
        }))
    }

    /// [`Self::functions_held`] of what composite child `x` holds, adding
    /// each to `out`. False where some of it can't be placed.
    fn functions_placed(&mut self, x: ElemId, out: &mut Vec<HeldFunction>) -> bool {
        use crate::components::Role;
        let p = self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(x)],
            None,
            RefDisplay::Spelled("(a child)".into()),
        ));
        let mut placing = super::lists::Placing {
            live: self.live_cap_from(LIVE_PIECES),
            ..Default::default()
        };
        if !self
            .p
            .place_within(self.t, p, (self.t, x), &[], &mut placing)
        {
            return false;
        }
        let mut told = false;
        let mut counts = placing.counts;
        for one in placing.placed {
            let row = self.p.rd.own_row(one.at.0, one.at.1);
            let (ty, node) = (row.component_type, row.node);
            if node == NodeId::NONE && !ty.is_function() && ty.structure_kind().is_none() {
                // What a tag makes of itself (an iterate of a
                // `<functionIterates>`) is told at the tag, once.
                let maker = self.p.rd.own_row(self.t, x);
                let (tag, node) = (maker.component_type.tag(), maker.node);
                if node != NodeId::NONE
                    && !std::mem::replace(&mut told, true)
                    && self.component_type().plays(Role::PiecewiseFunction)
                {
                    self.no_piece(node, format!("<{tag}>"));
                }
                continue;
            }
            if ty.is_function() {
                out.push(HeldFunction {
                    ty,
                    at: one.at,
                    placed: Some(one.piece),
                    cases: one.cases,
                    picked: one.picked,
                    counts: std::mem::take(&mut counts),
                });
            } else if ty.structure_kind().is_some() {
                return false;
            } else if self.component_type().plays(Role::PiecewiseFunction)
                && ty.tag() != "label"
                && !self.p.rd.is_not_content(node)
            {
                self.no_piece(node, format!("<{}>", ty.tag()));
            }
        }
        true
    }

    fn functions_in(&mut self, at: ElemId, out: &mut Vec<HeldFunction>) -> Result<()> {
        use crate::components::Role;
        let tag = self.component_type().tag();
        let refused = |what: &str| {
            Err(Error::Unsupported(format!(
                "`{what}` among a <{tag}>'s pieces: only functions written there, in a group, a select, a conditional or a repeat, or by a name of their own are"
            )))
        };
        let scope = self.p.rd.child_scope(self.t, at);
        let children = match at == self.e {
            true => self.elem().children.clone(),
            false => (self.p.rd.owned_row(self.t, self.e, at).children).clone(),
        };
        for child in children {
            match child {
                Child::Text(_) => {}
                Child::Elem(x) if self.p.tables[self.t.index()].is_box(x) => {}
                Child::Elem(x) => {
                    let row = self.p.rd.owned_row(self.t, self.e, x);
                    let ty = row.component_type;
                    let plain = matches!(row.body, Body::Plain);
                    if !plain {
                        if !self.functions_placed(x, out) {
                            return refused(ty.tag());
                        }
                    } else if ty.plays(Role::Group) {
                        self.functions_in(x, out)?;
                    } else if ty.is_function() {
                        out.push(HeldFunction {
                            ty,
                            at: (self.t, x),
                            placed: None,
                            cases: Vec::new(),
                            picked: false,
                            counts: Vec::new(),
                        });
                    } else if self.component_type().plays(Role::PiecewiseFunction)
                        && ty.tag() != "label"
                        && !self.p.rd.is_not_content(row.node)
                    {
                        self.no_piece(row.node, format!("<{}>", ty.tag()));
                    }
                }
                // One that names nothing is reported where it stands; one
                // that names a value is no piece.
                Child::Macro(id) => {
                    let node = self.p.rd.ref_children(self.t)[id.index()].node;
                    let Ok(p) = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, node) else {
                        continue;
                    };
                    if self.p.ar.refs[p.index()].names_nothing() {
                        continue;
                    }
                    let target = self.p.rd.read_target(&self.p.ar, self.t, p);
                    if !target.is_some_and(|(rt, r)| {
                        let row = self.p.rd.referent_row(rt, r);
                        self.p.ar.refs[p.index()].prop.is_some()
                            || matches!(row.body, Body::Plain)
                                && !row.component_type.plays(Role::Group)
                                && !row.component_type.is_function()
                    }) {
                        return refused(&self.p.ar.ref_display(self.p.rd.dast, p));
                    }
                    if self.component_type().plays(Role::PiecewiseFunction) {
                        self.no_piece(node, format!("${}", self.p.rd.dast.macro_written(node)));
                    }
                }
            }
        }
        Ok(())
    }

    /// The element's element children in document order, each child whose
    /// type `through` accepts looked through to its own (an `<anyOrder>`'s
    /// blocks inside a `<parsons>`): every child reached, with what it sits
    /// in. A dependency in the tree (ADR 0050).
    pub(crate) fn children_through(&self, through: impl Fn(ComponentType) -> bool) -> Vec<Reached> {
        let mut out = Vec::new();
        let mut wrappers = 0;
        self.reach(self.e, None, 0, &through, &mut wrappers, &mut out);
        out
    }

    fn reach(
        &self,
        at: ElemId,
        within: Option<usize>,
        depth: usize,
        through: &impl Fn(ComponentType) -> bool,
        wrappers: &mut usize,
        out: &mut Vec<Reached>,
    ) {
        for x in self.p.rd.elem_children(self.t, at) {
            let ty = self.p.rd.owned_row(self.t, self.e, x).component_type;
            out.push(Reached {
                inner: Inner(x),
                ty,
                record: self.p.parsed.record_ref(self.t, x).cloned(),
                within,
                depth,
            });
            if through(ty) {
                *wrappers += 1;
                let w = *wrappers;
                self.reach(x, Some(w), depth + 1, through, wrappers, out);
            }
        }
    }

    /// A division shown as a list (`asList`) draws only its items: what
    /// else is written beside them, looked through a group, a page or a
    /// cascade, is a warning at it, and loose text one at the division
    /// (section.as-list, DIAGNOSTICS-2.1, #5558). Its items are divisions,
    /// asides and proofs (each numbered), references to them, its title,
    /// introduction and conclusion; a repeat, a select or a conditional
    /// is passed over.
    pub(crate) fn warn_beside_list_items(&mut self) -> Result<()> {
        let node = self.node();
        if node == NodeId::NONE {
            return Ok(());
        }
        let d = self.p.rd.dast;
        let item = |ty: ComponentType| ty.def().numbered.is_some() || ty.passes_list_items();
        let mut marks = Vec::new();
        let mut loose = false;
        let mut stack: Vec<NodeId> = d.children(node).iter().rev().copied().collect();
        while let Some(c) = stack.pop() {
            match d.kind(c) {
                NodeKind::Text if !d.str(c).trim().is_empty() => loose = true,
                NodeKind::Macro => marks.push(c),
                NodeKind::Element => {
                    let tag = d.str(c);
                    if matches!(
                        tag,
                        "setup"
                            | "title"
                            | "introduction"
                            | "conclusion"
                            | "description"
                            | "aside"
                            | "proof"
                            | "cascadeMessage"
                    ) {
                        continue;
                    }
                    match ComponentType::from_tag(tag) {
                        // A wrapper normalizing makes (`_dynamicChildren`)
                        // is looked through too.
                        _ if tag.starts_with('_') => {
                            stack.extend(d.children(c).iter().rev().copied());
                        }
                        Some(_) if matches!(tag, "group" | "page" | "cascade") => {
                            stack.extend(d.children(c).iter().rev().copied());
                        }
                        Some(ty) if item(ty) => {}
                        // What draws nothing where it is written: a style
                        // definition, a variant control, an action a
                        // trigger runs and no button shows.
                        Some(ty)
                            if matches!(ty.def().renders, crate::components::Renders::Never)
                                || ["triggerWhen", "triggerWith", "triggerWhenObjectsClicked"]
                                    .iter()
                                    .any(|a| d.attr_peek(c, a).is_some()) => {}
                        Some(ty) if ty.structure_kind().is_some() => {}
                        _ => marks.push(c),
                    }
                }
                _ => {}
            }
        }
        let tag = d.str(node).to_string();
        let scope = self.p.rd.child_scope(self.t, self.e);
        for m in marks {
            if d.kind(m) == NodeKind::Macro {
                let p = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, m)?;
                if self.reference_type(p)?.is_some_and(item) {
                    continue;
                }
            }
            self.warn_at_attribute_of(
                m,
                None,
                "cells-not-a-list-item",
                &format!("A <{tag}> draws only the items of its list, so this isn't drawn. Put it in an item, or in an <introduction> or a <conclusion>."),
                &[("componentType", tag.clone())],
            );
        }
        if loose {
            self.warn_at_attribute_of(
                node,
                None,
                "cells-not-a-list-item",
                &format!("A <{tag}> draws only the items of its list, so the text written beside them isn't drawn."),
                &[("componentType", tag.clone())],
            );
        }
        Ok(())
    }

    /// What is written in the element, in document order: its element
    /// children, the references among them, planned, and any text that is
    /// not blank.
    pub(crate) fn content_written(&mut self) -> Result<Vec<Written>> {
        let scope = self.p.rd.child_scope(self.t, self.e);
        let mut elems = self.children_through(|_| false).into_iter();
        let mut out = Vec::new();
        for child in self.elem().children.clone() {
            match child {
                Child::Elem(_) => out.extend(elems.next().map(Written::Elem)),
                Child::Macro(id) => {
                    let node = self.p.rd.ref_children(self.t)[id.index()].node;
                    let p = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, node)?;
                    out.push(Written::Ref(p));
                }
                Child::Text(s) if self.p.rd.dast.strings.get(s).trim().is_empty() => {}
                Child::Text(_) => out.push(Written::Text),
            }
        }
        Ok(out)
    }

    /// Whether the element has a child other than blank text: a `<block>`
    /// with none shows nothing.
    pub(crate) fn has_content(&self) -> bool {
        let d = self.p.rd.dast;
        self.elem().children.iter().any(|c| match c {
            Child::Text(s) => !d.strings.get(*s).trim().is_empty(),
            _ => true,
        })
    }

    /// How many items repeat `p`, whose iterations hold a conditional with
    /// no else, shows (VALUES-1.7): those of its list of values, which has
    /// none for what is not shown. None for anything else.
    pub(crate) fn items_shown(&mut self, p: RefId, wiring: &mut ElemWiring) -> Option<Port> {
        let plan = &self.p.ar.refs[p.index()];
        if plan.prop.is_some() {
            return None;
        }
        let (rt, x) = self.p.rd.read_target(&self.p.ar, self.t, p)?;
        if !self.p.rd.iterations_may_show_none(rt, x) {
            return None;
        }
        let ty = self.p.rd.own_row(rt, x).component_type;
        let mut plan = plan.clone();
        plan.prop = Some(RefProp::of(ty, ty.value_sel()?));
        let values = Source::reference(self.p.ar.push_ref(plan));
        let values = wiring.hidden(values);
        let count = OpSpec::Sym(SymKind::ListCount);
        Some(wiring.hidden(Source::computed(count, vec![values])))
    }

    /// The count of the items of a list of components (LISTS-2.5): what
    /// is written in it, one each, and as many as each repeat, collect or
    /// select there makes.
    pub(crate) fn items_counted(&mut self, wiring: &mut ElemWiring) -> Source {
        let mut n = 0;
        let mut made = None;
        for item in self.p.rd.list_items(self.t, self.e) {
            let cases = match &item {
                &Child::Elem(k) => self.case_items_counted(k, wiring).or_else(|| {
                    let named = RefDisplay::Spelled("(a child)".into());
                    let repeat = RefPlan::made(0, vec![Step::Elem(k)], None, named);
                    let repeat = self.p.ar.push_ref(repeat);
                    self.items_shown(repeat, wiring)
                }),
                _ => None,
            };
            if let Some(count) = cases {
                made = Some(match made {
                    None => count,
                    Some(sum) => wiring.hidden(Source::computed(OpSpec::Add, vec![sum, count])),
                });
                continue;
            }
            let counts = match &item {
                Child::Elem(k) => match self.p.rd.own_row(self.t, *k).body {
                    Body::Repeat { .. } | Body::Collect { .. } => Some(*k),
                    Body::Choice(cid) if !self.p.rd.choice(cid).reactive => Some(*k),
                    // A shuffle of points, say, is its entries.
                    Body::Plain
                        if self
                            .p
                            .rd
                            .own_row(self.t, *k)
                            .component_type
                            .reads_literals_as_math() =>
                    {
                        Some(*k)
                    }
                    _ => None,
                },
                _ => None,
            };
            // A split counts its pieces by another name.
            let Some(p) = counts.and_then(|k| {
                self.child_prop(k, "numItems")
                    .or_else(|| self.child_prop(k, "numComponents"))
            }) else {
                n += 1;
                continue;
            };
            let count = wiring.hidden(Source::reference(p));
            made = Some(match made {
                None => count,
                Some(sum) => wiring.hidden(Source::computed(OpSpec::Add, vec![sum, count])),
            });
        }
        match made {
            None => Source::constant(f64::from(n)),
            Some(sum) => Source::computed_k(OpSpec::Add, sum, f64::from(n)),
        }
    }

    /// How many items conditional `k` among the element's children gives a
    /// list of components: those of the list the case shown holds, or the
    /// one blank while none is (LISTS-1.8, #3840). None for a conditional
    /// whose cases aren't each one list of components.
    fn case_items_counted(&mut self, k: ElemId, wiring: &mut ElemWiring) -> Option<Port> {
        let row = self.p.rd.own_row(self.t, k);
        let Body::Choice(cid) = row.body else {
            return None;
        };
        let ty = row.component_type;
        let def = self.p.rd.choice(cid);
        if !def.reactive {
            return None;
        }
        let lists: Vec<(TemplateId, ElemId)> = def
            .branches
            .iter()
            .map(|&b| Some((b, self.p.rd.list_of_components_in(b)?)))
            .collect::<Option<_>>()?;
        let choice = PropSel::At(PropAt::Position(ty.choice_prop()?));
        let choice = self.p.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            Some(crate::compile::ir::RefProp::of(ty, choice)),
            RefDisplay::Spelled("(a child)".into()),
        ));
        let mut options = vec![wiring.hidden(Source::constant(1.0))];
        for (i, &(b, x)) in lists.iter().enumerate() {
            let ty = self.p.rd.own_row(b, x).component_type;
            let count = ty.resolve_prop("numItems")?;
            let p = self.p.ar.push_ref(RefPlan::made(
                0,
                vec![
                    Step::Elem(k),
                    Step::Item(Collection::Picks, IndexPlan::constant(i as i64 + 1)),
                    Step::InOption(b),
                    Step::Elem(x),
                ],
                Some(crate::compile::ir::RefProp::of(ty, count)),
                RefDisplay::Spelled("(a child)".into()),
            ));
            options.push(wiring.hidden(Source::reference(p)));
        }
        let choice = wiring.hidden(Source::reference(choice));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, choice, 1.0));
        let count = crate::components::values::typed_sequence::choose(wiring, pick, &options);
        Some(wiring.hidden(count))
    }

    /// How many components the element's children are, its element and
    /// `$ref` children (a paginator's pages): None when one of them is
    /// structure (a group, a repeat, a choice), whose count is not the
    /// compile's.
    pub(crate) fn child_count(&self) -> Option<usize> {
        self.child_count_of(self.e)
    }

    /// How many panels a `<sideBySide>` has (sideBySide.panels): its
    /// children that are drawn and its texts that aren't blank, a group's or
    /// a module's as its own, and a repeat's as many times as the DoenetML
    /// says it repeats (#5553). None where one of them holds a number the
    /// compile doesn't know.
    pub(crate) fn panel_count(&self) -> Option<usize> {
        self.p.rd.panels_of(self.t, self.e)
    }

    /// The panels a `<sideBySide>` may have where the cases shown and the
    /// repeats in it decide how many it has (#5554, #5540): how many at
    /// most, and how [`Self::panels_now`] counts them. None where a case or
    /// an iteration holds a number the compile doesn't know.
    pub(crate) fn live_panels(&self) -> Option<LivePanels> {
        /// The iterations read of a repeat where the load finds no more.
        const LEAST: usize = 8;
        let (always, held) = self.p.rd.live_panels_of(self.t, self.e)?;
        let mut live = LivePanels {
            most: always,
            always,
            counted: Vec::with_capacity(held.len()),
        };
        for (k, each) in held {
            let mut caps = None;
            live.most += match self.p.rd.own_row(self.t, k).body {
                Body::Repeat { .. } => {
                    let left = MOST_PANELS.saturating_sub(live.most) / each[0].max(1);
                    let left = left.max(1);
                    let read = self.live_cap_up_to(LEAST.min(left), left);
                    caps = Some((read, left));
                    read * each[0]
                }
                _ => each.iter().copied().max().unwrap_or(0),
            };
            live.counted.push(((k, each), caps));
        }
        (live.most <= MOST_PANELS).then_some(live)
    }

    /// How many of its `live` panels a `<sideBySide>` has now.
    pub(crate) fn panels_now(&mut self, live: LivePanels, wiring: &mut ElemWiring) -> Port {
        let mut now = wiring.hidden(Source::constant(live.always as f64));
        for ((k, each), caps) in live.counted {
            let named = RefDisplay::Spelled("(a child)".into());
            let whole = RefPlan::made(0, vec![Step::Elem(k)], None, named);
            let held = if let Some((read, most)) = caps {
                let whole = self.p.ar.push_ref(whole);
                let count = self.items_count(whole);
                let count = count.map_or_else(Source::absent, Source::reference);
                let count = wiring.hidden(count);
                wiring.caps(count, read, most);
                Source::computed_k(OpSpec::Mul, count, each[0] as f64)
            } else {
                let held = (each.iter())
                    .map(|&n| wiring.hidden(Source::constant(n as f64)))
                    .collect();
                let none = wiring.hidden(Source::constant(0.0));
                self.one_of_the_case(&whole, (self.t, k), held, none, wiring)
            };
            let held = wiring.hidden(held);
            now = wiring.hidden(Source::computed(OpSpec::Add, vec![now, held]));
        }
        now
    }

    /// The most panels a `held_by` among the element's children holds, an
    /// `<sbsGroup>`'s per row ([`Self::panel_count`]); none when one of the
    /// children, or of such a one's, is one it can't count or a reference.
    pub(crate) fn most_held_by(&self, held_by: ComponentType) -> Option<usize> {
        let mut most = 0;
        for c in self.p.rd.list_items(self.t, self.e) {
            match c {
                Child::Text(_) => {}
                Child::Elem(k) => {
                    let ty = self.p.rd.owned_row(self.t, self.e, k).component_type;
                    if ty == held_by {
                        most = most.max(self.p.rd.panels_of(self.t, k)?);
                    } else if ty.structure_kind().is_some() || ty.def().machinery.is_some() {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        Some(most)
    }

    /// [`Self::child_count`] of the element `e` beside it in its template.
    fn child_count_of(&self, e: ElemId) -> Option<usize> {
        let mut n = 0;
        for c in self.p.rd.list_items(self.t, e) {
            match c {
                Child::Text(_) => {}
                Child::Elem(k) => {
                    let ty = self.p.rd.owned_row(self.t, e, k).component_type;
                    if ty.structure_kind().is_some() || ty.def().machinery.is_some() {
                        return None;
                    }
                    // A panel or a page is drawn: a child that never
                    // renders (a `<setup>`) is none (#5540, #5555).
                    if ty.def().renders != crate::components::Renders::Never {
                        n += 1;
                    }
                }
                _ => n += 1,
            }
        }
        Some(n)
    }

    /// The first `n` ports of each box of the fraction input `p` names,
    /// in order, which an extend's boxes are; None where the element is no
    /// `extend` of it but bound to it by its author.
    pub(crate) fn boxes_extended(&mut self, p: RefId, n: usize) -> Option<Vec<Vec<Source>>> {
        let row = self.elem();
        let node = match row.node {
            NodeId::NONE => row.source(),
            node => node,
        };
        if node == NodeId::NONE || !self.p.rd.dast.extends_fraction_input(node) {
            return None;
        }
        self.p.boxes_named(self.t, p, n)
    }

    // The inputs the element owns (ADR 0045).

    /// The `k`-th input the element owns, as its type declares them
    /// (`inner { .. }`): among the element's children of its type, the one
    /// in its place, the normalizer's or one outlining made.
    pub(crate) fn inner(&self, k: usize) -> Result<Inner> {
        let missing = || Error::Internal("an owned input outlining did not make".into());
        let decls = self.elem().component_type.inner();
        let decl = decls.get(k).ok_or_else(missing)?;
        let nth = decls[..k].iter().filter(|i| i.ty == decl.ty).count();
        self.p
            .rd
            .elem_children(self.t, self.e)
            .into_iter()
            .filter(|&x| self.p.rd.owned_row(self.t, self.e, x).component_type == decl.ty)
            .nth(nth)
            .map(Inner)
            .ok_or_else(missing)
    }

    /// Plans owned input `inner` with `wiring`: the one plan a planner
    /// writes besides its element's, since nothing else plans it; and its
    /// flags (`fixed`, `fixLocation`, `disabled`), as every element's.
    pub(crate) fn plan_inner(&mut self, inner: Inner, wiring: ElemWiring) -> Result<()> {
        let (props, list) = wiring.finish();
        let plan = &mut self.p.tables[self.t.index()].plans[inner.0.index()];
        plan.props = props;
        plan.list = list;
        let hold = self.p.plan_hold(self.t, inner.0)?;
        self.p.tables[self.t.index()].plans[inner.0.index()].hold = hold;
        // A repeat-like inner element (a spreadsheet's grid, ADR 0134):
        // its items, which its own wiring does not plan.
        if matches!(self.p.rd.own_row(self.t, inner.0).body, Body::Repeat { .. }) {
            self.p.plan_iteration_names(self.t, inner.0);
        }
        Ok(())
    }

    /// The DoenetML of the element's children, as the current core's
    /// `doenetML` dependency gives it (a `<codeEditor>`'s, ADR 0118): as
    /// written, invalid markup and comments included, trimmed as a
    /// `<displayDoenetML>`'s is; or, where the source isn't at hand,
    /// written back: blank lines at either end left out, the indentation every
    /// line shares removed, ending in a newline; "" when there are none.
    pub(crate) fn children_source(&self) -> String {
        let dast = self.p.rd.dast;
        let node = self.elem().node;
        if node == NodeId::NONE {
            return String::new();
        }
        if dast.content_source(node).is_some() {
            let mut text = self.p.rd.children_doenetml(node);
            if !text.is_empty() {
                text.push('\n');
            }
            return text;
        }
        let text = dast.source(dast.children(node));
        let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
        let Some(first) = lines.iter().position(|l| !l.is_empty()) else {
            return String::new();
        };
        let last = lines.iter().rposition(|l| !l.is_empty()).unwrap_or(first);
        let lines = &lines[first..=last];
        // The first line may start where its tag did: the others decide.
        let indent = lines[1..]
            .iter()
            .filter(|l| !l.is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        let mut out: Vec<&str> = lines
            .iter()
            .map(|l| l.get(indent..).unwrap_or_else(|| l.trim_start()))
            .collect();
        out[0] = lines[0].trim_start();
        out.join("\n") + "\n"
    }

    /// The math the element's one child holds, as the current core reads
    /// a `<choice>`'s `math`: its one reference to a component, or its one
    /// element child, whose value is a math or a number, read as math.
    /// None for any other children (text, several, an `<m>`), which hold
    /// no math there.
    pub(crate) fn only_child_math(&mut self) -> Result<Option<Source>> {
        let (t, e) = (self.t, self.e);
        let d = self.p.rd.dast;
        let mut one = None;
        for ch in self.elem().children.clone() {
            match ch {
                Child::Text(s) if d.strings.get(s).trim().is_empty() => {}
                _ if one.is_some() => return Ok(None),
                ch => one = Some(ch),
            }
        }
        let holds_math = |ty: ComponentType| {
            ty.def()
                .default_prop
                .and_then(|name| ty.prop_type(name))
                .and_then(|pt| pt.value_kind())
                .is_some_and(|k| matches!(k, ValueKind::Math | ValueKind::Number))
        };
        let p = match one {
            Some(Child::Macro(id)) => {
                let scope = self.p.rd.child_scope(t, e);
                let node = self.p.rd.ref_children(t)[id.index()].node;
                let p = self.p.rd.plan_ref(&mut self.p.ar, t, scope, node)?;
                let plan = &self.p.ar.refs[p.index()];
                // A property or an entry that is one math (`$P.x`, `$l[1]`)
                // too, a selection of one, and a point, its coordinates.
                let whole = plan.prop.is_none() && plan.entries.is_empty();
                let one = whole && self.reference_type(p)?.is_some_and(holds_math)
                    || matches!(self.ref_kind(p), Some(ValueKind::Math | ValueKind::Number))
                        && self.list_as_one_value(p).is_none();
                if !one && self.ref_kind(p) != Some(ValueKind::Point) {
                    return Ok(None);
                }
                p
            }
            Some(Child::Elem(k)) => {
                let ty = self.p.rd.owned_row(t, e, k).component_type;
                // Math notation is its math, its LaTeX read as math, a
                // blank where that doesn't parse (an `<me>`, #3723).
                let prop = match (holds_math(ty), ty.is_notation()) {
                    (true, _) => None,
                    (false, true) => match RefProp::named(ty, "math") {
                        Some(prop) => Some(prop),
                        None => return Ok(None),
                    },
                    (false, false) => return Ok(None),
                };
                self.p.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(k)],
                    prop,
                    RefDisplay::Spelled("(a child)".into()),
                ))
            }
            _ => return Ok(None),
        };
        let leaf = self.p.ar.arena.push(Expr::Cell(p));
        let id = self.p.ar.arena.push(Expr::Written(vec![leaf]));
        let name = crate::sym::engine::leaf_name(p.get(), false);
        self.p
            .ar
            .sym_text
            .insert(id, SymText::Spelled(format!("({name})")));
        Ok(Some(Source::sym_expr(id, crate::program::Post::None)))
    }

    /// A leaf of math reading port `port` of child `inner`: its reference
    /// and its expression.
    fn inner_leaf(&mut self, (inner, port): (Inner, Port)) -> (RefId, ExprId) {
        let ty = self.p.rd.owned_row(self.t, self.e, inner.0).component_type;
        let plan = RefPlan::made(
            0,
            vec![Step::Elem(inner.0)],
            Some(RefProp::of(
                ty,
                crate::components::PropSel::At(crate::components::PropAt::Position(port.index())),
            )),
            RefDisplay::Spelled(format!("(owned <{}>)", ty.tag()).into()),
        );
        let r = self.p.ar.push_ref(plan);
        (r, self.p.ar.arena.push(Expr::Cell(r)))
    }

    /// The expression child `inner`'s port `port` holds as a math cell,
    /// never lowered: a number it holds is a math cell of that number (an
    /// `<odeSystem>`'s right-hand sides, ADR 0118).
    pub(crate) fn inner_expr(&mut self, inner: Inner, port: Port) -> Source {
        let (r, leaf) = self.inner_leaf((inner, port));
        let id = self.p.ar.arena.push(Expr::Written(vec![leaf]));
        let name = crate::sym::engine::leaf_name(r.get(), false);
        self.p
            .ar
            .sym_text
            .insert(id, SymText::Spelled(format!("({name})")));
        Source::sym_expr(id, crate::program::Post::None)
    }

    /// A leaf of math text reading the element's own port `port`, which a
    /// change to the expression writes through (a matrix's filled entry,
    /// #5363).
    pub(crate) fn own_port_leaf(&mut self, port: Port) -> ExprId {
        let ty = self.elem().component_type;
        let plan = RefPlan::made(
            0,
            vec![Step::Elem(self.e)],
            Some(RefProp::of(
                ty,
                crate::components::PropSel::At(crate::components::PropAt::Position(port.index())),
            )),
            RefDisplay::Spelled(format!("(own <{}>)", ty.tag()).into()),
        );
        let r = self.p.ar.push_ref(plan);
        let id = self.p.ar.arena.push(Expr::Cell(r));
        self.p.ar.sym_text.insert(id, SymText::Leaf(r));
        id
    }

    /// A math cell of the expression `spell` writes over the element's own
    /// ports `ports`, each a leaf of it written as the engine reads one
    /// (`cellN<plan>`), then `post`: a parabola's equation over its
    /// coefficients. Always symbolic: the engine reads the text.
    pub(crate) fn own_ports_expr(
        &mut self,
        ports: &[Port],
        spell: impl FnOnce(&[String]) -> String,
        post: crate::program::Post,
    ) -> Source {
        let ty = self.elem().component_type;
        let mut names = Vec::with_capacity(ports.len());
        let mut leaves = Vec::with_capacity(ports.len());
        for port in ports {
            let plan = RefPlan::made(
                0,
                vec![Step::Elem(self.e)],
                Some(RefProp::of(
                    ty,
                    crate::components::PropSel::At(crate::components::PropAt::Position(
                        port.index(),
                    )),
                )),
                RefDisplay::Spelled(format!("(own <{}>)", ty.tag()).into()),
            );
            let r = self.p.ar.push_ref(plan);
            names.push(format!(
                "({})",
                crate::sym::engine::leaf_name(r.get(), false)
            ));
            leaves.push(self.p.ar.arena.push(Expr::Cell(r)));
        }
        let id = self.p.ar.arena.push(Expr::Written(leaves));
        self.p
            .ar
            .sym_text
            .insert(id, SymText::Spelled(spell(&names)));
        Source::sym_expr(id, post)
    }

    // Machinery several components build on.
}

/// A child element whose ports its parent's planner reads: an input it
/// owns (ADR 0045), as [`PlanCtx::inner`] finds it, or a piece of a
/// piecewise function (ADR 0049, [`PlanCtx::children_playing`]).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Inner(ElemId);

/// One thing written in an element ([`PlanCtx::content_written`]).
pub(crate) enum Written {
    Elem(Reached),
    Ref(RefId),
    /// Text that is not blank.
    Text,
}

/// A function a piecewise function holds ([`PlanCtx::functions_held`]).
#[derive(Debug, Clone)]
pub(crate) struct HeldFunction {
    /// Its type.
    pub(crate) ty: ComponentType,
    /// Where it is written.
    at: (TemplateId, ElemId),
    /// For one in a composite, the reference that reads it.
    placed: Option<RefId>,
    /// The conditionals it is in: the prop that says which case each
    /// shows, and the one that holds it.
    pub(crate) cases: Vec<(RefId, usize)>,
    /// Whether it is in a select's option, all it gives then missing where
    /// that isn't picked, or in an iteration that may be past the length of
    /// its repeat.
    pub(crate) picked: bool,
    /// The lengths, which values give, of the repeats it and the pieces
    /// after it come from, told once.
    pub(crate) counts: Vec<RefId>,
}

/// The panels of a `<sideBySide>` that values count
/// ([`PlanCtx::live_panels`]).
pub(crate) struct LivePanels {
    /// How many it has at most.
    pub(crate) most: usize,
    /// How many it always has.
    always: usize,
    /// Each conditional and repeat in it, with the panels of each case or of
    /// an iteration, and of a repeat the iterations read and the most it
    /// could be compiled to read.
    counted: Vec<(crate::compile::read::PanelsIn, Option<(usize, usize)>)>,
}

/// The most panels a `<sideBySide>` laid out as the document runs has: the
/// outputs of its layout, two a panel and three, are counted in a byte.
pub(crate) const MOST_PANELS: usize = 126;

/// How many iterations a piecewise function reads of a repeat whose length a
/// value gives, where the load finds no more.
pub(crate) const LIVE_PIECES: usize = 8;

/// A child [`PlanCtx::children_through`] reaches: the child, its type, its
/// record as parsed (none for one that failed to parse), the place (from
/// 1, in document order) of the innermost child looked through that it
/// sits in, and how many it sits in.
#[derive(Debug, Clone)]
pub(crate) struct Reached {
    /// The child, whose ports the planner reads.
    pub(crate) inner: Inner,
    /// Its type.
    pub(crate) ty: ComponentType,
    /// Its record, as its type parsed it.
    pub(crate) record: Option<record::Record>,
    /// The innermost child looked through that holds it, by place.
    pub(crate) within: Option<usize>,
    /// How many children looked through hold it.
    pub(crate) depth: usize,
}

impl Inner {
    /// Its element.
    pub(crate) fn elem(self) -> ElemId {
        self.0
    }

    /// Its port `port`, read by the owner.
    pub(crate) fn port(self, port: Port) -> Source {
        Source::alias(Arg::Elem(self.0, port))
    }
}

/// What a section reads of the tree around it (ADR 0058): an ancestor's
/// prop, and its `<title>` child's text.
impl PlanCtx<'_, '_> {
    /// The element's feedbacks (a `<choice>`'s, #2993): the texts the
    /// codes `codes` of its `feedbackCodes` name in the
    /// `<feedbackDefinition>`s around it (`feedback.codes`), in the order
    /// written, one that names none giving none, with a warning; then its
    /// `feedbackText`, `text`, or the port `live` that holds it: how many
    /// they are and a hidden port of `wiring` that joins them by `sep`.
    /// None where there are none, and while the host's `showFeedback` flag
    /// is false.
    pub(crate) fn feedback_texts(
        &mut self,
        codes: Option<&str>,
        text: Option<&str>,
        live: Option<Port>,
        sep: crate::program::texts::Sep,
        wiring: &mut ElemWiring,
    ) -> Option<(usize, Port)> {
        if !self.p.host.show_feedback {
            return None;
        }
        let node = self.node();
        let mut texts = match codes {
            Some(codes) => self.p.feedback_code_texts(self.t, self.e, node, codes),
            None => Vec::new(),
        };
        texts.extend(text.map(str::to_string));
        let n = texts.len() + usize::from(live.is_some());
        (n > 0).then(|| (n, self.p.feedbacks_joined(&texts, live, sep, wiring)))
    }

    /// Prop `name` of the nearest ancestor of the element whose type
    /// `which` accepts, as a reference up the tree read where the element
    /// sits (ADR 0050: a dependency in the tree), through the repeats and
    /// choices around its template. None when no ancestor is one; `Some(None)`
    /// when the nearest one's type has no prop so named.
    pub(crate) fn ancestor_prop(
        &mut self,
        which: impl Fn(ComponentType) -> bool,
        name: &str,
    ) -> Option<Option<Source>> {
        self.p.ancestor_prop(self.t, self.e, which, name)
    }

    /// Entry `k` (from 1) of list prop `name` of the nearest ancestor of
    /// the element whose type `which` accepts: a `<controlVectors>`'s
    /// direction, its curve's at its point (#5266). None where there is
    /// none, or it has no such prop.
    pub(crate) fn ancestor_entry(
        &mut self,
        which: impl Fn(ComponentType) -> bool,
        name: &str,
        k: i64,
    ) -> Option<Source> {
        let Some(Some(Source::Flow(Flow::Alias(Arg::Ref(p, _))))) =
            self.p.ancestor_prop(self.t, self.e, which, name)
        else {
            return None;
        };
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.entries.push(EntryIndex {
            index: IndexPlan::constant(k),
            width: 1,
        });
        Some(Source::reference(self.p.ar.push_ref(plan)))
    }

    /// Entry `k` (from 1) of list prop `name` of the answer the element is
    /// the one input of, written in it (a choice answer's
    /// `submittedIndices`): the missing value past its live length. None
    /// where the element is no answer's one input, whose list the answer
    /// does not plan.
    pub(crate) fn answer_list_entry(&mut self, name: &str, k: i64) -> Option<Source> {
        let (at, ae, row) = self.p.rd.enclosing_row(self.t, self.e)?;
        let answer =
            |ty: ComponentType| ty.def().machinery == Some(crate::components::Machinery::Answer);
        if at != self.t || !answer(row.component_type) {
            return None;
        }
        let inputs: Vec<ElemId> = self
            .p
            .rd
            .elem_children(at, ae)
            .into_iter()
            .filter(|&k| {
                self.p
                    .rd
                    .owned_row(at, ae, k)
                    .component_type
                    .response()
                    .is_some()
            })
            .collect();
        if inputs != [self.e] {
            return None;
        }
        let Some(Some(Source::Flow(Flow::Alias(Arg::Ref(p, _))))) =
            self.p.ancestor_prop(self.t, self.e, answer, name)
        else {
            return None;
        };
        let mut plan = self.p.ar.refs[p.index()].clone();
        plan.entries.push(EntryIndex {
            index: IndexPlan::constant(k),
            width: 1,
        });
        Some(Source::reference(self.p.ar.push_ref(plan)))
    }

    /// Prop `name` of the nearest ancestor of the element that may hold a
    /// section-wide check work (its type has `suppressAnswerSubmitButtons`,
    /// ADR 0097), as [`Self::ancestor_prop`] reads it. None when no
    /// ancestor may.
    pub(crate) fn check_work_ancestor(&mut self, name: &str) -> Option<Source> {
        self.p.check_work_ancestor(self.t, self.e, name)
    }

    /// Whether the element shows correctness and colors its answers'
    /// inputs, from its own `showCorrectness` and `colorCorrectness` as
    /// given ([`Planning::correctness`]).
    pub(crate) fn correctness(
        &mut self,
        own: (Option<Source>, Option<Source>),
        ports: (Port, Port),
    ) -> Correctness {
        self.p.correctness(self.t, self.e, own, false, ports)
    }

    /// What the element's check-work button says
    /// ([`Planning::submit_label`]).
    pub(crate) fn submit_label(&mut self, wiring: &mut ElemWiring) -> Source {
        self.p.submit_label(self.t, self.e, false, Some(wiring))
    }

    /// Flag attribute `name` as it applies to the element: as written on
    /// it, else on the nearest element around it that writes it, as
    /// `showCorrectness` is inherited; None when none does, or the
    /// nearest writes it with a reference.
    pub(crate) fn inherited_flag(&self, name: &str) -> Option<bool> {
        let rd = &self.p.rd;
        let giver = rd.nearest_attr(self.t, self.e, name, true)?;
        rd.attr_text(giver.attr)?;
        Some(rd.attr_flag(giver.case.unwrap_or(giver.row.node), name))
    }

    /// The host's word for catalog message `id` in the document's language
    /// (`HostSettings::words`, #2945); None for the core's English.
    pub(crate) fn host_word(&self, id: &str) -> Option<String> {
        (self.p.words_at(self.t, self.e).get(id)).map(str::to_string)
    }

    /// The language of the document this is, or is in: the host's tag for
    /// it, else as written, else English.
    pub(crate) fn language(&self) -> String {
        self.host_word("locale")
            .or_else(|| (self.p.document_lang(self.t, self.e)).map(|(_, lang)| lang))
            .unwrap_or_else(|| "en".to_string())
    }

    /// The host's cap on submissions (`HostSettings::max_num_attempts`).
    pub(crate) fn host_attempts_cap(&self) -> Option<f64> {
        self.p.host.max_num_attempts
    }

    /// Whether the document may write a `maxNumAttempts`: some reference
    /// names the prop (#3678). Only then is an unwritten one stored.
    pub(crate) fn attempts_may_be_written(&self) -> bool {
        self.p.rd.dast.mentions_part("maxNumAttempts")
    }

    /// The element and those written before it in its parent, in order, as
    /// written, where all are of its type (a curve's `<controlVectors>`,
    /// each for the point after the one before it, #5266); None beside
    /// anything else, or where its parent is not in its template. A
    /// dependency in the tree (ADR 0050).
    pub(crate) fn written_up_to_it(&self) -> Option<Vec<NodeId>> {
        let d = self.p.rd.dast;
        let (at, _, parent) = self.p.rd.enclosing_row(self.t, self.e)?;
        let written = |row: &Elem| match row.node {
            NodeId::NONE => row.source(),
            node => node,
        };
        let (holder, own) = (written(parent), written(self.elem()));
        if at != self.t || holder == NodeId::NONE {
            return None;
        }
        // Beside it in its parent, or in an element that is none of its
        // template (`<bezierControls>`).
        let beside = std::iter::once(holder)
            .chain(d.children(holder).iter().copied())
            .map(|n| d.children(n))
            .find(|kids| kids.contains(&own))?;
        let mut out = Vec::new();
        for &n in beside {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => continue,
                NodeKind::Element
                    if ComponentType::from_tag(d.str(n)) == Some(self.component_type()) => {}
                _ => return None,
            }
            out.push(n);
            if n == own {
                return Some(out);
            }
        }
        None
    }

    /// The element's place, from 1, among its parent's children whose
    /// type plays `role` (a `<choice>` among its input's, ADR 0077); None
    /// when its parent is not in its template. A dependency in the tree
    /// (ADR 0050).
    pub(crate) fn place_among(&self, role: crate::components::Role) -> Option<usize> {
        let (at, ae, _) = self.p.rd.enclosing_row(self.t, self.e)?;
        if at != self.t {
            return None;
        }
        self.p
            .rd
            .elem_children(at, ae)
            .into_iter()
            .filter(|&x| self.p.rd.owned_row(at, ae, x).component_type.plays(role))
            .position(|x| x == self.e)
            .map(|k| k + 1)
    }

    /// The element being planned, as its template's element: what an
    /// inner element it plans reads of it (`Arg::Elem`, ADR 0134).
    pub(crate) fn own_elem(&self) -> ElemId {
        self.e
    }

    /// The record of the element's parent, as parsed, when its parent is
    /// in its template: a `<choice>` reads whether its input selects
    /// several (ADR 0077, amended). A dependency in the tree (ADR 0050).
    pub(crate) fn parent_record(&self) -> Option<&record::Record> {
        let (at, ae, _) = self.p.rd.enclosing_row(self.t, self.e)?;
        if at != self.t {
            return None;
        }
        self.p.parsed.record_ref(at, ae)
    }

    /// The record of the choice input this `<choice>` is in, with what it
    /// takes from the one it is a copy or an extend of (#4426).
    pub(crate) fn choice_input_record(&self) -> Option<record::Record> {
        let (at, ae, _) = self.p.rd.enclosing_row(self.t, self.e)?;
        if at != self.t {
            return None;
        }
        self.p.choice_input_record(at, ae)
    }

    /// The type of the element's nearest ancestor that is no structure (a
    /// group, a case, a repeat): the parent the current core expands it
    /// into (an `<mrow>`'s display). None at the root. A dependency in the
    /// tree (ADR 0050).
    pub(crate) fn enclosing_type(&self) -> Option<ComponentType> {
        self.p.enclosing_type(self.t, self.e)
    }

    /// Attribute `name` as written on the element's nearest ancestor that
    /// is no structure (its parent as the current core expands it, as
    /// [`Self::enclosing_type`], or a structure `which` accepts), when
    /// that ancestor's type `which`
    /// accepts and it writes the attribute: `Some(Some(text))` for a
    /// literal, `Some(None)` for anything else. Presentation as written
    /// (ADR 0089); a dependency in the tree (ADR 0050).
    pub(crate) fn enclosing_attr(
        &self,
        which: impl Fn(ComponentType) -> bool,
        name: &str,
    ) -> Option<Option<String>> {
        let (mut t, mut e) = (self.t, self.e);
        while let Some((at, ae, row)) = self.p.rd.enclosing_row(t, e) {
            let ty = row.component_type;
            // One `which` names, structure or not (an `<sbsGroup>`).
            if which(ty) || ty.structure_kind().is_none() {
                if !which(ty) || row.node == NodeId::NONE {
                    return None;
                }
                let a = self.p.rd.dast.attr_peek(row.node, name)?;
                return Some(self.p.rd.attr_text(a));
            }
            (t, e) = (at, ae);
        }
        None
    }

    /// Attribute `name` of the element's nearest ancestor that is no
    /// structure, as written there or on what that ancestor is a copy of,
    /// nearest first: `Some(Some(text))` for a literal, `Some(None)` for
    /// anything else (a pretzel problem's mode, in a copy of the pretzel
    /// too, #5501). A dependency in the tree (ADR 0050).
    pub(crate) fn enclosing_copied_attr(&self, name: &str) -> Option<Option<String>> {
        self.p.copied_attr_above(self.t, self.e, name)
    }

    /// The element's child of type `ty` it uses (a section's `<title>`):
    /// of several, the one not superseded (REFERENCES-1.7), whose ports
    /// its planner reads.
    pub(crate) fn kept_child(&self, ty: ComponentType) -> Option<Inner> {
        self.kept_child_elem(ty).map(Inner)
    }

    /// Whether the element's child `p` names (a [`ListPiece::Element`]) is
    /// hidden as written: its `hide` written as a literal, false where it
    /// writes none or `p` names no child written; None where it is written
    /// otherwise (a reference), which only the run decides.
    pub(crate) fn child_hidden_as_written(&self, p: RefId) -> Option<bool> {
        match self.p.rd.plan_elem_target(&self.p.ar, self.t, p) {
            // Perhaps a child of what it extends.
            Some(x) => self.node_hidden_as_written(self.p.rd.referent_row(self.t, x).node),
            None => Some(false),
        }
    }

    /// [`Self::child_hidden_as_written`] of its child of type `ty` it uses
    /// ([`Self::kept_child`]); none without one.
    pub(crate) fn kept_child_hidden_as_written(&self, ty: ComponentType) -> Option<Option<bool>> {
        let x = self.kept_child_elem(ty)?;
        Some(self.node_hidden_as_written(self.p.rd.owned_row(self.t, self.e, x).node))
    }

    fn node_hidden_as_written(&self, node: NodeId) -> Option<bool> {
        if node == NodeId::NONE {
            return Some(false);
        }
        match self.p.rd.dast.attr(node, "hide") {
            None => Some(false),
            Some(a) => {
                let text = self.p.rd.attr_text(a)?;
                let text = text.trim();
                Some(text.is_empty() || text.eq_ignore_ascii_case("true"))
            }
        }
    }

    /// Whether it supersedes a child of type `ty` (REFERENCES-1.7): writes
    /// more than one of a child it uses only one of.
    pub(crate) fn supersedes(&self, ty: ComponentType) -> bool {
        self.p
            .rd
            .elem_children(self.t, self.e)
            .into_iter()
            .any(|x| {
                self.p.rd.superseded(self.t, x)
                    && self.p.rd.owned_row(self.t, self.e, x).component_type == ty
            })
    }

    /// Whether `p`, a plan naming one of its element children (a
    /// [`ListPiece::Element`]), names one it supersedes (REFERENCES-1.7).
    pub(crate) fn superseded_ref(&self, p: RefId) -> bool {
        self.p
            .rd
            .plan_elem_target(&self.p.ar, self.t, p)
            .is_some_and(|x| self.p.rd.superseded(self.t, x))
    }

    fn kept_child_elem(&self, ty: ComponentType) -> Option<ElemId> {
        if crate::components::DESCRIBED_THROUGH.contains(&ty) {
            return self.p.rd.described_by(self.t, self.e, ty);
        }
        self.p
            .rd
            .elem_children(self.t, self.e)
            .into_iter()
            .find(|&x| {
                !self.p.rd.superseded(self.t, x)
                    && self.p.rd.owned_row(self.t, self.e, x).component_type == ty
            })
    }

    /// The text of the element's child of type `ty` it uses
    /// ([`Self::kept_child`]): `Some(Some(text))` when
    /// it holds literal text alone, `Some(None)` when it holds anything
    /// else, None when the element has no such child. A clone (a child of
    /// a container copy) holds its original's.
    pub(crate) fn kept_child_text(&self, ty: ComponentType) -> Option<Option<String>> {
        let d = self.p.rd.dast;
        let x = self.kept_child_elem(ty)?;
        let mut row = self.p.rd.owned_row(self.t, self.e, x);
        while row.node == NodeId::NONE {
            let original = row.extend.and_then(|p| match &self.p.ar.refs[p.index()] {
                RefPlan { hops: 0, steps, .. } => match steps[..] {
                    [Step::Elem(o)] => Some(o),
                    _ => None,
                },
                _ => None,
            });
            let Some(o) = original else {
                return Some(None);
            };
            row = self.p.rd.referent_row(self.t, o);
        }
        let mut text = String::new();
        for &n in d.children(row.node) {
            match d.kind(n) {
                NodeKind::Text => text.push_str(d.str(n)),
                NodeKind::Other => {}
                _ => return Some(None),
            }
        }
        Some(Some(text))
    }

    // markup-text group
    /// The DoenetML of the element's children as written, trimmed as the
    /// current core shows a `<displayDoenetML>`'s (ADR 0119): its own
    /// children, else, when it writes none, those of the nearest `extend`
    /// referent that does. A clone (a child of a container copy) shows its
    /// original's.
    pub(crate) fn children_doenetml(&self) -> String {
        let d = self.p.rd.dast;
        let mut row = self.elem();
        while row.node == NodeId::NONE {
            let original = row.extend.and_then(|p| match &self.p.ar.refs[p.index()] {
                RefPlan { hops: 0, steps, .. } => match steps[..] {
                    [Step::Elem(o)] => Some(o),
                    _ => None,
                },
                _ => None,
            });
            let Some(o) = original else {
                return String::new();
            };
            row = self.p.rd.referent_row(self.t, o);
        }
        let written = std::iter::once(row.node)
            .chain(self.referents.iter().map(|b| b.node))
            .find(|&n| !d.children(n).is_empty());
        self.p.rd.children_doenetml(written.unwrap_or(row.node))
    }
}

/// Planning, the tree around an element: an ancestor's prop, read up the
/// tree where the element sits.
impl Planning<'_> {
    /// Prop `name` of the nearest ancestor of element `e` of template `t`
    /// whose type `which` accepts ([`PlanCtx::ancestor_prop`]).
    pub(super) fn ancestor_prop(
        &mut self,
        t: TemplateId,
        e: ElemId,
        which: impl Fn(ComponentType) -> bool,
        name: &str,
    ) -> Option<Option<Source>> {
        let (mut t, mut e, mut hops) = (t, e, 0u32);
        loop {
            let (at, ae, row) = self.rd.enclosing_row(t, e)?;
            hops += u32::from(at != t);
            (t, e) = (at, ae);
            let ty = row.component_type;
            if !which(ty) {
                continue;
            }
            // A private prop, which no reference names, by its position:
            // the core's own reading of what a container passes down.
            let prop = RefProp::named(ty, name).or_else(|| {
                ty.prop_index(name)
                    .filter(|&i| ty.prop_defs()[i].private)
                    .map(|i| {
                        RefProp::of(
                            ty,
                            crate::components::PropSel::At(crate::components::PropAt::Position(i)),
                        )
                    })
            });
            let Some(prop) = prop else {
                return Some(None);
            };
            let plan = RefPlan {
                then: None,
                hops,
                steps: vec![Step::Elem(ae)],
                prop: Some(prop),
                entries: Vec::new(),
                display: RefDisplay::Spelled(
                    format!("(the {name} of the enclosing <{}>)", ty.tag()).into(),
                ),
                node: NodeId::NONE,
            };
            return Some(Some(Source::reference(self.ar.push_ref(plan))));
        }
    }

    /// Prop `name` of the nearest ancestor of element `e` of template `t`
    /// that may hold a section-wide check work
    /// ([`PlanCtx::check_work_ancestor`]).
    pub(super) fn check_work_ancestor(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &str,
    ) -> Option<Source> {
        let checks =
            |ty: ComponentType| RefProp::named(ty, "suppressAnswerSubmitButtons").is_some();
        let ((t, e), placed) = self.sits(t, e);
        let source = self.ancestor_prop(t, e, checks, name).flatten()?;
        if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = &source {
            self.keep_placed(*p, placed);
        }
        Some(source)
    }

    /// Whether element `e` of template `t`, an answer or a container that
    /// may hold check work, shows correctness and colors its answers'
    /// inputs (answer.show-correctness, answer.color-correctness,
    /// INHERITANCE-1.5): `showCorrectness` is its own as written, else
    /// false for a hand-graded answer, else the nearest such container's,
    /// else true; the `colorCorrectness` written is its own, else the
    /// nearest container's, else true, and the one that applies is that
    /// while correctness is shown, false where it isn't. `ports` are its
    /// `showCorrectness` and its private written `colorCorrectness`.
    pub(super) fn correctness(
        &mut self,
        t: TemplateId,
        e: ElemId,
        own: (Option<Source>, Option<Source>),
        hand_graded: bool,
        ports: (Port, Port),
    ) -> Correctness {
        let (own_show, own_color) = own;
        // One a conditional gives is read as not written while that shows
        // nothing (#5716).
        let [own_show, own_color] = [
            (own_show, "showCorrectness"),
            (own_color, "colorCorrectnessWritten"),
        ]
        .map(|(own, name)| {
            let around = match (&own, name) {
                (Some(Source::Flow(Flow::Alias(Arg::Ref(..)))), "showCorrectness")
                    if hand_graded =>
                {
                    Some(Source::constant(0.0))
                }
                (Some(Source::Flow(Flow::Alias(Arg::Ref(..)))), _) => {
                    self.check_work_ancestor(t, e, name)
                }
                _ => None,
            };
            let default = match around {
                Some(Source::Flow(Flow::Alias(arg))) => arg,
                Some(Source::Leaf(Leaf::Const(v))) => Arg::Const(v),
                _ => Arg::Const(1.0),
            };
            own.map(|s| self.rd.or_default(&mut self.ar, t, s, default))
        });
        // Writing neither, it takes its container's settings as they are.
        let inherits = own_show.is_none() && own_color.is_none() && !hand_graded;
        let show = match own_show {
            // The host hides correctness everywhere (answer.show-correctness).
            _ if !self.host.show_correctness => Source::constant(0.0),
            Some(s) => s,
            None if hand_graded => Source::constant(0.0),
            None => self
                .check_work_ancestor(t, e, "showCorrectness")
                .unwrap_or(Source::constant(1.0)),
        };
        let color_written = own_color.unwrap_or_else(|| {
            self.check_work_ancestor(t, e, "colorCorrectnessWritten")
                .unwrap_or(Source::constant(1.0))
        });
        // Of two constants, the constant it is.
        let constant = |s: &Source| match s {
            Source::Leaf(Leaf::Const(v)) => Some(*v),
            _ => None,
        };
        let around = if inherits {
            self.check_work_ancestor(t, e, "colorCorrectness")
        } else {
            None
        };
        let color = match (around, constant(&show), constant(&color_written)) {
            (Some(around), _, _) => around,
            (None, Some(a), Some(b)) => Source::constant(a.min(b)),
            _ => Source::computed(OpSpec::Min, vec![ports.0, ports.1]),
        };
        Correctness {
            show,
            color_written,
            color,
        }
    }
}

/// Planning, a check-work button's label.
impl Planning<'_> {
    /// What the button of element `e` of template `t`, an answer or a
    /// container with check work, says (answer.submit-label): its
    /// `submitLabel` as written, else its `submitLabelNoCorrectness`, read
    /// as `submitLabel` with a warning at it (`doenet-w0108`), else `Check
    /// Work` where correctness is shown and `Submit Response` where it
    /// isn't, as the literal `showCorrectness` nearest it (or a hand-graded
    /// answer's) says.
    ///
    /// One written with references, text beside them or not, is the text
    /// they make, followed: joined in hidden ports of `wiring`, where the
    /// caller has one.
    pub(super) fn submit_label(
        &mut self,
        t: TemplateId,
        e: ElemId,
        hand_graded: bool,
        mut wiring: Option<&mut ElemWiring>,
    ) -> Source {
        let d = self.rd.dast;
        let node = (["submitLabel", "submitLabelNoCorrectness", "showCorrectness"].iter())
            .find_map(|name| self.own_setting_node(t, e, name))
            .unwrap_or(self.rd.own_row(t, e).node);
        // Written with a reference to a text, that text, followed.
        if let Some(m) = (node != NodeId::NONE)
            .then(|| d.attr(node, "submitLabel"))
            .flatten()
            .filter(|&a| self.rd.attr_text(a).is_none())
            .map(|a| self.rd.single_macro(a))
        {
            let scope = self.rd.own_row(t, e).name_scope;
            let named = m.and_then(|m| self.rd.plan_ref(&mut self.ar, t, scope, m).ok());
            if let Some(p) = named
                && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text)
            {
                return Source::reference(p);
            }
            let nodes = d.attr(node, "submitLabel").map(|a| d.attr_children(a));
            if let (Some(wiring), Some(nodes)) = (wiring.as_deref_mut(), nodes)
                && let Ok(port) = self.plan_text_of(t, e, scope, wiring, nodes, true)
            {
                return Source::own(port);
            }
            self.ar.error_at(
                node,
                &Error::AttributeWrittenAsReference {
                    attr: "submitLabel".into(),
                },
            );
        }
        let written = |name: &str| {
            (node != NodeId::NONE)
                .then(|| d.attr(node, name))
                .flatten()
                .and_then(|a| self.rd.attr_text(a))
        };
        let text = if let Some(text) = written("submitLabel") {
            text
        } else if let Some(text) = written("submitLabelNoCorrectness") {
            self.ar.warn_at_attr(
                node,
                "submitLabelNoCorrectness",
                "doenet-w0108",
                &format!(
                    "Attribute `submitLabelNoCorrectness` on `<{}>` is deprecated; use `submitLabel` instead.",
                    d.str(node)
                ),
            );
            text
        } else {
            let own = (node != NodeId::NONE)
                .then(|| d.attr_peek(node, "showCorrectness"))
                .flatten();
            // Decided by a reference, its own or that of what is around
            // it: the label follows it, as `showCorrectness` does.
            let decides = match own {
                Some(a) => Some(a),
                None if hand_graded => None,
                None => self
                    .nearest_setting(t, e, "showCorrectness")
                    .and_then(|node| d.attr_peek(node, "showCorrectness")),
            };
            let port = (self.rd.own_row(t, e).component_type)
                .prop_index("showCorrectness")
                .map(Port::table);
            if decides.is_some_and(|a| self.rd.attr_text(a).is_none())
                && self.host.show_correctness
                && let (Some(wiring), Some(port)) = (wiring, port)
            {
                let [hidden, shown] = [
                    ("answer-submit-label-no-correctness", "Submit Response"),
                    ("answer-submit-label", "Check Work"),
                ]
                .map(|(id, english)| {
                    let word = self.words_at(t, e).get(id).unwrap_or(english).to_string();
                    let id = self.ar.intern_literal(d, &word);
                    wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))))
                });
                let one = wiring.hidden(Source::constant(1.0));
                let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, port]));
                return Source::vector(
                    crate::program::VecOp::Choose { n: 2 },
                    vec![pick, hidden, shown],
                );
            }
            let shown = match own {
                Some(_) => self.rd.attr_flag(node, "showCorrectness"),
                None if hand_graded => false,
                None => match self.nearest_setting(t, e, "showCorrectness") {
                    Some(node)
                        if d.attr_peek(node, "showCorrectness")
                            .is_some_and(|a| self.rd.attr_text(a).is_some()) =>
                    {
                        self.rd.attr_flag(node, "showCorrectness")
                    }
                    _ => true,
                },
            };
            // In the document's language where the host gave the word
            // (CORE-REQUESTS 216).
            let (id, english) = if shown {
                ("answer-submit-label", "Check Work")
            } else {
                ("answer-submit-label-no-correctness", "Submit Response")
            };
            (self.words_at(t, e).get(id)).map_or_else(|| english.to_string(), str::to_string)
        };
        Source::Leaf(Leaf::GivenText(Some(self.ar.intern_literal(d, &text))))
    }
}

/// What an answer or a container shows of correctness
/// ([`Planning::correctness`]): its `showCorrectness`, the
/// `colorCorrectness` written (its own or its container's), and the one
/// that applies.
pub(crate) struct Correctness {
    pub(crate) show: Source,
    pub(crate) color_written: Source,
    pub(crate) color: Source,
}

/// The LaTeX of the math in port `math`, written as a math with no
/// display settings writes it.
pub(crate) fn math_latex(math: Port) -> Source {
    let mut args = vec![Arg::Own(math), Arg::Own(math)];
    args.extend(std::iter::repeat_n(Arg::Const(f64::NAN), 6));
    Source::op(
        OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: false,
            rounded: false,
            plain: false,
        }),
        args,
    )
}

/// A run of a choice input's choices written in a `<shuffle>` or a
/// `<sort>` ([`PlanCtx::choice_runs`]).
pub(crate) struct ChoiceRun {
    /// A shuffle, else a sort.
    pub(crate) shuffle: bool,
    /// Where it starts and ends among the choices, from 0.
    pub(crate) start: usize,
    pub(crate) end: usize,
    /// Each choice's literal text.
    pub(crate) texts: Vec<Option<String>>,
}

/// The first input written, at any depth, in a `<{child}>` child of
/// `node`, with its tag.
pub(super) fn input_in(
    d: &crate::dast::Dast,
    node: NodeId,
    child: &str,
) -> Option<(NodeId, String)> {
    fn input_under(d: &crate::dast::Dast, n: NodeId) -> Option<(NodeId, String)> {
        d.children(n).iter().find_map(|&k| {
            if d.kind(k) != crate::dast::NodeKind::Element {
                return None;
            }
            let tag = d.str(k);
            if crate::components::ComponentType::from_tag(tag)
                .is_some_and(crate::components::ComponentType::is_input)
            {
                return Some((k, tag.to_string()));
            }
            input_under(d, k)
        })
    }
    d.children(node)
        .iter()
        .filter(|&&k| d.kind(k) == crate::dast::NodeKind::Element && d.str(k) == child)
        .find_map(|&k| input_under(d, k))
}

/// What an element among a container's children draws in text
/// ([`PlanCtx::elem_unless_hidden`]).
enum Drawn {
    /// Nothing: it is written hidden.
    Nothing,
    /// This text.
    Text(Source),
    /// What only a build knows.
    Unknown,
}

/// How [`PlanCtx::children_joined_as`] reads an element child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Joined {
    /// As its value joins.
    Plain,
    /// As it shows in a label's text.
    Shown,
    /// Its `text`, or its `latex`, where it has one, else as shown.
    Text { latex: bool },
}

/// Whether text `text`, written in a value, makes it a condition: a
/// comparison sign, or `and`, `or` or `not` as a word.
pub(crate) fn reads_as_condition(text: &str) -> bool {
    text.contains(['<', '>', '=', '≠', '≤', '≥'])
        || text
            .split(|ch: char| !ch.is_alphanumeric())
            .any(|w| matches!(w, "and" | "or" | "not"))
}

/// Where rows of a display come from ([`PlanCtx::notation_latex`]).
enum RowPlace {
    /// A row written there.
    Written(ElemId),
    /// A repeat that makes one an iteration.
    Repeated(ElemId),
}

/// The `children` of `ctx`'s element that are part of its text: no footnote,
/// a note on it (footnote.marker), and of a choice, which holds inline
/// content, no block or the like (choiceInput.choice-content).
fn read_in_its_text(ctx: &PlanCtx<'_, '_>, mut children: Vec<Child>) -> Vec<Child> {
    let rd = &ctx.p.rd;
    let choice = ctx.component_type().plays(Role::Choice);
    children.retain(|ch| match *ch {
        Child::Elem(k) => {
            let row = rd.own_row(ctx.t, k);
            !row.component_type.is_a_note()
                && !(choice
                    && row.node != NodeId::NONE
                    && rd.dast.kind(row.node) == NodeKind::Element
                    && crate::components::values::text::no_inline_content(rd.dast, row.node))
        }
        _ => true,
    });
    children
}

/// The prop holding what a text of a value of type `ty` shows: its `text`,
/// or a math input's private `shownText`, its scripts in Unicode where its
/// `text` writes them with `_` and `^` (#3603). None where it is not made:
/// one no reference names (ADR 0127), whose value is read instead.
pub(super) fn shown_text(ty: ComponentType) -> Option<crate::compile::ir::RefProp> {
    use crate::compile::ir::RefProp;
    use crate::components::{PropAt, PropSel};
    let shown = match ty.prop_index("shownText") {
        Some(i) => RefProp::of(ty, PropSel::At(PropAt::Position(i))),
        None => RefProp::named(ty, "text")?,
    };
    match shown.sel {
        PropSel::At(PropAt::Position(i)) if crate::compile::unread_derived(ty.prop_defs()[i]) => {
            None
        }
        _ => Some(shown),
    }
}

/// The props of an input whose values a reader sets, by entering or
/// choosing (DIAGNOSTICS-2.9): what reads one reads what a reader enters.
pub(super) const READER_SET: &[&str] = &[
    "value",
    "immediateValue",
    "values",
    "selectedValue",
    "selectedValues",
    "selectedIndex",
    "selectedIndices",
];

/// The attributes that change what shape a copy is: a copy writing one is
/// no constraint target as its referent is.
const EXTEND_SHAPE_ATTRS: [&str; 6] = [
    "through",
    "flipFunction",
    "splineForm",
    "variable",
    "parMin",
    "parMax",
];

/// Whether `target` is inside a constraint (an `<attractTo>`, a
/// `<constrainTo>`, ...) written within `from`.
fn in_constraint(d: &crate::dast::Dast, from: NodeId, target: NodeId) -> bool {
    fn holds(d: &crate::dast::Dast, n: NodeId, target: NodeId) -> bool {
        n == target || d.children(n).iter().any(|&c| holds(d, c, target))
    }
    if from == NodeId::NONE || target == NodeId::NONE {
        return false;
    }
    let mut at = from;
    'down: loop {
        for &c in d.children(at) {
            if c == target {
                return false;
            }
            if holds(d, c, target) {
                let constraint = d.kind(c) == crate::dast::NodeKind::Element
                    && ComponentType::from_tag(d.str(c))
                        .is_some_and(|ty| ty.named_in_owner() || ty.only_in_owner());
                if constraint {
                    return true;
                }
                at = c;
                continue 'down;
            }
        }
        return false;
    }
}
