//! Outlining, the compile's first stage: every element, template and name
//! from the DAST, what a reference reads of each that its own source
//! settles, container copies' clones, a choice's branches and an answer's
//! synthetic children. It plans nothing.

mod added;
mod answer;
mod blank_text;
mod branch_props;
mod choice;
mod copies;
mod entry_rows;
mod index_exprs;
mod inner;
mod lists;
mod over_iterations;
mod over_values;
mod pasted_inputs;
pub(in crate::compile) use over_values::is_whole;
mod repeat_copies;
mod repeat_items;

use crate::compile::*;

/// How a `<list>`'s type settles it ([`Settle::ListByEntry`]).
type ListSettle =
    fn(Option<&str>, &[ComponentType]) -> Result<crate::components::values::list::Settled>;

/// Outlining's view: the source, what it settles as it makes it, the rows of
/// the tables it makes for each element, the [`Outline`] it fills for the
/// stages after it, and what it needs only while it runs. The driver takes
/// what it made apart once it is done; nothing writes [`Settled`] after.
struct Outlining<'a> {
    /// The source being compiled.
    dast: &'a Dast,
    /// What outlining settles, as it makes it.
    settled: Settled,
    /// Boxing's and planning's tables: a template's and an element's row
    /// for each outlining makes.
    tables: Vec<Tables>,
    /// What outlining appends to: the reference plans of extends, clones
    /// and an answer's whens.
    ar: Arenas,
    /// What boxing records, outlining's while it runs.
    boxes: Boxes<'a>,
    /// What outlining hands on, as it fills it.
    work: Outline,
    /// The container copies (`<graph extend="$g"/>`) the walk found, which
    /// get their clones once every name is in the table.
    container_copies: Vec<(TemplateId, ElemId)>,
    /// The container copies of a spreadsheet's cell by its address
    /// (`<cell extend="$s.cells[2][1]"/>`), expanded once the
    /// spreadsheets' grids are made; and whether they are.
    grid_copies: Vec<(TemplateId, ElemId)>,
    /// `$ref` children naming a spreadsheet's whole range, row, column or
    /// grid in a spreadsheet, made its cells once the grids are
    /// (`make_grid_refs`).
    grid_refs: Vec<(TemplateId, RefChildId)>,
    grids_made: bool,
    /// By (template, element), the container copies expanding now and
    /// those done: one reached again while it expands is a cycle.
    expanding: HashSet<(TemplateId, ElemId)>,
    /// The container copies expanding now, in the order they started:
    /// those from one reached again on are the copies on its loop.
    expanding_stack: Vec<(TemplateId, ElemId)>,
    expanded: HashSet<(TemplateId, ElemId)>,
    /// The copies of repeats (`<repeat copy="$r"/>`, a bare `$r`) whose
    /// bodies are rebuilt from their referents' DoenetML once every name
    /// is in the table (COPIES-1.10).
    repeat_copies: Vec<(TemplateId, ElemId)>,
    /// Extends and copies of a reactive choice (`<feedback extend="$fb"/>`),
    /// rebuilt from their referent's DoenetML once every name is in the
    /// table (`rebuild_choice_extends`, #3767).
    choice_extends: Vec<(TemplateId, ElemId)>,
    /// While set, a choice outlined registers no branch names: a rebuilt
    /// one's are its referent's, already registered (#3767).
    no_branch_names: bool,
    /// What the copies the choice outlined next is made through write on
    /// it; None for one outlined as written.
    choice_made: Option<choice::ChoiceMade>,
    /// The `<setup>`s written among the items of an element outlined now,
    /// which stand before it (`add_children`).
    lifted: Vec<(TemplateId, ElemId)>,
    /// That of each choice made so, for one made from it.
    choices_made: HashMap<(TemplateId, ElemId), choice::ChoiceMade>,
    /// The choice an extend being rebuilt names, where its path names
    /// none by itself (a case copy's, ADR 0143 decision 3).
    choice_extend_target: Option<(TemplateId, ElemId)>,
    /// The bare `$ref` children `choice_ref` could not plan before the
    /// container copies they read through were made (`$g.s`, `g` a group
    /// made from a pick): tried again once they are (#3894).
    awaiting_choice_refs: Vec<(TemplateId, RefChildId)>,
    /// Each extend or copy of a choice or a repeat (`<conditionalContent
    /// extend="$s2.c"/>`) that waits for the container copies it reads
    /// through.
    awaiting_extends: Vec<(TemplateId, ElemId)>,
    /// The bare `$ref` children that may name a container, and read
    /// through a container copy whose clones were not made yet.
    awaiting_container_refs: Vec<(TemplateId, RefChildId)>,
    /// The bare `$ref` child each group showing what a name in a
    /// conditional's cases names (`$cc.x`) was made for.
    case_refs: HashMap<(TemplateId, ElemId), RefChildId>,
    /// The names registered for a choice shown again
    /// (`register_shown_names`).
    shown_names: HashSet<(TemplateId, ElemId, NameId)>,
    /// The `<repeat for>`s the walk found, whose items take the type of
    /// what `for` names once every name is in the table.
    repeat_items: Vec<(TemplateId, ElemId)>,
    /// Each clone outlined again from what was itself outlined again, with
    /// its original ([`Self::outlined_again`]).
    clones_outlined: Vec<(TemplateId, ElemId, (TemplateId, ElemId))>,
    /// Each component made in a case for a copied container's clone of an
    /// extend made case by case, with that container.
    case_clones: Vec<((TemplateId, ElemId), (TemplateId, ElemId))>,
    /// The bodies of the repeats whose `for` names nothing: no iteration
    /// is made, so an extend of the item extends nothing, unchecked
    /// (DIAGNOSTICS-2.4).
    items_of_nothing: HashSet<TemplateId>,
    /// The `$ref` children a container copy was looked for at, planned
    /// from template, scope and node, that named nothing then: planned
    /// again once the repeats' items are typed, so what one names through
    /// an item (`$w.x`) is found, and what still names nothing is
    /// reported.
    unnamed_refs: Vec<(TemplateId, ElemId, NodeId)>,
    /// The extends of an answer: clones of their referent, made once the
    /// answers' own children are (`add_answer_children`).
    answer_extends: Vec<(TemplateId, ElemId)>,
    /// Those of them that are clones, in a copy of what holds one: each
    /// the extend it is of, and the copy.
    answer_extend_clones: HashMap<(TemplateId, ElemId), ((TemplateId, ElemId), ElemId)>,
    /// Extends that name a response an answer records of a value
    /// (`$a.submittedResponses.L`, ADR 0098): planned again once the
    /// answers' responses are made.
    response_extends: Vec<(TemplateId, ElemId)>,
    /// The copies of a repeat's item named from outside the repeat
    /// (`<group extend="$r[1].v"/>`), which wait for the repeats' items.
    item_copies: Vec<(TemplateId, ElemId)>,
    /// The repeats' items are typed.
    items_settled: bool,
    /// The extends of an answer that write what they can't, with the error.
    answer_errors: Vec<(TemplateId, ElemId, Error)>,
    /// The lists that read as one reference, each a list over a math
    /// value or not by what it names once every name is in the table (ADR
    /// 0063).
    over_values: Vec<(TemplateId, ElemId)>,
    /// Each list that settled as a typed list its references could make
    /// capped once the `<indexOf>`s of list targets are lists: checked
    /// again then (ADR 0129).
    uncapped_lists: Vec<(TemplateId, ElemId, Vec<RefId>)>,
    /// Each `<list>`, settled as a typed list once names resolve, with
    /// how its type settles it.
    lists: Vec<(TemplateId, ElemId, ListSettle)>,
    /// The shapes whose `vertices` are one reference, or that extend
    /// another, each over a repeat's points or not by what it names once
    /// every name is in the table (ADR 0075).
    over_iterations: Vec<(TemplateId, ElemId)>,
    /// By (template, element), the copy a clone's name is visible up to:
    /// the container copy that made it, so a copy of that copy makes its
    /// clone's clone visible up to the copy's clone, not further.
    clone_stops: HashMap<(TemplateId, ElemId), ElemId>,
    /// The adder whose children each `_addedChildren` holds (ADR 0138).
    adder_nodes: HashMap<(TemplateId, ElemId), Vec<NodeId>>,
    /// The container copies a bare `$ref` child makes (`$p` of a `<p>`),
    /// which no `extend` attribute marks.
    ref_copies: HashSet<(TemplateId, ElemId)>,
    /// The elements holding one of the parser's error nodes (ADR 0096).
    parse_holders: HashSet<NodeId>,
    /// The choices written directly in an element whose content is math
    /// text (`<math><conditionalContent>…`), by node, with that element's
    /// node: a case of text there is a math of its own (CORE-REQUESTS
    /// row 14).
    math_choices: HashMap<NodeId, NodeId>,
    /// The conditionals written directly in a `<boolean>` or a
    /// `<booleanInput>`: a case of text and references there is a boolean
    /// of its own, which a condition reads as the case shown (#5217).
    boolean_choices: crate::fx::HashSet<NodeId>,
    /// Whether the element whose children are being outlined, or the
    /// nearest one that does not stand as its children, keeps blank text
    /// (ADR 0096).
    blank_receiver: bool,
    /// Whether the element whose children are being outlined is inside an
    /// `<answer parseScientificNotation>`, whose maths read it (#2986).
    scientific_answer: bool,
    /// How the math operator whose children are being outlined reads
    /// math text, its literal settings over those of an operator around
    /// it: what a `<math>` written in it reads where it writes none.
    operator_read: Option<OperatorRead>,
    /// What each `<math>` written in a math operator takes from it where
    /// it writes none (`math_read`).
    operand_reads: HashMap<NodeId, OperatorRead>,
}

/// The settings a math operator's own `<math>` children take from it
/// where they write none, as the current core's `<math>` falls back to its
/// parent's `splitSymbols`, `functionSymbols` and
/// `parseScientificNotation` (`fallBackToParentStateVariable`): each as
/// literally written, on it or an operator around it.
#[derive(Clone, Default)]
struct OperatorRead {
    split: Option<bool>,
    function_symbols: Option<String>,
    scientific: Option<bool>,
    /// Its `referencesAreFunctionSymbols` attribute, which a `<math>` in
    /// it that writes none reads (`fallBackToParentStateVariable`).
    function_refs: Option<crate::dast::AttrId>,
}

/// The references written deeper in element `n`'s attributes, as
/// [`Settled::attr_within`] holds them: in an index (`$w[$i]`), an
/// evaluation (`$$f($a)`) or a condition. An element in an attribute is
/// part of the element the attribute is on, whichever is met first.
fn within_attributes(d: &Dast, n: NodeId, owners: &mut HashMap<NodeId, NodeId>) {
    let owner = owners.get(&n).copied().unwrap_or(n);
    let mut within: Vec<NodeId> = d
        .attrs(n)
        .flat_map(|a| d.attr_children(a))
        .copied()
        .filter(|&c| d.kind(c) == NodeKind::Element || d.macro_has_index(c))
        .collect();
    while let Some(c) = within.pop() {
        let inside = |c: &NodeId| matches!(d.kind(*c), NodeKind::Element | NodeKind::Macro);
        let from = within.len();
        if d.kind(c) == NodeKind::Element {
            within.extend(d.children(c).iter().copied().filter(inside));
            for a in d.attrs(c) {
                within.extend(d.attr_children(a).iter().copied().filter(inside));
            }
            owners.insert(c, owner);
        } else {
            for part in d.macro_parts(c) {
                for index in d.part_indices(part) {
                    within.extend(index.iter().copied().filter(inside));
                }
            }
        }
        for &x in &within[from..] {
            owners.insert(x, owner);
        }
    }
}

/// Outline `dast`, with what boxing records: what it settles, its rows of
/// boxing's and planning's tables, the arenas it appended to, the boxes, and
/// the work it found for the stages after it.
pub(in crate::compile) fn outline<'a>(
    dast: &'a Dast,
    boxes: Boxes<'a>,
) -> (Settled, Vec<Tables>, Arenas, Boxes<'a>, Outline) {
    let mut outlining = Outlining::new(dast, boxes);
    crate::trace::span("outline").run(|| outlining.outline());
    let Outlining {
        settled,
        tables,
        ar,
        boxes,
        work,
        ..
    } = outlining;
    (settled, tables, ar, boxes, work)
}

/// Whether element `n` reads its content as math and holds a label and nothing
/// else to read: the label is its content, no value it reads (#4976). Beside
/// other content, or on what takes its value from a source, it is its label.
fn label_alone_in_math(dast: &Dast, n: NodeId) -> bool {
    matches!(dast.str(n), "number" | "integer" | "math")
        && !dast
            .attrs(n)
            .any(|a| crate::dast::is_extend_attr(dast.attr_name(a)))
        && dast.children(n).iter().all(|&c| match dast.kind(c) {
            NodeKind::Text => dast.str(c).trim().is_empty(),
            NodeKind::Element => dast.str(c) == "label",
            NodeKind::Macro => false,
            NodeKind::Other => true,
        })
}

/// Outlining: elements, templates and names from the DAST, and what a reference
/// reads of each; plans nothing (ADR 0030). Writes what it settles
/// ([`Settled`]) and the work for the stages after it ([`Outline`]).
impl<'a> Outlining<'a> {
    /// Outlining of `dast`, with what boxing records: nothing made yet.
    fn new(dast: &'a Dast, boxes: Boxes<'a>) -> Self {
        let mut settled = Settled {
            uncounted: boxes.uncounted.cloned().unwrap_or_default(),
            ..Settled::default()
        };
        // The references written in attributes, by the element they are
        // written on (NAMES-2.1).
        for k in 0..dast.len() {
            let n = NodeId::from_index(k);
            if dast.kind(n) != NodeKind::Element {
                continue;
            }
            for a in dast.attrs(n) {
                for &c in dast.attr_children(a) {
                    if dast.kind(c) == NodeKind::Macro {
                        settled.attr_owner.insert(c, n);
                    }
                }
            }
            within_attributes(dast, n, &mut settled.attr_within);
            // A label in a text is its content (CORE-REQUESTS row 122), and
            // so is one in a list of texts, an entry of its text (#3163), or
            // of booleans, where it is false with a warning (#4970), and
            // one among the items of a sort or a shuffle, which is content
            // there (LISTS-2.5, #5765).
            if list_of_texts(dast, n, 0)
                || ComponentType::from_tag(dast.str(n)).is_some_and(|ty| {
                    (ty.def().flags.joins_elements || ty.resolve_prop("componentOrder").is_some())
                        && ty.prop_index("label").is_none()
                })
                || label_alone_in_math(dast, n)
            {
                for &c in dast.children(n) {
                    if dast.kind(c) == NodeKind::Element && dast.str(c) == "label" {
                        settled.content_labels.insert(c);
                    }
                }
            }
        }
        settled.description_refs = description_refs(dast, "description");
        for n in NodeId::below(dast.len()) {
            use crate::components::values::text;
            (settled.left_out).extend(text::left_out(dast, n));
            (settled.left_out).extend(text::inputs_in_text(dast, n));
            for &c in dast.children(n) {
                if crate::components::values::math::left_out_of_number(dast, n, c)
                    || unknown_beside_what_is_read(dast, n, c)
                {
                    settled.left_out.insert(c);
                }
            }
        }
        Outlining {
            dast,
            settled,
            tables: Vec::new(),
            ar: {
                let mut ar = Arenas::default();
                ar.naming_nothing = boxes.naming_nothing.cloned().unwrap_or_default();
                ar.never_given = boxes.never_given.cloned().unwrap_or_default();
                ar
            },
            boxes,
            work: Outline::default(),
            container_copies: Vec::new(),
            grid_copies: Vec::new(),
            grid_refs: Vec::new(),
            grids_made: false,
            expanding: HashSet::default(),
            expanding_stack: Vec::new(),
            expanded: HashSet::default(),
            repeat_copies: Vec::new(),
            choice_extends: Vec::new(),
            no_branch_names: false,
            choice_made: None,
            lifted: Vec::new(),
            choices_made: HashMap::default(),
            choice_extend_target: None,
            awaiting_choice_refs: Vec::new(),
            awaiting_extends: Vec::new(),
            awaiting_container_refs: Vec::new(),
            case_refs: HashMap::default(),
            shown_names: HashSet::default(),
            repeat_items: Vec::new(),
            clones_outlined: Vec::new(),
            case_clones: Vec::new(),
            items_of_nothing: HashSet::default(),
            unnamed_refs: Vec::new(),
            answer_extends: Vec::new(),
            answer_extend_clones: HashMap::default(),
            response_extends: Vec::new(),
            item_copies: Vec::new(),
            items_settled: false,
            answer_errors: Vec::new(),
            over_values: Vec::new(),
            uncapped_lists: Vec::new(),
            lists: Vec::new(),
            over_iterations: Vec::new(),
            clone_stops: HashMap::default(),
            adder_nodes: HashMap::default(),
            ref_copies: HashSet::default(),
            parse_holders: blank_text::parse_holders(dast),
            math_choices: HashMap::default(),
            boolean_choices: Default::default(),
            blank_receiver: true,
            scientific_answer: false,
            operator_read: None,
            operand_reads: HashMap::default(),
        }
    }

    /// Outline the document: what it settles in `settled`, its rows of the
    /// tables in `tables`, and the work for the stages after it in `work`.
    fn outline(&mut self) {
        let dast = self.dast;
        for n in NodeId::below(dast.len()) {
            for c in crate::components::values::text::inputs_in_text(dast, n) {
                let error = self.rd().input_in_value(c);
                self.ar.error_at(c, &error.expect("an input in a value"));
            }
        }
        // Template 0, the document's.
        self.push_template(None);
        // Template 0 is the document: its one child is the root component.
        let doc_el = dast
            .children(Dast::ROOT)
            .iter()
            .copied()
            .find(|&n| dast.kind(n) == NodeKind::Element && dast.str(n) == "document");
        let children = match doc_el {
            Some(el) => vec![Child::Elem(self.add_elem(
                TemplateId::new(0),
                el,
                ROOT_SCOPE,
            ))],
            None => {
                // Synthesize a root when the DAST was not normalized; it is
                // planned with every element (`plan_synthetic`).
                let e = self.add_synthetic(TemplateId::new(0), Role::Root.ty(), StrId::NONE);
                self.work.to_plan.push((TemplateId::new(0), e));
                let kids = self.add_children(
                    TemplateId::new(0),
                    Some(e),
                    ROOT_SCOPE,
                    dast.children(Dast::ROOT),
                    false,
                );
                self.outlined_mut(TemplateId::new(0)).elems[e.index()].children = kids;
                vec![Child::Elem(e)]
            }
        };
        self.outlined_mut(TemplateId::new(0)).children = children;
        // The children each adder adds to its target, once names resolve.
        self.add_added_children();
        self.add_sites();
        self.add_index_exprs();
        // What a reference reads of a child (`$s.title`) skips the ones
        // superseded: marked once the written tree stands, and again once
        // the clones and the answers' children are in place.
        self.mark_superseded();
        // Before a bare `$s` is made what the sequence it names is.
        self.type_copies_of_sequences();
        self.refuse_pasted_inputs();
        // A list copying a repeat holds a copy of it (#3015).
        self.list_copies_of_repeats();
        crate::trace::span("repeat copies").run(|| self.rebuild_repeat_copies());
        self.rebuild_choice_extends();
        self.make_case_lists(0);
        self.name_case_descriptions(0);
        self.type_copies_of_substitutes();
        self.repeat_computed_picks();
        self.wrap_indexed_refs(true);
        let waiting = self.work.macros.len();
        crate::trace::span("lists").run(|| self.settle_lists());
        self.drop_unlike_case_lists();
        self.copy_collections_in_lists(waiting);
        // Once lists are settled, an `<indexOf>` of a list target is a list
        // too (#3984), before any reference reads its props.
        self.settle_index_of_lists();
        // A typed list reading an `<indexOf>` that just became a list of
        // positions whose count is a cell is the capped list of its type.
        self.cap_lists_of_positions();
        // A typed list's repeat whose iterations are each a bare
        // reference: each an entry of the list's type (row 175).
        self.wrap_bare_iterations();
        // A branch or an iteration holding one bare reference, reached into
        // by an index: the component it names, made there (#4584).
        self.wrap_indexed_refs(false);
        crate::trace::span("ordered refs").run(|| self.add_ordered_refs());
        crate::trace::span("branch props").run(|| {
            self.make_inner_names(0);
            self.make_branch_props(0);
            self.make_case_maths(0);
            self.make_case_ones(0);
            self.make_case_texts(0);
            self.make_branch_items(0);
        });
        let with_props = self.settled.choices.len();
        self.find_copies_of_orders();
        let waits = self.find_copies_of_values();
        self.find_extends_in_cases();
        let templates = self.settled.templates.len();
        self.add_unwritten_boxes();
        crate::trace::span("container refs").run(|| self.make_container_refs());
        {
            let _s = crate::trace::span("container copies");
            crate::trace::count("copies", self.container_copies.len());
            self.expand_container_copies();
            // Those of what a copy just made holds.
            while waits && {
                self.find_copies_of_values();
                !self.container_copies.is_empty()
            } {
                self.expand_container_copies();
            }
            while self.find_extends_in_cases() {
                self.expand_container_copies();
            }
        }
        self.name_case_descriptions(with_props);
        self.repeat_computed_picks();
        // The lists a copied choice's options hold settle now, as the
        // source's did, those made of what its cases hold among them.
        let copied = self.settled.choices.len() > with_props;
        if copied {
            self.make_case_lists(with_props);
        }
        self.settle_lists();
        if copied {
            self.drop_unlike_case_lists();
        }
        // A bare `$g.s` read through a container copy, now made.
        self.rebuild_awaiting_choice_refs(templates);
        self.make_awaiting_container_refs();
        // The options a container copy was just made of (`<group
        // extend="$s"/>`), as those written.
        self.wrap_indexed_refs(false);
        // And the choices those made.
        self.make_inner_names(with_props);
        self.make_branch_props(with_props);
        self.make_case_maths(with_props);
        self.make_case_ones(with_props);
        self.make_case_texts(with_props);
        self.make_branch_items(with_props);
        // A repeat's item is typed before the extends are planned: an
        // extend of one (`<math extend="$x">`) plans against the type its
        // sequence gives it, not the untyped item (#3413).
        crate::trace::span("repeat items").run(|| self.settle_repeat_items());
        self.items_settled = true;
        for (t, e) in std::mem::take(&mut self.item_copies) {
            // A failure is boxed in place, as the spreadsheets' below.
            let _ = self.expand_container_copy(t, e);
        }
        self.make_record_item_refs();
        // A property after an entry of a list, before what names nothing is
        // reported; and of the lists settled after.
        crate::trace::span("entry rows").run(|| self.add_entry_rows());
        let unnamed = self.unnamed_outside_orders();
        self.report_unnamed(unnamed);
        crate::trace::span("sheet grids").run(|| self.add_sheet_grids());
        self.grids_made = true;
        for (t, e) in std::mem::take(&mut self.grid_copies) {
            // A failure is boxed in place: only a cycle is returned, which
            // is reported where it is read.
            let _ = self.expand_container_copy(t, e);
            // The spreadsheets it copied, for the next copy to name.
            self.add_sheet_grids();
        }
        self.settle_lists_of_copies();
        self.make_grid_refs();
        crate::trace::span("entry rows").run(|| self.add_entry_rows());
        crate::trace::span("extends").run(|| self.plan_extends());
        crate::trace::span("over values").run(|| self.settle_over_values());
        crate::trace::span("drawn refs").run(|| self.make_drawn_refs());
        crate::trace::span("over iterations").run(|| self.settle_over_iterations());
        crate::trace::span("answer children").run(|| self.add_answer_children());
        self.settled.answers_outlined = true;
        self.make_branch_responses();
        // One of a copy's own responses waits for the copy's.
        let mut waiting = Vec::new();
        for (t, e) in std::mem::take(&mut self.response_extends) {
            match self.with_clones(|cp| cp.plan_extend(t, e)) {
                Ok(_) => {}
                Err(crate::error::Error::NoResponse(_)) => waiting.push((t, e)),
                Err(error) => {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error)
                }
            }
        }
        crate::trace::span("answer clones").run(|| {
            let clones = self.answer_clones();
            self.clone_answer_children(clones);
        });
        // An extend of an answer: its clones, of the answer's children and
        // of those outlining made for it, and the clone it then is; or the
        // error at what it writes that it can't.
        for (t, e, error) in std::mem::take(&mut self.answer_errors) {
            if !self.tables[t.index()].is_box(e) {
                self.boxes
                    .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
            }
        }
        for (t, e) in std::mem::take(&mut self.answer_extends) {
            self.settle_answer_extend_clone(t, e);
            // Made already, for what reads inside it: before its referent
            // had its responses, which it then has none of.
            let early = self.expanded.contains(&(t, e));
            // A failure boxes the extend itself.
            let _ = self.expand_container_copy(t, e);
            if self.outlined(t).elems[e.index()].extend.is_some()
                && !self.tables[t.index()].is_box(e)
            {
                self.outlined_mut(t).elems[e.index()].cloned = true;
                // A copy is a clone of its referent, planned as it is with
                // what it plans remapped to the copy's own rows (#4073,
                // COPIES-1.1); an extend is the same answer, aliased.
                if self.outlined(t).elems[e.index()].copy.unlinked()
                    && let Some(map) = self.work.clones.maps.get(&(t, e))
                    && let Some((&r, _)) = map.elems.iter().find(|&(_, &c)| c == e)
                {
                    let from = map.from;
                    self.work.clones.of.insert((t, e), ((from, r), e));
                    if early {
                        self.clone_answer_children(vec![(t, e)]);
                    }
                }
            }
        }
        for (t, e) in waiting {
            if let Err(error) = self.with_clones(|cp| cp.plan_extend(t, e)) {
                self.boxes
                    .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
            }
        }
        self.settle_clones_outlined();
        self.settle_case_clones();
        self.settle_replacements();
        crate::trace::span("inner inputs").run(|| self.add_inner_inputs());
        crate::trace::span("read once").run(|| self.mark_superseded());
        self.report_superseded();
        self.count_gathered();
        self.settle_order_kinds();
        let named_in_orders = std::mem::take(&mut self.unnamed_refs);
        self.report_unnamed(named_in_orders);
    }

    /// Reports each of `refs` that still names nothing.
    fn report_unnamed(&mut self, refs: Vec<(TemplateId, ElemId, NodeId)>) {
        for (t, scope, m) in refs {
            let n = self.ar.refs.len();
            let _ = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, scope, m);
            self.ar.truncate_refs(n);
        }
    }

    /// Takes the references that name nothing yet, but those through the
    /// name of a sort or a shuffle, which wait until what it holds is known:
    /// a name after an index into it reads by that (`$s[2].x`, #4717).
    fn unnamed_outside_orders(&mut self) -> Vec<(TemplateId, ElemId, NodeId)> {
        let refs = std::mem::take(&mut self.unnamed_refs);
        if refs.is_empty() {
            return refs;
        }
        let d = self.dast;
        let orders: Vec<&str> = (self.settled.templates.iter())
            .flat_map(|t| &t.elems)
            .filter(|el| el.component_type.lists_its_operands() && el.name != StrId::NONE)
            .map(|el| d.strings.get(el.name))
            .collect();
        let (wait, now) = refs.into_iter().partition(|&(_, _, m)| {
            (d.macro_path(m).iter()).any(|&s| {
                let name = d.strings.get(s).trim();
                orders.iter().any(|o| o.eq_ignore_ascii_case(name))
            })
        });
        self.unnamed_refs = wait;
        now
    }

    /// How many each collect of points gathers, where its source says
    /// ([`Settled::gathered`]), for those that read its points one by one;
    /// and the lists a collect of lists gathers.
    fn count_gathered(&mut self) {
        let points = crate::components::Role::ListPoint.ty();
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let Body::Collect { component_type } = self.outlined(t).elems[e.index()].body
                else {
                    continue;
                };
                let rd = Reader::new(self.dast, &self.settled);
                if component_type.lists_entries() {
                    if let Some(found) = rd.gathered_members(&mut self.ar, t, e) {
                        self.settled.gathered_lists.insert((t, e), found);
                    }
                    continue;
                }
                if component_type != points {
                    continue;
                }
                if let Some(n) = rd.gathered_count(&mut self.ar, t, e) {
                    self.settled.gathered.insert((t, e), n);
                }
            }
        }
    }

    /// Of each element's children of a type it uses only one of, the
    /// earlier ones, superseded by the last (REFERENCES-1.7), in the order
    /// they stand: a container copy's clones before its own children.
    fn mark_superseded(&mut self) {
        for tpl in &mut self.settled.templates {
            let mut superseded = crate::fx::HashSet::default();
            for el in &tpl.elems {
                if el.children.len() < 2 {
                    continue;
                }
                let elems = tpl.elems.as_slice();
                superseded.extend(el.component_type.superseded(el.children.iter().filter_map(
                    |c| match *c {
                        Child::Elem(k) => Some((k, elems[k.index()].component_type)),
                        _ => None,
                    },
                )));
            }
            tpl.superseded = superseded;
        }
    }

    /// An info at each child written in place that a later one of its type
    /// replaces (a second `<title>`), at load: writing another is how one
    /// is replaced (REFERENCES-1.7, #5444). One a copy or an extend has
    /// from its source, which the one written there replaces, gives none.
    fn report_superseded(&mut self) {
        let d = self.dast;
        let mut seen = crate::fx::HashSet::default();
        let mut infos = Vec::new();
        for tpl in &self.settled.templates {
            for parent in &tpl.elems {
                // Text beside `<math>`s makes one value of them all (a
                // matrix's `<math>`s around `+`): none is replaced.
                let text_beside = parent.node != NodeId::NONE
                    && d.kind(parent.node) == crate::dast::NodeKind::Element
                    && d.children(parent.node).iter().any(|&c| {
                        d.kind(c) == crate::dast::NodeKind::Text && !d.str(c).trim().is_empty()
                    });
                // A graph's `<xLabel>`s, and its `<yLabel>`s, one type
                // apart by their tags: of each, the last is drawn.
                if parent.component_type.resolve_prop("xLabel").is_some() {
                    for axis in ["xLabel", "yLabel"] {
                        let written: Vec<NodeId> = parent
                            .children
                            .iter()
                            .filter_map(|c| match *c {
                                Child::Elem(k) => Some(&tpl.elems[k.index()]),
                                _ => None,
                            })
                            .filter(|el| {
                                el.node != NodeId::NONE
                                    && !el.cloned
                                    && d.kind(el.node) == crate::dast::NodeKind::Element
                                    && d.str(el.node) == axis
                            })
                            .map(|el| el.node)
                            .collect();
                        if let [earlier @ .., _] = &written[..] {
                            for &n in earlier {
                                if seen.insert(n) {
                                    infos.push((n, axis));
                                }
                            }
                        }
                    }
                }
                // One that every case of a later `<conditionalContent>`
                // replaces, an `<else>` among them, whichever is shown.
                if parent.node != NodeId::NONE
                    && d.kind(parent.node) == crate::dast::NodeKind::Element
                {
                    let read_once = parent.component_type.def().read_once;
                    let kids = d.children(parent.node);
                    let element = |n: NodeId, tag: &str| {
                        d.kind(n) == crate::dast::NodeKind::Element && d.str(n) == tag
                    };
                    for (i, &cc) in kids.iter().enumerate() {
                        if !element(cc, "conditionalContent")
                            || d.attr_peek(cc, "condition").is_some()
                        {
                            continue;
                        }
                        let branches: Vec<NodeId> = d
                            .children(cc)
                            .iter()
                            .copied()
                            .filter(|&b| d.kind(b) == crate::dast::NodeKind::Element)
                            .collect();
                        // An `<else>` is read as a `<case>` with no condition.
                        let otherwise = |b: NodeId| {
                            element(b, "else")
                                || (element(b, "case") && d.attr_peek(b, "condition").is_none())
                        };
                        if !branches.iter().any(|&b| otherwise(b))
                            || !branches
                                .iter()
                                .all(|&b| element(b, "case") || element(b, "else"))
                        {
                            continue;
                        }
                        for tag in ["title", "label", "shortDescription", "caption"] {
                            let Some(ty) = ComponentType::from_tag(tag) else {
                                continue;
                            };
                            if !read_once.contains(&ty)
                                || !branches.iter().all(|&b| {
                                    // A case's content, in the group it is
                                    // read into.
                                    d.children(b).iter().any(|&k| {
                                        element(k, tag)
                                            || (element(k, "group")
                                                && d.children(k).iter().any(|&g| element(g, tag)))
                                    })
                                })
                            {
                                continue;
                            }
                            for &n in &kids[..i] {
                                if element(n, tag) && d.copy_kind(n).is_none() && seen.insert(n) {
                                    infos.push((n, tag));
                                }
                            }
                        }
                    }
                }
                for c in &parent.children {
                    let Child::Elem(e) = *c else { continue };
                    if !tpl.superseded.contains(&e) {
                        continue;
                    }
                    let el = &tpl.elems[e.index()];
                    // Written in place as an element, not a reference.
                    if el.node == NodeId::NONE
                        || el.cloned
                        || d.kind(el.node) != crate::dast::NodeKind::Element
                    {
                        continue;
                    }
                    let tag = el.component_type.tag();
                    if text_beside && tag == "math" {
                        continue;
                    }
                    // A label for another, or placed at an anchor, is drawn
                    // where it is: none replaces it. Nor does one in what
                    // has no label, title or description of its own (a
                    // label in a graph, a short description in a
                    // paragraph): it is drawn there, or a stray.
                    if tag == "label"
                        && (d.attr_peek(el.node, "for").is_some()
                            || d.attr_peek(el.node, "anchor").is_some())
                    {
                        continue;
                    }
                    if matches!(tag, "label" | "title" | "caption")
                        && parent.component_type.resolve_prop(tag).is_none()
                    {
                        continue;
                    }
                    if tag == "shortDescription"
                        && crate::compile::stages::lint::holds_content(parent.component_type.tag())
                    {
                        continue;
                    }
                    if seen.insert(el.node) {
                        infos.push((el.node, tag));
                    }
                }
            }
        }
        for (node, tag) in infos {
            let mut d = crate::Diagnostic::info(
                "cells-replaced-by-a-later-one",
                Some(node),
                format!("This `<{tag}>` isn't used: a later one written beside it replaces it."),
            );
            d.args = crate::diagnostics::texts(vec![("componentType", tag.to_string())]);
            self.ar.report(d);
        }
    }

    /// The reference sites (a core API `showReference`, ADR 0120): each a
    /// `$ref` child of the template its path names, standing in the
    /// element it names (the document's for no path), as if written last
    /// there, and in no element's children. A site whose path names no one
    /// element, nor a repeat's iteration, stands nowhere.
    fn add_sites(&mut self) {
        let dast = self.dast;
        for (i, site) in dast.sites().iter().enumerate() {
            let place = match site.at {
                None => self
                    .outlined(TemplateId::new(0))
                    .children
                    .iter()
                    .find_map(|c| match c {
                        Child::Elem(e) => Some((TemplateId::new(0), Some(*e))),
                        _ => None,
                    }),
                Some(at) => self.site_place(at),
            };
            let Some((t, owner)) = place else {
                continue;
            };
            // A site that failed to build is boxed in place, as a `$ref`
            // written there would be.
            if self.boxes.prior.contains(&site.reference) {
                let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
                let e = self.push_error_elem(t, site.reference, scope);
                self.outlined_mut(t).sites.push(SiteEntry {
                    site: i as u32,
                    owner,
                    child: Child::Elem(e),
                });
                continue;
            }
            let tpl = self.outlined_mut(t);
            let id = RefChildId::from_index(tpl.ref_children.len());
            tpl.ref_children.push(RefChild {
                node: site.reference,
                owner,
                has_index: dast.macro_has_index(site.reference),
            });
            tpl.sites.push(SiteEntry {
                site: i as u32,
                owner,
                child: Child::Macro(id),
            });
            self.work.macros.push((t, id));
        }
    }

    /// The template and element a site's path `at` names from the root:
    /// an element, or a repeat's iteration (its template's own place).
    /// `None` when it names nothing, a property, or another place.
    fn site_place(&mut self, at: NodeId) -> Option<(TemplateId, Option<ElemId>)> {
        let p = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, TemplateId::new(0), ROOT_SCOPE, at)
            .ok()?;
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || plan.hops != 0 {
            return None;
        }
        let mut t = TemplateId::new(0);
        let mut owner: Option<ElemId> = None;
        for step in &plan.steps {
            match step {
                Step::Elem(e) => owner = Some(*e),
                Step::Iter(_) => match self.outlined(t).elems[owner?.index()].body {
                    Body::Repeat { template } => {
                        t = template;
                        owner = None;
                    }
                    _ => return None,
                },
                _ => return None,
            }
        }
        (t != TemplateId::new(0) || owner.is_some()).then_some((t, owner))
    }

    /// What outlining has settled so far, read-only: what the readers read.
    /// Whether repeat `el` writes the same name as its `valueName` and its
    /// `indexName`: the index is then not named (REPEATS-1.1).
    fn index_name_is_value_name(&self, el: NodeId) -> bool {
        let rd = self.rd();
        matches!(
            (rd.attr_name_str(el, "valueName"), rd.attr_name_str(el, "indexName")),
            (Some(v), Some(i)) if v == i
        )
    }

    fn rd(&self) -> Reader<'_> {
        Reader::new(self.dast, &self.settled)
    }

    /// Outlining's part of template `t`, as made so far.
    fn outlined(&self, t: TemplateId) -> &Outlined {
        &self.settled.templates[t.index()]
    }

    /// Outlining's part of template `t`, to make.
    fn outlined_mut(&mut self, t: TemplateId) -> &mut Outlined {
        &mut self.settled.templates[t.index()]
    }

    /// Adds a template to outlining's part and to the tables; only
    /// outlining makes one.
    fn push_template(&mut self, parent: Option<(TemplateId, ElemId)>) -> TemplateId {
        let t = TemplateId::from_index(self.tables.len());
        let doc = parent.map_or(0, |(pt, pe)| {
            crate::compile::ir::names::elem_doc(self.dast, self.outlined(pt), pe)
        });
        self.settled.templates.push(Outlined {
            parent,
            doc,
            ..Default::default()
        });
        self.tables.push(Tables::default());
        t
    }

    fn push_elem(
        &mut self,
        t: TemplateId,
        node: NodeId,
        component_type: ComponentType,
        name: StrId,
        name_scope: ElemId,
    ) -> Result<ElemId> {
        self.push_elem_visible_to(t, node, component_type, name, name_scope, ROOT_SCOPE)
    }

    /// `push_elem` whose name is registered only up to ancestor `stop`
    /// (inclusive): a container copy's children are reached through the
    /// copy's name, never bare, so they do not make the original ambiguous.
    fn push_elem_visible_to(
        &mut self,
        t: TemplateId,
        node: NodeId,
        component_type: ComponentType,
        name: StrId,
        name_scope: ElemId,
        stop: ElemId,
    ) -> Result<ElemId> {
        // Only outlining makes and names elements (ADR 0030).
        let dast = self.dast;
        self.tables[t.index()].boxes.push(BoxState::Live);
        let Settled {
            names,
            templates,
            elem_at,
            ..
        } = &mut self.settled;
        let tpl = &mut templates[t.index()];
        let name_id = (name != StrId::NONE).then(|| names.intern(dast, name));
        let e = tpl.elems.len();
        if node != NodeId::NONE {
            elem_at.entry((t, node)).or_insert(ElemId::from_index(e));
        }
        let copy = match node {
            NodeId::NONE => CopyKind::Extend,
            _ => dast.copy_kind(node).unwrap_or_default(),
        };
        (tpl.elems).push(Elem::new(node, component_type, name, name_scope, copy));
        if let Some(id) = name_id {
            // Two siblings with one name are allowed: the name is ambiguous
            // where both are visible, an error only at a reference that
            // names it there, and each is reached from inside itself
            // (NAMES-1.2).
            let doc = elem_doc(dast, tpl, ElemId::from_index(e));
            // Visible from every ancestor up to the template root (or `stop`),
            // and no further than the edge of the document that gave it
            // (NAMES-1.6): there it is sealed, reached only through the edge.
            // From outside an ancestor of the same name, the name is behind
            // it: the ancestor keeps it (NAMES-1.2).
            for (a, edge) in scopes_outward(dast, tpl, name_scope, doc) {
                names
                    .table(edge)
                    .entry((t, a, id))
                    .and_modify(|o| {
                        if edge || !is_ancestor(tpl, *o, name_scope) {
                            *o = AMBIGUOUS;
                        }
                    })
                    .or_insert(ElemId::from_index(e));
                if a == stop {
                    break;
                }
            }
        }
        Ok(ElemId::from_index(e))
    }

    /// The `_error` element standing for boxed node `node`: no children,
    /// no props, and the element's name, so a reference to it resolves and
    /// reads as undefined. A name a sibling already holds is left off.
    fn push_error_elem(&mut self, t: TemplateId, node: NodeId, name_scope: ElemId) -> ElemId {
        let name = match self.dast.kind(node) {
            NodeKind::Element => self.rd().attr_name_str(node, "name").unwrap_or(StrId::NONE),
            _ => StrId::NONE,
        };
        // A name a sibling holds fails to register, but the element is
        // pushed all the same.
        let e = ElemId::from_index(self.outlined(t).elems.len());
        let _ = self.push_elem(t, node, Role::Refused.ty(), name, name_scope);
        self.drop_unregistered_name(t, e);
        self.boxes
            .make_box(&self.settled.templates, &mut self.tables, t, e, false);
        e
    }

    /// Push element `el`, which holds one of the parser's error nodes and
    /// cannot show it, as a box that keeps its children (ADR 0096): an
    /// `_error` with the element's name, no props, and its children
    /// outlined as any element's, under its name, keeping the blank text
    /// the element's own type keeps. They are planned and built as usual,
    /// as the current core's `_error` keeps and renders the children of
    /// what it replaced.
    fn push_parse_box(&mut self, t: TemplateId, el: NodeId, name_scope: ElemId) -> ElemId {
        let name = self.rd().attr_name_str(el, "name").unwrap_or(StrId::NONE);
        let e = ElemId::from_index(self.outlined(t).elems.len());
        let _ = self.push_elem(t, el, Role::Refused.ty(), name, name_scope);
        self.drop_unregistered_name(t, e);
        let receiver = self.blank_receiver;
        self.blank_receiver = blank_text::keeps_blank_text(&self.author_tag(el));
        let keep = self.keeps_blank(el);
        let d = self.dast;
        let kids = self.add_children(t, Some(e), e, d.children(el), keep);
        self.blank_receiver = receiver;
        self.outlined_mut(t).elems[e.index()].children = kids;
        self.boxes
            .make_box_keeping_children(&self.settled.templates, &mut self.tables, t, e);
        e
    }

    /// Leaves `e` its name only when the name table holds the name for it:
    /// a box made for a duplicate name carries none.
    fn drop_unregistered_name(&mut self, t: TemplateId, e: ElemId) {
        let el = &self.outlined(t).elems[e.index()];
        if el.name == StrId::NONE {
            return;
        }
        let names = self.rd().names();
        let registered = names
            .id(self.dast.strings.get(el.name))
            .and_then(|id| names.entry(t, el.name_scope, id))
            .is_some_and(|x| x == e || x == AMBIGUOUS);
        if !registered {
            self.outlined_mut(t).elems[e.index()].name = StrId::NONE;
        }
    }

    fn add_synthetic(
        &mut self,
        t: TemplateId,
        component_type: ComponentType,
        name: StrId,
    ) -> ElemId {
        self.push_elem(t, NodeId::NONE, component_type, name, ROOT_SCOPE)
            .expect("synthetic names are unique")
    }

    /// The body of item `it` of template `t` when the item's type is a
    /// repeat-like type with an item of its own (a matrix input's row, a
    /// repeat over its columns; ADR 0045): a template whose one child is
    /// that item, made the same way in turn.
    pub(super) fn add_item_body(&mut self, t: TemplateId, it: ElemId) {
        let ty = self.outlined(t).elems[it.index()].component_type;
        let Some(item) = ty.def().item else { return };
        if !matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. })) {
            return;
        }
        let sub = self.push_template(Some((t, it)));
        let x = self.add_synthetic(sub, item.ty, StrId::NONE);
        self.outlined_mut(sub).children = vec![Child::Elem(x)];
        self.outlined_mut(t).elems[it.index()].body = Body::Repeat { template: sub };
        self.add_item_body(sub, x);
    }

    /// Create an element (and, for a repeat, its template) from a DAST
    /// element. A boxed node becomes an `_error` element, and so does one
    /// that fails: each element boxes its own failure, so a failure under
    /// `el` boxes the innermost failing element and leaves `el` be.
    fn add_elem(&mut self, t: TemplateId, el: NodeId, name_scope: ElemId) -> ElemId {
        if self.boxes.prior.contains(&el) {
            return self.push_error_elem(t, el, name_scope);
        }
        // An element holding one of the parser's error nodes that cannot
        // show it among its contents is an `_error` itself, as in the
        // current core, keeping its children; the error node's diagnostic
        // is the one reported (ADR 0096).
        if self.parse_holders.contains(&el)
            && !blank_text::shows_child_errors(&self.author_tag(el))
            && !blank_text::stands_as_children(self.dast.str(el))
        {
            // A tag no type has is reported all the same.
            let tag = self.dast.str(el);
            if ComponentType::from_tag(tag).is_none() {
                self.boxes
                    .record(el, &Error::UnsupportedTag(tag.to_string()));
            } else {
                self.boxes.record_quiet(el);
            }
            return self.push_parse_box(t, el, name_scope);
        }
        let n = self.outlined(t).elems.len();
        // The blank text its children keep reaches it, or, for one that
        // stands as its children, its parent (ADR 0096).
        let receiver = self.blank_receiver;
        let tag = self.author_tag(el);
        if !blank_text::stands_as_children(&tag) {
            self.blank_receiver = blank_text::keeps_blank_text(&tag);
        }
        // An answer's `parseScientificNotation` reads the maths in it
        // (#2986), as its literal flag says.
        let scientific = self.scientific_answer;
        if tag == "answer"
            && let Some(a) = self.dast.attr_peek(el, "parseScientificNotation")
        {
            self.scientific_answer = self
                .rd()
                .attr_text(a)
                .is_some_and(|s| !s.trim().eq_ignore_ascii_case("false"));
        }
        // A math operator's settings reach the `<math>`s written in it.
        let given = self.operator_read.take();
        if let Some(read) = &given {
            self.operand_reads.insert(el, read.clone());
        }
        let ty = ComponentType::from_tag(&tag);
        // A `<row>` or `<column>` in one that gives them is a matrix's, not
        // a table's (#5364).
        let matrix_line = given.is_some() && matches!(&*tag, "row" | "column");
        if matrix_line || ty.is_some_and(crate::components::operators::over_math::gives_math_read) {
            self.operator_read = Some(self.operator_read_of(el, given.clone()));
        } else if ty.is_some_and(|ty| ty.takes_submissions() || ty.plays(Role::Award)) {
            // So do an answer's and its award's, a `<when>`'s aside
            // (#3740, #3704).
            self.operator_read = Some(self.operator_read_of(el, given.clone()));
        } else if blank_text::stands_as_children(&tag) {
            // What holds it is its parent (INHERITANCE-1.8, PLACEMENT-1.1).
            self.operator_read = given.clone();
        } else if ty.is_some_and(crate::components::operators::over_math::gives_function_refs) {
            // Only its `referencesAreFunctionSymbols`, read here.
            let around = given.clone().unwrap_or_default();
            self.operator_read = Some(OperatorRead {
                function_refs: self
                    .dast
                    .attr(el, "referencesAreFunctionSymbols")
                    .or(around.function_refs),
                ..around
            });
        }
        let made = self.add_elem_inner(t, el, name_scope);
        self.operator_read = given;
        self.blank_receiver = receiver;
        self.scientific_answer = scientific;
        match made {
            Ok(e) => {
                // The elements written in a function reference's arguments
                // (`$$f(<math name="m">x</math>)`, its `<evaluate>`'s
                // `input`) are made, never drawn: values its input reads,
                // and names a reference reaches (NAMES-1.2).
                if tag == "evaluate"
                    && let Some(a) = self.dast.attr_peek(el, "input")
                {
                    let d = self.dast;
                    for &c in d.attr_children(a) {
                        if d.kind(c) == NodeKind::Element && !self.rd().is_not_content(c) {
                            let x = self.add_elem(t, c, e);
                            self.outlined_mut(t).elems[x.index()].mark_value();
                        }
                    }
                }
                self.add_attribute_evaluations(t, el, e);
                e
            }
            // The element is boxed where it fails (ADR 0027): the one
            // made for it, when it got that far, else a new one.
            Err(error) if self.outlined(t).elems.len() > n => {
                let e = ElemId::from_index(n);
                // A duplicate name was never registered; the box carries
                // none. Outlining's own row, before it is boxed.
                self.drop_unregistered_name(t, e);
                self.boxes
                    .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                e
            }
            Err(error) => {
                self.boxes.record(el, &error);
                self.push_error_elem(t, el, name_scope)
            }
        }
    }

    /// Builds the evaluations written in the attributes of element `e`,
    /// made for `el` (`radius="$$f(1)"`), never drawn: each is a value the
    /// attribute reads, as one in the element's content is (ADR 0113). One
    /// of a plain function too, which content would inline (ADR 0088): an
    /// attribute shows it computed, `y = 2 x`, not `y = (1 + 1) x`.
    fn add_attribute_evaluations(&mut self, t: TemplateId, el: NodeId, e: ElemId) {
        let d = self.dast;
        if d.str(el) == "evaluate" {
            return;
        }
        // Only elements are gathered, so an element with none allocates nothing.
        let within = d
            .attrs(el)
            .flat_map(|a| d.attr_children(a))
            .copied()
            .filter(|&c| d.kind(c) == NodeKind::Element)
            .collect();
        // A module's, and a copy's, are read from the parent, where they
        // are written, not among the names it holds (NAMES-1.5, ADR 0117,
        // #5761); what is written inside it is found first there too
        // ([`Reader::owners_child`]).
        let row = &self.outlined(t).elems[e.index()];
        let scope = match row.component_type.plays(Role::Module) || d.extend_attr_count(el) > 0 {
            true => row.name_scope,
            false => e,
        };
        self.add_evaluations_in(t, within, scope);
    }

    /// Builds the evaluations among nodes `within`, an attribute's, and the
    /// condition a boolean one is (`Dast::write_conditions`), as
    /// values element `e` reads; one built there already is that one.
    fn add_evaluations_in(&mut self, t: TemplateId, mut within: Vec<NodeId>, e: ElemId) {
        let d = self.dast;
        // In an element a piece of a list was made (`for="2$$f(1) 3"`) too.
        while let Some(c) = within.pop() {
            if d.kind(c) != NodeKind::Element {
                continue;
            }
            if d.str(c) != "evaluate" && !d.is_condition(c) {
                within.extend(d.children(c));
            } else if self.rd().value_elem(t, c).is_none() {
                let x = self.add_elem(t, c, e);
                self.outlined_mut(t).elems[x.index()].mark_value();
            }
        }
    }

    fn add_elem_inner(&mut self, t: TemplateId, el: NodeId, name_scope: ElemId) -> Result<ElemId> {
        let d = self.dast;
        let tag = d.str(el);
        // A case, an else or an option extended outside its choice, which
        // reads its own (REFERENCES-1.9, #4990).
        if d.attr_peek(el, "extend").is_some()
            && d.copy_kind(el) == Some(CopyKind::Extend)
            && let Some(error) = part_of_a_choice(tag)
        {
            return Err(error);
        }
        // What the parent declares a child of the tag is, else the tag's
        // own type (ADR 0055).
        let parent = (name_scope != ROOT_SCOPE)
            .then(|| self.outlined(t).elems.get(name_scope.index()))
            .flatten()
            .map(|p| p.component_type);
        // At an iteration's top, what the repeat's parent declares it (a
        // `<row>` a matrix's repeat makes is the matrix's row, #5093).
        let declared = match parent {
            // A matrix's row or column, as if written in it (#5381).
            _ if matches!(tag, "row" | "column" | "cell")
                && let Some(matrix) = self.matrix_placing(t, name_scope) =>
            {
                matrix.child_type(tag)
            }
            Some(p) => p.child_type(tag),
            None => self
                .repeat_parent(t)
                .and_then(|p| p.child_type(tag))
                .or_else(|| ComponentType::from_tag(tag)),
        };
        let component_type =
            declared.ok_or_else(|| match crate::components::values::list::retired(tag) {
                Some(written) => Error::RetiredTag {
                    tag: tag.to_string(),
                    written: written.to_string(),
                },
                None => Error::UnsupportedTag(tag.to_string()),
            })?;
        // A `<document>` inside another is a transparent container, the
        // outer one the root (CORE-REQUESTS 54); refused when it writes a
        // language other than the one around it.
        let component_type = if component_type.plays(Role::Root) && parent.is_some() {
            nested_document_lang(d, el)?;
            Role::Group.ty()
        } else {
            component_type
        };
        // `<matrixInput bindValueTo>` is a bound one, and so is one made of
        // it (`extend`, REFERENCES-1.3; `copy`, COPIES-1.1).
        let component_type = component_type
            .rewritten(|attr| d.attr(el, attr).is_some() || d.made_of_one_writing(el, attr));
        // A sequence whose count follows a value is a structural one (ADR
        // 0041, decision 2), told from what its attributes hold: literal
        // numbers or constant math, or, for a sequence of letters or math,
        // any text with no reference, whose count the compile counts (ADR
        // 0074). Its
        // `length` is a number whatever its type.
        let typed = match d.attr_peek(el, "type").and_then(|a| self.rd().attr_text(a)) {
            Some(t) => crate::components::values::typed_sequence::SeqKind::of(Some(&t)),
            None => crate::components::values::typed_sequence::SeqKind::Number,
        };
        // One written with more values than a static sequence holds has them
        // as one whose count follows a value does (#4348), as has one an
        // earlier compile found needs a live length (ADR 0143).
        let live = self.boxes.live_lists.is_some_and(|l| l.contains(&el));
        let long = live
            || crate::components::values::sequence::is_static_sequence(component_type) && {
                let number = |attr| {
                    let text = d.attr_peek(el, attr).and_then(|a| self.rd().attr_text(a))?;
                    let text = text.trim();
                    text.parse::<f64>()
                        .ok()
                        .or_else(|| crate::compile::constant_math(text))
                };
                crate::components::values::sequence::is_long(
                    typed,
                    ["from", "to", "step", "length"].map(number),
                )
            };
        let component_type = component_type
            .laid_out(|attr| {
                !long
                    && d.attr(el, attr).is_none_or(|a| {
                        self.rd().attr_text(a).is_some_and(|text| {
                            (typed != crate::components::values::typed_sequence::SeqKind::Number
                            && attr != "length")
                            || text
                                .split_whitespace()
                                .all(|x| x.parse::<f64>().is_ok_and(f64::is_finite))
                            // Constant math (`1000+0.3`, `2pi`), its value.
                            || (attr != "exclude"
                                && crate::compile::constant_math(text.trim())
                                    .is_some_and(f64::is_finite))
                        })
                    })
            })
            .typed(typed);
        let component_type = if component_type.repeats_sequence() {
            self.rd()
                .repeat_for_sequence_type(&|attr| d.attr_peek(el, attr))
        } else {
            component_type
        };
        // math-operators group: a `<substitute type="text">` is its text
        // type, told from its literal `type` (ADR 0032).
        let component_type = if d.copy_kind(el) == Some(crate::dast::CopyKind::Extend) {
            // An extend is of its referent's type, whatever it writes
            // (`type_copies_of_substitutes`).
            component_type
        } else {
            component_type.substituted(d.attr_peek(el, "type").map(|a| self.rd().attr_text(a)))?
        };
        // A `<slider type="text">` takes the texts in it as its values, and
        // one holding values, as `<number>`s, them (slider.items).
        let written_type = d.attr_peek(el, "type").and_then(|a| self.rd().attr_text(a));
        let component_type = component_type.with_items(
            written_type.as_deref(),
            d.children(el).iter().any(|&k| match d.kind(k) {
                crate::dast::NodeKind::Text | crate::dast::NodeKind::Other => false,
                crate::dast::NodeKind::Element => {
                    !matches!(d.str(k), "label" | "shortDescription" | "markers")
                }
                crate::dast::NodeKind::Macro => true,
            }),
        );
        // A case is a branch its choice makes, never an element of its own.
        if component_type.plays(Role::Case) {
            return Err(Error::UnsupportedFor {
                reason: "misplaced",
                message: component_type.free_owned_refusal(),
            });
        }
        let machinery = component_type.def().machinery;
        let repeats = machinery == Some(Machinery::FunctionIterates)
            || matches!(
                component_type.structure_kind(),
                Some(StructureKind::Repeat { .. })
            );
        // A `copy` of a repeat is rebuilt from the referent's DoenetML
        // (COPIES-1.10), once every name is in the table
        // (`rebuild_repeat_copies`). An extend of one would share its
        // iterations, which no repeat does: refused rather than built empty
        // (REFERENCES-1.9). A `copyWithState` is rebuilt too, each
        // iteration starting from its counterpart's state (COPIES-1.3,
        // #4433). A type whose items follow its table alone (ADR 0091) has
        // nothing in its body to rebuild: its copy aliases the table.
        let rebuilt = repeat_copies::rebuilt_on_copy(component_type)
            && d.attr_peek(el, "extend").is_some()
            && matches!(
                d.copy_kind(el),
                Some(CopyKind::Copy | CopyKind::Extend | CopyKind::CopyWithState)
            );
        if repeats
            && !rebuilt
            && !component_type.def().flags.derived_items
            && d.attr(el, "extend").is_some()
        {
            return Err(Error::BannedFor {
                reason: "iterations",
                message: format!("extend on a <{tag}>: reference its iterations instead, as $r[2]"),
            });
        }
        // An input made of boxes (a `<matrixInput>`): an extend's boxes are
        // its source's, so it has no size or start of its own. A
        // `copyWithState`'s start as its source's are (`seed_matrix`,
        // #5826), so it has no prefill of its own, and its source none that
        // is followed: which of its boxes still follow it isn't copied.
        if repeats && component_type.is_input() {
            let own = ["numRows", "numColumns", "prefill", "defaultEntry"]
                .into_iter()
                .find(|n| d.attr_peek(el, n).is_some());
            match (d.copy_kind(el), own) {
                (Some(CopyKind::CopyWithState), _) if d.attr_peek(el, "prefill").is_some() => {
                    return Err(Error::Unsupported(format!(
                        "`prefill` on a copyWithState of a <{tag}>, whose boxes start as its source's"
                    )));
                }
                (Some(CopyKind::Extend), Some(name)) => {
                    return Err(Error::Unsupported(format!(
                        "`{name}` on an extend of a <{tag}>, whose boxes are its source's"
                    )));
                }
                _ => {}
            }
        }
        // The same name for an iteration's value and its index would make
        // one of them unreachable (REPEATS-1.1): an error at `indexName`,
        // and the repeat is made as if it were not written (DIAGNOSTICS-2.8,
        // #3163).
        if repeats && self.index_name_is_value_name(el) {
            let name = d
                .strings
                .get(
                    self.rd()
                        .attr_name_str(el, "valueName")
                        .unwrap_or(StrId::NONE),
                )
                .to_string();
            let mut diagnostic = crate::Diagnostic {
                kind: crate::DiagnosticKind::Error,
                ..crate::Diagnostic::warning(
                    "doenet-w0189",
                    Some(el),
                    format!(
                        "`valueName` and `indexName` of `<{tag}>` are both `{name}`. Give them different names."
                    ),
                )
            };
            diagnostic.attribute = Some("indexName".into());
            diagnostic.args =
                crate::diagnostics::texts(vec![("componentType", tag.to_string()), ("name", name)]);
            self.ar.report(diagnostic);
        }
        let name = self.rd().attr_name_str(el, "name").unwrap_or(StrId::NONE);
        let e = self.push_elem(t, el, component_type, name, name_scope)?;
        self.work.to_plan.push((t, e));
        // A list that reads as one reference is a list over a math value
        // or not by what it names, once names resolve (ADR 0063).
        if self.may_be_over_value(el, component_type) {
            self.over_values.push((t, e));
        }
        // A shape whose vertices are one reference is over a repeat's
        // points or not by what it names, once names resolve (ADR 0075).
        if component_type.over_iterations().is_some() {
            self.over_iterations.push((t, e));
        }
        if self.is_container_copy(t, e) {
            self.container_copies.push((t, e));
            self.outlined_mut(t).elems[e.index()].clones_pending = true;
        }
        // An extend of an answer that writes no children of its own is the
        // same answer again (REFERENCES-1.9): a clone of its referent, its
        // children clones of the referent's, as an answer inside a copied
        // container is.
        // What it writes besides is an appearance setting; an attribute
        // that decides how it grades, or a child, is an error.
        let answer_copy = self.dast.copy_kind(el);
        if component_type.def().machinery == Some(Machinery::Answer) && answer_copy.is_some() {
            let linked = answer_copy == Some(CopyKind::Extend);
            let d = self.dast;
            let grading = d.attrs(el).map(|a| d.attr_name(a)).find(|&n| {
                !(n == "name"
                    || crate::dast::is_extend_attr(n)
                    || component_type.def().presentation.contains(&n)
                    // Appearance settings planned as props
                    // (answer.show-correctness, answer.submit-label).
                    || matches!(n, "showCorrectness" | "colorCorrectness" | "submitLabel")
                    // Whether it is shown, which grades nothing
                    // (REFERENCES-1.9, #4590).
                    || n.eq_ignore_ascii_case("hide"))
            });
            // Those it reads as the source's: the clone's are the
            // source's settings (marked read, so not refused as unread).
            for name in ["showCorrectness", "colorCorrectness", "submitLabel", "hide"] {
                let _ = d.attr(el, name);
            }
            let child = d.children(el).iter().any(|&n| match d.kind(n) {
                NodeKind::Element => !self.rd().is_presentation_child(n),
                NodeKind::Macro => true,
                NodeKind::Text => !d.str(n).trim().is_empty(),
                NodeKind::Other => false,
            });
            let error = match grading {
                Some(attr) => Some(Error::ExtendAnswerGrading { attr: attr.into() }),
                None if child => Some(Error::ExtendAnswerChildren),
                None => None,
            };
            match error {
                // A copy that writes what grades or more content is refused
                // for now, as before (the planner's ban).
                Some(_) if !linked => {}
                // Boxed once its children are made.
                Some(error) => self.answer_errors.push((t, e, error)),
                // Its clones are made once its referent's own children are
                // (`add_answer_children`): the responses it records.
                None => {
                    self.answer_extends.push((t, e));
                    self.outlined_mut(t).elems[e.index()].clones_pending = true;
                }
            }
        }
        // Its body is the referent's, rebuilt once names resolve.
        if rebuilt {
            self.repeat_copies.push((t, e));
            return Ok(e);
        }
        let child_scope = e;
        match component_type.structure_kind() {
            _ if machinery == Some(Machinery::FunctionIterates) => {
                // One hidden tuple per iteration, planned with the element
                // (`plan_function_iterates`); it is element 0 of the body.
                let sub = self.push_template(Some((t, e)));
                let it = self.add_synthetic(sub, Role::Item.ty(), StrId::NONE);
                self.outlined_mut(sub).children = vec![Child::Elem(it)];
                self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
            }
            Some(StructureKind::Repeat { .. }) => {
                let sub = self.push_template(Some((t, e)));
                // Hidden iteration components first, so `$v` and `$i` resolve
                // anywhere inside the template; the repeat plans them
                // (`plan_iteration_names`). The item is element 0 of the
                // body: the one its type declares (ADR 0040), or a
                // `<repeat>`'s tuple (`plan_repeat_for`). A type that reads
                // no children has its item as its one child.
                let declared = component_type.def().item.map(|item| item.ty);
                let value_type = declared.unwrap_or_else(|| Role::Item.ty());
                if declared.is_some() && !component_type.def().children.built() {
                    let it = self.add_synthetic(sub, value_type, StrId::NONE);
                    self.outlined_mut(sub).children = vec![Child::Elem(it)];
                    self.add_item_body(sub, it);
                    // Its presentational children (a matrix input's
                    // `<label>`, CORE-REQUESTS row 20) are components of
                    // its own, for the renderer to read (ADR 0024), and so
                    // is each element one that joins them reads as it
                    // shows in text (a `<split>`'s, #4931).
                    let joins = component_type.def().flags.joins_elements;
                    let presentational: Vec<NodeId> = d
                        .children(el)
                        .iter()
                        .copied()
                        .filter(|&n| {
                            self.rd().is_presentation_child(n)
                                || (joins && d.kind(n) == NodeKind::Element)
                        })
                        .collect();
                    if !presentational.is_empty() {
                        let kids =
                            self.add_children(t, Some(e), child_scope, &presentational, false);
                        self.outlined_mut(t).elems[e.index()].children = kids;
                    }
                } else {
                    if let Some(vn) = self.rd().attr_name_str(el, "valueName") {
                        let v = self.add_synthetic(sub, value_type, vn);
                        self.outlined_mut(sub).elems[v.index()].mark_iteration_value();
                        if machinery == Some(Machinery::RepeatFor) {
                            self.repeat_items.push((t, e));
                        }
                    }
                    if let Some(iname) = self.rd().attr_name_str(el, "indexName")
                        && !self.index_name_is_value_name(el)
                    {
                        self.add_synthetic(sub, Role::Index.ty(), iname);
                    }
                    let keep = self.keeps_blank(el);
                    let mut kids = self.add_children(sub, None, ROOT_SCOPE, d.children(el), keep);
                    // A repeat's template drops the blank text it starts
                    // and ends with, as the current core's trims it.
                    let blank = |k: &Child| matches!(k, Child::Text(s) if d.strings.get(*s).trim().is_empty());
                    while kids.last().is_some_and(blank) {
                        kids.pop();
                    }
                    let lead = kids.iter().take_while(|k| blank(k)).count();
                    kids.drain(..lead);
                    self.outlined_mut(sub).children = kids;
                }
                self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
            }
            // A collect's children are what it gathers: none are written.
            Some(StructureKind::Transparent { .. }) if machinery == Some(Machinery::Collect) => {}
            _ if machinery == Some(Machinery::Choice) => self.add_choice(t, e, el)?,
            // An answer's and an award's element children are components
            // (inputs, awards, whens); their text and `$ref`s are math the
            // answer's planner reads. A when's content is a condition.
            // An answer whose content is `<choice>`s alone holds the
            // `<choiceInput>` they are sugar for (ADR 0088).
            _ if machinery == Some(Machinery::Answer)
                && let Some(choices) = self.rd().answer_choices(el) =>
            {
                let kids = self.add_answer_choice_input(t, e, el, &choices);
                self.outlined_mut(t).elems[e.index()].children = kids;
            }
            _ if machinery == Some(Machinery::Answer) || component_type.plays(Role::Award) => {
                let mut kids = Vec::new();
                for &n in d.children(el) {
                    if d.kind(n) != NodeKind::Element {
                        continue;
                    }
                    // A conditional it compares, each case a math (#5626).
                    if d.str(n) == "conditionalContent" && self.reads_choice_as_math(el, n) {
                        self.math_choices.insert(n, el);
                    }
                    // An input in an award, which reads a value, is never
                    // shown: an error at it (REFERENCES-1.11, #5340).
                    if component_type.plays(Role::Award)
                        && ComponentType::from_tag(d.str(n)).is_some_and(ComponentType::is_input)
                    {
                        let error = Error::InputNotShown {
                            input: d.str(n).into(),
                            tag: "award".into(),
                        };
                        self.ar.error_at(n, &error);
                        mark_read(d, n);
                        continue;
                    }
                    // A `<group>` in an answer, of nothing but awards
                    // (and blank text), with no attribute: its awards are
                    // the answer's (PLACEMENT, #3709, #3668).
                    if machinery == Some(Machinery::Answer) && self.rd().is_group_of_awards(n) {
                        for &c in d.children(n) {
                            if d.kind(c) == NodeKind::Element {
                                kids.push(Child::Elem(self.add_elem(t, c, child_scope)));
                            }
                        }
                        continue;
                    }
                    // A composite showing nothing but a `<when>` (a
                    // group, a conditional that is true): the when is
                    // written there, the condition (#3667).
                    if let Some(w) = self.rd().shown_when(n) {
                        // The conditions on the way to it are read: a
                        // literal true.
                        let mut at = n;
                        while at != w {
                            let _ = d.attr(at, "condition");
                            match d
                                .children(at)
                                .iter()
                                .copied()
                                .find(|&c| d.kind(c) == NodeKind::Element)
                            {
                                Some(c) => at = c,
                                None => break,
                            }
                        }
                        kids.push(Child::Elem(self.add_elem(t, w, child_scope)));
                        continue;
                    }
                    kids.push(Child::Elem(self.add_elem(t, n, child_scope)));
                }
                self.outlined_mut(t).elems[e.index()].children = kids;
            }
            // A when's content is a condition; an element in it is read
            // as a value, a component of the when (ADR 0113).
            _ if component_type.plays(Role::When) => {
                let values: Vec<NodeId> = d
                    .children(el)
                    .iter()
                    .copied()
                    .filter(|&n| self.rd().is_when_value_element(n))
                    .collect();
                if !values.is_empty() {
                    let kids = self.add_children(t, Some(e), child_scope, &values, false);
                    self.mark_values(t, &kids);
                    self.outlined_mut(t).elems[e.index()].children = kids;
                }
            }
            // What a `<considerAsResponses>` names its answer reads (ADR
            // 0098); a component written in it is one, a response of its
            // value (#3680), shown nowhere.
            _ if component_type.plays(Role::ConsiderAsResponses) => {
                let elements: Vec<NodeId> = d
                    .children(el)
                    .iter()
                    .copied()
                    .filter(|&n| d.kind(n) == NodeKind::Element)
                    .collect();
                if !elements.is_empty() {
                    let kids = self.add_children(t, Some(e), child_scope, &elements, false);
                    self.outlined_mut(t).elems[e.index()].children = kids;
                }
            }
            // A list's element children are components of it, each read
            // as a reference to it is (ADR 0041), beside its presentational
            // ones; its text and `$ref`s are pieces its record holds.
            _ if component_type.def().children.kind == crate::components::ChildrenKind::List => {
                let elements: Vec<NodeId> = d
                    .children(el)
                    .iter()
                    .copied()
                    .filter(|&n| d.kind(n) == NodeKind::Element)
                    .filter(|&n| {
                        // An `<li>` written directly in a `<list>` is left
                        // out, with a warning (LISTS-1.8).
                        let out = crate::components::values::list::is_list(component_type)
                            && crate::components::values::list::leaves_out(d.str(n));
                        if out {
                            self.ar.warn(
                                n,
                                "doenet-w0212",
                                &format!(
                                    "an <{}> in a <list> is left out: it belongs in a <ul> or an <ol>",
                                    d.str(n)
                                ),
                            );
                        }
                        !out
                    })
                    .collect();
                // What a constraint of a list of points reads
                // (`<attractTo><point>(5,5)</point></attractTo>`), built as
                // the list's own, never drawn and no entry (#5314). A
                // `<list>` is one of points only once its items are known.
                let owner = match crate::components::values::list::is_list(component_type) {
                    true => Role::PointValues.ty(),
                    false => component_type,
                };
                let mut member_values = Vec::new();
                self.member_value_elements(owner, el, &mut member_values);
                if !elements.is_empty() {
                    let mut kids = self.add_children(t, Some(e), child_scope, &elements, false);
                    let members = self.add_children(t, Some(e), child_scope, &member_values, false);
                    self.mark_values(t, &members);
                    kids.extend(members);
                    self.outlined_mut(t).elems[e.index()].children = kids;
                }
            }
            // Children the type reads (`children:`, ADR 0034) are parsed
            // into its record, not built: a number's value, a point's
            // constraints. Its presentational children (`<label>`) are
            // components all the same, for the renderer to read (ADR 0024),
            // and so are the inputs it owns (ADR 0045), which it plans. A
            // type that joins its elements (a `<text>`'s, ADR 0053) builds
            // every element child, which it reads as it shows in text; an
            // element where a value is read is built, and read as a
            // reference to it (ADR 0113).
            // One only its owner reads, built where it is named in its
            // owner (`named_in_owner`): its children are its owner's.
            _ if component_type.named_in_owner() && self.in_its_owner(t, e) => {}
            _ if !component_type.def().children.built() => {
                let joins = component_type.def().flags.joins_elements;
                let presentational: Vec<NodeId> = d
                    .children(el)
                    .iter()
                    .copied()
                    .filter(|&n| {
                        self.rd().is_presentation_child(n)
                            || self.rd().is_owned_input(n)
                            || (joins && d.kind(n) == NodeKind::Element)
                            || self.rd().is_value_element(component_type, n)
                            || self.rd().is_value_choice(component_type, el, n)
                            || self.rd().is_spliced_element(component_type, n)
                            || self
                                .rd()
                                .case_member_nodes(&component_type.def().children, n)
                                .is_some()
                            || self.named_owned(component_type, n)
                            // A tag no type has, or a reference, written in
                            // one that takes no content (`<hr><foo/></hr>`,
                            // `<hr>$nope</hr>`): checked all the same, an
                            // error with its box where it is one
                            // (DIAGNOSTICS-2.1, #5758). Neither is drawn.
                            || (component_type.def().children.kind
                                == crate::components::ChildrenKind::None
                                && !component_type.def().flags.shows_source
                                && !component_type.def().flags.source_content
                                && (d.kind(n) == NodeKind::Element
                                    && ComponentType::from_tag(d.str(n)).is_none()
                                    || d.kind(n) == NodeKind::Macro))
                    })
                    .chain(self.named_in_members(component_type, el))
                    .collect();
                // The elements a member of one of its groups reads as a
                // value (a `<line>` in a point's `<constrainTo>`), built
                // as the element's own, never drawn.
                let mut member_values = Vec::new();
                self.member_value_elements(component_type, el, &mut member_values);
                if !presentational.is_empty() || !member_values.is_empty() {
                    let mut kids =
                        self.add_children(t, Some(e), child_scope, &presentational, false);
                    let mut values = self.value_kids(t, component_type, el, &kids);
                    // A reference written in one that takes no content
                    // (`<hr>$n</hr>`): checked, never drawn (#5758).
                    if component_type.def().children.kind == crate::components::ChildrenKind::None {
                        kids.retain(|k| !matches!(k, Child::Macro(_)));
                    }
                    // A named member it reads (`named_in_owner`): never
                    // drawn.
                    values.extend(
                        kids.iter()
                            .filter(|k| match **k {
                                Child::Elem(x) => {
                                    let ty = self.outlined(t).elems[x.index()].component_type;
                                    ty.named_in_owner()
                                        && ty.only_in_owner()
                                        && ty.owned_within(component_type)
                                }
                                _ => false,
                            })
                            .cloned(),
                    );
                    // A choice of members (ADR 0135): never drawn.
                    values.extend(
                        kids.iter()
                            .filter(|k| match **k {
                                Child::Elem(x) => self
                                    .rd()
                                    .case_member_nodes(
                                        &component_type.def().children,
                                        self.outlined(t).elems[x.index()].node,
                                    )
                                    .is_some(),
                                _ => false,
                            })
                            .cloned(),
                    );
                    let members = self.add_children(t, Some(e), child_scope, &member_values, false);
                    values.extend(members.iter().cloned());
                    kids.extend(members);
                    self.mark_values(t, &values);
                    self.outlined_mut(t).elems[e.index()].children = kids;
                }
            }
            _ => {
                if self.add_given_children(t, e) {
                    d.children(el).iter().for_each(|&n| mark_read(d, n));
                } else {
                    let keep = self.keeps_blank(el);
                    let kids = self.add_children(t, Some(e), child_scope, d.children(el), keep);
                    self.outlined_mut(t).elems[e.index()].children = kids;
                }
            }
        }
        self.settle_outline(t, e, el)?;
        Ok(e)
    }

    /// The element children of the members of `owner`'s groups under
    /// `node` (and through a member's own groups, as a
    /// `<constraintUnion>`'s) that the member reads as its content, its
    /// value or the entries of its list, in document order.
    fn member_value_elements(&self, owner: ComponentType, node: NodeId, out: &mut Vec<NodeId>) {
        let d = self.dast;
        for &c in d.children(node) {
            if d.kind(c) != NodeKind::Element {
                continue;
            }
            // A choice of members (ADR 0135): its cases' members read
            // theirs too, built as the owner's own, since a case's
            // template builds no member (`<attractTo><point>(3,3)</point>`
            // in a case).
            if let Some((_, cases)) = self.rd().case_member_nodes(&owner.def().children, c) {
                for m in cases.into_iter().flatten() {
                    self.member_values_of(owner, m, out);
                }
                continue;
            }
            self.member_values_of(owner, c, out);
        }
    }

    /// The element children member `c` of one of `owner`'s groups reads
    /// as its content, and those of its own members, as
    /// [`Self::member_value_elements`] gathers them; nothing when `c` is
    /// no member.
    fn member_values_of(&self, owner: ComponentType, c: NodeId, out: &mut Vec<NodeId>) {
        let d = self.dast;
        let groups = owner.def().children.groups;
        let tag = d.str(c);
        let Some(member) = groups
            .iter()
            .flat_map(|g| g.types.iter())
            .find(|k| k.def().tags.contains(&tag))
            .copied()
        else {
            return;
        };
        let reads_content = matches!(
            member.def().children.kind,
            crate::components::ChildrenKind::List | crate::components::ChildrenKind::Value
        );
        let member_groups = member.def().children.groups;
        for &g in d.children(c) {
            let in_group = d.kind(g) == NodeKind::Element
                && member_groups.iter().any(|mg| {
                    mg.name == d.str(g) || mg.types.iter().any(|k| k.def().tags.contains(&d.str(g)))
                });
            if in_group {
                continue;
            }
            // What it is constrained to, or an angle: any element of
            // its content.
            if reads_content && d.kind(g) == NodeKind::Element && !self.rd().is_not_content(g) {
                out.push(g);
            }
        }
        if !member_groups.is_empty() {
            self.member_value_elements(member, c, out);
        }
    }

    /// The elements among `kids`, children of an element of type `owner`,
    /// written where it reads a value (ADR 0113), and those a `<group>`
    /// among them holds, which is its content there (PLACEMENT-1.1).
    pub(super) fn value_kids(
        &self,
        t: TemplateId,
        owner: ComponentType,
        owner_node: NodeId,
        kids: &[Child],
    ) -> Vec<Child> {
        let mut out = Vec::new();
        for k in kids {
            let Child::Elem(x) = *k else { continue };
            let el = &self.outlined(t).elems[x.index()];
            if self.rd().is_value_element(owner, el.node)
                || self.rd().is_value_choice(owner, owner_node, el.node)
            {
                out.push(Child::Elem(x));
            } else if el.component_type.plays(Role::Group) {
                let children = el.children.clone();
                out.extend(self.value_kids(t, owner, NodeId::NONE, &children));
            }
        }
        out
    }

    /// Mark each element among `kids` as written where its parent reads a
    /// value (ADR 0113): never drawn among its parent's children.
    pub(super) fn mark_values(&mut self, t: TemplateId, kids: &[Child]) {
        for k in kids {
            if let Child::Elem(x) = *k {
                self.outlined_mut(t).elems[x.index()].mark_value();
                // A group of one stands for it (LISTS-2.4): that one is
                // read as a value too (#3668).
                let el = &self.outlined(t).elems[x.index()];
                if el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain) {
                    let elems: Vec<Child> = el
                        .children
                        .iter()
                        .filter(|c| !matches!(c, Child::Text(_)))
                        .cloned()
                        .collect();
                    if let [Child::Elem(_)] = elems[..] {
                        self.mark_values(t, &elems);
                    }
                }
            }
        }
    }

    /// Element `e`'s children, when a module's attribute writes them
    /// ([`Reader::module_children`]); whether one does.
    pub(super) fn add_given_children(&mut self, t: TemplateId, e: ElemId) -> bool {
        let Some((module, a)) = self.rd().module_children(&self.ar, t, e) else {
            return false;
        };
        Reader::new(self.dast, &self.settled).warn_module_case(&mut self.ar, t, e, module, a);
        let scope = self.outlined(t).elems[module.index()].name_scope;
        let nodes = self.dast.attr_children(a);
        self.settled.given_children.insert((t, e), scope);
        let kids = self.add_children(t, Some(e), e, nodes, true);
        self.outlined_mut(t).elems[e.index()].children = kids;
        true
    }

    /// Settle what a reference to `e` reads that its own source settles,
    /// as its type declares ([`Settle`]): a `<math>`'s type, from its
    /// tokenized text; what a `<collect>` (its `componentType`) collects.
    fn settle_outline(&mut self, t: TemplateId, e: ElemId, el: NodeId) -> Result<()> {
        let d = self.dast;
        let component_type = match self.outlined(t).elems[e.index()]
            .component_type
            .def()
            .settle
        {
            Some(Settle::FromMathText(settled)) => {
                let read = self.math_read(el);
                // A module's attribute naming it is its text (ADR 0117).
                // So is its `initialValue`, where it writes no content and
                // is made from nothing (COPIES-1.7, #3244); with either,
                // the record's error.
                let text = match self.rd().module_attr(&self.ar, t, e) {
                    Some((_, a)) => d.attr_children(a),
                    None => match d.attr(el, "initialValue") {
                        Some(a)
                            if d.extend_attr_count(el) == 0
                                && d.children(el).iter().all(|&n| self.rd().is_blank(n)) =>
                        {
                            d.attr_children(a)
                        }
                        _ => d.children(el),
                    },
                };
                let mt = self.rd().own_math_text(text, read);
                if let Ok(mt) = &mt {
                    self.outlined_mut(t).elems[e.index()].component_type = settled(mt.tokens());
                }
                self.work.math_texts.push(((t, e), mt));
                return Ok(());
            }
            Some(Settle::CollectsByAttr(attr, _)) => {
                // Written with a reference, it is the attribute's error.
                let (text, written) = match d.attr(el, attr) {
                    Some(a) => (
                        self.rd()
                            .attr_text(a)
                            .ok_or_else(|| Error::BadCollect.at_attr(d.attr_name(a)))?,
                        d.attr_name(a).to_string(),
                    ),
                    // A copy or an extend of another collects as that does,
                    // made a collect again once names resolve.
                    None if d.extend_attr_count(el) > 0 => return Ok(()),
                    None => return Err(Error::BadCollect),
                };
                // A tag in another case is a name, applied with a warning for
                // one release (NAMES-1.1, #3163).
                let tag = text.trim();
                let (found, other_case) = match ComponentType::from_tag(tag)
                    .or_else(|| crate::components::values::list::gathered_by_tag(tag))
                {
                    Some(k) => (Some(k), None),
                    None => match ComponentType::ALL
                        .iter()
                        .filter(|k| !k.def().flags.internal)
                        .flat_map(|&k| k.def().tags.iter().map(move |&t| (t, k)))
                        .chain(crate::components::values::list::gathered_tags())
                        .find(|(t, _)| t.eq_ignore_ascii_case(tag))
                    {
                        Some((t, k)) => (Some(k), Some(t)),
                        None => (None, None),
                    },
                };
                // At the attribute (DIAGNOSTICS-2.4).
                let component_type = found
                    .filter(|k| k.copyable() || k.def().flags.gathered_whole)
                    .ok_or_else(|| Error::BadCollectType(tag.into()).at_attr(&written))?;
                // What it gathers would be a list of lists (LISTS-2.11).
                if crate::components::values::list::is_list(component_type) {
                    let what = format!(
                        "a <collect> of lists (componentType=\"{tag}\"), a list of lists: write the type of their entries"
                    );
                    return Err(Error::Unsupported(what).at_attr(&written));
                }
                if let Some(suggestion) = other_case {
                    let collect = d.str(el).to_string();
                    let mut warning = Diagnostic::warning(
                        "doenet-w0197",
                        Some(el),
                        format!(
                            "Names are case-sensitive: write `{written}=\"{suggestion}\"`, not `{written}=\"{tag}\"`, on a `<{collect}>`. It is applied for now, but will be an error in a later release."
                        ),
                    );
                    warning.attribute = Some(written.clone());
                    warning.args = crate::diagnostics::texts(vec![
                        ("kind", "value".to_string()),
                        ("attribute", written.clone()),
                        ("value", tag.to_string()),
                        ("suggestion", suggestion.to_string()),
                        ("componentType", collect),
                    ]);
                    self.ar.warnings.push(warning);
                }
                component_type
            }
            Some(Settle::ListByEntry(settle)) => {
                self.lists.push((t, e, settle));
                return Ok(());
            }
            Some(Settle::MathChoices(settled)) => {
                if let Some(ty) = settled(d, el) {
                    let elem = &mut self.outlined_mut(t).elems[e.index()];
                    elem.component_type = ty;
                    elem.planned_as = ty;
                }
                return Ok(());
            }
            None => return Ok(()),
        };
        self.outlined_mut(t).elems[e.index()].body = Body::Collect { component_type };
        Ok(())
    }

    /// The settings math operator `el` gives the `<math>`s written in it:
    /// its literal ones, else those `around` gives it.
    fn operator_read_of(&self, el: NodeId, around: Option<OperatorRead>) -> OperatorRead {
        use crate::components::operators::over_math;
        let d = self.dast;
        let text = |name: &str| d.attr_peek(el, name).and_then(|a| self.rd().attr_text(a));
        let flag = |name: &str| text(name).map(|s| !s.trim().eq_ignore_ascii_case("false"));
        let around = around.unwrap_or_default();
        OperatorRead {
            split: flag("splitSymbols").or(around.split),
            // No attribute of a tag that computes with maths (#5898).
            function_symbols: (ComponentType::from_tag(d.str(el)))
                .is_none_or(|ty| !over_math::computes_with_maths(ty))
                .then(|| text("functionSymbols"))
                .flatten()
                .or(around.function_symbols),
            scientific: flag("parseScientificNotation").or(around.scientific),
            // Read here: it reaches the `<math>`s in it.
            function_refs: d
                .attr(el, "referencesAreFunctionSymbols")
                .or(around.function_refs),
        }
    }

    /// How a `<math>`'s own text is read, from its literal `format`,
    /// `splitSymbols`, `functionSymbols` (ADR 0083) and
    /// `parseScientificNotation` (ADR 0104). One written with a
    /// reference is read by default here; its record refuses it.
    pub(super) fn math_read(&self, el: NodeId) -> MathRead {
        let d = self.dast;
        // Written on it, else as a math operator it is written in says.
        let given = self.operand_reads.get(&el).cloned().unwrap_or_default();
        let flag = |b: bool| b.to_string();
        let text = |name: &str| {
            d.attr(el, name)
                .and_then(|a| self.rd().attr_text(a))
                .or_else(|| match name {
                    "splitSymbols" => given.split.map(flag),
                    "functionSymbols" => given.function_symbols.clone(),
                    "parseScientificNotation" => given.scientific.map(flag),
                    _ => None,
                })
        };
        let opts = crate::sym::ParseOpts {
            latex: text("format").is_some_and(|f| f.trim().eq_ignore_ascii_case("latex")),
            no_split: text("splitSymbols").is_some_and(|s| s.trim().eq_ignore_ascii_case("false")),
            function_symbols: text("functionSymbols").map(|s| {
                s.split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|f| !f.is_empty())
                    .map(str::to_string)
                    .collect()
            }),
            scientific: match text("parseScientificNotation") {
                Some(s) => !s.trim().eq_ignore_ascii_case("false"),
                None => self.scientific_answer,
            },
            ref_functions: self.ref_functions(el, given.function_refs),
            input_latex: None,
        };
        MathRead {
            opts: (!opts.is_default()).then_some(opts),
        }
    }

    /// The references in `<math>` `el`'s own text, by their place among
    /// them, that its `referencesAreFunctionSymbols` names (#2986): each
    /// one written as one of the references listed. Where it writes
    /// none, those of the math operator it is written in, `given`.
    fn ref_functions(&self, el: NodeId, given: Option<crate::dast::AttrId>) -> Vec<u32> {
        let d = self.dast;
        (d.attr(el, "referencesAreFunctionSymbols").or(given))
            .map_or_else(Vec::new, |a| self.rd().references_listed(a, d.children(el)))
    }

    /// Whether element `el` keeps the blank text among its children: its
    /// type keeps it, and so does the element it reaches (ADR 0096).
    fn keeps_blank(&self, el: NodeId) -> bool {
        blank_text::keeps_blank_text(&self.author_tag(el)) && self.blank_receiver
    }

    /// The tag element `el`'s type has in the current core: its own, or a
    /// `<division>`'s `type` (`<division type="section">`, as the
    /// normalizer writes a `<section>`).
    fn author_tag(&self, el: NodeId) -> String {
        let d = self.dast;
        let tag = d.str(el);
        if tag == "division"
            && let Some(ty) = d.attr_peek(el, "type").and_then(|a| self.rd().attr_text(a))
        {
            return ty.trim().to_string();
        }
        tag.to_string()
    }

    /// The children `nodes` of an element, outlined. With `keep_blank`
    /// (an element whose type keeps them, [`blank_text`]), whitespace-only
    /// text stays as written, as the current core keeps it (ADR 0096).
    /// The node of the element a choice in template `t` is written in:
    /// its owner's, or, for one written directly in a repeat's iteration,
    /// that of the element the repeat is written in, which reads each
    /// iteration's (#3822).
    fn choice_holder(&self, t: TemplateId, owner: Option<ElemId>) -> Option<NodeId> {
        let d = self.dast;
        let node = match owner {
            // Of a case's math, the element the case's choice is written in
            // (#5626).
            Some(o) => {
                let el = &self.outlined(t).elems[o.index()];
                match el.node {
                    NodeId::NONE if el.component_type.default_prop().is_some() => el.source(),
                    node => node,
                }
            }
            None => {
                let (pt, pe) = self.outlined(t).parent?;
                let row = &self.outlined(pt).elems[pe.index()];
                let r = row.node;
                if r == NodeId::NONE
                    || !matches!(
                        row.component_type.structure_kind(),
                        Some(crate::components::StructureKind::Repeat { .. })
                    )
                {
                    return None;
                }
                NodeId::below(d.len())
                    .find(|&p| d.kind(p) == NodeKind::Element && d.children(p).contains(&r))?
            }
        };
        (node != NodeId::NONE).then_some(node)
    }

    /// Whether each case of conditional `n` holds one reference or one
    /// `<function>` alone, which a function made of the conditional takes
    /// whole, its domain and its variables with it (#5205).
    fn cases_may_be_functions(&self, n: NodeId) -> bool {
        let d = self.dast;
        let shown = |n: NodeId| {
            (d.children(n).iter().copied()).filter(move |&k| match d.kind(k) {
                NodeKind::Text => !d.str(k).trim().is_empty(),
                kind => matches!(kind, NodeKind::Element | NodeKind::Macro),
            })
        };
        let is_case =
            |k: NodeId| d.kind(k) == NodeKind::Element && matches!(d.str(k), "case" | "else");
        let one = |n: NodeId| {
            // The group the parser may wrap a case's content in.
            let mut at = n;
            loop {
                let mut kids = shown(at);
                match (kids.next(), kids.next()) {
                    (Some(k), None) if d.kind(k) == NodeKind::Macro => return true,
                    (Some(k), None) if d.str(k) == "function" => return true,
                    (Some(k), None) if d.str(k) == "group" => at = k,
                    _ => return false,
                }
            }
        };
        let cases: Vec<NodeId> = shown(n).filter(|&k| is_case(k)).collect();
        match cases[..] {
            [] => one(n),
            _ => cases.into_iter().all(one),
        }
    }

    /// Whether conditional `n`, written in `holder`, an `<answer>` or an
    /// `<award>`, is math the answer compares: the answer is of no other
    /// type by its `type` or an input written in it, and no case holds a
    /// text, a boolean, an award or an input (#5626).
    fn reads_choice_as_math(&self, holder: NodeId, n: NodeId) -> bool {
        let d = self.dast;
        let answer = match d.str(holder) {
            "answer" => Some(holder),
            "award" => NodeId::below(d.len()).find(|&p| {
                d.kind(p) == NodeKind::Element
                    && d.str(p) == "answer"
                    && d.children(p).contains(&holder)
            }),
            _ => None,
        };
        let Some(answer) = answer else {
            return false;
        };
        let elements =
            |n: NodeId| (d.children(n).iter().copied()).filter(|&k| d.kind(k) == NodeKind::Element);
        let of_math = |k: NodeId| {
            ComponentType::from_tag(d.str(k)).is_none_or(|ty| !ty.is_input())
                || matches!(d.str(k), "mathInput" | "matrixInput")
        };
        let mut within: Vec<NodeId> = elements(n).collect();
        while let Some(k) = within.pop() {
            if matches!(d.str(k), "text" | "boolean" | "award" | "when")
                || ComponentType::from_tag(d.str(k)).is_some_and(ComponentType::is_input)
            {
                return false;
            }
            within.extend(elements(k));
        }
        !matches!(
            self.rd().written_answer_type(answer),
            Some(
                crate::compile::read::AnswerType::Text | crate::compile::read::AnswerType::Boolean
            )
        ) && elements(answer).all(of_math)
    }

    pub(super) fn add_children(
        &mut self,
        t: TemplateId,
        owner: Option<ElemId>,
        name_scope: ElemId,
        nodes: &[NodeId],
        keep_blank: bool,
    ) -> Vec<Child> {
        let d = self.dast;
        let mut kids = Vec::with_capacity(nodes.len());
        // The tags left out here, as only their owner uses them.
        let mut misplaced: Vec<NodeId> = Vec::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Element => {
                    let tag = d.str(n);
                    // Normalizer-synthesized elements: `_repeatSetup` holds
                    // placeholders the expansion creates itself.
                    if tag == "_dynamicChildren" || tag == "_repeatSetup" {
                        continue;
                    }
                    // A pretzel's problems are written out in it: one made
                    // with `copy` or `extend` is ignored, with a warning at
                    // it (pretzel.problems, #5498).
                    if tag == "problem"
                        && (d.attr_peek(n, "copy").is_some() || d.attr_peek(n, "extend").is_some())
                        && owner.is_some_and(|o| {
                            (self.outlined(t).elems[o.index()].component_type)
                                .child_type(tag)
                                .is_some_and(|c| c.plays(crate::components::Role::PretzelProblem))
                        })
                    {
                        self.ar.warn(
                            n,
                            "doenet-w0176",
                            "A `<problem>` that copies or extends another problem is not supported in a `<pretzel>` and is ignored. Write the problem out inside the `<pretzel>`.",
                        );
                        mark_read(d, n);
                        continue;
                    }
                    // In typeset math only what LaTeX can write is drawn:
                    // a block tag there isn't, with a warning at it
                    // (DIAGNOSTICS-2.1, #4304).
                    if let Some(o) = owner
                        && let math = self.outlined(t).elems[o.index()].component_type.tag()
                        && matches!(math, "m" | "md" | "me" | "men" | "mrow")
                        && ComponentType::from_tag(tag).is_some_and(ComponentType::is_block)
                    {
                        let at = self.outlined(t).elems[o.index()].node;
                        let math = if at != NodeId::NONE && d.kind(at) == NodeKind::Element {
                            d.str(at)
                        } else {
                            math
                        };
                        self.ar.warn_with(
                            n,
                            "doenet-w0107",
                            &format!(
                                "Invalid children for `<{math}>`: Found invalid children: `<{tag}>`"
                            ),
                            vec![
                                ("componentType", math.to_string()),
                                ("children", format!("`<{tag}>`")),
                                ("rowOfTabular", "false".to_string()),
                            ],
                        );
                        mark_read(d, n);
                        continue;
                    }
                    // A case or an else is a branch its conditional reads
                    // from its own children, never made by what holds it:
                    // anywhere else it does nothing, as the current core's
                    // (DIAGNOSTICS-2.1). One made from another is that
                    // extend's error (REFERENCES-1.9).
                    let stray_case =
                        matches!(tag, "case" | "else") && d.attr_peek(n, "extend").is_none();
                    // An `<evaluate>` takes no children, as the current
                    // core's: one written in it is no part of it, with a
                    // warning at it (DIAGNOSTICS-2.1, #5189).
                    let in_evaluate = owner.is_some_and(|o| {
                        self.outlined(t).elems[o.index()].component_type.tag() == "evaluate"
                    }) && !matches!(tag, "label" | "shortDescription" | "setup");
                    if (stray_case || in_evaluate || self.left_out(t, name_scope, tag))
                        && !self.in_a_member(t, name_scope, n)
                    {
                        // In a `<group>` in its owner, or in a type that
                        // lends it to its items, that reads it
                        // (PLACEMENT-1.2, #4255): never made, and no warning.
                        if self.read_by_owner(t, name_scope, tag) {
                            mark_read(d, n);
                            continue;
                        }
                        misplaced.push(n);
                        // Never made, so nothing of it is checked as made.
                        mark_read(d, n);
                        continue;
                    }
                    // An input stands for no value: in a `<group>` a tag
                    // reads the values of, an error at it, and the group
                    // is what else it holds (REFERENCES-1.11). So it is in a
                    // `<text>` (#5340).
                    if let Some(o) = owner
                        && ComponentType::from_tag(tag).is_some_and(ComponentType::is_input)
                        && (self.in_group_read_as_values(t, o)
                            || self.outlined(t).elems[o.index()].component_type.tag() == "text")
                    {
                        if let Some(error) = self.rd().input_in_value(n) {
                            self.ar.error_at(n, &error);
                        }
                        mark_read(d, n);
                        continue;
                    }
                    // So it is in a label, a title or a short description,
                    // which name something in a few words, in a link's
                    // text and in an award, at any depth (REFERENCES-1.11,
                    // #5340).
                    if let Some(o) = owner
                        && ComponentType::from_tag(tag).is_some_and(ComponentType::is_input)
                        && let Some(words) = self.in_words(t, o)
                    {
                        let error = Error::InputNotShown {
                            input: tag.into(),
                            tag: words.into(),
                        };
                        self.ar.error_at(n, &error);
                        mark_read(d, n);
                        continue;
                    }
                    if ComponentType::from_tag(tag)
                        .is_some_and(|ty| ty.def().machinery == Some(Machinery::Choice))
                        && let Some(o_node) = self.choice_holder(t, owner)
                        && ComponentType::from_tag(d.str(o_node)).is_some_and(|ty| {
                            matches!(ty.def().settle, Some(Settle::FromMathText(_)))
                                // An input of math holding it reads it as a
                                // math reads it: nothing while no case is
                                // shown (#5217); so does a number (#3796).
                                || (ty.is_input()
                                    || ty.def().children.kind
                                        == crate::components::ChildrenKind::Value)
                                    && matches!(
                                        ty.text_kind(),
                                        Some(
                                            crate::components::TextKind::Math(..)
                                                | crate::components::TextKind::Number(_)
                                        )
                                    )
                                // So does an operator over maths, the case
                                // shown one of its operands (#3822): one
                                // with an else, which shows one always.
                                || ty.def().children.kind == crate::components::ChildrenKind::List
                                    && d.children(n).iter().any(|&k| {
                                        d.kind(k) == NodeKind::Element
                                            && (d.str(k) == "else"
                                                || d.str(k) == "case"
                                                    && d.attr_peek(k, "condition").is_none())
                                    })
                                    && matches!(
                                        ty.text_kind(),
                                        Some(crate::components::TextKind::Math(..))
                                    )
                        })
                    {
                        self.math_choices.insert(n, o_node);
                    }
                    // So does an answer of math, or an award of one (#5626).
                    if tag == "conditionalContent"
                        && let Some(o_node) = self.choice_holder(t, owner)
                        && self.reads_choice_as_math(o_node, n)
                    {
                        self.math_choices.insert(n, o_node);
                    }
                    // So does a function, of its formula, but where each
                    // case may be a function whole (#5205).
                    if tag == "conditionalContent"
                        && let Some(o_node) = self.choice_holder(t, owner)
                        && d.str(o_node) == "function"
                        && !self.cases_may_be_functions(n)
                    {
                        self.math_choices.insert(n, o_node);
                    }
                    if tag == "conditionalContent"
                        && let Some(o_node) = self.choice_holder(t, owner)
                        && matches!(d.str(o_node), "boolean" | "booleanInput")
                    {
                        self.boolean_choices.insert(n);
                    }
                    // A `<shuffle>` or a `<sort>` among a choice input's
                    // choices orders them: its choices are the input's
                    // own, and the input reads the order from where they
                    // are written (#3694).
                    if matches!(tag, "shuffle" | "sort")
                        && owner.is_some_and(|o| {
                            crate::components::is_choice_input(
                                self.outlined(t).elems[o.index()].component_type,
                            )
                        })
                    {
                        let names: Vec<String> =
                            d.attrs(n).map(|a| d.attr_name(a).to_string()).collect();
                        for name in names {
                            d.attr(n, &name);
                        }
                        kids.extend(self.add_children(
                            t,
                            owner,
                            name_scope,
                            d.children(n),
                            keep_blank,
                        ));
                        continue;
                    }
                    // So are the choices of a `<conditionalContent>`
                    // there, each while its case is shown (#4447).
                    if tag == "conditionalContent"
                        && owner.is_some_and(|o| {
                            crate::components::is_choice_input(
                                self.outlined(t).elems[o.index()].component_type,
                            )
                        })
                        && let Some(cases) = d.choice_cases(n)
                    {
                        for case in cases {
                            kids.extend(self.add_children(
                                t,
                                owner,
                                name_scope,
                                &case.choices,
                                keep_blank,
                            ));
                        }
                        continue;
                    }
                    let from = self.lifted.len();
                    let e = self.add_elem(t, n, name_scope);
                    // A `<setup>` among the items of `owner` is none of
                    // them: it stands before `owner` (PLACEMENT-1.4).
                    if tag == "setup" && self.reads_items(t, owner) {
                        self.lifted.push((t, e));
                        continue;
                    }
                    // One among a choice's branches is made here, before
                    // it, its names the choice's (#3899).
                    let beside = self.children_beside_branches(n);
                    if !beside.is_empty() {
                        kids.extend(self.add_children(t, owner, e, &beside, false));
                    }
                    if !self.reads_items(t, owner) {
                        let lifted = self.lifted.split_off(from);
                        let here = lifted.into_iter().filter(|&(at, _)| at == t);
                        kids.extend(here.map(|(_, x)| Child::Elem(x)));
                    }
                    kids.push(Child::Elem(e));
                }
                // Among the children of a type that does not keep it,
                // whitespace-only text between lines is layout and would
                // only become a DOM node; a space between inline items is
                // content (`The $animal $verb.`).
                NodeKind::Text
                    if !keep_blank
                        && d.str(n).trim().is_empty()
                        && (d.str(n).contains('\n') || kids.is_empty()) => {}
                NodeKind::Text => kids.push(Child::Text(d.str_id(n))),
                NodeKind::Macro => {
                    if self.boxes.prior.contains(&n) {
                        kids.push(Child::Elem(self.push_error_elem(t, n, name_scope)));
                        continue;
                    }
                    let tpl = self.outlined_mut(t);
                    let id = RefChildId::from_index(tpl.ref_children.len());
                    tpl.ref_children.push(RefChild {
                        node: n,
                        owner,
                        has_index: d.macro_has_index(n),
                    });
                    self.work.macros.push((t, id));
                    kids.push(Child::Macro(id));
                }
                // One of the parser's error nodes stands as an `_error`
                // (ADR 0096).
                NodeKind::Other if d.is_parse_error(n) => {
                    kids.push(Child::Elem(self.push_error_elem(t, n, name_scope)));
                }
                NodeKind::Other => {}
            }
        }
        if !misplaced.is_empty() {
            self.warn_misplaced(t, owner, &misplaced);
        }
        kids
    }

    /// Whether each element written in `owner` is an item or a piece of
    /// it: in a `<list>`, a `<shuffle>` or a `<text>`.
    fn reads_items(&self, t: TemplateId, owner: Option<ElemId>) -> bool {
        owner.is_some_and(|o| {
            let def = self.outlined(t).elems[o.index()].component_type.def();
            def.children.kind == crate::components::ChildrenKind::List || def.flags.joins_elements
        })
    }

    /// Whether element `e` is a `<group>` whose items a tag showing none of
    /// its children reads as values: in a `<tally>` or a `<sum>`, at any
    /// depth of groups. A `<list>`, a `<sort>` or a `<shuffle>` shows its
    /// items, and reads its own.
    /// The tag of the label, title, short description, link or award
    /// element `e` of template `t` is in or is, below any `<setup>`: what
    /// names something in a few words, or what reads a value, where an
    /// input is never shown (REFERENCES-1.11).
    fn in_words(&self, t: TemplateId, e: ElemId) -> Option<&'static str> {
        let elems = &self.outlined(t).elems;
        let mut at = e;
        while at != ROOT_SCOPE {
            let el = elems.get(at.index())?;
            let tag = el.component_type.tag();
            match tag {
                "label" | "title" | "shortDescription" | "ref" | "award" => return Some(tag),
                "setup" => return None,
                _ => at = el.name_scope,
            }
        }
        None
    }

    fn in_group_read_as_values(&self, t: TemplateId, e: ElemId) -> bool {
        let elems = &self.outlined(t).elems;
        let mut at = e;
        let mut in_group = false;
        while at != ROOT_SCOPE
            && let Some(el) = elems.get(at.index())
        {
            let ty = el.component_type;
            if ty.plays(Role::Group) && matches!(el.body, Body::Plain) {
                in_group = true;
                at = el.name_scope;
                continue;
            }
            return in_group
                && ty.def().children.kind == crate::components::ChildrenKind::List
                && !ty.plays(Role::ItemList)
                && el.node != NodeId::NONE
                && !matches!(self.dast.str(el.node), "list" | "sort" | "shuffle");
        }
        false
    }

    /// The type of the matrix, or the row or column of one, that a child
    /// written in `parent` of template `t` is placed in through groups,
    /// options, cases and repeats (PLACEMENT-1.1, #5381), or whose own
    /// setup it is written in. None for one written in another element, or
    /// in the matrix itself.
    fn matrix_placing(&self, t: TemplateId, parent: ElemId) -> Option<ComponentType> {
        let (mut t, mut at) = (t, parent);
        let mut through = false;
        loop {
            if at == ROOT_SCOPE {
                (t, at) = self.outlined(t).parent?;
            }
            let el = self.outlined(t).elems.get(at.index())?;
            let ty = el.component_type;
            if through && ty.def().flags.matrix {
                return Some(ty);
            }
            // A setup's is its own (PLACEMENT-1.4), but of the matrix's own:
            // a reference there uses it (matrix.entries, #5861).
            if ty.is_aside() && at == parent {
                let holder = self.outlined(t).elems.get(el.name_scope.index())?;
                let holder = holder.component_type;
                return holder.def().flags.matrix.then_some(holder);
            }
            if ty.structure_kind().is_none() || ty.is_aside() {
                return None;
            }
            through = true;
            at = el.name_scope;
        }
    }

    /// The type of the element a repeat whose iteration template is `t`
    /// is written in, through repeats inside repeats: what declares the type
    /// of a child written at an iteration's top (ADR 0055, #5093). None
    /// for a template no repeat makes, or a repeat at the document's top.
    fn repeat_parent(&self, t: TemplateId) -> Option<ComponentType> {
        let mut t = t;
        for _ in 0..32 {
            let (pt, pe) = self.outlined(t).parent?;
            let el = self.outlined(pt).elems.get(pe.index())?;
            // Its body is set once its template is outlined.
            if !matches!(
                el.component_type.structure_kind(),
                Some(StructureKind::Repeat { .. })
            ) {
                return None;
            }
            if el.name_scope != ROOT_SCOPE {
                return self
                    .outlined(pt)
                    .elems
                    .get(el.name_scope.index())
                    .map(|p| p.component_type);
            }
            t = pt;
        }
        None
    }

    /// Whether a child of tag `tag` of `parent` is left out: its type is
    /// only its owner's ([`ComponentType::only_in_owner`]), and `parent`
    /// is not its owner. Its type is what the parent declares it, else
    /// the tag's own (ADR 0055), as [`Self::add_elem`] makes it.
    fn left_out(&self, t: TemplateId, parent: ElemId, tag: &str) -> bool {
        let parent = (parent != ROOT_SCOPE)
            .then(|| self.outlined(t).elems.get(parent.index()))
            .flatten()
            .map(|p| p.component_type);
        let ty = match parent {
            Some(p) => p.child_type(tag),
            None => ComponentType::from_tag(tag),
        };
        ty.is_some_and(|ty| ty.only_in_owner() && ty.def().owner != parent)
    }

    /// The literal `type` of list element `n`, or, when it writes none, of
    /// the list it is a copy or an extend of, by its names (COPIES-1.1).
    fn list_type_written(&self, n: NodeId) -> Option<String> {
        let d = self.dast;
        let mut at = n;
        for _ in 0..32 {
            if let Some(a) = d.attr_peek(at, "type") {
                return self.rd().attr_text(a);
            }
            let a = ["extend", "copy", "copyWithState"]
                .iter()
                .find_map(|name| d.attr_peek(at, name))?;
            at = self.named_by(at, a, d.str(at)).ok()??;
        }
        None
    }

    /// Whether `n` is written, with a name, in a child only `parent`
    /// reads ([`Self::named_in_members`]).
    fn in_a_member(&self, t: TemplateId, parent: ElemId, n: NodeId) -> bool {
        parent != ROOT_SCOPE
            && self.outlined(t).elems.get(parent.index()).is_some_and(|p| {
                p.node != NodeId::NONE
                    && self.named_in_members(p.component_type, p.node).contains(&n)
            })
    }

    /// Whether element `e`, of an owned type, is written directly in an
    /// element of the type that owns it.
    fn in_its_owner(&self, t: TemplateId, e: ElemId) -> bool {
        let elems = &self.outlined(t).elems;
        let el = &elems[e.index()];
        el.name_scope != ROOT_SCOPE
            && elems
                .get(el.name_scope.index())
                .is_some_and(|p| el.component_type.owned_within(p.component_type))
    }

    /// Whether child `n` of an element of type `owner` is one only its
    /// owner reads, of a type built where it is named
    /// ([`ComponentType::named_in_owner`]), written with a name.
    fn named_owned(&self, owner: ComponentType, n: NodeId) -> bool {
        let d = self.dast;
        d.kind(n) == NodeKind::Element
            && owner.child_type(d.str(n)).is_some_and(|ty| {
                ty.named_in_owner() && ty.only_in_owner() && ty.def().owner == Some(owner)
            })
            && d.attr_peek(n, "name").is_some()
    }

    /// The named elements in the children of `el`, of type `owner`, that
    /// are only `owner`'s, which only those children read (a `<curve>`'s
    /// `<bezierControls>`'s `<controlVectors name>`): built in `el`, for
    /// references to them.
    fn named_in_members(&self, owner: ComponentType, el: NodeId) -> Vec<NodeId> {
        let d = self.dast;
        let mut out = Vec::new();
        for &n in d.children(el) {
            if d.kind(n) == NodeKind::Element
                && let Some(ty) = ComponentType::from_tag(d.str(n))
                && ty.only_in_owner()
                && ty.def().owner == Some(owner)
            {
                let named = d.children(n).iter().copied();
                out.extend(named.filter(|&k| self.named_owned(ty, k)));
            }
        }
        out
    }

    /// Whether a child of tag `tag` of `parent`, of a type only its owner
    /// uses, is read by what holds it: `parent`, or the nearest ancestor
    /// past `<group>`s (a type looked through, choosing nothing) written
    /// with no attribute but a name, is its owner, or lends its items the
    /// owned children it declares ([`Flags::lends_owned`], #4255).
    ///
    /// [`Flags::lends_owned`]: crate::components::Flags::lends_owned
    fn read_by_owner(&self, t: TemplateId, parent: ElemId, tag: &str) -> bool {
        let d = self.dast;
        let mut at = parent;
        loop {
            if at == ROOT_SCOPE {
                return self.in_member_choice(t);
            }
            let Some(el) = self.outlined(t).elems.get(at.index()) else {
                return false;
            };
            let mut holder = el.component_type;
            // A `<list>` settles later as the list of its literal `type`.
            if let Some(crate::components::Settle::ListByEntry(settle)) = holder.def().settle
                && el.node != NodeId::NONE
                && let Some(written) = self.list_type_written(el.node)
                && let Ok(settled) = settle(Some(&written), &[])
            {
                holder = settled.ty;
            }
            let plain_group = matches!(
                holder.structure_kind(),
                Some(StructureKind::Transparent { choice: None })
            ) && el.node != NodeId::NONE
                && !el.cloned
                && d.attrs(el.node).all(|a| d.attr_name(a) == "name");
            if plain_group {
                at = el.name_scope;
                continue;
            }
            let Some(ty) = holder
                .child_type(tag)
                .or_else(|| ComponentType::from_tag(tag))
            else {
                return false;
            };
            let owns = at != parent && ty.def().owner == Some(holder);
            let lends = holder.def().flags.lends_owned
                && holder
                    .def()
                    .children
                    .groups
                    .iter()
                    .any(|g| g.types.contains(&ty));
            return owns || lends;
        }
    }

    /// Whether template `t` is a case of a choice of members (ADR 0135),
    /// whose members its owner reads: `<point><conditionalContent><case
    /// condition="$b"><constrainToGrid/></case></conditionalContent>
    /// </point>`.
    fn in_member_choice(&self, t: TemplateId) -> bool {
        let Some((pt, pe)) = self.outlined(t).parent else {
            return false;
        };
        let choice = &self.outlined(pt).elems[pe.index()];
        let holder = choice.name_scope;
        if holder == ROOT_SCOPE || choice.node == NodeId::NONE {
            return false;
        }
        let owner = self.outlined(pt).elems[holder.index()].component_type;
        self.rd()
            .case_member_nodes(&owner.def().children, choice.node)
            .is_some()
    }

    /// `doenet-w0107` at each of children `misplaced`, tags only their
    /// owner uses, left out of `owner`'s children: one at each tag, naming
    /// the nearest parent that is not looked through (a `<group>` puts its
    /// children in its parent's) (DIAGNOSTICS-2.1, #5232).
    fn warn_misplaced(&mut self, t: TemplateId, owner: Option<ElemId>, misplaced: &[NodeId]) {
        let d = self.dast;
        let mut at = owner;
        while let Some(p) = at {
            let el = &self.outlined(t).elems[p.index()];
            if !matches!(
                el.component_type.structure_kind(),
                Some(StructureKind::Transparent { .. })
            ) {
                break;
            }
            at = (el.name_scope != ROOT_SCOPE).then_some(el.name_scope);
        }
        let holder = at
            .map(|p| self.outlined(t).elems[p.index()].node)
            .filter(|&n| n != NodeId::NONE);
        for &node in misplaced {
            let tag = d.str(node);
            let parent = holder.map_or_else(|| self.author_tag(node), |h| self.author_tag(h));
            let children = format!("`<{tag}>`");
            self.ar.warn_with(
                node,
                "doenet-w0107",
                &format!("Invalid children for `<{parent}>`: Found invalid children: {children}"),
                Vec::from([
                    ("componentType", parent.to_string()),
                    ("children", children.clone()),
                    ("rowOfTabular", "false".to_string()),
                ]),
            );
        }
    }
}

/// Check nested `<document>` `n`'s `lang`: none, or the language of the
/// nearest `<document>` around it, which it then reads as its own. Another
/// would be content in a language the core's words are not in (it has one
/// set, the host's or the root's): refused rather than shown in the wrong
/// language. Written around nothing (the host's language, unknown at
/// compile), a language of its own is refused as well.
fn nested_document_lang(d: &Dast, n: NodeId) -> Result<()> {
    let lang_of = |k: NodeId| -> Option<String> {
        let a = d.attr(k, "lang")?;
        let text: String = d
            .attr_children(a)
            .iter()
            .filter(|&&c| d.kind(c) == NodeKind::Text)
            .map(|&c| d.str(c))
            .collect();
        let text = text.trim().to_ascii_lowercase();
        (!text.is_empty()).then_some(text)
    };
    let Some(own) = lang_of(n) else {
        return Ok(());
    };
    // The documents around `n`, outermost first, found from the root.
    fn path_to(d: &Dast, at: NodeId, n: NodeId, docs: &mut Vec<NodeId>) -> bool {
        if at == n {
            return true;
        }
        let is_doc = at != Dast::ROOT && d.kind(at) == NodeKind::Element && d.str(at) == "document";
        if is_doc {
            docs.push(at);
        }
        for &k in d.children(at) {
            if path_to(d, k, n, docs) {
                return true;
            }
        }
        if is_doc {
            docs.pop();
        }
        false
    }
    let mut docs = Vec::new();
    path_to(d, Dast::ROOT, n, &mut docs);
    let around = docs.iter().rev().find_map(|&k| lang_of(k));
    if around.as_deref() == Some(own.as_str()) {
        return Ok(());
    }
    Err(Error::Unsupported(
        "a nested document's lang must match its parent's; per-section languages are not supported yet"
            .into(),
    ))
}

/// Mark every attribute of element `n` and of the elements inside it read:
/// an element left out is not made, so the unread-attribute check doesn't
/// report what it writes.
pub(in crate::compile) fn mark_read(d: &Dast, n: NodeId) {
    let mut stack = vec![n];
    while let Some(n) = stack.pop() {
        if d.kind(n) != NodeKind::Element {
            continue;
        }
        let names: Vec<String> = d.attrs(n).map(|a| d.attr_name(a).to_string()).collect();
        for name in names {
            d.attr(n, &name);
        }
        stack.extend(d.children(n).iter().copied());
    }
}

/// Whether element `o` of `tpl` is `scope` or one of its ancestors.
fn is_ancestor(tpl: &Outlined, o: ElemId, mut scope: ElemId) -> bool {
    if o == AMBIGUOUS {
        return false;
    }
    loop {
        if scope == o {
            return true;
        }
        if scope == ROOT_SCOPE {
            return false;
        }
        scope = tpl.elems[scope.index()].name_scope;
    }
}

/// The references to a `<description>` or a `<shortDescription>`, as `tag`
/// says (`$d`), in `dast`, told from the source: one name, no index or
/// prop, every element of that name a `tag` (#4134, #4222). Nothing is
/// allocated for a source with no named one.
pub(in crate::compile) fn description_refs(dast: &Dast, tag: &str) -> crate::fx::HashSet<NodeId> {
    let literal_name = |n: NodeId| -> Option<&str> {
        let a = dast.attr_peek(n, "name")?;
        match dast.attr_children(a) {
            [c] if dast.kind(*c) == NodeKind::Text => Some(dast.str(*c).trim()),
            _ => None,
        }
    };
    let elements = || NodeId::below(dast.len()).filter(|&n| dast.kind(n) == NodeKind::Element);
    let mut names: crate::fx::HashSet<&str> = elements()
        .filter(|&n| dast.str(n) == tag)
        .filter_map(literal_name)
        .collect();
    if names.is_empty() {
        return Default::default();
    }
    for n in elements() {
        if dast.str(n) != tag
            && let Some(name) = literal_name(n)
        {
            names.remove(name);
        }
    }
    NodeId::below(dast.len())
        .filter(|&m| {
            dast.kind(m) == NodeKind::Macro
                && !dast.macro_has_index(m)
                && matches!(dast.macro_path(m), &[name] if names.contains(dast.strings.get(name)))
        })
        .collect()
}

/// Whether `c`, a child of node `n` of `d`, is a tag no type has in an
/// element that reads members of its own beside its content (a point's
/// constraints) or is drawn in a graph: its error is boxed and the element
/// is what the rest makes it (DIAGNOSTICS-2.5). In a `<math>`, which reads
/// only content, it is a blank where it is written.
fn unknown_beside_what_is_read(d: &Dast, n: NodeId, c: NodeId) -> bool {
    d.kind(c) == NodeKind::Element
        && d.kind(n) == NodeKind::Element
        && !d.str(c).starts_with('_')
        && ComponentType::from_tag(d.str(c)).is_none()
        && ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
            ty.child_type(d.str(c)).is_none()
                && (!ty.def().children.groups.is_empty() || ty.is_graphical())
                // A function written with nothing else is in error: its
                // formula holds it, as a math does, a blank where it is
                // evaluated (DIAGNOSTICS-2.4, #5080). Beside other content
                // it is made of the rest.
                && !(ty.is_function()
                    && ty.def().children.kind == crate::components::ChildrenKind::Math
                    && d.children(n).iter().all(|&k| match d.kind(k) {
                        NodeKind::Text => d.str(k).trim().is_empty(),
                        NodeKind::Element => ComponentType::from_tag(d.str(k)).is_none(),
                        _ => false,
                    }))
        })
}

/// Whether `n` is a `<list type="text">` or a `<list type="boolean">`
/// (#4970), or one with no `type` of its own made from one by `extend` or
/// `copy` (`<list extend="$t">`, #4974), named by one element of that
/// name; `depth` the extends followed.
fn list_of_texts(d: &Dast, n: NodeId, depth: usize) -> bool {
    if d.str(n) != "list" || depth > 8 {
        return false;
    }
    if let Some(a) = d.attr_peek(n, "type") {
        return matches!(d.attr_children(a), [t] if d.kind(*t) == NodeKind::Text
            && ["text", "boolean"].iter().any(|w| d.str(*t).trim().eq_ignore_ascii_case(w)));
    }
    let Some(a) = d.attr_peek(n, "extend") else {
        return false;
    };
    let &[m] = d.attr_children(a) else {
        return false;
    };
    let &[name] = d.macro_path(m) else {
        return false;
    };
    if d.macro_has_index(m) {
        return false;
    }
    let name = d.strings.get(name);
    let named = |s: NodeId| {
        d.kind(s) == NodeKind::Element
            && d.attr_peek(s, "name").is_some_and(|a| {
                matches!(d.attr_children(a), &[c]
                    if d.kind(c) == NodeKind::Text && d.str(c).trim() == name)
            })
    };
    let mut sources = NodeId::below(d.len()).filter(|&s| named(s));
    match (sources.next(), sources.next()) {
        (Some(source), None) => list_of_texts(d, source, depth + 1),
        _ => false,
    }
}
