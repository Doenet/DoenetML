//! A path resolved from where a reference is written (#2947): its first
//! name as the component there sees it, so a `<ref>` in a repeat's
//! iteration names that iteration's section; from the document, as before.

use cells_core::CompIdx;
use cells_core::testing::test_utils::load;

const SOURCE: &str = r#"<repeatForSequence name="r" length="3">
  <section name="sec"><title>Part $v</title><p>Body $v</p></section>
  <p><ref name="link" to="$sec">go</ref></p>
</repeatForSequence>
<section name="top"><title>Top</title>
  <p><ref name="outer" to="$top">up</ref> <number name="n">5</number></p>
</section>"#;

#[test]
fn a_ref_in_an_iteration_resolves_to_its_own_iterations_section() {
    let doc = load(SOURCE).unwrap();
    let mut seen: Vec<CompIdx> = Vec::new();
    for k in 1..=3 {
        let link = doc.resolve_path(&format!("r[{k}].link")).unwrap();
        let sec = doc.resolve_path(&format!("r[{k}].sec")).unwrap();
        assert_eq!(
            doc.resolve_path_from("sec", Some(link)),
            Some(sec),
            "iteration {k}"
        );
        assert!(
            !seen.contains(&sec),
            "iteration {k} has a section of its own"
        );
        seen.push(sec);
    }
    // A path goes on from the name its origin sees.
    let link2 = doc.resolve_path("r[2].link").unwrap();
    assert_eq!(
        doc.resolve_path_from("sec", Some(link2)),
        doc.resolve_path("r[2].sec")
    );
}

#[test]
fn a_name_its_origin_does_not_see_nearer_resolves_from_the_document() {
    let doc = load(SOURCE).unwrap();
    let outer = doc.resolve_path("outer").unwrap();
    assert_eq!(
        doc.resolve_path_from("top", Some(outer)),
        doc.resolve_path("top")
    );
    assert_eq!(
        doc.resolve_path_from("n", Some(outer)),
        doc.resolve_path("n")
    );
    // Outside the repeat, a name inside it resolves as from the document.
    assert_eq!(
        doc.resolve_path_from("sec", Some(outer)),
        doc.resolve_path("sec")
    );
    assert_eq!(doc.resolve_path_from("nope", Some(outer)), None);
}

#[test]
fn resolving_from_the_document_is_as_before() {
    let doc = load(SOURCE).unwrap();
    for path in [
        "top",
        "n",
        "outer",
        "r[1].sec",
        "r[3].link",
        "r[2]",
        "r[4].sec",
        "sec",
        "nope",
    ] {
        assert_eq!(
            doc.resolve_path_from(path, None),
            doc.resolve_path(path),
            "{path}"
        );
    }
    assert!(doc.resolve_path("top").is_some());
    assert!(doc.resolve_path("r[1].sec").is_some());
    assert_ne!(doc.resolve_path("r[1].sec"), doc.resolve_path("r[3].sec"));
    assert_eq!(doc.resolve_path("r[4].sec"), None);
}
