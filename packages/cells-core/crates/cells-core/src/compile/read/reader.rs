//! What the readers several stages run read and write: [`Reader`], the
//! source and what outlining settled, read-only; and [`Arenas`], what they
//! append to (ADR 0031, "Code more than one stage runs").

use crate::compile::*;
use crate::program::TextRead;

/// The readers every stage runs: the DAST and what outlining settled (the
/// choices, the name table), read-only. The readers in `refs`, `source`,
/// `values`, `maths`, `points`, `rebase`, `answer` and `names` are its
/// methods; one that also writes takes the [`Arenas`] it writes.
///
/// It hands out no row of outlining's tables: the readers reach a row
/// among themselves, and a stage reaches one through [`Reader`], which
/// every stage but planning holds. Planning holds this, and reaches a row
/// by the relation the read is (`stages/plan/rows.rs`, ADR 0050).
#[derive(Clone, Copy)]
pub(in crate::compile) struct SourceReader<'a> {
    /// The source being compiled.
    pub(in crate::compile) dast: &'a Dast,
    /// What outlining settled, or has settled so far.
    pub(super) settled: &'a Settled,
}

/// What every stage reads and none changes once outlining is done: the
/// readers ([`SourceReader`], which it derefs to) and outlining's rows.
/// Outlining, which is still making what it settles, makes one from its
/// own state between its writes.
#[derive(Clone, Copy)]
pub(in crate::compile) struct Reader<'a>(SourceReader<'a>);

impl SourceReader<'_> {
    /// The type of every element outlined, those no one wrote included.
    pub(in crate::compile) fn settled_types(
        &self,
    ) -> impl Iterator<Item = crate::components::ComponentType> {
        (self.settled.templates.iter()).flat_map(|t| t.elems.iter().map(|e| e.component_type))
    }
}

impl<'a> std::ops::Deref for Reader<'a> {
    type Target = SourceReader<'a>;

    fn deref(&self) -> &SourceReader<'a> {
        &self.0
    }
}

/// A reference's place in the walk cache: the template and scope it is
/// planned from, and its macro node.
pub(in crate::compile) type WalkKey = (TemplateId, ElemId, NodeId);

/// What a cached walk found: the plan id of its first use, or its error.
pub(in crate::compile) type Walked = std::result::Result<RefId, Box<Error>>;

/// Where a reference in a referent's content is written: its template,
/// the scope it is read in, and the paths from the copy's template to it,
/// outermost first ([`Arenas::written_at`]).
#[derive(Debug, Clone)]
pub(in crate::compile) struct WrittenAt {
    pub(in crate::compile) t: TemplateId,
    pub(in crate::compile) scope: ElemId,
    pub(in crate::compile) paths: std::rc::Rc<[RefId]>,
}

/// What the stages append to, which only grows while the compile runs: the
/// reference and expression arenas, the math text the symbolic engine reads,
/// the strings the build needs beyond the DAST's, and the planners'
/// warnings. Handed `&mut` to the stages and readers that write it.
#[derive(Default)]
pub(in crate::compile) struct Arenas {
    /// The reference arena: every reference's plan, by [`RefId`].
    pub(in crate::compile) refs: Vec<RefPlan>,
    /// The references whose path takes an item of a list of components
    /// by a literal index (`$l[1]`), by node: one that names a flag of it
    /// (`$l[1].fixed`) reads the entry's source and takes no change
    /// (LISTS-1.4, #4998).
    pub(in crate::compile) list_entries: crate::fx::HashSet<NodeId>,
    /// The references whose literal index is past the entries a math is
    /// written with, by node: each an error where nothing changes the math
    /// (DIAGNOSTICS-2.7, #5341).
    pub(in crate::compile) past_written: crate::fx::HashSet<NodeId>,
    /// The references whose last index a value gives (`$l[1][$n]`), by
    /// node, with how many entries what it indexes is written with, and
    /// whether that is a math named whole, which something may change: past
    /// them, where the load fixes the index, a warning (DIAGNOSTICS-2.2,
    /// #5214).
    pub(in crate::compile) written_ends: HashMap<NodeId, (usize, bool)>,
    /// The references that are the whole of a `credit`, by node, with the
    /// element it is written on, and whether it names a text (#5410).
    pub(in crate::compile) credit_refs: HashMap<NodeId, (NodeId, bool)>,
    /// Those of them an earlier compile found nothing gives an entry.
    pub(in crate::compile) never_given: crate::fx::HashSet<NodeId>,
    /// The maths that arithmetic over pairs read as pairs, whose value may
    /// be one or none, in the order read (`(1,2)+$i`, #5868).
    pub(in crate::compile) read_as_pairs: Vec<RefId>,
    /// The elements an action calls (`<callAction target="$P">`), by node:
    /// NONE for one no reference shows (#5341).
    pub(in crate::compile) called: crate::fx::HashSet<NodeId>,
    /// References an earlier compile found an error on a tag, each
    /// planned as naming nothing, its error reported already
    /// ([`Boxes::naming_nothing`](crate::compile::ir::boxes::Boxes)).
    pub(in crate::compile) naming_nothing: crate::fx::HashSet<NodeId>,
    /// The collects read as as many points as their source gathers
    /// ([`GatheredCount`]), for the
    /// check to compare with what it stamps.
    pub(in crate::compile) gathered_counts: Vec<crate::compile::ir::GatheredCount>,
    /// While a copy is planned, the references its referents in other
    /// templates write as content: each is planned where it is written,
    /// then read through the paths that reach it.
    pub(in crate::compile) written_at: HashMap<NodeId, WrittenAt>,
    /// The expression arena: cell leaves hold plan ids.
    pub(in crate::compile) arena: Arena<RefId>,
    /// What says whether an answer's own input has a name, read once, when
    /// an answer first asks.
    pub(in crate::compile) answer_naming: Option<crate::compile::stages::lint::AnswerNaming>,
    /// The math text of expressions that may be symbolic.
    pub(in crate::compile) sym_text: HashMap<ExprId, SymText>,
    /// The coordinates written as math with references in it (`2$m`): its
    /// number, or its math where a value it reads is math and gives none
    /// (#4070).
    pub(in crate::compile) coord_maths: crate::compile::ir::expr::ExprSet,
    /// The texts [`ValueText::words`](crate::compile::ir::ValueText) names
    /// by place: a list entry's function symbols, them all and each.
    pub(in crate::compile) entry_words: [Option<StrId>; 3],
    /// Text the build needs that is not a DAST string, appended after the
    /// DAST's table (`intern_literal`).
    pub(in crate::compile) extra_strings: Vec<String>,
    /// The planners' warnings about the source, which the compile reports
    /// with the boxes' errors.
    pub(in crate::compile) warnings: Vec<Diagnostic>,
    /// The elements whose parameters their planner found unusable, with
    /// an error at them that boxes nothing (`PlanCtx::unusable_parameters`):
    /// a selection among them draws nothing, so adds no variants
    /// (CHOICES-2.10, #5061).
    pub(in crate::compile) draws_nothing: HashSet<NodeId>,
    /// Each reference planned with a literal index that a list's written
    /// end may be before (`$l[6]`), with the template it is read from:
    /// planning checks them once every element is planned
    /// (DIAGNOSTICS-2.7).
    pub(in crate::compile) literal_indices: Vec<(TemplateId, RefId)>,
    /// Whether each shape the question being answered has asked of writes
    /// points of three coordinates (`written_spatial`): none, while it is
    /// being asked.
    pub(in crate::compile) spatial_asked: HashMap<(TemplateId, ElemId), Option<bool>>,
    /// A graphical object's `styleNumber` given by a reference, as the
    /// style walk found it: its node, its template and the reference.
    pub(in crate::compile) style_refs: Vec<(NodeId, TemplateId, RefId)>,
    /// A `styleNumber` written on an element as a reference, as the style
    /// walk found it: its node, its template, the reference, whether a 0
    /// in it is read as not written (what draws in a style's colors), and
    /// the style it then gives way to, where that is fixed (DIAGNOSTICS-2.9,
    /// #2983).
    pub(in crate::compile) style_reads:
        Vec<(NodeId, TemplateId, RefId, bool, Option<StyleFallback>)>,
    /// The maths whose text holds a blank (`()`, `8/`), which are no
    /// number.
    pub(in crate::compile) blank_maths: HashSet<(TemplateId, ElemId)>,
    /// The containers that write a `weight` and take their
    /// `aggregateScores` from a reference alone, with that reference: one
    /// the DoenetML gives as false leaves the weight unused (#3010).
    pub(in crate::compile) weight_refs: Vec<(NodeId, TemplateId, RefId)>,
    /// The style numbers given by a value the DoenetML gives as 0 unless
    /// something writes it (`<number>0</number>`), which the compile warns
    /// about once the check finds nothing does (ADR 0126, decision 5).
    pub(in crate::compile) style_zero: Vec<crate::compile::ir::StyleZero>,
    /// Whether a boolean may be read inside the math being planned: in a
    /// condition, where it is one, and in a `<number convertBoolean>`,
    /// where the author asked for 1 or 0 (VALUES-1.4). Elsewhere it is a type mix
    /// (ADR 0064, decision 4).
    pub(in crate::compile) booleans_in_math: bool,
    /// Whether the math being planned is one value an operator reads (an
    /// `<abs>`'s content), where a list outside brackets is a type
    /// mismatch, as in a `<math>`'s own text (LISTS-1.7).
    pub(in crate::compile) one_value_math: bool,
    /// Whether the math being planned is a copied award's `<when>`, read
    /// under the copy (ADR 0130): a plain `<math>` written in it is its
    /// content there, so its references are the copy's answer's.
    pub(in crate::compile) copied_when: bool,
    /// Whether a when is planned as its own props show it: what its
    /// references name now, not what the answer submitted of it.
    pub(in crate::compile) live_when: bool,
    /// Whether a spreadsheet's whole row, column, range or grid may be
    /// named, ending the reference at its grid: only where a copy reads
    /// it as cells (`<cellBlock extend="$s.rangeA1B2"/>`, ADR 0134).
    /// Elsewhere it is refused.
    pub(in crate::compile) whole_grid: bool,
    /// Whether a spreadsheet's whole grid, row, column or range read as
    /// points (`$s.pointsInCells`) may be named, ending the reference at
    /// its grid: only where a list extends it, an entry each place, a
    /// blank where a place holds no point (#5253).
    pub(in crate::compile) whole_points: bool,
    /// Whether a bare `$s` of a select names the whole select, not the one
    /// option it picks: only where the select is shown again, an extend
    /// of it or a bare reference as content (ADR 0140). Elsewhere a select
    /// of several needs an index.
    pub(in crate::compile) whole_select: bool,
    /// Whether the list whose children are read takes references side by
    /// side as one entry, their product (`$a$b`, #4885): a list of numbers
    /// or maths. In a list of other values, and in an operator, each is
    /// its own.
    pub(in crate::compile) refs_join: bool,
    /// Whether a reference read whole through a conditional's interface
    /// to a container is copied case by case: an extend or copy of it, or
    /// a bare reference as content, which outlining expands (#3840).
    /// Elsewhere (a collect's `from`) it is refused at the reference.
    pub(in crate::compile) case_copy: bool,
    /// Whether the reference is a function an evaluation names, read by its
    /// props through a choice's interface, never through a stand-in.
    pub(in crate::compile) evaluated: bool,
    /// Whether the reference names what its element waits on
    /// (`triggerWith="$a"`), acts on (a `<callAction>`'s `target`) or leads
    /// to (`<ref to="$a">`): what is named in every case is no stand-in
    /// there, but each case's (#3163, #3840, #5973).
    pub(in crate::compile) waited_on: bool,
    /// The functions an evaluation names, each read by its props alone: the
    /// plan of the whole one makes no stand-in for it (ADR 0143).
    pub(in crate::compile) evaluated_refs: crate::fx::HashSet<RefId>,
    /// The index planned already, by the first node of its expression, of
    /// a path walked from another place than where it is written (an index
    /// each case of a conditional reads its own collection at, #4584).
    pub(in crate::compile) index_given: Option<(NodeId, IndexPlan)>,
    /// Whether the element a walk is given to start at is a choice that
    /// shows the first name from inside it, as a bare `$x` finds it.
    pub(in crate::compile) from_inside: bool,
    /// The references inside math whose text is read as LaTeX (VALUES-2.7):
    /// a `.latex` property, a `<text isLatex>`, or a text a `<math
    /// format="latex">` reads in its own notation; or by the settings of
    /// the math that reads it (#4049).
    pub(in crate::compile) text_reads: crate::fx::FxMap<RefId, TextRead>,
    /// The references an evaluation inlined into math text reads (ADR
    /// 0088): a math reading one shows its value, not the formula
    /// inlined (#3471).
    pub(in crate::compile) inlined_refs: crate::fx::HashSet<RefId>,
    /// The `$ref` children that show values which are true or false, where
    /// the prop they name doesn't say so: a sort's `values`, a tally's
    /// `categories`.
    pub(in crate::compile) boolean_refs: crate::fx::HashSet<RefId>,
    /// The references to the elements of a group of several read as its
    /// content in math text (PLACEMENT-1.1): that text is spelled from
    /// its tokens, not as written.
    pub(in crate::compile) group_refs: crate::fx::HashSet<RefId>,
    /// The names the math text being planned binds (ADR 0088): a
    /// `<function>`'s formula binds its variables, which a free symbol of
    /// a formula an evaluation inlines there must not be. `None` where the
    /// text binds nothing, `Some(None)` where it binds names the compile
    /// does not know (variables given by reference).
    pub(in crate::compile) formula_binds: Option<Option<Vec<String>>>,
    /// Where each reference written in math text sits among brackets,
    /// when directly inside a pair (LISTS-2.9): read where the reference
    /// names a list.
    pub(in crate::compile) list_brackets: HashMap<RefId, Bracketed>,
    /// The references of them whose one math holds a list: a list
    /// input's (LISTS-2.9).
    pub(in crate::compile) list_maths: crate::fx::HashSet<RefId>,
    /// The answers whose implicit input takes a list, as their content
    /// is one (ANSWERS-1.8), by node.
    pub(in crate::compile) list_answers: Vec<NodeId>,
    /// The answers left with nothing to check by a tag in them that is no
    /// component, by node ([`Plans::unscored`](crate::compile::ir::Plans)).
    pub(in crate::compile) unscored: Vec<NodeId>,
    /// Each input written elsewhere with `forAnswer` and the answer it
    /// names, by node.
    pub(in crate::compile) for_answers: Vec<(NodeId, NodeId)>,
    /// Every string's canonical id, over the DAST table and then
    /// `extra_strings`; built when first needed. A cache.
    string_ids: Option<HashMap<String, StrId>>,
    /// By DAST string, the prop a reference spelled with it last named,
    /// with the type it named it on: a spelling is nearly always used on
    /// one type, so this is an array read. A cache.
    prop_sels: Vec<Option<(ComponentType, Option<PropSel>)>>,
    /// Each reference's walked path, by the template and scope it is
    /// planned from and its macro node, once outlining is done and the
    /// names are final ([`Arenas::freeze_walks`]): a path is worked out
    /// once, and each use gets its own copy of the plan, which a later
    /// pass may change for that use. `None` while outlining, whose names
    /// still grow.
    ///
    /// The cache holds the first use's plan id, not a copy: most
    /// references are planned once, and a copy per reference was a large
    /// part of a load's peak (#3021). The plan as walked is that id's
    /// plan, or its snapshot in `walked_before` once a pass changed it.
    pub(in crate::compile) walks: Option<HashMap<WalkKey, Walked>>,
    /// Per plan of `refs`, whether `walks` holds it as a walk's result.
    walk_source: Vec<bool>,
    /// A walk's result as walked, kept when a pass changes it in place
    /// (`ref_mut`).
    walked_before: HashMap<RefId, RefPlan>,
    /// The references being walked, outermost first: a walk that reaches
    /// one of them again (`<list name="l">$l[1]</list>`, #4579) is a cycle.
    pub(in crate::compile) walking: Vec<WalkKey>,
    /// The last walk made within another that failed: its error, and, of a
    /// cycle, how many walks began before the loop's first. The walk around
    /// it fails by it, and reports nothing of its own (DIAGNOSTICS-2.4).
    pub(in crate::compile) failed_within: Option<(String, usize)>,
    /// The answers whose one response's type is being read, outermost
    /// first: one reached again reads its own response (`<answer
    /// name="a"><award><when>$a</when></award></answer>`, or two that read
    /// each other), which has no type.
    typing_responses: std::cell::RefCell<Vec<(TemplateId, ElemId)>>,
}

/// Where a diagnostic about `node` is reported: nowhere in the document for
/// a part the compile made of nothing written.
fn at_written(node: NodeId) -> Option<NodeId> {
    (node != NodeId::NONE).then_some(node)
}

impl Arenas {
    /// `base` as read from the body of a repeat, one template down: its
    /// indices' references and iteration positions likewise.
    pub(in crate::compile) fn one_down(&mut self, base: &RefPlan) -> RefPlan {
        let mut plan = base.clone();
        plan.hops += 1;
        plan.steps = plan.steps.iter().map(|s| s.shifted(1)).collect();
        for step in &mut plan.steps {
            if let Step::Iter(index) | Step::Item(_, index) = step {
                self.index_one_down(index);
            }
        }
        for entry in &mut plan.entries {
            for term in &mut entry.index.terms {
                match term {
                    IndexTerm::Iter(k) => *k += 1,
                    IndexTerm::Holding(h) => h.hops += 1,
                    IndexTerm::Const(_) | IndexTerm::Cell(..) => {}
                }
            }
            self.index_one_down(&mut entry.index);
        }
        plan
    }

    /// The references among `index`'s terms, each [`Self::one_down`].
    fn index_one_down(&mut self, index: &mut IndexPlan) {
        for term in &mut index.terms {
            if let IndexTerm::Cell(q, _) = term {
                let cell = self.refs[q.index()].clone();
                let cell = self.one_down(&cell);
                *q = self.push_ref(cell);
            }
        }
    }

    /// Arenas to plan a reference in apart from the document's, whose plan
    /// is read and dropped. They start with the document's references: an
    /// element's `extend` names one of them by its place.
    pub(in crate::compile) fn apart(&self) -> Arenas {
        Arenas {
            refs: self.refs.clone(),
            naming_nothing: self.naming_nothing.clone(),
            ..Arenas::default()
        }
    }

    /// From now on the names are final: each reference's path is walked
    /// once, and a later plan of it is a copy.
    pub(in crate::compile) fn freeze_walks(&mut self) {
        self.walks.get_or_insert_with(HashMap::default);
    }
}

/// The rows of outlining's tables, as every stage but planning reads them.
impl<'a> Reader<'a> {
    /// A reader of `dast` and of what outlining settled of it.
    pub(in crate::compile) fn new(dast: &'a Dast, settled: &'a Settled) -> Self {
        Reader(SourceReader { dast, settled })
    }

    /// The attributes `e`, which holds what a case or an option holds, reads
    /// from the component shown (`Settled::attrs_of_cases`).
    pub(in crate::compile) fn attrs_of_cases(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &'a [(String, RefId)] {
        (self.settled.attrs_of_cases.get(&(t, e))).map_or(&[], |attrs| &attrs[..])
    }

    /// The attribute of the component shown that `p` names
    /// ([`Self::attrs_of_cases`]), as `e` has it: a copy's own value, which
    /// starts there, where no reference gives it.
    pub(in crate::compile) fn shown_attr(&self, t: TemplateId, e: ElemId, p: RefId) -> Source {
        let own = self.outlined(t).elems[e.index()].copy.unlinked()
            && !self.settled.attrs_by_reference.contains(&p);
        match own {
            true => Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(p, Sel::Whole)))),
            false => Source::reference(p),
        }
    }

    /// What outlining settled.
    pub(in crate::compile) fn settled(&self) -> &'a Settled {
        self.0.settled
    }

    /// Outlining's part of template `t`.
    pub(in crate::compile) fn outlined(&self, t: TemplateId) -> &'a Outlined {
        self.0.outlined(t)
    }

    /// Element `e` of template `t` as outlining made it.
    pub(in crate::compile) fn elem(&self, t: TemplateId, e: ElemId) -> &'a Elem {
        self.0.elem(t, e)
    }
}

/// The rows, for the readers alone; and what outlining settled beside
/// them, as every reader and every stage reads it.
impl<'a> SourceReader<'a> {
    /// Outlining's part of template `t`: for the readers. A stage reads it
    /// through [`Reader::outlined`].
    pub(in crate::compile::read) fn outlined(&self, t: TemplateId) -> &'a Outlined {
        &self.settled.templates[t.index()]
    }

    /// Element `e` of template `t` as outlining made it: for the readers.
    /// A stage reads it through [`Reader::elem`].
    pub(in crate::compile::read) fn elem(&self, t: TemplateId, e: ElemId) -> &'a Elem {
        &self.outlined(t).elems[e.index()]
    }

    /// The name table.
    pub(in crate::compile) fn names(&self) -> &'a NameTable {
        &self.settled.names
    }

    /// The answer's `response` a `$mi` in a `<when>` stands for.
    pub(in crate::compile) fn submitted(&self, at: WhenRef) -> Option<ElemId> {
        self.settled.submitted.get(&at).copied()
    }

    /// The reference outlining planned for `$ref` `m` in an answer's when.
    pub(in crate::compile) fn when_ref(&self, at: WhenRef) -> Option<RefId> {
        self.settled.when_refs.get(&at).copied()
    }

    /// The name of the component marked `isResponse` that reference `node`
    /// is the source of (`Settled::marked_names`).
    pub(in crate::compile) fn marked_name(&self, node: NodeId) -> Option<&'a StrId> {
        self.settled.marked_names.get(&node)
    }

    /// Whether an input that records a value of its own at a submission (a
    /// `<parsons>`) names answer `e` of template `t` with `forAnswer`.
    pub(in crate::compile) fn has_for_answer_recorder(&self, t: TemplateId, e: ElemId) -> bool {
        (self.settled.for_answer_recorders.get(&(t, e))).is_some_and(|made| !made.is_empty())
    }

    /// The names of the components marked `isResponse` that are made from
    /// inputs, by answer and input (`Settled::marked_inputs`).
    pub(in crate::compile) fn marked_inputs(
        &self,
    ) -> impl Iterator<Item = (&'a (TemplateId, ElemId, (u32, ElemId)), &'a StrId)> {
        self.settled.marked_inputs.iter()
    }

    /// Every `response` outlining made in answer `e` of template `t` for a
    /// value that is no input (ADR 0098), each with the reference that
    /// reads the live value.
    pub(in crate::compile) fn value_responses_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &'a [(RefId, ElemId)] {
        self.settled
            .value_responses
            .get(&(t, e))
            .map_or(&[], Vec::as_slice)
    }

    /// The value answer `e` of template `t` records as its one response,
    /// with no input of its own or read by its awards: its reference and
    /// its `response`. A bare `$a` is that response (ANSWERS-1.2).
    pub(in crate::compile) fn one_value_response(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(RefId, ElemId)> {
        let &[one] = self.value_responses_of(t, e) else {
            return None;
        };
        (self.answer_responses_of(t, e).is_empty() && !self.has_other_responses(t, e))
            .then_some(one)
    }

    /// The input elsewhere that answer `e` of template `t` records as its
    /// one response, with its `response`: what it responds with.
    pub(in crate::compile) fn one_outside_input(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(crate::components::ResponseKind, ElemId)> {
        let &[((hops, x), r)] = self.answer_responses_of(t, e) else {
            return None;
        };
        if !self.value_responses_of(t, e).is_empty() || self.has_other_responses(t, e) {
            return None;
        }
        let at = self.template_up(t, hops);
        let kind = self.outlined(at).elems[x.index()]
            .component_type
            .response()?;
        Some((kind, r))
    }

    /// Whether answer `e` has an input of its own, or a response per
    /// iteration of a `<repeat>`.
    fn has_other_responses(&self, t: TemplateId, e: ElemId) -> bool {
        self.iteration_responses_of(t, e).next().is_some()
            || !self.considered_repeats_of(t, e).is_empty()
            || self.elem_children(t, e).into_iter().any(|k| {
                let ty = self.outlined(t).elems[k.index()].component_type;
                ty.response().is_some() || ty.plays(Role::ImplicitChoiceInput)
            })
    }

    /// The type of the one response of answer `e` of template `t`, where
    /// no input of its own decides it: that of the value it records, or
    /// what the input elsewhere it reads responds with.
    pub(in crate::compile) fn one_response_type(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        use crate::components::ResponseKind;
        if let Some((_, r)) = self.one_value_response(t, e) {
            if ar.typing_responses.borrow().contains(&(t, e)) {
                return None;
            }
            ar.typing_responses.borrow_mut().push((t, e));
            let kind = self.value_response_kind(ar, t, r);
            ar.typing_responses.borrow_mut().pop();
            return super::types::recorded_type(kind?);
        }
        match self.one_outside_input(t, e)?.0 {
            ResponseKind::Math(_) => Some(Role::MathValue.ty()),
            ResponseKind::Boolean(_) => Some(Role::BooleanValue.ty()),
            ResponseKind::Text(_) => Some(Role::TextValue.ty()),
            _ => None,
        }
    }

    /// The references to the entries response `r` of template `t` records,
    /// for a list of texts marked isResponse (#3668).
    pub(in crate::compile) fn entry_response(
        &self,
        t: TemplateId,
        r: ElemId,
    ) -> Option<&'a [RefId]> {
        self.settled.entry_responses.get(&(t, r)).map(Vec::as_slice)
    }

    /// How many choices choice input `x` of template `t`, one selecting
    /// several, has, where the document reads what an answer records
    /// by name: its response keeps the text of each chosen as an entry of
    /// its own (`$a.submittedResponses.ci[2]`, #3706).
    pub(in crate::compile) fn recorded_choices(
        &self,
        ar: &Arenas,
        t: TemplateId,
        x: ElemId,
    ) -> Option<usize> {
        let read = ["submittedResponses", "currentResponses"];
        if !read.iter().any(|name| self.dast.mentions_part(name)) || !self.chooses_several(ar, t, x)
        {
            return None;
        }
        let choice =
            |&k: &ElemId| (self.outlined(t).elems[k.index()].component_type).plays(Role::Choice);
        let n = self.elem_children(t, x).into_iter().filter(choice).count();
        (1..=crate::limits::MAX_VEC_IN).contains(&n).then_some(n)
    }

    /// The references to a spreadsheet's places read as points that list
    /// `e` of template `t` holds, an entry each, where it extends them
    /// (`Settled::grid_point_lists`, #5253).
    pub(in crate::compile) fn grid_point_list(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<&'a [RefId]> {
        self.settled
            .grid_point_lists
            .get(&(t, e))
            .map(Vec::as_slice)
    }

    /// The reference to how many places the row or column has whose points
    /// list `e` of template `t` holds, where an index a value gives names it
    /// (`Settled::grid_line_lengths`, #2970).
    pub(in crate::compile) fn grid_line_length(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.settled.grid_line_lengths.get(&(t, e)).copied()
    }

    /// Whether reference `m`, which an award's `referencesAreResponses`
    /// names, is one a `<list>` in its when holds alone, so the list is
    /// its response (#3668).
    pub(in crate::compile) fn response_as_list(&self, m: NodeId) -> bool {
        self.settled.responses_as_lists.contains(&m)
    }

    /// The `<repeat>`s written in a `<considerAsResponses>` of answer `e`
    /// of template `t` (#3680): each repeat, its body template, and the
    /// references its body makes, each with its response there.
    /// The `<collect isResponse>`s in answer `e`'s whens (#3668).
    pub(in crate::compile) fn collect_responses_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &'a [ElemId] {
        self.settled
            .collect_responses
            .get(&(t, e))
            .map_or(&[], Vec::as_slice)
    }

    pub(in crate::compile) fn considered_repeats_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &'a [ConsideredRepeat] {
        self.settled
            .considered_repeats
            .get(&(t, e))
            .map_or(&[], Vec::as_slice)
    }

    /// The responses answer `e` of template `t` owns in the iterations of
    /// a `<repeat>` in it: (body template, input, response).
    pub(in crate::compile) fn iteration_responses_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> impl Iterator<Item = (TemplateId, ElemId, ElemId)> + 'a {
        let mut found: Vec<_> = self
            .settled
            .iteration_responses
            .iter()
            .filter(move |(_, (_, owner))| *owner == (t, e))
            .map(|(&(tb, x), &(r, _))| (tb, x, r))
            .collect();
        found.order_by_key(|&(tb, x, _)| (tb, x));
        found.into_iter()
    }

    /// Every `response` outlining made in answer `e` of template `t`, each
    /// with the input it records.
    pub(in crate::compile) fn answer_responses_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &'a [(InputKey, ElemId)] {
        self.settled
            .answer_responses
            .get(&(t, e))
            .map_or(&[], Vec::as_slice)
    }

    /// The `response` outlining made in answer `e` of template `t` for
    /// the input `key` names.
    pub(in crate::compile) fn answer_response(
        &self,
        t: TemplateId,
        e: ElemId,
        key: InputKey,
    ) -> Option<ElemId> {
        let responses = self.settled.answer_responses.get(&(t, e))?;
        responses.iter().find(|(k, _)| *k == key).map(|&(_, r)| r)
    }

    /// The inputs outside answer `e` of template `t` that name it with
    /// `forAnswer` (ADR 0094), as outlining collected them: each input's
    /// key and a reference to it from the answer.
    pub(in crate::compile) fn for_answer(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &'a [(InputKey, RefId)] {
        self.settled
            .for_answer
            .get(&(t, e))
            .map_or(&[], Vec::as_slice)
    }

    /// Choice `cid` as outlining made it.
    pub(in crate::compile) fn choice(&self, cid: ChoiceId) -> &'a ChoiceDef {
        &self.settled.choices[cid.index()]
    }

    /// The choice element `e` of template `t` is, when it is one, as
    /// outlining made it.
    pub(in crate::compile) fn choice_at(&self, t: TemplateId, e: ElemId) -> Option<ChoiceId> {
        match self.elem(t, e).body {
            Body::Choice(cid) => Some(cid),
            _ => None,
        }
    }

    /// How element `e` is named in a diagnostic.
    pub(in crate::compile) fn elem_label(&self, t: TemplateId, e: ElemId) -> String {
        elem_label(self.dast, self.elem(t, e))
    }
}

/// What the stages append to: a reference plan, a canonical string, a
/// warning; and the cache of prop spellings references read.
impl Arenas {
    /// Adds `plan` to the reference arena, as the reference it is the plan
    /// of.
    pub(in crate::compile) fn push_ref(&mut self, plan: RefPlan) -> RefId {
        self.refs.push(plan);
        RefId::from_index(self.refs.len() - 1)
    }

    /// Notes that reference `new` is `from` read from elsewhere, in a copy
    /// of the math `from` is written in: it is read as `from` is, a list in
    /// brackets as its items there (LISTS-2.9), a text by its settings.
    pub(in crate::compile) fn read_as(&mut self, new: RefId, from: RefId) {
        if let Some(&bracket) = self.list_brackets.get(&from) {
            self.list_brackets.insert(new, bracket);
        }
        if let Some(&read) = self.text_reads.get(&from) {
            self.text_reads.insert(new, read);
        }
        for noted in [
            &mut self.list_maths,
            &mut self.inlined_refs,
            &mut self.boolean_refs,
            &mut self.group_refs,
        ] {
            if noted.contains(&from) {
                noted.insert(new);
            }
        }
    }

    /// `plan` as read from `by` templates further down, the cells its
    /// indices read (`$k` of `$r[$k]`) included, each a plan of its own.
    pub(in crate::compile) fn plan_down(&mut self, plan: &RefPlan, by: u32) -> RefPlan {
        let mut out = plan.clone();
        out.hops += by;
        for step in &mut out.steps {
            if let Step::Iter(ix) | Step::Item(_, ix) = step {
                *ix = self.index_down(ix, by);
            }
        }
        for entry in &mut out.entries {
            entry.index = self.index_down(&entry.index, by);
        }
        out
    }

    /// Index `ix` as read from `by` templates further down.
    pub(in crate::compile) fn index_down(&mut self, ix: &IndexPlan, by: u32) -> IndexPlan {
        let terms = ix
            .terms
            .iter()
            .map(|term| match *term {
                IndexTerm::Const(k) => IndexTerm::Const(k),
                IndexTerm::Iter(k) => IndexTerm::Iter(k + by),
                IndexTerm::Holding(h) => IndexTerm::Holding(h.up(by)),
                IndexTerm::Cell(q, neg) => {
                    let cell = self.refs[q.index()].clone();
                    let cell = self.plan_down(&cell, by);
                    IndexTerm::Cell(self.push_ref(cell), neg)
                }
            })
            .collect();
        IndexPlan { terms }
    }

    /// Record `p` as the result of a walk [`walks`](Self::walks) holds.
    pub(in crate::compile) fn mark_walked(&mut self, p: RefId) {
        self.walk_source.resize(self.refs.len(), false);
        self.walk_source[p.index()] = true;
    }

    /// The plan the walk that made `p` found: `p`'s, unless a pass has
    /// changed it since.
    pub(in crate::compile) fn walked_plan(&self, p: RefId) -> RefPlan {
        self.walked_before
            .get(&p)
            .unwrap_or(&self.refs[p.index()])
            .clone()
    }

    /// A type mix at `node` (VALUES-1.4; ADR 0064, decision 4): warned where
    /// it is written, and planned as the missing value in its place.
    pub(in crate::compile) fn type_mix(&mut self, node: NodeId, message: &str) -> Source {
        self.warn(node, "doenet-w0203", message);
        Source::constant(crate::program::MISSING)
    }

    /// Reference `p`, replaced by one that names nothing: a type mix in
    /// math text, read as the missing value wherever it stands.
    pub(in crate::compile) fn mix_ref(&mut self, p: RefId, message: &str) -> RefId {
        let node = self.refs[p.index()].node;
        self.warn(node, "doenet-w0203", message);
        self.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Nothing],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Written,
            node,
        })
    }

    /// Reference `p` to a component's `hide` (`$n.hide`) as 1 or 0, where a
    /// number or a condition counts it: a `hide` not given is false, not
    /// the missing value its cell holds. None for any other reference.
    pub(in crate::compile) fn own_hide_as_number(&mut self, p: RefId) -> Option<RefId> {
        let plan = &self.refs[p.index()];
        let prop = plan.prop?;
        if plan.then.is_some()
            || !plan.entries.is_empty()
            || RefProp::named(prop.of, "hide")? != prop
        {
            return None;
        }
        let own = RefProp::named(prop.of, crate::components::derived::OWN_HIDE)?;
        // Copied only here: every number's references are asked.
        let mut plan = plan.clone();
        plan.prop = Some(own);
        Some(self.push_ref(plan))
    }

    /// Plan `p`, to change: a prop named on it after it was planned.
    pub(in crate::compile) fn ref_mut(&mut self, p: RefId) -> &mut RefPlan {
        if self.walk_source.get(p.index()).copied().unwrap_or(false)
            && !self.walked_before.contains_key(&p)
        {
            self.walked_before.insert(p, self.refs[p.index()].clone());
        }
        &mut self.refs[p.index()]
    }

    /// Forgets every walk: what outlining settled since changed a type a
    /// path was walked through (a repeat's item typed as the component
    /// it stands for), so each reference is walked again.
    pub(in crate::compile) fn forget_walks(&mut self) {
        if let Some(w) = &mut self.walks {
            w.clear();
            self.walk_source.clear();
            self.walked_before.clear();
        }
    }

    /// Drops the plans made since the arena held `n`: what an attempt
    /// planned before it found a copy's clones unmade (`with_clones`).
    pub(in crate::compile) fn truncate_refs(&mut self, n: usize) {
        self.refs.truncate(n);
        self.literal_indices.retain(|(_, p)| p.index() < n);
        // The cache names plans by id, which the dropped ones' successors
        // will reuse: walk again what was walked. (Only outlining
        // truncates, before the cache exists.)
        if let Some(w) = &mut self.walks {
            w.clear();
            self.walk_source.clear();
            self.walked_before.clear();
        }
    }

    /// How plan `p` is shown in an error, spelled from `dast`.
    pub(in crate::compile) fn ref_display(&self, dast: &Dast, p: RefId) -> String {
        display_of(dast, &self.refs[p.index()])
    }

    /// Prop `name` (a DAST string) of type `ty`, found once per type and
    /// spelling: a reference reads it with no name to compare.
    pub(in crate::compile) fn prop_sel(
        &mut self,
        dast: &Dast,
        ty: ComponentType,
        name: StrId,
    ) -> Option<PropSel> {
        let i = name.index();
        if let Some(Some((of, sel))) = self.prop_sels.get(i)
            && *of == ty
        {
            return *sel;
        }
        let sel = ty.named_prop(dast.strings.get(name));
        if self.prop_sels.len() <= i {
            self.prop_sels.resize(dast.strings.len().max(i + 1), None);
        }
        self.prop_sels[i] = Some((ty, sel));
        sel
    }

    /// How a math read with `opts` reads a text in it (#4049), as text.
    pub(in crate::compile) fn text_read(
        &mut self,
        dast: &Dast,
        opts: &crate::sym::ParseOpts,
    ) -> TextRead {
        TextRead {
            latex: false,
            no_split: opts.no_split,
            scientific: opts.scientific,
            functions: (opts.function_symbols.as_ref())
                .map(|words| self.intern_literal(dast, &words.join(" "))),
        }
    }

    /// The canonical string id of `text`: the DAST's if it has one, else
    /// from `extra_strings`. Equal text has equal ids.
    pub(in crate::compile) fn intern_literal(&mut self, dast: &Dast, text: &str) -> StrId {
        let ids = self.string_ids.get_or_insert_with(|| {
            let mut ids = HashMap::default();
            for i in StrId::below(dast.strings.len()).rev() {
                ids.insert(dast.strings.get(i).to_string(), i);
            }
            ids
        });
        if let Some(&id) = ids.get(text) {
            return id;
        }
        let id = StrId::from_index(dast.strings.len() + self.extra_strings.len());
        self.extra_strings.push(text.to_string());
        ids.insert(text.to_string(), id);
        id
    }

    /// A warning about the element at `node`, which the compile reports.
    pub(in crate::compile) fn warn(
        &mut self,
        node: NodeId,
        code: &'static str,
        message: &str,
    ) -> Warned {
        self.warn_with(node, code, message, Vec::new())
    }

    /// A warning about the element at `node`, reported as a warning
    /// whatever its code: one the current core reports as an info in one
    /// place and as a warning in another (`doenet-i0058`), with the values
    /// that fill the coded message's blanks.
    pub(in crate::compile) fn warn_as_warning_with(
        &mut self,
        node: NodeId,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Values,
    ) {
        let mut d = Diagnostic::warning(code, at_written(node), message.into());
        d.args = crate::diagnostics::texts(args);
        if !self
            .warnings
            .iter()
            .any(|w| w.node == d.node && w.code == d.code && w.message == d.message)
        {
            self.warnings.push(d);
        }
    }

    /// A diagnostic at attribute `attr` of the element at `node`, which a
    /// viewer marks (DIAGNOSTICS-2.3): a warning, or an error for a code of
    /// the current core's errors (`doenet-e…`), as [`Self::warn`].
    pub(in crate::compile) fn warn_at_attr(
        &mut self,
        node: NodeId,
        attr: &str,
        code: &'static str,
        message: &str,
    ) {
        self.warn(node, code, message);
        if let Some(d) = self
            .warnings
            .iter_mut()
            .rev()
            .find(|w| w.node == at_written(node) && w.code == code && w.message == message)
        {
            d.attribute = Some(attr.to_string());
        }
    }

    /// [`Self::warn_at_attr`], with the values that fill the coded
    /// message's blanks.
    pub(in crate::compile) fn warn_at_attr_with(
        &mut self,
        node: NodeId,
        attr: &str,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Values,
    ) {
        self.warn_with(node, code, message, args);
        if let Some(d) = self
            .warnings
            .iter_mut()
            .rev()
            .find(|w| w.node == at_written(node) && w.code == code && w.message == message)
        {
            d.attribute = Some(attr.to_string());
        }
    }

    /// An info about the element at `node`, whatever its code: one the
    /// current core reports as a warning where the DoenetML decides it,
    /// and an info at load where a reader may (DIAGNOSTICS-2.9), with the
    /// values that fill the coded message's blanks.
    pub(in crate::compile) fn info_with(
        &mut self,
        node: NodeId,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Values,
    ) {
        let mut d = Diagnostic::info(code, at_written(node), message.into());
        d.args = crate::diagnostics::texts(args);
        if !self
            .warnings
            .iter()
            .any(|w| w.node == d.node && w.code == d.code && w.message == d.message)
        {
            self.warnings.push(d);
        }
    }

    /// [`Self::warn`], with the values that fill the coded message's
    /// blanks.
    pub(in crate::compile) fn warn_with(
        &mut self,
        node: NodeId,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Values,
    ) -> Warned {
        self.warn_with_args(node, code, message, crate::diagnostics::texts(args))
    }

    /// [`Self::warn_with`], with values that may be lists, which the
    /// caller joins in its own language (CORE-REQUESTS row 94).
    pub(in crate::compile) fn warn_with_args(
        &mut self,
        node: NodeId,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Args,
    ) -> Warned {
        // A node planned twice (an extend's attribute, read again by its
        // planner) warns once.
        // A code of the current core's infos (`doenet-i…`) is reported as
        // one (an angle between three lines, ADR 0080), and one of its
        // errors (`doenet-e…`) as an error.
        let mut d = if code.starts_with("doenet-i") {
            Diagnostic::info(code, at_written(node), message.into())
        } else if code.starts_with("doenet-e") {
            // A code of the current core's errors (`doenet-e…`): a mistake
            // the DoenetML proves in an element built all the same (D75; a
            // circuit pretzel's first problem a distractor).
            Diagnostic {
                kind: crate::diagnostics::Kind::Error,
                ..Diagnostic::warning(code, at_written(node), message.into())
            }
        } else {
            Diagnostic::warning(code, at_written(node), message.into())
        };
        d.args = args;
        if !self
            .warnings
            .iter()
            .any(|w| w.node == d.node && w.code == d.code && w.message == d.message)
        {
            self.warnings.push(d);
        }
        Warned::raised()
    }

    /// [`Self::warn_with`], about attribute `attr` of the element at
    /// `node`: a viewer marks the attribute, not the element.
    pub(in crate::compile) fn warn_at_attribute(
        &mut self,
        node: NodeId,
        attr: &str,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Values,
    ) -> Warned {
        self.warn_at_attribute_args(node, attr, code, message, crate::diagnostics::texts(args))
    }

    /// [`Self::warn_at_attribute`], with arguments that may be lists.
    pub(in crate::compile) fn warn_at_attribute_args(
        &mut self,
        node: NodeId,
        attr: &str,
        code: &'static str,
        message: &str,
        args: crate::diagnostics::Args,
    ) -> Warned {
        let mut d = Diagnostic::warning(code, at_written(node), message.into());
        d.args = args;
        d.attribute = Some(attr.to_string());
        if !self.warnings.iter().any(|w| {
            w.node == d.node
                && w.code == d.code
                && w.message == d.message
                && w.attribute == d.attribute
        }) {
            self.warnings.push(d);
        }
        Warned::raised()
    }

    /// A finding made whole (an accessibility one), reported once.
    pub(in crate::compile) fn report(&mut self, d: Diagnostic) {
        if !self.warnings.iter().any(|w| {
            w.node == d.node && w.code == d.code && w.message == d.message && w.kind == d.kind
        }) {
            self.warnings.push(d);
        }
    }

    /// [`Self::error_at`], about attribute `attr` of the element at `node`:
    /// a viewer marks the attribute, not the element.
    pub(in crate::compile) fn error_at_attribute(
        &mut self,
        node: NodeId,
        attr: &str,
        error: &Error,
    ) {
        let mut d = Diagnostic::error(at_written(node), error);
        d.attribute = Some(attr.to_string());
        if !self.warnings.iter().any(|w| {
            w.node == d.node
                && w.code == d.code
                && w.message == d.message
                && w.attribute == d.attribute
        }) {
            self.warnings.push(d);
        }
    }

    /// An error about `node` that boxes nothing: what it names is built
    /// all the same, holding the blank where the cause is (DIAGNOSTICS-2.5), and
    /// its box is shown where the document places it (DIAGNOSTICS-1.2). Reported
    /// once per node and message; a warning of the same words is another.
    pub(in crate::compile) fn error_at(&mut self, node: NodeId, error: &Error) {
        let d = Diagnostic::error(at_written(node), error);
        if !self.warnings.iter().any(|w| {
            w.node == d.node && w.code == d.code && w.message == d.message && w.kind == d.kind
        }) {
            self.warnings.push(d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(hops: u32) -> RefPlan {
        RefPlan {
            then: None,
            hops,
            steps: vec![Step::Nothing],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Written,
            node: NodeId::NONE,
        }
    }

    /// A walk's result stays what was walked when a pass changes the
    /// first use's plan in place: a later use gets the plan as walked.
    #[test]
    fn walked_plan_survives_a_change_in_place() {
        let mut ar = Arenas::default();
        ar.freeze_walks();
        let p = ar.push_ref(plan(1));
        ar.mark_walked(p);
        assert_eq!(ar.walked_plan(p).hops, 1);
        ar.ref_mut(p).hops = 7;
        ar.ref_mut(p).hops = 8;
        assert_eq!(ar.refs[p.index()].hops, 8);
        assert_eq!(ar.walked_plan(p).hops, 1);
        // A plan no walk made is not kept.
        let q = ar.push_ref(plan(2));
        ar.ref_mut(q).hops = 3;
        assert!(!ar.walked_before.contains_key(&q));
    }
}

/// The style a 0 in a `styleNumber` gives way to (`style_reads`): a
/// number as written, or a referent's, read once it is planned.
#[derive(Clone, Copy, Debug)]
pub(in crate::compile) enum StyleFallback {
    Value(f64),
    Of(RefId),
}
