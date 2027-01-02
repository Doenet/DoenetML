//! `styleNumber`, the style number every type has (ADR 0126), planned for
//! every element after its planner, in INHERITANCE-1.5's order: what the
//! element writes, a literal or a reference; else what its referent
//! writes, and so on through the referents; else the nearest container's;
//! else the type's default, 1 for a graphical object and for what is
//! inside one (a label takes its object's style), else 0, the page's
//! text. Style 0 draws no graphics: a 0 on a graphical object is passed
//! over, and one around it stops there, so it takes style 1.
//! `Document::style_number` reads the cell.

use super::Planning;
use super::remap::Remap;
use crate::compile::ir::record::ListPiece;
use crate::compile::read::StyleFallback;
use crate::compile::*;
use crate::components::Collection;

/// How deep a chain of referents is followed: deeper than a document
/// plausibly nests them, its default is taken.
const MAX_REFERENTS: u32 = 32;

/// What the walk finds: a constant, or a reference that a 0 may pass
/// over to what lies beyond it.
enum Found {
    Const(f64),
    /// The type's default: nothing writes one.
    Default(f64),
    /// A value only the running document knows, and, on what draws in a
    /// style's colors, what a 0 in it gives way to.
    Live(Source, Option<Box<Found>>),
}

/// `source`, read from a template, as read `hops` templates down from it.
fn lift(ar: &mut Arenas, source: &mut Source, hops: u32) -> Result<()> {
    match source {
        _ if hops == 0 => Ok(()),
        Source::Leaf(Leaf::Const(_)) => Ok(()),
        Source::Flow(Flow::Alias(Arg::Ref(p, _))) => {
            let mut plan = ar.refs[p.index()].clone();
            plan.hops += hops;
            *p = ar.push_ref(plan);
            Ok(())
        }
        _ => Err(Error::Unsupported(
            "a styleNumber given by an expression on a component in another template than what it styles"
                .into(),
        )),
    }
}

/// The number port `source` of an element whose ports are `props` holds
/// for good: a number as written, rounded, or a 0 in one given way to
/// another (`ZeroTo`). None for any other.
fn fixed_style(props: &[Source], source: &Source, depth: u8) -> Option<f64> {
    let arg = |a: &Arg| match a {
        Arg::Const(v) => Some(*v),
        Arg::Own(port) if depth < 8 => fixed_style(props, props.get(port.index())?, depth + 1),
        _ => None,
    };
    match source {
        Source::Leaf(Leaf::Const(v) | Leaf::Given(v, _)) => Some(v.round()),
        Source::Flow(Flow::Op(op, args)) => match (&**op, &args[..]) {
            (OpSpec::Round, [a]) => arg(a).map(f64::round),
            (OpSpec::ZeroTo, [a, b]) => match arg(a)? {
                0.0 => arg(b),
                v => Some(v),
            },
            _ => None,
        },
        _ => None,
    }
}

impl<'a> Planning<'a> {
    /// Plan element `e`'s `styleNumber` (ADR 0126), unless its planner
    /// did (a `<series>`'s, which it declares).
    pub(super) fn plan_style_number(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let component_type = self.rd.own_row(t, e).component_type;
        let Some(pi) = component_type.style_prop() else {
            return Ok(());
        };
        let plan = &self.tables[t.index()].plans[e.index()];
        let Some(planned) = plan.props.get(pi) else {
            return Ok(());
        };
        // An extend of an entry of a list, planned as the entry's: that is
        // the entry's where it sits, so where the source says what the
        // entry is, the walk's (INHERITANCE-2.4, #5782, #5783).
        let of_entry = matches!(planned, Source::Flow(Flow::Alias(Arg::Ref(..))))
            && plan.extend.is_some_and(|p| self.names_an_entry(p));
        if !is_absent(planned) && !(of_entry && self.style_chain(t, e).is_some()) {
            return Ok(());
        }
        let plan = &self.tables[t.index()].plans[e.index()];
        let before = plan.props.len();
        let source = if !component_type.style_is_trailing() {
            // A type that declares its own is read through it.
            let own = component_type
                .prop_index("styleNumber")
                .expect("a type with a style number of its own");
            Source::own(Port::table(own))
        } else if let Some(v) = self.whole_copy_writes(t, e) {
            // An extend made whole from its referent takes every port of
            // the referent's but those of its own (`own_settings`): a
            // literal it writes is its own, computed, not one a change
            // sets, which such a copy holds none of.
            Source::Flow(Flow::op(OpSpec::Round, vec![Arg::Const(v)]))
        } else if !self.style_written && self.style_named.is_empty() {
            // Nothing writes one: the default, from the types alone.
            Source::constant(self.style_default(t, e))
        } else if let Some(p) = self.gathered_as_another(t, e) {
            Source::reference(p)
        } else {
            let walked = self.style_walk(t, e, false)?;
            let from_around = !matches!(walked, Found::Default(_)) && self.takes_style_around(t, e);
            let found = match walked {
                Found::Default(v) => self.style_unwritten(t, e, v),
                found => found,
            };
            let source = self.found_source(t, e, component_type, found);
            if from_around {
                // A change to the style number it takes from its container
                // is its own from then on (INHERITANCE-1.5, ACTIONS-1.2,
                // #4819), as a flag's is: a value that holds none until
                // then.
                let own = self.hidden_given_flag(t, e, "styleNumber", Source::given(f64::NAN));
                let around = self.style_arg(t, e, component_type, source);
                Source::Flow(Flow::op(OpSpec::NanTo, vec![own, around]))
            } else {
                source
            }
        };
        // What a reference to it reads, to tell a 0 it gives from the style
        // around it (`Document::given_style_number`, #5172).
        let row = self.rd.own_row(t, e);
        let node = row.node;
        if !row.cloned
            && node != NodeId::NONE
            && component_type.draws_in_style_colors()
            && let Source::Flow(Flow::Op(op, args)) = &source
            && let (OpSpec::ZeroTo, [Arg::Own(port), _]) = (&**op, &args[..])
            && let Some(attr) = self.rd.dast.attr(node, "styleNumber")
            && self.rd.attr_text(attr).is_none()
        {
            let port = *port;
            let ports = self.planned.style_overrides.entry(node).or_default();
            ports.retain(|&(at, _)| at != crate::style::STYLE_NUMBER);
            ports.push((crate::style::STYLE_NUMBER, port));
        }
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.props[pi] = source;
        // What spares the style number (a `fixLocation`, INHERITANCE-1.2)
        // spares the ports it is made of.
        let made = before as u16..plan.props.len() as u16;
        for by in &mut plan.hold.0 {
            if by.spares.contains(&(pi as u16)) {
                by.spares.extend(made.clone());
            }
        }
        Ok(())
    }

    /// The style number of what a collect gathers that element `e`, made as
    /// another type and writing none, names by its index, where only the run
    /// says which that is (a math among the numbers, VALUES-1.8).
    fn gathered_as_another(&mut self, t: TemplateId, e: ElemId) -> Option<RefId> {
        let row = self.rd.own_row(t, e);
        let (p, d) = (row.extend?, self.rd.dast);
        if row.node == NodeId::NONE || d.attr_peek(row.node, "styleNumber").is_some() {
            return None;
        }
        let whole = self.component_extended(t, p);
        let gathered = matches!(
            self.ar.refs[whole.index()].steps.last(),
            Some(Step::Item(Collection::Gathered, _))
        );
        if whole == p || !gathered || self.style_chain(t, e).is_some() {
            return None;
        }
        let named = self
            .rd
            .prop_named(&self.ar, t, whole, "styleNumber")
            .ok()??;
        self.ar.ref_mut(whole).prop = Some(named);
        Some(whole)
    }

    /// Whether element `e`, which a reference names the style number of,
    /// takes it from what it sits in: it writes none, and refers to
    /// nothing that could (a copy takes its source's, INHERITANCE-1.7).
    fn takes_style_around(&self, t: TemplateId, e: ElemId) -> bool {
        let row = self.rd.own_row(t, e);
        let node = row.attr_node(self.rd.dast, "styleNumber");
        self.style_is_named(t, e)
            && (node == NodeId::NONE || self.rd.dast.attr(node, "styleNumber").is_none())
            && row.extend.is_none()
            && self.tables[t.index()].plans[e.index()].extend.is_none()
            && self.rd.content_extend(t, e).is_none()
            && !row.cloned
            && !row.component_type.gathers_components()
    }

    /// The literal style number an extend made whole from its referent
    /// (`ListLen::AsReferent`) writes, rounded; none where it writes none,
    /// a reference, or a 0 on what draws in a style's colors.
    fn whole_copy_writes(&self, t: TemplateId, e: ElemId) -> Option<f64> {
        if self.tables[t.index()].plans[e.index()].list != ListLen::AsReferent {
            return None;
        }
        // One a module's attribute gives whole writes what the module does.
        let (wt, w) = match self.rd.module_attr(&self.ar, t, e) {
            Some(_) => self.clones.origin(t, e).map_or((t, e), |(of, _)| of),
            None => (t, e),
        };
        let row = self.rd.own_row(wt, w);
        let node = row.attr_node(self.rd.dast, "styleNumber");
        if node == NodeId::NONE {
            return None;
        }
        let attr = self.rd.dast.attr(node, "styleNumber")?;
        let v = self.rd.attr_text(attr)?.trim().parse::<f64>().ok()?;
        let graphical = row.component_type.draws_in_style_colors();
        Some(v.round()).filter(|v| v.is_finite() && !(graphical && *v == 0.0))
    }

    /// The style number of element `e`, which nothing writes, `default`: a
    /// value a change sets where a reference names it (ATTRIBUTES-2.4), its
    /// source's for an extend of one a reference names.
    fn style_unwritten(&mut self, t: TemplateId, e: ElemId, default: f64) -> Found {
        let beyond = |source| Found::Live(source, Some(Box::new(Found::Const(default))));
        if !self.rd.own_row(t, e).copy.unlinked()
            && let Some((rt, re, _)) = self.style_referent(t, e)
            && self.style_is_named(rt, re)
            // Not one its source takes from where it sits (INHERITANCE-1.5).
            && matches!(self.style_walk(rt, re, false), Ok(Found::Default(_)))
            && let Some(source) = self.style_of(t, (rt, re), 0)
        {
            return beyond(source);
        }
        // An extend made whole from its referent holds no value of its own: a
        // constant, as its `hide` is (#4557).
        let whole = self.tables[t.index()].plans[e.index()].list == ListLen::AsReferent;
        // What names a collect's reads what it gathers, which takes the
        // collect's only where that is not 0 (`collect_style_port`).
        let gathers = self.rd.own_row(t, e).component_type.gathers_components();
        if self.style_is_named(t, e) && !whole && !gathers {
            return beyond(Source::given(default));
        }
        Found::Const(default)
    }

    /// Whether a reference may name element `e`'s `styleNumber`
    /// ([`named_with`]).
    fn style_is_named(&self, t: TemplateId, e: ElemId) -> bool {
        self.is_among(t, e, &self.style_named)
    }

    /// Whether element `e` writes one of the names `named`
    /// ([`named_with`]).
    pub(super) fn is_among(
        &self,
        t: TemplateId,
        e: ElemId,
        named: &crate::fx::HashSet<String>,
    ) -> bool {
        let node = self.rd.own_row(t, e).node;
        !named.is_empty()
            && node != NodeId::NONE
            && name_of(self.rd.dast, node).is_some_and(|name| named.contains(&name))
    }

    /// The `styleNumber` of element `of`, read from template `t`, itself
    /// `hops` templates up from the element that asked. None where `of` is
    /// in no template around `t`, or has none.
    fn style_of(&mut self, t: TemplateId, of: (TemplateId, ElemId), hops: u32) -> Option<Source> {
        let (mut at, mut up) = (t, 0);
        while at != of.0 {
            // Any element of a template is enclosed as its first is.
            (at, _, _) = self
                .rd
                .enclosing_row(at, ElemId::new(0))
                .filter(|r| r.0 != at)?;
            up += 1;
        }
        self.container_flag(of.0, of.1, hops + up, "styleNumber")
            .map(Source::reference)
    }

    /// A `styleNumber` given by a reference on what draws in a style's
    /// colors, where the DoenetML gives the value as 0 (ADR 0126, decision
    /// 5; INHERITANCE-1.5): a constant, a warning at the attribute; a given
    /// value, one once the check finds nothing writes it
    /// (`compile::style_zero_warnings`). One the document computes is no
    /// diagnostic: the compile reports only what it decides. Run once every
    /// element is planned, when what the reference names is.
    pub(super) fn warn_style_zero(&mut self) {
        for (node, t, p) in std::mem::take(&mut self.ar.style_refs) {
            let Some((rt, re, pi, given)) = self.style_ref_zero(t, p) else {
                continue;
            };
            if given {
                self.ar.style_zero.push(StyleZero {
                    weight: false,
                    node,
                    template: rt,
                    elem: re,
                    port: pi,
                });
                continue;
            }
            let message = "Invalid value `0` for attribute `styleNumber`, using value `1`";
            self.ar.warn_as_warning_with(
                node,
                "doenet-i0048",
                message,
                Vec::from([
                    ("value", "0".to_string()),
                    ("attribute", "styleNumber".to_string()),
                    ("default", "1".to_string()),
                ]),
            );
            if let Some(d) =
                self.ar.warnings.iter_mut().rev().find(|w| {
                    w.node == Some(node) && w.code == "doenet-i0048" && w.message == message
                })
            {
                d.attribute = Some("styleNumber".to_string());
            }
        }
    }

    /// A `styleNumber` read from what a reader enters, who can enter what
    /// is no style number (or, on what draws in a style's colors, a 0),
    /// which is read as if it weren't written: an info at the attribute, at
    /// load, whatever the value is then (INHERITANCE-1.5, DIAGNOSTICS-2.9,
    /// #2983). A slider or a choice of style numbers alone gives none.
    pub(super) fn warn_style_from_input(&mut self) {
        for (node, t, p, graphical, fallback) in std::mem::take(&mut self.ar.style_reads) {
            let least = if graphical { 1.0 } else { 0.0 };
            let valid = |v: f64| v.fract() == 0.0 && v >= least;
            if !self.reads_input_leaving(t, p, valid) {
                continue;
            }
            let before = self.ar.warnings.len();
            // A referent's style number, as planned (`style_walk_at`).
            let fallback = match fallback {
                Some(StyleFallback::Value(v)) => Some(v),
                Some(StyleFallback::Of(q)) => self.style_ref_value(t, q),
                None => None,
            };
            if graphical && let Some(v) = fallback {
                let message = format!(
                    "Invalid value `0` for attribute `styleNumber`, using value `{}`",
                    v as i64
                );
                self.ar.info_with(
                    node,
                    "doenet-i0048",
                    &message,
                    Vec::from([
                        ("value", "0".to_string()),
                        ("attribute", "styleNumber".to_string()),
                        ("default", (v as i64).to_string()),
                    ]),
                );
            } else {
                let message = "`styleNumber` is read from what a reader enters: while that is no value it takes, it is read as not written";
                self.ar.info_with(
                    node,
                    "cells-setting-default",
                    message,
                    crate::compile::diagnostics::meanwhile_args(
                        "styleNumber",
                        crate::compile::diagnostics::Meanwhile::Unwritten,
                    ),
                );
            }
            // At the attribute.
            if self.ar.warnings.len() > before
                && let Some(w) = self.ar.warnings.last_mut()
            {
                w.attribute = Some("styleNumber".to_string());
            }
        }
    }

    /// The style number reference `p` of template `t` names, where it is
    /// planned as a number as written.
    fn style_ref_value(&self, t: TemplateId, p: RefId) -> Option<f64> {
        let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
        let ty = self.rd.own_row(rt, re).component_type;
        let pi = match &self.ar.refs[p.index()].prop {
            None => ty.prop_index(ty.default_prop()?)?,
            Some(RefProp {
                sel: crate::components::PropSel::At(crate::components::PropAt::Position(pi)),
                ..
            }) => *pi,
            Some(_) => return None,
        };
        let props = &self.tables[rt.index()].plans.get(re.index())?.props;
        fixed_style(props, props.get(pi)?, 0)
    }

    /// Whether reference `p` of template `t` names whole an input, whose
    /// reader can leave a value `valid` refuses: any but a slider or a
    /// choice of values it takes alone.
    fn reads_input_leaving(&self, t: TemplateId, p: RefId, valid: impl Fn(f64) -> bool) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((rt, x)) = self.rd.static_target(&self.ar, t, p) else {
            return false;
        };
        let row = self.rd.referent_row(rt, x);
        if !row.component_type.is_input() {
            return false;
        }
        if row.node == NodeId::NONE {
            return true;
        }
        let rd = &self.rd;
        let node = row.node;
        let written = |name: &str| {
            rd.dast
                .attr_peek(node, name)
                .map(|a| rd.attr_text(a).unwrap_or_else(|| "$".into()))
        };
        !crate::components::inputs::slider::values_taken(row.component_type, written)
            .is_some_and(|values| values.iter().all(|&v| valid(v)))
    }

    /// A `weight` left unused by an `aggregateScores` that references a
    /// value the DoenetML gives as false, warned as a `styleNumber` of 0 is
    /// ([`Self::warn_style_zero`]).
    pub(super) fn warn_weight_unused(&mut self) {
        for (node, t, p) in std::mem::take(&mut self.ar.weight_refs) {
            match self.style_ref_zero(t, p) {
                Some((template, elem, port, true)) => self.ar.style_zero.push(StyleZero {
                    weight: true,
                    node,
                    template,
                    elem,
                    port,
                }),
                Some(_) => {
                    let message = crate::components::containers::check_work::UNUSED_WEIGHT;
                    self.ar.warn(node, "doenet-w0254", message);
                }
                None => {}
            }
        }
    }

    /// Where reference `p` of template `t` names an element's single-cell
    /// prop (its default with none named) planned as a 0: its template,
    /// element and port, and whether it is a given value, which something
    /// may write.
    fn style_ref_zero(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId, usize, bool)> {
        let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
        let ty = self.rd.own_row(rt, re).component_type;
        let pi = match &self.ar.refs[p.index()].prop {
            None => ty.prop_index(ty.default_prop()?)?,
            Some(RefProp {
                sel: crate::components::PropSel::At(crate::components::PropAt::Position(pi)),
                ..
            }) => *pi,
            Some(_) => return None,
        };
        let given = match self.tables[rt.index()]
            .plans
            .get(re.index())?
            .props
            .get(pi)?
        {
            Source::Leaf(Leaf::Const(v)) => (v.round() == 0.0).then_some(false),
            Source::Leaf(Leaf::Given(v, _)) => (v.round() == 0.0).then_some(true),
            _ => None,
        }?;
        Some((rt, re, pi, given))
    }

    /// The default style number of element `e`: 1 when it or what it is
    /// in is a graphical object, else 0.
    fn style_default(&self, mut t: TemplateId, mut e: ElemId) -> f64 {
        if self.rd.own_row(t, e).component_type.draws_in_style_colors() {
            return 1.0;
        }
        while let Some((at, ae, row)) = self.rd.enclosing_row(t, e) {
            if row.component_type.draws_in_style_colors() {
                return 1.0;
            }
            (t, e) = (at, ae);
        }
        0.0
    }

    /// The walk of INHERITANCE-1.5 from element `e`, `graphical` when what
    /// it starts from draws in a style's colors.
    fn style_walk(&mut self, t: TemplateId, e: ElemId, graphical: bool) -> Result<Found> {
        let row = self.rd.own_row(t, e);
        let graphical = graphical || row.component_type.draws_in_style_colors();
        let chain = self.style_chain(t, e).unwrap_or_else(|| vec![(t, e)]);
        self.style_walk_at(t, e, 0, graphical, &chain, 0, true)
    }

    /// Whether reference `p` names an entry of a list or of a collect whole.
    fn names_an_entry(&self, p: RefId) -> bool {
        self.entry_named(p).is_some()
    }

    /// The list or collect reference `p` names an entry of whole (`$l[2]`),
    /// as a reference of its own, and the index.
    fn entry_named(&self, p: RefId) -> Option<(RefPlan, Collection, IndexPlan)> {
        let mut list = self.ar.refs[p.index()].clone();
        if list.then.is_some() {
            return None;
        }
        match (&list.prop, &list.entries[..]) {
            (None, []) => match list.steps.pop() {
                Some(Step::Item(of @ (Collection::ListPoints | Collection::Gathered), index)) => {
                    Some((list, of, index))
                }
                _ => None,
            },
            // One of a list of values, a part of the list's.
            (Some(rp), [entry]) if matches!(rp.sel, PropSel::At(PropAt::List)) => {
                let index = entry.index.clone();
                (list.prop, list.entries) = (None, Vec::new());
                Some((list, Collection::ListPoints, index))
            }
            _ => None,
        }
    }

    /// Those that give element `e` a style before what it sits in does,
    /// nearest first, as `Document::style_givers` finds them: `e`, its
    /// referent, and so on, and after what an entry of a list is of, the
    /// list (LISTS-1.5). None where the source doesn't say what an entry
    /// is.
    fn style_chain(&mut self, t: TemplateId, e: ElemId) -> Option<Vec<(TemplateId, ElemId)>> {
        let mut chain = Vec::new();
        // What is asked after, last first.
        let mut next = vec![(t, e)];
        while let Some((rt, re)) = next.pop() {
            if chain.contains(&(rt, re)) {
                continue;
            }
            chain.push((rt, re));
            // A copy's component extends or copies what its original does;
            // what the original writes itself comes first (COPIES-1.9).
            if self.rd.own_row(rt, re).copy.unlinked()
                && let Some((of, _)) = self.clones.origin(rt, re)
                && (self.rd.own_row(of.0, of.1).extend.is_some()
                    || self.rd.module_attr(&self.ar, rt, re).is_some())
                && !chain.contains(&of)
            {
                chain.push(of);
                // Then what that extends, which the clone's own extend
                // may not lead to (`<graph copy="$g2"/>` copied with `g2`).
                next.extend(self.style_referent(of.0, of.1).map(|(xt, x, _)| (xt, x)));
            }
            if chain.len() >= MAX_REFERENTS as usize {
                break;
            }
            let extend = (self.tables[rt.index()].plans.get(re.index()))
                .and_then(|plan| plan.extend)
                .or(self.rd.own_row(rt, re).extend)
                .map(|p| self.component_extended(rt, p));
            match extend.filter(|&p| self.names_an_entry(p)) {
                Some(p) => {
                    let (list, of) = self.style_entry(rt, p)?;
                    next.push(list);
                    next.extend(of);
                }
                None => next.extend(self.style_referent(rt, re).map(|(xt, x, _)| (xt, x))),
            }
        }
        Some(chain)
    }

    /// The list or collect whose entry reference `p` of template `t` names,
    /// and the component the entry is, none for one written as text; None
    /// where the source doesn't say which.
    #[allow(clippy::type_complexity)]
    fn style_entry(
        &mut self,
        t: TemplateId,
        p: RefId,
    ) -> Option<((TemplateId, ElemId), Option<(TemplateId, ElemId)>)> {
        let (list, collection, index) = self.entry_named(p)?;
        let k = usize::try_from(index.constant_value()?)
            .ok()?
            .checked_sub(1)?;
        let list = self.ar.push_ref(list);
        let (lt, le) = self.rd.static_target(&self.ar, t, list)?;
        if collection == Collection::Gathered {
            let x = self.entry_written_at(t, p)?;
            return Some(((lt, le), Some((t, x))));
        }
        if self.rd.own_row(lt, le).component_type.live_len().is_some() {
            return None;
        }
        let pieces = self.parsed.record_ref(lt, le)?.list_pieces().to_vec();
        for (at, piece) in pieces.into_iter().enumerate() {
            let of = match piece {
                ListPiece::Text(_) => None,
                ListPiece::Element(q) | ListPiece::Reference(q) => {
                    let of = self.rd.static_target(&self.ar, lt, q)?;
                    let ty = self.rd.own_row(of.0, of.1).component_type;
                    // One that gives one entry.
                    if self.ar.refs[q.index()].prop.is_some()
                        || ty.entry_row().is_some()
                        || ty.lists_items()
                        || ty.structure_kind().is_some()
                        || ty.plays(crate::components::Role::Group)
                    {
                        return None;
                    }
                    Some(of)
                }
                _ => return None,
            };
            if at == k {
                return Some(((lt, le), of));
            }
        }
        None
    }

    /// The walk from place `depth` of `chain`, element `e` and those whose
    /// style it takes first (a copy takes what its source writes, not what
    /// its source inherits: INHERITANCE-1.7), then on up from
    /// `e`, `hops` templates down from the element that asked: the first
    /// that writes a style number. A reference found on what draws in a
    /// style's colors gives way to the rest of the walk where it holds 0.
    /// `own`: `e` is the element that asked. Where a reference names a
    /// style number, a literal is the value of what writes it, which a
    /// change sets and what takes it follows (ATTRIBUTES-2.4).
    #[allow(clippy::too_many_arguments)]
    fn style_walk_at(
        &mut self,
        t: TemplateId,
        e: ElemId,
        hops: u32,
        graphical: bool,
        chain: &[(TemplateId, ElemId)],
        depth: usize,
        own: bool,
    ) -> Result<Found> {
        // Whether a 0 the walk finds here is read as if it weren't written:
        // on what draws in a style's colors (INHERITANCE-1.5).
        let passes_zero = self.rd.own_row(t, e).component_type.draws_in_style_colors();
        for depth in depth..chain.len() {
            let (kt, ke) = chain[depth];
            let krow: &'a Elem = self.rd.referent_row(kt, ke);
            let node = krow.attr_node(self.rd.dast, "styleNumber");
            let attr = (node != NodeId::NONE)
                .then(|| self.rd.dast.attr(node, "styleNumber"))
                .flatten();
            if let Some(attr) = attr {
                // What a clone of a copy takes from its original names what
                // was copied with it (ADR 0056).
                let maps = self
                    .clones
                    .origin(t, e)
                    .filter(|&(w, _)| depth > 0 && w == (kt, ke))
                    .filter(|_| self.rd.own_row(t, e).copy.unlinked())
                    .map(|(_, maps)| maps.into_iter().cloned().collect::<Vec<CopyMap>>());
                // The clone before it, where that is not `e`: what it holds
                // names what was copied with it too (#5171).
                let clone = (depth.checked_sub(1).map(|k| chain[k])).filter(|&(ct, ce)| {
                    (ct, ce) != (t, e)
                        && self.rd.attr_text(attr).is_none()
                        && self.rd.own_row(ct, ce).copy.unlinked()
                        && (self.clones.origin(ct, ce)).is_some_and(|(of, _)| of == (kt, ke))
                });
                let of_clone = clone.and_then(|clone| self.style_of(t, clone, hops));
                let given = match maps {
                    _ if let Some(source) = of_clone => Some(Found::Live(source, None)),
                    Some(maps) => {
                        let mut given = self.style_given(kt, krow, attr, 0)?;
                        if let Some(Found::Live(source, _)) = &mut given {
                            Remap::new(*self.rd, maps, true).source(&mut self.ar, source);
                            lift(&mut self.ar, source, hops)?;
                        }
                        given
                    }
                    None => {
                        let referent_hops = if kt == t { hops } else { u32::MAX };
                        self.style_given(kt, krow, attr, referent_hops)?
                    }
                };
                match given {
                    Some(Found::Const(0.0)) if graphical && passes_zero => {}
                    Some(Found::Const(v)) => {
                        let unlinked = self.rd.own_row(t, e).copy.unlinked();
                        let source = if self.style_named.is_empty() {
                            None
                        } else if !own {
                            self.style_of(t, (t, e), hops)
                        } else if depth == 0 || unlinked {
                            Some(Source::given(v))
                        } else {
                            self.style_of(t, (kt, ke), hops)
                        };
                        let Some(source) = source else {
                            // A 0 around what draws in a style's colors
                            // stops there (#5780).
                            return Ok(Found::Const(if graphical && v == 0.0 { 1.0 } else { v }));
                        };
                        let beyond =
                            self.style_beyond(t, e, hops, graphical, (chain, depth + 1), own)?;
                        return Ok(Found::Live(source, beyond));
                    }
                    Some(Found::Live(source, _)) => {
                        // A graphical object's own, which a 0 the DoenetML
                        // gives makes a warning (`warn_style_zero`).
                        if depth == 0
                            && krow.component_type.draws_in_style_colors()
                            && krow.node != NodeId::NONE
                            && let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = source
                            && !self.ar.style_refs.iter().any(|&(n, ..)| n == krow.node)
                        {
                            self.ar.style_refs.push((krow.node, kt, p));
                        }
                        let beyond =
                            self.style_beyond(t, e, hops, graphical, (chain, depth + 1), own)?;
                        // Written here as a reference, which may read what
                        // a reader enters (`warn_style_from_input`).
                        // Read where it is written: the walk of an element
                        // in a template below reads it as lifted there.
                        if depth == 0
                            && hops == 0
                            && kt == t
                            && krow.node != NodeId::NONE
                            && let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = source
                        {
                            // What a 0 gives way to, where it is a number
                            // as written.
                            let fallback = match beyond.as_deref() {
                                Some(Found::Const(v) | Found::Default(v)) => {
                                    Some(StyleFallback::Value(*v))
                                }
                                Some(Found::Live(
                                    Source::Leaf(Leaf::Const(v) | Leaf::Given(v, _)),
                                    _,
                                )) => Some(StyleFallback::Value(*v)),
                                // A referent's, read once it is planned.
                                Some(Found::Live(Source::Flow(Flow::Alias(Arg::Ref(q, _))), _)) => {
                                    Some(StyleFallback::Of(*q))
                                }
                                _ => None,
                            };
                            // Walked from what draws in a style's colors,
                            // whichever walk came first.
                            match self.ar.style_reads.iter_mut().find(|r| r.0 == krow.node) {
                                Some(r) if graphical && !r.3 => {
                                    (r.3, r.4) = (true, fallback);
                                }
                                Some(_) => {}
                                None => self
                                    .ar
                                    .style_reads
                                    .push((krow.node, kt, p, graphical, fallback)),
                            }
                        }
                        return Ok(Found::Live(source, beyond));
                    }
                    // Not a number: as if not written.
                    Some(Found::Default(_)) | None => {}
                }
            }
        }
        // A container that writes none, which a change may give one.
        if !own
            && self.style_is_named(t, e)
            && let Some(source) = self.style_of(t, (t, e), hops)
        {
            let beyond = self.style_beyond(t, e, hops, graphical, (&[], 0), true)?;
            return Ok(Found::Live(source, beyond));
        }
        match self.rd.enclosing_row(t, e) {
            Some((pt, pe, prow)) => {
                let graphical = graphical || prow.component_type.draws_in_style_colors();
                let hops = hops + u32::from(pt != t);
                let chain = self.style_chain(pt, pe).unwrap_or_else(|| vec![(pt, pe)]);
                self.style_walk_at(pt, pe, hops, graphical, &chain, 0, false)
            }
            None => Ok(Found::Default(if graphical { 1.0 } else { 0.0 })),
        }
    }

    /// What a 0 found on the walk gives way to, on what draws in a style's
    /// colors: the walk from there on.
    fn style_beyond(
        &mut self,
        t: TemplateId,
        e: ElemId,
        hops: u32,
        graphical: bool,
        (chain, depth): (&[(TemplateId, ElemId)], usize),
        own: bool,
    ) -> Result<Option<Box<Found>>> {
        if !graphical {
            return Ok(None);
        }
        // A 0 around it stops there (#5780).
        if !self.rd.own_row(t, e).component_type.draws_in_style_colors() {
            return Ok(Some(Box::new(Found::Const(1.0))));
        }
        self.style_walk_at(t, e, hops, graphical, chain, depth, own)
            .map(|found| Some(Box::new(found)))
    }

    /// Reference `p`, an element's `extend` or `copy`, as it names a
    /// component: what makes a tag of another type reads a value of it
    /// (`<number extend="$m"/>`), and takes the style it writes all the same
    /// (INHERITANCE-1.5). `p` where it is written naming a prop, or names an
    /// input, whose value is a prop.
    pub(super) fn component_extended(&mut self, t: TemplateId, p: RefId) -> RefId {
        let plan = &self.ar.refs[p.index()];
        let Some(prop) = &plan.prop else {
            return p;
        };
        // A property has no style of its own, one of an item neither
        // (`$c[1].value`, PROPERTIES-1.1).
        let d = self.rd.dast;
        let path = d.macro_path(plan.node);
        let written = path.len() > 1
            && (path.last()).is_some_and(|&l| prop.of.resolve_prop(d.strings.get(l)).is_some());
        if !plan.entries.is_empty() || written {
            return p;
        }
        let mut whole = plan.clone();
        (whole.prop, whole.then) = (None, None);
        let before = self.ar.refs.len();
        let whole = self.ar.push_ref(whole);
        let input = (self.rd.static_target(&self.ar, t, whole))
            .is_some_and(|(rt, re)| self.rd.own_row(rt, re).component_type.is_input());
        if input {
            self.ar.truncate_refs(before);
            return p;
        }
        whole
    }

    /// The element element `e` of template `t` refers to, when the
    /// source says which: its extend's or copy's static target.
    fn style_referent(
        &mut self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(TemplateId, ElemId, &'a Elem)> {
        let row = self.rd.own_row(t, e);
        let p = self.tables[t.index()]
            .plans
            .get(e.index())
            .and_then(|plan| plan.extend)
            .or(row.extend)
            // A list of what its `extend` names (INHERITANCE-2.4).
            .or_else(|| self.rd.content_extend(t, e))?;
        let p = self.component_extended(t, p);
        let plan = &self.ar.refs[p.index()];
        if plan.names_nothing() || plan.prop.is_some() {
            return None;
        }
        // A copy of an entry of a collect written here is a copy of the
        // component written there (COPIES-1.9, #5241).
        if row.copy.unlinked()
            && let Some(x) = self.collected_written_at(t, p)
        {
            return Some((t, x, self.rd.referent_row(t, x)));
        }
        let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
        Some((rt, re, self.rd.referent_row(rt, re)))
    }

    /// The style number attribute `attr` of element `row` gives: a literal,
    /// rounded, or a reference planned where it is written and reached
    /// from the element that asked, `hops` templates down (`u32::MAX`: a
    /// referent's, reached by no path from it, read where it sits only
    /// when it is in the same template). None for a literal that is no
    /// number.
    fn style_given(
        &mut self,
        t: TemplateId,
        row: &Elem,
        attr: AttrId,
        hops: u32,
    ) -> Result<Option<Found>> {
        if let Some(text) = self.rd.attr_text(attr) {
            return Ok(text
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|v| Found::Const(v.round())));
        }
        let unsupported = || {
            Error::Unsupported(
                "a styleNumber given by a reference on a component in another template than what it styles"
                    .into(),
            )
        };
        if hops == u32::MAX {
            return Err(unsupported());
        }
        let nodes = self.rd.dast.attr_children(attr);
        if hops == 0 {
            let source = self
                .rd
                .plan_scalar(&mut self.ar, t, row.name_scope, nodes)?;
            return Ok(Some(Found::Live(source, None)));
        }
        let Some(m) = self.rd.single_macro(attr) else {
            return Err(unsupported());
        };
        let p = self.rd.plan_ref(&mut self.ar, t, row.name_scope, m)?;
        // A text's is the number it writes.
        let source = Source::reference(p);
        let source = self.rd.number_of_text_ref(&mut self.ar, t, source);
        self.read_from_below(p, hops);
        Ok(Some(Found::Live(source, None)))
    }

    /// What the walk found as the source of element `e`'s style number: a
    /// constant; a reference, rounded, and on what draws in a style's
    /// colors, with a 0 giving way to what lies beyond it.
    fn found_source(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
        found: Found,
    ) -> Source {
        match found {
            Found::Const(v) | Found::Default(v) => Source::constant(v),
            Found::Live(source, beyond) => {
                let v = self.style_arg(t, e, component_type, source);
                let rounded = Source::Flow(Flow::op(OpSpec::Round, vec![v]));
                match beyond {
                    None => rounded,
                    Some(beyond) => {
                        let rounded = self.style_arg(t, e, component_type, rounded);
                        let beyond = self.found_source(t, e, component_type, *beyond);
                        let beyond = self.style_arg(t, e, component_type, beyond);
                        Source::Flow(Flow::op(OpSpec::ZeroTo, vec![rounded, beyond]))
                    }
                }
            }
        }
    }

    /// Element `e`'s style overrides written as a reference (`markerSize="$s"`,
    /// ATTRIBUTES-1.3, #3010): each a hidden port holding the value, which
    /// the document reads in place of the attribute's text, a value the
    /// key can't take read as not written (DIAGNOSTICS-2.8). One read from
    /// what a reader enters gives an info at the attribute, decided at
    /// compile and there for good (DIAGNOSTICS-2.2, #3949), as a setting's.
    /// One written as literal text the document reads as written. A
    /// `<styleDefinition>`'s values and a `<stylePalette>`'s `palette` the
    /// same (#4203), which the document makes its scope's table of; one in
    /// a repeat, whose iterations share their scope's table, is refused.
    pub(super) fn plan_style_overrides(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            name_scope: scope,
            component_type,
            ..
        } = *self.rd.own_row(t, e);
        if node == NodeId::NONE || component_type.def().presentation.is_empty() {
            return Ok(());
        }
        use crate::style::{Key, table::Kind};
        let d = self.rd.dast;
        if d.attrs(node).next().is_none() {
            return Ok(());
        }
        let flags = component_type.def().flags;
        let of_scope = flags.style_definition || flags.style_palette;
        // Few elements write any of them: gathered only where one does.
        let declared = component_type.def().presentation;
        let written = |name: &str| {
            declared.iter().any(|p| p.eq_ignore_ascii_case(name))
                && d.attr_peek(node, name).is_some()
        };
        let settings: Vec<(u8, &'static str, Kind)> = if flags.style_palette {
            vec![(crate::style::PALETTE, "palette", Kind::Text)]
        } else if flags.style_definition {
            // The attributes written, few of the keys there are.
            d.attrs(node)
                .filter_map(|a| Key::of(d.attr_name(a)))
                .map(|key| {
                    (
                        crate::style::definition_setting(key),
                        key.name(),
                        key.kind(),
                    )
                })
                .collect()
        } else {
            (crate::style::OVERRIDES.into_iter().enumerate())
                .filter(|(_, key)| written(key.name()))
                .map(|(k, key)| (k as u8, key.name(), key.kind()))
                .collect()
        };
        for (k, name, takes) in settings {
            if !component_type
                .def()
                .presentation
                .iter()
                .any(|p| p.eq_ignore_ascii_case(name))
            {
                continue;
            }
            let Some(a) = d.attr_peek(node, name) else {
                continue;
            };
            if self.rd.attr_text(a).is_some() {
                continue;
            }
            if of_scope {
                // A `<text>` of literal text, which the load reads.
                if !crate::style::is_live_setting(d, node, name) {
                    continue;
                }
                let copied =
                    self.clones.origin(t, e).is_some() && self.rd.own_row(t, e).copy.unlinked();
                if copied || self.in_a_repeat(t, e) {
                    let mut warning = crate::Diagnostic::warning(
                        "cells-unsupported",
                        Some(node),
                        format!(
                            "unsupported: `{name}` of a <{}> in a {} must be literal: every one has the same styles",
                            component_type.tag(),
                            if copied { "copy" } else { "repeat" }
                        ),
                    );
                    warning.attribute = Some(d.attr_name(a).to_string());
                    self.ar.report(warning);
                    continue;
                }
            }
            let kind = match takes {
                Kind::Number => ValueKind::Number,
                Kind::Boolean => ValueKind::Boolean,
                Kind::Text => ValueKind::Text,
            };
            // One that names nothing, an error at the reference, gives no
            // value: as if not written.
            if let Some(m) = self.rd.single_macro(a) {
                let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
                if self.ar.refs[p.index()].names_nothing() {
                    continue;
                }
                // A setting of words (a `lineStyle`) read from another type
                // is none of them: a type mix at the reference, as if not
                // written (ATTRIBUTES-1.4, VALUES-1.4, #5713).
                if kind == ValueKind::Text
                    && let p = self.rd.word_shown(&mut self.ar, t, p)
                    && let Some(other) = self.rd.ref_value_kind(&self.ar, t, p)
                    && other != ValueKind::Text
                {
                    self.setting_type_mix(m, name);
                    continue;
                }
                // A text that can't change and is none of them, too.
                if let Some(words) = Key::of(name).and_then(crate::style::keywords)
                    && let Some(text) = self.rd.fixed_text(t, scope, d.attr_children(a))
                    && !words.contains(&text.trim().to_ascii_lowercase().as_str())
                {
                    self.say_text_not_a_word(node, a, &text, words);
                    continue;
                }
            }
            let source = match self.echo_reference(t, e, a, name, Some(kind)) {
                // The definition's other values are the style's still.
                Err(error) if of_scope => {
                    let error = match error {
                        Error::BadValue { .. } => Error::Unsupported(format!(
                            "`{name}` of a <{}> must be literal or one reference",
                            component_type.tag()
                        )),
                        error => error,
                    };
                    let mut said = crate::Diagnostic::error(Some(node), &error);
                    said.attribute = Some(d.attr_name(a).to_string());
                    self.ar.report(said);
                    continue;
                }
                source => source?,
            };
            let from_input = kind != ValueKind::Boolean
                && match self.rd.single_macro(a) {
                    Some(m) => {
                        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
                        self.rd.plan_elem_target(&self.ar, t, p).is_some()
                            && self
                                .rd
                                .referent_type(
                                    &self.ar,
                                    self.boxes.visible(&self.tables),
                                    &mut self.planned.reads,
                                    t,
                                    e,
                                    p,
                                )?
                                .is_some_and(|ty| ty.response().is_some())
                    }
                    None => false,
                };
            if from_input {
                let attr = d.attr_name(a).to_string();
                let mut info = crate::Diagnostic::info(
                    "cells-setting-default",
                    Some(node),
                    format!(
                        "`{attr}` is read from what a reader enters: while it is no value `{attr}` takes, {} is used",
                        match k {
                            crate::style::PALETTE => "the default palette",
                            _ => "the style's own",
                        }
                    ),
                );
                info.args =
                    crate::diagnostics::texts(crate::diagnostics::setting_default(&attr, None));
                info.attribute = Some(attr);
                self.ar.report(info);
            }
            let ports = std::mem::take(&mut self.tables[t.index()].plans[e.index()].props);
            let mut wiring = ElemWiring::resume(component_type, ports);
            let port = wiring.hidden(source);
            self.tables[t.index()].plans[e.index()].props = wiring.into_ports();
            let ports = self.planned.style_overrides.entry(node).or_default();
            // A copy's is planned as its source's.
            ports.retain(|&(at, _)| at != k);
            ports.push((k, port));
        }
        Ok(())
    }

    /// Whether element `e` is made once for each iteration of a repeat.
    fn in_a_repeat(&self, mut t: TemplateId, mut e: ElemId) -> bool {
        while let Some((at, ae, row)) = self.rd.enclosing_row(t, e) {
            if at != t && matches!(row.component_type.tag(), "repeat" | "repeatForSequence") {
                return true;
            }
            (t, e) = (at, ae);
        }
        false
    }

    /// `source` as an operator's argument: a constant, else a hidden port
    /// of element `e` holding it.
    fn style_arg(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
        source: Source,
    ) -> Arg {
        if let Source::Leaf(Leaf::Const(v)) = source {
            return Arg::Const(v);
        }
        if let Source::Leaf(Leaf::Given(..)) = source {
            return self.hidden_given_flag(t, e, "styleNumber", source);
        }
        let ports = std::mem::take(&mut self.tables[t.index()].plans[e.index()].props);
        let mut wiring = ElemWiring::resume(component_type, ports);
        let port = wiring.hidden(source);
        self.tables[t.index()].plans[e.index()].props = wiring.into_ports();
        Arg::Own(port)
    }
}

/// The name element `n` writes, in lower case.
fn name_of(dast: &Dast, n: NodeId) -> Option<String> {
    let text = dast.attr_children(dast.attr_peek(n, "name")?).first()?;
    Some(dast.str(*text).trim().to_ascii_lowercase())
}

/// The names, in lower case, of the components whose `prop`
/// (`styleNumber`, a flag) a reference may name (`$c.styleNumber`), and of
/// those they extend, whose own theirs is.
pub(super) fn named_with(dast: &Dast, prop: &str) -> crate::fx::HashSet<String> {
    let mut named = crate::fx::HashSet::default();
    if !dast.mentions_part(prop) {
        return named;
    }
    let nodes = || (0..dast.len() as u32).map(NodeId::new);
    for n in nodes() {
        if let [.., of, named_prop] = dast.macro_path(n)
            && dast.strings.get(*named_prop).eq_ignore_ascii_case(prop)
        {
            named.insert(dast.strings.get(*of).to_ascii_lowercase());
        }
    }
    let extends: Vec<(String, String)> = nodes()
        .filter_map(|n| {
            let name = name_of(dast, n)?;
            let of = dast
                .attr_children(dast.attr_peek(n, "extend")?)
                .iter()
                .find_map(|&m| dast.macro_path(m).last())?;
            Some((name, dast.strings.get(*of).to_ascii_lowercase()))
        })
        .collect();
    loop {
        let n = named.len();
        for (name, of) in &extends {
            if named.contains(name) {
                named.insert(of.clone());
            }
        }
        if named.len() == n {
            return named;
        }
    }
}

/// Whether `source` is absent: nothing planned it yet.
fn is_absent(source: &Source) -> bool {
    matches!(source, Source::Leaf(Leaf::Const(v)) if v.to_bits() == NO_VALUE.to_bits())
}
