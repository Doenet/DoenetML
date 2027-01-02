//! The flat DAST a viewer is sent, and what each tick changes in it (ADR
//! 0120, step 5): element ids by stable component identity, what the
//! host's flags withhold, the walk from the root, and the diff after a
//! tick. The TypeScript bridge's work (`packages/doenetml-worker/src/
//! cells/bridge.ts`), moved into the core; the flat DAST is where the core
//! decides what a viewer may see.
//!
//! A [`View`] lives beside a [`Document`] and is handed it on every call:
//! the document is the state, the view what was sent of it.

mod elements;
mod graph;
mod ids;
mod inputs;
mod jumps;
pub(crate) mod kinds;
mod layout;
mod matching;
mod math;
mod permission;
#[cfg(feature = "testing")]
pub use read::unkept;
pub(crate) mod read;
mod refine;
mod rest;
mod sampler;
mod submission;
mod tree;
mod values;

use crate::fx::HashMap;
use crate::order::Gather;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::api::{
    Child, Element, ElementChange, ElementParts, Flags, SolutionDisplayMode, Tree, TreeChanges,
};
use crate::document::{BoxPlace, CellIdx, CompIdx, Document};
use crate::{DiagnosticKind, TickOutcome};

pub use elements::ported_tags;
use read::NO_ID;
pub use submission::SubmittedResponse;

/// The host's flags that decide what the view withholds (#2937): a hidden
/// hint's, feedback's or solution's content is never sent, nor is the
/// credit that `show_correctness` false hides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayFlags {
    /// Whether credit is sent.
    pub show_correctness: bool,
    /// Whether a `<feedback>` is sent.
    pub show_feedback: bool,
    /// Whether a hint is sent.
    pub show_hints: bool,
    /// How solutions are sent.
    pub solution_display_mode: SolutionDisplayMode,
}

impl Default for DisplayFlags {
    /// The flags that hide nothing: the JavaScript core's defaults.
    fn default() -> Self {
        DisplayFlags {
            show_correctness: true,
            show_feedback: true,
            show_hints: true,
            solution_display_mode: SolutionDisplayMode::Button,
        }
    }
}

impl From<&Flags> for DisplayFlags {
    fn from(flags: &Flags) -> Self {
        let all = DisplayFlags::default();
        DisplayFlags {
            show_correctness: flags.show_correctness.unwrap_or(all.show_correctness),
            show_feedback: flags.show_feedback.unwrap_or(all.show_feedback),
            show_hints: flags.show_hints.unwrap_or(all.show_hints),
            solution_display_mode: flags
                .solution_display_mode
                .unwrap_or(all.solution_display_mode),
        }
    }
}

/// The boxes of the errors no `_error` component shows (DIAGNOSTICS-1.2)
/// at one component: the diagnostics' indices, by place.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Boxes {
    instead: Vec<usize>,
    before: Vec<usize>,
    after: Vec<usize>,
}

/// The host's words in the language of each document in the document, by its
/// `lang` in lower case (#5574).
pub type NestedWords = std::collections::HashMap<String, std::collections::HashMap<String, String>>;

/// What a viewer was sent of a document, and how to send what changed.
#[derive(Debug, Default)]
pub struct View {
    flags: DisplayFlags,
    /// The host's words in the document's language, by tag: a division's
    /// label, a solution's toggle. Empty in English.
    words: Rc<std::collections::HashMap<String, String>>,
    /// Those of the documents in it; empty where none writes a language.
    nested_words: HashMap<String, Rc<std::collections::HashMap<String, String>>>,
    /// Element id by stable component key, for the life of the document.
    id_by_key: HashMap<String, u32>,
    /// This build's component of each element id, and the reverse
    /// ([`NO_ID`] for a component no walk reaches).
    comp_by_id: HashMap<u32, CompIdx>,
    ids: Rc<[u32]>,
    /// Whether each element is inside a graph (it takes its in-graph props).
    in_graph: HashMap<u32, bool>,
    /// The elements as last sent, by id.
    sent: BTreeMap<u32, Element>,
    /// Which of the document's diagnostics each error box shows, by the
    /// box's id ([`View::error_diagnostic`]).
    error_diagnostics: BTreeMap<u32, u32>,
    /// The error boxes whose diagnostic moved since the last diff.
    diagnostic_moved: BTreeSet<u32>,
    /// The cells each element read, and for each cell the elements that
    /// read it.
    deps: HashMap<u32, Vec<CellIdx>>,
    readers: HashMap<CellIdx, BTreeSet<u32>>,
    /// The elements each element's props name (a division's title).
    refs: HashMap<u32, Vec<u32>>,
    /// The document's diagnostics, read per build.
    diagnostics: crate::diagnostics::Diagnostics,
    /// The error boxes by the component each goes at, placed at each build
    /// and again when a cell of `shown_by` changes.
    boxes: HashMap<CompIdx, Boxes>,
    /// The cells that say what the document shows, which is what decides
    /// where its error boxes go: empty with no error. Per build.
    shown_by: crate::fx::HashSet<CellIdx>,
    /// The nodes whose error has a box placed elsewhere: their own error
    /// component is not drawn too (an award made by reference, boxed
    /// before its answer, ANSWERS-2.2). Per build.
    boxed_elsewhere: crate::fx::HashSet<crate::dast::NodeId>,
    /// The cells of the props of what the flags withhold: what a
    /// reference to one of those props reads (`$h.title` while hints are
    /// off, #3307). Per build.
    withheld_cells: crate::fx::HashSet<CellIdx>,
    /// What each element described again this tick was before it, kept
    /// while a tick describes them.
    before: Option<BTreeMap<u32, Option<Element>>>,
    /// Each component's html id in this build, by component index.
    html_id_of: Rc<[Option<String>]>,
    /// The opaque html ids handed out, for the life of the view.
    opaque: ids::Opaque,
    /// What is being typed into each math input (#3359), and the inputs
    /// whose typing changed since the last tick, described again at it.
    typed: HashMap<CompIdx, read::TypedLatex>,
    typed_changed: Vec<CompIdx>,
}

/// Whether what the view draws of `p` has no place for its child `child`:
/// it draws no children, or not that one.
fn draws_without(doc: &Document, p: CompIdx, child: CompIdx) -> bool {
    elements::contract(doc.component_type(p))
        .is_some_and(|k| k.no_children || k.only_children.is_some_and(|keep| !keep(doc, child)))
}

impl View {
    /// A view of `doc` under the host's `flags`, with `words`, the
    /// document's language's words by tag (`CellsWords.bridge`).
    pub fn new(
        doc: &Document,
        flags: DisplayFlags,
        words: std::collections::HashMap<String, String>,
    ) -> View {
        View::with_salt(doc, flags, words, 0)
    }

    /// [`View::new`], with `salt`, the host's entropy, keying the opaque
    /// html ids so that they differ from one run to the next.
    pub fn with_salt(
        doc: &Document,
        flags: DisplayFlags,
        words: std::collections::HashMap<String, String>,
        salt: u64,
    ) -> View {
        let mut view = View {
            flags,
            words: Rc::new(words),
            opaque: ids::Opaque::new(salt),
            ..View::default()
        };
        view.read_diagnostics(doc);
        view.assign_ids(doc);
        view
    }

    /// Take the words of the documents in the document.
    pub fn set_nested_words(&mut self, words: NestedWords) {
        self.nested_words = words.into_iter().map(|(l, w)| (l, Rc::new(w))).collect();
    }

    /// The words of the document component `c` is in.
    fn words_at(
        &self,
        doc: &Document,
        c: CompIdx,
    ) -> Rc<std::collections::HashMap<String, String>> {
        if self.nested_words.is_empty() {
            return self.words.clone();
        }
        let mut at = Some(c);
        while let Some(k) = at {
            if let Some(words) = (doc.nested_lang(k)).and_then(|l| self.nested_words.get(&l)) {
                return words.clone();
            }
            at = doc.parent(k);
        }
        self.words.clone()
    }

    /// The flags the view applies.
    pub fn flags(&self) -> DisplayFlags {
        self.flags
    }

    /// The element id of component `c`, if a walk from the root reaches it.
    pub fn id_of(&self, c: CompIdx) -> Option<u32> {
        self.ids.get(c.index()).copied().filter(|&id| id != NO_ID)
    }

    /// The html id of component `c` in this build (its element's
    /// `htmlId`), if it has one.
    pub fn html_id(&self, c: CompIdx) -> Option<&str> {
        self.html_id_of.get(c.index())?.as_deref()
    }

    /// The component of element `id`, in this build.
    pub fn component_of(&self, id: u32) -> Option<CompIdx> {
        self.comp_by_id.get(&id).copied()
    }

    /// The document's tree: every element the viewer can reach, each
    /// described again, and every element sent before.
    pub fn tree(&mut self, doc: &Document) -> Tree {
        self.read_diagnostics(doc);
        let root = doc.root;
        self.describe_tree(doc, root, false);
        Tree {
            root: self.id_of(root).unwrap_or_default(),
            elements: self.sent.clone(),
        }
    }

    /// What a reference site shows (`showReference`, #3409): the tree
    /// of component `c` alone, a component the compile made apart from the
    /// document, drawn as it would be where it stands (`in_graph`), under
    /// `flags`, in `words`. Its ids are its own, from 0.
    pub fn site(
        doc: &Document,
        flags: DisplayFlags,
        words: std::collections::HashMap<String, String>,
        nested_words: NestedWords,
        c: CompIdx,
        in_graph: bool,
    ) -> (Tree, BTreeMap<u32, u32>) {
        let mut view = View {
            flags,
            words: Rc::new(words),
            ..View::default()
        };
        view.set_nested_words(nested_words);
        view.read_diagnostics(doc);
        view.assign_ids_from(doc, c, format!("site:{}", c.index()));
        view.describe_tree(doc, c, in_graph);
        let tree = Tree {
            root: view.id_of(c).unwrap_or_default(),
            elements: view.sent,
        };
        (tree, view.error_diagnostics)
    }

    /// Which of the document's diagnostics, in the core's order, error box
    /// `id` shows; None for a box that shows none. The core API reads it
    /// for the box's `position`, and sends it no further.
    pub fn error_diagnostic(&self, id: u32) -> Option<u32> {
        self.error_diagnostics.get(&id).copied()
    }

    /// Record that error box `id` shows `diagnostic`. A box whose
    /// diagnostic moved is sent again whole, so the core API reads its
    /// position anew, though nothing it shows changed.
    pub(super) fn set_error_diagnostic(&mut self, id: u32, diagnostic: Option<u32>) {
        let moved = match diagnostic {
            Some(i) => self.error_diagnostics.insert(id, i) != Some(i),
            None => self.error_diagnostics.remove(&id).is_some(),
        };
        if moved {
            self.diagnostic_moved.insert(id);
        }
    }

    /// Two diffs in a row as one, for a viewer that takes them after
    /// several ticks: an element only one changed keeps its change, and
    /// one both changed is sent whole, as it now is.
    pub fn merge_diffs(&self, earlier: TreeChanges, later: TreeChanges) -> TreeChanges {
        let mut elements = earlier.elements;
        for (id, update) in later.elements {
            let merged = match elements.remove(&id) {
                None => update,
                Some(_) => match self.sent.get(&id) {
                    Some(e) => ElementChange::Whole { element: e.clone() },
                    None => update,
                },
            };
            elements.insert(id, merged);
        }
        TreeChanges { elements }
    }

    /// Record LaTeX typed into math input `c` and not yet entered (#3359):
    /// `latex` as typed, `handle` the expression the core parsed it to, and
    /// `base` the input's expression it was typed over; `None` once
    /// entered. The input is described again at the next tick, which shows
    /// what was typed while the input still holds `base`.
    pub fn type_latex(&mut self, c: CompIdx, typed: Option<(String, f64, f64)>) {
        match typed {
            Some((latex, handle, base)) => {
                self.typed.insert(
                    c,
                    read::TypedLatex {
                        latex,
                        handle,
                        base,
                        error: None,
                    },
                );
            }
            None => {
                self.typed.remove(&c);
            }
        }
        self.typed_changed.push(c);
    }

    /// Why the LaTeX being typed into math input `c` did not parse, as
    /// [`Document::parse_math_latex_for`] says: its renderer's preview
    /// shows it where it shows a preview (`errorMessageRawRenderer`,
    /// CORE-REQUESTS row 37). Set after [`Self::type_latex`].
    pub fn type_latex_error(&mut self, c: CompIdx, error: Option<String>) {
        if let Some(t) = self.typed.get_mut(&c) {
            t.error = error;
            self.typed_changed.push(c);
        }
    }

    /// What a tick changed in what the viewer was sent: the elements that
    /// read a changed cell, or after a rebuild every element, described
    /// again and compared with what was sent.
    pub fn after_tick(&mut self, doc: &Document, tick: &TickOutcome) -> TreeChanges {
        // A failed or refused rebuild (#3042) leaves the document as it
        // was; what refused it is said in the call's result, never in the
        // tree (step D).
        let before = if tick.rebuilt {
            // Every element is described again: what was sent is the before.
            let before: BTreeMap<u32, Option<Element>> = std::mem::take(&mut self.sent)
                .into_iter()
                .map(|(id, e)| (id, Some(e)))
                .gathered();
            // A rebuild renumbers the components: what was typed is let go.
            self.typed.clear();
            self.typed_changed.clear();
            self.comp_by_id.clear();
            self.readers.clear();
            self.deps.clear();
            self.refs.clear();
            self.in_graph.clear();
            self.read_diagnostics(doc);
            self.assign_ids(doc);
            // Elements are described once a flat DAST has been asked for;
            // until then a rebuild only renumbers.
            if !before.is_empty() {
                self.describe_tree(doc, doc.root, false);
            }
            before
        } else {
            self.before = Some(BTreeMap::new());
            let mut affected: Vec<u32> = Vec::new();
            // What is typed shows in an element already sent; one not
            // shown (in a hidden iteration) is described when it is.
            for c in std::mem::take(&mut self.typed_changed) {
                affected.extend(self.id_of(c).filter(|id| self.sent.contains_key(id)));
            }
            for cell in &tick.changed {
                if let Some(ids) = self.readers.get(cell) {
                    affected.extend(ids.iter().copied());
                }
            }
            if !self.shown_by.is_empty() && tick.changed.iter().any(|c| self.shown_by.contains(c)) {
                affected.extend(self.move_boxes(doc));
            }
            let mut seen = BTreeSet::new();
            for id in affected {
                if !seen.insert(id) {
                    continue;
                }
                let Some(c) = self.component_of(id) else {
                    continue;
                };
                let in_graph = self.in_graph.get(&id).copied().unwrap_or(false);
                let under = self.describe(doc, c, in_graph);
                // An element reachable for the first time (a case that
                // became active) has never been described.
                self.describe_missing(doc, c, in_graph, &under);
            }
            self.before.take().unwrap_or_default()
        };
        self.diff(&before, tick.rebuilt)
    }

    /// What changing the document's styles (a reader's overrides,
    /// INHERITANCE-1.13) changed in the flat DAST: every element sent is
    /// described again, its ids kept, and what differs is the diff.
    pub fn restyle(&mut self, doc: &Document) -> TreeChanges {
        if self.sent.is_empty() {
            return self.diff(&BTreeMap::new(), false);
        }
        let before: BTreeMap<u32, Option<Element>> = std::mem::take(&mut self.sent)
            .into_iter()
            .map(|(id, e)| (id, Some(e)))
            .gathered();
        self.readers.clear();
        self.deps.clear();
        self.refs.clear();
        self.in_graph.clear();
        self.describe_tree(doc, doc.root, false);
        self.diff(&before, true)
    }

    /// Read the diagnostics and where their boxes go: per build, since
    /// only the elements a build stamps are in them.
    fn read_diagnostics(&mut self, doc: &Document) {
        self.read_withheld(doc);
        self.diagnostics = doc.loaded.diagnostics.clone();
        self.place_boxes(doc);
        self.shown_by = match doc.loaded.error_chains.is_empty() {
            true => Default::default(),
            false => doc.shown_by(),
        };
    }

    /// Place the error boxes again, as what is shown changed (a case
    /// turned, what holds a box was hidden): the elements to describe
    /// again, those that draw a box that came, went or moved.
    fn move_boxes(&mut self, doc: &Document) -> Vec<u32> {
        let boxes = std::mem::take(&mut self.boxes);
        let elsewhere = std::mem::take(&mut self.boxed_elsewhere);
        self.place_boxes(doc);
        let mut at: Vec<CompIdx> = (boxes.keys().chain(self.boxes.keys()).copied())
            .filter(|k| boxes.get(k) != self.boxes.get(k))
            .collect();
        if elsewhere != self.boxed_elsewhere {
            at.extend(CompIdx::below(doc.n_components()).filter(|c| {
                let node = &doc.components.dast_node[c.index()];
                elsewhere.contains(node) != self.boxed_elsewhere.contains(node)
            }));
        }
        at.into_iter()
            .filter_map(|k| self.drawn_by(doc, k))
            .collect()
    }

    /// The element sent that draws component `k` among its children: the
    /// nearest around it, and around any tag drawn with no children, whose
    /// boxes follow it (`refused_inside`).
    fn drawn_by(&self, doc: &Document, k: CompIdx) -> Option<u32> {
        let mut found = None;
        let mut child = k;
        while let Some(p) = doc.parent(child) {
            if draws_without(doc, p, child) {
                found = None;
            } else if found.is_none() {
                found = self.id_of(p).filter(|id| self.sent.contains_key(id));
            }
            child = p;
        }
        found
    }

    /// Where the box of each error goes now.
    fn place_boxes(&mut self, doc: &Document) {
        self.boxes.clear();
        self.boxed_elsewhere.clear();
        if !self
            .diagnostics
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error)
        {
            return;
        }
        for b in doc.error_boxes() {
            if b.diagnostic >= self.diagnostics.len() {
                continue;
            }
            if let Some(node) = self.diagnostics[b.diagnostic].node
                && !b.beside
            {
                self.boxed_elsewhere.insert(node);
            }
            // Inside a tag the view draws without it (an operator drawn as
            // its value, a matrix as its math, an `<m>` as its LaTeX): after
            // the outermost, where it is seen (DIAGNOSTICS-1.2, #5380).
            let (mut at_comp, mut place) = (b.at, b.place);
            let mut child = b.at;
            while let Some(p) = doc.parent(child) {
                if draws_without(doc, p, child) {
                    (at_comp, place) = (p, BoxPlace::After);
                }
                child = p;
            }
            let at = self.boxes.entry(at_comp).or_default();
            match place {
                BoxPlace::Instead => at.instead.push(b.diagnostic),
                BoxPlace::Before => at.before.push(b.diagnostic),
                BoxPlace::After => at.after.push(b.diagnostic),
            }
        }
    }

    /// The id of `key`: a new key gets the next id, a known one its own.
    fn id_for_key(&mut self, key: String) -> u32 {
        let next = self.id_by_key.len() as u32;
        *self.id_by_key.entry(key).or_insert(next)
    }

    /// Give every component reachable from the root an element id, by its
    /// stable key: its DAST node and scope, or, for a component the
    /// compile made, its parent's key, its type and its place among such
    /// siblings.
    fn assign_ids(&mut self, doc: &Document) {
        let root = doc.root;
        self.assign_ids_from(doc, root, stable_key(doc, root));
    }

    /// [`View::assign_ids`], from component `start`, keyed `start_key`: a
    /// reference site's (`View::site`), which no walk from the root
    /// reaches.
    fn assign_ids_from(&mut self, doc: &Document, start: CompIdx, start_key: String) {
        let n = doc.n_components();
        let mut ids = vec![NO_ID; n];
        let mut keys = vec![String::new(); n];
        let mut stack = vec![(start, start_key)];
        while let Some((c, key)) = stack.pop() {
            let id = self.id_for_key(key.clone());
            self.comp_by_id.insert(id, c);
            if let Some(slot) = ids.get_mut(c.index()) {
                *slot = id;
            }
            if let Some(slot) = keys.get_mut(c.index()) {
                slot.clone_from(&key);
            }
            let mut made: HashMap<&str, usize> = HashMap::default();
            let mut children = Vec::new();
            for child in doc.children(c) {
                let crate::Child::Component(k) = child else {
                    continue;
                };
                let child_key = if doc.components.dast_node[k.index()] == crate::dast::NodeId::NONE
                {
                    let tag = doc.component_type(k).tag();
                    let n = made.entry(tag).or_insert(0);
                    let child_key = format!("{key}/{tag}#{n}");
                    *n += 1;
                    child_key
                } else {
                    stable_key(doc, k)
                };
                children.push((k, child_key));
            }
            stack.extend(children.into_iter().rev());
            // The items whose order the display shuffles take their ids in
            // the order shown, so the ids do not tell the order they were
            // written in (#3307): visited before the rest.
            if let Some(shown) = inputs::shown_items(doc, c, |cell| {
                doc.cells.get(cell.index()).copied().unwrap_or(f64::NAN)
            }) {
                for k in shown.into_iter().rev() {
                    if doc.components.dast_node[k.index()] != crate::dast::NodeId::NONE {
                        stack.push((k, stable_key(doc, k)));
                    }
                }
            }
        }
        self.ids = ids.into();
        self.html_id_of = self.html_ids(doc, &keys).into();
    }

    /// Record that element `id` is described again this tick: what it was
    /// before is kept, once.
    fn note_before(&mut self, id: u32) {
        if let Some(before) = &mut self.before
            && !before.contains_key(&id)
        {
            before.insert(id, self.sent.get(&id).cloned());
        }
    }

    /// The updates between what was sent `before` and now.
    fn diff(&mut self, before: &BTreeMap<u32, Option<Element>>, rebuilt: bool) -> TreeChanges {
        let mut elements = BTreeMap::new();
        let candidates: Vec<u32> = if rebuilt {
            self.sent.keys().copied().collect()
        } else {
            before.keys().copied().collect()
        };
        for id in candidates {
            let Some(element) = self.sent.get(&id) else {
                continue;
            };
            let old = before.get(&id).and_then(Option::as_ref);
            if old == Some(element) && !self.diagnostic_moved.contains(&id) {
                continue;
            }
            let whole = ElementChange::Whole {
                element: element.clone(),
            };
            let (
                Some(Element::Component {
                    component_type: old_type,
                    html_id: old_html_id,
                    properties: old_properties,
                    children: old_children,
                    ..
                }),
                Element::Component {
                    component_type,
                    html_id,
                    properties,
                    children,
                    ..
                },
            ) = (old, element)
            else {
                elements.insert(id, whole);
                continue;
            };
            // A property that left the element (a flag gone false, which
            // is sent only while true) is sent as the whole element, which
            // holds what it has now: a part names only what it changes
            // (CORE-REQUESTS row 255).
            if old_type != component_type
                || old_html_id != html_id
                || old_properties.keys().any(|k| !properties.contains_key(k))
            {
                elements.insert(id, whole);
                continue;
            }
            let mut parts = ElementParts::default();
            for (key, value) in properties {
                if old_properties.get(key) != Some(value) {
                    parts
                        .properties
                        .get_or_insert_with(BTreeMap::new)
                        .insert(key.clone(), value.clone());
                }
            }
            if old_children != children {
                parts.children = Some(children.clone());
            }
            if parts != ElementParts::default() {
                elements.insert(id, ElementChange::Parts(parts));
            }
        }
        self.diagnostic_moved.clear();
        TreeChanges { elements }
    }

    /// Record the cells element `id` read.
    fn set_deps(&mut self, id: u32, deps: Vec<CellIdx>) {
        if self.deps.get(&id) == Some(&deps) {
            // A tick that describes an element again mostly finds it
            // reading what it read before (#2931).
            return;
        }
        if let Some(old) = self.deps.get(&id) {
            for cell in old {
                if let Some(readers) = self.readers.get_mut(cell) {
                    readers.remove(&id);
                }
            }
        }
        for &cell in &deps {
            self.readers.entry(cell).or_default().insert(id);
        }
        self.deps.insert(id, deps);
    }
}

/// A component's stable key: its DAST node and scope.
fn stable_key(doc: &Document, c: CompIdx) -> String {
    format!(
        "{}:{}",
        doc.components.dast_node[c.index()].get(),
        doc.components.scope[c.index()].get()
    )
}

fn element_ref(id: u32) -> Child {
    Child::Element(id)
}
