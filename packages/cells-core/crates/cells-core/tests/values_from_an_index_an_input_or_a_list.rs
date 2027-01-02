//! What an index, an input or a list gives a value made from it: a copy
//! holds what the index named (COPIES-1.5, #5858), a sum of a pair and a
//! blank is a blank (VALUES-2.3, #5868), and a text in a repeat shows a
//! value by its list's settings (LISTS-1.5, #5931).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{set, text, type_into, v};

fn codes(doc: &Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_copy_of_an_iteration_an_index_names_holds_what_it_was() {
    for (held, tag, one, two) in [
        ("<math>$v</math>", "math", "1", "2"),
        ("<number>$v</number>", "number", "1", "2"),
        ("<text>t$v</text>", "text", "t1", "t2"),
        ("<point>($v,1)</point>", "point", "(1, 1)", "(2, 1)"),
    ] {
        for (start, made) in [(5, "＿"), (1, one)] {
            let src = format!(
                r#"<mathInput name="i" prefill="{start}"/><setup><repeatForSequence name="r" length="2" valueName="v">{held}</repeatForSequence></setup><p name="p">[<{tag} copy="$r[$i]"/>][<{tag} extend="$r[$i]"/>]</p>"#
            );
            let mut doc = load(&src).unwrap();
            assert_eq!(text(&doc, "p"), format!("[{made}][{made}]"), "{src}");
            set(&mut doc, "i", "value", 2.0);
            assert_eq!(text(&doc, "p"), format!("[{made}][{two}]"), "{src}");
            let mut again = load(&src).unwrap();
            again.restore_state(&doc.save_state()).unwrap();
            assert_eq!(text(&again, "p"), format!("[{made}][{two}]"), "{src}");
        }
    }
}

#[test]
fn a_point_of_a_sum_is_a_blank_until_each_part_is_a_pair() {
    for (content, sum) in [
        ("(1,2)+$i", "(4, 6)"),
        ("$i+(1,2)", "(4, 6)"),
        ("$m-(1,2)", "(2, 2)"),
        ("$P+$i", "(8, 10)"),
        ("2$i", "(6, 8)"),
        ("-$i/2+$m", "(3/2, 2)"),
    ] {
        let src = format!(
            r#"<mathInput name="i"/><setup><math name="m">$i</math><point name="P">(5,6)</point></setup><p name="p">[<point>{content}</point>]</p>"#
        );
        let mut doc = load(&src).unwrap();
        assert_eq!(text(&doc, "p"), "[＿]", "{src}");
        assert_eq!(codes(&doc), ["cells-position-from-input"], "{src}");
        type_into(&mut doc, "i", "(3,4)");
        assert_eq!(text(&doc, "p"), format!("[{sum}]"), "{src}");
        type_into(&mut doc, "i", "x");
        assert_eq!(text(&doc, "p"), "[＿]", "{src}");
    }
}

#[test]
fn a_math_that_multiplies_a_pair_is_no_pair() {
    let mut doc =
        load(r#"<mathInput name="k" prefill="2"/><point name="P">$k(1,2)</point>"#).unwrap();
    for k in [2.0, 3.0] {
        set(&mut doc, "k", "value", k);
        assert_eq!(v(&doc, "P", "numDimensions"), 2.0);
        assert_eq!((v(&doc, "P", "x"), v(&doc, "P", "y")), (k, 2.0 * k));
    }
    // A number and a pair have no sum.
    let doc = load(r#"<number name="n">3</number><point>$n+(1,2)</point>"#).unwrap();
    assert_eq!(codes(&doc), ["cells-bad-math"]);
}

#[test]
fn a_text_in_a_repeat_shows_the_value_by_its_list() {
    for list in [
        r#"<list name="l" type="number" displayDecimals="2" padZeros>5 6</list>"#,
        r#"<list name="l" type="math" displayDecimals="2" padZeros>5 6</list>"#,
        r#"<sequence name="l" displayDecimals="2" padZeros from="5" length="2"/>"#,
        r#"<list name="o" displayDecimals="2" padZeros>5 6</list><list name="l" extend="$o"/>"#,
    ] {
        let src = format!(
            r#"<setup>{list}</setup><p name="p"><repeat for="$l" valueName="v"><text>$v</text></repeat>|<repeat for="$l" valueName="v"><text>a $v.value</text></repeat></p>"#
        );
        let doc = load(&src).unwrap();
        assert_eq!(text(&doc, "p"), "5.00, 6.00|a 5.00, a 6.00", "{src}");
    }
}
