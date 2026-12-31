//! An item of a list of components has the properties of the list's type
//! only (LISTS-2.8, TYPES-2.1, #4719): the type it writes, else the one its
//! items share. A rectangle's width is none in a list of polygons, by an
//! index or as a repeat's value; in a list of rectangles it is read.

mod common;

use cells_core::testing::test_utils::load;

/// The text of `p` and the codes of the errors, by what they mark.
fn read(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0106")
        .map(|d| d.message.clone())
        .collect();
    (common::text(&doc, "p"), errors)
}

#[test]
fn a_rectangles_width_is_none_in_a_list_of_polygons() {
    let lists = [
        r#"<list name="l"><rectangle width="4"/><polygon vertices="(0,0) (2,0) (2,2)"/></list>"#,
        r#"<list name="l" type="polygon"><rectangle width="4"/><rectangle width="2"/></list>"#,
    ];
    for list in lists {
        let src = format!(
            r#"<graph>{list}</graph><p name="p">$l[1].numVertices | $l[1].width | <repeat for="$l" valueName="v">$v.width</repeat></p>"#
        );
        let (shown, errors) = read(&src);
        assert_eq!(shown, "4 | ＿ | ＿, ＿", "{list}");
        assert_eq!(errors.len(), 2, "{list}: {errors:?}");
    }
}

#[test]
fn a_rectangles_width_is_read_in_a_list_of_rectangles() {
    for ty in ["", r#" type="rectangle""#] {
        let src = format!(
            r#"<graph><list name="l"{ty}><rectangle width="4"/><rectangle width="2"/></list></graph><p name="p">$l[1].width | <repeat for="$l" valueName="v">$v.width</repeat></p>"#
        );
        assert_eq!(read(&src), ("4 | 4, 2".to_string(), Vec::new()), "{ty}");
    }
}
