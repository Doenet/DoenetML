//! A function's `maxima`, `minima` and `extrema` are lists, whatever their
//! count (LISTS-1.7): where one value is read they are a blank, with a
//! warning, and one component can't be made from them.

use cells_core::testing::test_utils::load;

fn shown(tag: &str) -> (String, Vec<String>) {
    let doc = load(&format!(
        r#"<function name="f">-x^2+1</function><p name="p">{tag}</p>"#
    ))
    .unwrap();
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
}

#[test]
fn several_points_are_not_one_value() {
    for tag in [
        "<point>$f.maxima</point>",
        "<vector>$f.maxima</vector>",
        "<math>$f.maxima</math>",
        "<number>$f.extrema</number>",
        r#"<mathInput bindValueTo="$f.maxima"/>"#,
        r#"<mathInput prefill="$f.maxima"/>"#,
    ] {
        let (text, codes) = shown(tag);
        assert_eq!(text, "＿", "{tag}");
        assert_eq!(codes, ["doenet-w0203"], "{tag}");
    }
    // An attribute that holds them is as not written (LISTS-1.3, #3311).
    let (text, codes) = shown(r#"<point coords="$f.maxima"/>"#);
    assert_eq!(
        (text.as_str(), codes),
        ("(0, 0)", vec!["doenet-w0203".to_string()])
    );
    let (_, codes) = shown(r#"<point extend="$f.maxima"/>"#);
    assert_eq!(codes, ["doenet-e0064"]);
}

#[test]
fn in_brackets_by_index_and_in_a_list_they_are_the_points() {
    for tag in [
        "<point>($f.maxima)</point>",
        "<point>$f.maxima[1]</point>",
        r#"<point extend="$f.maxima[1]"/>"#,
        "<math>($f.maxima)</math>",
        "<list>$f.maxima</list>",
        "$f.maxima",
        r#"<mathInput bindValueTo="$f.maxima[1]"/>"#,
    ] {
        assert_eq!(shown(tag), ("(0, 1)".to_string(), vec![]), "{tag}");
    }
}
