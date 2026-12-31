//! A point or a vector made from a value (`<point extend="$mi"/>`) is that
//! value's coordinates: missing, with an info at the load, while it is no
//! tuple (REFERENCES-2.2, VALUES-1.2, #4480); and one of it again has the
//! value too, linked for an extend and held for a copy (COPIES-1.5,
//! COPIES-2.1, #4418).

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

fn both(src: &str) -> [Document; 2] {
    [load(src).unwrap(), load_unpruned(src).unwrap()]
}

/// The codes of the infos and the warnings.
fn codes(doc: &Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn it_is_missing_while_the_value_is_no_tuple() {
    let src = r#"<mathInput name="mi" prefill="x"/><math name="m">$mi</math>
        <graph name="g"><point name="P" extend="$mi"/><vector name="v" extend="$mi"/><point name="M" extend="$m"/><point name="Q">$mi</point></graph>
        <p name="p">$P|$P.x|<math>$P.x+1</math>|$v|$v.x|$M|$M.x|$Q|$Q.x</p>"#;
    for mut doc in both(src) {
        // One at `P`, `v` and `M` each: `M` is made from a math that is
        // the input's value, so it starts as no tuple too (#4957); and
        // `Q`'s position is read from the input (DIAGNOSTICS-2.9).
        assert_eq!(
            codes(&doc),
            [
                "doenet-i0053",
                "doenet-i0053",
                "doenet-i0053",
                "cells-position-from-input"
            ]
        );
        assert_eq!(text(&doc, "p"), "＿|＿|＿ + 1|＿|＿|＿|＿|x|x");
        type_into(&mut doc, "mi", "(1,2,3)");
        assert_eq!(
            text(&doc, "p"),
            "(1, 2, 3)|1|1 + 1|(1, 2, 3)|1|(1, 2, 3)|1|(1, 2, 3)|1"
        );
        type_into(&mut doc, "mi", "x");
        assert_eq!(text(&doc, "p"), "＿|＿|＿ + 1|＿|＿|＿|＿|x|x");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_choice_gives_it_once_a_tuple_is_chosen() {
    let src = r#"<choiceInput name="ci"><choice><math>(1,2)</math></choice><choice><math>x</math></choice></choiceInput><choiceInput name="cj" preselectChoice="1"><choice><math>(3,4)</math></choice></choiceInput>
        <graph><point name="P" extend="$ci"/><vector name="v" extend="$ci"/><point name="Q" extend="$cj"/></graph><p name="p">$P|$P.x|$v|$Q</p>"#;
    for mut doc in both(src) {
        assert_eq!(codes(&doc), ["doenet-i0061", "doenet-i0061"]);
        assert_eq!(text(&doc, "p"), "＿|＿|＿|(3, 4)");
        set(&mut doc, "ci", "selectedIndex", 1.0);
        assert_eq!(text(&doc, "p"), "(1, 2)|1|(1, 2)|(3, 4)");
        set(&mut doc, "ci", "selectedIndex", 2.0);
        assert_eq!(text(&doc, "p"), "＿|＿|＿|(3, 4)");
    }
}

#[test]
fn an_entry_of_a_list_and_a_property_give_every_coordinate() {
    let src = r#"<mathInput name="mi" prefill="x"/><math name="m">$mi</math><list type="math" name="l">(1,2) x (3,4,5)</list>
        <p name="p"><point extend="$l[1]"/>|<point extend="$l[2]"/>|<point extend="$l[3]"/>|<vector extend="$l[2]"/>|<vector extend="$l[3]"/>|<vector>$l[3]</vector></p>
        <p name="q"><point extend="$m.value"/>|<vector extend="$m.value"/>|<vector displacement="$m.value"/></p>"#;
    for mut doc in both(src) {
        assert_eq!(
            text(&doc, "p"),
            "(1, 2)|＿|(3, 4, 5)|＿|(3, 4, 5)|(3, 4, 5)"
        );
        type_into(&mut doc, "mi", "(6,7,8)");
        assert_eq!(text(&doc, "q"), "(6, 7, 8)|(6, 7, 8)|(6, 7, 8)");
    }
}

#[test]
fn an_extend_of_one_follows_the_value_and_a_copy_holds_it() {
    let src = r#"<mathInput name="mi" prefill="(1,2,3)"/><graph>
        <point name="P" extend="$mi"/><point name="E" extend="$P" styleNumber="2"/>
        <point name="C" copy="$P"/><point name="D" copy="$P" draggable="false"/>
        <vector name="v" extend="$mi"/><vector name="w" extend="$v" styleNumber="2"/><vector name="c" copy="$v"/></graph>
        <p name="p">$E|$w|$C|$D|$c</p>"#;
    for mut doc in both(src) {
        assert_eq!(
            text(&doc, "p"),
            "(1, 2, 3)|(1, 2, 3)|(1, 2, 3)|(1, 2, 3)|(1, 2, 3)"
        );
        type_into(&mut doc, "mi", "(5,6)");
        assert_eq!(
            text(&doc, "p"),
            "(5, 6)|(5, 6)|(1, 2, 3)|(1, 2, 3)|(1, 2, 3)"
        );
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_copy_of_a_number_or_a_math_of_a_value_holds_it() {
    let src = r#"<mathInput name="k" prefill="1"/><setup><point name="P">($k,2)</point><number name="n" extend="$k"/><math name="m" extend="$P.x"/></setup>
        <p name="p"><number copy="$n"/>|<number copy="$n" displayDigits="3"/>|<math copy="$m"/>|$m</p>"#;
    for mut doc in both(src) {
        assert_eq!(text(&doc, "p"), "1|1|1|1");
        type_into(&mut doc, "k", "5");
        assert_eq!(text(&doc, "p"), "1|1|1|5");
    }
}

#[test]
fn content_of_a_copy_replaces_the_coordinates_however_written() {
    let src = r#"<setup><point name="a" x="4" y="7"/><point name="b" xs="4 7"/><point name="c" coords="(4,7)"/><vector name="v" displacement="(4,7)"/><vector name="w" xs="4 7"/><vector name="z" x="4" y="7"/></setup>
        <p name="p"><point copy="$a">(8,9)</point>|<point copy="$a" y="1">(8,9)</point>|<point copy="$b">(8,9)</point>|<point copy="$c">(8,9)</point>|<vector copy="$v">(8,9)</vector>|<vector copy="$w">(8,9)</vector>|<vector copy="$z" y="1">(8,9)</vector></p>"#;
    for doc in both(src) {
        assert_eq!(codes(&doc), Vec::<&str>::new());
        assert_eq!(
            text(&doc, "p"),
            "(8, 9)|(8, 1)|(8, 9)|(8, 9)|(8, 9)|(8, 9)|(8, 1)"
        );
    }
}

#[test]
fn a_copy_of_an_extend_of_an_entry_is_held_as_its_source_says() {
    let src = r#"<booleanInput name="b"/><graph name="g"><point name="A" fixed="$b">(1,2)</point></graph><collect name="c" componentType="point" from="$g"/>
        <graph><point name="E" extend="$c[1]"/><point name="U" copy="$E"/></graph><p name="p">$U.fixed|$U|$A</p>"#;
    for mut doc in both(src) {
        assert_eq!(text(&doc, "p"), "false|(1, 2)|(1, 2)");
        set(&mut doc, "U", "x", 7.0);
        assert_eq!(text(&doc, "p"), "false|(7, 2)|(1, 2)");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "true|(7, 2)|(1, 2)");
    }
}
