//! Every attribute that takes a value, on every tag, given in every way: by
//! a reference to a component of each fitting type, to an input before and
//! after a reader types, to a prop, an entry, an iteration, what a
//! conditional shows or a select picks, in an expression, by a function
//! (ATTRIBUTES-1.2). Each way shows a reader what the value written there
//! shows, or says why it doesn't; and a conditional that shows nothing, what
//! the tag without the attribute shows (VALUES-1.7).
//!
//! The schema (`doenet-schema.json`) lists the tags and their attributes.
//! Each is tried in a small document that holds the tag, with a value that
//! isn't its default. An attribute many tags have is tried on [`TAGS`] of
//! them, which share out the ways; `ATTRIBUTE_WAYS=all` tries every way on
//! every tag, and asks of each entry of the lists of what is known to go
//! wrong whether it still does; and
//! `ATTRIBUTE_WAYS_REPORT=<path>` writes what each way that differs shows.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use cells_core::testing::par_map;
use cells_core::testing::test_utils::{load, repo_root};
use cells_core::view::{DisplayFlags, View};
use cells_core::{DiagnosticKind, Document};
use serde_json::Value;

/// On how many tags an attribute of one meaning is tried.
const TAGS: usize = 3;

/// A tag's document: what is before it, the attributes it needs, what it
/// holds and what is after it.
type Context = (&'static str, &'static str, &'static str, &'static str);

fn context(tag: &str) -> Context {
    const G: &str = "<graph>";
    const E: &str = "</graph>";
    let in_point = |body| ("<graph><point>(1.2,2.3)", "", body, "</point></graph>");
    match tag {
        "point" => (G, "", "(3,4)<label>A</label>", E),
        "line" | "ray" => (G, r#"through="(1,2) (3,5)""#, "<label>A</label>", E),
        "lineSegment" => (G, r#"endpoints="(1,2) (3,5)""#, "<label>A</label>", E),
        "vector" => (G, r#"tail="(1,2)" head="(3,5)""#, "<label>A</label>", E),
        "polyline" | "polygon" | "triangle" => {
            (G, r#"vertices="(1,2) (3,5) (4,0)""#, "<label>A</label>", E)
        }
        "angle" => (G, r#"through="(1,2) (3,5) (4,0)""#, "", E),
        "circle" | "rectangle" | "regularPolygon" | "parabola" => (G, "", "<label>A</label>", E),
        "curve" => (G, r#"through="(1,2) (3,4) (5,1)""#, "<label>A</label>", E),
        "bezierControls" => (
            r#"<graph><curve through="(1,2) (3,4)">"#,
            "",
            "(1,1)",
            "</curve></graph>",
        ),
        "controlVectors" => (
            r#"<graph><curve through="(1,2) (3,4)"><bezierControls>"#,
            "",
            "(1,1)",
            "</bezierControls></curve></graph>",
        ),
        "function" => (G, "", "x^3-4x", E),
        "piecewiseFunction" => (G, "", "<function domain=\"(-1,1)\">x</function>", E),
        "clampFunction" | "wrapFunctionPeriodic" => (
            G,
            r#"lowerValue="1" upperValue="5""#,
            "<function>x^3</function>",
            E,
        ),
        "derivative" => (G, "", "<function>x^3</function>", E),
        "equilibriumPoint" => (G, "", "(3,4)", E),
        "equilibriumLine" | "equilibriumCurve" => (G, r#"through="(1,2) (3,4)""#, "", E),
        "endpoint" => (G, "", "(3,0)", E),
        "pegboard" | "cobwebPolyline" => (G, "", "", E),
        "regionBetweenCurves" => (G, "", "<function>x</function><function>2x</function>", E),
        "regionBetweenCurveXAxis" => (G, "", "<function>x</function>", E),
        "regionHalfPlane" => (G, "", "", E),
        "slopeField" => (G, "", "<function>x</function>", E),
        "vectorField" => (G, "", r#"<function variables="x y">(y,x)</function>"#, E),
        "bestFitLine" => (G, r#"data="(1,2) (3,5) (4,1)""#, "", E),
        "legend" => ("<graph><point>(1,2)</point>", "", "<label>A</label>", E),
        "constrainToGrid" | "constrainToGraph" | "attractToGrid" => in_point(""),
        "constrainTo" | "attractTo" => in_point(r#"<line through="(0,0) (1,1)"/>"#),
        "constraintUnion" | "attractToConstraint" => in_point("<constrainToGrid/>"),
        "constrainToInterior" => in_point(r#"<circle radius="1"/>"#),
        "graph" => ("", "", "<xLabel>u</xLabel><point>(3,4)</point>", ""),
        "xLabel" | "yLabel" => (G, "", "u", E),
        "image" => (G, r#"source="a.png""#, "", E),
        "annotations" => ("<graph><point>(1,2)</point>", "", "", E),
        "annotation" => (
            r#"<graph><point name="P">(1,2)</point><annotations>"#,
            r#"ref="$P""#,
            "",
            "</annotations></graph>",
        ),
        "collect" => (
            r#"<group name="hg"><point>(1,2)</point><point>(3,4)</point></group>"#,
            r#"from="$hg" componentType="point""#,
            "",
            "",
        ),
        "answer" => (
            "",
            "",
            r#"<mathInput name="hq"/><award><when>$hq = 1</when></award>"#,
            "",
        ),
        "award" => (
            r#"<answer><mathInput name="hq"/>"#,
            "",
            "<when>$hq = 1</when>",
            "</answer>",
        ),
        "when" => (
            r#"<answer><mathInput name="hq"/><award>"#,
            "",
            "$hq = 1",
            "</award></answer>",
        ),
        "considerAsResponses" => (
            r#"<answer><mathInput name="hq"/>"#,
            "",
            "$hq",
            r#"<award><when>$hq = 1</when></award></answer>"#,
        ),
        "repeat" => (
            "<p>",
            r#"for="1 2" valueName="v""#,
            "<number>$v</number>",
            "</p>",
        ),
        "repeatForSequence" => ("<p>", r#"valueName="v""#, "<number>$v</number>", "</p>"),
        "sampleMultivariateRandomNumber" => (
            "<p>",
            r#"type="hypergeometric" numInCategories="5 3 2" numDraws="3""#,
            "",
            "</p>",
        ),
        "feedback" => ("", r#"condition="true""#, "<p>yes</p>", ""),
        "case" => (
            "<conditionalContent>",
            r#"condition="true""#,
            "<p>yes</p>",
            "</conditionalContent>",
        ),
        "conditionalContent" => ("", r#"condition="true""#, "<p>yes</p>", ""),
        "select" => (
            "<p>",
            "",
            "<option><math>1</math></option><option><math>2</math></option>",
            "</p>",
        ),
        "option" => ("<p><select>", "", "1", "<option>2</option></select></p>"),
        "indexOf" | "searchSorted" => ("<p>", r#"target="20""#, "10 20 30", "</p>"),
        "functionIterates" => (
            r#"<function name="hf">2x</function><p>"#,
            r#"function="$hf" initialValue="1" numIterates="2""#,
            "",
            "</p>",
        ),
        "updateValue" | "triggerSet" | "callAction" => ("", "", "<label>A</label>", ""),
        "math" | "m" | "me" | "men" | "md" | "mdn" | "mrow" => ("", "", "x+1.23456789x+2", ""),
        "clampNumber" | "wrapNumberPeriodic" => (
            "<p>",
            r#"lowerValue="1" upperValue="5""#,
            "12345.6789",
            "</p>",
        ),
        "number" | "round" | "setSmallToZero" => ("<p>", "", "12345.6789", "</p>"),
        "integer" => ("<p>", "", "12", "</p>"),
        "list" | "sum" | "product" | "mean" | "median" | "variance" | "standardDeviation"
        | "min" | "max" | "count" | "mod" | "gcd" | "lcm" | "abs" | "sign" | "floor" | "ceil"
        | "cumulativeSum" | "cumulativeProduct" | "cumulativeMin" | "cumulativeMax"
        | "differences" | "argMin" | "argMax" | "sort" | "shuffle" | "sortIndices" | "tally"
        | "binCounts" | "chart" | "summaryStatistics" | "asList" => (
            "",
            "",
            "<number>3.14159</number><number>12</number><number>5</number>",
            "",
        ),
        "series" => ("<chart type=\"bar\">", "", "3 4", "</chart>"),
        "text" | "intComma" | "pluralize" | "p" | "em" | "alert" | "q" | "c" | "term" | "span"
        | "div" | "pre" | "blockQuote" | "latex" => ("", "", "1234567 dogs", ""),
        "split" => ("<p>", "", "a bc,d", "</p>"),
        "substitute" => ("<p>", r#"match="x" replacement="5""#, "x+y", "</p>"),
        "boolean" | "not" | "and" | "or" | "xor" | "iff" | "implies" => ("<p>", "", "1=1", "</p>"),
        "isInteger" | "isNumber" | "isBlank" => ("<p>", "", "3", "</p>"),
        "isBetween" => ("<p>", r#"limits="1 5""#, "3", "</p>"),
        "matchesPattern" => ("<p>", r#"pattern="()+x""#, "2+x", "</p>"),
        "hasSameFactoring" => (
            "<p>",
            "",
            "<math>(x-1)(x+1)</math><math>(x+1)(x-1)</math>",
            "</p>",
        ),
        "evaluate" => (
            r#"<function name="hf">2.3456x</function><p>"#,
            r#"function="$hf" input="3""#,
            "",
            "</p>",
        ),
        "extractMath" => (
            "<p>",
            r#"type="operand" operandNumber="1""#,
            "<math>a+b+c</math>",
            "</p>",
        ),
        "extractMathOperator" => ("<p>", "", "<math>a+b+c</math>", "</p>"),
        "solveEquations" => ("<p>", "", "x^2=2", "</p>"),
        "matrix" => ("<p>", "", "<row>1.23456 2</row><row>3 4</row>", "</p>"),
        "row" => ("<table>", "", "<cell>1</cell><cell>2</cell>", "</table>"),
        "column" => ("<table>", "", "<cell>1</cell><cell>2</cell>", "</table>"),
        "cell" => ("<table><row>", "", "1", "<cell>2</cell></row></table>"),
        "cellBlock" => ("<spreadsheet>", "", "<cell>1</cell>", "</spreadsheet>"),
        "table" | "tabular" => ("", "", "<row><cell>1</cell><cell>2</cell></row>", ""),
        "spreadsheet" => ("", "", "<row><cell>1</cell><cell>2</cell></row>", ""),
        "choice" => ("<choiceInput>", "", "a", "<choice>b</choice></choiceInput>"),
        "choiceInput" => (
            "",
            "",
            "<choice>a</choice><choice>b</choice><choice>c</choice>",
            "",
        ),
        "sideBySide" => ("", "", "<p>a</p><p>b</p>", ""),
        "sbsGroup" => ("", "", "<sideBySide><p>a</p><p>b</p></sideBySide>", ""),
        "stack" => ("<sideBySide>", "", "<p>a</p>", "<p>b</p></sideBySide>"),
        "li" => ("<ol>", "", "a", "</ol>"),
        "ol" | "ul" => ("", "", "<li>a</li><li>b</li>", ""),
        "atom" | "ion" => ("<p>", r#"symbol="Na""#, "", "</p>"),
        "electronConfiguration" => ("<p>", "", "1s^2", "</p>"),
        "orbitalDiagram" => ("", "", "(u d) (u)", ""),
        "odeSystem" => ("<p>", "", "-0.2x", "</p>"),
        "periodicSet" => ("<p>", r#"offsets="1" period="2""#, "", "</p>"),
        "interval" => ("<p>", "", "(1,2)", "</p>"),
        "coords" => ("<p>", "", "(1.23456,2)", "</p>"),
        "ref" => ("<p>", r#"to="https://a.b""#, "a", "</p>"),
        "video" => ("", r#"youtube="abc""#, "", ""),
        "lorem" => ("", r#"generateWords="3""#, "", ""),
        "paginator" => (
            "",
            r#"name="pg""#,
            "<section>a</section><section>b</section>",
            "",
        ),
        "styleDefinition" => (
            r#"<setup>"#,
            r#"styleNumber="5""#,
            "",
            r#"</setup><graph><line styleNumber="5" through="(1,2) (3,4)"/><polygon filled styleNumber="5" vertices="(1,2) (3,4) (0,0)"/><point styleNumber="5">(1,2)</point></graph><text styleNumber="5">a</text>"#,
        ),
        "stylePalette" => (
            "<setup>",
            "",
            "",
            r#"</setup><graph><point styleNumber="2">(1,2)</point></graph>"#,
        ),
        "feedbackDefinition" => ("<setup>", r#"code="a" text="b""#, "", "</setup>"),
        "subsetOfReals" => ("<p>", "", "(1,2) union (3,5)", "</p>"),
        "codeEditor" => ("", r#"prefill="<p>a</p>""#, "", ""),
        "module" => ("", "", "<p>a</p>", ""),
        "pretzel" => (
            "",
            "",
            "<problem><statement>a</statement><givenAnswer>b</givenAnswer></problem><problem><statement>c</statement><givenAnswer>d</givenAnswer></problem>",
            "",
        ),
        "matching" => (
            "",
            "",
            "<premise>a</premise><response>b</response><match/>",
            "",
        ),
        "cardSort" => ("", "", "<pile><label>A</label></pile><card>a</card>", ""),
        "card" | "pile" => ("<cardSort>", "", "a", "</cardSort>"),
        "premise" | "response" => ("<matching>", "", "a", "</matching>"),
        "parsons" => ("", "", "<block>a</block><block>b</block>", ""),
        "block" => ("<parsons>", "", "a", "<block>b</block></parsons>"),
        "setup" | "group" | "section" | "subsection" | "subsubsection" | "paragraphs" | "aside"
        | "objectives" | "problem" | "exercise" | "question" | "activity" | "example"
        | "definition" | "note" | "theorem" | "part" | "task" | "proof" | "problems"
        | "exercises" | "cascade" | "page" | "stickyGroup" | "solution" | "hint" | "statement"
        | "introduction" | "conclusion" | "figure" => {
            ("", "", r#"<title>T</title><p>a</p><answer>1</answer>"#, "")
        }
        "intersection" => (
            G,
            "",
            r#"<line through="(0,0) (1,1)"/><line through="(0,1) (1,0)"/>"#,
            E,
        ),
        "selectFromSequence"
        | "sequence"
        | "selectRandomNumbers"
        | "sampleRandomNumbers"
        | "selectPrimeNumbers"
        | "samplePrimeNumbers" => ("<p>", "", "", "</p>"),
        _ => ("", "", "", ""),
    }
}

/// What a value is: which components give it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind {
    Number,
    Boolean,
    Word,
    Math,
    Point,
    Numbers,
    Words,
    Points,
}

/// Attributes that name a component, or say how the document is made, and
/// take no value a reference gives.
const NO_VALUE: &[&str] = &[
    "name",
    "extend",
    "copy",
    "copyWithState",
    "xmlns",
    "componentType",
    "valueName",
    "indexName",
    "actionName",
    "authorName",
    "originalUrl",
    "licenseName",
    "authorUrl",
    "licenseUrl",
    "imageName",
    "asFileName",
    "mimeType",
    "staticName",
    "renderedName",
    "renameTo",
    "paginator",
    "forAnswer",
    "forObject",
    "ref",
    "updateWith",
    "triggerWith",
    "triggerWhenObjectsClicked",
    "triggerWhenObjectsFocused",
    "referencesAreResponses",
    "referencesAreFunctionSymbols",
    "video",
    "code",
    "lang",
    "numVariants",
    "uniqueVariants",
    "variantsToInclude",
    "variantsToExclude",
    "variantNames",
    "seeds",
    "variantDeterminesSeed",
    "selectForVariants",
    "sortByProp",
    "sortByComponent",
    "matches",
    "betweenLines",
    "function",
    "asList",
];

/// A value of attribute `name` that isn't its default, and another: written
/// as an author would.
fn value(tag: &str, a: &Value) -> Option<(Kind, String, String)> {
    use Kind::*;
    let name = a["name"].as_str().unwrap();
    let ty = a["type"].as_str().unwrap_or("");
    let v = |k: Kind, v: &str, o: &str| Some((k, v.to_string(), o.to_string()));
    if NO_VALUE.contains(&name) {
        return None;
    }
    match (tag, name) {
        ("ref" | "slider" | "selectPrimeNumbers" | "samplePrimeNumbers", "to") => {
            return if tag == "ref" {
                None
            } else {
                v(Number, "7", "5")
            };
        }
        ("collect" | "summaryStatistics", _)
        | (_, "source" | "youtube" | "target" | "newValue" | "bindValueTo")
        | ("subsetOfReals", "format") => return None,
        // Drawn anew when they change, so of another sample.
        ("samplePrimeNumbers" | "sampleRandomNumbers" | "sampleMultivariateRandomNumber", _)
            if name != "numSamples" =>
        {
            return None;
        }
        (
            "matrixInput"
            | "fractionInput"
            | "subsetOfRealsInput"
            | "orbitalDiagramInput"
            | "codeEditor",
            "prefill",
        ) => return None,
        ("booleanInput", "prefill") => return v(Boolean, "true", "false"),
        ("textInput", "prefill") => return v(Word, "cat", "dog"),
        ("mathInput", "prefill") => return v(Math, "x+1", "y"),
        ("slider", "initialValue") => return v(Number, "3", "4"),
        (_, "credit") => return v(Number, "0.5", "0.25"),
        (_, "colNum" | "rowNum") => return v(Number, "2", "3"),
        ("evaluate", "input") => return v(Number, "2", "3"),
        ("repeat", "for") => return v(Numbers, "1 3", "2 4"),
        ("number" | "math", "number") => return None,
        ("extractMath", "type") | ("selectRandomNumbers" | "sampleRandomNumbers", "type") => {
            return None;
        }
        _ => {}
    }
    match name {
        "styleNumber" => return v(Number, "2", "3"),
        "layer" => return v(Number, "3", "2"),
        "displayDigits" => return v(Number, "4", "2"),
        "displayDecimals" => return v(Number, "1", "3"),
        "displaySmallAsZero" => return v(Number, "0.5", "0.1"),
        "xMin" | "yMin" => return v(Number, "-5", "-7"),
        "xMax" | "yMax" => return v(Number, "5", "7"),
        "x" | "y" | "z" if ty != "numberList" => return v(Number, "1.5", "2.5"),
        "fillOpacity" | "fillPatternOpacity" | "lineOpacity" | "markerOpacity" | "minShrink"
        | "probability" | "splineTension" => return v(Number, "0.5", "0.25"),
        "width" if matches!(tag, "sideBySide" | "sbsGroup") => return v(Word, "40%", "30%"),
        "width" | "height" | "minComponentWidth" if ty == "componentSize" => {
            return v(Word, "120px", "50%");
        }
        "widths" | "margins" => return v(Words, "20% 30%", "10% 15%"),
        "variable" | "independentVariable" | "derivVariable" => return v(Word, "t", "u"),
        "variables" | "derivVariables" | "parameters" => return v(Word, "t", "u"),
        "equation" => return v(Math, "y=2x+1", "y=3x"),
        "domain" => return v(Math, "(0,2)", "(0,3)"),
        "through" | "vertices" | "endpoints" | "data" => {
            return v(Points, "(1,1) (2,3)", "(0,0) (4,1)");
        }
        "direction" if ty == "vector" => return v(Point, "(1,2)", "(3,1)"),
        "perpendicularTo" | "parallelTo" => return v(Point, "(1,2)", "(3,1)"),
        "minima" | "maxima" | "extrema" => return v(Points, "(1,1) (2,3)", "(0,0) (4,1)"),
        "grid" => return v(Word, "dense", "medium"),
        "parMin" | "parMax" => return v(Number, "0.5", "0.25"),
        "pattern" => return v(Math, "()+y", "()+z"),
        "symbol" => return v(Word, "Fe", "Na"),
        "labels" => return v(Word, "roman", "alpha"),
        "marker" => return v(Word, "square", "circle"),
        "atomicNumber" => return v(Number, "3", "5"),
        "labelPosition" => return v(Word, "left", "bottom"),
        "match" | "replacement" => return v(Math, "y", "z"),
        _ => {}
    }
    let default = &a["defaultValue"];
    if let Some(values) = a["values"].as_array() {
        let values: Vec<&str> = values.iter().filter_map(Value::as_str).collect();
        if values == ["true", "false"] {
            return match default.as_bool() {
                Some(true) => v(Boolean, "false", "true"),
                _ => v(Boolean, "true", "false"),
            };
        }
        let is_default = |w: &&str| default.as_str() == Some(w) || matches!(*w, "true" | "false");
        let mut others = values.iter().rev().copied().filter(|w| !is_default(w));
        let one = others.next()?;
        return v(Word, one, others.next().unwrap_or(values[0]));
    }
    match ty {
        "boolean" => v(Boolean, "true", "false"),
        "integer" | "number" | "_componentWithSelectableType" => match default.as_f64() {
            Some(2.0) => v(Number, "3", "4"),
            _ => v(Number, "2", "3"),
        },
        "math" => v(Math, "3", "4"),
        "text" | "keyword" | "latex" => v(Word, "red", "blue"),
        "point" | "coords" => v(Point, "(1,2)", "(3,1)"),
        "numberList" | "_componentListWithSelectableType" | "mathList" => v(Numbers, "1 3", "2 4"),
        "textList" => v(Words, "a b", "c d"),
        _ => None,
    }
}

/// What a way gives: the value, or nothing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gives {
    Value,
    /// Nothing at all: as the attribute not written.
    Nothing,
}

/// What a reader does before the comparison.
#[derive(Clone)]
enum Do {
    No,
    /// Types the value in `h`, math or text.
    Math(String),
    Text(String),
    /// Sets the boolean input `h`.
    Check(bool),
}

struct Way {
    name: &'static str,
    /// What the document holds for it, after the tag.
    held: String,
    /// What is written in the attribute.
    attribute: String,
    gives: Gives,
    does: Do,
    /// The repeat the tag is in.
    around: Option<String>,
}

fn ways(kind: Kind, v: &str, o: &str) -> Vec<Way> {
    use Kind::*;
    let mut out = Vec::new();
    let mut way = |name, held: String, attribute: &str| {
        out.push(Way {
            name,
            held,
            attribute: attribute.to_string(),
            gives: Gives::Value,
            does: Do::No,
            around: None,
        });
    };
    // The component of its own type.
    let of = |v: &str| match kind {
        Number => format!("<number>{v}</number>"),
        Boolean => format!("<boolean>{v}</boolean>"),
        Word => format!("<text>{v}</text>"),
        Math => format!("<math>{v}</math>"),
        Point => format!("<point>{v}</point>"),
        Numbers => format!("<list>{v}</list>"),
        Words => format!(r#"<list type="text">{v}</list>"#),
        Points => format!(r#"<list type="point">{v}</list>"#),
    };
    let named = |x: String| x.replacen('>', r#" name="h">"#, 1);
    let list = matches!(kind, Numbers | Words | Points);
    way("its type", named(of(v)), "$h");
    way(
        "group",
        format!(r#"<group name="h">{}</group>"#, of(v)),
        "$h",
    );
    way(
        "select",
        format!(r#"<select name="h"><option>{}</option></select>"#, of(v)),
        "$h",
    );
    way(
        "extend",
        format!("{}<group>{}</group>", named(of(v)), ""),
        "$h",
    );
    way(
        "case",
        format!(
            r#"<booleanInput name="hb" prefill="true"/><conditionalContent name="h"><case condition="$hb">{}</case><else>{}</else></conditionalContent>"#,
            of(v),
            of(o)
        ),
        "$h",
    );
    way(
        "shown",
        format!(
            r#"<booleanInput name="hb" prefill="true"/><conditionalContent name="h" condition="$hb">{}</conditionalContent>"#,
            of(v)
        ),
        "$h",
    );
    if !list {
        way(
            "iteration",
            format!(
                r#"<repeat name="h" for="1 2" valueName="hv">{}</repeat>"#,
                of(v)
            ),
            "$h[2]",
        );
        let ty = match kind {
            Number => "number",
            Boolean => "boolean",
            Word => "text",
            Math => "math",
            _ => "point",
        };
        way(
            "entry",
            format!(r#"<list type="{ty}" name="h">{} {}</list>"#, of(o), of(v)),
            "$h[2]",
        );
        way("text", format!(r#"<text name="h">{v}</text>"#), "$h");
        way(
            "its value",
            named(of(v)),
            match kind {
                Point => "$h.coords",
                _ => "$h.value",
            },
        );
    }
    match kind {
        Number => {
            let n: f64 = v.parse().unwrap();
            way("math", format!(r#"<math name="h">{v}</math>"#), "$h");
            way(
                "prop",
                format!(r#"<point name="h">({v},1)</point>"#),
                "$h.x",
            );
            way(
                "sum",
                format!(r#"<number name="h">{}</number>"#, n - 1.0),
                "$h+1",
            );
            way(
                "multiple",
                format!(r#"<number name="h">{}</number>"#, n / 2.0),
                "2$h",
            );
            way(
                "sum of math",
                format!(r#"<math name="h">{}</math>"#, n - 1.0),
                "$h+1",
            );
            way(
                "function",
                r#"<function name="h">x</function>"#.into(),
                &format!("$$h({v})"),
            );
            way(
                "slider",
                format!(r#"<slider name="h" from="-20" to="20" step="0.25" initialValue="{v}"/>"#),
                "$h",
            );
            way("iteration's value", r#"<repeatForSequence name="h" from="1" to="3" valueName="hv"><number>$hv</number></repeatForSequence>"#.to_string(), &format!("$h[2]+{}", n - 2.0));
        }
        Boolean => {
            way(
                "comparison",
                r#"<number name="h">3</number>"#.into(),
                if v == "true" { "$h > 2" } else { "$h > 5" },
            );
            way(
                "not",
                format!(r#"<boolean name="h">{o}</boolean>"#),
                "not $h",
            );
            way(
                "prop",
                format!(r#"<point name="h" fixed="{v}">(1,1)</point>"#),
                "$h.fixed",
            );
        }
        Word => {
            way(
                "choice",
                format!(
                    r#"<choiceInput name="h" preselectChoice="1"><choice>{v}</choice><choice>{o}</choice></choiceInput>"#
                ),
                "$h",
            );
            if let Some((i, _)) = v.char_indices().nth(1) {
                way(
                    "beside text",
                    format!(r#"<text name="h">{}</text>"#, &v[i..]),
                    &format!("{}$h", &v[..i]),
                );
            }
        }
        Math => {
            way(
                "prop",
                format!(r#"<point name="h">({v},1)</point>"#),
                "$h.x",
            );
            if !v.starts_with("()") {
                way(
                    "function",
                    r#"<function name="h" symbolic>x</function>"#.into(),
                    &format!("$$h({v})"),
                );
            }
        }
        Point => {
            let (x, y) = v.trim_matches(['(', ')']).split_once(',').unwrap();
            way("math", format!(r#"<math name="h">{v}</math>"#), "$h");
            way("vector", format!(r#"<vector name="h">{v}</vector>"#), "$h");
            way(
                "coordinate",
                format!(r#"<number name="h">{x}</number>"#),
                &format!("($h,{y})"),
            );
            way(
                "coordinates",
                format!(r#"<math name="h">{x}</math><math name="k">{y}</math>"#),
                "($h,$k)",
            );
            way(
                "prop",
                format!(r#"<graph><circle name="h" center="{v}"/></graph>"#),
                "$h.center",
            );
        }
        Numbers | Words => {
            let (a, b) = v.split_once(' ').unwrap();
            let one = if kind == Numbers { "number" } else { "text" };
            way(
                "first",
                format!(r#"<{one} name="h">{a}</{one}>"#),
                &format!("$h {b}"),
            );
            way(
                "each",
                format!(r#"<{one} name="h">{a}</{one}><{one} name="k">{b}</{one}>"#),
                "$h $k",
            );
            way(
                "repeat",
                format!(
                    r#"<repeat name="h" for="{v}" type="{one}" valueName="hv"><{one}>$hv</{one}></repeat>"#
                ),
                "$h",
            );
            if kind == Numbers {
                way(
                    "math list",
                    format!(r#"<list type="math" name="h">{v}</list>"#),
                    "$h",
                );
            }
        }
        Points => {
            let (a, b) = v.split_once(' ').unwrap();
            way(
                "first",
                format!(r#"<point name="h">{a}</point>"#),
                &format!("$h {b}"),
            );
            way(
                "each",
                format!(r#"<point name="h">{a}</point><point name="k">{b}</point>"#),
                "$h $k",
            );
            way(
                "math list",
                format!(r#"<list type="math" name="h">{v}</list>"#),
                "$h",
            );
            way(
                "prop",
                format!(r#"<graph><polyline name="h" vertices="{v}"/></graph>"#),
                "$h.vertices",
            );
            way(
                "collect",
                format!(
                    r#"<group name="hh"><point>{a}</point><point>{b}</point></group><collect name="h" componentType="point" from="$hh"/>"#
                ),
                "$h",
            );
        }
    }
    let mut last = |name, held: String, gives, does| {
        out.push(Way {
            name,
            held,
            attribute: "$h".into(),
            gives,
            does,
            around: None,
        });
    };
    // Inputs, as they start and once a reader has typed.
    let commas = v.replace(' ', ",");
    let other = o.replace(' ', ",");
    if matches!(kind, Number | Math | Point | Numbers | Points) {
        let list = if list { " list" } else { "" };
        let input = |v: &str| format!(r#"<mathInput name="h"{list} prefill="{v}"/>"#);
        last("math input", input(&commas), Gives::Value, Do::No);
        last(
            "math input typed",
            input(&other),
            Gives::Value,
            Do::Math(commas.clone()),
        );
    }
    if matches!(kind, Number | Word | Boolean) {
        let input = |v: &str| format!(r#"<textInput name="h" prefill="{v}"/>"#);
        last("text input", input(v), Gives::Value, Do::No);
        last(
            "text input typed",
            input(o),
            Gives::Value,
            Do::Text(v.to_string()),
        );
    }
    if kind == Boolean {
        let input = |v: &str| format!(r#"<booleanInput name="h" prefill="{v}"/>"#);
        last("boolean input", input(v), Gives::Value, Do::No);
        last(
            "boolean input set",
            input(o),
            Gives::Value,
            Do::Check(v == "true"),
        );
    }
    let shown = |b: &str| {
        format!(
            r#"<booleanInput name="hb" prefill="{b}"/><conditionalContent name="h" condition="$hb">{}</conditionalContent>"#,
            of(v)
        )
    };
    last("nothing", shown("false"), Gives::Nothing, Do::No);
    last("shown later", shown("false"), Gives::Value, Do::Check(true));
    last(
        "hidden later",
        shown("true"),
        Gives::Nothing,
        Do::Check(false),
    );
    if !list {
        let ty = match kind {
            Number => "number",
            Boolean => "boolean",
            Word => "text",
            _ => "math",
        };
        out.push(Way {
            name: "repeat's value",
            held: String::new(),
            attribute: "$hv".into(),
            gives: Gives::Value,
            does: Do::No,
            around: Some(format!(r#"<repeat for="{v}" type="{ty}" valueName="hv">"#)),
        });
        if kind == Number {
            let n: f64 = v.parse().unwrap();
            out.push(Way {
                name: "repeat's index",
                held: String::new(),
                attribute: format!("$hi+{}", n - 1.0),
                gives: Gives::Value,
                does: Do::No,
                around: Some(r#"<repeatForSequence length="1" indexName="hi">"#.into()),
            });
        }
    }
    out
}

/// The document of `tag` with `attribute` written as `written`, if it is.
fn document(tag: &str, attribute: &str, written: Option<&str>, way: Option<&Way>) -> String {
    let (before, attrs, body, after) = context(tag);
    // Not one the tag has in every document, which this one is instead of.
    let attrs = without(attrs, attribute);
    // A point's coordinates are its content, where it has any.
    let coordinate = matches!(attribute, "x" | "y" | "z" | "xs" | "coords");
    let body = if coordinate && tag.ends_with("oint") {
        ""
    } else {
        body
    };
    let given = written.map_or_else(String::new, |w| format!(r#"{attribute}="{w}""#));
    let (open, close) = match way.and_then(|w| w.around.as_deref()) {
        Some(open) => {
            let tag = &open[1..open.find(' ').unwrap()];
            (open.to_string(), format!("</{tag}>"))
        }
        None => Default::default(),
    };
    let held = way.map_or("", |w| &w.held);
    format!(
        r#"<section name="seen">{open}{before}<{tag} name="x" {attrs} {given}>{body}</{tag}>{after}{close}</section><section name="held">{held}</section>"#
    )
}

/// `attrs` without the one named `attribute`.
fn without(attrs: &str, attribute: &str) -> String {
    let start = format!(r#"{attribute}=""#);
    match attrs.find(&start) {
        Some(i) => {
            let end = i + start.len() + attrs[i + start.len()..].find('"').unwrap() + 1;
            format!("{}{}", &attrs[..i], &attrs[end..])
        }
        None => attrs.to_string(),
    }
}

/// What a reader sees of `doc`, but for what the value comes from, and the
/// names a load gives.
fn seen(doc: &Document) -> Value {
    let root = View::new(doc, DisplayFlags::default(), Default::default()).tree(doc);
    let tree = serde_json::to_value(root).unwrap();
    let elements = &tree["elements"];
    let find = |id: &Value| match elements {
        Value::Array(all) => all.iter().find(|e| e["id"] == *id).cloned(),
        Value::Object(all) => all.get(&id.to_string()).cloned(),
        _ => None,
    };
    let root = find(&tree["root"]).unwrap_or_else(|| panic!("{tree}"));
    resolve(&root, &find, 0)
}

/// Whether the text is a number's, and it.
fn resolve(v: &Value, find: &dyn Fn(&Value) -> Option<Value>, depth: usize) -> Value {
    match v {
        Value::Object(o) => {
            let mut out = serde_json::Map::new();
            for (k, x) in o {
                if matches!(
                    k.as_str(),
                    "id" | "node" | "sourceRange" | "range" | "htmlId" | "position"
                ) {
                    continue;
                }
                let x = match x {
                    Value::Array(kids) if k == "children" && depth < 60 => {
                        // The document holds what is seen, then what isn't.
                        let n = if depth == 0 { 1 } else { kids.len() };
                        kids.iter()
                            .take(n)
                            .map(|c| {
                                let id = c.get("id").unwrap_or(c);
                                match find(id) {
                                    Some(e) => resolve(&e, find, depth + 1),
                                    None => c.clone(),
                                }
                            })
                            .collect()
                    }
                    x => resolve(x, find, depth + 1),
                };
                out.insert(k.clone(), x);
            }
            Value::Object(out)
        }
        Value::Array(a) => a.iter().map(|x| resolve(x, find, depth + 1)).collect(),
        Value::Number(n) => {
            let x = n.as_f64().unwrap();
            serde_json::json!((x * 1e9).round() / 1e9 + 0.0)
        }
        v => v.clone(),
    }
}

/// Where two views first differ.
fn difference(a: &Value, b: &Value, at: &str) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let keys: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
            keys.into_iter().find_map(|k| {
                let null = Value::Null;
                difference(
                    x.get(k).unwrap_or(&null),
                    y.get(k).unwrap_or(&null),
                    &format!("{at}.{k}"),
                )
            })
        }
        (Value::Array(x), Value::Array(y)) => (x.iter().zip(y))
            .enumerate()
            .find_map(|(i, (p, q))| difference(p, q, &format!("{at}.{i}")))
            .or_else(|| (x.len() != y.len()).then(|| format!("{at}: {} for {}", y.len(), x.len()))),
        _ if a == b => None,
        // Not told apart by what draws it.
        (Value::Null, b) | (b, Value::Null)
            if *b == false || at.ends_with(".layer") && *b == 0.0 =>
        {
            None
        }
        _ => {
            let short = |v: &Value| v.to_string().chars().take(60).collect::<String>();
            Some(format!(
                "{}: {} for {}",
                at.rsplit(".children.").next().unwrap(),
                short(b),
                short(a)
            ))
        }
    }
}

/// The codes of the errors and warnings of `doc`, and of its infos.
fn said(doc: &Document) -> (BTreeSet<&'static str>, BTreeSet<&'static str>) {
    let of = |loud: bool| {
        (doc.diagnostics().iter())
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .filter(|d| (d.kind != DiagnosticKind::Info) == loud)
            .map(|d| d.code)
            .collect()
    };
    (of(true), of(false))
}

#[derive(Clone)]
enum Shown {
    /// The load failed, or panicked.
    Broken(String),
    View(Value, BTreeSet<&'static str>, BTreeSet<&'static str>),
}

/// The documents shown as they start, for what a reader does next.
type Kept = BTreeMap<String, Document>;

fn show(source: &str, does: &Do, kept: &mut Kept) -> Shown {
    let shown = catch_unwind(AssertUnwindSafe(|| {
        let mut doc = match kept.remove(source).map_or_else(|| load(source), Ok) {
            Ok(doc) => doc,
            Err(e) => return Shown::Broken(e.to_string()),
        };
        match does {
            Do::No => {}
            Do::Math(v) => drop(common::type_into(&mut doc, "h", v)),
            Do::Text(v) => {
                let id = doc.typed_text(v);
                common::set_unchecked(&mut doc, "h", "value", id);
            }
            Do::Check(b) => {
                let name = if doc.resolve_path("hb").is_some() {
                    "hb"
                } else {
                    "h"
                };
                common::set_unchecked(&mut doc, name, "value", f64::from(u8::from(*b)));
            }
        }
        let (loud, infos) = said(&doc);
        // A sample is drawn anew: how much there is of it is the same.
        let view = match source.contains("<sample") {
            true => seen(&doc).to_string().matches("children").count().into(),
            false => seen(&doc),
        };
        if matches!(does, Do::No) {
            kept.insert(source.to_string(), doc);
        }
        Shown::View(view, loud, infos)
    }));
    shown.unwrap_or_else(|panic| {
        let said = (panic.downcast_ref::<String>().map(String::as_str))
            .or_else(|| panic.downcast_ref::<&str>().copied());
        Shown::Broken(format!("panics: {}", said.unwrap_or("no message")))
    })
}

/// How a way went.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Went {
    Same,
    /// The same, and the info that it may come to show nothing is missing.
    Untold,
    Refused,
    Silent,
    Broken,
}

struct Row {
    tag: String,
    attribute: String,
    way: &'static str,
    went: Went,
    what: String,
    source: String,
}

/// A tag and an attribute of it, with the two values it is given.
type Tried = (String, String, Kind, String, String);

/// Whether every way is tried on every tag.
fn all() -> bool {
    std::env::var("ATTRIBUTE_WAYS").is_ok_and(|v| v == "all")
}

/// Each tag and attribute tried, and its share of the ways: those whose place
/// is the first number, modulo the second.
fn tried() -> Vec<(Tried, usize, usize)> {
    let path = repo_root().join("../static-assets/src/generated/doenet-schema.json");
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let all = all();
    let only = std::env::var("ATTRIBUTE_WAYS_ONLY").ok();
    let mut of: BTreeMap<String, Vec<Tried>> = BTreeMap::new();
    for e in schema["elements"].as_array().unwrap() {
        let tag = e["name"].as_str().unwrap();
        for a in e["attributes"].as_array().unwrap() {
            let name = a["name"].as_str().unwrap();
            if only
                .as_ref()
                .is_some_and(|o| !o.split(',').any(|o| o == name || o == tag))
            {
                continue;
            }
            if let Some((kind, v, o)) = value(tag, a) {
                let key = format!("{name} {kind:?} {v}");
                of.entry(key)
                    .or_default()
                    .push((tag.to_string(), name.to_string(), kind, v, o));
            }
        }
    }
    let mut out = Vec::new();
    for (i, (_, tags)) in of.into_iter().enumerate() {
        let n = if all {
            tags.len()
        } else {
            TAGS.min(tags.len())
        };
        // Spread over the tags that have it, from another one for each.
        let (step, m) = (tags.len() / n, tags.len());
        out.extend((0..n).map(|k| {
            let (at, of) = if all { (0, 1) } else { (k, n) };
            (tags[(i + k * step) % m].clone(), at, of)
        }));
    }
    out
}

/// What a document without the attribute shows, which several have.
fn bare(source: &str) -> Shown {
    static SHOWN: Mutex<BTreeMap<String, Shown>> = Mutex::new(BTreeMap::new());
    if let Some(shown) = SHOWN.lock().unwrap().get(source) {
        return shown.clone();
    }
    let shown = show(source, &Do::No, &mut Kept::new());
    (SHOWN.lock().unwrap()).insert(source.to_string(), shown.clone());
    shown
}

fn rows() -> Vec<Row> {
    let tried = tried();
    let rows = par_map(&tried, |((tag, attribute, kind, v, o), at, of)| {
        let mut rows = Vec::new();
        let mut row = |way, went, what: String, source: String| {
            rows.push(Row {
                tag: tag.clone(),
                attribute: attribute.clone(),
                way,
                went,
                what,
                source,
            });
        };
        let mut kept = Kept::new();
        let written = show(&document(tag, attribute, Some(v), None), &Do::No, &mut kept);
        let bare = bare(&document(tag, attribute, None, None));
        for way in ways(*kind, v, o).into_iter().skip(*at).step_by(*of) {
            // What an input starts with is read once.
            let starts = attribute.starts_with("prefill") || attribute == "initialValue";
            if starts && !matches!(way.does, Do::No) {
                continue;
            }
            let source = document(tag, attribute, Some(&way.attribute), Some(&way));
            let in_repeat;
            let wanted = match (way.gives, &way.around) {
                (Gives::Nothing, _) => &bare,
                (Gives::Value, None) => &written,
                (Gives::Value, Some(_)) => {
                    in_repeat = show(
                        &document(tag, attribute, Some(v), Some(&way)),
                        &Do::No,
                        &mut kept,
                    );
                    &in_repeat
                }
            };
            let Shown::View(want, loud, infos) = wanted else {
                let Shown::Broken(what) = wanted else {
                    unreachable!()
                };
                row("written", Went::Broken, what.clone(), source);
                break;
            };
            let (went, what) = match show(&source, &way.does, &mut kept) {
                Shown::Broken(what) => (Went::Broken, what),
                Shown::View(got, l, i) => match difference(want, &got, "") {
                    None if way.gives == Gives::Nothing
                        && l.is_subset(loud)
                        && i.is_subset(infos) =>
                    {
                        (Went::Untold, String::new())
                    }
                    None => (Went::Same, String::new()),
                    // The style nothing gives, described.
                    Some(d)
                        if way.gives == Gives::Nothing
                            && d.contains("selectedStyle: {")
                            && d.ends_with("for null") =>
                    {
                        (Went::Same, String::new())
                    }
                    Some(d) => {
                        let more: Vec<_> = l.difference(loud).copied().collect();
                        let info: Vec<_> = i.difference(infos).copied().collect();
                        if more.is_empty() {
                            (Went::Silent, format!("{d} {info:?}"))
                        } else {
                            (Went::Refused, more.join(" "))
                        }
                    }
                },
            };
            row(way.name, went, what, source);
        }
        rows
    });
    rows.into_iter().flatten().collect()
}

/// A table of how the ways went, by `key`.
fn table(rows: &[Row], key: impl Fn(&Row) -> String) -> String {
    let mut by: BTreeMap<String, BTreeMap<Went, usize>> = BTreeMap::new();
    for r in rows {
        *by.entry(key(r)).or_default().entry(r.went).or_default() += 1;
    }
    let count = |c: &BTreeMap<Went, usize>, w| c.get(&w).copied().unwrap_or(0);
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|(_, c)| std::cmp::Reverse(count(c, Went::Silent) + count(c, Went::Broken)));
    let mut out = String::new();
    for (k, c) in by {
        let [same, untold, refused, silent, broken] = [
            Went::Same,
            Went::Untold,
            Went::Refused,
            Went::Silent,
            Went::Broken,
        ]
        .map(|w| count(&c, w));
        if untold + refused + silent + broken != 0 {
            writeln!(out, "{k:28} same {same:5} untold {untold:5} refused {refused:5} silent {silent:5} broken {broken}").unwrap();
        }
    }
    out
}

/// The attributes, each with its tags, that a conditional showing nothing
/// still gives something, or leaves the tag without what the attribute makes:
/// a condition that is no value is false, and a count made at load is its own.
/// Take one out when it is as if not written.
const NOTHING: &[(&str, &[&str])] = &[
    ("anchor", &["image"]),
    ("bins", &["binCounts"]),
    ("categories", &["tally"]),
    ("center", &["rectangle"]),
    ("charge", &["ion"]),
    ("condition", &["case", "conditionalContent", "feedback"]),
    ("derivVariable", &["derivative"]),
    ("derivVariables", &["derivative"]),
    ("disabled", &["constraintUnion"]),
    (
        "expand",
        &[
            "evaluate",
            "extractMath",
            "interval",
            "matrix",
            "subsetOfReals",
        ],
    ),
    ("for", &["repeat"]),
    ("generateParagraphs", &["lorem"]),
    ("generateSentences", &["lorem"]),
    ("generateWords", &["lorem"]),
    ("head", &["vector"]),
    ("indent", &["block"]),
    ("initialValue", &["functionIterates"]),
    ("labelPosition", &["endpoint", "equilibriumPoint", "point"]),
    ("layer", &["legend"]),
    ("licenseCodes", &["image"]),
    ("match", &["substitute"]),
    ("numIterates", &["functionIterates"]),
    ("numSamples", &["samplePrimeNumbers", "sampleRandomNumbers"]),
    ("operandNumber", &["extractMath"]),
    ("parameters", &["matchesPattern"]),
    ("prefillDenominator", &["fractionInput"]),
    ("prefillNumerator", &["fractionInput"]),
    ("replacement", &["substitute"]),
    ("submitLabel", &["answer"]),
    ("symbol", &["atom", "ion"]),
    ("text", &["annotation"]),
    ("through", &["equilibriumCurve"]),
    ("triggerWhen", &["callAction", "triggerSet"]),
    (
        "upperValue",
        &["wrapFunctionPeriodic", "wrapNumberPeriodic"],
    ),
    ("variable", &["derivative", "function", "piecewiseFunction"]),
    (
        "variables",
        &["derivative", "function", "piecewiseFunction"],
    ),
    ("xTickScaleFactor", &["graph"]),
    ("yTickScaleFactor", &["graph"]),
];

/// Those with no info that they may come to hold nothing: most are lists,
/// which have no entry for it then (VALUES-1.7).
const UNTOLD: &[(&str, &[&str])] = &[
    ("bins", &["chart"]),
    ("boundaryValues", &["regionBetweenCurveXAxis"]),
    ("categories", &["chart"]),
    ("condition", &["else"]),
    ("disabled", &["asList", "else", "response"]),
    ("exclude", &["animateFromSequence"]),
    ("excludeMatches", &["matchesPattern"]),
    ("fixLocation", &["asList", "else", "response"]),
    ("fixed", &["asList", "else", "response"]),
    ("hide", &["asList", "else", "response"]),
    ("initialConditions", &["odeSystem"]),
    ("isResponse", &["asList", "else"]),
    ("numbers", &["callAction"]),
    ("offsets", &["periodicSet"]),
    ("styleNumber", &["asList", "case", "else", "response"]),
    ("throughSlopes", &["derivative", "function"]),
    ("triggerWhen", &["updateValue"]),
    ("variable", &["hasSameFactoring"]),
    ("variables", &["bestFitLine", "solveEquations"]),
];

/// Those a way gives another value than the one written, with no message:
/// what shows only beside another attribute, or what the setting can't be by
/// a reference.
const SILENT: &[(&str, &[&str])] = &[
    ("colSpan", &["cell"]),
    ("grid", &["graph"]),
    ("hiddenColumns", &["spreadsheet"]),
    ("hiddenRows", &["spreadsheet"]),
    ("hide", &["controlVectors"]),
    ("numInputs", &["function"]),
    ("numOutputs", &["function"]),
    ("pointNumber", &["controlVectors"]),
    ("postponeRendering", &["aside", "proof"]),
    ("prefillLatex", &["mathInput"]),
    ("simplify", &["evaluate"]),
    ("through", &["curve", "ray"]),
];

/// Whether `known` has the attribute of `r` on its tag.
fn is_known(known: &[(&str, &[&str])], r: &Row) -> bool {
    (known.iter()).any(|(a, tags)| *a == r.attribute && tags.contains(&r.tag.as_str()))
}

#[test]
fn every_attribute_is_the_same_however_its_value_is_given() {
    let rows = rows();
    if let Ok(path) = std::env::var("ATTRIBUTE_WAYS_REPORT") {
        let mut out = format!(
            "{}\n{}\n",
            table(&rows, |r| r.way.to_string()),
            table(&rows, |r| r.attribute.clone())
        );
        for r in rows.iter().filter(|r| r.went != Went::Same) {
            writeln!(
                out,
                "{:?}\t{}\t<{} {}>\t{}\t{}",
                r.went, r.way, r.tag, r.attribute, r.what, r.source
            )
            .unwrap();
        }
        std::fs::write(path, out).unwrap();
    }
    let holds_nothing = |r: &Row| matches!(r.way, "nothing" | "hidden later");
    let known = |r: &Row| match r.went {
        Went::Same | Went::Refused => true,
        Went::Untold => is_known(UNTOLD, r),
        Went::Silent => is_known(SILENT, r) || holds_nothing(r) && is_known(NOTHING, r),
        Went::Broken => false,
    };
    let mut wrong: Vec<String> = (rows.iter().filter(|r| !known(r)))
        .map(|r| {
            let (tag, attribute) = (&r.tag, &r.attribute);
            format!(
                "{:?} <{tag} {attribute}> by {}: {}\n  {}",
                r.went, r.way, r.what, r.source
            )
        })
        .collect();
    // One that is right now comes off its list, asked where every way of it
    // is tried.
    let lists = [
        (NOTHING, Went::Silent),
        (UNTOLD, Went::Untold),
        (SILENT, Went::Silent),
    ];
    for (list, went) in lists.into_iter().filter(|_| all()) {
        for (attribute, tags) in list {
            for tag in *tags {
                let of = |r: &&Row| r.tag == *tag && r.attribute == *attribute;
                let mut tried = rows.iter().filter(of).peekable();
                if tried.peek().is_some() && !tried.any(|r| r.went == went) {
                    wrong.push(format!(
                        "<{tag} {attribute}> is no longer {went:?}: take it out of its list"
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} ways go wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
