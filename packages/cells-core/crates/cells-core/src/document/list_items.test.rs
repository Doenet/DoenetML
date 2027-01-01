//! Where a list item's number lines up (ADR 0084), as `lists.test.ts`
//! reads it.

use crate::document::CompIdx;
use crate::testing::test_utils::load;

fn find(doc: &crate::Document, name: &str) -> CompIdx {
    doc.resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn an_item_is_led_by_its_first_child_that_renders() {
    let doc = load(
        r#"<ol><li name="a"><p name="h" hide>setup</p><div name="d"><graph name="g" /></div></li>
<li name="b">Some text <graph name="g2" /></li><li name="c"><p name="p">text</p></li></ol>"#,
    )
    .unwrap();
    let (a, d, g) = (find(&doc, "a"), find(&doc, "d"), find(&doc, "g"));
    assert_eq!(doc.list_item_targets(a), vec![d]);
    assert_eq!(doc.list_item_targets(d), vec![g]);
    assert!(doc.renders_inline_for_list_item(g));
    assert!(!doc.renders_inline_for_list_item(find(&doc, "h")));
    assert_eq!(doc.list_item_inline_alignment(d), "flex-start");
    assert_eq!(doc.first_child_list_item_alignment(a), "flex-start");
    // Text leads: no component does.
    let b = find(&doc, "b");
    assert!(doc.list_item_targets(b).is_empty());
    assert_eq!(doc.first_child_list_item_alignment(b), "none");
    assert!(!doc.renders_inline_for_list_item(find(&doc, "g2")));
    // A paragraph asks for its first line.
    assert_eq!(doc.list_item_inline_alignment(find(&doc, "p")), "baseline");
    assert_eq!(
        doc.first_child_list_item_alignment(find(&doc, "c")),
        "baseline"
    );
}

#[test]
fn an_answer_forwards_to_its_block_choice_input() {
    let doc = load(
        r#"<ol><li name="a"><answer name="ans"><choiceInput name="ci"><label>Pick</label>
<choice credit="1">A</choice><choice>B</choice></choiceInput></answer></li></ol>"#,
    )
    .unwrap();
    let (ans, ci) = (find(&doc, "ans"), find(&doc, "ci"));
    assert_eq!(doc.list_item_targets(find(&doc, "a")), vec![ans]);
    assert_eq!(doc.list_item_inline_alignment(ans), "flex-start");
    assert!(!doc.renders_inline_for_list_item(ans));
    assert!(doc.renders_inline_for_list_item(ci));
}

/// An `<answer inline>` of choices makes an inline choice input, which
/// leads no list item, so the answer asks for no alignment; without
/// `inline` its block choice input leads (CORE-REQUESTS row 154).
#[test]
fn an_inline_answer_of_choices_leads_no_list_item() {
    let doc = load(
        r#"<ul><li name="a"><answer name="ans" inline><choice credit="1">yes</choice><choice>no</choice></answer></li>
<li name="b"><answer name="ans2"><choice credit="1">yes</choice><choice>no</choice></answer></li></ul>"#,
    )
    .unwrap();
    let ans = find(&doc, "ans");
    assert!(doc.list_item_targets(ans).is_empty());
    assert_eq!(doc.list_item_inline_alignment(ans), "none");
    let ans2 = find(&doc, "ans2");
    assert_eq!(doc.list_item_targets(ans2).len(), 1);
    assert_eq!(doc.list_item_inline_alignment(ans2), "flex-start");
}

/// A `<label>` that leads a `<div>` labels nothing and is drawn there, so
/// the number is on its line, not at the graph's top (li.number-place,
/// #5810); a figure's caption is passed over.
#[test]
fn a_label_leading_a_div_puts_the_number_on_its_line() {
    let doc = load(r#"<ol><li name="a"><div><label>x</label><graph/></div></li><li name="b"><figure><caption>c</caption><graph/></figure></li></ol>"#).unwrap();
    let a = doc.resolve_path("a").unwrap();
    let b = doc.resolve_path("b").unwrap();
    assert_eq!(doc.first_child_list_item_alignment(a), "baseline");
    assert_eq!(doc.first_child_list_item_alignment(b), "flex-start");
}

/// What a hidden repeat or conditional holds is passed over, and the
/// number goes to the graph's top; shown, its paragraph leads (#5808).
#[test]
fn a_hidden_repeat_or_conditional_leads_no_item() {
    let src = |hide: &str| {
        format!(
            r#"<ol><li name="e"><repeat hide="{hide}" for="1 2" valueName="v"><p>$v</p></repeat><graph/></li><li name="f"><conditionalContent hide="{hide}" condition="true"><p>x</p></conditionalContent><graph/></li></ol>"#
        )
    };
    for (hide, want) in [("true", "flex-start"), ("false", "baseline")] {
        let doc = load(&src(hide)).unwrap();
        for n in ["e", "f"] {
            assert_eq!(
                doc.first_child_list_item_alignment(find(&doc, n)),
                want,
                "{n} hide={hide}"
            );
        }
    }
}

/// An `<animateFromSequence>`, rendered for its clock, draws nothing: the
/// graph after it leads (#5808).
#[test]
fn an_animation_leads_no_item() {
    let doc = load(
        r#"<ol><li name="a"><div><animateFromSequence target="$P.x" from="1" to="5"/><graph><point name="P">(1,2)</point></graph></div></li></ol>"#,
    )
    .unwrap();
    let a = find(&doc, "a");
    assert_eq!(doc.first_child_list_item_alignment(a), "flex-start");
}
