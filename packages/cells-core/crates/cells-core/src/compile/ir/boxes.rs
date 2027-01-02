//! Boxing, which outlining, planning and linking all do: an element that
//! fails becomes an `_error` element where it fails, keeping its name, and
//! what is under it dies with it. Boxing writes only its own table; the
//! build reads the box's row instead of what other stages made of it.
//! What it records is a [`Boxes`], which the driver hands to each stage
//! that boxes and to no other: a stage without one cannot box.
//!
//! What a box takes with it follows where the dependency on it is (ADR
//! 0050, decision 2):
//!
//! | The read | Where the dependency is | What boxing does |
//! |---|---|---|
//! | Of an ancestor | The tree | [`Boxes::box_in_place`] boxes the subtree ([`subtree`]) |
//! | A port of an element of the reader's template (`Arg::Elem`) | The plan | linking boxes the reader ([`Boxes::box_elem_reader`]) |
//! | A referent's settled type | The read list ([`Planned::reads`]) | linking boxes the reader in place, the box its cause |
//!
//! An element is boxed in place up to linking, when nothing has been
//! made from its plan. One sealing or the check fails on is named in a
//! [`Failure`], and the compile runs again from outlining with its node in
//! [`Boxes::prior`] (ADR 0050, decision 4).

use crate::compile::*;

/// What boxing records: the nodes an earlier compile boxed, the nodes
/// boxed here with their errors, and the first failure no element could
/// carry. Every stage reads the box table ([`Tables::boxes`]); only what
/// holds a [`Boxes`] writes it (`mark`).
pub(in crate::compile) struct Boxes<'a> {
    /// Nodes an earlier compile could not build: outlining compiles each
    /// as an `_error` element with its name but no children and no props.
    pub(in crate::compile) prior: &'a HashSet<NodeId>,
    /// Elements boxed where they failed, with their errors.
    errors: Vec<Diagnostic>,
    here: HashSet<NodeId>,
    /// The first failure no element could carry: the stage goes on, and
    /// the compile ends with it once the stage is done.
    restart: Option<Failure>,
    /// The stage running now, which boxes what it boxes (`enter`).
    stage: Stage,
    /// References an earlier compile found an error on a tag (a name a
    /// branch lacks, or gives another type, CHOICES-1.5): each names
    /// nothing now, and the tag is made with the blank (DIAGNOSTICS-2.7,
    /// #4594). Outlining hands them to the arenas.
    pub(in crate::compile) naming_nothing: Option<&'a HashSet<NodeId>>,
    /// References past the entries a math is written with, which an earlier
    /// compile found nothing can give one: each an error (DIAGNOSTICS-2.7,
    /// #5341). Outlining hands them to the arenas.
    pub(in crate::compile) never_given: Option<&'a HashSet<NodeId>>,
    /// The lists an earlier compile found differ in length under a name
    /// every branch of a choice declares (`Error::BranchListsDiffer`):
    /// each is a capped list now, its length a cell.
    pub(in crate::compile) live_lists: Option<&'a HashSet<NodeId>>,
    /// What a wrapper holds that isn't counted among its components
    /// (LISTS-2.4, [`Settled::uncounted`]).
    pub(in crate::compile) uncounted: Option<&'a crate::compile::uncounted::Uncounted>,
    /// Where a box's error is marked apart from the box, on what it holds
    /// (a conditional in a boxed answer, TYPES-2.3): kept, though under it.
    marked: HashSet<NodeId>,
    /// The elements boxed for what they read, which report nothing.
    silent: HashSet<NodeId>,
    /// The references one thing was refused as made from, each with the
    /// list it names: where that is a box too, its error is the only one.
    of_lists: Vec<(NodeId, TemplateId, ElemId)>,
}

/// What boxing records: the boxes' errors, and the failure to compile again
/// from.
impl<'a> Boxes<'a> {
    pub(in crate::compile) fn new(prior: &'a HashSet<NodeId>) -> Self {
        Boxes {
            prior,
            errors: Vec::new(),
            here: HashSet::default(),
            restart: None,
            stage: Stage::Outline,
            naming_nothing: None,
            never_given: None,
            live_lists: None,
            uncounted: None,
            marked: HashSet::default(),
            silent: HashSet::default(),
            of_lists: Vec::new(),
        }
    }

    /// The same record, with the references an earlier compile found name
    /// nothing ([`Boxes::naming_nothing`]).
    pub(in crate::compile) fn naming_nothing(mut self, refs: &'a HashSet<NodeId>) -> Self {
        self.naming_nothing = Some(refs);
        self
    }

    /// The same record, with the references an earlier compile found nothing
    /// gives an entry ([`Boxes::never_given`]).
    pub(in crate::compile) fn never_given(mut self, refs: &'a HashSet<NodeId>) -> Self {
        self.never_given = Some(refs);
        self
    }

    /// The same record, with the lists an earlier compile found need a
    /// live length ([`Boxes::live_lists`]).
    pub(in crate::compile) fn live_lists(mut self, lists: &'a HashSet<NodeId>) -> Self {
        self.live_lists = Some(lists);
        self
    }

    /// The same record, with what isn't counted among a wrapper's
    /// components ([`Boxes::uncounted`]).
    pub(in crate::compile) fn uncounted(
        mut self,
        nodes: &'a crate::compile::uncounted::Uncounted,
    ) -> Self {
        self.uncounted = Some(nodes);
        self
    }

    /// The same record, reading `prior` again: what a stage returns, its
    /// borrows of that stage's own input ended (planning's of the parse,
    /// which the compile then frees).
    pub(in crate::compile) fn relink<'b>(self, prior: &'b HashSet<NodeId>) -> Boxes<'b> {
        Boxes {
            prior,
            errors: self.errors,
            here: self.here,
            restart: self.restart,
            stage: self.stage,
            naming_nothing: None,
            never_given: None,
            live_lists: None,
            uncounted: None,
            marked: self.marked,
            silent: self.silent,
            of_lists: self.of_lists,
        }
    }

    /// Notes that one thing is refused as made from reference `m`, which
    /// names list `e` of template `t`, one a later stage may box.
    pub(in crate::compile) fn made_of_a_list(&mut self, m: NodeId, t: TemplateId, e: ElemId) {
        self.of_lists.push((m, t, e));
    }

    /// Once every stage that boxes is done: one thing made from a list in
    /// error is the blank, and reports nothing more (DIAGNOSTICS-2.4,
    /// DIAGNOSTICS-2.5, #5766), so the compile is made again with that
    /// reference naming nothing.
    pub(in crate::compile) fn blank_what_lists_in_error_make(&mut self, tables: &[Tables]) {
        let of = std::mem::take(&mut self.of_lists);
        if let Some(&(m, ..)) = of.iter().find(|&&(_, t, e)| tables[t.index()].is_box(e)) {
            self.fail(Error::BoxedReferent(String::new()), Some(m));
        }
    }

    /// Records `node` as boxed here, with its error.
    pub(in crate::compile) fn record(&mut self, node: NodeId, error: &Error) {
        // A cycle is marked at each reference written on it (NAMES-1.7).
        match error {
            Error::CycleAt { marks, .. } if !marks.is_empty() => {
                for &m in marks {
                    self.errors.push(Diagnostic::error(Some(m), error));
                }
            }
            // A reader boxed because what it names is a box reports
            // nothing: the referent's error was reported, where its
            // cause is written (DIAGNOSTICS-2.4, ADR 0027 as amended).
            Error::BoxedReferent(_) => {
                self.silent.insert(node);
            }
            // A reference that reads responses of undecided types is the
            // error, marked where it is written (TYPES-2.3).
            Error::ResponseTypesUndecided { mark, .. }
            | Error::ResponseTypesInCases { mark, .. } => {
                self.errors.push(Diagnostic::error(Some(*mark), error));
                self.marked.insert(*mark);
            }
            // Several, each where it is written (DIAGNOSTICS-2.3).
            Error::Several(list) => {
                for e in list {
                    match e {
                        Error::AtNode { mark, error } => {
                            self.errors.push(Diagnostic::error(Some(*mark), error));
                            self.marked.insert(*mark);
                        }
                        e => self.errors.push(Diagnostic::error(Some(node), e)),
                    }
                }
            }
            // One that says where it is written.
            Error::AtNode { mark, error } => {
                self.errors.push(Diagnostic::error(Some(*mark), error));
                self.marked.insert(*mark);
            }
            // Compiled again, its lists with live lengths.
            Error::NeedLiveLists { .. } => self.fail(error.clone(), Some(node)),
            // A node outlined in two places (a branch, and a copy of its
            // conditional) fails once for the author.
            _ => {
                let d = Diagnostic::error(Some(node), error);
                if !self
                    .errors
                    .iter()
                    .any(|x| x.node == d.node && x.code == d.code && x.message == d.message)
                {
                    self.errors.push(d);
                }
            }
        }
        self.here.insert(node);
    }

    /// Records `node` as boxed here with no error of its own: an element
    /// holding one of the parser's error nodes, whose diagnostic is that
    /// node's (ADR 0096). Nothing under it is checked further.
    pub(in crate::compile) fn record_quiet(&mut self, node: NodeId) {
        self.here.insert(node);
    }

    /// A failure no element can carry: kept, the first of them, for the
    /// compile to end with once the stage is done.
    pub(in crate::compile) fn fail(&mut self, error: Error, node: Option<NodeId>) {
        self.restart.get_or_insert(Failure { error, node });
    }

    /// The failure to compile again from, when a stage recorded one.
    pub(in crate::compile) fn restart_if_needed(&mut self) -> std::result::Result<(), Failure> {
        self.restart.take().map_or(Ok(()), Err)
    }

    /// Every node boxed, by an earlier compile or this one.
    pub(in crate::compile) fn all(&self) -> HashSet<NodeId> {
        let mut all = self.prior.clone();
        all.extend(self.here.iter().copied());
        all
    }

    /// Marks element `e` a box in `boxes`, a template's box table: the
    /// one write to that table, which only a holder of a [`Boxes`] makes.
    fn mark(&self, boxes: &mut [BoxState], e: ElemId, state: BoxState) {
        boxes[e.index()] = state;
    }

    /// Drops the errors reported on `nodes`.
    fn drop_errors_on(&mut self, nodes: &HashSet<NodeId>) {
        self.errors
            .retain(|d| !d.node.is_some_and(|n| nodes.contains(&n)));
    }

    /// The errors of the elements boxed here, once every stage is done.
    pub(in crate::compile) fn into_errors(self) -> Vec<Diagnostic> {
        self.errors
    }
}

/// The node of the nearest element written around element `e` of template
/// `t`, which has none of its own; None when only the document is.
fn written_around(templates: &[Outlined], t: TemplateId, e: ElemId) -> Option<NodeId> {
    let (mut t, mut e) = (t, e);
    loop {
        let scope = templates[t.index()].elems[e.index()].name_scope;
        (t, e) = if scope == ROOT_SCOPE {
            templates[t.index()].parent?
        } else {
            (t, scope)
        };
        if (t, e) == (TemplateId::new(0), ElemId::new(0)) {
            return None;
        }
        let node = templates[t.index()].elems[e.index()].node;
        if node != NodeId::NONE {
            return Some(node);
        }
    }
}

/// The node to box for element `e` of template `t`, which has none of its
/// own: of the nearest element written around it, else of the first written
/// in it. A failure at neither loses the whole document.
fn written_near(templates: &[Outlined], t: TemplateId, e: ElemId) -> Option<NodeId> {
    written_around(templates, t, e).or_else(|| {
        (subtree(templates, t, e).into_iter())
            .map(|(t, e)| templates[t.index()].elems[e.index()].node)
            .find(|&n| n != NodeId::NONE)
    })
}

/// Boxing: an element that fails made an `_error` element where it fails, and
/// what is under it with it. Writes only the boxes table (ADR 0031), and reads
/// outlining's rows, which it is handed; run by outlining, planning and
/// linking.
impl Boxes<'_> {
    /// The stage boxing from now on: the stage each box records as its
    /// maker, and which boxes a reader of a referent's type sees.
    pub(in crate::compile) fn enter(&mut self, stage: Stage) {
        self.stage = stage;
    }

    /// The boxes in `tables` a reader of a referent's type may see now:
    /// while planning, only outlining's.
    pub(in crate::compile) fn visible<'t>(&self, tables: &'t [Tables]) -> Visible<'t> {
        Visible {
            tables,
            stage: self.stage,
        }
    }

    /// Box element `e` where it failed: it becomes an `_error` element
    /// keeping its name, everything under it (its children, the templates
    /// of its repeats and choices) is dead, and the compile goes on. What
    /// read its facts is boxed in turn when linking.
    ///
    /// A clone is boxed silently. Any other element with no node is boxed
    /// all the same, and the failure recorded (the first, when there are
    /// several) for the compile to be made again once the stage is done,
    /// with the element written around it boxed.
    pub(in crate::compile) fn box_in_place(
        &mut self,
        templates: &[Outlined],
        tables: &mut [Tables],
        t: TemplateId,
        e: ElemId,
        error: Error,
    ) {
        let Elem { node, cloned, .. } = templates[t.index()].elems[e.index()];
        let doomed = subtree(templates, t, e);
        // One boxed for reading a box: that has the error
        // (DIAGNOSTICS-2.4).
        let told = matches!(error, Error::BoxedReferent(_));
        if node != NodeId::NONE {
            self.record(node, &error);
        } else if !cloned && !told {
            self.fail(error, written_near(templates, t, e));
        }
        for (dt, de) in doomed {
            self.make_box(templates, tables, dt, de, (dt, de) != (t, e));
        }
    }

    /// Box element `e`, which reads ports of element `x` of its template,
    /// now a box: `e` reports `x`'s error as its own, since `x` is under
    /// `e` (an answer's input, a choice input's choice) and reports
    /// nothing once `e` is boxed. An `x` with no error recorded here (a
    /// clone, one boxed by an earlier compile) gives a refusal naming it.
    pub(in crate::compile) fn box_elem_reader(
        &mut self,
        templates: &[Outlined],
        tables: &mut [Tables],
        t: TemplateId,
        e: ElemId,
        x: ElemId,
    ) {
        let x_el = &templates[t.index()].elems[x.index()];
        // One whose error is marked where it is written (an inline choice
        // input copying an input in a choice, REFERENCES-1.11) keeps it
        // there: the reader is boxed with nothing more to say.
        if x_el.node != NodeId::NONE && self.marked.contains(&x_el.node) {
            let node = templates[t.index()].elems[e.index()].node;
            if node != NodeId::NONE {
                self.silent.insert(node);
                self.here.insert(node);
            }
            for (dt, de) in subtree(templates, t, e) {
                self.make_box(templates, tables, dt, de, (dt, de) != (t, e));
            }
            return;
        }
        let found = (x_el.node != NodeId::NONE)
            .then(|| self.errors.iter().find(|d| d.node == Some(x_el.node)))
            .flatten()
            .cloned();
        let Some(mut diagnostic) = found else {
            let error = Error::Unsupported(format!(
                "a <{}> with an error of its own",
                x_el.component_type.tag()
            ));
            self.box_in_place(templates, tables, t, e, error);
            return;
        };
        let Elem { node, cloned, .. } = templates[t.index()].elems[e.index()];
        if node != NodeId::NONE {
            diagnostic.node = Some(node);
            self.errors.push(diagnostic);
            self.here.insert(node);
        } else if !cloned {
            let error = Error::Unsupported(diagnostic.message);
            self.fail(error, written_near(templates, t, e));
        }
        for (dt, de) in subtree(templates, t, e) {
            self.make_box(templates, tables, dt, de, (dt, de) != (t, e));
        }
    }

    /// Drop what boxes leave out of the diagnostics, once every stage that
    /// boxes is done: a box reports its error and nothing else, and what is
    /// under a box reports nothing. `warnings` are the planners'.
    pub(in crate::compile) fn drop_reports_of_boxes(
        &mut self,
        templates: &[Outlined],
        tables: &[Tables],
        warnings: &mut Vec<Diagnostic>,
    ) {
        let view = |t: TemplateId| TemplateRef {
            outlined: &templates[t.index()],
            tables: &tables[t.index()],
        };
        let mut boxes = HashSet::default();
        let mut dead = HashSet::default();
        for t in TemplateId::below(templates.len()) {
            let tpl = view(t);
            for (el, b) in tpl.outlined.elems.iter().zip(&tpl.tables.boxes) {
                if let BoxState::Boxed { dead: d, .. } = b
                    && el.node != NodeId::NONE
                {
                    if *d {
                        dead.insert(el.node);
                    }
                    boxes.insert(el.node);
                }
            }
        }
        // One boxed for what it reads reports nothing, so what is under it
        // still does: the cause may be there (a `<sort>` in a `<text>`), the
        // outermost of each (DIAGNOSTICS-1.2).
        for t in TemplateId::below(templates.len()) {
            let tpl = view(t);
            for (e, (el, b)) in tpl.outlined.elems.iter().zip(&tpl.tables.boxes).enumerate() {
                if !matches!(b, BoxState::Boxed { dead: false, .. })
                    || !self.silent.contains(&el.node)
                {
                    continue;
                }
                let node =
                    |(t, e): (TemplateId, ElemId)| templates[t.index()].elems[e.index()].node;
                let failed: Vec<_> = subtree(templates, t, ElemId::from_index(e))
                    .into_iter()
                    .skip(1)
                    .filter(|&at| {
                        node(at) != NodeId::NONE
                            && self.errors.iter().any(|d| d.node == Some(node(at)))
                    })
                    .collect();
                let mut under = HashSet::default();
                for &(ft, fe) in &failed {
                    under.extend(subtree(templates, ft, fe).into_iter().skip(1));
                }
                for at in failed {
                    if !under.contains(&at) {
                        dead.remove(&node(at));
                    }
                }
            }
        }
        // A `$ref` child's box is under a box when what it is a child of is.
        for t in TemplateId::below(templates.len()) {
            let tpl = view(t);
            for (rc, plan) in tpl
                .outlined
                .ref_children
                .iter()
                .zip(&tpl.tables.ref_child_plans)
            {
                let under_box = match rc.owner {
                    Some(e) => tpl.hides_contents(e),
                    None => tpl
                        .outlined
                        .parent
                        .is_some_and(|(pt, pe)| view(pt).hides_contents(pe)),
                };
                if *plan == RefChildPlan::Boxed && under_box {
                    dead.insert(rc.node);
                }
            }
        }
        if boxes.is_empty() && dead.is_empty() {
            return;
        }
        dead.retain(|n| !self.marked.contains(n));
        self.drop_errors_on(&dead);
        // A variants info is the document's, not the element's: kept here,
        // and dropped by the compile's loop from a box no cycle made
        // (`plan_and_check`, #4346).
        // So is a setting written as a reference to a point, an error at
        // its attribute reported beside the box's (DIAGNOSTICS-2.8, #3072),
        // and an attribute read as not written, a warning at it (#5768).
        warnings.retain(|d| {
            d.node.is_none_or(|n| !boxes.contains(&n))
                || crate::compile::variants::is_variant_stop(d.code)
                || (d.code == "doenet-w0106" && d.attribute.is_some())
                || (d.code == crate::diagnostics::IGNORED && d.attribute.is_some())
        });
    }

    /// Makes `e` a box in boxing's table: an `_error` element with no
    /// props, children or body as the build sees it, or, `dead`, one under
    /// a box, which no build makes.
    pub(in crate::compile) fn make_box(
        &mut self,
        templates: &[Outlined],
        tables: &mut [Tables],
        t: TemplateId,
        e: ElemId,
        dead: bool,
    ) {
        let by = self.stage;
        let row = Box::new(templates[t.index()].elems[e.index()].as_box());
        self.mark(
            &mut tables[t.index()].boxes,
            e,
            BoxState::Boxed {
                row,
                by,
                dead,
                keeps: false,
            },
        );
    }

    /// Makes `e`, an element holding one of the parser's error nodes, a
    /// box that keeps its children (ADR 0096): an `_error` element with no
    /// props or body, whose children outlining made as any element's are
    /// planned and built, and shown inside it, as the current core's
    /// `_error` keeps and renders the children of what it replaced.
    pub(in crate::compile) fn make_box_keeping_children(
        &mut self,
        templates: &[Outlined],
        tables: &mut [Tables],
        t: TemplateId,
        e: ElemId,
    ) {
        let by = self.stage;
        let el = &templates[t.index()].elems[e.index()];
        let mut row = Box::new(el.as_box());
        row.children = el.children.clone();
        self.mark(
            &mut tables[t.index()].boxes,
            e,
            BoxState::Boxed {
                row,
                by,
                dead: false,
                keeps: true,
            },
        );
    }
}

/// The boxes a reader of a referent's type may see while a stage runs
/// ([`Boxes::visible`]): what [`SourceReader::read_referent`] stops at.
#[derive(Clone, Copy)]
pub(in crate::compile) struct Visible<'t> {
    tables: &'t [Tables],
    stage: Stage,
}

impl Visible<'_> {
    /// Whether element `e` is a box a reader of its type may see.
    pub(in crate::compile) fn is_box(self, t: TemplateId, e: ElemId) -> bool {
        match &self.tables[t.index()].boxes[e.index()] {
            BoxState::Live => false,
            BoxState::Boxed { by, .. } => self.stage != Stage::Plan || *by == Stage::Outline,
        }
    }
}

/// Element `e` and everything under it: its children, theirs, and the
/// elements of every template a repeat or choice among them owns, `e`
/// first.
pub(in crate::compile) fn subtree(
    templates: &[Outlined],
    t: TemplateId,
    e: ElemId,
) -> Vec<(TemplateId, ElemId)> {
    let mut seen: HashSet<(TemplateId, ElemId)> = HashSet::from_iter([(t, e)]);
    let mut out = vec![(t, e)];
    let mut i = 0;
    while i < out.len() {
        let (ct, ce) = out[i];
        i += 1;
        let el = &templates[ct.index()].elems[ce.index()];
        let mut under: Vec<(TemplateId, ElemId)> = el
            .children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(x) => Some((ct, *x)),
                _ => None,
            })
            .collect();
        for (ti, tpl) in templates.iter().enumerate() {
            if tpl.parent == Some((ct, ce)) {
                let sub = TemplateId::from_index(ti);
                under.extend((0..tpl.elems.len()).map(|x| (sub, ElemId::from_index(x))));
            }
        }
        for k in under {
            if seen.insert(k) {
                out.push(k);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::compile::*;

    /// Template and element of the element named `name`.
    fn find(compiled: &Compiled, name: &str) -> (TemplateId, ElemId) {
        for (ti, tpl) in compiled.plans.templates.iter().enumerate() {
            for (ei, e) in tpl.elems.iter().enumerate() {
                if e.name != StrId::NONE && compiled.dast.strings.get(e.name).trim() == name {
                    return (TemplateId::from_index(ti), ElemId::from_index(ei));
                }
            }
        }
        panic!("no element named {name}");
    }

    /// Boxing writes only its own table: an element boxed while
    /// planning keeps the row outlining made, and so does one under it,
    /// while the build reads the box's row and makes nothing under it.
    #[test]
    fn a_box_keeps_what_outlining_made_of_it() {
        // `size` is a literal or one reference, so an expression in it is
        // refused and boxes the graph.
        let json = crate::testing::test_utils::dast_json(
            r#"<text name="b">small</text>
               <graph name="g" size="$b $b"><point name="a" x="1"/></graph>"#,
        );
        let dast = crate::dast::load(json.as_bytes()).unwrap();
        let compiled = crate::testing::compile(&dast).unwrap();
        let (t, g) = find(&compiled, "g");
        let (_, a) = find(&compiled, "a");
        let tpl = &compiled.plans.templates[t.index()];
        assert!(tpl.view().is_box(g) && !tpl.is_dead(g));
        assert_eq!(tpl.elems[g.index()].component_type.tag(), "graph");
        assert_eq!(tpl.elems[g.index()].children.len(), 1);
        assert!(tpl.row(g).component_type.plays(Role::Refused));
        assert!(tpl.row(g).children.is_empty());
        assert!(tpl.is_dead(a));
        assert_eq!(tpl.elems[a.index()].component_type.tag(), "point");
    }

    /// A `$ref` child that cannot be planned is boxed in planning's table
    /// of `$ref` children: no element is made for it, and the child list
    /// outlining made is left as it made it. (One that names nothing is
    /// planned, as the missing value: ADR 0046.)
    #[test]
    fn a_ref_child_that_cannot_be_planned_is_boxed_in_planning_table() {
        let json = crate::testing::test_utils::dast_json(
            r#"<repeatForSequence name="r" length="2"><number name="x">1</number></repeatForSequence>
               <numberInput name="k"/><p name="p">$r[$k-].x</p>"#,
        );
        let dast = crate::dast::load(json.as_bytes()).unwrap();
        let compiled = crate::testing::compile(&dast).unwrap();
        let (t, p) = find(&compiled, "p");
        let tpl = &compiled.plans.templates[t.index()];
        assert!(
            tpl.elems
                .iter()
                .all(|e| !e.component_type.plays(Role::Refused))
        );
        let [Child::Macro(id)] = tpl.elems[p.index()].children[..] else {
            panic!("one $ref child");
        };
        assert_eq!(tpl.tables.ref_child_plans[id.index()], RefChildPlan::Boxed);
        assert!(
            compiled
                .diagnostics
                .iter()
                .any(|d| d.code == "cells-dynamic-index")
        );
    }
}
