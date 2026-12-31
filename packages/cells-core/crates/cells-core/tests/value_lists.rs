//! Value lists as static sequences (ADR 0041, step 2), where the core's
//! machinery is the point: a write through a math entry to its piece, a
//! point list's rows, how `asList` joins the entries, a repeat over a
//! list, and what a math with commas in a list suggests. What a list
//! holds is in the typed lists' specs (`src/components/values/`).

mod common;
use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::text;
use common::*;

/// A piece is given state: a write through its entry lands on it, and a
/// list reading it follows.
#[test]
fn a_write_through_a_math_entry_lands_on_its_piece() {
    let options = cells_core::LoadOptions {
        classify: false,
        prune: false,
        ..Default::default()
    };
    let src = r#"<list name="l">x y</list>
           <list name="c">$l z</list>
           <p name="p">$c</p>"#;
    let json = cells_core::testing::test_utils::dast_json(src);
    let (mut doc, _) = Document::load(json.as_bytes(), options).unwrap();
    assert_eq!(text(&doc, "p"), "x, y, z");
    let h = doc.parse_math("w^2").unwrap();
    set_unchecked(&mut doc, "c", "math2", h);
    assert_eq!(text(&doc, "p"), "x, w², z");
    assert_eq!(reference::check(&doc), None);
}

/// A math is one value (LISTS-1.7): a `<math>` written in a list with a comma
/// outside brackets is `doenet-e0098`, at the math (#4280), whose message
/// suggests a list. That one in brackets is one entry is in
/// `math_list.spec.rs`.
#[test]
fn a_math_with_commas_in_a_list_suggests_the_list() {
    let (code, message) = load_error(r#"<list type="number"><math>1,2,3</math></list>"#);
    assert_eq!(code, "doenet-e0098");
    assert!(message.contains("<list>1,2,3</list>"), "{message}");
}

/// A point list's own points show as pairs, and each is a row of the
/// list: `$pl[2]` is a point (ADR 0041, step 3).
#[test]
fn a_point_list_shows_its_points_and_its_entries_are_rows() {
    let doc = load(
        r#"<graph><list type="point" name="pl">(1,2) (3,4)</list></graph>
           <p name="p">$pl</p>
           <list type="number" name="nl"><number name="a">5</number> 6</list>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4)");
    let row = doc.resolve_path("pl[2]").unwrap();
    assert_eq!(doc.component_type(row).tag(), "point");
    assert_eq!(doc.parent(row), doc.resolve_path("pl"));
    // An authored entry of the entry's type is its own row; another is made.
    assert_eq!(doc.resolve_path("nl[1]"), doc.resolve_path("a"));
    let made = doc.resolve_path("nl[2]").unwrap();
    assert_eq!(doc.component_type(made).tag(), "number");
    assert_eq!(doc.value("nl[2]", "value"), Some(6.0));
    assert_eq!(reference::check(&doc), None);
}

/// `asList="false"` shows a list's entries with nothing between them.
#[test]
fn as_list_false_joins_the_entries() {
    let doc = load(
        r#"<p name="p"><list type="number" displayWithCommas="false">1 2 3</list></p>
           <p name="q"><cumulativeSum displayWithCommas="false">1 2 3</cumulativeSum></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "123");
    assert_eq!(text(&doc, "q"), "136");
}

/// The item of a repeat over a math list reads an entry inside the value
/// it holds (ADR 0041, decisions 2 and 3; `repeatValueLists.test.ts`), as
/// `$l[k][j]` does (`math_list.spec.rs`); a scalar item has none
/// (NAMES-1.3, #3816).
#[test]
fn a_repeat_over_a_math_list_reads_an_entry_inside_its_item() {
    let doc = load(
        r#"<list name="l">(1,2) 5 (3,4,7) x</list>
           <p name="p"><repeat name="r" for="$l" valueName="v"><math>$v[1]</math></repeat></p>
           <p name="p2"><repeat name="r2" for="$l" valueName="v" indexName="i"><math>$v[1] + $i</math></repeat></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, ＿, 3, ＿");
    assert_eq!(text(&doc, "p2"), "1 + 1, ＿ + 2, 3 + 3, ＿ + 4");
    assert_eq!(reference::check(&doc), None);
}

/// A typed list whose item is a repeat holds as many entries as the repeat
/// makes (#4176, CORE-REQUESTS row 3): shown and summed as its values.
#[test]
fn a_typed_list_holding_a_repeat_holds_its_values() {
    let doc = cells_core::testing::test_utils::load(
        r#"<list name="l" type="number"><repeatForSequence length="3" valueName="v"><number>$v</number></repeatForSequence></list>
        <p name="p">$l</p><p><sum name="s">$l</sum></p>
        <numberList name="nl"><repeatForSequence length="3" valueName="v"><number>$v</number></repeatForSequence></numberList>
        <p name="pn">$nl</p>"#,
    )
    .unwrap();
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("p"), "1, 2, 3");
    assert_eq!(text("s"), "6");
    assert_eq!(text("pn"), "1, 2, 3");
}

/// Several values written in a math outside brackets are a type mismatch, a
/// blank with a warning at them (LISTS-1.7): a repeat, whatever its count, a
/// `<list>` of one, a select of several. A reference to such a list likewise.
#[test]
fn a_repeat_or_a_list_of_one_in_a_math_is_the_blank() {
    let two = r#"<select numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select>"#;
    for (written, shown) in [
        (r#"<repeat for="2 3" valueName="v">$v</repeat>"#, "\u{ff3f}"),
        (r#"<repeat for="2" valueName="v">$v</repeat>"#, "\u{ff3f}"),
        (
            r#"3<repeat for="2 3" valueName="v">$v</repeat>"#,
            "3 \u{ff3f}",
        ),
        (
            r#"<list><repeat for="2 3" valueName="v">$v</repeat></list>"#,
            "\u{ff3f}",
        ),
        ("$l + 1", "\u{ff3f} + 1"),
        (two, "\u{ff3f}"),
    ] {
        let doc = load(&format!(
            r#"<list name="l"><repeat for="1 2" valueName="v">$v</repeat></list><math name="m">{written}</math>"#
        ))
        .unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-w0203"], "{written}");
        assert_eq!(
            doc.rendered_text(doc.resolve_path("m").unwrap()),
            shown,
            "{written}"
        );
    }
}

/// A repeat beside other items of a typed list is as many entries as it
/// makes (#3847).
#[test]
fn a_repeat_beside_items_of_a_typed_list() {
    let doc = cells_core::testing::test_utils::load_unpruned(
        r#"<list name="l" type="number"><repeat for="1 2" valueName="v"><number>$v</number></repeat> 5</list>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("l").unwrap()), "1, 2, 5");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// A repeat's values alone in parentheses in a math are the tuple of
/// them; one value is itself (LISTS-2.9).
#[test]
fn a_repeat_alone_in_parentheses_is_a_tuple() {
    let two =
        load(r#"<math name="m">(<repeat for="2 3" valueName="v">$v</repeat>)</math>"#).unwrap();
    assert_eq!(two.rendered_text(two.resolve_path("m").unwrap()), "(2, 3)");
    let one = load(r#"<math name="m">(<repeat for="2" valueName="v">$v</repeat>)</math>"#).unwrap();
    assert_eq!(one.rendered_text(one.resolve_path("m").unwrap()), "2");
}

/// A function of several variables given one list takes its entries as
/// its arguments (LISTS-1.7).
#[test]
fn a_function_given_a_list_takes_its_entries() {
    let doc = load(
        r#"<setup><function name="f" variables="x y">x+y</function></setup><list name="l">1 2</list><math name="m" simplify>$$f($l)</math>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("m").unwrap()), "3");
}

/// A select that picks one, written in a math, is its pick read there
/// (PLACEMENT-1.1).
#[test]
fn a_pick_in_a_math_is_part_of_its_expression() {
    let doc = load(
        r#"<math name="m">1 + <select><option><math>2</math></option><option><math>2</math></option></select></math>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("m").unwrap()), "1 + 2");
}

/// A group of several given to a function of several variables is a
/// type mismatch: the blank, with a warning at it (LISTS-1.7).
#[test]
fn a_group_of_several_given_to_a_function_is_a_mismatch() {
    let doc = load(
        r#"<group name="g"><math>1</math><math>2</math></group><setup><function name="f" variables="x y">x+y</function></setup><math name="m">$$f($g)</math>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0203"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("m").unwrap()), "＿");
}

/// A repeat whose iterations each hold several, read in math, is the list
/// of each iteration's product: a tuple in brackets, a type mismatch
/// outside them (ADR 0136).
#[test]
fn a_repeat_of_several_per_iteration_in_math_is_their_products() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number> <math>x</math></repeat></setup><p name="p"><math simplify>($r)</math>|<math>$r</math></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(x, 4 x, 9 x)|＿"
    );
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0203"]);
}

/// A group of text alone is read in math as that text, as a group of
/// several is read as its content (PLACEMENT-1.1, #3668).
#[test]
fn a_group_of_text_in_math_is_its_text() {
    let doc = load(
        r#"<setup><group name="g">1, 2</group><group name="h">x+1</group></setup><p name="p"><math>($g)</math> <math>2$h</math></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(1, 2) 2 x + 1"
    );
}

/// A conditional with no else, its cases each holding one element, read
/// in math is the shown case's value (ADR 0076, amended 2026-12-23).
#[test]
fn a_conditional_with_no_else_in_math_is_the_shown_case() {
    let doc = load(
        r#"<setup><boolean name="b">true</boolean><conditionalContent name="c"><case condition="$b"><list>1 2</list></case></conditionalContent><conditionalContent name="d"><case condition="$b"><math>x</math></case></conditionalContent></setup><p name="p"><math>($c)</math> <math>$d+1</math></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(1, 2) x + 1"
    );
}

/// A relation written as an entry of a math list is that equation, as a
/// `<math>` holding it is, not the blank (ANSWERS-1.8): an award of a
/// list of equations grades a list of them entered, in any order when
/// unordered.
#[test]
fn an_equation_written_in_a_math_list_is_that_equation() {
    let doc = load(r#"<p name="p"><list type="math">x=1 y=2</list></p>"#).unwrap();
    assert_eq!(common::text(&doc, "p"), "x = 1, y = 2");
    let mut doc = load(
        r#"<answer name="a"><award><list type="math" unordered>x=1 y=2</list></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    let input = doc.answer_inputs(a)[0];
    for (typed, credit) in [("x=1,y=2", 1.0), ("y=2,x=1", 1.0), ("x=1", 0.0)] {
        let h = doc.parse_math_for(input, typed).unwrap();
        doc.act(input, "updateImmediateValue", &[h]);
        doc.act(input, "updateValue", &[]);
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{typed}");
    }
}

/// An entry of a named sequence its type declares a list of booleans is
/// a boolean where it is named alone, `true` or `false`, as it is inside
/// a `<boolean>` or a `<text>`.
#[test]
fn an_entry_of_a_boolean_sequence_shows_as_a_boolean() {
    let doc = load(
        r#"<function name="f">3x(1-x)</function><graph><cobwebPolyline name="cw" function="$f" numPoints="3" initialPoint="(0.5,0)"/></graph>
        <p name="p">$cw.correctVertices[1]|<text>$cw.correctVertices[1]</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false|false");
}

/// An iteration that is one bare reference is an entry of a typed list, of
/// the kind the reference reads (CORE-REQUESTS row 3); one that is no single
/// value is refused, not a missing number.
#[test]
fn a_typed_list_of_a_repeats_bare_values() {
    for (list, shown) in [
        (
            r#"<list name="l" type="number"><repeat for="1 2 3" valueName="v">$v</repeat></list>"#,
            "1, 2, 3",
        ),
        (
            r#"<list name="l" type="number">5 <repeat for="1 2" indexName="i">$i</repeat> 6</list>"#,
            "5, 1, 2, 6",
        ),
        (
            r#"<list name="l" type="text"><repeat for="a b" type="text" valueName="v">$v</repeat></list>"#,
            "a, b",
        ),
        (
            r#"<repeat name="r" for="1 2" valueName="v">$v</repeat><list name="l" type="number">$r</list>"#,
            "1, 2",
        ),
        (
            r#"<sort name="l"><repeat for="3 1 2" valueName="v">$v</repeat></sort>"#,
            "1, 2, 3",
        ),
    ] {
        let doc = cells_core::testing::test_utils::load_unpruned(list).unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(
            doc.rendered_text(doc.resolve_path("l").unwrap()),
            shown,
            "{list}"
        );
    }
    let doc = load(r#"<list type="number"><repeat for="1 2" valueName="v">$v+1</repeat></list>"#)
        .unwrap();
    assert_eq!(doc.diagnostics()[0].code, "cells-unsupported");
}

/// A text among maths is the expression it writes, not the number its
/// string is held by (REFERENCES-2.2): an entry of a tuple, and a list
/// input's.
#[test]
fn a_text_lists_entries_read_as_maths() {
    let texts = r#"<list name="m" type="text">x y</list><list name="w"><text>x</text><text>y</text></list>"#;
    for (reader, shown) in [
        (r#"<math name="r">($m[1], $m[2])</math>"#, "(x, y)"),
        (r#"<mathInput name="r" list>$m</mathInput>"#, "x, y"),
        (r#"<mathInput name="r" list>$w</mathInput>"#, "x, y"),
        (
            r#"<mathInput name="r" list>$m[1] $m[2]</mathInput>"#,
            "x, y",
        ),
        (
            r#"<list name="e" extend="$m"/><mathInput name="r" list>$e</mathInput>"#,
            "x, y",
        ),
    ] {
        let doc = load(&format!("{texts}{reader}")).unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("r").unwrap()),
            shown,
            "{reader}"
        );
    }
}

/// A repeat whose iterations each hold a list, written or named, is no
/// item of a list: an error at the repeat (LISTS-2.11). Elsewhere each
/// iteration shows its list.
#[test]
fn a_repeat_of_lists_written_in_a_list_is_an_error() {
    let q = r#"<list name="q">7 8</list>"#;
    for (body, ty) in [
        ("<list>$i 5</list>", ""),
        ("<list>$i 5</list>", r#" type="number""#),
        ("$q", ""),
    ] {
        let doc = load(&format!(
            r#"{q}<list{ty}><repeat for="1 2" indexName="i">{body}</repeat></list>"#
        ))
        .unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["cells-list-of-lists"], "{body}{ty}");
    }
    let doc = load(r#"<p name="p"><repeat for="1 2" indexName="i"><list>$i 5</list></repeat></p>"#)
        .unwrap();
    assert!(doc.diagnostics().is_empty());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1, 5, 2, 5"
    );
}

/// A sort made from a repeat is an error at it, not the repeat's items in
/// order: write the repeat in the sort (COPIES-2.4).
#[test]
fn a_sort_is_not_made_from_a_repeat() {
    let r = r#"<repeat name="r" for="2 1" valueName="v"><math>$v</math></repeat>"#;
    for made in [
        r#"<sort extend="$r"/>"#,
        r#"<sort copy="$r"/>"#,
        r#"<shuffle extend="$r"/>"#,
    ] {
        let doc = load(&format!("{r}{made}")).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-e0065"], "{made}");
    }
    let doc = load(&format!(r#"{r}<sort name="s">$r</sort>"#)).unwrap();
    assert!(doc.diagnostics().is_empty());
    assert_eq!(doc.rendered_text(doc.resolve_path("s").unwrap()), "1, 2");
}
