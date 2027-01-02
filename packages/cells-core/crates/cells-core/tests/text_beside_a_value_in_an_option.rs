//! An option or a case that holds text beside a value is read whole, as
//! DoenetML written in its place would be (CHOICES-1.8): the value alone was
//! read, which graded a right answer wrong.

use cells_core::testing::test_utils::load;
mod common;
use common::text;

/// A select of two options, and a conditional of two cases, all holding `held`.
fn both(held: &str) -> [String; 2] {
    [
        format!(
            r#"<setup><select name="d"><option>{held}</option><option>{held}</option></select></setup>"#
        ),
        format!(
            r#"<setup><conditionalContent name="d"><case condition="true">{held}</case><else>{held}</else></conditionalContent></setup>"#
        ),
    ]
}

fn shows(held: &str, reads: &str, want: &str) {
    for d in both(held) {
        let doc = load(&format!(r#"{d}<p name="p">{reads}</p>"#)).unwrap();
        assert_eq!(doc.diagnostics(), [], "{d} {reads}");
        assert_eq!(text(&doc, "p"), want, "{d} {reads}");
    }
}

#[test]
fn a_value_reads_all_of_it() {
    shows("3+<number>4</number>", "<math>$d</math>", "3 + 4");
    shows("3+<number>4</number>", "<number>$d</number>", "7");
    shows("3+<number>4</number>", "<math>1+$d</math>", "1 + 3 + 4");
    shows(
        "the <text>cat</text>",
        "<text>see $d run</text>",
        "see the cat run",
    );
    shows("<number>3</number> > 2", "<boolean>$d</boolean>", "true");
    // Several values are a list, which no math is.
    for d in both("1, <math>y</math>") {
        let doc = load(&format!(r#"{d}<p name="p"><math>$d</math></p>"#)).unwrap();
        assert_eq!(doc.diagnostics()[0].code, "doenet-w0203", "{d}");
    }
}

#[test]
fn an_attribute_reads_all_of_it() {
    for d in both("1+<number>2</number>") {
        let doc = load(&format!(
            r#"{d}<graph><point name="P" x="$d" y="1"/><circle name="C" radius="$d"/></graph><p name="p">$P.x $C.radius</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3 3", "{d}");
    }
}

#[test]
fn an_award_compares_with_all_of_it() {
    for d in both("2x+<math>y</math>") {
        for (typed, credit) in [("2x+y", "1"), ("y", "0")] {
            let mut doc = load(&format!(
                r#"{d}<answer name="a"><mathInput prefill="{typed}"/><award>$d</award></answer><p name="p">$a.creditAchieved</p>"#
            ))
            .unwrap();
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(text(&doc, "p"), credit, "{d} {typed}");
        }
    }
}

/// One named in a case of another is read whole too, which alone was not.
#[test]
fn one_in_a_case_of_another_is_read_whole() {
    for e in ["2$d<number>3</number>", "2$d*3"] {
        for d in both("x+<math>y</math>") {
            let doc = load(&format!(
                r#"{d}<setup><conditionalContent name="e" condition="true">{e}</conditionalContent></setup><p name="p"><math>$e</math></p>"#
            ))
            .unwrap();
            assert_eq!(doc.diagnostics(), [], "{d} {e}");
            assert_eq!(text(&doc, "p"), "2 (x + y) * 3", "{d} {e}");
        }
    }
}

/// What reads the whole as a value changes neither what the page shows of it
/// nor what a collect gathers from it.
#[test]
fn a_reader_of_it_changes_nothing_else() {
    for d in both("3+<number>4</number>") {
        let collects = r#"<collect componentType="number" from="$s"/>|<collect componentType="math" from="$s"/>"#;
        let d = d
            .replace("setup>", "section>")
            .replacen("<section>", r#"<section name="s">"#, 1);
        for (read, value) in [
            ("", ""),
            ("<math>$d</math>", "3 + 4"),
            ("<number>$d</number>", "7"),
        ] {
            let doc = load(&format!(r#"{d}<p name="p">{collects}|$d|{read}</p>"#)).unwrap();
            assert_eq!(text(&doc, "p"), format!("4|4|3+4|{value}"), "{d} {read}");
            assert_eq!(text(&doc, "s").trim(), "3+4", "{d} {read}");
        }
    }
    for d in both("<number>3</number> > 2") {
        let doc = load(&format!(r#"{d}<p name="p">$d|<boolean>$d</boolean></p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), "3 > 2|true", "{d}");
    }
}

/// The `<math>` in the repeat is gathered too: its value is a number
/// (VALUES-1.8).
#[test]
fn each_pick_is_gathered_and_follows_its_own() {
    let doc = load(
        r#"<section name="s"><select name="c" numToSelect="2" withReplacement><option>3+<number>4</number></option></select></section><repeat name="r" for="1 2" valueName="v"><p><select name="e"><option>3+<number>$v</number></option></select>: <math>$e</math></p></repeat><p name="p"><sum>$c</sum>|<collect componentType="number" from="$s"/>|<collect componentType="number" from="$r"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "14|4, 4|1, 3 + 1, 2, 3 + 2");
    assert_eq!(text(&doc, "r[2]"), "3+2: 3 + 2");
}

/// A text reads what is written, and is graded by it, also where a math
/// reads it as its value.
#[test]
fn a_text_and_a_math_each_read_it() {
    for d in both("3+<number>4</number>") {
        let doc = load(&format!(
            r#"{d}<p name="p"><text>$d</text>|<text>a $d b</text>|<math>$d</math>|$d</p><answer name="ans"><textInput name="i" prefill="$d"><label>i</label></textInput><award><text>$d</text></award></answer>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3+4|a 3+4 b|3 + 4|3+4", "{d}");
        assert!(doc.diagnostics().is_empty(), "{d}: {:?}", doc.diagnostics());
    }
}

/// While no case is shown, the text is empty.
#[test]
fn a_text_and_a_math_read_no_case() {
    for d in [
        r#"<conditionalContent name="d" condition="$b">x+<math>y</math></conditionalContent>"#,
        r#"<conditionalContent name="d"><case condition="$b">x+<math>y</math></case></conditionalContent>"#,
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"><label>b</label></booleanInput><p name="p">[<text>$d</text>|<math>$d</math>|$d]</p>{d}"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{d}: {:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), "[|＿|]", "{d}");
        common::set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "[x+y|x + y|x+y]", "{d}");
    }
}

/// Options of text alone show what is written, and a text reads it, where a
/// math reads the pick as a math.
#[test]
fn a_math_changes_no_option_of_text_alone() {
    let options = "<option>3+4</option><option>3+4</option>";
    for read in ["", "<math>$d</math>"] {
        let doc = load(&format!(
            r#"<p name="s"><select name="d">{options}</select></p><p name="p">$d|<text>$d</text>|<text>a $d b</text>|<collect componentType="math" from="$s"/>|{read}</p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let value = if read.is_empty() { "" } else { "3 + 4" };
        assert_eq!(text(&doc, "s"), "3+4", "{read}");
        assert_eq!(
            text(&doc, "p"),
            format!("3+4|3+4|a 3+4 b||{value}"),
            "{read}"
        );
    }
}

/// A case of text alone beside one of text and a value.
#[test]
fn a_case_of_text_alone_shows_what_is_written() {
    let doc = load(
        r#"<p name="p"><conditionalContent name="d"><case condition="false">x+<math>y</math></case><else>3+4</else></conditionalContent>|<math>$d</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3+4|3 + 4");
}

/// One named through a group, or after the iteration it is in, is read whole.
#[test]
fn one_named_through_what_holds_it_is_read_whole() {
    for d in both("3+<number>4</number>") {
        let doc = load(&format!(
            r#"{d}<setup><group name="g">$d</group></setup><p name="p"><math>$g</math>|<number>$g</number></p>"#
        ))
        .unwrap();
        assert_eq!(doc.diagnostics(), [], "{d}");
        assert_eq!(text(&doc, "p"), "3 + 4|7", "{d}");
    }
    let doc = load(
        r#"<setup><repeat name="r" for="1 2 3" valueName="v"><conditionalContent name="c" condition="$v>1">3+<number>$v</number></conditionalContent></repeat></setup><p name="p"><math>$r[2].c</math>|<number>$r[2].c</number>|<math>1+$r[3].c</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 + 2|5|1 + 3 + 3");
}

/// Of a select that says how many it picks, a pick is read so too.
#[test]
fn a_text_and_a_math_each_read_a_pick_of_a_number_to_select() {
    let mixed = "3+<number>4</number>";
    for (option, count, pick) in [
        ("3+4", 1, "$d"),
        (mixed, 1, "$d"),
        (mixed, 2, "$d[1]"),
        (mixed, 2, "$d[2]"),
    ] {
        let doc = load(&format!(
            r#"<select name="d" numToSelect="{count}" withReplacement><option>{option}</option></select><p name="p"><text>{pick}</text>|<math>{pick}</math></p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3+4|3 + 4", "{option} {count} {pick}");
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}

/// A group in an option or a case that writes only its name is read as one
/// with no name: its text and its value together (CHOICES-1.8, LISTS-2.4).
#[test]
fn a_named_group_of_text_beside_a_value_is_read_whole() {
    let group = r#"<group name="h">a <number>4</number></group>"#;
    for choice in [
        format!(r#"<select name="o"><option>{group}</option><option>{group}</option></select>"#),
        format!(
            r#"<conditionalContent name="o"><case condition="true">{group}</case><else>{group}</else></conditionalContent>"#
        ),
    ] {
        let doc = load(&format!(
            r#"<setup>{choice}</setup><p name="p">$o|<text>$o</text>|<math>$o</math>|<math>1+$o</math>|<sum>$o 1</sum></p>"#
        ))
        .unwrap();
        assert_eq!(
            text(&doc, "p"),
            "a 4|a 4|a * 4|1 + a * 4|a * 4 + 1",
            "{choice}"
        );
    }
}

/// A group of one letter's math, or of a text, in every option or case is
/// the math or the text (LISTS-2.4): it was NaN, and a sum of a text the
/// number the core holds it by.
#[test]
fn a_group_of_one_in_every_branch_keeps_its_letters() {
    for (held, math) in [("<math>a+1</math>", "a + 1"), ("<text>x</text>", "x")] {
        for group in [
            format!("<group>{held}</group>"),
            format!(r#"<group name="h">{held}</group>"#),
        ] {
            for choice in [
                format!(
                    r#"<select name="o"><option>{group}</option><option>{group}</option></select>"#
                ),
                format!(
                    r#"<conditionalContent name="o"><case condition="true">{group}</case><else>{group}</else></conditionalContent>"#
                ),
            ] {
                let doc = load(&format!(
                    r#"<setup>{choice}</setup><p name="p"><math>$o</math>|<sum>$o 1</sum></p>"#
                ))
                .unwrap();
                assert_eq!(text(&doc, "p"), format!("{math}|{math} + 1"), "{choice}");
            }
        }
    }
}
