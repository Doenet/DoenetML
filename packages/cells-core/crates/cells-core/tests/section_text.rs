//! A section's `sectionNumber` (ADR 0058) is text made from the section's
//! number cells, so a count that changes in a tick changes it; it is the
//! same text `Document::section_number` composes for a renderer. What it
//! and the `title` hold is the section's spec,
//! `src/components/containers/section.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load_unpruned;
use common::{set, type_into};

/// `name`'s `sectionNumber` prop agrees with `Document::section_number`.
fn agrees(doc: &Document, name: &str) {
    let n = doc.text_value(
        doc.cell(name, "sectionNumber")
            .unwrap_or_else(|| panic!("no {name}.sectionNumber")),
    );
    assert_eq!(
        Some(n),
        doc.section_number(doc.resolve_path(name).unwrap()),
        "{name}"
    );
}

#[test]
fn the_number_prop_is_the_number_the_document_composes() {
    let doc = load_unpruned(
        r#"<section name="a">
  <section name="b">
    <section name="c"/>
    <section name="d" includeParentNumber="false"><section name="e"/></section>
  </section>
  <problem name="f"/>
  <section name="g" noAutoTitle/>
  <section name="h" includeAutoNumberIfNoTitle="false"/>
  <section name="i" includeAutoNameIfNoTitle="false"/>
</section>
<problems name="ps" renameTo="Tasks">
  <problem name="j"/>
  <problem name="k"><part name="l"/><part name="m"/></problem>
</problems>"#,
    )
    .unwrap();
    for name in [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "ps", "j", "k", "l", "m",
    ] {
        agrees(&doc, name);
    }
}

#[test]
fn the_number_prop_and_the_composed_number_agree_as_counts_change() {
    let mut doc = load_unpruned(
        r#"<mathInput name="n" prefill="2" />
<booleanInput name="show" prefill="true" />
<section name="a"/>
<conditionalContent name="cc" condition="$show"><section name="shown"/></conditionalContent>
<section name="s">
  <repeatForSequence name="r" length="$n">
    <section name="p"><p name="q">$p.title</p></section>
  </repeatForSequence>
  <section name="last"/>
</section>"#,
    )
    .unwrap();
    for (n, show) in [(2, true), (3, true), (3, false), (0, false), (1, true)] {
        type_into(&mut doc, "n", &n.to_string());
        set(&mut doc, "show", "value", f64::from(show));
        agrees(&doc, "s");
        agrees(&doc, "last");
        for k in 1..=n {
            agrees(&doc, &format!("r[{k}].p"));
        }
        assert_eq!(reference::check(&doc), None);
    }
}
