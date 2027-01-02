//! What outlining hands on: what it settled, which every later stage
//! reads and none changes ([`Settled`]), and the work it found for them
//! ([`Outline`]).

use crate::compile::*;

/// What outlining hands to the stages after it: the work it found for
/// them, in the order the walk made it.
#[derive(Default)]
pub(in crate::compile) struct Outline {
    /// Every element to plan.
    pub(in crate::compile) to_plan: Vec<(TemplateId, ElemId)>,
    /// Every `$ref` child to plan.
    pub(in crate::compile) macros: Vec<(TemplateId, RefChildId)>,
    /// Each `<math>`'s text, tokenized where its type was settled.
    pub(in crate::compile) math_texts: Vec<((TemplateId, ElemId), Result<MathText>)>,
    /// Every read outlining recorded: a container copy's of its referent's
    /// type, and each clone's of its original.
    pub(in crate::compile) reads: Vec<Read>,
    /// What each container copy's clones were cloned from (ADR 0056).
    pub(in crate::compile) clones: Clones,
}

/// What container copies' clones were cloned from: what planning reads to
/// plan a clone of a copy (ADR 0056) as its original, its references into
/// the copied part naming the clones.
#[derive(Default)]
pub(in crate::compile) struct Clones {
    /// Each clone, by (template, clone): the element it was cloned from,
    /// with its template, and the container copy it belongs to.
    pub(in crate::compile) of: HashMap<(TemplateId, ElemId), ((TemplateId, ElemId), ElemId)>,
    /// Each container copy's clones, by (template, copy).
    pub(in crate::compile) maps: HashMap<(TemplateId, ElemId), CopyMap>,
    /// Each `$ref` child of a clone, by (template, child), made anew where
    /// the clone is a copy's or sits in another template than its
    /// original: the child it was cloned from, with its template, and the
    /// container copy it belongs to.
    pub(in crate::compile) ref_children:
        HashMap<(TemplateId, RefChildId), ((TemplateId, RefChildId), ElemId)>,
    /// Of those, each cloned from an extend, which holds its referent's
    /// child itself: the extends between that child and the clone, the one
    /// nearest the clone first.
    pub(in crate::compile) ref_children_through: HashMap<(TemplateId, RefChildId), Vec<ElemId>>,
    /// `$ref` children of a linked extend's clones that read a part of
    /// the extend's referent by its name (`$s.title` in section `s`): they
    /// see the extend's, through the linked copies' maps as well
    /// (REFERENCES-1.8, #3163).
    pub(in crate::compile) root_parts: crate::fx::HashSet<(TemplateId, RefChildId)>,
    /// Each repeat rebuilt in a copied container in place of a clone of
    /// it (COPIES-1.10), by (template, element): the container copy it
    /// belongs to.
    pub(in crate::compile) rebuilt: HashMap<(TemplateId, ElemId), ElemId>,
    /// Each row of a repeat rebuilt for an extend, linked to its
    /// counterpart in the source's iteration (`link_rows`), by (template,
    /// row): that counterpart, with its template. An answer's made
    /// children are linked through it too (#3015).
    pub(in crate::compile) linked: HashMap<(TemplateId, ElemId), (TemplateId, ElemId)>,
    /// Each row of a repeat rebuilt in a container a `copyWithState`
    /// copies, planned as written, by (template, row): the reference to
    /// its counterpart in the source's iteration, whose state and draws
    /// it starts from (COPIES-1.3, #4433).
    pub(in crate::compile) seeded: HashMap<(TemplateId, ElemId), RefId>,
}

/// One container copy's clones.
#[derive(Default, Clone)]
pub(in crate::compile) struct CopyMap {
    /// The template its referent sits in.
    pub(in crate::compile) from: TemplateId,
    /// The template the copy sits in, its clones'.
    pub(in crate::compile) to: TemplateId,
    /// Where that is another template than the copy's: the copy's
    /// `extend`, the path from the copy's template that reaches it.
    pub(in crate::compile) path: Option<RefId>,
    /// Whether the copy is unlinked (`copy`, `copyWithState`).
    pub(in crate::compile) unlinked: bool,
    /// The element each clone was cloned from, to the clone. The copy's
    /// referent maps to the copy.
    pub(in crate::compile) elems: HashMap<ElemId, ElemId>,
    /// For a component made in each case of a copied container's extend of
    /// a conditional's name, that container's own map: what the original
    /// reads of the copied part, outside its case, the clone reads of the
    /// copy's.
    pub(in crate::compile) around: Option<Box<CopyMap>>,
}

impl Clones {
    /// What clone `e` of template `t` was cloned from, followed to the
    /// element written in the source, with its template, and the maps of
    /// the copies on the way, the one nearest that element first. `None`
    /// for an element no copy cloned.
    pub(in crate::compile) fn origin(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<((TemplateId, ElemId), Vec<&CopyMap>)> {
        let mut maps = Vec::new();
        let mut at = (t, e);
        while let Some(&(from, root)) = self.of.get(&at) {
            maps.push(&self.maps[&(at.0, root)]);
            at = from;
        }
        maps.reverse();
        (at != (t, e)).then_some((at, maps))
    }

    /// [`Self::origin`] of a `$ref` child.
    pub(in crate::compile) fn ref_child_origin(
        &self,
        t: TemplateId,
        id: RefChildId,
    ) -> Option<((TemplateId, RefChildId), Vec<&CopyMap>)> {
        let mut maps = Vec::new();
        let mut at = (t, id);
        while let Some(&(from, root)) = self.ref_children.get(&at) {
            maps.push(&self.maps[&(at.0, root)]);
            for &extend in self.ref_children_through.get(&at).into_iter().flatten() {
                maps.extend(self.maps.get(&(from.0, extend)));
            }
            at = from;
        }
        maps.reverse();
        (at != (t, id)).then_some((at, maps))
    }
}

/// A property read after a choice that each branch's one component gives in
/// its own way, or that some lack (LISTS-2.4, #4514). Each branch has an
/// element made for it, which extends the property of the branch's
/// component, or nothing where that component lacks it. They carry one
/// name, a `.` before the property's, which no author can write, so a
/// reference reads them as an interface name the branches declare.
pub(in crate::compile) struct BranchProp {
    /// The name the elements carry.
    pub(in crate::compile) id: NameId,
    /// The tag of the first branch's component that lacks the property,
    /// where one does: a warning at each reference that reads it.
    pub(in crate::compile) lacked: Option<Box<str>>,
}

/// The lists made in the branches of a choice for a name that is a list in
/// one and a sort, or a group of one of these, in another.
#[derive(Debug, Clone, Copy)]
pub(in crate::compile) struct OrderedList {
    /// The name of the list in each branch.
    pub(in crate::compile) list: NameId,
    /// Whether a branch names a sort or a shuffle, so that only the lists
    /// are of one type.
    pub(in crate::compile) of_sorts: bool,
    /// Whether each is one value, not a list: a group of a reference to one
    /// beside one.
    pub(in crate::compile) value: bool,
}

/// What an index after a name every case of a conditional declares reads
/// (`$cc.x[2]`, `$cc.x[$k].y`, `$cc[1]`), where each case's is a repeat or
/// a select of several (ADR 0143, decision 3, #4584): each case has an
/// element made for it, which extends what the index reads there, or
/// nothing where that case has no such entry. They carry one name, as
/// those of a [`BranchProp`] do.
pub(in crate::compile) struct BranchItem {
    /// The interface path the index follows, empty for the conditional's.
    pub(in crate::compile) path: Box<[NameId]>,
    /// The index, as read from a case.
    pub(in crate::compile) index: IndexPlan,
    /// Whether what it reads in every case is a group, which each element
    /// made stands for the one component of.
    pub(in crate::compile) of_groups: bool,
    /// The names after the index, a `.` before each.
    pub(in crate::compile) rest: Box<str>,
    /// The name the elements carry.
    pub(in crate::compile) id: NameId,
}

/// What outlining settles that the stages after it read and never change,
/// beside what it settles of each element in the templates.
/// A reference in a `<when>` where it is read: its template, the scope
/// it resolves from and its macro node. A copied award reads its source's
/// `<when>` under a scope of its own, the copy, so each answer holding the
/// when, written or copied, maps the same `$mi` to its own response
/// (ADR 0130).
pub(in crate::compile) type WhenRef = (TemplateId, ElemId, NodeId);

#[derive(Default)]
pub(in crate::compile) struct Settled {
    /// Outlining's part of every template: its elements' rows, its children
    /// and its `$ref` children, by [`TemplateId`].
    pub(in crate::compile) templates: Vec<Outlined>,
    /// Every choice as outlining made it, by [`ChoiceId`].
    pub(in crate::compile) choices: Vec<ChoiceDef>,
    /// The name table.
    pub(in crate::compile) names: NameTable,
    /// Each conditional, select or repeat outlined again from the DoenetML
    /// of the one it is made from (an extend, a copy, a bare reference), by
    /// (template, element): where that one is. A name in that DoenetML is
    /// read there, not where it is outlined again (REFERENCES-1.9).
    pub(in crate::compile) outlined_from: HashMap<(TemplateId, ElemId), (TemplateId, ElemId)>,
    /// The same for what its attributes name, which are read from the scope
    /// it stands in: by (template, scope, the element whose DoenetML it is
    /// outlined from).
    pub(in crate::compile) attrs_outlined_from:
        HashMap<(TemplateId, ElemId, NodeId), (TemplateId, ElemId)>,
    /// By (choice, property), a property references read after the choice
    /// whose branches' components are of different types (`$cc.x`, #4514).
    pub(in crate::compile) branch_props: HashMap<(ChoiceId, Box<str>), BranchProp>,
    /// By conditional whose cases each hold a math or a text, not all one
    /// type, read bare in a math: the name of the math made in each case,
    /// which the math reads through it (CHOICES-1.8, #5017).
    pub(in crate::compile) case_maths: HashMap<ChoiceId, NameId>,
    /// What a wrapper holds that isn't counted among its components
    /// (LISTS-2.4, #5009): what holds nothing, and what is in error beside
    /// another. A setup, never drawn, is told by its type.
    pub(in crate::compile) uncounted: crate::compile::uncounted::Uncounted,
    /// The elements made where a reference among those stood (`$e` of an
    /// empty group), which have no node.
    pub(in crate::compile) uncounted_refs: HashSet<(TemplateId, ElemId)>,
    /// By conditional one of whose cases holds nothing, or only what is in
    /// error, and each other one component, of types that join: the name of
    /// the component made in each case for a tag made from the conditional,
    /// a blank in that one (LISTS-2.4, #5009).
    pub(in crate::compile) case_ones: HashMap<ChoiceId, NameId>,
    /// By choice whose text what holds it reads (a `<p>`'s `text`, a
    /// `<choice>`'s), the name of the text made in each case or option: its
    /// content as it shows (CHOICES-1.3).
    pub(in crate::compile) case_texts: HashMap<ChoiceId, NameId>,
    /// Those texts.
    pub(in crate::compile) case_text_elems: HashSet<(TemplateId, ElemId)>,
    /// The conditionals whose cases each hold words alone, a text made of
    /// each (CHOICES-1.8, #5628): a condition compares them with a number
    /// or a math as a math, by [`Self::case_maths`].
    pub(in crate::compile) word_cases: crate::fx::HashSet<ChoiceId>,
    /// By conditional, what an index into a collection every case declares
    /// reads (`$cc.x[2]`, #4584).
    pub(in crate::compile) branch_items: HashMap<ChoiceId, Vec<BranchItem>>,
    /// By (choice, interface path), the name of the element made in each
    /// branch for a path that goes through a choice in some branch
    /// (`$cc.dd.w`, CHOICES-1.5).
    pub(in crate::compile) inner_names: HashMap<(ChoiceId, Box<[NameId]>), NameId>,
    /// By (choice, interface path), the name of the list made in each
    /// branch of the collection the path names there, which a list reading
    /// it whole reads (`<list extend="$cc.x"/>`, LISTS-1.8, #3840).
    pub(in crate::compile) case_lists: HashMap<(ChoiceId, Box<[NameId]>), NameId>,
    /// By (choice, name), the name of the list made in each branch where
    /// the name is a list in one and a sort, a shuffle or a group of one of
    /// these in another: what references through it read (ADR 0143).
    pub(in crate::compile) ordered_lists: HashMap<(ChoiceId, NameId), OrderedList>,
    /// The elements made for them, and for the values of an iteration a
    /// group extends by a cell (`$r[$k]`, #3811), each planned as one
    /// written with `extend` is.
    pub(in crate::compile) branch_prop_elems: HashSet<(TemplateId, ElemId)>,
    /// By (template, element), a component read as its text (a `<label>`)
    /// whose children a module's attribute writes (ADR 0117): the scope
    /// they are read in.
    pub(in crate::compile) given_children: HashMap<(TemplateId, ElemId), ElemId>,
    /// Whether every answer's children are outlined, the responses it
    /// records among them: before, a reference to an answer's one
    /// response can't yet tell whether it is the answer's own.
    pub(in crate::compile) answers_outlined: bool,
    /// By (template, award), the award an award copy in an answer is
    /// made from (`<award copy="$aw"/>`), in the same template: its
    /// children type the answer as the written-out award's would (#3705).
    pub(in crate::compile) award_sources: HashMap<(TemplateId, ElemId), ElemId>,
    /// By (template, adder), the reference an adder (a `<callAction
    /// actionName="addChildren">` whose target is known) has to the count
    /// of the children its target's `_addedChildren` holds (ADR 0138),
    /// where a path of names reaches it, and its digit, which the log
    /// names it by. None for a copy of one without its target, whose
    /// children name what is copied with them and can't be read from
    /// there: it does nothing.
    pub(in crate::compile) added: HashMap<(TemplateId, ElemId), Option<Adds>>,
    /// By (template, element), what an `_addedChildren` is (ADR 0138, as
    /// amended): a target's, or one gate of its iteration; and by
    /// (template, `ROOT_SCOPE`), what an iteration of one holds.
    pub(in crate::compile) added_parts: HashMap<(TemplateId, ElemId), AddedPart>,
    /// By (template, list), the node of the list of its own pieces a bare
    /// `copy` copies, which outlining settled as a list of its own of those
    /// pieces, its `extend` dropped (#4106).
    pub(in crate::compile) copied_lists: HashMap<(TemplateId, ElemId), NodeId>,
    /// By (template, list), the reference of a bare `copy` of a list whose
    /// content is its own text and that is over a value, or of a list
    /// input: outlining settled it as a list of its own, holding what that
    /// loads with (COPIES-1.1), its `extend` dropped.
    pub(in crate::compile) held_copies: HashMap<(TemplateId, ElemId), RefId>,
    /// By (template, list), the reference of an extend of a list over a
    /// value, or of the list an extended container holds of one, to that
    /// list: outlining settled it as a list over that one's value
    /// (COPIES-1.1, #5602), its `extend` dropped.
    pub(in crate::compile) linked_lists: HashMap<(TemplateId, ElemId), RefId>,
    /// How many each collect of points gathers, by (template, collect),
    /// where its source alone says ([`SourceReader::gathered_count`],
    /// #3847): counted once every element is outlined.
    pub(in crate::compile) gathered: HashMap<(TemplateId, ElemId), usize>,
    /// The lists each collect of lists gathers, by (template, collect),
    /// where its source alone says
    /// ([`SourceReader::gathered_members`]): how many entries one has
    /// (`$c[2]`) is its own list's.
    pub(in crate::compile) gathered_lists: HashMap<(TemplateId, ElemId), Vec<(TemplateId, ElemId)>>,
    /// What the entries of each sort, shuffle or tally's `categories` are,
    /// by (template, element), where its record alone doesn't tell: a
    /// reference among its operands, or an extend of another. Found once
    /// every element is outlined.
    pub(in crate::compile) order_kinds: HashMap<(TemplateId, ElemId), crate::compile::ValueKind>,
    /// The references in an answer's whens, by [`WhenRef`].
    pub(in crate::compile) when_refs: HashMap<WhenRef, RefId>,
    /// Per element reached through a reference, and whether a value a
    /// repeat or a sequence gives was left unfollowed, whether what it
    /// holds reads an input by any chain of references
    /// ([`SourceReader::reads_an_input`](crate::compile::read::SourceReader::reads_an_input)).
    /// Filled while planning, once names are final: a chain of n elements,
    /// each reading the one before (`x="$q.x + 1"`), is walked once, not
    /// once per element (DIAGNOSTICS-2.9). A cache.
    pub(in crate::compile) input_reads:
        std::cell::RefCell<HashMap<(TemplateId, ElemId, InputWalk), bool>>,
    /// The names an input's `bindValueTo` names whole (`bindValueTo="$n"`):
    /// what they name a reader sets through the input (DIAGNOSTICS-2.9).
    /// Found the first time it is asked. A cache.
    pub(in crate::compile) bound_by_input:
        std::cell::OnceCell<crate::fx::HashSet<crate::dast::StrId>>,
    /// Each `$mi` in an answer's `<when>` that names an input, with the
    /// answer's `response` for that input, which it stands for.
    pub(in crate::compile) submitted: HashMap<WhenRef, ElemId>,
    /// By (template, answer), the `response` outlining made for each input
    /// its whens read.
    pub(in crate::compile) answer_responses: HashMap<(TemplateId, ElemId), Vec<(InputKey, ElemId)>>,
    /// By (body template, input), the `response` made for an input in a
    /// `<repeat>` inside an answer, one per iteration, in that template,
    /// with the answer that owns it (ANSWERS-1.2).
    pub(in crate::compile) iteration_responses:
        HashMap<(TemplateId, ElemId), (ElemId, (TemplateId, ElemId))>,
    /// By (template, answer), each `<repeat>` written in one of its
    /// `<considerAsResponses>` (#3680): the repeat, its body template, and
    /// each reference its body makes with the `response` made for it in
    /// that template, a response per iteration.
    pub(in crate::compile) considered_repeats: HashMap<(TemplateId, ElemId), Vec<ConsideredRepeat>>,
    /// By (template, response), the references to the entries of a list
    /// of texts marked isResponse that the response records, one entry
    /// each (#3668).
    pub(in crate::compile) entry_responses: HashMap<(TemplateId, ElemId), Vec<RefId>>,
    /// By (template, list), the references to the places of a
    /// spreadsheet read as points that a `<list extend="$s.pointsInCells">`
    /// holds, an entry each, row by row (#5253).
    pub(in crate::compile) grid_point_lists: HashMap<(TemplateId, ElemId), Vec<RefId>>,
    /// Of those of the row or column an index a value gives names, the
    /// reference to how many places it has, which names nothing while the
    /// index names none (#2970).
    pub(in crate::compile) grid_line_lengths: HashMap<(TemplateId, ElemId), RefId>,
    /// By (template, answer), each `<collect isResponse>` in its whens
    /// (#3668): one response of what it collects, counted as a response
    /// per component it collects.
    pub(in crate::compile) collect_responses: HashMap<(TemplateId, ElemId), Vec<ElemId>>,
    /// The answers, by (template, answer), whose responses are of more than
    /// one type in places known only as the document runs (TYPES-2.3,
    /// #3680): a `<conditionalContent>` with no else among its considered
    /// responses, beside one of another type. A reference that reads them
    /// all is `doenet-e0091`.
    pub(in crate::compile) undecided_responses: HashMap<(TemplateId, ElemId), ()>,
    /// By (template, answer), the inputs outside it that name it with
    /// `forAnswer` (ADR 0094), in document order, each with a reference to
    /// it from the answer: its inputs, a response each.
    pub(in crate::compile) for_answer: HashMap<(TemplateId, ElemId), Vec<(InputKey, RefId)>>,
    /// By (template, answer), the inputs outside it that name it with
    /// `forAnswer` and record a value at a submission (a `<parsons>`,
    /// #5244), in document order: a value response each.
    pub(in crate::compile) for_answer_recorders: HashMap<(TemplateId, ElemId), Vec<ElemId>>,
    /// By (template, answer), what the references among its content and
    /// its awards' content give, when they agree on a text or a boolean
    /// and nothing else decides its type: its typed content then does
    /// (ANSWERS-1.3).
    pub(in crate::compile) answer_ref_kind: HashMap<(TemplateId, ElemId), ValueKind>,
    /// By (template, answer), the `response` outlining made for each value
    /// that is no input it records at submit (ADR 0098): one its awards'
    /// `referencesAreResponses` or its `<considerAsResponses>` names, or,
    /// where it has no response else, one its whens read. Each with the
    /// reference that reads the live value.
    pub(in crate::compile) value_responses: HashMap<(TemplateId, ElemId), Vec<(RefId, ElemId)>>,
    /// The references an award's `referencesAreResponses` names that a
    /// `<list>` in its when holds alone (`<list>$r</list>`): the list is
    /// the response, one value of its entries (#3668).
    pub(in crate::compile) responses_as_lists: HashSet<NodeId>,
    /// The references in whens that stand for a value's response (ADR
    /// 0098): the response's own value, whatever prop they name.
    pub(in crate::compile) value_reads: HashSet<WhenRef>,
    /// The type an iteration's item is held as, where the list its repeat
    /// goes over holds it as another than its own (a rectangle as a
    /// polygon, TYPES-2.1, #4719): it has that type's props only.
    pub(in crate::compile) item_held_as: HashMap<(TemplateId, ElemId), ComponentType>,
    /// The name of a component marked `isResponse` that is made from one
    /// reference, by that reference (`<math isResponse name="k"
    /// extend="$m"/>`): what a host is told it recorded.
    pub(in crate::compile) marked_names: HashMap<NodeId, StrId>,
    /// The same, of one made from an input: by the answer and the input's
    /// key.
    pub(in crate::compile) marked_inputs: HashMap<(TemplateId, ElemId, (u32, ElemId)), StrId>,
    /// The references in a text answer's whens that name its input: each
    /// stands for the answer's submitted text (ADR 0067), with the answer.
    pub(in crate::compile) text_reads: HashMap<WhenRef, ElemId>,
    /// Each reference written in an element's attribute, with the
    /// element's node: an attribute resolves as if it were written in a
    /// child of its tag (NAMES-2.1).
    pub(in crate::compile) attr_owner: HashMap<NodeId, NodeId>,
    /// Each reference written deeper in an element's attribute, in an
    /// index, an evaluation or a condition, and each element there, with
    /// the node of the element the attribute is on (NAMES-2.1).
    pub(in crate::compile) attr_within: HashMap<NodeId, NodeId>,
    /// The `<label>` children that are content, not presentation: written
    /// in an element whose type joins its children's text and has no
    /// label of its own (a `<text>`'s, CORE-REQUESTS row 122).
    pub(in crate::compile) content_labels: crate::fx::HashSet<NodeId>,
    /// The references to a `<description>` (`$d`), told from the source:
    /// one name, no index or prop, every element of that name a
    /// `<description>` (#4134). Each describes where it is written, as
    /// `<description extend="$d"/>` would.
    pub(in crate::compile) description_refs: crate::fx::HashSet<NodeId>,
    /// The children an element leaves out, made but no content of it: a
    /// point in a `<number>`, with a warning, and an unknown tag in one
    /// that reads members or is drawn in a graph, boxed.
    pub(in crate::compile) left_out: crate::fx::HashSet<NodeId>,
    /// By (template, node), the element outlining made of the node.
    pub(in crate::compile) elem_at: HashMap<(TemplateId, NodeId), ElemId>,
    /// By (template, first node of the index), the hidden `<number>`
    /// outlining made of an index that is an expression (`$l[round($s+3)]`,
    /// CORE-REQUESTS row 134): the index reads its value, rounded.
    pub(in crate::compile) index_exprs: HashMap<(TemplateId, NodeId), ElemId>,
    /// By (template, scope, reference), the hidden component of the list
    /// entry whose property the reference reads (`$l[2].matrixSize`,
    /// #4378), and the place of the indexed name in its path.
    pub(in crate::compile) entry_rows: HashMap<(TemplateId, ElemId, NodeId), (ElemId, usize)>,
    /// The maths written as a pair that an input or an update may make a
    /// tuple of another number of entries (#3444).
    pub(in crate::compile) rewritten_maths: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// By an unlinked container copy: the element written in the source
    /// whose DoenetML its content is read from, through the extends and
    /// copies its referent is made by. A name that DoenetML writes and
    /// the copy doesn't hold is read from there (#4953).
    pub(in crate::compile) copy_written_from: HashMap<(TemplateId, ElemId), (TemplateId, ElemId)>,
    /// By the body template of a copy of a repeat: the iteration names
    /// each of what it is written in sees ([`CopyNames`]).
    pub(in crate::compile) copy_names: HashMap<TemplateId, CopyNames>,
    /// By the hidden `<number>` of an expression index, the index's
    /// nodes: its content.
    pub(in crate::compile) index_expr_nodes: HashMap<(TemplateId, ElemId), Box<[NodeId]>>,
    /// Each `<list>` whose `extend` or `copy` names a repeat, with no
    /// content of its own: the reference is its content, as
    /// `<list>$r</list>` reads it (names.md, #3015), not a copy of the
    /// repeat.
    pub(in crate::compile) extend_as_content: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// Each `<list>` written as nothing but a `copy` or a `copyWithState`
    /// of a repeat, or of a list made from one: the copy of the repeat it
    /// holds, its one piece, so it shares nothing with the repeat (#5896).
    pub(in crate::compile) pasted_lists: HashMap<(TemplateId, ElemId), ElemId>,
    /// Each copy written with a `type` other than its source's, with the
    /// source: read from that one's DoenetML as its own type (COPIES-1.8,
    /// #4754).
    pub(in crate::compile) retyped_copies: HashMap<(TemplateId, ElemId), ElemId>,
    /// The reference each list of [`Self::extend_as_content`] that a plain
    /// extend or copy makes reads, whose own `hide` it takes where it
    /// writes none (INHERITANCE-2.4).
    pub(in crate::compile) content_extends: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// Each `copy` or `copyWithState` of a selection's or a sampler's one
    /// value, read as its content (CHOICES-1.8), with the reference: a
    /// copy holds what is picked when it is made, a seed of what reads it
    /// (COPIES-1.5, #4876).
    pub(in crate::compile) held_picks: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// Each element whose `extend` or `copy` names a group of one, read as
    /// its one component (ADR 0076 §5): the reference to the group, whose
    /// own `hide` hides it too (INHERITANCE-2.4).
    pub(in crate::compile) group_of_one_extends: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// Each `<collect>` written as a copy or an extend of another, with no
    /// `componentType` of its own (#4755): the reference to the collect it
    /// collects as, gathering from what that one's `from` names there.
    pub(in crate::compile) collect_copies: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// Each answer in an unlinked copy of a container whose original there
    /// is an extend or a copy: that original, whose settings it has
    /// (COPIES-1.1), being made from what the original is made from.
    pub(in crate::compile) copied_extends:
        crate::fx::HashMap<(TemplateId, ElemId), (TemplateId, ElemId)>,
    /// Each `<sort>` or `<shuffle>` a list names whole whose operands are
    /// all points: its entries are points, two cells each.
    pub(in crate::compile) point_orders: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// Each container copy of a repeat's iteration (`<group
    /// extend="$r[2]"/>`, #3811), by (template, copy): its extend, which
    /// outlining clears once it has cloned the iteration's content, so a
    /// name after the copy that none of its clones has, its value or
    /// index, reads the iteration's.
    pub(in crate::compile) iteration_copies: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// Each repeat a copy rebuilt from one written in another repeat's
    /// iteration (`<group extend="$r[2]"/>` holding one, #3811), by its
    /// body template: its extend, planned from the template it is in. A
    /// name in the body is looked for in the iterations the extend goes
    /// through, where it is written, before what is around the copy.
    pub(in crate::compile) bodies_from_iterations: crate::fx::HashMap<TemplateId, RefId>,
    /// The same extends for the names in the source's attributes
    /// (`length="$v"`), by (template, name scope of the copy, the source's
    /// node); None where two copies there go through different iterations.
    pub(in crate::compile) attrs_from_iterations:
        crate::fx::HashMap<(TemplateId, ElemId, NodeId), Option<RefId>>,
    /// The extends of a value a conditional's cases or a select's options
    /// each declare, made case by case (`Outlining::find_extends_in_cases`,
    /// #5776): each a choice that stands for the component it shows.
    pub(in crate::compile) case_extends: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// The copies that write children, each holding what each case or option
    /// it names holds beside them (#5918).
    pub(in crate::compile) holds_contents: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// Of the copies that hold what each case or option holds
    /// ([`Self::holds_contents`]), the attributes the components there write
    /// differently, or by a reference, each a reference to that attribute of
    /// the one shown (#5918).
    pub(in crate::compile) attrs_of_cases:
        crate::fx::HashMap<(TemplateId, ElemId), Vec<(String, RefId)>>,
    /// The references of [`Self::attrs_of_cases`] to an attribute that a
    /// case or an option gives by a reference.
    pub(in crate::compile) attrs_by_reference: crate::fx::HashSet<RefId>,
    /// The tags made of a container a conditional's cases or a select's
    /// options each hold (`<table extend="$s.t"/>`), each a group around
    /// the choice that stands for it, by that choice (#5918).
    pub(in crate::compile) stand_ins: crate::fx::HashMap<(TemplateId, ElemId), ElemId>,
    /// Container copies of a pick of a select (`<p extend="$s"/>`), made of
    /// clones of what the option holds, by the reference to the pick: hidden
    /// with the select when it names the select whole (INHERITANCE-2.4).
    pub(in crate::compile) pick_copies: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// Every place that wants another place's type, resolved by the
    /// dependency graph once outlining is done (ADR 0076 §4).
    pub(in crate::compile) same_as:
        HashMap<crate::compile::read::same_as::Node, crate::compile::read::same_as::Resolved>,
    /// By body template, the record a `<repeat for>`'s item stands for
    /// when `for` names a repeat whose iterations each hold several
    /// components (CHOICES-1.5): a name after the item (`$d.P`) names
    /// that component of the iteration.
    pub(in crate::compile) records: HashMap<TemplateId, Record>,
    /// By body template, the items a `<repeat for>` of several references
    /// goes over when they hold several components each (CHOICES-1.5): a
    /// name after its item (`$d.P`) is checked against every one.
    pub(in crate::compile) record_sets: HashMap<TemplateId, RecordSet>,
    /// The names of the document's selects: a reference whose path ends in
    /// none of them names no select, and isn't resolved to see (`$a.value`
    /// is most of them).
    pub(in crate::compile) select_names: crate::fx::HashSet<Box<str>>,
    /// By a `<select>` whose count only the check knows, the repeat over its
    /// picks outlining made beside it, which a list reads for it (#4531).
    pub(in crate::compile) pick_repeats: crate::fx::HashMap<(TemplateId, ElemId), ElemId>,
    /// The body templates of each `<repeat for>` whose item is chosen among
    /// objects its `for` names (points, polygons), cell by cell: its item
    /// has the single-cell props of its type, and not its lists.
    pub(in crate::compile) chosen_items: crate::fx::HashSet<TemplateId>,
}

/// The items of a `<repeat for>` of several references that hold several
/// components each: where each kind of item declares its names, and what
/// counts them.
#[derive(Debug, Clone, Default)]
pub(in crate::compile) struct RecordSet {
    /// Each kind of item, where its names are looked up: a group, or the
    /// root of a repeat's iterations.
    pub(in crate::compile) sources: Vec<(TemplateId, ElemId)>,
    /// How many items: this many groups, beside each repeat's count
    /// (the reference to the repeat, planned where the repeat sits).
    pub(in crate::compile) ones: u32,
    pub(in crate::compile) repeats: Vec<RefId>,
}

/// Where a `<repeat for>`'s item that is a record stands: an iteration of
/// another repeat, reached from the item's body template.
#[derive(Debug, Clone)]
pub(in crate::compile) struct Record {
    /// Templates up from the body.
    pub(in crate::compile) hops: u32,
    /// The path to the iteration: to the repeat, then
    /// `Step::Iter` by the body's own iteration (`IndexTerm::Iter(0)`).
    pub(in crate::compile) steps: Vec<Step>,
    /// The template of that repeat's iterations.
    pub(in crate::compile) body: TemplateId,
}

impl Record {
    /// The iteration the item stands for, read from outside its repeat:
    /// `steps`, `hops` templates up from the reader, is the path to one
    /// iteration of the item's repeat (`$r[2]`), and becomes the path to
    /// the iteration the item of that one stands for. The hops of the new
    /// path, or None when `steps` enters a template other than by an
    /// iteration's index and the path would have to climb out of it.
    pub(in crate::compile) fn seen_through(
        &self,
        steps: &mut Vec<Step>,
        mut hops: u32,
    ) -> Option<u32> {
        let hops_at_reader = hops;
        // The index at each iteration `steps` enters, the innermost first.
        let indices: Vec<IndexPlan> = steps
            .iter()
            .rev()
            .filter_map(|s| match s {
                Step::Iter(ix) => Some(ix.clone()),
                _ => None,
            })
            .collect();
        let only_iterations = steps
            .iter()
            .all(|s| matches!(s, Step::Elem(_) | Step::Iter(_)));
        let outer = |s: &Step| {
            match s {
            Step::Iter(ix) | Step::Item(_, ix) => ix
                .terms
                .iter()
                .any(|t| matches!(t, IndexTerm::Iter(k) | IndexTerm::Holding(Holding { hops: k, .. }) if *k > 0)),
            _ => false,
        }
        };
        if !only_iterations && (self.hops > 1 || self.steps.iter().any(outer)) {
            return None;
        }
        for _ in 0..self.hops {
            match steps.iter().rposition(|s| matches!(s, Step::Iter(_))) {
                // Out of an iteration: to where its repeat is.
                Some(k) => {
                    steps.truncate(k);
                    while matches!(steps.last(), Some(Step::Elem(_))) {
                        steps.pop();
                    }
                }
                None => hops += 1,
            }
        }
        let depth = indices.len() as u32;
        let seen = |ix: &IndexPlan| -> Option<IndexPlan> {
            let mut terms = Vec::new();
            for t in &ix.terms {
                match *t {
                    IndexTerm::Iter(k) => match indices.get(k as usize) {
                        Some(ix) => terms.extend(ix.terms.iter().cloned()),
                        None => terms.push(IndexTerm::Iter(k - depth + hops_at_reader)),
                    },
                    IndexTerm::Holding(h) => terms.push(match indices.get(h.hops as usize) {
                        Some(ix) => h.at(ix)?,
                        None => IndexTerm::Holding(Holding {
                            hops: h.hops - depth + hops_at_reader,
                            ..h
                        }),
                    }),
                    ref other => terms.push(other.clone()),
                }
            }
            Some(IndexPlan { terms })
        };
        for s in &self.steps {
            steps.push(match s {
                Step::Iter(ix) => Step::Iter(seen(ix)?),
                Step::Item(c, ix) => Step::Item(*c, seen(ix)?),
                other => other.clone(),
            });
        }
        Some(hops)
    }
}

/// A recorded cross-element read: the reader, and the reference to what it
/// read.
pub(in crate::compile) type Read = (TemplateId, ElemId, RefId);

/// A `<repeat>` written in an answer's `<considerAsResponses>` (#3680):
/// the repeat, its body template, and each reference its body makes with
/// the `response` made for it in that template.
pub(in crate::compile) type ConsideredRepeat = (ElemId, TemplateId, Vec<(RefId, ElemId)>);

/// An input an answer's when reads, as `input_named` keys it: how many
/// templates up, and which element.
pub(in crate::compile) type InputKey = (u32, ElemId);

/// What an `_addedChildren` is (ADR 0138, as amended for #5416).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AddedPart {
    /// Its target's: a repeat over the additions, as many as its count;
    /// with gates, each by the adder its log names. The first `beside` of
    /// its adders name it from its own template, and come first: an earlier
    /// alpha knew no others (`document/older_log.rs`).
    Outer { gated: bool, beside: u32 },
    /// In an iteration of the target's, the children of the adder of
    /// `digit`: once where the log of the target's
    /// `_addedChildren` (`log`, a reference to it) names that one at the
    /// iteration's place, else none.
    Gate { digit: u32, log: RefId },
    /// An iteration that holds an adder's children: a name they write
    /// names what it does where that adder stands, not where its target
    /// does (COPIES-1.4, #6016).
    Children { by: (TemplateId, ElemId) },
}

/// The reference an adder has to the count of what it adds, where a path
/// of names reaches it, and its digit (`Settled::added`).
pub(in crate::compile) type Adds = (Option<RefId>, u32);

impl Settled {
    /// Add to `given`, in order, the settings that what holds a case or an
    /// option reads from the component shown ([`Self::attrs_of_cases`]).
    pub(in crate::compile) fn settings_of_cases(&self, given: &mut Vec<(NodeId, &'static str)>) {
        if self.attrs_of_cases.is_empty() {
            return;
        }
        #[allow(clippy::iter_over_hash_type, reason = "sorted after")]
        for (&(t, e), attrs) in &self.attrs_of_cases {
            let el = &self.templates[t.index()].elems[e.index()];
            given.extend(attrs.iter().filter_map(|(name, _)| {
                let name = crate::components::derived::setting_read(el.component_type, name)?;
                Some((el.node, name))
            }));
        }
        crate::order::InOrder::order(given.as_mut_slice());
    }
}

impl Clones {
    /// The node each clone is written at: that of what it was cloned from,
    /// followed back to an element with one.
    pub(in crate::compile) fn written_as(
        &self,
        templates: &[Outlined],
    ) -> HashMap<(TemplateId, ElemId), crate::dast::NodeId> {
        let node = |(t, e): (TemplateId, ElemId)| templates[t.index()].elems[e.index()].node;
        (self.of.keys())
            .filter_map(|&clone| {
                let mut at = clone;
                // A clone is made after what it is of, so this ends.
                while node(at) == crate::dast::NodeId::NONE {
                    at = self.of.get(&at)?.0;
                }
                Some((clone, node(at)))
            })
            .collect()
    }
}

/// Which ways a walk from a reference to an input takes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in crate::compile) enum InputWalk {
    /// Every one, a value an input is bound to being what a reader enters.
    Any,
    /// Those that change a value, not how many there are.
    Values,
    /// Those to what is entered in an input, not to a value it is bound to.
    Entered,
}
