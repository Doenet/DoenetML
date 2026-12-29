//! The values chosen in a choice input that selects several, `$ci`, compared
//! as the list of texts they are (choiceInput.select-multiple,
//! boolean.lists, answer.match-partial, #3691).

use cells_core::testing::test_utils::load;

const CHOICES: &str = "<choice>cat</choice><choice>dog</choice><choice>monkey</choice>";
const PICKS: [&[f64]; 5] = [&[], &[1.0], &[1.0, 2.0], &[2.0], &[1.0, 2.0, 3.0]];

/// What `<p name="p">` shows of `body` after each pick, submitting the
/// answer `a` where there is one.
fn shows(body: &str) -> Vec<String> {
    let mut doc = load(body).unwrap_or_else(|e| panic!("{body}: {e:?}"));
    for d in doc.diagnostics() {
        assert!(!d.code.starts_with("cells"), "{body}: {}", d.message);
    }
    let (ci, p) = (
        doc.resolve_path("ci").unwrap(),
        doc.resolve_path("p").unwrap(),
    );
    let answer = doc.resolve_path("a");
    PICKS
        .iter()
        .map(|pick| {
            doc.act(ci, "updateSelectedIndices", pick);
            if let Some(a) = answer {
                doc.act(a, "submitAnswer", &[]);
            }
            doc.rendered_text(p)
        })
        .collect()
}

#[test]
fn the_values_chosen_compare_as_a_list_of_texts() {
    let list = |s: &str| format!(r#"<list type="text">{s}</list>"#);
    // Of none, cat, cat and dog, dog, and all three: T where it holds.
    for (condition, holds) in [
        ("$ci = cat".to_string(), "FTFFF"),
        ("cat = $ci".to_string(), "FTFFF"),
        ("$ci != cat".to_string(), "TFTTT"),
        // A text is never split.
        ("$ci = cat, dog".to_string(), "FFFFF"),
        ("$ci = <text>cat</text>".to_string(), "FTFFF"),
        (format!("$ci = {}", list("cat dog")), "FFTFF"),
        (format!("$ci = {}", list("dog cat")), "FFFFF"),
        (format!("$ci = {}", list("")), "TFFFF"),
        (format!("{} = $ci", list("")), "TFFFF"),
        ("$ci.selectedValues = cat".to_string(), "FTFFF"),
        (format!("$ci.selectedValues = {}", list("cat dog")), "FFTFF"),
        ("cat elementof $ci".to_string(), "FTTFT"),
        ("cat notelementof $ci".to_string(), "TFFTF"),
        (format!("$ci subset {}", list("cat dog")), "TTTTF"),
        (format!("$ci superset {}", list("cat dog")), "FFTFT"),
        ("$ci = $ci".to_string(), "TTTTT"),
        ("not ($ci = cat)".to_string(), "TFTTT"),
        ("$ci = cat or $ci = dog".to_string(), "FTFTF"),
        ("$ci.selectedIndices = 1 or $ci = dog".to_string(), "FTFTF"),
        ("$ci = cat and $t = hi".to_string(), "FTFFF"),
    ] {
        let found: String = shows(&format!(
            r#"<text name="t">hi</text><choiceInput name="ci" selectMultiple>{CHOICES}</choiceInput><p name="p"><boolean>{condition}</boolean></p>"#
        ))
        .iter()
        .map(|s| if s == "true" { 'T' } else { 'F' })
        .collect();
        assert_eq!(found, holds, "{condition}");
    }
}

#[test]
fn an_award_grades_the_values_chosen_with_its_settings() {
    let list = |s: &str| format!(r#"$ci = <list type="text">{s}</list>"#);
    for (settings, condition, credits) in [
        ("", "$ci = cat".to_string(), ["0", "1", "0", "0", "0"]),
        ("", list("cat dog"), ["0", "0", "1", "0", "0"]),
        (
            "unorderedCompare",
            list("dog cat"),
            ["0", "0", "1", "0", "0"],
        ),
        (
            "matchPartial",
            list("cat dog"),
            ["0", "0.5", "1", "0.5", "0.667"],
        ),
        (
            "matchPartial",
            list("dog cat"),
            ["0", "0.5", "0.5", "0.5", "0.333"],
        ),
        (
            "matchPartial unorderedCompare",
            list("dog cat"),
            ["0", "0.5", "1", "0.5", "0.667"],
        ),
        (
            "matchPartial",
            "$ci = cat".to_string(),
            ["0", "1", "0.5", "0", "0.333"],
        ),
    ] {
        let found = shows(&format!(
            r#"<answer name="a"><label>l</label><choiceInput name="ci" selectMultiple>{CHOICES}</choiceInput><award><when {settings}>{condition}</when></award></answer><p name="p">$a.creditAchieved</p>"#
        ));
        assert_eq!(found, credits, "{settings} {condition}");
    }
}

/// Shuffled and `inline` too, and beside other conditions of the same
/// answer, which one refused took down.
#[test]
fn it_is_graded_whatever_the_order_shown_and_beside_other_conditions() {
    for settings in ["", "inline", "shuffleOrder", "shuffleOrder inline"] {
        let mut doc = load(&format!(
            r#"<answer name="a"><label>l</label>
                 <choiceInput name="ci" selectMultiple {settings}>{CHOICES}</choiceInput>
                 <mathInput name="mi"/>
                 <award><when unorderedCompare>$ci = <list type="text">dog cat</list></when></award>
                 <award credit="0.5"><when>$ci = monkey</when></award>
                 <award credit="0.25"><when>$mi = x</when></award>
               </answer><p name="p">$a.creditAchieved</p><p name="q">$ci.choiceTexts</p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| !d.code.starts_with("cells")),
            "{settings}"
        );
        let at = |doc: &cells_core::Document, name: &str| {
            doc.rendered_text(doc.resolve_path(name).unwrap())
        };
        let order = at(&doc, "q");
        let place = |text: &str| 1.0 + order.split(", ").position(|t| t == text).unwrap() as f64;
        let [cat, dog, monkey] = ["cat", "dog", "monkey"].map(place);
        for (pick, credit) in [
            (vec![cat, dog], "1"),
            (vec![dog, cat], "1"),
            (vec![monkey], "0.5"),
            (vec![cat], "0"),
            (vec![cat, dog, monkey], "0"),
        ] {
            let ci = doc.resolve_path("ci").unwrap();
            doc.act(ci, "updateSelectedIndices", &pick);
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(at(&doc, "p"), credit, "{settings} {pick:?} of {order}");
        }
    }
}

/// `isin` is no relation of the core: the words beside the choices are a
/// type mix, false with a warning (VALUES-1.4, #3540), where the current core
/// gives no credit.
#[test]
fn isin_is_a_type_mix() {
    let doc = load(&format!(
        r#"<choiceInput name="ci" selectMultiple>{CHOICES}</choiceInput><p name="p"><boolean>cat isin $ci</boolean></p>"#
    ))
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "false");
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-w0203"));
}

/// A `<label>` or a short description beside the choices is no choice, so
/// the values chosen compare as they do without one, of an input that
/// selects one or several, and of a copy with a choice of its own.
#[test]
fn a_label_beside_the_choices_changes_no_comparison() {
    let described =
        format!("<label>Pick</label>{CHOICES}<shortDescription>pets</shortDescription>");
    for (inputs, condition, holds) in [
        (
            format!(r#"<choiceInput name="ci" selectMultiple>{described}</choiceInput>"#),
            "$ci.selectedValues = cat",
            "FTFFF",
        ),
        (
            format!(r#"<choiceInput name="ci" selectMultiple>{described}</choiceInput>"#),
            "dog elementof $ci",
            "FFTTT",
        ),
        (
            format!(r#"<choiceInput name="ci">{described}</choiceInput>"#),
            "$ci.selectedValues = dog",
            "FFFTF",
        ),
        (
            format!(r#"<choiceInput name="s">{described}</choiceInput><choiceInput name="ci" extend="$s"/>"#),
            "$ci.selectedValues = dog",
            "FFFTF",
        ),
        (
            r#"<choiceInput name="s" selectMultiple><label>Pick</label><choice>cat</choice><choice>dog</choice></choiceInput><choiceInput name="ci" copy="$s"><choice>monkey</choice></choiceInput>"#.to_string(),
            r#"$ci.selectedValues = <list type="text">cat dog monkey</list>"#,
            "FFFFT",
        ),
    ] {
        let found: String = shows(&format!(
            r#"{inputs}<p name="p"><boolean>{condition}</boolean></p>"#
        ))
        .iter()
        .map(|s| if s == "true" { 'T' } else { 'F' })
        .collect();
        assert_eq!(found, holds, "{inputs} {condition}");
    }
}

/// A list of texts in one part of an `and` or `or`, and in a `<when>`,
/// where a text entered is a response, compares as it does alone
/// (boolean.lists, #3536, #4685).
#[test]
fn a_list_of_texts_compares_in_a_when_and_beside_other_conditions() {
    let list = r#"<list type="text">red orange</list>"#;
    for (settings, condition, holds, credit) in [
        ("", format!("$c elementof {list}"), "true", "1"),
        ("", format!("$d elementof {list}"), "false", "0"),
        ("", format!("$d notelementof {list}"), "true", "1"),
        (
            "",
            format!("$c elementof {list} and $d elementof {list}"),
            "false",
            "0",
        ),
        ("", format!("$c elementof {list} and $n = 3"), "true", "1"),
        ("", format!("$d = red or {list} = {list}"), "true", "1"),
        (
            "matchPartial",
            format!("$c elementof {list} and $d elementof {list}"),
            "false",
            "0.5",
        ),
        (
            "caseInsensitiveMatch",
            format!("$e elementof {list}"),
            "true",
            "1",
        ),
        ("", format!("$e elementof {list}"), "false", "0"),
    ] {
        let mut doc = load(&format!(
            r#"<textInput name="c" prefill="red"/><textInput name="d" prefill="blue"/><textInput name="e" prefill="ORANGE"/><mathInput name="n" prefill="3"/>
<p name="b"><boolean {settings}>{condition}</boolean></p><answer name="a" {settings}><award><when>{condition}</when></award></answer><p name="p">$a.creditAchieved</p>"#
        ))
        .unwrap();
        for d in doc.diagnostics() {
            assert!(!d.code.starts_with("cells"), "{condition}: {}", d.message);
        }
        let [a, b, p] = ["a", "b", "p"].map(|n| doc.resolve_path(n).unwrap());
        if settings != "matchPartial" {
            assert_eq!(doc.rendered_text(b), holds, "{condition}");
        }
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(doc.rendered_text(p), credit, "{settings} {condition}");
    }
}
