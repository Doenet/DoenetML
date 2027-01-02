//! The compile's output, which every build stamps: [`Compiled`], the
//! source and its [`Plans`], and [`CompiledRef`], the two borrowed as a
//! build reads them.

use crate::compile::*;
use crate::program::{OpSpec, SymKind, TextRead};

/// A document as compiled, kept: its source and the plans made from it,
/// once. What a load keeps to rebuild from, and what a test builds again.
#[derive(Debug)]
pub struct Compiled {
    pub(crate) dast: Dast,
    pub(crate) plans: Plans,
    /// The source's diagnostics, in node order: a fact about the source
    /// (ADR 0014), which the document shares ([`Loaded::diagnostics`](crate::document::Loaded::diagnostics)).
    pub(crate) diagnostics: crate::diagnostics::Diagnostics,
    /// What the reference sites cause where they stand (a core API
    /// `showReference`, ADR 0120), in node order: none of them is the
    /// document's.
    pub(crate) site_diagnostics: Arc<[crate::diagnostics::Diagnostics]>,
    /// The style table of each scope, settled from the source (ADR 0084).
    pub(crate) styles: Arc<crate::style::StyleTables>,
}

/// What a build reads: a source and the plans made from it, borrowed.
/// Made only from a [`Compiled`] or by the compile's loop from the source
/// it planned, so the plans always index into the source beside them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CompiledRef<'a> {
    pub(crate) dast: &'a Dast,
    pub(crate) plans: &'a Plans,
}

impl CompiledRef<'_> {
    /// Whether reference `p` is written as how many entries a list has that
    /// a name in the cases of a conditional with no else names
    /// (`$cc.l.numItems`): a blank while no case is shown, as any property
    /// after the name is (CHOICES-1.5), where the list itself is then one
    /// blank entry.
    pub(crate) fn counts_a_case(self, p: RefId) -> bool {
        let plan = &self.plans.refs[p.index()];
        let (Some(prop), Some(Step::Iface(cid, path))) = (plan.prop, plan.steps.last()) else {
            return false;
        };
        let crate::components::PropSel::At(crate::components::PropAt::Position(at)) = prop.sel
        else {
            return false;
        };
        !path.is_empty()
            && plan.entries.is_empty()
            && prop.of.entry_count_prop() == Some(at)
            && self.plans.choices[cid.index()].may_show_none()
            && !plan.node.is_none()
            && self.dast.is_macro(plan.node)
            // Not a count a planner reads of the list the author names.
            && self.dast.macro_path(plan.node).last().is_some_and(|&name| {
                prop.of.resolve_prop(self.dast.strings.get(name).trim()) == Some(prop.sel)
            })
    }
}

/// A flag an entry a collect gathered takes from the collect
/// ([`Plans::collect_flags`]).
#[derive(Debug, Clone)]
pub(crate) struct CollectFlag {
    /// The port for it of the copy the collect makes.
    pub(crate) port: usize,
    /// The source's.
    pub(crate) own: usize,
    /// The collect's port for it; none when it is always set.
    pub(crate) of: Option<usize>,
    /// The entry's ports it does not hold; none when it holds nothing.
    pub(crate) spares: Option<Vec<u16>>,
}

/// What the compile makes from a source: its templates and plans. A stage
/// that reads the source is given it; the plans never hold it.
#[derive(Debug)]
pub(crate) struct Plans {
    pub(crate) templates: Vec<Template>,
    /// The nodes that aren't counted among a wrapper's components
    /// (LISTS-2.4, `Settled::uncounted`).
    pub(crate) uncounted: HashSet<crate::dast::NodeId>,
    /// The place of each value a reference makes in a graph in the list
    /// the graph keeps of where they are drawn (graph.anchor).
    pub(crate) value_places: HashMap<RefId, u32>,
    /// How many items elements were compiled to read of a collection.
    pub(crate) live_needs: crate::compile::LiveNeeds,
    /// The style table of each scope (ADR 0084), which a style's text
    /// props read where a reference to one is built (ADR 0126).
    pub(crate) styles: Arc<crate::style::StyleTables>,
    /// The node each clone of a container copy is written at, its
    /// original's, for the `doenetML` a reference reads (PROPERTIES-2.3);
    /// empty in a document that names none.
    pub(crate) written_as: HashMap<(TemplateId, ElemId), crate::dast::NodeId>,
    /// The echoes elements write, by DAST node and echo row, as the hidden
    /// ports holding them; and each read row's default (ADR 0124, 0127):
    /// see [`crate::compile::ir::planned::Planned::echoes`].
    pub(crate) echoes: HashMap<(crate::dast::NodeId, u8), crate::compile::ir::Port>,
    /// See [`crate::compile::ir::planned::Planned::clone_echoes`].
    pub(crate) clone_echoes: HashMap<(TemplateId, ElemId, u8), crate::compile::ir::Port>,
    pub(crate) echo_defaults: HashMap<u8, f64>,
    /// See [`crate::compile::ir::planned::Planned::value_defaults`].
    pub(crate) value_defaults: HashMap<(ComponentType, &'static str), f64>,
    /// The style overrides elements write as a reference, by DAST node and
    /// key: see [`crate::compile::ir::planned::Planned::style_overrides`].
    pub(crate) style_overrides: HashMap<crate::dast::NodeId, Vec<(u8, crate::compile::ir::Port)>>,
    /// See [`crate::compile::ir::planned::Planned::clone_overrides`].
    pub(crate) clone_overrides: HashMap<(TemplateId, ElemId), Vec<(u8, crate::compile::ir::Port)>>,
    /// The settings the view reads from the props that hold them, by node
    /// ([`given_settings`](crate::components::derived::given_settings)).
    pub(crate) given_settings: Arc<[(crate::dast::NodeId, &'static str)]>,
    /// The display settings containers write (INHERITANCE-1.5, #3214).
    pub(crate) container_settings: Arc<crate::document::ContainerSettings>,
    pub(crate) refs: Vec<RefPlan>,
    /// The collects read as a fixed count of points, for the check.
    pub(crate) gathered_counts: Vec<GatheredCount>,
    /// Expression templates: cell leaves hold plan ids.
    pub(crate) arena: Arena<RefId>,
    /// The math text of templates that may be symbolic.
    pub(crate) sym_text: HashMap<ExprId, SymText>,
    /// The coordinates written as math with references in it (`2$m`): its
    /// number, or its math where a value it reads is math and gives none
    /// (#4070).
    pub(crate) coord_maths: crate::compile::ir::expr::ExprSet,
    /// Whether a coordinate may hold a symbolic number at all
    /// (`Plans::finds_symbols`): in most documents none does, and nothing
    /// is asked of each.
    pub(crate) symbols: bool,
    /// The texts [`ValueText::words`](crate::compile::ir::ValueText) names
    /// by place: a list entry's function symbols, them all and each.
    pub(crate) entry_words: [Option<StrId>; 3],
    /// In a document with repeats, each symbolic math text's parse, made
    /// once. Empty in a document without repeats.
    pub(crate) sym_trees: HashMap<ExprId, OnceLock<std::result::Result<Tree<RefId>, String>>>,
    /// How each reference inside symbolic math that names several cells
    /// sits in its expression (ADR 0089), as the type pass settled it. A
    /// reference not here names one cell.
    pub(crate) leaf_shapes: HashMap<RefId, LeafShape>,
    /// The references inside math whose text is read as LaTeX, or by the
    /// settings of the math that reads it (VALUES-2.7), and how, as the
    /// reader found them.
    pub(crate) text_reads: crate::fx::FxMap<RefId, TextRead>,
    /// The references an evaluation inlined into math text reads (ADR
    /// 0088), as the reader found them.
    pub(crate) inlined_refs: crate::fx::HashSet<RefId>,
    /// The `$ref` children that show values which are true or false, where
    /// the prop they name doesn't say so (a tally's `categories`), as
    /// planning found them.
    pub(crate) boolean_refs: crate::fx::HashSet<RefId>,
    /// The references whose literal index is past the entries a math is
    /// written with, by node: each an error where nothing changes the math
    /// (DIAGNOSTICS-2.7, #5341), as the reader found them.
    pub(crate) past_written: crate::fx::HashSet<crate::dast::NodeId>,
    /// The references whose last index a value gives, by node, with how
    /// many entries what it indexes is written with, and whether that is a
    /// math named whole (#5214), as the reader found them.
    pub(crate) written_ends: HashMap<crate::dast::NodeId, (usize, bool)>,
    /// The references that are the whole of a `credit`, by node, with the
    /// element it is written on, and whether it names a text: a warning at
    /// one whose value nothing can change and is no credit
    /// (DIAGNOSTICS-2.2, #5410).
    pub(crate) credit_refs: HashMap<crate::dast::NodeId, (crate::dast::NodeId, bool)>,
    /// The hidden components of list entries whose properties references
    /// read (`$l[2].matrixSize`, `Settled::entry_rows`, #4378).
    pub(crate) entry_rows: crate::fx::HashSet<(TemplateId, ElemId)>,
    /// The elements an action calls, by node, as planning found them: NONE
    /// for one no reference shows.
    pub(crate) called: crate::fx::HashSet<crate::dast::NodeId>,
    pub(crate) choices: Vec<ChoiceDef>,
    /// The source's version hash.
    pub(crate) version: u64,
    /// Every element's stable key.
    pub(crate) keys: Arc<crate::compile::keys::Keys>,
    /// Text the build needs that is not a DAST string (a textInput's
    /// `prefill`), appended after the DAST's table, so their ids are the
    /// same in every build.
    pub(crate) extra_strings: Vec<String>,
    /// The document's structural depth, which bounds every build's: 0
    /// without a repeat, and 0 when a test load skips the count check.
    pub(crate) structural_depth: u32,
    /// Whether a build gives a dead slot no cell.
    pub(crate) prune: bool,
    /// Whether a build folds instructions over constants.
    pub(crate) fold: bool,
    /// For each node of `arena`, the first node structurally equal to it.
    /// Empty when the load does not share.
    pub(crate) expr_class: Vec<ExprId>,
    /// The document's variant components and variants (ADR 0085).
    pub(crate) variants: Arc<crate::compile::variants::Variants>,
    /// The answers whose implicit input takes a list (ANSWERS-1.8), by
    /// node.
    pub(crate) list_answers: Arc<[crate::dast::NodeId]>,
    /// Each input written elsewhere with `forAnswer` and the answer it
    /// names (answer.for-answer), by node.
    pub(crate) for_answers: Arc<[(crate::dast::NodeId, crate::dast::NodeId)]>,
    /// The style numbers given by a value that is 0 unless something
    /// writes it, for the check's verdict (ADR 0126, decision 5).
    pub(crate) style_zero: Vec<StyleZero>,
    /// The answers that could not be built for an error of the author's, or
    /// were left with nothing to check by one, by node: no scored items
    /// (#4818).
    pub(crate) unscored: crate::fx::HashSet<crate::dast::NodeId>,
    /// Where the document's own counters of divisions start, as the host
    /// says (`LoadOptions::initialize_counters`, #3996).
    pub(crate) counters_start: crate::components::containers::CountersStart,
    /// The references that name an answer's responses, which read them
    /// where no request reaches back: only an entry in its input, or a
    /// submission, changes one (answer.current-response, #3735). Only in a
    /// document where something could.
    pub(crate) responses_shown: crate::fx::HashSet<crate::dast::NodeId>,
    /// The references that name the flag of a list's entry
    /// (`$l[1].fixed`), which read the entry's source and take no change
    /// (LISTS-1.4, #4998).
    pub(crate) entry_flags: crate::fx::HashSet<crate::dast::NodeId>,
}

impl Plans {
    /// The operator reference `p` is read through, where no request
    /// reaches back through it: an answer's response
    /// ([`Self::responses_shown`]), or a list entry's flag
    /// ([`Self::entry_flags`]), whose change is refused with no warning.
    pub(crate) fn read_only(&self, p: RefId) -> Option<crate::program::OpSpec> {
        let plan = &self.refs[p.index()];
        if self.responses_shown.contains(&plan.node) {
            Some(crate::program::OpSpec::Shown)
        // A tag made from a property of an entry reads the entry's flags by
        // the same node (`<point extend="$l[1].head"/>`).
        } else if plan.names_a_flag() && self.entry_flags.contains(&plan.node) {
            Some(crate::program::OpSpec::ReadOnly)
        } else {
            None
        }
    }

    /// The operator that parses the text reference `p` names into the math
    /// it writes: as LaTeX, or by the math's settings, where the reader
    /// says so (VALUES-2.7).
    pub(crate) fn parse_of_text(&self, p: RefId) -> OpSpec {
        OpSpec::Sym(match self.text_reads.get(&p) {
            Some(read) if !read.is_plain() => SymKind::TextAsMathIn(*read),
            Some(TextRead { latex: true, .. }) => SymKind::LatexAsMath,
            _ => SymKind::TextAsMath,
        })
    }
}

/// A collect a point list (`vertices="$c"`) read as a point per component
/// its source says it gathers (#3847): the count the reading took, which
/// the check compares with what the collect gathers as stamped, so one
/// counted wrong is refused, never read short.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GatheredCount {
    /// The node of the element whose points they are.
    pub(crate) reader: crate::dast::NodeId,
    /// The collect.
    pub(crate) collect: (TemplateId, ElemId),
    /// How many points it was read as.
    pub(crate) n: usize,
}

/// A graphical object's `styleNumber` given by a reference to a value
/// planned as a given 0 (`<number name="n">0</number>`): the DoenetML
/// decides it, a warning, when nothing writes that value.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StyleZero {
    /// Whether it is a container's `aggregateScores` instead, whose
    /// `weight` the 0 leaves unused.
    pub(crate) weight: bool,
    /// The object's node, where the warning is.
    pub(crate) node: crate::dast::NodeId,
    /// The value's template, element and port.
    pub(crate) template: TemplateId,
    pub(crate) elem: ElemId,
    pub(crate) port: usize,
}

impl Plans {
    /// The port of echo row `op` that element `e` of `t` holds: what it
    /// writes, or what the original of a container copy's clone does.
    pub(crate) fn echo_port(&self, t: TemplateId, e: ElemId, op: u8) -> Option<usize> {
        let port = match self.templates[t.index()].row(e).node {
            crate::dast::NodeId::NONE => self.clone_echoes.get(&(t, e, op)),
            node => self.echoes.get(&(node, op)),
        };
        port.map(|p| p.index())
    }

    /// The style values element `e` of `t` gives by a reference, each with
    /// its port, as [`Self::echo_port`] has its echoes.
    pub(crate) fn overrides_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> &[(u8, crate::compile::ir::Port)] {
        match self.templates[t.index()].row(e).node {
            crate::dast::NodeId::NONE => self.clone_overrides.get(&(t, e)),
            node => self.style_overrides.get(&node),
        }
        .map_or(&[], Vec::as_slice)
    }

    /// Whether the document has a graph.
    pub(crate) fn hold_a_graph(&self) -> bool {
        (self.templates.iter())
            .any(|t| (t.outlined.elems.iter()).any(|e| e.component_type.graph_bounds().is_some()))
    }

    /// Whether the document writes setting `name` with a reference, on any
    /// element: the view reads the echo of that name of every drawn
    /// component, a copy's among them.
    pub(crate) fn gives_setting(&self, name: &str) -> bool {
        self.given_settings.iter().any(|&(_, given)| given == name)
    }
}

impl Compiled {
    /// The source it was compiled from.
    pub fn dast(&self) -> &Dast {
        &self.dast
    }

    /// The type of template slot `slot` of `template`, as the type pass
    /// settled it.
    pub fn port_type(&self, template: usize, slot: TemplateSlot) -> PortType {
        self.plans.port_type(template, slot)
    }

    /// The source and the plans, borrowed, as a build reads them.
    pub(crate) fn view(&self) -> CompiledRef<'_> {
        CompiledRef {
            dast: &self.dast,
            plans: &self.plans,
        }
    }
}

impl<'a> CompiledRef<'a> {
    /// How plan `p` is shown in an error.
    pub(crate) fn ref_display(self, p: RefId) -> String {
        self.plans.ref_display(self.dast, p)
    }

    /// How plan `p` is shown where its indices matter, as written
    /// (`r[1]`): an extend that names one component of an iteration.
    pub(crate) fn ref_written(self, p: RefId) -> String {
        let plan = &self.plans.refs[p.index()];
        match plan.display {
            crate::compile::ir::refs::RefDisplay::Written if self.dast.is_macro(plan.node) => {
                self.dast.macro_written(plan.node)
            }
            _ => self.ref_display(p),
        }
    }

    /// Whether branch `b` of a choice holds text, by itself or in a group
    /// that is all it holds, which the value of its one component
    /// ([`Plans::shown_in_branch`]) would leave out (`3+<number>4</number>`).
    /// The template graph and the build ask the same.
    pub(crate) fn text_beside_shown(self, b: TemplateId) -> bool {
        let tpl = &self.plans.templates[b.index()];
        let mut held = &tpl.children;
        loop {
            let text = |k: &Child| matches!(k, Child::Text(s) if !self.dast.strings.get(*s).trim().is_empty());
            if held.iter().any(text) {
                return true;
            }
            let group = held.iter().find_map(|k| match k {
                Child::Elem(x)
                    if (tpl.row(*x).component_type).plays(crate::components::Role::Group) =>
                {
                    Some(&tpl.row(*x).children)
                }
                _ => None,
            });
            let Some(inner) = group else { return false };
            held = inner;
        }
    }

    /// How `plan` is shown in an error.
    pub(crate) fn display_of(self, plan: &RefPlan) -> String {
        display_of(self.dast, plan)
    }
}

impl Plans {
    /// Whether child `c` in template `t` isn't counted among a wrapper's
    /// components (LISTS-2.4): a setup, what holds nothing, and what is in
    /// error beside another.
    pub(crate) fn uncounted(&self, t: TemplateId, c: &Child) -> bool {
        let tpl = &self.templates[t.index()];
        let node = match c {
            Child::Text(_) => return false,
            Child::Elem(x) if tpl.row(*x).component_type.is_aside() => return true,
            // One made where a reference stood has that as what it extends.
            Child::Elem(x) => match (tpl.row(*x).node, tpl.row(*x).extend) {
                (crate::dast::NodeId::NONE, Some(p)) => self.refs[p.index()].node,
                (node, _) => node,
            },
            Child::Macro(id) => tpl.ref_children[id.index()].node,
        };
        self.uncounted.contains(&node)
    }

    /// The one component branch `b` of a choice shows, a group of one
    /// standing for its component and a setup no component (LISTS-2.4).
    /// The template graph and the build ask the same.
    pub(crate) fn shown_in_branch(&self, b: TemplateId) -> Option<ElemId> {
        let tpl = &self.templates[b.index()];
        let one = |children: &[Child]| {
            crate::compile::held::lone_elem(crate::compile::held::beside_text(children, |c| {
                self.uncounted(b, c)
            }))
        };
        let mut x = one(&tpl.children)?;
        while tpl
            .row(x)
            .component_type
            .plays(crate::components::Role::Group)
            && matches!(tpl.row(x).body, crate::compile::ir::Body::Plain)
            && let Some(y) = one(&tpl.row(x).children)
        {
            x = y;
        }
        Some(x)
    }

    /// The entry reference `p` reads a property of, through the hidden
    /// component made for it, `e` of template `t`: a property of an entry
    /// that isn't there is nothing (#4378). The template graph and the
    /// build ask the same.
    pub(crate) fn entry_read_through(&self, p: RefId, t: TemplateId, e: ElemId) -> Option<RefId> {
        (self.refs[p.index()].hops == 0 && self.entry_rows.contains(&(t, e)))
            .then(|| self.templates[t.index()].row(e).extend)?
    }

    /// Whether element `e` of template `t` is a list whose live length
    /// can change (one that a value counts): an entry past it is nothing
    /// (#4378). The template graph and the build ask the same.
    pub(crate) fn live_length_varies(&self, t: TemplateId, e: ElemId) -> bool {
        use crate::compile::ir::{Leaf, Source};
        let tpl = &self.templates[t.index()];
        let Some(pi) = tpl.row(e).component_type.live_len() else {
            return false;
        };
        !matches!(
            tpl.plan(e).props.get(pi),
            None | Some(Source::Leaf(Leaf::Const(_) | Leaf::Given(..)))
        )
    }

    /// Whether element `e` of template `t` is the item of a repeat over
    /// content (ADR 0144): built in each iteration, hidden, no component
    /// of the current core's, so it takes no number (#4346). The template
    /// graph and the build ask the same.
    pub(crate) fn is_iteration_item(&self, t: TemplateId, e: ElemId) -> bool {
        matches!(
            self.templates[t.index()].row(e).body,
            crate::compile::ir::Body::Choice(cid) if self.choices[cid.index()].by_iteration
        )
    }

    /// Whether element `e` of template `t` is a copy of a type with a list
    /// whose referent is an item a collect gathers (a repeat's item over a
    /// `<collect>` of circles): its ports are its referent's, known once the collects have
    /// gathered, so it is placed after them, where the others are placed
    /// before (CORE-REQUESTS row 193). The template
    /// graph and the build ask the same.
    pub(crate) fn copies_gathered(&self, t: TemplateId, e: ElemId) -> bool {
        let plan = self.templates[t.index()].plan(e);
        plan.list == ListLen::AsReferent && plan.extend.is_some_and(|p| self.names_gathered(p))
    }

    /// Whether reference `p` goes through an item a collect gathers.
    pub(crate) fn names_gathered(&self, p: RefId) -> bool {
        let gathered =
            |s: &Step| matches!(s, Step::Item(crate::components::Collection::Gathered, _));
        self.refs[p.index()].steps.iter().any(gathered)
    }

    /// The type of the element whose `extend` is planned as `p`. Asked once
    /// for each that names a component by an index from a value.
    pub(crate) fn extended_as(&self, p: RefId) -> Option<ComponentType> {
        (self.templates.iter().flat_map(|t| &t.elems))
            .find(|el| el.extend == Some(p))
            .map(|el| el.component_type)
    }

    /// Whether reference `p` names an echo ([`crate::components::derived::echo_of`]),
    /// which is read through the extends of what it names.
    pub(crate) fn names_echo(&self, p: RefId) -> bool {
        let op = (self.refs[p.index()].prop.as_ref()).and_then(|r| r.sel.derived());
        op.is_some_and(|(op, _)| crate::components::derived::echo_of(op).is_some())
    }

    /// Whether element `e` of template `t` writes a `styleNumber` that
    /// counts ([`Dast::writes_style_number`]): a 0 is none on what draws in
    /// a style's colors.
    pub(crate) fn writes_style(&self, dast: &Dast, t: TemplateId, e: ElemId) -> bool {
        let Some(tpl) = self.templates.get(t.index()) else {
            return false;
        };
        let row = tpl.row(e);
        let zero = !row.component_type.draws_in_style_colors();
        dast.writes_style_number(row.attr_node(dast, "styleNumber"), zero)
    }

    /// The collect's style number `e` of template `t` gives what it gathers
    /// of type `ty`, where nothing nearer writes one (INHERITANCE-1.7,
    /// #2983, #5782), by its port; none where it is planned as style 0,
    /// which draws no graphics, and `ty` draws in a style's colors: style 1
    /// then. The template graph and the build ask the same.
    pub(crate) fn collect_style_port(
        &self,
        ty: ComponentType,
        (t, e): (TemplateId, ElemId),
    ) -> Option<usize> {
        let collect = self.templates.get(t.index())?;
        let at = collect.row(e).component_type.style_prop()?;
        let zero = matches!(
            collect.plan(e).props.get(at),
            Some(Source::Leaf(Leaf::Const(v))) if *v == 0.0
        );
        (!(ty.draws_in_style_colors() && zero)).then_some(at)
    }

    /// The flags (`fixed`, `fixLocation`) a collect's copy of element
    /// `source`, a `copy`, takes from the collect: those its source does not write
    /// (INHERITANCE-1.5), unless the collect's is never set. A reference
    /// also takes what its source inherits, so each is set while either is
    /// (INHERITANCE-1.6). The template graph and the build ask the same.
    pub(crate) fn collect_flags(
        &self,
        dast: &Dast,
        (st, se): (TemplateId, ElemId),
        (ct, ce): (TemplateId, ElemId),
        copy: ComponentType,
    ) -> Vec<CollectFlag> {
        let (Some(from), Some(collect)) = (
            self.templates.get(st.index()),
            self.templates.get(ct.index()),
        ) else {
            return Vec::new();
        };
        // What a clone's original writes is the clone's (COPIES-1.1).
        let mut row = from.row(se);
        for _ in 0..32 {
            let of = (row.extend)
                .filter(|_| row.cloned && row.node == crate::dast::NodeId::NONE)
                .map(|p| &self.refs[p.index()]);
            let Some(&[Step::Elem(x)]) = of.filter(|p| p.hops == 0).map(|p| &p.steps[..]) else {
                break;
            };
            row = from.row(x);
        }
        (0..crate::components::DISABLED)
            .filter_map(|k| {
                let own = row.component_type.hold_prop(k)?;
                let port = copy.hold_prop(k)?;
                let of = collect.row(ce).component_type.hold_prop(k)?;
                let node = row.attr_node(dast, crate::components::HOLD_PROPS[k]);
                if node != crate::dast::NodeId::NONE
                    && dast
                        .attr_peek(node, crate::components::HOLD_PROPS[k])
                        .is_some()
                {
                    return None;
                }
                let always = match collect.plan(ce).props.get(of)? {
                    Source::Leaf(Leaf::Const(v)) if *v == 1.0 => true,
                    Source::Leaf(Leaf::Const(_)) => return None,
                    _ => false,
                };
                Some(CollectFlag {
                    port,
                    own,
                    of: (!always).then_some(of),
                    spares: crate::compile::stages::plan::fix::entry_spares(copy, k),
                })
            })
            .collect()
    }

    /// The node a repeat's or a choice's scopes are keyed by: see the
    /// build's `repeat_node`.
    pub(crate) fn repeat_node(&self, t: TemplateId, mut e: ElemId) -> NodeId {
        let tpl = &self.templates[t.index()];
        loop {
            let row = tpl.row(e);
            if row.node != NodeId::NONE {
                return row.node;
            }
            let owner = row.name_scope;
            if !row.cloned
                && owner != crate::compile::ir::ROOT_SCOPE
                && owner != e
                && tpl
                    .row(owner)
                    .component_type
                    .inner()
                    .iter()
                    .any(|i| i.ty == row.component_type)
            {
                e = owner;
                continue;
            }
            return crate::compile::ir::owner_node(NodeId::NONE, tpl.sealed.elems[e.index()].key);
        }
    }

    /// How plan `p` is shown in an error, spelled from `dast`.
    pub(crate) fn ref_display(&self, dast: &Dast, p: RefId) -> String {
        display_of(dast, &self.refs[p.index()])
    }

    /// The type of template slot `slot` of `template`, as the type pass
    /// settled it.
    pub(crate) fn port_type(&self, template: usize, slot: TemplateSlot) -> PortType {
        self.templates[template].sealed.types[slot.index()]
    }

    /// What the check found of template slot `slot` of `template`: nothing
    /// before it has run.
    /// How many options select `cid` picks, as the check evaluated its
    /// `numToSelect` (ADR 0037); 0 for a select the check never saw.
    pub(crate) fn num_to_select(&self, cid: ChoiceId) -> PickCount {
        let (t, e) = self.choices[cid.index()].at;
        self.templates[t.index()]
            .checked
            .picks
            .iter()
            .find(|p| p.0 == e)
            .map_or_else(PickCount::default, |p| p.1)
    }

    pub(crate) fn port_attrs(&self, template: TemplateId, slot: TemplateSlot) -> PortAttrs {
        let attrs = &self.templates[template.index()].checked.attrs;
        attrs.get(slot.index()).copied().unwrap_or_default()
    }

    /// Drop the plans' spare capacity once planning is done.
    pub(crate) fn shrink_to_fit(&mut self) {
        self.templates.shrink_to_fit();
        for tpl in &mut self.templates {
            let o = &mut tpl.outlined;
            o.elems.shrink_to_fit();
            o.children.shrink_to_fit();
            for el in &mut o.elems {
                el.children.shrink_to_fit();
            }
            for plan in &mut tpl.tables.plans {
                plan.props.shrink_to_fit();
            }
        }
        self.refs.shrink_to_fit();
        self.arena.nodes.shrink_to_fit();
        self.sym_text.shrink_to_fit();
        self.choices.shrink_to_fit();
    }

    /// How many build passes a load or a rebuild may take before the
    /// structure must have settled: the structural depth plus one, and
    /// never fewer than `floor`.
    pub(crate) fn passes(&self, floor: usize) -> usize {
        (self.structural_depth as usize + 1).max(floor)
    }

    /// Whether any template is a repeat body, or a collect may gather from
    /// a case (#3848), has a `maxNumber` that can change (#3832) or may
    /// gather what an index from a value names, or a list as long as a
    /// value says (#5039), or maths while they are numbers (VALUES-1.8): without any the structure never changes, the
    /// schedule's own check is complete, and no later build stamps the
    /// compile.
    pub(crate) fn has_repeats(&self) -> bool {
        let any = |is: fn(&Body) -> bool| {
            self.templates
                .iter()
                .any(|t| t.elems.iter().any(|e| is(&e.body)))
        };
        any(|b| matches!(b, Body::Repeat { .. } | Body::Collect { numbers: true, .. }))
            || any(|b| matches!(b, Body::Collect { .. }))
                && (self.choices.iter().any(|c| c.reactive)
                    || self.refs.iter().any(RefPlan::indexed_by_a_value)
                    || self.has_live_lengths())
            || self.collects_by_live_max()
    }

    /// Whether a collect may make a math of a number it gathers, which an
    /// exact number entered through it sets (VALUES-1.8).
    pub(crate) fn makes_maths_of_numbers(&self) -> bool {
        (self.templates.iter().flat_map(|t| &t.elems)).any(|e| {
            matches!(e.body, Body::Collect { component_type, .. } if component_type.math_ports().is_some())
        })
    }

    /// Whether a value gives how many entries some list has.
    fn has_live_lengths(&self) -> bool {
        (0..self.templates.len()).any(|t| {
            ElemId::below(self.templates[t].elems.len())
                .any(|e| self.live_length_varies(TemplateId::from_index(t), e))
        })
    }

    /// Whether a collect's `maxNumber` is a value that can change, which
    /// decides how many it gathers (#3832).
    fn collects_by_live_max(&self) -> bool {
        self.templates.iter().any(|t| {
            (t.elems.iter().enumerate()).any(|(i, el)| {
                matches!(el.body, Body::Collect { .. })
                    && el.component_type.prop_index("maxNumber").is_some_and(|pi| {
                        !matches!(
                            t.tables.plans[i].props.get(pi),
                            None | Some(Source::Leaf(Leaf::Const(_)))
                        )
                    })
            })
        })
    }

    /// Whether an element reads the first items of a collection, which a
    /// compile for more may read (`ElemPlan::capped`).
    pub(crate) fn reads_first_items(&self) -> bool {
        self.templates
            .iter()
            .any(|t| t.tables.plans.iter().any(|p| !p.capped().is_empty()))
    }

    /// The elements the load found a collection too long for, each an error
    /// for that (`check_capped`): those it says read more items that no
    /// longer read any. A collection made shorter may have them read it.
    pub(crate) fn overfull(&self) -> Vec<crate::dast::NodeId> {
        if self.live_needs.items.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<_> = self.live_needs.items.keys().copied().collect();
        for t in &self.templates {
            for (row, plan) in t.elems.iter().zip(&t.tables.plans) {
                if !plan.capped().is_empty() {
                    found.retain(|&n| n != row.node);
                }
            }
        }
        found
    }
}
