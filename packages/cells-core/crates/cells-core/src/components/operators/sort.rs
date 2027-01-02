//! `<sort>` and `<shuffle>`: a permutation of their operands (ADR 0041,
//! decision 7), their children read as a list. An order port, a hidden
//! port per position holding the operand that comes there (1-based), is
//! computed by comparing the operands (`SymKind::Order`, as the current
//! core's `compareExtractedValues` does) or drawn at load from the seed (a
//! `Shuffle` of the positions, a constant, ADR 0037); each entry is a
//! `Choose` over the operands by its position's order, so a write through
//! a shuffled entry lands on the operand it shows.
//!
//! A `<sort>`'s or `<shuffle>`'s operands have one type, decided at load
//! (LISTS-2.5): numbers and maths (one type, LISTS-2.5), texts, booleans, or points
//! and vectors. A mix is `doenet-e0076` (`one_type`). Bare text is split at
//! spaces and read as `type` says (`number`, `math`, `text`, `boolean`),
//! else as the type of the components beside it, else as numbers when
//! every piece is a real number to the engine, else as maths (TYPES-2.6).
//!
//! The operands hold one kind of value, which the compile decides from the
//! records (ADR 0053): points, when one is a point or a vector (every
//! operand then one, its displacement for a vector); else booleans, when
//! every one is; else texts, when one is text or a boolean (each other
//! operand then its text, made in the tick, compared as text: only under a
//! written `type`); else
//! expressions, when one can be math (each operand then a math cell,
//! compared by value when every one evaluates to a number, else by its
//! text); else numbers.
//!
//! A sort or shuffle of points or booleans decides its entries' kind
//! itself (ADR 0053, `ListShape`): an entry of a point is two cells, so
//! its rows are points, drawn and, a shuffle's, dragged. Points compare by
//! one coordinate (`sortByComponent`, the tail's for a vector with
//! `sortVectorsBy="tail"`); any operand by a prop it has
//! (`sortByProp`, its spelling in any case), the missing value last.

use super::operands;
use crate::compile::api::LiveCount;
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{ComponentType, EntryKind};
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{OpSpec, Post, SymKind, VecOp};

component! {
    /// Its operands as a list, each tag with the order it puts them in.
    tags {
        /// `<sort>5 3 1 $a</sort>`: its operands in increasing order
        /// (`values`, `value1`, ...), numbers by value, texts alphabetically,
        /// expressions by value when each is a number, else by their text,
        /// points by a coordinate (`sortByComponent`, `sortVectorsBy`), or
        /// anything by a prop (`sortByProp`). A write to a sorted entry is
        /// dropped (it would move the entry); `asList="false"` shows the
        /// entries with no separator.
        "sort" => Order::Increasing,
        /// `<shuffle>`: its operands in an order drawn at load from the document
        /// seed (a seeded permutation, ADR 0041 decision 7), which no student
        /// can change; the values themselves follow their operands, and a write
        /// to an entry lands on the operand it shows.
        "shuffle" => Order::Drawn,
    }
    // `numValues`, an older count name, names nothing (LISTS-2.3).
    flags: [copyable, no_num_values, takes_no_whole_write, joins_references],
    default_prop: values,
    props {
        // How many entries it lists: the live length, all of them but for
        // a collection among its operands whose count only the run knows
        // (ADR 0129, amended).
        numComponents: by_planner { rendered },
        asList: by_planner { rendered },
        // Of components (LISTS-2.5): how many, and 1 where its children
        // are its operands themselves, drawn in `componentOrder`.
        numItems: by_planner { rendered },
        inOrderOfComponents: by_planner { rendered },
        // Where each row it makes was dragged to (#4378): a list of
        // `(x, y)`, row `k`'s anchor its `k`-th, saved, so a reload keeps
        // it; no prop an author names.
        rowAnchors: by_planner { private, written_by_action, expr_of: rowAnchors },
        // 1 while a reader's drag holds its order where it was as the drag
        // opened (#4314, ADR 0120 A20); `pinnedOrder` is that order. The
        // document sets both (`Document::pin_sorts`); no prop an author
        // names.
        dragPin: by_planner { private, written_by_action },
    }
    list {
        names: [values],
        item: math,
        values: value of Any, entries: children,
        rendered: true,
        live: numComponents,
        // The order shown, and the order a reader's drag holds it at
        // (`dragPin`).
        sequences: [componentOrder, pinnedOrder],
        written: [pinnedOrder],
        own_hides: true,
    }
    // Whether a renderer shows the entries separated by commas, and
    // whether it hides them.
    presentation { asList, hide }
    attributes {
        r#type: Text,
        asList: LiteralFlag,
        sortByComponent: Value,
        sortVectorsBy: Text,
        sortByProp: Text,
    }
    params { ROW_ANCHORS, DRAG_PIN, PINNED_ORDER }
    children: List,
    planner: Plan(plan),
}

/// Where the sort keeps where its made rows were dragged (#4378): saved
/// state where a graph draws them, else the blank, which costs none.
fn row_anchors(ctx: &PlanCtx<'_, '_>) -> Wire {
    if ctx.draws_in_graph() {
        Wire::given_math(GivenId::Param(param::ROW_ANCHORS), None)
    } else {
        Wire::absent()
    }
}

/// The order a type of this table puts its operands in.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Order {
    /// Increasing: a `<sort>`'s.
    Increasing,
    /// Drawn at load: a `<shuffle>`'s.
    Drawn,
}

/// What the operands are read as, decided once per element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Number,
    Math,
    Text,
    Boolean,
    Point,
}

impl crate::components::ComponentType {
    /// Whether this type reads its bare text as maths (numbers where each
    /// piece is one) unless a `type` is written: a `<sort>`'s and a
    /// `<shuffle>`'s (TYPES-2.6), so a property after an entry of one of
    /// bare literals reads a math's (#4378).
    pub(crate) fn reads_literals_as_math(self) -> bool {
        use crate::components::ComponentType as T;
        matches!(self, T::Sort | T::Shuffle)
    }

    /// Whether this type is no list itself, and has the entries a list made
    /// from it holds (LISTS-1.8): a sequence's, a sort's or a shuffle's.
    pub(crate) fn is_listed(self) -> bool {
        self.is_sequence() || self.reads_literals_as_math()
    }

    /// Whether this type puts its operands in an order drawn, comparing
    /// none: a `<shuffle>`'s, which moves a group of several whole where a
    /// sort can't compare one (LISTS-2.5, #3163).
    pub(crate) fn orders_by_draw(self) -> bool {
        self == crate::components::ComponentType::Shuffle
    }

    /// Whether this type lists values of its operands, of their kind: a
    /// sort or a shuffle its entries, a tally its `categories`.
    pub(crate) fn lists_its_operands(self) -> bool {
        self.reads_literals_as_math() || self.declares_what_it_lists()
    }

    /// Whether what it lists may be declared in place of its operands
    /// (`<tally categories>`), a text as written.
    pub(crate) fn declares_what_it_lists(self) -> bool {
        self == crate::components::ComponentType::Tally
    }

    /// Whether `prop` of this type, or none, names those values: a sort's
    /// entries by no prop or the one a bare reference reads.
    pub(crate) fn names_its_operands(self, prop: Option<RefProp>) -> bool {
        if self.declares_what_it_lists() {
            prop.is_some() && prop == RefProp::named(self, "categories")
        } else {
            self.lists_its_operands() && prop.is_none_or(|rp| rp.sel_on(self) == self.default_sel())
        }
    }
}

/// How bare text among the children is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pieces {
    Number,
    Math,
    Text,
    Boolean,
}

/// What an operand is, as far as the records tell, and the reference it
/// is read through when that is not its own (a vector's displacement).
pub(crate) struct Operand {
    pub(crate) entry: ListEntry,
    pub(crate) kind: ValueKind,
    /// Whether it is an item in error, a blank of no type (LISTS-2.8).
    pub(crate) blank: bool,
}

/// The order port and an entry per position over the operands: see the
/// module documentation.
fn plan(ctx: &mut PlanCtx<'_, '_>, &order: &Order) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let as_list = !matches!(attrs.asList, Some(Some(false)));
    let how = How {
        r#type: attrs.r#type,
        sortByComponent: attrs.sortByComponent.unwrap_or(Source::given(1.0)),
        sortVectorsBy: attrs.sortVectorsBy,
        sortByProp: attrs.sortByProp,
        children: ctx.split_joined(attrs.children),
    };
    empty_prop_name(ctx);
    let drawn = order == Order::Drawn;
    let holds = holds_through_drags(drawn, &how.children);
    // Its operands components, objects or content, with no value (LISTS-2.5):
    // they themselves, drawn in its order.
    let by_prop = how
        .sortByProp
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    if let Some((refs, item)) = component_operands(ctx, &how.children, drawn, by_prop)? {
        let n = refs.len();
        let mut wiring = wire_components(ctx, &how, drawn, &refs, item)?;
        wiring.set_planned(Planned {
            numComponents: Wire::constant(n as f64),
            asList: Wire::constant(if as_list { 1.0 } else { 0.0 }),
            numItems: Wire::constant(n as f64),
            inOrderOfComponents: Wire::constant(1.0),
            rowAnchors: row_anchors(ctx),
            dragPin: drag_pin(!drawn),
        });
        return Ok(wiring);
    }
    let (mut wiring, live) = wire_order(ctx, how, if drawn { Out::Shuffled } else { Out::Sorted })?;
    wiring.set_planned(Planned {
        numComponents: live,
        asList: Wire::constant(if as_list { 1.0 } else { 0.0 }),
        numItems: Source::own(Props::PORTS.numComponents).into(),
        inOrderOfComponents: Wire::constant(0.0),
        rowAnchors: row_anchors(ctx),
        dragPin: drag_pin(holds),
    });
    Ok(wiring)
}

/// A `sortByProp` written empty is read as not written, with a warning at it
/// (DIAGNOSTICS-2.8, #5768).
pub(crate) fn empty_prop_name(ctx: &mut PlanCtx<'_, '_>) {
    if ctx
        .written_attr_text("sortByProp")
        .is_some_and(|t| t.trim().is_empty())
    {
        let tag = ctx.component_type().tag();
        ctx.warn_at_attribute(
            "sortByProp",
            crate::diagnostics::IGNORED,
            &format!(
                "`sortByProp` is written empty, so the <{tag}> is made as if it weren't written."
            ),
            &crate::diagnostics::ignored("sortByProp", "empty"),
        );
    }
}

/// The operands of a `<sort>` or `<shuffle>` whose children are all
/// components, objects or content, each an element written in it (LISTS-2.5): a
/// reference to each; none where any child is text or a value. A
/// `<shuffle>`'s (`drawn`) may be groups of several, each kept whole. With
/// them, the one type objects compared by a prop are, whose props alone
/// each has (LISTS-2.8, #4719).
fn component_operands(
    ctx: &mut PlanCtx<'_, '_>,
    children: &[ListPiece],
    drawn: bool,
    by_prop: bool,
) -> Result<Option<(Vec<RefId>, Option<ComponentType>)>> {
    use crate::components::types::TypeKind;
    let mut written = Vec::with_capacity(children.len());
    let mut text = false;
    // The types lists given by reference say (`type="polygon"`), which
    // their items are (LISTS-2.8, #4719).
    let mut said: Vec<Option<String>> = Vec::new();
    // A repeat's iterations in a shuffle, each one operand, kept whole
    // (#3163).
    let mut iterations: Vec<RefId> = Vec::new();
    for piece in children {
        match piece {
            ListPiece::Element(p) if drawn && let Some(its) = ctx.iteration_refs(*p) => {
                iterations.extend(its.iter().copied());
                written.extend(its);
            }
            // A collect written in it: the components it gathers, each an
            // operand (LISTS-2.5, #5528). So is the one a group or a
            // conditional holds, which a shuffle draws whole (#5316).
            ListPiece::Element(p) if let Some(items) = ctx.gathered_item_refs(*p) => {
                written.extend(items)
            }
            // A list of components written in it: its items, as one
            // given by reference (LISTS-2.5, #5316).
            ListPiece::Element(p) if let Some(items) = ctx.item_refs(*p) => written.extend(items),
            ListPiece::Element(p) => written.push(*p),
            // A list of components given by reference: its items (LISTS-2.5).
            ListPiece::Reference(p) => match ctx.item_refs(*p) {
                Some(items) => {
                    said.push(match ctx.ref_attr_written(*p, "type") {
                        Some(None) => None,
                        Some(Some(ty)) => Some(ty.trim().to_string()),
                        // Written otherwise: of no type this core knows.
                        None => Some(String::new()),
                    });
                    written.extend(items)
                }
                None => written.push(*p),
            },
            _ => text = true,
        }
    }
    // Compared by a prop, objects read elsewhere as their entries (a
    // rectangle's vertices) are the components compared (LISTS-2.5,
    // #4717), all of the type a list of them says or, with none, of the
    // nearest type they share (#4719).
    let item = by_prop
        .then(|| {
            let mut types: Vec<ComponentType> = written
                .iter()
                .map(|&p| (ctx.reference_type(p).ok().flatten()).or_else(|| ctx.ref_elem_type(p)))
                .collect::<Option<_>>()?;
            for ty in said.iter().flatten() {
                types.push(ComponentType::from_tag(ty)?);
            }
            crate::components::types::join(&types)
        })
        .flatten();
    // Objects that share none are two types (LISTS-2.5).
    if by_prop && item.is_none() {
        let types: Vec<ComponentType> = written
            .iter()
            .filter_map(|&p| ctx.reference_type(p).ok().flatten())
            .collect();
        let object = |ty: &ComponentType| {
            ty.response().is_none() && ty.typing().is_some_and(|t| t.kind == TypeKind::Object)
        };
        if !text && types.len() == written.len() && types.iter().all(object) {
            let mut kinds: Vec<String> = Vec::new();
            for t in &types {
                let k = format!("<{}>", t.tag());
                if !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
            if kinds.len() > 1 {
                return Err(Error::ListKindsMix {
                    tag: ctx.component_type().tag().into(),
                    kinds: kinds.join(", "),
                    args: Box::default(),
                });
            }
        }
    }
    let by_prop = item.is_some();
    // Vectors alone, each drawn with its tail where it is (#5818), ordered
    // by a coordinate as points are.
    let vectors = !by_prop && !text && !written.is_empty() && {
        let mut all = true;
        for &p in &written {
            all = all && operand_type(ctx, p)? == Some(ComponentType::Vector);
        }
        all
    };
    let vectors = vectors && ctx.keeps_item_whole(written[0], ComponentType::Vector);
    let mut refs = Vec::with_capacity(written.len());
    // The tags of those with a value, and of content, where both are there.
    let mut values: Vec<&'static str> = Vec::new();
    let mut content: Vec<&'static str> = Vec::new();
    let mut objects: Vec<&'static str> = Vec::new();
    for p in written.iter() {
        if iterations.contains(p) {
            refs.push(*p);
            continue;
        }
        let ty = match ctx.reference_type(*p) {
            // One in error is of no type: a blank among the values.
            Err(Error::BoxedReferent(_)) => None,
            // What a conditional holds is of the type its cases share.
            found => found?.or_else(|| ctx.ref_elem_type(*p)),
        };
        // A `<latex>` is a text, its LaTeX (LISTS-2.5, #5594).
        if ty.is_some_and(crate::components::values::list::is_a_text) {
            values.push("text");
            continue;
        }
        // Content is no value though it has one to read (an `<m>`'s math).
        let is_content = ty.is_some_and(is_content);
        if is_content {
            content.extend(ty.map(|ty| ty.tag()));
        }
        let component = ty.is_some_and(|ty| {
            ty.response().is_none()
                && ty
                    .typing()
                    .is_some_and(|t| matches!(t.kind, TypeKind::Object | TypeKind::Content))
                && ty.resolve_prop("displacement").is_none()
                // An object read elsewhere as its entries (a polygon's
                // vertices) is one component in a shuffle, which compares
                // nothing (LISTS-2.5, #5769).
                && (ty.list_entry().is_none() || drawn || ty.is_function())
        });
        // Compared by a prop (`sortByProp`), an object read elsewhere as
        // its entries (a rectangle's vertices) is one too: its prop is
        // compared, not its value (LISTS-2.5, #4717).
        let by_its_prop = by_prop
            && ty.is_some_and(|ty| {
                ty.response().is_none()
                    && ty.list_entry().is_some()
                    && ty.typing().is_some_and(|t| t.kind == TypeKind::Object)
            });
        // A conditional (a `<feedback>`) is content too, drawn whole with
        // what it shows (#3767).
        let component = component
            || (drawn
                && ty.is_some_and(|ty| ty.choice_prop().is_some() && ty != ComponentType::Group));
        // A group of several is one component, kept whole (LISTS-2.5), and
        // so is one of a `<p>` or a `<feedback>` alone (#3767).
        let kept = drawn
            && ty == Some(ComponentType::Group)
            && ctx.keeps_item_whole(*p, ComponentType::Group);
        if kept
            || vectors
            || by_its_prop
            || component
                && (is_content
                    // A function is an object too, whatever its formula
                    // is read as (LISTS-2.5, #5639).
                    || ty.is_some_and(ComponentType::is_function)
                    || ctx.entry_kind(&ListEntry::Ref(*p)).is_none())
        {
            // An object beside content is two types (LISTS-2.5, #5764).
            if component
                && !kept
                && let Some(ty) =
                    ty.filter(|ty| ty.typing().is_some_and(|t| t.kind == TypeKind::Object))
            {
                objects.push(ty.tag());
            }
            refs.push(*p);
        } else if let Some(kind) = ctx.entry_kind(&ListEntry::Ref(*p)).and_then(ItemType::of) {
            values.push(kind.named());
        }
    }
    if text {
        values.push("text");
    }
    // Components beside an empty list of values, which has its own type
    // (LISTS-1.8, #4396).
    if !refs.is_empty() && refs.len() < written.len() {
        let empty = ctx.empty_list_kinds(children);
        let empty = empty.into_iter().filter_map(ItemType::of);
        let empty: Vec<_> = empty.map(ItemType::named).collect();
        if !empty.is_empty() {
            values.extend(empty);
            if content.is_empty() {
                content.extend(ctx.reference_type(refs[0])?.map(|ty| ty.tag()));
            }
        }
    }
    // Content among values or objects: items of more than one type. A
    // wrapper of several (a list of components) is no content beside
    // objects: its items are among them (#5316).
    let written_content = content.iter().any(|&tag| {
        ComponentType::from_tag(tag)
            .is_some_and(|ty| ty.type_decl() != crate::components::TypeDecl::ByElement)
    });
    if !content.is_empty() && (!values.is_empty() || !objects.is_empty() && written_content) {
        let mut kinds = Vec::new();
        for tag in values.into_iter().chain(objects).chain(content) {
            let tag = format!("<{tag}>");
            if !kinds.contains(&tag) {
                kinds.push(tag);
            }
        }
        return Err(Error::ListKindsMix {
            tag: ctx.component_type().tag().into(),
            kinds: kinds.join(", "),
            args: Box::default(),
        });
    }
    // Objects whose tags share no tag (a line, a circle) are two types,
    // as among values (LISTS-2.5).
    let tags: Vec<ComponentType> = objects
        .iter()
        .filter_map(|t| ComponentType::from_tag(t))
        .collect();
    if let Some(&first) = tags.first()
        && !crate::components::types::supertypes(first)
            .into_iter()
            .any(|base| tags.iter().all(|&t| t == base || t.built_on(base)))
    {
        let mut kinds: Vec<String> = Vec::new();
        for t in &tags {
            let k = format!("<{}>", t.tag());
            if !kinds.contains(&k) {
                kinds.push(k);
            }
        }
        return Err(Error::ListKindsMix {
            tag: ctx.component_type().tag().into(),
            kinds: kinds.join(", "),
            args: Box::default(),
        });
    }
    if text || refs.len() < written.len() {
        return Ok(None);
    }
    Ok((!refs.is_empty()).then_some((refs, item)))
}

/// Whether `ty` is content (LISTS-2.5), which a sort compares no value of,
/// though one may be read of it (an `<m>`'s math).
fn is_content(ty: ComponentType) -> bool {
    ty.typing()
        .is_some_and(|t| matches!(t.kind, crate::components::types::TypeKind::Content))
        && ty.response().is_none()
        && ty.list_entry().is_none()
}

/// The tag an item is an object of where it is read for a value (a
/// point, a vector, an interval, a matrix, a subset of the reals, or a tag
/// built on one), which is its type beside other items (LISTS-2.5).
fn object_tag(ty: ComponentType) -> Option<ComponentType> {
    use ComponentType::*;
    let objects = [Point, Vector, Interval, Matrix, SubsetOfReals];
    (objects.contains(&ty) || objects.iter().any(|&o| ty.built_on(o))).then_some(ty)
}

/// LISTS-2.5: among the items of a `<sort>`, a `<sortIndices>` or a
/// `<shuffle>` with no `type` written, an object is of its tag: objects
/// whose tags share no tag, or an object beside a value, are two types,
/// `doenet-e0076`. Points and vectors sort as they are; a sort of other
/// objects compares nothing without `sortByProp` (`by_prop`, or a
/// shuffle's, which compares none).
fn objects_of_one_tag(
    ctx: &mut PlanCtx<'_, '_>,
    ty: ComponentType,
    entries: &[ListEntry],
    by_prop: bool,
) -> Result<()> {
    let mut tags: Vec<ComponentType> = Vec::new();
    let mut values: Vec<&'static str> = Vec::new();
    for e in entries {
        let ListEntry::Ref(p) = e else { continue };
        if ctx.is_nothing(*p) {
            continue;
        }
        let found = match ctx.reference_type(*p) {
            // One in error is of no type: a blank among the others.
            Err(Error::BoxedReferent(_)) => continue,
            found => found?,
        };
        match found.and_then(object_tag) {
            Some(t) => {
                if !tags.contains(&t) {
                    tags.push(t)
                }
            }
            None => {
                // A point a value gives is read as a point (#4405).
                if let Some(kind) = ctx.entry_kind(e).and_then(ItemType::of)
                    && kind != ItemType::Point
                {
                    let named = kind.named();
                    if !values.contains(&named) {
                        values.push(named);
                    }
                }
            }
        }
    }
    let Some(&first) = tags.first() else {
        return Ok(());
    };
    // The nearest tag all are built on.
    let common = crate::components::types::supertypes(first)
        .into_iter()
        .find(|&base| tags.iter().all(|&t| t == base || t.built_on(base)));
    if common.is_none() || !values.is_empty() {
        let mut kinds: Vec<String> = Vec::new();
        for k in tags.iter().map(|t| t.tag()).chain(values) {
            let k = format!("<{k}>");
            if !kinds.contains(&k) {
                kinds.push(k);
            }
        }
        return Err(Error::ListKindsMix {
            tag: ty.tag().into(),
            kinds: kinds.join(", "),
            args: Box::default(),
        });
    }
    let compared =
        common.is_some_and(|c| matches!(c, ComponentType::Point | ComponentType::Vector));
    if !compared && !by_prop {
        return Err(needs_a_prop(ty));
    }
    Ok(())
}

/// The type of operand `p`; none where it names a component in error, which
/// is a blank among the values, as in a list (DIAGNOSTICS-2.5, #5190).
fn operand_type(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<ComponentType>> {
    match ctx.reference_type(p) {
        Err(Error::BoxedReferent(_)) => Ok(None),
        found => found,
    }
}

/// The error of a `ty` of components without `sortByProp`.
fn needs_a_prop(ty: ComponentType) -> Error {
    Error::UnsupportedFor {
        reason: "sortByProp",
        message: format!(
            "a <{}> of components without `sortByProp`: name the prop to sort them by",
            ty.tag()
        ),
    }
}

/// A `<sort>` or `<shuffle>` of components (LISTS-2.5): no entries of
/// its own, its order over the components, `componentOrder`, in which
/// they are drawn. A shuffle's is drawn at load; a sort's compares each
/// component's `sortByProp`, which it must name (an object has no one
/// value to compare).
fn wire_components(
    ctx: &mut PlanCtx<'_, '_>,
    how: &How,
    drawn: bool,
    refs: &[RefId],
    item: Option<ComponentType>,
) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let mut wiring = ElemWiring::with_list(ty, refs.len());
    let by_prop = how
        .sortByProp
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let keys: Vec<Port> = match (drawn, by_prop) {
        (true, _) => refs
            .iter()
            .map(|_| wiring.hidden(Source::constant(NO_VALUE)))
            .collect(),
        // A property their one type hasn't, though some of them do: they
        // keep the order written (LISTS-2.8, #4719).
        (false, Some(name))
            if let Some(item) = item
                && !has_prop(item, name) =>
        {
            names_no_prop(ctx, item, name);
            refs.iter()
                .map(|_| wiring.hidden(Source::constant(NO_VALUE)))
                .collect()
        }
        (false, Some(name)) => refs
            .iter()
            .map(|&p| prop_key(ctx, &mut wiring, &ListEntry::Ref(p), None, name))
            .collect::<Result<_>>()?,
        (false, None) => {
            let tail = by_tail(how.sortVectorsBy.as_deref());
            let mut keys = Vec::with_capacity(refs.len());
            for &p in refs {
                if ctx.reference_type(p)? != Some(ComponentType::Vector) {
                    return Err(needs_a_prop(ty));
                }
                let head = ctx.with_prop(p, "displacement")?;
                let xy = [0, 1].map(|j| wiring.hidden(Source::coord(head, j)));
                let key = point_key(ctx, &mut wiring, Some(p), &xy, &how.sortByComponent, tail);
                keys.push(key.unwrap_or_else(|| wiring.hidden(Source::constant(NO_VALUE))));
            }
            keys
        }
    };
    if refs.len() > crate::limits::MAX_VEC_IN - 1 {
        return Err(Error::Unsupported(format!(
            "<{}> of more than {} operands",
            ty.tag(),
            crate::limits::MAX_VEC_IN - 1
        )));
    }
    let order = order_ports(&mut wiring, drawn, &keys);
    let order = held_while_dragged(&mut wiring, order, !drawn);
    // Its entries are the positions shown, as a `<sortIndices>`'s, which
    // no request changes; its rows are the components themselves, which
    // it draws in that order.
    wiring.set_entries(order.iter().map(|&o| Wire::own(o)).collect());
    ctx.component_rows();
    wiring.set_sequence(
        "componentOrder",
        order.iter().map(|&o| Wire::own(o)).collect(),
    );
    Ok(wiring)
}

/// What a type ordering its operands reads of its record: its `type`,
/// its `sortByComponent`, `sortVectorsBy` and `sortByProp`, and its
/// children.
#[allow(non_snake_case)]
pub(crate) struct How {
    pub(crate) r#type: Option<String>,
    /// The coordinate a point is ordered by, 1 or 2: written, or read
    /// as the document runs (`sortByComponent="$i"`, CORE-REQUESTS row
    /// 169).
    pub(crate) sortByComponent: Source,
    pub(crate) sortVectorsBy: Option<String>,
    pub(crate) sortByProp: Option<String>,
    pub(crate) children: Vec<ListPiece>,
}

/// Whether `sortVectorsBy` as `written` orders vectors by their tails, not
/// by their displacements.
fn by_tail(written: Option<&str>) -> bool {
    written.is_some_and(|s| s.trim().eq_ignore_ascii_case("tail"))
}

/// What a type ordering its operands lists.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Out {
    /// Its operands in increasing order: a `<sort>`'s.
    Sorted,
    /// Its operands in an order drawn at load: a `<shuffle>`'s.
    Shuffled,
    /// The positions of its operands in increasing order, numbers: a
    /// `<sortIndices>`'s.
    Indices,
}

/// The most items a collection whose count only the run knows (a repeat,
/// a structural sequence, a collect) gives an operator that lists its
/// operands: as many entries of a capped list (ADR 0129, amended), unless
/// the load finds more there ([`PlanCtx::live_cap`]).
pub(crate) const MAX_LIVE_ITEMS: usize = 32;

/// The most items of such a collection an operator reads, where the load
/// finds so many: as many as of one whose count is written.
pub(crate) const MAX_READ_ITEMS: usize = crate::limits::MAX_WIDE_VEC_IN - 1;

/// The most items of such a collection an element of type `ty` reads where
/// the load finds so many: what an operator reads, or, of a value list,
/// whose items are each an entry, what one holds (#5983).
pub(crate) fn most_read(ty: ComponentType) -> usize {
    if ty.list_max_attr().is_some() {
        crate::limits::MAX_LISTED_ITEMS
    } else {
        MAX_READ_ITEMS
    }
}

/// `entries` with each reference to a collection read whole whose count
/// is a cell (a repeat, a structural sequence, a collect), each item one
/// value, replaced, in
/// place, by [`PlanCtx::live_cap`] references to its items, the missing
/// value past its count, and each to a capped list read whole likewise, as
/// many of its first entries; the references to those counts; and
/// whether there is at most one such collection, after every other
/// entry, so that its live items are the live entries' last.
pub(crate) fn live_operands(
    ctx: &mut PlanCtx<'_, '_>,
    entries: Vec<ListEntry>,
) -> (Vec<ListEntry>, Vec<LiveCount>, bool) {
    let (out, counts, trailing, _) = live_operands_of(ctx, entries, true);
    (out, counts, trailing)
}

/// [`live_operands`], a capped list read whole among `entries` left as
/// it is (one value of its live entries) unless `capped`; and where each
/// collection's items start.
pub(crate) fn live_operands_of(
    ctx: &mut PlanCtx<'_, '_>,
    entries: Vec<ListEntry>,
    capped: bool,
) -> (Vec<ListEntry>, Vec<LiveCount>, bool, Vec<usize>) {
    let cap = ctx.live_cap();
    let mut out = Vec::with_capacity(entries.len());
    let mut at = Vec::new();
    let mut counts = Vec::new();
    let mut last = false;
    for entry in entries {
        if let ListEntry::Ref(p) = entry
            && let Some(q) = ctx.items_count(p)
            && let written = ctx.written_items(p)
            && let Some(items) = (1..=written.unwrap_or(cap))
                .map(|k| ctx.item_ref(p, k))
                .collect::<Option<Vec<_>>>()
            // Each item one value: an iteration of several components is
            // none (LISTS-2.5).
            && items
                .first()
                .is_none_or(|&p| ctx.entry_kind(&ListEntry::Ref(p)).is_some())
        {
            // A count the DoenetML fixes: so many entries, none past them.
            if written.is_some() {
                out.extend(items.into_iter().map(ListEntry::Ref));
                last = false;
                continue;
            }
            counts.push(LiveCount::of(q));
            at.push(out.len());
            out.extend(items.into_iter().map(ListEntry::Ref));
            last = true;
        } else if let ListEntry::Ref(p) = entry
            && capped
            && let Some((q, items)) = ctx.capped_items(p, cap).or_else(|| ctx.piece_items(p, cap))
        {
            // A capped list: its live entries, the rest missing.
            counts.push(q);
            at.push(out.len());
            out.extend(items.into_iter().map(ListEntry::Ref));
            last = true;
        } else {
            out.push(entry);
            last = false;
        }
    }
    let trailing = counts.is_empty() || counts.len() == 1 && last;
    (out, counts, trailing, at)
}

/// How many entries are live: the `n` operands other than collections',
/// and each collection's count, `counts`; NaN when one is past the `cap`
/// items read of each, so the list shows none rather than some.
pub(crate) fn live_count(
    wiring: &mut ElemWiring,
    cap: usize,
    n: usize,
    counts: &[LiveCount],
) -> Port {
    let (read, most) = (cap, most_read(wiring.component_type()));
    let cap = wiring.hidden(Source::constant(cap as f64));
    let nan = wiring.hidden(Source::constant(NO_VALUE));
    let one = wiring.hidden(Source::constant(1.0));
    let mut total = wiring.hidden(Source::constant(n as f64));
    for &q in counts {
        let q = q.port(wiring);
        wiring.caps(q, read, most);
        let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![cap, q]));
        let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, over]));
        let q = wiring.hidden(Source::computed(
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            vec![pick, q, nan],
        ));
        total = wiring.hidden(Source::computed(OpSpec::Add, vec![total, q]));
    }
    total
}

/// `values`, each the missing value where `live`, a [`live_count`], is
/// none: a collection past what is read of it.
pub(crate) fn none_past_cap(wiring: &mut ElemWiring, live: Port, values: Vec<Wire>) -> Vec<Wire> {
    // 1 where there is a count, 2 where it is NaN.
    let most = wiring.hidden(Source::constant(1e12));
    let none = wiring.hidden(Source::constant(2e12));
    let count = wiring.hidden(Source::computed(OpSpec::NanTo, vec![live, none]));
    let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![most, count]));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, over, 1.0));
    let missing = wiring.hidden(Source::constant(crate::program::MISSING));
    values
        .into_iter()
        .map(|value| {
            let value = wiring.hidden_wire(value);
            Source::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![pick, value, missing],
            )
            .into()
        })
        .collect()
}

/// The wiring of a type ordering its operands as `how` says, its list
/// what `out` names, and its live length; the type's own props are left
/// for its planner.
pub(crate) fn wire_order(
    ctx: &mut PlanCtx<'_, '_>,
    mut how: How,
    out: Out,
) -> Result<(ElemWiring, Wire)> {
    let ty = ctx.component_type();
    // What holds only lists of components that hold none has nothing to
    // compare (LISTS-2.5, #4698); beside other items, such a list is
    // checked as they are.
    if !how.children.is_empty()
        && how.children.iter().all(|piece| match piece {
            ListPiece::Reference(p) => ctx.item_refs(*p).is_some_and(|items| items.is_empty()),
            _ => false,
        })
    {
        how.children.clear();
    }
    let holds = holds_through_drags(out != Out::Sorted, &how.children);
    let by_component = how.sortByComponent;
    let by_tail = by_tail(how.sortVectorsBy.as_deref());
    let by_prop = how
        .sortByProp
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    // A group of several has nothing to be compared by (LISTS-2.5).
    if out != Out::Shuffled {
        for piece in &how.children {
            if let ListPiece::Element(p) | ListPiece::Reference(p) = piece
                && let Some((count, first)) = ctx.held_by_group(*p)
            {
                return Err(Error::SortOfGroup {
                    component: ty.tag().to_string(),
                    count,
                    first,
                });
            }
        }
    } else if let Some(count) = how.children.iter().find_map(|piece| match piece {
        ListPiece::Element(p) | ListPiece::Reference(p) => ctx.held_by_group(*p).map(|h| h.0),
        _ => None,
    }) {
        // Kept whole only among components, each written in it
        // (`component_operands`); read as values, all but the first of what
        // it holds would be left out.
        return Err(Error::Unsupported(format!(
            "a <{}> of values, or of a repeat, with a <group> of {count} components among its items",
            ty.tag()
        )));
    }
    for piece in &how.children {
        if let ListPiece::Element(p) | ListPiece::Reference(p) = piece
            && ctx.repeats_with_text(*p)
        {
            return Err(Error::Unsupported(format!(
                "a <{}> of a repeat whose iterations are each a component and text beside it: write one of them, or each in a tag",
                ty.tag()
            )));
        }
    }
    // The list a select of one picks, written whole, has a count only the
    // run knows, and is not one item (#4531).
    for piece in &how.children {
        if let ListPiece::Element(p) | ListPiece::Reference(p) = piece
            && ctx.one_pick_whole(*p).is_some()
        {
            return Err(Error::Unsupported(format!(
                "a <{}> of a select whose pick is a list written whole",
                ty.tag()
            )));
        }
    }
    let empty = ctx.empty_list_kinds(&how.children);
    let entries = ctx.list_entries(how.children, f64::INFINITY)?;
    let (entries, counts, trailing, starts) = live_operands_of(ctx, entries, true);
    let n = entries.len();
    let written = how.r#type.is_some();
    let pieces = pieces_of(ctx, how.r#type.as_deref(), &entries, true);
    // Positions of content (an `<m>`), which has no value to sort by.
    if out == Out::Indices && by_prop.is_none() {
        for e in &entries {
            if let ListEntry::Ref(p) = e
                && operand_type(ctx, *p)?.is_some_and(is_content)
            {
                return Err(needs_a_prop(ty));
            }
        }
    }
    if !written {
        objects_of_one_tag(ctx, ty, &entries, out == Out::Shuffled || by_prop.is_some())?;
    }
    let mut ops = operands_of(ctx, entries, pieces)?;
    // The entries of lists by `value` are what they sort by anyway; one
    // written in another case is told (#5344).
    let kept = by_prop.clone().filter(|name| {
        !name.eq_ignore_ascii_case("value")
            || ops.iter().any(|o| match o.entry {
                ListEntry::Ref(p) => ctx.ref_of_elem(p).is_some(),
                _ => false,
            })
    });
    if kept.is_none()
        && let Some(name) = by_prop.as_deref()
        && name != "value"
    {
        value_in_another_case(ctx, name);
    }
    let by_prop = kept;
    let converted = how
        .r#type
        .as_deref()
        .and_then(|t| converting(t, &ops))
        // Live items are ordered as numbers alone: numbers under
        // `type="math"` stay the numbers they are.
        .filter(|&m| {
            counts.is_empty() || m != Mode::Math || !matches!(mode_of(ty, &ops), Ok(Mode::Number))
        });
    if converted.is_none() {
        one_type(ty, &mut ops, &empty, written)?;
    }
    // A pair written beside a point is a point (#4405), and one value is a
    // point of one coordinate, as in a list (LISTS-2.5, #5763).
    let mut pairs = Vec::new();
    let mut lone = false;
    if !written && ops.iter().any(|o| o.kind == ValueKind::Point) {
        for (i, o) in ops.iter_mut().enumerate() {
            let ListEntry::Text(_, text) = &o.entry else {
                continue;
            };
            if let Ok(points) = ctx.point_entries(vec![ListPiece::Text(text.clone())], 1.0)
                && let [GivenPoint::Tuple(xy)] = &points[..]
            {
                o.kind = ValueKind::Point;
                pairs.push((i, xy.clone()));
            } else if !text.contains(',')
                && let Some(x) = ctx.entry_math(&o.entry)
            {
                o.kind = ValueKind::Point;
                pairs.push((i, [Source::math(x), Source::constant(NO_VALUE)]));
                lone = true;
            }
        }
    }
    let mode = match converted {
        Some(mode) => mode,
        None => mode_of(ty, &ops)?,
    };
    // A coordinate no point has (`sortByComponent="3"` of points of two)
    // is an error at the attribute; they keep the order written
    // (DIAGNOSTICS-2.8, #5823).
    if mode == Mode::Point
        && by_prop.is_none()
        && let Some(c) = by_component.literal()
        && !matches!(c.round(), 1.0 | 2.0)
    {
        let tag = ty.tag();
        let written = crate::program::texts::js_number_text(c);
        ctx.error_at_attribute(
            "sortByComponent",
            "cells-sort-by-no-coordinate",
            &format!(
                "`sortByComponent=\"{written}\"` names no coordinate of a point, so the `<{tag}>` keeps its items in the order written: write 1 or 2."
            ),
            &[
                ("component", tag.to_string()),
                ("value", written.clone()),
            ],
        );
    }
    // A collection whose count only the run knows: its items are live
    // entries of a capped list, whose order puts the missing value after
    // every other; texts only where each is one, as another's text of the
    // missing value would be a word. A `<sortIndices>`'s positions only
    // where one collection comes last, so a position is its operand's.
    // Points of two coordinates each, by one of them.
    let spatial = mode == Mode::Point && (lone || of_other_dims(ctx, &ops));
    let ordered = match mode {
        Mode::Number => true,
        Mode::Point => !spatial && by_prop.is_none(),
        Mode::Text => by_prop.is_none() && all_texts(&ops),
        Mode::Math | Mode::Boolean => by_prop.is_none(),
    };
    if !counts.is_empty() && (!ordered || (out == Out::Indices && !trailing)) {
        return Err(Error::Unsupported(format!(
            "a <{}> of a collection whose count a value gives, beside {}",
            ty.tag(),
            if !ordered {
                "`sortByProp`, points of other than two coordinates, or items read as texts that are none"
            } else {
                "operands after it or another such collection: write one, last"
            }
        )));
    }
    let mut wiring = match (out, mode) {
        (Out::Indices, _) => ElemWiring::with_list(ty, n),
        (_, Mode::Point) if spatial => ElemWiring::with_entries(ty, n, EntryKind::Math),
        (_, Mode::Point) => ElemWiring::with_entries(ty, n, EntryKind::Point),
        (_, Mode::Boolean) => ElemWiring::with_entries(ty, n, EntryKind::Boolean),
        // Texts and numbers are rows of their kind, as the current core
        // presents each sorted entry as its operand's type.
        (_, Mode::Text) => ElemWiring::with_entries(ty, n, EntryKind::Text),
        (_, Mode::Number) => ElemWiring::with_entries(ty, n, EntryKind::Number),
        _ => ElemWiring::with_list(ty, n),
    };
    if let Some(name) = &by_prop {
        // One not used has no advice on its case.
        if !prop_names_nothing(ctx, &ops, name) {
            prop_in_another_case(ctx, &ops, name);
        }
    }
    let mut live_len = Wire::constant(n as f64);
    if n > 0 {
        // An order of texts and maths is told what each of its inputs is, of
        // so many alone (`kinds_of`); numbers it reads as far as an
        // operator reads.
        let numbers = by_prop.is_none() && matches!(mode, Mode::Number | Mode::Boolean);
        let most = if numbers {
            crate::limits::MAX_WIDE_VEC_IN - 1
        } else {
            crate::limits::MAX_VEC_IN - 1
        };
        if n > most {
            return Err(Error::Unsupported(format!(
                "<{}> of more than {most} operands",
                ty.tag(),
            )));
        }
        // What the order compares: each operand's prop by `sortByProp`, a
        // point's coordinate, else the operand itself.
        let (cells, keys) = match mode {
            Mode::Point => {
                let mut cells = Vec::with_capacity(n);
                let mut keys = Vec::with_capacity(n);
                // A pair written beside vectors is one too, from the origin.
                let beside = ops.iter().find_map(|o| match o.entry {
                    ListEntry::Ref(p) => ctx.ref_of_elem(p),
                    _ => None,
                });
                let from_origin =
                    by_tail && beside.is_some_and(|v| ctx.ref_prop(v, "tail").is_some());
                for (i, o) in ops.iter().enumerate() {
                    let p = match o.entry {
                        ListEntry::Ref(p) => Some(p),
                        _ => None,
                    };
                    let xy = match (p, pairs.iter().find(|(k, _)| *k == i)) {
                        // One of one coordinate has no second.
                        (Some(p), _) if dims_of(ctx, o) == Some(1) => {
                            [Source::coord(p, 0), Source::constant(NO_VALUE)]
                                .map(|c| wiring.hidden(c))
                        }
                        (Some(p), _) => [0, 1].map(|j| wiring.hidden(Source::coord(p, j))),
                        (None, Some((_, xy))) => {
                            // What is written in it is its state, saved by
                            // the place of its text among the children.
                            let ListEntry::Text(k, _) = o.entry else {
                                unreachable!("a pair is written as text")
                            };
                            let mut ids = [2 * k, 2 * k + 1].map(GivenId::Children).into_iter();
                            xy.clone().map(|c| {
                                let id = ids.next().expect("two coordinates");
                                wiring.hidden_wire(match c {
                                    Source::Leaf(Leaf::Given(..)) => Wire::given_as(id, c),
                                    c => c.into(),
                                })
                            })
                        }
                        (None, None) => unreachable!("a point operand is a reference or a pair"),
                    };
                    let key = match by_prop {
                        Some(_) => None,
                        None if p.is_none() && from_origin => {
                            Some(wiring.hidden(Source::constant(0.0)))
                        }
                        None => point_key(ctx, &mut wiring, p, &xy, &by_component, by_tail),
                    };
                    keys.push(key);
                    if spatial {
                        let id = ctx
                            .entry_math(&o.entry)
                            .expect("a reference or a pair is math");
                        cells.push(vec![
                            wiring.hidden(Source::sym_expr(id, crate::program::Post::None)),
                        ]);
                    } else {
                        cells.push(xy.to_vec());
                    }
                }
                (cells, keys)
            }
            _ => {
                let ports = operand_ports(ctx, &mut wiring, &ops, mode, false)?;
                let keys = ports.iter().map(|&p| Some(p)).collect();
                (ports.into_iter().map(|p| vec![p]).collect(), keys)
            }
        };
        let keys: Vec<Port> = match &by_prop {
            Some(name) => ops
                .iter()
                .map(|o| prop_key(ctx, &mut wiring, &o.entry, Some(o.kind), name))
                .collect::<Result<_>>()?,
            None => keys
                .into_iter()
                .map(|k| k.unwrap_or_else(|| wiring.hidden(Source::constant(NO_VALUE))))
                .collect(),
        };
        let mut keys = keys;
        if mode == Mode::Point {
            // A blank point comes before what is past the end of its list.
            for (&q, &at) in counts.iter().zip(&starts) {
                let q = q.port(&mut wiring);
                let missing = wiring.hidden(Source::constant(crate::program::MISSING));
                for (j, key) in keys[at..at + ctx.live_cap()].iter_mut().enumerate() {
                    let k = wiring.hidden(Source::constant((j + 1) as f64));
                    let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![q, k]));
                    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, over, 1.0));
                    *key = wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Choose { n: 2 }),
                        vec![pick, *key, missing],
                    ));
                }
            }
        }
        let drawn = out == Out::Shuffled;
        let order = if drawn && !counts.is_empty() {
            // Those within their collection's count first, in the order
            // drawn: one past it comes after every number drawn.
            let cap = ctx.live_cap();
            let mut keys = live_draws(&mut wiring, n, cap, &starts);
            for (&q, &at) in counts.iter().zip(&starts) {
                let q = q.port(&mut wiring);
                for (j, key) in keys[at..at + cap].iter_mut().enumerate() {
                    let k = wiring.hidden(Source::constant((j + 1) as f64));
                    let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![q, k]));
                    *key = wiring.hidden(Source::computed(OpSpec::Add, vec![*key, over]));
                }
            }
            order_ports(&mut wiring, false, &keys)
        } else {
            order_ports(&mut wiring, drawn, &keys)
        };
        let order = match out {
            Out::Indices => order,
            _ => held_while_dragged(&mut wiring, order, holds),
        };
        let mut live_port = None;
        if !counts.is_empty() {
            let live = {
                let cap = ctx.live_cap();
                live_count(&mut wiring, cap, n - counts.len() * cap, &counts)
            };
            wiring.set_live(live);
            live_len = Wire::own(live);
            live_port = Some(live);
        }
        if out == Out::Indices {
            // The positions themselves, which no request changes; none past
            // the live count, as a sort's values are none there (#4378).
            let entries = match live_port {
                None => order.iter().map(|&o| Wire::own(o)).collect(),
                Some(live) => {
                    let missing = wiring.hidden(Source::constant(crate::program::MISSING));
                    let mut entries = Vec::with_capacity(order.len());
                    for (j, &o) in order.iter().enumerate() {
                        let k = wiring.hidden(Source::constant((j + 1) as f64));
                        let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![live, k]));
                        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, over, 1.0));
                        entries.push(Wire::own(wiring.hidden(Source::computed(
                            OpSpec::Vec(VecOp::Choose { n: 2 }),
                            vec![pick, o, missing],
                        ))));
                    }
                    entries
                }
            };
            wiring.set_entries(entries);
            return Ok((wiring, live_len));
        }
        // Each entry is the operand its position's order picks, and a
        // write through it lands on that operand (LISTS-1.2, ADR 0053
        // decision 8, amended): a shuffle's order is drawn, so the entry
        // keeps it; a sort sorts again, so the value written may move to
        // another entry, as on the current core.
        let width = cells[0].len();
        let mut chosen = Vec::with_capacity(n * width);
        for &o in &order {
            for j in 0..width {
                let mut args = vec![o];
                for c in &cells {
                    args.push(c[j]);
                }
                chosen
                    .push(Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into());
            }
        }
        match mode {
            Mode::Point if !spatial => wiring.set_entry_cells(chosen),
            _ => wiring.set_entries(chosen),
        }
        // Each entry hidden while the operand it shows is, by the `hide`
        // of what is on its path (a `<group>` of one around it, then
        // itself; LISTS-2.4, #2982), and with the list: planned only where
        // an operand can hide (ADR 0127), else every row hides with the
        // list (`ElemWiring::finish`).
        let (paths, owns): (Vec<Vec<RefId>>, Vec<Option<RefId>>) = ops
            .iter()
            .map(|o| match &o.entry {
                ListEntry::Ref(p) => ctx.path_hides(*p).unwrap_or_default(),
                _ => Default::default(),
            })
            .unzip();
        if counts.is_empty() && paths.iter().any(|p| !p.is_empty()) {
            let own = wiring
                .own_hide()
                .map(|h| wiring.hidden(Source::computed(OpSpec::Truthy, vec![h])));
            let hidden: Vec<Port> = paths
                .into_iter()
                .map(|hides| {
                    let mut port = wiring.hidden(Source::constant(0.0));
                    for h in hides {
                        let raw = wiring.hidden(Source::reference(h));
                        let truthy = wiring.hidden(Source::computed(OpSpec::Truthy, vec![raw]));
                        port = wiring.hidden(Source::computed(OpSpec::Max, vec![port, truthy]));
                    }
                    port
                })
                .collect();
            let hides = order
                .iter()
                .map(|&o| {
                    let mut args = vec![o];
                    args.extend(&hidden);
                    let entry = Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args);
                    match own {
                        Some(own) => {
                            let entry = wiring.hidden(entry);
                            Source::computed(OpSpec::Max, vec![own, entry]).into()
                        }
                        None => entry.into(),
                    }
                })
                .collect();
            wiring.set_hides(hides);
            // Each entry's component's own `hide` (`$s[k].hide`, #2982):
            // false where it writes none.
            let owns: Vec<Port> = owns
                .into_iter()
                .map(|own| match own {
                    Some(h) => {
                        let raw = wiring.hidden(Source::reference(h));
                        wiring.hidden(Source::computed(OpSpec::Truthy, vec![raw]))
                    }
                    None => wiring.hidden(Source::constant(0.0)),
                })
                .collect();
            let own_hides = order
                .iter()
                .map(|&o| {
                    let mut args = vec![o];
                    args.extend(&owns);
                    Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into()
                })
                .collect();
            wiring.set_own_hides(own_hides);
        }
        // Each entry shows by the display settings of the operand it is
        // (LISTS-1.5, #3857), and hides with it.
        ctx.operand_rows(ops.iter().map(|o| match o.entry {
            ListEntry::Ref(p) => Some(p),
            _ => None,
        }));
        // The order, public as the list's named sequence (ADR 0053): a
        // shuffle's `componentOrder`, and a sort's.
        wiring.set_sequence(
            "componentOrder",
            order.iter().map(|&o| Wire::own(o)).collect(),
        );
    }
    Ok((wiring, live_len))
}

/// How many coordinates the point operand `o` has, a reference to one,
/// where the DoenetML fixes it.
fn dims_of(ctx: &mut PlanCtx<'_, '_>, o: &Operand) -> Option<usize> {
    let ListEntry::Ref(p) = o.entry else {
        return None;
    };
    // An entry of a list of points too, which names no element.
    if ctx.names_three(p) {
        return Some(3);
    }
    let ty = ctx.reference_type(p).ok().flatten()?;
    ctx.referent_dims(p, ty)
}

/// Whether points of other than two coordinates are among `ops` (`(3,4,5)`,
/// #2989, ADR 0137 amended): each entry is its point's value, a math, so it
/// keeps its own dimension, ordered as points are. Of one whose count a
/// value gives, a sort with a name or in a graph keeps two: what draws it
/// and `$s[1].x` read an entry's coordinates (#3444).
fn of_other_dims(ctx: &mut PlanCtx<'_, '_>, ops: &[Operand]) -> bool {
    let two = ctx.has_a_name() || ctx.draws_in_graph();
    ops.iter().any(|o| match dims_of(ctx, o) {
        Some(n) => n != 2,
        None => !two && matches!(o.entry, ListEntry::Ref(p) if ctx.names_live_dims(p)),
    })
}

/// Whether each of `ops` is a text as it is, none made one.
pub(crate) fn all_texts(ops: &[Operand]) -> bool {
    ops.iter()
        .all(|o| o.blank || o.kind == ValueKind::Text || matches!(o.entry, ListEntry::Text(..)))
}

/// The type a `<sort>` or `<shuffle>` compares by, for LISTS-2.5: a number
/// and a math are one (LISTS-2.5), a point and a vector one (a vector is read
/// by its displacement).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemType {
    Number,
    Text,
    Boolean,
    Point,
}

impl ItemType {
    fn of(kind: ValueKind) -> Option<ItemType> {
        match kind {
            ValueKind::Number | ValueKind::Math => Some(ItemType::Number),
            ValueKind::Text => Some(ItemType::Text),
            ValueKind::Boolean => Some(ItemType::Boolean),
            ValueKind::Point => Some(ItemType::Point),
            ValueKind::List => None,
        }
    }

    fn named(self) -> &'static str {
        match self {
            ItemType::Number => "number",
            ItemType::Text => "text",
            ItemType::Boolean => "boolean",
            ItemType::Point => "point",
        }
    }
}

/// LISTS-2.5: the operands of an element of type `ty` that compares values (a
/// `<sort>`, a `<tally>`, an `<indexOf>`, ...) have one type, decided at load, else `doenet-e0076`. A piece of bare text is
/// read as the type of the components beside it, so it changes `ops`
/// (`<sort><text>b</text> a</sort>` is two texts, `<sort>$n x</sort>` two
/// maths); when `type` is `written`, the pieces have that type and count
/// among the types. With none written, so does what each list with no
/// entries among them is of (`empty`, `PlanCtx::empty_list_kinds`).
pub(crate) fn one_type(
    ty: ComponentType,
    ops: &mut [Operand],
    empty: &[ValueKind],
    written: bool,
) -> Result<()> {
    let mut types: Vec<ItemType> = Vec::new();
    for o in ops.iter() {
        let counts = !o.blank && (written || !matches!(o.entry, ListEntry::Text(..)));
        if let Some(t) = ItemType::of(o.kind).filter(|_| counts)
            && !types.contains(&t)
        {
            types.push(t);
        }
    }
    for t in empty.iter().filter_map(|&k| ItemType::of(k)) {
        if !written && !types.contains(&t) {
            types.push(t);
        }
    }
    match types[..] {
        [] => Ok(()),
        [t] => {
            if !written {
                let all_numbers = ops.iter().all(|o| match &o.entry {
                    ListEntry::Text(_, text) => decimal(text),
                    _ => true,
                });
                let piece = match t {
                    ItemType::Number if all_numbers => ValueKind::Number,
                    ItemType::Number => ValueKind::Math,
                    ItemType::Text => ValueKind::Text,
                    ItemType::Boolean => ValueKind::Boolean,
                    // Its reader takes a pair as one; `mode_of` refuses
                    // other text.
                    ItemType::Point => return Ok(()),
                };
                for o in ops.iter_mut() {
                    if matches!(o.entry, ListEntry::Text(..)) {
                        o.kind = piece;
                    }
                }
            }
            Ok(())
        }
        _ => Err(Error::ListKindsMix {
            tag: ty.tag().into(),
            kinds: types
                .iter()
                .map(|t| format!("<{}>", t.named()))
                .collect::<Vec<_>>()
                .join(", "),
            // The kinds are of the values compared, not the components'.
            args: Box::default(),
        }),
    }
}

/// What a written `type` reads the values `ops` as, each converted as an
/// entry of a `<list>` of that type is (LISTS-2.5, LISTS-2.8): `number`,
/// `math` or `text`. None for another type and where an operand is no
/// value it converts (a point; a boolean among maths), which the operands'
/// own types decide.
pub(crate) fn converting(written: &str, ops: &[Operand]) -> Option<Mode> {
    let mode = match written.trim().to_ascii_lowercase().as_str() {
        "number" => Mode::Number,
        "math" => Mode::Math,
        "text" => Mode::Text,
        _ => return None,
    };
    ops.iter()
        .all(|o| match o.kind {
            ValueKind::Number | ValueKind::Math | ValueKind::Text => true,
            ValueKind::Boolean => mode != Mode::Math,
            ValueKind::Point | ValueKind::List => false,
        })
        .then_some(mode)
}

/// What the operands `ops` of an element of type `ty` are read as, one
/// kind for them all: see the module documentation.
pub(crate) fn mode_of(ty: ComponentType, ops: &[Operand]) -> Result<Mode> {
    let has = |k: ValueKind| ops.iter().any(|o| o.kind == k);
    Ok(if has(ValueKind::Point) {
        if !ops.iter().all(|o| o.kind == ValueKind::Point) {
            // An item in error has that error alone (DIAGNOSTICS-2.4): it
            // is no point to put a blank in place of.
            if ops.iter().any(|o| o.blank) {
                return Err(Error::BoxedReferent(ty.tag().into()));
            }
            return Err(Error::Unsupported(format!(
                "points or vectors among other values in a <{}>: its entries are one kind",
                ty.tag()
            )));
        }
        Mode::Point
    } else if has(ValueKind::Boolean) && ops.iter().all(|o| o.blank || o.kind == ValueKind::Boolean)
    {
        Mode::Boolean
    } else if has(ValueKind::Text) || has(ValueKind::Boolean) {
        Mode::Text
    } else if has(ValueKind::Math) {
        Mode::Math
    } else {
        Mode::Number
    })
}

/// What bare text among `entries` is read as: `type`, else numbers when
/// every piece is one, else maths where the reader compares maths
/// (`maths`, TYPES-2.6), else texts. An invalid `type` is warned of and dropped.
pub(crate) fn pieces_of(
    ctx: &mut PlanCtx<'_, '_>,
    ty: Option<&str>,
    entries: &[ListEntry],
    maths: bool,
) -> Pieces {
    match ty.map(|t| t.trim().to_ascii_lowercase()) {
        Some(t) if t == "number" => Pieces::Number,
        Some(t) if t == "math" => Pieces::Math,
        Some(t) if t == "text" => Pieces::Text,
        Some(t) if t == "boolean" => Pieces::Boolean,
        other => {
            if let Some(t) = other {
                ctx.error_not_boxing(&Error::BadKeyword {
                    attr: "type".into(),
                    text: t,
                    allowed: "number, math, text, boolean".into(),
                });
            }
            let all_numbers = entries.iter().all(|e| match e {
                ListEntry::Text(_, text) => {
                    if maths {
                        decimal(text)
                    } else {
                        real_number(text).is_some()
                    }
                }
                _ => true,
            });
            // Plain text is maths unless `type` says otherwise
            // (TYPES-2.6), where the reader compares maths; pieces that
            // are every one a number written as a decimal are numbers, the
            // same values (a fraction stays the math written, #4535).
            if all_numbers {
                Pieces::Number
            } else if maths {
                Pieces::Math
            } else {
                Pieces::Text
            }
        }
    }
}

/// Entry `e`, read as the value it is among others: a `<latex>` as its
/// LaTeX, a text (LISTS-2.5, #5594).
fn as_listed(ctx: &mut PlanCtx<'_, '_>, e: ListEntry) -> ListEntry {
    match e {
        ListEntry::Ref(p) if matches!(ctx.reference_type(p), Ok(Some(ComponentType::Latex))) => {
            ListEntry::Ref(ctx.with_prop(p, "value").unwrap_or(p))
        }
        e => e,
    }
}

/// Each entry with what it is, as far as the records tell: a piece of
/// text as `pieces` reads it; a reference as its referent's type says, a
/// vector its displacement (a point), one they do not tell a number, as
/// it was.
pub(crate) fn operands_of(
    ctx: &mut PlanCtx<'_, '_>,
    entries: Vec<ListEntry>,
    pieces: Pieces,
) -> Result<Vec<Operand>> {
    let tag = ctx.component_type().tag();
    let mut ops = Vec::with_capacity(entries.len());
    for e in entries {
        let e = as_listed(ctx, e);
        let kind = match &e {
            ListEntry::Text(..) => match pieces {
                Pieces::Number => ValueKind::Number,
                Pieces::Math => ValueKind::Math,
                Pieces::Text => ValueKind::Text,
                Pieces::Boolean => ValueKind::Boolean,
            },
            ListEntry::Ref(p) => match ctx.entry_kind(&e) {
                // A vector, which has no value of its own to a reference:
                // its displacement, as the current core compares it.
                None => match ctx.ref_prop(*p, "displacement") {
                    Some(q) => {
                        ops.push(Operand {
                            entry: ListEntry::Ref(q),
                            kind: ValueKind::Point,
                            blank: false,
                        });
                        continue;
                    }
                    // An entry of a sort of what the load can't tell: read as
                    // a number, it would be a handle of its value.
                    None if ctx.names_ordered_value(*p) => {
                        return Err(Error::Unsupported(format!(
                            "`{}` in a <{tag}>: what it lists has no type the document gives when it loads",
                            ctx.ref_shown(*p)
                        )));
                    }
                    None => ValueKind::Number,
                },
                Some(ValueKind::List) => {
                    let error = Error::Unsupported(format!(
                        "a whole list as one operand of a <{tag}>: its entries are not spliced"
                    ));
                    return Err(ctx.need_live_lists(*p, error));
                }
                Some(k) => k,
            },
            ListEntry::Math(_) => ValueKind::Math,
        };
        // One that names a component in error is a blank too (#5190).
        let boxed = matches!(&e, ListEntry::Ref(p)
            if matches!(ctx.reference_type(*p), Err(Error::BoxedReferent(_))));
        let blank = boxed || matches!(&e, ListEntry::Ref(p) if ctx.is_nothing(*p));
        ops.push(Operand {
            entry: e,
            kind,
            blank,
        });
    }
    // More maths than an operator compares, each a number a collect of
    // numbers gathers (VALUES-1.8): the numbers they are, as many as those.
    let number = |o: &Operand| match &o.entry {
        ListEntry::Ref(p) if o.kind == ValueKind::Math => ctx.names_gathered_number(*p),
        _ => o.kind == ValueKind::Number,
    };
    if ops.len() >= crate::limits::MAX_VEC_IN && ops.iter().all(number) {
        for o in &mut ops {
            o.kind = ValueKind::Number;
        }
    }
    Ok(ops)
}

/// The cell a point operand (coordinates `xy`; `p` where it is a reference,
/// not a pair written) is compared by: its
/// coordinate `component` (1-based), or its tail's when `tail` and it has
/// one; None when it has no such coordinate, which compares as the
/// missing value.
fn point_key(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: Option<RefId>,
    xy: &[Port; 2],
    component: &Source,
    tail: bool,
) -> Option<Port> {
    // The reference names the vector's displacement; its tail is the
    // vector's `tail`.
    // An entry of a list of vectors written in it: that vector's.
    let tail_of = tail
        .then(|| {
            let p = p?;
            ctx.ref_of_elem(p)
                .or_else(|| ctx.entry_element(p, ComponentType::Vector))
        })
        .flatten()
        .and_then(|v| ctx.ref_prop(v, "tail"));
    let mut coord = |j: usize| match tail_of {
        Some(t) => wiring.hidden(Source::coord(t, j)),
        None => xy[j],
    };
    // An integer, as the current core's: the nearest.
    match component.literal().map(f64::round) {
        Some(1.0) => Some(coord(0)),
        Some(2.0) => Some(coord(1)),
        Some(_) => None,
        // Read as the document runs: the coordinate it names, the
        // missing value for any other number.
        None => {
            let (x, y) = (coord(0), coord(1));
            let c = wiring.hidden(component.clone());
            Some(wiring.hidden(Source::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![c, x, y],
            )))
        }
    }
}

/// The cell operand `e`, of kind `kind`, is compared by under `sortByProp="name"`: its
/// prop of that name when it names an element that has one cell so
/// called, else the missing value. An entry of a list has its value, or a
/// point's coordinates; by another prop it is refused, not left as it was
/// written.
fn prop_key(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    e: &ListEntry,
    kind: Option<ValueKind>,
    name: &str,
) -> Result<Port> {
    let missing = |wiring: &mut ElemWiring| Ok(wiring.hidden(Source::constant(NO_VALUE)));
    let ListEntry::Ref(p) = *e else {
        return missing(wiring);
    };
    // What a conditional holds, kept whole, has its cases' props.
    let held = || kind.is_none().then_some(p);
    if let Some(v) = ctx.ref_of_elem(p).or_else(held) {
        return match ctx.ref_prop(v, name) {
            // A point that is a blank, of an empty input, is one coordinate
            // (#3444).
            Some(q)
                if ctx.ref_cells(q) == Some(1)
                    && kind == Some(ValueKind::Point)
                    && name.eq_ignore_ascii_case("numDimensions") =>
            {
                let dims = wiring.hidden(Source::reference(q));
                Ok(wiring.hidden(Source::op(
                    OpSpec::NanTo,
                    vec![Arg::Own(dims), Arg::Const(1.0)],
                )))
            }
            Some(q) if ctx.ref_cells(q) == Some(1) => Ok(wiring.hidden(Source::reference(q))),
            _ => missing(wiring),
        };
    }
    let Some((kind, ty)) = kind.and_then(|k| Some((k, component_of(k)?))) else {
        return missing(wiring);
    };
    let is = |prop: &str| prop.eq_ignore_ascii_case(name);
    if kind == ValueKind::Point
        && let Some(j) = ["x", "y"].iter().position(|c| is(c))
    {
        return Ok(wiring.hidden(Source::coord(p, j)));
    }
    if kind == ValueKind::Number && is("value") {
        return Ok(wiring.hidden(Source::reference(p)));
    }
    if kind == ValueKind::Math
        && is("number")
        && let Some(id) = ctx.entry_math(e)
    {
        let m = wiring.hidden(Source::sym_expr(id, Post::None));
        return Ok(wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![m])));
    }
    if ty.prop_defs().iter().any(|d| is(d.name)) {
        return Err(Error::Unsupported(format!(
            "a <{}> of the entries of a list of <{}>s by `sortByProp=\"{name}\"`",
            ctx.component_type().tag(),
            ty.tag()
        )));
    }
    missing(wiring)
}

/// The component an entry of kind `kind` of a list is.
fn component_of(kind: ValueKind) -> Option<ComponentType> {
    Some(match kind {
        ValueKind::Number => ComponentType::Number,
        ValueKind::Math => ComponentType::Math,
        ValueKind::Text => ComponentType::Text,
        ValueKind::Boolean => ComponentType::Boolean,
        ValueKind::Point => ComponentType::Point,
        _ => return None,
    })
}

/// `doenet-w0197` for `sortByProp="name"` naming `value` in another
/// letter case, of entries sorted by their values anyway (#5344).
fn value_in_another_case(ctx: &mut PlanCtx<'_, '_>, name: &str) {
    case_warning(ctx, "value", name);
}

/// `doenet-w0197`, a warning at `sortByProp="name"`, when it names a prop
/// of an operand only in another letter case (`X` for `x`): applied for
/// now, as a `type` written so is (TYPES-2.5, #5344).
fn prop_in_another_case(ctx: &mut PlanCtx<'_, '_>, ops: &[Operand], name: &str) {
    let mut found = None;
    for o in ops {
        let elem = match o.entry {
            ListEntry::Ref(p) => ctx.ref_of_elem(p),
            _ => None,
        };
        let ty = match (elem, o.kind) {
            (Some(q), _) => ctx.ref_elem_type(q),
            (None, kind) => component_of(kind),
        };
        let Some(ty) = ty else { continue };
        let defs = ty.prop_defs();
        if defs.iter().any(|d| d.name == name) {
            return;
        }
        if found.is_none() {
            found = defs
                .iter()
                .find(|d| d.name.eq_ignore_ascii_case(name))
                .map(|d| d.name);
        }
    }
    let Some(canon) = found else { return };
    case_warning(ctx, canon, name);
}

/// The warning that `sortByProp="name"` is `canon` written in another
/// letter case, applied for now (`doenet-w0197`, TYPES-2.5).
fn case_warning(ctx: &mut PlanCtx<'_, '_>, canon: &str, name: &str) {
    let tag = ctx.component_type().tag();
    ctx.warn_at_attribute(
        "sortByProp",
        "doenet-w0197",
        &format!(
            "Names are case-sensitive: write `sortByProp=\"{canon}\"`, not `sortByProp=\"{name}\"`, on a `<{tag}>`. It is applied for now, but will be an error in a later release."
        ),
        &[
            ("kind", "value".to_string()),
            ("attribute", "sortByProp".to_string()),
            ("suggestion", canon.to_string()),
            ("value", name.to_string()),
            ("componentType", tag.to_string()),
        ],
    );
}

/// `doenet-w0198`, an error at `sortByProp="name"` (DIAGNOSTICS-2.7), when
/// no operand has a prop so called: they keep the order written. An operand
/// that is an entry has the props of its kind's component; one whose
/// component isn't known is taken to have it. Whether it said anything.
fn prop_names_nothing(ctx: &mut PlanCtx<'_, '_>, ops: &[Operand], name: &str) -> bool {
    let (mut first, mut some) = (None, false);
    for o in ops {
        let elem = match o.entry {
            ListEntry::Ref(p) => ctx.ref_of_elem(p),
            _ => None,
        };
        let ty = match (elem, o.kind) {
            (Some(q), _) => ctx.ref_elem_type(q),
            (None, kind) => component_of(kind),
        };
        let has = match (elem, ty) {
            (_, None) => true,
            (Some(q), _) => ctx.ref_prop(q, name).is_some(),
            (None, Some(ty)) => ty
                .prop_defs()
                .iter()
                .any(|d| d.name.eq_ignore_ascii_case(name)),
        };
        some |= has;
        if !has {
            first = first.or(ty);
        }
    }
    let Some(item) = first else { return false };
    if !some {
        names_no_prop(ctx, item, name);
        return true;
    }
    // One that only some of the items have orders none of them, which the
    // others still make sense of: a warning (sort.objects, #5855).
    let (message, args) = no_prop_of(ctx, item, name);
    ctx.warn_at_attribute("sortByProp", "doenet-w0198", &message, &args);
    true
}

/// Whether a component of type `ty` has a prop `name`, in any letter case.
fn has_prop(ty: ComponentType, name: &str) -> bool {
    ty.resolve_prop(name).is_some()
        || (ty.prop_defs().iter().map(|d| d.name))
            .chain(ty.def().combined_props.iter().map(|(n, _)| *n))
            .chain(ty.alternate_names().map(|(n, _)| n))
            .any(|n| n.eq_ignore_ascii_case(name))
}

/// The error at `sortByProp="name"` that a `<item>` has no such property.
fn names_no_prop(ctx: &mut PlanCtx<'_, '_>, item: ComponentType, name: &str) {
    let (message, args) = no_prop_of(ctx, item, name);
    ctx.unusable_parameters("doenet-w0198", Some("sortByProp"), &message, &args);
}

/// The message and values of `doenet-w0198`, for a `<item>`.
fn no_prop_of(
    ctx: &PlanCtx<'_, '_>,
    item: ComponentType,
    name: &str,
) -> (String, [(&'static str, String); 4]) {
    let (component, item) = (ctx.component_type().tag(), item.tag());
    (
        format!(
            "`sortByProp=\"{name}\"` names no property of a `<{item}>`, so the `<{component}>` can't compare its items by it."
        ),
        [
            ("component", component.to_string()),
            ("property", name.to_string()),
            ("item", item.to_string()),
            ("hasSuggestion", "false".to_string()),
        ],
    )
}

/// A port per operand, holding the kind `mode` reads: a piece of text a
/// given value a write may change (a number, an expression as written,
/// a boolean or a string, as `mode` reads it), a reference its alias,
/// made a math cell in math mode and its text in text mode when it is not
/// already one; a number is kept a number in text mode when
/// `raw_numbers`, for an operator that tells a malformed number from the
/// text `NaN` (`<tally>`).
pub(crate) fn operand_ports(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    ops: &[Operand],
    mode: Mode,
    raw_numbers: bool,
) -> Result<Vec<Port>> {
    operand_ports_read(ctx, wiring, ops, mode, raw_numbers, None)
}

/// [`operand_ports`], the text of those that are maths read as `opts` say.
pub(crate) fn operand_ports_read(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    ops: &[Operand],
    mode: Mode,
    raw_numbers: bool,
    opts: Option<&crate::sym::ParseOpts>,
) -> Result<Vec<Port>> {
    let mut ports = Vec::with_capacity(ops.len());
    // A piece read as math that doesn't parse is a blank, with the warning
    // the same text gives in a `<math>`, at the tag holding it (TYPES-2.6,
    // VALUES-1.2, #4616): once, for the first.
    let mut bad = None;
    for o in ops {
        let (e, kind) = (o.entry.clone(), o.kind);
        let port = match e {
            ListEntry::Text(k, text) => {
                let id = GivenId::Children(k);
                if matches!(mode, Mode::Number | Mode::Math) {
                    ctx.warn_of_half_expression(&text);
                }
                let wire = match mode {
                    Mode::Text => Wire::given_text(id, ctx.intern(text.trim())),
                    Mode::Math => {
                        let mut engine = crate::sym::Engine::new();
                        let parsed = engine.parse_tree_as(text.trim(), opts);
                        // Unbalanced brackets are said once, by
                        // `doenet-i0058` (LISTS-1.6).
                        let opens = text
                            .chars()
                            .filter(|c| matches!(c, '(' | '[' | '{'))
                            .count();
                        let closes = text
                            .chars()
                            .filter(|c| matches!(c, ')' | ']' | '}'))
                            .count();
                        if let Err(reason) = &parsed
                            && bad.is_none()
                            && opens == closes
                        {
                            bad = Some(Error::BadMath {
                                text: text.trim().to_string(),
                                reason: reason.clone(),
                            });
                        }
                        Wire::given_math(id, parsed.ok())
                    }
                    Mode::Boolean => {
                        let v = crate::components::values::text_as_boolean(ctx, &text);
                        Wire::given(id, f64::from(u8::from(v)))
                    }
                    Mode::Number | Mode::Point => match text.parse::<f64>() {
                        Ok(v) if !text.contains(['e', 'E', 'x', 'X', 'b', 'B', 'n', 'N']) => {
                            Wire::given(id, v)
                        }
                        // Math that is a number (`1/2`, `pi`), or none.
                        _ => match ctx.entry_math(&ListEntry::Text(k, text.clone())) {
                            Some(expr) => Source::math(expr).into(),
                            None => Wire::given(id, NO_VALUE),
                        },
                    },
                };
                wiring.hidden_wire(wire)
            }
            ListEntry::Math(id) => {
                if let Some(opts) = opts {
                    ctx.read_as(id, opts.clone());
                }
                let m = wiring.hidden(Source::sym_expr(id, Post::None));
                match mode {
                    Mode::Text => wiring.hidden(Source::computed(text_of(false), vec![m])),
                    // A formula among numbers is the number it evaluates
                    // to (`2$x` under `type="number"`, #5690).
                    Mode::Number => {
                        wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![m]))
                    }
                    _ => m,
                }
            }
            ListEntry::Ref(_) => match (mode, kind) {
                // A number among maths: the number as math, which a write
                // through the entry writes back as the number it evaluates
                // to (LISTS-1.2, #3859).
                (Mode::Math, ValueKind::Number) => {
                    let p = operands(ctx, wiring, vec![e], super::PieceKind::Number, false)?[0];
                    wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::NumberAsMath {
                            writes: true,
                            symbolic: false,
                        }),
                        vec![p],
                    ))
                }
                (Mode::Math, _) => {
                    let id = ctx.entry_math(&e).expect("a reference is math");
                    wiring.hidden(Source::sym_expr(id, Post::None))
                }
                (Mode::Text, ValueKind::Math) => {
                    let id = ctx.entry_math(&e).expect("a reference is math");
                    let m = wiring.hidden(Source::sym_expr(id, Post::None));
                    wiring.hidden(Source::computed(text_of(false), vec![m]))
                }
                (Mode::Text, ValueKind::Number) if raw_numbers => {
                    operands(ctx, wiring, vec![e], super::PieceKind::Number, false)?[0]
                }
                (Mode::Text, ValueKind::Number) => {
                    let p = operands(ctx, wiring, vec![e], super::PieceKind::Number, false)?[0];
                    wiring.hidden(Source::computed(text_of(false), vec![p]))
                }
                // `true` or `false`: a text, though no number.
                (Mode::Text, ValueKind::Boolean) => {
                    let ListEntry::Ref(p) = e else {
                        unreachable!("matched as a reference")
                    };
                    let b = wiring.hidden(Source::reference(p));
                    wiring.hidden(Source::computed(text_of(true), vec![b]))
                }
                (Mode::Boolean, _) => {
                    operands(ctx, wiring, vec![e], super::PieceKind::Boolean, false)?[0]
                }
                // The text itself, a handle.
                (Mode::Text, ValueKind::Text) => {
                    let ListEntry::Ref(p) = e else {
                        unreachable!("matched as a reference")
                    };
                    wiring.hidden(Source::reference(p))
                }
                _ => operands(ctx, wiring, vec![e], super::PieceKind::Number, false)?[0],
            },
        };
        ports.push(port);
    }
    if let Some(error) = bad {
        ctx.warn_with(error.code(), &error.to_string(), &error.args());
    }
    Ok(ports)
}

/// A value's text, made in the tick (ADR 0053): a join of one, `true` or
/// `false` for a boolean.
fn text_of(booleans: bool) -> OpSpec {
    OpSpec::Sym(SymKind::Join {
        n: 1,
        kinds: 0,
        booleans,
        writes: false,
    })
}

/// What decides the order a shuffle draws: how many operands there are,
/// which the children give, and how bare text splits into them.
const SHUFFLE_DRAW: DrawOn = DrawOn {
    attrs: &[attr::r#type],
    children: true,
    resample: None,
};

/// A number drawn for each of a live shuffle's `n` operands, by which they
/// are ordered: of the `cap` items of each collection, which start at
/// `starts`, and of the operands beside them. An item's number depends on
/// its collection and its place there, not on `cap`: the document compiled
/// to read more items orders those it had alike (#3847).
fn live_draws(wiring: &mut ElemWiring, n: usize, cap: usize, starts: &[usize]) -> Vec<Port> {
    let bounds = [0.0, 1.0].map(|v| wiring.hidden(Source::constant(v)));
    let stream = |wiring: &mut ElemWiring, seed: Port, n: usize| {
        let op = VecOp::Draws {
            dist: crate::program::Dist::Uniform,
            n: byte(n),
            n_exclude: 0,
            counted: false,
        };
        wiring.hidden_vector(op, vec![seed, bounds[0], bounds[1]])
    };
    let draw = wiring.draw(SHUFFLE_DRAW);
    // A seed for each collection and one for what is beside them, none of
    // them the draw, which is the first of its own stream.
    let seeds = stream(wiring, draw, starts.len() + 2);
    let beside = n - starts.len() * cap;
    let mut others = match beside {
        0 => Vec::new(),
        _ => stream(wiring, seeds[1], beside),
    }
    .into_iter();
    let mut out = Vec::with_capacity(n);
    for (&at, &seed) in starts.iter().zip(&seeds[2..]) {
        out.extend(others.by_ref().take(at - out.len()));
        out.extend(stream(wiring, seed, cap));
    }
    out.extend(others);
    out
}

/// The order port: a hidden port per position, holding the 1-based
/// operand that comes there. A sort compares the operands' keys; a
/// shuffle shuffles the positions by a draw, a scope constant.
fn order_ports(wiring: &mut ElemWiring, drawn: bool, keys: &[Port]) -> Vec<Port> {
    let n = keys.len();
    let spec = if drawn {
        let draw = wiring.draw(SHUFFLE_DRAW);
        let mut args = vec![draw];
        args.extend((1..=n).map(|k| wiring.hidden(Source::constant(k as f64))));
        let head = wiring.hidden(Source::computed(
            OpSpec::Vec(VecOp::Shuffle { n: byte(n) }),
            args,
        ));
        return wiring.outputs(head, n);
    } else {
        OpSpec::Sym(SymKind::Order {
            n: byte(n),
            kinds: 0,
        })
    };
    let head = wiring.hidden(Source::computed(spec, keys.to_vec()));
    wiring.outputs(head, n)
}

/// A sort's order, held where it was while a reader drags (#4314): each
/// position shows its `pinnedOrder` while `dragPin` is set, else the order
/// the operands compare to. The document sets the pin as a drag opens,
/// with the order shown then, and clears it as the drag ends
/// (`Document::pin_sorts`), so one drag of a sorted point past its
/// neighbor keeps moving the point it started on. One that never `holds`
/// needs none: a shuffle's, drawn at load, and a sort's of literals alone.
fn held_while_dragged(wiring: &mut ElemWiring, order: Vec<Port>, holds: bool) -> Vec<Port> {
    if !holds {
        let positions = (1..=order.len())
            .map(|k| Wire::constant(k as f64))
            .collect();
        wiring.set_sequence("pinnedOrder", positions);
        return order;
    }
    let n = order.len() as u32;
    wiring.set_sequence(
        "pinnedOrder",
        (0..n)
            .map(|k| Wire::given(GivenId::ParamAt(param::PINNED_ORDER, k), f64::from(k + 1)))
            .collect(),
    );
    let pinned = wiring.sequence_ports("pinnedOrder");
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, Props::PORTS.dragPin, 1.0));
    (order.iter().zip(pinned))
        .map(|(&computed, held)| {
            wiring.hidden(Source::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![pick, computed, held],
            ))
        })
        .collect()
}

/// A sort's `dragPin`, which the document sets while a reader drags, where
/// its order `holds`; else 0 always.
fn drag_pin(holds: bool) -> Wire {
    if holds {
        Wire::given(GivenId::Param(param::DRAG_PIN), 0.0)
    } else {
        Wire::constant(0.0)
    }
}

/// Whether a sort's order can change while a reader drags, so a drag holds
/// it: a shuffle's never does, nor a sort's of literal text alone.
fn holds_through_drags(drawn: bool, children: &[ListPiece]) -> bool {
    !drawn && children.iter().any(|p| !matches!(p, ListPiece::Text(_)))
}

/// Whether `text` is a number written as a decimal (`3`, `-0.5`), which a
/// piece read as a number keeps as it is (`1/2`, `pi` and `1e3` are
/// maths).
pub(crate) fn decimal(text: &str) -> bool {
    let text = text.trim();
    text.parse::<f64>().is_ok() && !text.contains(['e', 'E', 'x', 'X', 'b', 'B', 'n', 'N'])
}

/// The number a piece of bare text is to the engine, when it is a real
/// one (`2`, `1/2`, `pi`, `nCr(4,2)`), as the current core's
/// `tokenIsRealNumber` decides.
pub(crate) fn real_number(text: &str) -> Option<f64> {
    let mut engine = crate::sym::Engine::new();
    let h = engine.parse(text.trim()).ok()?;
    let v = engine.evaluate(h, None);
    (!v.is_nan()).then_some(v)
}

#[cfg(test)]
#[path = "sort.spec.rs"]
mod spec;
