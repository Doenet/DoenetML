//! What a `<variantControl>` names and can't be honored (CHOICES-2.9): a name
//! of no variant is ignored, and where none is left, every variant is
//! included, each with an error at its attribute.

use cells_core::testing::test_utils::load;

fn told(src: &str) -> (Vec<String>, Vec<(String, String)>) {
    let doc = load(src).unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("doenet-e"))
        .map(|d| (d.code.to_string(), d.message.clone()))
        .collect();
    (doc.all_possible_variants().0, errors)
}

const DRAW: &str = r#"<selectFromSequence length="100000"/>"#;

#[test]
fn a_name_of_no_variant_is_ignored() {
    let (names, errors) = told(&format!(
        r#"<variantControl numVariants="3" variantNames="Apple banana cherry" variantsToInclude="grape Banana kiwi"/>{DRAW}"#
    ));
    assert_eq!(names, ["banana"]);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, "doenet-e0079");
    assert_eq!(
        errors[0].1,
        "`variantsToInclude` names `grape` and `kiwi`, which are not variants of this document. Its 3 variants are named `Apple`, `banana`, `cherry`. The names are ignored."
    );
    // The variants there are: no more than the unique ones.
    let (names, errors) = told(
        r#"<variantControl numVariants="10" variantsToInclude="a c e"/><selectFromSequence from="1" to="2"/>"#,
    );
    assert_eq!(names, ["a"]);
    assert!(errors[0].1.contains("names `c` and `e`"), "{errors:?}");
}

#[test]
fn where_none_is_left_every_variant_is_included() {
    let (names, errors) = told(&format!(
        r#"<variantControl numVariants="3" variantsToInclude="d"/>{DRAW}"#
    ));
    assert_eq!(names, ["a", "b", "c"]);
    assert_eq!(
        errors[0].1,
        "`variantsToInclude` names `d`, which is not a variant of this document. Its 3 variants are named `a`, `b`, `c`. As `variantsToInclude` names no variant, every variant is included."
    );
    let (names, errors) = told(&format!(
        r#"<variantControl numVariants="3" variantsToInclude="a b" variantsToExclude="b A"/>{DRAW}"#
    ));
    assert_eq!(names, ["a", "b", "c"]);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, "doenet-e0087");
    assert_eq!(
        errors[0].1,
        "`variantsToExclude` excludes every variant of this document that `variantsToInclude` names, which leaves none. Every variant is included."
    );
    let (_, errors) = told(&format!(
        r#"<p>a</p><section><variantControl variantsToExclude="zz"/>{DRAW}</section>"#
    ));
    assert_eq!(
        errors[0].1,
        "`variantsToExclude` names `zz`, which is not a variant of this `<section>`. Its 100 variants are named `a`, `b`, `c`, `d`, `e`, `f`, …, `cv`. The name is ignored."
    );
}

#[test]
fn names_split_as_a_list_is_and_kept_beside_a_reference() {
    // LISTS-1.6: commas where there is one, else spaces.
    let (names, _) = told(&format!(
        r#"<variantControl numVariants="3" variantNames="big cat, dog, cow"/>{DRAW}"#
    ));
    assert_eq!(names, ["big cat", "dog", "cow"]);
    // CHOICES-2.9: only the reference is ignored, with an error at it.
    let (names, errors) = told(&format!(
        r#"<text name="v">b</text><variantControl numVariants="3" variantsToInclude="a $v c"/>{DRAW}"#
    ));
    assert_eq!(names, ["a", "c"]);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, "doenet-e0085");
}

#[test]
fn a_variant_control_made_from_another_is_one_error_and_ignored() {
    let (names, errors) = told(&format!(
        r#"<variantControl extend="$vc"/><variantControl name="vc" numVariants="2"/>{DRAW}"#
    ));
    assert_eq!(names, ["a", "b"]);
    let codes: Vec<&str> = errors.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(codes, ["doenet-e0088"]);
}

#[test]
fn num_variants_is_read_as_a_number_and_an_aside_has_variants() {
    let (names, _) = told(&format!(r#"<variantControl numVariants="2+2"/>{DRAW}"#));
    assert_eq!(names.len(), 4);
    let (names, _) = told(&format!(
        r#"<aside><variantControl numVariants="2" variantNames="cat dog"/>{DRAW}</aside>"#
    ));
    assert_eq!(names, ["cat", "dog"]);
}

/// A `numVariants` that is no number is an error at it, one written with
/// no value too (`true`), and an empty one a warning; each is read as not
/// written, and the other attributes are followed (#5053, #5055, #5065).
#[test]
fn a_num_variants_that_is_no_number_is_read_as_not_written() {
    let codes = |src: &str| -> (usize, Vec<String>) {
        let doc = load(src).unwrap();
        let codes = (doc.diagnostics().iter())
            .map(|d| d.code.to_string())
            .collect();
        (doc.all_possible_variants().0.len(), codes)
    };
    for bad in ["abc", "3x", "Infinity", "$"] {
        let (n, c) = codes(&format!(
            r#"<variantControl numVariants="{bad}" variantsToExclude="a"/>{DRAW}"#
        ));
        assert_eq!((n, c), (99, vec!["doenet-e0089".to_string()]), "{bad}");
    }
    let (n, c) = codes(&format!(
        r#"<variantControl numVariants variantsToExclude="a"/>{DRAW}"#
    ));
    assert_eq!((n, c), (99, vec!["doenet-e0089".to_string()]));
    for empty in ["", "   "] {
        let (n, c) = codes(&format!(
            r#"<variantControl numVariants="{empty}" variantsToExclude="a"/>{DRAW}"#
        ));
        assert_eq!((n, c), (99, vec!["doenet-w0277".to_string()]), "{empty:?}");
    }
    // A number, as any is read, is no diagnostic.
    let (n, c) = codes(&format!(r#"<variantControl numVariants="2+2"/>{DRAW}"#));
    assert_eq!((n, c), (4, vec![]));
}

/// An attribute of a `<variantControl>` in error shows an error box, as
/// every error does, at the tag's place (DIAGNOSTICS-1.2, #2825).
#[test]
fn an_attribute_in_error_shows_a_box() {
    for src in [
        r#"<variantControl numVariants="3" variantsToInclude=""/><p>hi</p>"#,
        r#"<variantControl numVariants="3" variantNames="a b a" uniqueVariants="false"/><p>hi</p>"#,
        r#"<variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>"#,
    ] {
        let doc = load(src).unwrap();
        assert_eq!(doc.error_boxes().len(), 1, "{src}");
    }
}

/// Names separated by commas may hold a space, which makes them one name,
/// as a list's text splits (LISTS-1.6, #5045).
#[test]
fn names_between_commas_may_hold_a_space() {
    let (names, errors) = told(&format!(
        r#"<variantControl numVariants="3" variantsToInclude="a b,c"/>{DRAW}"#
    ));
    assert_eq!(names, ["c"]);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].1.contains("`a b`"), "{}", errors[0].1);
}
