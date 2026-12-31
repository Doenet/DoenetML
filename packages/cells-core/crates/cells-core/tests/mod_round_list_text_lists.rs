//! #4889: a mod of a number just below a multiple is 0, never negative.
//! #4872: the `.list` of a `<round>` of a tuple is its entries in a list.
//! #4880: two text lists compared inside an `and` or an `or`.

use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn shown(src: &str) -> String {
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    text(&doc, "p")
}

#[test]
fn mod_just_below_a_multiple_is_zero() {
    assert_eq!(
        shown(
            r#"<p name="p"><mod><number>0.3</number><number>0.1</number></mod> <mod><number>-0.3</number><number>-0.1</number></mod></p>"#
        ),
        "0 0"
    );
    assert_eq!(
        shown(
            r#"<p name="p"><mod><number>7</number><number>3</number></mod> <mod><number>-7</number><number>3</number></mod></p>"#
        ),
        "1 2"
    );
}

#[test]
fn round_list_spliced_among_entries() {
    assert_eq!(
        shown(
            r#"<round name="r">(1.4, 2.2)</round><list type="number" name="l">$r.list 3</list><p name="p">$l.numItems; $l[1]; $l[2]; $l[3]</p>"#
        ),
        "3; 1; 2; 3"
    );
    assert_eq!(
        shown(
            r#"<round name="r">5.6</round><list type="number" name="l">$r.list 3</list><p name="p">$l.numItems; $l</p>"#
        ),
        "2; 6, 3"
    );
}

#[test]
fn text_lists_compared_in_a_connective() {
    assert_eq!(
        shown(
            r#"<text name="a">x</text><p name="p"><boolean>1 = 1 and <list type="text" unordered>$a y</list> = <list type="text">y x</list></boolean></p>"#
        ),
        "true"
    );
    assert_eq!(
        shown(
            r#"<text name="a">x</text><list type="text" name="l">$a y</list><p name="p"><boolean>1=1 and $l = <list type="text">x y</list></boolean> <boolean>1=2 or $l = <list type="text">y x</list></boolean> <boolean>1=1 and $l != <list type="text">x y</list></boolean></p>"#
        ),
        "true false false"
    );
}
