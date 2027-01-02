//! A property after a select, an option of which holds nothing: an info at
//! it in every variant (NAMES-1.3, DIAGNOSTICS-2.2, #2854).

use cells_core::testing::test_utils::load;

fn infos(doenetml: &str) -> usize {
    let doc = load(doenetml).unwrap();
    let list = doc.diagnostics();
    list.iter().filter(|d| d.code == "doenet-i0054").count()
}

#[test]
fn an_option_that_holds_nothing_is_told() {
    for empty in ["<option/>", "<option><group/></option>"] {
        assert_eq!(
            infos(&format!(
                r#"<select name="s">{empty}<option><point>(1,2)</point></option></select><p>$s.x</p>"#
            )),
            1,
            "{empty}"
        );
    }
}

#[test]
fn options_that_hold_one_each_are_not() {
    assert_eq!(
        infos(
            r#"<select name="s"><option><point>(3,4)</point></option><option><point>(1,2)</point></option></select><p>$s.x</p>"#
        ),
        0
    );
}
