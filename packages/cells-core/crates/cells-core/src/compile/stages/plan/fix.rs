//! `fixed`, `fixLocation` and a graph's `fixAxes`: the attributes that
//! hold an element, declared once in [`HOLD_ATTRS`]. What holds an element
//! is a fact beside its plans ([`Hold`]): every cell of a held element but
//! those a flag spares refuses requests while the flag is set. `fixed` and
//! `fixLocation` are values too, a 0/1 prop of every type (ADR 0087),
//! planned here for every element after its planner, and the hold reads
//! them: the element's own attribute, else the nearest container's (ADR
//! 0022) or the referent's of a copy, else a value of its own that a
//! bound input may write.

use super::Planning;
use super::rows::Giver;
use crate::compile::*;
use crate::components::{DISABLED, HOLD_PROPS, PropType};

/// An attribute that holds an element: whether an element without it takes
/// the nearest container's (an element's own setting always wins), and
/// which types it holds.
pub(super) struct HoldAttr {
    pub(super) name: &'static str,
    /// Whether an element that does not write the attribute takes it from
    /// the nearest element around it that does, through the repeats and
    /// choices around its template. Without, only the element's own counts.
    pub(super) inherited: bool,
    /// The types it holds. An inherited attribute is read on every type,
    /// so a container may give it to what is inside.
    pub(super) holds: fn(ComponentType) -> bool,
    /// Its position among [`HOLD_PROPS`], when it is a prop of every type
    /// (ADR 0087): the hold then reads the element's own prop.
    pub(super) prop: Option<usize>,
}

/// Every attribute that holds an element. A new one is a row here.
pub(super) const HOLD_ATTRS: &[HoldAttr] = &[
    // An element whose value is held: no request changes it. What an answer
    // records of a response is none's to hold: a submission writes it.
    HoldAttr {
        name: "fixed",
        inherited: true,
        holds: all_but_responses,
        prop: Some(0),
    },
    // A located type's location is held (ADR 0022); in this core every
    // value a located type holds is its location, but for its 0/1
    // settings (ADR 0087). A value drawn at an anchor is held there: its
    // anchor, not its value (`spares`).
    HoldAttr {
        name: "fixLocation",
        inherited: true,
        holds: located_or_anchored,
        prop: Some(1),
    },
    // What a reader works (an input, a button, an answer) refuses the
    // reader's input (ADR 0122): a value read by the document's entry
    // points, which holds no cell, so a change from elsewhere still lands.
    HoldAttr {
        name: "disabled",
        inherited: true,
        holds: no_type,
        prop: Some(DISABLED),
    },
    // A graph's bounds: a pan or a zoom is refused.
    HoldAttr {
        name: "fixAxes",
        inherited: false,
        holds: is_graph,
        prop: None,
    },
];

fn all_but_responses(ty: ComponentType) -> bool {
    !ty.plays(crate::components::Role::Response)
}

/// Whether flag `k` of [`HOLD_PROPS`] is set by default on the entries of
/// a component of `component_type`, whose values a tag generates rather
/// than an author writes (INHERITANCE-2.3, `Flags::generated`): `fixed`,
/// unless `false` is written on it or a container of it.
fn generated(component_type: ComponentType, k: usize) -> bool {
    k == 0 && component_type.def().flags.generated
}

/// Whether `fixLocation` holds a component of `component_type`: a
/// located type, or one drawn at its anchor.
fn located_or_anchored(component_type: ComponentType) -> bool {
    component_type.located() || component_type.anchor_props().is_some()
}

fn no_type(_: ComponentType) -> bool {
    false
}

fn is_graph(component_type: ComponentType) -> bool {
    component_type.graph_bounds().is_some()
}

/// Whether `source` is the constant `v`.
fn is_constant(source: &Source, v: f64) -> bool {
    matches!(source, Source::Leaf(Leaf::Const(c)) if *c == v)
}

/// Whether `source` is absent: nothing planned it yet.
pub(super) fn is_absent(source: &Source) -> bool {
    matches!(source, Source::Leaf(Leaf::Const(v)) if v.to_bits() == NO_VALUE.to_bits())
}

/// Planning, holds: what `fixed`, `fixLocation` and `fixAxes` make of an
/// element, its flags' values and the fact beside its plans of what they
/// hold. Reads the record of the element and those around it, never a
/// plan but its own (ADR 0029).
impl<'a> Planning<'a> {
    /// Plan element `e`'s flags (`fixed`, `fixLocation`) and what holds
    /// it, per row of [`HOLD_ATTRS`]: a flag that is a constant 1 holds it
    /// always, a constant 0 not at all, any other while its value is set;
    /// `fixAxes` by its own attribute, a literal or a reference.
    pub(super) fn plan_hold(&mut self, t: TemplateId, e: ElemId) -> Result<Hold> {
        self.plan_holds(t, e, false)
    }

    /// Plan the flags of clone `e` of a copy again, for where it sits: its
    /// plan is its original's, which takes them from where the original
    /// sits (INHERITANCE-1.7, #3843). One its original, `of`, writes keeps
    /// that plan, and so does a `disabled` an answer has a part in.
    pub(super) fn hold_where_it_sits(
        &mut self,
        t: TemplateId,
        e: ElemId,
        of: (TemplateId, ElemId),
    ) -> Result<()> {
        let row = self.rd.own_row(t, e);
        let component_type = row.component_type;
        let n_props = self.tables[t.index()].plans[e.index()].props.len();
        let mut again = false;
        for (k, name) in HOLD_PROPS.into_iter().enumerate() {
            let Some(pi) = component_type.hold_prop(k).filter(|&pi| pi < n_props) else {
                continue;
            };
            let writes = |row: &Elem| {
                let node = row.attr_node(self.rd.dast, name);
                node != NodeId::NONE && self.rd.dast.attr(node, name).is_some()
            };
            let original = self.rd.own_row(of.0, of.1);
            if writes(row) || writes(original) {
                continue;
            }
            // Its original is a copy whose source writes it: that comes
            // before what is around either (INHERITANCE-1.7).
            if original.copy.unlinked()
                && !original.cloned
                && let Some(p) = original.extend
                && self.referent_writes(of.0, p, name)
            {
                continue;
            }
            if k == DISABLED
                && (!component_type.takes_disabled()
                    || !component_type.disabled_is_flag()
                    || component_type.prop_index("closed").is_some()
                    || self.answer_disabled(t, e)?.is_some())
            {
                continue;
            }
            self.tables[t.index()].plans[e.index()].props[pi] = Source::absent();
            again = true;
        }
        if again {
            let outer = self.holding_of.replace(of);
            let hold = self.plan_holds(t, e, true);
            self.holding_of = outer;
            let hold = hold?;
            self.tables[t.index()].plans[e.index()].hold = hold;
        }
        Ok(())
    }

    /// The flag `name` that is an attribute of its own (`fixAxes`) as the
    /// source of element `e`, an extend or a copy that doesn't write it,
    /// has it (REFERENCES-1.5): a copy's, as its source writes it
    /// (INHERITANCE-1.7).
    fn source_s_flag(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let row = self.rd.own_row(t, e);
        let unlinked = row.copy.unlinked();
        let Some(p) = self.tables[t.index()].plans[e.index()]
            .extend
            .or(row.extend)
        else {
            return Ok(None);
        };
        if unlinked && let Some(written) = self.written_flag(t, p, name)? {
            return Ok(written);
        }
        let mut of = self.ar.refs[p.index()].clone();
        if of.names_nothing() || of.prop.is_some() || !of.entries.is_empty() {
            return Ok(None);
        }
        // One whose source is known to write none has none to read.
        if !self.a_source_writes(t, p, name) && !self.rd.dast.mentions_part(name) {
            return Ok(None);
        }
        of.display = RefDisplay::Prop(Box::new(of.display), name);
        let of = self.ar.push_ref(of);
        let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, of, name) else {
            return Ok(None);
        };
        self.ar.ref_mut(of).prop = Some(named);
        Ok(Some(Source::reference(of)))
    }

    /// Whether what `p` names writes attribute `name`, or a source it
    /// extends or copies does; one not known here counts as if it did.
    fn a_source_writes(&self, t: TemplateId, p: RefId, name: &str) -> bool {
        let (mut t, mut p) = (t, p);
        for _ in 0..32 {
            let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
                return true;
            };
            let row = self.rd.referent_row(rt, re);
            let node = row.attr_node(self.rd.dast, name);
            if node != NodeId::NONE && self.rd.dast.attr(node, name).is_some() {
                return true;
            }
            match row.extend {
                Some(q) => (t, p) = (rt, q),
                None => return false,
            }
        }
        true
    }

    /// What a graph's `fixAxes` spares of element `e`: all but its bounds
    /// and its scales, and the ports past the table its bounds are kept in
    /// (graph.fix-axes).
    fn all_but_bounds(&self, t: TemplateId, e: ElemId) -> Vec<u16> {
        const BOUNDS: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "xScale", "yScale"];
        let is_bound = |name: &str| BOUNDS.iter().any(|b| b.eq_ignore_ascii_case(name));
        let ty = self.rd.own_row(t, e).component_type;
        let given = self.planned.given.get(&(t, e)).into_iter().flatten();
        let kept = given.filter_map(|(id, port)| match id {
            GivenId::Attr(a, _) if is_bound(a.name()) => {
                Some(crate::compile::ir::HOLDS_PAST_TABLE | port.index() as u16)
            }
            _ => None,
        });
        (ty.prop_defs().iter().enumerate())
            .filter(|(_, d)| !is_bound(d.name))
            .map(|(i, _)| i as u16)
            .chain([crate::compile::ir::SPARES_PAST_TABLE])
            .chain(kept)
            .collect()
    }

    /// The port of element `e`'s `positionFromAnchor` kept as an echo, if
    /// one is planned.
    fn echoed_position(&self, t: TemplateId, e: ElemId) -> Option<Port> {
        let row = self.rd.own_row(t, e);
        let (op, _) = crate::components::derived::echoes_of(row.component_type)
            .find(|(_, d)| d.name == "positionFromAnchor")?;
        match row.node {
            NodeId::NONE => self.planned.clone_echoes.get(&(t, e, op)),
            node => self.planned.echoes.get(&(node, op)),
        }
        .copied()
    }

    /// Adds to `spares`, what `fixLocation` spares of element `e`, the
    /// ports past the table its props that are no location are made of
    /// (a cobweb's `numPoints` read from an input), so a change of one
    /// reaches what it reads (INHERITANCE-1.2, #5562).
    fn spare_what_it_reads(&self, t: TemplateId, e: ElemId, spares: &mut Vec<u16>) {
        let defs = self.rd.own_row(t, e).component_type.prop_defs();
        let props = &self.tables[t.index()].plans[e.index()].props;
        let mut next: Vec<usize> = (defs.iter().enumerate())
            .filter(|(_, d)| d.no_location)
            .map(|(pi, _)| pi)
            .collect();
        while let Some(pi) = next.pop() {
            let args = match props.get(pi) {
                Some(Source::Flow(Flow::Alias(arg))) => std::slice::from_ref(arg),
                Some(Source::Flow(Flow::Op(_, args))) => args,
                _ => continue,
            };
            for arg in args {
                if let Arg::Own(port) = arg
                    && port.index() >= defs.len()
                    && !spares.contains(&(port.index() as u16))
                {
                    spares.push(port.index() as u16);
                    next.push(port.index());
                }
            }
        }
    }

    /// [`Self::plan_hold`]; `again` keeps each flag already planned.
    pub(super) fn plan_holds(&mut self, t: TemplateId, e: ElemId, again: bool) -> Result<Hold> {
        let component_type = self.rd.own_row(t, e).component_type;
        let n_props = self.tables[t.index()].plans[e.index()].props.len();
        let mut by = Vec::new();
        // The hidden ports each flag is made of.
        let mut made: Vec<(usize, std::ops::Range<usize>)> = Vec::new();
        for row in HOLD_ATTRS {
            let holds = (row.holds)(component_type);
            if let Some(k) = row.prop {
                // A box has no props.
                let Some(pi) = component_type.hold_prop(k).filter(|&pi| pi < n_props) else {
                    continue;
                };
                // `disabled` is an attribute only of what a reader works
                // and of what holds it (INHERITANCE-1.4): elsewhere it is
                // not read, so the unread check refuses it (ADR 0021),
                // and the flag is off.
                // A graphical's holds nothing and takes nobody's: a value
                // of its own a request sets where a reference names the
                // flag (a bound input), held as the rest of it is (ADR
                // 0122, addendum).
                if k == DISABLED && component_type.disabled_holds_nothing() {
                    self.tables[t.index()].plans[e.index()].props[pi] = if self.flags_named[k] {
                        Source::given(0.0)
                    } else {
                        Source::constant(0.0)
                    };
                    continue;
                }
                // A type with a `disabled` of its own plans it itself.
                if k == DISABLED
                    && (!component_type.takes_disabled() || !component_type.disabled_is_flag())
                {
                    self.tables[t.index()].plans[e.index()].props[pi] = Source::constant(0.0);
                    continue;
                }
                let before = self.tables[t.index()].plans[e.index()].props.len();
                let planned = &self.tables[t.index()].plans[e.index()].props[pi];
                let flag = if again && !is_absent(planned) {
                    planned.clone()
                } else {
                    self.plan_hold_flag(t, e, k, pi)?
                };
                let flag = if k == DISABLED && !again {
                    self.disabled_closed(t, e, component_type, flag)?
                } else {
                    flag
                };
                let after = self.tables[t.index()].plans[e.index()].props.len();
                // Most flags are made of none.
                if after > before {
                    made.push((pi, before..after));
                }
                let held = match &flag {
                    _ if !holds => None,
                    f if is_constant(f, 0.0) => None,
                    f if is_constant(f, 1.0) => Some(HoldFlag::Always),
                    // A reference holds while what it names is set, as
                    // it held before it was a value (ADR 0022).
                    Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => Some(HoldFlag::Ref(*p)),
                    _ => Some(HoldFlag::Own(Port::table(pi))),
                };
                self.tables[t.index()].plans[e.index()].props[pi] = flag;
                if let Some(flag) = held {
                    let mut spares = spares(component_type, k);
                    // Where it is from its anchor, not written: an echo
                    // past the table (INHERITANCE-1.2).
                    if spares.contains(&crate::compile::ir::SPARES_PAST_TABLE)
                        && let Some(port) = self.echoed_position(t, e)
                    {
                        spares.push(crate::compile::ir::HOLDS_PAST_TABLE | port.index() as u16);
                    }
                    if k == 1 {
                        self.spare_what_it_reads(t, e, &mut spares);
                    }
                    by.push(HoldBy { flag, spares });
                }
                continue;
            }
            // An attribute that is the element's own and does not hold it
            // is not looked up, so the unread check refuses it (ADR 0021).
            if !holds {
                continue;
            }
            // One the original of a clone writes is as it is planned there
            // (INHERITANCE-1.7).
            if again
                && let Some((ot, oe)) = self.holding_of
                && let node = self.rd.own_row(ot, oe).attr_node(self.rd.dast, row.name)
                && node != NodeId::NONE
                && self.rd.dast.attr(node, row.name).is_some()
                && let Some(pi) = (component_type.prop_index(row.name)).filter(|&pi| pi < n_props)
            {
                let planned = &self.tables[t.index()].plans[e.index()].props[pi];
                let flag = match planned {
                    f if is_constant(f, 0.0) => continue,
                    f if is_constant(f, 1.0) => HoldFlag::Always,
                    _ => HoldFlag::Own(Port::table(pi)),
                };
                let spares = self.all_but_bounds(t, e);
                by.push(HoldBy { flag, spares });
                continue;
            }
            let flag = match self.rd.nearest_attr(t, e, row.name, row.inherited) {
                // An expression is a condition (ATTRIBUTES-1.3), through
                // hidden ports after the element's.
                Some(giver)
                    if (giver.t, giver.e) == (t, e) && self.is_flag_condition(giver.attr) =>
                {
                    let scope = self.rd.own_row(t, e).name_scope;
                    let n_ports = self.tables[t.index()].plans[e.index()].props.len();
                    let nodes = self.rd.dast.attr_children(giver.attr);
                    let (port, made) =
                        self.plan_condition_after(t, scope, component_type, n_ports, nodes)?;
                    self.tables[t.index()].plans[e.index()].props.extend(made);
                    Some(Source::own(port))
                }
                Some(giver) => Some(self.giver_flag(giver, row.name)?),
                None => self.source_s_flag(t, e, row.name)?,
            };
            // One the source names, with no value from elsewhere, is a value
            // of its own, which an input bound to it writes (#4076).
            let flag = match flag {
                None if self.rd.dast.mentions_part(row.name) => Some(0.0),
                Some(Source::Leaf(Leaf::Const(v))) if self.rd.dast.mentions_part(row.name) => {
                    Some(v)
                }
                _ => None,
            }
            .map(|v| {
                Source::Flow(Flow::Alias(self.hidden_given_flag(
                    t,
                    e,
                    row.name,
                    Source::given(v),
                )))
            })
            .or(flag);
            // A type with a prop of the attribute's name (a graph's
            // `fixAxes`) holds the flag as a value too, set while it or
            // the element's `fixed` is (ADR 0100).
            if let Some(pi) = component_type
                .prop_index(row.name)
                .filter(|&pi| pi < n_props)
            {
                let own = flag.clone().unwrap_or_else(|| Source::constant(0.0));
                let fixed = component_type.hold_prop(0).map(Port::table);
                self.tables[t.index()].plans[e.index()].props[pi] = match (as_arg(&own), fixed) {
                    (Some(a), Some(f)) => Source::Flow(Flow::op(OpSpec::Max, vec![a, Arg::Own(f)])),
                    _ => own,
                };
            }
            let Some(flag) = flag else {
                continue;
            };
            let flag = match flag {
                f if is_constant(&f, 0.0) => continue,
                f if is_constant(&f, 1.0) => HoldFlag::Always,
                Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => HoldFlag::Ref(p),
                Source::Flow(Flow::Alias(Arg::Own(port))) => HoldFlag::Own(port),
                _ => unreachable!("a giver's flag is a constant or a reference"),
            };
            let spares = self.all_but_bounds(t, e);
            by.push(HoldBy { flag, spares });
        }
        // A prop that takes no change is held always, whatever holds the
        // rest (ATTRIBUTES, Tier 3, #5337), where a reference names one: a
        // hold on every math is memory for nothing where none does.
        let defs = component_type.prop_defs();
        if self.unchanging_named
            && defs
                .iter()
                .enumerate()
                .any(|(pi, d)| d.takes_no_change && pi < n_props)
        {
            let spares = (defs.iter().enumerate())
                .filter(|(_, d)| !d.takes_no_change)
                .map(|(i, _)| i as u16)
                .chain([crate::compile::ir::SPARES_PAST_TABLE])
                .collect();
            by.push(HoldBy {
                flag: HoldFlag::Always,
                spares,
            });
        }
        // What spares a flag spares the ports it is made of, so what fixed
        // an element can release it.
        for by in &mut by {
            for (pi, ports) in &made {
                if by.spares.contains(&(*pi as u16)) {
                    by.spares.extend(ports.clone().map(|port| port as u16));
                }
            }
        }
        Ok(Hold(by))
    }

    /// The value of flag `k` of [`HOLD_PROPS`] for element `e`, at its
    /// table port `pi` (ADR 0087): its own attribute; else the nearest
    /// container's, or the referent's of a copy (`extend`), or, given by
    /// both, the container's unless it is a literal false (the referent's
    /// then), and the larger of the two when it is a reference, as the
    /// current core's `contextAttribute.js` takes either, but for a
    /// component inside a copied one (a clone), whose container's decides;
    /// else a value of
    /// its own, 0 to start, which a request may set when the source names
    /// the flag anywhere (else a constant). A reference to the flag itself
    /// (`<booleanInput extend="$P.fixed"/>`) is no copy of its holder.
    fn plan_hold_flag(&mut self, t: TemplateId, e: ElemId, k: usize, pi: usize) -> Result<Source> {
        let name = HOLD_PROPS[k];
        let row = self.rd.own_row(t, e);
        let (extend, cloned, copy) = (row.extend, row.cloned, row.copy);
        // A cell that holds a place's text (`place_text_shape`) takes no
        // flag from the place, which has none: what is typed into it
        // reaches the place, and is held where it lands (ADR 0134).
        let extend = extend.filter(|_| !self.place_texts.contains_key(&(t, e)));
        // One made again from its DoenetML (a collect or a conditional in a
        // copied container) reads its source's attribute.
        let node = row.attr_node(self.rd.dast, name);
        let unlinked = copy.unlinked();
        if node != NodeId::NONE
            && let Some(attr) = self.rd.dast.attr(node, name)
        {
            // An expression is a condition (ATTRIBUTES-1.3, ADR 0113), through
            // hidden ports after the element's.
            if self.is_flag_condition(attr) {
                // An answer's extend, made whole from its referent, has none:
                // its source's flag was taken in silence.
                if row.component_type.prop_index("creditAchieved").is_some()
                    && self.tables[t.index()].plans[e.index()].list == ListLen::AsReferent
                {
                    return Err(Error::Unsupported(format!(
                        "'{name}' written as an expression on an extend of a <{}>: write a <boolean> of it and refer to that",
                        row.component_type.tag()
                    )));
                }
                let scope = row.name_scope;
                let component_type = row.component_type;
                let n_ports = self.tables[t.index()].plans[e.index()].props.len();
                let nodes = self.rd.dast.attr_children(attr);
                let (port, made) =
                    self.plan_condition_after(t, scope, component_type, n_ports, nodes)?;
                self.tables[t.index()].plans[e.index()].props.extend(made);
                return Ok(Source::own(port));
            }
            let own = Giver {
                t,
                e,
                row,
                attr,
                hops: 0,
                case: None,
            };
            let own = self.giver_flag(own, name)?;
            // A copy built whole from its referent (a bare extend of a
            // type with a list) has no port of its own for a literal to
            // set: it holds it as a constant (#4557).
            let own = match own {
                Source::Leaf(Leaf::Given(v, _))
                    if self.tables[t.index()].plans[e.index()].list == ListLen::AsReferent =>
                {
                    Source::constant(v)
                }
                own => own,
            };
            // A reference is fixed when its source is: `false` written on
            // it can't unfix a fixed source (INHERITANCE-1.6). A copy's
            // own decides (INHERITANCE-1.7), and so does a `disabled`
            // written on an extend (INHERITANCE-1.5).
            let referent = self.tables[t.index()].plans[e.index()].extend.or(extend);
            if let Some(p) = referent.filter(|_| !unlinked && !cloned && k != DISABLED)
                && !is_constant(&own, 1.0)
                && let Some(of_referent) =
                    self.referent_flag(t, p, name, row.component_type.is_graphical())?
            {
                let of_referent = self.op_as_port(t, e, of_referent);
                if is_constant(&own, 0.0) {
                    return Ok(of_referent);
                }
                // A named literal is a value of its own a change sets, and a
                // reload restores (INHERITANCE-1.1, ATTRIBUTES-2.4): a hidden
                // port saved by the attribute's name, still under its
                // source's (INHERITANCE-1.6).
                let own = match own {
                    Source::Leaf(Leaf::Given(_, _)) => {
                        Some(self.hidden_given_flag(t, e, name, own))
                    }
                    _ => as_arg(&own),
                };
                return Ok(match (own, as_arg(&of_referent)) {
                    (Some(a), Some(b)) => Source::Flow(Flow::op(OpSpec::Max, vec![a, b])),
                    (Some(a), None) => Source::Flow(Flow::Alias(a)),
                    (None, _) => unreachable!("a literal flag is an argument"),
                });
            }
            return Ok(own);
        }
        // An input in an answer that stops at a limit of its own is not
        // disabled as its source, in the answer's, is: only while that
        // answer is (`disabled_closed`, #3221).
        if k == DISABLED
            && cloned
            && let Some(p) = extend
            && let Some((at, ae)) = self.answer_around(t, e)
            && self.attempts_elsewhere(at, ae).is_some()
            && let Some((rt, re)) = self.rd.static_target(&self.ar, t, p)
            && self.setting_node(rt, re, name).is_none()
        {
            return Ok(Source::constant(0.0));
        }
        let copied = self
            .copy_giving_flag(t, e, name)
            .and_then(|(at, ae, hops)| self.container_flag(at, ae, hops, name))
            .map(Source::reference);
        let handed_down = match copied {
            None => match self.named_giver(t, e, k) {
                Some((at, ae, hops)) => {
                    (self.container_flag(at, ae, hops, name)).map(Source::reference)
                }
                None => None,
            },
            Some(_) => None,
        };
        let around = match (
            copied.or(handed_down),
            self.rd.nearest_attr(t, e, name, true),
        ) {
            (Some(flag), _) => Some(flag),
            (None, Some(giver)) => Some(self.giver_flag(giver, name)?),
            (None, None) => None,
        };
        let planned = &self.tables[t.index()].plans[e.index()];
        let given = planned.props[pi].clone();
        let referent = planned.extend.or(extend);
        let of_referent = match referent {
            _ if !is_absent(&given) => Some(given),
            // A copy (`copy="$P"`) takes what its source writes, nothing
            // from where the source sits (INHERITANCE-1.7): a point fixed
            // only by its graph gives a copy that drags.
            // A copy of a prop is a new value, with no flag from its holder:
            // only where it sits fixes it (#4994).
            Some(p) if unlinked && self.names_a_prop(p) && !(cloned && self.holds_an_extend()) => {
                None
            }
            Some(p) if unlinked && !self.names_a_prop(p) => match self.written_flag(t, p, name)? {
                // One whose original is an extend is fixed by where its
                // source sits too (INHERITANCE-1.6).
                Some(None) if cloned => self.extended_source_flag(t, e, referent, name)?,
                Some(written) => written,
                // What a tag generates is a value written in the copy's
                // place (COPIES-1.5), which nothing generated: its own flag
                // (#3792, #3803).
                None if self.copies_generated(t, p, k) => Some(Source::given(0.0)),
                None => self.referent_flag(t, p, name, row.component_type.is_graphical())?,
            },
            Some(p) => self.referent_flag(t, p, name, row.component_type.is_graphical())?,
            None => None,
        };
        let of_referent = of_referent.map(|r| self.op_as_port(t, e, r));
        // A copy is a new component with a flag of its own (ATTRIBUTES-2.4):
        // what its source writes, a literal or a reference that stays live
        // (LISTS-1.4), else a value of its own, which a copy with state
        // starts at the source's.
        let of_referent = match (of_referent, referent) {
            (Some(Source::Flow(Flow::Alias(arg))), Some(p))
                if copy.unlinked()
                    && !(cloned && self.holds_an_extend())
                    && !self.copied_source_writes(t, p, name) =>
            {
                Some(match copy {
                    CopyKind::CopyWithState => Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg))),
                    _ => Source::given(0.0),
                })
            }
            (other, _) => other,
        };
        // What a copy's source writes, through the extends it stands on,
        // is the copy's, ahead of its container's (INHERITANCE-1.7).
        let source_writes = !cloned
            && copy.unlinked()
            && referent.is_some_and(|p| self.copied_source_writes(t, p, name));
        // A copy built whole from its referent has no value of its own for a
        // container's literal to start: a constant (#4557, #4746).
        let around = match around {
            Some(Source::Leaf(Leaf::Given(v, _)))
                if self.tables[t.index()].plans[e.index()].list == ListLen::AsReferent =>
            {
                Some(Source::constant(v))
            }
            around => around,
        };
        Ok(match (around, of_referent) {
            // A change to its own is its own from then on (INHERITANCE-1.5):
            // a value that holds none until then.
            (Some(c @ Source::Flow(_)), None) if self.is_among(t, e, &self.flag_holders[k]) => {
                let own = self.hidden_given_flag(t, e, name, Source::given(f64::NAN));
                let component_type = self.rd.own_row(t, e).component_type;
                let c = self.flag_arg(t, e, component_type, c);
                Source::Flow(Flow::op(OpSpec::NanTo, vec![own, c]))
            }
            (Some(c), None) => c,
            // A component inside a copied one sits in the copy in place of
            // its original: what the copy sets decides, its original's
            // only where nothing does. One inside an extend is fixed while
            // its original is, as an extend of it is (INHERITANCE-1.6,
            // #3204).
            // A `disabled` its original writes is its own, ahead of them.
            (Some(_), Some(r))
                if cloned
                    && k == DISABLED
                    && referent.is_some_and(|p| self.original_writes(t, p, name)) =>
            {
                r
            }
            // One whose original is an extend is fixed while that
            // extend's source is, whatever the copy writes
            // (INHERITANCE-1.6, #4996).
            (Some(c), Some(_)) if cloned && unlinked && k != DISABLED => {
                match self.extended_source_flag(t, e, referent, name)? {
                    Some(src) if !is_constant(&src, 0.0) => {
                        if is_constant(&c, 0.0) || is_constant(&src, 1.0) {
                            src
                        } else if is_constant(&c, 1.0) {
                            c
                        } else {
                            // A literal is a value of its own a change sets
                            // (INHERITANCE-1.1), still under the source's.
                            let ca = match c {
                                Source::Leaf(Leaf::Given(_, _)) => {
                                    Some(self.hidden_given_flag(t, e, name, c.clone()))
                                }
                                _ => as_arg(&c),
                            };
                            let src = self.op_as_port(t, e, src);
                            match (ca, as_arg(&src)) {
                                (Some(ca), Some(sa)) => {
                                    Source::Flow(Flow::op(OpSpec::Max, vec![ca, sa]))
                                }
                                _ => c,
                            }
                        }
                    }
                    _ => c,
                }
            }
            (Some(c), Some(_)) if cloned && (unlinked || k == DISABLED) => c,
            (Some(_), Some(r)) if source_writes => r,
            (None, Some(r)) => r,
            (Some(Source::Leaf(Leaf::Const(v) | Leaf::Given(v, _))), Some(r)) if v == 0.0 => r,
            (Some(c), Some(r)) => match (as_arg(&c), as_arg(&r)) {
                (Some(ca), Some(ra)) if !is_constant(&c, 1.0) => {
                    Source::Flow(Flow::op(OpSpec::Max, vec![ca, ra]))
                }
                _ => c,
            },
            (None, None) if self.flags_named[k] => Source::given(0.0),
            (None, None) => Source::constant(0.0),
        })
    }

    /// The container of element `e` that hands flag `k` of [`HOLD_PROPS`]
    /// down to it, and how many repeats and choices around, where a
    /// reference names that container's flag, which a write may then change
    /// for all inside (INHERITANCE-1.5): the nearest that writes it or is so
    /// named. None where the nearest that writes it isn't named, whose flag
    /// no write changes.
    fn named_giver(&self, t: TemplateId, e: ElemId, k: usize) -> Option<(TemplateId, ElemId, u32)> {
        if self.flag_holders[k].is_empty() {
            return None;
        }
        let writer = self.rd.nearest_attr(t, e, HOLD_PROPS[k], true);
        let writes = |at: (TemplateId, ElemId), by_case: bool| {
            (writer.as_ref()).is_some_and(|w| w.case.is_some() == by_case && (w.t, w.e) == at)
        };
        // One that writes it itself has its own, which no container's
        // write reaches; so has a clone whose original writes it
        // (INHERITANCE-1.7).
        let own = self.rd.own_row(t, e);
        let node = own.attr_node(self.rd.dast, HOLD_PROPS[k]);
        if (node != NodeId::NONE && self.rd.dast.attr(node, HOLD_PROPS[k]).is_some())
            || (own.cloned)
                && (self.tables[t.index()].plans[e.index()]
                    .extend
                    .or(own.extend))
                .is_some_and(|p| self.original_writes(t, p, HOLD_PROPS[k]))
        {
            return None;
        }
        let (mut at, mut hops) = ((t, e), 0);
        loop {
            let (up, ue, row) = self.rd.enclosing_row(at.0, at.1)?;
            // A `<case>`'s, written on no element.
            if up != at.0 && writes((up, ue), true) {
                return None;
            }
            hops += u32::from(up != at.0);
            at = (up, ue);
            let holds = k != DISABLED || row.component_type.takes_disabled();
            if holds && self.is_among(up, ue, &self.flag_holders[k]) {
                return Some((up, ue, hops));
            }
            if writes(at, false) {
                return None;
            }
        }
    }

    /// The nearest copy (`copy="$g"`) around element `e` whose source
    /// writes flag `name` where nothing from `e` up to the copy does, and
    /// how many templates up it is: its own flag, which its source's makes,
    /// is what it gives `e` (INHERITANCE-1.7, #3843). An extend gives its
    /// `disabled` so too, a source's own (INHERITANCE-1.5, 2.4); what is in
    /// one is fixed as its original is.
    fn copy_giving_flag(
        &self,
        t: TemplateId,
        e: ElemId,
        name: &str,
    ) -> Option<(TemplateId, ElemId, u32)> {
        let (mut at, mut ae) = (t, e);
        let mut hops = 0;
        loop {
            let (up, ue, row) = self.rd.enclosing_row(at, ae)?;
            hops += u32::from(up != at);
            (at, ae) = (up, ue);
            let node = row.attr_node(self.rd.dast, name);
            if node != NodeId::NONE && self.rd.dast.attr(node, name).is_some() {
                return None;
            }
            let Some(from) = row.extend.filter(|_| {
                row.copy.unlinked()
                    || (name == HOLD_PROPS[DISABLED] && !row.component_type.reader_works())
            }) else {
                continue;
            };
            if row.component_type.prop_index(name).is_some() && self.referent_writes(at, from, name)
            {
                return Some((at, ae, hops));
            }
        }
    }

    /// A reference to flag `name` of container `e` of template `t`, read
    /// from `hops` templates inside it.
    pub(super) fn container_flag(
        &mut self,
        t: TemplateId,
        e: ElemId,
        hops: u32,
        name: &'static str,
    ) -> Option<RefId> {
        let row = self.rd.own_row(t, e);
        let (node, tag) = (row.attr_node(self.rd.dast, name), row.component_type.tag());
        let p = self.ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Elem(e)],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Spelled(format!("<{tag}>.{name}").into()),
            node,
        });
        let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, p, name) else {
            return None;
        };
        let plan = self.ar.ref_mut(p);
        plan.prop = Some(named);
        plan.hops += hops;
        Some(p)
    }

    /// Element `e`'s own flag `name`, a given `source`, in a hidden port
    /// after its planned ones, saved as the attribute's given leaf is: the
    /// argument that reads it.
    /// `source`, an operator, as a hidden port of element `e` after its
    /// own, so that it is an argument a flag's [`OpSpec::Max`] can take;
    /// any other source as it is.
    fn op_as_port(&mut self, t: TemplateId, e: ElemId, source: Source) -> Source {
        if !matches!(source, Source::Flow(Flow::Op(..))) {
            return source;
        }
        // That of the entry an index names now, which no change reaches back
        // through (#4998).
        let chosen = matches!(&source, Source::Flow(Flow::Op(op, _))
            if matches!(**op, OpSpec::Vec(VecOp::Choose { .. })));
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.props.push(source);
        let port = Port::table(plan.props.len() - 1);
        if chosen {
            plan.props.push(read_only_if(true, Source::own(port)));
            return Source::own(Port::table(plan.props.len() - 1));
        }
        Source::own(port)
    }

    pub(super) fn hidden_given_flag(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &'static str,
        source: Source,
    ) -> Arg {
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.props.push(source);
        let port = Port::table(plan.props.len() - 1);
        self.planned
            .given
            .entry((t, e))
            .or_default()
            .insert(GivenId::Attr(Attr::declared(name, u8::MAX), 0), port);
        Arg::Own(port)
    }

    /// Flag `name` as the element `p` names writes it, for a copy of it
    /// planned from template `t`: `Some(None)` when it writes none, the
    /// flag it writes when it does. None where that is not known here (a
    /// referent in another template, or what `p` names is no element),
    /// for [`Self::referent_flag`] to decide.
    fn written_flag(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
    ) -> Result<Option<Option<Source>>> {
        self.written_flag_at(t, p, name, 0)
    }

    /// [`Self::written_flag`], `depth` extends deep.
    fn written_flag_at(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
        depth: u32,
    ) -> Result<Option<Option<Source>>> {
        let plan = &self.ar.refs[p.index()];
        if plan.names_nothing() || plan.names_a_flag() || plan.hops != 0 {
            return Ok(None);
        }
        let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
            return Ok(None);
        };
        if rt != t {
            return Ok(None);
        }
        let row = self.rd.referent_row(rt, re);
        if row.node == NodeId::NONE {
            // What a clone's original writes is the clone's, where it is a
            // value and not one read where the original stands.
            let Some(q) = row.extend.filter(|_| row.cloned && depth < 16) else {
                return Ok(None);
            };
            let written = self.written_flag_at(rt, q, name, depth + 1)?;
            return Ok(written.filter(|f| !matches!(f, Some(Source::Flow(_)))));
        }
        if let Some(q) = row.extend {
            // An extend that writes none takes what its source writes
            // (INHERITANCE-1.5), which a copy of it takes as written, not
            // a change to it (COPIES-1.4, #5000).
            let writes = self.rd.dast.attr_peek(row.node, name).is_some();
            // So does a copy of a component, which writes its source again
            // (INHERITANCE-1.7).
            let whole = !row.copy.unlinked() || self.copies_whole(q);
            if writes || row.cloned || !whole || depth >= 16 {
                return Ok(None);
            }
            return self.written_flag_at(rt, q, name, depth + 1);
        }
        let Some(attr) = self.rd.dast.attr(row.node, name) else {
            return Ok(Some(None));
        };
        if self.is_flag_condition(attr) {
            return Ok(None);
        }
        let giver = Giver {
            t: rt,
            e: re,
            row,
            attr,
            hops: 0,
            case: None,
        };
        Ok(Some(Some(self.giver_flag(giver, name)?)))
    }

    /// Flag `name` of what `p` names, the referent of a copy: its flag of
    /// the same name; of an entry, an item or a pick (`$l[2]`, `$pl[1].x`),
    /// the flag of what holds it, as a list's entries are held as the list
    /// is. None when `p` names the flag itself, or no element whose type
    /// has it.
    fn referent_flag(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
        graphical: bool,
    ) -> Result<Option<Source>> {
        let plan = &self.ar.refs[p.index()];
        if plan.names_nothing() || plan.names_a_flag() {
            return Ok(None);
        }
        // An extend of a prop (`extend="$m.value"`) holds the value, not
        // the component: its flag is its holder's as the source decides
        // it, which no change through it reaches (ATTRIBUTES-2.4).
        let of_prop = plan.prop.is_some() && plan.entries.is_empty();
        // What holds an entry, an item or a pick.
        let mut flag = self.ar.refs[p.index()].clone();
        let entry = !flag.entries.is_empty();
        flag.entries.clear();
        flag.prop = None;
        // An entry of a list over a value is an iteration of it, held as
        // the list is too.
        let item = (0..flag.steps.len()).find(|&i| match flag.steps[i] {
            Step::Item(..) => true,
            Step::Iter(_) => {
                let mut list = flag.clone();
                list.steps.truncate(i);
                let list = self.ar.push_ref(list);
                self.rd
                    .static_target(&self.ar, t, list)
                    .is_some_and(|(lt, le)| self.rd.own_row(lt, le).component_type.is_over_value())
            }
            _ => false,
        });
        if let Some(i) = item {
            flag.steps.truncate(i);
        }
        flag.display = RefDisplay::Prop(Box::new(flag.display), name);
        let holder = self.ar.push_ref(flag);
        // The flag of what an entry by a literal index is held as, below,
        // takes no change through the tag made from it (#4998).
        // An entry of a list an author writes, by a literal index, that is
        // a component written in it (`$ml[1]` of `<list><math
        // fixed>a</math>…`): held as that component is, whatever its type
        // (INHERITANCE-1.6, #3844).
        if !of_prop
            && self.flag_given(name)
            && let Some((list, k)) = self.entry_by_literal(p)
            && let Some(own) = self.written_entry_ref(t, list, k, 0)
            && let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, own, name)
        {
            self.ar.ref_mut(own).prop = Some(named);
            return Ok(Some(read_only_if(true, Source::reference(own))));
        }
        // An entry of a list an author writes, by a literal index, that is
        // a reference written in it (`$l[1]` of `<list>$P.x $seq[1]
        // $ml[2]</list>`): held as that reference holds what it names
        // (INHERITANCE-1.6, #3844).
        if !of_prop
            && self.flag_given(name)
            && self.entry_flag_depth < 8
            && let Some((list, k)) = self.entry_by_literal(p)
            && let Some(q) = self.written_entry_reference(t, list, k, name)
        {
            self.entry_flag_depth += 1;
            let flag = self.referent_flag(t, q, name, graphical);
            self.entry_flag_depth -= 1;
            if let Some(flag) = flag? {
                return Ok(Some(read_only_if(true, flag)));
            }
        }
        // An entry of a sort or a shuffle by a literal index (`$s[1]`):
        // held as the operand its order puts there is, which only the run
        // decides, so its row's flag, which the build makes that operand's
        // (INHERITANCE-1.6, #3844, #2982).
        if !of_prop
            && self.flag_given(name)
            && let Some((list, k)) = self.entry_by_literal(p)
            && let Some((lt, le)) = self.rd.static_target(&self.ar, t, list)
            && (self.rd.own_row(lt, le).component_type)
                .resolve_prop("componentOrder")
                .is_some()
            && self.rd.orders_single_operands(&mut self.ar, lt, le)
            && let Some(prop) = (self.rd.sorted_rows_type(&mut self.ar, lt, le))
                .and_then(|ty| RefProp::named(ty, name))
        {
            let mut row = self.ar.refs[list.index()].clone();
            row.steps
                .push(Step::Item(Collection::Items, IndexPlan::constant(k)));
            row.prop = Some(prop);
            row.display = RefDisplay::Prop(Box::new(row.display), name);
            let row = self.ar.push_ref(row);
            return Ok(Some(read_only_if(true, Source::reference(row))));
        }
        // An entry of a sort or a shuffle of one list named whole whose
        // entries are no components of their own (`<sort>$nl</sort>` of
        // `<list fixed>1 2</list>`): held as that list holds its entries, by
        // its own flag (INHERITANCE-1.6, #3844).
        if !of_prop
            && self.flag_given(name)
            && let Some((list, _)) = self.entry_by_literal(p)
            && let Some((lt, le)) = self.rd.static_target(&self.ar, t, list)
            && (self.rd.own_row(lt, le).component_type)
                .resolve_prop("componentOrder")
                .is_some()
            && let Some(q) = self.sole_list_operand(t, lt, le)
            && let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, q, name)
        {
            self.ar.ref_mut(q).prop = Some(named);
            return Ok(Some(read_only_if(true, Source::reference(q))));
        }
        // An entry by an index a value gives (`$l[$i]`): held as the one it
        // names now is (#3844).
        if !of_prop
            && self.flag_given(name)
            && self.entry_flag_depth < 8
            && let Some(flag) = self.picked_entry_flag(t, p, name, graphical)
        {
            return Ok(Some(flag));
        }
        // A collect's entry (`$cv[1]`) is a component of its own, held as
        // its source plans it, not as the collect is, for what a graph
        // draws as one a reader can't drag (#3292).
        // So is an entry of a list of components (`$pl[1]`, a point
        // written in it), held as written on it (#3844).
        let whole = self.ar.refs[p.index()].clone();
        let component_item = whole
            .steps
            .iter()
            .any(|s| matches!(s, Step::Item(Collection::Items | Collection::ListPoints, _)))
            && self
                .rd
                .static_target(&self.ar, t, holder)
                .is_some_and(|(ht, he)| {
                    let row = self.rd.own_row(ht, he);
                    let mut written = row.children.iter().filter(|c| match c {
                        Child::Text(s) => !self.rd.dast.strings.get(*s).trim().is_empty(),
                        _ => true,
                    });
                    let mut any = false;
                    written.all(|c| {
                        any = true;
                        matches!(*c, Child::Elem(x)
                        if self.rd.own_row(ht, x).node != NodeId::NONE
                            && self.rd.own_row(ht, x).component_type.is_graphical())
                    }) && any
                });
        // What a collect gathers is held as its source is, or as the collect
        // is, whatever its type (`collect_flags`).
        let gathered = matches!(
            whole.steps.last(),
            Some(Step::Item(Collection::Gathered, _))
        ) && whole.entries.is_empty()
            && !of_prop
            && self.rd.dast.writes_attr(name);
        if (graphical || gathered)
            && (!whole.entries.is_empty()
                || whole.steps.iter().any(|s| matches!(s, Step::Item(..))))
            && (component_item
                || gathered
                || self
                    .rd
                    .static_target(&self.ar, t, holder)
                    .is_some_and(|(ht, he)| {
                        self.rd.own_row(ht, he).component_type.gathers_components()
                    }))
        {
            let mut own = whole.clone();
            own.prop = None;
            own.display = RefDisplay::Prop(Box::new(own.display), name);
            let own = self.ar.push_ref(own);
            if let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, own, name) {
                self.ar.ref_mut(own).prop = Some(named);
                return Ok(Some(read_only_if(entry, Source::reference(own))));
            }
        }
        // A prop of a component a collect gathers or a list holds
        // (`<text extend="$c[1]"/>`, `<math extend="$pl[1]"/>`,
        // `$pl[1].x`): held as that component is, not as the collect or
        // the list is (INHERITANCE-1.6, #3844).
        // Only where the source writes or names the flag somewhere: else
        // every component's is its default, as the holder's is.
        if of_prop
            && self.flag_given(name)
            && whole.steps.iter().any(|s| {
                matches!(
                    s,
                    Step::Item(
                        Collection::Gathered | Collection::Items | Collection::ListPoints,
                        _
                    )
                )
            })
        {
            let mut own = whole.clone();
            own.prop = None;
            own.then = None;
            own.display = RefDisplay::Prop(Box::new(own.display), name);
            let own = self.ar.push_ref(own);
            if let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, own, name) {
                self.ar.ref_mut(own).prop = Some(named);
                return Ok(Some(Source::reference(own)));
            }
        }
        // A referent whose flag the source decides is that constant: no
        // read, and no hold a constant would not make.
        let k = HOLD_PROPS.iter().position(|&n| n == name).expect("a flag");
        if let Some((rt, re)) = self.rd.static_target(&self.ar, t, holder) {
            // An entry a tag generates is fixed unless `false` is written
            // on the tag or a container of it (INHERITANCE-2.3), though
            // the tag's own flag is its own (LISTS-2.3).
            if (entry || item.is_some()) && self.generated_entries(rt, re, k) {
                return Ok(Some(Source::constant(1.0)));
            }
            // So is the value of an iteration of a repeat over a sequence it
            // makes (`<repeatForSequence valueName="i">`): an extend of
            // `$i` is fixed, unless `fixed` is written on the repeat or
            // around it (INHERITANCE-2.3, #4999).
            if k == 0
                && self.rd.own_row(rt, re).is_iteration_value()
                && let Some((ot, oe)) = self.rd.outlined_parent(rt)
                && (self.rd.own_row(ot, oe).component_type.def().tags)
                    .contains(&"repeatForSequence")
                && self.rd.nearest_attr(ot, oe, HOLD_PROPS[0], true).is_none()
            {
                return Ok(Some(Source::constant(1.0)));
            }
            if let Some(v) = self.static_flag(rt, re, k, 0) {
                return Ok(Some(Source::constant(v)));
            }
        }
        // An extend of another type (`<number extend="$m"/>`) reads the
        // source's value, but names the source: its flag is the source's,
        // which a change through it reaches (ATTRIBUTES-2.4, #4997). An
        // input's value is a property of the input: refused.
        let names_source = of_prop
            && whole.node != NodeId::NONE
            && self.rd.dast.macro_path(whole.node).len() == 1
            && (self.rd.static_target(&self.ar, t, holder))
                .is_some_and(|(rt, re)| !self.rd.own_row(rt, re).component_type.is_input());
        let written_prop = of_prop && !names_source;
        if written_prop {
            // One a request may set (the source names it): what the
            // literals on the holder and around it give, as the load gives
            // it (INHERITANCE-1.5, 1.6), a constant no change through it
            // reaches.
            let at_load = (self.rd.static_target(&self.ar, t, holder))
                .and_then(|(rt, re)| self.static_flag_as(rt, re, k, 0, true));
            return Ok(Some(Source::constant(at_load.unwrap_or(0.0))));
        }
        let Ok(Some(named)) = self.rd.prop_named(&self.ar, t, holder, name) else {
            return Ok(None);
        };
        self.ar.ref_mut(holder).prop = Some(named);
        Ok(Some(read_only_if(
            entry || item.is_some(),
            Source::reference(holder),
        )))
    }

    /// A reference to the component written as entry `k` (from 1) of the
    /// list `holder` names ([`Self::written_entry`]), or of the list it
    /// stands for: one that extends a list and writes no content of its
    /// own (`<list extend="$pl"/>`), one whose content is a reference to
    /// a list (`<list>$pl</list>`), or one whose content is references
    /// each to an entry of a list (`<list>$pl[1] $pl[2]</list>`), followed
    /// to the component written there (INHERITANCE-1.6, #3844). `depth`
    /// lists deep.
    pub(super) fn written_entry_ref(
        &mut self,
        t: TemplateId,
        holder: RefId,
        k: i64,
        depth: u32,
    ) -> Option<RefId> {
        if let Some(x) = self.written_entry(t, holder, k) {
            let mut own = self.ar.refs[holder.index()].clone();
            own.steps.push(Step::Elem(x));
            return Some(self.ar.push_ref(own));
        }
        let (ht, he) = self.rd.static_target(&self.ar, t, holder)?;
        if depth >= 16 || !self.is_authored_list(ht, he) {
            return None;
        }
        let whole = |s: &Self, q: RefId| {
            let plan = &s.ar.refs[q.index()];
            plan.prop.is_none()
                && plan.entries.is_empty()
                && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        };
        let row = self.rd.own_row(ht, he);
        let content: Vec<Child> = (row.children.iter())
            .filter(
                |c| !matches!(c, Child::Text(s) if self.rd.dast.strings.get(*s).trim().is_empty()),
            )
            .cloned()
            .collect();
        if let Some(q) = row.extend {
            // An extend or a copy of a whole list, with no content of its
            // own: a copy takes what is written on its source too
            // (COPIES-1.9).
            // What a copy clones of its source's content is no content of
            // its own.
            let cloned = |c: &Child| matches!(*c, Child::Elem(x) if self.rd.own_row(ht, x).node == NodeId::NONE);
            let own = content.iter().any(|c| !(row.copy.unlinked() && cloned(c)));
            if own || !whole(self, q) {
                return None;
            }
            let own = self.written_entry_ref(ht, q, k, depth + 1)?;
            return self.rehome(own, t, ht);
        }
        // The references its content is: its `$ref` children, or, for a
        // typed list, which reads its content as its value, the ones
        // written in it.
        let d = self.rd.dast;
        let mut macros = Vec::new();
        if !content.is_empty() {
            for c in &content {
                let Child::Macro(id) = *c else { return None };
                macros.push(self.rd.ref_child(ht, id).node);
            }
        } else if row.node != NodeId::NONE {
            for &n in d.children(row.node) {
                match d.kind(n) {
                    NodeKind::Text if d.str(n).trim().is_empty() => {}
                    NodeKind::Macro => macros.push(n),
                    _ => return None,
                }
            }
        }
        let scope = row.name_scope;
        let mut refs = Vec::new();
        for n in macros {
            refs.push(self.rd.plan_ref_naming(&mut self.ar, ht, scope, n).ok()?);
        }
        match refs[..] {
            // One reference to a whole list: its entries.
            [q] if whole(self, q) => {
                let own = self.written_entry_ref(ht, q, k, depth + 1)?;
                self.rehome(own, t, ht)
            }
            // References each to one entry, by a literal index.
            _ if !refs.is_empty() => {
                let q = *refs.get(usize::try_from(k).ok()?.checked_sub(1)?)?;
                let (list, k) = self.entry_by_literal(q)?;
                let own = self.written_entry_ref(ht, list, k, depth + 1)?;
                self.rehome(own, t, ht)
            }
            _ => None,
        }
    }

    /// The reference written as entry `k` (a literal index) of the list
    /// `holder` names from template `t`, read from `t`, of a list an author
    /// writes: a reference written there that is one entry (`$P.x`,
    /// `$seq[1]` in `<list>$P.x $seq[1]</list>`), or entry `j` of a list it
    /// names whole (`$ml` in `<list>x $ml</list>`), counting the entries
    /// before it: a word of text each, a reference's as many as it names.
    /// None where `k` is a piece of text, or anything before it has a
    /// count the DoenetML doesn't fix.
    fn written_entry_reference(
        &mut self,
        t: TemplateId,
        holder: RefId,
        k: i64,
        name: &str,
    ) -> Option<RefId> {
        let (ht, he) = self.rd.static_target(&self.ar, t, holder)?;
        if !self.is_authored_list(ht, he) {
            return None;
        }
        let row = self.rd.own_row(ht, he).clone();
        if row.extend.is_some() || row.node == NodeId::NONE {
            return None;
        }
        // A list that writes the flag, or sits in what does, holds its
        // entries itself (`<list fixed>$mi</list>`).
        if self.rd.nearest_attr(ht, he, name, true).is_some() {
            return None;
        }
        let d = self.rd.dast;
        let mut before = usize::try_from(k).ok()?.checked_sub(1)?;
        for &n in d.children(row.node) {
            match d.kind(n) {
                NodeKind::Text => {
                    let words: Vec<&str> = d.str(n).split_whitespace().collect();
                    // A word of text an entry: one with no operator or
                    // bracket that might join it to another.
                    if words.iter().any(|w| {
                        !w.chars()
                            .all(|c| c.is_alphanumeric() || c == '.' || c == '_')
                    }) {
                        return None;
                    }
                    if before < words.len() {
                        return None;
                    }
                    before -= words.len();
                }
                NodeKind::Macro => {
                    let q = self
                        .rd
                        .plan_ref_naming(&mut self.ar, ht, row.name_scope, n)
                        .ok()?;
                    let kind = self.rd.ref_value_kind(&self.ar, ht, q)?;
                    let one = {
                        let plan = &self.ar.refs[q.index()];
                        plan.prop.is_some()
                            || !plan.entries.is_empty()
                            || plan.steps.iter().any(|s| matches!(s, Step::Item(..)))
                    };
                    let count = match kind {
                        ValueKind::List => self.static_entries(ht, q)?,
                        // A property or an entry is one, and so is a whole
                        // component but an input, whose value (`$mi`) may be
                        // several, which only the run tells.
                        _ if one || self.is_no_input(ht, q) => 1,
                        _ => return None,
                    };
                    if before < count {
                        let mut plan = self.ar.refs[q.index()].clone();
                        if kind == ValueKind::List {
                            let whole = plan.prop.is_none()
                                && plan.entries.is_empty()
                                && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)));
                            if !whole {
                                return None;
                            }
                            plan.steps.push(Step::Item(
                                Collection::Items,
                                IndexPlan::constant(i64::try_from(before).ok()? + 1),
                            ));
                        }
                        let q = self.ar.push_ref(plan);
                        return self.rehome(q, t, ht);
                    }
                    before -= count;
                }
                // A component written in it, one entry.
                NodeKind::Element => {
                    let x = (row.children.iter()).find_map(|c| match *c {
                        Child::Elem(x) if self.rd.own_row(ht, x).node == n => Some(x),
                        _ => None,
                    })?;
                    let ty = self.rd.own_row(ht, x).component_type;
                    if !is_one_value(ty) {
                        return None;
                    }
                    if before == 0 {
                        let mut plan = self.ar.refs[holder.index()].clone();
                        plan.steps.push(Step::Elem(x));
                        return Some(self.ar.push_ref(plan));
                    }
                    before -= 1;
                }
                _ => return None,
            }
        }
        None
    }

    /// Whether `q`, planned from `t`, names whole one component of one
    /// value that no reader enters.
    fn is_no_input(&self, t: TemplateId, q: RefId) -> bool {
        self.rd
            .static_target(&self.ar, t, q)
            .is_some_and(|(qt, qe)| is_one_value(self.rd.own_row(qt, qe).component_type))
    }

    /// The one reference sort or shuffle `e` of template `lt` orders, read
    /// from template `t`, where it names a list whole, an author's, whose
    /// content is text alone (its entries values, no components): None
    /// otherwise.
    fn sole_list_operand(&mut self, t: TemplateId, lt: TemplateId, le: ElemId) -> Option<RefId> {
        let row = self.rd.own_row(lt, le).clone();
        if row.extend.is_some() || row.node == NodeId::NONE {
            return None;
        }
        let d = self.rd.dast;
        let mut only = None;
        for &n in d.children(row.node) {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Macro if only.is_none() => only = Some(n),
                _ => return None,
            }
        }
        let q = self
            .rd
            .plan_ref_naming(&mut self.ar, lt, row.name_scope, only?)
            .ok()?;
        let plan = &self.ar.refs[q.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let (qt, qe) = self.rd.static_target(&self.ar, lt, q)?;
        let list = self.rd.own_row(qt, qe).clone();
        if !self.is_authored_list(qt, qe) || list.extend.is_some() || list.node == NodeId::NONE {
            return None;
        }
        if !d
            .children(list.node)
            .iter()
            .all(|&n| d.kind(n) == NodeKind::Text)
        {
            return None;
        }
        let q = self.ar.refs[q.index()].clone();
        let q = self.ar.push_ref(q);
        self.rehome(q, t, lt)
    }

    /// Reference `p`, planned in template `from`, read from template `t`
    /// instead: `from` is `t` or an ancestor of it, which `p` then climbs
    /// to first. None where `from` is neither (a repeat's body read from
    /// outside it).
    fn rehome(&mut self, p: RefId, t: TemplateId, from: TemplateId) -> Option<RefId> {
        let mut at = t;
        let mut up = 0;
        while at != from {
            at = self.rd.template_parent(at)?.0;
            up += 1;
        }
        if up == 0 {
            return Some(p);
        }
        let mut plan = self.ar.refs[p.index()].clone();
        plan.hops += up;
        Some(self.ar.push_ref(plan))
    }

    /// Reference `p` as entry `k`, a literal index, of the list the
    /// returned reference names (`$pl[2]`, by an entry or by an item step
    /// after elements alone); None for any other.
    pub(super) fn entry_by_literal(&mut self, p: RefId) -> Option<(RefId, i64)> {
        let plan = &self.ar.refs[p.index()];
        let elems = |steps: &[Step]| steps.iter().all(|s| matches!(s, Step::Elem(_)));
        let (k, mut list) = match (&plan.entries[..], plan.steps.split_last()) {
            ([only], _) if plan.prop.is_some() && elems(&plan.steps) => {
                (only.index.constant_value()?, plan.clone())
            }
            ([], Some((Step::Item(Collection::Items | Collection::ListPoints, ip), before)))
                if plan.prop.is_none() && elems(before) =>
            {
                let k = ip.constant_value()?;
                let mut list = plan.clone();
                list.steps.pop();
                (k, list)
            }
            _ => return None,
        };
        list.entries.clear();
        list.prop = None;
        list.then = None;
        Some((self.ar.push_ref(list), k))
    }

    /// Flag `name` of what `p` names, entry `$i` of a list whose count the
    /// DoenetML fixes: that of the entry the index names, chosen among each
    /// entry's ([`Self::referent_flag`]). None for any other, or where they
    /// are all held alike.
    fn picked_entry_flag(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
        graphical: bool,
    ) -> Option<Source> {
        const MOST: usize = 64;
        let plan = self.ar.refs[p.index()].clone();
        let [only] = &plan.entries[..] else {
            return None;
        };
        let &[IndexTerm::Cell(index, false)] = &only.index.terms[..] else {
            return None;
        };
        let mut list = plan.clone();
        list.entries.clear();
        list.prop = None;
        let list = self.ar.push_ref(list);
        if !(self.rd.static_target(&self.ar, t, list))
            .is_some_and(|(lt, le)| self.is_authored_list(lt, le))
        {
            return None;
        }
        let n = (self.static_entries(t, list)).filter(|n| (1..=MOST).contains(n))?;
        let mut args = vec![Arg::Ref(index, Sel::Whole)];
        self.entry_flag_depth += 1;
        for k in 1..=n {
            let mut one = plan.clone();
            one.entries[0].index = IndexPlan::constant(k as i64);
            let one = self.ar.push_ref(one);
            let flag = self.referent_flag(t, one, name, graphical);
            args.extend(flag.ok().flatten().as_ref().and_then(|f| match f {
                Source::Flow(Flow::Op(op, of)) if **op == OpSpec::ReadOnly => Some(of[0]),
                f => as_arg(f),
            }));
        }
        self.entry_flag_depth -= 1;
        let held = |a: &Arg| matches!(a, Arg::Const(v) if *v != 0.0);
        let free = |a: &Arg| matches!(a, Arg::Const(v) if *v == 0.0);
        if args.len() != n + 1 || args[1..].iter().all(held) || args[1..].iter().all(free) {
            return None;
        }
        Some(Source::op(OpSpec::Vec(VecOp::Choose { n: n as u8 }), args))
    }

    /// Whether the source writes flag `name` (of [`HOLD_PROPS`]) as an
    /// attribute anywhere or names it in a reference: else every
    /// component's is its default. Read from what [`Planning::new`] found
    /// once, so a reference costs no scan of the document.
    fn flag_given(&self, name: &str) -> bool {
        HOLD_PROPS
            .iter()
            .position(|&n| n == name)
            .is_some_and(|k| self.flags_written[k] || self.flags_named[k])
    }

    /// The component written as entry `k` (from 1) of the list `holder`
    /// names, where its children are components written in it, beside
    /// blank text, and it has as many entries as them: one each. None for
    /// any other list, or an index past them.
    pub(super) fn written_entry(&self, t: TemplateId, holder: RefId, k: i64) -> Option<ElemId> {
        let (ht, he) = self.rd.static_target(&self.ar, t, holder)?;
        let row = self.rd.own_row(ht, he);
        if row.extend.is_some() || !self.is_authored_list(ht, he) {
            return None;
        }
        let mut items = Vec::new();
        for c in &row.children {
            match *c {
                Child::Text(s) if self.rd.dast.strings.get(s).trim().is_empty() => {}
                Child::Elem(x) => {
                    let x_row = self.rd.own_row(ht, x);
                    let ty = x_row.component_type;
                    if x_row.node == NodeId::NONE
                        || ty.structure_kind().is_some()
                        || ty.plays(Role::ItemList)
                        || x_row.extend.is_some()
                    {
                        return None;
                    }
                    items.push(x);
                }
                _ => return None,
            }
        }
        // One entry each: as many entries as components.
        let points = row.component_type.lists_points();
        if self.list_len(ht, he, &mut Vec::new(), points) != Some(items.len()) {
            return None;
        }
        let k = usize::try_from(k).ok()?.checked_sub(1)?;
        items.get(k).copied()
    }

    /// Whether `p`, the referent of a copy, names a value a tag generates:
    /// an entry of it ([`Self::generated_entries`]) or a repeat's value.
    fn copies_generated(&mut self, t: TemplateId, p: RefId, k: usize) -> bool {
        self.copies_generated_at(t, p, k, 0)
    }

    /// [`Self::copies_generated`], `depth` extends deep.
    fn copies_generated_at(&mut self, t: TemplateId, p: RefId, k: usize, depth: u32) -> bool {
        let mut holder = self.ar.refs[p.index()].clone();
        // An item, or an iteration of a tag that makes one an entry.
        let item = holder
            .steps
            .iter()
            .position(|s| matches!(s, Step::Item(..) | Step::Iter(_)));
        if holder.entries.is_empty() && item.is_none() {
            if holder.prop.is_some() || k != 0 {
                return false;
            }
            let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
                return false;
            };
            let row = self.rd.referent_row(rt, re);
            // A repeat's `valueName` or `indexName`, which no source writes.
            if row.node == NodeId::NONE {
                return !row.cloned;
            }
            // An extend of one that writes no flag is what it extends: a
            // copy of it is a copy of that generated value (COPIES-1.5,
            // #4999).
            let name = HOLD_PROPS[k];
            return match row.extend {
                Some(q)
                    if rt == t
                        && !row.cloned
                        && !row.copy.unlinked()
                        && depth < 16
                        && self.rd.dast.attr_peek(row.node, name).is_none() =>
                {
                    self.copies_generated_at(rt, q, k, depth + 1)
                }
                _ => false,
            };
        }
        if let Some(i) = item {
            holder.steps.truncate(i);
        }
        holder.entries.clear();
        holder.prop = None;
        let holder = self.ar.push_ref(holder);
        self.rd
            .static_target(&self.ar, t, holder)
            .is_some_and(|(rt, re)| self.generated_entries(rt, re, k))
    }

    /// Whether flag `k` holds the entries of element `e` of template `t`
    /// because its tag generates them (INHERITANCE-2.3,
    /// `Flags::generated`): nothing written on it or around it says
    /// otherwise.
    fn generated_entries(&self, t: TemplateId, e: ElemId, k: usize) -> bool {
        let row = self.rd.referent_row(t, e);
        generated(row.component_type, k)
            && !self.is_authored_list(t, e)
            && (row.node == NodeId::NONE || self.rd.dast.attr(row.node, HOLD_PROPS[k]).is_none())
            && self.rd.nearest_attr(t, e, HOLD_PROPS[k], true).is_none()
    }

    /// Whether element `e` of template `t` is a list an author writes, one
    /// of a live length among them, or extends one: its entries are the
    /// author's, and a write to one lands where it comes from, which holds
    /// itself (INHERITANCE-2.3).
    fn is_authored_list(&self, t: TemplateId, e: ElemId) -> bool {
        use crate::components::values::list::{is_list, is_typed_list};
        let (mut t, mut e) = (t, e);
        for _ in 0..32 {
            let row = self.rd.referent_row(t, e);
            if let Some(p) = row.extend {
                let Some(of) = self.rd.static_target(&self.ar, t, p) else {
                    return false;
                };
                (t, e) = of;
                continue;
            }
            return super::lists::tag_of(self.rd.dast, row)
                .and_then(ComponentType::from_tag)
                .is_some_and(|ty| is_list(ty) || is_typed_list(ty) || ty.lists_points());
        }
        false
    }

    /// Whether the original of a clone, which `p` names, writes attribute
    /// `name`: through the clones it is itself a clone of.
    fn original_writes(&self, t: TemplateId, p: RefId, name: &str) -> bool {
        let (mut t, mut p) = (t, p);
        for _ in 0..32 {
            let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
                return false;
            };
            let row = self.rd.referent_row(rt, re);
            match row.extend {
                Some(q) if row.cloned => (t, p) = (rt, q),
                _ => {
                    return row.node != NodeId::NONE
                        && self.rd.dast.attr_peek(row.node, name).is_some();
                }
            }
        }
        false
    }

    /// Whether the clone whose flags are planned has an extend, as written,
    /// for its original.
    fn holds_an_extend(&self) -> bool {
        let Some((ot, oe)) = self.holding_of else {
            return false;
        };
        let original = self.rd.own_row(ot, oe);
        let written = self.rd.dast.attr_peek(original.node, "extend");
        original.extend.is_some()
            && !original.cloned
            && written.is_some_and(|a| {
                CopyKind::of_attr(self.rd.dast.attr_name(a)) == Some(CopyKind::Extend)
            })
    }

    /// The flag `name` of the source of clone `e` of a copied container
    /// whose original is an extend (`<math extend="$mf"/>` in a section a
    /// copy writes again): the clone is a reference too, so it is fixed
    /// while its source is (INHERITANCE-1.6, 1.7). `referent` is the
    /// clone's referent, that extend's written again.
    fn extended_source_flag(
        &mut self,
        t: TemplateId,
        e: ElemId,
        referent: Option<RefId>,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let extends = self.holds_an_extend();
        let Some(p) = referent.filter(|_| extends) else {
            return Ok(None);
        };
        let graphical = self.rd.own_row(t, e).component_type.is_graphical();
        let flag = self.referent_flag(t, p, name, graphical)?;
        // A flag no element writes and no reference names is never set: no
        // cell to read it by.
        let never_set = !self.rd.dast.writes_attr(name) && !self.rd.dast.mentions_part(name);
        Ok(flag.filter(|f| !never_set || matches!(f, Source::Leaf(Leaf::Const(_)))))
    }

    /// Whether the element reference `p` names writes attribute `name`
    /// itself; an entry, an item or a pick (`$c[1]`) is read through what
    /// it names, as a list's entries are, so it counts as written.
    fn referent_writes(&self, t: TemplateId, p: RefId, name: &str) -> bool {
        self.referent_writes_at(t, p, name, 0)
    }

    /// Whether `p` is written naming a prop of what it names (`$m.value`,
    /// `$P.x`), not the element (a copy as another type reads a prop of
    /// it too), nor an entry, an item or a pick of it.
    fn names_a_prop(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let Some(prop) = &plan.prop else {
            return false;
        };
        let dast = self.rd.dast;
        plan.entries.is_empty()
            && !plan.steps.iter().any(|s| matches!(s, Step::Item(..)))
            && dast
                .macro_path(plan.node)
                .last()
                .is_some_and(|&last| prop.of.prop_index(dast.strings.get(last)).is_some())
            && dast.macro_path(plan.node).len() > 1
    }

    /// [`Self::referent_writes`] for a copy (`copy="$x"`) of what `p`
    /// names: a copy of an entry, an item or a pick takes the flag written
    /// on the list that holds it, not where that list sits (#4995); a copy
    /// of a prop takes none from its holder, only where it sits (#4994).
    fn copied_source_writes(&mut self, t: TemplateId, p: RefId, name: &str) -> bool {
        let plan = &self.ar.refs[p.index()];
        let item = plan.steps.iter().position(|s| matches!(s, Step::Item(..)));
        if plan.entries.is_empty() && item.is_none() {
            return !self.names_a_prop(p) && self.referent_writes(t, p, name);
        }
        let plan = plan.clone();
        let mut holder = plan.clone();
        holder.entries.clear();
        holder.prop = None;
        if let Some(i) = item {
            holder.steps.truncate(i);
            // What a collect gathers is a component of its own, the
            // copy's source (INHERITANCE-1.7): one that writes the flag
            // decides it; where none does, where the copy sits does
            // (#5802). One that can't be told is taken to.
            if let Step::Item(Collection::Gathered, ix) = &plan.steps[i] {
                let k = ix
                    .constant_value()
                    .filter(|_| i + 1 == plan.steps.len() && plan.entries.is_empty())
                    .and_then(|k| usize::try_from(k).ok());
                let holder = self.ar.push_ref(holder);
                return self.gathered_writes(t, holder, k, name);
            }
        }
        let holder = self.ar.push_ref(holder);
        if self.referent_writes(t, holder, name) {
            return true;
        }
        // An entry of a list of components written in it (`<list><boolean
        // fixed>`) is that component, the copy's source: by a literal
        // index, as that one writes the flag, not as the group around
        // the list sets it (#4995).
        if let Some((list, k)) = self.entry_by_literal(p)
            && let Some(x) = self.written_entry(t, list, k)
            && let Some((ht, _)) = self.rd.static_target(&self.ar, t, list)
        {
            let node = self.rd.own_row(ht, x).node;
            return self.rd.dast.attr_peek(node, name).is_some();
        }
        if self
            .rd
            .static_target(&self.ar, t, holder)
            .is_some_and(|(rt, re)| {
                let row = self.rd.referent_row(rt, re);
                row.children.iter().any(
                    |c| matches!(*c, Child::Elem(x) if self.rd.own_row(rt, x).node != NodeId::NONE),
                )
            })
        {
            return true;
        }
        // So is one of a list that stands for such a list: an extend of
        // it, or references to it or its entries (#3844).
        self.entry_by_literal(p)
            .and_then(|(list, k)| self.written_entry_ref(t, list, k, 0))
            .is_some()
    }

    /// Whether a component collect `p` names may gather writes `name`,
    /// its `k`th where an index is known: true where what it gathers is
    /// not known, or one is a reference.
    fn gathered_writes(&mut self, t: TemplateId, p: RefId, k: Option<usize>, name: &str) -> bool {
        let Some((ct, ce)) = self.rd.static_target(&self.ar, t, p) else {
            return true;
        };
        let Some(members) = self.rd.gathered_members(&mut self.ar, ct, ce) else {
            return true;
        };
        let members = match k {
            Some(k) => match members.get(k.wrapping_sub(1)) {
                Some(&m) => vec![m],
                // Past what it gathers: nothing, no flag.
                None => return false,
            },
            None => members,
        };
        members.iter().any(|&(mt, me)| {
            let row = self.rd.own_row(mt, me);
            row.extend.is_some()
                || row.node == NodeId::NONE
                || self.rd.dast.kind(row.node) != NodeKind::Element
                || self.rd.dast.attr_peek(row.node, name).is_some()
        })
    }

    /// [`Self::referent_writes`], `depth` extends deep: what a linked
    /// extend writes nothing of is written where it extends (#3844), and
    /// what a copy of a component writes nothing of, on its source
    /// (INHERITANCE-1.7).
    fn referent_writes_at(&self, t: TemplateId, p: RefId, name: &str, depth: u32) -> bool {
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.is_empty() || plan.steps.iter().any(|s| matches!(s, Step::Item(..))) {
            return true;
        }
        let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
            return true;
        };
        let row = self.rd.referent_row(rt, re);
        // A clone writes what its original does (COPIES-1.1).
        if row.node == NodeId::NONE
            && row.cloned
            && depth < 16
            && let Some(q) = row.extend.filter(|&q| self.copies_whole(q))
        {
            return self.referent_writes_at(rt, q, name, depth + 1);
        }
        // Nor does what its owner made, a pretzel's box, write any.
        if row.node == NodeId::NONE && depth > 0 && row.planned_as.def().flags.owned {
            return false;
        }
        if row.node == NodeId::NONE || self.rd.dast.attr(row.node, name).is_some() {
            return true;
        }
        match row.extend {
            Some(q)
                if depth < 16
                    && (row.copy == CopyKind::Extend
                        || (row.copy.unlinked() && !row.cloned && self.copies_whole(q))) =>
            {
                self.referent_writes_at(rt, q, name, depth + 1)
            }
            _ => false,
        }
    }

    /// Whether `p` names a component whole: no prop, entry, item or pick.
    fn copies_whole(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.entries.is_empty()
            && !plan.steps.iter().any(|s| matches!(s, Step::Item(..)))
            && !self.names_a_prop(p)
    }

    /// Flag `k` of element `e` of template `t` when the source decides it
    /// a constant, as [`Self::plan_hold_flag`] would plan it, from the
    /// rows alone: literals on it, around it and on its referents. None
    /// where a reference or a value a request may set decides it, or the
    /// referents run deeper than a document plausibly nests them.
    pub(super) fn static_flag(
        &self,
        t: TemplateId,
        e: ElemId,
        k: usize,
        depth: u32,
    ) -> Option<f64> {
        self.static_flag_as(t, e, k, depth, false)
    }

    /// [`Self::static_flag`], or with `as_written`, what the literals give
    /// even where a reference names the flag, so a write may change it
    /// later: the flag as the load gives it.
    fn static_flag_as(
        &self,
        t: TemplateId,
        e: ElemId,
        k: usize,
        depth: u32,
        as_written: bool,
    ) -> Option<f64> {
        let name = HOLD_PROPS[k];
        let literal = |giver: Giver<'_>| {
            let text = self.rd.attr_text(giver.attr);
            text.filter(|_| !self.is_flag_condition(giver.attr))
                .map(|_| {
                    let node = giver.case.unwrap_or(giver.row.node);
                    f64::from(u8::from(self.rd.attr_flag(node, name)))
                })
        };
        let row = self.rd.referent_row(t, e);
        // One a reference names, a write may change (ATTRIBUTES-2.4). A
        // `disabled` its container gives is not its own to give a copy, until
        // a change makes it so: where the container writes `false`, its
        // value is its own throughout, since both start at false (#5548).
        let its_own = || {
            k != DISABLED
                || (row.node != NodeId::NONE && self.rd.dast.attr(row.node, name).is_some())
                || (self.named_giver(t, e, k).is_none()
                    && (self.rd.nearest_attr(t, e, name, true))
                        .is_none_or(|giver| literal(giver) == Some(0.0)))
        };
        if !as_written && self.is_among(t, e, &self.flag_holders[k]) && its_own() {
            return None;
        }
        if row.node != NodeId::NONE
            && let Some(attr) = self.rd.dast.attr(row.node, name)
        {
            return literal(Giver {
                t,
                e,
                row,
                attr,
                hops: 0,
                case: None,
            });
        }
        // One inside a copied container whose original writes no `disabled`
        // gives none, as its original does: what its container gives it is
        // not its own (INHERITANCE-2.4).
        if row.cloned
            && k == DISABLED
            && !row.planned_as.def().flags.owned
            && let Some(q) = row.extend
            && !self.referent_writes_at(t, q, name, 1)
        {
            return Some(0.0);
        }
        // A component inside a copied one takes what the copy sets: read at
        // its port where the copy's source gives that, and `disabled`.
        if (row.cloned && k == DISABLED)
            || self.copy_giving_flag(t, e, name).is_some()
            || (k != DISABLED && self.named_giver(t, e, k).is_some())
        {
            return None;
        }
        // A copy takes its referent's own `disabled`, not what the
        // referent's containers give it (INHERITANCE-2.4).
        let around = if k == DISABLED {
            None
        } else {
            self.rd.nearest_attr(t, e, name, true).map(literal)
        };
        let of_referent = match row.extend {
            // A copy takes only what its source writes (INHERITANCE-1.7).
            Some(p) if row.copy.unlinked() && !self.ar.refs[p.index()].names_a_flag() => {
                let plan = &self.ar.refs[p.index()];
                if plan.names_nothing() {
                    None
                } else {
                    let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
                    let source = self.rd.referent_row(rt, re);
                    if source.extend.is_some() {
                        return None;
                    }
                    (source.node != NodeId::NONE)
                        .then(|| self.rd.dast.attr(source.node, name))
                        .flatten()
                        .map(|attr| {
                            literal(Giver {
                                t: rt,
                                e: re,
                                row: source,
                                attr,
                                hops: 0,
                                case: None,
                            })
                        })
                }
            }
            Some(p) if depth < 32 && !self.ar.refs[p.index()].names_a_flag() => {
                let plan = &self.ar.refs[p.index()];
                if plan.names_nothing() {
                    None
                } else {
                    let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
                    Some(self.static_flag_as(rt, re, k, depth + 1, as_written))
                }
            }
            Some(_) if depth >= 32 => return None,
            _ => None,
        };
        match (around, of_referent) {
            (Some(c), None) => c,
            // What a copy's source writes is the copy's.
            (Some(_), Some(r)) if row.copy.unlinked() => r,
            (None, Some(r)) => r,
            (Some(Some(0.0)), Some(r)) => r,
            (Some(Some(c)), Some(_)) => Some(c),
            (Some(None), Some(_)) => None,
            // A referent that writes no `disabled` gives none.
            (None, None) if k == DISABLED => Some(0.0),
            (None, None) if self.flags_named[k] => None,
            (None, None) => Some(0.0),
        }
    }

    /// The flag an attribute gives where `giver` wrote it: a literal as
    /// 0 or 1, a reference planned where its writer sits (its names mean
    /// what they mean there) and reached from the element that many
    /// templates up.
    fn giver_flag(&mut self, giver: Giver<'a>, name: &'static str) -> Result<Source> {
        let Giver {
            t: at,
            e: ge,
            row:
                row @ &Elem {
                    name_scope,
                    component_type,
                    ..
                },
            attr: a,
            hops,
            case,
        } = giver;
        let node = case.unwrap_or_else(|| row.attr_node(self.rd.dast, name));
        // A literal is a constant, which a fixed value counted as one
        // relies on (INTERACTION-1.3); where a reference names the flag, a
        // value of the element's own, which a change goes through to: a
        // bound input, an action (INHERITANCE-1.1). From a container's, the
        // item's own from then on, beating the container (INHERITANCE-1.5).
        if self.rd.attr_text(a).is_some() && !self.is_flag_condition(a) {
            let on = if self.rd.attr_flag(node, name) {
                1.0
            } else {
                0.0
            };
            let named = HOLD_PROPS
                .iter()
                .position(|&p| p == name)
                .is_some_and(|k| self.flags_named[k]);
            return Ok(if named {
                Source::given(on)
            } else {
                Source::constant(on)
            });
        }
        // An expression a container wrote (ATTRIBUTES-1.3, ADR 0113): the
        // container's own flag, which its plan makes a condition.
        if self.is_flag_condition(a) {
            if case.is_some() {
                return Err(Error::Unsupported(format!(
                    "'{name}' written as an expression on a <case>: write it on each element it should hold"
                )));
            }
            if component_type.prop_index(name).is_none() {
                return Err(Error::Unsupported(format!(
                    "'{name}' written as an expression on a <{}>, which has no '{name}' of its own: write it on each element it should hold",
                    component_type.tag()
                )));
            }
            // Planned where the container sits, then reached from the
            // element that many templates up, as a reference it wrote is.
            return self
                .container_flag(at, ge, hops, name)
                .map(Source::reference)
                .ok_or_else(|| Error::Internal(format!("<{}>'s '{name}'", component_type.tag())));
        }
        let m = self.rd.single_macro(a).ok_or_else(|| Error::BadValue {
            attr: name.into(),
            text: self.rd.attr_text(a).unwrap_or_default(),
        })?;
        let p = self.rd.plan_ref(&mut self.ar, at, name_scope, m)?;
        self.read_from_below(p, hops);
        Ok(Source::reference(p))
    }

    /// Reference `p`, just planned where a container is, read from an
    /// element `hops` templates in. Its index is still checked where it was
    /// planned (`literal_indices`).
    pub(super) fn read_from_below(&mut self, p: RefId, hops: u32) {
        if hops == 0 {
            return;
        }
        let checked = (self.ar.literal_indices.iter()).position(|&(_, q)| q == p);
        if let Some(k) = checked {
            let there = self.ar.refs[p.index()].clone();
            self.ar.literal_indices[k].1 = self.ar.push_ref(there);
        }
        // Through `ref_mut`: `p` may be the plan a cached walk names, which
        // a later plan of the same reference copies as walked.
        self.ar.ref_mut(p).hops += hops;
    }
}

/// Planning, `disabled` (ADR 0122): what closes an answer to submissions
/// disables it, and the inputs in it.
impl Planning<'_> {
    /// Element `e`'s `disabled`, given `flag`, what its attribute, its
    /// containers and its referent make it: set too while a type that
    /// declares `closed` (an answer out of submissions, a circuit's first
    /// box) is closed, and for an input inside an answer, while that
    /// answer is disabled (INHERITANCE-1.10).
    fn disabled_closed(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
        flag: Source,
    ) -> Result<Source> {
        let closed = component_type.prop_index("closed").map(|pi| {
            // An extend made whole from its referent has a `disabled` of
            // its own where one is written on it or around it, from what
            // is no port of its own (`own_settings`, #5965).
            let whole = self.tables[t.index()].plans[e.index()].list == ListLen::AsReferent
                && self.rd.nearest_attr(t, e, "disabled", true).is_some();
            match whole {
                true => Source::alias(Arg::Elem(e, Port::table(pi))),
                false => Source::own(Port::table(pi)),
            }
        });
        // What a reader enters into: not a button, an answer, or a
        // container of what it works (a Parsons problem).
        let enters = component_type.reader_works()
            && !component_type.is_button()
            && !component_type.takes_submissions()
            && !component_type.container();
        let in_answer = if enters {
            self.answer_disabled(t, e)?
        } else {
            None
        };
        let also = match (closed, in_answer) {
            (Some(c), Some(a)) => {
                let c = self.flag_arg(t, e, component_type, c);
                let a = self.flag_arg(t, e, component_type, a);
                Source::Flow(Flow::op(OpSpec::Max, vec![c, a]))
            }
            (Some(x), None) | (None, Some(x)) => x,
            (None, None) => return Ok(flag),
        };
        if is_constant(&flag, 1.0) {
            return Ok(flag);
        }
        if is_constant(&flag, 0.0) {
            return Ok(also);
        }
        let also = self.flag_arg(t, e, component_type, also);
        let flag = self.flag_arg(t, e, component_type, flag);
        Ok(Source::Flow(Flow::op(OpSpec::Max, vec![flag, also])))
    }

    /// `source` as an operator's argument: itself when it is a constant or
    /// an alias, else a hidden port of element `e` holding it.
    fn flag_arg(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
        source: Source,
    ) -> Arg {
        if let Some(a) = as_arg(&source) {
            return a;
        }
        let ports = std::mem::take(&mut self.tables[t.index()].plans[e.index()].props);
        let mut wiring = ElemWiring::resume(component_type, ports);
        let port = wiring.hidden(source);
        self.tables[t.index()].plans[e.index()].props = wiring.into_ports();
        Arg::Own(port)
    }

    /// The nearest answer around element `e` of template `t`.
    fn answer_around(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let (mut at, mut ae) = (t, e);
        loop {
            let (nt, ne, row) = self.rd.enclosing_row(at, ae)?;
            (at, ae) = (nt, ne);
            if row.component_type.takes_submissions() {
                return Some((at, ae));
            }
        }
    }

    /// The `disabled` of the nearest answer around element `e`, as a
    /// reference planned where the answer sits; none outside an answer.
    fn answer_disabled(&mut self, t: TemplateId, e: ElemId) -> Result<Option<Source>> {
        let (mut at, mut ae) = (t, e);
        let mut hops = 0;
        let row = loop {
            let Some((nt, ne, row)) = self.rd.enclosing_row(at, ae) else {
                return Ok(None);
            };
            hops += u32::from(nt != at);
            (at, ae) = (nt, ne);
            if row.component_type.takes_submissions() {
                break row;
            }
        };
        let p = self.ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Elem(ae)],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Spelled("<answer>.disabled".into()),
            node: row.node,
        });
        let Ok(Some(named)) = self.rd.prop_named(&self.ar, at, p, "disabled") else {
            return Err(Error::Internal("<answer>'s 'disabled'".into()));
        };
        self.ar.ref_mut(p).prop = Some(named);
        self.ar.refs[p.index()].hops += hops;
        Ok(Some(Source::reference(p)))
    }
}

/// `source`, read through an operator no request reaches back through
/// when `entry`: the flag of what holds an entry a tag is made from is
/// read, and a change to the tag's is refused, as a property's is
/// (ATTRIBUTES-2.4, INHERITANCE-2.3, #4998).
fn read_only_if(entry: bool, source: Source) -> Source {
    match source {
        Source::Flow(Flow::Alias(a)) if entry => Source::op(OpSpec::ReadOnly, vec![a]),
        source => source,
    }
}

/// Whether a component of type `ty` is one value, which no reader enters.
fn is_one_value(ty: ComponentType) -> bool {
    !ty.is_input()
        && !ty.lists_entries()
        && ty.structure_kind().is_none()
        && PropType::Is(ty).value_kind().is_some()
}

/// `source` as an operator's argument: a constant or an alias.
fn as_arg(source: &Source) -> Option<Arg> {
    match source {
        Source::Leaf(Leaf::Const(v)) => Some(Arg::Const(*v)),
        Source::Flow(Flow::Alias(a)) => Some(*a),
        _ => None,
    }
}

/// What flag `k` of [`HOLD_PROPS`] spares on an entry of type
/// `component_type` a collect gathered, or `None` where it holds nothing.
pub(in crate::compile) fn entry_spares(
    component_type: ComponentType,
    k: usize,
) -> Option<Vec<u16>> {
    HOLD_ATTRS
        .iter()
        .any(|row| row.prop == Some(k) && (row.holds)(component_type))
        .then(|| spares(component_type, k))
}

/// The table ports flag `k` of [`HOLD_PROPS`] does not hold on a
/// `component_type`: `fixed` spares a button's all but where it is and
/// the settings that say what a reader may do with it, and any other type's itself, as the current core's
/// `ignoreFixed` does, so what fixed it can release it; `fixLocation`
/// spares the type's 0/1 props, its settings beside its location
/// (`draggable`, `hide`, the flags themselves).
fn spares(component_type: ComponentType, k: usize) -> Vec<u16> {
    // A button has no value for `fixed` to hold: it still acts, writing
    // through its target (INHERITANCE-1.4). `fixed` holds where it is
    // drawn in a graph, and, as an input's, whether it is disabled,
    // drags or moves (INHERITANCE-1.1, #4252).
    if k == 0 && component_type.is_button() {
        let anchor = component_type.anchor_props().unwrap_or([usize::MAX; 2]);
        let held = [
            "positionFromAnchor",
            "draggable",
            HOLD_PROPS[1],
            HOLD_PROPS[DISABLED],
        ]
        .map(|name| component_type.prop_index(name));
        return (0..component_type.prop_defs().len())
            .filter(|pi| !anchor.contains(pi) && !held.contains(&Some(*pi)))
            .map(|pi| pi as u16)
            .collect();
    }
    // A value drawn at its anchor that is not located: `fixLocation`
    // holds where it is drawn alone, its anchor and its position against
    // it (INHERITANCE-1.2).
    if k == 1
        && !component_type.located()
        && let Some(anchor) = component_type.anchor_props()
    {
        let position = component_type.prop_index("positionFromAnchor");
        return (0..component_type.prop_defs().len())
            .filter(|&pi| !anchor.contains(&pi) && Some(pi) != position)
            .map(|pi| pi as u16)
            .chain([crate::compile::ir::SPARES_PAST_TABLE])
            .collect();
    }
    if k == 0 {
        return component_type
            .hold_prop(0)
            .map(|pi| pi as u16)
            .into_iter()
            .collect();
    }
    component_type
        .prop_defs()
        .iter()
        .enumerate()
        // Its style is no location: `fixLocation` leaves it to change
        // (INHERITANCE-1.2, #2983).
        .filter(|(_, d)| {
            matches!(d.from, PropFrom::Hold | PropFrom::Style)
                || d.no_location
                || component_type.holds_a_boolean(d.name)
        })
        .map(|(i, _)| i as u16)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::dast::{Element, Nodes, el, mac};

    /// The plan of the element named `name` in the compile, in any
    /// template: nothing when it was boxed.
    fn plan<'c>(compiled: &'c Compiled, name: &str) -> Option<&'c ElemPlan> {
        compiled.plans.templates.iter().find_map(|t| {
            let e = t.elems.iter().position(|e| {
                e.name != StrId::NONE && compiled.dast.strings.get(e.name).trim() == name
            })?;
            Some(t.plan(ElemId::from_index(e)))
        })
    }

    /// Whether the element named `x` in `doc` is held, and whether `doc`
    /// loads with no error (a refused `x` is not held).
    fn held_and_clean(doc: Vec<Element>) -> (bool, bool) {
        let mut all = vec![el("testValue").name("f").attr("value", "1")];
        all.extend(doc);
        let dast = crate::testing::dast::build(all.into_iter().map(Into::into));
        let compiled = crate::testing::compile(&dast).unwrap();
        // The accessibility lint is about the document (a graph without a
        // description), not the attribute.
        let clean = compiled
            .diagnostics
            .iter()
            .all(|d| d.kind == crate::DiagnosticKind::Accessibility);
        let held = plan(&compiled, "x").is_some_and(|x| !x.hold.is_off());
        (held, clean)
    }

    /// Every row of `HOLD_ATTRS` holds as its row says: an own setting
    /// wins, an inherited one reaches through containers and repeats, and
    /// an own-only one on a type it does not hold is refused.
    #[test]
    fn every_hold_attribute_holds_as_its_row_says() {
        // `disabled` holds nothing: below.
        for row in HOLD_ATTRS.iter().filter(|r| r.prop != Some(DISABLED)) {
            let tag = ComponentType::ALL
                .iter()
                .filter(|&&t| (row.holds)(t) && !t.def().flags.internal)
                .map(|t| t.tag())
                // One that loads on its own, as `<tag name="x"/>`.
                .find(|tag| {
                    std::panic::catch_unwind(|| held_and_clean(vec![el(tag).name("x")]))
                        .is_ok_and(|(_, clean)| clean)
                })
                .unwrap_or_else(|| panic!("{} holds no type that loads", row.name));
            let x = || el(tag).name("x");
            let at = |what: &str| format!("{} on <{tag}>: {what}", row.name);
            let held = |doc: Vec<Element>| {
                let (held, clean) = held_and_clean(doc);
                assert!(clean, "{} on <{tag}> loads with an error", row.name);
                held
            };
            assert!(held(vec![x().attr(row.name, "true")]), "{}", at("own"));
            assert!(
                !held(vec![x().attr(row.name, "false")]),
                "{}",
                at("own false")
            );
            assert!(
                held(vec![x().attr(row.name, mac("f"))]),
                "{}",
                at("own reference")
            );
            let around =
                |value: Nodes, inner: Element| vec![el("group").attr(row.name, value).child(inner)];
            let in_repeat = |inner: Element| {
                el("repeatForSequence")
                    .name("r")
                    .attr("length", "2")
                    .child(inner)
            };
            if row.inherited {
                assert!(held(around("true".into(), x())), "{}", at("a container's"));
                assert!(
                    held(around(mac("f").into(), in_repeat(x()))),
                    "{}",
                    at("a container's reference, through a repeat")
                );
                assert!(
                    !held(around("true".into(), x().attr(row.name, "false"))),
                    "{}",
                    at("own false in a container's true")
                );
            }
            // On a type it does not hold, an inherited attribute is
            // accepted, for what is inside; an own-only one is refused.
            // (`fixed` holds every type.)
            for other in ["testValue", "point"].map(|tag| ComponentType::from_tag(tag).unwrap()) {
                if (row.holds)(other) {
                    continue;
                }
                let x = el(other.tag()).name("x").attr(row.name, "true");
                let (held, clean) = held_and_clean(vec![x]);
                assert!(!held, "{} holds <{}>", row.name, other.tag());
                assert_eq!(clean, row.inherited, "{} on <{}>", row.name, other.tag());
            }
        }
    }

    /// `disabled` (ADR 0122) is an attribute of an input, a button, an
    /// answer and a container, which gives it to what is inside, and of
    /// nothing else; it holds nothing.
    #[test]
    fn disabled_is_an_attribute_of_what_a_reader_works() {
        // Element `x`'s `disabled`, and whether the document loads clean.
        let disabled = |doc: Vec<Element>| {
            let dast = crate::testing::dast::build(doc.into_iter().map(Into::into));
            let compiled = crate::testing::compile(&dast).unwrap();
            let clean = compiled
                .diagnostics
                .iter()
                .all(|d| d.kind == crate::DiagnosticKind::Accessibility);
            let x = plan(&compiled, "x").expect("x is planned");
            assert!(x.hold.is_off(), "disabled holds nothing");
            let ty = ComponentType::from_tag("mathInput").unwrap();
            let on = x
                .props
                .get(ty.hold_prop(DISABLED).unwrap())
                .is_some_and(|f| is_constant(f, 1.0));
            (on, clean)
        };
        let x = || el("mathInput").name("x");
        assert_eq!(disabled(vec![x().attr("disabled", "true")]), (true, true));
        assert_eq!(disabled(vec![x()]), (false, true));
        assert_eq!(
            disabled(vec![el("div").attr("disabled", "true").child(x())]),
            (true, true),
            "a container's"
        );
        assert_eq!(
            disabled(vec![
                el("div")
                    .attr("disabled", "true")
                    .child(x().attr("disabled", "false"))
            ]),
            (false, true),
            "own false in a container's true"
        );
        let point = el("graph").child(el("point").name("p").attr("disabled", "true"));
        let dast = crate::testing::dast::build([point.into()]);
        let compiled = crate::testing::compile(&dast).unwrap();
        assert!(
            compiled
                .diagnostics
                .iter()
                .any(|d| d.kind != crate::DiagnosticKind::Accessibility),
            "a point has no disabled"
        );
    }
}
