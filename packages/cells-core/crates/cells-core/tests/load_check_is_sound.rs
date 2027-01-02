//! **The load check is sound**: what the compile's check finds of a
//! document, once, over its template graph, holds for every build a
//! student can reach (ADR 0012, ADR 0014, ADR 0028, ADR 0032 step 8). A
//! document that loads has, at every iteration count and every seed:
//!
//! - no dependency loop, and a structure that settles (ADR 0012);
//! - no error the load did not report (ADR 0014);
//! - only dependencies the template graph has, with labels its iterations
//!   satisfy (ADR 0032, step 8);
//! - writes only on cells the check classed essential (ADR 0018);
//! - only constants the check marked, each in the range it evaluated, and
//!   the same in every build of its scope (ADR 0028, ADR 0037).
//!
//! Each is a promise the core makes at load and leans on afterwards: a
//! rebuild inside a tick has no author to report to, and a build that
//! broke one would show a student an error box, wedge an input, or
//! compute from a cell the analysis got wrong. The check reasons about
//! all counts at once; this test is the independent evidence that it does
//! so correctly, by building each document concretely and comparing.
//!
//! Whether the check is right depends on which constructs a document
//! uses (component types, reference shapes: an index, a neighbor, a
//! collect, an extend; repeats nested; draws), not on how large it is, so
//! the corpus is chosen for coverage: the golden documents, `sir.doenet`,
//! [`HOLES`] (each a document the check once passed and a build then
//! broke), [`CONSTRUCTS`], and one small document of every shape the
//! benchmark generator (`cells-docgen`) makes, eight of each repeated
//! part, which takes every variant each shape cycles through.
//!
//! Each document is loaded at four seeds when it draws (one otherwise),
//! and each repeat stamped and requested at 0 to 4 iterations, one at a
//! time and all together. 0 and 1 are the edges and 2 the first count
//! with a neighbor; the corpus's constant indexes into a repeat go to
//! `[3]`, so at 4 each has landed and at 0 each is missing. A larger count
//! only adds iterations of the same templates, which the template graph
//! stands for with one. (`$nl[9]` and `$s[9]` in [`CONSTRUCTS`] are past
//! the end at every count here, on purpose.)

use cells_core::CompIdx;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use cells_core::build::{BuildError, Repeat, ScopeId, SlotClass, TemplateSlot, build};
use cells_core::components::ComponentType;
use cells_core::dast::{Dast, NodeId, NodeKind};
use cells_core::session::{Counts, MathStore, Session};
use cells_core::testing::test_utils::{dast_json, golden_paths, stem};
use cells_core::testing::{GraphEdges, graph_edges, par_map, uncovered};
use cells_core::{Built, Compiled, Document, Error, LoadOptions, Request};

const SEEDS: [u64; 4] = [0, 1, 2, 3];
const COUNTS: std::ops::RangeInclusive<u32> = 0..=4;
/// Builds a stamping may take to settle: a load's eight passes, plus the
/// forced build it starts from.
const MAX_PASSES: usize = 9;

/// Documents that once loaded clean and failed at a count a student
/// reaches.
const HOLES: &[(&str, &str)] = &[
    (
        "adr-index-past-count",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n"><number name="x">$y</number></repeatForSequence>
        <number name="y">$r[2].x</number>"#,
    ),
    (
        "adr-two-sided-neighbors",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n" indexName="i">
          <number name="x">$r[$i-1].x + $r[$i+1].x</number>
        </repeatForSequence>"#,
    ),
    (
        "adr-count-reads-own-iteration",
        r#"<graph><repeatForSequence name="r" length="$k"><point name="p">(0,0)</point></repeatForSequence></graph>
        <boolean name="b">$r[2].p.x > 0</boolean><number name="k">2 - $b</number>"#,
    ),
    (
        "survey-collect-by-index",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n"><number name="x">$y</number></repeatForSequence>
        <collect name="c" from="$r" componentType="number"/>
        <number name="y">$c[2]</number>"#,
    ),
    (
        "survey-collect-count",
        r#"<booleanInput name="g"/>
        <repeatForSequence name="r" length="$k"><point name="p">(0,0)</point></repeatForSequence>
        <collect name="c" from="$r" componentType="point"/>
        <boolean name="two">$c.count = 2</boolean>
        <number name="k">2 - $g*$two</number>"#,
    ),
    (
        "survey-counts-read-each-other",
        r#"<booleanInput name="g"/>
        <repeatForSequence name="r" length="$a"><number name="x">1</number></repeatForSequence>
        <repeatForSequence name="s" length="$b"><number name="y">1</number></repeatForSequence>
        <boolean name="bs">$s[2].y > 0</boolean>
        <boolean name="br">$r[2].x > 0</boolean>
        <number name="a">2 - $g*$bs</number>
        <number name="b">2 - $g*$br</number>"#,
    ),
    (
        "survey-select-in-repeat",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n">
          <select name="s">
            <option><number name="a">1</number><number name="b">2</number></option>
            <option><number name="a">$b</number><number name="b">$a</number></option>
          </select>
        </repeatForSequence>"#,
    ),
    (
        "survey-select-in-repeat-collected",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n">
          <select name="s">
            <option><number name="a">1</number></option>
            <option><point name="p">($y,0)</point></option>
          </select>
        </repeatForSequence>
        <collect name="c" from="$r" componentType="point"/>
        <number name="y">$c[1].x</number>"#,
    ),
    (
        "survey-nested",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="o" length="$n" indexName="i">
          <repeatForSequence name="r" length="$i" indexName="j"><number name="x">$y</number></repeatForSequence>
        </repeatForSequence>
        <number name="y">$o[2].r[2].x</number>"#,
    ),
    (
        // A whole iteration whose one component is an error box: the check
        // reads the missing value, and the build once refused the box as a
        // referent with no default prop (from `unit-circle-labeling`).
        "whole-iteration-of-a-box",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n"><boolean>1=<point>$q</point></boolean></repeatForSequence>
        <boolean name="b">$r[2]</boolean>"#,
    ),
];

/// Documents with a counted value, one that follows the counts: a
/// collect's count, a section's number after a repeat, before a repeat
/// inside an iteration, or after sections collected from one, and the
/// credit of a section whose answers are all in a repeat.
const STRUCTURE_VALUES: &[(&str, &str)] = &[
    (
        "collect-count",
        r#"<numberInput name="n" value="2"/>
        <graph><repeatForSequence name="r" length="$n"><point name="p">(1,2)</point></repeatForSequence></graph>
        <collect name="c" from="$r" componentType="point"/>
        <number name="k">$c.count</number>"#,
    ),
    (
        "section-after-repeat",
        r#"<numberInput name="n" value="2"/>
        <repeatForSequence name="r" length="$n"><section name="s"/></repeatForSequence>
        <section name="after"/>"#,
    ),
    (
        "credit-of-repeated-answers",
        r#"<numberInput name="n" value="2"/>
        <section name="s" aggregateScores>
          <repeatForSequence name="r" length="$n"><mathInput name="m"/><answer name="a" response="$m">1</answer></repeatForSequence>
        </section>"#,
    ),
    (
        "section-before-nested-repeat",
        r#"<numberInput name="n" value="2"/>
        <repeatForSequence name="o" length="$n">
          <section name="a"/>
          <repeatForSequence name="r" length="$n"><section name="b"/></repeatForSequence>
        </repeatForSequence>"#,
    ),
    (
        "section-after-collected-sections",
        r#"<numberInput name="n" value="2"/>
        <group name="g"><repeatForSequence name="r" length="$n"><section name="s"/></repeatForSequence></group>
        <collect name="c" from="$g" componentType="section"/>
        <section name="after"/>"#,
    ),
];

/// Documents for what the golden set has little of, which the template
/// graph was held to the abstract build on (ADR 0032, step 8): references
/// into and across iterations, by a cell, through interfaces and whole
/// picks, a first-iteration specialization, scores under cases, repeats
/// and copies, `$ref` children, collects, point lists, holds and copies of
/// a list type.
const CONSTRUCTS: &[(&str, &str)] = &[
    (
        "points beside a list of them a value counts",
        r#"<numberInput name="n" value="2"/><mathInput name="i" list prefill="(1,2),(3,4)"/><function name="f">x^3-$n x</function>
        <repeatForSequence name="r" length="$n" valueName="v"><point name="Q">($v,2)</point></repeatForSequence>
        <setup><list name="l" type="point">$i (5,5) $f.extrema</list></setup>
        <graph name="g"><point name="A">(1,1)</point><point name="B">($n,3)</point></graph><collect name="c" componentType="point" from="$g"/>
        <graph><polygon vertices="$i (5,5)"/><polyline vertices="$l (8,8)"/><polygon vertices="$r (5,5) $r"/></graph>
        <graph><curve through="$f.maxima $f.minima"/><curve through="$r (7,7)"/><curve through="$l"/><curve through="$c"/></graph>"#,
    ),
    (
        "held by a value where it is placed",
        r#"<numberInput name="n" value="2"/><booleanInput name="b"/>
        <graph name="g"><point name="A">($n,1)</point><repeatForSequence name="r" length="$n" indexName="i"><point name="Q">($i,2)</point></repeatForSequence></graph>
        <collect name="c" componentType="point" from="$g"/>
        <graph fixed="$b">$A $c[2] $r[1].Q <group fixLocation="$b">$A</group></graph>
        <graph fixed="$n=2" fixLocation="$b">$A $c $r $r[2].Q</graph>
        <repeatForSequence length="$n" valueName="v"><graph fixed="$v=2">$A</graph></repeatForSequence>
        <graph fixed="$b">$c</graph>"#,
    ),
    (
        "neighbors",
        r#"<numberInput name="n" value="3"/>
        <repeatForSequence name="r" length="$n" indexName="i">
          <number name="x">$r[$i-1].x + 1</number>
          <number name="y">$r[2].x</number>
        </repeatForSequence>
        <number name="z">$r[1].x + $r[$n].y</number>"#,
    ),
    (
        "nested",
        r#"<numberInput name="n" value="2"/>
        <repeatForSequence name="o" length="$n" indexName="i">
          <repeatForSequence name="r" length="$i" indexName="j">
            <number name="x">$i + $j + $o[$i-1].r[$j].x</number>
          </repeatForSequence>
        </repeatForSequence>
        <number name="y">$o[2].r[1].x</number>"#,
    ),
    (
        "iterate",
        r#"<numberInput name="n" value="3"/>
        <repeatForSequence name="r" length="$n" indexName="i">
          <number name="x">$i</number>
        </repeatForSequence>
        <math name="m">$r[1].x + y</math>
        <math name="s">$m + 1</math>"#,
    ),
    (
        "conditional",
        r#"<booleanInput name="b"/>
        <conditionalContent name="cc">
          <case condition="$b"><number name="x">1</number></case>
          <else><number name="x">2</number></else>
        </conditionalContent>
        <number name="y">$cc.x + 1</number>"#,
    ),
    (
        "picks",
        r#"<select name="s" numToSelect="2">
          <option><number name="a">1</number></option>
          <option><number name="a">2</number></option>
          <option><number name="a">3</number></option>
        </select>
        <number name="x">$s[1].a + $s[2].a</number>
        <number name="w">$s[1]</number>"#,
    ),
    (
        "scored",
        r#"<booleanInput name="b"/>
        <section name="s0" aggregateScores>
          <mathInput name="m"/><answer name="a" response="$m">1</answer>
          <conditionalContent name="cc">
            <case condition="$b">
              <section name="s1" aggregateScores><answer name="a2" response="$m">2</answer></section>
            </case>
            <else><section name="s2"/></else>
          </conditionalContent>
          <section name="s3"/>
        </section>
        <section name="s4"/>"#,
    ),
    (
        "scored-repeat",
        r#"<numberInput name="n" value="2"/>
        <section name="s" aggregateScores>
          <repeatForSequence name="r" length="$n">
            <section name="t"/><mathInput name="m"/><answer name="a" response="$m">1</answer>
          </repeatForSequence>
          <section name="u"/>
        </section>"#,
    ),
    (
        "ref-children",
        r#"<number name="x">2</number><mathInput name="mi"/>
        <p>$x and $mi and $x.value</p>
        <numberInput name="n" value="2"/>
        <repeatForSequence name="r" length="$n"><p>$x</p></repeatForSequence>
        <number name="y">$r[1].value</number>"#,
    ),
    (
        "collect-index",
        r#"<numberInput name="n" value="1"/>
        <repeatForSequence name="r" length="$n"><number name="x">2</number></repeatForSequence>
        <collect name="c" from="$r" componentType="number"/>
        <number name="y">$c[2] + $c[$n]</number>
        <number name="k">$c.count</number>"#,
    ),
    (
        "point-list",
        r#"<graph>
          <polygon name="pg" vertices="(0,0) (1,0) (0,1)"/>
          <list name="l" extend="$pg.vertices"/>
          <point name="q">($l[2].x, 3)</point>
        </graph>"#,
    ),
    (
        "held",
        r#"<booleanInput name="f"/>
        <number name="v">3</number>
        <number name="w" extend="$v" fixed="$f"/>
        <number name="u" extend="$v" fixed="$f"/>"#,
    ),
    (
        "list-copy",
        r#"<graph>
          <polygon name="pg" vertices="(0,0) (1,0) (0,1)"/>
          <polygon name="pg2" extend="$pg"/>
        </graph>"#,
    ),
    (
        "list-points",
        r#"<graph>
          <polygon name="pg" vertices="(0,0) (1,0) (0,1)"/>
          <list name="l" extend="$pg.vertices"/>
          <point name="q" extend="$l[3]"/>
          <list name="m" extend="$l"/>
        </graph>
        <number name="j">$q.y</number>"#,
    ),
    (
        "ref-child-iterations",
        r#"<numberInput name="n" value="2"/>
        <repeatForSequence name="r" length="$n">$x</repeatForSequence>
        <number name="x">3</number>
        <number name="y" extend="$r[1]"/>
        <p>$r[1]</p>"#,
    ),
    (
        // An indexed `$ref` child is placed after the collects, which
        // gather it as the placeholder it still is: nothing.
        "indexed-ref-child-uncollected",
        r#"<numberInput name="n" value="2"/>
        <repeatForSequence name="r" length="$n" indexName="i">
          <number name="x">$i</number>
          <group name="g">$r[$i-1].x</group>
          <collect name="c" from="$g" componentType="number"/>
          <number name="y">$c[1] + 1</number>
        </repeatForSequence>"#,
    ),
    (
        "scored-copies",
        r#"<section name="s" aggregateScores>
          <group name="g"><mathInput name="m"/><answer name="a" response="$m">1</answer></group>
          <p>$a</p>
          <collect name="c" from="$g" componentType="answer"/>
        </section>"#,
    ),
    (
        "held-alike",
        r#"<number name="v">3</number>
        <number name="w" extend="$v" fixed="true"/>
        <number name="u" extend="$v" fixed="true"/>
        <number name="x" extend="$w" fixed="true"/>"#,
    ),
    (
        // A drag on `p` writes `b`, not the held `c`: only when `$c + $b`
        // is turned round.
        "oriented",
        r#"<number name="c" fixed>3</number>
        <number name="b">1</number>
        <graph><point name="p">($c + $b, 0)</point></graph>"#,
    ),
    (
        // `n` is read only through the seed.
        "seeded-from-setup",
        r#"<setup><number name="n">5</number></setup>
        <mathInput name="mi" prefill="$n"/>"#,
    ),
    (
        // A drag on the fixed point stops at it: `a` is not written.
        "held-copy",
        r#"<number name="a">1</number>
        <graph><point name="p" fixed>($a, 2)</point></graph>"#,
    ),
    (
        // An answer's response, symbolic math over symbolic math: its
        // leaf is a math leaf in the signature's template.
        "math-over-math",
        r#"<math name="m">x + 1</math><math name="m2">$m + y</math>
        <answer name="a" response="$m2">x</answer>"#,
    ),
    (
        // A drawn bound: the point's domain holds the value drawn.
        "drawn-bound",
        r#"<selectFromSequence name="s" from="1" to="100"/>
        <graph xMax="$s"><point name="p">(1,2)</point></graph>"#,
    ),
    (
        // Load-time choices over constants (ADR 0037): a pick over another,
        // an iteration's index and a stable read into a repeat, an exclude,
        // and a select whose `numToSelect` is an author's number.
        "picks-over-constants",
        r#"<selectFromSequence name="a" from="1" to="5"/>
        <selectFromSequence name="b" from="$a" to="$a * 2 + 1" exclude="$a"/>
        <numberInput name="k" value="2"/>
        <repeatForSequence name="r" length="9" indexName="i">
          <selectFromSequence name="s" from="1" to="10 - $i"/>
          <number name="t">$s + $k</number>
        </repeatForSequence>
        <repeatForSequence name="q" length="$k"><number name="u">$r[3].s</number></repeatForSequence>
        <number name="n">2</number>
        <select name="o" numToSelect="$n">
          <option><number name="v">1</number></option>
          <option><number name="v">2</number></option>
          <option><number name="v">3</number></option>
        </select>
        <number name="c">$a + $b + $o[1].v + $o[2].v + $r[1].s</number>"#,
    ),
    (
        "points",
        r#"<graph>
          <point name="p">(1,2)</point>
          <point name="q">($p.x + 1, $p.y)</point>
          <line name="l" through="$p $q"/>
        </graph>
        <number name="k">$l.slope</number>"#,
    ),
    (
        // Entries of a port's sequence (ADR 0041): a coordinate and a
        // list's point by a cell, by an iteration's index, past the end
        // and between two entries, inside a repeat whose iterations a
        // cell index also chooses among.
        "entries",
        r#"<numberInput name="k" value="1"/>
        <graph>
          <point name="p">(1,2)</point>
          <polygon name="pg" vertices="(1,2) (3,4) (5,6)"/>
          <point name="q" coords="$pg.vertices[$k]"/>
        </graph>
        <number name="a">$p[$k] + $p[3] + $p[2.5]</number>
        <repeatForSequence name="r" length="$k" indexName="i">
          <point name="s" x="$i" y="$pg.vertices[$i].y"/>
          <number name="b">$p[$i] + $s[$k]</number>
        </repeatForSequence>
        <number name="c">$r[$k].s[$k] + $pg.vertices[$k][2]</number>"#,
    ),
    (
        // Value lists (ADR 0041, step 2): text pieces and references, an
        // entry by a cell, by an iteration's index and past the end, and a
        // write through an entry, inside a repeat whose count a cell sets.
        "value-lists",
        r#"<numberInput name="k" value="1"/>
        <list type="number" name="nl">1 $k 3</list>
        <list type="text" name="tl">a b</list>
        <list type="boolean" name="bl">true $b</list><booleanInput name="b"/>
        <mathInput name="mi" bindValueTo="$nl[1]"/>
        <repeatForSequence name="r" length="$k" indexName="i">
          <list type="number" name="m">$nl[$i] $nl[$k] $nl[9]</list>
          <p>$tl[$i] $bl[$k] $m</p>
        </repeatForSequence>
        <number name="c">$r[$k].m[2] + $nl[$k]</number>"#,
    ),
    (
        // Nested lists spliced, element children, math pieces and math
        // lists (ADR 0041, step 2), inside a repeat whose count a cell
        // sets: a list in an iteration reading one outside it, and an
        // operator one operand per entry.
        "nested-value-lists",
        r#"<numberInput name="k" value="1"/>
        <list type="number" name="nl">1 $k <number>3</number> 1+1</list>
        <list name="ml">x <math>y</math> $nl</list>
        <repeatForSequence name="r" length="$k" indexName="i">
          <list type="number" name="m" maxNumber="4">$nl $i <list type="number">7 8</list></list>
          <list name="q">$ml[$i] $ml</list>
          <sum name="s">$m $nl[9]</sum>
          <p>$q $m</p>
        </repeatForSequence>
        <math name="c">$ml[1] + $r[$k].q[2]</math>"#,
    ),
    (
        // Operators over math (ADR 0043): numeric and symbolic by their
        // operands, forced, an operand read twice over (a variance's),
        // element children and a list's entries as operands, and an
        // angle's measure, inside a repeat whose count a cell sets.
        "operators-over-math",
        r#"<numberInput name="k" value="1"/>
        <mathInput name="mi" prefill="x"/>
        <list type="number" name="nl">1 $k</list>
        <sum name="s" simplify>$mi 2x $k <math>y</math> $nl</sum>
        <variance name="v">$mi $k</variance>
        <abs name="a">$mi</abs><round name="rd" numDecimals="1">$s</round>
        <max name="m" forceSymbolic>$k 3</max><mod name="md">$k 3</mod>
        <angle name="an" radians="$mi"/>
        <repeatForSequence name="r" length="$k" indexName="i">
          <product name="p">$i $mi $r[$k].c</product>
          <ceil name="c">$i x</ceil>
        </repeatForSequence>
        <number name="n">$s + $r[$k].c</number>"#,
    ),
    (
        // Structural sequences (ADR 0041, step 4): a sequence whose count
        // a cell sets, with an exclude a cell sets, one inside a repeat
        // counting by the iteration's index and value (the item a
        // `<repeatForSequence>` declares, ADR 0040), an entry by a cell,
        // by an index and past the count, and a collect of a sequence's
        // numbers; and a `<repeat for>` over each kind of sequence, a
        // list's entries and a structural sequence's numbers.
        "structural-sequences",
        r#"<numberInput name="k" value="2"/>
        <list type="number" name="l">5 $k 7</list>
        <repeat name="f" for="$l" valueName="u" indexName="j">
          <number name="d">$u + $j + $s[$j]</number>
        </repeat>
        <repeat name="g" for="$s" valueName="w"><number name="e">2$w</number></repeat>
        <sequence name="s" from="1" to="$k" exclude="$k"/>
        <repeatForSequence name="r" length="$k" indexName="i" valueName="v">
          <sequence name="t" length="$i" step="$v"/>
          <number name="b">$t[$k] + $s[$i]</number>
        </repeatForSequence>
        <collect name="c" from="$s" componentType="number"/>
        <number name="a">$s[$k] + $s[9] + $r[$k].t[1] + $c[1] + $f[$k].d + $g[1].e</number>"#,
    ),
    (
        // Lists over a math value (ADR 0063): a math, a number and a
        // point list whose counts follow a math input's value and a
        // function's minima, an entry of each read by an index, one in a
        // repeat whose count a cell sets, and an operator over the value.
        "lists-over-values",
        r#"<mathInput name="mi" prefill="1, x, 3"/><numberInput name="k" value="2"/>
        <list name="ml">$mi</list><list type="number" name="nl">$mi</list>
        <function name="f">x^4-8x^2+$k</function>
        <graph><list name="pl" extend="$f.minima"/><point extend="$pl[1]"/></graph>
        <repeatForSequence name="r" length="$k" indexName="i">
          <list name="il">$mi</list>
        </repeatForSequence>
        <p><sum>$mi</sum> <count>$ml</count> $ml</p>
        <number name="a">$nl[$k] + $r[1].il[$k]</number>
        <math name="m">$ml[2] + $r[$k].il[1]</math>"#,
    ),
    (
        // A sort and a shuffle of points, whose entries are two cells
        // each (ADR 0053), their copies, a choice between two, and one in
        // a repeat whose count a cell sets.
        "sorted-points",
        r#"<numberInput name="k" value="1"/><booleanInput name="b"/>
        <graph><point name="A">(1,2)</point><point name="B">($k,0)</point>
          <vector name="V" displacement="(3,1)"/>
          <sort name="s">$A $B $V</sort><shuffle name="h">$A $B</shuffle>
          <sort name="t" sortByComponent="2" type="boolean">true false $b</sort></graph>
        <p>$s $h</p><sort name="c" extend="$s"/>
        <conditionalContent><case condition="$b"><sort name="x">$A $B</sort></case>
          <else><sort name="x">$B $A</sort></else></conditionalContent>
        <repeatForSequence name="r" length="$k" indexName="i">
          <shuffle name="q">$A $B</shuffle>
        </repeatForSequence>"#,
    ),
    (
        // A matrix input's grid (ADR 0045): rows of boxes, each a repeat
        // whose count a cell sets, and the matrix they make. (One per
        // document: a fresh session per pass numbers the scopes afresh, so
        // each grid takes passes of its own to settle.)
        "matrix-inputs",
        r#"<numberInput name="k" value="2"/>
        <matrixInput name="mi" numRows="$k" numColumns="2" prefill="(a,b)^T"/>
        <math name="s">$mi + 1</math>"#,
    ),
    (
        // A matrix input bound to a value: its size and its boxes read
        // from it.
        "bound-matrix-inputs",
        r#"<mathInput name="m" prefill="(a,b)"/>
        <matrixInput name="mb" bindValueTo="$m"/>
        <math name="s">2$mb</math>"#,
    ),
    (
        // Copies of load-time draws (ADR 0059): with attributes of their
        // own they draw what their referents drew, unless they give a
        // parameter; one inside a repeat whose count a cell sets, and one
        // outside it of an iteration's.
        "shared-draws",
        SHARED_DRAWS,
    ),
    (
        // A cascade's steps (ADR 0062): in a repeat, in a case, a nested
        // cascade, in a section that scores them.
        "cascade-steps",
        r#"<numberInput name="k" value="1"/><booleanInput name="b"/>
        <section name="s" aggregateScores><cascade name="c">
          <section name="a"><numberInput name="x"/><answer name="ax" response="$x">1</answer></section>
          <repeatForSequence name="r" length="$k" indexName="i">
            <section name="p"><numberInput name="y"/><answer name="ay" response="$y">$i</answer></section>
          </repeatForSequence>
          <conditionalContent condition="$b"><section name="q"><answer>2</answer></section></conditionalContent>
          <cascadeMessage>Next</cascadeMessage>
          <cascade name="inner"><p><answer>3</answer></p><section name="z"/></cascade>
        </cascade></section>
        <number name="n">$c.numCompleted + $a.creditAchievedForProgress</number>"#,
    ),
];

/// The construct [`a_copy_draws_what_its_referent_drew`] reads: each
/// `*2` copy shares its referent's draw, each `*3` draws its own.
const SHARED_DRAWS: &str = r#"<numberInput name="k" value="2"/>
        <selectFromSequence name="a" from="1" to="1000" numToSelect="2"/>
        <selectFromSequence name="a2" extend="$a" displayWithCommas="false" hide/>
        <selectFromSequence name="a3" copy="$a" from="1"/>
        <selectFromSequence name="s" from="1" to="1000"/>
        <selectFromSequence name="s2" extend="$s" hide/>
        <selectFromSequence name="s3" copy="$s" to="1000"/>
        <selectRandomNumbers name="b" numToSelect="3"/>
        <selectRandomNumbers name="b2" extend="$b" displayWithCommas="false"/>
        <selectRandomNumbers name="b3" copy="$b" to="1"/>
        <samplePrimeNumbers name="p" numSamples="2" to="1000"/>
        <samplePrimeNumbers name="p2" extend="$p" displayWithCommas="false"/>
        <shuffle name="h">1 2 3 4 5 6 7 8 9 10</shuffle>
        <shuffle name="h2" extend="$h" displayWithCommas="false"/>
        <choiceInput name="ci" shuffleOrder><label>c</label>
          <choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice><choice>e</choice><choice>f</choice><choice>g</choice>
        </choiceInput>
        <choiceInput name="ci2" extend="$ci" inline="false"/>
        <repeatForSequence name="r" length="$k">
          <selectFromSequence name="t" from="1" to="1000"/>
          <selectFromSequence name="t2" extend="$t" hide/>
        </repeatForSequence>
        <selectFromSequence name="o2" extend="$r[1].t" hide/>
        <number name="c">$a2[1] + $b2[1] + $h2[1] + $r[$k].t2 + $o2</number>"#;

/// Every copy in [`SHARED_DRAWS`] that gives no parameter of its own
/// draws what its referent drew, at every seed, though it gives other
/// attributes (ADR 0059); a copy that gives a parameter draws its own.
#[test]
fn a_copy_draws_what_its_referent_drew() {
    let json = dast_json(SHARED_DRAWS);
    let shared = [
        ("a", "a2", "values"),
        ("s", "s2", "value"),
        ("b", "b2", "numbers"),
        ("p", "p2", "numbers"),
        ("h", "h2", "values"),
        ("ci", "ci2", "choiceOrder"),
        ("r[1].t", "r[1].t2", "value"),
        ("r[2].t", "r[2].t2", "value"),
        ("r[1].t", "o2", "value"),
    ];
    let own = [
        ("a", "a3", "values"),
        ("s", "s3", "value"),
        ("b", "b3", "numbers"),
    ];
    let values = |doc: &Document, path: &str, prop: &str| -> Vec<f64> {
        let comp = doc
            .resolve_path(path)
            .unwrap_or_else(|| panic!("no {path}"));
        let cells = doc
            .prop_cells(comp, prop)
            .unwrap_or_else(|| panic!("no {path}.{prop}"));
        cells.iter().map(|c| doc.cells[c.index()]).collect()
    };
    let mut differed = [false; 3];
    for seed in 0..8 {
        let options = LoadOptions {
            seed,
            ..Default::default()
        };
        let (doc, _) = Document::load(json.as_bytes(), options).unwrap();
        let errors: Vec<_> = doc
            .diagnostics()
            .iter()
            // An index from an input is a permanent info (#3949).
            .filter(|d| {
                d.kind != cells_core::DiagnosticKind::Accessibility
                    && d.kind != cells_core::DiagnosticKind::Info
            })
            .collect();
        assert!(errors.is_empty(), "seed {seed}: {errors:?}");
        for (r, c, prop) in shared {
            let (rv, cv) = (values(&doc, r, prop), values(&doc, c, prop));
            assert!(
                !rv.is_empty() && rv.iter().all(|v| v.is_finite()),
                "{r}.{prop}: {rv:?}"
            );
            assert_eq!(rv, cv, "seed {seed}: {c} drew anew from {r}");
        }
        for (k, (r, c, prop)) in own.into_iter().enumerate() {
            differed[k] |= values(&doc, r, prop) != values(&doc, c, prop);
        }
    }
    for (k, (r, c, _)) in own.into_iter().enumerate() {
        assert!(
            differed[k],
            "{c}, which gives a parameter, drew what {r} drew at every seed"
        );
    }
}

#[test]
fn no_count_closes_a_loop_the_load_did_not_reject() {
    let docs = documents();
    assert!(docs.len() >= 12, "the golden set is missing");
    let loads: Vec<Load<'_>> = par_map(&docs, |(name, bytes)| loads(name, bytes))
        .into_iter()
        .flatten()
        .collect();
    // The golden set alone has documents with repeats.
    assert!(!loads.is_empty(), "no document with a repeat loaded");
    // A stamping reads the load's compile, which no request changes, so
    // the stampings of every load are independent of each other and of
    // the requests below.
    let stampings: Vec<(&Load, Option<NodeId>, u32)> = loads
        .iter()
        .flat_map(|l| {
            // Each repeat forced alone, then every repeat at once.
            let forced = l.nodes.iter().map(|&n| Some(n)).chain([None]);
            forced.flat_map(move |node| COUNTS.map(move |c| (l, node, c)))
        })
        .collect();
    par_map(&stampings, |&(l, node, c)| {
        let what = l.at(node, c);
        match node {
            Some(node) => stamp(&what, l, &|n| (n == node).then_some(c)),
            None => stamp(&what, l, &|_| Some(c)),
        }
    });
    // The requests of one load follow each other, each from where the
    // last left the document.
    par_map(&loads, |l| {
        let mut doc = l.load();
        for &node in &l.nodes {
            for c in COUNTS {
                drive(&l.at(Some(node), c), &mut doc, &|n| n == node, c);
            }
        }
        for c in COUNTS {
            drive(&l.at(None, c), &mut doc, &|_| true, c);
        }
    });
}

/// (name, DAST bytes) of every document under test.
fn documents() -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = golden_paths()
        .iter()
        .map(|p| {
            let src = std::fs::read_to_string(p).unwrap();
            (stem(p), dast_json(&src).into_bytes())
        })
        .chain(
            HOLES
                .iter()
                .chain(STRUCTURE_VALUES)
                .chain(CONSTRUCTS)
                .map(|(name, src)| (name.to_string(), dast_json(src).into_bytes())),
        )
        .collect();
    // More items than one choose reads, by a cell: chooses in chunks.
    let many: String = (1..=70).map(|k| format!("<number>{k}</number>")).collect();
    let src = format!(
        r#"<group name="g">{many}</group>
        <collect name="c" from="$g" componentType="number"/>
        <numberInput name="n" value="1"/>
        <number name="y">$c[$n] + $c[65]</number>"#
    );
    out.push(("many-items".to_string(), dast_json(&src).into_bytes()));
    out.extend(generated());
    out
}

/// One small document of every shape the benchmark generator makes
/// (`cells_docgen::DEFAULT_SWEEP`), named `<shape>-small`: eight of each
/// repeated part, enough for every variant a shape cycles through (the
/// longest cycle is four), and an adventure of two chapters of four
/// branches. Its larger sizes repeat the same constructs.
fn generated() -> Vec<(String, Vec<u8>)> {
    let mut shapes: Vec<&str> = cells_docgen::DEFAULT_SWEEP
        .iter()
        .map(|spec| spec.split_once('-').expect("a shape and a size").0)
        .collect();
    shapes.dedup();
    shapes
        .into_iter()
        .map(|shape| {
            let src = match shape {
                "grid" => cells_docgen::from_spec("grid-8x3"),
                "adventure" => Some(cells_docgen::adventure(2, 4)),
                _ => cells_docgen::from_spec(&format!("{shape}-8")),
            }
            .unwrap_or_else(|| panic!("the generator makes no {shape}"));
            (format!("{shape}-small"), dast_json(&src).into_bytes())
        })
        .collect()
}

/// The generated documents are in the corpus to be checked, so each must
/// load (one that did not would be skipped, covering nothing), and most
/// have a repeat for the sweep to stamp.
#[test]
fn every_generated_document_loads() {
    let docs = generated();
    let mut with_repeats = Vec::new();
    for (name, bytes) in &docs {
        let (doc, _) = Document::load(bytes, LoadOptions::default())
            .unwrap_or_else(|e| panic!("{name} does not load: {e}"));
        if doc.loaded.compiled.is_some() {
            with_repeats.push(name.as_str());
        }
    }
    println!(
        "{} generated documents, {} with a repeat: {}",
        docs.len(),
        with_repeats.len(),
        with_repeats.join(", ")
    );
}

/// (node, component type) of every element of a known type.
fn element_types(dast: &Dast) -> Vec<(NodeId, ComponentType)> {
    NodeId::below(dast.len())
        .filter(|&n| dast.kind(n) == NodeKind::Element)
        .filter_map(|n| ComponentType::from_tag(dast.str(n)).map(|t| (n, t)))
        .collect()
}

/// Whether an element of type `t` draws at load from the seed, so a
/// document holding one builds differently at every seed.
fn draws(t: ComponentType) -> bool {
    matches!(
        t,
        ComponentType::Select
            | ComponentType::SelectFromSequence
            | ComponentType::SelectRandomNumbers
            | ComponentType::SampleRandomNumbers
            | ComponentType::SelectPrimeNumbers
            | ComponentType::SamplePrimeNumbers
            | ComponentType::Shuffle
            | ComponentType::ChoiceInput
    )
}

/// A document with a repeat that loads at one seed, and what its sweep
/// needs: the load's compile, every element built like a repeat, and the
/// template graph's edges. Not the document, which stays on its thread.
struct Load<'a> {
    name: String,
    bytes: &'a [u8],
    seed: u64,
    compiled: Arc<Compiled>,
    edges: GraphEdges,
    nodes: BTreeSet<NodeId>,
}

impl Load<'_> {
    /// The document as loaded.
    fn load(&self) -> Document {
        let options = LoadOptions {
            seed: self.seed,
            ..Default::default()
        };
        Document::load(self.bytes, options).unwrap().0
    }

    /// Where a check is: the repeat node forced to `c`, or every repeat.
    fn at(&self, node: Option<NodeId>, c: u32) -> String {
        let (name, seed) = (&self.name, self.seed);
        match node {
            Some(node) => format!("{name}, seed {seed}, repeat node {node} at {c}"),
            None => format!("{name}, seed {seed}, every repeat at {c}"),
        }
    }
}

/// The loads of one document, one at every seed it draws with; none when
/// it has no repeat to vary, or does not load.
fn loads<'a>(name: &str, bytes: &'a [u8]) -> Vec<Load<'a>> {
    let dast = Arc::new(cells_core::dast::load(bytes).unwrap());
    let types = element_types(&dast);
    // Every element built like a repeat, instantiated at load or not.
    let nodes: BTreeSet<NodeId> = types
        .iter()
        .filter(|(_, t)| t.count_prop().is_some())
        .map(|&(n, _)| n)
        .collect();
    if nodes.is_empty() {
        return Vec::new(); // the structure never changes, and the check never runs
    }
    // Without a load-time choice, every seed builds the same document.
    let draws = types.iter().any(|&(_, t)| draws(t));
    let seeds = if draws { &SEEDS[..] } else { &SEEDS[..1] };
    let mut out = Vec::new();
    for &seed in seeds {
        let options = LoadOptions {
            seed,
            ..Default::default()
        };
        let Ok((doc, _)) = Document::load(bytes, options) else {
            continue; // the promise is about documents that load
        };
        // A repeat a cycle boxed leaves none to walk.
        let Some(compiled) = doc.loaded.compiled.clone() else {
            continue;
        };
        let edges = graph_edges(&compiled);
        out.push(Load {
            name: name.to_string(),
            bytes,
            seed,
            compiled,
            edges,
            nodes: nodes.clone(),
        });
    }
    out
}

/// Build with every repeat `forced` names stamped at that count and the
/// others at what their count cells settle to, then let every count
/// settle from there, scheduling each build: the stamped graph must have
/// no cycle at any of those counts, and the counts must settle. A build
/// fails only with `BuildError::Unchecked`, which is never allowed.
fn stamp(what: &str, load: &Load, forced: &dyn Fn(NodeId) -> Option<u32>) {
    let (seed, compiled, edges) = (load.seed, &load.compiled, &load.edges);
    let mut counts: HashMap<(ScopeId, NodeId), u32> = HashMap::new();
    // The scopes the counts name, as the last build numbered them: a
    // count is stamped on the scope it was read in, which a fresh table
    // would number anew once an inner repeat's iterations (a spreadsheet's
    // grid's columns, ADR 0134) come before the next outer iteration.
    let mut scopes = Session::new(seed).scopes;
    for free in [false, true] {
        let mut settled = false;
        for _ in 0..MAX_PASSES {
            let mut session = Session::new(seed);
            session.scopes = scopes.clone();
            let mut stamped = Counts::default();
            for (&(scope, node), &n) in &counts {
                stamped.set(scope, node, n);
            }
            covered(what, edges, compiled, &session, &stamped);
            // A fresh session, so fresh math: no value carries a handle.
            let mut math = MathStore::default();
            let doc = build(compiled, &session, &mut math, &stamped, false)
                .and_then(|built| built.schedule(compiled.clone(), math));
            let mut doc = match doc {
                Ok(doc) => doc,
                // A cycle included: the compile finds every one.
                Err(BuildError::Unchecked(e, _)) => {
                    panic!("{what}: an error the load did not report: {e}")
                }
                // The counts here are small: no document is near the budget.
                Err(BuildError::TooLarge(e, _)) => panic!("{what}: over the size budget: {e}"),
            };
            doc.recompute();
            scopes = doc.session.scopes.clone();
            settled = true;
            for r in &doc.structure.repeats {
                let force = if free { None } else { forced(r.node) };
                let want = force.unwrap_or_else(|| doc.repeat_count(r));
                if r.iterations != want {
                    counts.insert((r.scope, r.node), want);
                    settled = false;
                }
            }
            if settled {
                break;
            }
        }
        assert!(
            settled,
            "{what}: the counts did not settle within {MAX_PASSES} builds"
        );
    }
}

/// Request count `c` on the count cell of every repeat `which` names, as a
/// student's input would set it: the rebuild must not fail with a cycle or
/// an unsettled structure. A request no input can carry is dropped.
fn drive(what: &str, doc: &mut Document, which: &dyn Fn(NodeId) -> bool, c: u32) {
    let requests: Vec<Request> = doc
        .structure
        .repeats
        .iter()
        .filter(|r| which(r.node))
        .map(|r| Request {
            cell: count_cell(doc, r),
            value: c as f64,
        })
        .collect();
    if requests.is_empty() {
        return;
    }
    // A count is no input's prop: forcing it is the machinery's test.
    let outcome = cells_core::testing::request_unchecked(doc, &requests);
    if let Some(e) = outcome.rebuild_error {
        assert!(
            !structural(&e),
            "{what}: the rebuild failed although the load passed: {e}"
        );
    }
}

fn count_cell(doc: &Document, r: &Repeat) -> cells_core::CellIdx {
    let pi = doc
        .component_type(r.comp)
        .count_prop()
        .expect("a repeat has a count");
    doc.comp_cells(r.comp)[pi]
}

/// Whether a rebuild error is a cycle or an error the load did not report
/// (an unsettled structure among them), matched on its message.
fn structural(e: &str) -> bool {
    let prefix = |full: String, param: &str| full[..full.find(param).unwrap()].to_string();
    let cycle = prefix(Error::Cycle("\u{1}".into()).to_string(), "\u{1}");
    let unchecked = prefix(Error::Unchecked("\u{1}".into()).to_string(), "\u{1}");
    e.starts_with(&cycle) || e.starts_with(&unchecked)
}

/// Every dependency of the build at `counts` must be one the template
/// graph has, with a label its iterations satisfy.
fn covered(
    what: &str,
    edges: &GraphEdges,
    compiled: &Compiled,
    session: &Session,
    counts: &Counts,
) {
    let missing = uncovered(edges, compiled, session, counts)
        .unwrap_or_else(|e| panic!("{what}: the build: {e}"));
    assert!(
        missing.is_empty(),
        "{what}: {} dependencies the template graph does not have, first: {}",
        missing.len(),
        missing[0]
    );
}

// A document without a repeat has one build per seed, which must be
// covered too: a select's draw is what the template graph stands for
// there.
#[test]
fn the_template_graph_covers_every_build_of_a_document_without_repeats() {
    let docs = documents();
    let checked = par_map(&docs, |(name, bytes)| {
        let dast = cells_core::dast::load(bytes).unwrap();
        let Ok(compiled) = cells_core::testing::compile(&dast) else {
            return false;
        };
        if has_repeats(&dast) {
            return false; // `stamp` covers these at every count
        }
        let edges = graph_edges(&compiled);
        for seed in SEEDS {
            let session = Session::new(seed);
            covered(
                &format!("{name}, seed {seed}"),
                &edges,
                &compiled,
                &session,
                &Counts::default(),
            );
        }
        true
    });
    assert!(checked.contains(&true));
}

fn has_repeats(dast: &Dast) -> bool {
    element_types(dast)
        .iter()
        .any(|(_, t)| t.count_prop().is_some())
}

/// A value slot is essential when a student's action can write it, and
/// the compile's record of those slots, found over the template graph,
/// stands for every build. For
/// every document, seed, and repeat count from 0 to 4:
///
/// - every slot a build's own walk finds writable is one the record holds;
/// - a request on every interactive cell, every submit and every trigger,
///   made with the classing off, writes only cells the record makes
///   essential.
#[test]
fn every_write_lands_on_a_cell_the_record_makes_essential() {
    let docs = documents();
    assert!(docs.len() >= 12, "the golden set is missing");
    // Per document: its compiles, classed and not, which no seed reaches,
    // and the seeds and counts to build at.
    let compiles = par_map(&docs, |(name, bytes)| {
        let dast = cells_core::dast::load(bytes).unwrap();
        let types = element_types(&dast);
        let draws = types.iter().any(|&(_, t)| draws(t));
        let seeds = if draws { &SEEDS[..] } else { &SEEDS[..1] };
        let counts: Vec<Option<u32>> = if has_repeats(&dast) {
            COUNTS.map(Some).collect()
        } else {
            vec![None]
        };
        let Ok(on) = cells_core::testing::compile(&dast) else {
            return None; // the promise is about documents that load
        };
        let off = cells_core::testing::compile_unclassified(&dast).unwrap();
        Some((name, on, off, seeds, counts))
    });
    let builds: Vec<_> = compiles
        .iter()
        .flatten()
        .flat_map(|(name, on, off, seeds, counts)| {
            seeds
                .iter()
                .flat_map(move |&seed| counts.iter().map(move |&c| (name, on, off, seed, c)))
        })
        .collect();
    par_map(&builds, |&(name, on, off, seed, c)| {
        let what = format!("{name}, seed {seed}, count {c:?}");
        let (session, stamped) = settle_at(on, seed, c);
        let at = |compiled: &Arc<Compiled>| {
            let mut math = MathStore::default();
            let mut doc = build(compiled, &session, &mut math, &stamped, false)
                .and_then(|b| b.schedule(compiled.clone(), math))
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            doc.recompute();
            doc
        };
        let checked = at(on);
        let essential: BTreeSet<(ScopeId, TemplateSlot)> =
            checked.structure.essential_slots.iter().copied().collect();
        for key in &checked.structure.walked_essential_slots {
            assert!(
                essential.contains(key),
                "{what}: {key:?} is writable in this build's own walk, not in the record"
            );
        }
        let unclassified = at(off);
        for (action, key) in writes(&unclassified) {
            assert!(
                essential.contains(&key),
                "{what}: {action} writes {key:?}, which the record makes fixed"
            );
        }
    });
}

/// The session and counts of a build with every repeat at `c` (None: as
/// the document's cells settle), letting nested repeats appear.
fn settle_at(compiled: &Arc<Compiled>, seed: u64, c: Option<u32>) -> (Session, Counts) {
    let mut counts: HashMap<(ScopeId, NodeId), u32> = HashMap::new();
    for _ in 0..MAX_PASSES {
        let session = Session::new(seed);
        let mut stamped = Counts::default();
        for (&(scope, node), &n) in &counts {
            stamped.set(scope, node, n);
        }
        let mut math = MathStore::default();
        let mut doc = build(compiled, &session, &mut math, &stamped, false)
            .and_then(|b| b.schedule(compiled.clone(), math))
            .unwrap();
        doc.recompute();
        let mut settled = true;
        for r in &doc.structure.repeats {
            let want = c.unwrap_or_else(|| doc.repeat_count(r));
            if r.iterations != want {
                counts.insert((r.scope, r.node), want);
                settled = false;
            }
        }
        if settled {
            return (Session::new(seed), stamped);
        }
    }
    panic!("the counts did not settle within {MAX_PASSES} builds");
}

/// Every action a student can take on `doc`, each on a copy of it, with
/// the essential keys it writes.
fn writes(doc: &Document) -> Vec<(String, (ScopeId, TemplateSlot))> {
    let mut out = Vec::new();
    let mut record = |action: String, tick: &dyn Fn(&mut Document)| {
        let mut copy = doc.clone();
        tick(&mut copy);
        for &key in copy.session.touched.iter() {
            out.push((action.clone(), key));
        }
    };
    for cell in doc.interactive_cells() {
        let cur = doc.cells[cell.index()];
        let value = match doc.value_types[cell.index()] {
            cells_core::ValueType::Number if cur.is_nan() => 1.0,
            cells_core::ValueType::Number => cur + 1.5,
            // Text and math ask for what they hold: the walk is the same.
            _ => cur,
        };
        record(format!("a request on cell {cell}"), &|d| {
            d.request(&[Request { cell, value }]);
        });
    }
    for c in CompIdx::below(doc.n_components()) {
        match doc.component_type(c) {
            ComponentType::Answer => record(format!("a submit of {c}"), &|d| {
                d.submit(c);
            }),
            ComponentType::TriggerSet | ComponentType::UpdateValue => {
                record(format!("a trigger of {c}"), &|d| {
                    d.trigger(c);
                })
            }
            _ => {}
        }
    }
    out
}

/// A constant depends on the source, the seed and its scope alone: for
/// every document with a repeat, at every seed, a template slot that is a
/// constant in one build of a scope is the same constant in every build of
/// it, whatever the counts, and a document constant has the same value in
/// every scope.
#[test]
fn a_constant_is_the_same_in_every_build() {
    let docs = documents();
    assert!(docs.len() >= 12, "the golden set is missing");
    let mut failures = par_map(&docs, |(name, bytes)| {
        let mut failures = Vec::new();
        let dast = cells_core::dast::load(bytes).unwrap();
        if !has_repeats(&dast) {
            return failures; // one structure, one build
        }
        let types = element_types(&dast);
        let draws = types
            .iter()
            .any(|&(_, t)| draws(t));
        let seeds = if draws { &SEEDS[..] } else { &SEEDS[..1] };
        for &seed in seeds {
            let options = LoadOptions {
                seed,
                ..Default::default()
            };
            let Ok((doc, _)) = Document::load(bytes, options) else {
                continue;
            };
            // A repeat a cycle boxed leaves none to walk.
            let Some(compiled) = doc.loaded.compiled.clone() else {
                continue;
            };
            // (scope, template, template slot) -> (count it was first seen
            // at, class).
            let mut seen: HashMap<(ScopeId, u32, TemplateSlot), (u32, SlotClass)> = HashMap::new();
            // (template, template slot) -> (scope first seen in, value) of
            // a document constant.
            let mut document: HashMap<(u32, TemplateSlot), (ScopeId, f64)> = HashMap::new();
            // One session throughout: scope ids are stable within it. One
            // math with it: its values are handles into it.
            let mut session = Session::new(seed);
            let mut math = MathStore::default();
            for c in COUNTS.chain(COUNTS.rev()) {
                for built in builds_at(&compiled, &mut session, &mut math, c) {
                    for &(key, class) in &built.structure.slot_classes {
                        let (at, first) = *seen.entry(key).or_insert((c, class));
                        if !same_class(first, class) {
                            failures.push(format!(
                                "{name}, seed {seed}: scope {} slot {} is {first:?} at count {at} and {class:?} at count {c}",
                                key.0, key.2
                            ));
                        }
                        if let SlotClass::Constant {
                            value,
                            document: true,
                            ..
                        } = class
                        {
                            let (scope, first) =
                                *document.entry((key.1, key.2)).or_insert((key.0, value));
                            if !same_value(first, value) {
                                failures.push(format!(
                                    "{name}, seed {seed}: document constant at template {} slot {} is {first} in scope {scope} and {value} in scope {}",
                                    key.1, key.2, key.0
                                ));
                            }
                        }
                    }
                }
            }
        }
        failures
    })
    .concat();
    failures.dedup_by(|a, b| a.split(" is ").next() == b.split(" is ").next());
    assert!(
        failures.is_empty(),
        "{} constants change with the counts:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What the check marks a constant (`PortAttrs::CONSTANT`, ADR 0037)
/// holds every constant a build makes, its folds included: at every count
/// and seed of every document, no template slot is a constant in a build
/// and unmarked. The attribute is the fold rule without its scope rule, so
/// it may mark more than a build folds, never less.
#[test]
fn every_constant_a_build_makes_is_one_the_check_marked() {
    let docs = documents();
    assert!(docs.len() >= 12, "the golden set is missing");
    let mut failures = par_map(&docs, |(name, bytes)| {
        let mut failures = Vec::new();
        let dast = cells_core::dast::load(bytes).unwrap();
        let types = element_types(&dast);
        let draws = types.iter().any(|&(_, t)| draws(t));
        let seeds = if draws { &SEEDS[..] } else { &SEEDS[..1] };
        let counts: Vec<u32> = if has_repeats(&dast) {
            COUNTS.collect()
        } else {
            vec![0]
        };
        for &seed in seeds {
            let options = LoadOptions {
                seed,
                ..Default::default()
            };
            let Ok((doc, _)) = Document::load(bytes, options) else {
                continue;
            };
            let Some(compiled) = doc.loaded.compiled.clone() else {
                // No repeat: the load is its one build.
                for &((_, t, slot), class) in &doc.structure.slot_classes {
                    if let SlotClass::Constant { marked: false, .. } = class {
                        failures.push(format!("{name}, seed {seed}: template {t} slot {slot}"));
                    }
                }
                continue;
            };
            let mut session = Session::new(seed);
            let mut math = MathStore::default();
            for &c in &counts {
                for built in builds_at(&compiled, &mut session, &mut math, c) {
                    for &((_, t, slot), class) in &built.structure.slot_classes {
                        if let SlotClass::Constant { marked: false, .. } = class {
                            failures.push(format!(
                                "{name}, seed {seed}, count {c}: template {t} slot {slot}"
                            ));
                        }
                    }
                }
            }
        }
        failures
    })
    .concat();
    failures.dedup();
    assert!(
        failures.is_empty(),
        "{} constants the check did not mark, first: {}",
        failures.len(),
        failures.first().map_or("", String::as_str)
    );
}

/// What the check's evaluator finds of a constant holds in every build
/// (ADR 0037): at every count and seed of every document, a number a build
/// makes a constant lies in the range the evaluator gives its port, and is
/// that value where the range is one value (a document constant, exactly).
#[test]
fn every_constant_lies_in_the_range_the_check_evaluated() {
    use cells_core::program::{Range, ValueType};
    let docs = documents();
    assert!(docs.len() >= 12, "the golden set is missing");
    let failures = par_map(&docs, |(name, bytes)| {
        let mut failures = Vec::new();
        let dast = cells_core::dast::load(bytes).unwrap();
        let types = element_types(&dast);
        let draws = types.iter().any(|&(_, t)| draws(t));
        let seeds = if draws { &SEEDS[..] } else { &SEEDS[..1] };
        let Ok(compiled) = cells_core::testing::compile(&dast) else {
            return failures;
        };
        let ranges = cells_core::testing::constant_ranges(&compiled);
        let counts: Vec<u32> = if has_repeats(&dast) {
            COUNTS.collect()
        } else {
            vec![0]
        };
        let mut check = |what: String, built: &Built| {
            let numbers: std::collections::HashSet<_> = built
                .structure
                .slot_types
                .iter()
                .filter(|(_, ty)| *ty == ValueType::Number)
                .map(|(k, _)| *k)
                .collect();
            for &(key, class) in &built.structure.slot_classes {
                let SlotClass::Constant { value, .. } = class else {
                    continue;
                };
                if !numbers.contains(&key) {
                    continue;
                }
                let Some(&range) = ranges.get(&(key.1, key.2)) else {
                    failures.push(format!(
                        "{what}: template {} slot {} has no range",
                        key.1, key.2
                    ));
                    continue;
                };
                let ok = match range {
                    Range::Top => true,
                    Range::Span(lo, hi) if lo == hi => {
                        value.to_bits() == lo.to_bits() || value == lo
                    }
                    Range::Span(..) => range.holds(value),
                };
                if !ok {
                    failures.push(format!(
                        "{what}: template {} slot {} is {value}, outside {range:?}",
                        key.1, key.2
                    ));
                }
            }
        };
        for &seed in seeds {
            let mut session = Session::new(seed);
            let mut math = MathStore::default();
            for &c in &counts {
                // A count no student reaches (a constant count other than
                // its own) puts an iteration's index outside the range
                // the check gives it, and is no build a session makes.
                for built in builds_at_reachable(&compiled, &mut session, &mut math, c) {
                    check(format!("{name}, seed {seed}, count {c}"), &built);
                }
            }
        }
        failures
    })
    .concat();
    assert!(
        failures.is_empty(),
        "{} constants outside their range:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Two classes of one template slot agree: the same class, and for a
/// constant the same value (NaN equal to NaN) and kind.
fn same_class(a: SlotClass, b: SlotClass) -> bool {
    match (a, b) {
        (
            SlotClass::Constant {
                value: x,
                document: dx,
                ..
            },
            SlotClass::Constant {
                value: y,
                document: dy,
                ..
            },
        ) => same_value(x, y) && dx == dy,
        (SlotClass::Constant { .. }, _) | (_, SlotClass::Constant { .. }) => false,
        _ => true,
    }
}

/// Equal, or both NaN.
fn same_value(x: f64, y: f64) -> bool {
    x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
}

/// Every build, settled or not, on the way to stamping every repeat with
/// `c` iterations, each reading the session the one before returned and
/// lent `math`, which the session's values are handles into.
fn builds_at(
    compiled: &Arc<Compiled>,
    session: &mut Session,
    math: &mut MathStore,
    c: u32,
) -> Vec<Built> {
    builds_forcing(compiled, session, math, c, false)
}

/// [`builds_at`], with a repeat whose count is a constant (a `<repeat
/// for>` over a static sequence, a literal length) at that count: the
/// builds a session can make.
fn builds_at_reachable(
    compiled: &Arc<Compiled>,
    session: &mut Session,
    math: &mut MathStore,
    c: u32,
) -> Vec<Built> {
    builds_forcing(compiled, session, math, c, true)
}

fn builds_forcing(
    compiled: &Arc<Compiled>,
    session: &mut Session,
    math: &mut MathStore,
    c: u32,
    reachable: bool,
) -> Vec<Built> {
    let mut out = Vec::new();
    let mut counts = Counts::default();
    for _ in 0..MAX_PASSES {
        let (doc, next) = build(compiled, session, math, &counts, false)
            .and_then(|built| built.schedule_built(math))
            .expect("a build of a document that loaded");
        *session = next;
        let mut settled = true;
        for r in &doc.structure.repeats {
            let constant = reachable
                .then(|| {
                    let ty = doc.components.component_type[r.comp.index()];
                    let cell = doc.components.comp_cells(r.comp)[ty.count_prop()?];
                    let v = doc.cells[cell.index()];
                    doc.is_const(cell).then(|| {
                        if v.is_finite() && v > 0.0 {
                            v.floor() as u32
                        } else {
                            0
                        }
                    })
                })
                .flatten();
            let c = constant.unwrap_or(c);
            if r.iterations != c {
                counts.set(r.scope, r.node, c);
                settled = false;
            }
        }
        out.push(doc);
        if settled {
            break;
        }
    }
    out
}
