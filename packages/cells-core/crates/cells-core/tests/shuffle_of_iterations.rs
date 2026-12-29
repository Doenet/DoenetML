//! A shuffle of a repeat's iterations moves each whole, an iteration of
//! several one item (LISTS-2.5, #3163).

use cells_core::testing::test_utils::load;

fn shown(doc: &str) -> (String, Vec<String>) {
    let doc = load(doc).unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

fn sorted(s: &str) -> Vec<String> {
    let mut v: Vec<String> = s.split(", ").map(str::to_string).collect();
    v.sort();
    v
}

#[test]
fn iterations_of_two_move_whole() {
    let (s, errors) = shown(
        r#"<p name="p"><shuffle name="r"><repeat for="1 2 3" valueName="v"><math>$v</math> <number>$v+10</number></repeat></shuffle></p>"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(sorted(&s), ["1 11", "2 12", "3 13"], "{s:?}");
}

#[test]
fn iterations_of_one_beside_a_written_item() {
    let (s, errors) = shown(
        r#"<p name="p"><shuffle name="r"><repeat for="1 2 3" valueName="v"><text>a$v</text></repeat> <text>z</text></shuffle> $r.numItems</p>"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
    let (items, count) = s.rsplit_once(' ').unwrap();
    assert_eq!(count, "4");
    assert_eq!(sorted(items), ["a1", "a2", "a3", "z"], "{s:?}");
}

#[test]
fn a_count_only_the_run_knows_stays_refused() {
    let (_, errors) = shown(
        r#"<number name="n">3</number><p name="p"><shuffle><repeat for="$n" valueName="v"><math>$v</math> <number>$v+10</number></repeat></shuffle></p>"#,
    );
    assert!(!errors.is_empty());
}

#[test]
fn a_sort_of_iterations_of_two_stays_an_error() {
    let (_, errors) = shown(
        r#"<p name="p"><sort><repeat for="1 2" valueName="v"><math>$v</math><math>2$v</math></repeat></sort></p>"#,
    );
    assert!(!errors.is_empty());
}
