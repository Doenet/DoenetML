//! The property and attribute probe (#2981): which of the schema's public
//! properties and attributes the cells core has, on every tag both cores
//! have.
//!
//! For each tag of the schema (`static-assets`' `doenet-schema.json`) the
//! cells core has, the probe builds a minimal document holding the tag as
//! `x`, in a parent where the tag needs one (`CONTEXTS`), and checks that
//! it compiles with no error. Then, one document at a time:
//!
//! - each schema property `P`: the document and `<p>$x.P</p>`. It is
//!   **missing** when the core reports it unknown (`doenet-e0106`);
//! - each schema attribute `A`: the document with `A` on `x`, at a value of
//!   its schema type (`value_for`). It is **refused** when the core reports
//!   it unsupported (`cells-unsupported-attribute`).
//!
//! Any other error the probe causes is reported as such (a value the probe
//! chose that the attribute does not take, say), and counted apart. A
//! property counts as present when `$x.P` resolves; its value is a task's
//! to check against the JavaScript core's tests.
//!
//! Missing properties are grouped by kind: meta (`hidden`, `disabled`,
//! `doenetML`, `styleNumber`, `fixed`, ...), style (colors and style
//! descriptions), attribute echo (the schema's `fromAttribute`) and
//! computed (the rest).
//!
//! `npm run probe -w @doenet/cells-core` runs it and writes
//! `docs/property-probe.json` and `docs/property-probe.md`. It needs the
//! DoenetML parser built (`npm run build -w @doenet/parser`), as the tests
//! that parse source do.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use cells_core::components::ComponentType;
use cells_core::dast::Dast;
use cells_core::testing::test_utils::dast_json;
use serde_json::Value;

/// A tag's minimal document: `before`, then `<tag name="x" attrs>body</tag>`,
/// then `after`. The attributes it sets are not probed: the document needs
/// them.
struct Context {
    before: &'static str,
    attrs: &'static str,
    body: &'static str,
    after: &'static str,
}

const BARE: Context = Context {
    before: "",
    attrs: "",
    body: "",
    after: "",
};

/// Helpers every document holds, for an attribute that takes a reference.
const HELPERS: &str = r#"<math name="probeMath">1</math><number name="probeNumber">1</number><boolean name="probeBoolean">true</boolean><text name="probeText">a</text><matrix name="probeMatrix"><row>1 2</row></matrix><function name="probeFunction">x</function><graph><line name="probeLine" through="(0,0) (1,1)"/><circle name="probeCircle" radius="5"/></graph>"#;

/// Where a tag that cannot stand alone is probed.
fn context(tag: &str) -> Context {
    let inside_point = |body: &'static str| Context {
        before: "<graph><point>(1,2)",
        attrs: "",
        body,
        after: "</point></graph>",
    };
    match tag {
        "curve" | "equilibriumCurve" => Context {
            attrs: r#"through="(1,2) (3,4)""#,
            ..BARE
        },
        "bezierControls" => Context {
            before: r#"<graph><curve through="(1,2) (3,4)">"#,
            after: "</curve></graph>",
            ..BARE
        },
        "controlVectors" => Context {
            before: r#"<graph><curve through="(1,2) (3,4)"><bezierControls>"#,
            body: "(1,1)",
            after: "</bezierControls></curve></graph>",
            ..BARE
        },
        "collect" => Context {
            before: r#"<group name="probeGroup"><point>(1,2)</point></group>"#,
            attrs: r#"from="$probeGroup" componentType="point""#,
            ..BARE
        },
        "answer" => Context {
            body: r#"<mathInput name="probeInput"/><award><when>$probeInput = 1</when></award>"#,
            ..BARE
        },
        "award" => Context {
            before: r#"<answer><mathInput name="probeInput"/>"#,
            body: "<when>$probeInput = 1</when>",
            after: "</answer>",
            ..BARE
        },
        "when" => Context {
            before: r#"<answer><mathInput name="probeInput"/><award>"#,
            body: "$probeInput = 1",
            after: "</award></answer>",
            ..BARE
        },
        "considerAsResponses" => Context {
            before: r#"<answer><mathInput name="probeInput"/>"#,
            body: "$probeInput",
            after: r#"<award><when>$probeInput = 1</when></award></answer>"#,
            ..BARE
        },
        "repeat" => Context {
            attrs: r#"for="1 2" valueName="v""#,
            body: "<number>$v</number>",
            ..BARE
        },
        "constrainToGrid" | "constrainToGraph" | "attractToGrid" => inside_point(""),
        "constrainTo" | "attractTo" => inside_point("$probeLine"),
        "constraintUnion" | "attractToConstraint" => inside_point("<constrainToGrid/>"),
        "constrainToInterior" => inside_point("$probeCircle"),
        "sampleMultivariateRandomNumber" => Context {
            attrs: r#"type="hypergeometric" numInCategories="5 3 2" numDraws="3""#,
            ..BARE
        },
        "feedback" => Context {
            attrs: r#"condition="true""#,
            body: "<p>yes</p>",
            ..BARE
        },
        "case" => Context {
            before: "<conditionalContent>",
            attrs: r#"condition="true""#,
            body: "<p>yes</p>",
            after: "</conditionalContent>",
        },
        // A selection that picks one is no collection and has no
        // `numItems` (CHOICES-1.8): probed picking two.
        "selectRandomNumbers" | "selectFromSequence" | "selectPrimeNumbers" => Context {
            attrs: r#"numToSelect="2""#,
            ..BARE
        },
        // A select of no options is refused, and one that picks one has no
        // `numItems` (CHOICES-1.8): one of two picking two.
        "select" => Context {
            attrs: r#"numToSelect="2""#,
            body: "<option><math>1</math></option><option><math>2</math></option>",
            ..BARE
        },
        // One of one target is one number, which has no `numItems`
        // (LISTS-2.4, #4191): probed with a list target, a list.
        "indexOf" | "searchSorted" => Context {
            before: r#"<list name="probeTargets">20</list>"#,
            attrs: r#"target="$probeTargets""#,
            body: "10 20 30",
            after: "",
        },
        "functionIterates" => Context {
            attrs: r#"function="$probeFunction" initialValue="1" numIterates="2""#,
            ..BARE
        },
        // An action that can never act is an error at load (#4120): one
        // with a target.
        "updateValue" => Context {
            attrs: r#"target="$probeNumber" newValue="2""#,
            ..BARE
        },
        "regionBetweenCurves" => Context {
            before: "<graph>",
            body: "<function>x</function><function>2x</function>",
            after: "</graph>",
            ..BARE
        },
        _ => BARE,
    }
}

/// The document of `tag` in its context, named `x` when `named`, with
/// `extra` attributes on it, and `tail` after it.
fn document(tag: &str, cx: &Context, named: bool, extra: &str, tail: &str) -> String {
    let name = if named { r#"name="x""# } else { "" };
    format!(
        "{HELPERS}{}<{tag} {name} {} {extra}>{}</{tag}>{}{tail}",
        cx.before, cx.attrs, cx.body, cx.after
    )
}

/// A value of the attribute's schema type for the probe to write.
fn value_for(attr: &Value) -> String {
    let ty = attr["type"].as_str().unwrap_or("");
    if let Some(v) = attr["values"].as_array().and_then(|v| v.first()) {
        return v.as_str().unwrap_or("true").to_string();
    }
    match ty {
        "boolean" | "" => "true",
        "integer" | "number" | "math" | "_componentWithSelectableType" => "2",
        "text" | "textListFromString" | "referenceOrText" => "a",
        "keyword" => attr["defaultValue"].as_str().unwrap_or("a"),
        "point" | "coords" | "extrema" => "(1,2)",
        "_directionComponent" | "vector" => "(1,1)",
        "pointList" => "(1,2) (3,4)",
        "textList" => "a b",
        "numberList" | "mathList" | "_componentListWithSelectableType" => "1 2",
        "intervalList" => "(0,1)",
        "componentSize" => "100px",
        "_componentSizeList" => "50% 50%",
        "_variableName" | "_variableNameList" | "latex" => "x",
        "function" => "$probeFunction",
        "_lineListComponent" => "$probeLine",
        "orbitalDiagram" => "(u)",
        // A reference the probe cannot type: the helper math.
        _ => "$probeMath",
    }
    .to_string()
}

/// Attributes that only apply alongside another, and the other: a random
/// number's distribution parameters with the distribution they belong to,
/// an input's `bindValueTo` with a referent of its own value's type.
fn alongside(tag: &str, attr: &str) -> (&'static str, Option<&'static str>) {
    match (tag, attr) {
        ("sampleRandomNumbers" | "selectRandomNumbers", a) => (
            match a {
                "mean" | "standardDeviation" | "variance" => r#"type="gaussian""#,
                "logMean" | "logStandardDeviation" | "logVariance" => r#"type="logNormal""#,
                "means" | "standardDeviations" | "variances" | "weights" => {
                    r#"type="normalMixture""#
                }
                "step" | "exclude" => r#"type="discreteUniform""#,
                "numTotal" | "numSuccesses" | "numDraws" => r#"type="hypergeometric""#,
                "numTrials" | "probability" => r#"type="binomial""#,
                _ => "",
            },
            None,
        ),
        ("booleanInput", "bindValueTo") => ("", Some("$probeBoolean")),
        ("textInput" | "codeEditor", "bindValueTo") => ("", Some("$probeText")),
        ("slider" | "mathInput" | "fractionInput", "bindValueTo") => ("", Some("$probeNumber")),
        ("matrixInput", "bindValueTo") => ("", Some("$probeMatrix")),
        (_, "equation") => ("", Some("y = x")),
        // Two primes up to it, as the probe picks two.
        ("selectPrimeNumbers", "to") => ("", Some("10")),
        _ => ("", None),
    }
}

/// The attributes every tag has, which the probe does not try: naming and
/// copying are the document's machinery, not a tag's.
const UNIVERSAL: &[&str] = &["name", "extend", "copy", "copyWithState"];

/// Properties a maintainer has deferred, with the issue that records it:
/// not probed, and counted apart, so they are not read as missing work.
const DEFERRED: &[(&str, &str)] = &[("doenetML", "#4057")];

/// Properties of a tag that are not part of 0.8, on purpose
/// (`docs/removed-in-0.8.md`): `(tag, property, issue)`. A reference to one
/// must be the error `doenet-e0106`, which the probe checks; it is counted
/// apart, not as missing work.
const REMOVED: &[(&str, &str, &str)] = &[
    ("graph", "effectiveRenderer", "#4057"),
    ("graph", "hasAuthorAnnotations", "#4057"),
    ("graph", "prefigureXML", "#4057"),
    ("chart", "effectiveRenderer", "#4057"),
    ("chart", "hasAuthorAnnotations", "#4057"),
    ("chart", "prefigureXML", "#4057"),
    ("equilibriumCurve", "f", "#4057"),
    ("equilibriumCurve", "fs", "#4057"),
    ("abs", "assumptions", "#5898"),
    ("abs", "functionSymbols", "#5898"),
    ("ceil", "assumptions", "#5898"),
    ("ceil", "functionSymbols", "#5898"),
    ("clampNumber", "assumptions", "#5898"),
    ("clampNumber", "functionSymbols", "#5898"),
    ("convertSetToList", "assumptions", "#5898"),
    ("convertSetToList", "functionSymbols", "#5898"),
    ("count", "assumptions", "#5898"),
    ("count", "functionSymbols", "#5898"),
    ("extractMath", "assumptions", "#5898"),
    ("extractMath", "functionSymbols", "#5898"),
    ("floor", "assumptions", "#5898"),
    ("floor", "functionSymbols", "#5898"),
    ("gcd", "assumptions", "#5898"),
    ("gcd", "functionSymbols", "#5898"),
    ("lcm", "assumptions", "#5898"),
    ("lcm", "functionSymbols", "#5898"),
    ("max", "assumptions", "#5898"),
    ("max", "functionSymbols", "#5898"),
    ("mean", "assumptions", "#5898"),
    ("mean", "functionSymbols", "#5898"),
    ("median", "assumptions", "#5898"),
    ("median", "functionSymbols", "#5898"),
    ("min", "assumptions", "#5898"),
    ("min", "functionSymbols", "#5898"),
    ("mod", "assumptions", "#5898"),
    ("mod", "functionSymbols", "#5898"),
    ("periodicSet", "assumptions", "#5898"),
    ("periodicSet", "createIntervals", "#5898"),
    ("periodicSet", "createVectors", "#5898"),
    ("periodicSet", "expand", "#5898"),
    ("periodicSet", "format", "#5898"),
    ("periodicSet", "simplify", "#5898"),
    ("product", "assumptions", "#5898"),
    ("product", "functionSymbols", "#5898"),
    ("round", "assumptions", "#5898"),
    ("round", "functionSymbols", "#5898"),
    ("setSmallToZero", "assumptions", "#5898"),
    ("setSmallToZero", "functionSymbols", "#5898"),
    ("sign", "assumptions", "#5898"),
    ("sign", "functionSymbols", "#5898"),
    ("standardDeviation", "assumptions", "#5898"),
    ("standardDeviation", "functionSymbols", "#5898"),
    ("sum", "assumptions", "#5898"),
    ("sum", "functionSymbols", "#5898"),
    ("variance", "assumptions", "#5898"),
    ("variance", "functionSymbols", "#5898"),
    ("wrapNumberPeriodic", "assumptions", "#5898"),
    ("wrapNumberPeriodic", "format", "#5898"),
    ("wrapNumberPeriodic", "functionSymbols", "#5898"),
];

/// A missing property's kind.
fn kind_of(prop: &Value) -> &'static str {
    let name = prop["name"].as_str().unwrap_or("");
    let lower = name.to_ascii_lowercase();
    const META: &[&str] = &[
        "hide",
        "hidden",
        "disabled",
        "doenetml",
        "stylenumber",
        "fixed",
        "fixlocation",
        "draggable",
        "isresponse",
        "layer",
    ];
    if META.contains(&lower.as_str()) {
        "meta"
    } else if lower.contains("color")
        || lower.contains("styledescription")
        || lower.contains("opacity")
        || lower == "selectedstyle"
        || lower.starts_with("linestyle")
        || lower.starts_with("linewidth")
        || lower.starts_with("markerstyle")
        || lower.starts_with("markersize")
    {
        "style"
    } else if prop["fromAttribute"].as_bool() == Some(true) {
        "attribute echo"
    } else {
        "computed"
    }
}

/// The errors a document compiles with, as `code: message`.
fn errors(src: &str) -> BTreeSet<(String, String)> {
    let dast = match Dast::from_json(&dast_json(src)) {
        Ok(d) => d,
        Err(e) => return BTreeSet::from([("probe-parse".into(), e.to_string())]),
    };
    cells_core::diagnose(&dast)
        .into_iter()
        .filter(|d| format!("{:?}", d.kind) == "Error")
        .map(|d| (d.code.to_string(), d.message))
        .collect()
}

#[derive(Default)]
struct TagReport {
    /// The base document's errors, when it does not compile: the tag is not
    /// probed.
    unprobed: Vec<String>,
    /// The tag takes no name, so no property of it can be referenced: its
    /// attributes alone are probed.
    unnamed: bool,
    properties: usize,
    /// Its properties a maintainer deferred ([`DEFERRED`]), not probed.
    deferred: usize,
    /// Its properties removed in 0.8 ([`REMOVED`]): each a loud error.
    removed: usize,
    /// Missing properties by kind.
    missing: BTreeMap<&'static str, Vec<String>>,
    /// Properties whose reference failed otherwise: `name: code`.
    property_errors: Vec<String>,
    attributes: usize,
    refused: Vec<String>,
    /// Attributes the probe's value made fail otherwise: `name: code`.
    attribute_errors: Vec<String>,
}

impl TagReport {
    fn to_json(&self) -> Value {
        let mut o = serde_json::Map::new();
        if !self.unprobed.is_empty() {
            o.insert("unprobed".into(), self.unprobed.clone().into());
            return o.into();
        }
        if self.unnamed {
            o.insert("unnamed".into(), true.into());
        }
        o.insert("properties".into(), self.properties.into());
        let missing: serde_json::Map<String, Value> = self
            .missing
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone().into()))
            .collect();
        o.insert("missing".into(), missing.into());
        if !self.property_errors.is_empty() {
            o.insert(
                "property_errors".into(),
                self.property_errors.clone().into(),
            );
        }
        o.insert("attributes".into(), self.attributes.into());
        o.insert("refused".into(), self.refused.clone().into());
        if !self.attribute_errors.is_empty() {
            o.insert(
                "attribute_errors".into(),
                self.attribute_errors.clone().into(),
            );
        }
        o.into()
    }
}

fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let schema_path = format!("{root}/../static-assets/src/generated/doenet-schema.json");
    let schema: Value =
        serde_json::from_str(&std::fs::read_to_string(&schema_path).expect("the schema"))
            .expect("the schema's JSON");
    let mut tags: BTreeMap<String, TagReport> = BTreeMap::new();
    let mut not_in_cells = Vec::new();
    for e in schema["elements"]
        .as_array()
        .expect("the schema's elements")
    {
        let tag = e["name"].as_str().expect("a tag's name");
        if ComponentType::from_tag(tag).is_none() {
            not_in_cells.push(tag.to_string());
            continue;
        }
        let cx = context(tag);
        let mut report = TagReport::default();
        let mut base = errors(&document(tag, &cx, true, "", ""));
        // A tag that refuses a name is probed unnamed, for its attributes.
        let refuses_name = |e: &BTreeSet<(String, String)>| {
            e.iter()
                .any(|(c, m)| c == "cells-unsupported-attribute" && m.contains("'name'"))
        };
        if refuses_name(&base) {
            report.unnamed = true;
            base = errors(&document(tag, &cx, false, "", ""));
        }
        if !base.is_empty() {
            report.unprobed = base.into_iter().map(|(c, m)| format!("{c}: {m}")).collect();
            tags.insert(tag.to_string(), report);
            continue;
        }
        let named = !report.unnamed;
        let empty = Vec::new();
        let props = e["properties"].as_array().unwrap_or(&empty);
        let is_deferred = |p: &Value| DEFERRED.iter().any(|(d, _)| Some(*d) == p["name"].as_str());
        let is_removed = |p: &Value| {
            REMOVED
                .iter()
                .any(|(t, n, _)| *t == tag && Some(*n) == p["name"].as_str())
        };
        report.deferred = props.iter().filter(|p| is_deferred(p)).count();
        report.removed = props.iter().filter(|p| is_removed(p)).count();
        report.properties = props.len() - report.deferred - report.removed;
        for p in props.iter().filter(|p| named && !is_deferred(p)) {
            let name = p["name"].as_str().unwrap_or("");
            let found = match (tag, name) {
                // A curve through points has no function (curve.functions):
                // probed of one made from two, and each by its index.
                ("curve", "f" | "fs") => {
                    let made = Context {
                        body: "(t, t^2)",
                        ..BARE
                    };
                    let index = if name == "fs" { "[1]" } else { "" };
                    errors(&document(
                        tag,
                        &made,
                        true,
                        "",
                        &format!("<p>$$x.{name}{index}(1)</p>"),
                    ))
                }
                _ => errors(&document(tag, &cx, true, "", &format!("<p>$x.{name}</p>"))),
            };
            // A removed property is loud, or it is a fault the probe says.
            if is_removed(p) {
                if !found.iter().any(|(c, _)| c == "doenet-e0106") {
                    report
                        .property_errors
                        .push(format!("{name}: removed in 0.8, but not an error"));
                }
                continue;
            }
            if found.iter().any(|(c, _)| c == "doenet-e0106") {
                report
                    .missing
                    .entry(kind_of(p))
                    .or_default()
                    .push(name.into());
            } else if let Some((c, _)) = found.iter().next() {
                report.property_errors.push(format!("{name}: {c}"));
            }
        }
        let set_by_context: Vec<&str> = cx
            .attrs
            .split_whitespace()
            .filter_map(|a| a.split('=').next())
            .collect();
        let attrs = e["attributes"].as_array().unwrap_or(&empty);
        for a in attrs {
            let name = a["name"].as_str().unwrap_or("");
            if UNIVERSAL.contains(&name) || set_by_context.contains(&name) {
                continue;
            }
            report.attributes += 1;
            let (with, value) = alongside(tag, name);
            let value = value.map_or_else(|| value_for(a), str::to_string);
            let value = value.replace('"', "&quot;");
            let found = errors(&document(
                tag,
                &cx,
                named,
                &format!("{with} {name}=\"{value}\""),
                "",
            ));
            if found
                .iter()
                .any(|(c, _)| c == "cells-unsupported-attribute")
            {
                report.refused.push(name.into());
            } else if let Some((c, _)) = found.iter().next() {
                report.attribute_errors.push(format!("{name}: {c}"));
            }
        }
        tags.insert(tag.to_string(), report);
    }
    write_reports(root, &tags, &not_in_cells);
}

fn write_reports(root: &str, tags: &BTreeMap<String, TagReport>, not_in_cells: &[String]) {
    let sum = |f: &dyn Fn(&TagReport) -> usize| tags.values().map(f).sum::<usize>();
    let probed: Vec<_> = tags.values().filter(|t| t.unprobed.is_empty()).collect();
    let props = sum(&|t| if t.unnamed { 0 } else { t.properties });
    let unreachable = sum(&|t| if t.unnamed { t.properties } else { 0 });
    let unnamed: Vec<&String> = tags
        .iter()
        .filter(|(_, t)| t.unnamed)
        .map(|(k, _)| k)
        .collect();
    let missing = sum(&|t| t.missing.values().map(Vec::len).sum());
    let attrs = sum(&|t| t.attributes);
    let refused = sum(&|t| t.refused.len());
    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    for t in tags.values() {
        for (k, v) in &t.missing {
            *by_kind.entry(k).or_default() += v.len();
        }
    }
    let pct = |a: usize, b: usize| {
        if b == 0 {
            0.0
        } else {
            100.0 * a as f64 / b as f64
        }
    };
    let summary = serde_json::json!({
        "shared_tags": tags.len(),
        "probed_tags": probed.len(),
        "unprobed_tags": tags.iter().filter(|(_, t)| !t.unprobed.is_empty()).map(|(k, _)| k).collect::<Vec<_>>(),
        "properties": props,
        "unreachable_properties": unreachable,
        "unnamed_tags": unnamed,
        "deferred_properties": sum(&|t| t.deferred),
        "deferred": DEFERRED.iter().map(|(n, i)| format!("{n} ({i})")).collect::<Vec<_>>(),
        "removed_properties": sum(&|t| t.removed),
        "missing_properties": missing,
        "missing_by_kind": by_kind,
        "property_errors": sum(&|t| t.property_errors.len()),
        "attributes": attrs,
        "refused_attributes": refused,
        "attribute_errors": sum(&|t| t.attribute_errors.len()),
        "schema_tags_not_in_cells": not_in_cells,
    });
    let tags_json: serde_json::Map<String, Value> =
        tags.iter().map(|(k, t)| (k.clone(), t.to_json())).collect();
    let json = serde_json::json!({ "summary": summary, "tags": tags_json });
    let json_path = format!("{root}/docs/property-probe.json");
    std::fs::write(
        &json_path,
        serde_json::to_string_pretty(&json).unwrap() + "\n",
    )
    .expect("write the JSON");

    let mut md = String::new();
    let _ = writeln!(
        md,
        "# Property and attribute probe\n\n\
         What `npm run probe -w @doenet/cells-core` finds of the schema's public \
         properties and attributes on the tags both cores have (#2981, #2866). \
         Generated; do not edit. The probe and its method are \
         `crates/cells-bench/src/bin/probe.rs`; the full lists are in \
         `property-probe.json`.\n"
    );
    let _ = writeln!(md, "## Summary\n");
    let _ = writeln!(md, "| | count | of | share |\n| --- | ---: | ---: | ---: |");
    let _ = writeln!(md, "| tags probed | {} | {} | |", probed.len(), tags.len());
    let _ = writeln!(
        md,
        "| properties missing | {missing} | {props} | {:.0}% |",
        pct(missing, props)
    );
    for (k, v) in &by_kind {
        let _ = writeln!(md, "| … {k} | {v} | | |");
    }
    let deferred: Vec<String> = DEFERRED
        .iter()
        .map(|(n, i)| format!("`{n}` ({i})"))
        .collect();
    let _ = writeln!(
        md,
        "| properties deferred, not probed: {} | {} | | |",
        deferred.join(", "),
        sum(&|t| t.deferred)
    );
    let _ = writeln!(
        md,
        "| properties removed in 0.8, each an error (`removed-in-0.8.md`) | {} | | |",
        sum(&|t| t.removed)
    );
    let _ = writeln!(
        md,
        "| attributes refused | {refused} | {attrs} | {:.0}% |",
        pct(refused, attrs)
    );
    let _ = writeln!(
        md,
        "| property references failing otherwise | {} | | |",
        sum(&|t| t.property_errors.len())
    );
    let _ = writeln!(
        md,
        "| attributes failing at the probe's value | {} | | |\n",
        sum(&|t| t.attribute_errors.len())
    );
    let _ = writeln!(
        md,
        "Properties counted on the tags that take a name. {} tags refuse `name`, \
         so none of their {unreachable} properties can be referenced: {}. Their \
         attributes are probed unnamed.\n",
        unnamed.len(),
        unnamed
            .iter()
            .map(|t| format!("`{t}`"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(
        md,
        "Attributes not tried: {} (every tag's naming and copying). Tags of the \
         schema the cells core does not have: {}.\n",
        UNIVERSAL
            .iter()
            .map(|a| format!("`{a}`"))
            .collect::<Vec<_>>()
            .join(", "),
        not_in_cells.len()
    );
    let unprobed: Vec<_> = tags
        .iter()
        .filter(|(_, t)| !t.unprobed.is_empty())
        .collect();
    if !unprobed.is_empty() {
        let _ = writeln!(md, "## Tags not probed\n");
        for (tag, t) in unprobed {
            let _ = writeln!(md, "- `{tag}`: {}", t.unprobed.join("; "));
        }
        let _ = writeln!(md);
    }
    let _ = writeln!(md, "## By tag\n");
    let _ = writeln!(
        md,
        "Missing properties by kind (meta, style, attribute echo, computed), and refused attributes.\n"
    );
    let _ = writeln!(
        md,
        "| tag | props missing | meta | style | echo | computed | attrs refused |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    for (tag, t) in tags.iter().filter(|(_, t)| t.unprobed.is_empty()) {
        let n = |k: &str| t.missing.get(k).map_or(0, Vec::len);
        let props = if t.unnamed {
            "unnamed".to_string()
        } else {
            format!(
                "{}/{}",
                t.missing.values().map(Vec::len).sum::<usize>(),
                t.properties
            )
        };
        let _ = writeln!(
            md,
            "| `{tag}` | {props} | {} | {} | {} | {} | {}/{} |",
            n("meta"),
            n("style"),
            n("attribute echo"),
            n("computed"),
            t.refused.len(),
            t.attributes
        );
    }
    std::fs::write(format!("{root}/docs/property-probe.md"), md).expect("write the report");
    eprintln!(
        "probe: {missing}/{props} properties missing ({:.0}%), {refused}/{attrs} attributes refused ({:.0}%), {} of {} tags probed",
        pct(missing, props),
        pct(refused, attrs),
        probed.len(),
        tags.len()
    );
}
