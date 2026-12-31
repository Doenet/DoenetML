//! The compile's findings over the template graph (ADR 0032, step 8) on
//! documents of its own: the diagnostics the check gives each, word for
//! word, apart from accessibility's. They are what the check gave when the
//! template graph was held to the abstract build it replaced, on these and
//! every other document, and agreed: the refuse warnings, the prefill rule
//! and the elements that cannot be built. What the graph reads of every
//! build is `tests/load_check_is_sound.rs`'s.

use cells_core::testing::par_map;
use cells_core::testing::test_utils::dast_json;

/// A document, and the check's diagnostics of it, accessibility's aside.
type Findings = (&'static str, &'static str, &'static [&'static str]);

/// Requests the program refuses or drops, and one it lands: the refuse
/// warnings.
const REFUSALS: &[Findings] = &[
    (
        "refused-min",
        r#"<numberInput name="n" value="2"/><graph><point name="p" x="min($n, $n + 1)" y="0"/></graph>"#,
        &[
            "a request on 'p.x' is refused: the value it would write, 'n.value', reaches it along more than one path, so the request could not land where it asks",
        ],
    ),
    (
        // Neither does a product (ADR 0026, amended): dropped, with no
        // diagnostic.
        "dropped-square",
        r#"<numberInput name="n" value="2"/><graph><point name="p" x="$n * $n" y="0"/></graph>"#,
        &[],
    ),
    (
        "refused-two-paths",
        r#"<numberInput name="n" value="1"/><number name="a">$n + 1</number>
        <graph><point name="p" x="$a + $n" y="0"/></graph>"#,
        // A sum of two changeable values doesn't run backward (ADR 0026,
        // amended): the drag is dropped at the sum, before its two paths
        // meet, with no diagnostic.
        &[],
    ),
    (
        "dropped-power",
        // A drag through a power is ordinary: nothing at the point. An
        // input bound to it can never write (#3178).
        r#"<numberInput name="n" value="2"/><graph><point name="p" x="$n^2" y="0"/></graph>
           <number name="sq">$n^2</number><mathInput name="mi">$sq</mathInput>"#,
        &[
            "a change to 'mi.value' can never land: what it is bound to, `$sq` reaches only values that are fixed or computed with no way back (a power, a comparison), so a change is undone; to change the value, bind to something that can change, and to only show it, make 'mi' disabled or fixed",
        ],
    ),
    (
        "landed",
        r#"<number name="k">2</number><numberInput name="n" value="3"/>
        <graph><point name="p" x="$k $n" y="0"/></graph>"#,
        &[],
    ),
    (
        // Two outputs of one circle operator, read together: a vector
        // operator's later outputs are its outputs too.
        "refused-circle-outputs",
        r#"<graph><point name="a">(0,0)</point><point name="b">(2,0)</point>
        <circle name="c" through="$a $b"/>
        <point name="p" x="$c.cx + $c.radius" y="0"/></graph>"#,
        // As above: a sum of two changeable values.
        &[],
    ),
    (
        // A conditional content's stand-in chooses by its first input and
        // writes the others: the branch's value, reached twice.
        "refused-through-a-choice",
        r#"<booleanInput name="b"/>
        <conditionalContent name="cc">
          <case condition="$b"><number name="x">1</number></case>
          <else><number name="x">2</number></else>
        </conditionalContent>
        <graph><point name="p" x="min($cc.x, $cc.x + 1)" y="0"/></graph>"#,
        &[
            "a request on 'p.x' is refused: the value it would write, 'x.value', reaches it along more than one path, so the request could not land where it asks",
        ],
    ),
    (
        "refused-unnamed",
        r#"<numberInput name="n" value="2"/><graph><point x="min($n, $n + 1)" y="0"/></graph>"#,
        &[
            "a request on '<point>.x' is refused: the value it would write, 'n.value', reaches it along more than one path, so the request could not land where it asks",
        ],
    ),
];

/// Prefills the rule refuses or allows: a computed value is refused, a
/// counted value and a given one are not.
const PREFILLS: &[Findings] = &[
    (
        "prefill-computed",
        r#"<number name="x">1</number><number name="n">$x + 1</number>
        <mathInput name="mi" prefill="$n"/>"#,
        // Followed since ADR 0012's amendment, not refused.
        &[],
    ),
    (
        "prefill-counted",
        r#"<numberInput name="k" value="2"/>
        <graph><repeatForSequence name="r" length="$k"><point name="p">(1,2)</point></repeatForSequence></graph>
        <collect name="c" from="$r" componentType="point"/>
        <mathInput name="mi" prefill="$c.count"/>"#,
        &[
            "`length` is read from what a reader enters. While that is no value it takes, this `<repeatForSequence>` has no values.",
        ],
    ),
    (
        "prefill-given",
        r#"<number name="n">5</number><mathInput name="mi" prefill="$n"/>"#,
        &[],
    ),
];

/// Documents the planners pass and the template graph's stamping fails,
/// one or more for each way it fails.
const RESOLVE_FAILURES: &[Findings] = &[
    (
        "no-default-prop",
        // A graph a conditional shows, which only the walk sees, where
        // several values are read.
        r#"<conditionalContent name="cc"><case condition="true"><graph name="g"><point name="p">(1,2)</point></graph></case></conditionalContent><sum name="y">$cc</sum>"#,
        &["'g' has no default prop, so a bare reference to it cannot supply a value"],
    ),
    (
        "no-value-where-one-is-read",
        // The same where one value is read: a warning, and a blank there
        // (#3163), as one named directly is (#4513).
        r#"<conditionalContent name="cc"><case condition="true"><graph name="g"><point name="p">(1,2)</point></graph></case></conditionalContent><number name="y">$cc</number>"#,
        &[
            "$cc is a <graph>, which has no value a <number> can read, so it is a blank here. To read a property of it, or of a component in it, name that and write $cc.name",
        ],
    ),
    (
        "numeric-function-in-symbolic-math",
        r#"<number name="n">1</number><math name="m">clamp($n, 0, 1) + x</math>"#,
        &["cannot parse math 'clamp( cellN0 , 0, 1) + x': clamp is for numeric math only"],
    ),
    (
        "collect-from-by-a-cell",
        r#"<group name="g"><number>1</number><number>2</number></group>
        <collect name="c" from="$g" componentType="number"/><numberInput name="k" value="1"/>
        <collect name="c2" from="$c[$k]" componentType="number"/>"#,
        &["unsupported: <collect from> cannot be indexed by a cell"],
    ),
    (
        "list-copy-loop",
        r#"<graph><polygon name="a" extend="$b"/><polygon name="b" extend="$a"/></graph>"#,
        // An error at each extend's reference on the ring (DIAGNOSTICS-2.5,
        // names.md "a math extending itself, and two, three and four
        // extending each other in a ring…", #5013, #5233).
        &[
            "Circular dependency involving component 'a'. (at `$b`)",
            "Circular dependency involving component 'a'. (at `$a`)",
        ],
    ),
    (
        "whole-pick-of-two",
        r#"<select name="s" numToSelect="1">
          <option><number name="x">1</number><number name="z">1</number></option>
          <option><number name="x">2</number></option>
        </select>
        <number name="y">$s</number>"#,
        &[
            "unsupported: '$s' names a whole pick, so every option must hold one component, all of one type: name the content and use $s[k].name",
        ],
    ),
    (
        "component-by-a-cell-as-a-child",
        r#"<repeatForSequence name="r" length="2" indexName="i"><number name="x">$i</number></repeatForSequence>
        <numberInput name="k" value="1"/>
        <p>$r[$k]</p>"#,
        &[
            "'$r[$k]' names nothing for some values of '$k', which a reader enters: it shows a blank then",
        ],
    ),
    (
        "component-by-a-cell-extended",
        r#"<repeatForSequence name="r" length="2" indexName="i"><number name="x">$i</number></repeatForSequence>
        <numberInput name="k" value="1"/>
        <number name="y" extend="$r[$k]"/>"#,
        &[
            "'$r[$k]' names nothing for some values of '$k', which a reader enters: it shows a blank then",
        ],
    ),
    (
        // A bare reference to a whole conditional is an extend of it,
        // rebuilt from its DoenetML (#3767).
        "whole-conditional-copied",
        r#"<conditionalContent name="cc" condition="true"><number name="x">1</number></conditionalContent><p>$cc</p>"#,
        &[],
    ),
    (
        // A line is made into what it stands in as, its equation, and
        // nothing further (REFERENCES-2.2): a text of it is refused.
        "extend-line-as-text",
        r#"<line name="l" through="(0,0) (1,1)"/><text name="t" extend="$l"/>"#,
        &[
            "cannot extend a <line> (extend=\"$l\") as a <text>: a <line> is not a <text>, and nothing it stands in as or converts to is one. It is made only into a <math>, its equation: for its equation as a <text>, write <text>$l.equation</text>",
        ],
    ),
    (
        "extend-text-as-point",
        r#"<text name="t">a</text><point name="p" extend="$t"/>"#,
        &[
            "cannot extend a <text> (extend=\"$t\") as a <point>: a <text> is not a <point>, and nothing it stands in as or converts to is one",
        ],
    ),
    (
        "collect-item-indexed",
        r#"<group name="g"><number>1</number></group>
        <collect name="c" from="$g" componentType="number"/>
        <number name="y">$c[1][1]</number>"#,
        &[
            "'$c' is indexed where there are no entries: only a list, a point or a vector, a math holding several, a repeat, a collect or a select can be indexed (at `$c[1][1]`)",
        ],
    ),
    (
        "collected-point-inside-numeric-math",
        r#"<group name="g"><point>(1,2)</point><point>(3,4)</point></group>
        <collect name="c" from="$g" componentType="point"/><numberInput name="k" value="1"/>
        <number name="y">$c[$k] + 1</number>"#,
        &[
            "unsupported: `$c` names several values (a point's coordinates, or the items of a list, or of a choice or a select showing one) where one is read: a value in math, or an item of a list",
        ],
    ),
    // Symbolic math reads the point as a tuple (ADR 0089): no finding.
    (
        "collected-point-inside-symbolic-math",
        r#"<point name="p">(1,2)</point><group name="g">$p</group>
        <collect name="c" from="$g" componentType="point"/><math name="y">$c[1] + x</math>"#,
        &[],
    ),
    (
        "collected-point-as-a-number",
        r#"<group name="g"><point>(1,2)</point></group>
        <collect name="c" from="$g" componentType="point"/>
        <number name="y">$c[1]+1</number>"#,
        &[
            "unsupported: `$c` names several values (a point's coordinates, or the items of a list, or of a choice or a select showing one) where one is read: a value in math, or an item of a list",
        ],
    ),
    (
        "collected-number-as-a-center",
        r#"<group name="g"><number>1</number></group>
        <collect name="c" from="$g" componentType="number"/>
        <circle name="ci" center="$c[1]"/>"#,
        &["prop 'coords' of <circle> expects 2 cell(s) but the reference supplies 1"],
    ),
    (
        "point-as-a-flag",
        r#"<point name="p">(1,2)</point><number name="x" fixed="$p">1</number>"#,
        // The flag is a prop of the number (ADR 0087), which a point
        // does not fit.
        &["prop 'fixed' of <number> expects 1 cell(s) but the reference supplies 2"],
    ),
];

// Each document's diagnostics are the ones recorded, in order.
#[test]
fn the_check_over_the_template_graph_finds_what_it_found() {
    let docs: Vec<Findings> = REFUSALS
        .iter()
        .chain(PREFILLS)
        .chain(RESOLVE_FAILURES)
        .copied()
        .collect();
    let failures: Vec<String> = par_map(&docs, |&(name, src, expected)| {
        let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
        let found: Vec<String> = cells_core::diagnose(&dast)
            .into_iter()
            // A position read from an input is an info of its own
            // (DIAGNOSTICS-2.9), not the check's.
            .filter(|d| !d.code.starts_with("doenet-a") && d.code != "cells-position-from-input")
            .map(|d| d.message)
            .collect();
        (found != expected).then(|| format!("{name}: found {found:?}, expected {expected:?}"))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// More references inside one math than an operator reads: the compile
// refuses the math, and the element is boxed (#3016).
#[test]
fn a_math_over_more_references_than_an_operator_reads_is_refused() {
    let numbers: String = (0..260)
        .map(|k| format!(r#"<number name="a{k}">{k}</number>"#))
        .collect();
    let sum: Vec<String> = (0..260).map(|k| format!("$a{k}")).collect();
    let src = format!(r#"{numbers}<math name="m">{} + x</math>"#, sum.join(" + "));
    let dast = cells_core::dast::load(dast_json(&src).as_bytes()).unwrap();
    let found: Vec<String> = cells_core::diagnose(&dast)
        .into_iter()
        .map(|d| d.message)
        .collect();
    assert!(
        found.len() == 1 && found[0].contains("more than the 255 one math reads"),
        "{found:?}"
    );
}
