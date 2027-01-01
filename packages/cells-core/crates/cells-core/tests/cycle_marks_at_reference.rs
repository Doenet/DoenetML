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

#[test]
fn a_collect_that_gathers_what_shows_it_is_marked_at_each_reference_on_the_loop() {
    let found = marked(
        r#"<section name="w1"><p>A<collect from="$w2" componentType="p"/></p></section><section name="w2"><p>B<collect from="$w1" componentType="p"/></p></section>
<div name="q">Q<point>(1,2)<label>$c</label></point></div><collect name="c" from="$w" componentType="div"/><section name="w"><div>$q</div></section>
<div name="q1">Q<point>(1,2)<label>$c1</label></point></div><repeat name="r" for="1 2"><div>$q1</div></repeat><collect name="c1" from="$r[1]" componentType="div"/>
<div name="q3">Q<point>(1,2)<label>$c3</label></point></div><group name="g3"><div>$q3</div></group><section name="w3">$g3</section><collect name="c3" from="$w3" componentType="div"/>
<p>end</p>"#,
    );
    let mut marks: Vec<&str> = found.iter().map(|m| at(m)).collect();
    marks.sort();
    assert_eq!(
        marks,
        [
            "$c", "$c1", "$c3", "$g3", "$q", "$q1", "$q3", "$r[1]", "$w", "$w1", "$w2", "$w3"
        ]
    );
}

#[test]
fn a_setting_reading_its_own_inside_a_container_whose_setting_does_is_marked_too() {
    let found = marked(
        r#"<group name="g" fixed="$g.fixed"><number name="h" fixed="$h.fixed">1</number></group>
<group name="i" hide="$i.hidden"><number name="j" hide="$j.hidden">1</number></group><p>end</p>"#,
    );
    assert_eq!(
        found,
        [
            "Circular dependency involving component 'g.fixed'. (at `$g.fixed`)",
            "Circular dependency involving component 'h.fixed'. (at `$h.fixed`)",
            "Circular dependency involving component 'i.hide'. (at `$i.hidden`)",
            "Circular dependency involving component 'j.hide'. (at `$j.hidden`)",
        ]
    );
}

/// So it is where a reference on the way is refused for what it is: an index
/// into the collect or its extend, or one a `<text>` can't show (#5547).
#[test]
fn a_collect_read_by_a_refused_reference_is_an_error_at_each_on_the_loop() {
    let errors = |src: &str| {
        let doc = load(src).unwrap();
        let mut at: Vec<String> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.message.clone())
            .collect();
        at.sort();
        at
    };
    let all = |src: &str, marks: &[&str]| {
        let found = errors(src);
        assert_eq!(found.len(), marks.len(), "{found:?}");
        for m in marks {
            assert!(found.iter().any(|e| e.contains(m)), "{m}: {found:?}");
        }
    };
    all(
        r#"<div name="q">Q<point>(1,2)<label>$c[1]</label></point></div><collect name="c" from="$w" componentType="div"/><section name="w"><div>$q</div></section>"#,
        &["$c[1]", "$w", "$q"],
    );
    all(
        r#"<div name="q">Q<point>(1,2)<label>$c</label></point></div><section name="v"><div>$q</div></section><section name="w"><collect from="$v" componentType="div"/></section><collect name="c" from="$w" componentType="div"/>"#,
        &["$c", "$w", "$v", "$q"],
    );
    all(
        r#"<div name="q">Q<point>(1,2)<label>$d[1]</label></point></div><section name="w"><div>$q</div></section><collect name="c" from="$w" componentType="div"/><collect name="d" extend="$c"/>"#,
        &["$d[1]", "$c", "$w", "$q"],
    );
    // What it doesn't gather is on no loop: the one error there is.
    all(
        r#"<section name="w"><div>x</div><p><text>$c</text></p></section><collect name="c" from="$w" componentType="div"/>"#,
        &["$c"],
    );
    // Nor is what goes through a tag with an error of its own.
    all(
        r#"<div name="u">U<point>(1,2)<label>$c</label></point></div><sort name="w"><div>$u</div><div>b</div></sort><collect name="c" from="$w" componentType="div"/>"#,
        &["$c", "sort"],
    );
}
