//! The display settings written on a list, for its entries (LISTS-1.5): by
//! a reference as by a literal, whatever the list settles as.

mod common;
use cells_core::testing::test_utils::load;

/// Loads `src` and checks what each component named shows.
#[track_caller]
fn shows(src: &str, expected: &[(&str, &str)]) {
    let doc = load(src).unwrap();
    for &(name, text) in expected {
        let c = doc
            .resolve_path(name)
            .unwrap_or_else(|| panic!("{name} in {src}"));
        assert_eq!(doc.rendered_text(c), text, "{name} in {src}");
    }
}

#[test]
fn a_setting_a_reference_gives_is_the_entries() {
    for ty in ["", r#" type="number""#] {
        shows(
            &format!(
                r#"<number name="d">2</number><list{ty} name="l" displayDigits="$d">9.87654 1.23456</list>
                <p name="p">$l|$l[1]|<math>$l[1]</math>|<number>$l[1]</number></p>
                <p name="q"><list extend="$l"/>|<list extend="$l" displayDigits="4"/>|<list copy="$l"/></p>"#
            ),
            &[
                ("p", "9.9, 1.2|9.9|9.9|9.9"),
                ("q", "9.9, 1.2|9.877, 1.235|9.9, 1.2"),
            ],
        );
    }
    shows(
        r#"<p name="p"><sequence name="s" displayDigits="2" from="1.23456" length="2"/>|<list displayDigits="4">$s</list></p>"#,
        &[("p", "1.2, 2.2|1.235, 2.235")],
    );
    shows(
        r#"<number name="d">2</number><p name="p"><list type="interval" displayDigits="$d">(9.87654,1.23456)</list></p>"#,
        &[("p", "(9.9, 1.2)")],
    );
}

#[test]
fn a_list_s_setting_follows_the_input_that_gives_it() {
    let mut doc = load(
        r#"<mathInput name="d" prefill="2"/><list name="l" displayDigits="$d">9.87654 1.23456</list>"#,
    )
    .unwrap();
    let l = doc.resolve_path("l").unwrap();
    assert_eq!(doc.rendered_text(l), "9.9, 1.2");
    common::type_into(&mut doc, "d", "4");
    assert_eq!(doc.rendered_text(l), "9.877, 1.235");
}

#[test]
fn a_list_over_a_value_with_a_setting_is_one_over_its_entries() {
    shows(
        r#"<mathInput name="m" list prefill="9.87654,1.23456"/><number name="d">2</number>
        <p name="p"><list type="number" displayDigits="2" name="a">$m</list>|<list displayDigits="$d">$m</list>|<list type="number" hide="false">$m</list></p>
        <p name="q">$a.numItems|$a[2]|<number>$a[2]</number></p>
        <p name="r"><list name="b">$a</list>|$b|<list extend="$b" name="c" displayDigits="4"/>|$c[1]</p>"#,
        &[
            ("p", "9.9, 1.2|9.9, 1.2|9.87654, 1.23456"),
            ("q", "2|1.2|1.2"),
            ("r", "9.9, 1.2|9.9, 1.2|9.877, 1.235|9.877"),
        ],
    );
}

#[test]
fn a_list_of_one_sequence_or_repeat_passes_its_settings_to_the_items() {
    for n in ["2", "$n"] {
        shows(
            &format!(
                r#"<mathInput name="n" prefill="2"/>
                <p name="p"><list displayDigits="2"><sequence from="1.23456" length="{n}"/></list></p>
                <p name="own"><sequence name="s" displayDigits="2" from="1.23456" length="{n}"/>|$s[2]</p>
                <p name="near"><list displayDigits="4"><sequence displayDigits="2" from="1.23456" length="{n}"/></list></p>
                <p name="r"><list displayDigits="2"><repeatForSequence length="{n}" valueName="v"><number>$v*1.23456</number></repeatForSequence></list></p>
                <p name="item"><list displayDigits="2"><repeatForSequence length="{n}"><number displayDigits="4">1.23456</number></repeatForSequence></list></p>"#
            ),
            &[
                ("p", "1.2, 2.2"),
                ("own", "1.2, 2.2|2.2"),
                ("near", "1.2, 2.2"),
                ("r", "1.2, 2.5"),
                ("item", "1.235, 1.235"),
            ],
        );
    }
}

/// What is written on a list or a sequence written in a list is written on
/// its items, before the outer list's (LISTS-1.5); a reference's isn't.
#[test]
fn a_list_written_in_a_list_keeps_its_own_setting() {
    shows(
        r#"<setup><sequence name="s" displayDigits="2" from="1.23456" length="2"/></setup>
        <p name="p"><list type="number" displayDigits="4"><sequence displayDigits="2" from="1.23456" length="2"/> 7.65432</list></p>
        <p name="q"><list displayDigits="5"><list displayDigits="2">1.23456 <number displayDigits="3">2.34567</number></list> 5.123456</list></p>
        <p name="r"><list displayDigits="4">$s</list></p>"#,
        &[
            ("p", "1.2, 2.2, 7.654"),
            ("q", "1.2, 2.35, 5.1235"),
            ("r", "1.235, 2.235"),
        ],
    );
}

#[test]
fn a_list_s_setting_has_no_name_to_read() {
    let doc =
        load(r#"<list name="l" displayDigits="2">1.234 2</list><p name="p">$l.displayDigits</p>"#)
            .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code != "doenet-a0003"),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn an_extend_of_a_list_of_components_holds_its_items() {
    shows(
        r#"<p name="p"><list name="k"><repeat for="1 2" valueName="v"><number>$v*1.2345</number></repeat></list>|<list extend="$k"/>|<list copy="$k"/>|<list extend="$k" displayDigits="2" name="e"/>|$e|<list extend="$e"/></p>"#,
        &[(
            "p",
            "1.23, 2.47|1.23, 2.47|1.23, 2.47|1.2, 2.5|1.2, 2.5|1.2, 2.5",
        )],
    );
}

#[test]
fn a_copied_value_shows_by_the_settings_copied_with_it() {
    for copy in ["copy", "copyWithState", "extend"] {
        let mut doc = load(&format!(
            r#"<group name="g"><mathInput name="d" prefill="2"/><number name="n" displayDigits="$d">1.23456</number><number name="m" extend="$n.value"/></group><group {copy}="$g" name="h"/>"#
        ))
        .unwrap();
        let shown = |doc: &cells_core::Document| {
            ["g.m", "h.m"].map(|n| doc.rendered_text(doc.resolve_path(n).unwrap()))
        };
        assert_eq!(shown(&doc), ["1.2", "1.2"], "{copy}");
        common::type_into(&mut doc, "h.d", "4");
        let g = if copy == "extend" { "1.235" } else { "1.2" };
        assert_eq!(shown(&doc), [g, "1.235"], "{copy}");
    }
}

/// Each item of a repeat over values and references shows by the settings
/// of what its reference names, as a repeat over one reference does.
#[test]
fn the_items_of_a_literal_for_show_by_their_sources() {
    shows(
        r#"<setup><math name="m" displayDigits="5">1.23456789</math><number name="n" displayDecimals="4">7.123456789</number><mathInput name="d" prefill="4"/><number name="k" displayDigits="$d">2.3456789</number><list name="l" displayDigits="6">1.23456789 <number displayDecimals="1">1.23456789</number></list></setup>
        <p name="p"><repeat for="$m 2.34567" valueName="v">$v </repeat></p>
        <p name="q"><repeat for="$n $m $k" valueName="v">$v </repeat></p>
        <p name="r"><repeat for="$l 3" valueName="v"><math>$v</math> </repeat></p>
        <p name="s"><repeat for="$l[2] $n" type="number" valueName="v">$v </repeat></p>"#,
        &[
            ("p", "1.2346, 2.35"),
            ("q", "7.1235, 1.2346, 2.346"),
            ("r", "1.23457, 1.2, 3"),
            ("s", "1.2, 7.1235"),
        ],
    );
}
