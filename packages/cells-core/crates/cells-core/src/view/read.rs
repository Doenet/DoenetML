//! What one element reads, as it is described: every cell, so the element
//! is described again when one changes, and every component a prop names
//! as an element (a division's title), which the viewer needs whether or
//! not it is a child. The bridge's `Reads` (`contracts.ts`), in Rust.

use crate::fx::HashSet;
use std::rc::Rc;

use crate::document::{CellIdx, Child, CompIdx, Document, Revealed};
use crate::program::is_missing;

use super::kinds::{TRANSPARENT, is};

/// The blank expression the other cores show for an empty value.
pub(crate) const BLANK: &str = "＿";

/// No element: a component no walk from the root reaches.
pub(crate) const NO_ID: u32 = u32::MAX;

/// The cells and the components one element read.
pub(crate) struct Reader<'d> {
    pub(crate) doc: &'d Document,
    /// Each component's element id, by component index.
    ids: Rc<[u32]>,
    /// Each component's html id, by component index.
    html_ids: Rc<[Option<String>]>,
    /// The host's words in the document's language, by tag.
    words: Rc<std::collections::HashMap<String, String>>,
    /// The cells read, in the order first read.
    pub(crate) deps: Vec<CellIdx>,
    seen: HashSet<CellIdx>,
    /// The components a prop names as an element.
    pub(crate) refs: Vec<CompIdx>,
    /// Whether the element is drawn in a graph: it takes its in-graph
    /// props (the bridge's `inGraph`).
    pub(crate) in_graph: bool,
    /// Whether the host lets correctness show
    /// ([`DisplayFlags::show_correctness`](super::DisplayFlags)).
    pub(crate) shows_correctness: bool,
    /// What is being typed into the element, a math input (#3359), as
    /// [`View::type_latex`](super::View::type_latex) recorded it.
    pub(crate) typed: Option<TypedLatex>,
}

/// LaTeX typed into a math input and not yet entered (#3359): what was
/// typed, the expression the core parsed it to, and the input's expression
/// it was typed over. It shows while the input still holds that
/// expression, so MathQuill is not rewritten under the cursor.
#[derive(Clone, Debug)]
pub(crate) struct TypedLatex {
    pub(crate) latex: String,
    pub(crate) handle: f64,
    pub(crate) base: f64,
    /// Why the LaTeX did not parse, when it did not (CORE-REQUESTS row 37).
    pub(crate) error: Option<String>,
}

impl<'d> Reader<'d> {
    pub(crate) fn new(
        doc: &'d Document,
        ids: Rc<[u32]>,
        html_ids: Rc<[Option<String>]>,
        words: Rc<std::collections::HashMap<String, String>>,
    ) -> Self {
        Reader {
            doc,
            ids,
            html_ids,
            words,
            deps: Vec::new(),
            seen: HashSet::default(),
            refs: Vec::new(),
            in_graph: false,
            shows_correctness: true,
            typed: None,
        }
    }

    /// The html id of `c`, as its element's `htmlId`, if it has one.
    pub(crate) fn html_id(&self, c: CompIdx) -> Option<&str> {
        self.html_ids.get(c.index())?.as_deref()
    }

    /// The word for `tag` in the document's language, else `english`.
    pub(crate) fn word(&self, tag: &str, english: &str) -> String {
        self.words
            .get(tag)
            .cloned()
            .unwrap_or_else(|| english.to_string())
    }

    /// The value of `cell`, recorded.
    #[cfg_attr(feature = "testing", track_caller)]
    pub(crate) fn cell(&mut self, cell: CellIdx) -> f64 {
        if self.seen.insert(cell) {
            self.deps.push(cell);
            #[cfg(feature = "testing")]
            unkept::note(self.doc, cell);
        }
        self.doc
            .cells
            .get(cell.index())
            .copied()
            .unwrap_or(f64::NAN)
    }

    /// Record `cell`, one the core read for what it told the view: the
    /// value is the core's, not read here.
    pub(crate) fn follow(&mut self, cell: CellIdx) {
        if self.seen.insert(cell) {
            self.deps.push(cell);
        }
    }

    /// Record the settings written with a reference that describing `c` may
    /// read ([`Document::attr_through`]): its own, those of what it is in
    /// (a cascade's `boxAll`), and those of its parts and theirs (a
    /// table's column's).
    pub(crate) fn follow_settings(&mut self, c: CompIdx) {
        if self.doc.loaded.given_settings.is_empty() && self.doc.components.chosen.is_empty() {
            return;
        }
        let mut read = vec![c];
        let mut up = self.doc.parent(c);
        while let Some(p) = up {
            read.push(p);
            up = self.doc.parent(p);
        }
        let parts = |of: CompIdx| {
            self.doc.children(of).filter_map(|k| match k {
                Child::Component(k) => Some(k),
                _ => None,
            })
        };
        for k in parts(c) {
            read.push(k);
            read.extend(parts(k));
        }
        for k in read {
            for cell in self.doc.setting_reads(k) {
                self.follow(cell);
            }
        }
    }

    /// The value of `cell`, recorded, where the load keeps it; none where
    /// it doesn't, and the caller says what stands for it: the default, or
    /// what is written.
    pub(crate) fn kept(&mut self, cell: CellIdx) -> Option<f64> {
        self.doc.keeps(cell).then(|| self.cell(cell))
    }

    /// [`kept`](Self::kept) of the prop `name` of `c`, none too when its
    /// type has none.
    pub(crate) fn kept_prop(&mut self, c: CompIdx, name: &str) -> Option<f64> {
        let cell = self.prop_cell(c, name)?;
        self.kept(cell)
    }

    /// The element id of a component a prop names, recorded; none for a
    /// component no walk reaches.
    pub(crate) fn id_of(&mut self, c: CompIdx) -> Option<u32> {
        if !self.refs.contains(&c) {
            self.refs.push(c);
        }
        self.ids.get(c.index()).copied().filter(|&id| id != NO_ID)
    }

    /// The cell of the single-cell prop `name` of `c`, or none when its
    /// type has no such prop.
    pub(crate) fn prop_cell(&self, c: CompIdx, name: &str) -> Option<CellIdx> {
        prop_cell(self.doc, c, name)
    }

    /// The number prop `name` of `c`; NaN when its type has none.
    #[cfg_attr(feature = "testing", track_caller)]
    pub(crate) fn num(&mut self, c: CompIdx, name: &str) -> f64 {
        match self.prop_cell(c, name) {
            Some(cell) => self.cell(cell),
            None => f64::NAN,
        }
    }

    /// Whether `cell` holds the missing value (ADR 0046), recorded.
    #[cfg_attr(feature = "testing", track_caller)]
    pub(crate) fn missing_cell(&mut self, cell: CellIdx) -> bool {
        is_missing(self.cell(cell))
    }

    /// Whether the prop `name` of `c` holds the missing value.
    #[cfg_attr(feature = "testing", track_caller)]
    pub(crate) fn missing(&mut self, c: CompIdx, name: &str) -> bool {
        match self.prop_cell(c, name) {
            Some(cell) => self.missing_cell(cell),
            None => false,
        }
    }

    #[cfg_attr(feature = "testing", track_caller)]
    pub(crate) fn bool(&mut self, c: CompIdx, name: &str) -> bool {
        self.num(c, name) == 1.0
    }

    /// The text prop `name` of `c`; the blank when it is missing.
    #[cfg_attr(feature = "testing", track_caller)]
    pub(crate) fn text(&mut self, c: CompIdx, name: &str) -> String {
        if self.missing(c, name) {
            return BLANK.to_string();
        }
        let id = self.num(c, name);
        if id.is_nan() {
            String::new()
        } else {
            string(self.doc, id)
        }
    }

    /// How the cascade above `c` shows it (ADR 0062). The cells the core
    /// read are recorded, so a step revealed describes the element again.
    pub(crate) fn revealed(&mut self, c: CompIdx) -> Revealed {
        if !governed_by_cascade(self.doc, c) {
            return Revealed::Shown;
        }
        for cell in self.doc.reveal_reads(c) {
            self.follow(cell);
        }
        self.doc.revealed(c)
    }

    /// Whether a click on `c` presses something; the cells the core read
    /// are recorded, so an action shown or hidden, an index that names
    /// another or a `fixed` that turns describes it again (#5809, #5801).
    pub(crate) fn click_target(&mut self, c: CompIdx) -> bool {
        let mut reads = Vec::new();
        let is_one = self.doc.click_target_reading(c, &mut reads);
        for cell in reads {
            self.follow(cell);
        }
        is_one
    }

    /// The number `c` takes from its document-wide counter (ADR 0044),
    /// none when it takes none; the cells the core read are recorded, so
    /// a case that switches describes it again.
    pub(crate) fn counter(&mut self, c: CompIdx) -> Option<usize> {
        for cell in self.doc.counter_reads(c) {
            self.follow(cell);
        }
        self.doc.counter_number(c)
    }
}

/// The cell of the single-cell prop `name` of `c` (its type table's), or
/// none when its type has no such prop: what the bridge's `table.cell`
/// reads. An echo (ADR 0124) is none: it is for references, and the
/// renderer reads the attribute as written.
pub(crate) fn prop_cell(doc: &Document, c: CompIdx, name: &str) -> Option<CellIdx> {
    let i = doc
        .component_type(c)
        .prop_defs()
        .iter()
        .position(|p| p.name == name && p.echo.is_none())?;
    doc.comp_cells(c).get(i).copied()
}

/// The cells of `c` after its type table's props (a polygon's vertices, a
/// sort's order): what the bridge's `table.listCells` reads.
pub(crate) fn list_cells(doc: &Document, c: CompIdx) -> &[CellIdx] {
    let n = doc.component_type(c).prop_defs().len();
    doc.comp_cells(c).get(n..).unwrap_or(&[])
}

/// The text a text cell's value names: a string of the table, or a text
/// typed at runtime. A value that names none (a number in a text cell, as
/// a restored state can leave, #3552) is the empty text: the view never
/// panics on a cell's value.
pub(crate) fn string(doc: &Document, id: f64) -> String {
    doc.text_of(id).unwrap_or("").to_string()
}

/// Whether `c` is of the type whose tag is `tag`.
pub(crate) fn is_tag(doc: &Document, c: CompIdx, tag: &str) -> bool {
    doc.component_type(c).tag() == tag
}

/// The children of `c` it supersedes (REFERENCES-1.7): of a child its
/// type uses only one of, each but the last, as the compile pass marks
/// them (`ComponentType::superseded`).
pub(crate) fn superseded_children(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    let children: Vec<(CompIdx, crate::components::ComponentType)> = doc
        .children(c)
        .filter_map(|child| match child {
            Child::Component(k) => Some((k, doc.component_type(k))),
            _ => None,
        })
        .collect();
    doc.component_type(c).superseded(children.into_iter())
}

/// The child of `c` of type `tag` that it uses: of several, the one not
/// superseded (REFERENCES-1.7), the last written.
pub(crate) fn kept_child(doc: &Document, c: CompIdx, tag: &str) -> Option<CompIdx> {
    let superseded = superseded_children(doc, c);
    children_of_type(doc, c, tag)
        .into_iter()
        .find(|k| !superseded.contains(k))
}

/// The child of type `tag` that describes `c`, its title, caption or short
/// description: the last one written (REFERENCES-1.7), one in a group, a
/// repeat or the case shown there included, which `c` reads as if written
/// in it (PLACEMENT-1.1).
pub(crate) fn described_by(r: &mut Reader<'_>, c: CompIdx, tag: &str) -> Option<CompIdx> {
    let doc = r.doc;
    super::layout::child_components(doc, c)
        .into_iter()
        .rfind(|&k| is_tag(doc, k, tag) && !in_a_case_not_shown(r, k, c))
}

/// Whether `k` is in a case not shown of a conditional in `c`.
fn in_a_case_not_shown(r: &mut Reader<'_>, k: CompIdx, c: CompIdx) -> bool {
    let mut at = r.doc.parent(k);
    while let Some(p) = at.filter(|&p| p != c) {
        if is_tag(r.doc, p, "case") && r.num(p, "active") != 1.0 {
            return true;
        }
        at = r.doc.parent(p);
    }
    false
}

/// The component children of `c` of type `tag`.
pub(crate) fn children_of_type(doc: &Document, c: CompIdx, tag: &str) -> Vec<CompIdx> {
    doc.children(c)
        .filter_map(|child| match child {
            Child::Component(k) if is_tag(doc, k, tag) => Some(k),
            _ => None,
        })
        .collect()
}

/// A literal on/off attribute: on when written as anything but `false`,
/// on `c`, else on what it is a copy of (ADR 0024).
pub(crate) fn flag(doc: &Document, c: CompIdx, name: &str) -> bool {
    doc.attr_through(c, name)
        .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"))
}

/// The nearest ancestor of `c` that stands as more than its children.
pub(crate) fn shown_parent(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if !is(doc.component_type(at), TRANSPARENT) {
            break;
        }
        p = doc.parent(at);
    }
    p
}

/// Whether a cascade may govern how `c` is shown (ADR 0062): it is a
/// message, or a cascade is the nearest ancestor that stands as more than
/// its children.
pub(crate) fn governed_by_cascade(doc: &Document, c: CompIdx) -> bool {
    is_tag(doc, c, "cascadeMessage")
        || shown_parent(doc, c).is_some_and(|p| is_tag(doc, p, "cascade"))
}

/// Whether `row` is hidden by a hide of its own, as the entry of a list of
/// values it is: the one of the component it comes from, through a copy of
/// the list, a list written in the list and an ordered list, and not of a
/// list or a group around that component. None where `row` is no made row
/// of a list, or one made from no component.
fn entry_own_hidden(r: &mut Reader<'_>, row: CompIdx, depth: usize) -> Option<bool> {
    let doc = r.doc;
    let list = doc.parent(row)?;
    if doc.component_type(list).live_len().is_some() {
        let k = component_children(doc, list).position(|k| k == row)?;
        return Some(own_hide_cell(r, list, k));
    }
    if depth > 32 {
        return None;
    }
    // One with a hide of its own says for itself, where the caller reads it.
    let cell = r.prop_cell(row, "hide")?;
    let v = r.kept(cell).unwrap_or(f64::NAN);
    if !v.is_nan() && !(v == 0.0 && cell.index() < doc.n_const) {
        return None;
    }
    if let Some(source) = doc.copied_row(row) {
        return Some(shows_hidden(r, source, depth + 1));
    }
    let &(mut of, j) = doc.components.hidden_with.get(&row)?;
    // The hide of a `<group>` or a conditional is around the entry, the one
    // component in it (INHERITANCE-2.4).
    while let Some(inner) = held_by(r, of) {
        of = inner;
    }
    if doc.component_type(of).entry_row().is_none() {
        return Some(hidden_by_hide(r, of));
    }
    list_entry_hidden(r, of, j as usize, depth + 1)
}

/// Whether what shows row `row` of a list, by a reference or a copy, is
/// hidden with it ([`entry_own_hidden`]), a component written in the list
/// by its `hide`.
fn shows_hidden(r: &mut Reader<'_>, row: CompIdx, depth: usize) -> bool {
    entry_own_hidden(r, row, depth).unwrap_or_else(|| hidden_by_hide(r, row))
}

/// Whether entry `k` (0-based) of `list` is hidden by a hide of its own
/// ([`entry_own_hidden`]). None where the list has no row for it.
fn list_entry_hidden(r: &mut Reader<'_>, list: CompIdx, k: usize, depth: usize) -> Option<bool> {
    let doc = r.doc;
    if doc.component_type(list).live_len().is_some() {
        return Some(own_hide_cell(r, list, k));
    }
    // Its rows are its entries, one each.
    let shape = doc.components.shape(list);
    let n = shape.list_len(doc.comp_cells(list).len());
    if component_children(doc, list).count() != n {
        return None;
    }
    let row = component_children(doc, list).nth(k)?;
    Some(shows_hidden(r, row, depth))
}

/// Entry `k`'s (0-based) own hide in capped list `list`: an ordered list
/// keeps each in a cell (#2982); another's is that of the component that
/// gives the entry (an item of a repeat written in it).
fn own_hide_cell(r: &mut Reader<'_>, list: CompIdx, k: usize) -> bool {
    let cells = r.doc.comp_cells(list);
    let slot = r
        .doc
        .components
        .shape(list)
        .own_hide_slots(cells.len())
        .nth(k);
    let row = component_children(r.doc, list).nth(k);
    if let Some((of, _)) = row.and_then(|row| match slot {
        Some(_) => operand_shown(r, row, 0),
        None => giver(r, row, 0),
    }) {
        return hidden_by_its_own(r, of);
    }
    slot.and_then(|slot| cells.get(slot).copied())
        // One the load doesn't keep hides nothing.
        .and_then(|cell| r.kept(cell))
        .is_some_and(|v| !v.is_nan() && v != 0.0)
}

/// The component children of `c`, in order.
fn component_children(doc: &Document, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
    doc.component_children(c)
}

/// The component `<group>` `c` of one holds, or the one alone in the case
/// conditional `c` shows, or in case `c`. None for any other, and for a case
/// with text.
fn held_by(r: &mut Reader<'_>, c: CompIdx) -> Option<CompIdx> {
    let doc = r.doc;
    let ty = doc.component_type(c);
    if ty.plays(crate::components::Role::Group) {
        return component_children(doc, c).next();
    }
    let case = match ty.tag() {
        "case" => c,
        "conditionalContent" => component_children(doc, c).find(|&k| r.num(k, "active") == 1.0)?,
        _ => return None,
    };
    let mut held = doc
        .children(case)
        .filter(|k| !matches!(k, Child::Text(t) if t.trim().is_empty()));
    match (held.next(), held.next()) {
        (Some(Child::Component(k)), None) => Some(k),
        _ => None,
    }
}

/// The component whose value row `row` of a list that orders its operands
/// (a `<sort>`) shows now, with whether the repeat or select it is an item
/// of is hidden. None where no component gives it.
pub(super) fn operand_shown(
    r: &mut Reader<'_>,
    row: CompIdx,
    depth: usize,
) -> Option<(CompIdx, bool)> {
    let doc = r.doc;
    let list = doc.parent(row)?;
    let Some(operands) = doc.components.operands.get(&list) else {
        let source = (depth <= 32).then(|| doc.copied_row(row)).flatten()?;
        return operand_shown(r, source, depth + 1);
    };
    let k = component_children(doc, list).position(|x| x == row)?;
    let order = r.cell(*doc.prop_cells(list, "componentOrder")?.get(k)?);
    if order.is_nan() || order < 1.0 {
        return None;
    }
    let at = order as usize - 1;
    let around = doc.components.operand_around.get(&(list, at as u32));
    let of = match (*operands.get(at)?)? {
        (of, None) => of,
        // The entry a conditional gives, in the list the parser makes of it.
        (of, Some(j)) => {
            let made = component_children(doc, of).nth(j as usize)?;
            let (of, hidden) = giver(r, made, depth + 1)?;
            return Some((of, hidden || around.is_some_and(|&c| hidden_by_hide(r, c))));
        }
    };
    let mut hidden = around.is_some_and(|&c| hidden_by_hide(r, c));
    // What stands for a conditional is what its case holds.
    let mut of = around.and_then(|&c| held_by(r, c)).unwrap_or(of);
    while let Some(inner) = held_by(r, of) {
        hidden = hidden || hidden_by_hide(r, of);
        of = inner;
    }
    Some((of, hidden))
}

/// Whether type `ty` is a list over a value.
fn whole_list(ty: crate::components::ComponentType) -> bool {
    use crate::components::Role;
    ty.is_over_value() || ty.plays(Role::WrittenTexts) || ty.plays(Role::WrittenBooleans)
}

/// The item of a list over a value that joins several (`$e $h`) that `c`
/// is, or is again, in a list that is that list again or named by its index,
/// with whether by its index. None for any other.
fn joined_row(doc: &Document, c: CompIdx) -> Option<(CompIdx, bool)> {
    // An entry named by its index (`$w[3]`) is the item it names.
    let named = doc.referent(c).filter(|&of| {
        doc.component_type(of) == doc.component_type(c)
            && doc
                .parent(of)
                .is_some_and(|l| doc.components.pieces.contains_key(&l))
    });
    let by_index = named.is_some();
    let mut at = named.unwrap_or(c);
    for _ in 0..32 {
        let list = doc.parent(at)?;
        if doc.component_type(list).live_len().is_some() {
            return None;
        }
        if doc.components.pieces.contains_key(&list) {
            return Some((at, by_index));
        }
        let of = doc
            .referent(list)
            .or_else(|| doc.components.settings_from.get(&list).copied())
            .filter(|&of| doc.component_type(of) == doc.component_type(list))?;
        let k = component_children(doc, list).position(|k| k == at)?;
        at = component_children(doc, of).nth(k)?;
    }
    None
}

/// The component that gives row `row` of a capped list its value: the one a
/// piece of the list (a `<repeat>` written in it) holds at the row's place,
/// with whether one around it, up to the piece, is hidden. A copy of the
/// list is as the list. None where no component gives it, or where the row
/// is the list's own child, which says for itself.
fn giver(r: &mut Reader<'_>, row: CompIdx, depth: usize) -> Option<(CompIdx, bool)> {
    let doc = r.doc;
    let list = doc.parent(row)?;
    let Some(pieces) = doc.components.pieces.get(&list) else {
        let source = (depth <= 32).then(|| doc.copied_row(row)).flatten()?;
        return giver(r, source, depth + 1);
    };
    if pieces.contains(&Some(row)) {
        return None;
    }
    let mut j = component_children(doc, list).position(|k| k == row)? as u32;
    for piece in pieces {
        match piece {
            Some(of) => {
                if let Some(given) = given_by(r, *of, &mut j) {
                    return Some(given);
                }
            }
            None if j == 0 => return None,
            None => j -= 1,
        }
    }
    None
}

/// The component that is entry `j` (0-based) of `c` read whole into a list,
/// as `Document::entry_component` finds it, with whether one around it, `c`
/// the last, is hidden. Counts `j` down by the entries `c` gives, and is
/// None when it gives no such entry.
fn given_by(r: &mut Reader<'_>, c: CompIdx, j: &mut u32) -> Option<(CompIdx, bool)> {
    let doc = r.doc;
    let ty = doc.component_type(c);
    // An input's value, or an item of its list, is a value made from the
    // input, shown wherever it is (INHERITANCE-1.5): no component gives it.
    if ty.tag() == "mathInput" {
        let n = match doc.input_items(c) {
            Some(cell) => r.kept(cell).map_or(0, |n| n.max(0.0) as u32),
            None => 1,
        };
        *j = j.checked_sub(n).unwrap_or(u32::MAX);
        return None;
    }
    if ty.entry_row().is_some()
        || ty.plays(crate::components::Role::Group)
        || ty.lists_items()
        || ty.gathers_components()
    {
        let live = ty
            .live_len()
            .and_then(|pi| doc.comp_cells(c).get(pi).copied())
            .and_then(|cell| r.kept(cell))
            .map_or(usize::MAX, |n| n.max(0.0) as usize);
        for k in component_children(doc, c).take(live) {
            if let Some((of, around)) = given_by(r, k, j) {
                return Some((of, around || hidden_by_hide(r, c)));
            }
        }
        return None;
    }
    if ty.tag() == "conditionalContent"
        && let Some(k) = held_by(r, c)
    {
        let (of, around) = given_by(r, k, j)?;
        return Some((of, around || hidden_by_hide(r, c)));
    }
    if *j == 0 {
        // A row of a list there that a component gives in turn.
        return Some(giver(r, c, 0).unwrap_or((c, false)));
    }
    *j -= 1;
    None
}

/// [`hidden_by_hide`] for the document's own text, which records no reads.
pub(crate) fn hides(doc: &Document, c: CompIdx) -> bool {
    hidden_by_hide(
        &mut Reader::new(doc, Rc::from([]), Rc::from([]), Rc::default()),
        c,
    )
}

/// Whether `c` is hidden by its `hide`: the nearest of it and its
/// referents whose `hide` cell is given (not NaN) says, so an extend of a
/// hidden value is hidden unless it says `hide="false"` (ADR 0071); one
/// made from its referent's value, of another type, is shown wherever it
/// is (INHERITANCE-1.5). A collect's copy is hidden when the collect's
/// `hide` is true; its `hide="false"` doesn't reveal a hidden source
/// (INHERITANCE-1.5).
pub(crate) fn hidden_by_hide(r: &mut Reader<'_>, c: CompIdx) -> bool {
    let doc = r.doc;
    if let Some(p) = doc.parent(c)
        && is_tag(doc, p, "collect")
    {
        let v = r.kept_prop(p, "hide").unwrap_or(f64::NAN);
        // A constant one whose collect only a list reads is as written.
        let written = || {
            doc.attr_text(p, "hide")
                .is_some_and(|t| t.trim().is_empty() || t.trim().eq_ignore_ascii_case("true"))
        };
        if (!v.is_nan() && v != 0.0) || (v.is_nan() && written()) {
            return true;
        }
    }
    hidden_by_its_own(r, c)
}

/// [`hidden_by_hide`], but for the `hide` of a collect `c` is a copy of,
/// which is around it: a reference to the entry it is shows it
/// (INHERITANCE-2.4).
fn hidden_by_its_own(r: &mut Reader<'_>, c: CompIdx) -> bool {
    let doc = r.doc;
    // A row a copy of a list made, with no `hide` of its own, is hidden as
    // the copied list's row at its place is (LISTS-1.5): a reference to
    // the list keeps a hidden entry hidden. A made row writes nothing, so
    // its `hide` of 0 is a constant, none of its own (ADR 0133). One whose
    // `hide` is computed (a module copy's element, its source's `hide`
    // read where the copy is) says for itself: its source's, read with
    // the source's attributes, is not its (CORE-REQUESTS row 166).
    let own = r
        .prop_cell(c, "hide")
        .map(|cell| (cell, r.kept(cell).unwrap_or(f64::NAN)));
    // A capped list's row (ADR 0129) is hidden past its own live length,
    // whatever its source's is: a module copy's list attribute (ADR 0117,
    // amended) holds its own count of entries, not its original's.
    let capped_row = doc
        .parent(c)
        .is_some_and(|p| doc.component_type(p).live_len().is_some());
    if capped_row && own.is_some_and(|(_, v)| !v.is_nan() && v != 0.0) {
        return true;
    }
    let no_own = own.is_none_or(|(cell, v)| v.is_nan() || (v == 0.0 && cell.index() < doc.n_const));
    // A tag written in a list whose `maxNumber` follows a value has no cell
    // that says it is past it, as a row the list makes does (ATTRIBUTES-1.2,
    // #5412). Only where each child is one item: a list among them may hold
    // none or several.
    if capped_row
        && no_own
        && let Some(list) = doc.parent(c)
        && let Some(pi) = doc.component_type(list).live_len()
        && let Some(n) = (doc.comp_cells(list).get(pi)).and_then(|&n| r.kept(n))
        && component_children(doc, list)
            .position(|k| k == c)
            .is_some_and(|k| k as f64 >= n)
        && component_children(doc, list).all(|k| {
            let ty = doc.component_type(k);
            ty.entry_row().is_none() && !is(ty, TRANSPARENT)
        })
    {
        return true;
    }
    // A copy of a module plans what it holds anew, with the attributes
    // the copy writes (COPIES-1.12): the `hide` of an element it copies
    // from the module is read with those, a constant where they make one
    // (`b="false"`), and is its own, not the module's (#4881). A row a
    // copy of a list in it makes, whose source is in the copy, is not.
    if let Some((_, v)) = own
        && !v.is_nan()
        && let Some(source) = doc.copied_row(c).or_else(|| doc.referent(c))
        && std::iter::successors(doc.parent(c), |&p| doc.parent(p))
            .filter(|&p| is_tag(doc, p, "module"))
            .filter_map(|p| doc.referent(p))
            .any(|module| {
                std::iter::successors(doc.parent(source), |&p| doc.parent(p)).any(|p| p == module)
            })
    {
        return v != 0.0;
    }
    // A copy of a repeat makes iterations of its own, from what is
    // written (ADR 0128): what it holds is not a row of its referent's.
    if !capped_row
        && no_own
        && !doc
            .parent(c)
            .is_some_and(|p| doc.component_type(p).def().flags.rebuilt_on_copy)
        && let Some(source) = doc.copied_row(c)
    {
        return hidden_by_hide(r, source);
    }
    // A list over a value that is another again (`<list>$e</list>`,
    // `<list extend="$e"/>`) is hidden with it unless it says otherwise.
    if own.is_none_or(|(_, v)| v.is_nan())
        && whole_list(doc.component_type(c))
        && let Some(of) = doc
            .referent(c)
            .or_else(|| doc.components.settings_from.get(&c).copied())
        && whole_list(doc.component_type(of))
        && hidden_by_hide(r, of)
    {
        return true;
    }
    // So is an item of a list over a value that joins several (`$e $h`).
    let joined = (!capped_row).then(|| joined_row(doc, c)).flatten();
    // A capped list's live row is hidden while what gives it is: a
    // component an iteration writes, or the repeat (LISTS-1.5).
    if (capped_row || joined.is_some())
        && own.is_none_or(|(_, v)| v == 0.0 || v.is_nan())
        && let Some((of, around)) =
            giver(r, joined.map_or(c, |(at, _)| at), 0).or_else(|| operand_shown(r, c, 0))
        // An entry named by its index is hidden by its own `hide` alone.
        && (around && joined.is_none_or(|(_, by_index)| !by_index) || hidden_by_hide(r, of))
    {
        return true;
    }
    // A row a component written or named in its list gives (`$h`, a list
    // written in it) is hidden while that component is, or while the
    // component's own row at its place is (#4278).
    if !capped_row
        && no_own
        && let Some(&(mut of, j)) = doc.components.hidden_with.get(&c)
    {
        if hidden_by_hide(r, of) {
            return true;
        }
        if let Some(&choice) = doc.components.hidden_around.get(&c)
            && hidden_by_hide(r, choice)
        {
            return true;
        }
        // Or while the component in a `<group>` of one, or in the case
        // shown, is.
        while let Some(inner) = held_by(r, of) {
            of = inner;
            if hidden_by_hide(r, of) {
                return true;
            }
        }
        let ty = doc.component_type(of);
        let at = if ty.entry_row().is_some() {
            component_children(doc, of).nth(j as usize)
        } else if ty.lists_items() {
            // One of what a collect gathers.
            given_by(r, of, &mut { j }).map(|(at, _)| at)
        } else {
            None
        };
        if at.is_some_and(|at| hidden_by_hide(r, at)) {
            return true;
        }
    }
    // One written as an element says by any `hide` it writes.
    let writes_none = no_own
        && (doc.components.dast_node[c.index()].is_none() || own.is_none_or(|(_, v)| v.is_nan()));
    if writes_none
        && let Some(&(list, k)) = doc.components.entry_of.get(&c)
        && let Some(hidden) = list_entry_hidden(r, list, k as usize, 0)
    {
        return hidden;
    }
    // A row of a list an entry of another gives (`<list>$l[2]</list>`) is
    // hidden as that entry is; a property of the entry is a value, shown.
    if no_own
        && doc.entry_list(c).is_some()
        && let Some(&(list, k)) = doc.components.row_of_entry.get(&c)
        && let Some(true) = list_entry_hidden(r, list, k as usize, 0)
    {
        return true;
    }
    // A reference to an entry of a list (`$s[k]`) is hidden while the entry
    // is by its own hide, not by what is around it (LISTS-1.5, LISTS-2.4,
    // #2982).
    if doc.components.shown_as_value.contains(&c) {
        return false;
    }
    // One with a `hide` written on it says for itself, whatever a source
    // that a copied container made is (INHERITANCE-1.12, #6004).
    let written = !no_own && doc.attr_text(c, "hide").is_some();
    let mut x = doc.referent(c).filter(|_| !written);
    let mut seen = 0;
    while let Some(at) = x {
        if let Some(hidden) = entry_own_hidden(r, at, 0) {
            return hidden;
        }
        seen += 1;
        if seen > doc.n_components() {
            break;
        }
        x = doc.referent(at);
    }
    if doc.shows_a_vertex(c) {
        return false;
    }
    let mut k = Some(c);
    while let Some(at) = k {
        let Some(cell) = r.prop_cell(at, "hide") else {
            return false;
        };
        let v = r.kept(cell).unwrap_or(f64::NAN);
        if !v.is_nan() {
            return v != 0.0;
        }
        // Not given, but written on it as a literal: an answer's extend,
        // whose props alias its referent's, is shown as it says (#4590).
        if let Some(text) = doc.attr_text(at, "hide") {
            match text.trim().to_ascii_lowercase().as_str() {
                "" | "true" => return true,
                "false" => return false,
                _ => {}
            }
        }
        // Made from its referent's value or a prop of it (`$mi` of an
        // input), not an extend of it: shown wherever it is
        // (INHERITANCE-1.5), as the core's `hidden_value` has it.
        let referent = doc.referent(at);
        // A label's text is drawn as the label is (INHERITANCE-1.9).
        if referent.is_some_and(|rf| {
            doc.component_type(rf) != doc.component_type(at) && !is_tag(doc, rf, "label")
        }) {
            return false;
        }
        k = referent;
    }
    false
}

/// The cells the view read that the load doesn't keep: a value the view
/// sends must be one the pruned load computes, or the reader sees another
/// than the author wrote. A test takes them after describing a document.
#[cfg(feature = "testing")]
pub mod unkept {
    use crate::document::{CellIdx, Document};
    use std::cell::RefCell;
    use std::panic::Location;

    thread_local! {
        static READS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Record a read of `cell` where the load doesn't keep it.
    #[track_caller]
    pub(super) fn note(doc: &Document, cell: CellIdx) {
        if !doc.keeps(cell) {
            let at = Location::caller();
            READS.with_borrow_mut(|r| r.push(format!("{}:{}", at.file(), at.line())));
        }
    }

    /// The reads recorded on this thread since the last take: where in
    /// the view each is.
    pub fn take() -> Vec<String> {
        READS.with_borrow_mut(std::mem::take)
    }
}
