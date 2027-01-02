//! The declarations as data (ADR 0076 §7): every type's kind, relations,
//! props and places, for a reader outside the core (the schema, the
//! language server).

use serde_json::{Value, json};

use super::{
    AuthorType, ComponentType, Converts, Place, PropType, StandsIn, TypeDecl, Typing, Want,
};
use crate::components::{ANCHOR_PRESENTATION_ATTRS, AttrKind, PRESENTATION_ATTRS, PropFrom};

/// A component type by its first tag, as an author writes it.
fn tag(t: ComponentType) -> Value {
    json!(t.tag())
}

fn prop_type(t: PropType) -> Value {
    match t {
        PropType::Is(x) => json!({ "is": tag(x) }),
        PropType::ListOf(x) => json!({ "listOf": tag(x) }),
        PropType::ByElement => json!("byElement"),
        PropType::Code => json!("code"),
    }
}

fn author_type(a: AuthorType) -> Value {
    match a {
        AuthorType::Tag(x) => json!({ "is": tag(x) }),
        AuthorType::List(x) => json!({ "listOf": tag(x) }),
        AuthorType::Tuple(xs) => json!({ "tuple": xs.iter().map(|&x| tag(x)).collect::<Vec<_>>() }),
    }
}

fn place(p: Place) -> Value {
    match p {
        Place::Attr(name) => json!({ "attribute": name }),
        Place::Children => json!("children"),
        Place::Group(name) => json!({ "group": name }),
        Place::Owner => json!("owner"),
        Place::Inputs => json!("inputs"),
    }
}

fn want(w: Want) -> Value {
    match w {
        Want::Value(t) => json!({ "value": prop_type(t) }),
        Want::Literal(t) => json!({ "literal": tag(t) }),
        Want::SameAs(p) => json!({ "sameAs": place(p) }),
        Want::Component(types) => {
            json!({ "component": types.iter().map(|&t| tag(t)).collect::<Vec<_>>() })
        }
        Want::Content => json!("content"),
        Want::Nothing => json!("nothing"),
    }
}

fn typing(t: Typing) -> Value {
    let stands_in = t.stands_in.map(|s| {
        let form = match s {
            StandsIn::IsItsValue { .. } => "isItsValue",
            StandsIn::Shows { .. } => "shows",
        };
        json!({ "prop": s.prop(), "as": tag(s.ty()), "form": form })
    });
    let converts: Vec<Value> = t
        .converts_to
        .iter()
        .map(|&Converts { to, backward }| json!({ "to": tag(to), "backward": backward }))
        .collect();
    json!({
        "kind": format!("{:?}", t.kind).to_lowercase(),
        "isA": t.is_a.iter().map(|&x| tag(x)).collect::<Vec<_>>(),
        "standsIn": stands_in,
        "convertsTo": converts,
    })
}

/// One type's declarations: what it is, each prop's type and what each
/// place wants.
fn one(t: ComponentType) -> Value {
    let decl = match t.type_decl() {
        TypeDecl::Named(x) => typing(x),
        TypeDecl::ListOf(x) => json!({ "listOf": tag(x) }),
        TypeDecl::Presents(x) => json!({ "presents": tag(x) }),
        TypeDecl::ByElement => json!("byElement"),
    };
    let def = t.def();
    let mut names: Vec<&str> = t.prop_defs().iter().map(|p| p.name).collect();
    names.extend(t.combined_names());
    if let Some(list) = t.list() {
        names.extend(list.names.iter().copied());
        names.extend(list.sequences.iter().filter(|s| !list.unnamed.contains(s)));
        names.extend(list.point_sequences.iter().copied());
    }
    let props: serde_json::Map<String, Value> = names
        .into_iter()
        .filter_map(|n| Some((n.to_string(), prop_type(t.prop_type(n)?))))
        .collect();
    let places: Vec<Value> = t
        .places()
        .into_iter()
        .filter_map(|p| Some(json!({ "place": place(p), "wants": want(t.wants(p)?) })))
        .collect();
    json!({
        "tags": def.tags,
        "internal": def.flags.internal,
        "type": decl,
        "authorType": AuthorType::of(t).map(author_type),
        "props": props,
        "places": places,
    })
}

/// Every type's declarations, under `types` by its first tag. A type
/// whose tag an earlier type already has (an internal type and the one it
/// presents: a bound matrix input, a list over a math value) is under
/// `internal`, by its name in the core.
pub fn export() -> Value {
    let mut types = serde_json::Map::new();
    let mut internal = serde_json::Map::new();
    for &t in ComponentType::ALL {
        if types.contains_key(t.tag()) {
            internal.insert(format!("{t:?}"), one(t));
        } else {
            types.insert(t.tag().to_string(), one(t));
        }
    }
    json!({ "types": types, "internal": internal })
}

/// The attributes every element accepts: its name, and what it is made
/// from (ADR 0056).
const UNIVERSAL_ATTRS: &[&str] = &["name", "extend", "copy", "copyWithState"];

/// The attributes a type's machinery or its planner reads by name, not
/// through its declared `attributes`: an answer's inputs' `forAnswer`, a
/// select's options' count, a graph's layout, how math text parses, a
/// division's progress colors. Temporary: it moves into the
/// `component!` blocks, beside each type's declared attributes, when the
/// descriptions do (#3052). Until then a test loads every attribute the
/// export names, and every one the current core's schema names, against
/// the core, so this table and what the core reads can't drift
/// (`tests/schema.rs`).
/// How an answer, an award or a when compares (`compare_attrs`): the
/// nearest that writes each says.
const COMPARE_SETTINGS: &[&str] = &[
    "symbolicEquality",
    "simplifyOnCompare",
    "expandOnCompare",
    "unorderedCompare",
    "matchByExactPositions",
    "allowedErrorInNumbers",
    "allowedErrorIsAbsolute",
    "includeErrorInNumberExponents",
    "numSignErrorsMatched",
    "numPeriodicSetMatchesRequired",
    "caseInsensitiveMatch",
    "matchBlanks",
];

/// Attributes of a table that some of its tags alone take, the others
/// refusing them (`values::curve::plan`, `operators::index_of::plan`).
pub(crate) const ONE_TAGS_ATTRS: &[(&[ComponentType], &[&str])] = &[
    (
        &[ComponentType::Derivative],
        &["derivVariables", "derivVariable"],
    ),
    // What makes a function from points, which a `<derivative>` refuses
    // (ATTRIBUTES-2.5, #6002).
    (
        &[ComponentType::Function],
        &["through", "throughSlopes", "minima", "maxima", "extrema"],
    ),
    // A `<math>`'s, which an `<argMin>` and an `<argMax>` take, as the
    // current core's (they are maths), and an `<indexOf>` and a
    // `<searchSorted>` refuse.
    (
        &[ComponentType::ArgMax, ComponentType::ArgMin],
        &[
            "simplify",
            "expand",
            "createVectors",
            "createIntervals",
            "unordered",
            "format",
            "splitSymbols",
            "functionSymbols",
            "parseScientificNotation",
        ],
    ),
];

const READ_BY_NAME: &[(&str, &[&str])] = &[
    // An answer's kind, its hand grading, how it reads the maths in it,
    // and the choices it is sugar for (compile/read/answer.rs, variants).
    (
        "answer",
        &[
            "type",
            "handGraded",
            "splitSymbols",
            "parseScientificNotation",
            "matchPartial",
            "selectMultiple",
            "shuffleOrder",
            "preserveLastChoice",
            // How many awards credit, when it disables, and how its
            // responses show (plan/answer.rs).
            "numAwardsCredited",
            "disableAfterCorrect",
            "displayDigitsForResponses",
            // A `videoWatched` answer's video and the label of its credit,
            // read by its sugar (dast/answer_runs.rs).
            "video",
            "videoCreditLabel",
        ],
    ),
    ("answer", COMPARE_SETTINGS),
    // How an award or a when compares, over its answer (`compare_attrs`),
    // and how an award reads its content (`math_read_over`) and what it
    // says (plan/answer.rs).
    (
        "award",
        &[
            "matchPartial",
            "splitSymbols",
            "parseScientificNotation",
            "feedbackText",
            "feedbackCodes",
            // What else its responses are (ANSWERS-1.2).
            "referencesAreResponses",
        ],
    ),
    ("choice", &["feedbackCodes"]),
    ("award", COMPARE_SETTINGS),
    ("when", &["matchPartial"]),
    ("when", COMPARE_SETTINGS),
    // A conditional's one case written on itself (`condition`), its
    // feedback form's too (outline/choice.rs, #3765).
    ("conditionalContent", &["condition"]),
    // A case's condition, which its conditional reads (outline/choice.rs).
    ("case", &["condition"]),
    // What a collect gathers, read where it settles (`CollectsByAttr`),
    // and the most it gathers, read where it is planned (`collect_max`).
    ("collect", &["componentType", "maxNumber"]),
    // What a repeat iterates over (outline/repeat_items.rs).
    // What it iterates over, and the names each iteration's value and
    // index go by.
    ("repeat", &["for", "valueName", "indexName", "type"]),
    // The function a `<functionIterates>` applies and the value it starts
    // from (plan/iterates.rs).
    ("functionIterates", &["function", "initialValue"]),
    (
        "aside",
        &[
            "boxed",
            "completedColor",
            "inProgressColor",
            "notStartedColor",
            "completedColorDarkMode",
            "inProgressColorDarkMode",
            "notStartedColorDarkMode",
        ],
    ),
    (
        "proof",
        &[
            "completedColor",
            "inProgressColor",
            "notStartedColor",
            "completedColorDarkMode",
            "inProgressColorDarkMode",
            "notStartedColorDarkMode",
        ],
    ),
    (
        "electronConfiguration",
        &[
            "format",
            "functionSymbols",
            "splitSymbols",
            "parseScientificNotation",
        ],
    ),
    (
        "interval",
        &[
            "format",
            "functionSymbols",
            "splitSymbols",
            "parseScientificNotation",
        ],
    ),
    (
        "subsetOfReals",
        &[
            "format",
            "functionSymbols",
            "splitSymbols",
            "parseScientificNotation",
        ],
    ),
    ("mathInput", &["forAnswer"]),
    ("textInput", &["forAnswer"]),
    ("matrixInput", &["forAnswer", "bindValueTo"]),
    ("fractionInput", &["forAnswer"]),
    ("booleanInput", &["forAnswer"]),
    ("choiceInput", &["forAnswer"]),
    // A Parsons problem is an answer's response of its solution order
    // (#5244), by `forAnswer` too.
    ("parsons", &["forAnswer"]),
    // How a math list reads its items' text (`list_read_opts`).
    (
        "list",
        &[
            "hide",
            "splitSymbols",
            "functionSymbols",
            "parseScientificNotation",
        ],
    ),
    ("collect", &["from"]),
    (
        "graph",
        &[
            "displayMode",
            "horizontalAlign",
            "xLabelPosition",
            "yLabelPosition",
            "yLabelAlignment",
            "fixAxes",
            "grid",
        ],
    ),
    ("image", &["displayMode", "horizontalAlign"]),
    ("legend", &["position"]),
    ("video", &["displayMode", "horizontalAlign"]),
    // Its mode, a setting read in the tick (ADR 0089).
    ("animateFromSequence", &["animationMode"]),
    ("parsons", &["horizontalAlign"]),
    // Its `animationMode`, a setting read in the tick (ADR 0089).
    ("animateFromSequence", &["animationMode"]),
    // `exclude`: its values less those excluded, counted when compiled
    // (#3003).
    ("repeatForSequence", &["valueName", "indexName", "exclude"]),
    (
        "variantControl",
        &[
            "numVariants",
            "uniqueVariants",
            "variantsToInclude",
            "variantsToExclude",
            "variantNames",
            "seeds",
        ],
    ),
    ("select", &["numToSelect", "withReplacement", "type"]),
    // How often a select picks an option, and for which variants, read by
    // the select it is in, or the one an `<option copy>` is in
    // (compile/stages/outline/choice.rs, variants.rs).
    ("option", &["selectWeight", "selectForVariants"]),
    ("sampleRandomNumbers", &["variantDeterminesSeed"]),
    ("samplePrimeNumbers", &["variantDeterminesSeed"]),
    ("sampleMultivariateRandomNumber", &["variantDeterminesSeed"]),
    ("module", &["hide", "disabled", "isResponse", "asList"]),
    ("codeEditor", &["resultsLocation", "initialOpenTab"]),
];

/// An attribute in the schema's shape: its name, and, where its kind
/// says, its type, its default and the values it takes.
fn schema_attr(name: &str, kind: Option<AttrKind>) -> Value {
    let boolean = |default: bool| json!({ "name": name, "type": "boolean", "defaultValue": default, "values": ["true", "false"] });
    match kind {
        Some(AttrKind::Flag { default } | AttrKind::Bool { default }) => boolean(default),
        Some(AttrKind::LiteralFlag | AttrKind::On | AttrKind::OnOrRef) => boolean(false),
        Some(AttrKind::Number { default } | AttrKind::Literal { default }) => {
            json!({ "name": name, "type": "number", "defaultValue": default })
        }
        Some(AttrKind::Limit) => json!({ "name": name, "type": "number" }),
        Some(AttrKind::Scalar | AttrKind::Value | AttrKind::Content | AttrKind::Math) => {
            json!({ "name": name, "type": "math" })
        }
        Some(AttrKind::Point) => json!({ "name": name, "type": "point" }),
        Some(AttrKind::Points { .. }) => json!({ "name": name, "type": "pointList" }),
        Some(AttrKind::Scalars) => json!({ "name": name, "type": "numberList" }),
        Some(AttrKind::Entries) => json!({ "name": name, "type": "textList" }),
        Some(AttrKind::Text | AttrKind::TextOrRef) => json!({ "name": name, "type": "text" }),
        Some(AttrKind::Choice(values) | AttrKind::ChoiceOrRef(values)) => json!({
            "name": name,
            "type": "text",
            "defaultValue": values.first(),
            "values": values,
        }),
        // A boolean that takes words too, as the current core's keyword.
        Some(AttrKind::FlagOrWords(values)) => json!({
            "name": name,
            "type": "keyword",
            "defaultValue": true,
            "values": values,
        }),
        Some(AttrKind::LengthOrRef) => {
            json!({ "name": name, "type": "componentSize" })
        }
        Some(AttrKind::Ref | AttrKind::Component | AttrKind::Link | AttrKind::After(_)) => {
            json!({ "name": name, "type": "reference" })
        }
        Some(AttrKind::Written) | None => json!({ "name": name }),
    }
}

/// The attributes an element of type `t` accepts, each once, in the
/// order: the universal ones, what its planner reads, what its props
/// read, then presentation (ADR 0089).
pub fn accepted_attributes(t: ComponentType) -> Vec<(&'static str, Option<AttrKind>)> {
    let def = t.def();
    let mut out: Vec<(&'static str, Option<AttrKind>)> = Vec::new();
    let mut add = |name: &'static str, kind: Option<AttrKind>| {
        if !out.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)) {
            out.push((name, kind));
        }
    };
    for &name in UNIVERSAL_ATTRS {
        let kind = if name == "name" {
            AttrKind::Text
        } else {
            AttrKind::Ref
        };
        add(name, Some(kind));
    }
    for a in def.attributes {
        // One that another tag of its table alone takes (a
        // `<derivative>`'s `derivVariables`) is refused here.
        if ONE_TAGS_ATTRS.iter().any(|(only, names)| {
            !only.contains(&t)
                && std::ptr::eq(def.attributes, only[0].def().attributes)
                && names.contains(&a.name)
        }) {
            continue;
        }
        add(a.name, Some(a.kind));
    }
    for p in t.prop_defs() {
        match p.from {
            // What an action keeps is no attribute of its own (an answer's
            // `numSubmissions`).
            PropFrom::Attribute if p.written_by_action && p.attr.is_none() => {}
            PropFrom::Attribute => {
                add(p.attr.unwrap_or(p.name), None);
            }
            // A hold flag (`fixed`, `fixLocation`) is its own attribute
            // on every element (ADR 0087); `disabled` only where the type
            // takes it, which a `<choice>`, a container, does not (ADR 0122).
            PropFrom::Hold if p.name == "disabled" && !t.takes_disabled() => {}
            PropFrom::Hold => add(p.name, Some(AttrKind::Flag { default: false })),
            // A style number is its own attribute on every element (ADR
            // 0126), an integer.
            PropFrom::Style => add(p.name, Some(AttrKind::Scalar)),
            // A value drawn in a graph sits at its `anchor` (ADR 0047).
            PropFrom::Anchor { .. } => add("anchor", Some(AttrKind::Point)),
            // A keyword setting an action reads (`animationMode`): its
            // attribute of the same name.
            PropFrom::Display if p.choices.is_some() && p.read_by_action => add(p.name, None),
            _ => {
                if let Some(a) = p.attr {
                    add(a, None);
                }
            }
        }
        if let Some(b) = p.bind {
            add(b, Some(AttrKind::Ref));
        }
    }
    for (tag, names) in READ_BY_NAME {
        if def.tags.contains(tag) {
            for &name in *names {
                add(name, None);
            }
        }
    }
    // A type whose own text is read as math reads the references named
    // function symbols in it (`math_read`, #2986).
    // So does a math operator, in its text (`over_math::reading`), its
    // operands (`PlanCtx::read_as`) and the `<math>`s in it
    // (`Outline::math_read`).
    if matches!(def.settle, Some(crate::components::Settle::FromMathText(_)))
        || crate::components::operators::over_math::gives_function_refs(t)
    {
        add("referencesAreFunctionSymbols", None);
    }
    // The compare attributes, on what compares nothing by them, and on a
    // `<boolean>`, which compares by them (`compare_attrs`) or, a
    // literal or a reference, compares nothing (`compares_nothing`).
    if def.flags.compares_nothing || t == ComponentType::Boolean {
        for &name in crate::components::COMPARE_ATTRS {
            add(name, None);
        }
    }
    // The digits its credit shows, read where a reference reads the
    // credit (`credit_digits`).
    if t.prop_index("displayDigitsForCreditAchieved").is_some() {
        add("displayDigitsForCreditAchieved", None);
    }
    // Whether it is hidden: a type with a `hide` prop reads it from its
    // attribute, whatever its planner (`plan_display`).
    if t.prop_index("hide").is_some() {
        add("hide", Some(AttrKind::Flag { default: false }));
    }
    for &name in def.value_attributes {
        add(name, None);
    }
    for &name in def.presentation {
        add(name, None);
    }
    if t.anchor_props().is_some() {
        for &name in ANCHOR_PRESENTATION_ATTRS {
            add(name, None);
        }
    }
    for &name in PRESENTATION_ATTRS {
        // A graphical object's label is a `<label>` child (#4060).
        if name == "label" && t.is_graphical()
            || crate::components::derived::ignores_setting(t, name)
        {
            continue;
        }
        add(name, None);
    }
    // `isResponse` designates a component written in an award, and is
    // ignored with a warning anywhere else (#2982): every type takes it.
    add("isResponse", Some(AttrKind::Flag { default: false }));
    out
}

/// The props a reference to a component of type `t` reads by name: its
/// table's, its combined and list props, and the current core's
/// spellings of a few.
pub fn prop_names(t: ComponentType) -> Vec<&'static str> {
    let def = t.def();
    let mut names: Vec<&'static str> = t.prop_defs().iter().map(|p| p.name).collect();
    names.extend(t.combined_names());
    if let Some(list) = t.list() {
        // A list's own entries are no property of it (LISTS-2.3).
        names.extend(
            list.names
                .iter()
                .copied()
                .filter(|n| t.named_prop(n).is_some()),
        );
        names.extend(list.sequences.iter().filter(|s| !list.unnamed.contains(s)));
        names.extend(list.point_sequences.iter().copied());
    }
    names.extend(t.alternate_names().map(|(n, _)| n));
    // What a reference reads with no port of the type's (ADR 0127).
    names.extend(
        crate::components::derived::DERIVED
            .iter()
            .filter(|d| d.of_type(t) && d.name != crate::components::derived::OWN_HIDE)
            .filter(|d| !d.echo.is_some_and(|echo| echo.drawn))
            .map(|d| d.name),
    );
    // An answer's responses, records a reference reaches by name
    // (ANSWERS-1.2), not props of its table.
    let records: &[&'static str] = if def.machinery == Some(crate::components::Machinery::Answer) {
        &[
            "currentResponses",
            "submittedResponses",
            "currentResponse",
            "submittedResponse",
        ]
    } else {
        &[]
    };
    let mut seen: Vec<&'static str> = Vec::new();
    names.retain(|n| {
        // An alternate name resolves as a reference reads it: as the
        // prop it names (`values`, a choice input's `selectedValues`).
        let keep = !n.starts_with('_')
            && t.resolve_prop(t.canonical_prop(n)).is_some()
            && !seen.contains(n);
        seen.push(n);
        keep
    });
    // Its iterations' items by name (`vertices`, ADR 0091), which a
    // reference reaches as a list of them, not props of its table.
    let items: &[&'static str] = def.items_named.map_or(&[], |named| named.names);
    for &n in records.iter().chain(items) {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    names
}

/// A prop in the schema's shape: its name, its type, and whether it is a
/// list, with the names a list's positions go by.
fn schema_prop(t: ComponentType, name: &str) -> Value {
    let mut out = json!({ "name": name, "isArray": false });
    match t.prop_type(name) {
        Some(PropType::Is(x)) => out["type"] = json!(x.tag()),
        Some(PropType::ListOf(x)) => {
            out["type"] = json!(x.tag());
            out["isArray"] = json!(true);
            out["numDimensions"] = json!(1);
        }
        _ => {}
    }
    if let Some(parts) = t.combined_prop(name) {
        out["isArray"] = json!(true);
        out["numDimensions"] = json!(1);
        out["indexAliases"] = json!([parts]);
    }
    out
}

/// [`schema_prop`] of `name` on `t`, where `t` has it (by an alternate
/// name too).
fn schema_prop_of(t: ComponentType, name: &str) -> Option<Value> {
    t.resolve_prop(name)?;
    let mut out = schema_prop(t, name);
    if out.get("type").is_none() {
        out["type"] = json!("integer");
    }
    Some(out)
}

/// The declarations in the shape of the current core's schema
/// (`packages/static-assets/src/schema.ts`, `doenet-schema.json`): one
/// element per tag an author writes, with the attributes it accepts and
/// the props a reference reads. Descriptions are not the core's yet
/// (#3052).
pub fn schema() -> Value {
    let mut elements: Vec<Value> = Vec::new();
    for &t in ComponentType::ALL {
        let def = t.def();
        if def.flags.internal {
            continue;
        }
        let attributes: Vec<Value> = accepted_attributes(t)
            .into_iter()
            .map(|(name, kind)| schema_attr(name, kind))
            .collect();
        // A case is made by its choice, and its name names no component
        // (ADR 0017): no reference reads a prop of it.
        let properties: Vec<Value> = if t.plays(crate::components::Role::Case) {
            Vec::new()
        } else {
            let mut props: Vec<Value> = prop_names(t)
                .into_iter()
                .map(|n| schema_prop(t, n))
                .collect();
            // A spreadsheet's grid read whole by the names its places go
            // by (ADR 0134), rows then columns, or columns then rows.
            if crate::components::containers::spreadsheet::placement::Sheet::of(t).is_some() {
                props.extend(["cells", "rows", "columns"].map(|name| {
                    json!({ "name": name, "type": "text", "isArray": true, "numDimensions": 2 })
                }));
                // Its places' formulas computed (`evaluatedCellB1`, #2970)
                // and its places read as points (`pointsInCellA1`), by the
                // same names, read a place at a time.
                props.extend(["evaluatedCells", "evaluatedRows", "evaluatedColumns"].map(|name| {
                    json!({ "name": name, "type": "text", "isArray": true, "numDimensions": 2 })
                }));
                props.extend(["pointsInCells", "pointsInRows", "pointsInColumns"].map(|name| {
                    json!({ "name": name, "type": "point", "isArray": true, "numDimensions": 2 })
                }));
            }
            // A point's or a vector's text, LaTeX and value, its
            // coordinates' (`Reader::walk_value_text`, #2987).
            if matches!(
                t,
                ComponentType::Point
                    | ComponentType::Vector
                    | ComponentType::Endpoint
                    | ComponentType::EquilibriumPoint
            ) {
                for (name, of) in [("latex", "latex"), ("text", "text"), ("value", "math")] {
                    if !props.iter().any(|p| p["name"] == name) {
                        props.push(json!({ "name": name, "type": of }));
                    }
                }
            }
            // How many items a list holds (LISTS-2.5), whatever it is of.
            if def.tags.contains(&"list") && !props.iter().any(|p| p["name"] == "numItems") {
                props.push(json!({ "name": "numItems", "type": "integer" }));
            }
            // A math's entries by the current core's names (`$m.x`,
            // `$m.y`, `$m.z`), which a reference reads of the value it
            // holds (ADR 0041); a matrix has none (LISTS-1.3).
            if t.handle_sel().is_some() && !def.flags.matrix {
                for name in ["x", "y", "z"] {
                    if !props.iter().any(|p| p["name"] == name) {
                        props.push(json!({ "name": name, "type": "math" }));
                    }
                }
            }
            props
        };
        for &tag in def.tags {
            if elements.iter().any(|e| e["name"] == tag) {
                continue;
            }
            let mut properties = properties.clone();
            // An `<indexOf>` or a `<searchSorted>` of a list target is a
            // list of positions (LISTS-1.3, #3984), whose count a
            // reference reads (`settle_index_of_lists`); of one value, the
            // name is an error at the reference.
            if matches!(tag, "indexOf" | "searchSorted")
                && let Some(n) =
                    schema_prop_of(crate::components::Role::IndexPositions.ty(), "numItems")
            {
                properties.push(n);
            }
            elements.push(json!({
                "name": tag,
                "attributes": attributes,
                "properties": properties,
            }));
        }
    }
    // An `<else>`, a case with no condition of its own: a case's
    // element without `condition` (conditionalContent.else-no-condition).
    if !elements.iter().any(|e| e["name"] == "else")
        && let Some(case) = elements.iter().find(|e| e["name"] == "case")
    {
        let mut other = case.clone();
        other["name"] = json!("else");
        if let Some(attrs) = other["attributes"].as_array_mut() {
            attrs.retain(|a| a["name"] != "condition");
        }
        elements.push(other);
    }
    // A tag a parent alone reads, as one of its own types (a matching's
    // `<response>`, `child_types`): its element, with what that type
    // accepts and what a reference reads of it.
    for &t in ComponentType::ALL {
        for &(tag, ty) in t.def().child_types {
            if elements.iter().any(|e| e["name"] == tag) {
                continue;
            }
            let attributes: Vec<Value> = accepted_attributes(ty)
                .into_iter()
                .map(|(name, kind)| schema_attr(name, kind))
                .collect();
            let properties: Vec<Value> = prop_names(ty)
                .into_iter()
                .map(|n| schema_prop(ty, n))
                .collect();
            elements.push(json!({
                "name": tag,
                "attributes": attributes,
                "properties": properties,
            }));
        }
    }
    json!({ "elements": elements })
}
