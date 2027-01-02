//! The color of a boxed or collapsible division's heading, for the credit
//! of what is inside it, as the current core's `titleColor`: only a
//! division that aggregates its scores, or a step of a cascade, has any
//! (CORE-REQUESTS row 244); in the viewer's load as in the whole one.

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};

/// The `titleColor` of component `S` once the answer `A`, if any, is
/// submitted.
fn color(source: &str) -> String {
    let colors = [load, load_unpruned].map(|load| {
        let mut doc = load(source).unwrap();
        if let Some(answer) = doc.resolve_path("A") {
            doc.submit(answer);
        }
        let id = doc.resolve_path("S").unwrap().index();
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let flat = serde_json::to_value(view.tree(&doc)).unwrap();
        let props = flat["elements"]
            .as_object()
            .unwrap()
            .values()
            .find(|e| e["id"] == id)
            .unwrap();
        props["properties"]["titleColor"]
            .as_str()
            .unwrap()
            .to_string()
    });
    assert_eq!(colors[0], colors[1], "{source}");
    colors[0].clone()
}

const RIGHT: &str =
    r#"<answer name="A"><mathInput prefill="x"/><award><math>x</math></award></answer>"#;
const HAND: &str = r#"<answer name="A" handGraded><mathInput prefill="x"/></answer>"#;
const PROBLEM: &str = "<problem><p>A problem.</p></problem>";

#[test]
fn a_heading_is_completed_by_the_credit_its_division_tracks() {
    let (gray, green) = ("var(--mainGray)", "var(--lightGreen)");
    for (open, close, content, want) in [
        // One that does not aggregate has none, whatever is inside.
        (r#"<section name="S" boxed>"#, "</section>", PROBLEM, gray),
        (r#"<section name="S" boxed>"#, "</section>", RIGHT, gray),
        (
            r#"<section name="S" collapsible>"#,
            "</section>",
            PROBLEM,
            gray,
        ),
        (r#"<theorem name="S" boxed>"#, "</theorem>", PROBLEM, gray),
        // One that does, its answers', or all with nothing to score.
        (r#"<problem name="S" boxed>"#, "</problem>", RIGHT, green),
        (
            r#"<problem name="S" boxed>"#,
            "</problem>",
            "<p>a</p>",
            green,
        ),
        (
            r#"<problem name="S" boxed>"#,
            "</problem>",
            "<answer>x</answer>",
            gray,
        ),
        (
            r#"<section name="S" boxed aggregateScores>"#,
            "</section>",
            RIGHT,
            green,
        ),
        // A step of a cascade too.
        (
            r#"<cascade><section name="S" boxed>"#,
            "</section></cascade>",
            RIGHT,
            green,
        ),
        // A hand-graded answer's credit waits for its grader where a
        // division around asks for credit.
        (r#"<problem name="S" boxed>"#, "</problem>", HAND, green),
        (
            r#"<section completedColorRequiresCredit><problem name="S" boxed>"#,
            "</problem></section>",
            HAND,
            gray,
        ),
    ] {
        let source = format!("{open}{content}{close}");
        assert_eq!(color(&source), want, "{source}");
    }
}

/// The colors of the heading of `S` in the light theme and the dark one,
/// after `act`, shown under `flags`.
fn heading(
    source: &str,
    flags: DisplayFlags,
    act: impl Fn(&mut cells_core::Document),
) -> [String; 2] {
    let mut doc = load(source).unwrap();
    act(&mut doc);
    let id = doc.resolve_path("S").unwrap().index();
    let mut view = View::new(&doc, flags, Default::default());
    let flat = serde_json::to_value(view.tree(&doc)).unwrap();
    let elements = flat["elements"].as_object().unwrap();
    let sent = elements.values().find(|e| e["id"] == id).unwrap();
    ["titleColor", "titleColorDarkMode"]
        .map(|k| sent["properties"][k].as_str().unwrap().to_string())
}

/// Where correctness is hidden, by the division, around it or by the host,
/// its heading keeps the color it has before any submission, whether the
/// answers are right, wrong or partly right; shown, it follows them.
#[test]
fn a_heading_keeps_its_color_where_correctness_is_hidden() {
    let hidden_by_host = DisplayFlags {
        show_correctness: false,
        ..DisplayFlags::default()
    };
    let submit = |doc: &mut cells_core::Document| {
        let a = doc.resolve_path("A").unwrap();
        doc.submit(a);
    };
    let answers = [
        RIGHT.to_string(),
        RIGHT.replace("<math>x</math>", "<math>y</math>"),
        RIGHT.replace("<award>", r#"<award credit="0.5">"#),
    ];
    for (n, answer) in answers.iter().enumerate() {
        for (open, close) in [
            (r#"<problem name="S" boxed HIDE>"#, "</problem>"),
            (
                r#"<section HIDE><problem name="S" boxed>"#,
                "</problem></section>",
            ),
            (r#"<aside name="S" aggregateScores HIDE>"#, "</aside>"),
            (r#"<proof name="S" aggregateScores HIDE>"#, "</proof>"),
            (
                r#"<section name="S" boxed sectionWideCheckWork HIDE>"#,
                "</section>",
            ),
            (
                r#"<section name="S" boxed completedColorRequiresCredit aggregateScores HIDE>"#,
                "</section>",
            ),
            (
                r#"<cascade><section name="S" boxed inProgressColor="yellow" HIDE>"#,
                "</section></cascade>",
            ),
            (
                r#"<section HIDE><cascade boxAll><section name="S" inProgressColor="yellow">"#,
                "</section></cascade></section>",
            ),
        ] {
            let source = |hide: &str| {
                let open = open.replace("HIDE", hide);
                format!(r#"<section inProgressColor="yellow">{open}{answer}{close}</section>"#)
            };
            let shown = source("");
            let before = heading(&shown, DisplayFlags::default(), |_| ());
            let after = heading(&shown, DisplayFlags::default(), submit);
            assert_eq!(before == after, n == 1, "{shown}");
            assert_eq!(heading(&shown, hidden_by_host, submit), before, "{shown}");
            let hidden = source(r#"showCorrectness="false""#);
            assert_eq!(
                heading(&hidden, DisplayFlags::default(), submit),
                before,
                "{hidden}"
            );
        }
    }
    // One with nothing to score is completed from the start, hidden or not.
    let empty = |hide: &str| format!(r#"<problem name="S" boxed{hide}><p>a</p></problem>"#);
    let nothing = |_: &mut cells_core::Document| ();
    let shown = heading(&empty(""), DisplayFlags::default(), nothing);
    assert_eq!(shown[0], "var(--lightGreen)");
    assert_eq!(heading(&empty(""), hidden_by_host, nothing), shown);
    assert_eq!(
        heading(
            &empty(r#" showCorrectness="false""#),
            DisplayFlags::default(),
            nothing
        ),
        shown
    );
}

/// A division all of whose answers hide their correctness hides its own, as
/// those answers would tell by it; with one that shows it, its own setting
/// decides (answer.show-correctness, #5964).
#[test]
fn a_heading_keeps_its_color_where_every_answer_hides_correctness() {
    let submit = |doc: &mut cells_core::Document| {
        for name in ["A", "B"] {
            let a = doc.resolve_path(name).unwrap();
            doc.submit(a);
        }
    };
    let hide = r#"showCorrectness="false""#;
    for (around, first, second, hidden) in [
        ("", hide, hide, true),
        ("", hide, "", false),
        ("", "", "", false),
        (r#" showCorrectness="true""#, hide, hide, true),
        (
            r#" showCorrectness="false""#,
            r#"showCorrectness="true""#,
            "",
            true,
        ),
    ] {
        let source = format!(
            r#"<problem name="S" boxed{around}>{}<section>{}</section></problem>"#,
            RIGHT.replace("<answer ", &format!("<answer {first} ")),
            RIGHT
                .replace("<answer ", &format!("<answer {second} "))
                .replace(r#""A""#, r#""B""#)
        );
        let [color, _] = heading(&source, DisplayFlags::default(), submit);
        assert_eq!(color == "var(--mainGray)", hidden, "{source}: {color}");
    }
}

/// The color follows as correctness is hidden and shown again.
#[test]
fn a_heading_follows_whether_correctness_is_hidden() {
    let source = format!(
        r#"<booleanInput name="b" prefill="true"/><problem name="S" boxed showCorrectness="$b">{RIGHT}</problem>"#
    );
    let mut doc = load(&source).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    view.tree(&doc);
    let [s, a, b] = ["S", "A", "b"].map(|n| doc.resolve_path(n).unwrap());
    let id = view.id_of(s).unwrap();
    let value = doc.prop_cells(b, "value").unwrap()[0];
    let mut sent = |doc: &mut cells_core::Document, on: Option<f64>| {
        let tick = match on {
            None => doc.submit(a),
            Some(value_now) => doc.request(&[cells_core::Request {
                cell: value,
                value: value_now,
            }]),
        };
        let changes = serde_json::to_value(view.after_tick(doc, &tick)).unwrap();
        changes["elements"][id.to_string()].to_string()
    };
    assert!(sent(&mut doc, None).contains("lightGreen"));
    assert!(sent(&mut doc, Some(0.0)).contains("mainGray"));
    assert!(sent(&mut doc, Some(1.0)).contains("lightGreen"));
}

#[test]
fn a_step_has_the_colors_its_cascade_writes_or_passes_on() {
    for (source, want) in [
        (
            r#"<cascade notStartedColor="orange" completedColor="blue"><section name="S" boxed>§</section></cascade>"#,
            "blue",
        ),
        (
            r#"<section completedColor="gray" inProgressColor="cyan"><cascade><section name="S" boxed>§</section></cascade></section>"#,
            "gray",
        ),
        (
            r#"<section completedColor="gray"><cascade completedColor="blue"><section name="S" boxed completedColor="pink">§</section></cascade></section>"#,
            "pink",
        ),
    ] {
        assert_eq!(color(&source.replace('§', RIGHT)), want, "{source}");
    }
}
