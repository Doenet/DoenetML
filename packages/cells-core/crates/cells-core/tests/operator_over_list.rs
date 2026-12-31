//! An operator on one value, given a reference to a list, applies to each
//! entry and gives the list of the results, which an index reads
//! (LISTS-1.9, #1954).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn shown(src: &str) -> (String, Vec<&'static str>) {
    let doc = load(src).unwrap();
    let codes = doc.diagnostics().iter().map(|d| d.code).collect();
    (text(&doc, "p"), codes)
}

#[test]
fn each_entry_of_a_list() {
    let rows = [
        (
            r#"<list name="l">1.5 2.5 -3.2</list><p name="p"><floor>$l</floor></p>"#,
            "1, 2, -4",
        ),
        (
            r#"<list name="l" type="number">1.5 2.5 -3.2</list><p name="p"><floor>$l</floor></p>"#,
            "1, 2, -4",
        ),
        (
            r#"<list name="l">1.5 2.5 -3.2</list><p name="p"><abs>$l</abs></p>"#,
            "1.5, 2.5, 3.2",
        ),
        (
            r#"<list name="l">1.5 x</list><p name="p"><ceil>$l</ceil></p>"#,
            "2, ceil(x)",
        ),
        (
            r#"<list name="l">0.000000000000001 2</list><p name="p"><setSmallToZero>$l</setSmallToZero></p>"#,
            "0, 2",
        ),
    ];
    for (src, want) in rows {
        let (got, codes) = shown(src);
        assert_eq!(got, want, "{src}");
        assert!(codes.is_empty(), "{src}: {codes:?}");
    }
}

#[test]
fn an_index_reads_an_entry() {
    let (got, codes) =
        shown(r#"<list name="l">1.5 2.5</list><floor name="f">$l</floor><p name="p">$f[2]</p>"#);
    assert_eq!(got, "2");
    assert!(codes.is_empty(), "{codes:?}");
}

/// A `<list>` written inside an operator over math of one value is the
/// list it applies to each entry of, as a reference to one is (LISTS-1.9,
/// #4934).
#[test]
fn a_list_written_inside_an_operator_is_its_operand() {
    let doc = load(
        r#"<p name="q"><setSmallToZero><list>0.000000000000001 3</list></setSmallToZero>|<abs><list>-1 3</list></abs>|<floor><list>1.5 x</list></floor></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), "0, 3|1, 3|1, floor(x)");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
}
