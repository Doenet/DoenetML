//! DIAGNOSTICS-2.4 (#5130): a cycle is an error at the reference that
//! closes it, where the author can fix it, not at the whole tag: one
//! written inside an element in the tag (`<text name="t"><em>$t</em>`),
//! a container's setting that reads what it holds, which takes the
//! setting back (`<p fixed="$b.fixed"><number name="b"/></p>`).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// The source text each cycle error marks.
fn marked(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut out: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error && d.code == "doenet-e0005")
        .map(|d| d.message.clone())
        .collect();
    out.sort();
    out
}

fn at(message: &str) -> &str {
    message
        .split_once("(at `")
        .map_or("", |(_, rest)| rest.trim_end_matches("`)"))
}

#[test]
fn a_reference_inside_an_element_in_the_tag_is_marked() {
    let found = marked(r#"<text name="t"><em>$t</em></text><p>end</p>"#);
    assert_eq!(found.iter().map(|m| at(m)).collect::<Vec<_>>(), ["$t"]);
}

#[test]
fn a_containers_setting_that_reads_what_it_holds_is_marked() {
    let found = marked(
        r#"<p fixed="$b.fixed"><number name="b">1</number></p>
<graph fixLocation="$d.fixLocation"><point name="d">(1,2)</point></graph>
<group hide="$f.hidden"><number name="f">1</number></group>
<setup hide="$n.hidden"><number name="n">1</number></setup>
<p>end</p>"#,
    );
    let mut marks: Vec<&str> = found.iter().map(|m| at(m)).collect();
    marks.sort();
    assert_eq!(
        marks,
        ["$b.fixed", "$d.fixLocation", "$f.hidden", "$n.hidden"]
    );
}

#[test]
fn an_index_into_a_repeat_in_its_template_in_a_case_is_marked() {
    let found = marked(
        r#"<booleanInput name="b"/><conditionalContent condition="$b"><repeat name="r" for="1 2" valueName="v"><math>$v+$r[1]</math></repeat></conditionalContent><p>end</p>"#,
    );
    assert_eq!(found.iter().map(|m| at(m)).collect::<Vec<_>>(), ["$r[1]"]);
}

#[test]
fn an_index_alone_into_a_repeat_of_two_in_its_template_is_marked() {
    let found = marked(
        r#"<repeat name="r2" for="1 2" valueName="v"><math name="m">$v</math><math>$r2[2]</math></repeat>
<repeat name="r3" for="1 2" valueName="v"><math name="m">$v</math><math>$r3[2].m</math></repeat><p>end</p>"#,
    );
    assert_eq!(found.iter().map(|m| at(m)).collect::<Vec<_>>(), ["$r2[2]"]);
}
