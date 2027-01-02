//! A size with a negative number or a unit there is none of is an error at
//! it, read as not written: the default, or the source's on an extend
//! (DIAGNOSTICS-2.8, #5092, #4020).

use cells_core::testing::test_utils::load;

#[track_caller]
fn check(source: &str, shown: &str, errors: usize) {
    let doc = load(source).unwrap();
    let p = doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p, shown, "{source}");
    let bad = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-bad-size");
    assert_eq!(bad.count(), errors, "{source}");
}

#[test]
fn it_is_an_error_read_as_not_written() {
    check(
        r#"<image name="i" source="a.png" width="255px"/><image name="a" source="a.png" width="-20px"/><image name="b" extend="$i" width="900 furlongs"/><p name="p">$a.width $b.width</p>"#,
        "425px 255px",
        2,
    );
    check(
        r#"<sbsGroup widths="30% 60%"><sideBySide name="s" width="-20%"><p>c</p><p>d</p></sideBySide></sbsGroup><sbsGroup width="-30%"><sideBySide name="g"><p>e</p><p>f</p></sideBySide></sbsGroup><p name="p">$s.widths|$g.widths</p>"#,
        "30, 60|50, 50",
        2,
    );
    // Sizes are separated by spaces or by commas.
    check(
        r#"<sideBySide name="a" widths="30%, 70%"><p>a</p><p>b</p></sideBySide><p name="p">$a.widths</p>"#,
        "30, 70",
        0,
    );
    check(
        r#"<spreadsheet><column width="-10%"/><column width="0"/><column width="20%"/></spreadsheet><p name="p">a</p>"#,
        "a",
        1,
    );
}

/// On the tags whose size is read only by what draws them (#4020).
#[test]
fn it_is_an_error_on_every_tag_that_takes_a_size() {
    check(
        r#"<codeEditor height="abc"/><slider name="s" width="abc"/><spreadsheet name="h" width="-3px" height="abc"/><tabular name="t" width="abc" height="-50px"><row><cell>A</cell></row></tabular><p name="p">$s.width|$h.width|$h.height|$t.width|$t.height</p>"#,
        "300px|100%|132px|100%|",
        6,
    );
}

/// An em is a multiple of the font size, never a share of the space
/// (#4020): a graph is drawn at the preset nearest it.
#[test]
fn an_em_is_a_length() {
    check(
        r#"<graph name="a" width="0.5em"/><text name="w">0.5em</text><graph name="b" width="$w"/><graph name="c" width="30em"/><spreadsheet name="h" height="20em"/><p name="p">$a.width|$b.width|$c.width|$h.height</p>"#,
        "70px|70px|425px|20em",
        0,
    );
}
