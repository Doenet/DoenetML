//! Templates, one per repeat body, choice branch and the document, each
//! a table per stage (ADR 0031): outlining's rows ([`Outlined`]), boxing's
//! and planning's ([`Tables`]), sealing's ([`SealedTemplate`]) and the
//! check's ([`Checked`]), read together as a [`Template`]. Nothing here
//! names an iteration.

use crate::compile::*;

crate::index::index_type! {
    /// An element's stable key, as an index into the compile's [`Keys`](crate::compile::keys::Keys):
    /// what saved state names it by. Every instance of a template element
    /// shares its key; the scope tells them apart.
    pub struct ElemKey;
}

crate::index::index_type! {
    /// A template, indexing the compile's templates.
    pub(crate) struct TemplateId;
}

crate::index::index_type! {
    /// An element of a template, indexing its elements.
    pub(crate) struct ElemId;
}

/// A child of an element, as outlining made it: an element, text, or a `$ref`
/// child.
#[derive(Debug, Clone)]
pub(crate) enum Child {
    Elem(ElemId),
    Text(StrId),
    /// A `$ref` child: a copy or a number, decided when it resolves.
    Macro(RefChildId),
}

/// What an element holds under it beside its children: nothing, a repeat's
/// body, a collect's type, or a choice.
#[derive(Debug, Clone)]
pub(crate) enum Body {
    Plain,
    Repeat {
        template: TemplateId,
    },
    /// A `<collect>`, of the type its items are; with `numbers`, a collect
    /// of numbers, whose items are maths: each number, and each math while
    /// its value is a number (VALUES-1.8).
    Collect {
        component_type: ComponentType,
        numbers: bool,
    },
    /// A `<conditionalContent>` or `<select>`.
    Choice(ChoiceId),
}

/// How many points an element's list holds, which with its type's table
/// says which of its ports are public.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ListLen {
    /// No points after the table's props: a type without a given list, or
    /// one planned without its list.
    #[default]
    None,
    /// As many entries as planning made, after the table's props: two
    /// ports a point, one a value (`ComponentType::list_width`).
    Points(u32),
    /// As many entries as planning made, of the kind the element decides
    /// (a `<sort>` or `<shuffle>` of points or booleans, whose type's
    /// entries are its operands', ADR 0053): [`EntryKind::width`] ports
    /// an entry.
    Entries(u32, EntryKind),
    /// As many as its `extend` referent has: a bare or cloned copy of a
    /// type with a list, whose length is known only when built.
    AsReferent,
}

impl ListLen {
    /// How many entries the list holds, when planning knows.
    pub(crate) fn count(self) -> Option<u32> {
        match self {
            ListLen::Points(n) | ListLen::Entries(n, _) => Some(n),
            ListLen::None | ListLen::AsReferent => None,
        }
    }

    /// The kind of entry the element decides, if it does (ADR 0053).
    pub(crate) fn own_entry(self) -> Option<EntryKind> {
        match self {
            ListLen::Entries(_, entry) => Some(entry),
            _ => None,
        }
    }
}

/// The template itself, as the parent of its top-level elements.
pub(crate) const ROOT_SCOPE: ElemId = ElemId::NONE;

/// An element of a template, as outlining made it: its node, type and name, its
/// children, and what it extends.
#[derive(Debug, Clone)]
pub(crate) struct Elem {
    pub(crate) node: NodeId,
    pub(crate) component_type: ComponentType,
    pub(crate) name: StrId,
    /// Parent element within the template (`ROOT_SCOPE` at the top). A
    /// name is visible from every ancestor within the template.
    pub(crate) name_scope: ElemId,
    pub(crate) children: Vec<Child>,
    /// The reference the element's `extend` attribute names; a clone's
    /// names its original.
    pub(crate) extend: Option<RefId>,
    /// A child of a container copy (`<graph extend="$g"/>`): every prop
    /// aliases the original's, and the children are clones too.
    pub(crate) cloned: bool,
    /// What it is made from its referent as (ADR 0056): written as
    /// `extend`, `copy` or `copyWithState`, or, for a clone, its copy's.
    /// `Extend` when it names no referent.
    pub(crate) copy: CopyKind,
    /// The type whose planner plans it: its tag's, where `component_type`
    /// is the type outlining settled (a `<math>` that is a point).
    pub(crate) planned_as: ComponentType,
    pub(crate) body: Body,
    /// A container copy whose clones are not made yet. False once
    /// outlining is done.
    pub(crate) clones_pending: bool,
    /// Whether it is written where its parent reads a value, or is an
    /// iteration's ([`Elem::is_value`], [`Elem::is_iteration_value`]).
    marks: u8,
    /// What it is rebuilt from ([`Elem::source`]); `None` for most.
    made_of: Option<Box<MadeOf>>,
}

/// What an element is rebuilt from, behind one pointer, as few elements
/// are: every element of a load holds an [`Elem`], so its size is the
/// load's.
#[derive(Debug, Clone)]
struct MadeOf {
    source: NodeId,
    between: Vec<NodeId>,
}

/// A byte more would make it 72, for each element of a document.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Elem>() == 64);

/// The marks of [`Elem::is_value`] and [`Elem::is_iteration_value`].
const VALUE: u8 = 1;
const ITERATION_VALUE: u8 = 2;

impl Elem {
    /// An element as outlining first makes it: of node `node`, with no
    /// children, made from nothing.
    pub(crate) fn new(
        node: NodeId,
        component_type: ComponentType,
        name: StrId,
        name_scope: ElemId,
        copy: CopyKind,
    ) -> Elem {
        Elem {
            node,
            component_type,
            name,
            name_scope,
            children: Vec::new(),
            extend: None,
            cloned: false,
            copy,
            planned_as: component_type,
            body: Body::Plain,
            clones_pending: false,
            marks: 0,
            made_of: None,
        }
    }

    /// Whether it is written where its parent reads a value (ADR 0113): a
    /// component of it, read as a reference to it is, and never among the
    /// children it draws.
    pub(crate) fn is_value(&self) -> bool {
        self.marks & VALUE != 0
    }

    /// Marks it as [one](Self::is_value).
    pub(crate) fn mark_value(&mut self) {
        self.marks |= VALUE;
    }

    /// Whether it is the value of a repeat's iteration, which `valueName`
    /// names.
    pub(crate) fn is_iteration_value(&self) -> bool {
        self.marks & ITERATION_VALUE != 0
    }

    /// Marks it as [one](Self::is_iteration_value).
    pub(crate) fn mark_iteration_value(&mut self) {
        self.marks |= ITERATION_VALUE;
    }

    /// For a repeat rebuilt from another's DoenetML (COPIES-1.10: a copy of
    /// a repeat, `copy="$r"` or a bare `$r`), that repeat's node: its body
    /// is outlined from that node's children, and an attribute the element
    /// does not write is read from it ([`Elem::attr_node`]). `NONE`
    /// otherwise.
    pub(crate) fn source(&self) -> NodeId {
        self.made_of.as_ref().map_or(NodeId::NONE, |m| m.source)
    }

    /// The node the element is made from: its [`source`](Self::source)
    /// where it is made again from another's DoenetML, else its own.
    pub(crate) fn made_from(&self) -> NodeId {
        match self.source() {
            NodeId::NONE => self.node,
            source => source,
        }
    }

    /// For a copy of a copy, the elements of the copies between it and
    /// [`Self::source`], the nearest first: what they write comes before
    /// what the source does.
    pub(crate) fn between(&self) -> &[NodeId] {
        self.made_of.as_ref().map_or(&[], |m| &m.between)
    }

    /// Makes `source` its [`source`](Self::source), with no copy between.
    pub(crate) fn set_source(&mut self, source: NodeId) {
        self.set_source_through(source, Vec::new());
    }

    /// Makes `source` its source, through the copies `between`.
    pub(crate) fn set_source_through(&mut self, source: NodeId, between: Vec<NodeId>) {
        self.made_of = (source != NodeId::NONE).then(|| Box::new(MadeOf { source, between }));
    }
}

impl Elem {
    /// Whether it is the index outlining made in an iteration, the only
    /// component of that role it makes besides the iteration's value, a
    /// sequence's entry (#4470): not a clone of one an author wrote, which
    /// has no node either.
    pub(crate) fn is_iteration_index(&self) -> bool {
        self.component_type.plays(crate::components::Role::Index)
            && self.written() == NodeId::NONE
            && !self.cloned
            && !self.is_iteration_value()
            && self.extend.is_none()
    }

    /// The DoenetML the element is written as: its own node, else, for a
    /// clone that stands for its original's DoenetML (a child of an
    /// `<answer>` copy that writes content of its own, ADR 0056), that
    /// node; `NONE` for an element outlining made.
    pub(crate) fn written(&self) -> NodeId {
        if self.node != NodeId::NONE {
            self.node
        } else {
            self.source()
        }
    }

    /// The node attribute `attr` of the element is read from: its own,
    /// unless it does not write it and it is rebuilt from a repeat's
    /// DoenetML ([`Elem::source`]), then that of the nearest copy between
    /// them that writes it, else that repeat's.
    pub(crate) fn attr_node(&self, dast: &Dast, attr: &str) -> NodeId {
        if self.source() != NodeId::NONE
            && (self.node == NodeId::NONE || dast.attr_peek(self.node, attr).is_none())
        {
            let writes = |&&n: &&NodeId| dast.attr_peek(n, attr).is_some();
            self.between()
                .iter()
                .find(writes)
                .map_or(self.source(), |&n| n)
        } else {
            self.node
        }
    }

    /// Whether the element is a list over a value settled again in a copied
    /// container (`Outlining::settle_clones`), from its source's DoenetML.
    pub(crate) fn list_whole_again(&self) -> bool {
        self.node == NodeId::NONE
            && self.source() != NodeId::NONE
            && self.extend.is_none()
            && super::record::is_list_whole(self.component_type)
    }

    /// This element as its box: an `_error` element
    /// with its node and name, and no props, children, body or extend.
    pub(crate) fn as_box(&self) -> Elem {
        Elem {
            node: self.node,
            component_type: Role::Refused.ty(),
            name: self.name,
            name_scope: self.name_scope,
            children: Vec::new(),
            extend: None,
            cloned: self.cloned,
            copy: self.copy,
            planned_as: self.planned_as,
            body: Body::Plain,
            clones_pending: false,
            marks: self.marks,
            made_of: self.made_of.clone(),
        }
    }
}

/// How an element is named in a diagnostic: its name, else its tag.
pub(in crate::compile) fn elem_label(dast: &Dast, el: &Elem) -> String {
    if el.name != StrId::NONE {
        dast.strings.get(el.name).trim().to_string()
    } else {
        format!("<{}>", el.component_type.tag())
    }
}

/// What an entry of a list stands as (`ElemPlan::entry_elems`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntryOf {
    /// The list's element child as it stands.
    Elem(ElemId),
    /// A made row, whose `styleNumber` is that of the component the
    /// reference (or the element written there) names, where it is of
    /// the row's type: an entry is a copy of what it names
    /// (INHERITANCE-1.7, #2983). It shows by that component's display
    /// settings where neither it nor the list writes one (LISTS-1.5,
    /// #4658).
    StyleOf(RefId),
    /// A made row, one of the entries the component the reference (or
    /// the element written there) names whole gives (`$h`, a list written
    /// in the list): hidden while that component is, or while its own row
    /// at the place is, the place counted along the run of rows the same
    /// reference gives (#4278). A hidden list's entries are hidden in a
    /// list it is written in, as in a reference to it.
    HiddenWith(RefId),
    /// Not a row but a piece, by its place among the list's pieces, of a
    /// capped list with a piece whose count is a cell (`$r` of a repeat):
    /// the reference naming what its entries come from. Which rows they
    /// are is known as the document runs; each shows by the display
    /// settings of its own (LISTS-1.5, #4658).
    Piece(RefId),
    /// A made row, a point a reference gives that may be none (a point of
    /// a case, while it isn't shown): it has no coordinates then, so it is
    /// the blank (VALUES-1.3, #4592).
    MayBeNone,
    /// A made row the list's own constraints constrain: whether one of
    /// them applied to it is this port of the list (point.constraints,
    /// #5309).
    Constrained(Port),
    /// Not a row but an operand, by its place among them, of a list that
    /// puts its operands in an order of its own (a `<sort>`): the
    /// reference naming it. The row that shows it, which the order says as
    /// the document runs, shows by its display settings (#3857).
    Operand(RefId),
}

/// What few elements' plans hold ([`ElemPlan::rare`]).
#[derive(Debug, Clone, Default)]
pub(crate) struct RarePlan {
    settings: Option<SettingsOf>,
    capped: Vec<Capped>,
    /// The piece each iteration's item is, of a repeat over a literal list
    /// (`for="$m 2"`), where a reference gives it: whose display settings
    /// it shows by (LISTS-1.5).
    piece_of: Vec<Option<RefId>>,
    /// What a `<collect>` gathers from after `from`: the container of that
    /// name in each other case or option (`from="$cc.g"`, #5295).
    more_from: Vec<RefId>,
    /// The hidden port that reads a selection's count as written
    /// ([`ElemPlan::count_read`]).
    count_read: Option<Port>,
}

/// Whose display settings fill in what an element does not write
/// ([`ElemPlan::settings`]).
#[derive(Debug, Clone)]
pub(crate) struct SettingsOf {
    /// The prop the element is a copy of (`extend="$c.radius"`), whose
    /// owner's display settings they are (ADR 0107).
    pub(crate) from: RefId,
    /// The entry of a list the element shows alone (`<math>$l[$i]</math>`,
    /// the item of a repeat over a list), whose settings come first
    /// (LISTS-1.4, #3810).
    pub(crate) entry: Option<RefId>,
}

/// What planning makes of one element, indexed by [`ElemId`] in its
/// template.
#[derive(Debug, Clone, Default)]
pub(crate) struct ElemPlan {
    /// Each port's source, by [`Port::index`]: the table's props, then two
    /// per point of the list, then the hidden ports.
    pub(crate) props: Vec<Source>,
    /// How many points its list holds, which says how many of
    /// `props` are public; the hidden ports follow them.
    pub(crate) list: ListLen,
    /// What holds it (`fixed`).
    pub(crate) hold: Hold,
    /// What planning gave its body to read: the reference a `<collect>`
    /// gathers from, or the list a `<pointList extend="$l.points">`
    /// takes its points from.
    pub(crate) from: Option<RefId>,
    /// What the element is a copy of, if it is wired as one (not when it
    /// is an alias of an extended prop).
    pub(crate) extend: Option<RefId>,
    /// What only few elements have, each read by a method: boxed, since
    /// every element pays for what is held here.
    rare: Option<Box<RarePlan>>,
    /// What its `Component` and `After` attributes name (ADR 0040, 0042),
    /// each with the attribute's position among its type's declarations,
    /// in the order written: a build resolves each to a component.
    pub(crate) links: Vec<(u16, RefId)>,
    /// The entries of its list that are its element children as they
    /// stand (ADR 0041, decision 4): (entry, 0-based; the child), for a
    /// child of the type an entry's row is that contributes that one
    /// entry. Every other entry's row is made when built, and one a
    /// reference gives takes the style of the component it names
    /// ([`EntryOf::StyleOf`]).
    pub(crate) entry_elems: Vec<(u32, EntryOf)>,
    /// Its children are its rows as they stand, none made: a `<sort>` or
    /// `<shuffle>` of components, which are its children, written or
    /// copied (LISTS-2.5).
    pub(crate) keeps_children: bool,
    /// A list of points that writes entries or a `maxNumber` of its own.
    pub(crate) adds_or_cuts: bool,
    /// What a bare reference to it reads as, where its tag doesn't say:
    /// an answer's submitted response, typed by its kind (#4016). With
    /// `several_responses`, a bare reference is refused instead.
    pub(crate) reads_as: Option<crate::components::ComponentType>,
    /// An answer with more than one response (`doenet-e0102`).
    pub(crate) several_responses: bool,
}

/// A collection an element reads the first items of: where the DoenetML or
/// the load finds more, the element is compiled again to read them all, an
/// error past the most it can (`check_choices`, `Document::settle_load`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Capped {
    /// The element's port that holds the collection's count.
    pub(crate) count: Port,
    /// How many items it reads.
    pub(crate) read: u32,
    /// How many it could be compiled to read.
    pub(crate) most: u32,
}

// Every element pays for its plan's size at the load's peak: what few
// elements need is boxed.
const _: () = assert!(std::mem::size_of::<ElemPlan>() <= 136);

impl ElemPlan {
    /// Whether a point list's children are made from what it extends: the
    /// points of the list prop it extends (`from`), or copies of the
    /// children of the point list it copies; else its entries are its
    /// own, each a row (ADR 0041, decision 4), as those of one that
    /// holds clones are. A copy, `copy` the kind the element is, holds the
    /// points it was planned with as its own: what changes one doesn't
    /// reach its source (COPIES-1.1, #4438). So does an extend that adds
    /// entries or cuts them (REFERENCES-1.6), whose are not its source's.
    pub(crate) fn points_from_elsewhere(&self, copy: crate::dast::CopyKind) -> bool {
        let own = (copy.unlinked() || self.adds_or_cuts) && self.list.count().is_some();
        let holds = own || self.own_rows();
        self.from.is_some() || self.extend.is_some() && !holds
    }

    /// Whether its entries are components of its own template, each a row.
    fn own_rows(&self) -> bool {
        (self.entry_elems.iter()).any(|(_, x)| matches!(x, EntryOf::Elem(_)))
    }

    /// The plan of a box, and of an element not planned: nothing.
    pub(crate) const NONE: ElemPlan = ElemPlan {
        props: Vec::new(),
        list: ListLen::None,
        hold: Hold(Vec::new()),
        from: None,
        extend: None,
        rare: None,
        links: Vec::new(),
        entry_elems: Vec::new(),
        keeps_children: false,
        adds_or_cuts: false,
        reads_as: None,
        several_responses: false,
    };

    /// What fills in the display settings it does not write, where it
    /// shows by another's.
    pub(crate) fn settings(&self) -> Option<&SettingsOf> {
        self.rare.as_ref()?.settings.as_ref()
    }

    /// [`Self::settings`], to rewrite.
    pub(crate) fn settings_mut(&mut self) -> Option<&mut SettingsOf> {
        self.rare.as_mut()?.settings.as_mut()
    }

    /// Sets [`Self::settings`].
    pub(crate) fn set_settings(&mut self, settings: Option<SettingsOf>) {
        if settings.is_some() || self.rare.is_some() {
            self.rare.get_or_insert_default().settings = settings;
        }
    }

    /// The collections it reads the first items of.
    pub(crate) fn capped(&self) -> &[Capped] {
        self.rare.as_ref().map_or(&[], |r| &r.capped)
    }

    /// Sets [`Self::capped`].
    pub(crate) fn set_capped(&mut self, capped: Vec<Capped>) {
        if !capped.is_empty() || self.rare.is_some() {
            self.rare.get_or_insert_default().capped = capped;
        }
    }

    /// The piece each iteration's item is, where a reference gives it
    /// ([`RarePlan::piece_of`]).
    pub(crate) fn piece_of(&self) -> &[Option<RefId>] {
        self.rare.as_ref().map_or(&[], |r| &r.piece_of)
    }

    /// [`Self::piece_of`], to rewrite.
    pub(crate) fn piece_of_mut(&mut self) -> &mut [Option<RefId>] {
        self.rare.as_mut().map_or(&mut [], |r| &mut r.piece_of)
    }

    /// Sets [`Self::piece_of`].
    pub(crate) fn set_piece_of(&mut self, pieces: Vec<Option<RefId>>) {
        if pieces.iter().any(Option::is_some) || self.rare.is_some() {
            self.rare.get_or_insert_default().piece_of = pieces;
        }
    }

    /// What it gathers from after `from` ([`RarePlan::more_from`]).
    pub(crate) fn more_from(&self) -> &[RefId] {
        self.rare.as_ref().map_or(&[], |r| &r.more_from)
    }

    /// [`Self::more_from`], to rewrite.
    pub(crate) fn more_from_mut(&mut self) -> &mut [RefId] {
        self.rare.as_mut().map_or(&mut [], |r| &mut r.more_from)
    }

    /// Sets [`Self::more_from`].
    pub(crate) fn set_more_from(&mut self, more: Vec<RefId>) {
        if !more.is_empty() || self.rare.is_some() {
            self.rare.get_or_insert_default().more_from = more;
        }
    }

    /// The port that reads a selection's count as written, where the plan
    /// took the number the reference there gives (`numToSelect="$k"`): the
    /// check that it can't change reads it (CHOICES-2.1).
    pub(crate) fn count_read(&self) -> Option<Port> {
        self.rare.as_ref()?.count_read
    }

    /// Sets [`Self::count_read`].
    pub(crate) fn set_count_read(&mut self, port: Option<Port>) {
        if port.is_some() || self.rare.is_some() {
            self.rare.get_or_insert_default().count_read = port;
        }
    }

    /// How many of the element's ports are public, for an element of
    /// `component_type`: its table's props and its list's points. None
    /// when only a build knows ([`ListLen::AsReferent`]).
    pub(crate) fn n_public(&self, component_type: ComponentType) -> Option<usize> {
        let n_table = component_type.prop_defs().len();
        match self.list {
            ListLen::None => Some(n_table),
            ListLen::Points(n) | ListLen::Entries(n, _) => {
                Some(n_table + self.shape(component_type).list_props(n as usize))
            }
            ListLen::AsReferent => None,
        }
    }

    /// The layout of the element's list, for an element of
    /// `component_type`: its type's, with the entries it decides
    /// ([`ListLen::Entries`]). A copy's ([`ListLen::AsReferent`]) is its
    /// referent's, which only a build knows; this is then the type's.
    pub(crate) fn shape(&self, component_type: ComponentType) -> ListShape {
        ListShape::new(component_type, self.list.own_entry())
    }
}

/// The display settings of which an element that writes one takes none of
/// the other from elsewhere (`numberDisplay.js`), each with the other.
pub(crate) const COUPLED_SETTINGS: [(&str, &str); 2] = [
    ("displayDigits", "displayDecimals"),
    ("displayDecimals", "displayDigits"),
];

/// The props of an answer, and of what may hold answers, that a copy made
/// whole has from where it sits rather than from its referent, unless its
/// source writes them (INHERITANCE-1.5; `correctness_where_shown`).
pub(crate) const PLACED_SETTINGS: [&str; 8] = [
    "showCorrectness",
    "colorCorrectness",
    "colorCorrectnessWritten",
    "submitLabel",
    // Where its place sets another limit than its source's
    // (`attempts_where_shown`, #3221).
    "maxNumAttempts",
    "numAttemptsLeft",
    "closed",
    "disableAfterCorrect",
];

/// The display props of a copy made whole from its referent
/// ([`ListLen::AsReferent`]) that `plan`, of an element of type `ty`,
/// gives a source of their own rather than the referent's: a `hide` it is
/// hidden by too (INHERITANCE-2.4, #3897), a setting it writes, a flag
/// (`fixed`) it writes or the container it sits in does (#4746), a style
/// number it writes as a literal, one of
/// [`PLACED_SETTINGS`] its place gives, and what is computed from such a setting (its `text`). None
/// written as a text or echoed, which the views read as written; none that
/// reads a port of the element's own past the referent's, which such a
/// copy does not have, nor a value a change sets.
pub(crate) fn own_settings(ty: ComponentType, plan: &ElemPlan) -> Vec<usize> {
    let of_its_own = |s: &Source| match s {
        Source::Leaf(Leaf::Const(v)) => !v.is_nan(),
        // A computed one's is another element's (`settings_held_around`).
        Source::Flow(Flow::Alias(Arg::Ref(_, Sel::Whole) | Arg::Elem(..))) => true,
        Source::Flow(Flow::Op(_, args)) => !args.iter().any(|a| matches!(a, Arg::Own(_))),
        _ => false,
    };
    let mut own: Vec<usize> = ty
        .prop_defs()
        .iter()
        .enumerate()
        .filter(|(pi, d)| {
            use crate::components::PropFrom;
            let source = plan.props.get(*pi);
            let own = match d.from {
                // An input's `labelPosition`, a text (#4989).
                PropFrom::Display if ty.def().flags.drawn_extend_is_bare && d.choices.is_some() => {
                    return matches!(source, Some(Source::Leaf(Leaf::GivenText(Some(_)))));
                }
                PropFrom::Display | PropFrom::Hold => source.is_some_and(of_its_own),
                // A style number it writes, computed from the literal; a
                // constant is the default it takes where it writes none.
                PropFrom::Style => {
                    matches!(source, Some(s @ Source::Flow(Flow::Op(..))) if of_its_own(s))
                }
                _ => false,
            };
            own && d.choices.is_none() && d.echo.is_none()
        })
        .map(|(pi, _)| pi)
        .collect();
    own.extend(PLACED_SETTINGS.iter().filter_map(|name| {
        ty.prop_index(name).filter(|&pi| match plan.props.get(pi) {
            Some(Source::Leaf(Leaf::GivenText(text))) => text.is_some(),
            source => source.is_some_and(of_its_own),
        })
    }));
    // Of digits and decimals, the one it does not write is its own too, not
    // given: its source's would round it.
    for (one, other) in COUPLED_SETTINGS {
        if let (Some(one), Some(other)) = (ty.prop_index(one), ty.prop_index(other))
            && own.contains(&other)
            && !own.contains(&one)
        {
            own.push(one);
        }
    }
    // What its table computes from one of those, planned as its own: its
    // text and its LaTeX, rounded as it is.
    let made: Vec<usize> = (ty.prop_defs().iter().enumerate())
        .filter(|(pi, d)| {
            d.computed_from(&own) && matches!(plan.props.get(*pi), Some(Source::Flow(Flow::Op(..))))
        })
        .map(|(pi, _)| pi)
        .collect();
    own.extend(made);
    own
}

/// A stage of the compile, as recorded for the stage that made a box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    Outline,
    Parse,
    Plan,
    Link,
    Seal,
}

/// Whether an element is a box.
#[derive(Debug, Clone, Default)]
pub(crate) enum BoxState {
    #[default]
    Live,
    /// Boxed where it failed, or, `dead`, under a box: no build makes a
    /// dead element, and a reference to it reads as undefined. `row` is
    /// the element as the build sees it. A box that `keeps` its children
    /// (one made for a parser error, ADR 0096) holds them in its row, and
    /// they are planned and built as any element's.
    Boxed {
        row: Box<Elem>,
        by: Stage,
        dead: bool,
        keeps: bool,
    },
}

crate::index::index_type! {
    /// A position in a template's slot space: an element's slot offset
    /// ([`Sealed::slot_off`]) plus the port's position among its slots. With
    /// its scope it names an essential value across builds (see
    /// `GLOSSARY.md`, essential key).
    pub struct TemplateSlot;
}

/// What sealing makes of one element, indexed by [`ElemId`] in its template.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sealed {
    /// The element's identity across loads, for saved state.
    pub(crate) key: ElemKey,
    /// First of this element's prop slots within the template's slot
    /// space.
    pub(crate) slot_off: TemplateSlot,
}

/// What sealing makes of a template: a row per element, how
/// many slots its elements take, and what each port holds.
#[derive(Debug, Clone, Default)]
pub(crate) struct SealedTemplate {
    pub(crate) elems: Vec<Sealed>,
    pub(crate) n_slots: u32,
    /// Each port's type, by template slot (`slot_off` plus the port's
    /// position).
    pub(crate) types: Vec<PortType>,
}

/// What outlining makes of a template: its elements' rows, its own
/// children and its `$ref` children.
#[derive(Debug, Clone, Default)]
pub(crate) struct Outlined {
    /// (template, element) of the repeat or choice this template belongs to.
    pub(crate) parent: Option<(TemplateId, ElemId)>,
    /// The source document the element holding the template came from
    /// (NAMES-1.6), whose names its root holds: 0 for the document itself.
    pub(in crate::compile) doc: u32,
    /// The `<case>` or `<else>` a choice's branch is written in, whose
    /// inherited attributes (`fixed`, ...) its content takes, as from an
    /// element around it: a case is no element of its own.
    pub(crate) written_in: Option<NodeId>,
    pub(crate) elems: Vec<Elem>,
    /// Children of the template itself (the document, a repeat body or a
    /// choice branch).
    pub(crate) children: Vec<Child>,
    /// The `$ref` children, by [`RefChildId`].
    pub(crate) ref_children: Vec<RefChild>,
    /// The reference sites that stand in this template (a core API
    /// `showReference`, ADR 0120).
    pub(crate) sites: Vec<SiteEntry>,
    /// The elements their parent supersedes (REFERENCES-1.7): of a child
    /// it uses only one of, each but the last written. Read as if not
    /// there by what reads that child (`$P.label`, a planner, the view).
    pub(crate) superseded: crate::fx::HashSet<ElemId>,
}

/// What boxing and planning make of a template's elements, parallel to
/// its outlined elements and `$ref` children.
#[derive(Debug, Clone, Default)]
pub(crate) struct Tables {
    /// A row per element.
    pub(crate) boxes: Vec<BoxState>,
    /// A plan per element: empty until planning.
    pub(crate) plans: Vec<ElemPlan>,
    /// A plan per `$ref` child: empty until planning.
    pub(crate) ref_child_plans: Vec<RefChildPlan>,
}

/// A template as the build reads it: each stage's table. It derefs to its
/// outlined part.
#[derive(Debug, Clone, Default)]
pub(crate) struct Template {
    pub(crate) outlined: Outlined,
    pub(crate) tables: Tables,
    /// What sealing made, parallel to `elems`.
    pub(crate) sealed: SealedTemplate,
    /// What the check found, by template slot.
    pub(crate) checked: Checked,
}

impl std::ops::Deref for Template {
    type Target = Outlined;
    fn deref(&self) -> &Outlined {
        &self.outlined
    }
}

/// A template's outlined part and its tables, read together: an element as
/// built, its plan, whether it is a box.
#[derive(Clone, Copy)]
pub(crate) struct TemplateRef<'t> {
    pub(crate) outlined: &'t Outlined,
    pub(crate) tables: &'t Tables,
}

impl std::ops::Deref for TemplateRef<'_> {
    type Target = Outlined;
    fn deref(&self) -> &Outlined {
        self.outlined
    }
}

impl Tables {
    /// Whether element `e` is a box, or under one: what every stage reads
    /// of boxing's table.
    pub(crate) fn is_box(&self, e: ElemId) -> bool {
        matches!(self.boxes[e.index()], BoxState::Boxed { .. })
    }

    /// Whether element `e` is a box whose contents are not built: any
    /// box but one that keeps its children (ADR 0096).
    pub(crate) fn hides_contents(&self, e: ElemId) -> bool {
        matches!(self.boxes[e.index()], BoxState::Boxed { keeps: false, .. })
    }
}

impl<'t> TemplateRef<'t> {
    /// Whether element `e` is a box, or under one.
    pub(crate) fn is_box(self, e: ElemId) -> bool {
        self.tables.is_box(e)
    }

    /// Whether element `e` is under a box: no build makes it.
    pub(crate) fn is_dead(self, e: ElemId) -> bool {
        matches!(
            self.tables.boxes[e.index()],
            BoxState::Boxed { dead: true, .. }
        )
    }

    /// Whether element `e` is a box whose contents are not built.
    pub(crate) fn hides_contents(self, e: ElemId) -> bool {
        self.tables.hides_contents(e)
    }

    /// Element `e` as built: its box's row when it is a box, else its own.
    pub(crate) fn row(self, e: ElemId) -> &'t Elem {
        match &self.tables.boxes[e.index()] {
            BoxState::Boxed { row, .. } => row,
            BoxState::Live => &self.outlined.elems[e.index()],
        }
    }

    /// Element `e`'s plan as built: nothing for a box, else planning's.
    pub(crate) fn plan(self, e: ElemId) -> &'t ElemPlan {
        static NONE: ElemPlan = ElemPlan::NONE;
        match self.tables.boxes[e.index()] {
            BoxState::Boxed { .. } => &NONE,
            BoxState::Live => &self.tables.plans[e.index()],
        }
    }

    /// Every element as built, in order.
    pub(crate) fn rows(self) -> impl Iterator<Item = &'t Elem> {
        (0..self.outlined.elems.len()).map(move |e| self.row(ElemId::from_index(e)))
    }
}

impl Template {
    /// Its outlined part and its tables, read together.
    pub(crate) fn view(&self) -> TemplateRef<'_> {
        TemplateRef {
            outlined: &self.outlined,
            tables: &self.tables,
        }
    }

    pub(crate) fn is_dead(&self, e: ElemId) -> bool {
        self.view().is_dead(e)
    }

    pub(crate) fn row(&self, e: ElemId) -> &Elem {
        self.view().row(e)
    }

    pub(crate) fn plan(&self, e: ElemId) -> &ElemPlan {
        self.view().plan(e)
    }

    /// The port of the `valueAnchors` a graph `e` keeps; none where it
    /// keeps none.
    pub(crate) fn value_anchors(&self, e: ElemId) -> Option<usize> {
        let list = self.row(e).component_type.prop_index("valueAnchors")?;
        let kept = !matches!(
            self.plan(e).props.get(list),
            None | Some(Source::Leaf(Leaf::Const(_)))
        );
        kept.then_some(list)
    }
}

/// The graph that keeps where the value `child`, a `$ref` child of template
/// `t`, makes is drawn: the one it is in, directly or in groups and
/// conditionals of it, each of which is there once, or in repeats of it,
/// whose every iteration has one.
pub(crate) fn graph_of_value<'a>(
    outlined: impl Fn(TemplateId) -> &'a Outlined,
    mut t: TemplateId,
    child: &RefChild,
) -> Option<(TemplateId, ElemId)> {
    let mut at = child.owner;
    loop {
        let e = match at.filter(|&e| e != ROOT_SCOPE) {
            Some(e) => e,
            None => {
                let (up, e) = outlined(t).parent?;
                t = up;
                e
            }
        };
        let elem = &outlined(t).elems[e.index()];
        if elem.component_type.prop_index("valueAnchors").is_some() {
            return Some((t, e));
        }
        if matches!(elem.body, Body::Repeat { .. }) && elem.component_type.repeats_values() {
        } else if !elem.component_type.holds_values_once() {
            return None;
        }
        at = Some(elem.name_scope).filter(|&up| up != e);
    }
}

/// Whether reference `child` of template `t` makes a value where it is: it
/// names a property or an entry, or the item or the index of an iteration it
/// is in (`$v`), which no source writes.
pub(crate) fn makes_a_value<'t>(
    outlined: impl Fn(TemplateId) -> &'t Outlined,
    t: TemplateId,
    child: &RefChild,
    dast: &crate::dast::Dast,
) -> bool {
    if child.makes_a_value(dast) {
        return true;
    }
    let &[name] = dast.macro_path(child.node) else {
        return false;
    };
    let mut at = Some(t);
    while let Some(t) = at {
        let tpl = outlined(t);
        if (tpl.elems.iter()).any(|e| e.node == NodeId::NONE && e.name == name) {
            return true;
        }
        at = tpl.parent.map(|(up, _)| up);
    }
    false
}

/// The place (from 1) of each value a reference makes in a graph in the
/// graph's `valueAnchors`, by the reference, of which each copy of what
/// holds it has its own ([`graph_of_value`]). They are counted over every
/// graph of the document, so an extend of a graph, which draws the source's
/// children by the source's list beside its own, gives no two one place.
pub(crate) fn value_places(
    templates: &[Outlined],
    tables: &[Tables],
    dast: &crate::dast::Dast,
) -> HashMap<RefId, u32> {
    let mut places = HashMap::default();
    for (t, (tpl, tables)) in templates.iter().zip(tables).enumerate() {
        for (child, plan) in tpl.ref_children.iter().zip(&tables.ref_child_plans) {
            if let RefChildPlan::Ref(p) = plan
                && makes_a_value(
                    |t| &templates[t.index()],
                    TemplateId::from_index(t),
                    child,
                    dast,
                )
                && graph_of_value(|t| &templates[t.index()], TemplateId::from_index(t), child)
                    .is_some()
            {
                let next = places.len() as u32 + 1;
                places.entry(*p).or_insert(next);
            }
        }
    }
    places
}

/// What the check makes of a template: what it found of each port, by
/// template slot (`slot_off` plus the port's position). Empty until the
/// check has run.
#[derive(Debug, Clone, Default)]
pub(crate) struct Checked {
    pub(crate) attrs: Vec<PortAttrs>,
    /// The `numToSelect` of each select of the template, by element, as the
    /// check evaluated it (ADR 0037).
    pub(crate) picks: Vec<(ElemId, PickCount)>,
    /// Which ports a build gives a slot (ADR 0123). Empty when it gives
    /// every port one, as an unpruned load does.
    pub(crate) kept: Kept,
}

/// How many options a select picks: as many everywhere, or up to `most`,
/// which its scope and the document's variant decide (ADR 0129).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PickCount {
    pub(crate) most: u32,
    /// The fewest it picks, at any draw or in any scope: `most` where it
    /// doesn't vary.
    pub(crate) least: u32,
    /// Whether it may pick fewer: a build picks as many as the select's
    /// `numItems` held in the build before.
    pub(crate) varies: bool,
}

/// Which of a template's ports a build gives a slot (ADR 0123). A port
/// whose plan is a value of its own (a constant or a given value, which
/// no build aliases to another cell) and that is neither live nor
/// writable is *elided*: its cell would be the dead cell (ADR 0019), so no
/// instance of its element gets a slot for it, and what reads it reads the
/// build's one elided slot, whose cell is the dead cell. Every other port
/// is *kept*, and an element's kept ports take its slots in order.
///
/// A port planned as a flow is kept even when it is not live: a build may
/// alias its slot into a live cell the template graph keeps apart, and a
/// reader through it reads that cell. Only an element's first 64 ports
/// may be elided, so that a port's slot is its position less the elided
/// ports before it, counted in one word.
#[derive(Debug, Clone, Default)]
pub(crate) struct Kept {
    /// By element, a bit per elided port; empty when the template elides
    /// none.
    elided: Vec<u64>,
}

impl Kept {
    /// Lay out a template's ports from what the check found: `attrs` by
    /// template slot, each element's first slot, and `own(e, pi)`, whether
    /// port `pi` of element `e` is planned as a value of its own. A port is
    /// kept when it is live or writable (an essential slot is always kept)
    /// or not a value of its own.
    pub(crate) fn lay_out(
        attrs: &[PortAttrs],
        sealed: &SealedTemplate,
        own: impl Fn(usize, usize) -> bool,
    ) -> Kept {
        let total = sealed.n_slots as usize;
        let mut elided = Vec::with_capacity(sealed.elems.len());
        for (e, el) in sealed.elems.iter().enumerate() {
            let off = el.slot_off.index();
            let end = sealed
                .elems
                .get(e + 1)
                .map_or(total, |next| next.slot_off.index());
            let mut mask = 0u64;
            for pi in 0..end.saturating_sub(off).min(64) {
                let a = attrs.get(off + pi).copied().unwrap_or_default();
                if !a.has(PortAttrs::LIVE) && !a.has(PortAttrs::WRITABLE) && own(e, pi) {
                    mask |= 1 << pi;
                }
            }
            elided.push(mask);
        }
        if elided.iter().all(|&m| m == 0) {
            elided = Vec::new();
        }
        Kept { elided }
    }

    /// Element `e`'s elided ports, a bit each.
    pub(crate) fn mask(&self, e: usize) -> u64 {
        self.elided.get(e).copied().unwrap_or(0)
    }

    /// Whether port plan `plan` is a value of its own: a constant or a
    /// given value, not math that may read a reference.
    pub(crate) fn is_own_value(plan: Option<&Source>) -> bool {
        matches!(
            plan,
            Some(Source::Leaf(
                Leaf::Const(_)
                    | Leaf::ConstText(_)
                    | Leaf::Given(_, _)
                    | Leaf::GivenText(_)
                    | Leaf::GivenMath(None)
                    | Leaf::Scope(_)
            ))
        )
    }
}

/// The node a repeat or choice element owns its scopes by: its own, or,
/// for one no DoenetML node is written for (a clone or a rebuild in a
/// copied container), one made of its element key, past every node a
/// document has. The build keys its iterations by it, and a saved scope
/// level names it by its key.
pub(crate) fn owner_node(node: NodeId, key: ElemKey) -> NodeId {
    if node != NodeId::NONE {
        node
    } else {
        NodeId::new(OWNER_BIT | key.index() as u32)
    }
}

/// Set on a node made of an element key ([`owner_node`]).
const OWNER_BIT: u32 = 0x8000_0000;

/// The key [`owner_node`] made `node` of; None for a node of the document.
pub(crate) fn owner_key(node: NodeId) -> Option<ElemKey> {
    (node != NodeId::NONE && node.get() & OWNER_BIT != 0)
        .then(|| ElemKey::new(node.get() & !OWNER_BIT))
}
