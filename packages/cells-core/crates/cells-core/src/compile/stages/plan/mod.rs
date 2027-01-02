//! Planning: every element on its own, from the source and what outlining
//! settled and parsing made, never from another element's plan. This
//! directory holds the machinery each type's planner builds on.

mod anchor;
mod answer;
mod attrs;
mod choice;
mod condition;
mod copies;
mod ctx;
pub(in crate::compile) mod display;
mod entries;
pub(in crate::compile) mod fix;
mod items;
mod iterates;
mod label;
mod lists;
mod may_hold;
mod over_iterations;
mod planner;
mod reader_settings;
mod remap;
mod repeat_group;
mod repeat_literal;
mod rows;
mod style;

use crate::api::SolutionDisplayMode;
use crate::compile::*;
use crate::components::HOLD_PROPS;
// What a planner is given and how a type names its planner: the planner-facing
// part of planning, which `api` re-exports to the components.
pub(crate) use crate::compile::read::Numbers;
pub(in crate::compile) use answer::with_choices_by_reference;
pub(crate) use condition::constant_condition;
pub(crate) use ctx::Inner;
pub(crate) use ctx::math_latex;
pub(in crate::compile) use ctx::nodes_under;
pub(crate) use ctx::reads_as_condition;
pub(crate) use ctx::{ColumnSetting, LayoutGiven, LayoutSetting};
pub(crate) use ctx::{HeldFunction, LIVE_PIECES, MOST_PANELS, Reached, Written};
pub(crate) use ctx::{InputsGiven, LineEquation, PlanCtx};
pub(crate) use display::constant_math;
pub(crate) use display::{is_setting_word, text_not_a_word, words_listed};
pub(crate) use items::ItemCtx;
use lists::Splice;
pub(crate) use lists::{ListEntry, LiveCount, Placed, Setting, ShownBy, WrittenText};
pub(in crate::compile) use lists::{in_written_order, is_value_list};
pub(crate) use may_hold::Together;
pub(crate) use planner::Planner;
pub(in crate::compile) use repeat_literal::{
    for_brackets_unmatched, item_type, literal_for, one_value_kind, refs_of_for,
    repeat_for_brackets_warning,
};
use rows::Rows;

/// A clone planned as its original is where that sits
/// (`plan_unlinked_clone`): what its containers set, it takes from where it
/// sits itself (INHERITANCE-1.5, INHERITANCE-1.7).
struct Placing {
    /// The original, and the clone.
    original: (TemplateId, ElemId),
    clone: (TemplateId, ElemId),
    /// The references made to the clone's containers, which are not
    /// rewritten through the copy.
    refs: Vec<RefId>,
    /// The original's math text as the copy's settings read it, where they
    /// read it otherwise (INHERITANCE-1.8).
    math: Option<ParsedMath>,
}

/// What a module's attribute gives, in a copy of the module, of a component
/// that an element in the module extends or copies, while the element's
/// clone in that copy is planned from the element (`plan_unlinked_clone`).
#[derive(Clone, Copy)]
struct GivenHere {
    /// The component as the module declares it, which the element names.
    declared: (TemplateId, ElemId),
    /// Its clone in the copy, whose content the attribute is.
    clone: (TemplateId, ElemId),
    /// The attribute.
    attr: AttrId,
    /// Whether the element takes that content as its own, as a copy does
    /// (COPIES-1.5); else it reads the clone, and a change to either
    /// changes both, as an extend's does (REFERENCES-1.5).
    pasted: bool,
}

/// Planning's view (ADR 0031, "The planner context"): what outlining
/// settled and what parsing made, read-only; planning's table and the boxes
/// in the tables, the arenas, and what it makes for linking and sealing,
/// writable. A planner reaches it only through [`PlanCtx`].
struct Planning<'a> {
    /// The readers, and outlining's rows by the relation a read is
    /// (ADR 0050).
    rd: Rows<'a>,
    /// What parsing made.
    parsed: &'a Parsed,
    /// Boxing's and planning's tables, by [`TemplateId`]: planning fills its
    /// own, and boxes through `boxes`.
    tables: Vec<Tables>,
    /// What planning appends to.
    ar: Arenas,
    /// The lists whose items are being counted (`written_count`).
    lists_counted: Vec<NodeId>,
    /// What boxing records, planning's while it runs.
    boxes: Boxes<'a>,
    /// What planning makes for linking and sealing.
    planned: Planned,
    /// The conditionals whose text is being planned, outermost first
    /// (`PlanCtx::choice_shown`).
    showing: Vec<ChoiceId>,
    /// The repeats whose items are being counted, outermost first
    /// (`Planning::items_written`).
    counting: std::cell::RefCell<Vec<(TemplateId, ElemId)>>,
    /// Per flag of [`HOLD_PROPS`], whether the source names it in a
    /// reference anywhere (`$P.fixed`): where it does not, a flag nothing
    /// gives is a constant 0, and holds nothing (ADR 0087).
    flags_named: [bool; 3],
    /// Whether the source names, in a reference anywhere, a prop that takes
    /// no change (`PropDef::takes_no_change`, `$m.format`): where it does
    /// not, no request can reach one, and it needs no hold. Read once: a
    /// scan of the whole source.
    unchanging_named: bool,
    /// Per flag of [`HOLD_PROPS`], whether the source writes it as an
    /// attribute anywhere (`fixed="true"`), read once: what is planned per
    /// reference must not scan the document again.
    flags_written: [bool; 3],
    /// The components whose flag of [`HOLD_PROPS`] a reference may name.
    flag_holders: [crate::fx::HashSet<String>; 3],
    /// Whether the source names `hide` in a reference anywhere (`$p.hide`):
    /// where it does, a literal or unwritten `hide` is a value a request
    /// may set (ADR 0071). Read once: a scan of the whole source.
    hide_named: bool,
    /// Whether the source names a `hidden`, which reads every `hide` above.
    hidden_named: bool,
    /// Whether any element writes `hide`: where none does and no reference
    /// names it, nothing is hidden by its own.
    hide_written: bool,
    /// Whether the source says how a number shows: an element writes a
    /// display setting, or is of a type with digits of its own (a math
    /// input, a `<round>`). Where none does, no property's owner is
    /// looked for to show by.
    digits_said: bool,
    /// Which display settings (`DISPLAY_SETTINGS`) an element of the source
    /// writes.
    settings_said: [bool; 6],
    /// Whether a reference names an `anchor`, which is then planned outside
    /// a graph too.
    anchor_named: bool,
    /// The elements outside a graph that a graph draws by a reference (an
    /// extend in a graph, or a bare `$name` there), whose anchor is then
    /// planned (graph.anchor, INHERITANCE-2.4, #5828); found on the first
    /// anchor planned outside a graph.
    drawn_by_reference: Option<HashSet<(TemplateId, ElemId)>>,
    /// What each collect in a graph collects from: what is under it is
    /// drawn there, its anchor planned (#5828).
    collected_for_graphs: Vec<(TemplateId, ElemId)>,
    /// The names a list's references end in, where a graph draws a list:
    /// what has one is drawn there as an entry, its anchor planned (#5799).
    listed_in_graphs: HashSet<StrId>,
    /// Whether the source has an input, or a spreadsheet, whose cells a
    /// reader types in: where it has none, nothing reads
    /// what a reader enters, and no chain of references is followed to
    /// find one (DIAGNOSTICS-2.9).
    input_written: bool,
    /// How deep `referent_flag` is in the references a list's entries are
    /// (`written_entry_reference`), which it bounds.
    entry_flag_depth: u8,
    /// Whether any element writes `styleNumber`: where none does, every
    /// style number is its type's default (ADR 0126).
    style_written: bool,
    /// The components whose `styleNumber` a reference may name
    /// (`style::named_with`).
    style_named: crate::fx::HashSet<String>,
    /// What container copies' clones were cloned from (ADR 0056).
    clones: Clones,
    /// What each answer response planned reads of its input, by template
    /// and element: whether it is blank decides whether anything was
    /// entered (ANSWERS-1.9).
    response_kinds: Vec<(TemplateId, ElemId, ResponseKind)>,
    /// The responses of a `<mathInput list>`, whose list of none is
    /// nothing entered (ANSWERS-1.9).
    list_responses: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// The clone being planned from its original, when one is.
    placing: Option<Placing>,
    /// What a module's attribute gives of what that original names.
    given_here: Option<GivenHere>,
    /// What the host set at load that planning reads.
    host: crate::compile::HostSettings,
    /// The `<cell>`s that extend a place of a spreadsheet's grid
    /// (`<cell extend="$s.cells[2][1]"/>`), each with the reference to
    /// that place's text, which its planner reads as its content.
    place_texts: crate::fx::HashMap<(TemplateId, ElemId), RefId>,
    /// The original of the clone whose flags are planned again for where
    /// it sits ([`Planning::hold_where_it_sits`]), while they are.
    holding_of: Option<(TemplateId, ElemId)>,
    /// The points and vectors with coordinates that are one reference to a
    /// point or a vector, whose dimension they take (`followed_dimensions`).
    follow_dims: Vec<FollowDims>,
    /// The points and vectors copied from one made from a value, which
    /// hold the dimension they take, and the reference they take it by.
    held_dims: Vec<((TemplateId, ElemId), RefId)>,
}

/// A point or a vector whose coordinates are those of one it references
/// whole ([`PlanCtx::follow_dims`]).
#[derive(Clone, Copy)]
struct FollowDims {
    at: (TemplateId, ElemId),
    p: RefId,
    how: Follow,
}

/// What a point or a vector, planned with two coordinates, makes of the
/// dimension of one it reads them from.
#[derive(Clone, Copy)]
pub(crate) enum Follow {
    /// A point: it has as many, at least `last_given`, and its third unless
    /// it writes one.
    Point { last_given: usize, z_given: bool },
    /// A vector that is its displacement alone: it has as many, from the
    /// origin.
    Displacement,
    /// One piece of a vector beside others of two coordinates: while it has
    /// another count, the vector has no value.
    Piece,
}

/// Plan every element and every `$ref` child outlining found (`work`),
/// over what outlining settled and parsing made: boxing's and planning's
/// tables, the arenas and the boxes as planning leaves them, and
/// [`Planned`] for linking and sealing.
pub(in crate::compile) fn plan<'a>(
    rd: Reader<'a>,
    parsed: &'a Parsed,
    tables: Vec<Tables>,
    ar: Arenas,
    boxes: Boxes<'a>,
    work: Outline,
    host: crate::compile::HostSettings,
) -> (Vec<Tables>, Arenas, Boxes<'a>, Planned) {
    let Outline {
        to_plan,
        macros,
        reads,
        clones,
        ..
    } = work;
    let mut planning = Planning::new(rd, parsed, tables, ar, boxes, reads);
    planning.clones = clones;
    planning.host = host;
    crate::trace::span("plan all").run(|| planning.plan_all(to_plan, macros));
    // A coordinate read of a math holding its entries reads them (the math
    // entries plan, step 2).
    planning.coords_of_entries();
    // A literal index past an end the DoenetML fixes, wherever it is read
    // (in math, a comparison): an error at it (DIAGNOSTICS-2.7).
    let literal = std::mem::take(&mut planning.ar.literal_indices);
    for (t, p) in literal {
        planning.error_past_fixed_end(t, p);
    }
    planning.settings_held_around();
    // No element holds more ports than a port index reaches: one planned
    // past it (an answer's choice input with many choices, made or written
    // there) is refused, never left to read port 255 for every port past it.
    planning.refuse_past_max_ports();
    planning.copy_component_rows();
    let Planning {
        tables,
        ar,
        boxes,
        planned,
        ..
    } = planning;
    (tables, ar, boxes, planned)
}

/// The ways an element is planned.
enum ElemShape {
    Cloned,
    Synthetic,
    ExtendProp(RefId),
    /// A bare extend of a value of what holds only text, read as the
    /// reference written in it (`<text>$g</text>`).
    ContentOf(RefId),
    ContainerCopy(RefId),
    /// Planned as its type's entry in `planner` says.
    ByType(Option<RefId>),
}

/// Planning: every element and every `$ref` child, each on its own. Reads the
/// record and what outlining settled, never another element's plan (ADR 0029);
/// writes planning's table and [`Planned`].
impl<'a> Planning<'a> {
    /// Planning over what the stages before it made: the reads outlining
    /// recorded are the first in [`Planned`].
    fn new(
        rd: Reader<'a>,
        parsed: &'a Parsed,
        tables: Vec<Tables>,
        ar: Arenas,
        boxes: Boxes<'a>,
        reads: Vec<Read>,
    ) -> Self {
        let flags_named = HOLD_PROPS.map(|name| rd.dast.mentions_part(name));
        let unchanging_named = ComponentType::ALL
            .iter()
            .flat_map(|ty| ty.prop_defs())
            .any(|d| d.takes_no_change && rd.dast.mentions_part(d.name));
        let flags_written = HOLD_PROPS.map(|name| rd.dast.writes_attr(name));
        let hidden_named = rd.dast.mentions_part("hidden");
        // A request to `hidden` sets `hide` (INTERACTION-1.2, #4771).
        let hide_named = rd.dast.mentions_part("hide") || hidden_named;
        let hide_written = rd.dast.writes_attr("hide");
        let settings_said = crate::document::DISPLAY_SETTINGS.map(|name| rd.dast.writes_attr(name));
        let digits_said = settings_said.contains(&true)
            || rd.settled_types().any(|ty| {
                crate::components::has_own_display_defaults(ty)
                    || ty.def().flags.shows_rounded_digits
            });
        // A site reading an anchor reads it too (`$n.anchor`, ADR 0120): an
        // anchor planned outside a graph is shown nowhere.
        let anchor_named = (["anchor", "anchorX", "anchorY"].into_iter())
            .any(|name| rd.dast.mentions_part_or_site(name));
        let style_written = rd.dast.writes_attr("styleNumber");
        use crate::components::containers::spreadsheet::placement;
        let input_written = rd
            .settled_types()
            .any(|ty| ty.is_input() || placement::Sheet::of(ty).is_some());
        Planning {
            input_written,
            style_written,
            style_named: style::named_with(rd.dast, "styleNumber"),
            flags_named,
            unchanging_named,
            flags_written,
            flag_holders: HOLD_PROPS.map(|name| style::named_with(rd.dast, name)),
            hide_named,
            hidden_named,
            hide_written,
            digits_said,
            settings_said,
            anchor_named,
            drawn_by_reference: None,
            collected_for_graphs: Vec::new(),
            listed_in_graphs: HashSet::default(),
            entry_flag_depth: 0,
            lists_counted: Vec::new(),
            rd: Rows::new(rd),
            parsed,
            tables,
            ar,
            boxes,
            showing: Vec::new(),
            counting: Default::default(),
            planned: Planned {
                reads,
                ..Default::default()
            },
            clones: Clones::default(),
            response_kinds: Vec::new(),
            list_responses: Default::default(),
            placing: None,
            given_here: None,
            host: Default::default(),
            place_texts: Default::default(),
            holding_of: None,
            follow_dims: Vec::new(),
            held_dims: Vec::new(),
        }
    }

    /// An adder a container copy cloned without its target, planned as its
    /// original, adds as the copy's own (`clone_adder`, #6016), or nothing,
    /// with a warning.
    fn place_cloned_adders(&mut self) {
        let ty = ComponentType::adder();
        let at = |name| ty.prop_index(name).expect("an adder's prop");
        let (count, place) = (at("added"), at("addedDigit"));
        for (t, e, added) in self.rd.cloned_adders() {
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            if props.len() <= count.max(place) {
                continue;
            }
            (props[count], props[place]) = match added {
                Some((q, digit)) => (
                    q.map_or_else(Source::absent, Source::reference),
                    Source::constant(f64::from(digit)),
                ),
                None => (Source::absent(), Source::absent()),
            };
            if added.is_none() {
                let node = self.rd.source_node(&self.clones, t, e);
                let _ = self.ar.warn(
                    node,
                    "cells-action-unsupported",
                    "a copy of this <callAction actionName=\"addChildren\"> adds components that name others copied with it, in a repeat or a case, which is not supported here, so the copy's button does nothing",
                );
            }
        }
    }

    /// A number an attribute writes of a list in a function's parentheses or
    /// in brackets (`to="max($l)"`, `xMax="sum($l)+1"`): what the engine
    /// evaluates, as a number's content of one is (LISTS-2.9).
    fn evaluate_lists(&mut self, planned: &[(TemplateId, ElemId)]) {
        if self.ar.list_brackets.is_empty() {
            return;
        }
        for &(t, e) in planned {
            let props = &self.tables[t.index()].plans[e.index()].props;
            let lists: Vec<(usize, ExprId)> = (props.iter().enumerate())
                .filter_map(|(pi, source)| match source {
                    Source::Flow(Flow::Math(id)) => Some((pi, *id)),
                    _ => None,
                })
                .filter(|&(_, id)| {
                    // Math made from what is written (a line's slope, of its
                    // equation) has no text for the engine.
                    self.ar.sym_text.contains_key(&id) && self.reads_list_in_brackets(t, id)
                })
                .collect();
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            for (pi, id) in lists {
                let held = Port::table(props.len());
                props.push(Source::sym_expr(id, crate::program::Post::None));
                props[pi] =
                    Source::computed(OpSpec::Sym(crate::program::SymKind::Evaluate), vec![held]);
            }
        }
    }

    /// Plan every element and every `$ref` child. What fails is boxed in
    /// place; a `$ref` child that cannot be planned gets a box as its plan.
    fn plan_all(
        &mut self,
        to_plan: Vec<(TemplateId, ElemId)>,
        ref_children: Vec<(TemplateId, RefChildId)>,
    ) {
        // Planning's table, a row per element, made here (ADR 0031).
        for t in 0..self.tables.len() {
            let n = self.rd.elem_count(TemplateId::from_index(t));
            self.tables[t].plans = vec![ElemPlan::default(); n];
        }
        // A tag boxed before it is planned still has what its settings
        // can't be reported, beside the error that boxes it (#3072).
        for t in TemplateId::below(self.tables.len()) {
            for e in ElemId::below(self.rd.elem_count(t)) {
                if self.tables[t.index()].is_box(e) {
                    self.report_point_settings(t, e);
                }
            }
        }
        {
            let _s = crate::trace::span("elements");
            crate::trace::count("elements", to_plan.len());
            // The inputs last, each with the parts it holds: one bound to a
            // component in error, wherever it is written, is bound to a
            // blank ([`Self::names_error`]).
            let (mut last, mut held) = (Vec::new(), HashSet::default());
            for &(t, e) in &to_plan {
                self.extend_the_entry_itself(t, e);
            }
            for &(t, e) in &to_plan {
                let row = self.rd.own_row(t, e);
                if held.contains(&(t, e))
                    || row.component_type.is_input()
                    || !row.node.is_none()
                        && self.rd.dast.attr_peek(row.node, "bindValueTo").is_some()
                {
                    held.extend(self.rd.elem_children(t, e).into_iter().map(|x| (t, x)));
                    last.push((t, e));
                } else {
                    self.plan_elem(t, e);
                }
            }
            for (t, e) in last {
                self.plan_elem(t, e);
            }
            self.evaluate_lists(&to_plan);
            self.place_cloned_adders();
            self.seed_rebuilt_iterations();
            self.refuse_stateful_extends(&to_plan);
            self.warn_style_zero();
            self.warn_style_from_input();
            self.warn_weight_unused();
            self.diagnose_weights(&to_plan);
            self.own_navigation(&to_plan);
            self.settle_dimensions(&to_plan);
            self.settle_scored_flags(&to_plan);
            self.settle_extended_answers(&to_plan);
        }
        let _s = crate::trace::span("refs");
        crate::trace::count("refs", ref_children.len());
        // Planning's table of `$ref` children, made here.
        for t in 0..self.tables.len() {
            let n = self.rd.ref_children(TemplateId::from_index(t)).len();
            self.tables[t].ref_child_plans = vec![RefChildPlan::Unplanned; n];
        }
        for (t, id) in ref_children {
            let RefChild { node: m, owner, .. } = self.rd.ref_children(t)[id.index()];
            // Content of a box is not planned, unless the box keeps its
            // children (ADR 0096).
            let dead = match owner {
                Some(e) => self.tables[t.index()].hides_contents(e),
                None => self
                    .rd
                    .template_parent(t)
                    .is_some_and(|(pt, pe)| self.tables[pt.index()].hides_contents(pe)),
            };
            if dead {
                continue;
            }
            let written_here = self.clones.ref_child_origin(t, id).is_none();
            let planned = self.plan_ref_child(t, id);
            // A literal index past an end the DoenetML fixes names nothing
            // in any state: an error where it is written (DIAGNOSTICS-2.7),
            // as among a list's children.
            let planned = match planned {
                Ok(p) if written_here && self.error_past_fixed_end(t, p) => {
                    Ok(self.rd.nothing(&mut self.ar, m))
                }
                planned => planned,
            };
            // `$l[k]` that may be a component written with its own `hide`
            // (#2982): that component, or an error where it can't be told.
            let planned = match planned {
                Ok(p) if written_here => match self.entry_component(t, p) {
                    Some(named) => named,
                    None => Ok(p),
                },
                other => other,
            };
            // A when is shown as its value, the boolean whether its
            // condition holds (answer.when-condition).
            if let Ok(p) = planned
                && self.ar.refs[p.index()].prop.is_none()
                && self.ar.refs[p.index()].entries.is_empty()
                && let Ok(Some(ty)) = self.rd.ref_target_type(&self.ar, t, p)
                && ty.plays(Role::When)
                && let Ok(value) = self.rd.prop_named(&self.ar, t, p, "value")
            {
                self.ar.ref_mut(p).prop = value;
            }
            // A list of booleans a math holds shows as they do, as text
            // (#5470).
            if let Ok(p) = planned
                && self.ar.refs[p.index()].lists_booleans()
            {
                self.ar.ref_mut(p).then = Some(crate::compile::ir::ValueText::TEXT);
            }
            let plan = match planned {
                Ok(p) => {
                    if self.ar.refs[p.index()].prop.is_some()
                        && self.rd.ordered_kind(&self.ar, t, p) == Some(ValueKind::Boolean)
                    {
                        self.ar.boolean_refs.insert(p);
                    }
                    RefChildPlan::Ref(p)
                }
                // A reference that cannot be planned is boxed where it
                // stands (ADR 0027).
                Err(error) => {
                    self.boxes.record(m, &error);
                    RefChildPlan::Boxed
                }
            };
            self.tables[t.index()].ref_child_plans[id.index()] = plan;
        }
    }

    /// `$ref` child `id` of template `t`, planned. A copy's, and one cloned
    /// from another template, is planned where its original sits, naming the
    /// clones of what it names in the copied part (ADR 0056) and reading the
    /// rest through the copy's path.
    fn plan_ref_child(&mut self, t: TemplateId, id: RefChildId) -> Result<RefId> {
        let RefChild { node, owner, .. } = self.rd.ref_children(t)[id.index()];
        let origin = self
            .clones
            .ref_child_origin(t, id)
            .map(|((ft, from), maps)| {
                let owner = self.rd.ref_children(ft)[from.index()].owner;
                let maps: Vec<CopyMap> = maps.into_iter().cloned().collect();
                let root_part = self.clones.root_parts.contains(&(t, id));
                (ft, owner, remap::Remap::new(*self.rd, maps, root_part))
            });
        let (pt, owner) = origin.as_ref().map_or((t, owner), |(ft, o, _)| (*ft, *o));
        let scope = match owner {
            Some(e) => self.rd.child_scope(pt, e),
            None => ROOT_SCOPE,
        };
        // A clone's is read where its original stands by its copies' maps
        // alone, not by where a copy found what it writes as well.
        let written = (origin.as_ref()).and_then(|_| self.ar.written_at.remove(&node));
        let planned = self.rd.plan_ref(&mut self.ar, pt, scope, node);
        if let Some(at) = written {
            self.ar.written_at.insert(node, at);
        }
        let p = self.rd.read_chosen_value(&mut self.ar, pt, planned?);
        Ok(match origin {
            Some((.., mut remap)) => remap.reference(&mut self.ar, p),
            None => p,
        })
    }

    /// An extend of a repeat is the repeat rebuilt from its DoenetML
    /// where the extend stands (REFERENCES-1.9): the same iterations only
    /// while they hold nothing a reader changes and nothing drawn, which
    /// a rebuild would make anew. One whose iterations hold either is
    /// refused, not shown with state of its own.
    /// A linked extend of a hint, a solution or a division, or a clone of
    /// one in an extended container, opens and closes on its own
    /// (hint.extend, section.extend, #4133, CORE-REQUESTS row 49): its
    /// `open` or `openState`, where it would alias its source's, is a value
    /// of its own, which starts where the source's DoenetML starts its own.
    /// What the extend writes itself (`startOpen`) was planned as its own.
    /// A bare copy of a point (or a vector) aliases its referent's count
    /// of coordinates, fixed at the load (#2989): that constant, so what
    /// reads the count of its parts as planned (its `xs`) reads all of
    /// them (CORE-REQUESTS row 90). A copy of a copy takes it once its
    /// referent has, so the pass runs until nothing changes.
    fn copied_dimensions(&mut self, planned: &[(TemplateId, ElemId)]) -> bool {
        let mut any = false;
        loop {
            let mut changed = false;
            for &(t, e) in planned {
                let ty = self.rd.own_row(t, e).component_type;
                let Some(crate::components::TextKind::Coords(n, ..)) = ty.text_kind() else {
                    continue;
                };
                let Some(Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Port(k))))) =
                    self.tables[t.index()].plans[e.index()].props.get(n)
                else {
                    continue;
                };
                let (p, k) = (*p, *k as usize);
                if k != n || self.ar.refs[p.index()].prop.is_some() {
                    continue;
                }
                let Some((rt, re)) = self.rd.read_target(&self.ar, t, p) else {
                    continue;
                };
                if self.rd.own_row(rt, re).component_type != ty || self.awaits_dims(rt, re) {
                    continue;
                }
                if let Some(&Source::Leaf(Leaf::Const(v))) =
                    self.tables[rt.index()].plans[re.index()].props.get(k)
                {
                    self.tables[t.index()].plans[e.index()].props[n] = Source::constant(v);
                    changed = true;
                }
            }
            if !changed {
                return any;
            }
            any = true;
        }
    }

    /// A bare copy of what is scored aliases its referent's literal flag:
    /// whether a container aggregates its scores, whether an answer is hand
    /// graded. That constant, which the walks of what is scored read:
    /// `<problem extend="$p"/>` is one part of the score around it, with
    /// its weight, as `p` is (ANSWERS-1.5). A copy of a copy takes it once
    /// its referent has, so the pass runs until nothing changes.
    fn settle_scored_flags(&mut self, planned: &[(TemplateId, ElemId)]) {
        use crate::components::Scored;
        loop {
            let mut changed = false;
            for &(t, e) in planned {
                let ty = self.rd.own_row(t, e).component_type;
                let flag = match ty.scored() {
                    Some(Scored::Aggregates { when, .. }) => when,
                    Some(Scored::Item { hand_graded, .. }) => hand_graded,
                    _ => continue,
                };
                let Some(&Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Port(k))))) =
                    self.tables[t.index()].plans[e.index()].props.get(flag)
                else {
                    continue;
                };
                if k as usize != flag || self.ar.refs[p.index()].prop.is_some() {
                    continue;
                }
                let Some((rt, re)) = self.rd.read_target(&self.ar, t, p) else {
                    continue;
                };
                if self.rd.own_row(rt, re).component_type != ty {
                    continue;
                }
                if let Some(&Source::Leaf(Leaf::Const(v))) =
                    self.tables[rt.index()].plans[re.index()].props.get(flag)
                {
                    self.tables[t.index()].plans[e.index()].props[flag] = Source::constant(v);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // One whose referent is chosen as the document runs (a case's, a
        // pick's) is of its type: where every one of that type has the same
        // constant, so has it.
        let flag_of = |ty: ComponentType| match ty.scored() {
            Some(Scored::Aggregates { when, .. }) => Some(when),
            Some(Scored::Item { hand_graded, .. }) => Some(hand_graded),
            _ => None,
        };
        let mut aliases = Vec::new();
        let mut same: Vec<(ComponentType, Option<f64>)> = Vec::new();
        for &(t, e) in planned {
            let ty = self.rd.own_row(t, e).component_type;
            let Some(flag) = flag_of(ty) else {
                continue;
            };
            let value = match self.tables[t.index()].plans[e.index()].props.get(flag) {
                Some(&Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Port(k)))))
                    if k as usize == flag && self.ar.refs[p.index()].prop.is_none() =>
                {
                    aliases.push((t, e, ty, flag));
                    continue;
                }
                Some(&Source::Leaf(Leaf::Const(v))) => Some(v),
                Some(_) => None,
                None => continue,
            };
            match same.iter_mut().find(|(of, _)| *of == ty) {
                Some((_, v)) if *v == value => {}
                Some((_, v)) => *v = None,
                None => same.push((ty, value)),
            }
        }
        for (t, e, ty, flag) in aliases {
            if let Some(&(_, Some(v))) = same.iter().find(|(of, _)| *of == ty) {
                self.tables[t.index()].plans[e.index()].props[flag] = Source::constant(v);
            }
        }
    }

    /// The dimension of each point and vector that takes another's: a bare
    /// copy (`copied_dimensions`), and one whose coordinates are one
    /// reference to a point or a vector (`<point>$P</point>`). That one was
    /// planned with the two every one has: where what it reads has three,
    /// or as many as a value gives (an entry of a list over a value),
    /// `Follow` says what it makes of them (#2989). Each is settled once
    /// what it reads is, so in any order; a copy of one whose dimension
    /// follows a value has no constant, and is read as following it.
    fn settle_dimensions(&mut self, planned: &[(TemplateId, ElemId)]) {
        for copies_follow in [false, true] {
            loop {
                let mut changed = self.copied_dimensions(planned);
                let mut i = 0;
                while let Some(&f) = self.follow_dims.get(i) {
                    if self.dims_settled(&f, copies_follow) {
                        self.follow(&f);
                        if self.held_dims.contains(&(f.at, f.p)) {
                            self.seed_what_reads(f.at.0, f.at.1, f.p);
                        }
                        self.follow_dims.remove(i);
                        changed = true;
                    } else {
                        i += 1;
                    }
                }
                if !changed || self.follow_dims.is_empty() {
                    break;
                }
            }
        }
        self.copied_dimensions(planned);
    }

    /// Whether element `e` of template `t` waits for the dimension of what
    /// it reads (`settle_dimensions`).
    fn awaits_dims(&self, t: TemplateId, e: ElemId) -> bool {
        self.follow_dims.iter().any(|f| f.at == (t, e))
    }

    /// Whether the dimension of what `f` reads is known: nothing it waits
    /// for itself, nor, until `copies_follow`, a copy's that may still be
    /// its referent's constant.
    fn dims_settled(&self, f: &FollowDims, copies_follow: bool) -> bool {
        let Some((t, e)) = self.item_target(f.at.0, f.p) else {
            return true;
        };
        let ty = self.rd.referent_row(t, e).component_type;
        let copied = ty.prop_index("numDimensions").is_some_and(|n| {
            matches!(
                self.tables[t.index()]
                    .plans
                    .get(e.index())
                    .and_then(|p| p.props.get(n)),
                Some(Source::Flow(Flow::Alias(Arg::Ref(_, Sel::Port(_)))))
            )
        });
        !self.awaits_dims(t, e) && (copies_follow || !copied)
    }

    /// One point or vector of
    /// [`settle_dimensions`](Self::settle_dimensions), what it reads
    /// settled. None, changing nothing, where that has two coordinates.
    fn follow(&mut self, f: &FollowDims) -> Option<()> {
        let (t, e) = f.at;
        // A vertex of a shape whose dimension is its points' (ADR 0137).
        if let Some([third, dims]) = self.rd.live_vertex(&mut self.ar, t, f.p, 0) {
            // Held as math: the number it is.
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            // A change of it writes the coordinate, never the dimension.
            use crate::program::SymKind;
            props.push(Source::reference(third));
            let held = Port::table(props.len() - 1);
            props.push(Source::value_of(held, held));
            let number = Port::table(props.len() - 1);
            let as_math = SymKind::NumberAsMath {
                writes: true,
                symbolic: false,
            };
            props.push(Source::computed(OpSpec::Sym(as_math), vec![number]));
            let math = Port::table(props.len() - 1);
            let third = Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![math]);
            return self.take_dims(f, Some(dims), third);
        }
        let (rt, re) = self.item_target(t, f.p)?;
        let ty = self.rd.referent_row(rt, re).component_type;
        let sel = self.ar.refs[f.p.index()]
            .prop
            .map_or(ty.value_sel(), |rp| rp.sel_on(ty))?;
        let Some(crate::components::TextKind::Coords(n, ..)) = ty.text_kind() else {
            return None;
        };
        let &[_, _, third, ..] = sel.parts() else {
            return None;
        };
        let names = [n, usize::from(third)].map(|pi| ty.prop_defs()[pi].name);
        // Its count: three, or a reference to it.
        let count = match self.tables[rt.index()]
            .plans
            .get(re.index())?
            .props
            .get(n)?
        {
            Source::Leaf(Leaf::Const(3.0)) => None,
            Source::Leaf(Leaf::Const(_)) => return None,
            _ => Some(
                self.rd
                    .plan_with_prop(&mut self.ar, t, f.p, names[0])
                    .ok()?,
            ),
        };
        let third = self
            .rd
            .plan_with_prop(&mut self.ar, t, f.p, names[1])
            .ok()?;
        self.take_dims(f, count, Source::reference(third))
    }

    /// What `f` makes of the dimension of what it reads: `count`'s, or
    /// three, and its `third` coordinate.
    fn take_dims(&mut self, f: &FollowDims, count: Option<RefId>, third: Source) -> Option<()> {
        let (t, e) = f.at;
        // The value for a count of one, two or three.
        let by_count = |of: [f64; 3]| match count {
            None => Source::constant(of[2]),
            Some(dims) => Source::op(
                OpSpec::Vec(crate::program::VecOp::Choose { n: 3 }),
                std::iter::once(Arg::Ref(dims, Sel::Whole))
                    .chain(of.map(Arg::Const))
                    .collect(),
            ),
        };
        const BLANK: f64 = crate::program::MISSING;
        let dims = match (count, f.how) {
            (_, Follow::Piece) => by_count([BLANK, 2.0, BLANK]),
            (None, _) => Source::constant(3.0),
            (Some(dims), Follow::Point { last_given: k, .. }) if k > 0 => Source::op(
                OpSpec::Max,
                vec![Arg::Ref(dims, Sel::Whole), Arg::Const(k as f64)],
            ),
            (Some(dims), _) => Source::reference(dims),
        };
        let own = self.rd.own_row(t, e).component_type;
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        // Two pieces of one vector, each gating it: both must have two.
        let at = own.prop_index("numDimensions")?;
        let dims = match (f.how, props.get(at)?) {
            (Follow::Piece, Source::Leaf(Leaf::Const(v))) if *v != 2.0 => return None,
            (Follow::Piece, Source::Flow(_)) => {
                let first = props[at].clone();
                let ports = [first, by_count([BLANK, 1.0, BLANK])].map(|source| {
                    props.push(source);
                    Port::table(props.len() - 1)
                });
                Source::computed(OpSpec::Mul, ports.to_vec())
            }
            _ => dims,
        };
        let magnitude = || {
            let coords = ["numDimensions", "x", "y", "z"].map(|name| own.prop_index(name));
            let mut args = Vec::with_capacity(5);
            for at in coords {
                args.push(Arg::Own(Port::table(at?)));
            }
            args.push(Arg::Const(BLANK));
            Some(Source::op(
                OpSpec::Vec(crate::program::VecOp::Magnitude),
                args,
            ))
        };
        let mut set = vec![("numDimensions", dims)];
        match f.how {
            Follow::Point { z_given: false, .. } => set.push(("z", third)),
            Follow::Displacement => set.extend([
                ("z", third.clone()),
                ("headZ", third),
                ("tailZ", by_count([BLANK, BLANK, 0.0])),
                ("magnitude", magnitude()?),
            ]),
            Follow::Point { .. } | Follow::Piece => {}
        }
        for (name, source) in set {
            // A box has no props.
            *props.get_mut(own.prop_index(name)?)? = source;
        }
        Some(())
    }

    /// The element reference `p` names from template `t`, through the
    /// iterations of repeats of one element each: any iteration's.
    fn item_target(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        let mut t = self.rd.template_up(t, plan.hops);
        let mut at = None;
        for step in &plan.steps {
            match (step, at) {
                (Step::Elem(e), _) => at = Some(*e),
                (Step::Iter(_), Some(e)) => {
                    let Body::Repeat { template } = self.rd.referent_row(t, e).body else {
                        return None;
                    };
                    at = match self.rd.template_children(template) {
                        [Child::Elem(x)] => Some(*x),
                        _ => None,
                    };
                    t = template;
                }
                _ => return None,
            }
        }
        at.map(|e| (t, e))
    }

    fn own_navigation(&mut self, planned: &[(TemplateId, ElemId)]) {
        for &(t, e) in planned {
            if self.tables[t.index()].is_box(e) {
                continue;
            }
            let row = self.rd.own_row(t, e);
            // A solution the host opens for every reader, or for none: its
            // `open` says so, and nothing changes it (solution.display-mode,
            // #4529).
            let open = match self.host.solution_display_mode {
                SolutionDisplayMode::Displayed => Some(1.0),
                SolutionDisplayMode::None => Some(0.0),
                _ => None,
            };
            if let Some(open) = open
                && row.component_type.def().flags.solution
                && let Some(pi) = row.component_type.prop_index("open")
                && let Some(slot) = self.tables[t.index()].plans[e.index()].props.get_mut(pi)
            {
                *slot = Source::constant(open);
                continue;
            }
            let flags = row.component_type.def().flags;
            if row.extend.is_none()
                || row.copy.unlinked()
                || !(flags.navigation || flags.collapsible)
            {
                continue;
            }
            let ty = row.component_type;
            for name in ["open", "openState"] {
                let Some(pi) = ty
                    .prop_index(name)
                    .filter(|&pi| ty.is_interactive_prop(ty.prop_defs().len(), pi))
                else {
                    continue;
                };
                // A given its planner wires from the source's attribute
                // (`startOpen`) is shared with the source's by linking
                // (`plan_with_extend`): its own instead, starting there.
                let port = Port::table(pi);
                let shared = self.planned.shares.len();
                self.planned
                    .shares
                    .retain(|s| !(s.t == t && s.e == e && s.port == port));
                if self.planned.shares.len() != shared {
                    continue;
                }
                let Some(start) = self.navigation_start(t, e, pi, 0) else {
                    continue;
                };
                if let Some(slot) = self.tables[t.index()].plans[e.index()].props.get_mut(pi) {
                    *slot = Source::given(start);
                }
            }
        }
    }

    /// Where element `e`'s navigation prop `pi` starts, when it aliases its
    /// referent's: the start the first element up its chain of extends that
    /// plans one of its own gives. None where `e` plans its own already, or
    /// the chain reaches no literal start.
    fn navigation_start(&self, t: TemplateId, e: ElemId, pi: usize, depth: u32) -> Option<f64> {
        let source = self.tables[t.index()].plans[e.index()].props.get(pi)?;
        if !matches!(source, Source::Flow(Flow::Alias(_))) {
            return (depth > 0).then(|| source.literal()).flatten();
        }
        if depth > 16 {
            return None;
        }
        let p = self.rd.own_row(t, e).extend?;
        let (rt, re) = self.rd.read_target(&self.ar, t, p)?;
        if self.rd.own_row(rt, re).component_type != self.rd.own_row(t, e).component_type {
            return None;
        }
        self.navigation_start(rt, re, pi, depth + 1)
    }

    fn refuse_stateful_extends(&mut self, planned: &[(TemplateId, ElemId)]) {
        let extends: Vec<(TemplateId, ElemId, Vec<TemplateId>, bool)> = planned
            .iter()
            .filter_map(|&(t, e)| {
                let row = self.rd.own_row(t, e);
                // A conditional rebuilt in a linked copy of what holds it
                // (#3839): its cases made anew.
                // So is a written extend or a bare reference of a choice.
                let macro_child = row.node != NodeId::NONE
                    && self.rd.dast.kind(row.node) == crate::dast::NodeKind::Macro;
                if let Body::Choice(cid) = row.body
                    && row.source() != NodeId::NONE
                    && (row.copy != CopyKind::Copy && !row.copy.unlinked())
                    && !self.tables[t.index()].is_box(e)
                {
                    return Some((t, e, self.rd.choice(cid).branches.clone(), macro_child));
                }
                let Body::Repeat { template } = row.body else {
                    return None;
                };
                // An extend, or a bare `$r`, which shows the repeat again:
                // not a `copy`, which makes new iterations on purpose.
                let bare = row.node != NodeId::NONE
                    && self.rd.dast.kind(row.node) == crate::dast::NodeKind::Macro;
                ((row.copy == CopyKind::Extend || bare)
                    && row.extend.is_some()
                    && row.source() != NodeId::NONE
                    && row.component_type.def().flags.rebuilt_on_copy
                    && !self.tables[t.index()].is_box(e))
                .then_some((t, e, vec![template], bare))
            })
            .collect();
        for (t, e, bodies, bare) in extends {
            let choice = matches!(self.rd.own_row(t, e).body, Body::Choice(_));
            let under = |mut b: TemplateId| loop {
                if bodies.contains(&b) {
                    return true;
                }
                match self.rd.template_parent(b) {
                    Some((pt, _)) => b = pt,
                    None => return false,
                }
            };
            let stateful = TemplateId::below(self.tables.len())
                .filter(|&b| under(b))
                .any(|b| {
                    ElemId::below(self.rd.elem_count(b)).any(|x| {
                        let row = self.rd.own_row(b, x);
                        let ty = row.component_type;
                        // One linked to its counterpart in the repeat is
                        // that component (`link_rebuilt_iterations`).
                        let linked = row.cloned && row.copy == CopyKind::Extend;
                        // A `<repeat for>`'s item stands for the entry `for`
                        // names in its iteration, an input among them too
                        // (`for="$col"` of a collect of inputs): no state of
                        // its own (#3868).
                        let item = x.index() == 0
                            && row.node == NodeId::NONE
                            && row.source() == NodeId::NONE
                            && self.rd.template_parent(b).is_some_and(|(pt, pe)| {
                                let owner = self.rd.own_row(pt, pe);
                                matches!(owner.body, Body::Repeat { template } if template == b)
                                    && owner.component_type.def().machinery
                                        == Some(crate::components::Machinery::RepeatFor)
                            });
                        let linked = linked || item;
                        // An action (a type that declares its triggers)
                        // holds no state of its own: it writes its target,
                        // and an extend's is its own (REFERENCES-2.3).
                        let action = ty.def().triggers.is_some();
                        !linked
                            && ((ty.reader_works() && !action)
                        || ty.takes_submissions()
                        // A bare `$r` shows what is drawn as text, which
                        // no drag reaches.
                        // What is drawn is drawn as in what is shown
                        // (`Builder::draw_site`).
                        || (ty.def().flags.located && !bare))
                    })
                });
            if stateful {
                // A repeat rebuilt in a copied container is refused at the
                // copy, which is written.
                let e = self.clones.rebuilt.get(&(t, e)).copied().unwrap_or(e);
                self.box_in_place(
                    t,
                    e,
                    Error::UnsupportedFor { reason: "holdsState", message: if choice {
                        "an extend of what holds a conditional, or a bare reference to it, whose cases hold what a reader changes or what is drawn: it would make them anew; reference the conditional's names, or use copy for new ones"
                            .into()
                    } else {
                        "an extend of a repeat, or a bare reference to one, whose iterations hold what a reader changes or what is drawn: it would make them anew; reference the repeat's iterations, or use copy for new ones"
                            .into()
                    } },
                );
            }
        }
    }

    /// An extend of an entry of a list of points or vectors that is a
    /// component written there (`<vector extend="$vl[1]"/>`) extends that
    /// component: the entry has its coordinates as numbers alone, so a
    /// symbol in one was lost, and kept the extend from moving (#5415). Not
    /// where the list says more of its entries than the component does: a
    /// constraint, which puts them elsewhere (#5332), or a style (LISTS-1.5).
    fn extend_the_entry_itself(&mut self, t: TemplateId, e: ElemId) {
        let row = self.rd.own_row(t, e);
        let (Some(p), CopyKind::Extend, ty) = (row.extend, row.copy, row.component_type) else {
            return;
        };
        if let plan = &self.ar.refs[p.index()]
            && plan.prop.is_none()
            && plan.entries.is_empty()
            && let Some(x) = self.rd.extended_entry(&mut self.ar, t, e, true)
            && x != e
            && !self.tables[t.index()].is_box(x)
            && self.rd.own_row(t, x).component_type == ty
        {
            // Up to the list: the entry is one step on, or an iteration
            // and what it holds.
            let steps = &mut self.ar.ref_mut(p).steps;
            let entry = match steps.last() {
                Some(Step::Item(..)) => 1,
                _ => 2,
            };
            steps.truncate(steps.len() - entry - 1);
            steps.push(Step::Elem(x));
        }
    }

    /// Plans element `e`, and records what holds it beside its plans.
    /// Elements are planned in any order, each once.
    fn plan_elem(&mut self, t: TemplateId, e: ElemId) {
        // A box, made when outlining or boxed in place, is planned as it is.
        if self.tables[t.index()].is_box(e) {
            return;
        }
        let planned_as = self.rd.own_row(t, e).planned_as;
        let _s = crate::trace::tally(planned_as.tag());
        self.info_module_attr_from_input(t, e);
        self.info_settings_from_input(t, e);
        // A clone of a copy is planned as its original (ADR 0056).
        let row = self.rd.own_row(t, e);
        // One a module's attribute gives the content of is planned from
        // that content (ADR 0117).
        // A clone of a copy of an element a module's attribute gives
        // content is planned from that content (`plan_elem_inner`).
        if row.cloned
            && row.copy.unlinked()
            && self.rd.module_attr(&self.ar, t, e).is_none()
            && !self.counts_its_own(t, e)
            && let given = self.given_upstream(t, e)
            && (given.is_some()
                || !(row.copy == CopyKind::Copy && self.given_content_copied(t, e).is_some()))
            // One in an iteration or a case of what was given its content
            // outside of it is planned as that is.
            && let Some((w, maps)) = (self.clones)
                .origin_at(t, e, |u, x| {
                    u != t && self.rd.module_attr(&self.ar, u, x).is_some()
                })
                .or_else(|| self.clones.origin(t, e))
        {
            use crate::components::containers::spreadsheet::placement::is_grid;
            let maps: Vec<CopyMap> = maps.into_iter().cloned().collect();
            let over = (self.rd.own_row(t, e).component_type.def().machinery
                == Some(Machinery::OverIterations))
            .then(|| maps.clone());
            let outer = std::mem::replace(&mut self.given_here, given);
            self.plan_unlinked_clone(t, e, w, maps);
            self.given_here = outer;
            // A copied answer's responses in the iterations of a repeat in
            // it, which the copy outlined again.
            if !self.tables[t.index()].is_box(e) {
                self.plan_iteration_responses(t, e);
            }
            // And one of a spreadsheet, its grid's places.
            for x in self.rd.elem_children(t, e) {
                if is_grid(self.rd.own_row(t, x).component_type)
                    && !self.tables[t.index()].is_box(e)
                {
                    self.plan_iteration_names(t, x);
                }
            }
            // A shape over a repeat's points makes its item itself: the
            // copy's, of the copy's points.
            if let Some(maps) = over {
                if !self.tables[t.index()].is_box(e)
                    && let Err(error) = self.plan_copied_over_iterations(t, e, w, maps)
                {
                    self.box_in_place(t, e, error);
                }
                return;
            }
            // A clone of a repeat whose items follow its table (ADR 0091:
            // a `<lorem>`, a structural `<sequence>`) wires its own item
            // from its table, as a linked clone does (`ElemShape::Cloned`);
            // else nothing defined it (CORE-REQUESTS row 13).
            if matches!(self.rd.own_row(t, e).body, Body::Repeat { .. })
                && !self.tables[t.index()].is_box(e)
            {
                self.plan_iteration_names(t, e);
            }
            return;
        }
        // So is a list written to copy one with components written in it,
        // whose clones it holds (#4438).
        if let Some((w, maps)) = self.list_copied(t, e) {
            self.plan_unlinked_clone(t, e, w, maps);
            if matches!(self.rd.own_row(t, e).body, Body::Repeat { .. })
                && !self.tables[t.index()].is_box(e)
            {
                self.plan_iteration_names(t, e);
            }
            return;
        }
        // A reference in an attribute past an end the DoenetML fixes
        // (`bindValueTo="$l[5]"` of a list of three): an error where it is
        // written, as among a list's children (DIAGNOSTICS-2.7, #3075).
        if !row.cloned {
            // By position, the record borrowed afresh each time: nothing
            // allocated on a path every element takes.
            for k in 0.. {
                let Some(p) = self
                    .parsed
                    .record_ref(t, e)
                    .and_then(|r| r.attr_references().nth(k))
                else {
                    break;
                };
                self.error_past_fixed_end(t, p);
            }
            // The one a tag is made from (`<number extend="$l[5]"/>`): the
            // tag is made without it.
            let row = self.rd.own_row(t, e);
            if let Some(p) = row.extend
                && !row.node.is_none()
                && self.rd.dast.kind(row.node) == NodeKind::Element
                && self.error_past_fixed_end(t, p)
            {
                let node = self.ar.refs[p.index()].node;
                *self.ar.ref_mut(p) = RefPlan::nothing(node);
            }
        }
        // A container made from a reference that names nothing, with
        // content of its own, is made without it: a blank, what is written
        // in it not made, and the error only at the reference
        // (DIAGNOSTICS-2.7, #4900; ADR 0073 as amended). A value's tag keeps
        // its content, and a bare one is a copy of nothing, a blank too.
        if self.made_blank(t, e) {
            let p = self.rd.own_row(t, e).extend.expect("made from a reference");
            let shown = self.ar.ref_display(self.rd.dast, p);
            self.box_in_place(t, e, Error::BoxedReferent(shown));
            return;
        }
        // A tag made from what such a container holds, which isn't made, is
        // made from nothing (#4900).
        if let Some(p) = self.rd.own_row(t, e).extend
            && let Some((rt, re)) = self.rd.read_target(&self.ar, t, p)
            && self.within_made_blank(rt, re)
        {
            let node = self.ar.refs[p.index()].node;
            *self.ar.ref_mut(p) = RefPlan::nothing(node);
        }
        // A value's tag made from a box or a prop of one (`<text
        // extend="$bad"/>`, `<integer extend="$s.numItems"/>`, each in
        // error), writing nothing of its own, is made from nothing:
        // missing, the error only at its cause (DIAGNOSTICS-2.4,
        // DIAGNOSTICS-2.5, #5023, #5816), as a reference to it is.
        if let Some(p) = self.rd.own_row(t, e).extend
            && !planned_as.container()
            && crate::components::PropType::Is(planned_as)
                .value_kind()
                .is_some()
            && let Some((rt, re)) = self.rd.read_target(&self.ar, t, p)
            && self.tables[rt.index()].is_box(re)
            && self.writes_nothing_of_its_own(t, e)
        {
            let node = self.ar.refs[p.index()].node;
            *self.ar.ref_mut(p) = RefPlan::nothing(node);
        }
        let mut r = self
            .plan_elem_body(t, e)
            .and_then(|()| self.check_ports(t, e));
        // A copy of a pick of one holds what is picked when it is made
        // (COPIES-1.5, #4876).
        if r.is_ok()
            && let Some(p) = self.rd.held_pick(t, e)
        {
            self.seed_what_reads(t, e, p);
        }
        if r.is_ok() {
            self.seed_initial_value(t, e);
        }
        // A copy of a value in error, writing nothing of its own, is
        // missing, not a box: it shows the blank, and the error is reported
        // once, at its cause (DIAGNOSTICS-2.5, VALUES-1.2, #3668). It
        // extends nothing. One that writes attributes or children of its
        // own is boxed as its referent's reader (ADR 0027).
        if matches!(r, Err(Error::BoxedReferent(_)))
            && let Some(p) = self.rd.own_row(t, e).extend
            && self.ar.refs[p.index()].prop.is_none()
            && !planned_as.container()
            && crate::components::PropType::Is(planned_as)
                .value_kind()
                .is_some()
            && self.writes_nothing_of_its_own(t, e)
        {
            let q = self.ar.ref_mut(p);
            q.steps = vec![Step::Nothing];
            q.hops = 0;
            self.tables[t.index()].plans[e.index()].extend = Some(p);
            self.plan_bare_copy(t, e);
            r = self.check_ports(t, e);
        }
        if r.is_ok() {
            r = self.attempts_where_shown(t, e, planned_as);
        }
        // Boxed where it fails; what reads it reads the box.
        if let Err(error) = r {
            self.box_in_place(t, e, error);
        }
    }

    /// Whether element `e` of template `t` is a container made from a
    /// reference that names nothing, with content of its own: made without
    /// it, a blank, what is written in it not made (DIAGNOSTICS-2.7,
    /// #4900).
    fn made_blank(&self, t: TemplateId, e: ElemId) -> bool {
        let row = self.rd.own_row(t, e);
        row.extend
            .is_some_and(|p| self.ar.refs[p.index()].names_nothing())
            && !row.cloned
            && row.node != NodeId::NONE
            && self.rd.dast.kind(row.node) == NodeKind::Element
            && row.component_type.container()
            && self.writes_content(row.node)
    }

    /// Whether element `e` of template `t` is written in a container
    /// [`Self::made_blank`], which doesn't make it.
    fn within_made_blank(&self, t: TemplateId, e: ElemId) -> bool {
        let mut at = self.rd.own_row(t, e).name_scope;
        while at != ROOT_SCOPE {
            if self.made_blank(t, at) {
                return true;
            }
            at = self.rd.own_row(t, at).name_scope;
        }
        false
    }

    /// The list element `e` of template `t` is written to copy, writing
    /// nothing of its own, where it holds clones of the components written
    /// in it: that list as written, and the copies on the way to `e`.
    fn list_copied(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<((TemplateId, ElemId), Vec<CopyMap>)> {
        let row = self.rd.own_row(t, e);
        let ty = row.component_type;
        let list = ty.lists_entries() || super::outline::is_whole(ty);
        if row.cloned || !row.copy.unlinked() || !list || self.rd.held_copy(t, e).is_some() {
            return None;
        }
        let map = self.clones.maps.get(&(t, e)).filter(|m| m.unlinked)?;
        if !self.writes_nothing_of_its_own(t, e) {
            return None;
        }
        #[allow(clippy::iter_over_hash_type, reason = "one element maps to the copy")]
        let from = (map.elems.iter()).find_map(|(&x, &y)| (y == e).then_some((map.from, x)))?;
        // An extend of the list it is a copy of gives it what it writes.
        let mut at = self.rd.read_target(&self.ar, t, row.extend?)?;
        while at != from {
            if !self.writes_nothing_of_its_own(at.0, at.1) {
                return None;
            }
            let p = self.rd.own_row(at.0, at.1).extend?;
            at = self.rd.read_target(&self.ar, at.0, p)?;
        }
        let (w, mut maps) = match self.clones.origin(from.0, from.1) {
            Some((w, maps)) => (w, maps.into_iter().cloned().collect()),
            None => match self.list_copied(from.0, from.1) {
                Some(of) => of,
                None => (from, Vec::new()),
            },
        };
        maps.push(map.clone());
        let same = self.rd.own_row(w.0, w.1).planned_as == row.planned_as;
        same.then_some((w, maps))
    }

    /// Whether element `e`, written in the source, writes no attribute
    /// but its name and its `copy` or `extend`, and no content.
    fn writes_nothing_of_its_own(&self, t: TemplateId, e: ElemId) -> bool {
        let d = self.rd.dast;
        let el = self.rd.own_row(t, e).node;
        el != NodeId::NONE
            && d.attrs(el).all(|a| {
                let n = d.attr_name(a);
                n == "name" || crate::dast::is_extend_attr(n)
            })
            && d.children(el).iter().all(|&n| self.rd.is_not_content(n))
    }

    /// The element clone `e` copies, when a module's attribute gives that
    /// element's content in the module copy `e` is in (ADR 0117): the
    /// referent of `e`'s original, followed into this copy through the
    /// copies' maps. Its original's plan read the default's content, so
    /// `e` is planned from that element's record instead.
    fn given_content_copied(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let ((wt, w), maps) = self.clones.origin(t, e)?;
        let p = self.rd.own_row(wt, w).extend?;
        let mut r = self.rd.plan_elem_target(&self.ar, wt, p)?;
        for map in maps {
            r = *map.elems.get(&r)?;
        }
        let same_type = self.rd.own_row(t, r).planned_as == self.rd.own_row(t, e).planned_as;
        (r != e && same_type && self.rd.module_attr(&self.ar, t, r).is_some()).then_some(r)
    }

    /// The component a module's attribute gives of `e`, where it is one
    /// reference to a component of `e`'s type and that type has no value a
    /// reference reads (`L="$k"`, two lines): `e` is that component, as an
    /// extend of it is.
    pub(super) fn given_component(&mut self, t: TemplateId, e: ElemId) -> Option<RefId> {
        let ty = self.rd.own_row(t, e).planned_as;
        if ty.def().extend_value.is_some() || ty.def().flags.container {
            return None;
        }
        let (_, a) = self.rd.module_attr(&self.ar, t, e)?;
        let m = self.rd.single_macro(a)?;
        let scope = self.rd.module_attr_scope(&self.ar, t, e);
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m).ok()?;
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let of = self.rd.ref_target_type(&self.ar, t, p).ok()??;
        (of == ty && self.given_referent(t, p).is_some()).then_some(p)
    }

    /// What a module's attribute gives of the component that clone `e`'s
    /// original extends or copies, itself or through others of its type,
    /// in the module's copy that `e` is in. None where nothing does.
    pub(super) fn given_upstream(&mut self, t: TemplateId, e: ElemId) -> Option<GivenHere> {
        let ty = self.rd.own_row(t, e).planned_as;
        let ((wt, w), maps) = self.clones.origin(t, e)?;
        let mut at = w;
        let mut pasted = self.rd.own_row(wt, w).copy.unlinked();
        // Most clones are of what extends nothing.
        self.rd.own_row(wt, w).extend?;
        let maps: Vec<CopyMap> = maps.into_iter().cloned().collect();
        let mut remap = remap::Remap::new(*self.rd, maps, true);
        for _ in 0..16 {
            let p = self.rd.own_row(wt, at).extend?;
            if self.ar.refs[p.index()].prop.is_some() {
                return None;
            }
            let (kt, declared) = self.rd.read_target(&self.ar, wt, p)?;
            if self.rd.own_row(kt, declared).planned_as != ty {
                return None;
            }
            let q = remap.reference(&mut self.ar, p);
            let clone = self.rd.read_target(&self.ar, t, q)?;
            if clone != (kt, declared)
                && let Some((_, attr)) = self.rd.module_attr(&self.ar, clone.0, clone.1)
            {
                let reads = ty.def().extend_value.is_some();
                // A type whose value no one reference is (a line) takes the
                // content too, and shares what is given in it.
                pasted |= !reads;
                // Its references name, from where the original is, what they
                // name from the clone: none, or in a copy of the module
                // where the module is.
                let d = self.rd.dast;
                let nodes = d.attr_children(attr);
                let names_alike =
                    clone.0 == kt || nodes.iter().all(|&n| d.kind(n) == NodeKind::Text);
                if pasted && !names_alike {
                    if !reads {
                        // Refused where the chain reaches it.
                        self.given_component(clone.0, clone.1)?;
                        return Some(GivenHere {
                            declared: (kt, declared),
                            clone,
                            attr,
                            pasted,
                        });
                    }
                    pasted = false;
                }
                return Some(GivenHere {
                    declared: (kt, declared),
                    clone,
                    attr,
                    pasted,
                });
            }
            if kt != wt {
                return None;
            }
            at = declared;
            pasted |= self.rd.own_row(wt, at).copy.unlinked();
        }
        None
    }

    /// Whether clone `e` of a `copy` counts what its original does not: a
    /// literal attribute (a select's `numToSelect`) read through a
    /// reference to what a module's attribute gives, which a copy of the
    /// module passes anew (ADR 0028 as amended, ADR 0117). Its original's
    /// plan has the original's count, so `e` is planned from its own
    /// record ([`Self::plan_own_record`]): a copy chooses again
    /// (COPIES-1.1).
    /// A choice in a copy of a choice input chooses as the copy does, one
    /// or several (`selectMultiple` written on the copy).
    /// Attribute `name` of the element `e` is in, past the structures
    /// between (a pretzel's `mode`, past its arranger): as written there,
    /// or on what it is a copy of, nearest first. `Some(None)` for one
    /// written otherwise than as a literal.
    pub(super) fn copied_attr_above(
        &self,
        t: TemplateId,
        e: ElemId,
        name: &str,
    ) -> Option<Option<String>> {
        let (mut t, mut e) = (t, e);
        let (mut pt, mut pe) = loop {
            let (at, ae, row) = self.rd.enclosing_row(t, e)?;
            if row.component_type.structure_kind().is_none() {
                break (at, ae);
            }
            (t, e) = (at, ae);
        };
        let ty = self.rd.referent_row(pt, pe).component_type;
        for _ in 0..16 {
            let row = self.rd.referent_row(pt, pe);
            let written = row.written();
            if written != NodeId::NONE
                && let Some(a) = self.rd.dast.attr_peek(written, name)
            {
                return Some(self.rd.attr_text(a));
            }
            let p = row.extend?;
            if self.ar.refs[p.index()].prop.is_some() {
                return None;
            }
            let (nt, ne) = self.rd.read_target(&self.ar, pt, p)?;
            if self.rd.referent_row(nt, ne).component_type != ty || (nt, ne) == (pt, pe) {
                return None;
            }
            (pt, pe) = (nt, ne);
        }
        None
    }

    fn counts_its_own(&self, t: TemplateId, e: ElemId) -> bool {
        let ty = self.rd.own_row(t, e).planned_as;
        if !matches!(Self::planner(ty), Planner::Plan(_)) {
            return false;
        }
        let Some(((wt, w), _)) = self.clones.origin(t, e) else {
            return false;
        };
        if ty.plays(crate::components::Role::Choice) {
            let several = |t: TemplateId, e: ElemId| {
                let (at, input, _) = self.rd.enclosing_row(t, e)?;
                let record = self.choice_input_record(at, input)?;
                Some(crate::components::inputs::choice_input::selects_multiple(
                    &record,
                ))
            };
            return several(t, e) != several(wt, w);
        }
        // A pretzel's problem, in a copy of a pretzel that writes another
        // mode: its box is its circuit's first or not (#5501).
        if ty.plays(crate::components::Role::PretzelProblem) {
            return self.copied_attr_above(t, e, "mode") != self.copied_attr_above(wt, w, "mode");
        }
        if self.rd.own_row(t, e).copy != CopyKind::Copy {
            return false;
        }
        let (Some(mine), Some(theirs)) =
            (self.parsed.record_ref(t, e), self.parsed.record_ref(wt, w))
        else {
            return false;
        };
        ty.def().attributes.iter().enumerate().any(|(i, d)| {
            matches!(
                d.kind,
                crate::components::AttrKind::Literal { .. } | crate::components::AttrKind::Limit
            ) && mine.literal_at(i) != theirs.literal_at(i)
        })
            // Or, of a type that draws, an attribute's reference names a
            // component a module's attribute gives other content than its
            // original's: what the original's plan read as text at the
            // load (a select's letters to exclude) is the copy's own
            // (#4944). Another's plan (a circle's) reads nothing so.
            || !matches!(self.rd.own_row(t, e).body, Body::Repeat { .. })
                && ty.creates_variants().is_some()
                && (mine.value_references().into_iter())
                .zip(theirs.value_references())
                .any(|(q, r)| self.module_giver(t, q) != self.module_giver(wt, r))
    }

    /// The module attribute that gives the content of the component
    /// reference `q` names by a path of names alone, if one declared in a
    /// `<moduleAttributes>`: None for anything else, Some(None) for the
    /// default.
    fn module_giver(&self, t: TemplateId, q: RefId) -> Option<Option<AttrId>> {
        let plan = &self.ar.refs[q.index()];
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let &Step::Elem(x) = plan.steps.last()? else {
            return None;
        };
        let rt = self.rd.template_up(t, plan.hops);
        (self.rd.declares_module_attr(&self.ar, rt, x))
            .then(|| self.rd.module_attr(&self.ar, rt, x).map(|(_, a)| a))
    }

    /// Plans clone `e` from its own record, parsed where it sits as an
    /// element written there is ([`Reader::clone_counted_record`]):
    /// nothing of its original's plan is read.
    fn plan_own_record(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Planner::Plan(plan) = Self::planner(self.rd.own_row(t, e).planned_as) else {
            unreachable!("counts_its_own takes only a planner's types");
        };
        let record = self.parsed.record(t, e)?;
        let mut ctx = ctx::PlanCtx::new(self, t, e, record, Vec::new(), None);
        let wiring = plan(&mut ctx)?;
        let wiring = ctx.with_count_read(wiring)?;
        self.store_wiring(t, e, wiring);
        Ok(())
    }

    /// Plans clone `e` as a copy of element `r`, whose content a module's
    /// attribute gives: `r`'s record and text, pasted (COPIES-1.5). A
    /// copy shares nothing, so nothing else is planned.
    fn plan_copy_of_given(&mut self, t: TemplateId, e: ElemId, r: ElemId) -> Result<()> {
        let ty = self.rd.own_row(t, e).planned_as;
        let Planner::Plan(plan) = Self::planner(ty) else {
            // A type planned from its table reads `r`, and what `r` stands
            // on, as a copy reads its referents.
            let sites = match self.rd.own_row(t, r).extend {
                Some(p) => self.copy_sites(t, r, p),
                None => None,
            }
            .unwrap_or_else(|| vec![self.own_site(t, r)]);
            return self.plan_table_at(t, e, None, false, sites);
        };
        // `r`'s record over what `r` stands on, as a copy of `r` inherits
        // it; what it holds is planned where each link sits.
        let record = self.parsed.record(t, r)?;
        let (record, bases, inherited_math) = match self.rd.own_row(t, r).extend {
            Some(p) => match self.extend_referent(t, p) {
                Some(first) => {
                    let (record, inherited) = self.inherit(t, r, p, first, record)?;
                    (record, inherited.bases, inherited.math)
                }
                None => (record, Vec::new(), None),
            },
            None => (record, Vec::new(), None),
        };
        let math = match (inherited_math, self.parsed.math(t, r)) {
            (Some(math), _) => Some(math),
            (None, Some(Ok(math))) => Some(math.clone()),
            (None, Some(Err(error))) => return Err(error.clone()),
            (None, None) => None,
        };
        let mut ctx = ctx::PlanCtx::new(self, t, e, record, bases, math);
        let wiring = plan(&mut ctx)?;
        let wiring = ctx.with_count_read(wiring)?;
        self.store_wiring(t, e, wiring);
        Ok(())
    }

    /// Stores `wiring` as element `e`'s plan: its props and list, and its
    /// given leaves where it has any.
    fn store_wiring(&mut self, t: TemplateId, e: ElemId, wiring: ElemWiring) {
        if !wiring.given().is_empty() {
            self.planned.given.insert((t, e), wiring.given().clone());
        }
        let capped = wiring.capped().to_vec();
        let count_read = wiring.count_read;
        let (props, list) = wiring.finish();
        let adds_or_cuts =
            self.rd.own_row(t, e).component_type.lists_points() && self.adds_or_cuts_entries(t, e);
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.adds_or_cuts = adds_or_cuts;
        plan.set_capped(capped);
        plan.set_count_read(count_read);
        plan.props = props;
        plan.list = list;
    }

    /// Every prop of element `e` its type declares a number and plans
    /// from an attribute, written as one reference to a list's entry that
    /// may hold math (`upperValue="$l[1]"`): the number that cell holds,
    /// its expression evaluated ([`Flow::ValueOf`], picked by the type
    /// pass), through a hidden port, as a point's coordinate is
    /// (`PlanCtx::entry_number`). A cell that holds math holds a handle,
    /// which is no number: read as one, it was a silent wrong value. A
    /// request inverts through it to the entry. An attribute a planner
    /// reads is read so where it is parsed (`plan_scalar`).
    fn plan_entry_numbers(&mut self, t: TemplateId, e: ElemId) {
        let component_type = self.rd.own_row(t, e).component_type;
        let n = component_type.prop_defs().len();
        for pi in 0..n {
            let def = component_type.prop_defs()[pi];
            // A planner's own props are its to plan; the attributes it
            // reads are read as numbers where they are parsed
            // (`plan_scalar`).
            if !matches!(def.from, PropFrom::Attribute) {
                continue;
            }
            if !component_type
                .prop_type(def.name)
                .is_some_and(crate::components::PropType::is_number)
            {
                continue;
            }
            let plan = &self.tables[t.index()].plans[e.index()];
            let Some(&Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))) = plan.props.get(pi)
            else {
                continue;
            };
            // A whole cell (`length="$n"` of a math input) the type pass
            // reads as a number already.
            if self.ar.refs[p.index()].entries.is_empty()
                || !matches!(
                    self.rd.ref_value_kind(&self.ar, t, p),
                    None | Some(ValueKind::Math)
                )
            {
                continue;
            }
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            let held = Port::table(props.len());
            let source = std::mem::replace(&mut props[pi], Source::value_of(held, held));
            props.push(source);
        }
    }

    /// Plans element `e`, and what holds it beside its plans, or the error
    /// that boxes it.
    fn plan_elem_body(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        if let Err(error) = self.plan_elem_inner(t, e) {
            self.report_point_settings(t, e);
            return Err(error);
        }
        self.boolean_never_missing(t, e);
        self.words_in_its_language(t, e);
        self.plan_anchor(t, e)?;
        self.hide_condition(t, e)?;
        self.hide_as_copied(t, e);
        self.hide_of_content_extend(t, e);
        self.hide_as_the_one_shown(t, e);
        self.hide_with_group_of_one(t, e);
        self.hide_while_withheld(t, e);
        self.plan_display(t, e)?;
        self.container_settings(t, e);
        self.texts_by_container(t, e);
        self.hide_with_choice(t, e);
        self.plan_entry_numbers(t, e);
        self.plan_label(t, e)?;
        self.missing_with_its_component(t, e);
        self.plan_links(t, e)?;
        let hold = crate::trace::tally("hold").run(|| self.plan_hold(t, e))?;
        self.tables[t.index()].plans[e.index()].hold = hold;
        crate::trace::tally("style").run(|| self.plan_style_number(t, e))?;
        self.plan_style_overrides(t, e)?;
        Ok(())
    }

    /// The ports a setting of a bare extend of an input is computed in
    /// (`hide="$n=4"`), moved to its source, or to the element around it:
    /// such a copy has its source's ports, and none past them
    /// (`ListLen::AsReferent`, #4989). They read there what they read here,
    /// as the two are of one template; where its template has neither, the
    /// setting is refused.
    fn settings_held_around(&mut self) {
        for t in 0..self.tables.len() {
            let t = TemplateId::from_index(t);
            for e in 0..self.tables[t.index()].plans.len() {
                let e = ElemId::from_index(e);
                let ty = self.rd.own_row(t, e).component_type;
                let n = ty.prop_defs().len();
                let tb = &self.tables[t.index()];
                let plan = &tb.plans[e.index()];
                if !ty.def().flags.drawn_extend_is_bare
                    || plan.list != ListLen::AsReferent
                    || plan.props.len() <= n
                    || tb.is_box(e)
                    || plan.props[n..]
                        .iter()
                        .any(|s| matches!(s, Source::Leaf(Leaf::Given(..))))
                {
                    continue;
                }
                let holds = |this: &Self, h: ElemId| {
                    let tb = &this.tables[t.index()];
                    tb.plans[h.index()].list != ListLen::AsReferent && !tb.is_box(h)
                };
                // Its source, by which it stands or falls.
                let mut holder = None;
                let mut at = e;
                for _ in 0..64 {
                    let Some(p) = self.tables[t.index()].plans[at.index()].extend else {
                        break;
                    };
                    let Some(crate::compile::Referent::Here(r)) = self.extend_referent(t, p) else {
                        break;
                    };
                    if holds(self, r) {
                        holder = Some(r);
                        break;
                    }
                    at = r;
                }
                // Else what it sits in.
                let mut around = self.rd.enclosing_row(t, e);
                while let Some((at, h, _)) = around
                    && at == t
                    && holder.is_none()
                {
                    holder = holds(self, h).then_some(h);
                    around = self.rd.enclosing_row(at, h);
                }
                let Some(h) = holder else {
                    self.box_in_place(
                        t,
                        e,
                        Error::Unsupported(format!(
                            "an extend of a <{}> with an attribute that is computed: give the attribute a value, or a reference to a boolean that computes it",
                            ty.tag()
                        )),
                    );
                    continue;
                };
                let plans = &mut self.tables[t.index()].plans;
                let mut made = plans[e.index()].props.split_off(n);
                let first = plans[h.index()].props.len();
                for source in &mut made {
                    source.move_ports(n, first, e);
                }
                for source in &mut plans[e.index()].props {
                    source.read_ports_of(n, first, h);
                }
                plans[h.index()].props.extend(made);
            }
        }
    }

    /// Every element planned with more ports than one holds
    /// ([`crate::limits::MAX_PORTS`]), wherever it was planned, refused:
    /// boxed at its answer, which reads its ports, or else at itself or
    /// the nearest element written in the source around it.
    fn refuse_past_max_ports(&mut self) {
        let mut over = Vec::new();
        for (t, tb) in self.tables.iter().enumerate() {
            for (e, plan) in tb.plans.iter().enumerate() {
                let e = ElemId::from_index(e);
                if plan.props.len() > crate::limits::MAX_PORTS && !tb.is_box(e) {
                    over.push((TemplateId::from_index(t), e));
                }
            }
        }
        for (t, e) in over {
            if self.tables[t.index()].plans[e.index()].props.len() <= crate::limits::MAX_PORTS {
                continue; // boxed with an answer already
            }
            let Err(error) = self.check_ports(t, e) else {
                continue;
            };
            let (mut at, mut ae) = (t, e);
            let mut target = (self.rd.own_row(t, e).node != NodeId::NONE).then_some((t, e));
            while let Some((pt, pe, row)) = self.rd.enclosing_row(at, ae) {
                if row.component_type.tag() == "answer" {
                    target = Some((pt, pe));
                    break;
                }
                if target.is_none() && row.node != NodeId::NONE {
                    target = Some((pt, pe));
                }
                (at, ae) = (pt, pe);
            }
            let (bt, be) = target.unwrap_or((t, e));
            self.box_in_place(bt, be, error);
        }
    }

    /// Element `e` planned with no more ports than one holds
    /// ([`crate::limits::MAX_PORTS`]); else refused, naming the limit.
    fn check_ports(&self, t: TemplateId, e: ElemId) -> Result<()> {
        let n = self.tables[t.index()].plans[e.index()].props.len();
        if n <= crate::limits::MAX_PORTS {
            return Ok(());
        }
        Err(Error::TooLarge(format!(
            "this <{}> needs {n} values to compute, more than the {} one element holds; split it into several (fewer cases, choices or conditions in each)",
            self.rd.own_row(t, e).planned_as.tag(),
            crate::limits::MAX_PORTS
        )))
    }

    /// Whether reference `p` of template `t` names a `<list>` written as
    /// one, no extend itself: one whose `type` could be written there
    /// (`sourceIsList` of `doenet-e0056`).
    fn names_a_written_list(&self, t: TemplateId, p: RefId) -> bool {
        let Some(&Step::Elem(x)) = self.ar.refs[p.index()].steps.last() else {
            return false;
        };
        let rt = self.rd.template_up(t, self.ar.refs[p.index()].hops);
        let row = self.rd.referent_row(rt, x);
        !row.node.is_none() && row.extend.is_none() && self.rd.dast.str(row.node) == "list"
    }

    /// An `extend` of a tag that makes its own content, writing an
    /// attribute that decides what it makes: `doenet-e0056`
    /// (REFERENCES-1.9). One of how it looks is the extend's own.
    fn refuse_extend_attributes(&self, t: TemplateId, e: ElemId) -> Result<()> {
        const MAKERS: &[&str] = &[
            "collect",
            "intersection",
            "lorem",
            // Its problems arranged in its mode (#5500).
            "pretzel",
            "samplePrimeNumbers",
            "sampleMultivariateRandomNumber",
            "sampleRandomNumbers",
            "selectFromSequence",
            "selectPrimeNumbers",
            "selectRandomNumbers",
            "sequence",
            "shuffle",
            "sort",
            "sortIndices",
            "split",
            "substitute",
        ];
        const LOOKS: &[&str] = &[
            "asList",
            "avoidScientificNotation",
            "disabled",
            "displayBlanks",
            "displayDecimals",
            "displayDigits",
            "displaySmallAsZero",
            "fixed",
            "fixLocation",
            "hide",
            "padZeros",
            "styleNumber",
        ];
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let ty = row.planned_as;
        if row.cloned
            || row.node == NodeId::NONE
            || d.kind(row.node) != crate::dast::NodeKind::Element
            || !MAKERS.contains(&d.str(row.node))
            || d.copy_kind(row.node) != Some(CopyKind::Extend)
            || row
                .extend
                .is_some_and(|p| self.ar.refs[p.index()].names_nothing())
        {
            return Ok(());
        }
        let Some(m) = d
            .attr_peek(row.node, "extend")
            .and_then(|a| self.rd.single_macro(a))
        else {
            return Ok(());
        };
        let among = |names: &[&str], n: &str| names.iter().any(|x| crate::dast::same_attr(x, n));
        // As the tag declares it: one that follows a value may be of a
        // type that reads it otherwise (a repeat).
        let of_tag = ComponentType::from_tag(d.str(row.node));
        // Each is an error of its own, the element boxed once
        // (DIAGNOSTICS-2.3, #4987).
        let mut errors = Vec::new();
        for a in d.attrs(row.node) {
            let n = d.attr_name(a);
            let declares = |ty: ComponentType| {
                let mut all = ty.def().attributes.iter();
                all.any(|x| crate::dast::same_attr(x.name, n))
            };
            // A sampler's `variantDeterminesSeed` decides its draws too,
            // read as written (#4985).
            let read_as_written = crate::components::read_as_written(d.str(row.node), n);
            // A pretzel's problems are arranged by its `mode` alone;
            // its weight and its grading are the extend's own (#5500).
            let pretzel_own = d.str(row.node) == "pretzel" && !crate::dast::same_attr("mode", n);
            if (declares(ty) || of_tag.is_some_and(declares) || read_as_written)
                && !among(LOOKS, n)
                && !pretzel_own
            {
                errors.push(Error::ExtendAttributeChangesContent {
                    attribute: n.to_string(),
                    referent: format!("${}", d.macro_written(m)),
                    tag: d.str(row.node).to_string(),
                    source_is_list: None,
                });
            }
        }
        match errors.len() {
            0 => Ok(()),
            1 => Err(errors.pop().expect("one")),
            _ => Err(Error::Several(errors)),
        }
    }

    /// How a math's text is read decides what it holds, so an extend can't
    /// say it, whatever its value: an error at each such attribute
    /// (REFERENCES-1.9), and what decides how a math input's entry is read,
    /// which an extend of it, the same input, reads too
    /// (mathInput.reading-settings, #6018). One of a text is the first to
    /// read it as math.
    fn refuse_reading_attributes(&self, t: TemplateId, e: ElemId) -> Result<()> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        if row.cloned
            || row.node.is_none()
            || d.kind(row.node) != crate::dast::NodeKind::Element
            || d.copy_kind(row.node) != Some(CopyKind::Extend)
        {
            return Ok(());
        }
        const ENTRY_READS: &[&str] = &["unionFromU", "removeStrings", "list"];
        let reads: &[&[&str]] = match ComponentType::from_tag(d.str(row.node)) {
            // A math input, which alone takes strings out of an entry.
            Some(ty) if (ty.def().attributes.iter()).any(|a| a.name == "removeStrings") => {
                &[&crate::dast::MATH_READS, ENTRY_READS]
            }
            Some(ty)
                if !ty.is_input()
                    && ty.def().machinery != Some(crate::components::Machinery::Answer) =>
            {
                &[&crate::dast::MATH_READS]
            }
            _ => return Ok(()),
        };
        let (Some(p), Some(m)) = (
            row.extend,
            (d.attr_peek(row.node, "extend")).and_then(|a| self.rd.single_macro(a)),
        ) else {
            return Ok(());
        };
        if self.ar.refs[p.index()].names_nothing()
            || self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text)
        {
            return Ok(());
        }
        let mut errors: Vec<Error> = (d.attrs(row.node))
            .map(|a| d.attr_name(a))
            .filter(|n| {
                (reads.iter().copied().flatten()).any(|read| crate::dast::same_attr(read, n))
            })
            .map(|n| Error::AtAttr {
                attr: n.to_string(),
                error: Box::new(Error::ExtendAttributeChangesContent {
                    attribute: n.to_string(),
                    referent: format!("${}", d.macro_written(m)),
                    tag: d.str(row.node).to_string(),
                    source_is_list: None,
                }),
            })
            .collect();
        match errors.len() {
            0 => Ok(()),
            1 => Err(errors.pop().expect("one")),
            _ => Err(Error::Several(errors)),
        }
    }

    /// A list's `type` (a chart's too) decides how its entries are read,
    /// which an extend, the same list again, can't change: an error at it,
    /// even naming the
    /// source's type (LISTS-2.8, #3075), and at an extend of what is no
    /// list written (a text's `words`, a `<sequence>`, a `<math>`), which
    /// outlining may have made a list of it.
    fn refuse_list_type(&self, t: TemplateId, e: ElemId) -> Result<()> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        if row.cloned
            || row.node.is_none()
            || d.kind(row.node) != crate::dast::NodeKind::Element
            || d.copy_kind(row.node) != Some(CopyKind::Extend)
            || !(d.str(row.node) == "list"
                || crate::components::ComponentType::from_tag(d.str(row.node)).is_some_and(|w| {
                    w.def().children.kind == crate::components::ChildrenKind::List
                        && w.typing()
                            .is_none_or(|t| t.kind != crate::components::types::TypeKind::Value)
                }))
        {
            return Ok(());
        }
        let Some(a) = d.attr_peek(row.node, "type") else {
            return Ok(());
        };
        let extend = row.extend;
        if extend.is_some_and(|p| self.ar.refs[p.index()].names_nothing()) {
            return Ok(());
        }
        let Some(m) = (d.attr_peek(row.node, "extend")).and_then(|x| self.rd.single_macro(x))
        else {
            return Ok(());
        };
        let attribute = d.attr_name(a).to_string();
        Err(Error::AtAttr {
            attr: attribute.clone(),
            error: Box::new(Error::ExtendAttributeChangesContent {
                attribute,
                referent: format!("${}", d.macro_written(m)),
                tag: d.str(row.node).to_string(),
                source_is_list: Some(extend.is_some_and(|p| self.names_a_written_list(t, p))),
            }),
        })
    }

    /// An `extend` written in the source, of a type whose value is made
    /// from its content (math text, a value, a list's entries, notation),
    /// with text or references of its own: `doenet-e0057` (REFERENCES-1.9).
    fn refuse_extend_children(&self, t: TemplateId, e: ElemId) -> Result<()> {
        use crate::components::ChildrenKind;
        let row = self.rd.own_row(t, e);
        let ty = row.planned_as;
        let (Some(p), false, CopyKind::Extend) = (row.extend, row.node.is_none(), row.copy) else {
            return Ok(());
        };
        // An extend that names nothing extends nothing, and is planned
        // from its own record (ADR 0073): its error is at the reference.
        if row.cloned || matches!(self.ar.refs[p.index()].steps[..], [Step::Nothing]) {
            return Ok(());
        }
        let d = self.rd.dast;
        // A `<label>`, a `<shortDescription>` or a `<description>` its tag
        // takes none of, and nothing else: an error, so it is removed
        // (#5037). One beside other content is that content's error.
        let presentation = |k: NodeId| {
            d.kind(k) == crate::dast::NodeKind::Element
                && matches!(d.str(k), "label" | "shortDescription" | "description")
        };
        let taken = |tag: &str| match tag {
            "description" => ty.def().needs.is_some(),
            tag => ty.takes_child(tag),
        };
        let kids = d.children(row.node);
        let mut not_taken: Vec<&str> = Vec::new();
        let only_presentation = kids.iter().all(|&k| match d.kind(k) {
            crate::dast::NodeKind::Text => d.str(k).trim().is_empty(),
            crate::dast::NodeKind::Other => true,
            _ if presentation(k) => {
                if !taken(d.str(k)) && !not_taken.contains(&d.str(k)) {
                    not_taken.push(d.str(k));
                }
                true
            }
            _ => false,
        });
        // A list reads what it can as its entries (a list of texts, a
        // label), and refuses the rest itself (LISTS-1.4).
        let a_list = ty.def().children.kind == crate::components::ChildrenKind::List
            || crate::components::ComponentType::from_tag(d.str(row.node))
                .is_some_and(|w| w.def().children.kind == crate::components::ChildrenKind::List);
        if only_presentation && !not_taken.is_empty() && !a_list {
            return Err(Error::ExtendPresentationNotTaken {
                referent: format!("${}", self.ar.ref_display(d, p)),
                tag: d.str(row.node).to_string(),
                children: not_taken
                    .iter()
                    .map(|c| format!("<{c}>"))
                    .collect::<Vec<_>>()
                    .join(", "),
            });
        }
        // A list written as its entries takes more in its extend, after
        // the source's (REFERENCES-1.9); one made from its attributes (a
        // `<sequence>`) does not.
        let kind = ty.def().children.kind;
        // A value made from a list of its children (a `<max>`, an `<and>`)
        // is a value, made from its content, as a `<math>` is (#5737).
        let is_value = |w: crate::components::ComponentType| {
            w.typing()
                .is_some_and(|t| t.kind == crate::components::types::TypeKind::Value)
        };
        let value_of_list = kind == ChildrenKind::List && is_value(ty);
        let written_list = crate::components::ComponentType::from_tag(d.str(row.node))
            .is_some_and(|w| w.def().children.kind == ChildrenKind::List && !is_value(w));
        // A sort or a shuffle makes its items itself: an extend is the same
        // items, and takes no more; a piecewise function is made of the
        // functions in it, as they are.
        // So do a sortIndices, of the numbers in it, and an intersection, of
        // the objects in it (#4986); and a pretzel, of its problems (#5500).
        // A matrix input is bound to what it holds (#4937).
        let orders = ty.resolve_prop("componentOrder").is_some()
            || ty.plays(crate::components::Role::PiecewiseFunction)
            || matches!(
                d.str(row.node),
                "sortIndices" | "intersection" | "pretzel" | "matrixInput"
            );
        let makes_value = orders
            || value_of_list
            || !written_list
                && (matches!(kind, ChildrenKind::Math | ChildrenKind::Value)
                    || ty.is_notation()
                    || (ty.list().is_some() && kind != ChildrenKind::List));
        if !ty.reads_no_text() && !makes_value {
            return Ok(());
        }
        let value_content = value_of_list
            || !written_list && matches!(kind, ChildrenKind::Math | ChildrenKind::Value);
        // One a group of its children takes (a point's `<constrainToGrid>`)
        // is no content: an element no group takes is (ADR 0113).
        let group_takes = |tag: &str| {
            (ty.def().children.groups.iter())
                .any(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))
        };
        // Text and references: an element child (a `<label>`) is read
        // beside the value, not as it.
        let written = d.children(row.node).iter().any(|&k| match d.kind(k) {
            crate::dast::NodeKind::Text => !d.str(k).trim().is_empty(),
            crate::dast::NodeKind::Macro => true,
            // An element in a value made from its content (`<math>2</math>`
            // in a `<math>`) is content too (#4918).
            // A pretzel's problems are in the group the parse wraps them
            // in: content when it holds any.
            crate::dast::NodeKind::Element if d.str(k) == "_pretzelArranger" => {
                d.children(k).iter().any(|&j| match d.kind(j) {
                    crate::dast::NodeKind::Text => !d.str(j).trim().is_empty(),
                    crate::dast::NodeKind::Other => false,
                    _ => true,
                })
            }
            crate::dast::NodeKind::Element => {
                (orders || value_content && !group_takes(d.str(k)))
                    && !self.rd.is_presentation_child(k)
            }
            crate::dast::NodeKind::Other => false,
        });
        if !written {
            return Ok(());
        }
        // The reference as written, its index too (`$ml[1]`, #4730).
        let node = self.ar.refs[p.index()].node;
        let referent = match node != NodeId::NONE && d.kind(node) == crate::dast::NodeKind::Macro {
            true => d.macro_written(node),
            false => self.ar.ref_display(d, p).to_string(),
        };
        // The value a math or a text with it beside its referent is: an
        // input there is its own error (REFERENCES-1.11, #5340).
        let mut beside = Some(String::new());
        for &k in d.children(row.node) {
            match d.kind(k) {
                crate::dast::NodeKind::Text => beside = beside.map(|s| s + d.str(k)),
                crate::dast::NodeKind::Macro => {
                    beside = beside.map(|s| s + "$" + &d.macro_written(k))
                }
                crate::dast::NodeKind::Other => {}
                _ if crate::components::ComponentType::from_tag(d.str(k))
                    .is_some_and(|ty| ty.is_input()) => {}
                _ => beside = None,
            }
        }
        let held = matches!(kind, ChildrenKind::Math | ChildrenKind::Value) && !written_list;
        Err(Error::ExtendChildrenChangeContent {
            referent: format!("${referent}"),
            tag: d.str(row.node).to_string(),
            written: beside
                .filter(|s| held && is_value(ty) && !s.trim().is_empty())
                .map(|s| format!(" {}", s.trim())),
        })
    }

    /// The error of a tag that makes its own content (a `<sort>`, a
    /// `<sequence>`) made from what a choice shows, by an extend or a copy:
    /// it is made only from a reference that always names the same written
    /// tag, not one of each branch (REFERENCES-1.9, COPIES-2.4, #4743). A
    /// `<repeat>`'s is given as it is outlined.
    fn refuse_maker_of_a_choice(&self, t: TemplateId, e: ElemId) -> Result<()> {
        const MAKERS: &[&str] = &[
            "sort",
            "shuffle",
            "sortIndices",
            "sequence",
            "selectFromSequence",
            "selectPrimeNumbers",
            "selectRandomNumbers",
            "samplePrimeNumbers",
            "sampleRandomNumbers",
            "intersection",
            "substitute",
            "split",
            "lorem",
            "pretzel",
        ];
        let row = self.rd.own_row(t, e);
        let d = self.rd.dast;
        let Some(p) = row.extend.filter(|_| !row.cloned && !row.node.is_none()) else {
            return Ok(());
        };
        if d.kind(row.node) != crate::dast::NodeKind::Element
            || !self.ar.refs[p.index()]
                .steps
                .iter()
                .any(|s| matches!(s, Step::Iface(..) | Step::Item(Collection::Picks, _)))
        {
            return Ok(());
        }
        let Some(tag) = MAKERS
            .iter()
            .find(|m| m.eq_ignore_ascii_case(d.str(row.node)))
        else {
            return Ok(());
        };
        let node = self.ar.refs[p.index()].node;
        let written = if node != NodeId::NONE && d.kind(node) == crate::dast::NodeKind::Macro {
            format!("${}", d.macro_written(node))
        } else {
            format!("${}", self.ar.ref_display(d, p))
        };
        Err(Error::OnlyFromItsTag {
            tag: (*tag).into(),
            written,
        })
    }

    /// The cycle that reference `p` of element `e` closes when it names a
    /// list `e` is written in, or an entry or a property of it, or a list
    /// whose own lists are made from one: how many items the list has is
    /// then read from itself (NAMES-1.7). Marked at `mark`.
    fn reads_its_list(&self, t: TemplateId, e: ElemId, p: RefId, mark: NodeId) -> Option<Error> {
        let mut around = Vec::new();
        let mut at = self.rd.own_row(t, e).name_scope;
        while at != ROOT_SCOPE {
            around.push(at);
            at = self.rd.own_row(t, at).name_scope;
        }
        around.retain(|&x| self.is_list(t, x));
        let mut named = Vec::from_iter(self.list_named(t, p).filter(|_| !around.is_empty()));
        let mut seen = 0;
        while let Some(&list) = named.get(seen) {
            if around.contains(&list) {
                return Some(Error::CycleAt {
                    label: self.ar.ref_display(self.rd.dast, p),
                    marks: vec![mark],
                    boxes: Vec::new(),
                });
            }
            seen += 1;
            let row = self.rd.own_row(t, list);
            let within = self.rd.elem_children(t, list);
            let made = (within.iter().filter_map(|&x| self.rd.own_row(t, x).extend))
                .chain(row.extend)
                .filter_map(|q| self.list_named(t, q));
            for x in made {
                if !named.contains(&x) {
                    named.push(x);
                }
            }
        }
        None
    }

    /// The list of template `t` that reference `p` names, whole or by an
    /// entry or a property of it, not by a component written in it.
    fn list_named(&self, t: TemplateId, p: RefId) -> Option<ElemId> {
        let plan = &self.ar.refs[p.index()];
        let mut elems = plan.steps.iter().filter_map(|s| match s {
            Step::Elem(x) => Some(*x),
            _ => None,
        });
        let x = elems.next().filter(|_| plan.hops == 0)?;
        (elems.next().is_none() && self.is_list(t, x)).then_some(x)
    }

    /// Whether element `e` is a list, of values or of components.
    fn is_list(&self, t: TemplateId, e: ElemId) -> bool {
        let ty = self.rd.own_row(t, e).component_type;
        ty.lists_entries() || ty.plays(Role::ItemList)
    }

    fn plan_elem_inner(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let component_type = self.rd.own_row(t, e).planned_as;
        // Content written inside an extend of a value would make another
        // value: an error, and the element boxed (REFERENCES-1.9).
        self.refuse_maker_of_a_choice(t, e)?;
        self.refuse_extend_attributes(t, e)?;
        self.refuse_reading_attributes(t, e)?;
        self.refuse_list_type(t, e)?;
        self.refuse_extend_children(t, e)?;
        // A list made from the list it is an item of would hold itself.
        let row = self.rd.own_row(t, e);
        if component_type.lists_entries()
            && row.node != NodeId::NONE
            && let Some(p) = row.extend
            && let Some(cycle) = self.reads_its_list(t, e, p, row.node)
        {
            return Err(cycle);
        }
        // A list of a spreadsheet's places read as points: an entry each
        // (#5253).
        if let Some(places) = self.rd.grid_point_list(t, e) {
            let pieces = places
                .iter()
                .map(|&q| record::ListPiece::Reference(q))
                .collect();
            let record = self.parsed.record(t, e)?.with_entries_first(pieces);
            return self.plan_record(t, e, component_type, record, None);
        }
        // A shape over a repeat's points reads its source whether it is
        // written, an extend or a clone (ADR 0075).
        if component_type.def().machinery == Some(Machinery::OverIterations) {
            return self.plan_over_iterations(t, e);
        }
        // A clone of a copy of an element a module's attribute gives
        // content is that content pasted (COPIES-1.5, ADR 0117).
        let row = self.rd.own_row(t, e);
        if row.cloned
            && row.copy == CopyKind::Copy
            && let Some(r) = self.given_content_copied(t, e)
        {
            return self.plan_copy_of_given(t, e, r);
        }
        // A clone of a copy counting what its original does not is
        // planned from its own record (COPIES-1.1).
        if row.cloned && row.copy.unlinked() && self.counts_its_own(t, e) {
            return self.plan_own_record(t, e);
        }
        // A module's attribute is the content of the component of its name
        // (ADR 0117), read as the record a type's planner plans from.
        let module_given =
            self.rd.module_attr(&self.ar, t, e).is_some() || self.rd.child_scope(t, e) != e;
        if let Some(p) = self.given_component(t, e) {
            self.tables[t.index()].plans[e.index()].extend = Some(p);
            self.plan_bare_copy(t, e);
            // Its style number is the one the module writes on it, first.
            if let Some(pi) =
                (component_type.style_prop()).filter(|_| component_type.style_is_trailing())
                && let Some(slot) = self.tables[t.index()].plans[e.index()].props.get_mut(pi)
            {
                *slot = Source::absent();
            }
            return Ok(());
        }
        // A part it leaves out as it is in a wrapper: refused, unless it
        // shows all the rest.
        let node = self.rd.own_row(t, e).node;
        let left_out = (node != NodeId::NONE)
            .then(|| self.rd.dast.left_out(node))
            .flatten();
        if let Some((error, true)) = &left_out {
            self.ar.error_at(node, error);
        }
        match self.elem_shape(t, e)? {
            // A clone a module's attribute gives the content of: a copy of
            // its original with that content (ADR 0117).
            ElemShape::Cloned if module_given => {
                // A clone of a clone stands on the element written in the
                // source that both are clones of.
                let mut original = self.rd.own_row(t, e).extend;
                while let Some(p) = original
                    && let Some(r) = self.rd.plan_elem_target(&self.ar, t, p)
                    && self.rd.referent_row(t, r).node == NodeId::NONE
                    && self.rd.referent_row(t, r).cloned
                    && r != e
                {
                    original = self.rd.referent_row(t, r).extend;
                }
                match Self::planner(component_type) {
                    Planner::Plan(plan) => self.plan_with_extend(t, e, original, plan),
                    _ => self.plan_attrs(t, e, original),
                }
            }
            // One numbered where it is shown says its own number
            // (PROPERTIES-2.2, #4377).
            ElemShape::Cloned
                if let Some(p) = self.tables[t.index()].plans[e.index()].extend
                    && ((component_type.says_a_section_number()
                        || component_type.says_a_figure_number())
                        && self.extends_a_written_tag(t, p)
                        // Or laid out by the `<sbsGroup>` it is in (#5752).
                        || self.laid_out_where_it_stands(t, e, p)) =>
            {
                self.plan_container_copy(t, e, p)
            }
            // Every public prop aliases the original's; nothing else to
            // plan.
            ElemShape::Cloned => {
                self.plan_bare_copy(t, e);
                // A clone of a repeat whose items follow its table (ADR
                // 0091) wires its own item from its aliased table.
                if matches!(self.rd.own_row(t, e).body, Body::Repeat { .. }) {
                    self.plan_iteration_names(t, e);
                }
                Ok(())
            }
            // The synthesized root; the other synthesized elements are
            // planned by what owns them and never reach here.
            ElemShape::Synthetic => self.plan_synthetic(t, e),
            ElemShape::ContentOf(p) => self.plan_content_of(t, e, p),
            ElemShape::ExtendProp(p) => {
                self.plan_extend_prop(t, e, p)?;
                self.extended_on_blank(t, e, p)?;
                self.tables[t.index()].plans[e.index()].set_settings(Some(SettingsOf {
                    from: p,
                    entry: None,
                }));
                // A structure planned from a prop (a text's pieces, #2988)
                // has the item its type declares.
                if matches!(self.rd.own_row(t, e).body, Body::Repeat { .. }) {
                    self.plan_iteration_names(t, e);
                }
                Ok(())
            }
            // A choice records its input's submissions, so only a copy
            // writes it again (ANSWERS-2.2).
            ElemShape::ContainerCopy(_) | ElemShape::ByType(Some(_))
                if component_type.plays(Role::Choice)
                    && let Some(error) =
                        self.made_by_reference(self.rd.own_row(t, e).node, "choiceInput") =>
            {
                Err(error)
            }
            ElemShape::ContainerCopy(p) => self.plan_container_copy(t, e, p),
            // A type that cannot be extended (a choice) is refused before
            // anything plans it (ADR 0034).
            // A select outlined again from its referent's DoenetML, with
            // its picks (ADR 0140), is planned as written.
            ElemShape::ByType(Some(_))
                if component_type.def().flags.not_extendable
                    && !matches!(self.rd.own_row(t, e).body, Body::Choice(_)) =>
            {
                Err(Error::BannedFor {
                    reason: "names",
                    message: format!(
                        "extend on a <{}>: reference its interface names instead",
                        component_type.tag()
                    ),
                })
            }
            // One only its owner reads, built where it is named in its
            // owner (`named_in_owner`): its planner reads its attributes
            // back for references, as its owner reads them.
            ElemShape::ByType(extend)
                if component_type.named_in_owner()
                    && let Planner::Plan(plan) = Self::planner(component_type)
                    && self.rd.enclosing_row(t, e).is_some_and(|(_, _, row)| {
                        component_type.owned_within(row.component_type)
                    }) =>
            {
                self.plan_with_extend(t, e, extend, plan)
            }
            ElemShape::ByType(Some(_)) if let Some(r) = self.copied_clone(t, e) => {
                self.plan_copy_of_clone(t, e, r);
                Ok(())
            }
            // An extend of one whose boxes are inputs it owns (a fraction
            // input's): those it would share are not made, so it would be
            // drawn with none. Refused; a copy has its own (#4905).
            ElemShape::ByType(Some(_))
                if component_type.inner().iter().any(|decl| {
                    !self
                        .rd
                        .elem_children(t, e)
                        .into_iter()
                        .any(|x| self.rd.owned_row(t, e, x).component_type == decl.ty)
                }) =>
            {
                Err(Error::Unsupported(format!(
                    "an extend of a <{}>, whose boxes it would share: copy it, or reference its value",
                    component_type.tag()
                )))
            }
            ElemShape::ByType(Some(_)) if let Some(p) = self.copied_value(t, e) => {
                self.plan_extend_prop(t, e, p)?;
                self.extended_on_blank(t, e, p)?;
                self.tables[t.index()].plans[e.index()].set_settings(Some(SettingsOf {
                    from: p,
                    entry: None,
                }));
                Ok(())
            }
            ElemShape::ByType(_) if component_type.def().flags.owned => self.plan_owned(t, e),
            ElemShape::ByType(_) if let Some(m) = component_type.def().machinery => {
                self.plan_machinery(t, e, m)
            }
            // Written attributes that can't work together refuse the
            // element, boxed (DIAGNOSTICS-1.2).
            ElemShape::ByType(_)
                if let Some(refuses) = component_type.def().refuses
                    && let node = self.rd.own_row(t, e).node
                    && node != NodeId::NONE
                    && let Some(error) = refuses(self.rd.dast, node) =>
            {
                Err(error)
            }
            ElemShape::ByType(_) if let Some((error, false)) = left_out => Err(error),
            ElemShape::ByType(extend) => match Self::planner(component_type) {
                Planner::Props => {
                    self.plan_attrs(t, e, extend)?;
                    // A repeat's `valueName` and `indexName` make hidden
                    // elements in its body, which its table cannot say.
                    if matches!(self.rd.own_row(t, e).body, Body::Repeat { .. }) {
                        self.plan_iteration_names(t, e);
                    }
                    Ok(())
                }
                Planner::Plan(plan) => {
                    self.plan_with_extend(t, e, extend, plan)?;
                    // A repeat-like type's item and index, which its
                    // planner does not plan (ADR 0040).
                    if matches!(self.rd.own_row(t, e).body, Body::Repeat { .. }) {
                        self.plan_iteration_names(t, e);
                    }
                    Ok(())
                }
            },
        }
    }

    /// An element of an owned type (`flags: [owned]`): planned already by
    /// what owns it (an award by its answer), or, standing free, placed
    /// where no parent uses it. That does nothing, so it is a warning
    /// (`doenet-w0107`) at it, naming the parent that holds it past the
    /// groups, repeats and choices that put it there (DIAGNOSTICS-2.1,
    /// #5232). With no
    /// parent but the document, it is refused.
    fn plan_owned(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        if !self.tables[t.index()].plans[e.index()].props.is_empty() {
            return Ok(());
        }
        let component_type = self.rd.own_row(t, e).planned_as;
        // A `<when>` no award holds is a boolean: whether its condition
        // holds, read from the values it names as they are (ANSWERS-1.3).
        let node = self.rd.own_row(t, e).node;
        if component_type.plays(Role::When) && node != NodeId::NONE {
            // A `<when>` inside a `<when>` takes the settings it does not
            // write from the whens around it, their award and their
            // answer, nearest first.
            let mut els = vec![node];
            let (mut at, mut ae) = (t, e);
            while let Some((pt, pe, row)) = self.rd.enclosing_row(at, ae) {
                let ty = row.component_type;
                if !(ty.plays(Role::When) || ty.plays(Role::Award) || ty.tag() == "answer") {
                    break;
                }
                if row.node != NodeId::NONE {
                    els.push(row.node);
                }
                if ty.tag() == "answer" {
                    break;
                }
                (at, ae) = (pt, pe);
            }
            let compare = self.compare_attrs(t, e, &els)?;
            return self.plan_when(t, e, node, compare);
        }
        let (mut at, mut ae) = (t, e);
        let parent = loop {
            match self.rd.enclosing_row(at, ae) {
                Some((pt, pe, row))
                    if row.component_type.plays(Role::Group)
                        || matches!(row.body, Body::Repeat { .. } | Body::Choice(_)) =>
                {
                    (at, ae) = (pt, pe);
                }
                Some((_, _, row)) if row.node != NodeId::NONE => break Some(row),
                _ => break None,
            }
        };
        // A part of an award standing free (a `<when>`) is no tag that
        // does nothing: in an answer, or where a composite puts it, it is
        // the answer's condition (ANSWERS-1.3), which this core doesn't
        // read yet, so it stays refused.
        let award_part = component_type
            .def()
            .owner
            .is_some_and(|owner| owner.plays(Role::Award))
            && !self
                .rd
                .enclosing_row(t, e)
                .is_some_and(|(_, _, row)| row.component_type.plays(Role::Award));
        let Some(row) = parent.filter(|_| !award_part) else {
            return Err(Error::UnsupportedFor {
                reason: "misplaced",
                message: component_type.free_owned_refusal(),
            });
        };
        // What a container that never renders (a `<setup>`) holds is there
        // for references to copy, not placed: nothing to report. Nor is an
        // award outside an answer, which a copy may write into one
        // (ANSWERS-2.2).
        let held = row.component_type.renders() == crate::components::Renders::Never
            || component_type.plays(Role::Award);
        let (tag, parent_tag) = (component_type.tag(), row.component_type.tag());
        let used_by = match component_type.def().owner {
            Some(owner) => {
                let a = if owner.tag().starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                format!("only {a} `<{}>` uses it", owner.tag())
            }
            None => "only what owns it makes it".to_string(),
        };
        if !held {
            // Marked at the tag itself, once for each (#5232).
            let own = self.rd.own_row(t, e).node;
            self.ar.warn_with(
                if own == NodeId::NONE { row.node } else { own },
                "doenet-w0107",
                &format!("`<{tag}>` does nothing inside `<{parent_tag}>`: {used_by}"),
                Vec::from([
                    ("componentType", parent_tag.to_string()),
                    ("children", format!("`<{tag}>`")),
                    ("rowOfTabular", "false".to_string()),
                ]),
            );
        }
        // It does nothing, so what it accepts reads as nothing too: its
        // attributes are not refused one by one (a misspelled one still is).
        let node = self.rd.own_row(t, e).node;
        let d = self.rd.dast;
        if node != NodeId::NONE {
            for (name, _) in crate::components::accepted_attributes(component_type) {
                d.attr(node, name);
            }
        }
        let mut props = vec![Source::absent(); component_type.prop_defs().len()];
        mark_aggregates(component_type, &mut props);
        self.tables[t.index()].plans[e.index()].props = props;
        Ok(())
    }

    /// An element of a type that names machinery (`machinery:`): the
    /// machinery plans it.
    fn plan_machinery(&mut self, t: TemplateId, e: ElemId, m: Machinery) -> Result<()> {
        match m {
            Machinery::Answer => {
                self.plan_answer(t, e)?;
                self.plan_answer_reads_as(t, e);
                Ok(())
            }
            Machinery::Choice => self.plan_choice(t, e),
            Machinery::CaseCondition => self.plan_case_condition(t, e),
            Machinery::RepeatFor => {
                self.plan_iteration_names(t, e);
                self.plan_repeat_for(t, e)
            }
            Machinery::FunctionIterates => self.plan_function_iterates(t, e),
            Machinery::OverIterations => self.plan_over_iterations(t, e),
            Machinery::Collect => self.plan_collect(t, e),
        }
    }

    /// Makes the element's children copies of the components under what
    /// its `from` names, of the type outlining recorded it collects,
    /// gathered when it expands; its count is an aggregate over them.
    fn plan_collect(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            name_scope: scope,
            component_type: own_type,
            ..
        } = *self.rd.own_row(t, e);
        // One made again in a copied container reads its source's (#3868).
        let node = match node {
            NodeId::NONE => self.rd.own_row(t, e).source(),
            node => node,
        };
        // What it gathers from.
        let Some(Settle::CollectsByAttr(_, attr)) = own_type.def().settle else {
            unreachable!("a collecting element settles what it collects")
        };
        // One made from another collect gathers from what that one's
        // `from` names where it stands, up to its `maxNumber` unless it
        // writes its own (#4755).
        if let Some(q) = self.rd.collect_copy_of(t, e) {
            self.refuse_collect_copy_content(t, e, q)?;
        }
        let (from, max_node) = match self.rd.collect_copy_of(t, e) {
            Some(q) if self.rd.dast.attr_peek(node, attr).is_none() => {
                let (from, of) = self.gathered_from_by_copy(t, q)?;
                let max = match self.rd.dast.attr_peek(node, "maxNumber") {
                    Some(_) => node,
                    None => of,
                };
                (from, max)
            }
            _ => {
                // Written with other than one reference (`from="$v $w"`),
                // it is the attribute's error (DIAGNOSTICS-2.8, #5519).
                let written = self.rd.dast.attr(node, attr);
                let m =
                    written
                        .and_then(|a| self.rd.single_macro(a))
                        .ok_or_else(|| match written {
                            Some(a) => Error::BadCollect.at_attr(self.rd.dast.attr_name(a)),
                            // Something to gather written in it: an input's
                            // error is at the input (REFERENCES-1.11).
                            None => (self.rd)
                                .only_an_input(self.rd.dast.children(node))
                                .unwrap_or(Error::BadCollect),
                        })?;
                let from = match self.gathered_in_branches(t, scope, m) {
                    Some((from, in_every)) => {
                        if !in_every {
                            self.tell_not_in_every(node, m);
                        }
                        from
                    }
                    None => vec![self.rd.plan_ref(&mut self.ar, t, scope, m)?],
                };
                (from, node)
            }
        };
        // More than one in the cases of a choice alone.
        let p = from[0];
        if self.ar.refs[p.index()].prop.is_some() {
            return Err(Error::BadCollect);
        }
        let mut props = vec![Source::absent(); own_type.prop_defs().len()];
        // One made again in a copied container, whose source gathers
        // nothing (`componentType="poimt"`) and has the error.
        if !matches!(self.rd.own_row(t, e).body, Body::Collect { .. }) {
            return Err(Error::BoxedReferent(
                self.ar.ref_display(self.rd.dast, p).to_string(),
            ));
        }
        mark_aggregates(own_type, &mut props);
        if let Some(pi) = own_type.prop_index("hide") {
            props[pi] = self.collect_hide(t, e);
        }
        if let Some(pi) = own_type.prop_index("maxNumber") {
            // Its own `maxNumber`'s references are read where it stands.
            let own = (max_node == node).then_some(scope);
            let source = self.collect_max(t, e, max_node, own)?;
            // A number, as math such as `2$m` gives one (#3832).
            props[pi] = match source {
                Source::Flow(Flow::Math(id)) if !self.ar.arena.is_numeric(id) => {
                    let held = Port::table(props.len());
                    props.push(Source::sym_expr(id, crate::program::Post::None));
                    Source::computed(OpSpec::Sym(crate::program::SymKind::Evaluate), vec![held])
                }
                source => source,
            };
        }
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.from = Some(p);
        plan.set_more_from(from[1..].to_vec());
        plan.props = props;
        Ok(())
    }

    /// A collect written as an extend of another, with an attribute that
    /// decides what it gathers (`doenet-e0056`), or as a copy or an
    /// extend with content of its own (`doenet-e0057`), REFERENCES-1.9.
    fn refuse_collect_copy_content(&self, t: TemplateId, e: ElemId, q: RefId) -> Result<()> {
        self.refuse_extend_attributes(t, e)?;
        let d = self.rd.dast;
        let node = self.rd.own_row(t, e).node;
        if node.is_none() {
            return Ok(());
        }
        let written_as = (crate::dast::EXTEND_ATTRS.iter())
            .find_map(|a| d.attr_peek(node, a))
            .and_then(|a| self.rd.single_macro(a))
            .map_or_else(
                || self.ar.ref_display(d, q).to_string(),
                |m| d.macro_written(m),
            );
        if d.copy_kind(node) == Some(CopyKind::Extend)
            && let Some(a) = ["componentType", "from", "maxNumber"]
                .iter()
                .find_map(|n| d.attr_peek(node, n))
        {
            return Err(Error::ExtendAttributeChangesContent {
                attribute: d.attr_name(a).to_string(),
                referent: format!("${written_as}"),
                tag: d.str(node).to_string(),
                source_is_list: None,
            });
        }
        let written = d.children(node).iter().any(|&k| match d.kind(k) {
            crate::dast::NodeKind::Text => !d.str(k).trim().is_empty(),
            crate::dast::NodeKind::Other => false,
            _ => true,
        });
        if written {
            return Err(Error::ExtendChildrenChangeContent {
                referent: format!("${written_as}"),
                tag: d.str(node).to_string(),
                written: None,
            });
        }
        Ok(())
    }

    /// What the collect reference `q` of template `t` names gathers from:
    /// its `from`, planned where it stands and read from `t`, with the
    /// node that collect is written as. Refused when that collect is
    /// inside a repeat or a case the copy is outside of.
    fn gathered_from_by_copy(&mut self, t: TemplateId, q: RefId) -> Result<(Vec<RefId>, NodeId)> {
        let refused = || {
            Error::Unsupported(
                "a copy or an extend of a <collect> inside a repeat or a case it is outside of"
                    .into(),
            )
        };
        let (rt, x) = self
            .rd
            .read_target(&self.ar, t, q)
            .ok_or(Error::BadCollect)?;
        let row = self.rd.own_row(rt, x);
        let (of, scope) = match row.node {
            NodeId::NONE => (row.source(), row.name_scope),
            node => (node, row.name_scope),
        };
        let Some(Settle::CollectsByAttr(_, attr)) = row.component_type.def().settle else {
            return Err(Error::BadCollect);
        };
        // The collect it names is itself a copy of one: that one's.
        if self.rd.dast.attr_peek(of, attr).is_none()
            && let Some(inner) = self.rd.collect_copy_of(rt, x)
        {
            if inner == q {
                return Err(Error::BadCollect);
            }
            let (from, of) = self.gathered_from_by_copy(rt, inner)?;
            let from = (from.into_iter())
                .map(|p| self.ref_read_from(p, rt, t))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(refused)?;
            return Ok((from, of));
        }
        let m = self
            .rd
            .dast
            .attr(of, attr)
            .and_then(|a| self.rd.single_macro(a))
            .ok_or(Error::BadCollect)?;
        let from = match self.gathered_in_branches(rt, scope, m) {
            Some((from, _)) => from,
            None => vec![self.rd.plan_ref(&mut self.ar, rt, scope, m)?],
        };
        let from = (from.into_iter())
            .map(|p| self.ref_read_from(p, rt, t))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(refused)?;
        Ok((from, of))
    }

    /// Reference `p`, planned in template `from`, as read from template
    /// `t`: the same when they are one; with more hops when `from` is
    /// around `t`; None otherwise.
    fn ref_read_from(&mut self, p: RefId, from: TemplateId, t: TemplateId) -> Option<RefId> {
        let mut at = t;
        let mut up = 0;
        while at != from {
            at = self.rd.template_parent(at)?.0;
            up += 1;
        }
        if up == 0 {
            return Some(p);
        }
        let mut plan = self.ar.refs[p.index()].clone();
        plan.hops += up;
        Some(self.ar.push_ref(plan))
    }

    /// The info at collect `node`, whose `from`, reference `m`, only some cases
    /// or options hold: it gathers nothing while another is shown
    /// (DIAGNOSTICS-2.7, collect.gathers-nothing, #5295). None where that
    /// case is never shown, which has a warning.
    fn tell_not_in_every(&mut self, node: NodeId, m: NodeId) {
        let d = self.rd.dast;
        if node.is_none() || crate::compile::stages::lint::only_in_false_cases(d, m) {
            return;
        }
        let reference = format!("${}", d.macro_written(m));
        let mut diagnostic = crate::diagnostics::Diagnostic::warning(
            "cells-collect-gathers-nothing",
            Some(node),
            format!(
                "this `<collect>` gathers nothing while a case or an option with no `{reference}` is shown"
            ),
        );
        diagnostic.kind = crate::diagnostics::Kind::Info;
        diagnostic.args = crate::diagnostics::texts(vec![
            ("reason", "notInEvery".to_string()),
            ("reference", reference),
            ("componentType", String::new()),
        ]);
        self.ar.report(diagnostic);
    }

    /// The containers of one type a collect's `from`, reference `m`, names in
    /// the cases of a conditional or the options of a select of one pick
    /// (`from="$cc.g"`), each read through its own: nothing while that one
    /// isn't shown. With whether every one of them holds it (DIAGNOSTICS-2.7,
    /// #5295). None for any other reference.
    fn gathered_in_branches(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(Vec<RefId>, bool)> {
        let n = self.ar.refs.len();
        let warned = self.ar.warnings.len();
        self.ar.case_copy = true;
        let planned = self.rd.plan_ref(&mut self.ar, t, scope, m);
        self.ar.case_copy = false;
        let through = match planned {
            Ok(p) => {
                let plan = &self.ar.refs[p.index()];
                match &plan.steps[..] {
                    [to @ .., Step::Iface(cid, path)]
                        if plan.prop.is_none() && plan.entries.is_empty() =>
                    {
                        Some((plan.hops, to.to_vec(), *cid, path.to_vec()))
                    }
                    _ => None,
                }
            }
            Err(_) => self.choice_and_path(t, scope, m),
        };
        self.ar.warnings.truncate(warned);
        self.ar.truncate_refs(n);
        let (hops, to, cid, path) = through?;
        let def = self.rd.choice(cid);
        // A pick of a select is named already where its interface is read.
        let picked = matches!(to.last(), Some(Step::Item(Collection::Picks, _)));
        if !def.reactive && !picked && def.num_to_select != Some(1) {
            return None;
        }
        let mut held: Vec<(i64, TemplateId, ElemId)> = Vec::new();
        for (k, &b) in (1..).zip(&def.branches) {
            match self.rd.iface_hit(b, &path) {
                NameHit::None => {}
                NameHit::One(x) => held.push((k, b, x)),
                _ => return None,
            }
        }
        let mut types = (held.iter()).map(|&(_, b, x)| self.rd.own_row(b, x).component_type);
        let ty = types.next()?;
        let gathered = ty.structure_kind().is_none() || ty.plays(Role::Group);
        if !ty.container() || !gathered || types.any(|x| x != ty) {
            return None;
        }
        let in_every = held.len() == def.branches.len();
        let refs = (held.into_iter())
            .map(|(k, b, x)| {
                let mut steps = to.clone();
                // A conditional's cases are all built, in order.
                if !picked {
                    let k = if def.reactive { k } else { 1 };
                    steps.push(Step::Item(Collection::Picks, IndexPlan::constant(k)));
                }
                steps.push(Step::InOption(b));
                steps.push(Step::Elem(x));
                let mut plan = RefPlan::made(hops, steps, None, RefDisplay::Written);
                plan.node = m;
                self.ar.push_ref(plan)
            })
            .collect();
        Some((refs, in_every))
    }

    /// The choice reference `m` names by its first name, with the names after
    /// it: `$cc.S`, where not every case of `cc` holds an `S`.
    fn choice_and_path(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(u32, Vec<Step>, ChoiceId, Vec<NameId>)> {
        let d = self.rd.dast;
        let [first, path @ ..] = d.macro_path(m) else {
            return None;
        };
        if path.is_empty() || d.macro_has_index(m) {
            return None;
        }
        let names = self.rd.names();
        let path = (path.iter())
            .map(|&n| names.id_of(d, n))
            .collect::<Option<Vec<_>>>()?;
        let (hops, c) = self.rd.lookup_in_doc(t, scope, *first, 0, m).ok()??;
        let ct = self.rd.template_up(t, hops);
        let Body::Choice(cid) = self.rd.referent_row(ct, c).body else {
            return None;
        };
        Some((hops, vec![Step::Elem(c)], cid, path))
    }

    /// A collect's `hide`, which each copy it makes takes as its own when
    /// written: a literal, or one reference; NaN (each copy as its
    /// original) when not written.
    fn collect_hide(&mut self, t: TemplateId, e: ElemId) -> Source {
        let row = self.rd.own_row(t, e);
        let el = match row.node {
            NodeId::NONE => row.source(),
            node => node,
        };
        if self.rd.dast.attr_peek(el, "hide").is_none() {
            return Source::constant(crate::compile::ir::NO_VALUE);
        }
        self.repeat_hide(t, e)
    }

    /// A collect's `maxNumber`: a literal number, or one reference, whose
    /// value can change, and how many it gathers with it (#3832); NaN for
    /// no maximum.
    fn collect_max(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        scope: Option<ElemId>,
    ) -> Result<Source> {
        let d = self.rd.dast;
        let Some(a) = d.attr(el, "maxNumber") else {
            return Ok(Source::constant(crate::compile::ir::NO_VALUE));
        };
        let Some(text) = self.rd.attr_text(a) else {
            // One of the collect it is made from, read where that stands.
            let Some(scope) = scope else {
                return Err(Error::Unsupported(
                    "a <collect> made from another whose 'maxNumber' is a reference".into(),
                ));
            };
            let nodes = d.attr_children(a).to_vec();
            let value = self.rd.value_children(&mut self.ar, t, scope, nodes)?;
            let source =
                self.plan_value_children(t, e, scope, &value, attrs::TextRead::default())?;
            // What a reader enters can make it gather nothing: an info at
            // load (DIAGNOSTICS-2.9).
            if self.reads_an_input(t, &source) {
                let mut info = crate::Diagnostic::info(
                    "cells-parameter-may-empty",
                    Some(el),
                    "`maxNumber` is read from what a reader enters, which can make this `<collect>` gather nothing.".into(),
                );
                info.attribute = Some("maxNumber".into());
                info.args = crate::diagnostics::texts(vec![
                    ("attribute", "maxNumber".into()),
                    ("componentType", "collect".into()),
                ]);
                self.ar.report(info);
            }
            return Ok(source);
        };
        match text.trim().parse::<f64>() {
            // Written as 0, which can't be used: lint's error at it, and
            // read as not written (DIAGNOSTICS-2.8, #5234).
            Ok(0.0) => Ok(Source::constant(crate::compile::ir::NO_VALUE)),
            Ok(v) if !v.is_nan() => Ok(Source::constant(v)),
            _ => Err(Error::BadValue {
                attr: "maxNumber".into(),
                text: text.trim().into(),
            }),
        }
    }

    /// Whether value `source` reads an input directly, or a value of one
    /// a reader sets, as `PlanCtx::input_read_by` finds one.
    fn reads_an_input(&mut self, t: TemplateId, source: &Source) -> bool {
        let refs: Vec<RefId> = match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, _))) => vec![*p],
            Source::Flow(Flow::Op(_, args)) => args
                .iter()
                .filter_map(|a| match a {
                    Arg::Ref(p, _) => Some(*p),
                    _ => None,
                })
                .collect(),
            Source::Flow(Flow::Math(id)) => {
                let mut refs = Vec::new();
                self.ar.arena.cell_leaves(*id, &mut refs);
                refs
            }
            _ => Vec::new(),
        };
        refs.into_iter()
            .any(|p| match self.ar.refs[p.index()].prop {
                Some(prop) => {
                    prop.of.is_input() && ctx::READER_SET.contains(&&*prop.of.sel_name(prop.sel))
                }
                None => (self.rd.ref_target_type(&self.ar, t, p).ok().flatten())
                    .is_some_and(|ty| ty.is_input()),
            })
    }

    /// What the element's own `Component` and `After` attributes name, and
    /// a `Link` attribute that is one reference (`<ref to="$sec">`),
    /// recorded on its plan for a build to resolve (ADR 0040, 0042), in
    /// each instance's scope: a ref in a repeat's iteration names that
    /// iteration's component, as its text reads it (#2947). A
    /// copy's are its own, never its referent's: a copy of a button does
    /// not wait on what the original waits on. A type whose `triggers`
    /// prop the element gives (`triggerWhen`) waits on nothing else.
    fn plan_links(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            component_type,
            name_scope,
            cloned,
            ..
        } = *self.rd.own_row(t, e);
        let def = component_type.def();
        if cloned || node == NodeId::NONE {
            return Ok(());
        }
        let d = self.rd.dast;
        let when_given = def.triggers.is_some_and(|tr| {
            d.attr(node, component_type.prop_defs()[tr.when].name)
                .is_some()
        });
        let mut links = Vec::new();
        for (i, decl) in def.attributes.iter().enumerate() {
            let link = decl.kind == crate::components::AttrKind::Link;
            if !link
                && !matches!(
                    decl.kind,
                    crate::components::AttrKind::Component | crate::components::AttrKind::After(_)
                )
            {
                continue;
            }
            let Some(a) = d.attr(node, decl.name) else {
                continue;
            };
            // A link to one component, as its record reads it; literal text
            // (`to="https://…"`) links to none.
            if link {
                let label_for =
                    crate::components::containers::label::labels_by(component_type, decl.name);
                if let Some(m) = self.rd.single_macro(a) {
                    let p = self.rd.plan_link(&mut self.ar, t, name_scope, decl, m)?;
                    links.push((i as u16, p));
                    if label_for {
                        self.check_label_for(t, node, p);
                    }
                } else if label_for {
                    crate::compile::diagnostics::error_at_attr(
                        &mut self.ar,
                        node,
                        "for",
                        "doenet-w0022",
                        "The `for` attribute on `<label>` must resolve to exactly one component.",
                    );
                } else if crate::components::containers::annotation::links_several(
                    component_type,
                    decl.name,
                ) {
                    for &m in d.attr_children(a) {
                        if d.kind(m) == NodeKind::Macro {
                            let p = self.rd.plan_ref(&mut self.ar, t, name_scope, m)?;
                            if self.ar.refs[p.index()].prop.is_none() {
                                links.push((i as u16, p));
                            }
                        }
                    }
                }
                continue;
            }
            if matches!(decl.kind, crate::components::AttrKind::After(_)) && when_given {
                continue;
            }
            for &m in d.attr_children(a) {
                if d.kind(m) != NodeKind::Macro {
                    continue;
                }
                let p = self.rd.plan_link(&mut self.ar, t, name_scope, decl, m)?;
                // Past an end the DoenetML fixes, it names nothing to act on
                // or wait for: an error at it (DIAGNOSTICS-2.7, #4696).
                let past = self.error_past_fixed_end(t, p);
                if !past && self.error_at_no_object(decl, p) {
                    continue;
                }
                if decl.kind == crate::components::AttrKind::After(crate::components::Event::Act) {
                    self.check_waits_on_an_act(t, node, decl.name, p);
                }
                links.push((i as u16, p));
                if decl.kind == crate::components::AttrKind::Component {
                    break;
                }
            }
        }
        self.tables[t.index()].plans[e.index()].links = links;
        Ok(())
    }

    /// An error at `p` where `decl` (`triggerWhenObjectsClicked`) waits for a
    /// click on an object and `p` names a value an object has (`$P.x`),
    /// which is no object to click (#5995). Whether it is one.
    fn error_at_no_object(&mut self, decl: &crate::components::AttrDecl, p: RefId) -> bool {
        use crate::components::{AttrKind, Event};
        let plan = &self.ar.refs[p.index()];
        let value = (plan.prop.as_ref())
            .and_then(|prop| prop.of.prop_type(&prop.of.sel_name(prop.sel)))
            .and_then(crate::components::PropType::value_kind)
            .is_some_and(|kind| {
                use ValueKind::{Boolean, Math, Number, Text};
                matches!(kind, Boolean | Math | Number | Text)
            });
        if !matches!(decl.kind, AttrKind::After(Event::Click | Event::Focus))
            || !value
            || !plan.entries.is_empty()
            || plan.names_nothing()
        {
            return false;
        }
        let (at, attr) = (plan.node, decl.name);
        let written = format!("${}", self.rd.dast.macro_written(at));
        crate::compile::diagnostics::error_at_attr_with(
            &mut self.ar,
            at,
            attr,
            "cells-bad-attribute-value",
            &format!(
                "`{attr}` can't be `{written}`, which is a value and no object in a graph or a page."
            ),
            vec![
                ("attribute", attr.to_string()),
                ("value", written.clone()),
                ("wanted", "other".to_string()),
            ],
        );
        true
    }

    /// An error at attribute `attr` of `node` (`triggerWith`) where `p`
    /// names a value that is no action or input, so nothing it does is
    /// an act to wait on (DIAGNOSTICS-2.8, #5234).
    fn check_waits_on_an_act(&mut self, t: TemplateId, node: NodeId, attr: &str, p: RefId) {
        if self.ar.refs[p.index()].names_nothing() || self.ar.refs[p.index()].prop.is_some() {
            return;
        }
        let Some((rt, re)) = self.rd.read_target(&self.ar, t, p) else {
            return;
        };
        let ty = self.rd.referent_row(rt, re).component_type;
        let acts = ty
            .def()
            .actions
            .iter()
            .any(|a| a.event == crate::components::Event::Act);
        if crate::components::PropType::Is(ty).value_kind().is_none() || ty.is_input() || acts {
            return;
        }
        crate::compile::diagnostics::error_at_attr_with(
            &mut self.ar,
            node,
            attr,
            "cells-bad-attribute-value",
            &format!(
                "`{attr}` names a `<{}>`, which is no action or input: nothing it does triggers this.",
                ty.tag()
            ),
            vec![
                ("attribute", attr.to_string()),
                ("wanted", "trigger".to_string()),
                ("componentType", ty.tag().to_string()),
            ],
        );
    }

    /// A diagnostic at `<label>` `node` whose `for` is `p` when what it
    /// names takes no label from it (#4128): an answer whose inputs are
    /// written in it (`doenet-w0024`: name the input), an error at `for`
    /// for one and a warning for several, or
    /// anything that is neither an input nor an answer, an error at `for`
    /// (`doenet-w0026`, #5234). A `for` in a graph is
    /// linted apart (`doenet-w0021`); one naming nothing is its
    /// reference's error.
    fn check_label_for(&mut self, t: TemplateId, node: NodeId, p: RefId) {
        if self.ar.refs[p.index()].names_nothing() {
            return;
        }
        let Some((rt, re)) = self.rd.read_target(&self.ar, t, p) else {
            return;
        };
        let row = self.rd.referent_row(rt, re);
        let ty = row.component_type;
        if crate::components::containers::label::takes_a_label_for(ty) || ty.plays(Role::Refused) {
            return;
        }
        if ty.def().machinery == Some(crate::components::Machinery::Answer) {
            // An input written in it, not the one it makes itself.
            let written = (row.children.iter())
                .filter(|c| match **c {
                    Child::Elem(x) => {
                        let child = self.rd.referent_row(rt, x);
                        child.component_type.is_input() && child.node != NodeId::NONE
                    }
                    _ => false,
                })
                .count();
            // One written input: the `for` can't be used, an error at it
            // (#5234); several, it names none of them, a warning.
            if written == 1 {
                crate::compile::diagnostics::error_at_attr(
                    &mut self.ar,
                    node,
                    "for",
                    "doenet-w0024",
                    "The `for` attribute on `<label>` references an `<answer>` with explicitly authored inputs; reference the input directly.",
                );
            } else if written > 1 {
                self.ar.warn(
                    node,
                    "doenet-w0024",
                    "The `for` attribute on `<label>` references an `<answer>` with explicitly authored inputs; reference the input directly.",
                );
            }
            return;
        }
        crate::compile::diagnostics::error_at_attr(
            &mut self.ar,
            node,
            "for",
            "doenet-w0026",
            "The `for` attribute on `<label>` must reference an input or an answer.",
        );
    }

    /// Which way an element is planned, decided from its `extend` attribute
    /// (and whether its type is a container) before any prop is looked at.
    /// Records the extend plan on the element.
    fn elem_shape(&mut self, t: TemplateId, e: ElemId) -> Result<ElemShape> {
        let Elem {
            node: el,
            component_type,
            cloned,
            ..
        } = *self.rd.own_row(t, e);
        if cloned {
            // A clone is a copy of its original.
            let original = self.rd.own_row(t, e).extend;
            self.tables[t.index()].plans[e.index()].extend = original;
            return Ok(ElemShape::Cloned);
        }
        if el == NodeId::NONE {
            // A cell outlining made for a place of a whole range, row or
            // column copied (`copy_grid_lines`): the place's text.
            if let Some(p) = self.rd.own_row(t, e).extend
                && let Some(shape) = self.place_text_shape(t, e, p)
            {
                return Ok(shape);
            }
            // One made for a property of what a branch holds (`$cc.x`,
            // #4514): as `<math extend="$P.x"/>` written there, or a copy
            // of nothing.
            if self.rd.reads_a_branch_prop(t, e)
                && let Some(p) = self.rd.own_row(t, e).extend
            {
                if self.ar.refs[p.index()].prop.is_some() {
                    return Ok(ElemShape::ExtendProp(p));
                }
                self.tables[t.index()].plans[e.index()].extend = Some(p);
                return Ok(ElemShape::ByType(Some(p)));
            }
            // A copy's clone of a list written whole: a list of its own,
            // of what that loads with (#4438).
            let list = self.rd.held_copy(t, e).or(self.rd.linked_list(t, e));
            if let Some(from) = list {
                // Shown by the settings of the one it is of (LISTS-1.5).
                self.tables[t.index()].plans[e.index()]
                    .set_settings(Some(SettingsOf { from, entry: None }));
                return Ok(ElemShape::ByType(None));
            }
            // A repeat rebuilt in a copied container (COPIES-1.10) is
            // planned as the copy of the repeat it is rebuilt from.
            let row = self.rd.own_row(t, e);
            // A conditional following another, made for a copy of an
            // interface name (#3840): planned by type, its case that one's.
            if let Body::Choice(c) = row.body
                && ((self.rd.choice(c).follows.is_some() && self.rd.choice(c).reactive)
                    || self.rd.choice(c).by_iteration
                    || self.rd.choice(c).by_index.is_some())
            {
                return Ok(ElemShape::ByType(None));
            }
            // A conditional rebuilt in a copied container (#3839) is its
            // own, planned from its DoenetML where it stands.
            if row.source() != NodeId::NONE
                && matches!(row.body, Body::Choice(_) | Body::Collect { .. })
            {
                return Ok(ElemShape::ByType(None));
            }
            // A case of text in a math, a math of its own read as the math
            // it is written in (CORE-REQUESTS row 14); or a list over a
            // value settled again in a copied container (`settle_clones`).
            if row.source() != NodeId::NONE
                && row.extend.is_none()
                && (matches!(row.body, Body::Plain) || row.list_whole_again())
            {
                return Ok(ElemShape::ByType(None));
            }
            // The text a feedback extending a prop shows (`<feedback
            // extend="$aw.feedback"/>`, #3767): an extend of that prop.
            if row.source() != NodeId::NONE
                && let Some(p) = row.extend
                && self.ar.refs[p.index()].prop.is_some()
                && !matches!(row.body, Body::Choice(_))
            {
                return Ok(ElemShape::ExtendProp(p));
            }
            // A repeat rebuilt in a copy of a container (COPIES-1.10) whose
            // count its own record gives, read where it sits, is its own:
            // a copy of the container follows its own count (#4645).
            if self.rd.rebuilt_counts_its_own(t, e) {
                return Ok(ElemShape::ByType(None));
            }
            if row.source() != NodeId::NONE && row.extend.is_some() {
                // A `<repeat for>` plans its item by its machinery, as a
                // written extend of one does; any other aliases the
                // repeat's table, its iteration names planned beside.
                if component_type.def().machinery.is_some() {
                    return Ok(ElemShape::ByType(row.extend));
                }
                let original = row.extend;
                self.tables[t.index()].plans[e.index()].extend = original;
                return Ok(ElemShape::Cloned);
            }
            // One outlining made to stand for an element it extends (an
            // option's component, in a group made from a select, #3893):
            // a copy of it, as a clone is. Planned as written, it would
            // have no record or text of its own.
            // A `$f` drawn in another graph than its referent's
            // (`curve_ref`): planned as an extend written there, so it is
            // sampled over that graph (#4910).
            if let Some(p) = row.extend
                && row.copy == CopyKind::Extend
                && self.samples_in_another_graph(t, e, p)
            {
                self.tables[t.index()].plans[e.index()].extend = Some(p);
                return Ok(ElemShape::ByType(Some(p)));
            }
            let row = self.rd.own_row(t, e);
            if row.extend.is_some() && row.copy == CopyKind::Extend {
                let original = row.extend;
                self.tables[t.index()].plans[e.index()].extend = original;
                return Ok(ElemShape::Cloned);
            }
            return Ok(ElemShape::Synthetic);
        }
        // An extend or a copy of a reactive choice, rebuilt from its
        // referent's DoenetML (#3767): a choice of its own, planned by type.
        {
            let row = self.rd.own_row(t, e);
            if row.source() != NodeId::NONE && matches!(row.body, Body::Choice(_)) {
                // Its referent, a choice of its type, is what it extends:
                // what withholds that (a feedback under exam flags)
                // withholds it too (#3307). Not one extending a prop.
                let referent = row
                    .extend
                    .filter(|p| self.ar.refs[p.index()].prop.is_none());
                self.tables[t.index()].plans[e.index()].extend = referent;
                return Ok(ElemShape::ByType(None));
            }
        }
        // Every `extend` was planned when outlining (ADR 0031). A container
        // copy got its clones then too.
        // An extend that names nothing (warned where it is written)
        // extends nothing where the element is a container or writes
        // attributes or children of its own: it is planned from its own
        // record (ADR 0073). A bare one of any other type stays a copy
        // of nothing, the missing value (ADR 0046).
        let extend = self.rd.own_row(t, e).extend.filter(|p| {
            !self.ar.refs[p.index()].names_nothing()
                || !(component_type.container() || self.writes_own(el))
        });
        // A place of a spreadsheet's grid (`$s.cellB3`) has a cell's text
        // but none of what else a `<cell>` holds: an extend of one is not
        // modelled yet (ADR 0134), and is refused rather than read wrong.
        if let Some(p) = extend
            && let Ok((Some(ty), _)) = self.rd.ref_target(&self.ar, t, p)
            && crate::components::containers::spreadsheet::placement::is_place(ty)
            && let shape = self.place_text_shape(t, e, p)
            && (shape.is_some() || self.ar.refs[p.index()].prop.is_none())
        {
            if let Some(shape) = shape {
                return Ok(shape);
            }
            return Err(Error::Unsupported(
                "an extend of a spreadsheet's cell by its address ($s.cellB3): reference its text instead ($s.cellB3.text)".into(),
            ));
        }
        if let Some(p) = extend
            && component_type.container()
            && self.ar.refs[p.index()].prop.is_none()
        {
            self.tables[t.index()].plans[e.index()].extend = Some(p);
            return Ok(ElemShape::ContainerCopy(p));
        }
        let extend = match extend {
            Some(p) => {
                // An extend of a box is planned from nothing (ADR 0027).
                self.rd.referent_type(
                    &self.ar,
                    self.boxes.visible(&self.tables),
                    &mut self.planned.reads,
                    t,
                    e,
                    p,
                )?;
                // `<point extend="$c.center"/>`, `<math extend="$c.radius"/>`,
                // `<pointList extend="$l.points"/>`: the element's value
                // props alias the named prop. An extend across related
                // types names the referent's default prop already
                // (`plan_extend`).
                if self.ar.refs[p.index()].prop.is_some() {
                    // Content written in a copy of a property makes the
                    // value, replacing the one it held (COPIES-1.5,
                    // COPIES-1.10, #4521): planned as written alone.
                    if self.rd.own_row(t, e).copy.unlinked()
                        && matches!(
                            component_type.def().extend_value,
                            Some(ExtendValue::Scalar(_) | ExtendValue::Expr(_))
                        )
                        && self.writes_content(el)
                    {
                        self.tables[t.index()].plans[e.index()].extend = None;
                        return Ok(ElemShape::ByType(None));
                    }
                    return Ok(ElemShape::ExtendProp(p));
                }
                if self.extends_bare_text(t, e, p) {
                    return Ok(ElemShape::ContentOf(p));
                }
                Some(p)
            }
            None => None,
        };
        self.tables[t.index()].plans[e.index()].extend = extend;
        Ok(ElemShape::ByType(extend))
    }

    /// Whether element `e` of template `t` is a bare extend of a text
    /// (`<text extend="$g"/>`, linked, writing nothing of its own) of a
    /// group that holds one text, or of a conditional each of whose cases
    /// holds only text: what it holds is no component, so it is read as the
    /// reference written in it, the text shown (CHOICES-1.8, LISTS-2.4,
    /// #5015).
    fn extends_bare_text(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let row = self.rd.own_row(t, e);
        let ty = row.component_type;
        let text = match ty.def().extend_value {
            Some(ExtendValue::Scalar(v)) => ty.prop_defs().get(v).is_some_and(|d| d.text),
            _ => false,
        };
        if !text
            || ty.def().children.kind != ChildrenKind::Value
            || row.copy.unlinked()
            || row.node == NodeId::NONE
            || self.writes_own(row.node)
        {
            return false;
        }
        let Some((rt, re)) = self.rd.read_target(&self.ar, t, p) else {
            return false;
        };
        let only_text = |children: &[Child]| {
            !children.is_empty() && children.iter().all(|c| matches!(c, Child::Text(_)))
        };
        let referent = self.rd.referent_row(rt, re);
        match referent.body {
            Body::Plain if referent.component_type.plays(Role::Group) => {
                matches!(referent.children[..], [Child::Text(_)])
            }
            Body::Choice(c) if self.rd.choice(c).reactive => {
                let choice = self.rd.choice(c);
                !choice.branches.is_empty()
                    && (choice.branches.iter()).all(|&b| only_text(self.rd.template_children(b)))
            }
            _ => false,
        }
    }

    /// Element `e` of template `t`, a bare extend of what holds only text
    /// (`extends_bare_text`): a group's text, which is written once, as
    /// its own; a conditional's, the reference as its one child, which
    /// shows the case's.
    fn plan_content_of(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        let group = self.rd.read_target(&self.ar, t, p).and_then(|(rt, re)| {
            let row = self.rd.referent_row(rt, re);
            matches!(row.body, Body::Plain).then_some(row)
        });
        let Some(group) = group else {
            return self.plan_prop_as_children(t, e, p).map(|_| ());
        };
        let [Child::Text(id)] = group.children[..] else {
            return Err(Error::Unsupported(
                "a text extending a group of more than one text".into(),
            ));
        };
        let text = self.rd.dast.strings.get(id).to_string();
        let component_type = self.rd.own_row(t, e).component_type;
        let record = self.parsed.record(t, e)?.given_child_text(text, id);
        self.plan_record(t, e, component_type, record, None)
    }

    /// A `<cell>` that extends a place of a spreadsheet's grid holds the
    /// place's text, as the current core's `cells` are texts: planned
    /// from its own record, its content that text. None for anything else.
    fn place_text_shape(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Option<ElemShape> {
        let component_type = self.rd.own_row(t, e).component_type;
        let prop = self.ar.refs[p.index()].prop;
        // As written, or once its formula is computed (`$s.evaluatedCellB1`,
        // #2970).
        let evaluated = prop.map(|prop| (prop.of, prop.sel))
            == crate::components::containers::spreadsheet::placement::evaluated();
        if prop.is_some() && !evaluated
            || component_type.table_part() != Some(crate::components::TablePart::Cell)
        {
            return None;
        }
        let Ok((Some(ty), _)) = self.rd.ref_target(&self.ar, t, p) else {
            return None;
        };
        if !crate::components::containers::spreadsheet::placement::is_place(ty) {
            return None;
        }
        let text = if evaluated {
            p
        } else {
            let sel = ty.resolve_prop("text")?;
            let mut plan = self.ar.refs[p.index()].clone();
            plan.prop = Some(RefProp::of(ty, sel));
            self.ar.push_ref(plan)
        };
        self.place_texts.insert((t, e), text);
        self.tables[t.index()].plans[e.index()].extend = None;
        Some(ElemShape::ByType(None))
    }

    /// Plans the synthesized root of a DAST that was not normalized: it has
    /// no source, so its type's planner plans it from no attribute and no
    /// child (a document's check work, ADR 0097); with none, only its
    /// aggregates.
    fn plan_synthetic(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let component_type = self.rd.own_row(t, e).component_type;
        // The repeat over the picks of a select beside it (#4531).
        if let Some(select) = self.rd.repeats_picks_of(t, e)
            && let Body::Choice(cid) = self.rd.own_row(t, select).body
        {
            let p = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(select)],
                None,
                RefDisplay::Spelled("(a select)".into()),
            ));
            return self.plan_repeat_of_picks(t, e, p, cid);
        }
        if let Planner::Plan(plan) = Self::planner(component_type) {
            let record = crate::compile::ir::record::Record::default();
            let wiring = plan(&mut PlanCtx::new(self, t, e, record, Vec::new(), None))?;
            let (props, list) = wiring.finish();
            let plan = &mut self.tables[t.index()].plans[e.index()];
            plan.props = props;
            plan.list = list;
            return Ok(());
        }
        let mut props = vec![Source::absent(); component_type.prop_defs().len()];
        mark_aggregates(component_type, &mut props);
        self.tables[t.index()].plans[e.index()].props = props;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::dast::{document, el, load, mac};

    /// An owned type standing free does nothing: a warning
    /// (`doenet-w0107`), a constraint's at outline. An award
    /// gets none (ANSWERS-2.2, tested in `tests/diagnostics.rs`). A case,
    /// which only its choice makes, is refused.
    #[test]
    fn a_free_owned_element_is_a_warning() {
        for (free, code, said) in [
            // Only a point uses one: left out, with a warning at outline
            // (DIAGNOSTICS-2.1).
            (
                el("constrainTo").child(mac("c")),
                "doenet-w0107",
                "Found invalid children: `<constrainTo>`",
            ),
            (
                el("case").child(el("number").text("1")),
                "doenet-w0107",
                "Found invalid children: `<case>`",
            ),
        ] {
            let doc = load(document([el("circle").name("c"), free])).unwrap();
            assert!(
                doc.diagnostics()
                    .iter()
                    .any(|d| d.code == code && d.message.contains(said)),
                "{said}: {:?}",
                doc.diagnostics()
            );
        }
    }

    /// A type that cannot be extended (`flags: [not_extendable]`) is
    /// refused before anything plans it, but a select is made again from
    /// its referent's DoenetML, with its picks (ADR 0140).
    #[test]
    fn an_extend_of_a_select_is_made_again_with_its_picks() {
        let doc = load(document([
            el("select")
                .name("s")
                .child(el("option").child(el("number").text("1"))),
            el("select").name("t").attr("extend", mac("s")),
        ]))
        .unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.message.contains("extend on a <select>")),
            "{:?}",
            doc.diagnostics()
        );
    }

    /// A type that does not declare `constrain_target` is refused as a
    /// constraint target, and one that does is wired by it.
    #[test]
    fn a_type_without_a_constrain_target_is_no_target() {
        let doc = load(document([el("graph")
            .child(el("testValue").name("v").attr("value", "1"))
            .child(
                el("point")
                    .name("p")
                    .text("(3, 4)")
                    .child(el("constrainTo").child(mac("v"))),
            )]))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.message.contains("constrainTo a <testValue>")),
            "{:?}",
            doc.diagnostics()
        );
        let doc = load(document([el("graph")
            .child(el("circle").name("c").attr("radius", "1"))
            .child(
                el("point")
                    .name("p")
                    .text("(3, 0)")
                    .child(el("constrainTo").child(mac("c"))),
            )]))
        .unwrap();
        assert_eq!(crate::testing::prop_value(&doc, "p.x"), 1.0);
    }
}
