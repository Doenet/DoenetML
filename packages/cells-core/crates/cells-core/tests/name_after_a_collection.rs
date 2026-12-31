//! A name an item holds, after a collection, with a property after it, is
//! an error that suggests an index, the rest kept (LISTS-2.3, #5139).

use cells_core::testing::test_utils::load;

#[test]
fn a_name_and_a_property_after_a_collection_suggest_an_index() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><point name="P">($v,3)</point></repeat>
<select name="s" numToSelect="2"><option><point name="P">(1,2)</point></option><option><point name="P">(3,4)</point></option></select>
<p>$r.P.x</p><p>$s.P.x</p>"#,
    )
    .unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    for ((code, message), (written, suggested)) in found
        .iter()
        .zip([("$r.P.x", "$r[1].P.x"), ("$s.P.x", "$s[1].P.x")])
    {
        assert_eq!(*code, "doenet-w0200");
        assert!(
            message.contains(&format!("`{written}`"))
                && message.contains(&format!("`{suggested}`")),
            "{message}"
        );
    }
}

/// A prop or a name of the items, after a repeat, a collect, a list of
/// points, vectors or objects, or a sequence, is that error, its
/// suggestion in the item's spelling.
#[test]
fn an_items_prop_after_a_collection_suggests_it_in_the_items_spelling() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><point name="P">($v,3)</point></repeat><setup><section name="sec"><point>(1,2)</point></section><collect name="c" from="$sec" componentType="point"/><list name="l" type="point">(1,2) (3,4)</list><sequence name="s" to="3"/></setup>
<p>[$r.X] [$r.p] [$c.X] [$l.X] [$s.Value]</p>
<list name="pl" type="point">(1,2) (3,4)</list><list name="vl" type="vector">(1,2)</list><p>$pl.numDimensions; $vl.numDimensions</p>
<list name="al"><atom symbol="H"/><atom symbol="He"/></list><p>$al.atomicNumber</p>"#,
    )
    .unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.code, d.message.clone()))
        .collect();
    let suggested = [
        "$r[1].x",
        "$r[1].P",
        "$c[1].x",
        "$l[1].x",
        "$s[1].value",
        "$pl[1].numDimensions",
        "$vl[1].numDimensions",
        "$al[1].atomicNumber",
    ];
    assert_eq!(found.len(), suggested.len(), "{found:?}");
    for ((code, message), suggestion) in found.iter().zip(suggested) {
        assert_eq!(*code, "doenet-w0200", "{message}");
        assert!(message.contains(&format!("`{suggestion}`")), "{message}");
    }
}

/// The name of an item of a collect, a sort, a shuffle or a list, made
/// there by a repeat or a select, suggests the index alone, with what
/// follows the name kept; a prop after a conditional that shows a list, or
/// after the list named in it, suggests an index there.
#[test]
fn an_items_own_name_after_a_collection_suggests_the_index_alone() {
    let doc = load(
        r#"<setup><section name="sec"><point name="A">(1,2)</point></section><collect name="c" from="$sec" componentType="point"/>
<sort name="so"><repeat for="3 1" valueName="v"><point name="P">($v,1)</point></repeat></sort>
<shuffle name="sh"><select numToSelect="2"><option><text name="T">a</text></option><option><text>b</text></option></select></shuffle>
<list name="l" type="point"><repeat for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></list>
<conditionalContent name="dd"><case condition="true"><list name="k" type="point">(1,2) (3,4)</list></case></conditionalContent></setup>
<p>[$c.A] [$so.P] [$so.P.x] [$sh.T] [$l.P] [$l.P.x] [$dd.k.x] [$dd.x]</p>"#,
    )
    .unwrap();
    let suggested = [
        "$c[1]",
        "$so[1]",
        "$so[1].x",
        "$sh[1]",
        "$l[1]",
        "$l[1].x",
        "$dd.k[1].x",
        "$dd[1].x",
    ];
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code, d.message.clone()))
        .filter(|(code, _)| *code == "doenet-w0200")
        .collect();
    assert_eq!(found.len(), suggested.len(), "{found:?}");
    for ((_, message), suggested) in found.iter().zip(suggested) {
        assert!(message.contains(&format!("`{suggested}`")), "{message}");
    }
}

/// A coordinate of an indexed entry of a sort or a shuffle of a repeat's
/// points is read with no error (LISTS-2.3, #5140).
#[test]
fn a_coordinate_of_an_entry_of_a_sorted_repeat_has_no_error() {
    let doc = load(
        r#"<sort name="so"><repeat for="3 1" valueName="v"><point>($v,1)</point></repeat><point>(2,5)</point></sort>
<shuffle name="sh"><repeat for="3 1" valueName="v"><point>($v,1)</point></repeat></shuffle>
<p name="p">$so[2] $so[2].y $so[3].x $sh[1].y</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "(2, 5) 5 3 1"
    );
}
