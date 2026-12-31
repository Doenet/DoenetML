//! The alignment and borders of a tabular, a row, a column and a cell may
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
