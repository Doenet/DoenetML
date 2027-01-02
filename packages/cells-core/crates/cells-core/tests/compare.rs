//! Whether an edit is safe for every student: `compare_versions` over two
//! sources, for each kind of edit it classes.

use cells_core::dast::Dast;
use cells_core::testing::test_utils::dast_json;
use cells_core::{EditReport, compare_versions};

fn dast(src: &str) -> Dast {
    Dast::from_json(&dast_json(src)).unwrap()
}

fn report(old: &str, new: &str) -> EditReport {
    compare_versions(&dast(old), &dast(new), &[]).unwrap()
}

/// The conditions that fail, by input key.
fn fails(old: &str, new: &str) -> Vec<(String, u8)> {
    report(old, new)
        .failures
        .into_iter()
        .map(|f| (f.key, f.condition))
        .collect()
}

fn safe(old: &str, new: &str) {
    let r = report(old, new);
    assert!(
        r.safe(),
        "expected safe:\n{old}\n->\n{new}\n{:#?}",
        r.failures
    );
}

fn fails_with(old: &str, new: &str, key: &str, condition: u8) {
    let f = fails(old, new);
    assert!(
        f.iter().any(|(k, c)| k == key && *c == condition),
        "expected {key} to fail condition {condition}:\n{old}\n->\n{new}\n{f:?}"
    );
}

const GRAPH: &str = r#"<graph name="g" xMin="-10" xMax="10"><point name="p" x="1" y="2"/></graph>"#;

#[test]
fn an_unchanged_document_is_safe() {
    safe(GRAPH, GRAPH);
}

// What may change freely: text, layout, hints, feedback, formulas that
// feed only what is displayed or credited, correct answers, awards, and
// the starting value of an input only it writes.
#[test]
fn text_layout_and_displayed_formulas_are_safe() {
    let old = r#"<p>Drag the point.</p><numberInput name="n"/><number name="twice">2 $n</number>
<graph name="g"><point name="p" x="1" y="2"/></graph>"#;
    let new = r#"<section><title>New</title><p>Drag the point <em>now</em>.</p><numberInput name="n"/><number name="twice">3 $n</number>
<p>Hint</p><graph name="g"><point name="p" x="1" y="2"/></graph></section>"#;
    safe(old, new);
}

#[test]
fn a_points_starting_position_is_safe() {
    safe(GRAPH, &GRAPH.replace(r#"x="1""#, r#"x="4""#));
}

#[test]
fn a_correct_answer_is_safe() {
    let old = r#"<answer name="a"><mathInput name="mi"/><award><math>x+1</math></award></answer>"#;
    safe(old, &old.replace("x+1", "x+2"));
}

#[test]
fn a_new_input_of_its_own_is_safe() {
    safe(
        GRAPH,
        &format!(r#"{GRAPH}<numberInput name="m"/><graph><point name="q"/></graph>"#),
    );
}

#[test]
fn widening_the_bounds_is_safe() {
    safe(GRAPH, &GRAPH.replace(r#"xmax="10""#, r#"xmax="20""#));
}

// Step 4's table: each failure found in drafting, and the condition that
// catches it.

#[test]
fn raising_xmin_fails_condition_1() {
    fails_with(
        GRAPH,
        &GRAPH.replace(r#"xMin="-10""#, r#"xMin="0""#),
        "g.p",
        1,
    );
}

#[test]
fn reordering_a_choice_input_fails_condition_1() {
    let old = r#"<choiceInput name="c"><choice>a</choice><choice>b</choice></choiceInput>"#;
    let new = r#"<choiceInput name="c"><choice>b</choice><choice>a</choice></choiceInput>"#;
    fails_with(old, new, "c", 1);
    // Appending is safe.
    safe(
        old,
        r#"<choiceInput name="c"><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#,
    );
}

#[test]
fn a_type_change_fails_condition_1() {
    fails_with(
        r#"<numberInput name="b"/>"#,
        r#"<textInput name="b"/>"#,
        "b",
        1,
    );
}

#[test]
fn removing_an_input_fails_condition_1() {
    fails_with(
        r#"<numberInput name="a"/><numberInput name="b"/>"#,
        r#"<numberInput name="b"/>"#,
        "a",
        1,
    );
}

/// The copy reads a cell of its own, which its derivation names.
#[test]
fn a_copy_given_an_override_fails_condition_2() {
    let old = r#"<graph><point name="p" x="1" y="2"/><point name="c" extend="$p"/></graph>"#;
    let new = r#"<graph><point name="p" x="1" y="2"/><point name="c" extend="$p" x="3"/></graph>"#;
    fails_with(old, new, "c", 2);
}

/// An author's value is state only while an input reaches it. Unbinding
/// the input leaves the boolean a constant, and the input reads a cell of
/// its own: its derivation changed.
#[test]
fn an_edit_that_leaves_a_written_value_fixed_fails_condition_2() {
    let old = r#"<boolean name="b"/><booleanInput name="bi" bindValueTo="$b"/>"#;
    let new = r#"<boolean name="b"/><booleanInput name="bi"/>"#;
    fails_with(old, new, "bi", 2);
}

#[test]
fn an_operator_changed_between_an_input_and_a_point_fails_condition_2() {
    let old = r#"<numberInput name="n" value="1"/><graph><point name="q" x="2 $n" y="0"/></graph>"#;
    fails_with(old, &old.replace("2 $n", "3 $n"), "q", 2);
}

#[test]
fn a_default_changed_between_an_input_and_a_point_fails_condition_2() {
    let old = r#"<numberInput name="n" value="1"/><number name="k">2</number>
<graph><point name="q" x="$k $n" y="0"/></graph>"#;
    fails_with(old, &old.replace(">2<", ">3<"), "q", 2);
}

#[test]
fn a_repeat_count_changed_fails_condition_2() {
    let old = r#"<numberInput name="n" value="4"/><number name="half">$n/2</number>
<repeatForSequence name="r" length="$n"><numberInput name="x"/></repeatForSequence>"#;
    fails_with(
        old,
        &old.replace(r#"length="$n""#, r#"length="$half""#),
        "r[*].x",
        2,
    );
}

#[test]
fn a_fixed_or_hide_or_condition_added_around_an_input_fails_condition_2() {
    let old = r#"<booleanInput name="b"/><numberInput name="m"/>"#;
    fails_with(
        old,
        r#"<booleanInput name="b"/><numberInput name="m" fixed="$b"/>"#,
        "m",
        2,
    );
    let point = r#"<booleanInput name="b"/><graph name="g"><point name="p"/></graph>"#;
    fails_with(
        point,
        &point.replace("<point", r#"<point hide="$b""#),
        "g.p",
        2,
    );
    fails_with(
        old,
        r#"<booleanInput name="b"/><conditionalContent><case condition="$b"><numberInput name="m"/></case><else><numberInput name="m"/></else></conditionalContent>"#,
        "m",
        1,
    );
}

#[test]
fn a_new_point_reading_an_old_input_fails_condition_3() {
    let old = r#"<numberInput name="n"/><graph name="g"/>"#;
    let new = r#"<numberInput name="n"/><graph name="g"><point name="p" x="$n" y="0"/></graph>"#;
    fails_with(old, new, "g.p", 3);
}

// A select's options must be identical; content inside them may change.
#[test]
fn a_selects_options_must_be_identical() {
    let old = r#"<select name="s"><option><p>A</p></option><option><p>B</p></option></select>"#;
    safe(old, &old.replace("<p>A</p>", "<p>AA</p>"));
    fails_with(
        old,
        &old.replace("</select>", "<option><p>C</p></option></select>"),
        "s",
        1,
    );
}

// Renaming an input is a removal and an addition, unless the editor
// records the rename.
#[test]
fn a_recorded_rename_is_safe() {
    let old = r#"<section name="s"><numberInput name="a"/></section>"#;
    let new = r#"<section name="t"><numberInput name="a"/></section>"#;
    fails_with(old, new, "s.a", 1);
    let r = compare_versions(&dast(old), &dast(new), &[("s".into(), "t".into())]).unwrap();
    assert!(r.safe(), "{:#?}", r.failures);
}

// An unrelated insertion moves no hash: the signature names nothing by
// position in the tree.
#[test]
fn an_unrelated_insertion_moves_no_hash() {
    let old = r#"<numberInput name="n" value="1"/><number name="k">2</number>
<graph name="g" xMin="$k"><point name="q" x="$k $n" y="0"/></graph><mathInput name="mi" prefill="x"/>"#;
    let new = format!(
        "<p>One</p><number name=\"z\">5</number><graph><point/></graph>{}",
        old.replace("<graph name", "<text>between</text><graph name")
    );
    safe(old, &new);
}

/// A choiceInput's choice count is its domain, not part of its
/// derivation: appending a choice keeps every index a student could have
/// chosen.
#[test]
fn appending_a_choice_is_safe() {
    let old = r#"<choiceInput name="c"><choice>a</choice><choice>b</choice></choiceInput>"#;
    let new = r#"<choiceInput name="c"><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>"#;
    safe(old, new);
}

/// An iteration that reads the one before it is a loop in the template
/// graph, which has an end in every document made from it.
#[test]
fn an_iteration_that_reads_the_one_before_it_is_compared() {
    let old = r#"<repeatForSequence from="1" to="3" valueName="i" name="c"><number><conditionalContent><case condition="$i=1">1</case><else>$c[$i-1]</else></conditionalContent></number></repeatForSequence>
<numberInput name="n"/><graph name="g"><point name="p" x="$c[3]" y="$n"/></graph>"#;
    safe(old, old);
    safe(old, &old.replace("<numberInput", "<p>text</p><numberInput"));
    fails_with(old, &old.replace(">1</case>", ">2</case>"), "g.p", 2);
}

fn safe_renamed(old: &str, new: &str, renames: &[(&str, &str)]) {
    let renames: Vec<(String, String)> = renames
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    let r = compare_versions(&dast(old), &dast(new), &renames).unwrap();
    assert!(r.safe(), "{old}\n->\n{new}\n{:#?}", r.failures);
}

/// The name of an option, a choice or what an answer reads is not what it
/// is: recorded, its rename is safe.
#[test]
fn a_recorded_rename_of_what_no_input_is_named_by_is_safe() {
    let old = r#"<select name="s"><option name="a"><numberInput name="n"/></option><option name="b"><numberInput name="n"/></option></select>"#;
    let new = old.replace(r#"name="a""#, r#"name="first""#);
    safe_renamed(old, &new, &[("s[a]", "s[first]")]);
    assert!(!report(old, &new).safe());

    let old =
        r#"<choiceInput name="c"><choice name="a">x</choice><choice>y</choice></choiceInput>"#;
    let new = old.replace(r#"name="a""#, r#"name="b""#);
    safe_renamed(old, &new, &[("c.a", "c.b")]);

    let old = r#"<mathInput name="mi"/><math name="m">$mi+1</math><answer name="b"><award><when>$m = 2</when></award></answer>"#;
    let new = old
        .replace(r#"name="m""#, r#"name="k""#)
        .replace("$m ", "$k ");
    safe_renamed(old, &new, &[("m", "k")]);
}

/// A text an operator reads is compared as the text it is, whatever else
/// the document names.
#[test]
fn a_constant_text_is_compared_by_what_it_says() {
    let old = r#"<p name="p"><text name="t" valueOnBlank="none"/></p><textInput name="ti" bindValueTo="$t"/>"#;
    let new = old.replace(r#"name="p""#, r#"name="para""#);
    safe_renamed(old, &new, &[("p", "para")]);
    fails_with(old, &old.replace("none", "nothing"), "ti", 2);
}

/// A document is compared as it loads: a bare reference to an answer of
/// choices is the text of the choice submitted, not its place.
#[test]
fn a_bare_reference_to_a_choice_answer_is_compared_as_its_text() {
    let old = r#"<answer name="a"><choiceInput name="ci"><choice credit="1">red</choice><choice>blue</choice></choiceInput></answer>
<textInput name="ti" bindValueTo="$t"/><text name="t">$a</text>"#;
    safe(old, old);
    safe(old, &old.replace("$a<", "$a.submittedResponse<"));
}

/// The iteration a reference names is part of what it reads, though one
/// template stands for them all: an index, constant or from an iteration.
#[test]
fn another_index_of_a_reference_fails_condition_2() {
    let old = r#"<repeatForSequence name="d" length="4" valueName="v" indexName="i"><number name="n"><conditionalContent><case condition="$i > 2">$d[$i-1].n</case><else>$v</else></conditionalContent></number></repeatForSequence>
<graph name="g"><point name="p" x="$d[4].n" y="0"/></graph>"#;
    fails_with(old, &old.replace("$i-1", "$i-2"), "g.p", 2);
    fails_with(old, &old.replace("$d[4]", "$d[3]"), "g.p", 2);
    safe(old, &old.replace("<graph", "<p>text</p><graph"));

    // Another element held alike reads the one before it.
    let old = r#"<graph><repeatForSequence name="r" length="2" valueName="i"><group name="g"><point name="A">(1, 2)</point></group></repeatForSequence><setup><point name="P" extend="$r[1].g.A"/><point name="Q" extend="$r[2].g.A"/></setup></graph>"#;
    fails_with(old, &old.replace("$r[2]", "$r[1]"), "Q", 2);
    // In a math, of a component that reads an item of a sequence.
    let old = r#"<sequence name="s" length="2"/><graph><repeat name="a" for="$s" valueName="n"><point name="P">($n, 2)</point></repeat></graph><graph><repeat name="b" for="$s" valueName="n"><point name="P">($n, $n($a[1].P.x))</point></repeat></graph>"#;
    fails_with(old, &old.replace("$a[1]", "$a[2]"), "b[*].P", 2);

    let old = r#"<repeatForSequence name="r" length="2"><numberInput name="n"/></repeatForSequence><updateValue name="u" target="$r[1].n" newValue="5"/><p>$r[1].n</p>"#;
    fails_with(old, &old.replace(r#""$r[1].n""#, r#""$r[2].n""#), "u", 2);
    // What only shows one is not read by an input.
    safe(old, &old.replace("<p>$r[1].n", "<p>$r[2].n"));
}

/// Whether an index names anything is by how many there are.
#[test]
fn another_length_of_what_an_index_is_into_fails_condition_2() {
    let old = r#"<number name="k">2</number><number name="m">0</number><repeatForSequence name="r" length="$k"><number name="n">5</number></repeatForSequence>
<updateValue name="a" target="$k" newValue="1"/><updateValue name="b" target="$m" newValue="3"/><updateValue name="u" target="$r[2].n" newValue="7"/>"#;
    fails_with(
        old,
        &old.replace(r#"length="$k""#, r#"length="$m""#),
        "u",
        2,
    );
}

/// What a copy starts as is what it copies: another item of a sort.
#[test]
fn a_copy_of_another_item_is_not_safe() {
    let old = r#"<graph><vector name="u" tail="(1,1)">(2,3)</vector><vector name="v" tail="(0,2)">(1,1)</vector></graph>
<setup><sort name="s" sortByProp="x">$u $v</sort></setup><graph><vector name="c" copy="$s[1]"/></graph>"#;
    safe(old, old);
    assert!(!report(old, &old.replace("$s[1]", "$s[2]")).safe());
}

/// A choice is what it shows: the component its content names, not the
/// name.
#[test]
fn another_component_shown_in_a_choice_is_another_choice() {
    let old = r#"<text name="a">red</text><text name="b">blue</text><number name="n">3</number><choiceInput name="c"><choice>$a</choice><choice>it is <math>$n+1</math></choice></choiceInput>"#;
    fails_with(old, &old.replace("<choice>$a", "<choice>$b"), "c", 1);
    fails_with(old, &old.replace(">3<", ">4<"), "c", 1);
    let new = old
        .replace(r#"name="a""#, r#"name="z""#)
        .replace("$a", "$z");
    safe_renamed(old, &new, &[("a", "z")]);
}

/// What reads every iteration reads as many as there are.
#[test]
fn another_count_of_what_is_summed_fails_condition_2() {
    let old = r#"<repeatForSequence name="r" from="1" to="5"><number>2</number></repeatForSequence><number name="s">sum($r)</number>
<graph name="g"><point name="p" x="1" y="$s"/></graph>"#;
    fails_with(old, &old.replace(r#"to="5""#, r#"to="6""#), "g.p", 2);
    let old = r#"<numberInput name="n" value="2"/><numberInput name="k" value="3"/><sequence name="l" length="$n"/><math name="m">($l, x)</math><mathInput name="mi" bindValueTo="$m"/>"#;
    fails_with(
        old,
        &old.replace(r#"length="$n""#, r#"length="$k""#),
        "mi",
        2,
    );
}
