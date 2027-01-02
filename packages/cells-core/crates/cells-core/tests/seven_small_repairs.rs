//! Repairs of things the spec's cases found, each named by its issue.
use cells_core::testing::test_utils::load;
mod common;
use common::{set, text, type_into};

fn codes(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a") && !c.starts_with("doenet-i"))
        .collect()
}

/// A list of a sequence holds up to a thousand entries, as it grows (#5983).
#[test]
fn a_list_of_a_sequence_grows_past_what_a_sort_reads() {
    let mut doc = load(
        r#"<mathInput name="n">60</mathInput><setup><function name="f">x+1</function>
        <list name="L" type="number"><sequence from="1" to="$n"/></list>
        <functionIterates name="it" function="$f" initialValue="0" numIterates="$n"/>
        <list name="M" type="number">$it.iterates</list></setup>
        <p name="p"><count>$L</count>|<sum>$L</sum>|<count>$M</count>|<max>$M</max></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "60|1830|60|60");
    set(&mut doc, "n", "value", 360.0);
    assert_eq!(text(&doc, "p"), "360|64980|360|360");
    set(&mut doc, "n", "value", 12.0);
    assert_eq!(text(&doc, "p"), "12|78|12|12");
}

/// A sequence of one value between two is the first (#5989).
#[test]
fn a_sequence_of_length_one_is_its_first_value() {
    let doc = load(
        r#"<p name="p"><sequence from="1" to="9" length="1"/>|<selectFromSequence from="1" to="9" length="1"/>|<sequence type="letters" from="b" to="k" length="1"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1|1|b");
    assert_eq!(codes(&doc), [] as [&str; 0]);
}

/// A name two sections hold is the nearest one's (#6017).
#[test]
fn a_described_source_is_the_one_the_reference_names() {
    let doc = load(
        r#"<section><graph name="g"><shortDescription>A</shortDescription></graph></section>
        <section><graph name="g"><shortDescription>B</shortDescription></graph><graph name="h" extend="$g"/></section>"#,
    )
    .unwrap();
    assert!(!doc.diagnostics().iter().any(|d| d.code == "doenet-a0001"));
}

/// A weight may read its section's number, and no value the select's pick
/// changes (#5990).
#[test]
fn a_weight_reads_the_number_of_its_section() {
    let of = |weight: &str| {
        load(&format!(
            r#"<section name="s"><p name="p"><select><option selectWeight="$s.{weight}">a<number name="q">1</number></option></select></p></section>"#
        ))
        .unwrap()
    };
    let doc = of("ownNumber");
    assert_eq!(text(&doc, "p"), "a1");
    assert_eq!(codes(&doc), [] as [&str; 0]);
    assert!(codes(&of("q")).contains(&"doenet-e0005"));
}

/// What is written to an abs is its content: 0 for a negative number, and an
/// expression inside the bars, whatever it held (#5994, #5995).
#[test]
fn an_abs_takes_an_expression_as_its_content() {
    let mut doc = load(
        r#"<setup><math name="m">-3</math><abs name="a">$m</abs><abs name="c">x</abs></setup>
        <mathInput name="i">$a</mathInput><mathInput name="h">$c</mathInput><p name="p">$a, $m; $c</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3, -3; |x|");
    for (input, typed, shows) in [
        ("i", "x", "|x|, x; |x|"),
        ("i", "-1", "0, 0; |x|"),
        ("i", "|y|", "|y|, y; |x|"),
        ("h", "-1", "|y|, y; 0"),
        ("h", "-z", "|y|, y; |-z|"),
    ] {
        type_into(&mut doc, input, typed);
        assert_eq!(text(&doc, "p"), shows, "{typed} typed in {input}");
    }
}

/// A tag nothing uses where it is, is told of once, with the parent a
/// repeat is in (#5991).
#[test]
fn a_misplaced_tag_is_told_of_once() {
    let doc = load(
        r#"<spreadsheet><constrainToGrid/></spreadsheet><tabular><row><cell>a</cell></row><constrainToGrid/></tabular>
        <section><repeat for="1"><constrainToGrid/></repeat></section>"#,
    )
    .unwrap();
    let parents: Vec<&str> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0107")
        .map(|d| d.message.split('`').nth(1).unwrap_or(""))
        .collect();
    assert_eq!(parents, ["<spreadsheet>", "<tabular>", "<section>"]);
}

/// A copy's or an extend's graph has its source's axis labels, its own in
/// their place (#6003).
#[test]
fn a_copied_graph_has_its_sources_axis_labels() {
    let doc = load(
        r#"<setup><graph name="g"><xLabel>flips</xLabel><yLabel>heads</yLabel></graph></setup>
        <graph name="e" extend="$g"/><graph name="c" copy="$g"/><graph name="o" extend="$g"><xLabel>own</xLabel></graph>
        <p name="p">$e.xLabel $e.yLabel $c.xLabel $c.yLabel $o.xLabel $o.yLabel</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "flips heads flips heads own heads");
}
