//! A copy of a component in a copied container is that component's DoenetML
//! written again, unlinked from it (COPIES-1.1), as a copy of the original
//! is: whenever it is made, whatever its source holds then.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

const SOURCE: &str = r#"<section name="s"><number name="m">1</number><number name="n">$m+1</number><text name="t">a$m</text>
    <math name="x">a</math><point name="P">(1,2)</point><number name="e" extend="$m"/><math name="y" extend="$x"/><point name="Q" extend="$P"/></section>
    <section name="c" copy="$s"/><number name="k">1</number><updateValue name="more" target="$k" newValue="$k+1"/>"#;

/// Copies of each of `of`'s components, static and in each iteration.
fn document(of: &str) -> String {
    let copies = [
        ("number", "m"),
        ("number", "n"),
        ("text", "t"),
        ("math", "x"),
        ("point", "P"),
        ("number", "e"),
        ("math", "y"),
        ("point", "Q"),
    ]
    .map(|(tag, name)| format!("<{tag} copy=\"${of}.{name}\"/>"))
    .join(" ");
    format!(
        r#"{SOURCE}<updateValue name="u" target="${of}.m" newValue="${of}.m+1"/><updateValue target="${of}.x" newValue="b" triggerWith="$u"/>
        <updateValue target="${of}.P.x" newValue="7" triggerWith="$u"/>
        <p name="p">{copies}|<repeatForSequence from="1" to="$k">[{copies}]</repeatForSequence></p>"#
    )
}

#[test]
fn a_copy_is_as_its_source_is_written_whenever_it_is_made() {
    for of in ["s", "c"] {
        let src = document(of);
        let mut doc = load(&src).unwrap();
        let row = |m: u32| format!("1 {} a{m} a (1, 2) 1 a (1, 2)", m + 1);
        assert_eq!(
            common::text(&doc, "p"),
            format!("{0}|[{0}]", row(1)),
            "{of}"
        );
        for name in ["u", "more"] {
            let button = doc.resolve_path(name).unwrap();
            doc.act(button, "trigger", &[]);
            assert_eq!(reference::check(&mut doc), None);
        }
        let shows = format!("{0}|[{0}], [{0}]", row(2));
        assert_eq!(common::text(&doc, "p"), shows, "{of}");
        let mut fresh = load(&src).unwrap();
        fresh.restore_state(&doc.save_state()).unwrap();
        assert_eq!(common::text(&fresh, "p"), shows, "{of}, loaded again");
    }
}
