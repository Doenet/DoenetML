//! Attributes written with a value they can't take, or with none, are read
//! as not written, with a diagnostic, never silently (DIAGNOSTICS-2.8).

use cells_core::testing::test_utils::load;

/// What `<p name="p">` of `src` shows, and each diagnostic's message.
fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let p = doc.resolve_path("p").unwrap();
    let said = doc.diagnostics().iter().map(|d| d.message.clone());
    (doc.rendered_text(p), said.collect())
}

/// A boolean written bare is true; written empty, it is not written (#4615,
/// #4633).
#[test]
fn a_boolean_written_empty_is_not_written() {
    let (text, said) = shown(
        r#"<setup><boolean name="b">true</boolean><number name="k" convertBoolean/></setup><p name="p"><number copy="$k" convertBoolean="">$b</number>|<number convertBoolean>$b</number>|<text hide="">a</text>|<text hide>b</text></p>"#,
    );
    assert_eq!(text, "1|1|a|");
    assert_eq!(said.len(), 2, "{said:?}");
    let (text, said) = shown(
        r#"<module name="m"><moduleAttributes><boolean name="b">false</boolean><boolean name="c">true</boolean></moduleAttributes>$b $c</module><p name="p"><module copy="$m" b="" c=""/>|<module copy="$m" b c="false"/></p>"#,
    );
    assert_eq!(text, "false true|true false");
    assert_eq!(said.len(), 2, "{said:?}");
}

/// Categories of nothing, and an interval of 0 or less, written or from a
/// value (#4216, #4173).
#[test]
fn a_value_that_cannot_be_taken_is_not_written() {
    let (text, said) = shown(r#"<p name="p"><tally categories="">1 2 1</tally></p>"#);
    assert_eq!((text.as_str(), said.len()), ("2, 1", 1), "{said:?}");
    let (text, said) = shown(
        r#"<number name="n">1</number><number name="i">-5</number><number name="j">70</number>
<animateFromSequence name="a" target="$n" to="9" animationInterval="0"/><animateFromSequence name="b" target="$n" to="9" animationInterval="$i"/><animateFromSequence name="c" target="$n" to="9" animationInterval="$j"/>
<p name="p">$a.animationInterval $b.animationInterval $c.animationInterval</p>"#,
    );
    assert_eq!((text.as_str(), said.len()), ("1000 1000 70", 1), "{said:?}");
}

/// An operator over math with no content is a blank (`abs.value`,
/// `floor.value`, #5197, #5273); of a blank, it keeps the blank in it
/// (#4721).
#[test]
fn an_operator_of_nothing_holds_the_blank() {
    let (text, _) =
        shown(r#"<p name="p"><abs/>|<abs><math/></abs>|<floor/>|<floor><math/></floor></p>"#);
    assert_eq!(text, "＿||＿||＿|floor(＿)");
}
