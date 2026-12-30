//! A displayed math that is a list's entry is displayed by a reference to
//! the list or to the entry, by an extend of it and in a sort (LISTS-1.5,
//! #5813); a reference to its value takes none of its `renderMode`
//! (PROPERTIES-1.1).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The `renderMode` of each math the view sends, by its html id.
fn modes(src: &str) -> Vec<(String, String)> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let mut out: Vec<(String, String)> = root
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Component {
                html_id,
                properties,
                ..
            } => Some((
                html_id.clone()?,
                properties.get("renderMode")?.as_str()?.to_string(),
            )),
            _ => None,
        })
        .collect();
    out.sort();
    out
}

#[test]
fn an_entry_shows_as_its_source_is_typeset() {
    let got = modes(
        r#"<p name="a"><list type="math" name="l"><math renderMode="display">x</math></list></p><p name="b">$l</p><p name="d">$l[1]</p><p name="e"><math extend="$l[1]"/></p><p name="s"><sort><math renderMode="display">x</math></sort></p>
        <math name="m" renderMode="display">y</math><p name="v">$m.value <math extend="$m.value"/> $m</p><list name="k" type="math">a b</list><p name="w">$k[1]</p>"#,
    );
    let mode = |id: &str| {
        got.iter()
            .find(|(h, _)| h == id)
            .map(|(_, m)| m.as_str())
            .unwrap_or_else(|| panic!("{id} in {got:?}"))
    };
    for id in ["l:1", "b:1:1", "d:1", "e:1", "s:1:1", "m", "v:3"] {
        assert_eq!(mode(id), "display", "{id}");
    }
    for id in ["v:1", "v:2", "k:1", "w:1"] {
        assert_eq!(mode(id), "inline", "{id}");
    }
}
