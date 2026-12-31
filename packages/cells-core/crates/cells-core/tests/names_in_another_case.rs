//! Names are matched as written (NAMES-1.1): the error of an unknown tag
//! or property suggests the name it differs from only in case (#5343), and
//! a tag in error has no warning about its attributes beside it (#5344).

use cells_core::testing::test_utils::load;

/// The code and the message of each diagnostic of `src`.
fn said(src: &str) -> Vec<(&'static str, String)> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| (d.code, d.message.to_string()))
        .collect()
}

#[test]
fn an_unknown_name_suggests_the_one_in_another_case() {
    let doc = r#"<math name="m">x</math><graph><point name="P">(1,2)</point><polygon name="g" vertices="(1,2) (3,4) (5,6)"/></graph>"#;
    for (written, code, suggestion) in [
        (r#"<Math copy="$m"/>"#, "doenet-e0002", Some("`<math>`")),
        (
            "<mathlist/>",
            "doenet-e0002",
            Some(r#"`<list type="math">`"#),
        ),
        ("<foo/>", "doenet-e0002", None),
        ("$P.X", "doenet-e0106", Some("`$P.x`")),
        ("$P.X1", "doenet-e0106", Some("`$P.xs[1]`")),
        ("$g.Vertex2", "doenet-e0106", Some("`$g.vertices[2]`")),
        ("$g.VertexX2_1", "doenet-e0106", Some("`$g.vertices[2][1]`")),
        ("$P.nope", "doenet-e0106", None),
    ] {
        let found: Vec<String> = said(&format!("{doc}<p>{written}</p>"))
            .into_iter()
            .filter(|(c, _)| *c == code)
            .map(|(_, message)| message)
            .collect();
        assert_eq!(found.len(), 1, "{written}");
        match suggestion {
            Some(name) => assert!(
                found[0].ends_with(&format!("Did you mean {name}?")),
                "{}",
                found[0]
            ),
            None => assert!(!found[0].contains("Did you mean"), "{}", found[0]),
        }
    }
}

#[test]
fn a_division_in_error_has_no_warning_of_an_attribute_written_twice() {
    let codes = |src: &str| -> Vec<&'static str> {
        (said(src).into_iter().map(|(code, _)| code))
            .filter(|code| !code.starts_with("doenet-a"))
            .collect()
    };
    assert_eq!(
        codes(r#"<division name="a" name="b" type="foo"><title>T</title></division>"#),
        ["doenet-e0002"]
    );
    assert_eq!(
        codes(r#"<division name="a" name="b" type="section"><title>T</title></division>"#),
        ["doenet-w0201"]
    );
}
