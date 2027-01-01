//! A container every option of a select names, read by a bare reference
//! (`$s.g`, `$q`, `$s[1].g`), is a copy of the one the pick holds, shown
//! where the reference is (CHOICES-1.5, #5627). A name in a hidden select
//! is a part of it, shown (INHERITANCE-2.4).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

fn shows(src: &str, name: &str) -> String {
    let doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{src}: {:?}", doc.diagnostics());
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_container_every_option_names_shows_the_picked_one() {
    for (src, want) in [
        (
            r#"<select name="t" hide><option><span name="o">hello</span></option><option><span name="o">hello</span></option></select><p name="p">$t.o</p>"#,
            "hello",
        ),
        (
            r#"<select name="t" hide><option><span name="o">hello</span></option><option><span name="o">hello</span></option></select><p name="p"><span extend="$t.o"/></p>"#,
            "hello",
        ),
        (
            r#"<select><option><p name="q">hello</p></option><option><p name="q">hello</p></option></select><div name="p">$q</div>"#,
            "hello",
        ),
        (
            r#"<select><option><div name="q">hello</div></option><option><div name="q">hello</div></option></select><div name="p">$q</div>"#,
            "hello",
        ),
        (
            r#"<select name="s"><option><table name="t"><tabular><row><cell>a</cell></row></tabular></table></option><option><table name="t"><tabular><row><cell>a</cell></row></tabular></table></option></select><div name="p">$s.t</div>"#,
            "a",
        ),
    ] {
        assert_eq!(shows(src, "p"), want, "{src}");
    }
}

#[test]
fn each_pick_by_index_reads_its_own_option() {
    let src = r#"<select name="s" numToSelect="2"><option><p name="q">one</p></option><option><p name="q">two</p></option></select><div name="a">$s[1].q</div><div name="b">$s[2].q</div>"#;
    let mut got = [shows(src, "a"), shows(src, "b")];
    got.sort();
    assert_eq!(got, ["one", "two"]);
}
