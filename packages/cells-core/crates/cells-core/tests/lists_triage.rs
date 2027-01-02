//! Repeats, lists, selects and samplers: what sweep 7's triage of the
//! parity tests fixed, by what a component shows (ADR 0108).

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

/// The text `name` shows.
fn text(doc: &Document, name: &str) -> String {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no component {name}"));
    doc.rendered_text(c).trim().to_string()
}

/// Write `value` to `name`'s `prop`.
fn set(doc: &mut Document, name: &str, prop: &str, value: f64) {
    let c = doc.resolve_path(name).expect("a component");
    let cell = doc.prop_cells(c, prop).expect("a prop")[0];
    doc.request(&[Request { cell, value }]);
}

#[test]
fn a_collect_hides_a_hidden_originals_copy_unless_its_hide_says_not() {
    let doc = load(
        r#"<p name="p1"><text hide>secret</text><text>public</text></p>
           <p name="p2">Hidden: <collect componentType="text" from="$p1"/></p>
           <p name="p3">Shown: <collect componentType="text" from="$p1" hide="false"/></p>
           <p name="p4">None: <collect componentType="text" from="$p1" hide/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p2"), "Hidden: public");
    assert_eq!(text(&doc, "p3"), "Shown: secret, public");
    assert_eq!(text(&doc, "p4"), "None:");
}

#[test]
fn a_collects_hide_follows_a_reference() {
    let mut doc = load(
        r#"<p name="p1"><text>a</text><text>b</text></p>
           <booleanInput name="h"><label>h</label></booleanInput>
           <p name="p2">c: <collect componentType="text" from="$p1" hide="$h"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p2"), "c: a, b");
    set(&mut doc, "h", "value", 1.0);
    assert_eq!(text(&doc, "p2"), "c:");
}

#[test]
fn a_collect_gathers_at_most_its_max_number() {
    let doc = load(
        r#"<group name="g"><number>1</number><number>2</number><number>3</number></group>
           <p name="p1"><collect name="c" componentType="number" from="$g" maxNumber="2"/></p>
           <p name="p2"><collect name="c2" componentType="number" from="$g"/></p>
           <p name="p3">[$c.numItems] [$c2.numItems]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "1, 2");
    assert_eq!(text(&doc, "p2"), "1, 2, 3");
    // Its `maxNumber` is an attribute, not a property (LISTS-2.3).
    assert_eq!(text(&doc, "p3"), "[2] [3]");
}

#[test]
fn a_count_of_a_repeat_or_a_collect_counts_its_items() {
    let mut doc = load(
        r#"<numberInput name="n" value="3"/>
           <repeatForSequence from="1" to="$n" indexName="i" name="Ps">
             <setup><number name="m">$i</number></setup>
             <point name="P">($m,0)</point>
           </repeatForSequence>
           <group name="g"><number>1</number><number>2</number></group>
           <collect name="c" componentType="number" from="$g"/>
           <p name="p"><count name="k">$Ps</count> <count>$Ps 7 $c</count></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 6");
    set(&mut doc, "n", "value", 5.0);
    assert_eq!(text(&doc, "p"), "5 8");
}

#[test]
fn index_operators_compare_texts_as_text_and_booleans_false_first() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput>
           <p name="p1"><argMax type="text">pear apple fig</argMax></p>
           <p name="p2"><searchSorted type="text" target="b">2 10</searchSorted></p>
           <p name="p3"><indexOf type="boolean" target="$b">false true false</indexOf></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "1");
    assert_eq!(text(&doc, "p2"), "0");
    assert_eq!(text(&doc, "p3"), "1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p3"), "2");
}

/// A count of nothing is 0, written or an empty list (LISTS-2.11,
/// count.items); a count of an empty list and a value counts the value.
#[test]
fn a_count_of_nothing_is_0() {
    for (src, shows) in [
        (
            r#"<list name="e" type="number"/><p name="c"><count>$e</count></p>"#,
            "0",
        ),
        (r#"<p name="c"><count></count></p>"#, "0"),
        (
            r#"<list name="e" type="number"/><p name="c"><count>$e 3</count></p>"#,
            "1",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(text(&doc, "c"), shows, "{src}");
    }
}

/// A plain `<mathInput>` bound to a math list, by its content or by
/// `bindValueTo`, holds one math, which the list is not (LISTS-1.7): it is
/// bound to a blank, an input of its own, with a warning at the list that
/// suggests `list` (doenet-w0203). A `<mathInput list>` takes the list.
#[test]
fn a_plain_math_input_bound_to_a_list_is_bound_to_a_blank() {
    for input in [
        r#"<mathInput name="mi">$l</mathInput>"#,
        r#"<mathInput name="mi" bindValueTo="$l"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<list name="l" type="math">1 2</list>{input}<p name="p">$mi</p>"#
        ))
        .unwrap();
        // Unlabeled, the input is also an accessibility advisory.
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| d.code)
            .filter(|c| *c != "doenet-a0003")
            .collect();
        assert_eq!(codes, ["doenet-w0203"], "{input}: {:?}", doc.diagnostics());
        assert!(
            doc.diagnostics()[0]
                .message
                .contains("<mathInput list>$l</mathInput>"),
            "{:?}",
            doc.diagnostics()
        );
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "＿", "{input}");
        let mi = doc.resolve_path("mi").unwrap();
        let h = doc.parse_math_for(mi, "x").unwrap();
        doc.act(mi, "updateImmediateValue", &[h]);
        doc.act(mi, "updateValue", &[]);
        assert_eq!(doc.rendered_text(p), "x", "{input}");
        let l = doc.resolve_path("l").unwrap();
        assert_eq!(doc.rendered_text(l), "1, 2", "{input}");
    }
    let doc = load(
        r#"<list name="l" type="math">1 2</list><mathInput name="mi" list>$l</mathInput><p name="p">$mi</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics().iter().any(|d| d.code == "doenet-w0203"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 2");
}

/// A select of one (a `<selectFromSequence>` with no `numToSelect`) names
/// one value: a plain math input bound to it is bound to that value. A
/// value drawn is fixed, so the input warns that it can never write
/// (#3178), and says nothing else.
#[test]
fn a_plain_math_input_bound_to_a_select_of_one_is_bound_to_it() {
    let doc = load(
        r#"<p><selectFromSequence name="b" from="6" to="6"/></p><mathInput name="mb"><label>b</label>$b</mathInput><p name="p">$mb</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        ["cells-request-lands-nowhere"],
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "6");
}

/// A point or a polyline vertex read from an entry past an empty list's
/// end is a blank, as on the current core, which draws nothing and says
/// nothing: no arity error (CORE-REQUESTS row 174).
#[test]
fn an_entry_of_an_empty_list_as_a_coordinate_is_a_blank() {
    for src in [
        r#"<numberList name="v"/><graph><repeatForSequence from="1" to="2" indexName="i"><point>($v[$i], )</point></repeatForSequence></graph>"#,
        r#"<numberList name="v"/><graph><point>($v[1], 2)</point></graph>"#,
        r#"<numberList name="v"/><graph><polyline vertices="($v[1], 2) (3,4)"/></graph>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-arity-mismatch"),
            "{src}: {:?}",
            doc.diagnostics()
        );
    }
}

/// A list input bound to a list whose only content is one list, as deep as
/// they nest, or to a list holding another list input, writes an entry of
/// any count to the list held, and the other list input's items where they
/// stand (#4106).
#[test]
fn a_list_input_writes_through_a_wrapper_of_one_list() {
    for (doenet, input, entry, read) in [
        (
            r#"<list name="w"><list name="ml" type="math">1 2</list></list><mathInput list name="i">$w</mathInput><p name="p">$ml</p>"#,
            "i",
            "5, 6, 7",
            "5, 6, 7",
        ),
        (
            r#"<list name="w"><list><list name="ml" type="math">1 2</list></list></list><mathInput list name="i">$w</mathInput><p name="p">$ml</p>"#,
            "i",
            "3, 4, 5",
            "3, 4, 5",
        ),
        (
            r#"<list name="ml" type="math">1 2</list><list name="w"><list extend="$ml"/></list><mathInput list name="i">$w</mathInput><p name="p">$ml</p>"#,
            "i",
            "8",
            "8",
        ),
        (
            r#"<mathInput list name="mj" prefill="1, 2"/><list name="w" type="math">1 $mj</list><mathInput list name="i">$w</mathInput><p name="p">$mj</p>"#,
            "i",
            "4, 5, 6",
            "5, 6",
        ),
    ] {
        let mut doc = load(doenet).unwrap();
        let c = doc.resolve_path(input).unwrap();
        let h = doc.parse_math_for(c, entry).unwrap();
        let cell = doc.cell(input, "expr").unwrap();
        doc.request(&[Request { cell, value: h }]);
        assert_eq!(text(&doc, "p"), read, "{doenet}");
    }
}

/// A copy of a list of its own pieces, or of a list holding one, has a list
/// of its own: a list input bound to the copy writes the copy alone, and
/// one bound to the original leaves the copy as it is (#4106).
#[test]
fn a_copy_of_a_list_of_its_own_pieces_has_its_own() {
    for doenet in [
        r#"<list name="ml" type="math">1 2</list><list name="c" copy="$ml"/><mathInput list name="i">$c</mathInput><mathInput list name="iw">$ml</mathInput><p name="p">$ml|$c</p>"#,
        r#"<list name="w"><list name="ml" type="math">1 2</list></list><list name="c" copy="$w"/><mathInput list name="i">$c</mathInput><mathInput list name="iw">$w</mathInput><p name="p">$ml|$c</p>"#,
    ] {
        let mut doc = load(doenet).unwrap();
        assert_eq!(text(&doc, "p"), "1, 2|1, 2", "{doenet}");
        for (input, entry) in [("i", "9"), ("iw", "5, 6, 7")] {
            let c = doc.resolve_path(input).unwrap();
            let h = doc.parse_math_for(c, entry).unwrap();
            let cell = doc.cell(input, "expr").unwrap();
            doc.request(&[Request { cell, value: h }]);
        }
        assert_eq!(text(&doc, "p"), "5, 6, 7|9", "{doenet}");
    }
}

/// An `<updateValue>` whose new value is `()` sets a blank, `＿` (there is
/// no empty tuple), and is drawn with no error (CORE-REQUESTS row 209).
#[test]
fn an_update_value_setting_empty_brackets_sets_a_blank() {
    for (new_value, after) in [("()", "＿"), ("() 3", "＿, 3")] {
        let mut doc = load(&format!(
            r#"<setup><list type="math" name="l">1 2</list></setup><updateValue name="u" target="$l" newValue="{new_value}"><label>Reset</label></updateValue><p name="p">$l</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), after);
    }
}

/// A list input bound to one value that is no list is a list of it: a
/// circle's radius, a number, which an entry sets, and a point.
#[test]
fn a_list_input_bound_to_one_value_is_a_list_of_it() {
    for (bound, before, after) in [
        ("$c.radius", "2|1|2", "5|1|5"),
        ("$P.x", "1|1|1", "5|1|5"),
        ("$P", "(1, 2)|1|(1, 2)", "(1, 2)|1|(1, 2)"),
    ] {
        let mut doc = load(&format!(
            r#"<graph><circle name="c" radius="2"/><point name="P">(1,2)</point></graph><mathInput name="i" list bindValueTo="{bound}"/><p name="p">$i|$i.numItems|{bound}</p>"#
        ))
        .unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            before,
            "{bound}"
        );
        let i = doc.resolve_path("i").unwrap();
        let five = doc.parse_math_for(i, "5").unwrap();
        doc.act(i, "updateImmediateValue", &[five]);
        doc.act(i, "updateValue", &[]);
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            after,
            "{bound}"
        );
    }
}

/// One tuple entered in a list input is one item (LISTS-1.2), wherever its
/// items are read, and one a write through `$mi[1]` replaces whole.
#[test]
fn one_tuple_in_a_list_input_is_one_item() {
    let mut doc = load(
        r#"<number name="k" hide>2</number><mathInput list name="mi" prefill="(3,4)"/><mathInput name="e" bindValueTo="$mi[1]"/>
<p name="p">$mi[1]|$mi[2]|$mi[$k]|$mi[1][2]|<list>1 $mi</list>|<sort>$mi</sort>|<repeat for="$mi" valueName="v">[$v]</repeat></p>"#,
    )
    .unwrap();
    let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), "(3, 4)|＿|＿|4|1, (3, 4)|(3, 4)|[(3, 4)]");
    let e = doc.resolve_path("e").unwrap();
    for (typed, shows) in [
        ("(8,9)", "(8, 9)|＿|＿|9|1, (8, 9)|(8, 9)|[(8, 9)]"),
        ("7", "7|＿|＿|＿|1, 7|7|[7]"),
    ] {
        let typed = doc.parse_math_for(e, typed).unwrap();
        doc.act(e, "updateImmediateValue", &[typed]);
        doc.act(e, "updateValue", &[]);
        assert_eq!(p(&doc), shows);
    }
}

/// An entry into a list of numbers lands whatever they are: none is taken
/// for the handle of a math, a list among them, whose place it equals.
#[test]
fn an_entry_lands_whatever_number_it_replaces() {
    for doenet in [
        r#"<graph><circle name="c" radius="N"/></graph><mathInput list name="i" bindValueTo="$c.radius"/>"#,
        r#"<mathInput name="k" prefill="1"/><repeatForSequence name="r" length="$k"><number>N</number></repeatForSequence><mathInput list name="i" bindValueTo="$r"/>"#,
        r#"<number name="n">N</number><list name="w">$n</list><mathInput list name="i" bindValueTo="$w"/>"#,
    ] {
        for n in 0..12 {
            let mut doc = load(&doenet.replace('N', &n.to_string())).unwrap();
            let i = doc.resolve_path("i").unwrap();
            let typed = doc.parse_math_for(i, "90").unwrap();
            doc.act(i, "updateImmediateValue", &[typed]);
            doc.act(i, "updateValue", &[]);
            assert_eq!(doc.rendered_text(i), "90", "{n}: {doenet}");
        }
    }
}

/// What `$cc` names, a conditional whose case holds a bare reference, is
/// that value while the case is shown and nothing while it isn't, an
/// input's too: in a list, a sum, a sort, math and an input bound to it.
#[test]
fn a_reference_in_a_case_is_read_only_while_the_case_is_shown() {
    let doenet = |held: &str, reader: &str| {
        format!(
            r#"<mathInput name="n" prefill="1"/><mathInput name="one" prefill="7"/><mathInput list name="mi" prefill="3, 4"/><textInput name="t" prefill="u"/><booleanInput name="b" prefill="true"/><setup><math name="m">x</math><list name="l">3 4</list></setup><conditionalContent name="cc"><case condition="$n=2">{held}</case></conditionalContent><p name="p">{reader}</p>"#
        )
    };
    for (held, one) in [
        ("$one", "7"),
        ("$mi", "3, 4"),
        ("$l", "3, 4"),
        ("$t", "u"),
        ("$b", "true"),
        ("$m", "x"),
    ] {
        let bound = r#"<mathInput bindValueTo="$cc"/>"#;
        let listed = r#"<mathInput list bindValueTo="$cc"/>"#;
        for (reader, shown, hidden) in [
            ("<list>$cc</list>", one.to_string(), ""),
            ("<list>true $cc</list>", format!("true, {one}"), "true"),
            ("<list type=\"math\">1 $cc</list>", format!("1, {one}"), "1"),
            ("<sort>$cc</sort>", one.to_string(), ""),
            ("<math>$cc</math>", one.to_string(), "＿"),
            (bound, one.to_string(), "＿"),
            (listed, one.to_string(), "＿"),
        ] {
            // Words and truth values are each read where they fit alone.
            let fits = match held {
                "$b" => reader.contains("true") || reader == "<list>$cc</list>",
                "$t" => !reader.contains("true") && !reader.contains("type"),
                "$l" => {
                    !reader.contains("true") && !reader.contains("ath>") && !reader.contains("bind")
                }
                _ => !reader.contains("true"),
            };
            if !fits {
                continue;
            }
            let mut doc = load(&doenet(held, reader)).unwrap();
            let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
            assert_eq!(p(&doc), hidden, "{held} in {reader}, hidden");
            set(&mut doc, "n", "value", 2.0);
            assert_eq!(p(&doc), shown, "{held} in {reader}, shown");
            set(&mut doc, "n", "value", 1.0);
            assert_eq!(p(&doc), hidden, "{held} in {reader}, hidden again");
        }
    }
}

/// An entry into an input bound to a conditional reaches what its case
/// names while the case is shown, and the input's own while it isn't
/// (INTERACTION-1.1, #5970): a list's is still a blank.
#[test]
fn an_input_bound_to_a_conditional_writes_only_the_case_shown() {
    for list in ["", " list"] {
        for cases in [
            r#"<case condition="$n=2">$one</case>"#,
            r#"<case condition="$n=2">$one</case><case condition="$n=3">$m</case>"#,
            r#"<case condition="$n=2">$one</case><case condition="$n=3"><math>5</math></case>"#,
        ] {
            let mut doc = load(&format!(
                r#"<setup><math name="m">x</math></setup><mathInput name="n" prefill="1"/><mathInput name="one" prefill="7"/><conditionalContent name="cc">{cases}</conditionalContent><mathInput name="i"{list} bindValueTo="$cc"/>"#
            ))
            .unwrap();
            let enter = |doc: &mut Document| {
                let i = doc.resolve_path("i").unwrap();
                let typed = doc.parse_math_for(i, "8").unwrap();
                doc.act(i, "updateImmediateValue", &[typed]);
                doc.act(i, "updateValue", &[]);
                (text(doc, "i"), text(doc, "one"))
            };
            let own = if list.is_empty() { "8" } else { "＿" };
            assert_eq!(enter(&mut doc), (own.into(), "7".into()), "{list} {cases}");
            set(&mut doc, "n", "value", 2.0);
            assert_eq!(text(&doc, "i"), "7", "{list} {cases}");
            assert_eq!(enter(&mut doc), ("8".into(), "8".into()), "{list} {cases}");
        }
    }
}

/// So does one bound to maths that are numbers, one in each case.
#[test]
fn a_list_input_bound_to_cases_of_numbers_is_the_one_shown() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><conditionalContent name="cc"><case condition="$n=2"><math>4</math></case><else><math>5</math></else></conditionalContent><mathInput name="i" list bindValueTo="$cc"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "i"), "5");
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(text(&doc, "i"), "4");
}
