//! A `<collect>` written as a copy or an extend of another, with no
//! `componentType` of its own, collects as that one does, from what its
//! `from` names where it stands (REFERENCES-1.9, COPIES-1.3, #4755).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn codes(doc: &cells_core::Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_copy_or_an_extend_of_a_collect_gathers_what_it_gathers_where_it_stands() {
    let doc = load(
        r#"<section name="A"><number name="n">1</number><group name="g"><group name="h"><text>c $n</text><text>d</text></group><collect name="x" componentType="text" from="$h"/></group></section>
        <section name="B"><number name="n">2</number><group name="gB" extend="$A.g"/></section>
        <p name="p"><collect copy="$B.gB.x"/>|<collect copy="$A.g.x"/>|<collect copy="$B.gB.x" maxNumber="1"/>|<collect extend="$A.g.x"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "c 1, d|c 1, d|c 1|c 1, d");
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
}

#[test]
fn a_copy_of_a_collect_follows_what_it_collects_as_that_grows() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="2"/>
        <group name="h"><repeatForSequence length="$k" valueName="v"><text>t$v</text></repeatForSequence></group>
        <collect name="x" componentType="text" from="$h"/>
        <p name="p"><collect copy="$x"/>|<collect extend="$x"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "t1, t2|t1, t2");
    type_into(&mut doc, "k", "3");
    assert_eq!(text(&doc, "p"), "t1, t2, t3|t1, t2, t3");
    type_into(&mut doc, "k", "0");
    assert_eq!(text(&doc, "p"), "|");
}

#[test]
fn an_input_collected_through_a_copy_is_the_one_collected() {
    let mut doc = load(
        r#"<section name="s"><mathInput name="i"/></section>
        <collect name="col" componentType="mathInput" from="$s"/>
        <p name="p"><collect copy="$col" name="c"/>|<collect extend="$col" name="e"/></p>
        <p name="q">$i</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "c[1]", "x+1");
    assert_eq!(text(&doc, "q"), "x + 1");
    type_into(&mut doc, "e[1]", "y");
    assert_eq!(text(&doc, "q"), "y");
}

#[test]
fn a_copy_of_a_paragraph_holding_an_extend_of_a_collect_keeps_its_referent() {
    let doc = load(
        r#"<section name="A"><number name="n">1</number><group name="g"><text>c $n</text></group><collect name="c" componentType="text" from="$g"/></section>
        <section name="B"><number name="n">2</number><p name="pc"><collect name="c" extend="$A.c"/></p></section>
        <section name="D"><number name="n">4</number><p name="qc" copy="$B.pc"/><p name="p"><collect copy="$B.c"/></p></section>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "B.pc"), "c 1");
    assert_eq!(text(&doc, "D.qc"), "c 1");
    assert_eq!(text(&doc, "D.p"), "c 1");
}

#[test]
fn what_an_extend_of_a_collect_writes_that_decides_what_it_gathers_is_an_error() {
    for (body, code) in [
        (r#"<collect extend="$k" from="$h"/>"#, "doenet-e0056"),
        (r#"<collect extend="$k" maxNumber="1"/>"#, "doenet-e0056"),
        (
            r#"<collect extend="$k"><text>e</text></collect>"#,
            "doenet-e0057",
        ),
    ] {
        let doc = load(&format!(
            r#"<group name="g"><text>a</text><text>b</text></group><group name="h"><text>c</text></group>
            <collect name="k" componentType="text" from="$g"/><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(codes(&doc), [code], "{body}");
    }
}
