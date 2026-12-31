//! A `<sequence>` made from another takes every parameter it does not
//! write, whichever of the two follows a value (COPIES-1.1).

mod common;

use cells_core::testing::{reference, test_utils::load};
use common::{text, type_into};

#[test]
fn a_copy_takes_the_parameters_it_does_not_write() {
    let mut doc = load(
        r#"<setup><mathInput name="a" prefill="3"/>
<sequence name="s" from="1" to="$a"/><sequence name="five" to="5"/>
<sequence name="l" type="letters" from="b" to="f"/><sequence name="k" type="letters" from="b" length="$a"/>
<sequence name="m" type="math" from="x" step="y" length="3"/><sequence name="n" type="math" from="$a x" step="y" length="3"/></setup>
<p name="live"><sequence copy="$s"/>|<sequence copy="$t" step="2"/>|<sequence name="t" copy="$s"/>|<sequence extend="$s"/>|<sequence copy="$s" from="2"/></p>
<p name="literal"><sequence copy="$five" to="$a"/>|<sequence copy="$five" step="$a"/>|$five</p>
<p name="letters"><sequence copy="$l" length="$a"/>|<sequence copy="$k" from="c"/>|<sequence type="letters" copy="$k" length="2"/></p>
<p name="maths"><sequence copy="$m" length="$a"/>|<sequence copy="$m" step="$a"/>|<sequence copy="$n"/>|<sequence copy="$n" from="z"/></p>"#,
    )
    .unwrap();
    // The infos at the parameters a reader enters (DIAGNOSTICS-2.9).
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code == "cells-parameter-may-empty")
    );
    let shown = |doc: &_| ["live", "literal", "letters", "maths"].map(|p| text(doc, p));
    assert_eq!(
        shown(&doc),
        [
            "1, 2, 3|1, 3|1, 2, 3|1, 2, 3|2, 3",
            "1, 2, 3|2, 5|1, 2, 3, 4, 5",
            "b, d, f|c, d, e|b, c",
            "x, x + y, x + 2 y|x, x + 3, x + 6|3 x, 3 x + y, 3 x + 2 y|z, y + z, 2 y + z",
        ]
    );
    type_into(&mut doc, "a", "2");
    assert_eq!(
        shown(&doc),
        [
            "1, 2|1|1, 2|1, 2|2",
            "1, 2|1, 3, 5|1, 2, 3, 4, 5",
            "b, f|c, d|b, c",
            "x, x + y|x, x + 2, x + 4|2 x, 2 x + y, 2 x + 2 y|z, y + z, 2 y + z",
        ]
    );
    assert_eq!(reference::check(&doc), None);
}
