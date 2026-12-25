//! Documents the tree changes of `testing::mutate` found: each stopped the
//! load, and here loads and shows what it should, or is refused where it
//! is wrong.

mod common;
use common::text;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shows(src: &str, want: &str) -> Document {
    let doc = load(src).unwrap_or_else(|e| panic!("{e}: {src}"));
    assert_eq!(text(&doc, "q"), want, "{src}");
    doc
}

fn has(doc: &Document, code: &str) -> bool {
    doc.diagnostics().iter().any(|d| d.code == code)
}

#[test]
fn two_values_are_compared_in_a_repeat_and_in_a_conditional() {
    shows(
        r#"<repeat for="1 2" name="r"><boolean name="b">$l = $l</boolean><boolean name="c">$l != $k</boolean></repeat>
           <list name="l">1 2</list><list name="k">2 1</list><p name="q">$r[1].b $r[2].c</p>"#,
        "true true",
    );
    shows(
        r#"<conditionalContent condition="true"><boolean name="b"><math>x</math> = <math>y</math></boolean></conditionalContent>
           <p name="q">$b</p>"#,
        "false",
    );
}

/// Only the comparison is boxed with a list it reads, not the section it
/// is in.
#[test]
fn a_comparison_of_a_boxed_list_leaves_its_section() {
    shows(
        r#"<section><p name="q">hello</p><boolean>$l = $l</boolean></section>
           <list name="l"><graph/><math/></list>"#,
        "hello",
    );
}

#[test]
fn a_name_in_a_conditional_is_read_in_a_copy_of_what_holds_both() {
    let copied = |tag: &str| {
        format!(
            r#"<{tag} name="m"><conditionalContent condition="$b"><math name="W">3</math></conditionalContent><math name="x">$W + 1</math></{tag}>
               <{tag} copy="$m" name="n"/><boolean name="b">true</boolean><p name="q">$n.x</p>"#
        )
    };
    shows(&copied("group"), "3 + 1");
    shows(&copied("section"), "3 + 1");
}

#[test]
fn a_list_of_more_than_255_entries_has_its_text() {
    let entries: Vec<String> = (1..=300).map(|k| k.to_string()).collect();
    let want = entries.join(", ");
    shows(
        &format!(
            r#"<list name="l">{}</list><p name="q">$l</p>"#,
            entries.join(" ")
        ),
        &want,
    );
    let sums: Vec<String> = (2..=301).map(|k| k.to_string()).collect();
    shows(
        r#"<function name="f">x+1</function>
           <functionIterates name="fi" function="$f" initialValue="1" numIterates="300"/>
           <text name="q">$fi.iterates</text>"#,
        &sums.join(", "),
    );
}

#[test]
fn a_head_beside_a_tail_and_a_displacement_is_not_used() {
    shows(
        r#"<vector displacement="(5,6)" head="c" tail="(1,2)" name="v"/><p name="q">$v.head $v.tail</p>"#,
        "(6, 8) (1, 2)",
    );
}

/// A setting that is true or false reads a reference as a `<boolean>` of it
/// does: a text or a number is neither, so false, with a warning.
#[test]
fn a_text_is_not_true_or_false() {
    let hidden = |given: &str| {
        format!(
            r#"{given}<odeSystem name="o" initialConditions="1" hideInitialCondition="$t"><rightHandSide>x</rightHandSide></odeSystem>
               <text name="q">$o.hideInitialCondition</text>"#
        )
    };
    let doc = shows(&hidden(r#"<text name="t">hi</text>"#), "false");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("not true or false"))
    );
    shows(&hidden(r#"<number name="t">1</number>"#), "false");
    shows(&hidden(r#"<boolean name="t">true</boolean>"#), "true");
}

#[test]
fn a_list_is_not_the_value_of_a_text_input() {
    let doc = shows(
        r#"<textInput><sort>3 1</sort></textInput><p name="q">a</p>"#,
        "a",
    );
    assert!(has(&doc, "cells-value-does-not-fit"));
}

/// A name that is not one is refused; it takes no other element's place.
#[test]
fn a_blank_name_is_an_error_at_its_element() {
    let doc = shows(
        r##"<list><p/></list><list name=" "><list/><triangle/></list><p name="p#1">a</p><p name="q">b</p>"##,
        "b",
    );
    assert!(has(&doc, "doenet-e0025"));
}

#[test]
fn a_boxed_input_a_style_is_read_from() {
    shows(
        r#"<graph><point name="P" markerStyle="$k">(1,2)</point></graph>
           <textInput name="k"><p>a</p></textInput><p name="q">a</p>"#,
        "a",
    );
}

#[test]
fn a_boxed_list_in_an_option_is_read_by_name() {
    shows(
        r#"<select><option><list name="e" type="math"><graph/></list></option></select><p>$e</p><p name="q">a</p>"#,
        "a",
    );
}

#[test]
fn a_label_alone_in_a_math() {
    shows(
        r#"<math name="m"><label>a</label></math><p name="q">b</p>"#,
        "b",
    );
}

#[test]
fn a_module_extended_beside_its_variant_control() {
    let doc = shows(
        r#"<module name="m"><variantControl variantNames="apple cherry"/><math name="x">3</math></module>
           <module extend="$m" k="4" name="n"/><p name="q">$n.x</p>"#,
        "3",
    );
    assert!(has(&doc, "doenet-e0004"));
}

/// What an option of a pick within a pick holds reads its references from
/// where the option is, however many picks and names lead to it.
#[test]
fn an_option_of_a_nested_pick_is_copied_with_what_it_reads() {
    let nested = |before: &str, first: &str, held: &str| {
        format!(
            r#"{before}<select name="o" numToSelect="2" withReplacement><option>{first}
               <select name="p" numToSelect="2" withReplacement><option><text name="s">a</text>{held}</option></select></option></select>
               <p name="q">|<group extend="$o[2].p[1]"/>|</p>"#
        )
    };
    shows(
        &nested(r#"<number name="cc">2</number>"#, "", "$cc"),
        "|a2|",
    );
    shows(&nested("", r#"<number name="z">7</number>"#, "$z"), "|a7|");
    shows(&nested("", "", "<text>b</text>"), "|ab|");
}

/// Iterations of text alone hold no component, so each item is blank.
#[test]
fn a_repeat_over_a_repeat_of_text() {
    shows(
        r#"<repeatForSequence name="r" length="3">f</repeatForSequence>
           <p name="q"><repeat for="$r" valueName="v">[$v]</repeat></p>"#,
        "[＿], [＿], [＿]",
    );
}

#[test]
fn a_repeat_over_a_select_that_names_no_item() {
    shows(
        r#"<select name="s"><option><math>1</math></option></select>
           <p name="q"><repeat for="$s">[a]<math>x</math></repeat></p>"#,
        "[a]x",
    );
}

/// The wrong type is told of once, and the rest of both graphs is there.
#[test]
fn a_collect_of_no_type_in_a_copied_graph() {
    let doc = shows(
        r#"<graph name="g1"><point name="A">(1,2)</point></graph>
           <graph name="g2"><collect componentType="poimt" from="$g1" name="c"/><point name="B">(3,4)</point></graph>
           <graph extend="$g2" name="g3"/><p name="q">$g3.B</p>"#,
        "(3, 4)",
    );
    assert!(has(&doc, "doenet-w0073"));
}

/// A copy of itself reads no cell of its own, so no loop of values shows
/// it (NAMES-1.7); the same of two, each a copy of the other.
#[test]
fn a_copy_of_itself() {
    for (doenet, text) in [
        (
            r#"<p name="q">[<math name="a" copy="$a"/>] ok</p>"#,
            "[] ok",
        ),
        (
            r#"<p name="q">[<text name="a" copy="$b"/><text name="b" copy="$a"/>] ok</p>"#,
            "[] ok",
        ),
    ] {
        assert!(has(&shows(doenet, text), "doenet-e0005"), "{doenet}");
    }
}

/// Neither has a value until it is submitted, so there is no loop
/// (ANSWERS), but each shows by the settings of the other.
#[test]
fn two_answers_each_the_others_value() {
    shows(
        r#"<answer name="a">$b</answer><p name="q">$a $b</p><answer name="b">$a</answer>"#,
        "＿ ＿",
    );
}

/// A copy of a number written in the iteration has no node of its own, as
/// the iteration's index has none: it is not that index. Read as it, every
/// item was entry 2, and a copy of a number that reads the item a cycle.
#[test]
fn a_repeat_over_a_list_beside_a_copied_number() {
    shows(
        r#"<list type="math" name="l">7 8 9</list>
           <p name="q"><repeat for="$l" valueName="v"><group name="g"><number>2</number></group><group extend="$g"/>[$v]</repeat></p>"#,
        "22[7], 22[8], 22[9]",
    );
    shows(
        r#"<list type="math" name="l">1 2</list>
           <p name="q"><repeat for="$l" valueName="v"><group name="g"><number>1+$v</number></group><group extend="$g"/></repeat></p>"#,
        "22, 33",
    );
}

/// The lists in a choice a copied group holds are of their source's type:
/// they were left unsettled, a core bug at each.
#[test]
fn a_copied_group_whose_option_holds_a_list() {
    for copy in ["copy", "extend"] {
        shows(
            &format!(
                r#"<p name="q"><group name="g"><select><option><list type="math" name="l">1 2</list> $l[1] $l.numItems</option></select></group>|<group {copy}="$g"/></p>"#
            ),
            "1, 2 1 2|1, 2 1 2",
        );
    }
    shows(
        r#"<p name="q"><group name="g"><repeat for="5 6"><list type="math" name="l">1 2</list><repeat for="$l" valueName="v">[$v]</repeat></repeat></group>|<group extend="$g"/></p>"#,
        "1, 2[1], [2], 1, 2[1], [2]|1, 2[1], [2], 1, 2[1], [2]",
    );
}

/// Only an answer is made from an answer. A `<p>` of one that extends
/// another gave that one its clones too early, and the pass that makes an
/// answer's own children read them as written.
#[test]
fn a_container_of_an_answer_that_extends_another() {
    for (content, tag) in [
        ("<when/>", "p"),
        ("<award>x</award>", "section"),
        (
            r#"<mathInput name="mi"/><award><when>$mi=x</when></award>"#,
            "group",
        ),
    ] {
        shows(
            &format!(
                r#"<answer name="a">{content}</answer><answer name="b" extend="$a"/><{tag} extend="$b"/><p name="q">ok</p>"#
            ),
            "ok",
        );
    }
}

/// A vector whose two attributes name each other: whether it has three
/// coordinates was asked of itself twice at each step, 2^32 times.
#[test]
fn a_vector_whose_attributes_name_each_other() {
    shows(
        r#"<vector name="t" displacement="$t.tail" tail="$t.displacement"/><p name="q">$t.tail</p>"#,
        "\u{ff3f}",
    );
    // No cycle, and as much work: each names the one before it twice.
    let mut chain = r#"<vector name="v0" displacement="(1,2)"/>"#.to_string();
    for i in 1..30 {
        let j = i - 1;
        chain += &format!(
            r#"<vector name="v{i}" displacement="$v{j}.tail" tail="$v{j}.displacement"/>"#
        );
    }
    shows(
        &format!(r#"{chain}<p name="q">$v28.displacement</p>"#),
        "(1, 2)",
    );
}

/// A group that copies itself in a case holds itself, however many groups
/// the way round goes through: each copy outlined the case anew, with a
/// copy of its own to expand, without end. One written into a copy, beside
/// what it was given, holds only that.
#[test]
fn a_group_that_copies_itself_in_a_case() {
    const B: &str = r#"<booleanInput name="b" prefill="true"/>"#;
    let case = |of: &str| {
        format!(
            r#"<conditionalContent><case condition="$b"><group extend="${of}"/></case></conditionalContent>"#
        )
    };
    let p = |held: &str| format!(r#"<p name="q">{held}ok</p>"#);
    let use_g = p(r#"<group extend="$g"/>"#);
    shows(
        &format!(r#"{B}<group name="g">G{}</group>{use_g}"#, case("g")),
        "Gok",
    );
    shows(
        &format!(r#"{B}{use_g}<group name="g">G{}</group>"#, case("g")),
        "Gok",
    );
    shows(
        &format!(
            r#"{B}<group name="g">G{}</group><group name="h">H{}</group>{use_g}"#,
            case("h"),
            case("g")
        ),
        "Gok",
    );
    shows(
        &format!(
            r#"<group name="g">G<select><option><group extend="$g"/></option></select></group>{use_g}"#
        ),
        "Gok",
    );
    // No cycle: the case is the copy's own.
    shows(
        &format!(
            r#"{B}<group name="g">G</group><group name="h" extend="$g">{}</group><group name="i" extend="$h"/>{}"#,
            case("g"),
            p(r#"<group copy="$i"/>"#)
        ),
        "GGok",
    );
}

/// A table in a row, collecting the rows that one is among, holds itself.
#[test]
fn a_collect_of_what_holds_it() {
    shows(
        r#"<setup><group name="rows"><row><cell>a</cell><tabular><collect componentType="row" from="$rows"/></tabular></row></group></setup>
           <tabular><collect componentType="row" from="$rows"/></tabular><p name="q">ok</p>"#,
        "ok",
    );
}

/// `$r[2].b` as a target is the iteration's component: what stands at its
/// place in the document around, a group of one, is not looked into, which
/// stopped the load or wrote another component.
#[test]
fn a_target_in_an_iteration_beside_a_group_of_one() {
    for (before, after) in [("", ""), ("<group>", "</group>")] {
        let mut doc = shows(
            &format!(
                r#"{before}<p><repeat name="r" for="1 2" valueName="v"><number name="b">3</number><number name="c">4</number></repeat><updateValue name="go" target="$r[2].b" newValue="7"/></p>{after}<p name="q">$r[1].b $r[2].b $r[2].c</p>"#
            ),
            "3 3 4",
        );
        let go = doc.resolve_path("go").unwrap();
        assert!(doc.act(go, "updateValue", &[]).dropped.is_empty());
        assert_eq!(text(&doc, "q"), "3 7 4");
    }
}

/// An element boxed after it was planned has no echo of what it writes.
#[test]
fn a_box_has_no_echo() {
    shows(
        r#"<ion name="m"><moduleAttributes/><feedbackDefinition>[$isResponse]</feedbackDefinition></ion><module copy="$m" isResponse=""/><p name="q">ok</p>"#,
        "ok",
    );
}

/// Categories a list with nothing in it names are none: no count, as an
/// empty `categories` has.
#[test]
fn a_tally_of_no_categories_has_no_counts() {
    shows(
        r#"<list name="v"/><p name="q">[<tally name="t" categories="$v">1 2</tally>] $t.numComponents</p>"#,
        "[] 0",
    );
}

/// What `$b` was made from is what a case holds, which no DoenetML is
/// written for: a component of another type made from it is an error at it.
#[test]
fn a_component_made_from_a_copy_out_of_a_case_is_refused() {
    for made in [
        r#"<endpoint copy="$b"/>"#,
        r#"<text copy="$b"/>"#,
        r#"<text copy="$b.text"/>"#,
    ] {
        let doc = shows(
            &format!(
                r#"<conditionalContent condition="true"><p name="a">x</p></conditionalContent><p copy="$a" name="b"/>{made}<p name="q">$b.text</p>"#
            ),
            "x",
        );
        assert!(has(&doc, "cells-unsupported"), "{made}");
    }
}

/// A power too large for any number is no wait: it was worked out digit by
/// digit, for seven seconds and for half a minute.
#[test]
fn a_huge_power_is_quick() {
    let start = std::time::Instant::now();
    shows(r#"<math name="m">5^57755.5</math><p name="q">ok</p>"#, "ok");
    shows(
        r#"<math name="m" simplify>arctan(33^2333)</math><p name="q">ok</p>"#,
        "ok",
    );
    assert!(start.elapsed().as_secs() < 20);
}

/// A select of one named in a pick stands for what it shows, which an index
/// after it reads into: a text has nothing to index.
#[test]
fn an_index_after_a_select_of_one_in_a_pick() {
    let select = |inner: &str| {
        format!(
            r#"<select name="o" numToSelect="2" withReplacement><option><select name="s" {inner}><option><text>a</text></option><option><text>a</text></option></select></option></select><p name="q">$o[1].s[1]</p>"#
        )
    };
    let doc = shows(&select(""), "\u{ff3f}");
    assert!(has(&doc, "cells-not-indexable"));
    shows(&select(r#"numToSelect="2""#), "a");
}

/// What an option holds, a choice input or an answer with one, extended as
/// another type or in a `<group>`.
#[test]
fn an_extend_of_a_pick_with_a_choice_input() {
    let select = |two: &str| {
        format!(
            r#"<select name="o" numToSelect="2"><option>{two}</option><option><p>hi</p></option></select>"#
        )
    };
    let input = "<choiceInput><choice>x</choice></choiceInput>";
    shows(
        &format!(r#"{}<p name="q" extend="$o[2]"/>"#, select(input)),
        "hi",
    );
    let answer = r#"<answer><choice credit="1">x</choice><choice>y</choice></answer>"#;
    shows(
        &format!(
            r#"{}<p name="q"><group extend="$o[1]"/>|<group extend="$o[2]"/></p>"#,
            select(answer)
        ),
        "xy|hi",
    );
}

/// A section holding an extend of a pick has no DoenetML of the pick to be
/// made from again: refused, not a stop.
#[test]
fn an_extend_of_a_section_with_an_extended_pick() {
    let src = r#"<select name="o" numToSelect="2"><option><p>c</p></option><option><p>d</p></option></select>
        <section name="g"><group extend="$o[2]"/></section><section extend="$g"/>"#;
    assert!(has(&load(src).unwrap(), "cells-unsupported"));
}

/// An index with nothing in it, after a name a case declares, and a name in
/// an option whose element is in error, read nothing.
#[test]
fn an_empty_index_and_a_name_in_an_option_in_error() {
    let doc = shows(
        r#"<conditionalContent name="o" condition="true"><list name="l">1 2</list></conditionalContent><p name="q">$o.l[]</p>"#,
        "",
    );
    assert!(has(&doc, "doenet-w0163"));
    let src = r#"<select name="o"><option><math><answer/><math name="v">x</math></math></option></select><p>$o.v</p>"#;
    assert!(has(&load(src).unwrap(), "cells-unsupported"));
}

/// A list of over 8128 iterates, 64 joins of 127, is joined in more steps.
#[test]
fn the_most_iterates_are_listed() {
    shows(
        r#"<function name="f">x+1</function><functionIterates name="i" function="$f" initialValue="1" numIterates="10000"/>
           <p name="q">$i.iterates[1]|$i.iterates[10000]|$i.finalIterate</p>"#,
        "2|10001|10001",
    );
}

/// A power of an exponent that is no integer, far below 1, is the math
/// crate's `exp` of a number far below 0, which took gigabytes (#4213).
#[test]
fn a_small_power_of_a_decimal_exponent_has_a_value() {
    shows(
        r#"<number name="a">2^(.815^42755.55)</number><number name="b">1+.815^1000.5</number><number name="c">2^(-.5^2.5)</number>
           <p name="q">$a|$b|$c</p>"#,
        "1|1|0.885",
    );
}

/// A repeat's bare reference is planned apart from the document's own
/// references, one of which the element it names extends.
#[test]
fn a_repeat_of_the_points_of_an_extend_loads() {
    shows(
        r#"<line name="l" extend="$m"/><text><repeat for="1 2">$l.points</repeat></text><p name="q">$l.slope</p>"#,
        "0",
    );
}

/// Lists of lists that double have more items than an element has ports.
#[test]
fn lists_that_double_are_refused_where_they_are_too_long() {
    let mut source = String::from(r#"<list name="v0">1</list>"#);
    for k in 1..=18 {
        let from = k - 1;
        source += &format!(r#"<list name="v{k}">$v{from} $v{from}</list>"#);
    }
    source += r#"<p name="q">ok</p>"#;
    shows(&source, "ok");
}

/// What reads a cell that waits for its spreadsheet's grid waits too: it
/// asked for the cell's children for ever.
#[test]
fn a_reader_of_a_cell_that_waits_for_its_grid_waits_too() {
    let sheet = r#"<spreadsheet name="v"><row><cell>1</cell><cell>2</cell></row></spreadsheet>"#;
    shows(
        &format!(
            r#"<p name="q">$g.text</p><group>$f</group><cell name="f" extend="$e"/>
               <cell name="g" extend="$f"/><cell extend="$v.cellB1" name="e"/>{sheet}"#
        ),
        "2",
    );
    // So does a copy of a group that holds one.
    shows(
        &format!(
            r#"<group name="h"><cell name="k" extend="$v.cellB1"/><cell name="l" extend="$k"/></group>
               <group copy="$h" name="h2"/>{sheet}<p name="q">$h2.l.text</p>"#
        ),
        "2",
    );
    // The cell of a spreadsheet that holds it is an error, not a wait.
    shows(
        r#"<spreadsheet name="v">$e</spreadsheet><cell extend="$v.cellB1" name="e"/><p name="q">ok</p>"#,
        "ok",
    );
}
