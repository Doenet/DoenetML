//! Stream C9's native checks of diagnostics (#5253 and others), kept apart
//! from tests/diagnostics.rs so concurrent additions don't collide.

mod common;

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

/// An attribute written twice on an unknown tag: only the unknown tag's
/// error (#5253); on a known one the parser's warning stays.
#[test]
fn an_attribute_written_twice_on_an_unknown_tag_is_only_its_error() {
    let unknown = codes(r#"<bogus a="1" a="2"/><p>b</p>"#);
    assert!(!unknown.contains(&"doenet-w0201"), "{unknown:?}");
    assert!(!unknown.is_empty());
    let known = codes(r#"<p><number name="x" name="y">1</number></p>"#);
    assert!(known.contains(&"doenet-w0201"), "{known:?}");
}

/// Several entries of `parameters` that are no variable: one error, naming
/// each (#5253).
#[test]
fn several_bad_variables_are_one_error_naming_each() {
    let doc =
        load(r#"<matchesPattern pattern="yx" parameters="2 x^2 y">3x</matchesPattern>"#).unwrap();
    let bad: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0017")
        .collect();
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].message.contains("`2`") && bad[0].message.contains("`x^2`"));
}

/// A target of `true` among maths is the word, found as any other is
/// (TYPES-2.6, #5253).
#[test]
fn true_is_found_among_maths_as_a_word() {
    let doc = load(r#"<indexOf name="a" target="true">a true</indexOf><indexOf name="b" target="hello">a hello</indexOf><indexOf name="c" target="1">a 1</indexOf>"#).unwrap();
    for n in ["a", "b", "c"] {
        assert_eq!(doc.value(n, "value"), Some(2.0), "{n}");
    }
}

/// A size the DoenetML fixes through a reference that is no size: a
/// warning at it; one written so, an error (DIAGNOSTICS-2.2, #5253).
#[test]
fn a_size_fixed_through_a_reference_that_is_no_size_is_a_warning() {
    let doc = load(r#"<setup><number name="neg">-20</number><number name="ok">20</number></setup><textInput name="a" width="$neg px"/><textInput name="b" width="-20px"/><textInput name="c" width="$ok px"/>"#).unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-bad-size")
        .map(|d| d.kind)
        .collect();
    assert_eq!(
        found,
        [
            cells_core::DiagnosticKind::Warning,
            cells_core::DiagnosticKind::Error
        ]
    );
}

/// An index into a vector's value is its displacement's component, as into
/// a point's value its coordinate (#5253).
#[test]
fn an_index_into_a_vectors_value_is_its_component() {
    let doc = load(r#"<graph><vector name="v" displacement="(3,4)"/><vector name="w" tail="(1,1)" head="(3,4)"/></graph><p><number name="a">$v.value[2]</number> <number name="b">$w.value[2]</number></p>"#).unwrap();
    let found: Vec<&str> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(doc.value("a", "value"), Some(4.0));
    assert_eq!(doc.value("b", "value"), Some(3.0));
}

/// A conditional of one case in a `for` is no item while it shows nothing,
/// and its value while it shows it (VALUES-2.5, #5253).
#[test]
fn a_conditional_showing_nothing_is_no_item_of_a_for() {
    let mut doc = load(r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><math>5</math></case></conditionalContent><conditionalContent name="ce"><case condition="$b"><math>5</math></case><else><math>7</math></else></conditionalContent></setup><p name="f"><repeat for="1 $cc 2" valueName="v">[$v]</repeat></p><p name="g"><repeat for="1 $ce 2" valueName="v">[$v]</repeat></p>"#).unwrap();
    assert_eq!(common::text(&doc, "f"), "[1], [2]");
    assert_eq!(common::text(&doc, "g"), "[1], [7], [2]");
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(common::text(&doc, "f"), "[1], [5], [2]");
    assert_eq!(common::text(&doc, "g"), "[1], [5], [2]");
}

/// A list made from a spreadsheet's places read as points holds an entry
/// each, a blank where a place holds no point, by row or by column (#5253).
#[test]
fn a_list_of_points_in_cells_keeps_a_blank_for_each_cell_with_none() {
    let doc = load(r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2"><row><cell>(1,2)</cell><cell>3</cell></row><row><cell>(5,6)</cell><cell>(7,8)</cell></row></spreadsheet><p name="r"><list name="l" extend="$s.pointsInCells"/></p><p name="c"><list extend="$s.pointsInColumns"/></p><p name="q">$l.numItems $l[4].x</p>"#).unwrap();
    assert_eq!(common::text(&doc, "r"), "(1, 2), ＿, (5, 6), (7, 8)");
    assert_eq!(common::text(&doc, "c"), "(1, 2), (5, 6), ＿, (7, 8)");
    assert_eq!(common::text(&doc, "q"), "4 7");
}

/// A target that doesn't parse is an error at the attribute, the target
/// the blank (TYPES-2.6, DIAGNOSTICS-2.2).
#[test]
fn a_target_that_does_not_parse_is_an_error_at_it() {
    let doc = load(r#"<p name="i"><indexOf target="x²">＿ y</indexOf></p><p name="s"><searchSorted target="x²">1 ＿ ＿</searchSorted></p><p name="b"><indexOf target="＿">＿ y</indexOf></p>"#).unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-bad-math")
        .map(|d| (d.kind, d.attribute.as_deref()))
        .collect();
    let at_target = (cells_core::DiagnosticKind::Error, Some("target"));
    assert_eq!(found, [at_target, at_target]);
    assert_eq!(common::text(&doc, "i"), "0");
    assert_eq!(common::text(&doc, "s"), "0");
    assert_eq!(common::text(&doc, "b"), "0");
}

/// A legend's labels past the objects surely drawn, where a repeat a
/// reader counts draws others, are an info at load (DIAGNOSTICS-2.2,
/// #3798); with a fixed count, none.
#[test]
fn a_legend_label_a_reader_may_leave_unpaired_is_an_info() {
    let count = |src: &str| {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.code == "cells-legend-label-may-be-unpaired")
            .count()
    };
    let graph = |length: &str| {
        format!(
            r#"<mathInput name="n" prefill="1"/><graph><line through="(0,0) (1,1)"/><repeatForSequence length="{length}" valueName="v"><line through="(0,$v) (1,$v)" styleNumber="2"/></repeatForSequence><legend><label>a</label><label>b</label></legend></graph>"#
        )
    };
    assert_eq!(count(&graph("$n")), 1);
    assert_eq!(count(&graph("1")), 0);
}

/// An index into a collect from a repeat a reader counts may name nothing:
/// an info at load (DIAGNOSTICS-2.9, #3798).
#[test]
fn an_index_into_a_collect_of_a_repeat_a_reader_counts_is_an_info() {
    let doc = load(r#"<mathInput name="n" prefill="1"/><p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p><p><collect name="col" componentType="mathInput" from="$r"/></p><p><mathInput name="e" extend="$col[1]"/></p>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "doenet-i0054" && d.message.contains("$col[1]")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A point from an entry of a list of math inputs, or from an answer's
/// submitted responses, is missing at load with an info (#4480).
#[test]
fn a_point_from_a_list_entry_or_submitted_responses_is_an_info_while_missing() {
    let doc = load(r#"<mathInput name="mi" prefill="1"/><list name="l" type="math">$mi</list><answer name="a"><award><when>$mi=1</when></award></answer><p name="p"><point extend="$l[1]"/>|<point extend="$a.submittedResponses"/></p>"#).unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0053" || d.code == "doenet-i0061")
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["doenet-i0053", "doenet-i0061"]);
    assert_eq!(common::text(&doc, "p"), "＿|＿");
}

/// A repeat over an empty list among a choice input's choices gives none,
/// and the input is of the list's type: a point from one of maths is
/// missing with an info, one from one of texts an error (#3694).
#[test]
fn a_repeat_over_an_empty_list_gives_no_choices_of_its_type() {
    let doc = load(r#"<setup><list name="tl" type="text"/><list name="ml" type="math"/></setup><choiceInput name="texts"><repeat for="$tl" valueName="v"><choice>$v</choice></repeat></choiceInput><choiceInput name="maths"><repeat for="$ml" valueName="v"><choice>$v</choice></repeat></choiceInput><p name="p2"><point extend="$maths"/></p><p name="p1"><point extend="$texts"/></p><p name="q">$texts.numChoices $maths.numChoices</p>"#).unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, ["doenet-i0061", "doenet-e0065"]);
    assert_eq!(common::text(&doc, "p2"), "＿");
    assert_eq!(common::text(&doc, "q"), "0 0");
}

/// The codes of a document's diagnostics, but accessibility's.
fn codes_of(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

/// What a reader enters may leave a preselectChoice naming no choice, a
/// pattern lacking a parameter, a match missing, a chart's value no number
/// or its barWidth no fraction: an info at load each (#5180).
#[test]
fn values_a_reader_decides_in_choice_inputs_patterns_and_charts_are_infos() {
    assert_eq!(
        codes_of(
            r#"<mathInput name="n" prefill="7"/><choiceInput preselectChoice="$n"><choice>cat</choice><choice>dog</choice></choiceInput>"#
        ),
        ["cells-setting-default"]
    );
    assert_eq!(
        codes_of(
            r#"<mathInput name="pat" prefill="ax+a"/><matchesPattern name="m" pattern="$pat" parameters="a">3x+3</matchesPattern> $m.patternMatches[1]"#
        ),
        ["cells-pattern-parameter-may-be-lacking", "doenet-i0054"]
    );
    assert_eq!(
        codes_of(
            r#"<mathInput name="a"/><repeat for="$a 1" valueName="v"><chart type="bar" barWidth="$a"><shortDescription>S</shortDescription>4 $v</chart></repeat>"#
        ),
        ["cells-chart-value-from-input", "cells-setting-default"]
    );
    assert!(codes_of(r#"<number name="n">2</number><choiceInput preselectChoice="$n"><choice>cat</choice><choice>dog</choice></choiceInput><chart type="bar"><shortDescription>S</shortDescription>4 $n</chart>"#).is_empty());
}

/// A copy of a module given a number from an input: an info at that
/// attribute, at load (#5180).
#[test]
fn a_module_attribute_from_an_input_is_an_info() {
    assert_eq!(
        codes_of(
            r#"<setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n]</p></module></setup><mathInput name="a" prefill="2"/><module copy="$m" n="$a+1"/>"#
        ),
        ["cells-setting-default"]
    );
    assert!(codes_of(r#"<setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n]</p></module></setup><number name="a">2</number><module copy="$m" n="$a+1"/>"#).is_empty());
}

/// With selectMultiple, an entry of what is chosen is an info at load
/// (#5180).
#[test]
fn an_entry_of_several_chosen_is_an_info() {
    assert_eq!(
        codes_of(
            r#"<choiceInput name="ci" selectMultiple><choice>yes</choice><choice>no</choice></choiceInput><p>$ci.selectedValues[1]</p>"#
        ),
        ["doenet-i0054"]
    );
    assert!(codes_of(r#"<choiceInput name="ci"><choice>yes</choice><choice>no</choice></choiceInput><p>$ci.selectedValues[1]</p>"#).is_empty());
}

/// A tag of one value made from a choice input with selectMultiple, named
/// whole, is an error at load, whatever is chosen (LISTS-1.3, #5021).
#[test]
fn one_value_from_a_choice_input_that_chooses_several_is_an_error() {
    let doc = load(r#"<choiceInput name="ci" selectMultiple><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput><choiceInput name="c1"><choice><math>(5,6)</math></choice></choiceInput><p name="p">[<point extend="$ci"/>] [<math extend="$ci"/>]</p><p name="q">[<point extend="$c1"/>]</p>"#).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0064")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].contains("`$ci.selectedValues[1]`"), "{errors:?}");
    assert_eq!(common::text(&doc, "q"), "[＿]");
}

/// A substitute's match or replacement read from an input is an info at it,
/// at load (DIAGNOSTICS-2.9, #5180).
#[test]
fn a_substitute_reading_an_input_is_an_info() {
    assert_eq!(
        codes_of(
            r#"<mathInput name="m"/><mathInput name="r"/><substitute match="$m" replacement="$r">x+y</substitute>"#
        ),
        ["cells-setting-default", "cells-setting-default"]
    );
    assert_eq!(
        codes_of(
            r#"<textInput name="m"/><substitute type="text" match="$m" replacement="a">abc</substitute>"#
        ),
        ["cells-setting-default"]
    );
    assert!(codes_of(r#"<substitute match="x" replacement="y">x+y</substitute>"#).is_empty());
}

/// An angle's measure or radius read from an input is an info at it, at
/// load (DIAGNOSTICS-2.9, #5180).
#[test]
fn an_angle_reading_an_input_is_an_info() {
    assert_eq!(
        codes_of(
            r#"<mathInput name="d"/><mathInput name="r"/><graph><angle degrees="$d" radius="$r"/></graph>"#
        ),
        ["cells-setting-default", "cells-setting-default"]
    );
    assert!(codes_of(r#"<graph><angle degrees="60" radius="2"/></graph>"#).is_empty());
}

/// A text compared with the sign `=` itself, `$op = =`, is that comparison,
/// as extractMathOperator's docs example writes it.
#[test]
fn a_text_compared_with_the_equals_sign() {
    for (prefill, shows) in [("x = 1", "eq"), ("x + 1", "sum"), ("x y", "neither")] {
        let doc = load(&format!(r#"<mathInput name="u" prefill="{prefill}"/><setup><extractMathOperator name="op">$u</extractMathOperator></setup><conditionalContent name="c"><case condition="$op = +"><p>sum</p></case><case condition="$op = ="><p>eq</p></case><case condition="$op != ="><p>neither</p></case></conditionalContent><p name="p">$c</p>"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code.starts_with("doenet-a")),
            "{:?}",
            doc.diagnostics()
        );
        assert_eq!(common::text(&doc, "p"), shows);
    }
}

/// An allowedErrorInNumbers written as one reference follows it, a math
/// input's or a number's (#5580).
#[test]
fn an_allowed_error_from_a_value_follows_it() {
    for src in [
        r#"<mathInput name="tol" prefill="0.1"/><mathInput name="x" prefill="1.05"/><answer name="a" allowedErrorInNumbers="$tol" allowedErrorIsAbsolute><when>$x = 1</when></answer>"#,
        r#"<mathInput name="tol" prefill="0.1"/><answer name="a" allowedErrorInNumbers="$tol" allowedErrorIsAbsolute><mathInput name="x" prefill="1.05"/><award>1</award></answer>"#,
    ] {
        let mut doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code.starts_with("doenet-a")),
            "{:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(1.0), "{src}");
        common::type_into(&mut doc, "tol", "0.01");
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(0.0), "{src}");
    }
}
