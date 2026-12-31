//! A setting the view reads as the author wrote it (`boxed`,
//! `includeAutoNumber`, a legend's `position`) is on every copy of what
//! writes it (REFERENCES-1.5, ADR 0024): a reference to it, an extend, a
//! copy, and one inside a reference to a group. Each value here is the
//! current core's for the same document.

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

/// Prop `prop` of each element a viewer is sent that has it, by its id.
fn sent(source: &str, prop: &str) -> Vec<Value> {
    let pruned = sent_by(&load(source).unwrap(), prop);
    let whole = sent_by(&load_unpruned(source).unwrap(), prop);
    assert_eq!(pruned, whole, "{prop} of {source}");
    pruned
}

fn sent_by(doc: &cells_core::Document, prop: &str) -> Vec<Value> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(doc);
    let mut found: Vec<(u32, Value)> = root
        .elements
        .iter()
        .filter_map(|(&id, element)| match element {
            Element::Component { properties, .. } => properties.get(prop).map(|v| (id, v.clone())),
            Element::Error { .. } => None,
        })
        .collect();
    found.sort_by_key(|&(id, _)| id);
    found.into_iter().map(|(_, v)| v).collect()
}

/// `prop` as sent for `<tag settings>inside</tag>` and for its copy, made
/// each way a copy is.
fn of_each_copy(tag: &str, settings: &str, inside: &str, prop: &str, want: [Value; 2]) {
    let written = format!("<{tag} name=\"a\" {settings}>{inside}</{tag}>");
    for source in [
        format!("{written}$a"),
        format!("{written}<{tag} extend=\"$a\"/>"),
        format!("{written}<{tag} copy=\"$a\"/>"),
        format!("<group name=\"g\">{written}</group>$g"),
    ] {
        assert_eq!(sent(&source, prop), want, "{prop} of {source}");
    }
}

#[test]
fn a_copy_of_a_section_has_its_settings() {
    let title = "<title>T</title>";
    let [on, none] = [json!(true), json!("")];
    of_each_copy("section", "boxed", title, "boxed", [on.clone(), on.clone()]);
    let numbered = [json!("1. "), json!("2. ")];
    of_each_copy(
        "section",
        "includeAutoNumber",
        title,
        "titlePrefix",
        numbered,
    );
    let named = [json!("Section: "), json!("Section: ")];
    of_each_copy("section", "includeAutoName", title, "titlePrefix", named);
    let blank = [none.clone(), none.clone()];
    of_each_copy(
        "section",
        "noAutoTitle",
        "<p>a</p>",
        "codeNumber",
        blank.clone(),
    );
    of_each_copy(
        "table",
        "suppressTableNameInTitle",
        title,
        "titlePrefix",
        blank,
    );
    of_each_copy(
        "figure",
        "suppressFigureNameInCaption",
        "<caption>c</caption>",
        "suppressFigureNameInCaption",
        [on.clone(), on],
    );
}

/// What a copy writes itself is its own.
#[test]
fn a_copy_says_otherwise() {
    let boxed = |source| sent(source, "boxed");
    assert_eq!(
        boxed(r#"<section name="s" boxed><p>a</p></section><section extend="$s" boxed="false"/>"#),
        [json!(true), json!(false)]
    );
    assert_eq!(
        boxed(r#"<section name="s"><p>a</p></section><section extend="$s" boxed/>"#),
        [json!(false), json!(true)]
    );
}

/// What a graph draws, in a reference to the graph.
#[test]
fn a_copied_graphs_objects_have_their_settings() {
    let graph = |inside: &str| format!("<graph name=\"g\">{inside}</graph>$g");
    let legend = graph(r#"<legend position="lowerLeft"><label>a</label></legend>"#);
    assert_eq!(sent(&legend, "position"), ["lowerleft", "lowerleft"]);
    let point = graph("<point applyStyleToLabel maskLabel><label>P</label></point>");
    for prop in ["applyStyleToLabel", "maskLabel"] {
        assert_eq!(sent(&point, prop), [true, true], "{prop}");
    }
}

/// An input that extends another is described to a screen reader as it is.
#[test]
fn an_extended_input_has_its_description() {
    let input = r#"<mathInput name="m"><shortDescription>D</shortDescription></mathInput>"#;
    let described = |copy: &str| sent(&format!("{input}{copy}"), "shortDescription");
    assert_eq!(described(r#"<mathInput extend="$m"/>"#), ["D", "D"]);
    assert_eq!(described(r#"<mathInput copy="$m"/>"#), ["D", "D"]);
    assert_eq!(
        described(r#"<mathInput extend="$m"><shortDescription>E</shortDescription></mathInput>"#),
        ["D", "E"]
    );
}

/// An answer's short description names the input it makes, and an extend's
/// or a copy's own comes before the source's (COPIES-1.11).
#[test]
fn a_copy_of_an_answer_is_named_by_its_own_short_description() {
    let d = |t: &str| format!("<shortDescription>{t}</shortDescription>");
    let source = format!(
        r#"<answer name="a">{}x</answer><answer extend="$a">{}</answer>
           <answer copy="$a">{}</answer><answer extend="$a"/>"#,
        d("A"),
        d("B"),
        d("C"),
    );
    assert_eq!(
        sent(&source, "shortDescription"),
        ["A", "A", "B", "B", "C", "C", "A", "A"].map(|t| json!(t))
    );
}

/// A setting written with a reference is followed as it changes, on the
/// element and on its copies, in a viewer's pruned load too; one a copy
/// writes comes before its source's.
#[test]
fn a_setting_given_by_a_reference_is_followed() {
    let follows = |inside: &str, prop: &str, off: Value, on: Value| {
        let source = format!(r#"<booleanInput name="b"/>{inside}"#);
        for load in [load, load_unpruned] {
            let mut doc = load(&source).unwrap();
            let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
            view.tree(&doc);
            let b = doc
                .prop_cells(doc.resolve_path("b").unwrap(), "value")
                .unwrap()[0];
            for (value, want) in [(1.0, &on), (0.0, &off)] {
                doc.request(&[cells_core::Request { cell: b, value }]);
                assert_eq!(&json!(sent_by(&doc, prop)), want, "{prop} of {source}");
            }
        }
    };
    let title = "<title>T</title>";
    follows(
        &format!(r#"<section name="s" boxed="$b">{title}</section>$s"#),
        "boxed",
        json!([false, false]),
        json!([true, true]),
    );
    follows(
        &format!(r#"<section name="s" boxed>{title}</section><section extend="$s" boxed="$b"/>"#),
        "boxed",
        json!([true, false]),
        json!([true, true]),
    );
    follows(
        &format!(r#"<section includeAutoNumber="$b">{title}</section>"#),
        "titlePrefix",
        json!([""]),
        json!(["1. "]),
    );
    follows(
        r#"<graph><number name="n" draggable="$b">3</number></graph>"#,
        "draggable",
        json!([false]),
        json!([true]),
    );
}

/// The elements a change of a setting's reference describes again are
/// those that show it.
#[test]
fn a_change_of_a_settings_reference_describes_what_reads_it() {
    let mut doc =
        load(r#"<booleanInput name="b"/><section boxed="$b"><title>T</title></section>"#).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    view.tree(&doc);
    let b = doc
        .prop_cells(doc.resolve_path("b").unwrap(), "value")
        .unwrap()[0];
    let outcome = doc.request(&[cells_core::Request {
        cell: b,
        value: 1.0,
    }]);
    let updates = view.after_tick(&doc, &outcome);
    assert!(format!("{updates:?}").contains("boxed"), "{updates:?}");
}

/// The codes of what `doc` reports of its settings, accessibility aside.
fn errors(doc: &cells_core::Document) -> Vec<String> {
    (doc.diagnostics().iter().map(|d| d.code.to_string()))
        .filter(|code| !code.starts_with("doenet-a"))
        .collect()
}

/// A label, a check-work button's label and a size written with a
/// reference are what it names.
#[test]
fn a_text_setting_follows_the_text_it_names() {
    let source = r#"<textInput name="t" prefill="Go"/>
        <booleanInput name="b" prefill="true"/>
        <answer name="a" submitLabel="$t">1</answer>
        <section aggregateScores sectionWideCheckWork submitLabel="$t">
          <title>S</title><answer>1</answer>
        </section>
        <textInput name="w" prefill="200px"/><slider width="$w"/>
        <mathInput name="Speed" labelIsName="$b"/>"#;
    for load in [load, load_unpruned] {
        let doc = load(source).unwrap();
        assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
        let labels = sent_by(&doc, "submitLabel");
        let go = labels.iter().filter(|&l| l == "Go").count();
        assert_eq!(go, 2, "{labels:?}");
        let widths = sent_by(&doc, "width");
        assert!(
            widths.contains(&json!({"isAbsolute": true, "size": 200.0})),
            "{widths:?}"
        );
        let labels = sent_by(&doc, "label");
        assert!(labels.contains(&json!("Speed")), "{labels:?}");
    }
}

/// The least width of a matrix or fraction input's boxes follows a
/// reference, a size, 20px where it reads none (#5192); a prop a reference
/// reads, in its normal form.
#[test]
fn the_least_width_of_a_box_follows_a_reference() {
    for (written, want) in [("40", 40.0), ("40.4", 40.4), ("-3", 20.0), ("x", 20.0)] {
        for input in [
            r#"<matrixInput name="i" numColumns="2" minComponentWidth="$m"/>"#,
            r#"<math name="v">(1,2)</math><matrixInput bindValueTo="$v" minComponentWidth="$m"/>"#,
            r#"<fractionInput name="i" minComponentWidth="$m"/>"#,
        ] {
            let source = format!(r#"<math name="m">{written}</math>{input}"#);
            let doc = load(&source).unwrap();
            assert!(errors(&doc).is_empty(), "{source}: {:?}", errors(&doc));
            assert_eq!(
                sent(&source, "minComponentWidth"),
                [json!(want)],
                "{source}"
            );
        }
    }
    let read = load(
        r#"<fractionInput name="i" minComponentWidth="120"/><p name="p">$i.minComponentWidth</p>"#,
    )
    .unwrap();
    assert!(errors(&read).is_empty(), "{:?}", errors(&read));
    assert_eq!(read.rendered_text(read.resolve_path("p").unwrap()), "120px");
}

/// What a renderer alone draws by follows a reference, on the element and
/// on every copy of it, though no reference reads it: a text its text with
/// what is written around it, a number as it shows.
#[test]
fn what_is_drawn_follows_a_reference() {
    let values = r#"<text name="t">a</text><number name="n">2</number><boolean name="b">true</boolean><list name="l" type="number">1 3</list>"#;
    let choice = "<choice>x</choice>";
    let caption = "<caption>c</caption>";
    for (tag, setting, inside, prop, want) in [
        (
            "choiceInput",
            r#"inline placeHolder="$t""#,
            choice,
            "placeHolder",
            json!("a"),
        ),
        (
            "choiceInput",
            r#"inline placeHolder="Pick $t of $n""#,
            choice,
            "placeHolder",
            json!("Pick a of 2"),
        ),
        ("ol", r#"marker="$t""#, "<li>x</li>", "marker", json!("a")),
        ("ol", r#"marker="$n""#, "<li>x</li>", "marker", json!("2")),
        ("ol", r#"level="$n""#, "<li>x</li>", "level", json!(2)),
        ("ul", r#"level="$n""#, "<li>x</li>", "level", json!(2)),
        (
            "section",
            r#"level="$n""#,
            "<p>x</p>",
            "divisionDepth",
            json!(2),
        ),
        (
            "aside",
            r#"level="$n""#,
            "<p>x</p>",
            "divisionDepth",
            json!(2),
        ),
        (
            "figure",
            r#"suppressFigureNameInCaption="$b""#,
            caption,
            "suppressFigureNameInCaption",
            json!(true),
        ),
        (
            "table",
            r#"suppressTableNameInTitle="$b""#,
            "<title>t</title>",
            "titlePrefix",
            json!(""),
        ),
        (
            "spreadsheet",
            r#"hiddenRows="$l""#,
            "",
            "hiddenRows",
            json!([1.0, 3.0]),
        ),
        (
            "spreadsheet",
            r#"hiddenColumns="1 $n""#,
            "",
            "hiddenColumns",
            json!([1.0, 2.0]),
        ),
    ] {
        let written = format!("{values}<{tag} name=\"a\" {setting}>{inside}</{tag}>");
        // A reference to an input shows what it holds.
        let shown = match tag {
            "choiceInput" => format!("{written}<{tag} extend=\"$a\"/>"),
            _ => format!("{written}$a"),
        };
        for source in [
            shown,
            format!("{written}<{tag} extend=\"$a\"/>"),
            format!("{written}<{tag} copy=\"$a\"/>"),
        ] {
            assert_eq!(errors(&load(&source).unwrap()), [""; 0], "{source}");
            let sent: Vec<Value> = sent(&source, prop);
            assert_eq!(sent, [want.clone(), want.clone()], "{prop} of {source}");
        }
    }
    let button = format!(r#"{values}<ref name="a" to="https://x.y" createButton="$b">x</ref>"#);
    assert_eq!(sent(&button, "createButton"), [json!(true)]);
    let steps = format!(r#"{values}<cascade boxAll="$b"><section><p>x</p></section></cascade>"#);
    assert_eq!(sent(&steps, "boxed"), [json!(true)]);
    // The original in no page that is drawn.
    let setup = format!(
        r#"{values}<setup><ol name="a" marker="$t"><li>x</li></ol></setup><ol extend="$a"/>"#
    );
    assert_eq!(sent(&setup, "marker"), [json!("a")]);
    for read in [
        r#"<ol name="a" marker="$t"><li>x</li></ol><p>$a.marker</p>"#,
        r#"<choiceInput name="a" placeHolder="$t"/><p>$a.placeHolder</p>"#,
    ] {
        let doc = load(&format!("{values}{read}")).unwrap();
        assert_eq!(errors(&doc), ["doenet-e0106"], "{read}");
    }
}

/// A paginator's buttons say what a reference gives, and so does a
/// reference to one.
#[test]
fn a_paginators_labels_follow_a_reference() {
    let source = r#"<text name="t">Back</text><paginator name="p"><p>a</p></paginator>
        <paginatorControls name="c" paginator="$p" previousLabel="$t" nextLabel="Go $t"/><p>$c.nextLabel</p>"#;
    let doc = load(source).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    assert_eq!(sent(source, "previousLabel"), [json!("Back")]);
    assert_eq!(sent(source, "nextLabel"), [json!("Go Back")]);
}

/// A setting only the renderer reads has no value a reference can give:
/// an error at it, the element drawn without it; one that decides how
/// the element is made is an error in its place.
#[test]
fn a_setting_read_as_written_refuses_a_reference() {
    let b = r#"<booleanInput name="b"/><textInput name="t"/>"#;
    for element in [
        r#"<graph renderer="$t"><shortDescription>g</shortDescription></graph>"#,
        r#"<answer inline="$b"><choice credit="1">a</choice></answer>"#,
    ] {
        let doc = load(&format!("{b}{element}")).unwrap();
        assert_eq!(errors(&doc), ["doenet-e0090"], "{element}");
    }
}
