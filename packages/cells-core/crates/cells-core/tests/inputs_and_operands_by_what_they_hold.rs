//! What a list, a boolean, a conditional or a module gives where several
//! inputs, an operand or a value is read.

mod common;
use cells_core::testing::test_utils::load;

/// What `p` of `source` shows, and the codes of its diagnostics.
fn shown(source: &str) -> (String, Vec<String>) {
    let doc = load(source).unwrap();
    let p = doc.resolve_path("p").unwrap();
    let codes = doc.diagnostics().iter().map(|d| d.code.to_string());
    (doc.rendered_text(p), codes.collect())
}

/// A list among several inputs gives as many as it holds: a wrong number is
/// an error (#5353).
#[test]
fn a_list_among_inputs_is_its_entries() {
    let (text, codes) = shown(
        r#"<setup><function name="f" variables="x y">x+y</function><list name="l">1 2 3</list><function name="g">$$f(x,$l)</function></setup><p name="p">$$g(1)</p>"#,
    );
    assert_eq!(text, "＿");
    assert!(codes.iter().any(|c| c == "doenet-w0249"), "{codes:?}");
}

/// A boolean is no element of a set of numbers, nor a factor (#2854).
#[test]
fn a_boolean_among_numbers_is_an_error() {
    for (content, want) in [
        ("<boolean>$b elementof {1,2}</boolean>", "false"),
        ("<boolean>$b notelementof {1,2}</boolean>", "true"),
        ("<math>$g</math>", "＿ x"),
    ] {
        let (text, codes) = shown(&format!(
            r#"<setup><boolean name="b">true</boolean><group name="g"><boolean>true</boolean><math>x</math></group></setup><p name="p">{content}</p>"#
        ));
        assert_eq!(text, want, "{content}");
        assert!(!codes.is_empty(), "{content}");
    }
}

/// A conditional that is a whole operand of logic is false while it shows
/// nothing (#5217).
#[test]
fn an_empty_conditional_is_false_in_logic() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><p name="p"><boolean><conditionalContent condition="$b">true</conditionalContent> and true</boolean></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "true");
    common::set(&mut doc, "b", "value", 0.0);
    assert_eq!(doc.rendered_text(p), "false");
}

/// A module of one value is that value (#5318).
#[test]
fn a_module_of_one_value_is_it() {
    for content in [
        "<number>$m</number>",
        "<number><module><math>1</math></module></number>",
    ] {
        let (text, codes) = shown(&format!(
            r#"<setup><module name="m"><math>1</math></module></setup><p name="p">{content}</p>"#
        ));
        assert_eq!(
            (text.as_str(), codes.len()),
            ("1", 0),
            "{content} {codes:?}"
        );
    }
}

/// A list made from one thing by its `extend` has its style number
/// (INHERITANCE-2.4, #4747); one that holds a reference to it, its own.
#[test]
fn a_list_extending_one_thing_has_its_style() {
    for (list, want) in [
        (r#"<list extend="$P" name="l"/>"#, "3"),
        (r#"<list extend="$P" name="l" styleNumber="2"/>"#, "2"),
        (r#"<list name="l">$P</list>"#, "0"),
    ] {
        for of in ["<point", "<math"] {
            let tag = &of[1..];
            let (text, _) = shown(&format!(
                r#"<setup>{of} name="P" styleNumber="3">(1,2)</{tag}>{list}</setup><p name="p">$l.styleNumber</p>"#
            ));
            assert_eq!(text, want, "{list} {tag}");
        }
    }
}
