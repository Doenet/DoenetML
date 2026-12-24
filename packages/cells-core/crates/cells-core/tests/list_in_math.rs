//! A list where a math reads one value is a blank with a warning; in
//! brackets, as an entry, it is its items (LISTS-1.7, LISTS-2.9). A
//! sequence and a `<list>` written in the math are lists too.

use cells_core::testing::test_utils::load;

/// What `p` shows, and the codes of the document's diagnostics, in order.
fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    (text, codes)
}

#[test]
fn a_sequence_that_is_a_math_s_content_or_written_in_it_is_a_blank_with_a_warning() {
    let (text, codes) = shown(
        r#"<setup><sequence name="s" to="4"/></setup><p name="p"><math>$s</math>|<math>2<sequence to="4"/></math>|<math><sequence length="1"/> + 1</math></p>"#,
    );
    assert_eq!(text, "＿|2 ＿|＿ + 1");
    assert_eq!(codes, ["doenet-w0203"; 3]);
}

#[test]
fn a_list_tag_written_in_a_math_is_a_blank_outside_brackets_and_its_items_in_them() {
    let (text, codes) = shown(
        r#"<p name="p"><math><list>1 2</list></math>|<math>( <list>1 2</list> )</math>|<math>{<list>a b c</list>, d, <list>e f</list>}</math></p>"#,
    );
    assert_eq!(text, "＿|(1, 2)|{a, b, c, d, e, f}");
    assert_eq!(codes, ["doenet-w0203"]);
}

#[test]
fn a_list_beside_an_operator_in_brackets_is_a_blank_with_a_warning() {
    let (text, codes) = shown(
        r#"<setup><list name="l0"/><list name="l2">3 4</list></setup><p name="p"><math>($l0 + 1)</math>|<math>($l2 + 1)</math>|<math>($l2) + 1</math>|<math>{$l2, 7}</math></p>"#,
    );
    assert_eq!(text, "＿ + 1|＿ + 1|(3, 4) + 1|{3, 4, 7}");
    assert_eq!(codes, ["doenet-w0203"; 2]);
}

#[test]
fn an_empty_list_among_an_interval_s_endpoints_is_a_blank_with_an_info() {
    let (text, codes) = shown(
        r#"<setup><list name="l"/></setup><p name="p"><math>($l, 7]</math>|<math>[7, $l)</math></p>"#,
    );
    assert_eq!(text, "(＿, 7]|[7, ＿)");
    assert_eq!(codes, ["doenet-i0064"; 2]);
}

#[test]
fn an_empty_sequence_in_brackets_gives_an_info() {
    let (_, codes) = shown(
        r#"<setup><sequence name="s" length="0"/></setup><p name="p"><math>($s)</math>|<math>(<sequence length="0"/>)</math></p>"#,
    );
    assert_eq!(codes, ["doenet-i0064"; 2]);
}

#[test]
fn an_operator_on_one_value_reads_a_list_beside_its_values_as_a_blank_with_a_warning() {
    let (_, codes) = shown(r#"<list name="e">-1 2</list><p name="p"><abs>8 $e 0</abs></p>"#);
    assert_eq!(codes, ["doenet-w0203"]);
}

/// An index into a list holding a sequence names one of its entries, not
/// the sequence: no warning, and the cycle is found.
#[test]
fn an_index_into_a_list_holding_a_sequence_is_no_list() {
    let (text, codes) =
        shown(r#"<list name="a">1 <sequence length="$a[1]"/></list><p name="p">end</p>"#);
    assert_eq!(text, "end");
    assert_eq!(codes, ["doenet-e0005"]);
}

/// A collect named whole is the list of what it gathers: outside brackets
/// in a math a blank with a warning, in brackets its items (LISTS-1.2).
#[test]
fn a_collect_in_a_math_is_a_blank_outside_brackets_and_its_items_in_them() {
    let (text, codes) = shown(
        r#"<group name="g"><math>1</math><math>2</math></group><collect name="cm" componentType="math" from="$g"/><p name="p"><math>$cm + 1</math>|<math>($cm)</math>|<math>$cm[2] + 1</math></p>"#,
    );
    assert_eq!(text, "＿ + 1|(1, 2)|2 + 1");
    assert_eq!(codes, ["doenet-w0203"]);
}
