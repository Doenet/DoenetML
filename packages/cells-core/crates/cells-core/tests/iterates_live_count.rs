//! A `<functionIterates>` whose `numIterates` is a cell lists as many
//! iterates as it makes now, none at 0, in a typed list and through a
//! repeat over that list (CORE-REQUESTS row 176): its iterates had been
//! one entry holding their list, a NaN among numbers at 0 and a repeat
//! of the written pieces' count.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn enter(doc: &mut Document, name: &str, s: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("{name} resolves"));
    let h = doc.parse_math_for(c, s).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

const SOURCE: &str = r#"<mathInput name="k" prefill="0"/>
<function name="f">2x</function>
<functionIterates function="$f" initialValue="1" numIterates="$k" name="it"/>
<numberList name="r">1 $it.iterates</numberList>
<mathList name="m">$it.allIteratesWithInitial</mathList>
<p name="l">$r</p><p name="n">$r.numItems</p><p name="ml">$m</p>
<p name="q"><repeat for="$r" valueName="v">[$v]</repeat></p>"#;

#[test]
fn iterates_of_a_count_that_is_a_cell_follow_it_from_none() {
    let mut doc = load(SOURCE).unwrap();
    assert_eq!(shown(&doc, "l"), "1");
    assert_eq!(shown(&doc, "n"), "1");
    assert_eq!(shown(&doc, "ml"), "1");
    assert_eq!(shown(&doc, "q"), "[1]");
    enter(&mut doc, "k", "3");
    assert_eq!(shown(&doc, "l"), "1, 2, 4, 8");
    assert_eq!(shown(&doc, "n"), "4");
    assert_eq!(shown(&doc, "ml"), "1, 2, 4, 8");
    assert_eq!(shown(&doc, "q"), "[1], [2], [4], [8]");
    enter(&mut doc, "k", "0");
    assert_eq!(shown(&doc, "l"), "1");
    assert_eq!(shown(&doc, "q"), "[1]");
}

#[test]
fn a_count_written_as_a_number_still_splices_its_iterates() {
    let doc = load(
        r#"<function name="f">2x</function><functionIterates function="$f" initialValue="1" numIterates="0" name="it"/><numberList name="r">1 $it.iterates</numberList><p name="l">$r</p><p name="q"><repeat for="$r" valueName="v">[$v]</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "l"), "1");
    assert_eq!(shown(&doc, "q"), "[1]");
}
