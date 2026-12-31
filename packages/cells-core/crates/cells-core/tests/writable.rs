//! What a student can write: the census of essential cells against those a
//! student's action can write, over the golden set and `sir.doenet`.

use std::path::Path;

use cells_core::testing::test_utils::{dast_json, repo_root};
use cells_core::{Document, LoadOptions};

/// (name, source) of the golden set and `sir.doenet`.
fn documents() -> Vec<(String, String)> {
    let root = repo_root();
    let mut paths: Vec<_> = std::fs::read_dir(root.join("crates/cells-bench/golden"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "doenet"))
        .collect();
    paths.sort();
    paths.push(root.join("fixtures/sir.doenet"));
    paths
        .iter()
        .map(|p: &std::path::PathBuf| {
            let name = Path::new(p).file_stem().unwrap().to_string_lossy();
            (name.into_owned(), std::fs::read_to_string(p).unwrap())
        })
        .collect()
}

fn load(src: &str, classify: bool) -> Document {
    let options = LoadOptions {
        classify,
        ..Default::default()
    };
    Document::load(dast_json(src).as_bytes(), options)
        .unwrap()
        .0
}

/// Every document's essential cells, with every author's value essential
/// and with only what a student's action can write.
#[test]
fn census() {
    let (mut golden, mut sir) = ((0, 0), (0, 0));
    for (name, src) in documents() {
        let (before, now) = (load(&src, false).n_essential, load(&src, true).n_essential);
        eprintln!("{name:>12}: {before:>4} essential before, {now:>4} now");
        let total = if name == "sir" { &mut sir } else { &mut golden };
        total.0 += before;
        total.1 += now;
    }
    eprintln!("golden: {golden:?}, sir: {sir:?}");
    // Context counted 226 and 622 when a literal `<number>` was a
    // cell; since one is a value slot (ADR 0018, amended 2026-10-29), the
    // golden set's ten and `sir.doenet`'s seven count among the values.
    // Since a `fixed` holds cells rather than rewriting plans (ADR 0022,
    // amended), a literal under a literal `fixed` is an author's value like
    // any other, which the classing makes a constant: five in the golden
    // set and one in `sir.doenet` count here and not below. Since a
    // button has a `hide` (ADR 0042), `sir.doenet`'s `<triggerSet>` and
    // its seven `<updateValue>`s count one literal default each. A value
    // placed in a graph has an anchor a drag writes, two author's values
    // (the origin without `anchor`): six in the golden set and six in
    // `sir.doenet`, which no student's action writes there, so count only
    // here. A section's title is text a reference may read (ADR 0058):
    // its `<title>` child's, or its word, each a given text value: seven
    // in the golden set, which no student's action writes, so count only
    // here. A shape's `draggable` (ADR 0070) is an author's value at its
    // default, which no student's action writes: the four polygons of
    // `polygons.doenet` and the segment of `lines.doenet` count here. A
    // `<repeat>` has a `hide` (ADR 0075): `sir.doenet`'s four repeats
    // count one literal default each. A point's `draggable` (ADR 0070,
    // ADR 0080) is an author's value at its default too: the golden set's
    // thirty points and `sir.doenet`'s 609 count one each here. A
    // section's `collapsible` and its open state (ADR 0084) are author's
    // values at their defaults: the golden set's seven sections and
    // `sir.doenet`'s two count two each here. A button inside a
    // `<triggerSet>` is hidden, a constant: `sir.doenet`'s seven
    // `<updateValue>`s no longer count their `hide` here. An input's
    // `valueChanged` (ADR 0094) is the student's to write: the golden
    // set's twelve inputs and `sir.doenet`'s ten count one each, here and
    // below. A graph's layout (ADR 0100) is three texts settled at load,
    // an author's values at their defaults: the golden set's fourteen
    // graphs and `sir.doenet`'s one count three each here. A `<ref>`'s
    // address and text (ADR 0101) are four given text values no student's
    // action writes: `sir.doenet`'s one ref counts four here. An
    // answer's `justSubmitted` (ADR 0097, amended) is essential, set by
    // its submit and cleared by a tick: the golden set's six answers
    // count one each, here and below. A presentation setting written as
    // a text (ADR 0089, amended 2026-12-03) is a given text at its
    // default, which no student's action writes: a point's, a line's, a
    // curve's, a function's or an input's `labelPosition`, and a graph's
    // two axis-label positions, its label alignment and its grid. The
    // golden set's settings, counting each repeat's copies, are 105, and
    // `sir.doenet`'s, its repeated points among them, 621: they count
    // only here. An `<mrow>` that is not numbered has the empty text as
    // its `equationTag` (ADR 0044, amended), a given text no student's
    // action writes: `sir.doenet`'s six rows count one each here. An
    // award's feedback (`feedbackText`, its first feedback) is a given
    // text no student's action writes: the golden set's six answers count
    // one each here. A `<title>`'s `value` (ADR 0058, amended 2026-12-14)
    // is its text joined, a given text where the title is literal, which
    // no student's action writes: `sir.doenet`'s three titles count one
    // each here. A `<cell>`'s `text`, `math`, `number` and `inHeader`
    // (#2970) are read from its content and its row: where those are
    // literal they are given values no student's action writes, eleven
    // in `sir.doenet`'s twelve cells, here. A text or math input's typed
    // edit (#3277, SAVING-2.4) is three essentials its actions write,
    // `immediateEdit`, `immediateBase` and `immediateValueChanged`: the
    // golden set's nine math inputs and `sir.doenet`'s ten typed inputs
    // count three each here. What an answer's and a section's check-work
    // button says (answer.submit-label) is a given text no student's
    // action writes: the golden set's six answers and seven sections count
    // one each here. A section that does not aggregate carries weight 0,
    // a constant (ANSWERS-1.5): the golden set's four such sections no
    // longer count their weight here. An answer whose awards give no
    // feedback has the empty text as its `feedbacks` (#2991), a given
    // text no student's action writes: the golden set's six answers count
    // one each here.
    // An answer's `numIncorrectSubmissions` (#3760), essential and
    // written by its submit: the golden set's six answers count one each
    // here. An answer's `credit`, recorded at each submission (#3009): the
    // golden set's six answers count one each here. An attribute echoed as a prop (ADR 0124) is planned only where
    // the document reads a prop of its name (ADR 0127): the golden set
    // and sir.doenet read none. A math input's `minWidth`
    // (mathInput.min-width) is its size in its normal form, a given text no
    // student's action writes: the golden set's nine math inputs and
    // `sir.doenet`'s ten count one each here. A graph's `xLabel` and
    // `yLabel` with no label child are blank texts an `<updateValue>`
    // writes, and its `decorative` a given flag (#3000): the golden set's
    // fourteen graphs count three each here. A math input's typed LaTeX
    // (CORE-REQUESTS row 92), essential and written as it is typed: the
    // golden set's nine math inputs count one each, here and below. A
    // fixed extend of a point that no reference names the flag of is a
    // bare copy, held, its flag a constant (#4557): `fixed.doenet`'s `R`
    // no longer counts its own flag here. A line's, a ray's, a circle's
    // and a curve's `draggable` (ADR 0070) is an author's value at its
    // default, as a segment's: the golden set's fourteen count one each
    // here.
    // An input's `focused` (e5531971b), essential and written by a focus
    // action, never saved: the golden set's twelve inputs count one each
    // here. An over-determined circle is a circle (#4167, 8b7c263ce): its
    // given radius, `circles.doenet`'s one, counts here.
    // A circle's `labelPosition` (CORE-REQUESTS row 223) is a given text
    // at its default, as a point's: the twelve of the golden set's
    // thirteen circles that extend no other count one each here.
    // A sticky group's `angleThreshold` (#2866) is an author's value at its
    // default, as its `threshold` is: `sticky.doenet`'s two count one each.
    // A polygon's `allowReflection` (#4065) is an author's value at its
    // default: the four polygons of `polygons.doenet` count one each here.
    // A graph's `size` is its layout, which no reader writes
    // (ATTRIBUTES-2.1, #4076): a constant, so the golden set's thirteen
    // graphs no longer count theirs here.
    // A `<repeatForSequence>` with no `to` has none of its own, but the one
    // its other parameters give: `repeats.doenet`'s four no longer count
    // it here.
    // Nor does it count a `from`, a `step` or a `maxNumber` it doesn't write,
    // now that it is a structural sequence (#3793): 6 fewer.
    // A `hide` is a value a request may set where a reference names
    // `hidden` too (#4771), and the name is matched on any part of a
    // path: `repeats.doenet`'s `$hidden`, a number, makes its thirteen
    // `hide`s count here.
    assert_eq!(golden.0, 622, "the golden set as Context counted it");
    // A label drawn where it is written has an anchor (a label in a
    // graph), two author's values at their defaults: `sir.doenet`'s three
    // legend labels count two each here. A label's `<m>` is its LaTeX, a
    // given text of the label's join as its written text is (#2984):
    // `sir.doenet`'s three count one each. Its one graph's `xLabel`,
    // `yLabel` and `decorative` count one each (#3000).
    // A spreadsheet's grid (ADR 0134) holds what a reader types at each
    // place no `<cell>` fills, essential and written by `onChange`:
    // `sir.doenet`'s table of 202 rows by 4 columns counts its 808 places
    // here, and its four literal heading cells, now text a reader may type
    // over, one each; its spreadsheet's `fixed`, which `onChange` reads,
    // one. Its ten math inputs' typed LaTeX (CORE-REQUESTS row 92), one
    // each, here and below. A conditional's or a feedback's `choice`, which
    // a feedback's `updateWith` press writes (FEEDBACK update-with): its
    // ten, one each.
    // Its ten math inputs' `focused` (e5531971b), one each.
    // Its one legend's `position` (#3989), one.
    // Its one graph's `size` is a constant (#4076).
    assert_eq!(sir.0, 2807, "sir.doenet as Context counted it");
    // A collapsible section's open state is the reader's to write (ADR
    // 0084): one each, where a section is collapsible or may be. An
    // answer's `justSubmitted` (ADR 0097, amended): one each. A typed
    // input's edit, its base and `immediateValueChanged` (#3277): three
    // each, the golden set's nine and `sir.doenet`'s ten. An answer's
    // `numIncorrectSubmissions` (#3760): one each. An answer's `credit`,
    // recorded at each submission (#3009): one each. A circle's radius,
    // which the graph controls' radius field writes (CORE-REQUESTS row
    // 30): `circles.doenet`'s six written radii, one each. A math input's
    // typed LaTeX (CORE-REQUESTS row 92): one each, the golden set's nine.
    // An input's `focused`, which a focus action writes (e5531971b): the
    // golden set's twelve inputs, one each; the over-determined circle's
    // given radius (#4167): one.
    assert!(golden.1 > 0 && golden.1 <= 252, "golden set: {golden:?}");
    // A label's anchor, which a drag of a label drawn in a graph writes:
    // `sir.doenet`'s three legend labels count two each.
    // A spreadsheet's places and its literal cells, which a reader types
    // into (ADR 0134): `sir.doenet`'s 808 places and four heading cells.
    // Its ten math inputs' typed LaTeX (CORE-REQUESTS row 92). Its
    // conditionals' `choice`, which a feedback's `updateWith` writes.
    // Its ten math inputs' `focused` (e5531971b).
    assert!(sir.1 > 0 && sir.1 <= 903, "sir.doenet: {sir:?}");
}
