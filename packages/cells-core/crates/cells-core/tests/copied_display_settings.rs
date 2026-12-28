//! The display settings a copy reads (`$c.displayDigits`) are those it
//! shows by: its source's where it writes none (COPIES-1.9, #5030).

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_reads_the_digits_its_source_writes() {
    let doc = load(
        r#"<math name="m" displayDigits="2">1.2345</math><math name="r" extend="$m"/><math name="c" copy="$r"/><math name="r2" extend="$m" displayDigits="4"/><math name="c2" copy="$r2"/><math name="d" copy="$m"/><p name="p">$c.displayDigits|$c2.displayDigits|$d.displayDigits|$d</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "2|4|2|1.2"
    );
}
