//! A list that a case holds, by its name, while the conditional, which has
//! no else, shows no case: one blank (CHOICES-1.5), its entries once the
//! case is shown, and the blank again after.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{set, text};

/// The `text` of `p`, which holds `reads`, before the case that holds
/// `list` is shown, while it is, and after.
fn shown(list: &str, reads: &str) -> [String; 3] {
    let mut doc = load(&format!(
        r#"<setup><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">{list}</case></conditionalContent></setup><p name="p">{reads}</p>"#
    ))
    .unwrap();
    let turn = |doc: &mut Document, on: f64| {
        set(doc, "b", "value", on);
        text(doc, "p")
    };
    let before = turn(&mut doc, 0.0);
    [before, turn(&mut doc, 1.0), turn(&mut doc, 0.0)]
}

const MADE: &str = r#"<list name="k" extend="$cc.z"/>|$k.numItems|$k[1]|$k[2]"#;

#[test]
fn a_list_made_from_it_is_one_blank() {
    for (list, made) in [
        (r#"<list name="z" type="number">1 2</list>"#, "1, 2|2|1|2"),
        (r#"<list name="z" type="text">u v</list>"#, "u, v|2|u|v"),
        (r#"<list name="z" type="math">x y</list>"#, "x, y|2|x|y"),
        (
            r#"<list name="z" type="boolean">true false</list>"#,
            "true, false|2|true|false",
        ),
        (
            r#"<list name="z" type="point">(1,2) (3,4)</list>"#,
            "(1, 2), (3, 4)|2|(1, 2)|(3, 4)",
        ),
        (
            r#"<repeat name="z" for="1 2" valueName="v"><number>$v</number></repeat>"#,
            "1, 2|2|1|2",
        ),
    ] {
        assert_eq!(
            shown(list, MADE),
            ["＿|1|＿|＿", made, "＿|1|＿|＿"],
            "{list}"
        );
    }
    // One entry in the case: one blank, counted as one.
    let one = r#"<list name="z" type="number">5</list>"#;
    let reads = r#"<list name="k" extend="$cc.z"/>|$k.numItems"#;
    assert_eq!(shown(one, reads), ["＿|1", "5|1", "＿|1"]);
}

#[test]
fn what_reads_it_by_name_has_one_blank() {
    let list = r#"<list name="z" type="number">5 6</list>"#;
    for (reads, blank, entries) in [
        ("$cc.z", "＿", "5, 6"),
        ("<text>$cc.z</text>", "＿", "5, 6"),
        ("<list>1 $cc.z 2</list>", "1, ＿, 2", "1, 5, 6, 2"),
        ("<sort>$cc.z 3</sort>", "3, ＿", "3, 5, 6"),
        ("<count>$cc.z</count>", "1", "2"),
        ("<sum>$cc.z</sum>", "＿", "11"),
        // A property of a name that names nothing now is a blank.
        ("$cc.z.numItems", "＿", "2"),
    ] {
        assert_eq!(shown(list, reads), [blank, entries, blank], "{reads}");
    }
}

#[test]
fn lists_of_different_lengths_in_the_cases_are_one_blank() {
    let doc = load(
        r#"<setup><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="z" type="number">5</list></case><case condition="$b"><list name="z" type="number">5 6 7</list></case></conditionalContent></setup><p name="p"><text>$cc.z</text>|<list>1 $cc.z 2</list>|<count>$cc.z</count></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿|1, ＿, 2|1");
}

/// A list of a live length whose one entry is a blank is no list of none.
#[test]
fn one_blank_entry_is_an_operand() {
    let doc = load(
        r#"<setup><mathInput name="m" prefill="1"/><math name="e"/><list name="k" type="math" maxNumber="$m">$e 3 4</list></setup><p name="p"><sum>$k</sum>|<mean>$k 2</mean>|<math>($k)</math>|<count>$k</count></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿|(＿ + 2)/2|＿|1");
}
