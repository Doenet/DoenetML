//! A list a module declares as an attribute is a capped list (ADR 0117,
//! amended): what reads it in a copy reads the copy's entries, however
//! many it writes, not as many as the module's default has.

use cells_core::testing::test_utils::load;

fn shown(src: &str, path: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path(path).unwrap())
}

fn module(default: &str, given: &str) -> String {
    format!(
        r#"<setup><module name="dp"><moduleAttributes><numberList name="values">{default}</numberList></moduleAttributes><p name="q"><count>$values</count> <sum>$values</sum> <max>$values</max> <text>$values</text></p></module></setup><module copy="$dp" {given} name="m"/><module copy="$dp" name="d"/>"#
    )
}

#[test]
fn a_copy_s_list_counts_sums_and_shows_its_own_entries() {
    let src = module("2 4", r#"values="1 5 3""#);
    assert_eq!(shown(&src, "m.q"), "3 9 5 1, 5, 3");
    // A copy that writes none keeps the default's.
    assert_eq!(shown(&src, "d.q"), "2 6 4 2, 4");
}

#[test]
fn a_list_with_no_default_takes_the_copy_s_entries() {
    let src = module("", r#"values="1 5 3""#);
    assert_eq!(shown(&src, "m.q"), "3 9 5 1, 5, 3");
}

#[test]
fn a_count_from_a_list_attribute_drives_a_repeat_and_its_statistics() {
    let src = r#"<setup><module name="dp"><moduleAttributes><numberList name="values" /></moduleAttributes><setup><count name="n">$values</count><repeatForSequence name="xs" from="1" to="$n" indexName="j"><number>$values[$j]</number></repeatForSequence><numberList name="vb">$xs</numberList></setup><p name="q">$n: <median>$vb</median> <mean>$vb</mean></p></module></setup><module copy="$dp" values="1 5 3 9" name="m"/><module copy="$dp" values="2 4" name="m2"/>"#;
    assert_eq!(shown(src, "m.q"), "4: 4 4.5");
    assert_eq!(shown(src, "m2.q"), "2: 3 3");
}

/// A text of any capped list joins its live entries, where it read one
/// cell: a typed list of a repeat whose count is a cell showed nothing.
#[test]
fn a_text_of_a_capped_list_shows_its_live_entries() {
    let src = r#"<mathInput name="k" prefill="3"/><repeatForSequence name="xs" from="1" to="$k" indexName="j"><number>2$j</number></repeatForSequence><numberList name="vb">$xs</numberList><p name="q"><text>v: $vb</text> <label>w $vb</label></p>"#;
    assert_eq!(shown(src, "q"), "v: 2, 4, 6 w 2, 4, 6");
}

/// An index into a searchSorted of a module's list attribute reads its
/// entry in a copy, as at top level (CORE-REQUESTS row 203).
#[test]
fn an_index_into_a_search_sorted_of_a_list_attribute_reads_its_entry() {
    let src = r#"<setup><module name="d"><moduleAttributes><numberList name="values"/></moduleAttributes><setup><searchSorted name="f" allowUnsorted target="$values">$values</searchSorted></setup><p name="q">$f[1] $f</p></module></setup><module copy="$d" values="3 1 2" name="m"/>"#;
    assert_eq!(shown(src, "m.q"), "3 3, 1, 2");
}

#[test]
fn an_evaluation_of_a_module_attribute_function_in_math_reads_what_the_module_is_given() {
    // ADR 0117, ADR 0088 (CORE-REQUESTS row 214): a function a
    // `<moduleAttributes>` declares may be given other content by the
    // module's attribute, so an evaluation of it in a number or a math
    // is not its written formula inlined: `x(4-x)` at 1 is 3, not 1.
    let doc = load(
        r#"<function name="f">x(4-x)</function>
        <module name="c" function="$f"><moduleAttributes><function name="function">x</function></moduleAttributes>
        <number name="q">$$function(1)</number><math name="m">$$function(1)</math>
        <number name="e"><evaluate function="$function" input="1"/></number><p name="p">$$function(1)</p></module>
        <module name="d"><moduleAttributes><function name="function">x^2</function></moduleAttributes>
        <number name="q">$$function(3)</number></module>"#,
    )
    .unwrap();
    for n in ["c.q", "c.m", "c.e", "c.p"] {
        assert_eq!(doc.rendered_text(doc.resolve_path(n).unwrap()), "3", "{n}");
    }
    // Given nothing, it is its default.
    assert_eq!(doc.rendered_text(doc.resolve_path("d.q").unwrap()), "9");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
