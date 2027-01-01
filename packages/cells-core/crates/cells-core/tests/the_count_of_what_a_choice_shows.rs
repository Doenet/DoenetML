//! `numItems` after a select of one, or a conditional, that shows a list is
//! the list's (CHOICES-1.8, LISTS-2.4, #5613).

use cells_core::testing::test_utils::load_with_seed;
mod common;
use common::text;

/// What `<p name="p">` shows at each of a few seeds, and the codes the
/// document reports.
fn shown(src: &str) -> Vec<(String, Vec<String>)> {
    let mut all: Vec<_> = (0..8)
        .map(|seed| {
            let doc = load_with_seed(src, seed).unwrap();
            let codes = doc.diagnostics().iter().map(|d| d.code.to_string());
            (text(&doc, "p"), codes.collect())
        })
        .collect();
    all.sort();
    all.dedup();
    all
}

#[test]
fn a_select_of_one_has_the_count_of_the_list_it_picks() {
    let s = r#"<select name="s"><option><list>1 2</list></option><option><list>3 4 5</list></option></select>"#;
    for count in [
        "$s.numItems",
        r#"<select name="e" extend="$s"/>$e.numItems"#,
        r#"<group name="g">$s</group>$g.numItems"#,
    ] {
        let doc = format!(r#"<setup>{s}</setup><p name="p">{count}</p>"#);
        let all = shown(&doc);
        assert!(
            all.iter().all(|(_, codes)| codes.is_empty()),
            "{doc}: {all:?}"
        );
        let ends = |n: &str| all.iter().any(|(p, _)| p.ends_with(n));
        assert!(ends("2") && ends("3"), "{doc}: {all:?}");
    }
}

#[test]
fn an_option_or_a_case_may_name_the_list() {
    for choice in [
        r#"<select name="s"><option>$l</option><option>$l</option></select>"#,
        r#"<conditionalContent name="s"><case condition="true">$l</case><else><list>7</list></else></conditionalContent>"#,
    ] {
        let doc = format!(
            r#"<setup><list name="l">1 2 3 4</list>{choice}</setup><p name="p">$s.numItems</p>"#
        );
        assert_eq!(shown(&doc), [("4".to_string(), vec![])], "{doc}");
    }
}

/// A warning in every variant where some option holds no list, and an error
/// where none does.
#[test]
fn an_option_that_holds_no_list_has_no_count() {
    let of = |a: &str, b: &str| {
        shown(&format!(
            r#"<setup><select name="s"><option>{a}</option><option>{b}</option></select></setup><p name="p">$s.numItems</p>"#
        ))
    };
    let some = of("<list>1 2</list>", "<math>3</math>");
    assert_eq!(some.len(), 2, "{some:?}");
    for (_, codes) in &some {
        assert_eq!(codes[..], ["doenet-w0192"], "{some:?}");
    }
    for (_, codes) in of("<math>2</math>", "<math>3</math>") {
        assert_eq!(codes[..], ["doenet-e0106"]);
    }
}
