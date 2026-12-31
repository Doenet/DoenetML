//! A `<group>` of one is what it holds in a `<text>` and a `<list>`
//! (LISTS-2.4, #5350): a `<setup>` beside it is no part of it, and a
//! conditional, a pick or an input in it is its value.

mod common;

use cells_core::testing::test_utils::load;

/// Each document's `p`, with no warning or error.
fn shows(cases: &[(&str, &str)]) {
    for (source, shown) in cases {
        let doc = load(source).unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code.starts_with("doenet-a")),
            "{source}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(common::text(&doc, "p"), *shown, "{source}");
    }
}

#[test]
fn a_setup_is_no_part_of_it() {
    shows(&[
        (
            r#"<p name="p"><text><group><setup><math name="y">8</math></setup>$y</group></text></p>"#,
            "8",
        ),
        (
            r#"<p name="p"><text><group><setup><math name="y">8</math></setup>a $y b</group></text></p>"#,
            "a 8 b",
        ),
        (
            r#"<setup><group name="h"><setup><math name="y">8</math></setup>$y</group></setup><p name="p"><text>$h</text>|<text>a $h</text></p>"#,
            "8|a 8",
        ),
        (
            r#"<p name="p"><list><group><setup><math name="y">8</math></setup>$y</group> 3</list></p>"#,
            "8, 3",
        ),
    ]);
}

#[test]
fn a_conditional_or_a_pick_in_it_is_read_through_it() {
    shows(&[
        (
            r#"<setup><group name="h"><conditionalContent><case condition="true"><mathInput prefill="8"/></case></conditionalContent></group></setup><p name="p"><text>$h</text>|<text><group extend="$h"/></text></p>"#,
            "8|8",
        ),
        (
            r#"<setup><group name="h"><conditionalContent><case condition="false"><math>8</math></case><else><math>3</math></else></conditionalContent></group></setup><p name="p"><text>$h</text></p>"#,
            "3",
        ),
        // Nothing while no case is shown (VALUES-1.7).
        (
            r#"<setup><group name="h"><conditionalContent><case condition="false"><math>8</math></case></conditionalContent></group></setup><p name="p">[<text>$h</text>]</p>"#,
            "[]",
        ),
        (
            r#"<setup><group name="h"><select><option><math>8</math></option></select></group></setup><p name="p"><text>$h</text>|<text><group extend="$h"/></text></p>"#,
            "8|8",
        ),
    ]);
}

#[test]
fn an_extend_of_it_is_an_item_of_its_type() {
    shows(&[
        (
            r#"<setup><group name="g"><mathInput prefill="7"/></group></setup><p name="p"><list><group extend="$g"/> 2</list></p>"#,
            "7, 2",
        ),
        (
            r#"<setup><group name="g"><text>a</text></group></setup><p name="p"><list><group extend="$g"/> b</list></p>"#,
            "a, b",
        ),
    ]);
}

#[test]
fn inputs_a_reference_names_are_their_values_in_a_list() {
    shows(&[(
        r#"<setup><repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat></setup><p name="p"><list name="l">$r</list>|$l[2]|<list>$r 5</list>|<list extend="$r"/></p>"#,
        "1, 2|2|1, 2, 5|1, 2",
    )]);
}

/// A `<text>` of a conditional that shows no case holds nothing, so it is
/// empty, not a blank (VALUES-1.7).
#[test]
fn a_text_of_a_conditional_that_shows_nothing_is_empty() {
    shows(&[
        (
            r#"<setup><conditionalContent name="cc"><case condition="false"><math>8</math></case></conditionalContent></setup><p name="p">[<text>$cc</text>]</p>"#,
            "[]",
        ),
        // What a case shows that is blank stays one.
        (
            r#"<setup><conditionalContent name="cc"><case condition="true"><mathInput/></case></conditionalContent></setup><p name="p">[<text>$cc</text>]</p>"#,
            "[＿]",
        ),
    ]);
}

/// Blank text beside the one component is none of the content (#5350).
#[test]
fn a_text_of_a_group_with_spaces_around_its_one_component_is_that_component() {
    for (held, want) in [
        (" <number>4</number> ", "4|a4"),
        (" <group> <number>4</number> </group> ", "4|a4"),
        (r#" <mathInput prefill="x"/> "#, "x|ax"),
        (
            " <select><option><number>6</number></option></select> ",
            "6|a6",
        ),
        (
            r#" <conditionalContent condition="true"><number>5</number></conditionalContent> "#,
            "5|a5",
        ),
        (" <setup><text>q</text></setup> <text>w</text> ", "w|aw"),
    ] {
        let doc = load(&format!(
            r#"<setup><group name="g">{held}</group></setup><p name="p"><text>$g</text>|<text>a$g</text></p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), want, "{held}");
    }
}

/// A select whose option holds a group made from another, or a reference to
/// one, is the value of what that group holds (CHOICES-1.8, LISTS-2.4).
#[test]
fn a_pick_that_is_a_group_made_from_another_is_what_that_holds() {
    for held in [r#"<group extend="$g"/>"#, r#"<group copy="$g"/>"#, "$g"] {
        let doc = load(&format!(
            r#"<setup><group name="g"><math>1</math></group><select name="s"><option>{held}</option></select></setup><p name="p"><math>$s+1</math>|<number>$s+1</number>|<text>a$s</text>|<sum>$s 3</sum>|<list>$s 3</list></p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), "1 + 1|2|a1|4|1, 3", "{held}");
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code != "doenet-w0203"),
            "{held}: {:?}",
            doc.diagnostics()
        );
    }
    let doc = load(
        r#"<setup><group name="g"><text>w</text></group><select name="s"><option><group extend="$g"/></option></select></setup><p name="p"><list>$s a</list></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "w, a");
    assert!((doc.diagnostics().iter()).all(|d| d.code != "doenet-w0213"));
}
