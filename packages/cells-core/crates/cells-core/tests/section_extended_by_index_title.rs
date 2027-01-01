//! The `title` of a section extended by an index is the title the one it
//! picks writes, the one its heading shows (`section.title`, #5788); its
//! own title, or with none written its automatic one, otherwise.

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

const R: &str = r#"<setup><repeat name="r" for="a b" valueName="v"><problem><title>Item $v</title></problem></repeat></setup>"#;

#[test]
fn its_title_and_a_link_to_it_read_the_title_it_picks() {
    let src =
        format!(r#"{R}<problem name="c" extend="$r[2]"/><p name="p">$c.title, <ref to="$c"/></p>"#);
    assert_eq!(shown(&src), "Item b, Item b");
}

#[test]
fn one_picked_by_the_number_of_a_section_after_it() {
    let src = r#"<setup><repeatForSequence name="r" length="3" valueName="v"><section><title>Item $v</title></section></repeatForSequence></setup><section name="c" extend="$r[$s.ownNumber]"/><section name="s"/><section name="t"/><p name="p">$c.title|$c.sectionNumber $s.sectionNumber $t.sectionNumber</p>"#;
    assert_eq!(shown(src), "Item 2|1 2 3");
}

#[test]
fn its_own_title_or_with_none_its_automatic_one() {
    let src = format!(
        r#"{R}<problem name="c" extend="$r[2]"><title>Own</title></problem><p name="p">$c.title</p>"#
    );
    assert_eq!(shown(&src), "Own");
    let src = r#"<setup><repeat name="r" for="a b" valueName="v"><problem/></repeat></setup><problem name="c" extend="$r[2]"/><p name="p">$c.title</p>"#;
    assert_eq!(shown(src), "Problem 1");
}
