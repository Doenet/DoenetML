//! What an iteration holds is read by name (`$r[2].x`, `$r[2]`) as it is
//! outside one (REFERENCES-2.2): a repeat's or a collect's items joined in
//! a text and counted in a list, a conditional's case, and an error where
//! one value is read of a list. So is a copied collect.

use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn shown(setup: &str, p: &str) -> String {
    let doc = load(&format!(r#"<setup>{setup}</setup><p name="p">{p}</p>"#)).unwrap();
    text(&doc, "p")
}

#[test]
fn a_repeat_s_or_a_collect_s_items_are() {
    let hold = r#"<section name="hold"><number>4</number><number>5</number></section>"#;
    for x in [
        r#"<repeat name="x" for="4 5" valueName="v"><number>$v</number></repeat>"#,
        r#"<collect name="x" componentType="number" from="$hold"/>"#,
    ] {
        let setup = format!(r#"{hold}<repeat name="r" for="1 2">{x}</repeat>"#);
        for named in ["$r[2].x", "$r[2]"] {
            let p = r#"<text>$R</text>|<list name="l">$R</list>|$l.numItems|$l[2]|<sum>$R</sum>"#;
            assert_eq!(
                shown(&setup, &p.replace("$R", named)),
                "4, 5|4, 5|2|5|9",
                "{named} of {x}"
            );
            let doc = load(&format!(
                "<setup>{setup}</setup><p><number>{named}</number></p>"
            ));
            let doc = doc.unwrap();
            let said = |c: &str| doc.diagnostics().iter().any(|d| d.code == c);
            assert!(said("doenet-w0203"), "{named} of {x}");
        }
    }
}

#[test]
fn a_copied_collect_s_items_are_counted() {
    let setup = r#"<section name="hold"><number>4</number><number>5</number></section><collect name="x" componentType="number" from="$hold"/><collect name="y" copy="$x"/><collect name="z" extend="$y"/>"#;
    let p = r#"<list name="l">$y</list>|$l.numItems|$l[2]|<list name="m" type="number">$z</list>|$m.numItems"#;
    assert_eq!(shown(setup, p), "4, 5|2|5|4, 5|2");
}

#[test]
fn a_conditional_s_case_is() {
    let setup = r#"<repeat name="r" for="1 2"><conditionalContent name="w"><case condition="true"><math>a+1</math></case><else><math>2</math></else></conditionalContent><conditionalContent name="n" condition="true"><number>5</number></conditionalContent></repeat><repeat name="s" for="1 2"><conditionalContent><case condition="true"><math>a+1</math></case><else><math>2</math></else></conditionalContent></repeat>"#;
    let p = "<math>$r[2].w</math>|<text>$r[2].n</text>|<math>$s[2]</math>|<sum>$s[2]</sum>|<boolean>$s[2] = $s[2]</boolean>";
    assert_eq!(shown(setup, p), "a + 1|5|a + 1|a + 1|true");
}
