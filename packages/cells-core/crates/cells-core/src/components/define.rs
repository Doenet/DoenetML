//! How a component type is defined: `component!`, one block per type, and
//! what it is built on (the prop sources `attr`, `computed`, ... resolved
//! by `props`, the definition's builders, and `at` for a prop's position
//! by name).

use super::{
    AggOp, Aggregate, ArgFrom, Args, Collection, ComponentDef, Flags, Lit, MAX_ARGS, PropDef,
    PropFrom,
};
pub(super) use crate::compile::api::NO_VALUE;
pub(super) use crate::program::OpSpec;

/// A prop as a table writes it: a [`PropDef`] whose source still names the
/// props a computed prop reads.
#[derive(Clone, Copy)]
pub(super) struct Prop {
    def: PropDef,
    source: DeclaredSource,
    /// For a run of cells (`sampled`), the prop that says whether it is
    /// there, by name.
    sampled_when: Option<&'static str>,
    /// The expression it stands for, by name: where it is (None: the prop
    /// itself) and the prop that says there is one.
    expr: Option<(Option<&'static str>, &'static str)>,
}

/// A computed prop's input as a table writes it: a prop by name, or a
/// literal.
#[derive(Clone, Copy)]
pub(super) enum DeclaredArg {
    Prop(&'static str),
    Const(f64),
}

/// [`PropFrom`] with props named rather than numbered.
#[derive(Clone, Copy)]
enum DeclaredSource {
    Attribute,
    Children,
    Computed(OpSpec, &'static [DeclaredArg]),
    ByPlanner,
    Aggregate(Aggregate),
    Anchor(u8),
    ListLen,
    Display,
    Hold,
    Style,
}

/// A prop with nothing set: what every prop starts from.
const BLANK: PropDef = PropDef {
    name: "",
    default: f64::NAN,
    from: PropFrom::ByPlanner,
    attr: None,
    bind: None,
    ref_prop: None,
    text: false,
    boolean: false,
    interactive: false,
    written_by_action: false,
    rendered: false,
    takes_no_change: false,
    no_location: false,
    score: false,
    read_by_action: false,
    span: 1,
    span_when: None,
    infinite: false,
    private: false,
    unnamed: false,
    derived: false,
    sited: false,
    expr: None,
    choices: None,
    echo: None,
};

const fn prop_from(name: &'static str, default: f64, source: DeclaredSource) -> Prop {
    Prop {
        def: PropDef {
            // A keyword a raw identifier (`r#type` is `type`).
            name: raw_name(name),
            default,
            ..BLANK
        },
        source,
        sampled_when: None,
        expr: None,
    }
}

/// Given by the attribute of the same name, else `default`.
pub(super) const fn attr(name: &'static str, default: f64) -> Prop {
    prop_from(name, default, DeclaredSource::Attribute)
}

/// A presentation setting given by the attribute of the same name as a
/// text among `choices` ([`PropDef::choices`]), else the first.
pub(super) const fn choice(name: &'static str, choices: &'static [&'static str]) -> Prop {
    let mut p = prop_from(name, f64::NAN, DeclaredSource::Display);
    p.def.text = true;
    p.def.choices = Some(choices);
    p
}

/// An attribute echoed as a prop of the same name ([`PropDef::echo`], ADR
/// 0124): what the element writes, read as the prop's type says, else
/// `default`, written as an author would write the attribute (`"true"`,
/// `"3"`, `"text"`). A default of `"true"` or `"false"` makes it a flag,
/// which shows as `true` or `false`.
pub(super) const fn echo(name: &'static str, default: &'static str) -> Prop {
    let mut p = prop_from(name, f64::NAN, DeclaredSource::Display);
    p.def.echo = Some(default);
    p.def.boolean = same(default, "true") || same(default, "false");
    // Planned only in a document that reads a prop of its name (ADR 0127).
    p.def.derived = true;
    p
}

/// A keyword attribute echoed as a prop ([`PropDef::echo`], ADR 0124): a
/// literal read among `choices` as [`choice`] reads one (trimmed, lower-
/// cased, `written=value`), else the first; a reference to a text as it
/// is. Peeked, as every echo is, so the attribute is still refused where
/// its type does not act on it (ADR 0021).
pub(super) const fn echo_choice(name: &'static str, choices: &'static [&'static str]) -> Prop {
    let mut p = prop_from(name, f64::NAN, DeclaredSource::Display);
    p.def.echo = Some(choice_value(choices[0]));
    p.def.choices = Some(choices);
    p.def.text = true;
    // Planned only in a document that reads a prop of its name (ADR 0127).
    p.def.derived = true;
    p
}

/// The value a choice stands for: `written=value`'s `value`.
pub(super) const fn choice_value(c: &'static str) -> &'static str {
    let b = c.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'=' {
            let (_, v) = c.split_at(i + 1);
            return v;
        }
        i += 1;
    }
    c
}

/// Whether `a` and `b` are the same text, in a `const fn`.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Given by the element's children: a literal, one reference, or math.
pub(super) const fn children(name: &'static str) -> Prop {
    prop_from(name, f64::NAN, DeclaredSource::Children)
}

/// `op` applied to `args`: the component's own props, and literals.
pub(super) const fn computed(name: &'static str, op: OpSpec, args: &'static [DeclaredArg]) -> Prop {
    // A table's computed prop names its operator's inputs: a wrong count
    // fails to compile.
    assert!(
        op.accepts(args.len()),
        "a computed prop's operator takes another number of args"
    );
    prop_from(name, f64::NAN, DeclaredSource::Computed(op, args))
}

/// Set by the type's planner, which reads the whole element, rather than
/// by one attribute, the children or an operator.
pub(super) const fn by_planner(name: &'static str) -> Prop {
    prop_from(name, f64::NAN, DeclaredSource::ByPlanner)
}

/// How many entries the element's list holds ([`PropFrom::ListLen`]): wired
/// by the wiring, not the planner.
pub(super) const fn list_len(name: &'static str) -> Prop {
    prop_from(name, f64::NAN, DeclaredSource::ListLen)
}

/// Coordinate `coord` of where a value is drawn in a graph, its `anchor`
/// ([`PropFrom::Anchor`]): an input a drag writes and an output a graph
/// draws, so `interactive` and `rendered`; 0 without the attribute.
pub(super) const fn anchor(name: &'static str, coord: u8) -> Prop {
    assert!(coord < 2, "an anchor has two coordinates");
    let mut p = prop_from(name, 0.0, DeclaredSource::Anchor(coord));
    p.def.interactive = true;
    p.def.rendered = true;
    p
}

/// A flag that holds the element ([`PropFrom::Hold`], ADR 0087), which
/// every type has, last in its table: a 0/1 cell shown as a boolean.
const fn hold_flag(name: &'static str) -> Prop {
    let mut p = prop_from(name, 0.0, DeclaredSource::Hold);
    p.def.boolean = true;
    p
}

/// The style number every type has ([`PropFrom::Style`], ADR 0126),
/// before the flags that hold it: an integer, NaN where nothing planned
/// one (a component the build makes).
pub(super) const STYLE_NUMBER: Prop = prop_from("styleNumber", f64::NAN, DeclaredSource::Style);

/// The props every table ends with, in order: the flags that hold the
/// element ([`super::HOLD_PROPS`]).
pub(super) const HOLD_FLAGS: [Prop; 3] = [
    hold_flag(super::HOLD_PROPS[0]),
    hold_flag(super::HOLD_PROPS[1]),
    hold_flag(super::HOLD_PROPS[2]),
];

/// `hide`, which every type has (INHERITANCE-1.12, ADR 0133): planned
/// as a display setting is ([`PropFrom::Display`], ADR 0071), last before
/// the hold flags in a table that declares no `hide` of its own.
pub(super) const HIDE: Prop = display("hide");

/// What a table's macro appends to the declared props: [`HIDE`], the
/// [`STYLE_NUMBER`] and the [`HOLD_FLAGS`].
pub(crate) const TRAILER_LEN: usize = 2 + HOLD_FLAGS.len();

/// The length of `raw`, declared props then the trailer, without the
/// trailer's `hide` where a declared prop is named `hide`.
pub(super) const fn trailed_len(raw: &[Prop]) -> usize {
    raw.len() - declares_hide(raw) as usize
}

/// Whether a declared prop of `raw` (before the trailer) is `hide`.
const fn declares_hide(raw: &[Prop]) -> bool {
    let mut i = 0;
    while i + TRAILER_LEN < raw.len() {
        if str_eq(raw[i].def.name, "hide") {
            return true;
        }
        i += 1;
    }
    false
}

/// `raw` as a table of `N` ([`trailed_len`]): the trailer's `hide` left
/// out where the type declares its own.
pub(super) const fn trailed<T: Copy, const N: usize>(raw: &[T]) -> [T; N] {
    let skip = if N < raw.len() {
        raw.len() - TRAILER_LEN
    } else {
        raw.len()
    };
    let mut out = [raw[0]; N];
    let (mut i, mut j) = (0, 0);
    while i < raw.len() {
        if i != skip {
            out[j] = raw[i];
            j += 1;
        }
        i += 1;
    }
    out
}

/// The table of a type that declares no props: `hide`, the style number
/// and the flags.
pub(super) const ONLY_HOLD_FLAGS: &[&PropDef] = &TRAILER;

/// The trailer's records, which every table shares.
pub(crate) const TRAILER: [&PropDef; TRAILER_LEN] = {
    const RECORDS: &[PropDef; TRAILER_LEN] = &props([
        HIDE,
        STYLE_NUMBER,
        HOLD_FLAGS[0],
        HOLD_FLAGS[1],
        HOLD_FLAGS[2],
    ]);
    [
        &RECORDS[0],
        &RECORDS[1],
        &RECORDS[2],
        &RECORDS[3],
        &RECORDS[4],
    ]
};

/// The table of a type that declares no props and has no `disabled`:
/// `hide`, the style number, `fixed` and `fixLocation` (ADR 0122).
pub(super) const ONLY_FIXED_FLAGS: &[&PropDef] = ONLY_HOLD_FLAGS.split_at(4).0;

/// A number display setting of the same name ([`PropFrom::Display`]): an
/// output the renderer reads, so `rendered`; not given without the
/// attribute.
pub(super) const fn display(name: &'static str) -> Prop {
    let mut p = prop_from(name, f64::NAN, DeclaredSource::Display);
    p.def.rendered = true;
    // `hide` is true or false (`$t.hide` shows `true`).
    p.def.boolean = matches!(name.as_bytes(), b"hide");
    p
}

/// `op` over the collection `over`, wired by the build. Credit is over
/// scored items only, a count over sections or what the element gathers;
/// any other pairing fails to compile.
pub(super) const fn aggregate(name: &'static str, op: AggOp, over: Collection) -> Prop {
    assert!(
        matches!(
            (op, over),
            (
                AggOp::Credit | AggOp::PercentCredit,
                Collection::ScoredItems
            ) | (
                AggOp::Count,
                Collection::SectionsThrough
                    | Collection::Gathered
                    | Collection::Equations
                    | Collection::Figures
                    | Collection::Footnotes
            ) | (AggOp::ProgressCredit, Collection::ScoredItems)
                | (AggOp::Completed, Collection::Steps)
                | (AggOp::JustSubmitted, Collection::ScoredItems)
                | (AggOp::CarriedWeight, Collection::ScoredItems)
                | (
                    AggOp::PlacedRows | AggOp::PlacedColumns | AggOp::PlaceText,
                    Collection::PlacedCells
                )
                | (AggOp::Texts | AggOp::TextsWith(_), Collection::Iterations)
                | (
                    AggOp::Values { .. },
                    Collection::Iterations | Collection::Gathered
                )
                | (
                    AggOp::Products
                        | AggOp::PointsMean { .. }
                        | AggOp::PointsMeasure { .. }
                        | AggOp::Rigid(_),
                    Collection::Iterations
                )
        ),
        "an aggregate's operator does not fit its collection"
    );
    prop_from(
        name,
        f64::NAN,
        DeclaredSource::Aggregate(Aggregate { op, over }),
    )
}

impl Prop {
    /// Read the attribute `attr` instead of the prop's name.
    pub(super) const fn attribute(mut self, attr: &'static str) -> Self {
        self.def.attr = Some(attr);
        self
    }
    /// When the attribute `attr` is present, alias the component it
    /// references (a slider's `bindValueTo`).
    pub(super) const fn bind(mut self, attr: &'static str) -> Self {
        self.def.bind = Some(attr);
        self
    }
    /// When the attribute is a bare reference, alias this prop of the
    /// referent instead of its default prop.
    pub(super) const fn ref_prop(mut self, prop: &'static str) -> Self {
        self.def.ref_prop = Some(prop);
        self
    }
    /// The prop holds text, a string id, whatever gives it.
    pub(super) const fn text(mut self) -> Self {
        self.def.text = true;
        self
    }
    /// The prop holds a boolean, 1 or 0, and shows as `true` or `false`
    /// (a `<choice>`'s `selected`, ADR 0077).
    pub(super) const fn boolean(mut self) -> Self {
        self.def.boolean = true;
        self
    }
    /// A renderer may request this prop: a student's action writes it.
    pub(super) const fn interactive(mut self) -> Self {
        self.def.interactive = true;
        self
    }
    /// An action writes this prop (a submit, a trigger): student state,
    /// though no renderer requests it.
    pub(super) const fn written_by_action(mut self) -> Self {
        self.def.written_by_action = true;
        self
    }
    /// A flag taken from where it sits ([`PropDef::sited`]).
    pub(super) const fn sited(mut self) -> Self {
        self.def.sited = true;
        self
    }
    /// The core's own bookkeeping, which no reference names
    /// ([`PropDef::private`]).
    pub(super) const fn private(mut self) -> Self {
        self.def.private = true;
        self
    }
    /// An attribute the core reads by name, which no reference names
    /// ([`PropDef::unnamed`]).
    pub(super) const fn unnamed(mut self) -> Self {
        self.def.unnamed = true;
        self
    }
    /// A value derived from the other props, planned only in a document
    /// that reads a prop of its name ([`PropDef::derived`]).
    pub(super) const fn derived(mut self) -> Self {
        self.def.derived = true;
        self
    }
    /// A renderer reads this prop: an output when its component is
    /// rendered.
    pub(super) const fn rendered(mut self) -> Self {
        self.def.rendered = true;
        self
    }
    /// No write to this prop ever lands ([`PropDef::takes_no_change`]).
    pub(super) const fn takes_no_change(mut self) -> Self {
        self.def.takes_no_change = true;
        self
    }
    /// Not a location, so `fixLocation` leaves it to change
    /// ([`PropDef::no_location`]).
    pub(super) const fn no_location(mut self) -> Self {
        self.def.no_location = true;
        self
    }
    /// A grader reads this prop: an output wherever its component is.
    pub(super) const fn score(mut self) -> Self {
        self.def.score = true;
        self
    }
    /// An action reads this prop (a submit, a trigger), so the core needs
    /// its value though no renderer may read it.
    pub(super) const fn read_by_action(mut self) -> Self {
        self.def.read_by_action = true;
        self
    }
    /// Takes any math value, infinity included ([`PropDef::infinite`]).
    pub(super) const fn infinite(mut self) -> Self {
        self.def.infinite = true;
        self
    }
    /// Stands for the expression in prop `at` when `at` is math: a
    /// `<math>`'s `value` for its `expr` ([`super::ExprOf`]).
    pub(super) const fn expr_of(mut self, at: &'static str) -> Self {
        self.expr = Some((Some(at), at));
        self
    }
    /// Is itself an expression when prop `when` is math: an answer's
    /// `correct` when what it submits is math ([`super::ExprOf`]).
    pub(super) const fn expr_when(mut self, when: &'static str) -> Self {
        self.expr = Some((None, when));
        self
    }
    /// The first of `SAMPLES` consecutive cells (a curve's samples) when
    /// the prop `when` is nonzero; one cell when it is 0.
    pub(super) const fn sampled(mut self, when: &'static str) -> Self {
        self.def.span = crate::program::SAMPLES;
        self.sampled_when = Some(when);
        self
    }
}

/// A table's [`PropDef`]s, with each prop name a computed prop reads
/// resolved to its position. A name not in the table fails to compile.
pub(super) const fn props<const N: usize>(table: [Prop; N]) -> [PropDef; N] {
    let mut out = [BLANK; N];
    let mut i = 0;
    while i < N {
        out[i] = table[i].def;
        i += 1;
    }
    // With every name in place, the sources' names resolve.
    let mut i = 0;
    while i < N {
        out[i].from = match table[i].source {
            DeclaredSource::Attribute => PropFrom::Attribute,
            DeclaredSource::Children => PropFrom::Children,
            DeclaredSource::ByPlanner => PropFrom::ByPlanner,
            DeclaredSource::Aggregate(a) => PropFrom::Aggregate(a),
            DeclaredSource::ListLen => PropFrom::ListLen,
            DeclaredSource::Anchor(coord) => PropFrom::Anchor { coord },
            DeclaredSource::Display => PropFrom::Display,
            DeclaredSource::Hold => PropFrom::Hold,
            DeclaredSource::Style => PropFrom::Style,
            DeclaredSource::Computed(op, args) => {
                assert!(args.len() <= MAX_ARGS, "too many args");
                let mut resolved = [ArgFrom::Prop(0); MAX_ARGS];
                let mut j = 0;
                while j < args.len() {
                    resolved[j] = match args[j] {
                        DeclaredArg::Prop(name) => ArgFrom::Prop(row(&out, name) as u8),
                        DeclaredArg::Const(k) => ArgFrom::Const(Lit::of(k)),
                    };
                    j += 1;
                }
                PropFrom::Computed {
                    op,
                    args: Args {
                        at: resolved,
                        len: args.len() as u8,
                    },
                }
            }
        };
        if let Some(when) = table[i].sampled_when {
            out[i].span_when = Some(row(&out, when) as u8);
        }
        if let Some((holder, when)) = table[i].expr {
            let holder = match holder {
                Some(name) => row(&out, name),
                None => i,
            };
            out[i].expr = Some(super::ExprOf {
                at: holder as u8,
                when: row(&out, when) as u8,
            });
        }
        i += 1;
    }
    out
}

/// The position of the prop `name` in `table`, as [`at`] in a table of
/// shared records.
pub(crate) const fn row(table: &[PropDef], name: &str) -> usize {
    let mut i = 0;
    while i < table.len() {
        if str_eq(table[i].name, raw_name(name)) {
            return i;
        }
        i += 1;
    }
    panic!("no such prop")
}

/// A type's definition before its builders (`.copyable()`, ...) are
/// applied; only `component!` calls this.
pub(super) const fn definition(
    tags: &'static [&'static str],
    props: &'static [&'static PropDef],
) -> ComponentDef {
    ComponentDef {
        tags,
        props,
        default_prop: None,
        combined_props: &[],
        list: None,
        alternate_names: &[],
        flags: Flags {
            copyable: false,
            container: false,
            worked: false,
            symbolic: false,
            internal: false,
            owned: false,
            owner_reads_hide: false,
            seeded_with_owner: false,
            passes_disabled: false,
            not_extendable: false,
            located: false,
            style_scope: false,
            style_holder: false,
            style_definition: false,
            style_palette: false,
            collapsible: false,
            no_num_values: false,
            copy_replaces_entries: false,
            takes_no_whole_write: false,
            value_is_list: false,
            compares_unordered: false,
            drawn_extend_is_bare: false,
            shown_extend_is_bare: false,
            tags_rows: false,
            drawn_through_vertices: false,
            numbers_rows: false,
            lends_owned: false,
            derived_items: false,
            prefill_condition: false,
            text_drawn: false,
            rebuilt_on_copy: false,
            gathered_whole: false,
            settings_for_entries: false,
            value_in_text: false,
            read_by_view: false,
            drawn_by_parent: false,
            warns_when_dropped: false,
            solution: false,
            presses_in_turn: false,
            navigation: false,
            read_only_attr: false,
            warns_at_dangling_operator: false,
            warns_at_blank_content: false,
            shows_rounded_digits: false,
            keeps_entries: false,
            own_display_settings: false,
            math_in_math: false,
            groups_a_number: false,
            compares_nothing: false,
            evaluated_numerically: false,
            center_in_numbers: false,
            shows_evaluations: false,
            gives_domain: false,
            reads_no_text: false,
            joins_references: false,
            joins_elements: false,
            shows_source: false,
            source_content: false,
            hides_authored_order: false,
            generated: false,
            matrix: false,
        },
        renders: super::Renders::Always,
        sticky: None,
        planner: crate::compile::api::Planner::Props,
        presentation: &[],
        value_attributes: &[],
        reads_as: None,
        attributes: &[],
        children: super::ChildrenDecl::RENDERED,
        machinery: None,
        owner: None,
        rewrite: None,
        structural: None,
        over_value: None,
        over_iterations: None,
        items_named: None,
        child_types: &[],
        settle: None,
        extend_value: None,
        actions: &[],
        triggers: None,
        numbered: None,
        counted: None,
        numbering: None,
        inner: &[],
        item: None,
        static_count: None,
        refuses: None,
        counted_entries: None,
        clock: None,
        submit: None,
        roles: &[],
        structure_kind: None,
        gate: None,
        response: None,
        text: None,
        encloses: None,
        needs: None,
        list_item: None,
        scored: None,
        constrain_target: None,
        refine_target: None,
        drag: super::DragDecl::NONE,
        read_once: super::DESCRIBING,
        params: &[],
        planner_argument: None,
    }
}

impl ComponentDef {
    pub(super) const fn copyable(mut self) -> Self {
        self.flags.copyable = true;
        self
    }
    pub(super) const fn container(mut self) -> Self {
        self.flags.container = true;
        self
    }
    /// A reader works it (an input, a button, an answer): it has
    /// `disabled` (ADR 0122).
    pub(super) const fn worked(mut self) -> Self {
        self.flags.worked = true;
        self
    }
    /// A copy with state of its owner starts it as the source's is.
    pub(super) const fn seeded_with_owner(mut self) -> Self {
        self.flags.seeded_with_owner = true;
        self
    }
    /// Whether its table ends with `disabled` (ADR 0122): what a reader
    /// works, and a container, which passes it on.
    pub(super) const fn has_disabled(&self) -> bool {
        // A graphical's (`located`) is held as its `fixed` is, and stops
        // nothing: a request on it is a value a reference may set (ADR
        // 0122, addendum).
        self.flags.worked
            || self.flags.container
            || self.flags.passes_disabled
            || self.flags.located
    }
    pub(super) const fn symbolic(mut self) -> Self {
        self.flags.symbolic = true;
        self
    }
    /// Made by the builder, never by a tag in the source.
    pub(super) const fn internal(mut self) -> Self {
        self.flags.internal = true;
        self
    }
    pub(super) const fn owned(mut self) -> Self {
        self.flags.owned = true;
        self
    }
    pub(super) const fn not_extendable(mut self) -> Self {
        self.flags.not_extendable = true;
        self
    }
    pub(super) const fn machinery(mut self, machinery: super::Machinery) -> Self {
        self.machinery = Some(machinery);
        self
    }
    /// What a reader's drag of its props means ([`super::DragDecl`], ADR
    /// 0125).
    pub(super) const fn drag(mut self, drag: super::DragDecl) -> Self {
        self.drag = drag;
        self
    }
    /// The children it uses only one of ([`super::ComponentDef::read_once`]).
    pub(super) const fn read_once(mut self, read_once: &'static [super::ComponentType]) -> Self {
        self.read_once = read_once;
        self
    }
    pub(super) const fn constrain_target(mut self, target: super::ConstrainTarget) -> Self {
        self.constrain_target = Some(target);
        self
    }
    pub(super) const fn refine_target(mut self, refine: super::ByElementTarget) -> Self {
        self.refine_target = Some(refine);
        self
    }
    /// The roles the type plays for the core ([`super::Role`]).
    /// A type with no props at all, not even the flags that hold an
    /// element (ADR 0087): the refused box, which stands for what could
    /// not be built.
    pub(super) const fn bare(mut self) -> Self {
        self.props = &[];
        self
    }
    pub(super) const fn roles(mut self, roles: &'static [super::Role]) -> Self {
        self.roles = roles;
        self
    }
    /// How the type is structure rather than content ([`super::StructureKind`]).
    pub(super) const fn structure_kind(mut self, kind: super::StructureKind) -> Self {
        self.structure_kind = Some(kind);
        self
    }
    /// What an answer's response reads of an input of the type
    /// ([`super::ResponseKind`]).
    pub(super) const fn response(mut self, response: super::ResponseKind) -> Self {
        self.response = Some(response);
        self
    }
    /// How a component of the type shows in text ([`super::TextKind`]).
    pub(super) const fn text(mut self, text: super::TextKind) -> Self {
        self.text = Some(text);
        self
    }
    /// What a component of the type changes about where its descendants
    /// are ([`super::Encloses`]).
    pub(super) const fn encloses(mut self, encloses: super::Encloses) -> Self {
        self.encloses = Some(encloses);
        self
    }
    /// What an author must give an element of the type for accessibility
    /// ([`super::Needs`]).
    pub(super) const fn needs(mut self, needs: super::Needs) -> Self {
        self.needs = Some(needs);
        self
    }
    /// The part the type plays in where a list item's number lines up
    /// ([`super::ListItemRole`]).
    pub(super) const fn list_item(mut self, role: super::ListItemRole) -> Self {
        self.list_item = Some(role);
        self
    }
    /// What the type is to scoring ([`super::Scored`]).
    pub(super) const fn scored(mut self, scored: super::Scored) -> Self {
        self.scored = Some(scored);
        self
    }
    /// An element of the type carrying `attr` is a `to` instead.
    pub(super) const fn rewrite(mut self, attr: &'static str, to: super::ComponentType) -> Self {
        self.rewrite = Some((attr, to));
        self
    }
    /// What a child of each tag is under it ([`super::ComponentDef::child_types`]).
    pub(super) const fn child_types(
        mut self,
        child_types: &'static [(&'static str, super::ComponentType)],
    ) -> Self {
        self.child_types = child_types;
        self
    }
    /// The type of an element whose count follows a value
    /// ([`super::Structural`], ADR 0041).
    pub(super) const fn structural(mut self, structural: super::Structural) -> Self {
        self.structural = Some(structural);
        self
    }
    /// The type of an element whose content is one reference to a math
    /// value (ADR 0063).
    pub(super) const fn over_value(mut self, ty: super::ComponentType) -> Self {
        self.over_value = Some(ty);
        self
    }
    /// The type of an element whose points attribute names a structural
    /// sequence of points (ADR 0075).
    pub(super) const fn over_iterations(mut self, ty: super::ComponentType) -> Self {
        self.over_iterations = Some(ty);
        self
    }
    /// The names its iterations' items go by ([`super::ComponentDef::items_named`]).
    pub(super) const fn items_named(mut self, named: super::ItemsNamed) -> Self {
        self.items_named = Some(named);
        self
    }
    /// What outlining settles of an element of the type ([`super::Settle`]).
    pub(super) const fn settle(mut self, settle: super::Settle) -> Self {
        self.settle = Some(settle);
        self
    }
    /// What `extend="$x.prop"` makes of the value ([`super::ExtendValue`]).
    pub(super) const fn extend_value(mut self, value: super::ExtendValue) -> Self {
        self.extend_value = Some(value);
        self
    }
    /// Its actions ([`super::ActionDecl`], ADR 0040).
    pub(super) const fn actions(mut self, actions: &'static [super::ActionDecl]) -> Self {
        self.actions = actions;
        self
    }
    /// What presses it besides a student ([`super::Triggers`], ADR 0042).
    pub(super) const fn triggers(mut self, triggers: super::Triggers) -> Self {
        self.triggers = Some(triggers);
        self
    }
    /// How its full number and title read ([`super::Numbered`]).
    pub(super) const fn numbered(mut self, numbered: super::Numbered) -> Self {
        self.numbered = Some(numbered);
        self
    }
    /// The divisions' sequence passes through it ([`super::Numbering`]):
    /// a flag, `flags: [container, passes_divisions]`.
    pub(super) const fn passes_divisions(mut self) -> Self {
        self.numbering = Some(super::Numbering::PassesDivisions);
        self
    }
    /// Both sequences pass through it ([`super::Numbering`]): a flag,
    /// `flags: [container, passes_both]`.
    pub(super) const fn passes_both(mut self) -> Self {
        self.numbering = Some(super::Numbering::PassesBoth);
        self
    }
    /// A sectioning component with no number ([`super::Numbering`]): a
    /// flag, `flags: [container, unnumbered_division]`.
    pub(super) const fn unnumbered_division(mut self) -> Self {
        self.numbering = Some(super::Numbering::Unnumbered);
        self
    }
    /// The inputs it owns ([`super::InnerInput`], ADR 0045).
    pub(super) const fn inner(mut self, inner: &'static [super::InnerInput]) -> Self {
        self.inner = inner;
        self
    }
    /// The component it makes per iteration ([`super::ItemDecl`], ADR 0040).
    pub(super) const fn item(mut self, item: super::ItemDecl) -> Self {
        self.item = Some(item);
        self
    }
    /// How it counts its entries from what its record names
    /// ([`super::ComponentDef::counted_entries`]).
    pub(super) const fn counted_entries(mut self, counted: super::decl::CountedEntries) -> Self {
        self.counted_entries = Some(counted);
        self
    }
    /// How many entries its record makes ([`super::ComponentDef::static_count`]).
    pub(super) const fn static_count(
        mut self,
        count: fn(&crate::compile::api::Record) -> Option<usize>,
    ) -> Self {
        self.static_count = Some(count);
        self
    }
    /// What it refuses before it is planned
    /// ([`super::ComponentDef::refuses`]).
    pub(super) const fn refuses(
        mut self,
        refuses: fn(&crate::dast::Dast, crate::dast::NodeId) -> Option<crate::error::Error>,
    ) -> Self {
        self.refuses = Some(refuses);
        self
    }
    /// When it next wants to hear the host's time
    /// ([`super::ComponentDef::clock`]).
    pub(super) const fn clock(
        mut self,
        clock: fn(&crate::document::Document, crate::index::CompIdx) -> f64,
    ) -> Self {
        self.clock = Some(clock);
        self
    }
    /// The gate it sets on each of its children ([`super::StepGate`], ADR
    /// 0062).
    pub(super) const fn gate(mut self, gate: super::StepGate) -> Self {
        self.gate = Some(gate);
        self
    }
    /// The counter it takes a number from ([`super::Counted`]).
    pub(super) const fn counted(mut self, counted: super::Counted) -> Self {
        self.counted = Some(counted);
        self
    }
    /// What an answer's response is ([`super::Submit`]).
    pub(super) const fn submit(mut self, submit: super::Submit) -> Self {
        self.submit = Some(submit);
        self
    }
    pub(super) const fn owner(mut self, owner: super::ComponentType) -> Self {
        self.owner = Some(owner);
        self
    }
    pub(super) const fn generated(mut self) -> Self {
        self.flags.generated = true;
        self
    }
    pub(super) const fn located(mut self) -> Self {
        self.flags.located = true;
        self
    }
    pub(super) const fn style_scope(mut self) -> Self {
        self.flags.style_scope = true;
        self
    }
    pub(super) const fn passes_disabled(mut self) -> Self {
        self.flags.passes_disabled = true;
        self
    }
    pub(super) const fn owner_reads_hide(mut self) -> Self {
        self.flags.owner_reads_hide = true;
        self
    }
    pub(super) const fn style_holder(mut self) -> Self {
        self.flags.style_holder = true;
        self
    }
    pub(super) const fn style_definition(mut self) -> Self {
        self.flags.style_definition = true;
        self
    }
    pub(super) const fn style_palette(mut self) -> Self {
        self.flags.style_palette = true;
        self
    }
    /// A reader's navigation ([`super::Flags::navigation`]).
    pub(super) const fn navigation(mut self) -> Self {
        self.flags.navigation = true;
        self
    }

    /// A `readOnly` that refuses a reader ([`super::Flags::read_only_attr`]).
    pub(super) const fn read_only_attr(mut self) -> Self {
        self.flags.read_only_attr = true;
        self
    }

    pub(super) const fn collapsible(mut self) -> Self {
        self.flags.collapsible = true;
        self
    }
    /// Its written text warns at a dangling operator
    /// ([`super::Flags::warns_at_dangling_operator`]).
    pub(super) const fn warns_at_dangling_operator(mut self) -> Self {
        self.flags.warns_at_dangling_operator = true;
        self
    }
    /// A blank in the math written as its content warns
    /// ([`super::Flags::warns_at_blank_content`]).
    pub(super) const fn warns_at_blank_content(mut self) -> Self {
        self.flags.warns_at_blank_content = true;
        self
    }
    /// A tuple written as its content tells how many entries it has
    /// ([`super::Flags::keeps_entries`]).
    pub(super) const fn keeps_entries(mut self) -> Self {
        self.flags.keeps_entries = true;
        self
    }
    /// It shows 14 digits by default ([`super::Flags::shows_rounded_digits`]).
    pub(super) const fn shows_rounded_digits(mut self) -> Self {
        self.flags.shows_rounded_digits = true;
        self
    }
    /// Its display settings are its own or the default, never a sole
    /// child's ([`super::Flags::own_display_settings`]).
    pub(super) const fn own_display_settings(mut self) -> Self {
        self.flags.own_display_settings = true;
        self
    }
    /// A math reads it whole as its `math` ([`super::Flags::math_in_math`]).
    pub(super) const fn math_in_math(mut self) -> Self {
        self.flags.math_in_math = true;
        self
    }
    /// Written in a math, it is the number it groups
    /// ([`super::Flags::groups_a_number`]).
    pub(super) const fn groups_a_number(mut self) -> Self {
        self.flags.groups_a_number = true;
        self
    }
    /// It takes the compare attributes and compares nothing by them
    /// ([`super::Flags::compares_nothing`]).
    pub(super) const fn compares_nothing(mut self) -> Self {
        self.flags.compares_nothing = true;
        self
    }

    /// An evaluation of it is a number ([`super::Flags::evaluated_numerically`]).
    pub(super) const fn evaluated_numerically(mut self) -> Self {
        self.flags.evaluated_numerically = true;
        self
    }
    /// An evaluation in it is its value ([`super::Flags::shows_evaluations`]).
    pub(super) const fn shows_evaluations(mut self) -> Self {
        self.flags.shows_evaluations = true;
        self
    }
    /// A `domain` may name it ([`super::Flags::gives_domain`]).
    pub(super) const fn gives_domain(mut self) -> Self {
        self.flags.gives_domain = true;
        self
    }
    /// Its center is numbers ([`super::Flags::center_in_numbers`]).
    pub(super) const fn center_in_numbers(mut self) -> Self {
        self.flags.center_in_numbers = true;
        self
    }
    /// References written side by side in it are one operand
    /// ([`super::Flags::joins_references`]).
    pub(super) const fn joins_references(mut self) -> Self {
        self.flags.joins_references = true;
        self
    }

    /// Text in it is read as nothing ([`super::Flags::reads_no_text`]).
    pub(super) const fn reads_no_text(mut self) -> Self {
        self.flags.reads_no_text = true;
        self
    }
    /// `numValues` does not name its `numComponents` ([`super::Flags::no_num_values`]).
    pub(super) const fn no_num_values(mut self) -> Self {
        self.flags.no_num_values = true;
        self
    }
    /// A copy's entries replace its source's ([`super::Flags::copy_replaces_entries`]).
    pub(super) const fn copy_replaces_entries(mut self) -> Self {
        self.flags.copy_replaces_entries = true;
        self
    }
    /// Its value compares in any order ([`super::Flags::compares_unordered`]).
    pub(super) const fn compares_unordered(mut self) -> Self {
        self.flags.compares_unordered = true;
        self
    }

    /// Its value is a list of its own ([`super::Flags::value_is_list`]).
    pub(super) const fn value_is_list(mut self) -> Self {
        self.flags.value_is_list = true;
        self
    }
    /// It takes no write as a whole ([`super::Flags::takes_no_whole_write`]).
    pub(super) const fn takes_no_whole_write(mut self) -> Self {
        self.flags.takes_no_whole_write = true;
        self
    }
    /// An extend of it that writes only how it is drawn is bare
    /// ([`super::Flags::drawn_extend_is_bare`]).
    pub(super) const fn drawn_extend_is_bare(mut self) -> Self {
        self.flags.drawn_extend_is_bare = true;
        self
    }

    /// ([`super::Flags::shown_extend_is_bare`]).
    pub(super) const fn shown_extend_is_bare(mut self) -> Self {
        self.flags.shown_extend_is_bare = true;
        self
    }
    /// Its LaTeX tags its rows with their numbers
    /// ([`super::Flags::tags_rows`]).
    pub(super) const fn tags_rows(mut self) -> Self {
        self.flags.tags_rows = true;
        self
    }

    /// Drawn through the `vertices` it is given, and nothing without
    /// ([`super::Flags::drawn_through_vertices`]).
    pub(super) const fn drawn_through_vertices(mut self) -> Self {
        self.flags.drawn_through_vertices = true;
        self
    }
    /// Its rows are numbered ([`super::Flags::numbers_rows`]).
    pub(super) const fn numbers_rows(mut self) -> Self {
        self.flags.numbers_rows = true;
        self
    }
    /// Lends its items its owned children ([`super::Flags::lends_owned`]).
    pub(super) const fn lends_owned(mut self) -> Self {
        self.flags.lends_owned = true;
        self
    }
    /// Its value is a matrix ([`super::Flags::matrix`]).
    pub(super) const fn matrix(mut self) -> Self {
        self.flags.matrix = true;
        self
    }
    /// A press whose write is dropped warns ([`super::Flags::warns_when_dropped`]).
    pub(super) const fn warns_when_dropped(mut self) -> Self {
        self.flags.warns_when_dropped = true;
        self
    }

    /// It is a solution: [`super::Flags::solution`].
    pub(super) const fn solution(mut self) -> Self {
        self.flags.solution = true;
        self
    }
    /// Its press presses its children in turn
    /// ([`super::Flags::presses_in_turn`]).
    pub(super) const fn presses_in_turn(mut self) -> Self {
        self.flags.presses_in_turn = true;
        self
    }
    /// An element among its value children is built and joined
    /// ([`super::Flags::joins_elements`]).
    pub(super) const fn joins_elements(mut self) -> Self {
        self.flags.joins_elements = true;
        self
    }
    /// Its children are source it shows ([`super::Flags::shows_source`]).
    pub(super) const fn shows_source(mut self) -> Self {
        self.flags.shows_source = true;
        self
    }
    /// Its content is another document's source
    /// ([`super::Flags::source_content`]).
    pub(super) const fn source_content(mut self) -> Self {
        self.flags.source_content = true;
        self
    }
    /// It and its descendants would tell the order they were written in
    /// ([`super::Flags::hides_authored_order`]).
    pub(super) const fn hides_authored_order(mut self) -> Self {
        self.flags.hides_authored_order = true;
        self
    }
    /// Its items are wired from its table alone ([`super::Flags::derived_items`]).
    pub(super) const fn derived_items(mut self) -> Self {
        self.flags.derived_items = true;
        self
    }
    /// It draws its `text` where that is the one text written in it
    /// ([`super::Flags::text_drawn`]).
    pub(super) const fn text_drawn(mut self) -> Self {
        self.flags.text_drawn = true;
        self
    }

    /// Its planner reads a `prefill` condition
    /// ([`super::Flags::prefill_condition`]).
    pub(super) const fn prefill_condition(mut self) -> Self {
        self.flags.prefill_condition = true;
        self
    }

    /// Drawn in text as its value ([`super::Flags::value_in_text`]).
    pub(super) const fn value_in_text(mut self) -> Self {
        self.flags.value_in_text = true;
        self
    }
    /// Its value read by the view for its parent
    /// ([`super::Flags::read_by_view`]).
    pub(super) const fn read_by_view(mut self) -> Self {
        self.flags.read_by_view = true;
        self
    }
    /// Drawn by its parent, with what it holds
    /// ([`super::Flags::drawn_by_parent`]).
    pub(super) const fn drawn_by_parent(mut self) -> Self {
        self.flags.drawn_by_parent = true;
        self
    }
    /// A collect gathers it whole ([`super::Flags::gathered_whole`]).
    pub(super) const fn gathered_whole(mut self) -> Self {
        self.flags.gathered_whole = true;
        self
    }
    /// Its display settings are its entries' ([`super::Flags::settings_for_entries`]).
    pub(super) const fn settings_for_entries(mut self) -> Self {
        self.flags.settings_for_entries = true;
        self
    }
    /// A copy of it is it rebuilt ([`super::Flags::rebuilt_on_copy`]).
    pub(super) const fn rebuilt_on_copy(mut self) -> Self {
        self.flags.rebuilt_on_copy = true;
        self
    }
    /// Where a component of the type is drawn.
    pub(super) const fn renders(mut self, renders: super::Renders) -> Self {
        self.renders = renders;
        self
    }
    /// The same definition under other tags (`<derivative>` is a
    /// `<function>`'s).
    pub(super) const fn with_tags(mut self, tags: &'static [&'static str]) -> Self {
        self.tags = tags;
        self
    }
    /// The argument a `tags { .. }` table's row hands the planner (its
    /// `argument:`, which the table writes).
    pub(super) const fn planner_argument(
        mut self,
        argument: &'static super::PlannerArgument,
    ) -> Self {
        self.planner_argument = Some(argument);
        self
    }
    /// A list whose entries are `less` fewer than its children's
    /// (`<differences>`'s; [`ListPoints::Given::from_children`](super::ListPoints)).
    pub(super) const fn with_entries_less(mut self, less: u8) -> Self {
        if let Some(list) = &mut self.list
            && let super::ListPoints::Given { from_children, .. } = &mut list.points
        {
            *from_children = Some(less);
        }
        self
    }
    pub(super) const fn planner(mut self, planner: crate::compile::api::Planner) -> Self {
        self.planner = planner;
        self
    }
    pub(super) const fn attributes(mut self, attributes: &'static [super::AttrDecl]) -> Self {
        self.attributes = attributes;
        self
    }
    /// How the type reads its children.
    pub(super) const fn children(mut self, children: super::ChildrenDecl) -> Self {
        self.children = children;
        self
    }
    pub(super) const fn params(mut self, params: &'static [&'static str]) -> Self {
        self.params = params;
        self
    }
    pub(super) const fn default_prop(mut self, prop: &'static str) -> Self {
        self.default_prop = Some(prop);
        self
    }
    pub(super) const fn combined_props(
        mut self,
        combined_props: &'static [(&'static str, &'static [&'static str])],
    ) -> Self {
        self.combined_props = combined_props;
        self
    }
    pub(crate) const fn list(mut self, list: super::ListProp) -> Self {
        self.list = Some(list);
        self
    }
    pub(super) const fn alternate_names(
        mut self,
        alternate_names: &'static [(&'static str, &'static str)],
    ) -> Self {
        self.alternate_names = alternate_names;
        self
    }
    pub(super) const fn presentation(mut self, presentation: &'static [&'static str]) -> Self {
        self.presentation = presentation;
        self
    }
    pub(super) const fn value_attributes(mut self, names: &'static [&'static str]) -> Self {
        self.value_attributes = names;
        self
    }
    pub(super) const fn reads_as(mut self, component_type: super::ComponentType) -> Self {
        self.reads_as = Some(component_type);
        self
    }
    /// A sticky group member of `shape`: its points are its list's, or,
    /// with no list, its default prop's, a combined prop of coordinates.
    /// Panics at compile time when it has neither.
    pub(super) const fn sticky(mut self, shape: crate::tick::snap::Shape) -> Self {
        let points = match &self.list {
            Some(list) => match list.points {
                super::ListPoints::Table(pairs) => super::StickyPoints::Props {
                    first: at(self.props, pairs[0][0]),
                    n: pairs.len(),
                },
                super::ListPoints::Given { .. } => super::StickyPoints::List,
            },
            None => {
                let Some(default) = self.default_prop else {
                    panic!("a sticky type without a list needs a default prop of coordinates");
                };
                let mut i = 0;
                let mut parts: Option<&[&str]> = None;
                while i < self.combined_props.len() {
                    if str_eq(self.combined_props[i].0, default) {
                        parts = Some(self.combined_props[i].1);
                    }
                    i += 1;
                }
                let Some(parts) = parts else {
                    panic!("a sticky type's default prop must be a combined prop of coordinates");
                };
                super::StickyPoints::Props {
                    first: at(self.props, parts[0]),
                    // A point is one, whatever its count of coordinates
                    // (#4315).
                    n: match shape {
                        crate::tick::snap::Shape::Point => 1,
                        _ => parts.len() / 2,
                    },
                }
            }
        };
        self.sticky = Some((shape, points));
        self
    }
}

/// The position of attribute `name` among `attrs`, for a type's `attr`
/// constants. A name not declared fails to compile.
pub(crate) const fn attr_index(attrs: &[super::AttrDecl], name: &str) -> u8 {
    let mut i = 0;
    while i < attrs.len() {
        if str_eq(attrs[i].name, name) {
            return i as u8;
        }
        i += 1;
    }
    panic!("no such attribute")
}

/// An attribute's name as a block writes it, a keyword as a raw
/// identifier (`r#type` is `type`).
pub(crate) const fn raw_name(name: &str) -> &str {
    let bytes = name.as_bytes();
    if bytes.len() > 2 && bytes[0] == b'r' && bytes[1] == b'#' {
        match std::str::from_utf8(bytes.split_at(2).1) {
            Ok(s) => s,
            Err(_) => panic!("an attribute name is UTF-8"),
        }
    } else {
        name
    }
}

/// The position of the group `name` among `groups`, for a type's typed
/// record. A name not declared fails to compile.
pub(crate) const fn group_index(groups: &[super::ChildGroup], name: &str) -> usize {
    let mut i = 0;
    while i < groups.len() {
        if str_eq(groups[i].name, name) {
            return i;
        }
        i += 1;
    }
    panic!("no such group")
}

/// The position of the prop `name` in `defs`, if it has one: the one
/// lookup by name, usable in `const`.
pub(crate) const fn find(defs: &[&PropDef], name: &str) -> Option<usize> {
    let mut i = 0;
    while i < defs.len() {
        if str_eq(defs[i].name, name) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// The position of the prop `name` in `defs`, for a type's named
/// positions. A name not in the table fails to compile.
/// A type's second public sequences over its own ports with no list of
/// entries before them (`sequence: [name, ..]`, ADR 0053): a list of no
/// cells an entry, whose named sequences (`names`) are one cell an entry
/// each, as many as the element's planner makes (a `<choiceInput>`'s
/// `choiceOrder`, `selectedIndices` and `selectedValues`), those in
/// `quiet` read by no renderer, those in `unnamed` no name an author
/// writes, and those in `written` written by an
/// action (an answer's `submittedIndices`). It has no rows and is no
/// text of the element.
pub(crate) const fn sequence_only(
    names: &'static [&'static str],
    quiet: &'static [&'static str],
    unnamed: &'static [&'static str],
    written: &'static [&'static str],
    sequence_lives: &'static [(&'static str, &'static str)],
) -> super::ListProp {
    super::ListProp {
        names: &[],
        item: names[0],
        points: super::ListPoints::Given {
            coords: &[],
            alternate_name: None,
            attribute: None,
            max: None,
            max_by: None,
            from_children: None,
            entry: super::EntryKind::Number,
        },
        interactive: false,
        rendered: true,
        sequences: names,
        point_sequences: &[],
        groups: &[],
        live: None,
        quiet,
        unnamed,
        written,
        sequence_lives,
        own_hides: false,
        named: &[],
    }
}

pub(crate) const fn at(defs: &[&PropDef], name: &str) -> usize {
    match find(defs, raw_name(name)) {
        Some(i) => i,
        None => panic!("no such prop"),
    }
}

/// Whether `name` is a prop of `defs`, usable in `const`.
pub(crate) const fn has(defs: &[&PropDef], name: &str) -> bool {
    find(defs, name).is_some()
}

/// `a == b`, usable in `const`.
pub(crate) const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// A component type's whole definition in one block: its tags, flags,
/// props, combined props, list, alternate names, attributes, parameters
/// and planner. It makes the row `DEFINITION`, the table `PROPS`, the
/// typed plan `Props` and the typed record `Attrs`. Each prop is named
/// once, as an identifier, so a combined or computed prop naming one the
/// table lacks fails to compile. The sections come in the order below;
/// only `tags`, `props` and `planner` are required.
///
/// `tags { "em", "alert", "q" => .text(..), .. }`, in place of
/// `tags: [..]`, makes one component type per row from the one block:
/// everything the block declares is shared, and a row gives its tag and,
/// after `=>`, how it changes a declared field, by the builder of that
/// name (`"q" => .text(TextKind::Delimited("\"", "\""))`). What differs
/// about a type is on its row. Rows may instead each give the argument the
/// planner takes, `fn plan(ctx, op: &OneInput)`, by which it tells the
/// types apart without matching on one: `tags { "abs" => OneInput(..),
/// "sign" => OneInput(..) }`, a change after a second `=>`
/// (`"differences" => Scan::Differences => .with_entries_less(1)`). Every
/// row's argument is of the type the planner takes, or it fails to
/// compile, and the planner must then be `Plan(f)`. The block makes
/// `DEFINITION`, the block as declared under its first tag, and `TAGS`, by
/// which the type list names each row's type
/// (`Sign => operators::abs::TAGS["sign"]`); a tag the table lacks fails to
/// compile. Several tags of one type, with nothing to tell them apart, are
/// still `tags: ["xLabel", "yLabel"]`.
///
/// `reads_as: T` says a bare reference to a component of this type is a
/// `T` holding its value, not a copy (`$mi` of a `<mathInput>` is a
/// `<math>`); its props alias the referent's of the same name.
///
/// `roles: [Root]` says the core makes a component of this type when it
/// needs one in that role ([`super::Role`]), so the core names the role,
/// not the type.
///
/// `structure: Gate { active: active }` says the type is structure rather
/// than content ([`super::StructureKind`]): `Transparent` (or `Transparent {
/// choice: p }`), `Gate { active: p }` or `Repeat { count: p }`, each `p`
/// a prop of the table.
///
/// `response: Math(expr)` makes the type an answer's input whose response
/// reads that prop ([`super::ResponseKind`]), and `text: Number(value)`
/// says how a component shows in text ([`super::TextKind`]).
/// `encloses: Graph(xmin, xmax, ymin, ymax)` or `encloses:
/// Sticky(threshold, relative)` says what it changes about where its
/// descendants are ([`super::Encloses`]). `needs: Label` says what the
/// accessibility lint asks an author for ([`super::Needs`]). `scored:
/// Skip`, `scored: Item(credit, weight)` or `scored: Aggregates(weight,
/// flag)` says what the type is to scoring ([`super::Scored`]). `rewrite
/// { rendered: ConditionalContent }` makes an element carrying the
/// attribute one of that type instead. `settle: CollectsByAttr(componentType,
/// from)` or `FromMathText(f)`
/// says what outlining settles of an element ([`super::Settle`]). `extend_value: Scalar(value)`,
/// `Point(f)`, `Expr(f)`, `List`, `Attr(name)` or `Children` says what
/// `extend="$x.prop"` makes of the value ([`super::ExtendValue`]). `triggers { when: p }` says the
/// rise of the 0/1 prop `p` presses it ([`super::Triggers`], ADR 0042),
/// and `numbered:
/// Titled(include, label, f)` how a number and title read
/// ([`super::Numbered`]), `Titled(include, label, f, item, asList, block)` with
/// the props saying it is a list item and its children are (ADR 0054),
/// and whether its label makes it a titled block (PROPERTIES-2.2); `counted: Figures(number)` or `counted:
/// Footnotes` the document-wide counter it takes a number from, and the
/// prop saying whether it does ([`super::Counted`], ADR 0044). `submit: Copies(response, submitted)` says
/// what an answer's response is, for what reads one ([`super::Submit`]).
/// `actions { submitAnswer: submit, pointClicked: nothing [Click] }`
/// lists the type's actions, each a function over an
/// [`ActionView`](crate::document::ActionView) returning requests, an
/// act unless marked a `[Click]` or `[Focus]` ([`super::ActionDecl`], ADR
/// 0040); `[Act, allowReflection]` names the prop that refuses it while it
/// is false. A prop option `infinite` lets a prop hold infinity. A prop
/// option `expr_of: expr` or `expr_when: submitted` says the prop stands
/// for an expression ([`super::ExprOf`]).
///
/// `Planned` has one field per prop the planner plans, in table order:
/// every prop but a `computed`, an `aggregate`, an `anchor`, a `display`
/// or a `list_len` one, which the table gives itself. A planner fills it as a struct literal
/// (`wiring.set_planned(Planned { .. })`), so a prop left unplanned does
/// not compile, and one the table gives is not the planner's to write.
/// `Props<T>` has one field per prop of the table: `Props::PORTS` holds
/// every prop's port, by which a planner names it in its wiring, and
/// `Props::<usize>::AT` every prop's position.
///
/// `params { .. }` names the parameters the planner introduces that no
/// attribute gives: named given leaves with a default (a line's distance
/// along its direction), shared by a copy, as constants of a `param`
/// module.
///
/// `presentation { .. }` names the attributes of this type that a renderer
/// reads and the core does not (a `<ref>`'s `to`).
///
/// `inner { numerator: MathInput, denominator: MathInput }`, after
/// `params`, names the inputs a component of the type owns, made as its
/// first children and wired by its planner ([`super::InnerInput`], ADR
/// 0045).
///
/// `attributes { .. }` declares the attributes the type's planner reads,
/// each with its kind: `center: Point`, `radius: Scalar`,
/// `through: Points(3)`, `hide: Flag(false)`, `verticesDraggable: OptFlag`
/// (a flag, none when absent, for a planner to default to another),
/// `rigid: Bool(false)`,
/// `minShrink: Number(0.1)`, `rotateAround: Text`, `equation: Math`,
/// `function: Ref`. The planner reads them typed, as the struct `Attrs`
/// (`Attrs::of(ctx.record())`). A module `attr` holds one
/// `compile::api::Attr` per name (`attr::radius`), by which a planner says
/// what gave a given leaf (`Wire::given_by(attr::radius, v)`); a
/// misspelling does not compile.
///
/// A prop is `name: source`, the source one of `by_planner`, `children`,
/// `attr(default)`, `choice(choices)` (a presentation
/// setting, ADR 0089), `echo(default)` (an attribute read back as a prop,
/// ADR 0124), `computed(op, [args])`,
/// `aggregate(op, collection)`, `anchor(coord)` or `list_len` (how many
/// entries its list holds), where an arg is a prop or a literal in
/// parentheses (`[radius, (2.0)]`), optionally followed by `{ attribute:
/// a, bind: b, ref_prop: p, text, interactive, written_by_action,
/// rendered, score, read_by_action, sampled: p }`, each as the [`Prop`]
/// builder of that name. A list ending `interactive: true` or `rendered:
/// true` marks every point so.
///
/// A table ending `..anchor` has, last, the two props of where a value is
/// drawn in a graph, `anchorX: anchor(0)` and `anchorY: anchor(1)`
/// ([`PropFrom::Anchor`]).
///
/// `value: Number`, `value: Boolean`, `value: Text` or `value: Math(expr)`,
/// where `text:` would be, says the type holds one value, in its prop
/// `value`: it shows in text as that kind (`text: Number(value)`, `text:
/// Math(expr, value)`), `extend="$x.prop"` makes its value of a scalar
/// (`extend_value: Scalar(value)`), and a bare reference reads it
/// (`default_prop: value`). A type that is one of the three and not the
/// others writes them out.
///
/// `renders: Never` or `renders: InGraph`, after `flags`, says where a
/// component of the type is drawn ([`super::Renders`]); by default
/// wherever it is. `sticky: shape` makes the type a sticky group member
/// whose points are its list's, or its default prop's coordinates.
///
/// ```ignore
/// component! {
///     /// `<clamped lo="0" hi="1">`: its `value` held between `lo` and `hi`.
///     tags: ["clamped"],
///     flags: [copyable],
///     default_prop: clamped,
///     props {
///         value: attr(0.0),
///         lo: attr(0.0),
///         hi: attr(1.0),
///         atLeastLo: computed(OpSpec::Max, [value, lo]),
///         clamped: computed(OpSpec::Min, [atLeastLo, hi]),
///     }
///     planner: Props,
/// }
/// ```
macro_rules! component {
    // A `tags { .. }` table with no planner argument: the block under its
    // first tag, and `TAGS`, every row's type.
    (
        $(#[$doc:meta])*
        tags {
            $(#[$doc0:meta])* $tag0:literal $(=> $(.$change0:ident($($carg0:tt)*))+)?
            $(, $(#[$tdoc:meta])* $tag:literal
                $(=> $(.$change:ident($($carg:tt)*))+)?)* $(,)?
        }
        $($rest:tt)*
    ) => {
        $crate::components::define::component! {
            $(#[$doc])*
            tags: [$tag0],
            $($rest)*
        }

        $crate::components::define::component!(@table
            [$tag0] [$($(.$change0($($carg0)*))+)?];
            $([$tag] [$($(.$change($($carg)*))+)?];)*
        );
    };
    // A `tags { .. }` table whose rows hand the planner an argument: the
    // block under its first tag, its planner handed each row's argument,
    // and `TAGS`, every row's type.
    (
        $(#[$doc:meta])*
        tags {
            $(#[$doc0:meta])* $tag0:literal => $arg0:expr
                $(=> $(.$change0:ident($($carg0:tt)*))+)?
            $(, $(#[$tdoc:meta])* $tag:literal => $arg:expr
                $(=> $(.$change:ident($($carg:tt)*))+)?)* $(,)?
        }
        $($rest:tt)*
    ) => {
        $crate::components::define::component! {
            $(#[$doc])*
            tags: [$tag0],
            argument: $arg0,
            $($rest)*
        }

        $crate::components::define::component!(@table
            [$tag0] [
                .planner_argument({
                    const ARGUMENT: &$crate::components::PlannerArgument = &$arg0;
                    ARGUMENT
                })
                $($(.$change0($($carg0)*))+)?
            ];
            $([$tag] [
                .planner_argument({
                    const ARGUMENT: &$crate::components::PlannerArgument = &$arg;
                    ARGUMENT
                })
                $($(.$change($($carg)*))+)?
            ];)*
        );

        // Every row's argument is of one type: the first's, which the
        // planner takes (`@planner`).
        const _: () = {
            #[allow(dead_code)]
            fn one_type() {
                let _ = [&$arg0 $(, &$arg)*];
            }
        };
    };
    // A table's `TAGS`: each row's type, the block's definition under the
    // row's tag with the row's argument and changes.
    (@table $([$tag:literal] [$($set:tt)*];)*) => {
        /// The block's types, one per row of its `tags { .. }` table:
        /// `TAGS.get("tag")`, as the type list names them.
        pub(crate) struct TagTable;

        impl TagTable {
            /// The type of the row of `tag`. A tag the table lacks fails to
            /// compile, as the type list is a `const`.
            pub(crate) const fn get(self, tag: &str) -> $crate::components::ComponentDef {
                $(if $crate::components::define::str_eq(tag, $tag) {
                    return DEFINITION.with_tags(&[$tag]) $($set)*;
                })*
                panic!("a tag its `tags {{ .. }}` table does not list")
            }
        }

        /// The block's types by tag ([`TagTable::get`]).
        pub(crate) const TAGS: TagTable = TagTable;
    };
    // A type with no props of its own.
    (
        $(#[$doc:meta])*
        tags: [$($tag:literal),+ $(,)?],
        $(argument: $argument:expr,)?
        $(flags: [$($flag:ident),* $(,)?],)?
        $(renders: $renders:ident,)?
        $(reads_as: $ras:ident,)?
        $(roles: [$($role:ident),* $(,)?],)?
        $(structure: $stkind:ident $({ $($stfield:ident : $stprop:ident),* $(,)? })?,)?
        $(encloses: $ekind:ident,)?
        $(needs: $needs:ident,)?
        $(list_item: $liro:ident,)?
        $(scored: $sckind:ident $(($($scprop:ident),+ $(,)?))?,)?
        $(rewrite { $rwattr:ident : $rwto:ident $(,)? })?
        $(settle: $sekind:ident ($($searg:tt)+),)?
        $(extend_value: $evkind:ident $(($($evarg:tt)+))?,)?
        $(numbered: $nukind:ident ($($nuarg:tt)+),)?
        $(counted: $cokind:ident $(($cowhen:ident))?,)?
        $(submit: $sbkind:ident ($($sbarg:tt)+),)?
        $(presentation { $($prname:ident),* $(,)? })?
        $(value_attributes { $($vaname:ident),* $(,)? })?
        $(read_once { $($roty:ident),* $(,)? })?
        $(attributes { $($aname:ident : $akind:ident $(($($akarg:tt)*))?),* $(,)? })?
        $(actions { $($actname:ident : $actfn:path $([$actev:ident $(, $actif:ident)?])?),* $(,)? })?
        $(children: $ckind:ident $({ $($gname:ident : [$($gty:ident),* $(,)?]),* $(,)? })? $(,)?)?
        $(machinery: $mach:ident,)?
        $(owner: $owner:ident,)?
        $(planner: $pkind:ident $(($pfn:path))? $(,)?)?
    ) => {
        $(#[$doc])*
        pub(crate) const DEFINITION: $crate::components::ComponentDef =
            $crate::components::define::definition(
                &[$($tag),+],
                if $crate::components::define::definition(&[], &[])
                    $($(.$flag())*)?
                    .has_disabled()
                {
                    $crate::components::define::ONLY_HOLD_FLAGS
                } else {
                    $crate::components::define::ONLY_FIXED_FLAGS
                },
            )
                $(.planner_argument({
                    const ARGUMENT: &$crate::components::PlannerArgument = &$argument;
                    ARGUMENT
                }))?
                $($(.$flag())*)?
                $(.renders($crate::components::Renders::$renders))?
                $(.reads_as($crate::components::ComponentType::$ras))?
                $(.roles(&[$($crate::components::Role::$role),*]))?
                $(.structure_kind($crate::components::define::component!(@structure $stkind $({ $($stfield : $stprop),* })?)))?
                $(.encloses($crate::components::define::component!(@encloses $ekind)))?
                $(.needs($crate::components::Needs::$needs))?
                $(.list_item($crate::components::ListItemRole::$liro))?
                $(.scored($crate::components::define::component!(@scored $sckind $(($($scprop),+))?)))?
                $(.rewrite(stringify!($rwattr), $crate::components::ComponentType::$rwto))?
                $(.settle($crate::components::define::component!(@settle $sekind($($searg)+))))?
                $(.extend_value($crate::components::define::component!(@extend_value $evkind $(($($evarg)+))?)))?
                $(.numbered($crate::components::define::component!(@numbered $nukind($($nuarg)+))))?
                $(.counted($crate::components::define::component!(@counted $cokind [] $([$cowhen])?)))?
                $(.submit($crate::components::define::component!(@submit $sbkind($($sbarg)+))))?
                $(.presentation(&[$(stringify!($prname)),*]))?
                $(.value_attributes(&[$(stringify!($vaname)),*]))?
                $(.read_once(&[$($crate::components::ComponentType::$roty),*]))?
                .attributes(ATTRS)
                $(.actions(&[$($crate::components::ActionDecl {
                    name: stringify!($actname),
                    run: $actfn,
                    event: $crate::components::define::component!(@event $($actev)?),
                    only_if: $crate::components::define::component!(@only_if $($($actif)?)?),
                }),*]))?
                .children(CHILDREN)
                $(.machinery($crate::components::Machinery::$mach))?
                $(.owner($crate::components::ComponentType::$owner))?
                .planner($crate::components::define::component!(@planner [$($argument)?] $($pkind $(($pfn))?)?));

        $crate::components::define::component!(@record
            [$($($aname : $akind $(($($akarg)*))?),*)?]
            [$($ckind $([$($gname : [$($gty),*]),*])?)?]
        );
    };
    (
        $(#[$doc:meta])*
        tags: [$($tag:literal),+ $(,)?],
        $(argument: $argument:expr,)?
        $(flags: [$($flag:ident),* $(,)?],)?
        $(renders: $renders:ident,)?
        $(reads_as: $ras:ident,)?
        $(roles: [$($role:ident),* $(,)?],)?
        $(structure: $stkind:ident $({ $($stfield:ident : $stprop:ident),* $(,)? })?,)?
        $(gate: Step($gcomp:ident, $gall:ident, $gfut:ident) {
            skip: [$($gskip:ident),* $(,)?],
            message: $gmsg:ident,
            headed: [$($ghead:ident),* $(,)?] $(,)?
        },)?
        $(item: $itty:ident ($itfn:path),)?
        $(items_named { names: [$($inname:ident),+ $(,)?], one: $inone:ident $(,)? })?
        $(response: $rkind:ident ($rprop:ident),)?
        $(value: $vkind:ident $(($($vprop:ident),+ $(,)?))?,)?
        $(text: $tkind:ident ($($tprop:ident),+ $(,)?),)?
        $(encloses: $ekind:ident $(($($eprop:ident),+ $(,)?))?,)?
        $(needs: $needs:ident,)?
        $(list_item: $liro:ident,)?
        $(scored: $sckind:ident $(($($scprop:ident),+ $(,)?))?,)?
        $(rewrite { $rwattr:ident : $rwto:ident $(,)? })?
        $(structural { when: [$($stwhen:ident),+ $(,)?], is: $stis:ident $(,)? })?
        $(over_value: $ovis:ident,)?
        $(over_iterations: $oiis:ident,)?
        $(child_types { $($cttag:ident : $ctty:ident),+ $(,)? })?
        $(settle: $sekind:ident ($($searg:tt)+),)?
        $(extend_value: $evkind:ident $(($($evarg:tt)+))?,)?
        $(triggers { when: $twhen:ident $(,)? })?
        $(numbered: $nukind:ident ($($nuarg:tt)+),)?
        $(counted: $cokind:ident $(($cowhen:ident))?,)?
        $(submit: $sbkind:ident ($($sbarg:tt)+),)?
        $(default_prop: $default:ident,)?
        $(sequence: [$($seqname:ident),+ $(,)?] $(quiet [$($seqquiet:ident),+ $(,)?])? $(unnamed [$($sequnnamed:ident),+ $(,)?])? $(written [$($seqwritten:ident),+ $(,)?])? $(live [$($seqlseq:ident : $seqllive:ident),+ $(,)?])?,)?
        props {
            $($pname:ident : $kind:ident $(($($karg:tt)*))? $({ $($opt:ident $(: $oval:ident)?),* $(,)? })?),* $(,)?
            $(.. $anch:ident)?
        }
        $(combined_props { $($cname:ident : [$($cpart:ident),+ $(,)?]),* $(,)? })?
        $(list {
            names: [$($lname:ident),+ $(,)?],
            item: $litem:ident,
            $(values: $lv:ident of $lvkind:ident
                $(, max_by: $lvmax:ident)?
                $(, entries: $lventries:ident $(less $lvless:literal)?)?
                $(, interactive: $lvinteractive:literal)?
                $(, rendered: $lvrendered:literal)?
                $(, live: $lvlive:ident)?
                $(, sequences: [$($lvseq:ident),+ $(,)?])?
                $(, written: [$($lvwritten:ident),+ $(,)?])?
                $(, sequence_live: [$($lvslseq:ident : $lvsllive:ident),+ $(,)?])?
                $(, own_hides: $lvownhides:literal)?
                $(, named: [$($lvnamed:ident),+ $(,)?])? $(,)?)?
            $(points: [$([$px:ident, $py:ident]),+ $(,)?]
                $(, interactive: $lpinteractive:literal)?
                $(, rendered: $lprendered:literal)?
                $(, sequences: [$($lpseq:ident),+ $(,)?])? $(,)?)?
            $(entry_coords: [$ex:ident, $ey:ident], max_by: $emax:ident, entries: children
                $(, interactive: $einteractive:literal)?
                $(, rendered: $erendered:literal)? $(,)?)?
            $(capped: [$qx:ident, $qy:ident], live: $qlive:ident
                $(, interactive: $qinteractive:literal)?
                $(, rendered: $qrendered:literal)?
                $(, sequences: [$($qseq:ident),+ $(,)?])?
                $(, sequence_live: [$($qslseq:ident : $qsllive:ident),+ $(,)?])? $(,)?)?
            $(coords: [$lx:ident, $ly:ident] $(, alternate_name: $lalt:ident)?,
                attribute: $lattr:ident $(, max: $lmax:expr)?
                $(, interactive: $lcinteractive:literal)?
                $(, rendered: $lcrendered:literal)?
                $(, sequences: [$($lcseq:ident),+ $(,)?])?
                $(, unnamed: [$($lcunnamed:ident),+ $(,)?])?
                $(, point_sequences: [$($lcpseq:ident),+ $(,)?])?
                $(, groups: [$($lcgroup:ident : [$($lcgmember:ident),+ $(,)?]),+ $(,)?])? $(,)?)?
        })?
        $(alternate_names { $($afrom:ident : $ato:ident),* $(,)? })?
        $(presentation { $($prname:ident),* $(,)? })?
        $(value_attributes { $($vaname:ident),* $(,)? })?
        $(sticky: $sticky:expr,)?
        $(constrain_target {
            $(ports: [$($ctport:ident),+ $(,)?], shape: $ctop:ident)?
            $(graph: $ctgraph:ident)?
            $(function: $ctfunction:ident)?
            $(by_element: $ctby:ident)?
            $(polygon: $ctclosed:literal $(, vertices: $ctcount:literal)?)? $(,)?
        })?
        $(refine_target: $refine:ident,)?
        $(drag {
            $(anchors { $($anfrom:ident : [$($anto:ident),+ $(,)?]),* $(,)? })?
            $(renames { $($rnfrom:ident : $rnto:ident),* $(,)? })?
            $(rule: $drule:path)? $(,)?
        })?
        $(read_once { $($roty:ident),* $(,)? })?
        $(attributes { $($aname:ident : $akind:ident $(($($akarg:tt)*))?),* $(,)? })?
        $(actions { $($actname:ident : $actfn:path $([$actev:ident $(, $actif:ident)?])?),* $(,)? })?
        $(params { $($param:ident),* $(,)? })?
        $(inner { $($iname:ident : $ity:ident),* $(,)? })?
        $(static_count: $scfn:path,)?
        $(refuses: $rfn:path,)?
        $(counted_entries { pieces: $cepieces:path, count: $cecount:path $(,)? })?
        $(clock: $clockfn:path,)?
        $(children: $ckind:ident $({ $($gname:ident : [$($gty:ident),* $(,)?]),* $(,)? })? $(,)?)?
        $(machinery: $mach:ident,)?
        $(owner: $owner:ident,)?
        $(planner: $pkind:ident $(($pfn:path))? $(,)?)?
    ) => {
        $(#[$doc])*
        pub(crate) const DEFINITION: $crate::components::ComponentDef =
            $crate::components::define::definition(&[$($tag),+], PROPS)
                $(.planner_argument({
                    const ARGUMENT: &$crate::components::PlannerArgument = &$argument;
                    ARGUMENT
                }))?
                $($(.$flag())*)?
                $(.renders($crate::components::Renders::$renders))?
                $(.reads_as($crate::components::ComponentType::$ras))?
                $(.roles(&[$($crate::components::Role::$role),*]))?
                $(.structure_kind($crate::components::define::component!(@structure $stkind $({ $($stfield : $stprop),* })?)))?
                $(.gate($crate::components::StepGate {
                    completed: $crate::components::define::at(PROPS, stringify!($gcomp)),
                    all: $crate::components::define::at(PROPS, stringify!($gall)),
                    future: $crate::components::define::at(PROPS, stringify!($gfut)),
                    skip: &[$($crate::components::ComponentType::$gskip),*],
                    message: $crate::components::ComponentType::$gmsg,
                    headed: &[$($crate::components::ComponentType::$ghead),*],
                }))?
                $(.item($crate::components::ItemDecl {
                    ty: $crate::components::ComponentType::$itty,
                    wire: {
                        fn wire(
                            ctx: &mut $crate::compile::api::ItemCtx<'_>,
                        ) -> Vec<($crate::compile::api::Port, $crate::compile::api::Wire)> {
                            $itfn(ctx).into_iter().collect()
                        }
                        wire
                    },
                }))?
                $(.items_named($crate::components::ItemsNamed {
                    names: &[$(stringify!($inname)),+],
                    one: stringify!($inone),
                }))?
                $(.response($crate::components::ResponseKind::$rkind(
                    $crate::components::define::at(PROPS, stringify!($rprop)),
                )))?
                $(
                    .text($crate::components::TextKind::$vkind(
                        $($($crate::components::define::at(PROPS, stringify!($vprop)),)+)?
                        $crate::components::define::at(PROPS, "value"),
                    ))
                    .extend_value($crate::components::ExtendValue::Scalar(
                        $crate::components::define::at(PROPS, "value"),
                    ))
                    .default_prop("value")
                )?
                $(.text($crate::components::TextKind::$tkind(
                    $($crate::components::define::at(PROPS, stringify!($tprop))),+
                )))?
                $(.encloses($crate::components::define::component!(@encloses $ekind $(($($eprop),+))?)))?
                $(.needs($crate::components::Needs::$needs))?
                $(.list_item($crate::components::ListItemRole::$liro))?
                $(.scored($crate::components::define::component!(@scored $sckind $(($($scprop),+))?)))?
                $(.rewrite(stringify!($rwattr), $crate::components::ComponentType::$rwto))?
                $(.structural($crate::components::Structural {
                    when: &[$(stringify!($stwhen)),+],
                    is: $crate::components::ComponentType::$stis,
                }))?
                $(.over_value($crate::components::ComponentType::$ovis))?
                $(.over_iterations($crate::components::ComponentType::$oiis))?
                $(.child_types(&[$((stringify!($cttag), $crate::components::ComponentType::$ctty)),+]))?
                $(.settle($crate::components::define::component!(@settle $sekind($($searg)+))))?
                $(.extend_value($crate::components::define::component!(@extend_value $evkind $(($($evarg)+))?)))?
                $(.triggers($crate::components::Triggers {
                    when: $crate::components::define::at(PROPS, stringify!($twhen)),
                }))?
                $(.numbered($crate::components::define::component!(@numbered $nukind($($nuarg)+))))?
                $(.counted($crate::components::define::component!(@counted $cokind [PROPS] $([$cowhen])?)))?
                $(.submit($crate::components::define::component!(@submit $sbkind($($sbarg)+))))?
                $(.default_prop(stringify!($default)))?
                $(.list($crate::components::define::sequence_only(
                    &[$(stringify!($seqname)),+],
                    &[$($(stringify!($seqquiet)),+)?],
                    &[$($(stringify!($sequnnamed)),+)?],
                    &[$($(stringify!($seqwritten)),+)?],
                    &[$($((stringify!($seqlseq), stringify!($seqllive))),+)?],
                )))?
                $(.combined_props(&[$((stringify!($cname), &[$(stringify!($cpart)),+])),*]))?
                $(.list($crate::components::ListProp {
                    names: &[$(stringify!($lname)),+],
                    item: stringify!($litem),
                    points: $crate::components::define::component!(@list_points
                        $(table [$([$px, $py]),+])?
                        $(given [$lx, $ly] [$($lalt)?] [$lattr] [$($lmax)?])?
                        $(values [$lv $lvkind] [$($lvmax)?] [$($lventries $($lvless)?)?])?
                        $(entry_points [$ex, $ey] [$emax])?
                        $(capped [$qx, $qy])?
                    ),
                    interactive: $crate::components::define::component!(@flag $($($lpinteractive)?)? $($($lcinteractive)?)? $($($lvinteractive)?)? $($($einteractive)?)? $($($qinteractive)?)?),
                    rendered: $crate::components::define::component!(@flag $($($lprendered)?)? $($($lcrendered)?)? $($($lvrendered)?)? $($($erendered)?)? $($($qrendered)?)?),
                    sequences: &[
                        $($($(stringify!($lpseq),)+)?)?
                        $($($(stringify!($lvseq),)+)?)?
                        $($($(stringify!($lcseq),)+)?)?
                        $($($(stringify!($qseq),)+)?)?
                    ],
                    point_sequences: &[
                        $($($(stringify!($lcpseq),)+)?)?
                    ],
                    groups: &[
                        $($($((stringify!($lcgroup), &[$(stringify!($lcgmember)),+]),)+)?)?
                    ],
                    live: $crate::components::define::component!(@name $($($lvlive)?)? $($qlive)?),
                    // An unnamed sequence is read by references alone, and so
                    // is one beside points the table holds.
                    quiet: &[
                        $($($(stringify!($lcunnamed),)+)?)?
                        $($($(stringify!($lpseq),)+)?)?
                    ],
                    unnamed: &[$($($(stringify!($lcunnamed)),+)?)?],
                    written: &[$($($(stringify!($lvwritten)),+)?)?],
                    own_hides: $crate::components::define::component!(@flag $($($lvownhides)?)?),
                    named: &[$($($(stringify!($lvnamed)),+)?)?],
                    sequence_lives: &[
                        $($($((stringify!($lvslseq), stringify!($lvsllive)),)+)?)?
                        $($($((stringify!($qslseq), stringify!($qsllive)),)+)?)?
                    ],
                }))?
                $(.alternate_names(&[$((stringify!($afrom), stringify!($ato))),*]))?
                $(.presentation(&[$(stringify!($prname)),*]))?
                $(.value_attributes(&[$(stringify!($vaname)),*]))?
                $(.sticky($sticky))?
                $(.constrain_target($crate::components::define::component!(@constrain_target
                    $([$($ctport),+] $ctop)?
                    $(graph $ctgraph)?
                    $(function $ctfunction)?
                    $(by_element $ctby)?
                    $(polygon $ctclosed $($ctcount)?)?
                )))?
                $(.refine_target($crate::components::ByElementTarget($refine)))?
                $(.drag($crate::components::DragDecl {
                    anchors: &[$($((stringify!($anfrom), &[$(stringify!($anto)),+])),*)?],
                    renames: &[$($((stringify!($rnfrom), stringify!($rnto))),*)?],
                    rule: $crate::components::define::component!(@drag_rule $($drule)?),
                }))?
                $(.read_once(&[$($crate::components::ComponentType::$roty),*]))?
                .attributes(ATTRS)
                $(.actions(&[$($crate::components::ActionDecl {
                    name: stringify!($actname),
                    run: $actfn,
                    event: $crate::components::define::component!(@event $($actev)?),
                    only_if: $crate::components::define::component!(@only_if $($($actif)?)?),
                }),*]))?
                .children(CHILDREN)
                $(.params(&[$(stringify!($param)),*]))?
                $(.inner(&[$($crate::components::InnerInput {
                    name: stringify!($iname),
                    ty: $crate::components::ComponentType::$ity,
                }),*]))?
                $(.static_count($scfn))?
                $(.refuses($rfn))?
                $(.clock($clockfn))?
                $(.counted_entries($crate::components::CountedEntries {
                    pieces: $cepieces,
                    count: $cecount,
                }))?
                $(.machinery($crate::components::Machinery::$mach))?
                $(.owner($crate::components::ComponentType::$owner))?
                .planner($crate::components::define::component!(@planner [$($argument)?] $($pkind $(($pfn))?)?));

        /// The table with every flag; a type with no `disabled` (ADR 0122)
        /// leaves the last out.
        const RAW_PROPS: &[$crate::components::define::Prop] = &[
            $(
                $crate::components::define::component!(@prop $kind $pname $(($($karg)*))?)
                    $($(.$opt($(stringify!($oval))?))*)?,
            )*
            $(
                $crate::components::define::component!(@anchor $anch anchorX 0),
                $crate::components::define::component!(@anchor $anch anchorY 1),
            )?
            // `hide`, which every type has (ADR 0133), unless it
            // declares its own.
            $crate::components::define::HIDE,
            // Its style number, which every type has (ADR 0126).
            $crate::components::define::STYLE_NUMBER,
            // The flags that hold it, which every type has (ADR 0087).
            $crate::components::define::HOLD_FLAGS[0],
            $crate::components::define::HOLD_FLAGS[1],
            $crate::components::define::HOLD_FLAGS[2],
        ];
        /// The table's length, its own `hide` or the shared one.
        const N_PROPS: usize = $crate::components::define::trailed_len(RAW_PROPS);
        /// The declared props' records, each computed prop's arguments
        /// resolved to positions. Only compile-time code reads this table.
        const RECORDS: &[$crate::components::PropDef] =
            &$crate::components::define::props($crate::components::define::trailed::<_, N_PROPS>(RAW_PROPS));
        /// The table, each record on its own behind a reference: the types
        /// that declare the same prop then share one record of it, where a
        /// table of records would hold them all again.
        const PROPS_WITH_DISABLED: &[&$crate::components::PropDef] =
            &$crate::components::define::trailed::<_, N_PROPS>(&[
                $({
                    const RECORD: $crate::components::PropDef =
                        RECORDS[$crate::components::define::row(RECORDS, stringify!($pname))];
                    &RECORD
                },)*
                $(
                    $crate::components::define::component!(@with $anch {
                        const RECORD: $crate::components::PropDef =
                            RECORDS[$crate::components::define::row(RECORDS, "anchorX")];
                        &RECORD
                    }),
                    $crate::components::define::component!(@with $anch {
                        const RECORD: $crate::components::PropDef =
                            RECORDS[$crate::components::define::row(RECORDS, "anchorY")];
                        &RECORD
                    }),
                )?
                $crate::components::define::TRAILER[0],
                $crate::components::define::TRAILER[1],
                $crate::components::define::TRAILER[2],
                $crate::components::define::TRAILER[3],
                $crate::components::define::TRAILER[4],
            ]);
        const PROPS: &[&$crate::components::PropDef] =
            if $crate::components::define::definition(&[], &[])
                $($(.$flag())*)?
                .has_disabled()
            {
                PROPS_WITH_DISABLED
            } else {
                PROPS_WITH_DISABLED.split_at(PROPS_WITH_DISABLED.len() - 1).0
            };

        $(
            /// The parameters this type's planner introduces that no
            /// attribute gives: named given leaves, shared by a copy.
            #[allow(non_upper_case_globals, dead_code)]
            pub(crate) mod param {
                $(
                    pub(crate) const $param: $crate::compile::api::Param =
                        $crate::compile::api::Param::declared(stringify!($param));
                )*
            }
        )?

        /// One field per prop of the table, in its order. A type may use
        /// only its positions (`AT`), or only its plan.
        #[allow(non_snake_case, dead_code)]
        #[derive(Debug, Clone)]
        pub(crate) struct Props<T> {
            $(pub(crate) $pname: T,)*
            $(
                #[doc = concat!("The x-coordinate of its ", stringify!($anch), ".")]
                pub(crate) anchorX: T,
                #[doc = concat!("The y-coordinate of its ", stringify!($anch), ".")]
                pub(crate) anchorY: T,
            )?
        }

        #[allow(dead_code)]
        impl<T: $crate::compile::api::Absent> Props<T> {
            /// The props in table order, then the style number and the
            /// flags that hold the element absent, for the compile to plan
            /// (ADR 0126, ADR 0087).
            pub(crate) fn into_vec(self) -> Vec<T> {
                let mut v = vec![
                    $(self.$pname,)*
                    $(
                        $crate::components::define::component!(@with $anch self.anchorX),
                        $crate::components::define::component!(@with $anch self.anchorY),
                    )?
                ];
                while v.len() < PROPS.len() {
                    v.push(T::absent());
                }
                v
            }
        }

        /// The table's declared props, without the style number and the
        /// hold flags every table ends with (ADR 0126, ADR 0087), which no
        /// planner writes.
        #[allow(dead_code)]
        const PROPS_LEN: usize =
            RAW_PROPS.len() - $crate::components::define::TRAILER_LEN;

        /// The props in table order, with no allocation.
        impl<T> IntoIterator for Props<T> {
            type Item = T;
            type IntoIter = std::array::IntoIter<T, PROPS_LEN>;
            fn into_iter(self) -> Self::IntoIter {
                [
                    $(self.$pname,)*
                    $(
                        $crate::components::define::component!(@with $anch self.anchorX),
                        $crate::components::define::component!(@with $anch self.anchorY),
                    )?
                ]
                .into_iter()
            }
        }

        #[allow(dead_code)]
        impl Props<usize> {
            /// Each prop's position in the table.
            pub(crate) const AT: Props<usize> = Props {
                $($pname: $crate::components::define::at(PROPS, stringify!($pname)),)*
                $(
                    anchorX: $crate::components::define::component!(
                        @with $anch $crate::components::define::at(PROPS, "anchorX")
                    ),
                    anchorY: $crate::components::define::component!(
                        @with $anch $crate::components::define::at(PROPS, "anchorY")
                    ),
                )?
            };
        }

        #[allow(dead_code)]
        impl Props<$crate::compile::api::Port> {
            /// Each prop's port: how a planner names a table prop in its
            /// wiring (`ports.cx`).
            pub(crate) const PORTS: Props<$crate::compile::api::Port> = Props {
                $($pname: $crate::compile::api::Port::table(
                    $crate::components::define::at(PROPS, stringify!($pname))
                ),)*
                $(
                    anchorX: $crate::components::define::component!(
                        @with $anch $crate::compile::api::Port::table(
                            $crate::components::define::at(PROPS, "anchorX")
                        )
                    ),
                    anchorY: $crate::components::define::component!(
                        @with $anch $crate::compile::api::Port::table(
                            $crate::components::define::at(PROPS, "anchorY")
                        )
                    ),
                )?
            };
        }

        $crate::components::define::component!(@planned [] $($kind $pname)*);

        $crate::components::define::component!(@record
            [$($($aname : $akind $(($($akarg)*))?),*)?]
            [$($ckind $([$($gname : [$($gty),*]),*])?)?]
        );

        $($($(
            const _: () = assert!(
                $crate::components::define::has(PROPS, stringify!($px))
                    && $crate::components::define::has(PROPS, stringify!($py)),
                concat!(
                    "component!: list point (", stringify!($px), ", ", stringify!($py),
                    ") names a prop the table lacks"
                ),
            );
        )+)?)?
        $($($(
            const _: () = assert!(
                $crate::components::define::has(PROPS, stringify!($cpart)),
                concat!(
                    "component!: combined prop `", stringify!($cname), "` names `",
                    stringify!($cpart), "`, which is not a prop"
                ),
            );
        )+)*)?
    };
    // `Planned`: a field per prop the table does not give itself. A
    // `computed`, `aggregate`, `anchor` or `list_len` prop is passed over;
    // any other is kept, in table order.
    (@planned [$($acc:ident)*] computed $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] aggregate $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] anchor $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] display $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] choice $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] echo $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] echo_choice $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] list_len $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)*] $($rest)*);
    };
    (@planned [$($acc:ident)*] $kind:ident $name:ident $($rest:ident)*) => {
        $crate::components::define::component!(@planned [$($acc)* $name] $($rest)*);
    };
    (@planned [$($name:ident)*]) => {
        /// What a planner of this type plans: one wire per prop the table
        /// does not give itself. A `computed` or `aggregate` prop is
        /// wired as the table says, an `anchor` from the element's
        /// `anchor` and a `list_len` from the list, so none is a field
        /// ([`ElemWiring::set_planned`](crate::compile::api::ElemWiring::set_planned)).
        #[allow(non_snake_case, dead_code)]
        #[derive(Debug, Clone)]
        pub(crate) struct Planned {
            $(pub(crate) $name: $crate::compile::api::Wire,)*
        }

        /// Each planned wire with its port, in table order.
        impl IntoIterator for Planned {
            type Item = ($crate::compile::api::Port, $crate::compile::api::Wire);
            type IntoIter = std::vec::IntoIter<Self::Item>;
            fn into_iter(self) -> Self::IntoIter {
                vec![$((Props::PORTS.$name, self.$name)),*].into_iter()
            }
        }
    };
    // `..anchor`, ending a table: the anchor's two props, and an
    // expression there only with it.
    (@anchor anchor $name:ident $coord:literal) => {
        $crate::components::define::anchor(stringify!($name), $coord)
    };
    (@anchor $other:ident $name:ident $coord:literal) => {
        compile_error!(concat!(
            "component!: a table ends `..anchor`, not `..", stringify!($other), "`"
        ))
    };
    (@with $anch:ident $e:expr) => { $e };
    // What a submit does.
    (@submit Copies($response:ident, $submitted:ident)) => {
        $crate::components::Submit {
            response: $crate::components::define::at(PROPS, stringify!($response)),
            submitted: $crate::components::define::at(PROPS, stringify!($submitted)),
            lists: None,
        }
    };
    // With a list response: the named sequences it reads and writes.
    (@submit Copies($response:ident, $submitted:ident, $rlist:ident, $slist:ident)) => {
        $crate::components::Submit {
            response: $crate::components::define::at(PROPS, stringify!($response)),
            submitted: $crate::components::define::at(PROPS, stringify!($submitted)),
            lists: Some((stringify!($rlist), stringify!($slist))),
        }
    };
    // The counter it takes a number from, and the prop saying whether.
    (@counted $kind:ident [$($props:ident)?]) => {
        $crate::components::Counted {
            counter: $crate::components::Counter::$kind,
            when: None,
        }
    };
    (@counted $kind:ident [$props:ident] [$when:ident]) => {
        $crate::components::Counted {
            counter: $crate::components::Counter::$kind,
            when: Some($crate::components::define::at($props, stringify!($when))),
        }
    };
    // What an action is to a component waiting on it: an act unless
    // marked `[Click]` or `[Focus]`.
    (@event) => { $crate::components::Event::Act };
    (@event $ev:ident) => { $crate::components::Event::$ev };
    // The prop that refuses an action while it is false.
    (@only_if) => { None };
    (@only_if $prop:ident) => {
        Some($crate::components::define::at(PROPS, stringify!($prop)))
    };
    // How a number and title read.
    (@numbered Titled($include:ident, $label:ident, $title:path)) => {
        $crate::components::Numbered {
            include_parent: $crate::components::define::at(PROPS, stringify!($include)),
            label: $crate::components::define::at(PROPS, stringify!($label)),
            title: $title,
            list_item: None,
            as_list: None,
            block: $crate::components::define::always_block,
        }
    };
    (@numbered Titled($include:ident, $label:ident, $title:path, $item:ident, $aslist:ident, $block:path)) => {
        $crate::components::Numbered {
            include_parent: $crate::components::define::at(PROPS, stringify!($include)),
            label: $crate::components::define::at(PROPS, stringify!($label)),
            title: $title,
            list_item: Some($crate::components::define::at(PROPS, stringify!($item))),
            as_list: Some($crate::components::define::at(PROPS, stringify!($aslist))),
            block: $block,
        }
    };
    // What `extend="$x.prop"` makes of the value.
    (@extend_value Scalar($prop:ident)) => {
        $crate::components::ExtendValue::Scalar($crate::components::define::at(PROPS, stringify!($prop)))
    };
    (@extend_value Point($f:path)) => {
        $crate::components::ExtendValue::Point($f)
    };
    (@extend_value Expr($f:path)) => {
        $crate::components::ExtendValue::Expr($f)
    };
    (@extend_value List) => {
        $crate::components::ExtendValue::List
    };
    (@extend_value Attr($attr:ident)) => {
        $crate::components::ExtendValue::Attr(stringify!($attr))
    };
    (@extend_value Children) => {
        $crate::components::ExtendValue::Children
    };
    // What outlining settles of an element of the type.
    (@settle FromMathText($f:path)) => {
        $crate::components::Settle::FromMathText($f)
    };
    (@settle ListByEntry($f:path)) => {
        $crate::components::Settle::ListByEntry($f)
    };
    (@settle MathChoices($f:path)) => {
        $crate::components::Settle::MathChoices($f)
    };
    (@settle CollectsByAttr($attr:ident, $from:ident)) => {
        $crate::components::Settle::CollectsByAttr(stringify!($attr), stringify!($from))
    };
    // What a type is to scoring, each prop it names a position in `PROPS`.
    (@scored Skip) => {
        $crate::components::Scored::Skip
    };
    (@scored Item($credit:ident, $weight:ident, $just:ident, $hand:ident, $responded:ident)) => {
        $crate::components::Scored::Item {
            credit: $crate::components::define::at(PROPS, stringify!($credit)),
            weight: $crate::components::define::at(PROPS, stringify!($weight)),
            just_submitted: $crate::components::define::at(PROPS, stringify!($just)),
            hand_graded: $crate::components::define::at(PROPS, stringify!($hand)),
            responded: $crate::components::define::at(PROPS, stringify!($responded)),
        }
    };
    (@scored Aggregates($weight:ident, $when:ident)) => {
        $crate::components::Scored::Aggregates {
            weight: $crate::components::define::at(PROPS, stringify!($weight)),
            when: $crate::components::define::at(PROPS, stringify!($when)),
        }
    };
    // What a type encloses, each prop it names a position in `PROPS`.
    (@encloses Graph($xmin:ident, $xmax:ident, $ymin:ident, $ymax:ident)) => {
        $crate::components::Encloses::Graph {
            bounds: [
                $crate::components::define::at(PROPS, stringify!($xmin)),
                $crate::components::define::at(PROPS, stringify!($xmax)),
                $crate::components::define::at(PROPS, stringify!($ymin)),
                $crate::components::define::at(PROPS, stringify!($ymax)),
            ],
        }
    };
    (@encloses Notation) => {
        $crate::components::Encloses::Notation
    };
    (@encloses Sticky($threshold:ident, $relative:ident, $angle:ident)) => {
        $crate::components::Encloses::Sticky {
            threshold: $crate::components::define::at(PROPS, stringify!($threshold)),
            relative: $crate::components::define::at(PROPS, stringify!($relative)),
            angle: $crate::components::define::at(PROPS, stringify!($angle)),
        }
    };
    // A structure kind, each prop it names a position in `PROPS`.
    (@structure Transparent) => {
        $crate::components::StructureKind::Transparent { choice: None }
    };
    (@structure Transparent { choice: $p:ident }) => {
        $crate::components::StructureKind::Transparent {
            choice: Some($crate::components::define::at(PROPS, stringify!($p))),
        }
    };
    (@structure Gate { active: $p:ident }) => {
        $crate::components::StructureKind::Gate {
            active: $crate::components::define::at(PROPS, stringify!($p)),
        }
    };
    (@structure Repeat { count: $p:ident }) => {
        $crate::components::StructureKind::Repeat {
            count: $crate::components::define::at(PROPS, stringify!($p)),
        }
    };
    // What the attributes and children a type declares make: `ATTRS`,
    // `CHILDREN`, the `attr` module and the typed record `Attrs`.
    (@record
        [$($aname:ident : $akind:ident $(($($akarg:tt)*))?),*]
        [$($ckind:ident $([$($gname:ident : [$($gty:ident),*]),*])?)?]
    ) => {
        /// The attributes this type's planner reads, each with its kind.
        const ATTRS: &[$crate::components::AttrDecl] = &[$(
            $crate::components::AttrDecl {
                name: $crate::components::define::raw_name(stringify!($aname)),
                kind: $crate::components::define::component!(@kind $akind $(($($akarg)*))?),
            }
        ),*];

        /// How this type reads its children.
        const CHILDREN: $crate::components::ChildrenDecl =
            $crate::components::define::component!(@children $($ckind $([$($gname : [$($gty),*]),*])?)?);

        /// The attributes this type's planner reads itself
        /// (`attributes { .. }`), as the planner names them.
        #[allow(non_upper_case_globals, dead_code)]
        pub(crate) mod attr {
            $(
                pub(crate) const $aname: $crate::compile::api::Attr =
                    $crate::compile::api::Attr::declared(
                        $crate::components::define::raw_name(stringify!($aname)),
                        $crate::components::define::attr_index(
                            super::ATTRS,
                            $crate::components::define::raw_name(stringify!($aname)),
                        ),
                    );
            )*
        }

        /// The type's attributes and children as the compile parsed them into
        /// the element's record: one typed field per declared attribute,
        /// `children` as its kind reads them, and one field per group of
        /// element children, each the element's own value or, under `extend`,
        /// its referent's.
        #[allow(non_snake_case, dead_code)]
        #[derive(Debug)]
        pub(crate) struct Attrs {
            $(pub(crate) $aname: $crate::components::define::component!(@field $akind $(($($akarg)*))?),)*
            $(
                pub(crate) children: $crate::components::define::component!(@ctype $ckind),
                $($(pub(crate) $gname: Vec<$crate::compile::api::Member>,)*)?
            )?
        }

        #[allow(dead_code)]
        impl Attrs {
            /// The record's values, typed.
            #[allow(unused_variables)]
            pub(crate) fn of(record: &$crate::compile::api::Record) -> Attrs {
                Attrs {
                    $($aname: $crate::components::define::component!(@get $akind $(($($akarg)*))?, record, attr::$aname),)*
                    $(
                        children: $crate::components::define::component!(@cget $ckind, record),
                        $($($gname: record.group($crate::components::define::group_index(
                            CHILDREN.groups,
                            stringify!($gname),
                        )),)*)?
                    )?
                }
            }
        }
    };
    (@drag_rule) => { None };
    (@drag_rule $rule:path) => { Some($rule as $crate::components::DragRule) };
    (@constrain_target [$($port:ident),+] $op:ident) => {{
        $(
            const _: () = assert!(
                $crate::components::define::has(PROPS, stringify!($port)),
                concat!("component!: constrain_target names `", stringify!($port), "`, which is not a prop"),
            );
        )+
        $crate::components::ConstrainTarget::Project {
            props: &[$(stringify!($port)),+],
            shape: $crate::program::Target::$op,
        }
    }};
    (@constrain_target graph $expr:ident) => {{
        const _: () = assert!(
            $crate::components::define::has(PROPS, stringify!($expr)),
            concat!("component!: constrain_target names `", stringify!($expr), "`, which is not a prop"),
        );
        $crate::components::ConstrainTarget::Graph { expr: stringify!($expr), function: false, flipped: $crate::components::Flipped::No }
    }};
    (@constrain_target function $expr:ident) => {{
        const _: () = assert!(
            $crate::components::define::has(PROPS, stringify!($expr)),
            concat!("component!: constrain_target names `", stringify!($expr), "`, which is not a prop"),
        );
        const _: () = {
            let names = $crate::components::FUNCTION_PROPS;
            let mut k = 0;
            while k < names.len() {
                assert!(
                    $crate::components::define::has(PROPS, names[k]),
                    "component!: a function target needs every prop FUNCTION_PROPS names",
                );
                k += 1;
            }
        };
        $crate::components::ConstrainTarget::Graph { expr: stringify!($expr), function: true, flipped: $crate::components::Flipped::No }
    }};
    (@constrain_target by_element $f:ident) => {{
        $crate::components::ConstrainTarget::ByElement($crate::components::ByElementTarget($f))
    }};
    (@constrain_target polygon $closed:literal $($count:literal)?) => {{
        $crate::components::ConstrainTarget::Polygon {
            closed: $closed,
            vertices: $crate::components::define::component!(@opt_count $($count)?),
        }
    }};
    (@opt_count) => { None };
    (@opt_count $count:literal) => { Some($count) };
    (@children) => { $crate::components::ChildrenDecl::RENDERED };
    (@children $ckind:ident $([$($gname:ident : [$($gty:ident),*]),*])?) => {
        $crate::components::ChildrenDecl {
            kind: $crate::components::ChildrenKind::$ckind,
            groups: &[$($($crate::components::ChildGroup {
                name: stringify!($gname),
                types: &[$($crate::components::ComponentType::$gty),*],
            }),*)?],
        }
    };
    (@ctype Math) => { Option<Box<[$crate::dast::NodeId]>> };
    (@ctype Value) => { $crate::compile::api::ValueChildren };
    (@ctype List) => { Vec<$crate::compile::api::ListPiece> };
    (@ctype None) => { () };
    (@ctype Rendered) => { () };
    (@ctype $other:ident) => {
        compile_error!(concat!(
            "component!: children kind `", stringify!($other),
            "` is not one of None, Math, Value, List, Rendered"
        ))
    };
    (@cget Math, $r:ident) => { $r.child_math() };
    (@cget Value, $r:ident) => { $r.child_value() };
    (@cget List, $r:ident) => { $r.child_list() };
    (@cget $other:ident, $r:ident) => { () };
    // A type that names machinery, or is owned, plans nothing itself.
    (@planner []) => { $crate::compile::api::Planner::Props };
    (@kind Scalar) => { $crate::components::AttrKind::Scalar };
    (@kind Value) => { $crate::components::AttrKind::Value };
    (@kind Point) => { $crate::components::AttrKind::Point };
    (@kind Points) => { $crate::components::AttrKind::Points { max: None, planar: false, spatial: false, live: false, first: None } };
    (@kind PlanarPoints) => { $crate::components::AttrKind::Points { max: None, planar: true, spatial: false, live: false, first: None } };
    (@kind SpatialPoints) => { $crate::components::AttrKind::Points { max: None, planar: false, spatial: true, live: false, first: None } };
    (@kind FirstPoints($n:expr)) => { $crate::components::AttrKind::Points { max: None, planar: false, spatial: true, live: false, first: Some($n) } };
    (@kind LivePoints) => { $crate::components::AttrKind::Points { max: None, planar: true, spatial: false, live: true, first: None } };
    (@kind Scalars) => { $crate::components::AttrKind::Scalars };
    (@kind Entries) => { $crate::components::AttrKind::Entries };
    (@kind Points($max:expr)) => { $crate::components::AttrKind::Points { max: Some($max), planar: false, spatial: false, live: false, first: None } };
    (@kind PlanarPoints($max:expr)) => { $crate::components::AttrKind::Points { max: Some($max), planar: true, spatial: false, live: false, first: Some($max) } };
    (@kind Flag($d:expr)) => { $crate::components::AttrKind::Flag { default: $d } };
    (@kind OptFlag) => { $crate::components::AttrKind::Flag { default: false } };
    (@kind Bool($d:expr)) => { $crate::components::AttrKind::Bool { default: $d } };
    (@kind Number($d:expr)) => { $crate::components::AttrKind::Number { default: $d } };
    (@kind Literal($d:expr)) => { $crate::components::AttrKind::Literal { default: $d } };
    (@kind Limit) => { $crate::components::AttrKind::Limit };
    (@kind On) => { $crate::components::AttrKind::On };
    (@kind OnOrRef) => { $crate::components::AttrKind::OnOrRef };
    (@kind Written) => { $crate::components::AttrKind::Written };
    (@kind LiteralFlag) => { $crate::components::AttrKind::LiteralFlag };
    (@kind Content) => { $crate::components::AttrKind::Content };
    (@kind Text) => { $crate::components::AttrKind::Text };
    (@kind TextOrRef) => { $crate::components::AttrKind::TextOrRef };
    (@kind Choice($c:expr)) => { $crate::components::AttrKind::Choice($c) };
    (@kind ChoiceOrRef($c:expr)) => { $crate::components::AttrKind::ChoiceOrRef($c) };
    (@kind FlagOrWords($c:expr)) => { $crate::components::AttrKind::FlagOrWords($c) };
    (@kind LengthOrRef) => { $crate::components::AttrKind::LengthOrRef };
    (@kind Math) => { $crate::components::AttrKind::Math };
    (@kind Ref) => { $crate::components::AttrKind::Ref };
    (@kind Component) => { $crate::components::AttrKind::Component };
    (@kind Link) => { $crate::components::AttrKind::Link };
    (@kind After($ev:ident)) => { $crate::components::AttrKind::After($crate::components::Event::$ev) };
    (@kind $other:ident $(($($karg:tt)*))?) => {
        compile_error!(concat!(
            "component!: attribute kind `", stringify!($other),
            "` is not one of Scalar, Value, Point, Points, Points(max), Flag(default), OptFlag, Bool(default), Number(default), Literal(default), Limit, On, OnOrRef, Written, LiteralFlag, Content, Text, TextOrRef, Choice(values), ChoiceOrRef(values), LengthOrRef, Math, Ref, Component, Link, After(event)"
        ))
    };
    (@field Scalar) => { Option<$crate::compile::api::Source> };
    (@field Value) => { Option<$crate::compile::api::Source> };
    (@field Point) => { Option<$crate::compile::api::PointAttr> };
    (@field Points $(($max:expr))?) => { Vec<$crate::compile::api::GivenPoint> };
    (@field PlanarPoints $(($max:expr))?) => { Vec<$crate::compile::api::GivenPoint> };
    (@field FirstPoints($n:expr)) => { Vec<$crate::compile::api::GivenPoint> };
    (@field SpatialPoints) => { Vec<$crate::compile::api::GivenPoint> };
    (@field LivePoints) => { Vec<$crate::compile::api::GivenPoint> };
    (@field Scalars) => { Vec<$crate::compile::api::Source> };
    (@field Entries) => { Vec<$crate::compile::api::ListPiece> };
    (@field Flag($d:expr)) => { $crate::compile::api::Source };
    (@field OptFlag) => { Option<$crate::compile::api::Source> };
    (@field Bool($d:expr)) => { bool };
    (@field Number($d:expr)) => { f64 };
    (@field Literal($d:expr)) => { $crate::error::Result<f64> };
    (@field Limit) => { $crate::error::Result<$crate::components::Limit> };
    (@field On) => { bool };
    (@field OnOrRef) => { bool };
    (@field Written) => { bool };
    (@field LiteralFlag) => { Option<Option<bool>> };
    (@field Content) => { Option<$crate::compile::api::ValueChildren> };
    (@field Text) => { Option<String> };
    (@field TextOrRef) => { Option<$crate::components::OrRef<String>> };
    (@field Choice($c:expr)) => { Option<&'static str> };
    (@field ChoiceOrRef($c:expr)) => { Option<$crate::components::OrRef<&'static str>> };
    (@field FlagOrWords($c:expr)) => { Option<$crate::components::WordFlag> };
    (@field LengthOrRef) => { Option<$crate::components::OrRef<$crate::components::Length>> };
    (@field Math) => { Option<Box<[$crate::dast::NodeId]>> };
    (@field Ref) => { Option<$crate::compile::ir::RefId> };
    (@field Component) => { Option<$crate::compile::ir::RefId> };
    (@field Link) => { Option<$crate::compile::api::LinkAttr> };
    (@field After($ev:ident)) => { bool };
    (@get Scalar, $r:ident, $a:expr) => { $r.scalar($a) };
    (@get Value, $r:ident, $a:expr) => { $r.scalar($a) };
    (@get Point, $r:ident, $a:expr) => { $r.point($a) };
    (@get Points $(($max:expr))?, $r:ident, $a:expr) => { $r.points($a) };
    (@get PlanarPoints $(($max:expr))?, $r:ident, $a:expr) => { $r.points($a) };
    (@get FirstPoints($n:expr), $r:ident, $a:expr) => { $r.points($a) };
    (@get SpatialPoints, $r:ident, $a:expr) => { $r.points($a) };
    (@get LivePoints, $r:ident, $a:expr) => { $r.points($a) };
    (@get Scalars, $r:ident, $a:expr) => { $r.scalars($a) };
    (@get Entries, $r:ident, $a:expr) => { $r.entries($a) };
    (@get Flag($d:expr), $r:ident, $a:expr) => { $r.flag($a, $d) };
    (@get OptFlag, $r:ident, $a:expr) => { $r.scalar($a) };
    (@get Bool($d:expr), $r:ident, $a:expr) => { $r.bool($a, $d) };
    (@get Number($d:expr), $r:ident, $a:expr) => { $r.number($a, $d) };
    (@get Literal($d:expr), $r:ident, $a:expr) => { $r.literal($a, $d) };
    (@get Limit, $r:ident, $a:expr) => { $r.limit($a) };
    (@get On, $r:ident, $a:expr) => { $r.bool($a, false) };
    (@get OnOrRef, $r:ident, $a:expr) => { $r.bool($a, false) };
    (@get Written, $r:ident, $a:expr) => { $r.bool($a, false) };
    (@get LiteralFlag, $r:ident, $a:expr) => { $r.literal_flag($a) };
    (@get Content, $r:ident, $a:expr) => { $r.content($a) };
    (@get Text, $r:ident, $a:expr) => { $r.text($a) };
    (@get TextOrRef, $r:ident, $a:expr) => { $r.text_or_ref($a) };
    (@get Choice($c:expr), $r:ident, $a:expr) => { $r.choice($a) };
    (@get ChoiceOrRef($c:expr), $r:ident, $a:expr) => { $r.choice_or_ref($a) };
    (@get FlagOrWords($c:expr), $r:ident, $a:expr) => { $r.word_flag($a) };
    (@get LengthOrRef, $r:ident, $a:expr) => { $r.length_or_ref($a) };
    (@get Math, $r:ident, $a:expr) => { $r.math($a) };
    (@get Ref, $r:ident, $a:expr) => { $r.reference($a) };
    (@get Component, $r:ident, $a:expr) => { $r.reference($a) };
    (@get Link, $r:ident, $a:expr) => { $r.link($a) };
    (@get After($ev:ident), $r:ident, $a:expr) => { $r.bool($a, false) };
    (@planner [] $kind:ident) => { $crate::compile::api::Planner::$kind };
    (@planner [] $kind:ident ($f:path)) => { $crate::compile::api::Planner::$kind($f) };
    // A `tags { .. }` table's planner, handed its type's row's argument.
    (@planner [$arg:expr] Plan($f:path)) => {{
        // It takes the first row's argument, so a planner that takes
        // another type, or none, fails to compile.
        #[allow(dead_code)]
        fn takes_the_argument(
            ctx: &mut $crate::compile::api::PlanCtx<'_, '_>,
        ) -> $crate::error::Result<$crate::compile::api::ElemWiring> {
            $f(ctx, &$arg)
        }
        // Not `plan`, which would shadow the planner `$f` names.
        fn with_its_argument(
            ctx: &mut $crate::compile::api::PlanCtx<'_, '_>,
        ) -> $crate::error::Result<$crate::compile::api::ElemWiring> {
            let component_type = ctx.component_type();
            $f(ctx, component_type.planner_argument())
        }
        $crate::compile::api::Planner::Plan(with_its_argument)
    }};
    (@list_points table [$([$x:ident, $y:ident]),+]) => {
        $crate::components::ListPoints::Table(&[$([stringify!($x), stringify!($y)]),+])
    };
    (@list_points given [$x:ident, $y:ident] [$($alt:ident)?] [$attr:ident] [$($max:expr)?]) => {
        $crate::components::ListPoints::Given {
            coords: &[stringify!($x), stringify!($y)],
            alternate_name: $crate::components::define::component!(@alternate_name $($alt)?),
            attribute: Some(attr::$attr),
            max: $crate::components::define::component!(@max $($max)?),
            max_by: None,
            from_children: None,
            entry: $crate::components::EntryKind::Point,
        }
    };
    (@list_points entry_points [$x:ident, $y:ident] [$max:ident]) => {
        $crate::components::ListPoints::Given {
            coords: &[stringify!($x), stringify!($y)],
            alternate_name: None,
            attribute: None,
            max: None,
            max_by: Some(attr::$max),
            from_children: Some(0),
            entry: $crate::components::EntryKind::Point,
        }
    };
    (@list_points capped [$x:ident, $y:ident]) => {
        $crate::components::ListPoints::Given {
            coords: &[stringify!($x), stringify!($y)],
            alternate_name: None,
            attribute: None,
            max: None,
            max_by: None,
            from_children: None,
            entry: $crate::components::EntryKind::Point,
        }
    };
    (@list_points values [$v:ident $kind:ident] [$($vmax:ident)?] [$($entries:tt)*]) => {
        $crate::components::ListPoints::Given {
            coords: &[stringify!($v)],
            alternate_name: None,
            attribute: None,
            max: None,
            max_by: $crate::components::define::component!(@max_by $($vmax)?),
            from_children: $crate::components::define::component!(@entries $($entries)*),
            entry: $crate::components::EntryKind::$kind,
        }
    };
    (@list_points) => {
        compile_error!(
            "component!: a list needs `points: [[x1, y1], ..]` (points that are the table's props) or `coords: [x, y], attribute: a` (as many points as an element gives in its attribute `a`, which `attributes { .. }` declares; optionally `max: n`), either optionally ending `interactive: true` and then `rendered: true`"
        )
    };
    (@name) => { None };
    (@name $name:ident) => { Some(stringify!($name)) };
    (@flag) => { false };
    (@flag $flag:literal) => { $flag };
    (@entries) => { None };
    (@entries children) => { Some(0) };
    (@entries children $less:literal) => { Some($less) };
    (@max_by) => { None };
    (@max_by $attr:ident) => { Some(attr::$attr) };
    (@max) => { None };
    (@max $max:expr) => { Some($max) };
    (@alternate_name) => { None };
    (@alternate_name $name:ident) => { Some(stringify!($name)) };
    (@prop by_planner $name:ident) => { $crate::components::define::by_planner(stringify!($name)) };
    (@prop list_len $name:ident) => { $crate::components::define::list_len(stringify!($name)) };
    (@prop display $name:ident) => { $crate::components::define::display(stringify!($name)) };
    (@prop children $name:ident) => { $crate::components::define::children(stringify!($name)) };
    (@prop attr $name:ident ($default:expr)) => {
        $crate::components::define::attr(stringify!($name), $default)
    };
    (@prop choice $name:ident ($choices:expr)) => {
        $crate::components::define::choice(stringify!($name), $choices)
    };
    (@prop echo $name:ident ($default:expr)) => {
        $crate::components::define::echo(stringify!($name), $default)
    };
    (@prop echo_choice $name:ident ($choices:expr)) => {
        $crate::components::define::echo_choice(stringify!($name), $choices)
    };
    (@prop anchor $name:ident ($coord:expr)) => {
        $crate::components::define::anchor(stringify!($name), $coord)
    };
    (@prop aggregate $name:ident ($op:ident { $($f:tt)* }, $over:ident)) => {
        $crate::components::define::aggregate(
            stringify!($name),
            $crate::components::AggOp::$op { $($f)* },
            $crate::components::Collection::$over,
        )
    };
    (@prop aggregate $name:ident ($op:ident ( $($f:tt)* ), $over:ident)) => {
        $crate::components::define::aggregate(
            stringify!($name),
            $crate::components::AggOp::$op ( $($f)* ),
            $crate::components::Collection::$over,
        )
    };
    (@prop aggregate $name:ident ($op:ident, $over:ident)) => {
        $crate::components::define::aggregate(
            stringify!($name),
            $crate::components::AggOp::$op,
            $crate::components::Collection::$over,
        )
    };
    (@prop computed $name:ident ($op:expr, [$($arg:tt),+ $(,)?])) => {{
        $($crate::components::define::component!(@has_arg $name $arg);)+
        $crate::components::define::computed(
            stringify!($name),
            $op,
            &[$($crate::components::define::component!(@arg $arg)),+],
        )
    }};
    (@has_arg $name:ident $arg:ident) => {
        const _: () = assert!(
            $crate::components::define::has(PROPS, stringify!($arg)),
            concat!(
                "component!: computed prop `", stringify!($name), "` reads `",
                stringify!($arg), "`, which is not a prop"
            ),
        );
    };
    (@has_arg $name:ident ($k:expr)) => {};
    (@arg $arg:ident) => { $crate::components::define::DeclaredArg::Prop(stringify!($arg)) };
    (@arg ($k:expr)) => { $crate::components::define::DeclaredArg::Const($k) };
    (@prop $other:ident $name:ident $($rest:tt)*) => {
        compile_error!(concat!(
            "component!: prop `", stringify!($name), "` has source `", stringify!($other),
            "`; a source is by_planner, children, attr(default), choice(choices), echo(default), computed(op, [args]), aggregate(op, collection), anchor(coord) or list_len"
        ))
    };
}
pub(crate) use component;

/// A titled type that is a block whatever its `label` (an `<aside>`).
pub(crate) fn always_block(_label: usize) -> bool {
    true
}
