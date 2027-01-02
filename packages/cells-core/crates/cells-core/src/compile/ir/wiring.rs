//! Wiring, how a planner says where each of an element's ports gets its
//! value ([`ElemWiring`], [`Wire`]), and what gave a given leaf
//! ([`GivenId`]): an attribute, the children, or a parameter.

use crate::compile::*;
use crate::components::PropFrom;

/// An attribute a component's planner reads, as its `attributes { .. }`
/// declares it: its name and its position among the type's declarations.
/// Only `component!` makes one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attr(&'static str, u8);

impl Attr {
    /// An attribute a component declares; only `component!` calls this.
    #[doc(hidden)]
    pub(crate) const fn declared(name: &'static str, index: u8) -> Attr {
        Attr(name, index)
    }

    /// Its name, as the source spells it (ignoring case).
    pub(crate) const fn name(self) -> &'static str {
        self.0
    }

    /// Its position among its type's declarations ([`Record`](crate::compile::ir::record::Record)).
    pub(crate) const fn index(self) -> usize {
        self.1 as usize
    }
}

/// A parameter a planner introduces that no attribute gives: a named given
/// leaf with a default (a line's distance along its direction). Only
/// `component!` makes one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Param(&'static str);

impl Param {
    /// A parameter a component declares; only `component!` calls this.
    #[doc(hidden)]
    pub(crate) const fn declared(name: &'static str) -> Param {
        Param(name)
    }

    pub(crate) const fn name(self) -> &'static str {
        self.0
    }
}

/// What gave a given leaf its value: an attribute (its `k`-th leaf: a
/// point's two coordinates, a list's points), the element's children, or a
/// parameter the planner introduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum GivenId {
    Attr(Attr, u32),
    /// The `k`-th leaf of what the children give (a point's `(a, b)`).
    Children(u32),
    Param(Param),
    /// The `k`-th of a parameter the planner introduces many of (a
    /// cobweb's vertices as placed).
    ParamAt(Param, u32),
    /// A load-time draw ([`ElemWiring::draw`]): not a given value, but
    /// shared by a copy as one is (ADR 0059).
    Draw,
}

impl GivenId {
    /// What saved state names a hidden port holding it by: the attribute's
    /// or the parameter's name, and the leaf's position after the first
    /// (`_through3`), under a `_` so it is never a prop's name.
    pub(crate) fn key(self) -> String {
        match self {
            GivenId::Attr(a, 0) => format!("_{}", a.name()),
            GivenId::Attr(a, k) => format!("_{}{k}", a.name()),
            GivenId::Children(0) => "_children".to_string(),
            GivenId::Children(k) => format!("_children{k}"),
            GivenId::Param(p) => format!("_{}", p.name()),
            GivenId::ParamAt(p, k) => format!("_{}{k}", p.name()),
            GivenId::Draw => "_draw".to_string(),
        }
    }
}

/// What a load-time draw depends on, as its planner declares it
/// ([`ElemWiring::draw`]): the attributes whose values decide what is
/// drawn from it (a sequence's bounds, how many are drawn), and whether
/// the children do (the operands a shuffle orders). A copy that gives
/// none of them shares its referent's draw, and one that gives any draws
/// its own (ADR 0059).
#[derive(Debug, Clone, Copy)]
pub(crate) struct DrawOn {
    pub(crate) attrs: &'static [Attr],
    pub(crate) children: bool,
    /// A sampler's count of redraws (`resample`, #3011), which its draw is
    /// drawn again by; none for a selection, which draws once.
    pub(crate) resample: Option<Port>,
}

/// A point a planner uses when the author gives none: the parameters its
/// coordinates are, and their value.
pub(crate) type DefaultPoint = ([Param; 2], [f64; 2]);

/// One port's source and, when it is a given leaf, what gave it.
#[derive(Debug, Clone)]
pub(crate) struct Wire {
    pub(crate) source: Source,
    given: Option<GivenId>,
}

impl From<Source> for Wire {
    fn from(source: Source) -> Self {
        Wire {
            source,
            given: None,
        }
    }
}

impl Wire {
    /// A given value `v`, the `k`-th leaf of what `id` gives: state when a
    /// student's action can write it.
    pub(crate) fn given(id: GivenId, v: f64) -> Self {
        Wire {
            source: Source::given(v),
            given: Some(id),
        }
    }
    /// A given number held as a number alone, whatever exact one it was
    /// written as (ADR 0141).
    pub(crate) fn inexact(mut self) -> Self {
        if let Source::Leaf(Leaf::Given(_, exact)) = &mut self.source {
            *exact = StrId::NONE;
        }
        self
    }
    /// A given value `v` of attribute `attr` (its first leaf).
    pub(crate) fn given_by(attr: Attr, v: f64) -> Self {
        Wire::given(GivenId::Attr(attr, 0), v)
    }
    /// A parameter at its default `v`.
    pub(crate) fn param(param: Param, v: f64) -> Self {
        Wire::given(GivenId::Param(param), v)
    }
    /// A given value of `id` whose initial value is the value of `arg`
    /// when the cell is first built ([`ScopeConst::SeedOf`]): state a
    /// student's action can write, starting where another value is.
    pub(crate) fn seeded(id: GivenId, arg: Arg) -> Self {
        Wire {
            source: Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg))),
            given: Some(id),
        }
    }
    /// A port planned as `source` that holds what is written to it,
    /// saved and shared by what `id` names: a simplified math's text
    /// alone, whose state is its expression as written (#4325).
    pub(crate) fn given_as(id: GivenId, source: Source) -> Self {
        Wire {
            source,
            given: Some(id),
        }
    }
    /// A given text value, given by `attr`, initially the string `id`.
    pub(crate) fn given_text(id: GivenId, text: StrId) -> Self {
        Wire {
            source: Source::Leaf(Leaf::GivenText(Some(text))),
            given: Some(id),
        }
    }
    /// A given math value, given by `id`, initially the expression
    /// `tree`, or blank.
    pub(crate) fn given_math(id: GivenId, tree: Option<Tree<RefId>>) -> Self {
        Wire {
            source: Source::Leaf(Leaf::given_math(tree)),
            given: Some(id),
        }
    }
    /// A constant, not NaN: a value not given is
    /// `absent`, one the element cannot have `undefined`.
    pub(crate) fn constant(v: f64) -> Self {
        assert!(
            !v.is_nan(),
            "Wire::constant(NaN): use Wire::absent, or Wire::undefined after a warning"
        );
        Source::constant(v).into()
    }
    /// The missing value (ADR 0046), the blank, as a constant: a point's
    /// coordinate past its dimension (#2989).
    pub(crate) fn missing() -> Self {
        Source::constant(crate::program::MISSING).into()
    }
    /// A value not given (`NO_VALUE`), as a constant.
    pub(crate) fn absent() -> Self {
        Source::absent().into()
    }
    /// A value the element cannot have, as `warned` explains: NaN.
    pub(crate) fn undefined(warned: Warned) -> Self {
        Source::undefined(warned).into()
    }
    /// An alias of the element's own port.
    pub(crate) fn own(port: Port) -> Self {
        Source::own(port).into()
    }
    /// An operator over the element's own ports.
    pub(crate) fn computed(op: OpSpec, args: Vec<Port>) -> Self {
        Source::computed(op, args).into()
    }
    /// The prop at `port` as the type's table computes it from its other
    /// props.
    pub(crate) fn from_table(component_type: ComponentType, port: Port) -> Self {
        let i = port.index();
        match component_type.prop_defs()[i].from {
            PropFrom::Computed { .. }
                if crate::compile::unread_derived(component_type.prop_defs()[i]) =>
            {
                Source::absent().into()
            }
            PropFrom::Computed { op, args } => Source::from_def(op, &args).into(),
            PropFrom::Aggregate(a) => Source::aggregate(a).into(),
            _ => unreachable!(
                "{} is not computed by the table",
                component_type.prop_defs()[i].name
            ),
        }
    }
    /// A scalar as its source plans it: a literal is a given leaf of `id`,
    /// anything else what it computes.
    pub(crate) fn scalar(source: Source, id: GivenId) -> Self {
        match source {
            // A coordinate written as a symbol too, `(2x, 2)`, which holds
            // what is written to it; and one a copy seeds with a value as
            // made, which a reader moves on its own (#5310).
            Source::Leaf(Leaf::Given(..) | Leaf::Scope(ScopeConst::SeedOf(_)))
            | Source::Flow(Flow::Symbol(_)) => Wire {
                source,
                given: Some(id),
            },
            other => other.into(),
        }
    }
    /// What the attribute `attr` gives when it was written, `source` as
    /// the record holds it ([`Wire::scalar`], its first leaf); none when
    /// it was not, for the planner to say what stands in its place
    /// (`.unwrap_or(Wire::absent())`, `.unwrap_or_else(||
    /// Wire::given_by(attr, 1.0))`).
    pub(crate) fn attr(attr: Attr, source: Option<Source>) -> Option<Self> {
        source.map(|s| Wire::scalar(s, GivenId::Attr(attr, 0)))
    }
    /// A given point as `point` plans it, else the default with its
    /// parameters.
    pub(crate) fn point_or_default(
        p: Option<&GivenPoint>,
        attr: Attr,
        k: usize,
        (params, default): DefaultPoint,
    ) -> [Self; 2] {
        match p {
            Some(p) => Self::point(p, attr, k),
            None => std::array::from_fn(|j| Self::param(params[j], default[j])),
        }
    }
    /// The `k`-th point of attribute `attr`: a literal coordinate is a
    /// given leaf of the attribute, the `2k + j`-th.
    pub(crate) fn point(p: &GivenPoint, attr: Attr, k: usize) -> [Self; 2] {
        Self::point_given(p, |j| GivenId::Attr(attr, (2 * k + j) as u32))
    }
    /// A point's two coordinates, a literal coordinate a given leaf whose
    /// identity `id` names by coordinate.
    pub(crate) fn point_given(p: &GivenPoint, id: impl Fn(usize) -> GivenId) -> [Self; 2] {
        std::array::from_fn(|j| Wire::scalar(p.coord(j), id(j)))
    }
}

/// How each of an element's ports gets its value, as its planner builds
/// it: the public ports (the table's props, then the list's points), then
/// hidden ports holding helper values that the props read like any own
/// port.
pub(crate) struct ElemWiring {
    component_type: ComponentType,
    /// Each port's source, by [`Port::index`].
    props: Vec<Option<Source>>,
    /// How many entries the list holds after the table's props: two ports
    /// a point, one a value (`ComponentType::list_width`).
    n_points: usize,
    /// The kind of the entries, when the element decides it (ADR 0053).
    own_entry: Option<EntryKind>,
    /// Which port holds each given leaf, by what gave it.
    given: HashMap<GivenId, Port>,
    /// What the element's draw depends on, when it draws one.
    draw_on: Option<DrawOn>,
    /// Which ports hold the count of a collection read up to a cap
    /// (`ElemPlan::capped`).
    capped: Vec<Capped>,
    /// Whether only the run knows the list's live length.
    varies: bool,
    /// The port that reads its count as written (`ElemPlan::count_read`).
    pub(in crate::compile) count_read: Option<Port>,
}

/// A plan's value that can be absent: what a table's flags that hold the
/// element are until the compile plans them (ADR 0087).
pub(crate) trait Absent {
    /// Nothing planned.
    fn absent() -> Self;
}

impl Absent for Source {
    fn absent() -> Self {
        Source::absent()
    }
}

impl Absent for Wire {
    fn absent() -> Self {
        Wire::absent()
    }
}

/// The props of an element planned from its type's table, one per table
/// prop by its port.
pub(crate) struct TableProps(Vec<Option<Source>>);

impl TableProps {
    /// One unplanned prop per prop of `component_type`'s table.
    pub(in crate::compile) fn of(component_type: ComponentType) -> Self {
        TableProps(vec![None; component_type.prop_defs().len()])
    }

    /// The props in table order, each planned.
    pub(in crate::compile) fn finish(self) -> Vec<Source> {
        self.0
            .into_iter()
            .enumerate()
            .map(|(i, p)| p.unwrap_or_else(|| panic!("table prop {i} left unplanned")))
            .collect()
    }
}

impl std::ops::Index<Port> for TableProps {
    type Output = Option<Source>;
    fn index(&self, port: Port) -> &Option<Source> {
        &self.0[port.index()]
    }
}

impl std::ops::IndexMut<Port> for TableProps {
    fn index_mut(&mut self, port: Port) -> &mut Option<Source> {
        &mut self.0[port.index()]
    }
}

/// `props`, wiring for an element of `component_type`, with every prop
/// the type's table declares an aggregate ([`PropFrom::Aggregate`]) planned
/// so, whatever else the element inherits or copies: a copy of a section
/// is numbered among its own siblings and scores what is inside it.
pub(crate) fn mark_aggregates(component_type: ComponentType, props: &mut [Source]) {
    for (def, p) in component_type.prop_defs().iter().zip(props.iter_mut()) {
        if let PropFrom::Aggregate(a) = def.from {
            *p = Source::aggregate(a);
        }
    }
}

impl ElemWiring {
    /// Wiring for an element of `component_type`, one public port per prop
    /// in its table, each set by its name (`Props::PORTS`).
    pub(crate) fn of(component_type: ComponentType) -> Self {
        // The flags that hold the element are the compile's to plan, after
        // the planner (ADR 0087): absent until then.
        let props = component_type
            .prop_defs()
            .iter()
            .map(|d| matches!(d.from, PropFrom::Hold | PropFrom::Style).then(Source::absent))
            .collect();
        ElemWiring {
            component_type,
            props,
            n_points: 0,
            own_entry: None,
            given: HashMap::default(),
            draw_on: None,
            capped: Vec::new(),
            varies: false,
            count_read: None,
        }
    }

    /// Wiring for an element of `component_type`, whose table's ports are
    /// planned elsewhere, going on from the `hidden` ports it has so far.
    pub(crate) fn continuing(component_type: ComponentType, hidden: Vec<Source>) -> Self {
        let mut wiring = Self::of(component_type);
        wiring.props.extend(hidden.into_iter().map(Some));
        wiring
    }

    /// Wiring for an element of `component_type` whose list holds
    /// `n_points` entries after the table's props: two public ports a point
    /// (`item`), one a value (`entry`).
    pub(crate) fn with_list(component_type: ComponentType, n_points: usize) -> Self {
        debug_assert!(component_type.has_list_ports());
        let mut wiring = Self::of(component_type);
        wiring.n_points = n_points;
        wiring.props.resize(wiring.n_public(), None);
        wiring
    }

    /// Wiring for an element of `component_type`, a type whose entries
    /// are its operands' ([`EntryKind::Any`]), whose list holds `n`
    /// entries of kind `entry`, which the element decides (ADR 0053):
    /// [`EntryKind::width`] public ports an entry, set by
    /// `set_entry_cells`.
    pub(crate) fn with_entries(component_type: ComponentType, n: usize, entry: EntryKind) -> Self {
        let mut wiring = Self::of(component_type);
        wiring.n_points = n;
        wiring.own_entry = Some(entry);
        wiring.props.resize(wiring.n_public(), None);
        wiring
    }

    /// The layout of the list: the type's, with the entries the element
    /// decides.
    fn shape(&self) -> ListShape {
        ListShape::new(self.component_type, self.own_entry)
    }

    /// How many of the ports are public: the table's props and the list's
    /// points.
    fn n_public(&self) -> usize {
        self.component_type.prop_defs().len() + self.shape().list_props(self.n_points)
    }

    /// The entries' cells, `width` wires an entry in order, which fill
    /// the public ports after the table's props, for a list of any width.
    pub(crate) fn set_entry_cells(&mut self, cells: Vec<Wire>) {
        assert_eq!(
            cells.len(),
            self.n_points * self.shape().width(),
            "the wiring holds the entries' cells"
        );
        let start = self.component_type.prop_defs().len();
        for (i, w) in cells.into_iter().enumerate() {
            self.props[start + i] = Some(w.source);
            if let Some(id) = w.given {
                self.given.insert(id, Port::table(start + i));
            }
        }
    }

    /// The port holding entry `k` (0-based) of a value list (ADR 0041).
    pub(crate) fn entry(&self, k: usize) -> Port {
        assert!(
            k < self.n_points && self.shape().width() == 1,
            "entry {k} of a value list of {}",
            self.n_points
        );
        Port::table(self.component_type.prop_defs().len() + k)
    }

    /// A value list's entries, which fill the public ports after the
    /// table's props (`entry`), with their given leaves.
    pub(crate) fn set_entries(&mut self, entries: Vec<Wire>) {
        assert_eq!(entries.len(), self.n_points, "the wiring holds the entries");
        for (k, e) in entries.into_iter().enumerate() {
            let port = self.entry(k);
            self.props[port.index()] = Some(e.source);
            if let Some(id) = e.given {
                self.given.insert(id, port);
            }
        }
    }

    /// Each entry of a value list a value written over the one planned
    /// (a draw), kept while the planned value is the one it was written
    /// over (`VecOp::SequenceWritten`, keyed by it): what a select with
    /// `fixed` written takes, which its hold decides (#3892). Three given
    /// leaves per entry hold the value written, missing while none is,
    /// and the planned value it was written over; a reload keeps them.
    /// `none` is the leaf of the entries' type that holds nothing.
    pub(crate) fn written_over_entries(&mut self, none: Leaf) {
        for k in 0..self.n_points {
            let port = self.entry(k);
            let planned = self.props[port.index()]
                .take()
                .expect("an entry planned before a value is written over it");
            let held = self.hidden(planned);
            // An output of a vector the entry held (a select's draws, whose
            // other picks are its outputs) is the hidden port's now, not
            // the value written over it (CORE-REQUESTS row 183).
            for source in self.props.iter_mut().flatten() {
                if let Source::Flow(Flow::VecOut(p, _)) = source
                    && *p == port
                {
                    *p = held;
                }
            }
            // A given leaf the entry held is the hidden port's now.
            #[allow(clippy::iter_over_hash_type, reason = "each moves its own port")]
            for p in self.given.values_mut() {
                if *p == port {
                    *p = held;
                }
            }
            let k = k as u32;
            let mut given = |j: u32, leaf: &Leaf| {
                let id = GivenId::Children(3 * k + j);
                self.hidden_wire(Wire::given_as(id, Source::Leaf(leaf.clone())))
            };
            let number = Leaf::Given(NO_VALUE, StrId::NONE);
            let (written, at, none) = (given(0, &none), given(1, &none), given(2, &number));
            let zero = self.hidden(Source::constant(0.0));
            self.props[port.index()] = Some(Source::computed(
                OpSpec::Vec(VecOp::SequenceWritten),
                vec![held, written, at, none, held, zero],
            ));
        }
    }

    /// The list's named sequence `name` (ADR 0053, ADR 0086), one wire
    /// per cell of each entry (a point's x then y, ADR 0091), which fill
    /// its public ports after the entries.
    pub(crate) fn set_sequence(&mut self, name: &str, wires: Vec<Wire>) {
        let shape = self.shape();
        let i = shape
            .sequence_position(name)
            .unwrap_or_else(|| panic!("no sequence `{name}` on <{}>", self.component_type.tag()));
        let slots = shape.sequence_slots(self.n_public(), i);
        self.fill(slots, wires);
    }

    /// The ports of the named sequence `name` (ADR 0086), one per entry,
    /// in order: what an instruction over them reads (a math's `entries`,
    /// whose tuple its `expr` is).
    pub(crate) fn sequence_ports(&self, name: &str) -> Vec<Port> {
        let shape = self.shape();
        let i = shape
            .sequence_position(name)
            .unwrap_or_else(|| panic!("no sequence `{name}` on <{}>", self.component_type.tag()));
        shape
            .sequence_slots(self.n_public(), i)
            .map(Port::table)
            .collect()
    }

    /// A capped list's hide sequence (ADR 0086), one wire per entry: the
    /// `hide` a made row of that entry aliases.
    pub(crate) fn set_hides(&mut self, wires: Vec<Wire>) {
        let slots = self.shape().hide_slots(self.n_public());
        assert!(
            self.n_points == 0 || !slots.is_empty(),
            "a hide sequence on a list that is not capped"
        );
        self.fill(slots, wires);
    }

    /// A list's own-hide sequence (`ListProp::own_hides`), one wire per
    /// entry: the `hide` of the component the entry shows, its own.
    pub(crate) fn set_own_hides(&mut self, wires: Vec<Wire>) {
        let slots = self.shape().own_hide_slots(self.n_public());
        self.fill(slots, wires);
    }

    /// A capped list's hide sequence, each entry 1 past the live length
    /// `live` and else `also` (the list's own `hide`), as an entry is
    /// hidden by its list (ADR 0041 decision 2).
    pub(crate) fn hide_past(&mut self, live: Port, also: Option<Port>) {
        // A `hide` written nowhere is blank, which hides nothing: read as
        // whether it holds, else a blank list's rows would show past the
        // live length (`Max` keeps a blank).
        // None are within it while it holds: one port for them all, so an
        // entry of a long list costs one more.
        let live = match also {
            Some(also) => {
                let hidden = self.hidden(Source::computed(OpSpec::Truthy, vec![also]));
                let one = self.hidden(Source::constant(1.0));
                let shown = self.hidden(Source::computed(OpSpec::Sub, vec![one, hidden]));
                self.hidden(Source::computed(OpSpec::Mul, vec![live, shown]))
            }
            None => live,
        };
        let hides = (1..=self.n_points)
            .map(|k| Source::computed_k(OpSpec::Lt, live, k as f64).into())
            .collect();
        self.set_hides(hides);
    }

    /// The element's own `hide`, where its type has one: what a capped
    /// list's rows hide with.
    pub(crate) fn own_hide(&self) -> Option<Port> {
        self.component_type.prop_index("hide").map(Port::table)
    }

    /// The type of the element wired.
    pub(crate) fn component_type(&self) -> ComponentType {
        self.component_type
    }

    /// Port `count` holds the count of a collection whose first `read`
    /// items alone are read, of `most` it could be compiled to read.
    pub(crate) fn caps(&mut self, count: Port, read: usize, most: usize) {
        self.capped.push(Capped {
            count,
            read: read as u32,
            most: most as u32,
        });
    }

    /// The ports [`caps`](Self::caps) was given.
    pub(in crate::compile) fn capped(&self) -> &[Capped] {
        &self.capped
    }

    /// Whether the live length of the list is one only the run knows
    /// ([`length_varies`](Self::length_varies)).
    pub(crate) fn varies(&self) -> bool {
        self.varies
    }

    /// Says a collection whose count a value gives is among the entries.
    pub(crate) fn length_varies(&mut self) {
        self.varies = true;
    }

    /// A capped list's live length `live` (ADR 0041 decision 2), which
    /// its live prop aliases, each row hidden past it or with the list
    /// (its `hide`).
    pub(crate) fn set_live(&mut self, live: Port) {
        let ty = self.component_type;
        if let Some(i) = ty.live_len() {
            self.props[i] = Some(Source::own(live));
        }
        let hide = ty.prop_index("hide").map(Port::table);
        self.hide_past(live, hide);
    }

    /// Fills public ports `slots` with `wires`, one each.
    fn fill(&mut self, slots: std::ops::Range<usize>, wires: Vec<Wire>) {
        assert_eq!(wires.len(), slots.len(), "one per entry");
        for (i, w) in slots.zip(wires) {
            self.props[i] = Some(w.source);
            if let Some(id) = w.given {
                self.given.insert(id, Port::table(i));
            }
        }
    }

    /// The two ports holding the coordinates of list point `k` (0-based),
    /// which the wiring holds.
    pub(crate) fn item(&self, k: usize) -> [Port; 2] {
        assert!(
            k < self.n_points && self.component_type.lists_points(),
            "list point {k} of a list of {} points",
            self.n_points
        );
        let first = self.component_type.prop_defs().len() + 2 * k;
        [Port::table(first), Port::table(first + 1)]
    }

    /// The ports of every list point, in order (`item`).
    pub(crate) fn items(&self) -> impl Iterator<Item = [Port; 2]> + '_ {
        (0..self.n_points).map(|k| self.item(k))
    }

    /// The element's load-time draw (ADR 0037): a hidden port holding a
    /// number in `[0, 1)` from the seed and the element's key, a scope
    /// constant, which `on` says what decides. A copy shares it with its
    /// referent unless the copy gives something it depends on (ADR 0059).
    /// One a type.
    pub(crate) fn draw(&mut self, on: DrawOn) -> Port {
        assert!(self.draw_on.is_none(), "one draw an element");
        let port = self.hidden(Source::Leaf(Leaf::Scope(ScopeConst::Draw)));
        self.given.insert(GivenId::Draw, port);
        self.draw_on = Some(on);
        port
    }

    /// What the element's draw depends on, when it draws one.
    pub(in crate::compile) fn draw_on(&self) -> Option<DrawOn> {
        self.draw_on
    }

    /// The hidden ports after the first `k`, in order, of wiring made by
    /// [`Self::of`]: what a plan made by its table pushes after the
    /// table's props.
    pub(in crate::compile) fn hidden_after(self, k: usize) -> Vec<Source> {
        let start = self.n_public() + k;
        self.props
            .into_iter()
            .skip(start)
            .map(|p| p.expect("a hidden port is planned"))
            .collect()
    }

    /// A hidden port planned as `source`.
    pub(crate) fn hidden(&mut self, source: Source) -> Port {
        self.props.push(Some(source));
        // Past the most an element holds, the element is refused once
        // planned (`limits::MAX_PORTS`): no port past it is read.
        Port::saturating(self.props.len() - 1)
    }
    /// How many ports are planned so far, the public ones among them.
    pub(crate) fn n_ports(&self) -> usize {
        self.props.len()
    }
    /// The texts of the element's content held in the hidden ports past the
    /// first `n`, the text of each case of a conditional, are its state: an
    /// entry lands in the one shown, and is saved by its place among them.
    pub(crate) fn hold_texts_after(&mut self, n: usize) {
        let texts = (n..self.props.len())
            .filter(|&i| matches!(self.props[i], Some(Source::Leaf(Leaf::GivenText(_)))));
        for (k, i) in (0..).zip(texts) {
            (self.given).insert(GivenId::Children(k), Port::saturating(i));
        }
    }
    /// The weight `source`, an answer's or a container's written one,
    /// scores by: 1, as with none written, while a reference in it gives
    /// no finite number, so no score is `NaN` (#4813).
    pub(crate) fn held_weight(&mut self, source: Source) -> Source {
        if source.literal().is_some() {
            return source;
        }
        let raw = self.hidden(source);
        Source::computed_k(OpSpec::FiniteTo, raw, 1.0)
    }
    /// The credit of an award or a choice, held from 0 to 1 as the current
    /// core caps it, from port `at`, which holds `written`: 0 while a
    /// reference in it gives no finite number. A request projects onto the
    /// bounds (ADR 0077).
    pub(crate) fn held_credit(&mut self, written: &Source, at: Port) -> Source {
        let mut read = at;
        if written.literal().is_none() {
            read = self.hidden(Source::computed_k(OpSpec::FiniteTo, at, 0.0));
        }
        let lo = self.hidden(Source::constant(0.0));
        let hi = self.hidden(Source::constant(1.0));
        Source::vector(VecOp::Clamp, vec![read, lo, hi])
    }
    /// Two hidden ports holding the `k`-th point of attribute `attr`, a
    /// literal coordinate a given leaf of it.
    pub(crate) fn hidden_point_of(&mut self, p: &GivenPoint, attr: Attr, k: usize) -> [Port; 2] {
        Wire::point(p, attr, k).map(|w| self.hidden_wire(w))
    }
    /// Two hidden ports holding a point's coordinates.
    pub(crate) fn hidden_point(&mut self, p: &GivenPoint) -> [Port; 2] {
        [self.hidden(p.coord(0)), self.hidden(p.coord(1))]
    }
    /// The port holding the given leaf `id` gave, if one does.
    pub(crate) fn given_port(&self, id: GivenId) -> Option<Port> {
        self.given.get(&id).copied()
    }
    /// How `port` is planned, if it is yet.
    pub(in crate::compile) fn source_of(&self, port: Port) -> Option<&Source> {
        self.props.get(port.index())?.as_ref()
    }
    /// A hidden port planned as `p`, holding its given leaf if any.
    pub(crate) fn hidden_wire(&mut self, p: Wire) -> Port {
        let port = self.hidden(p.source);
        if let Some(id) = p.given {
            self.given.insert(id, port);
        }
        port
    }
    /// Hidden ports holding the outputs of a vector instruction over own
    /// ports, consecutive, in order: what a type uses and does not show (a
    /// rectangle's two opposite corners).
    pub(crate) fn hidden_vector(&mut self, op: VecOp, args: Vec<Port>) -> Vec<Port> {
        let head = self.hidden(Source::vector(op, args));
        self.outputs(head, op.n_out())
    }
    /// The `n` consecutive hidden ports of a multi-output instruction
    /// headed at `head`: the head, then each output after it.
    pub(crate) fn outputs(&mut self, head: Port, n: usize) -> Vec<Port> {
        let mut ports = vec![head];
        for k in 1..n {
            ports.push(self.hidden(Source::Flow(Flow::VecOut(head, byte(k)))));
        }
        ports
    }
    /// `hidden_vector` over arguments that may be literals (`Arg::Const`)
    /// as well as own ports: a point's constraint program (ADR 0080).
    pub(crate) fn hidden_vector_args(&mut self, op: VecOp, args: Vec<Arg>) -> Vec<Port> {
        let head = self.hidden(Source::op(OpSpec::Vec(op), args));
        self.outputs(head, op.n_out())
    }
    /// A hidden port holding parameter `param` at `value`.
    pub(crate) fn param(&mut self, param: Param, value: f64) -> Port {
        self.hidden_wire(Wire::param(param, value))
    }
    /// Every table prop's port, from a typed plan's fields in table order
    /// (`Props::into_iter`), with their given leaves.
    pub(crate) fn set_public(&mut self, props: impl IntoIterator<Item = Wire>) {
        for (i, p) in props.into_iter().enumerate() {
            self.props[i] = Some(p.source);
            if let Some(id) = p.given {
                self.given.insert(id, Port::table(i));
            }
        }
    }
    /// The table's props from what the type's planner plans of them (its
    /// `Planned`), each wire with its port and its given leaf. A prop the
    /// table gives itself and the planner left alone is wired here: a
    /// computed or an aggregate one as the table says
    /// ([`Wire::from_table`]), an anchor's coordinate absent, until the
    /// element's `anchor` is planned, and a list's length as many as the
    /// wiring holds.
    pub(crate) fn set_planned(&mut self, planned: impl IntoIterator<Item = (Port, Wire)>) {
        for (port, p) in planned {
            self.props[port.index()] = Some(p.source);
            if let Some(id) = p.given {
                self.given.insert(id, port);
            }
        }
        self.plan_the_rest();
    }

    /// Every prop `set_planned` was not given: a computed or aggregated
    /// prop from the type's table, a view's absent, a list's length. Not
    /// generic, so the callers' copies of `set_planned` share it.
    #[inline(never)]
    fn plan_the_rest(&mut self) {
        let ty = self.component_type;
        for (i, def) in ty.prop_defs().iter().enumerate() {
            if self.props[i].is_some() {
                continue;
            }
            self.props[i] = match def.from {
                PropFrom::Computed { .. } | PropFrom::Aggregate(_) => {
                    Some(Wire::from_table(ty, Port::table(i)).source)
                }
                PropFrom::Anchor { .. } | PropFrom::Display | PropFrom::Hold | PropFrom::Style => {
                    Some(Source::absent())
                }
                PropFrom::ListLen => Some(Source::constant(self.n_points as f64)),
                _ => None,
            };
        }
    }
    /// The source planned for `port`, taken out (absent there until it is
    /// replaced).
    pub(crate) fn take(&mut self, port: Port) -> Source {
        self.props[port.index()]
            .replace(Source::absent())
            .unwrap_or_else(Source::absent)
    }

    /// What prop `port` was planned as, held in a hidden port, its given
    /// leaves with it.
    pub(crate) fn hide(&mut self, port: Port) -> Port {
        let source = self.take(port);
        let held = self.hidden(source);
        for at in self.given.values_mut().filter(|at| **at == port) {
            *at = held;
        }
        held
    }

    /// `source` planned for `port` in place of what was.
    pub(crate) fn replace(&mut self, port: Port, source: Source) {
        self.props[port.index()] = Some(source);
    }

    /// Prop `port`'s source held in a hidden port, for one that `op` makes
    /// of it to take its place.
    pub(crate) fn wrap(&mut self, port: Port, op: OpSpec) {
        if let Some(source) = self.props[port.index()].take() {
            let held = self.hidden(source);
            self.replace(port, Source::computed(op, vec![held]));
        }
    }

    /// `set_public` for a typed plan of sources that hold no shared state.
    /// One prop, at `port`, with its given leaf: for a planner that fills
    /// its table's start by position (`set_public`) and a prop after it.
    pub(crate) fn set_prop(&mut self, port: Port, p: Wire) {
        self.props[port.index()] = Some(p.source);
        if let Some(id) = p.given {
            self.given.insert(id, port);
        }
    }
    pub(crate) fn set_public_sources(&mut self, props: impl IntoIterator<Item = Source>) {
        self.set_public(props.into_iter().map(Wire::from));
    }
    /// The source planned for the public `port`, taken so another can be
    /// planned over it.
    pub(crate) fn take_prop(&mut self, port: Port) -> Option<Source> {
        self.props[port.index()].take()
    }
    /// The list's points, which fill the public ports after the table's
    /// props (`item`), with their given leaves.
    pub(crate) fn set_list(&mut self, points: Vec<[Wire; 2]>) {
        assert_eq!(
            points.len(),
            self.n_points,
            "the wiring holds the list's points"
        );
        for (k, point) in points.into_iter().enumerate() {
            let ports = self.item(k);
            for (port, p) in ports.into_iter().zip(point) {
                self.props[port.index()] = Some(p.source);
                if let Some(id) = p.given {
                    self.given.insert(id, port);
                }
            }
        }
    }
    /// `vector` for as many consecutive ports as the operator has outputs,
    /// from `head` (a list's points, which a polygon's `Shape` moves).
    pub(crate) fn vector_from(head: Port, op: VecOp, args: Vec<Port>, consts: &[f64]) -> Vec<Wire> {
        let args: Vec<Arg> = args
            .into_iter()
            .map(Arg::Own)
            .chain(consts.iter().map(|&k| Arg::Const(k)))
            .collect();
        (0..op.n_out())
            .map(|k| {
                if k == 0 {
                    Source::op(OpSpec::Vec(op), args.clone()).into()
                } else {
                    Source::Flow(Flow::VecOut(head, byte(k))).into()
                }
            })
            .collect()
    }
    /// The outputs of a vector instruction over own ports, for the public
    /// ports `at`, which must be consecutive: the head at `at[0]`, output
    /// `k` at `at[k]`.
    pub(crate) fn vector<const N: usize>(at: [Port; N], op: VecOp, args: Vec<Port>) -> [Wire; N] {
        assert_eq!(op.n_out(), N, "a vector operator's outputs are its ports");
        assert!(
            at.iter()
                .enumerate()
                .all(|(k, a)| a.index() == at[0].index() + k),
            "a vector operator's outputs are consecutive ports"
        );
        std::array::from_fn(|k| {
            if k == 0 {
                Source::vector(op, args.clone()).into()
            } else {
                Source::Flow(Flow::VecOut(at[0], byte(k))).into()
            }
        })
    }

    /// Which port holds each given leaf, by what gave it.
    pub(in crate::compile) fn given(&self) -> &HashMap<GivenId, Port> {
        &self.given
    }

    /// Whether `port` is planned as a given value: a number, or an
    /// expression (a math input's typed one, which a copy shares or seeds).
    /// A given text is when it is content, or an input's `prefill` (what a
    /// `<textInput>` holds), or state the planner adds (an input's edit,
    /// `immediateEdit`, shared as its base is: CORE-REQUESTS row 112), and
    /// not when a setting: a text setting a copy doesn't write (a
    /// `<video>`'s `size`) follows the copy's own settings. A coordinate
    /// written as a symbol (`(2x, 2)`) is as a number is.
    pub(in crate::compile) fn is_given(&self, port: Port, id: GivenId) -> bool {
        match self.props[port.index()] {
            Some(
                Source::Leaf(Leaf::Given(_, _) | Leaf::GivenMath(_))
                | Source::Flow(Flow::Symbol(_)),
            ) => true,
            Some(Source::Leaf(Leaf::GivenText(_))) => match id {
                GivenId::Children(_) => true,
                GivenId::Attr(a, _) => a.name() == "prefill",
                GivenId::Param(_) | GivenId::ParamAt(..) => true,
                GivenId::Draw => false,
            },
            _ => false,
        }
    }

    /// Every port's source, by [`Port::index`], and how many points the list
    /// holds: what an element's plan keeps of it.
    /// Wiring over the ports of a plan already made, to add hidden ports
    /// after them ([`Self::into_ports`] gives them back).
    pub(crate) fn resume(component_type: ComponentType, ports: Vec<Source>) -> Self {
        let mut wiring = ElemWiring::of(component_type);
        wiring.props = ports.into_iter().map(Some).collect();
        wiring
    }

    /// The ports, after [`Self::resume`].
    pub(crate) fn into_ports(self) -> Vec<Source> {
        self.props
            .into_iter()
            .map(|p| p.unwrap_or_else(Source::absent))
            .collect()
    }

    /// Each source planned.
    pub(in crate::compile) fn sources_mut(&mut self) -> impl Iterator<Item = &mut Source> {
        self.props.iter_mut().flatten()
    }

    pub(crate) fn finish(mut self) -> (Vec<Source>, ListLen) {
        // A capped list whose planner sets no hide sequence (a selection
        // of a literal count, ADR 0129): each row hidden with the list.
        if self.component_type.live_len().is_some() && self.n_points > 0 {
            let hide = self.component_type.prop_index("hide");
            for slot in self.shape().hide_slots(self.n_public()) {
                if self.props[slot].is_none() {
                    self.props[slot] = Some(match hide {
                        Some(i) => Source::own(Port::table(i)),
                        None => Source::constant(0.0),
                    });
                }
            }
            // An entry whose component hides by nothing of its own.
            for slot in self.shape().own_hide_slots(self.n_public()) {
                if self.props[slot].is_none() {
                    self.props[slot] = Some(Source::constant(0.0));
                }
            }
        }
        let list = if let Some(entry) = self.own_entry {
            ListLen::Entries(self.n_points as u32, entry)
        } else if self.component_type.has_list_ports() {
            ListLen::Points(self.n_points as u32)
        } else {
            ListLen::None
        };
        // A display setting the type's planner leaves alone (an echo past
        // the prefix a reused planner fills) is absent, as `set_planned`
        // leaves it: `plan_display` plans it after the planner. A prop the
        // table computes, left alone so, is the table's.
        let ty = self.component_type;
        let defs = ty.prop_defs();
        let props = self
            .props
            .into_iter()
            .enumerate()
            .map(|(i, p)| match p {
                Some(p) => p,
                None if defs.get(i).is_some_and(|d| d.from == PropFrom::Display) => {
                    Source::absent()
                }
                None if defs.get(i).is_some_and(|d| {
                    matches!(d.from, PropFrom::Computed { .. } | PropFrom::Aggregate(_))
                }) =>
                {
                    Wire::from_table(ty, Port::table(i)).source
                }
                None => panic!("public prop {i} left unplanned"),
            })
            .collect();
        (props, list)
    }
}

/// One point of a point-list attribute (`through`, `vertices`, `endpoints`).
#[derive(Debug, Clone)]
pub(crate) enum GivenPoint {
    /// `$p`: a point-valued reference (two cells).
    Ref(RefId),
    /// The point of an iteration of a repeat written whole (`through="$r"`)
    /// whose count a value gives, which may make too few: the shape's own
    /// point stands for it then (LISTS-2.2, #5777).
    Iteration(RefId),
    /// `(a, b)`: two scalar sources.
    Tuple([Source; 2]),
    /// `(a, b, c)`: three, a point of a shape in space (ADR 0137).
    Tuple3([Source; 3]),
    /// Item `i` of a list prop: `$l.points` contributes one per item.
    Item(RefId, usize),
}

impl GivenPoint {
    pub(crate) fn coord(&self, j: usize) -> Source {
        match self {
            GivenPoint::Ref(p) | GivenPoint::Iteration(p) => Source::coord(*p, j),
            GivenPoint::Tuple(xy) => xy[j].clone(),
            GivenPoint::Tuple3(xyz) => xyz[j].clone(),
            GivenPoint::Item(p, i) => Source::item(*p, *i, j),
        }
    }

    /// Its two coordinates as written, where both are literal numbers
    /// (`(1, 2)`): a point no reader changes.
    pub(crate) fn literal(&self) -> Option<[f64; 2]> {
        match self {
            GivenPoint::Tuple([x, y]) => Some([x.literal()?, y.literal()?]),
            _ => None,
        }
    }

    /// Its third coordinate, in a shape in space (ADR 0137): None for a
    /// point the list gives two, or a reference.
    pub(crate) fn z(&self) -> Option<Source> {
        match self {
            GivenPoint::Tuple3(xyz) => Some(xyz[2].clone()),
            _ => None,
        }
    }
}
