//! A repeat of inputs, or of several components, as an item of what reads
//! values (REFERENCES-1.11, LISTS-2.5).

use cells_core::testing::test_utils::load;

/// What the paragraph `p` of `body` shows, and the codes of its errors.
fn shown(body: &str) -> (String, Vec<String>) {
    let doc = load(&format!(
        r#"<mathInput name="n" prefill="2"/><p name="p">{body}</p>"#
    ))
    .unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code != "doenet-a0003")
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
}

const INPUTS: &str = r#"<repeat for="1 2"><mathInput prefill="3"/></repeat>"#;

fn check(body: &str, shows: &str, codes: &[&str]) {
    let (text, found) = shown(body);
    assert_eq!(text, shows, "{body}");
    assert_eq!(found, codes, "{body}");
}

/// One error at the input, and a blank for each iteration.
#[test]
fn a_repeat_of_inputs_is_a_blank_for_each_and_one_error() {
    let e = &["doenet-e0100"][..];
    for tag in ["list", "sort", "shuffle"] {
        check(&format!("<{tag}>{INPUTS}</{tag}>"), "＿, ＿", e);
    }
    check(&format!("<list>{INPUTS} 1</list>"), "＿, ＿, 1", e);
    check(&format!("<sort>{INPUTS} 1</sort>"), "1, ＿, ＿", e);
    check(&format!("<sum>{INPUTS}</sum>"), "＿", e);
    check(
        r#"<list type="text"><repeat for="1 2"><group><textInput/></group></repeat> a</list>"#,
        "＿, ＿, a",
        e,
    );
    // As many as only the run knows: one blank.
    check(
        r#"<sort><repeatForSequence length="$n"><mathInput/></repeatForSequence></sort>"#,
        "＿",
        e,
    );
}

/// The blank of an input is of no type among a sort's items.
#[test]
fn an_input_in_a_sort_mixes_with_no_type() {
    let e = &["doenet-e0100"][..];
    check("<sort><textInput/><text>q</text> r</sort>", "q, r, ＿", e);
    check(
        "<sort><booleanInput/><boolean>true</boolean></sort>",
        "true, ＿",
        e,
    );
}

/// A reference to the repeat is its inputs' values.
#[test]
fn a_reference_to_a_repeat_of_inputs_is_their_values() {
    let doc = load(&format!(
        r#"{}<p name="p"><sort>$r</sort> <sum>$r</sum></p>"#,
        INPUTS.replace("<repeat", r#"<repeat name="r""#)
    ))
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "3, 3 6");
}

/// Items of several components are not read as the first of them alone.
#[test]
fn items_of_several_components_are_refused() {
    let several = r#"<repeat for="1 2"><group><number>4</number> t</group></repeat>"#;
    check(&format!("<sort>{several}</sort>"), "", &["doenet-e0077"]);
    check(
        &format!("<shuffle>{several}</shuffle>"),
        "",
        &["cells-unsupported"],
    );
    check(
        "<shuffle><group>a <number>1</number></group><number>1</number></shuffle>",
        "",
        &["cells-unsupported"],
    );
    for tag in ["sort", "shuffle"] {
        check(
            &format!(r#"<{tag}><repeat for="1 2"><number>4</number> t</repeat></{tag}>"#),
            "",
            &["cells-unsupported"],
        );
    }
}
