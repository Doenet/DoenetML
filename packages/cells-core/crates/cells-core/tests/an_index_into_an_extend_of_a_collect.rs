//! An index into an extend or a copy of a collect of containers shows the
//! one gathered there, as one into the collect does (REFERENCES-1.3,
//! #5547).

mod common;
use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
use common::text;

const COLLECTS: &str = r#"<section name="w"><div>dd</div><div>ee</div></section>
    <collect name="c" from="$w" componentType="div"/><collect name="d" extend="$c"/><collect name="f" copy="$d"/>"#;

#[test]
fn it_shows_the_one_gathered_there() {
    for read in ["$c[2]", "$d[2]", "$f[2]"] {
        let doc = load(&format!(r#"{COLLECTS}<p name="p">[{read}]</p>"#)).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .collect();
        assert!(errors.is_empty(), "{read}: {errors:?}");
        assert_eq!(text(&doc, "p"), "[ee]", "{read}");
    }
}

#[test]
fn collects_that_extend_each_other_load() {
    load(r#"<collect name="a" extend="$b"/><collect name="b" extend="$a"/><p>$a[1]</p>"#).unwrap();
}
