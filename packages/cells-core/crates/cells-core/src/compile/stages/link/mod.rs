//! Linking: what is left once every element is planned. Readers of boxes
//! are boxed to a fixpoint, elements with an attribute nothing read are
//! boxed, so are elements a whole reference gives a value of the wrong
//! kind to (`fit`), and the given leaves copies share are tied between
//! the elements left.
//!
//! A dependency between elements is in one of three places, and each has
//! its way of reaching a box (ADR 0050, decision 2):
//!
//! | The read | Where the dependency is | What boxing does |
//! |---|---|---|
//! | Of an ancestor: the graph an element sits in, the nearest container whose `fixed` it inherits | The tree | [`Boxes::box_in_place`] boxes everything under the element it boxes |
//! | One that is in the plan: a port of an element of its template (`Arg::Elem`), a reference in a source | The plan | `box_elem_readers_of_boxes` here, read off the plans; a reference to a box reads the missing value |
//! | One that decides the plan and is not in it: a referent's settled type | The read list ([`Planned::reads`], which starts as outlining's) | `box_readers_of_boxes` here |
//!
//! A dependency is read off the tree or the plan where they show it, and
//! recorded only where they do not: the third row is the one kept by a
//! call, and [`referent_type`](SourceReader::referent_type) is the one
//! function that makes it.

mod fit;
pub(crate) mod unread;

use crate::compile::*;

/// Link what planning made: box the readers of boxes and the elements
/// with an attribute nothing read, to a fixpoint, and tie the given leaves
/// copies share. Writes the boxes, the tables' boxes and shared slots, and
/// [`Planned`]'s shares; returns the warnings for what it could not box
/// (an attribute nothing read on the root).
pub(in crate::compile) fn link<'l, 'b>(
    rd: Reader<'l>,
    ar: &'l Arenas,
    tables: &'l mut [Tables],
    boxes: &'l mut Boxes<'b>,
    planned: &'l mut Planned,
) -> std::result::Result<Vec<Diagnostic>, Failure> {
    crate::trace::span("link").run(|| {
        Linking {
            rd,
            ar,
            tables,
            boxes,
            planned,
        }
        .link()
    })
}

/// Linking's view: what outlining settled and the arenas, read-only; the
/// tables, whose boxes and whose plans' shared slots it writes, the boxes,
/// and [`Planned`], whose shares it ties.
struct Linking<'l, 'b> {
    /// The source and what outlining settled.
    rd: Reader<'l>,
    /// The reference and expression arenas.
    ar: &'l Arenas,
    /// Boxing's and planning's tables, by [`TemplateId`].
    tables: &'l mut [Tables],
    /// What boxing records, linking's while it runs.
    boxes: &'l mut Boxes<'b>,
    /// What planning made for linking: the reads, the shares, the given
    /// leaves.
    planned: &'l mut Planned,
}

/// Linking: readers of boxes boxed to a fixpoint, and the given leaves copies
/// share tied. Reads outlining's and planning's tables; writes the boxes and
/// [`Planned`]'s shares.
impl Linking<'_, '_> {
    /// Linking: box the readers of boxes, then the elements with an
    /// attribute nothing read and their readers, then tie shared state
    /// between the elements left.
    fn link(&mut self) -> std::result::Result<Vec<Diagnostic>, Failure> {
        let box_readers = |l: &mut Self| {
            crate::trace::span("box readers")
                .run(|| l.box_readers_of_boxes())
                .map_err(|error| Failure { error, node: None })
        };
        box_readers(self)?;
        let mut warnings =
            crate::trace::span("unread attributes").run(|| self.box_unread_attributes());
        warnings.extend(crate::trace::span("alias fit").run(|| self.box_aliases_that_do_not_fit()));
        box_readers(self)?;
        crate::trace::span("given leaves").run(|| self.link_given_leaves());
        Ok(warnings)
    }

    /// Box in place every element whose referent, by a read planning or
    /// outlining recorded, is now a box, to a fixpoint: a copy of a copy of
    /// a box is boxed too.
    fn box_readers_of_boxes(&mut self) -> Result<()> {
        loop {
            let mut boxed_one = false;
            for &(t, e, p) in &self.planned.reads {
                if self.tables[t.index()].is_box(e) {
                    continue;
                }
                match self
                    .rd
                    .read_referent(self.ar, self.boxes.visible(self.tables), t, p)
                {
                    // A container shows a box among what it holds: its text
                    // (`$p.text`) reads that one as missing.
                    // So does one that shows a property of a box elsewhere
                    // (`<p>$m.text</p>`), or a value read from one: that
                    // reference is a blank (DIAGNOSTICS-2.5).
                    Err(Error::BoxedReferent(_))
                        if self.reads_within(t, e, p)
                            || self.shows(t, e, p)
                            || self.repeats_a_blank(t, e, p) => {}
                    Err(error @ Error::BoxedReferent(_)) => {
                        self.boxes.box_in_place(
                            &self.rd.settled().templates,
                            self.tables,
                            t,
                            e,
                            error,
                        );
                        boxed_one = true;
                    }
                    Err(error) => return Err(error),
                    Ok(_) => {}
                }
            }
            boxed_one |= self.box_elem_readers_of_boxes();
            if !boxed_one {
                return Ok(());
            }
        }
    }

    /// Whether reference `p` is written among the content of `e`, a
    /// container or a value (`<text>$m</text>`).
    fn shows(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let el = self.rd.elem(t, e);
        let (d, node) = (self.rd.dast, self.ar.refs[p.index()].node);
        let value = matches!(
            crate::components::PropType::Is(el.component_type).value_kind(),
            Some(
                read::values::ValueKind::Text
                    | read::values::ValueKind::Math
                    | read::values::ValueKind::Number
                    | read::values::ValueKind::Boolean
            )
        );
        (el.component_type.container() || value)
            && el.node != NodeId::NONE
            && node != NodeId::NONE
            && d.children(el.node).contains(&node)
    }

    /// Whether `e` is a repeat over one math or number in error, `p` to it:
    /// one iteration, whose value is the blank (DIAGNOSTICS-2.5, #3311).
    fn repeats_a_blank(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        use read::values::ValueKind;
        matches!(self.rd.elem(t, e).body, Body::Repeat { .. })
            && self.ar.refs[p.index()].prop.is_none()
            && self
                .rd
                .static_target(self.ar, t, p)
                .is_some_and(|(rt, re)| {
                    let ty = self.rd.elem(rt, re).component_type;
                    let kind = crate::components::PropType::Is(ty).value_kind();
                    matches!(kind, Some(ValueKind::Math | ValueKind::Number))
                })
    }

    /// Whether container `e` reads by `p` a component it holds.
    fn reads_within(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let templates = &self.rd.settled().templates;
        templates[t.index()].elems[e.index()]
            .component_type
            .container()
            && (self.rd.static_target(self.ar, t, p))
                .is_some_and(|of| crate::compile::boxes::subtree(templates, t, e).contains(&of))
    }

    /// Box in place every live element whose plan reads a port of an
    /// element of its template that is now a box (`Arg::Elem`: an answer
    /// its input or awards, a choice input its choices), which has no
    /// ports to read. Returns whether it boxed one.
    fn box_elem_readers_of_boxes(&mut self) -> bool {
        let mut boxed_one = false;
        for ti in 0..self.tables.len() {
            let t = TemplateId::from_index(ti);
            for ei in 0..self.tables[ti].plans.len() {
                let e = ElemId::from_index(ei);
                if self.tables[ti].is_box(e) {
                    continue;
                }
                let read_box = self.tables[ti].plans[ei]
                    .props
                    .iter()
                    .flat_map(elem_reads)
                    .find(|&x| self.tables[ti].is_box(x));
                if let Some(x) = read_box {
                    self.boxes
                        .box_elem_reader(&self.rd.settled().templates, self.tables, t, e, x);
                    boxed_one = true;
                }
            }
        }
        boxed_one
    }

    /// Alias each given leaf a copy shares to the referent's port holding
    /// it. A copy or referent that is a box shares nothing, and a copy
    /// keeps its own given value for a leaf its referent has none of.
    fn link_given_leaves(&mut self) {
        let planned = &mut *self.planned;
        for mut s in std::mem::take(&mut planned.shares) {
            // A bare extend holds no given leaf of its own, each port of
            // it its source's: what a copy of it shares is its source's
            // (`<pretzel copyWithState="$e"/>` of `<pretzel extend="$p"/>`
            // keeps p's order, #5035).
            if let Referent::Here(mut r) = s.referent {
                for _ in 0..self.tables[s.t.index()].plans.len() {
                    if planned.given.contains_key(&(s.t, r)) {
                        break;
                    }
                    let Some(next) = self.tables[s.t.index()].plans[r.index()]
                        .extend
                        .and_then(|p| self.rd.plan_elem_target(self.ar, s.t, p))
                    else {
                        break;
                    };
                    if next == s.e
                        || next == r
                        || self.rd.elem(s.t, next).planned_as != self.rd.elem(s.t, r).planned_as
                    {
                        break;
                    }
                    r = next;
                }
                s.referent = Referent::Here(r);
            }
            let (rt, re) = match s.referent {
                Referent::Here(r) => (s.t, r),
                Referent::Path(_, rt, re) => (rt, re),
            };
            if self.tables[s.t.index()].is_box(s.e) || self.tables[rt.index()].is_box(re) {
                continue;
            }
            if let Referent::Path(path, ..) = s.referent {
                planned.paths.push(PathExtend {
                    t: s.t,
                    path,
                    rt,
                    re,
                });
            }
            // A copy with state of an input starts with its source's edit
            // entered (ADR 0056, amended; #4433): its value is seeded from
            // the source's `immediateValue`, and it has no edit of its own
            // in progress (its `immediateBase` keeps its default).
            let input_value = matches!(s.id, GivenId::Children(0))
                || matches!(s.id, GivenId::Attr(a, 0) if matches!(a.name(), "prefill" | "prefillLatex"));
            let typed_over = self
                .rd
                .elem(rt, re)
                .component_type
                .prop_index("immediateValue");
            if s.seed
                && typed_over.is_some()
                && matches!(s.id, GivenId::Param(p) if p.name() == "IMMEDIATE_BASE")
            {
                continue;
            }
            if s.seed
                && input_value
                && let Some(i) = typed_over
                && planned
                    .given
                    .get(&(rt, re))
                    .is_some_and(|m| m.contains_key(&s.id))
            {
                let port = Port::table(i);
                let arg = match s.referent {
                    Referent::Here(r) => Arg::Elem(r, port),
                    Referent::Path(p, ..) => Arg::Ref(p, Sel::Port(port.index() as u16)),
                };
                self.tables[s.t.index()].plans[s.e.index()].props[s.port.index()] =
                    Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)));
                continue;
            }
            let held = planned.given.get(&(rt, re)).and_then(|m| m.get(&s.id));
            // A math with no `simplify` holds its text in its own `expr`,
            // or its `value`, which it says nowhere.
            let own_text =
                || math_text(self.rd, self.ar, self.tables, &planned.given, (rt, re), &s);
            // A bare extend holds no leaf of its own: each port of it is its
            // source's, so a copy with state of one starts from that port.
            let through = || {
                let same = self.rd.elem(rt, re).planned_as == self.rd.elem(s.t, s.e).planned_as;
                let port = self.tables[rt.index()].plans[re.index()]
                    .props
                    .get(s.port.index());
                (s.seed && same && matches!(port, Some(Source::Flow(Flow::Alias(_)))))
                    .then_some((None, s.port))
            };
            let held = held.map(|&port| (None, port)).or_else(own_text);
            if let Some((held_by, port)) = held.or_else(through) {
                let arg = match (held_by, s.referent) {
                    (Some(r), _) | (None, Referent::Here(r)) => Arg::Elem(r, port),
                    (None, Referent::Path(p, ..)) => Arg::Ref(p, Sel::Port(port.index() as u16)),
                };
                self.tables[s.t.index()].plans[s.e.index()].props[s.port.index()] = if s.seed {
                    Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)))
                } else {
                    Source::alias(arg)
                };
            }
        }
    }
}

/// The port that holds the text of math `at`, or of its entry where it is
/// a tuple, whose extend shares it as `s` says: its `value` for a number,
/// else its `expr` or the entry's. Through bare extends, which share every
/// port, to one that has a `simplify`: the element that holds it, where it
/// is in the extend's template.
fn math_text(
    rd: Reader<'_>,
    ar: &Arenas,
    tables: &[Tables],
    given: &HashMap<(TemplateId, ElemId), HashMap<GivenId, Port>>,
    at: (TemplateId, ElemId),
    s: &Share,
) -> Option<(Option<ElemId>, Port)> {
    /// More bare extends in a row than anyone writes.
    const MOST: usize = 64;
    let GivenId::Children(k) = s.id else {
        return None;
    };
    let ty = rd.elem(at.0, at.1).component_type;
    let port = |name| ty.prop_index(name).map(Port::table);
    let value = port("value").filter(|_| !s.seed)?;
    let expr = port("expr")?;
    let shared = &tables[s.t.index()].plans[s.e.index()].props[s.port.index()];
    let number = |source: &Source| matches!(source, Source::Leaf(_));
    let (mut t, mut e) = at;
    for _ in 0..MOST {
        let plan = &tables[t.index()].plans[e.index()];
        let source = plan.props.get(value.index())?;
        if let &Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Port(_)))) = source {
            (t, e) = rd.ref_target(ar, t, p).ok()?.1?;
            continue;
        }
        if let Some(&port) = given.get(&(t, e)).and_then(|m| m.get(&s.id)) {
            return (t == s.t).then_some((Some(e), port));
        }
        // Its own, or its source's, which it shares already.
        if let Source::Flow(Flow::MathValue(_) | Flow::Alias(Arg::Elem(..))) = source {
            if s.port == value {
                return Some((None, value));
            }
            return match plan.props.get(expr.index()) {
                Some(Source::Flow(Flow::MathHandle(..) | Flow::Alias(Arg::Elem(..)))) => {
                    Some((None, expr))
                }
                // A math whose `simplify` is a reference, or which
                // simplifies under its `assumptions`, holds its text under
                // the simplify.
                Some(Source::Flow(Flow::Op(op, args)))
                    if matches!(
                        **op,
                        crate::compile::OpSpec::Sym(
                            crate::program::SymKind::NormalizeBy { .. }
                                | crate::program::SymKind::SimplifyAssuming { .. }
                        )
                    ) =>
                {
                    match args.first() {
                        Some(&Arg::Own(made)) => Some((None, made)),
                        _ => None,
                    }
                }
                _ => None,
            };
        }
        // A tuple's entry, held as the extend's is.
        let shape = ty.shape();
        let n = plan.list.count()? as usize;
        let slots = shape.sequence_slots(
            ty.prop_defs().len() + shape.list_props(n),
            shape.sequence_position("entries")?,
        );
        let entry = slots.start + k as usize;
        return (slots.contains(&entry) && number(plan.props.get(entry)?) == number(shared))
            .then_some((None, Port::table(entry)));
    }
    None
}

/// The elements of its template a source reads ports of (`Arg::Elem`).
fn elem_reads(source: &Source) -> Vec<ElemId> {
    let elem = |a: &Arg| match *a {
        Arg::Elem(x, _) => Some(x),
        _ => None,
    };
    match source {
        Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(a) | ScopeConst::SeedOr(a, _))) => {
            elem(a).into_iter().collect()
        }
        Source::Leaf(_) => Vec::new(),
        Source::Flow(Flow::Alias(a)) => elem(a).into_iter().collect(),
        Source::Flow(Flow::Op(_, args)) => args.iter().filter_map(elem).collect(),
        Source::Flow(_) => Vec::new(),
        Source::Specialize(_, a, b) => {
            let mut out = elem_reads(a);
            out.extend(elem_reads(b));
            out
        }
    }
}
