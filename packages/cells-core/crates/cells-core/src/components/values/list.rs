//! `<list>`: the one tag for a list of values (LISTS-1.8, the list
//! plan, step 1). Its entry type is decided at load: from a literal
//! `type`, else from the components in it and what its references name,
//! else math; outlining then makes it the typed list of that type
//! ([`settled`]), so a `<list>` does all a typed list does.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{OpSpec, SymKind};

component! {
    /// `<list>`: settled by outlining as the typed list of its entry type
    /// ([`settled`]); never planned as itself.
    tags: ["list"],
    flags: [copyable],
    settle: ListByEntry(settled),
    // Whether a renderer shows the entries separated by commas, as every
    // list it may settle as reads.
    presentation { asList }
    attributes {
        // The entry type, a literal tag name (TYPES-2.5).
        r#type: Text,
        maxNumber: Literal(f64::INFINITY),
        // Its own property, as the typed list it settles as reads it
        // (LISTS-2.3).
        unordered: On,
    }
    children: List,
    planner: Plan(plan),
}

/// A `<list>` is always settled as a typed list before planning.
fn plan(_: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    Err(Error::Internal("a <list> left unsettled".into()))
}

/// The entry types `type` takes (LISTS-2.8), each with the
/// typed list it makes; `None` for a type the core has no list of yet.
const TYPES: [(&str, Option<ComponentType>); 7] = [
    ("math", Some(ComponentType::MathList)),
    ("number", Some(ComponentType::NumberList)),
    ("text", Some(ComponentType::TextList)),
    ("boolean", Some(ComponentType::BooleanList)),
    ("point", Some(ComponentType::PointList)),
    ("vector", Some(ComponentType::VectorList)),
    ("interval", Some(ComponentType::IntervalList)),
];

/// Whether a list of type `ty` holds the entries written in it, each
/// keeping its source's `hide` (a typed list, capped or not), rather than
/// entries its operator computes (#4378).
pub(crate) fn holds_sources(ty: ComponentType) -> bool {
    use crate::components::Role;
    TYPES.iter().any(|&(_, t)| t == Some(ty))
        || capped_of(ty).is_some()
        || [
            Role::CappedNumberValues,
            Role::CappedMathValues,
            Role::CappedTextValues,
            Role::CappedBooleanValues,
        ]
        .into_iter()
        .any(|r| r.ty() == ty)
}

/// The tags `<list>` replaced (LISTS-1.8), each with the
/// `<list>` an author writes instead.
const RETIRED: [(&str, &str); 7] = [
    ("mathList", "<list>"),
    ("tupleList", "<list>"),
    ("numberList", "<list type=\"number\">"),
    ("textList", "<list type=\"text\">"),
    ("booleanList", "<list type=\"boolean\">"),
    ("pointList", "<list type=\"point\">"),
    ("intervalList", "<list type=\"interval\">"),
];

/// What an author writes for `tag`, a tag this core retired: a typed
/// list's, which `<list>` replaced (LISTS-1.8), or `<asList>`, which
/// `<group displayWithCommas>` replaced (LISTS-1.1).
pub(crate) fn retired(tag: &str) -> Option<&'static str> {
    RETIRED
        .iter()
        .chain([&crate::components::containers::group::RETIRED])
        .find(|(t, _)| *t == tag)
        .map(|&(_, w)| w)
}

/// Whether `tag`, in any case, is a typed list's that `<list>` replaced.
pub(crate) fn was_typed_list(tag: &str) -> bool {
    RETIRED.iter().any(|(t, _)| t.eq_ignore_ascii_case(tag))
}

/// Whether a child of tag `tag` written directly in a `<list>` is left
/// out, with `doenet-w0212`: an `<li>`, which belongs in a `<ul>` or an
/// `<ol>` (LISTS-1.8).
pub(crate) fn leaves_out(tag: &str) -> bool {
    tag == "li"
}

/// The tag of the value that references written side by side in an element
/// of tag `tag`, a list or an operator of the `type` written, are together
/// (LISTS-1.6): texts are the one text they join as, and booleans one
/// `<boolean>`, which can't read them. In maths and numbers they are a
/// product, a value of its own only where one is a call (`$$f(1)$x`).
/// `None` where they are of another type, or the tag takes no such list.
pub(crate) fn joined_as(tag: &str, written: Option<&str>) -> Option<&'static str> {
    let ty = ComponentType::from_tag(tag)?;
    if !is_list(ty) && !ty.joins_references() {
        return None;
    }
    let entry = match tag {
        "textList" => "text",
        "booleanList" => "boolean",
        _ if ty.def().flags.compares_nothing => "boolean",
        "numberList" => "number",
        _ => written.unwrap_or("math"),
    };
    ["text", "boolean", "math", "number"]
        .into_iter()
        .find(|t| entry.trim().eq_ignore_ascii_case(t))
}

/// Whether elements of type `ty` are `<list>`s, whose children
/// [`leaves_out`] says.
pub(crate) fn is_list(ty: ComponentType) -> bool {
    matches!(
        ty.def().settle,
        Some(crate::components::Settle::ListByEntry(_))
    )
}

/// Whether `ty` is a typed list a `<list>` is settled as.
pub(crate) fn is_settled_list(ty: ComponentType) -> bool {
    TYPES.iter().any(|&(_, t)| t == Some(ty))
}

/// Whether `ty` is a typed list to an author, laid out any way: of a count
/// the DoenetML gives, or only the run.
pub(crate) fn is_typed_list(ty: ComponentType) -> bool {
    // Itself, or laid out otherwise ([`laid_out_otherwise`]): the same tag.
    let tag = ty.def().tags.first();
    tag.is_some()
        && (TYPES.iter())
            .filter_map(|&(_, t)| t)
            .any(|listed| listed == ty || listed.def().tags.first() == tag)
}

/// Whether `name`, read on a list, names nothing (LISTS-2.3): the list's
/// text, which is its entries' and not its own, and the older names of its
/// count, `numComponents`, `numValues`, `numPoints` and `numVectors`
/// (#5256), for which `numItems` is written. The core reads them by
/// position.
pub(crate) fn names_nothing(name: &str) -> bool {
    matches!(
        name,
        "text" | "numComponents" | "numValues" | "numPoints" | "numVectors"
    )
}

/// A list's entries as one value (ACTIONS-1.4): a hidden port per entry and the
/// tuple of them, or with `list` the list of them, whose inverse writes
/// each entry a value of as many entries changes, through what the entry
/// reads, and none for a value of another count, which the entries can't
/// take (ACTIONS-1.4).
pub(crate) fn entries_op(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entries: &[ListEntry],
    list: bool,
) -> Result<Wire> {
    let n = u8::try_from(entries.len())
        .map_err(|_| Error::Unsupported("a list of more than 255 entries set as a whole".into()))?;
    let ports = entry_ports(ctx, wiring, entries)?;
    let kind = if list {
        SymKind::ListOf { n, kinds: 0 }
    } else {
        SymKind::Tuple { n, kinds: 0 }
    };
    Ok(Wire::computed(OpSpec::Sym(kind), ports))
}

/// A list input's binding to the entries `entries` (INTERACTION-1.7): the
/// list of them, an entry that holds a list (another list input,
/// `<list>1 $mi</list>`) its items, which an entry of as many as they
/// hold writes each, and each list its items (#4106).
pub(crate) fn entries_joined_op(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entries: &[ListEntry],
) -> Result<Wire> {
    let n = u8::try_from(entries.len())
        .map_err(|_| Error::Unsupported("a list of more than 255 entries set as a whole".into()))?;
    let mut lists = 0u64;
    for (k, entry) in entries.iter().enumerate() {
        if k < 64
            && matches!(entry, ListEntry::Ref(_))
            && ctx.entry_kind(entry) == Some(ValueKind::Math)
        {
            lists |= 1 << k;
        }
    }
    let ports = entry_ports(ctx, wiring, entries)?;
    Ok(Wire::computed(
        OpSpec::Sym(SymKind::ListJoin {
            n,
            lists,
            kinds: 0,
            writes: true,
        }),
        ports,
    ))
}

/// A part of a list joined as [`joined_op`] joins them.
pub(crate) enum Joined {
    /// One entry.
    Entry(ListEntry),
    /// One entry, a given value a write sets.
    Given(Wire),
    /// A value whose items, where it is a list, join: a list over a value.
    Value(Source),
}

/// The list of `parts`, a list among them its items (ADR 0041 decision
/// 5's `mergeMathLists`): a list target's new value of text and
/// references, `$l 4`, whose count follows `$l`'s (ACTIONS-1.4). With
/// `writes`, run backward at the count it holds (#4106).
pub(crate) fn joined_op(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    parts: Vec<Joined>,
    writes: bool,
) -> Result<Wire> {
    let n = u8::try_from(parts.len())
        .map_err(|_| Error::Unsupported("a list of more than 255 entries set as a whole".into()))?;
    let mut ports = Vec::with_capacity(parts.len());
    let mut lists = 0u64;
    for (k, part) in parts.into_iter().enumerate() {
        match part {
            Joined::Entry(entry) => ports.extend(entry_ports(ctx, wiring, &[entry])?),
            Joined::Given(wire) => ports.push(wiring.hidden_wire(wire)),
            Joined::Value(source) => {
                if k >= 64 {
                    return Err(Error::Unsupported(
                        "a list's new value joining a list past its 64th part".into(),
                    ));
                }
                lists |= 1 << k;
                ports.push(wiring.hidden(source));
            }
        }
    }
    Ok(Wire::computed(
        OpSpec::Sym(SymKind::ListJoin {
            n,
            lists,
            kinds: 0,
            writes,
        }),
        ports,
    ))
}

/// A hidden port per entry of `entries`, holding its value: an entry that
/// holds math its expression, which a write through it writes.
pub(crate) fn entry_ports(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entries: &[ListEntry],
) -> Result<Vec<Port>> {
    let mut ports = Vec::with_capacity(entries.len());
    for entry in entries {
        let source = match entry {
            // An entry that holds math: its expression, which a write
            // through it writes, as a bound math input's (a symbolic
            // `<math>`'s value is no number).
            // A math the build lowers to numbers (ADR 0005), as written,
            // which a write through it writes as its number.
            ListEntry::Ref(q) if ctx.entry_kind(entry) == Some(ValueKind::Math) => {
                if let Some(source) = ctx.lowered_math(*q) {
                    ports.push(wiring.hidden(source));
                    continue;
                }
                if ctx.is_what_a_case_shows(*q) {
                    let math = super::math_of_case(ctx, wiring, *q);
                    ports.push(wiring.hidden(math));
                    continue;
                }
                // An iteration's value (`$v`) may be a number, which has no
                // expression of its own.
                if ctx.ref_elem_type(*q) == Some(ComponentType::MathValue)
                    && let Some(id) = ctx.entry_math(entry)
                {
                    ports.push(wiring.hidden(Source::sym_expr(id, crate::program::Post::None)));
                    continue;
                }
                // As a bound math input reads it: the referent's expression,
                // a lowered math's number as math (#4324).
                match ctx.operand_expr(&Source::reference(*q)) {
                    // One that is a number (a circle's radius, the maths of a
                    // conditional's cases all lowered) has no expression
                    // where nothing makes it symbolic.
                    Some(id) if ctx.expr_is_numeric(id) => {
                        let expr = Source::Flow(Flow::MathHandle(id, crate::program::Post::None));
                        let expr = wiring.hidden(expr);
                        let number = wiring.hidden(Source::reference(*q));
                        Source::held_of(expr, number)
                    }
                    Some(id) => Source::Flow(Flow::MathHandle(id, crate::program::Post::None)),
                    None => return Err(Error::Unsupported("an entry that is no value".into())),
                }
            }
            // A text is the expression it writes (REFERENCES-2.2).
            ListEntry::Ref(q) if ctx.entry_kind(entry) == Some(ValueKind::Text) => {
                let text = wiring.hidden(Source::reference(*q));
                Source::computed(OpSpec::Sym(ctx.read_text_as_written(*q)), vec![text])
            }
            // A point, two cells: the tuple of them (ADR 0089), which a write
            // writes coordinate by coordinate.
            ListEntry::Ref(q) if ctx.entry_kind(entry) == Some(ValueKind::Point) => {
                match ctx.operand_expr(&Source::reference(*q)) {
                    Some(id) => Source::Flow(Flow::MathHandle(id, crate::program::Post::None)),
                    None => return Err(Error::Unsupported("an entry that is no value".into())),
                }
            }
            // A boolean is no number (VALUES-1.4).
            ListEntry::Ref(q) if ctx.entry_kind(entry) == Some(ValueKind::Boolean) => {
                let message = ctx.boolean_as_number(*q);
                ctx.type_mix(Some(*q), &message)
            }
            // A point is its coordinates, a tuple.
            ListEntry::Ref(_)
                if ctx.entry_kind(entry) == Some(ValueKind::Point)
                    && let Some(id) = ctx.entry_math(entry) =>
            {
                Source::Flow(Flow::MathEntry(id))
            }
            ListEntry::Ref(q) => Source::reference(*q),
            other => {
                let id = ctx
                    .entry_math(other)
                    .ok_or_else(|| Error::Unsupported("an entry that is no value".into()))?;
                // Lowered where numeric, else a math cell, as a `<math>`'s
                // entries are (ADR 0064 §1).
                match ctx.plan_expr(id) {
                    Source::Flow(Flow::Math(id)) => Source::Flow(Flow::MathEntry(id)),
                    planned => planned,
                }
            }
        };
        ports.push(wiring.hidden(source));
    }
    Ok(ports)
}

/// What a `<list>` settles as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Settled {
    /// The typed list it is.
    pub ty: ComponentType,
    /// What the items of a list of components are, where they tell it.
    pub item: Option<ComponentType>,
    /// A `type` written in another letter case (`Text`), applied: the
    /// type it names, and the `type` as written.
    pub case_warning: Option<(String, String)>,
    /// A `type` naming no type of list (`doenet-e0099`), ignored.
    pub unknown_type: Option<String>,
}

/// The typed list a `<list>` is: the one its literal `type` names (in
/// any letter case), else the one for the type its items share (`items`,
/// each item's author type: an element's, or what a reference names),
/// else a math list. Items of no shared type are `doenet-e0076`.
pub(crate) fn settled(written: Option<&str>, items: &[ComponentType]) -> Result<Settled> {
    let mut out = Settled {
        ty: ComponentType::MathList,
        item: None,
        case_warning: None,
        unknown_type: None,
    };
    if let Some(w) = written.map(str::trim) {
        match TYPES.iter().find(|(t, _)| t.eq_ignore_ascii_case(w)) {
            Some((t, ty)) => {
                if *t != w {
                    out.case_warning = Some(((*t).to_string(), w.to_string()));
                }
                out.ty = ty.ok_or_else(|| Error::Unsupported(format!("a <list type=\"{t}\">")))?;
                return Ok(out);
            }
            // `content` (LISTS-2.8): a list of components of any kind,
            // each its own item, shown one after another.
            None if w.eq_ignore_ascii_case("content") => {
                if w != "content" {
                    out.case_warning = Some(("content".into(), w.to_string()));
                }
                if let Some(&other) = items.iter().find(|&&i| !is_content(i)) {
                    return Err(Error::ListKindsMix {
                        tag: "list".into(),
                        kinds: format!("content, {}", other.tag()),
                        args: Box::new(crate::diagnostics::list_mix_args(
                            "list",
                            true,
                            "content",
                            other.tag(),
                        )),
                    });
                }
                out.ty = ComponentType::ItemList;
                out.item = items.first().copied();
                return Ok(out);
            }
            // Any other tag of an object (LISTS-2.8): a list of those
            // components; its items must be of it.
            None => match object_named(w) {
                Some((tag, ty)) => {
                    if tag != w {
                        out.case_warning = Some((tag.to_string(), w.to_string()));
                    }
                    if let Some(&other) = items
                        .iter()
                        .find(|&&i| !crate::components::types::is_a(i, ty))
                    {
                        return Err(Error::ListKindsMix {
                            tag: "list".into(),
                            kinds: format!("{}, {}", ty.tag(), other.tag()),
                            args: Box::new(crate::diagnostics::list_mix_args(
                                "list",
                                true,
                                tag,
                                other.tag(),
                            )),
                        });
                    }
                    out.ty = ComponentType::ItemList;
                    out.item = Some(ty);
                    return Ok(out);
                }
                None => out.unknown_type = Some(w.to_string()),
            },
        }
    }
    if items.is_empty() {
        return Ok(out);
    }
    // A composite of several written as an item (a `<group>`) is kept
    // whole: content, as a `<p>` is (LISTS-1.8).
    let items: Vec<ComponentType> = items
        .iter()
        .map(|&t| match t.type_decl() {
            crate::components::TypeDecl::ByElement => ComponentType::ItemList,
            _ => t,
        })
        .collect();
    let items = &items[..];
    // A matrix is an object, not a value, though its value is a math
    // (LISTS-2.5): beside a number or a math it is a mix (#5151).
    let matrix = |t: ComponentType| listed_as_object(t);
    if let (Some(&m), Some(&other)) = (
        items.iter().find(|&&t| matrix(t)),
        items.iter().find(|&&t| !matrix(t)),
    ) {
        let (first, second) =
            match items.iter().position(|&t| t == m) < items.iter().position(|&t| t == other) {
                true => (m, other),
                false => (other, m),
            };
        return Err(Error::ListKindsMix {
            tag: "list".into(),
            kinds: format!("{}, {}", first.tag(), second.tag()),
            args: Box::new(crate::diagnostics::list_mix_args(
                "list",
                false,
                first.tag(),
                second.tag(),
            )),
        });
    }
    // A `<latex>` is a text, its LaTeX, whatever math it writes (#5594).
    let of = |&t: &ComponentType| match is_a_text(t) {
        true => ComponentType::Text,
        false => t,
    };
    let joined: Vec<ComponentType> = items.iter().map(of).collect();
    let entry = crate::components::types::join(&joined).ok_or_else(|| {
        let mut tags: Vec<&str> = items.iter().map(|t| t.tag()).collect();
        tags.dedup();
        // The first two types, in the order written.
        let second = tags.iter().find(|&&t| t != tags[0]).copied();
        let args = match second {
            Some(second) => crate::diagnostics::list_mix_args("list", false, tags[0], second),
            None => Vec::new(),
        };
        Error::ListKindsMix {
            tag: "list".into(),
            kinds: tags.join(", "),
            args: Box::new(args),
        }
    })?;
    // Items of a type with no typed list (objects, content) make a list
    // of those components (LISTS-2.5).
    out.ty = of_entry(entry).unwrap_or(ComponentType::ItemList);
    out.item = (out.ty == ComponentType::ItemList).then_some(entry);
    Ok(out)
}

/// Whether a component of type `ty` is content that has a value to read
/// too (an `<m>`, a `<label>`).
pub(crate) fn content_with_a_value(ty: ComponentType) -> bool {
    (ty.typing()).is_some_and(|t| {
        t.kind == crate::components::types::TypeKind::Content && t.stands_in.is_some()
    })
}

/// Whether a component of type `ty` is a text among a list's items, though
/// it is a math to what reads it: a `<latex>` (LISTS-2.5, #5594).
pub(crate) fn is_a_text(ty: ComponentType) -> bool {
    ty == ComponentType::Latex
}

/// Whether an item of type `ty`, though its value is a math, is an object
/// among a list's items (LISTS-2.5): a `<matrix>`, beside a number or a
/// math a mix (#5151).
pub(crate) fn listed_as_object(ty: ComponentType) -> bool {
    ty == ComponentType::Matrix
}

/// Whether an item of type `ty` is one a list with a written value,
/// point, vector or interval `type` reads as if wrapped in the type's tag
/// (LISTS-2.8): a value (an input or an `<angle>` as its value), a point,
/// a vector or an interval. What the tag makes of it is what the entry is: a blank, with
/// the warning the tag gives, where that is not a value of the type
/// (VALUES-1.4).
fn is_read_as_entry(ty: ComponentType) -> bool {
    use crate::components::types::{StandsIn, is_a};
    use ComponentType as C;
    if let Some(StandsIn::IsItsValue { ty: value, .. }) = ty.typing().and_then(|t| t.stands_in) {
        return is_read_as_entry(value);
    }
    [
        C::Interval,
        C::Math,
        C::Text,
        C::Boolean,
        C::Point,
        C::Vector,
    ]
    .into_iter()
    .any(|c| is_a(ty, c))
}

/// The error of a `<list>` whose literal `type` is `written` for an
/// entry of type `item`, written in it or named by a reference, that the
/// type's tag can't read (LISTS-2.8, `doenet-e0076`), the same either way
/// (VALUES-1.1, #4970). What each tag reads of an object or of content
/// that is not a value:
///
/// - a `<math>`, one with a math to show (a `<line>`'s equation, an
///   `<m>`'s math), an object with a value (a `<function>`'s formula) and
///   one that stands in as another (an `<ion>`, #4654);
/// - a `<number>`, none;
/// - a `<text>`, one with a text to show (a `<label>`, an `<ion>`'s name)
///   and notation (an `<m>`'s text);
/// - a `<boolean>`, any with a value or one to show, false with a warning;
/// - a `<point>`, a `<vector>` or an `<interval>`, an object or notation
///   with no value but one to show (an `<atom>`, an `<m>`, a `<line>`), a
///   blank with a warning (#3263).
///
/// One with nothing to show (a `<circle>`, a `<p>`) is refused by each.
/// `None` where it is read, or where its type is decided by what is in it
/// (a `<sort>`), which the list reads as it plans.
pub(crate) fn refuses(written: &str, item: ComponentType) -> Option<Error> {
    use crate::components::types::{StandsIn, TypeKind};
    let w = written.trim();
    let (t, _) = TYPES.iter().find(|(t, _)| t.eq_ignore_ascii_case(w))?;
    if is_read_as_entry(item) {
        return None;
    }
    let typing = item.typing()?;
    if matches!(typing.stands_in, Some(StandsIn::IsItsValue { .. }))
        || !matches!(typing.kind, TypeKind::Object | TypeKind::Content)
    {
        return None;
    }
    let shows = typing.stands_in.map(StandsIn::ty);
    let object = typing.kind == TypeKind::Object;
    let default = item.def().default_prop;
    let function = crate::components::types::is_a(item, ComponentType::Function);
    let read = match *t {
        "math" => {
            shows == Some(ComponentType::Math)
                || function
                || object && shows == Some(ComponentType::Text)
        }
        "number" => false,
        "text" => {
            shows == Some(ComponentType::Text)
                || !object && shows.is_some()
                || default.is_some_and(|p| {
                    item.prop_type(p) == Some(crate::components::PropType::Is(ComponentType::Text))
                })
        }
        "boolean" => shows.is_some() || function,
        _ => crate::components::values::boolean::valueless(item.tag()) && shows.is_some(),
    };
    (!read).then(|| Error::ListKindsMix {
        tag: "list".into(),
        kinds: format!("{t}, {}", item.tag()),
        args: Box::new(crate::diagnostics::list_mix_args(
            "list",
            true,
            t,
            item.tag(),
        )),
    })
}

/// Whether a component of type `ty` among a list of points or vectors is a
/// point of one coordinate (LISTS-1.2, #4971): one value, a math or a
/// number; as a piece of the list itself (`piece`), a text, a boolean (a
/// blank, warned at), or an input of one or an `<angle>`, which is its
/// value (REFERENCES-2.2), too. A math of several numbers (an interval, a
/// matrix, a subset of the reals) is not one.
pub(crate) fn one_coordinate(ty: ComponentType, piece: bool) -> bool {
    use crate::compile::api::ValueKind;
    let ty = match ty.typing().and_then(|t| t.stands_in) {
        Some(crate::components::types::StandsIn::IsItsValue { ty, .. }) if piece => ty,
        _ => ty,
    };
    if matches!(
        ty,
        ComponentType::Interval | ComponentType::Matrix | ComponentType::SubsetOfReals
    ) {
        return false;
    }
    match crate::components::PropType::Is(ty).value_kind() {
        Some(ValueKind::Math | ValueKind::Number) => true,
        Some(ValueKind::Text | ValueKind::Boolean) => piece,
        _ => false,
    }
}

/// The tag of the object list `own` holds where it reads an object or
/// notation with no value (a `<line>`, an `<atom>`, an `<m>`) as a blank
/// with a warning, as that tag does (#3263): `point`, `vector` or
/// `interval`.
pub(crate) fn blanks_valueless(own: ComponentType) -> Option<&'static str> {
    use crate::components::TypeDecl;
    // A list over a value is the list it presents (#4971).
    let decl = match own.type_decl() {
        TypeDecl::Presents(shown) => shown.type_decl(),
        decl => decl,
    };
    let TypeDecl::ListOf(entry) = decl else {
        return None;
    };
    let tag = entry.tag();
    matches!(tag, "point" | "vector" | "interval").then_some(tag)
}

/// The type `written`, a list's literal `type` in any letter case, names,
/// spelled as its tag (`Math` is `math`), where its list reads an entry of
/// another type as if wrapped in the type's tag (LISTS-2.8): a value type,
/// `point`, `vector` or `interval`. An extend of a list with such a `type`
/// reads its added children so too.
pub(crate) fn type_converting_entries(written: &str) -> Option<&'static str> {
    let w = written.trim();
    TYPES
        .iter()
        .find(|(t, _)| t.eq_ignore_ascii_case(w))
        .map(|(t, _)| *t)
}

/// The object a `type` written `w` names, in any letter case (TYPES-2.5),
/// and its tag.
fn object_named(w: &str) -> Option<(&'static str, ComponentType)> {
    if let Some(ty) = ComponentType::from_tag(w).filter(|&ty| holds_components_of(ty)) {
        let tag = ty.def().tags.iter().copied().find(|&t| t == w)?;
        return Some((tag, ty));
    }
    ComponentType::ALL
        .iter()
        .filter(|ty| !ty.def().flags.internal && holds_components_of(**ty))
        .find_map(|&ty| {
            let tag = ty.def().tags.iter().find(|t| t.eq_ignore_ascii_case(w))?;
            Some((*tag, ty))
        })
}

/// The type `written` names, spelled as its tag, where it makes a list of
/// components: an object or `content` (LISTS-2.8).
pub(crate) fn type_of_components(written: &str) -> Option<&'static str> {
    let w = written.trim();
    if w.eq_ignore_ascii_case("content") {
        return Some("content");
    }
    object_named(w).map(|(tag, _)| tag)
}

/// What the items of a list of components whose `type` is written `w` are:
/// the object it names, or a paragraph for `content`, all of it one type.
pub(crate) fn components_named(w: &str) -> Option<ComponentType> {
    let w = w.trim();
    if w.eq_ignore_ascii_case("content") {
        return Some(ComponentType::P);
    }
    object_named(w).map(|(_, ty)| ty)
}

/// Whether an item of type `ty` is taken by a list of content: neither a
/// value nor an object (LISTS-2.8). One whose type is not its tag's to say,
/// such as a group or a repeat, is.
fn is_content(ty: ComponentType) -> bool {
    use crate::components::types::TypeKind;
    ty.typing().is_none_or(|t| t.kind == TypeKind::Content)
}

/// Whether `type="tag"` of type `ty` makes a list of those components
/// (LISTS-2.8): an object, not an input, a composite or a value. A content
/// tag's name is no type of list (`content` names them all): an error at
/// `type` (#3163).
fn holds_components_of(ty: ComponentType) -> bool {
    use crate::components::types::TypeKind;
    // Objects a list holds whole though another kind here, as the current
    // core takes them (#5595).
    const OBJECTS: [ComponentType; 5] = [
        ComponentType::Matrix,
        ComponentType::PeriodicSet,
        ComponentType::SubsetOfReals,
        ComponentType::Spreadsheet,
        ComponentType::OrbitalDiagram,
    ];
    if OBJECTS.contains(&ty) {
        return true;
    }
    // Nothing a reader enters something in (an input, which is its
    // value), but what is scored as one, a card sort or a matching (#6002),
    // nor a list of vectors (#5595).
    (!crate::components::containers::label::takes_a_label_for(ty)
        || matches!(ty, ComponentType::CardSort | ComponentType::Matching))
        && ty != ComponentType::ControlVectors
        && ty.typing().is_some_and(|t| t.kind == TypeKind::Object)
}

/// Whether the next compile can give a list of type `ty` a live length
/// (ADR 0143): one with a capped list, or a sequence, whose count then is
/// one that follows a value.
pub(crate) fn can_be_live(ty: ComponentType) -> bool {
    capped_of(ty).is_some() || super::sequence::is_static_sequence(ty)
}

/// The capped list of typed list `ty` (ADR 0129, amended): a typed list
/// holding a collection whose count is a cell lists its items as the
/// live entries of one. None for a type that has none.
pub(crate) fn capped_of(ty: ComponentType) -> Option<ComponentType> {
    if let Some(line) = capped_line_of(ty) {
        return Some(line);
    }
    capped_types()
        .find(|(of, _)| of.ty() == ty)
        .map(|(_, capped)| capped.ty())
}

/// The capped type of a matrix's row or column: one that holds a collection
/// whose count a value gives (#5988). None for any other type.
pub(crate) fn capped_line_of(ty: ComponentType) -> Option<ComponentType> {
    match ty {
        ComponentType::MatrixRow => Some(ComponentType::CappedMatrixRow),
        ComponentType::MatrixColumn => Some(ComponentType::CappedMatrixColumn),
        _ => None,
    }
}

/// The typed list capped list `ty` is the capped one of ([`capped_of`]).
pub(crate) fn uncapped_of(ty: ComponentType) -> Option<ComponentType> {
    capped_types()
        .find(|(_, capped)| capped.ty() == ty)
        .map(|(of, _)| of.ty())
}

/// Each typed list and its capped one.
fn capped_types() -> impl Iterator<Item = (crate::components::Role, crate::components::Role)> {
    [
        (
            crate::components::Role::NumberValues,
            crate::components::Role::CappedNumberValues,
        ),
        (
            crate::components::Role::MathValues,
            crate::components::Role::CappedMathValues,
        ),
        (
            crate::components::Role::TextValues,
            crate::components::Role::CappedTextValues,
        ),
        (
            crate::components::Role::BooleanValues,
            crate::components::Role::CappedBooleanValues,
        ),
        (
            crate::components::Role::PointValues,
            crate::components::Role::CappedPointValues,
        ),
    ]
    .into_iter()
}

/// The typed list whose entries are of type `entry`, or of a type it is
/// (an integer is a number).
pub(crate) fn of_entry(entry: ComponentType) -> Option<ComponentType> {
    crate::components::types::supertypes(entry)
        .into_iter()
        .find_map(|s| {
            TYPES.iter().find_map(|(_, ty)| {
                ty.filter(|ty| ty.type_decl() == crate::components::TypeDecl::ListOf(s))
            })
        })
}

/// A hint about a `<list>` with no `type` written as text alone, a list of
/// maths (LISTS-1.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Hint {
    /// Its pieces are all words, one of several letters, which math reads
    /// as a product (`red` is `r·e·d`): `type="text"` (`doenet-i0062`).
    Words(String),
    /// Its pieces are all tuples (`doenet-i0063` where it is in a graph,
    /// which draws none of them): `type="point"`.
    Tuples(String),
}

/// The hint for a `<list>` with no `type` whose content is `text` alone,
/// if any: its pieces split as its entries are (at the commas outside
/// brackets where there is one, else at the spaces).
pub(crate) fn hint(text: &str) -> Option<Hint> {
    let pieces = split_pieces(text);
    if pieces.is_empty() {
        return None;
    }
    if pieces.iter().all(|p| p.chars().all(char::is_alphabetic)) {
        // A word math reads as one symbol (`alpha`, `pi`) or a function's
        // name (`sin`) is no product (LISTS-1.8, #5317).
        let product = |p: &str| {
            let mut engine = crate::sym::Engine::new();
            engine
                .parse(p)
                .is_ok_and(|h| engine.symbol(h).is_none() && engine.text(h).contains(' '))
        };
        return pieces
            .iter()
            .find(|p| p.chars().count() > 1 && product(p))
            .map(|p| Hint::Words(p.clone()));
    }
    let tuple = |p: &str| {
        p.starts_with('(') && p.ends_with(')') && split_pieces(&p[1..p.len() - 1]).len() > 1
    };
    pieces
        .iter()
        .all(|p| tuple(p))
        .then(|| Hint::Tuples(pieces[0].clone()))
}

/// `text` split as a list's text is: at the commas outside brackets where
/// there is one, else at the white space outside them.
/// Text whose brackets don't balance (`(1, 2`, `a) apple`) has them
/// ignored when it is split: its separators split it wherever they are
/// (LISTS-1.6, `doenet-i0058`).
pub(crate) fn split_pieces(text: &str) -> Vec<String> {
    let mut pieces = split_entries(text);
    pieces.retain(|p| !p.is_empty());
    pieces
}

/// The entries `text` has as a list's text: as [`split_pieces`], each
/// comma separating two, an empty one a blank (LISTS-1.6).
pub(crate) fn split_entries(text: &str) -> Vec<String> {
    let balanced = brackets_balance(text.chars());
    let at_top = |sep: &dyn Fn(char) -> bool| {
        let (mut out, mut piece, mut depth) = (Vec::new(), String::new(), 0i32);
        let mut any = false;
        for c in text.chars() {
            match c {
                '(' | '[' | '{' | '⟨' if balanced => depth += 1,
                ')' | ']' | '}' | '⟩' if balanced => depth -= 1,
                _ => {}
            }
            if depth <= 0 && sep(c) {
                any = true;
                out.push(std::mem::take(&mut piece));
            } else {
                piece.push(c);
            }
        }
        out.push(piece);
        (any, out)
    };
    let (commas, by_commas) = at_top(&|c| c == ',');
    let pieces = if commas {
        by_commas
    } else {
        at_top(&char::is_whitespace).1
    };
    pieces
        .into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| commas || !p.is_empty())
        .collect()
}

/// Whether the brackets in the text among `nodes`, a list's, don't
/// balance, so that it is split ignoring them (LISTS-1.6).
pub(crate) fn brackets_ignored(d: &crate::dast::Dast, nodes: &[crate::dast::NodeId]) -> bool {
    !brackets_balance(
        nodes
            .iter()
            .filter(|&&c| d.kind(c) == crate::dast::NodeKind::Text)
            .flat_map(|&c| d.str(c).chars()),
    )
}

/// Whether the brackets among `chars` balance: each closes one opened
/// before it, and none is left open. Which bracket closes which is not
/// asked: an interval's need not match (`[1, 2)`).
pub(crate) fn brackets_balance(chars: impl Iterator<Item = char>) -> bool {
    let mut depth = 0i32;
    for c in chars {
        match c {
            '(' | '[' | '{' | '⟨' => depth += 1,
            ')' | ']' | '}' | '⟩' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

#[cfg(test)]
#[path = "list.spec.rs"]
mod spec;
