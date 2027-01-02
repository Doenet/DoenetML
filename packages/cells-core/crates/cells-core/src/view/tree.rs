//! The walk from the root: each element described, its children found
//! through the components that stand as their children, lists given their
//! commas, and error boxes put where the core placed them.

use crate::DiagnosticKind;
use crate::api::{Child as ApiChild, Element, Severity};
use crate::document::{BoxPlace, Child, CompIdx, Document, Revealed};

use super::elements::{Props, check_work_props, contract, is_feedback};
use super::kinds::{
    BLOCK, LIST_LIKE, OMITTED, PER_SCOPE, TEXT_STYLED, TRANSPARENT, UNLISTED, WRAPPED, is,
    shows_items,
};
use super::read::{Reader, hidden_by_hide, is_tag, prop_cell};
use super::values::stands_as_shown;
use super::{View, element_ref};

impl View {
    /// Describe an element and every element under it.
    pub(super) fn describe_tree(&mut self, doc: &Document, c: CompIdx, in_graph: bool) {
        let mut stack = vec![(c, in_graph)];
        // Each element once: two elements may name each other in their
        // props (a `<label for>` and the input it names, #2927).
        let mut seen = crate::fx::HashSet::default();
        while let Some((c, in_graph)) = stack.pop() {
            if !seen.insert(c) {
                continue;
            }
            let under = self.describe(doc, c, in_graph);
            let child_in_graph = child_in_graph(doc, c, in_graph);
            for id in under.into_iter().rev() {
                if let Some(k) = self.component_of(id) {
                    stack.push((k, child_in_graph));
                }
            }
        }
    }

    /// Describe the elements under `c` (its `under`) the viewer has not
    /// been sent.
    pub(super) fn describe_missing(
        &mut self,
        doc: &Document,
        c: CompIdx,
        in_graph: bool,
        under: &[u32],
    ) {
        for &id in under {
            if self.sent.contains_key(&id) {
                continue;
            }
            if let Some(k) = self.component_of(id) {
                self.describe_tree(doc, k, child_in_graph(doc, c, in_graph));
            }
        }
    }

    /// Describe one element: its name, props and children, and the cells
    /// they read. Returns the elements it shows: its children, then those
    /// its props name.
    pub(super) fn describe(&mut self, doc: &Document, c: CompIdx, in_graph: bool) -> Vec<u32> {
        let Some(id) = self.id_of(c) else {
            return Vec::new();
        };
        let ty = doc.component_type(c);
        let tag = ty.tag();
        let mut r = Reader::new(
            doc,
            self.ids.clone(),
            self.html_id_of.clone(),
            self.words_at(doc, c),
        );
        r.shows_correctness = self.flags.show_correctness;
        r.in_graph = in_graph;
        r.typed = self.typed.get(&c).cloned();
        r.follow_settings(c);
        let mut children = Vec::new();
        let element = if tag == "_error" {
            let node = doc.original_node(doc.components.dast_node[c.index()]);
            let found = self
                .diagnostics
                .iter()
                .position(|d| d.kind == DiagnosticKind::Error && d.node == Some(node))
                .or_else(|| doc.error_inside(node));
            let message = found.map(|i| self.diagnostics[i].message.clone());
            // A box made for a parser error keeps its children and shows
            // them (ADR 0096). One with no error of its own shows no
            // message: the error is the parser's, among its children.
            self.children(&mut r, c, &mut children, c);
            let message =
                message.unwrap_or_else(|| if children.is_empty() { "error" } else { "" }.into());
            self.set_error_diagnostic(id, found.map(|i| i as u32));
            Element::Error {
                id,
                message,
                severity: Severity::Error,
                position: None,
                node: dast_node_of(doc, c),
                html_id: self.html_id_of.get(c.index()).cloned().flatten(),
                children: children.clone(),
            }
        } else {
            let contract = contract(ty);
            let mut props: Props = contract
                .and_then(|k| k.props)
                .map(|f| f(&mut r, c))
                .unwrap_or_default();
            // A graphical object's label in a graph (#3344), under its own
            // props, as the bridge sends it.
            if in_graph && super::graph::GRAPH_LABELED.contains(&tag) {
                for (key, value) in super::graph::graph_label_props(&mut r, c) {
                    props.entry(key).or_insert(value);
                }
            }
            check_work_props(&mut r, c, &mut props);
            lead_props(&mut r, c, &mut props);
            self.display_props(doc, c, &mut props);
            // A value drawn in text colors its words with its style where
            // one is written on it or around it (#4227), as a text does.
            if !in_graph && is(ty, TEXT_STYLED) && !props.contains_key("selectedStyle") {
                super::graph::insert_text_style(&mut r, c, &mut props);
            }
            // A value in a graph is drawn at its anchor, whatever its type.
            if in_graph {
                props.extend(super::graph::anchor_props(&mut r, c));
                // And on its layer, where it writes one.
                super::graph::layer_prop(doc, c, &mut props);
                // A label drawn alone, with an opaque background behind
                // it where it writes `maskLabel` (CORE-REQUESTS row 22).
                if tag == "label" && super::read::flag(doc, c, "maskLabel") {
                    props.insert("maskLabel".into(), true.into());
                }
                // Made by a reference (`$f`) written in the graph itself,
                // not inside a list: the current core numbers it after
                // what is written, and its PreFigure drawing orders by
                // that number (#2925).
                if doc.written_tag(c).is_none()
                    && doc
                        .parent(c)
                        .is_some_and(|p| doc.component_type(p).tag() == "graph")
                {
                    props.insert("madeByReference".into(), true.into());
                }
            }
            // A label written apart from what it labels: its style, and
            // what its `for` names.
            if tag == "label"
                && !in_graph
                && super::read::shown_parent(doc, c).is_some_and(|p| labels_nothing(doc, p))
            {
                super::inputs::standalone_label_props(&mut r, c, &mut props);
            }
            // A list or a composite drawn in a span of its own shows what
            // it would splice in: its items, comma-separated where it is
            // a list.
            let wrapped =
                is(ty, WRAPPED) && !in_graph && !is_feedback(doc, c) && author_named(doc, c);
            // A text that copies a `<label>` holding markup.
            let label_copied = (tag == "text" && !in_graph)
                .then(|| doc.referent(c))
                .flatten()
                .filter(|&k| {
                    is_tag(doc, k, "label")
                        && doc.children(k).any(|ch| matches!(ch, Child::Component(_)))
                });
            // It says what it wraps, which no renderer puts on the page,
            // so a reader of the view tells it from an author's `<span>`.
            if wrapped {
                props.insert("wraps".into(), tag.into());
            }
            if wrapped && self.is_list(doc, c, c) {
                self.list_items(&mut r, c, &mut children, c);
            } else if tag == "choiceInput" && super::inputs::choice_source(doc, c) != c {
                // An extend of a choice input draws its source's choices
                // (#3692), as a copy of a label draws the label's children.
                let src = super::inputs::choice_source(doc, c);
                self.children(&mut r, src, &mut children, src);
            } else if let Some(label) = label_copied {
                // A copy of a label (`$ti.label`) draws the label's
                // children, its markup kept (CORE-REQUESTS row 118).
                self.children(&mut r, label, &mut children, label);
            } else {
                self.children(&mut r, c, &mut children, c);
            }
            // An item of a list keeps no whitespace a comma takes the
            // place of (LISTS-1.1), inside its span as when it was spliced.
            if wrapped && let Some((first, last)) = self.list_place(doc, c) {
                if !first {
                    let lead = children.iter().take_while(|e| is_space(e)).count();
                    children.drain(..lead);
                }
                if !last {
                    while children.last().is_some_and(is_space) {
                        children.pop();
                    }
                }
            }
            // A label's text with the white space at either end trimmed,
            // as its value is.
            if tag == "label" {
                trim_ends(&mut children, 0);
            }
            Element::Component {
                id,
                html_id: self.html_id_of.get(c.index()).cloned().flatten(),
                node: dast_node_of(doc, c),
                properties: props,
                editable_properties: Vec::new(),
                children: children.clone(),
                component_type: if wrapped {
                    "span"
                } else if label_copied.is_some() {
                    "label"
                } else {
                    contract
                        .and_then(|k| k.name_of.and_then(|f| f(doc, c, in_graph)).or(k.name))
                        .unwrap_or(tag)
                }
                .to_string(),
            }
        };
        self.note_before(id);
        let refs: Vec<u32> = r.refs.iter().filter_map(|&k| self.id_of(k)).collect();
        let deps = std::mem::take(&mut r.deps);
        drop(r);
        self.set_deps(id, deps);
        let mut under: Vec<u32> = children
            .iter()
            .filter_map(|e| match e {
                ApiChild::Element(id) => Some(*id),
                ApiChild::Text(_) => None,
            })
            .collect();
        under.extend(&refs);
        self.refs.insert(id, refs);
        self.in_graph.insert(id, in_graph);
        self.sent.insert(id, element);
        under
    }

    /// The children `c` shows, into `out`: text, and an element per child
    /// component, with a component that stands as its children spliced in
    /// and one with no view (or hidden) left out. `owner` is the element
    /// whose contract may exclude a child.
    fn children<'d>(
        &mut self,
        r: &mut Reader<'d>,
        c: CompIdx,
        out: &mut Vec<ApiChild>,
        owner: CompIdx,
    ) {
        let doc = r.doc;
        if contract(doc.component_type(owner)).is_some_and(|k| k.no_children) {
            return;
        }
        if let Some(keep) = contract(doc.component_type(owner)).and_then(|k| k.only_children) {
            for child in self.in_order(r, c) {
                let Child::Component(k) = child else {
                    continue;
                };
                if keep(doc, k) {
                    self.child(r, child, out, owner);
                } else if matches!(doc.component_type(owner).tag(), "md" | "mdn")
                    && stands_as_shown(r, k)
                {
                    // The rows a repeat, a group or a case gives a display.
                    self.children(r, k, out, owner);
                }
            }
            return;
        }
        // A label of text alone shows its value, which a change to it sets
        // (INHERITANCE-2.1). Where the load keeps no value, nothing changes
        // it, and it is what was written.
        if is_tag(doc, c, "label") {
            let mut written = doc.children(c);
            if let (Some(Child::Text(_)), None) = (written.next(), written.next())
                && r.kept_prop(c, "value").is_some()
            {
                out.push(ApiChild::Text(r.text(c, "value")));
                return;
            }
        }
        // The markup a label holds its one text in (`<label><em>Hello</em>
        // </label>`) shows the label's value there, which a change to it
        // sets, between a `<q>`'s quotes (INHERITANCE-1.9, #5791).
        if let Some((label, quoted)) = marked_label_of(doc, c)
            && r.kept_prop(label, "value").is_some()
        {
            let value = r.text(label, "value");
            let inner = match quoted {
                None => value.as_str(),
                Some(single) => {
                    let (open, close) = match single {
                        true => ('\u{2018}', '\u{2019}'),
                        false => ('\u{201c}', '\u{201d}'),
                    };
                    (value.strip_prefix(open))
                        .and_then(|v| v.strip_suffix(close))
                        .unwrap_or(&value)
                }
            };
            out.push(ApiChild::Text(inner.to_string()));
            return;
        }
        // A step a cascade holds back keeps its heading and shows nothing
        // it holds but a message it is chosen to show (ADR 0062).
        let held = r.revealed(owner) == Revealed::Heading;
        // A division shown as a list (`asList`, a `<problems>`'s default)
        // shows its items alone: the divisions, cascades and pages it
        // holds, and its introduction and conclusion, as the current core
        // renders one; no text, and nothing else.
        // So does a page or a cascade among a list's items, which holds
        // items of the list (section.as-list, #5558, #5503, #5658).
        let as_list = shows_as_list(doc, r, owner);
        for child in self.in_order(r, c) {
            // A group, a repeat or a case is looked through: what it puts
            // in the step is filtered the same way.
            if held
                && !matches!(child, Child::Component(k) if is_tag(doc, k, "cascadeMessage")
                    || matches!(doc.component_type(k).tag(), "group" | "repeat" | "repeatForSequence" | "case" | "conditionalContent" | "select"))
            {
                continue;
            }
            // A group, a repeat, a selection or a conditional is looked
            // through: what it puts in the list is filtered the same way
            // (#5633).
            if as_list
                && !matches!(child, Child::Component(k) if is_list_item(doc, k)
                    || doc.component_type(k).structure_kind().is_some())
            {
                continue;
            }
            // A graph draws no slider, which keeps its value, nor text, a
            // paragraph or a division (a warning at the graph,
            // graph.children, #4263, #4061).
            if is_tag(doc, owner, "graph")
                && match child {
                    Child::Component(k) => {
                        is_tag(doc, k, "slider")
                            || crate::components::not_drawn_in_a_graph(doc.component_type(k))
                    }
                    Child::Text(text) => !text.trim().is_empty(),
                }
            {
                continue;
            }
            self.child(r, child, out, owner);
        }
    }

    /// One child of a component into `out`, with the error boxes placed
    /// at it around what it shows, or in its place.
    fn child<'d>(
        &mut self,
        r: &mut Reader<'d>,
        child: Child<'d>,
        out: &mut Vec<ApiChild>,
        owner: CompIdx,
    ) {
        let k = match child {
            Child::Text(text) => {
                let text = match r.doc.drawn_text(owner) {
                    Some(_) => r.text(owner, "text"),
                    None => text.to_string(),
                };
                out.push(ApiChild::Text(text));
                return;
            }
            Child::Component(k) => k,
        };
        // An error component whose box goes elsewhere is drawn there.
        if r.doc.component_type(k).tag() == "_error"
            && self
                .boxed_elsewhere
                .contains(&r.doc.components.dast_node[k.index()])
        {
            return;
        }
        match self.boxes.get(&k).cloned() {
            None => {
                self.child_body(r, k, out, owner);
                self.refused_inside(r, k, out);
            }
            Some(boxes) => {
                self.push_boxes(r.doc, k, BoxPlace::Before, &boxes.before, out);
                if boxes.instead.is_empty() {
                    self.child_body(r, k, out, owner);
                    self.refused_inside(r, k, out);
                } else {
                    self.push_boxes(r.doc, k, BoxPlace::Instead, &boxes.instead, out);
                }
                self.push_boxes(r.doc, k, BoxPlace::After, &boxes.after, out);
            }
        }
    }

    /// The error boxes of the components refused inside `k`, an element
    /// that draws no children (a `<text>` reads its components by value,
    /// ADR 0053): after it, where its content would show them
    /// (DIAGNOSTICS-1.2, #3898).
    fn refused_inside<'d>(&mut self, r: &mut Reader<'d>, k: CompIdx, out: &mut Vec<ApiChild>) {
        let doc = r.doc;
        if !contract(doc.component_type(k)).is_some_and(|c| c.no_children) {
            return;
        }
        let mut found = Vec::new();
        let mut stack: Vec<CompIdx> = doc.component_children(k).collect();
        stack.reverse();
        while let Some(x) = stack.pop() {
            if doc
                .component_type(x)
                .plays(crate::components::Role::Refused)
            {
                found.push(x);
            } else {
                let at = stack.len();
                stack.extend(doc.component_children(x));
                stack[at..].reverse();
            }
        }
        for x in found {
            self.child(r, Child::Component(x), out, k);
        }
    }

    /// An error box per diagnostic into `out`, by a key that keeps its id
    /// across rebuilds; sent again only when it is new.
    fn push_boxes(
        &mut self,
        doc: &Document,
        at: CompIdx,
        place: BoxPlace,
        diagnostics: &[usize],
        out: &mut Vec<ApiChild>,
    ) {
        for &i in diagnostics {
            let Some(d) = self.diagnostics.get(i) else {
                continue;
            };
            let place_name = match place {
                BoxPlace::Instead => "instead",
                BoxPlace::Before => "before",
                BoxPlace::After => "after",
            };
            let key = format!(
                "box:{}:{}:{}:{}:{}:{}",
                d.code,
                node_text(d.node),
                doc.components.dast_node[at.index()].get(),
                doc.components.scope[at.index()].get(),
                place_name,
                d.message
            );
            let message = d.message.clone();
            let node = d.node.map(|n| n.index() as u32);
            let id = self.id_for_key(key);
            // A rebuild may number the diagnostics anew: the box is sent
            // again when the one it shows moved.
            let diagnostic = Some(i as u32);
            let current = matches!(
                self.sent.get(&id),
                Some(Element::Error { message: m, .. }) if *m == message
            ) && self.error_diagnostic(id) == diagnostic;
            if !current {
                self.note_before(id);
                self.sent.insert(
                    id,
                    Element::Error {
                        id,
                        message,
                        severity: Severity::Error,
                        position: None,
                        node,
                        html_id: None,
                        children: Vec::new(),
                    },
                );
                self.set_error_diagnostic(id, diagnostic);
            }
            out.push(element_ref(id));
        }
    }

    /// What a child component shows (see `child`).
    fn child_body<'d>(
        &mut self,
        r: &mut Reader<'d>,
        k: CompIdx,
        out: &mut Vec<ApiChild>,
        owner: CompIdx,
    ) {
        let doc = r.doc;
        let ty = doc.component_type(k);
        let tag = ty.tag();
        // An image's or a video's `<description>` is drawn under it, in a
        // disclosure, as the current viewer draws it (#2920); a label that
        // labels nothing shows its text.
        // A label written in a graph, labeling nothing, is drawn there at
        // its anchor, as a text is.
        // One for an object (`forObject`) is drawn as that object's label.
        let graph_label = tag == "label"
            && doc.component_type(owner).tag() == "graph"
            && doc
                .components
                .linked(k, crate::components::containers::label::FOR_OBJECT)
                .next()
                .is_none();
        if is(ty, OMITTED)
            && !graph_label
            && !(tag == "description"
                && matches!(doc.component_type(owner).tag(), "image" | "video"))
            && !(tag == "label" && labels_nothing(doc, owner))
        {
            return;
        }
        if contract(doc.component_type(owner))
            .and_then(|c| c.exclude_child)
            .is_some_and(|exclude| exclude(doc, k))
        {
            return;
        }
        // A title or a caption in a group drawn as a span of its own: as in
        // what the group is in (PLACEMENT-1.1).
        if matches!(tag, "title" | "caption")
            && is(doc.component_type(owner), WRAPPED)
            && let Some(p) = super::read::shown_parent(doc, owner)
            && let Some(c) = contract(doc.component_type(p))
            && (c.exclude_child.is_some_and(|exclude| exclude(doc, k))
                || c.exclude_child_read.is_some_and(|exclude| exclude(r, p, k)))
        {
            return;
        }
        if let Some(exclude) =
            contract(doc.component_type(owner)).and_then(|c| c.exclude_child_read)
            && exclude(r, owner, k)
        {
            return;
        }
        if hidden_by_hide(r, k) {
            return;
        }
        // A tag made from a reference in error is a blank; a group or a
        // list holds nothing (DIAGNOSTICS-2.7, #4900).
        if doc.made_blank(k) {
            let holds = doc
                .written_tag(k)
                .and_then(crate::components::ComponentType::from_tag)
                .is_some_and(|ty| {
                    ty.plays(crate::components::Role::Group)
                        || ty.plays(crate::components::Role::ItemList)
                        || ty.list_entry().is_some()
                            && ty.def().children.kind == crate::components::ChildrenKind::List
                });
            if !holds && !child_in_graph(doc, owner, r.in_graph) {
                out.push(ApiChild::Text(super::read::BLANK.into()));
            }
            return;
        }
        if let Some(cell) = doc.component_missing(k) {
            r.follow(cell);
        }
        if doc.extends_none(k) {
            for cell in doc.setting_reads(k) {
                r.follow(cell);
            }
            if !child_in_graph(doc, owner, r.in_graph) {
                out.push(ApiChild::Text(super::read::BLANK.into()));
            }
            return;
        }
        if self.withholds(doc, k) {
            return;
        }
        // What a solution (or a proof or an aside that postpones
        // rendering) holds is not sent until it is open (PLACEMENT-1.5):
        // the parser wraps it in a `_postponeRenderContainer`. Reading the
        // owner's `open` makes a reveal describe the owner again, which
        // then sends what it holds.
        if tag == "_postponeRenderContainer" && !self.revealed(r, owner) {
            return;
        }
        if tag == "case" && r.num(k, "active") != 1.0 {
            return;
        }
        // A step a cascade does not show, a message it does not choose.
        if r.revealed(k) == Revealed::Hidden {
            return;
        }
        // A feedback is drawn while its condition holds, and is then a
        // box of its own; otherwise nothing.
        let feedback = is_feedback(doc, k);
        if feedback && r.num(k, "choice") == 0.0 {
            return;
        }
        // A label that labels nothing is an element of its own, drawn
        // where it is written as DoenetViewer draws it: a span, or a
        // `<label for>` its target's field (#3982).
        // A list or a composite in text is a span of its own (#4042).
        if is(ty, WRAPPED)
            && !feedback
            && author_named(doc, k)
            && wraps_in(doc, owner)
            && let Some(id) = self.id_of(k)
        {
            out.push(element_ref(id));
            return;
        }
        let transparent =
            is(ty, TRANSPARENT) || doc.checks_nothing(k) && r.num(k, "handGraded") == 0.0;
        if transparent
            && !feedback
            && !(tag == "label" && (graph_label || labels_nothing(doc, owner)))
        {
            let start = out.len();
            if self.is_list(doc, k, owner) {
                self.list_items(r, k, out, owner);
            } else {
                self.children(r, k, out, owner);
            }
            // A label shown where it is written shows its text with the
            // white space at either end trimmed, as its value is.
            if tag == "label" {
                trim_ends(out, start);
            }
            return;
        }
        // An input that a label names something through (`<label>$g</label>`
        // of a group of one, or a repeat of them) is its value, as one it
        // names itself is (REFERENCES-1.11, #5338).
        if ty.is_input() && in_a_label(doc, k) {
            for &cell in doc.comp_cells(k).iter().filter(|&&cell| doc.is_live(cell)) {
                r.follow(cell);
            }
            out.push(ApiChild::Text(doc.rendered_text(k)));
            return;
        }
        if !child_in_graph(doc, owner, r.in_graph)
            && !in_a_label(doc, k)
            && self.feedback_boxes(r, k, out)
        {
            return;
        }
        if self.each_response(r, k, out) {
            return;
        }
        if let Some(id) = self.id_of(k) {
            out.push(element_ref(id));
        }
    }

    /// A reference to a feedback or to several (`$w.feedback`,
    /// `$a.feedbacks`), into `out`: a box for each one given, as a
    /// `<feedback>` is drawn, and nothing while none of several is (#5936).
    /// Returns false for any other reference, and for a single feedback not
    /// given, which is drawn as its blank. The boxes are of no component, so
    /// their ids are kept by the reference's and their place.
    fn feedback_boxes(&mut self, r: &mut Reader<'_>, k: CompIdx, out: &mut Vec<ApiChild>) -> bool {
        let doc = r.doc;
        let written = doc.components.dast_node[k.index()] != crate::dast::NodeId::NONE;
        let (false, Some(name), Some(of)) =
            (written, doc.components.prop_of.get(&k), self.id_of(k))
        else {
            return false;
        };
        if doc.component_type(k).tag() != "text"
            || !crate::components::derived::is_feedback_prop(name)
        {
            return false;
        }
        // One not given is the blank, as any value a reader decides.
        if r.missing(k, "value") {
            return false;
        }
        let shown = r.text(k, "value");
        // Several are told apart by the entries their text joins.
        let entries = (name == "feedbacks")
            .then(|| doc.components.settings_from.get(&k).copied())
            .flatten()
            .filter(|&a| prop_cell(doc, a, "feedbackEntries").is_some())
            .filter(|&a| !r.missing(a, "feedbackEntries"))
            .map(|a| r.text(a, "feedbackEntries"))
            .filter(|t| !t.is_empty());
        let texts = entries.as_deref().unwrap_or(&shown);
        let sep = crate::program::texts::Sep::Entries.as_str();
        for (i, text) in texts.split(sep).filter(|t| !t.is_empty()).enumerate() {
            let heading = r.word("feedback", "Feedback");
            out.push(self.made_element(
                format!("feedback:{of}:{i}"),
                "feedback",
                dast_node_of(doc, k),
                super::elements::props([("heading", heading.into())]),
                vec![ApiChild::Text(text.to_string())],
            ));
        }
        true
    }

    /// An element of no component, of type `tag`, whose id is kept by `key`.
    fn made_element(
        &mut self,
        key: String,
        tag: &str,
        node: Option<u32>,
        properties: Props,
        children: Vec<ApiChild>,
    ) -> ApiChild {
        let id = self.id_for_key(key);
        let element = Element::Component {
            id,
            html_id: Some(format!("_id_{id}")),
            node,
            properties,
            editable_properties: Vec::new(),
            children,
            component_type: tag.to_string(),
        };
        if self.sent.get(&id) != Some(&element) {
            self.note_before(id);
            self.sent.insert(id, element);
        }
        element_ref(id)
    }

    /// A reference to an answer's whole record of several responses
    /// (`$a.currentResponses`), into `out`: each drawn as what it is, a
    /// math typeset (TYPES-2.2), and a comma between. Returns false for any
    /// other reference, and for a record showing nothing.
    fn each_response(&mut self, r: &mut Reader<'_>, k: CompIdx, out: &mut Vec<ApiChild>) -> bool {
        let doc = r.doc;
        let (Some(entries), Some(of)) = (super::submission::record_entries(r, k), self.id_of(k))
        else {
            return false;
        };
        for (i, (tag, properties)) in entries.into_iter().enumerate() {
            if i > 0 {
                out.push(ApiChild::Text(", ".into()));
            }
            out.push(self.made_element(
                format!("response:{of}:{i}"),
                tag,
                dast_node_of(doc, k),
                properties,
                Vec::new(),
            ));
        }
        true
    }

    /// The children of `k` in the order it shows them: a `<sort>` or
    /// `<shuffle>` of components (LISTS-2.5) in its `componentOrder`, the
    /// cells after its entries, one per child; any other in the table's
    /// order.
    fn in_order<'d>(&self, r: &mut Reader<'d>, k: CompIdx) -> Vec<Child<'d>> {
        let doc = r.doc;
        let children: Vec<Child<'d>> = doc.children(k).collect();
        // A choice input's choices as shown, not as written (#3307).
        if is_tag(doc, k, "choiceInput")
            && let Some(shown) = super::inputs::shown_items(doc, k, |cell| r.cell(cell))
        {
            let mut out: Vec<Child<'d>> = children
                .iter()
                .copied()
                .filter(|&ch| !matches!(ch, Child::Component(c) if is_tag(doc, c, "choice")))
                .collect();
            out.extend(shown.into_iter().map(Child::Component));
            return out;
        }
        // A matching's premises and responses as shown, out of their
        // `<match>`es (#3349).
        if is_tag(doc, k, "matching") || is_tag(doc, k, "cardSort") {
            return super::matching::shown_children(r, k);
        }
        components_in_order(r, k, children)
    }

    /// Whether `c` is the first and the last of the items of the list it
    /// is a child of, when it is one of a list's gathered or grouped
    /// children (not an iteration's or a pick's).
    fn list_place(&self, doc: &Document, c: CompIdx) -> Option<(bool, bool)> {
        let p = doc.parent(c)?;
        let ty = doc.component_type(p);
        if !is(ty, TRANSPARENT) || is(ty, PER_SCOPE) || !self.is_list(doc, p, p) {
            return None;
        }
        let items: Vec<CompIdx> = doc
            .children(p)
            .filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
            .collect();
        Some((items.first() == Some(&c), items.last() == Some(&c)))
    }

    /// Whether `k`, which stands as its children, shows them as a list: a
    /// repeat, a select or a collect unless `asList="false"`, a group only
    /// with `asList`, and never inside a graph.
    fn is_list(&self, doc: &Document, k: CompIdx, owner: CompIdx) -> bool {
        if contract(doc.component_type(owner)).is_some_and(|c| c.graph) {
            return false;
        }
        // A copy in an extend of what holds it reads its original's
        // (REFERENCES-2.1, #4643).
        let as_list = doc
            .attr_through(k, "asList")
            .or_else(|| doc.attr_through(doc.copied_row(k)?, "asList"));
        if let Some(as_list) = as_list {
            return !as_list.trim().eq_ignore_ascii_case("false");
        }
        shows_items(doc.component_type(k))
    }

    /// The items of a list-like `k` into `out`, comma-separated: each
    /// iteration or pick (the children of one scope) is one item, each
    /// gathered or grouped child one. An empty item is skipped; a block
    /// item turns the commas off for the whole list.
    fn list_items<'d>(
        &mut self,
        r: &mut Reader<'d>,
        k: CompIdx,
        out: &mut Vec<ApiChild>,
        owner: CompIdx,
    ) {
        let doc = r.doc;
        for cell in doc.case_gates(k).unwrap_or_default() {
            r.follow(cell);
        }
        if doc.lists_no_case(k) {
            out.push(ApiChild::Text(super::read::BLANK.into()));
            return;
        }
        let by_scope = is(doc.component_type(k), PER_SCOPE);
        // A text's pieces (`$t.characters`, #2988) are what they hold, a
        // space or nothing among them, each an item.
        let pieces = doc.component_type(k).tag() == "_textPieces";
        let mut items: Vec<Vec<ApiChild>> = Vec::new();
        // Empty spans before the first item.
        let mut lead: Vec<ApiChild> = Vec::new();
        let children = match doc
            .component_type(k)
            .plays(crate::components::Role::ItemList)
        {
            true => doc.listed_children(k),
            false => self.in_order(r, k),
        };
        // Where each iteration's children are a run of the same length,
        // text included, each run is one item, as the core's text has it
        // (`iteration_chunks`): text has no scope of its own.
        let chunk = if by_scope {
            iteration_chunks(doc, &children)
        } else {
            None
        };
        // A sort's or a shuffle's items, where one is several children (a
        // repeat's iteration, #3163): each one item.
        let all: Vec<Child<'d>> = doc.children(k).collect();
        let runs = super::tree::ordered_items(r, k, &all)
            .filter(|items| items.iter().any(|item| item.len() > 1));
        let mut last_scope = None;
        let values = doc.component_type(k).list_entry().is_some();
        let mut boxes: Vec<ApiChild> = Vec::new();
        if let Some(runs) = runs {
            for run in runs {
                let mut part = Vec::new();
                for child in run {
                    self.child(r, child, &mut part, owner);
                }
                if !part.is_empty() {
                    items.push(part);
                }
            }
        } else {
            for (i, child) in children.into_iter().enumerate() {
                let scope: Option<usize> = match (chunk, child) {
                    (Some(m), _) => Some(i / m),
                    (None, Child::Component(c)) if by_scope => {
                        Some(doc.components.scope[c.index()].get() as usize)
                    }
                    _ => None,
                };
                let mut part = Vec::new();
                self.child(r, child, &mut part, owner);
                // An item of a list of values in error is a blank entry, its
                // box after the list (DIAGNOSTICS-2.5, LISTS-1.7, #4280).
                if let Child::Component(c) = child
                    && values
                    && doc.component_type(c).tag() == "_error"
                {
                    boxes.append(&mut part);
                    items.push(vec![ApiChild::Text(super::read::BLANK.into())]);
                    last_scope = scope;
                    continue;
                }
                // A list's or a composite's own span that shows nothing is no
                // item: it stays, with no comma of its own (LISTS-1.1).
                if let Child::Component(c) = child
                    && self.is_empty_span(r, c, &part)
                {
                    match items.last_mut() {
                        Some(last) => last.extend(part),
                        None => lead.extend(part),
                    }
                    continue;
                }
                if part.is_empty() && pieces {
                    items.push(Vec::new());
                    continue;
                }
                if part.is_empty() {
                    // An empty part still begins its iteration's item.
                    if chunk.is_some() && scope != last_scope {
                        items.push(Vec::new());
                        last_scope = scope;
                    }
                    continue;
                }
                // The space between two gathered or grouped children is no item.
                if !by_scope && !pieces && part.iter().all(is_space) {
                    continue;
                }
                // So are the boxes of what an item that is an entry can't read
                // (`$t$t`, two booleans side by side, LISTS-1.6).
                if values && part.len() > 1 {
                    let is_box = |e: &ApiChild| matches!(e, ApiChild::Element(id) if self.component_of(*id).is_none());
                    if !is_box(&part[0]) {
                        boxes.extend(part.extract_if(1.., |e| is_box(e)));
                    }
                }
                match items.last_mut() {
                    Some(last) if scope.is_some() && scope == last_scope => last.extend(part),
                    _ => items.push(part),
                }
                last_scope = scope;
            }
        }
        // Whitespace around an item is layout, not an item (LISTS-1.1). Of
        // gathered or grouped children, only the whitespace a comma takes
        // the place of goes.
        let count = items.len();
        for (i, item) in items.iter_mut().enumerate().filter(|_| !pieces) {
            let first = by_scope || i > 0;
            let last = by_scope || i + 1 < count;
            if first {
                let lead = item.iter().take_while(|e| is_space(e)).count();
                item.drain(..lead);
            }
            if last {
                while item.last().is_some_and(is_space) {
                    item.pop();
                }
            }
        }
        if !pieces {
            items.retain(|item| !item.is_empty());
        }
        let count = items.len();
        let shapes = doc
            .component_type(k)
            .plays(crate::components::Role::ItemList);
        let block = items.iter().flatten().any(|e| match e {
            ApiChild::Element(id) => self.component_of(*id).is_some_and(|c| {
                let ty = doc.component_type(c);
                // A composite in a span of its own holds what it shows.
                if is(ty, WRAPPED) && !crate::view::elements::is_feedback(doc, c) {
                    return self.shows_block(r, c);
                }
                // Shapes, drawn only in a graph, show nothing in text to
                // put a comma between.
                is(ty, BLOCK | UNLISTED)
                    || crate::view::elements::is_feedback(doc, c)
                    || (shapes && ty.is_graphical() && doc.rendered_text(c).trim().is_empty())
            }),
            ApiChild::Text(_) => false,
        });
        out.extend(lead);
        for (i, mut item) in items.into_iter().enumerate() {
            let commas = !block && !pieces;
            if i > 0 && !block {
                out.push(ApiChild::Text(", ".into()));
            }
            // So does the space in a text beside a comma (`-6 $s`).
            if commas
                && i > 0
                && let Some(ApiChild::Text(t)) = item.first_mut()
            {
                *t = t.trim_start().to_string();
            }
            if commas
                && i + 1 < count
                && let Some(ApiChild::Text(t)) = item.last_mut()
            {
                *t = t.trim_end().to_string();
            }
            out.extend(item);
        }
        out.extend(boxes);
    }

    /// Whether composite `c` shows a block among what it holds, or what a
    /// composite in it does: it turns the commas off of a list that `c` is
    /// an item of (LISTS-2.1).
    fn shows_block(&self, r: &mut Reader<'_>, c: CompIdx) -> bool {
        let doc = r.doc;
        doc.component_children(c).any(|k| {
            let ty = doc.component_type(k);
            if !is(ty, BLOCK | UNLISTED | TRANSPARENT)
                || hidden_by_hide(r, k)
                || self.withholds(doc, k)
                || (ty.tag() == "case" && r.num(k, "active") != 1.0)
                || r.revealed(k) == Revealed::Hidden
            {
                return false;
            }
            is(ty, BLOCK | UNLISTED) || self.shows_block(r, k)
        })
    }

    /// Whether `part`, what child `c` put in a list, is `c`'s own span
    /// (#4042) and that span shows nothing but white space.
    fn is_empty_span<'d>(&mut self, r: &mut Reader<'d>, c: CompIdx, part: &[ApiChild]) -> bool {
        let doc = r.doc;
        let Some(id) = self.id_of(c) else {
            return false;
        };
        // A list that holds nothing (a list of its own written in a list,
        // set to none), or a list's row that is one, is no item either.
        let ty = doc.component_type(c);
        // An empty text is an entry, which keeps its comma (`a,,b`).
        let a_row = doc
            .parent(c)
            .is_some_and(|p| doc.component_type(p).entry_row() == Some(ty))
            && !matches!(ty.text_kind(), Some(crate::components::TextKind::Text(_)));
        if (is(ty, LIST_LIKE) || a_row)
            && matches!(part, [ApiChild::Element(e)] if *e == id)
            && doc.rendered_text(c).trim().is_empty()
        {
            return true;
        }
        if !is(doc.component_type(c), WRAPPED)
            || !matches!(part, [ApiChild::Element(e)] if *e == id)
        {
            return false;
        }
        let mut probe = Vec::new();
        if self.is_list(doc, c, c) {
            self.list_items(r, c, &mut probe, c);
        } else {
            self.children(r, c, &mut probe, c);
        }
        probe.iter().all(is_space)
    }
}

/// The length of each iteration's run of children, when every
/// iteration's children (text and components) are one run of the same
/// length, in order: the core's `iteration_chunks`. None otherwise.
pub(super) fn iteration_chunks(doc: &Document, children: &[Child<'_>]) -> Option<usize> {
    let scope_of = |ch: &Child<'_>| match ch {
        Child::Component(c) => Some(doc.components.scope[c.index()]),
        Child::Text(_) => None,
    };
    let mut scopes = Vec::new();
    for ch in children {
        if let Some(s) = scope_of(ch)
            && scopes.last() != Some(&s)
        {
            scopes.push(s);
        }
    }
    let n = scopes.len();
    if n == 0 || !children.len().is_multiple_of(n) {
        return None;
    }
    let m = children.len() / n;
    for (j, run) in children.chunks(m).enumerate() {
        for ch in run {
            if let Some(s) = scope_of(ch)
                && Some(&s) != scopes.get(j)
            {
                return None;
            }
        }
    }
    Some(m)
}

/// Whether the children of `c` are in a graph, given whether `c` is.
fn child_in_graph(doc: &Document, c: CompIdx, in_graph: bool) -> bool {
    in_graph || contract(doc.component_type(c)).is_some_and(|k| k.graph)
}

fn is_space(e: &ApiChild) -> bool {
    matches!(e, ApiChild::Text(t) if t.trim().is_empty())
}

/// A diagnostic's node in an error box's key: its index, or nothing.
fn node_text(node: Option<crate::dast::NodeId>) -> String {
    node.map(|n| n.get().to_string()).unwrap_or_default()
}

/// Whether `owner` shows only a list's items: a division shown as a list
/// (`asList`), or a page or a cascade the items of one pass through.
fn shows_as_list(doc: &Document, r: &mut Reader<'_>, owner: CompIdx) -> bool {
    let mut at = owner;
    for _ in 0..64 {
        if is_tag(doc, at, "section") {
            return r.num(at, "asList") == 1.0;
        }
        if !matches!(doc.component_type(at).tag(), "page" | "cascade") {
            return false;
        }
        match doc.parent(at) {
            Some(p) => at = p,
            None => return false,
        }
        // Up through what passes items on (a group, a repeat).
        while doc.component_type(at).structure_kind().is_some() {
            match doc.parent(at) {
                Some(p) => at = p,
                None => return false,
            }
        }
    }
    false
}

/// Whether a division shown as a list shows `k`: a division, an aside or
/// a proof (each an item, section.as-list, #5657, #5683), a cascade or a
/// page (each of which holds the list's items), its introduction or
/// conclusion, or its title.
fn is_list_item(doc: &Document, k: CompIdx) -> bool {
    [
        "section",
        "aside",
        "proof",
        "cascade",
        "cascadeMessage",
        "page",
        "introduction",
        "conclusion",
        "title",
    ]
    .iter()
    .any(|tag| is_tag(doc, k, tag))
}

/// Whether `owner` takes no label, so a `<label>` written in it labels
/// nothing and shows its text where it is written, as the current core
/// draws it: the document, a list item, a text or a block container. An
/// input, an answer, a button or a graphical object reads its label
/// instead, and the label is drawn with it (or not at all).
pub(super) fn labels_nothing(doc: &Document, owner: CompIdx) -> bool {
    let ty = doc.component_type(owner);
    // A list's or a composite's own span (#4042) labels what the element
    // it is shown in labels.
    if is(ty, WRAPPED) {
        return super::read::shown_parent(doc, owner).is_none_or(|p| labels_nothing(doc, p));
    }
    let tag = ty.tag();
    // A caption, a title or code text labels nothing either: a label
    // written in one is drawn in its place, as DoenetViewer draws it.
    if matches!(
        tag,
        "document"
            | "li"
            | "span"
            | "em"
            | "alert"
            | "q"
            | "sq"
            | "term"
            | "footnote"
            | "caption"
            | "title"
            | "c"
            | "tag"
            | "attr"
    ) {
        return true;
    }
    is(ty, BLOCK)
        && !matches!(
            tag,
            "graph"
                | "subsetOfRealsInput"
                | "codeEditor"
                | "odeSystem"
                | "chart"
                | "spreadsheet"
                | "tabular"
                | "row"
        )
}

/// The DAST node `c` was built from, as a diagnostic numbers it, so a
/// reader goes from it to its source: a reference child's root, the `$g`
/// written; a copy made with no node of its own, its original's
/// (CORE-REQUESTS row 85); None for one built from nothing written.
fn dast_node_of(doc: &Document, c: CompIdx) -> Option<u32> {
    let none = crate::dast::NodeId::NONE;
    let mut at = c;
    for _ in 0..64 {
        let node = doc.components.dast_node[at.index()];
        if node != none {
            return Some(doc.original_node(node).index() as u32);
        }
        if let Some(&node) = doc.components.ref_node.get(&at) {
            return Some(doc.original_node(node).index() as u32);
        }
        at = doc.referent(at)?;
    }
    None
}

/// Trim the white space at the start of `out[start..]` and at its end,
/// dropping a text left empty.
fn trim_ends(out: &mut Vec<ApiChild>, start: usize) {
    if let Some(ApiChild::Text(t)) = out.get_mut(start) {
        *t = t.trim_start().to_string();
        if t.is_empty() {
            out.remove(start);
        }
    }
    if out.len() > start
        && let Some(ApiChild::Text(t)) = out.last_mut()
    {
        *t = t.trim_end().to_string();
        if t.is_empty() {
            out.pop();
        }
    }
}

/// How a component that can lead a list item leads one
/// (`renderInlineForListItem`, `listItemInlineAlignment`), for a type whose
/// contract does not send it: a paragraph, a `<div>`, a graph, an image, a
/// choice input. Its renderer drops its top margin beside the item's
/// number. Sent whether or not it leads, so an update that ends its lead
/// says so.
fn lead_props(r: &mut Reader<'_>, c: CompIdx, props: &mut Props) {
    use crate::components::ListItemRole as R;
    let doc = r.doc;
    if !matches!(
        doc.component_type(c).def().list_item,
        Some(R::Top | R::Choices | R::Baseline | R::Wrapper | R::Panels)
    ) {
        return;
    }
    for (key, value) in super::layout::list_item_lead(r, c) {
        props.entry(key.to_string()).or_insert(value);
    }
}

/// Whether the author named `c` (`name="..."` as written): a list or a
/// composite is a span of its own only then, which gives a reference its
/// anchor; an unnamed one stands as its children (the user's decision on
/// #4042, 18:17).
fn author_named(doc: &Document, c: CompIdx) -> bool {
    doc.components.dast_node[c.index()] != crate::dast::NodeId::NONE
        && doc
            .attr_text(c, "name")
            .is_some_and(|n| !n.trim().is_empty())
}

/// Whether a list or a composite shown in `owner`'s element is a span of
/// its own: not in a graph, which draws each child at its place, nor in a
/// table, a side-by-side or an input, whose children are their rows,
/// columns or options, as DoenetViewer draws them.
fn wraps_in(doc: &Document, owner: CompIdx) -> bool {
    if contract(doc.component_type(owner)).is_some_and(|c| c.graph) {
        return false;
    }
    !matches!(
        doc.component_type(owner).tag(),
        "tabular"
            | "row"
            | "spreadsheet"
            | "cellBlock"
            | "sideBySide"
            | "sbsGroup"
            | "choiceInput"
            | "matching"
            | "cardSort"
    )
}

/// `children`, those of `k`, in its `componentOrder` where it is a
/// `<sort>` or a `<shuffle>` of components (LISTS-2.5); else as they are.
pub(super) fn components_in_order<'d>(
    r: &mut Reader<'d>,
    k: CompIdx,
    children: Vec<Child<'d>>,
) -> Vec<Child<'d>> {
    match ordered_items(r, k, &children) {
        Some(items) => items.into_iter().flatten().collect(),
        None => children,
    }
}

/// The items of `k`, a `<sort>` or a `<shuffle>` of components
/// (LISTS-2.5), in its `componentOrder`, each the children drawn as one: a
/// repeat's iteration is one (#3163). None where it is no such list, or
/// its order names other than its items.
pub(super) fn ordered_items<'d>(
    r: &mut Reader<'d>,
    k: CompIdx,
    children: &[Child<'d>],
) -> Option<Vec<Vec<Child<'d>>>> {
    let doc = r.doc;
    if prop_cell(doc, k, "inOrderOfComponents").is_none() || r.num(k, "inOrderOfComponents") != 1.0
    {
        return None;
    }
    // A copied list of components among them is its items, each
    // whole; a group of one is its component; a group of several, text
    // beside a component among them, is one operand, kept whole; a
    // repeat's iteration is one (LISTS-2.5).
    fn flat<'d>(doc: &'d Document, kids: &[Child<'d>], out: &mut Vec<Vec<Child<'d>>>) {
        for &ch in kids {
            match ch {
                // As is a collect's, what it gathers (#5528).
                Child::Component(g)
                    if doc
                        .component_type(g)
                        .plays(crate::components::Role::ItemList)
                        || doc.component_type(g).def().machinery
                            == Some(crate::components::Machinery::Collect) =>
                {
                    // A list in it is its items too, as the sort's
                    // operands are (#5316).
                    fn items<'d>(doc: &'d Document, g: CompIdx, out: &mut Vec<Vec<Child<'d>>>) {
                        for c in doc.children(g) {
                            match c {
                                Child::Component(h)
                                    if doc
                                        .component_type(h)
                                        .plays(crate::components::Role::ItemList) =>
                                {
                                    items(doc, h, out)
                                }
                                Child::Component(_) => out.push(vec![c]),
                                Child::Text(_) => {}
                            }
                        }
                    }
                    items(doc, g, out)
                }
                Child::Component(g)
                    if is_tag(doc, g, "group")
                        && doc
                            .children(g)
                            .filter(|c| matches!(c, Child::Component(_)))
                            .count()
                            <= 1
                        && !doc
                            .children(g)
                            .any(|c| matches!(c, Child::Text(t) if !t.trim().is_empty())) =>
                {
                    let inner: Vec<Child<'d>> = doc.children(g).collect();
                    flat(doc, &inner, out)
                }
                Child::Component(g) if let Some(runs) = doc.iteration_runs(g) => out.extend(runs),
                Child::Component(_) => out.push(vec![ch]),
                Child::Text(_) => {}
            }
        }
    }
    let mut items = Vec::new();
    flat(doc, children, &mut items);
    // Its order, `componentOrder`, after its entries, which are its order
    // too: the two, by name, since a sort's order a drag holds comes after
    // them (ADR 0120 A20).
    let order_cells = doc.prop_cells(k, "componentOrder").unwrap_or_default();
    let cells: Vec<crate::CellIdx> = order_cells.iter().chain(&order_cells).copied().collect();
    let n = items.len();
    // As JavaScript's `slice(cells.length - n)`.
    let len = cells.len();
    let start = if len >= n {
        len - n
    } else {
        (2 * len).saturating_sub(n)
    };
    let order: Vec<f64> = cells
        .get(start..)
        .unwrap_or(&[])
        .iter()
        .map(|&cell| r.cell(cell))
        .collect();
    let shown: Vec<Vec<Child<'d>>> = order
        .into_iter()
        .filter_map(|at| {
            (at.fract() == 0.0 && at >= 1.0)
                .then(|| items.get(at as usize - 1).cloned())
                .flatten()
        })
        .collect();
    (shown.len() == n).then_some(shown)
}

/// Of `c`, an inline markup tag holding one text, the label whose one child
/// it is, through a chain of such tags each the only child of the one
/// around it, and whether a `<q>` (`Some(false)`) or an `<sq>`
/// (`Some(true)`) among them quotes the text (#5791).
fn marked_label_of(doc: &Document, c: CompIdx) -> Option<(CompIdx, Option<bool>)> {
    use crate::components::ComponentType as C;
    let one = |k: CompIdx| {
        let mut children = doc.children(k);
        match (children.next(), children.next()) {
            (Some(only), None) => Some(only),
            _ => None,
        }
    };
    if !matches!(one(c)?, Child::Text(_)) {
        return None;
    }
    let (mut at, mut quote) = (c, None);
    for _ in 0..10 {
        let ty = doc.component_type(at);
        if !ty.is_inline_markup() {
            return None;
        }
        match ty {
            C::Q | C::Sq if quote.is_none() => quote = Some(ty == C::Sq),
            _ if ty.text_kind().is_some() => return None,
            _ => {}
        }
        let p = doc.parent(at)?;
        if !matches!(one(p)?, Child::Component(k) if k == at) {
            return None;
        }
        if is_tag(doc, p, "label") {
            return Some((p, quote));
        }
        at = p;
    }
    None
}

/// Whether `c` is in a `<label>`, through what stands as its children.
fn in_a_label(doc: &Document, c: CompIdx) -> bool {
    std::iter::successors(doc.parent(c), |&p| doc.parent(p))
        .take_while(|&p| is(doc.component_type(p), TRANSPARENT))
        .any(|p| is_tag(doc, p, "label"))
}
