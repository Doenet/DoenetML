//! An evaluation given a conditional whose cases show different numbers
//! of values has an info at load, whichever case is shown then
//! (DIAGNOSTICS-2.9, LISTS-1.7, #5180); one whose cases all show one has
//! none.

use cells_core::testing::test_utils::load;

fn infos(src: &str) -> usize {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0249")
        .count()
}

#[test]
fn a_count_a_conditional_decides_is_an_info_at_load() {
    let n = infos(
        r#"<setup><function name="g">x+1</function></setup><booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><list>1 2</list></case><else><math>5</math></else></conditionalContent><p name="p">$$g($cc)|<evaluate function="$g" input="$cc"/></p>"#,
    );
    assert_eq!(n, 2);
}

#[test]
fn a_nested_conditional_counts_too() {
    let n = infos(
        r#"<setup><function name="f2" variables="x y">x+y</function></setup><booleanInput name="b"><label>b</label></booleanInput><booleanInput name="c"><label>c</label></booleanInput><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="$c"><list>1 2</list></case><else><math>10</math></else></conditionalContent></case><else><list type="math">3 4</list></else></conditionalContent><p name="p">$$f2($cc)</p>"#,
    );
    assert_eq!(n, 1);
}

#[test]
fn cases_of_one_value_each_are_none() {
    let n = infos(
        r#"<setup><function name="g">x+1</function></setup><booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>5</math></else></conditionalContent><p name="p">$$g($cc)</p>"#,
    );
    assert_eq!(n, 0);
}
