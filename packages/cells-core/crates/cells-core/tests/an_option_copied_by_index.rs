//! `<option copy="$g[$k]"/>` in a `<select>`, of the options a collect
//! gathers, by an index a selection gives (COPIES-1.1, #5403).

use cells_core::testing::test_utils::load;

/// Two options and a collect of them, then `rest`, its `p` shown with the
/// diagnostics' codes.
fn shown(options: &str, rest: &str) -> (String, Vec<String>) {
    let doc = load(&format!(
        r#"<variantControl uniqueVariants="false"/><setup><group name="o">{options}</group><collect name="g" componentType="option" from="$o"/><selectFromSequence name="k" from="1" to="2"/></setup>{rest}"#
    ))
    .unwrap();
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
}

const TWO: &str = "<option>one</option><option>two</option>";

#[test]
fn it_is_the_option_the_selection_picks() {
    let (p, codes) = shown(
        TWO,
        r#"<p name="p">$k <select><option copy="$g[$k]"/></select></p>"#,
    );
    assert!(["1 one", "2 two"].contains(&p.as_str()), "{p}");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn a_number_written_picks_its_option() {
    let (p, codes) = shown(
        TWO,
        r#"<p name="p"><select><option copy="$g[2]"/></select> $g.numItems</p>"#,
    );
    assert_eq!(p, "two 2");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn it_is_refused_where_an_option_names_variants() {
    // A variant may then have no option: one error, at the select, and
    // none at the options outside it (CHOICES-2.5).
    let (_, codes) = shown(
        r#"<option selectForVariants="a">one</option><option>two</option>"#,
        r#"<p name="p"><select><option copy="$g[$k]"/><option>z</option></select></p>"#,
    );
    assert_eq!(codes, ["cells-unsupported"]);
}

#[test]
fn it_is_refused_where_a_reader_gives_the_index() {
    let (_, codes) = shown(
        TWO,
        r#"<mathInput name="i" prefill="1"/><p name="p"><select><option copy="$g[$i]"/></select></p>"#,
    );
    assert!(
        codes.contains(&"cells-unsupported".to_string()),
        "{codes:?}"
    );
}
