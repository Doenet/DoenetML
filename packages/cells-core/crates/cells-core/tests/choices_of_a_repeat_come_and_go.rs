//! A repeat among a `<choiceInput>`'s choices whose count changes as the
//! document runs gives the choices it has now, each with the credit it
//! reads (#3694, #3734).
mod common;
use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};

fn errors(doc: &Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

fn press(doc: &mut Document, name: &str, action: &str) {
    let comp = doc.resolve_path(name).unwrap();
    doc.act(comp, action, &[]);
}

const GRADED: &str = r#"<mathInput name="num" prefill="3"/><answer name="a"><choiceInput name="ci"><repeatForSequence from="0" to="$num-1" valueName="m"><choice credit="$m/($num-1)">Get $m</choice></repeatForSequence></choiceInput></answer>"#;

/// Choose the choice at place `k` and submit: the credit.
fn credit(doc: &mut Document, k: f64) -> Option<f64> {
    doc.request(&[common::req(doc, "ci", "selectedIndex", k)]);
    press(doc, "a", "submitAnswer");
    doc.value("a", "creditAchieved")
}

#[test]
fn each_choice_gives_the_credit_it_reads_now() {
    let mut doc = load(GRADED).unwrap();
    assert_eq!(errors(&doc), [] as [&str; 0]);
    assert_eq!(doc.value("ci", "numChoices"), Some(3.0));
    assert_eq!(credit(&mut doc, 2.0), Some(0.5));
    common::type_into(&mut doc, "num", "5");
    assert_eq!(doc.value("ci", "numChoices"), Some(5.0));
    assert_eq!(credit(&mut doc, 2.0), Some(0.25));
    assert_eq!(credit(&mut doc, 5.0), Some(1.0));
    common::type_into(&mut doc, "num", "2");
    assert_eq!(doc.value("ci", "numChoices"), Some(2.0));
    assert_eq!(credit(&mut doc, 1.0), Some(0.0));
}

/// Values of a list a reader enters, beside another choice; in a repeat;
/// copied; and where several are chosen.
#[test]
fn whatever_holds_it() {
    for (doc, name, n) in [
        (
            r#"<mathInput list prefill="1,2" name="mi"/><choiceInput name="ci"><choice>none</choice><repeat for="$mi" valueName="v" indexName="i"><choice>$i: $v</choice></repeat></choiceInput>"#,
            "ci",
            3.0,
        ),
        (
            r#"<number name="n">3</number><choiceInput name="c0"><repeatForSequence length="$n" valueName="v"><choice>$v</choice></repeatForSequence></choiceInput><choiceInput name="ci" extend="$c0"/>"#,
            "ci",
            3.0,
        ),
        (
            r#"<number name="n">3</number><choiceInput name="ci" selectMultiple><repeatForSequence length="$n" valueName="v"><choice>$v</choice></repeatForSequence></choiceInput>"#,
            "ci",
            3.0,
        ),
        (
            r#"<repeat name="r" for="1 2" valueName="w"><choiceInput name="ci"><repeatForSequence length="$w+1" valueName="v"><choice>$v $w</choice></repeatForSequence></choiceInput></repeat>"#,
            "r[2].ci",
            3.0,
        ),
        // A list of as many always, and one value: nothing says the places
        // past them name nothing.
        (
            r#"<number name="n">2</number><choiceInput name="ci"><repeat for="$n" valueName="v"><choice>a<math>$v</math></choice></repeat></choiceInput>"#,
            "ci",
            1.0,
        ),
        (
            r#"<list name="l" type="text">cat dog</list><choiceInput name="ci"><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput>"#,
            "ci",
            2.0,
        ),
        (
            r#"<number name="n">2</number><sequence name="l" to="$n"/><choiceInput name="ci"><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput>"#,
            "ci",
            2.0,
        ),
        (
            r#"<repeat name="r" for="1 2" valueName="l"><choiceInput name="ci"><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput></repeat>"#,
            "r[1].ci",
            1.0,
        ),
    ] {
        let loaded = load_unpruned(doc).unwrap();
        assert_eq!(errors(&loaded), [] as [&str; 0], "{doc}");
        assert_eq!(loaded.value(name, "numChoices"), Some(n), "{doc}");
    }
}

/// One with more choices than an input holds is refused, and so is a change
/// that would give it more: none is lost without a word.
#[test]
fn one_past_what_an_input_holds_is_refused() {
    let choices = r#"<choiceInput name="ci"><repeatForSequence length="$n" valueName="v"><choice>$v</choice></repeatForSequence></choiceInput>"#;
    let doc = load(&format!(r#"<number name="n">99</number>{choices}"#)).unwrap();
    assert_eq!(errors(&doc).len(), 1);
    let mut doc = load(&format!(
        r#"<number name="n">3</number><updateValue name="u" target="$n" newValue="99"/>{choices}"#
    ))
    .unwrap();
    press(&mut doc, "u", "updateValue");
    assert_eq!(doc.value("ci", "numChoices"), Some(3.0));
    assert_eq!(doc.value("n", "value"), Some(3.0));
}
