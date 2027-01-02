//! A list input bound to a conditional whose cases each hold a list writes
//! the list its case shows, whatever the count (ACTIONS-1.4, CHOICES-1.8,
//! #4273).
mod common;

use cells_core::testing::test_utils::load;

fn typed(bound: &str) {
    let mut doc = load(&format!(
        r#"<mathInput name="n" prefill="1"/>{bound}<p name="p">$iw</p>"#
    ))
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    for (input, value, shows) in [
        ("iw", "5, 6, 7, 8", "5, 6, 7, 8"),
        ("n", "2", "6, 7, 8"),
        ("iw", "9", "9"),
        ("n", "1", "5, 6, 7, 8"),
        ("iw", "3, 4", "3, 4"),
    ] {
        common::type_into(&mut doc, input, value);
        assert_eq!(shown(&doc), shows, "{bound}: {input} = {value}");
    }
}

const CONDITIONAL: &str = r#"<conditionalContent name="cc"><case condition="$n=1"><list type="math">1 2</list></case><else><list type="math">6 7 8</list></else></conditionalContent>"#;

#[test]
fn by_its_name() {
    typed(&format!(
        r#"{CONDITIONAL}<mathInput list name="iw">$cc</mathInput><p>$cc</p>"#
    ));
}

#[test]
fn in_a_list() {
    typed(&format!(
        r#"<list name="w">{CONDITIONAL}</list><mathInput list name="iw">$w</mathInput><p>$w</p>"#
    ));
}

/// Through a list that names it, or by the name its cases give their lists:
/// an entry of another count was lost.
#[test]
fn by_a_reference_in_a_list_or_a_name_in_each_case() {
    typed(&format!(
        r#"{CONDITIONAL}<list name="w">$cc</list><mathInput list name="iw">$w</mathInput><p>$w</p>"#
    ));
    let named = CONDITIONAL.replace("<list ", r#"<list name="l" "#);
    typed(&format!(
        r#"{named}<mathInput list name="iw">$cc.l</mathInput><p>$cc.l|$cc</p>"#
    ));
    typed(&format!(
        r#"{named}<list name="w">$cc.l</list><mathInput list name="iw">$w</mathInput>"#
    ));
}

/// What reads the list has its new entries, counted.
#[test]
fn what_reads_it_follows() {
    for bound in ["$w", "$cc.l"] {
        let named = CONDITIONAL.replace("<list ", r#"<list name="l" "#);
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/>{named}<list name="w">$cc.l</list><mathInput list name="iw" bindValueTo="{bound}"/><p name="p">$w|$w.numItems|<sum>$cc.l</sum>|<list>$w 9</list></p>"#
        ))
        .unwrap();
        let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
        assert_eq!(shown(&doc), "1, 2|2|3|1, 2, 9", "{bound}");
        common::type_into(&mut doc, "iw", "3, 4, 5");
        assert_eq!(shown(&doc), "3, 4, 5|3|12|3, 4, 5, 9", "{bound}");
        common::type_into(&mut doc, "n", "2");
        assert_eq!(shown(&doc), "6, 7, 8|3|21|6, 7, 8, 9", "{bound}");
    }
}

/// An action writes it too, by a list or several values, and a select's: the
/// conditional's was refused, and the select's several values a product.
#[test]
fn by_an_action() {
    let select = r#"<select name="cc"><option><list type="math">1 2</list></option></select>"#;
    for (target, value) in [
        (CONDITIONAL, "$m"),
        (CONDITIONAL, "4 5 6"),
        (select, "$m"),
        (select, "4 5 6"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/><list name="m" type="math">4 5 6</list>{target}<updateValue name="u" target="$cc" newValue="{value}"/><p name="p">$cc</p>"#
        ))
        .unwrap();
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "4, 5, 6", "{target} {value}");
    }
}
