//! A text holds what the reader sees (text.values): a number or a math in a
//! list is read into it with the digits it shows on the page (LISTS-1.5).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;

/// `$f`, `$f[1]` and `a $f` in a text show as `$f` and `$f[1]` do outside
/// one, and so: `whole` and `first`.
fn reads(source: &str, whole: &str, first: &str) {
    let d = load(&format!(
        r#"<setup>{source}</setup><p name="shown">$f</p><p name="shown1">$f[1]</p>
           <text name="all">$f</text><text name="one">$f[1]</text><text name="mixed">a $f</text>"#
    ))
    .unwrap();
    let text = |name: &str| d.rendered_text(d.resolve_path(name).unwrap());
    assert_eq!(text("shown"), whole, "shown: {source}");
    assert_eq!(text("all"), whole, "read whole: {source}");
    assert_eq!(text("mixed"), format!("a {whole}"), "among text: {source}");
    assert_eq!(text("shown1"), first, "an item shown: {source}");
    assert_eq!(text("one"), first, "an item read: {source}");
}

#[test]
fn a_list_reads_with_the_usual_digits() {
    for source in [
        r#"<list name="f">1.23456 2.34567</list>"#,
        r#"<sort name="f">2.34567 1.23456</sort>"#,
        r#"<repeat name="f" for="1.23456 2.34567" valueName="v"><number>$v</number></repeat>"#,
        r#"<sequence name="f" from="1.23456" to="3" step="1.11111"/>"#,
        r#"<cumulativeSum name="f">1.23456 1.11111</cumulativeSum>"#,
    ] {
        reads(source, "1.23, 2.35", "1.23");
    }
    reads(
        r#"<list type="math" name="f">1.23456x 2.34567</list>"#,
        "1.23 x, 2.35",
        "1.23 x",
    );
}

#[test]
fn a_list_reads_with_the_digits_written_on_it() {
    for source in [
        r#"<list name="f" displayDigits="4">1.23456 2.34567</list>"#,
        r#"<list name="g" displayDigits="4">1.23456 2.34567</list><list name="f" extend="$g"/>"#,
        r#"<mathInput name="k" prefill="4"/><list name="f" displayDigits="$k">1.23456 2.34567</list>"#,
        r#"<sequence name="f" from="1.23456" to="3" step="1.11111" displayDigits="4"/>"#,
        r#"<repeat name="f" for="1.23456 2.34567" valueName="v"><number displayDigits="4">$v</number></repeat>"#,
    ] {
        reads(source, "1.235, 2.346", "1.235");
    }
}

#[test]
fn an_item_then_the_list_then_the_source_say_the_digits() {
    reads(
        r#"<list type="number" name="f" displayDigits="2"><number displayDigits="4">1.23456</number> <number>2.34567</number></list>"#,
        "1.235, 2.3",
        "1.235",
    );
    reads(
        r#"<number name="z" displayDigits="5">1.23456</number><list name="f">$z 2.34567</list>"#,
        "1.2346, 2.35",
        "1.2346",
    );
    reads(
        r#"<number name="z" displayDigits="5">1.23456</number><list name="f" displayDigits="2">$z 2.34567</list>"#,
        "1.2, 2.3",
        "1.2",
    );
    reads(
        r#"<list name="g" displayDigits="4">1.23456 2.34567</list><list name="f">7.77777 $g</list>"#,
        "7.78, 1.235, 2.346",
        "7.78",
    );
    reads(
        r#"<list name="f"><round numDecimals="4">3.14159265</round> 1.23456</list>"#,
        "3.1416, 1.23",
        "3.1416",
    );
}

#[test]
fn a_list_of_a_live_count_reads_with_its_digits() {
    let k = r#"<mathInput name="k" prefill="2"/>"#;
    let s = r#"<sequence name="s" from="1.23456" length="$k"/>"#;
    reads(
        &format!(r#"{k}<sequence name="f" from="1.23456" length="$k"/>"#),
        "1.23, 2.23",
        "1.23",
    );
    reads(
        &format!(r#"{k}<sequence name="f" displayDigits="4" from="1.23456" length="$k"/>"#),
        "1.235, 2.235",
        "1.235",
    );
    reads(
        &format!(r#"{k}{s}<sort name="f">$s</sort>"#),
        "1.23, 2.23",
        "1.23",
    );
}

#[test]
fn a_point_reads_with_the_digits_written_on_it() {
    reads(
        r#"<point name="f" displayDigits="4">(1.23456, 2.34567)</point>"#,
        "(1.235, 2.346)",
        "1.235",
    );
}

#[test]
fn an_ordered_list_reads_each_item_in_its_order() {
    reads(
        r#"<sort name="f"><number>3.45678</number><number>1.23456</number></sort>"#,
        "1.23, 3.46",
        "1.23",
    );
    reads(
        r#"<sort name="f" displayDigits="4">3.45678 1.23456</sort>"#,
        "1.235, 3.457",
        "1.235",
    );
}

#[test]
fn a_list_that_extends_one_reads_its_items_after_the_others() {
    reads(
        r#"<list type="number" name="g"><number displayDigits="4">1.23456</number></list>
           <list name="f" extend="$g"><number displayDigits="5">2.34567</number></list>"#,
        "1.235, 2.3457",
        "1.235",
    );
}

#[test]
fn a_blank_item_reads_as_the_blank_until_it_is_typed() {
    let mi = r#"<mathInput name="mi"/>"#;
    reads(
        &format!(r#"{mi}<list name="f">$mi 2</list>"#),
        "＿, 2",
        "＿",
    );
    reads(
        &format!(r#"{mi}<list name="f" type="number">$mi 2</list>"#),
        "＿, 2",
        "＿",
    );
    reads(
        &format!(r#"{mi}<list name="f" type="text">$mi x</list>"#),
        "＿, x",
        "＿",
    );
    // What is typed, as written.
    reads(
        r#"<mathInput name="mi" prefill="0/0"/><list name="f">$mi 2</list>"#,
        "0/0, 2",
        "0/0",
    );
}

/// A component's value reads into a text as the component shows, by its
/// type's own digits: a math input's ten, however it is read.
#[test]
fn a_components_value_reads_as_the_component_shows() {
    for (of, shown) in [
        (
            r#"<mathInput name="f" prefill="3.14159265"/>"#,
            "3.14159265",
        ),
        (
            r#"<mathInput name="f" prefill="3.14159265" displayDigits="5"/>"#,
            "3.1416",
        ),
        (r#"<number name="f">3.14159265</number>"#, "3.14"),
        (
            r#"<math name="f" displayDigits="4">3.14159265</math>"#,
            "3.142",
        ),
    ] {
        let doc = load(&format!(
            r#"{of}<p name="p"><text>$f.value</text>|<text>a $f.value</text>|<text>$f</text></p><p name="q"><split>$f</split></p>"#
        ))
        .unwrap();
        assert_eq!(
            text(&doc, "p"),
            format!("{shown}|a {shown}|{shown}"),
            "{of}"
        );
        let pieces: Vec<_> = shown.chars().map(String::from).collect();
        assert_eq!(text(&doc, "q"), pieces.join(", "), "{of}");
        // Where nothing else reads it as text, too.
        for read in ["$f", "$f.value"] {
            for load in [load, load_unpruned] {
                let doc = load(&format!(r#"{of}<p name="q"><split>{read}</split></p>"#)).unwrap();
                assert_eq!(text(&doc, "q"), pieces.join(", "), "{of} by {read}");
            }
        }
    }
}

/// A coordinate that is a symbol reads as the symbol, in a list too; a
/// number of one is no number.
#[test]
fn a_symbolic_coordinate_reads_as_its_math() {
    let doc = load(
        r#"<point name="P">(a/2,1.23456)</point><list name="l">$P.x $P.y</list>
        <p name="p"><text>$P.x</text>|<text>$l</text>|<text>$l[1]</text>|<text>$P.xs</text>|<text><number>$P.x</number></text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a/2|a/2, 1.23|a/2|a/2, 1.23|NaN");
}
