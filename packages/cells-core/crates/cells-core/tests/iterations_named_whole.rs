//! `$r[2]`, an iteration of a repeat named whole where its content is
//! shown (REFERENCES-1.3): a copy of what the iteration shows.

mod common;

use cells_core::testing::{reference, test_utils::load};
use common::*;

fn shown(doenet: &str) -> String {
    let doc = load(doenet).unwrap();
    assert_eq!(doc.diagnostics().len(), 0, "{:?}", doc.diagnostics());
    assert_eq!(reference::check(&doc), None);
    text(&doc, "p")
}

/// Of a repeat over a list named in `for`, whose values its own text gives,
/// or over the picks of a select, as of one over values written there.
#[test]
fn an_iteration_over_a_named_list_is_shown() {
    let lists = r#"<setup><list type="text" name="a">Al Bo</list><list type="text" name="b">c, d</list></setup>"#;
    assert_eq!(
        shown(&format!(
            r#"{lists}<repeat name="r" for="$a" valueName="N"><p>hi $N</p></repeat><div name="p">$r[2]</div>"#
        )),
        "hi Bo"
    );
    assert_eq!(
        shown(&format!(
            r#"{lists}<repeat name="r" for="$a" valueName="N"><repeat name="q" for="$b" valueName="M"><p>hi $N $M</p></repeat></repeat><div name="p">$r[2].q[1]</div>"#
        )),
        "hi Bo c"
    );
    assert_eq!(
        shown(
            r#"<select name="s" type="text" numToSelect="2" withReplacement>Al</select><repeat name="r" for="$s" valueName="N"><p>hi $N</p></repeat><div name="p">$r[2]</div>"#
        ),
        "hi Al"
    );
}

/// Text or a reference beside the one component an iteration holds is
/// shown with it.
#[test]
fn text_beside_the_one_component_of_an_iteration_is_shown() {
    for (held, want) in [
        ("hi <text>$N</text>", "hi b"),
        ("$N, <text>$N</text>", "b, b"),
    ] {
        assert_eq!(
            shown(&format!(
                r#"<repeat name="r" for="a b" type="text" valueName="N">{held}</repeat><div name="p">$r[2]</div>"#
            )),
            want
        );
    }
}

/// An index by the iteration's own index or value, in what is copied, is no
/// error where the copy stands, which has no such name.
#[test]
fn an_index_by_the_iterations_index_is_no_error_in_the_copy() {
    assert_eq!(
        shown(
            r#"<setup><list name="l">4 5</list><point name="A">(1,2)</point></setup><repeat name="r" for="1 2" valueName="N" indexName="i"><p>$l[$i] $A.xs[$N]</p></repeat><div name="p">$r[2]</div>"#
        ),
        "5 2"
    );
}

/// While the list has too few values for the iteration, it shows nothing.
#[test]
fn an_iteration_that_is_gone_shows_nothing() {
    let mut doc = load(
        r#"<list type="text" name="a">Al Bo</list><updateValue name="one" target="$a" newValue="x" type="text"/><updateValue name="two" target="$a" newValue="y z" type="text"/>
<repeat name="r" for="$a" valueName="N"><p>$N!</p></repeat><div name="p">$r[2]</div>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "Bo!");
    for (button, want) in [("one", ""), ("two", "z!")] {
        let b = doc.resolve_path(button).unwrap();
        doc.act(b, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), want);
        assert_eq!(reference::check(&doc), None);
    }
}
