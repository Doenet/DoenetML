//! `triggerWith` naming an input (ADR 0042): the input's commit presses
//! what waits on it, and a commit that changes nothing does not
//! (CORE-REQUESTS row 145).

use cells_core::testing::test_utils::load;

/// An Enter presses what waits on the input once; the blur after it, and
/// the same value entered again, change nothing and press nothing.
#[test]
fn a_commit_that_changes_nothing_does_not_trigger() {
    for input in [r#"<textInput name="ti"/>"#, r#"<mathInput name="ti"/>"#] {
        let src = format!(
            r#"{input}<number name="n">0</number><updateValue triggerWith="$ti" target="$n" newValue="$n+1" type="number"/>"#
        );
        let mut doc = load(&src).unwrap();
        let ti = doc.resolve_path("ti").unwrap();
        let n = doc.resolve_path("n").unwrap();
        let enter = |doc: &mut cells_core::Document, typed: &str| {
            let value = if input.contains("math") {
                doc.parse_math(typed).unwrap()
            } else {
                doc.typed_text(typed)
            };
            doc.act(ti, "updateImmediateValue", &[value]);
            doc.act(ti, "updateValue", &[]);
        };
        enter(&mut doc, "x+1");
        assert_eq!(doc.rendered_text(n), "1", "{input}: an Enter");
        // The blur after the Enter.
        doc.act(ti, "updateValue", &[]);
        assert_eq!(doc.rendered_text(n), "1", "{input}: the blur after it");
        enter(&mut doc, "x+1");
        assert_eq!(doc.rendered_text(n), "1", "{input}: the same entered again");
        enter(&mut doc, "y");
        assert_eq!(doc.rendered_text(n), "2", "{input}: another value");
    }
}

/// What is inside a copy is apart from its original (COPIES-1.1): an act or
/// a click on it presses what waits on it in the copy, and nothing outside
/// (COPIES-1.4).
#[test]
fn an_act_in_a_copy_presses_the_copys_alone() {
    let inside = r#"<number name="a">1</number><mathInput name="i"/>
        <updateValue name="u" triggerWith="$i" target="$a" newValue="$a+1"/>
        <number name="c">1</number><updateValue triggerWith="$u" target="$c" newValue="$c+1"/>
        <graph><point name="p"/></graph><number name="k">1</number>
        <updateValue triggerWhenObjectsClicked="$p" target="$k" newValue="$k+1"/>"#;
    for (tag, copy) in [
        ("group", "copy"),
        ("section", "copy"),
        ("group", "copyWithState"),
        ("module", "copy"),
    ] {
        let src = format!(
            r#"<{tag} name="g">{inside}</{tag}><{tag} name="h" {copy}="$g"/><{tag} name="hh" {copy}="$h"/>"#
        );
        let mut doc = load(&src).unwrap();
        let all = ["g", "h", "hh"];
        let mut expected = [1.0; 3];
        for (i, acted) in all.iter().enumerate() {
            let input = doc.resolve_path(&format!("{acted}.i")).unwrap();
            let typed = doc.parse_math("5").unwrap();
            doc.act(input, "updateImmediateValue", &[typed]);
            doc.act(input, "updateValue", &[]);
            let point = doc.resolve_path(&format!("{acted}.p")).unwrap();
            doc.act(point, "pointClicked", &[]);
            expected[i] = 2.0;
            for (of, want) in all.iter().zip(expected) {
                for n in ["a", "c", "k"] {
                    assert_eq!(
                        doc.value(&format!("{of}.{n}"), "value"),
                        Some(want),
                        "{of}.{n} after {acted}, <{tag} {copy}>"
                    );
                }
            }
        }
    }
}

/// So for one bound to a number: the number it shows, entered again,
/// presses nothing, nor does a blur. An entry the number refuses is one, as
/// in an input bound to a math that refuses it.
#[test]
fn a_number_entered_again_does_not_trigger() {
    let mut doc = load(
        r#"<number name="t">3</number><mathInput name="i">$t</mathInput><number name="n">0</number><updateValue triggerWith="$i" target="$n" newValue="$n+1" type="number"/>"#,
    )
    .unwrap();
    let i = doc.resolve_path("i").unwrap();
    let n = doc.resolve_path("n").unwrap();
    for (typed, presses) in [
        ("3", "0"),
        ("4", "1"),
        ("4", "1"),
        ("x", "2"),
        ("", "3"),
        ("4", "3"),
    ] {
        let edit = doc.parse_math(typed).unwrap();
        doc.act(i, "updateImmediateValue", &[edit]);
        doc.act(i, "updateValue", &[]);
        assert_eq!(doc.rendered_text(n), presses, "{typed:?} entered");
        doc.act(i, "updateValue", &[]);
        assert_eq!(doc.rendered_text(n), presses, "the blur after {typed:?}");
    }
}

/// A chain of buttons, each pressed by the one before, runs whole however
/// long it is, and a loop of them stops (#3016).
#[test]
fn a_long_chain_runs_whole_and_a_loop_stops() {
    let links: String = (1..80)
        .map(|k| {
            format!(
                r#"<updateValue name="u{k}" triggerWith="$u{}" target="$n" newValue="$n+1" type="number"/>"#,
                k - 1
            )
        })
        .collect();
    for (first, wanted) in [("", 80.0), (r#"triggerWith="$u79""#, 81.0)] {
        let src = format!(
            r#"<number name="n">0</number><updateValue name="u0" {first} target="$n" newValue="$n+1" type="number"/>{links}"#
        );
        let mut doc = load(&src).unwrap();
        let (u, n) = (
            doc.resolve_path("u0").unwrap(),
            doc.resolve_path("n").unwrap(),
        );
        doc.act(u, "updateValue", &[]);
        assert_eq!(doc.rendered_text(n), wanted.to_string(), "{first}");
    }
}
