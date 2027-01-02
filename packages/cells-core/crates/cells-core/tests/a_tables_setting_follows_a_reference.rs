//! The layout of a tabular, a row, a column, a cell and an `<sbsGroup>` may
//! be references (ATTRIBUTES-1.2, #4032): what is drawn and the properties
//! follow them, each falling back in the order of `tabular.cell-halign` and
//! `tabular.borders` while a reference is no word the setting takes.

use std::collections::{BTreeMap, HashMap};

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// A document with the properties of its elements as a page has them: the
/// first tree's, with what each tick sends over them.
struct Page {
    doc: Document,
    view: View,
    sent: HashMap<u32, BTreeMap<String, Value>>,
}

impl Page {
    fn new(source: &str) -> Page {
        let doc = load(source).unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let sent = (view.tree(&doc).elements.iter())
            .filter_map(|(&id, e)| match e {
                Element::Component { properties, .. } => Some((id, properties.clone())),
                Element::Error { .. } => None,
            })
            .collect();
        Page { doc, view, sent }
    }

    fn enter(&mut self, name: &str, text: &str) {
        let c = self.doc.resolve_path(name).unwrap();
        let cell = self.doc.prop_cells(c, "value").unwrap()[0];
        let value = self.doc.typed_text(text);
        let tick = self.doc.request(&[cells_core::Request { cell, value }]);
        for (id, change) in &self.view.after_tick(&self.doc, &tick).elements {
            if let Some(p) = change.properties() {
                self.sent.get_mut(id).unwrap().extend(p.clone());
            }
        }
    }

    fn drawn(&self, name: &str, prop: &str) -> &Value {
        let c = self.doc.resolve_path(name).unwrap();
        &self.sent[&self.view.id_of(c).unwrap()][prop]
    }

    /// What is drawn is what the page would be sent anew, and `$name.prop`.
    fn is(&self, name: &str, prop: &str, word: &str) {
        assert_eq!(self.drawn(name, prop), word, "{name}.{prop} as drawn");
        let c = self.doc.resolve_path(name).unwrap();
        let cell = self.doc.prop_cells(c, prop).unwrap()[0];
        assert_eq!(self.doc.text_value(cell), word, "{name}.{prop}");
    }
}

const INPUTS: &str = r#"<textInput name="a" prefill="end"/><textInput name="b" prefill="center"/>
<textInput name="c" prefill="justify"/><textInput name="d" prefill="end"/>"#;

#[test]
fn an_alignment_falls_back_from_the_cell_to_its_row_its_column_and_the_tabular() {
    let mut p = Page::new(&format!(
        r#"{INPUTS}<tabular name="t" hAlign="$d"><column name="k" hAlign="$c"/>
        <row name="r" hAlign="$b"><cell name="x" hAlign="$a">A</cell><cell name="y">B</cell></row>
        <row name="r2"><cell name="z">C</cell><cell name="w">D</cell></row></tabular>
        <p>$t.hAlign $k.hAlign $r.hAlign $r2.hAlign $x.hAlign $y.hAlign $z.hAlign $w.hAlign</p>"#
    ));
    p.is("x", "hAlign", "end");
    p.is("y", "hAlign", "center");
    p.is("z", "hAlign", "justify");
    p.is("w", "hAlign", "end");
    p.is("r2", "hAlign", "end");
    p.enter("a", "left");
    p.is("x", "hAlign", "center");
    p.enter("b", "");
    p.is("x", "hAlign", "justify");
    // Past its one `<column>`.
    p.is("y", "hAlign", "end");
    p.is("r", "hAlign", "end");
    p.enter("c", "x");
    p.is("x", "hAlign", "end");
    assert_eq!(p.drawn("t", "columnSpecs")[0]["halign"], Value::Null);
    p.enter("d", "Center");
    for name in ["t", "r", "r2", "x", "y", "z", "w"] {
        p.is(name, "hAlign", "center");
    }
    p.enter("d", "none");
    p.is("t", "hAlign", "start");
    p.is("x", "hAlign", "start");
}

#[test]
fn borders_and_a_rows_vertical_alignment_follow_references() {
    let mut p = Page::new(
        r#"<textInput name="b" prefill="minor"/><textInput name="v" prefill="top"/>
        <tabular name="t" topBorder="$b" startBorder="$b" bottomBorder="$b" vAlign="$v">
        <column/><column endBorder="$b" topBorder="$b" name="k"/>
        <row name="r"><cell name="x">A</cell><cell name="y">B</cell></row>
        <row name="r2" vAlign="bottom" startBorder="major" bottomBorder="none"><cell name="z" colSpan="2" bottomBorder="$b">A</cell></row></tabular>
        <p>$t.topBorder $r.vAlign $r.startBorder $r2.startBorder $x.bottomBorder $x.endBorder $y.endBorder $z.endBorder $z.bottomBorder $k.topBorder</p>"#,
    );
    for word in ["minor", "major"] {
        p.enter("b", word);
        p.is("t", "topBorder", word);
        p.is("r", "startBorder", word);
        p.is("r2", "startBorder", "major");
        p.is("x", "bottomBorder", word);
        p.is("x", "endBorder", "none");
        p.is("y", "endBorder", word);
        p.is("z", "endBorder", word);
        p.is("z", "bottomBorder", word);
        assert_eq!(p.drawn("t", "columnSpecs")[1]["topBorder"], word);
    }
    p.is("r", "vAlign", "top");
    p.enter("v", "bottom");
    p.is("r", "vAlign", "bottom");
}

/// A cell in a repeat reads its own iteration's text, and one that extends
/// or copies another what the other reads.
#[test]
fn a_repeated_an_extended_and_a_copied_cell_follow_theirs() {
    let mut p = Page::new(
        r#"<textInput name="a" prefill="end"/>
        <tabular><row hAlign="$a" name="r"><repeat for="center end" type="text" valueName="w" name="q"><cell name="x" hAlign="$w">A</cell><cell name="y">A</cell></repeat></row>
        <row name="s"><cell name="c" hAlign="$a">C</cell><cell name="d" extend="$c"/><cell name="e" extend="$c" hAlign="justify"/></row>
        <row name="r3" extend="$r"/></tabular>
        <p>$q[1].x.hAlign $q[2].x.hAlign $q[1].y.hAlign $c.hAlign $d.hAlign $e.hAlign $r3.hAlign</p>"#,
    );
    p.is("q[1].x", "hAlign", "center");
    p.is("q[2].x", "hAlign", "end");
    for word in ["end", "center"] {
        p.enter("a", word);
        for name in ["q[1].y", "c", "d", "r3"] {
            p.is(name, "hAlign", word);
        }
        p.is("e", "hAlign", "justify");
    }
}

/// Which `<column>` a cell is in follows a `colSpan` or a `colNum` too, and
/// so do how many columns the tabular has and what the cells take.
#[test]
fn a_col_span_and_a_col_num_move_the_cells_and_the_columns() {
    let mut p = Page::new(
        r#"<textInput name="n" prefill="2"/><textInput name="k" prefill="C"/>
        <tabular name="t"><column hAlign="end"/><column hAlign="center" endBorder="minor"/>
        <column name="far" colNum="$k" hAlign="justify" endBorder="major"/>
        <row><cell name="x" colSpan="$n">A</cell><cell name="y">B</cell></row></tabular>
        <p>$t.numColumns $x.colSpan $x.endBorder $y.hAlign $y.endBorder</p>"#,
    );
    let number = |p: &Page, name: &str, prop: &str| p.doc.value(name, prop).unwrap();
    assert_eq!(p.drawn("x", "colspan"), 2);
    assert_eq!(p.drawn("y", "columnIndex"), 2);
    p.is("x", "endBorder", "minor");
    p.is("y", "hAlign", "justify");
    p.is("y", "endBorder", "major");
    assert_eq!(number(&p, "t", "numColumns"), 3.0);
    p.enter("n", "1");
    assert_eq!(p.drawn("x", "colspan"), 1);
    assert_eq!(p.drawn("y", "columnIndex"), 1);
    p.is("x", "endBorder", "none");
    p.is("y", "hAlign", "center");
    p.is("y", "endBorder", "minor");
    // The column moves onto the cell's.
    p.enter("k", "2");
    p.is("y", "hAlign", "justify");
    p.is("y", "endBorder", "major");
    assert_eq!(number(&p, "t", "numColumns"), 2.0);
    p.enter("n", "4.6");
    assert_eq!(p.drawn("x", "colspan"), 5);
    assert_eq!(number(&p, "x", "colSpan"), 5.0);
    assert_eq!(number(&p, "t", "numColumns"), 6.0);
    p.is("y", "hAlign", "start");
    // No number: read as not written.
    p.enter("n", "two");
    assert_eq!(p.drawn("x", "colspan"), 1);
    p.is("y", "hAlign", "justify");
}

/// The table draws by a setting nothing in the document names.
#[test]
fn a_table_draws_by_settings_nothing_else_reads() {
    let mut p = Page::new(
        r#"<textInput name="a" prefill="end"/><textInput name="w" prefill="30%"/><textInput name="h" prefill="50px"/>
        <textInput name="n" prefill="2"/>
        <tabular name="t" width="$w" height="$h"><column hAlign="$a" width="$w" colNum="$n"/>
        <row><cell>A</cell><cell name="y">B</cell></row></tabular>"#,
    );
    assert_eq!(p.drawn("y", "hAlign"), "end");
    assert_eq!(p.drawn("t", "width")["size"], 30.0);
    assert_eq!(p.drawn("t", "height")["size"], 50.0);
    assert_eq!(p.drawn("t", "columnSpecs")[1]["width"]["size"], 30.0);
    p.enter("a", "center");
    p.enter("w", "60%");
    p.enter("h", "80px");
    assert_eq!(p.drawn("y", "hAlign"), "center");
    assert_eq!(p.drawn("t", "width")["size"], 60.0);
    assert_eq!(p.drawn("t", "height")["size"], 80.0);
    assert_eq!(p.drawn("t", "columnSpecs")[1]["width"]["size"], 60.0);
    p.enter("n", "1");
    assert_eq!(p.drawn("y", "hAlign"), "start");
    assert_eq!(p.drawn("t", "columnSpecs")[0]["halign"], "center");
    // No size: its default.
    p.enter("w", "wide");
    assert_eq!(p.drawn("t", "width")["size"], 100.0);
}

#[test]
fn a_size_is_read_back_as_its_reference_makes_it() {
    let mut p = Page::new(
        r#"<textInput name="w" prefill="30 %"/><tabular name="t" height="$w" width="$w"><column name="k" width="$w"/>
        <row><cell>A</cell></row></tabular><text name="x">[$t.height] [$t.width] [$k.width]</text>"#,
    );
    let text = |p: &Page| p.doc.rendered_text(p.doc.resolve_path("x").unwrap());
    assert_eq!(text(&p), "[30%] [30 %] [30%]");
    p.enter("w", "40px");
    assert_eq!(text(&p), "[40px] [40px] [40px]");
}

/// A side-by-side falls back on its group's layout while the group's is a
/// reference, as on one written.
#[test]
fn a_groups_layout_follows_references() {
    let mut p = Page::new(
        r#"<textInput name="w" prefill="20%"/><textInput name="v" prefill="middle"/><textInput name="m" prefill="5%"/>
        <sbsGroup name="g" width="$w" vAlign="$v" margins="$m">
        <sideBySide name="s"><p>a</p><p>b</p></sideBySide>
        <sideBySide name="o" widths="10% 30%" vAlign="bottom"><p>c</p><p>d</p></sideBySide></sbsGroup>
        <text name="x">$g.widths; $g.vAligns; $g.margins; $g.gapWidth</text>"#,
    );
    for (width, margin, align) in [(20.0, 5.0, "middle"), (35.0, 6.0, "bottom")] {
        p.enter("w", &format!("{width}%"));
        p.enter("m", &format!("{margin}%"));
        p.enter("v", align);
        assert_eq!(p.drawn("s", "widths")[0], width);
        assert_eq!(p.drawn("s", "widths")[1], width);
        assert_eq!(p.drawn("s", "margins")[0], margin);
        assert_eq!(p.drawn("s", "valigns")[1], align);
        let gap = 100.0 - 2.0 * width - 4.0 * margin;
        assert_eq!(
            p.doc.rendered_text(p.doc.resolve_path("x").unwrap()),
            format!("{width}, {width}; {align}, {align}; {margin}, {margin}; {gap}")
        );
        assert_eq!(p.drawn("o", "widths")[1], 30.0);
        assert_eq!(p.drawn("o", "valigns")[0], "bottom");
        assert_eq!(p.drawn("o", "margins")[0], margin);
    }
}

/// Panels only a build counts are laid out by the references too, a
/// side-by-side's own and its group's.
#[test]
fn panels_counted_as_it_is_built_follow_references() {
    let mut p = Page::new(
        r#"<textInput name="w" prefill="20%"/><textInput name="v" prefill="middle"/>
        <sbsGroup width="$w"><sideBySide name="s" vAlign="$v"><repeatForSequence length="3"><p>a</p></repeatForSequence></sideBySide></sbsGroup>"#,
    );
    assert_eq!(
        p.drawn("s", "widths"),
        &serde_json::json!([20.0, 20.0, 20.0])
    );
    assert_eq!(p.drawn("s", "valigns")[2], "middle");
    p.enter("w", "30%");
    p.enter("v", "bottom");
    assert_eq!(
        p.drawn("s", "widths"),
        &serde_json::json!([30.0, 30.0, 30.0])
    );
    assert_eq!(p.drawn("s", "valigns")[2], "bottom");
}

/// A number is a size or a place as it shows, and beside text.
#[test]
fn a_number_in_a_layout_is_read_as_it_shows() {
    let p = Page::new(
        r#"<number name="n">2</number><tabular name="t" width="$n%" height="$(n)0px"><column name="k" colNum="$n" width="$(n)5%" hAlign="end"/>
        <row><cell name="x">A</cell><cell name="y" colSpan="$n">B</cell></row></tabular>
        <text name="z">[$t.width] [$t.height] [$k.colNum] [$k.width] [$t.numColumns] [$y.colSpan]</text>"#,
    );
    assert_eq!(p.drawn("t", "width")["size"], 2.0);
    assert_eq!(p.drawn("t", "height")["size"], 20.0);
    assert_eq!(p.drawn("t", "columnSpecs")[1]["width"]["size"], 25.0);
    assert_eq!(p.drawn("y", "hAlign"), "end");
    assert_eq!(p.drawn("y", "colspan"), 2);
    assert_eq!(
        p.doc.rendered_text(p.doc.resolve_path("z").unwrap()),
        "[2%] [20px] [2] [25%] [3] [2]"
    );
}

/// Where a spreadsheet's cells land is laid out as written: a reference
/// there is refused; its columns' widths are not.
#[test]
fn a_place_in_a_spreadsheet_is_as_written() {
    for refused in [
        r#"<cell name="s" rowNum="$a">B</cell>"#,
        r#"<row name="s" rowNum="$a"><cell>B</cell></row>"#,
        r#"<column name="s" colNum="$a"><cell>B</cell></column>"#,
    ] {
        let doc = load(&format!(
            r#"<number name="a">2</number><tabular><row><cell>1</cell></row></tabular>
            <spreadsheet>{refused}</spreadsheet><tabular><column colNum="$a"/><row><cell>B</cell></row></tabular>"#
        ))
        .unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["cells-banned"], "{refused} {:?}", doc.diagnostics());
        assert_eq!(
            doc.component_type(doc.resolve_path("s").unwrap()).tag(),
            "_error"
        );
    }
    let mut p = Page::new(
        r#"<textInput name="w" prefill="50px"/><spreadsheet name="s"><column width="$w"><cell>B</cell></column></spreadsheet>"#,
    );
    assert_eq!(p.drawn("s", "columnWidths")[0]["size"], 50.0);
    p.enter("w", "70px");
    assert_eq!(p.drawn("s", "columnWidths")[0]["size"], 70.0);
}

/// One a reader decides has an info at load, but not where every value the
/// input takes is one the setting takes (DIAGNOSTICS-2.9).
#[test]
fn an_info_where_a_reader_can_leave_a_setting_no_value() {
    let infos = |input: &str, layout: &str| {
        let doc = load(&format!("{input}{layout}")).unwrap();
        (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-setting-default")
            .count()
    };
    let table = |attrs: &str| format!("<tabular><row><cell {attrs}>A</cell></row></tabular>");
    let panels = r#"<sbsGroup width="$i%"><sideBySide><p>a</p></sideBySide></sbsGroup>"#;
    let slider = r#"<slider name="i" from="1" to="4"/>"#;
    let number = r#"<mathInput name="i" prefill="1"/>"#;
    let choice = |words: [&str; 2]| {
        format!(
            r#"<choiceInput name="i" preselectChoice="1"><choice>{}</choice><choice>{}</choice></choiceInput>"#,
            words[0], words[1]
        )
    };
    assert_eq!(infos(slider, panels), 0);
    assert_eq!(infos(number, panels), 1);
    assert_eq!(infos(slider, &table(r#"colSpan="$i""#)), 0);
    assert_eq!(infos(number, &table(r#"colSpan="$i""#)), 1);
    assert_eq!(infos(slider, &table(r#"hAlign="$i""#)), 1);
    assert_eq!(
        infos(&choice(["center", "end"]), &table(r#"hAlign="$i""#)),
        0
    );
    assert_eq!(
        infos(&choice(["center", "up"]), &table(r#"hAlign="$i""#)),
        1
    );
}
