//! Attributes the core once read when the document loaded, written as a
//! reference: each follows its value, as the spec says of an attribute
//! (ATTRIBUTES-1.2, #3010; marker-clusters.md cluster 13).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// What says how a `<matchesPattern>` matches follows a reference (#4903).
#[test]
fn a_matches_pattern_setting_follows_a_reference() {
    let mut doc = load(
        r#"<mathInput name="e" prefill="y+2x"/><booleanInput name="b" prefill="true"/>
           <p name="p"><matchesPattern name="m" pattern="()x+()" allowPermutations="$b">$e</matchesPattern>|<matchesPattern pattern="()x+()" requireNumericMatches="$b">$e</matchesPattern></p>
           <p name="q">$m.allowPermutations</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0090"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "true|false");
    assert_eq!(text(&doc, "q"), "true");
    doc.request(&[req(&doc, "b", "value", 0.0)]);
    assert_eq!(text(&doc, "p"), "false|true");
    assert_eq!(text(&doc, "q"), "false");
}

/// A number of picks written as a sum is read at load, as its value
/// (#5085): a select that can't make three picks of one option is an error
/// there, and one with replacement makes them.
#[test]
fn a_number_of_picks_written_as_a_sum_is_its_value() {
    let doc = load(
        r#"<p name="p">[<select numToSelect="1+2"><option>a</option></select>]</p>
           <p name="q">[<select numToSelect="1+2" withReplacement><option>a</option></select>]</p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0035"], "{:?}", doc.diagnostics());
    // As three written as a number makes them.
    let three = load(
        r#"<p name="q">[<select numToSelect="3" withReplacement><option>a</option></select>]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), text(&three, "q"));
    assert_eq!(text(&doc, "q"), "[aaa]");
}

/// `withReplacement` given by a boolean known at load is that boolean, on a
/// selection from a sequence and of primes, as written so (#3004).
#[test]
fn with_replacement_from_a_boolean_known_at_load() {
    let body = |b: &str| {
        format!(
            r#"<p name="z">|<selectFromSequence numToSelect="0" withReplacement={b} from="1" to="5"/>|<selectPrimeNumbers numToSelect="0" withReplacement={b} to="20"/>|</p>
               <p name="s"><selectFromSequence name="t" numToSelect="2" withReplacement={b} from="5" to="5"/></p>"#
        )
    };
    for b in ["true", "false"] {
        let by_ref = load(&format!(
            r#"<setup><boolean name="b">{b}</boolean></setup>{}"#,
            body("\"$b\"")
        ))
        .unwrap();
        let written = load(&body(&format!("\"{b}\""))).unwrap();
        let codes = |doc: &cells_core::Document| -> Vec<String> {
            doc.diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .collect()
        };
        // But for the info that a reference in it stops the count of
        // variants of one that picks some (CHOICES-2.10).
        let mut by_ref_codes = codes(&by_ref);
        by_ref_codes.retain(|c| c != "doenet-i0024");
        assert_eq!(by_ref_codes, codes(&written), "{b}");
        assert_eq!(text(&by_ref, "z"), "|||", "{b}");
        assert_eq!(text(&by_ref, "s"), text(&written, "s"), "{b}");
    }
}

/// A select's `withReplacement` given by a boolean known at load is that
/// boolean (#3004): false is no replacement, so two picks of one option
/// are an error, as written so.
#[test]
fn a_select_s_with_replacement_from_a_boolean_known_at_load() {
    for b in ["true", "false"] {
        let by_ref = load(&format!(
            r#"<setup><boolean name="b">{b}</boolean></setup><p name="p"><select numToSelect="2" withReplacement="$b"><option>a</option></select></p>"#
        ))
        .unwrap();
        let written = load(&format!(
            r#"<p name="p"><select numToSelect="2" withReplacement="{b}"><option>a</option></select></p>"#
        ))
        .unwrap();
        let codes = |doc: &cells_core::Document| -> Vec<String> {
            let mut c: Vec<String> = doc
                .diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .collect();
            c.retain(|c| c != "doenet-i0024");
            c
        };
        assert_eq!(codes(&by_ref), codes(&written), "{b}");
        assert_eq!(text(&by_ref, "p"), text(&written, "p"), "{b}");
    }
}

/// A math's `simplify` that is a reference follows the text it names (#3010).
#[test]
fn a_math_s_simplify_follows_a_reference() {
    let mut doc = load(
        r#"<textInput name="sim" prefill="full"/><p name="p"><math name="m">x+x</math>|<math extend="$m" simplify="$sim" name="e"/>|<math name="t" simplify="$sim">x+x+x</math>|<math name="n" simplify="$sim">2+3</math></p>"#,
    )
    .unwrap();
    let codes: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(!codes.iter().any(|c| c == "doenet-e0090"), "{codes:?}");
    assert_eq!(text(&doc, "p"), "x + x|2 x|3 x|5");
    let id = doc.typed_text("none");
    doc.request(&[req(&doc, "sim", "value", id)]);
    assert_eq!(text(&doc, "p"), "x + x|x + x|x + x + x|2 + 3");
}

/// A math's `simplify` that reads the math is an error at the reference.
#[test]
fn a_math_s_simplify_that_reads_the_math_is_an_error_there() {
    let doc = load(r#"<math name="m" simplify="$m">1</math><p name="end">end</p>"#).unwrap();
    let codes: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(!codes.iter().any(|c| c == "doenet-e0090"), "{codes:?}");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.level == Some(0) || format!("{:?}", d.kind) == "Error"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "end"), "end");
}

/// A copy's and an extend's own `simplify`, a reference, is theirs, as a
/// button doubles each value (copies.md, #3010).
#[test]
fn a_copy_s_and_an_extend_s_simplify_from_an_input_is_their_own() {
    let mut doc = load(
        r#"<p name="s"><textInput name="s1" prefill="full"/><textInput name="s2" prefill="none"/></p>
    <p name="p"><math name="m" simplify="$s1">x+x</math>|<math name="c" copy="$m" simplify="$s2"/>|<math name="e" extend="$m" simplify="$s2"/></p>
    <updateValue name="um" target="$m" newValue="2$m"/><updateValue name="uc" target="$c" newValue="2$c"/><updateValue name="ue" target="$e" newValue="2$e"/>"#,
    )
    .unwrap();
    let typed = |doc: &mut cells_core::Document, name: &str, s: &str| {
        let id = doc.typed_text(s);
        doc.request(&[req(doc, name, "value", id)]);
    };
    let click = |doc: &mut cells_core::Document, name: &str| {
        let u = doc.resolve_path(name).unwrap();
        doc.act(u, "updateValue", &[]);
    };
    let mut got = vec![text(&doc, "p")];
    typed(&mut doc, "s2", "full");
    got.push(text(&doc, "p"));
    typed(&mut doc, "s1", "none");
    got.push(text(&doc, "p"));
    click(&mut doc, "um");
    got.push(text(&doc, "p"));
    click(&mut doc, "uc");
    got.push(text(&doc, "p"));
    click(&mut doc, "ue");
    got.push(text(&doc, "p"));
    typed(&mut doc, "s2", "none");
    got.push(text(&doc, "p"));
    assert_eq!(
        got,
        [
            "2 x|x + x|x + x",
            "2 x|2 x|2 x",
            "x + x|2 x|2 x",
            "2 (x + x)|2 x|4 x",
            "2 (x + x)|4 x|4 x",
            // A product of numbers as this text shows one unsimplified.
            "2 * 4 x|4 x|8 x",
            "2 * 4 x|2 * 2 x|2 * 4 x",
        ]
    );
}

/// A math's `simplify` that is a reference reads back as the text it names.
#[test]
fn a_math_s_simplify_from_a_reference_reads_back_as_it() {
    let doc = load(
        r#"<text name="s">full</text><math name="m" simplify="$s">x+x</math><p name="p">$m.simplify</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "full");
}

/// A copy of a math's value with content of its own simplifies it as the
/// math does, its simplify a literal or a reference read where the math
/// is (COPIES-1.6).
#[test]
fn a_copy_of_a_math_s_value_with_content_keeps_the_math_s_simplify() {
    for simplify in [r#"simplify="full""#, r#"simplify="$A.s""#] {
        let doc = load(&format!(
            r#"<section name="A"><setup><text name="s">full</text></setup><math name="m" {simplify}>x+x</math></section>
<section name="T"><setup><text name="s">none</text></setup><p name="p"><math copy="$A.m.value"/>|<math copy="$A.m.value">y+y</math></p></section>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "T.p"), "2 x|2 y", "{simplify}");
    }
}

/// The attribute and code of each error and warning, in order of the
/// attributes.
fn errors_and_warnings(doc: &cells_core::Document) -> Vec<(String, &'static str)> {
    let mut at: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| {
            matches!(
                d.kind,
                cells_core::DiagnosticKind::Error | cells_core::DiagnosticKind::Warning
            )
        })
        .map(|d| (d.attribute.clone().unwrap_or_default().to_string(), d.code))
        .collect();
    at.sort();
    at
}

/// What says how far a value is simplified, or that a math is expanded,
/// follows its reference on every element that takes it (#5710).
#[test]
fn how_far_a_value_is_simplified_follows_a_reference() {
    let mut doc = load(
        r#"<booleanInput name="b"/><textInput name="t" prefill="none"/>
        <setup><function name="f" simplify="$t">x+x</function><derivative name="d" simplify="$t">x^2+x^2</derivative></setup>
        <p name="p"><substitute match="x" replacement="y" simplify="$t">x+y</substitute>|<interval simplify="$t">(1+1,x+x)</interval>|$$f(y)|$$d(y)|$f.simplify</p>
        <p name="q"><math expand="$b">(x+1)y</math>|<math expand="$b" simplify="$t">(x+1)y+(x+1)y</math></p>"#,
    )
    .unwrap();
    assert!(errors_and_warnings(&doc).is_empty());
    assert_eq!(text(&doc, "p"), "y + y|(1 + 1, x + x)|y + y|4 y|none");
    assert_eq!(text(&doc, "q"), "(x + 1) y|(x + 1) y + (x + 1) y");
    doc.request(&[req(&doc, "b", "value", 1.0)]);
    assert_eq!(text(&doc, "q"), "x y + y|2 x y + 2 y");
    let full = doc.typed_text("full");
    doc.request(&[req(&doc, "t", "value", full)]);
    assert_eq!(text(&doc, "p"), "2 y|(2, 2 x)|2 y|4 y|full");
}

/// A math simplified by a reference is simplified where it computes a
/// number: it was blank (#5710).
#[test]
fn a_math_that_computes_a_number_is_simplified_by_a_reference() {
    let mut doc = load(
        r#"<number name="k">2</number><textInput name="t" prefill="none"/>
        <p name="p"><math simplify="$t">$k+1</math>|<math simplify="$t">$k x+x</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2 + 1|2 x + x");
    let full = doc.typed_text("full");
    doc.request(&[req(&doc, "t", "value", full)]);
    assert_eq!(text(&doc, "p"), "3|3 x");
}

/// What an `<updateValue>` writes is simplified as its reference says then,
/// into a math; into a number it is the number (#5710).
#[test]
fn an_update_value_simplifies_as_its_reference_says() {
    let mut doc = load(
        r#"<math name="m">x</math><number name="k">2</number><textInput name="t" prefill="none"/>
        <updateValue name="u" target="$m" newValue="$m+$m" simplify="$t"/><updateValue name="v" target="$k" newValue="$k+1" simplify="$t"/>
        <p name="p">$m|$k</p>"#,
    )
    .unwrap();
    let act = |doc: &mut cells_core::Document, name: &str| {
        let i = doc.resolve_path(name).unwrap();
        doc.act(i, "updateValue", &[]);
    };
    act(&mut doc, "u");
    act(&mut doc, "v");
    assert_eq!(text(&doc, "p"), "x + x|3");
    let full = doc.typed_text("full");
    doc.request(&[req(&doc, "t", "value", full)]);
    act(&mut doc, "u");
    assert_eq!(text(&doc, "p"), "4 x|3");
}

/// `<hasSameFactoring>`'s strictness follows a reference (#5362).
#[test]
fn the_strictness_of_a_factoring_follows_a_reference() {
    let mut doc = load(
        r#"<booleanInput name="b"/><p name="p"><hasSameFactoring restrictDivision="$b"><math>(2x-2)(x+1)/2</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>"#,
    )
    .unwrap();
    assert!(errors_and_warnings(&doc).is_empty());
    assert_eq!(text(&doc, "p"), "true");
    doc.request(&[req(&doc, "b", "value", 1.0)]);
    assert_eq!(text(&doc, "p"), "false");
}

/// `sort` of a selection is read from a value that can't change, a text that
/// is none of its words is a warning, and one that can is refused (#5710).
#[test]
fn the_order_of_a_selection_is_read_from_a_fixed_value() {
    let doc = load(
        r#"<setup><boolean name="b">true</boolean><text name="d">decreasing</text><text name="t">true</text><booleanInput name="i"/></setup>
        <p name="p"><selectFromSequence to="4" numToSelect="4" sort="$b"/>|<selectPrimeNumbers to="8" numToSelect="4" sort="$b"/>|<selectFromSequence to="4" numToSelect="4" sort="$d"/></p>
        <p><selectFromSequence to="4" numToSelect="4" sort="$t"/><selectFromSequence to="4" numToSelect="4" sort="$i"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2, 3, 4|2, 3, 5, 7|4, 3, 2, 1");
    assert_eq!(
        errors_and_warnings(&doc),
        [
            ("sort".to_string(), "doenet-e0090"),
            ("sort".to_string(), "doenet-w0279")
        ]
    );
}

/// A text that can't change and is no size or line style is a warning at the
/// attribute, read as not written (ATTRIBUTES-1.4, #5713).
#[test]
fn a_text_that_is_no_size_or_line_style_is_a_warning() {
    let doc = load(
        r#"<text name="t">foo</text><text name="u">Dashed</text><text name="s">Large</text>
        <graph name="g" size="$t" decorative><line lineStyle="$t"/><line lineStyle="$u"/></graph><graph size="$s" decorative/><p name="p">$g.size</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "medium");
    assert_eq!(
        errors_and_warnings(&doc),
        [
            ("lineStyle".to_string(), "doenet-w0279"),
            ("size".to_string(), "doenet-w0279")
        ]
    );
}

/// An attribute of words that names a conditional is the word its case
/// shows, and as not written while it shows none (CHOICES-1.8, #5713).
#[test]
fn an_attribute_of_words_follows_the_case_a_conditional_shows() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="w" hide><case condition="$b"><text>none</text></case></conditionalContent>
        <conditionalContent name="v" hide><case condition="$b">full</case><else>none</else></conditionalContent>
        <conditionalContent name="z" hide><case condition="$b"><text>large</text></case></conditionalContent>
        <conditionalContent name="d" hide><case condition="$b"><text>dashed</text></case></conditionalContent>
        <graph name="g" size="$z" decorative><point name="P" addControls="$w">(1,2)</point><line lineStyle="$d"/></graph>
        <p name="p">$P.addControls|$g.size|<math simplify="$v">x+x</math>|<boolean symbolicEquality simplifyOnCompare="$v"><math>x+x</math> = <math>2x</math></boolean></p>"#,
    )
    .unwrap();
    assert!(errors_and_warnings(&doc).is_empty());
    assert_eq!(text(&doc, "p"), "both|medium|x + x|false");
    doc.request(&[req(&doc, "b", "value", 1.0)]);
    assert_eq!(text(&doc, "p"), "none|large|2 x|true");
}

/// A boolean attribute a conditional gives is at its default while that
/// shows nothing, and a change to it still goes to the case shown
/// (ATTRIBUTES-1.2, ATTRIBUTES-2.2, #5716).
#[test]
fn a_boolean_of_a_conditional_that_shows_nothing_is_the_default() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="c" hide><case condition="$b"><boolean name="t">false</boolean></case></conditionalContent>
        <graph name="g" showBorder="$c" showNavigation="$c" displayXAxis="$c" displayXAxisTicks="$c" displayYAxisTickLabels="$c"><point name="P" draggable="$c">(1,2)</point>
        <polygon name="y" vertices="(0,0) (1,0) (1,1)" verticesDraggable="$c"/><lineSegment name="s" endpointsDraggable="$c"/><vector name="v" headDraggable="$c" tailDraggable="$c"/></graph>
        <spreadsheet name="sp" rowHeaders="$c"/><answer name="n" showCorrectness="$c">1</answer><answer name="k" colorCorrectness="$c">1</answer>
        <p name="p">$P.draggable $y.verticesDraggable $s.endpointsDraggable $v.headDraggable $v.tailDraggable $g.showBorder $g.showNavigation $g.displayXAxis $g.displayXAxisTicks $g.displayYAxisTickLabels $sp.rowHeaders $n.showCorrectness $k.colorCorrectness</p>
        <group draggable="false"><graph><point name="Q" draggable="$c">(1,2)</point></graph></group>
        <graph><polygon name="z" vertices="(0,0) (1,0) (1,1)" draggable="false" verticesDraggable="$c"/></graph>
        <section showCorrectness="false"><answer name="m" showCorrectness="$c">1</answer></section>
        <booleanInput name="i" bindValueTo="$P.draggable"/>
        <p name="q">$Q.draggable $z.verticesDraggable $m.showCorrectness</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), ["true"; 13].join(" "));
    // What is around the element is what it would have, not written.
    assert_eq!(text(&doc, "q"), "false false false");
    doc.request(&[req(&doc, "b", "value", 1.0)]);
    assert_eq!(text(&doc, "p"), ["false"; 13].join(" "));
    doc.request(&[req(&doc, "i", "value", 1.0)]);
    assert_eq!(text(&doc, "p"), ["true"; 13].join(" "));
}

/// A conditional that can show nothing, given to a setting, has an info at
/// it at load: it is read as not written then (VALUES-1.7, #5716).
#[test]
fn a_setting_from_a_conditional_that_may_show_nothing_has_an_info() {
    let doc = cells_core::testing::test_utils::load(
        r#"<booleanInput name="b"/><conditionalContent name="c" hide><case condition="$b"><boolean>false</boolean></case></conditionalContent><conditionalContent name="e" hide><case condition="$b"><boolean>false</boolean></case><else><boolean>true</boolean></else></conditionalContent>
        <graph showBorder="$c" displayYAxis="$e"><point draggable="$c" hide="$e">(1,2)</point></graph>"#,
    )
    .unwrap();
    let mut at: Vec<&str> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Info)
        .filter_map(|d| d.attribute.as_deref())
        .collect();
    at.sort_unstable();
    assert_eq!(at, ["draggable", "showBorder"]);
}
