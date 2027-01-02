//! A write to a `styleNumber` (ADR 0126): it changes the style of what
//! writes the number and of all that takes it, or, written nowhere, of the
//! component itself. Each result is the current core's.

use cells_core::testing::test_utils::{load, load_unpruned};

/// The style numbers `names` have once `target`'s is set to 2.
fn after(source: &str, target: &str, names: &[&str]) -> Vec<f64> {
    let shown: String = names
        .iter()
        .map(|n| format!("<number name=\"of_{n}\">${n}.styleNumber</number>"))
        .collect();
    let source = format!(
        "{source}<updateValue name=\"set\" target=\"${target}.styleNumber\" newValue=\"2\"/>{shown}"
    );
    let [pruned, whole] = [load(&source), load_unpruned(&source)].map(|doc| {
        let mut doc = doc.unwrap();
        let set = doc.resolve_path("set").unwrap();
        doc.act(set, "updateValue", &[]);
        names
            .iter()
            .map(|n| {
                let c = doc.resolve_path(n).unwrap();
                let shown = doc.value(&format!("of_{n}"), "value").unwrap();
                assert_eq!(
                    doc.style_number(c).0,
                    shown,
                    "drawn as told: {n} of {source}"
                );
                shown
            })
            .collect::<Vec<f64>>()
    });
    assert_eq!(pruned, whole, "{source}");
    pruned
}

#[test]
fn a_write_changes_a_components_style() {
    for circle in [
        "<circle name=\"c\" styleNumber=\"3\"/>",
        "<circle name=\"c\"/>",
    ] {
        assert_eq!(
            after(&format!("<graph>{circle}</graph>"), "c", &["c"]),
            [2.0]
        );
    }
    assert_eq!(after("<text name=\"c\">x</text>", "c", &["c"]), [2.0]);
}

#[test]
fn what_takes_a_style_from_around_it_follows_a_write() {
    for graph in ["<graph name=\"g\" styleNumber=\"3\">", "<graph name=\"g\">"] {
        let source =
            format!("{graph}<circle name=\"c\"/><point name=\"p\" styleNumber=\"4\"/></graph>");
        assert_eq!(after(&source, "g", &["g", "c", "p"]), [2.0, 2.0, 4.0]);
    }
    // A write to what one takes from the graph is its own from then on
    // (INHERITANCE-1.5, ACTIONS-1.2, #4819): the graph and the rest keep
    // theirs.
    let within =
        "<graph name=\"g\" styleNumber=\"3\"><circle name=\"c\"/><point name=\"p\"/></graph>";
    assert_eq!(after(within, "c", &["g", "c", "p"]), [3.0, 2.0, 3.0]);
}

#[test]
fn an_extend_shares_its_sources_style_and_a_copy_has_its_own() {
    for circle in [
        "<circle name=\"c\" styleNumber=\"3\"/>",
        "<circle name=\"c\"/>",
    ] {
        let extend = format!("<graph>{circle}<circle name=\"d\" extend=\"$c\"/></graph>");
        assert_eq!(after(&extend, "c", &["c", "d"]), [2.0; 2]);
        assert_eq!(after(&extend, "d", &["c", "d"]), [2.0; 2]);
    }
    let copy =
        "<graph><circle name=\"c\" styleNumber=\"3\"/><circle name=\"d\" copy=\"$c\"/></graph>";
    assert_eq!(after(copy, "c", &["c", "d"]), [2.0, 3.0]);
    assert_eq!(after(copy, "d", &["c", "d"]), [3.0, 2.0]);
}

/// Its style is no part of where it is: `fixLocation` holds the one and not
/// the other, and `fixed` both (INHERITANCE-1.1, 1.2).
#[test]
fn an_object_held_in_place_changes_style() {
    for style in ["", "styleNumber=\"3\"", "styleNumber=\"$n\""] {
        let graph = |held: &str| {
            format!(
                "<number name=\"n\">3</number><graph><circle name=\"c\" {style} {held}/></graph>"
            )
        };
        assert_eq!(after(&graph("fixLocation"), "c", &["c"]), [2.0]);
        let kept = if style.is_empty() { 1.0 } else { 3.0 };
        assert_eq!(after(&graph("fixed"), "c", &["c"]), [kept]);
    }
}

/// An extend takes no style its source gets from where it sits
/// (INHERITANCE-1.5), so a write there doesn't reach it.
#[test]
fn a_write_to_a_container_stays_in_it() {
    let source = "<graph name=\"g\" styleNumber=\"5\"><point name=\"p\"/></graph><graph><point name=\"q\" extend=\"$p\"/></graph>";
    assert_eq!(after(source, "g", &["g", "p", "q"]), [2.0, 2.0, 1.0]);
}

/// A 0 written on a graphical object is no style of it (INHERITANCE-1.5):
/// it is read, and changed, as if it wrote none.
#[test]
fn a_zero_on_a_graphical_object_is_as_none_written() {
    let source = "<graph styleNumber=\"5\"><point name=\"p\" styleNumber=\"0\"/></graph><graph styleNumber=\"3\"><point name=\"q\" extend=\"$p\"/></graph>";
    assert_eq!(
        load(source)
            .unwrap()
            .style_number(load(source).unwrap().resolve_path("q").unwrap())
            .0,
        3.0
    );
    assert_eq!(
        after(source, "p", &["p", "q"]),
        after(&source.replace(" styleNumber=\"0\"", ""), "p", &["p", "q"])
    );
}

#[test]
fn each_iteration_has_its_own() {
    let source = r#"<graph><repeat name="r" for="1 2" valueName="k"><point name="c" styleNumber="3">($k,1)</point></repeat></graph>
        <updateValue name="set" target="$r[1].c.styleNumber" newValue="2"/>
        <number name="a">$r[1].c.styleNumber</number><number name="b">$r[2].c.styleNumber</number>"#;
    let mut doc = load(source).unwrap();
    let set = doc.resolve_path("set").unwrap();
    doc.act(set, "updateValue", &[]);
    let value = |n: &str| doc.value(n, "value").unwrap();
    assert_eq!([value("a"), value("b")], [2.0, 3.0]);
}

/// An extend made whole from its referent (a `<math>`'s, a
/// `<sequence>`'s) keeps a style number it writes as its own, which the
/// referent doesn't share: it reads as written, not as the referent's.
#[test]
fn a_whole_extend_keeps_the_style_it_writes() {
    for (source, names, want) in [
        (
            r#"<math name="m">x</math><math extend="$m" name="m2" styleNumber="2"/>"#,
            ["m", "m2"],
            [0.0, 2.0],
        ),
        (
            r#"<math name="m" styleNumber="3">x</math><math extend="$m" name="m2" styleNumber="2"/>"#,
            ["m", "m2"],
            [3.0, 2.0],
        ),
        (
            r#"<sequence name="m" from="1" to="3"/><sequence extend="$m" name="m2" styleNumber="2"/>"#,
            ["m", "m2"],
            [0.0, 2.0],
        ),
    ] {
        let shown: String = names
            .iter()
            .map(|n| format!("<number name=\"of_{n}\">${n}.styleNumber</number>"))
            .collect();
        let source = format!("{source}{shown}");
        let doc = load(&source).unwrap();
        for (n, want) in names.iter().zip(want) {
            let c = doc.resolve_path(n).unwrap();
            assert_eq!(doc.style_number(c).0, want, "{n} of {source}");
            assert_eq!(
                doc.value(&format!("of_{n}"), "value").unwrap(),
                want,
                "{n} of {source}"
            );
        }
    }
}
