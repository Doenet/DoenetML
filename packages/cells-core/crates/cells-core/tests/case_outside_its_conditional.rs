//! A `<case>` or an `<else>` outside a `<conditionalContent>` is a branch
//! no conditional reads: it does nothing, so it isn't drawn, with a warning
//! at what holds it (`doenet-w0107`, DIAGNOSTICS-2.1), as the current core's.

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, Vec<(&'static str, String)>) {
    let doc = load(src).unwrap();
    let diags = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code, d.message.clone()))
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), diags)
}

#[test]
fn a_case_or_an_else_outside_a_conditional_is_left_out_with_a_warning() {
    for (src, want, at) in [
        (
            r#"<p name="p">a<case condition="true">yes</case>b</p>"#,
            "ab",
            "p",
        ),
        (r#"<p name="p">a<else>no</else>b</p>"#, "ab", "p"),
        (
            r#"<p name="p">a<group><case>yes</case></group>b</p>"#,
            "ab",
            "p",
        ),
        (r#"<case>yes</case><p name="p">b</p>"#, "b", "document"),
    ] {
        let (text, diags) = shown(src);
        assert_eq!(text, want, "{src}");
        assert_eq!(diags.len(), 1, "{src}: {diags:?}");
        assert_eq!(diags[0].0, "doenet-w0107", "{src}");
        assert!(
            diags[0]
                .1
                .starts_with(&format!("Invalid children for `<{at}>`")),
            "{src}: {diags:?}"
        );
    }
}

#[test]
fn a_case_in_its_conditional_is_still_its_branch() {
    let src = r#"<number name="n">2</number><p name="p"><conditionalContent><case condition="$n>1">big</case><else>small</else></conditionalContent></p>"#;
    assert_eq!(shown(src), ("big".to_string(), Vec::new()));
}
