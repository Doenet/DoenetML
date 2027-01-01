//! A repeat whose iterations each hold a conditional with no else has the
//! items its iterations show, wherever it is read as values (VALUES-1.7,
//! CHOICES-1.8, #5955): `<sum>$r</sum>` was refused, and a list of it
//! counted what was not shown.

mod common;
use cells_core::testing::test_utils::load;

const REPEAT: &str = r#"<mathInput name="n" prefill="1"/><repeat name="r" for="1 2 3" valueName="v"><conditionalContent><case condition="$v>$n"><number>$v</number></case></conditionalContent></repeat><list name="l">$r</list>"#;

/// What `p` holding `content` shows at load and once `n` is 2, then 3.
fn shown(content: &str) -> Vec<String> {
    let mut doc = load(&format!(r#"{REPEAT}<p name="p">{content}</p>"#)).unwrap();
    let p = doc.resolve_path("p").unwrap();
    let mut out = vec![doc.rendered_text(p)];
    for n in [2.0, 3.0] {
        common::set(&mut doc, "n", "value", n);
        out.push(doc.rendered_text(p));
    }
    out
}

#[test]
fn what_is_computed_of_it_is_of_what_shows() {
    for (content, want) in [
        ("<sum>$r</sum>", ["5", "3", "0"]),
        ("<sum>$r 9</sum>", ["14", "12", "9"]),
        ("<mean>$r</mean>", ["2.5", "3", "＿"]),
        ("<count>$r</count>", ["2", "1", "0"]),
        ("<sort>$r 0</sort>", ["0, 2, 3", "0, 3", "0"]),
        ("<cumulativeSum>$r</cumulativeSum>", ["2, 5", "3", ""]),
    ] {
        assert_eq!(shown(content), want, "{content}");
    }
}

#[test]
fn a_list_of_it_has_the_items_shown() {
    for (content, want) in [
        ("$l", ["2, 3", "3", ""]),
        ("$l.numItems", ["2", "1", "0"]),
        ("$l[1]", ["2", "3", "＿"]),
        ("<list>$r 9</list>", ["2, 3, 9", "3, 9", "9"]),
        ("<list>9 $r</list>", ["9, 2, 3", "9, 3", "9"]),
    ] {
        assert_eq!(shown(content), want, "{content}");
    }
}

#[test]
fn an_iteration_is_an_item_only_while_it_shows_one() {
    for (content, want) in [
        ("<list>$r[1] 5</list>", ["5", "5", "5"]),
        ("<list>$r[2] 5</list>", ["2, 5", "5", "5"]),
        ("<list>$r[2]</list>", ["2", "", ""]),
        ("<sum>$r[1] $r[2] $r[3]</sum>", ["5", "3", "0"]),
        ("<math>$r[2]+1</math>", ["2 + 1", "＿ + 1", "＿ + 1"]),
    ] {
        assert_eq!(shown(content), want, "{content}");
    }
}

#[test]
fn a_list_of_its_texts_is_refused() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><conditionalContent><case condition="$v>1"><text>a</text></case></conditionalContent></repeat><p name="p"><list>$r</list></p>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"));
}

/// A sequence that is all an iteration holds is one blank where the index
/// that picks it is past the end (#3794, #3811).
#[test]
fn a_sequence_picked_past_the_end_is_a_blank() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><setup><repeat name="r" for="1 2" valueName="v"><sequence from="$v" to="3"/></repeat></setup><p name="p">$r[$n]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    for (n, want) in [(5.0, "＿"), (2.0, "2, 3"), (1.0, "1, 2, 3")] {
        common::set(&mut doc, "n", "value", n);
        assert_eq!(doc.rendered_text(p), want);
    }
}

/// A paragraph of an iteration a reader's count may leave out has the info
/// a value of one has, from the load (#5180).
#[test]
fn a_paragraph_of_an_iteration_that_may_go_has_an_info() {
    let doc = load(
        r#"<mathInput name="n" prefill="3"/><repeatForSequence name="r" to="$n" valueName="v"><p name="q">$v</p></repeatForSequence><div>$r[2].q|$r[5].q</div>"#,
    )
    .unwrap();
    let infos = (doc.diagnostics().iter()).filter(|d| d.code == "doenet-i0054");
    assert_eq!(infos.count(), 2);
}
