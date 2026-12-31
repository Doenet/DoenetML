//! A whole row or column of a spreadsheet an index a value gives names,
//! as another spreadsheet's content (`$s.rows[$n]`, #3367): it follows the
//! index, and while the index is past the end it is not there, the grid as
//! small as the rest; a `<cell>` written to extend a place by such an index
//! stays, its place blank to what is typed there.

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

#[test]
fn a_row_or_column_an_index_names_follows_it_and_is_gone_past_the_end() {
    let src = r#"<spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell><cell>I</cell></row>
    </spreadsheet>
    <mathInput name="n" prefill="1"/>
    <spreadsheet name="r" minNumRows="0" minNumColumns="0"><cell extend="$s.cells[$n][2]"/></spreadsheet>
    <spreadsheet name="w" minNumRows="0" minNumColumns="0">$s.columns[$n]</spreadsheet>
    <spreadsheet name="v" minNumRows="0" minNumColumns="0">$s.rows[$n]</spreadsheet>
    <p name="p">[$w.cellA3.text] [$v.cellC1.text] [$r.cellA1.text] $w.numRows $v.numRows $r.numRows</p>
    <tabular><row><cell name="e" extend="$v.cellB1"/></row></tabular><p name="q">[$e.text]</p>"#;
    let mut doc = load(src).unwrap();
    let infos: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0054")
        .map(|d| d.message.clone())
        .collect();
    for at in ["'$s.columns[$n]'", "'$s.rows[$n]'", "'$v.cellB1'"] {
        assert!(
            infos.iter().any(|m| m.starts_with(at)),
            "no info at {at}: {infos:?}"
        );
    }
    let mut seen = vec![(text(&doc, "p"), text(&doc, "q"))];
    for v in ["3", "4", "2"] {
        type_into(&mut doc, "n", v);
        seen.push((text(&doc, "p"), text(&doc, "q")));
    }
    let want = [
        ("[G] [C] [B] 3 1 1", "[B]"),
        ("[I] [I] [H] 3 1 1", "[H]"),
        ("[＿] [＿] [] 0 0 1", "[＿]"),
        ("[H] [F] [E] 3 1 1", "[E]"),
    ];
    let seen: Vec<(&str, &str)> = seen.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(seen, want);
}
