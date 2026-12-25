//! A number attribute given by a reference to a text is the number the text
//! writes, as a `<number>` of it is, and no number where it writes none
//! (ATTRIBUTES-1.1, REFERENCES-2.2, VALUES-2.8): never the id the core holds
//! the text by, which `radius="$t"` once took as its radius.

use cells_core::testing::test_utils::load;

/// What `<p name="p">` shows in `source`, `$t` in it a text, a text
/// input and a number that hold `value`.
fn shown(source: &str, value: &str) -> Vec<String> {
    [
        format!(r#"<text name="t">{value}</text>"#),
        format!(r#"<textInput name="t" prefill="{value}"/>"#),
        format!(r#"<text name="u">{value}</text><text name="t">$u</text>"#),
        format!(r#"<number name="t">{value}</number>"#),
    ]
    .iter()
    .map(|given| {
        let doc = load(&format!("{given}{source}")).unwrap();
        doc.rendered_text(doc.resolve_path("p").unwrap())
    })
    .collect()
}

#[test]
fn a_text_in_a_number_attribute_is_the_number_it_writes() {
    for (source, seven) in [
        (
            r#"<graph><circle name="c" radius="$t"/></graph><p name="p">$c.radius</p>"#,
            "7",
        ),
        (r#"<graph name="g" xMax="$t"/><p name="p">$g.xMax</p>"#, "7"),
        (r#"<slider name="s" to="$t"/><p name="p">$s.to</p>"#, "7"),
        (
            r#"<p name="p"><sequence length="$t"/></p>"#,
            "1, 2, 3, 4, 5, 6, 7",
        ),
        (
            r#"<p name="p"><sequence from="$t" length="2"/></p>"#,
            "7, 8",
        ),
        (
            r#"<p name="p"><ion symbol="Na" charge="$t"/></p>"#,
            r"\text{Na}^{7+}",
        ),
        (r#"<p name="p"><number valueOnNaN="$t"/></p>"#, "7"),
        (
            r#"<graph><circle name="c" layer="$t"/></graph><p name="p">$c.layer</p>"#,
            "7",
        ),
        (
            r#"<graph><point name="P" x="$t" y="2"/></graph><p name="p">$P</p>"#,
            "(7, 2)",
        ),
    ] {
        assert_eq!(shown(source, "7"), [seven; 4], "{source}");
    }
}

#[test]
fn a_text_that_writes_no_number_is_none_in_a_number_attribute() {
    let source = r#"<graph><circle name="c" radius="$t"/></graph><p name="p">$c.radius</p>"#;
    assert_eq!(shown(source, "right"), ["NaN"; 4]);
}

/// A sequence of letters runs from the letter its text is.
#[test]
fn a_sequence_of_letters_reads_the_text() {
    let doc = load(
        r#"<text name="t">c</text><p name="p"><sequence type="letters" from="$t" length="3"/></p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "c, d, e");
}
