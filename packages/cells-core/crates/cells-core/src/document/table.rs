//! The component table as a renderer or a test reads it: types, names,
//! children and prop cells.

use super::*;
use crate::components::{EntryKind, ListShape, PropAt};
use crate::fmath;

/// What one operand of a list that orders them is: a component, or the
/// entry at a place (0-based) of a list.
pub(crate) type Operand = (CompIdx, Option<u32>);

/// Whose display settings a component shows by, an index that cells give
/// choosing among several ([`ComponentTable::settings_by_cell`]).
#[derive(Debug, Clone)]
pub struct ChosenSettings {
    /// What is added to the index's cells.
    pub base: i64,
    /// The index's cells, summed; with `true`, subtracted.
    pub index: Vec<(CellIdx, bool)>,
    /// What the index names at 1, 2 and so on.
    pub of: Vec<Option<CompIdx>>,
}

/// The component table as parallel arrays indexed by [`CompIdx`]. Props are
/// implicit: component `c` of type `k` owns `prop_cells[prop_base[c] + i]` for
/// each `i` in `k.prop_defs()`, then two per point of its list, up to
/// `prop_base[c + 1]`.
#[derive(Debug, Clone, Default)]
pub struct ComponentTable {
    /// Each component's type.
    pub component_type: Vec<ComponentType>,
    /// String id of the name, or `NONE`.
    pub name: Vec<StrId>,
    /// Each component's parent, or `NONE` for the root.
    pub parent: Vec<CompIdx>,
    /// Where each component's prop cells start in `prop_cells`.
    pub prop_base: Vec<u32>,
    /// Every component's prop cells, end to end.
    pub prop_cells: Vec<CellIdx>,
    /// Where each component's children start in `child_list`.
    pub child_start: Vec<u32>,
    /// How many children each component has.
    pub child_count: Vec<u32>,
    /// Every component's children, end to end: components and text, in order.
    pub child_list: Vec<ChildEntry>,
    /// DAST element each component came from (NONE if synthesized) and the
    /// scope it was created in. Together they identify a component across
    /// rebuilds.
    pub dast_node: Vec<NodeId>,
    /// The scope each component was created in; see `dast_node`.
    pub scope: Vec<ScopeId>,
    /// The component this one is a reference to (`$P`, `<point extend="$P"/>`,
    /// a container copy's clone), or `NONE`. What a reference presents as and
    /// holds no cell for (a label, how a number is displayed) a renderer reads
    /// through it.
    pub referent: Vec<CompIdx>,
    /// What each component's `Component` and `After` attributes name
    /// (ADR 0040, 0042), as (component, attribute's position among its
    /// type's declared attributes, the component named), sorted by
    /// component.
    pub links: Vec<(CompIdx, u16, CompIdx)>,
    /// The kind of the entries of each component that decides them, a
    /// `<sort>` or `<shuffle>` of points or booleans (ADR 0053), and of
    /// each copy of one; every other component's entries are its type's.
    pub own_entries: crate::fx::HashMap<CompIdx, EntryKind>,
    /// The component whose prop each copy of a prop extends
    /// (`<number extend="$c.radius"/>`: `c`), whose display settings fill
    /// in what the copy does not write, as the current core's prop copies
    /// shadow their owner's (ADR 0107).
    pub settings_from: crate::fx::HashMap<CompIdx, CompIdx>,
    /// Those made from a property (`extend="$n.value"`): a new value, with
    /// the number display settings of what it is of and none of its other
    /// attributes (PROPERTIES-1.1).
    pub(crate) of_property: crate::fx::HashSet<CompIdx>,
    /// The places of a spreadsheet's grid whose cell an extend with rows of
    /// its own shares with its source (spreadsheet.extend, #4026).
    pub(crate) shared_places: crate::fx::HashSet<CompIdx>,
    /// The component a tag is made from as another type, whose style it has
    /// (`<number extend="$m"/>`, INHERITANCE-1.5).
    pub made_as_another: crate::fx::HashMap<CompIdx, CompIdx>,
    /// Those of `settings_from` that hold an input whole as their content
    /// (`<math>$v</math>`, `$v` an item of a repeat over inputs): they take
    /// the settings it writes, not its type's own defaults (#3630).
    pub holds_input: crate::fx::HashSet<CompIdx>,
    /// The components that are no scored item, nor looked into for one,
    /// whatever their type is to scoring: what a refused element other than
    /// an answer, an answer the author's error lost (#4818) and a repeat's
    /// item (#4346) are built as.
    pub unscored: crate::fx::HashSet<CompIdx>,
    /// Each made row of a list that a component written or named in the
    /// list gives (`$h`, a list written in it), with that component and
    /// the row's place among its entries (0-based): the row is hidden
    /// while the component is, or while the component's own row at that
    /// place is (#4278).
    pub hidden_with: crate::fx::HashMap<CompIdx, (CompIdx, u32)>,
    /// Those of `hidden_with` whose component a choice picks (a `<select>`
    /// written or named in the list), with the choice: the row is hidden
    /// while the choice is too (INHERITANCE-2.4).
    pub hidden_around: crate::fx::HashMap<CompIdx, CompIdx>,
    /// The pieces of each capped list with one whose count is a cell
    /// (`<list>$r</list>` of a repeat), in order: the component each
    /// names, None for a value written there. Each entry shows by the
    /// display settings of the component it comes from (#4658).
    pub pieces: crate::fx::HashMap<CompIdx, Vec<Option<CompIdx>>>,
    /// The operands of each list that orders them itself (a `<sort>`), in
    /// the order written: the component each is, or a list and its
    /// entry's place (0-based), None for a value written there. The row
    /// that shows one shows by its display settings (#3857).
    pub operands: crate::fx::HashMap<CompIdx, Vec<Option<Operand>>>,
    /// The repeat or select each operand of `operands` is an item of, by
    /// the list and the operand's place (0-based), but where an index
    /// names the item alone (`$r[1]`): the row that shows the operand is
    /// hidden with it too (INHERITANCE-2.4).
    pub operand_around: crate::fx::HashMap<(CompIdx, u32), CompIdx>,
    /// Each component a reference to one entry of a list of values shows
    /// or extends by (`$l[2]`), with the list and the entry's place
    /// (0-based): it is hidden while the entry is by its own hide
    /// (LISTS-1.5, #4378).
    pub entry_of: crate::fx::HashMap<CompIdx, (CompIdx, u32)>,
    /// Each component a reference to a prop of a component shows or
    /// extends by (`$q.a`), with the prop's name: which of its owner's
    /// props it is, where the owner's props share a cell (a constant).
    pub prop_of: crate::fx::HashMap<CompIdx, std::borrow::Cow<'static, str>>,
    /// Each row of a list that one entry of a list gives (`<list>$l[2]
    /// </list>`), with that list and the entry's place (0-based): it
    /// shows by the entry's display settings (LISTS-1.5, #4658).
    pub row_of_entry: crate::fx::HashMap<CompIdx, (CompIdx, u32)>,
    /// Each component showing one entry of a list by an index a cell gives
    /// (`$l[$i]`, the item of a repeat over a list), with that list, what
    /// is added to the index, and its cell: it shows by the settings of
    /// the entry there now (LISTS-1.4, #3810).
    pub entry_by_cell: crate::fx::HashMap<CompIdx, (CompIdx, i64, CellIdx)>,
    /// Each component showing whichever of several an index cells give
    /// names (`<math>$r[$i]</math>` of a repeat): it shows by the settings
    /// of the one there now (VALUES-2.1).
    pub settings_by_cell: crate::fx::HashMap<CompIdx, ChosenSettings>,
    /// Each stand-in for whichever component index cells give an `extend`
    /// names (`<point extend="$r[$i].A"/>`): a reference to the one there
    /// now ([`Document::referent`]).
    pub chosen: crate::fx::HashMap<CompIdx, ChosenSettings>,
    /// Each link a component waits on through a list entry an index from
    /// cells names (`triggerWhenObjectsClicked="$l[$i]"`, #5801): the
    /// component, its attribute, and the entries the index chooses among
    /// (ADR 0092).
    pub chosen_links: Vec<(CompIdx, u16, ChosenSettings)>,
    /// Each `$ref` child that names its referent's own value by a prop
    /// (`$P.coords`), shown as the referent is: a value, drawn though the
    /// referent is hidden (#3944).
    pub shown_as_value: crate::fx::HashSet<CompIdx>,
    /// Each copy of an answer's response (`$a.submittedResponse`,
    /// `<math extend="$a.currentResponses.mi"/>`), with the answer, or the
    /// `response` it records, whose `displayDigitsForResponses` it shows
    /// its digits by where nothing nearer writes them (#2991).
    pub response_digits: crate::fx::HashMap<CompIdx, CompIdx>,
    /// The `$ref` node each reference child's root was made for (`$g`),
    /// where its own `dast_node` is NONE: the source a reader goes to
    /// from it (CORE-REQUESTS row 85). Of an extend copied with what it
    /// extends, that extend as it is written.
    pub ref_node: crate::fx::HashMap<CompIdx, NodeId>,
    /// The cell of each attribute echoed where a reference or the view
    /// reads it, in a port of no table (ADR 0124, 0127), by component and
    /// its echo's place among the derived props: where a graph's view
    /// reads a `draggable` or a `positionFromAnchor` written as a
    /// reference.
    pub echo_cells: crate::fx::HashMap<(CompIdx, u8), CellIdx>,
    /// The cells of the style overrides a component writes as a reference,
    /// by the key's position in `style::OVERRIDES` (#3010).
    pub style_cells: crate::fx::HashMap<(CompIdx, u8), CellIdx>,
    /// The cells of the values a `<styleDefinition>` or `<stylePalette>`
    /// writes as a reference, by its node and setting
    /// (`style::setting_key`), which the scopes' tables are made of (#4203).
    pub(crate) scope_style_cells: std::collections::BTreeMap<(NodeId, u8), CellIdx>,
    /// Each `<styleDefinition>` or `<stylePalette>` a repeat, a case or an
    /// option puts in its scope (`StyleTables::placed`), by its node, with
    /// the `active` cells of the cases it is in: it is there while they
    /// are all 1 (#4195).
    pub(crate) placed_styles: Vec<(NodeId, Vec<CellIdx>)>,
}

impl ComponentTable {
    /// The layout of component `c`'s list: its type's, with the entries
    /// it decides (ADR 0053).
    pub fn shape(&self, c: CompIdx) -> ListShape {
        ListShape::new(
            self.component_type[c.index()],
            self.own_entries.get(&c).copied(),
        )
    }

    /// What `c`'s attributes of the declarations' position `attr` name,
    /// in the order written.
    pub fn linked(&self, c: CompIdx, attr: u16) -> impl Iterator<Item = CompIdx> + '_ {
        let start = self.links.partition_point(|&(k, _, _)| k < c);
        self.links[start..]
            .iter()
            .take_while(move |&&(k, _, _)| k == c)
            .filter(move |&&(_, a, _)| a == attr)
            .map(|&(_, _, t)| t)
    }

    /// The components `c`'s `target` names: what its type's `Component`
    /// attribute resolved to (ADR 0040), one, or each case's of an action
    /// every case declares (#3840).
    pub fn targets(&self, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        let attributes = self.component_type[c.index()].def().attributes;
        let attr =
            (attributes.iter()).position(|a| a.kind == crate::components::AttrKind::Component);
        attr.into_iter()
            .flat_map(move |attr| self.linked(c, attr as u16))
    }

    /// The component `c`'s `Link` attribute names, resolved in its scope:
    /// a `<ref to="$sec">`'s target, the component its `linkText` reads
    /// (#2947); none for a link written as text.
    pub fn link_target(&self, c: CompIdx) -> Option<CompIdx> {
        self.link_targets(c).next()
    }

    /// The components `c`'s `Link` attribute names: one, or of a name in the
    /// cases of a conditional, each case's (`to="$cc.b"`).
    pub(crate) fn link_targets(&self, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        let ty = self.component_type[c.index()];
        let attr = ty
            .def()
            .attributes
            .iter()
            .position(|a| a.kind == crate::components::AttrKind::Link);
        attr.into_iter()
            .flat_map(move |attr| self.linked(c, attr as u16))
    }

    /// The cell indices of component `c`'s props, in prop order
    /// (`prop_cells` from `prop_base[c]`); the cells themselves are not
    /// contiguous.
    pub fn comp_cells(&self, c: CompIdx) -> &[CellIdx] {
        let base = self.prop_base[c.index()] as usize;
        let end = self
            .prop_base
            .get(c.index() + 1)
            .map_or(self.prop_cells.len(), |&e| e as usize);
        &self.prop_cells[base..end]
    }

    /// The number of components.
    pub fn len(&self) -> usize {
        self.component_type.len()
    }

    /// The component `c` is a reference to, if it is one.
    pub fn referent(&self, c: CompIdx) -> Option<CompIdx> {
        let r = self.referent[c.index()];
        (r != CompIdx::NONE).then_some(r)
    }

    /// Whether the table holds no component.
    pub fn is_empty(&self) -> bool {
        self.component_type.is_empty()
    }

    /// A sticky group's members: its children that take part, with repeats,
    /// collects, groups and choices replaced by what they expanded to, as
    /// the current core's composites are. Each comes with the `active`
    /// cells of the cases it sits in: it is a member while they are all 1.
    pub fn sticky_members(&self, group: CompIdx) -> Vec<(CompIdx, Vec<CellIdx>)> {
        let mut out = Vec::new();
        let mut stack = vec![(group, Vec::new())];
        while let Some((c, gates)) = stack.pop() {
            let start = self.child_start[c.index()] as usize;
            let kids = &self.child_list[start..start + self.child_count[c.index()] as usize];
            for k in kids.iter().rev().filter_map(|e| e.as_comp()) {
                let ty = self.component_type[k.index()];
                match ty.structure_kind() {
                    Some(StructureKind::Transparent { .. } | StructureKind::Repeat { .. }) => {
                        stack.push((k, gates.clone()))
                    }
                    Some(StructureKind::Gate { active }) => {
                        let active = self.prop_cells[self.prop_base[k.index()] as usize + active];
                        stack.push((k, [gates.as_slice(), &[active]].concat()));
                    }
                    None if ty.sticky_layout().is_some() => out.push((k, gates.clone())),
                    None => {}
                }
            }
        }
        out
    }

    /// The components that give lists of values their entries (`$h`, a
    /// `<repeat>` written in one), and the choices around them.
    pub fn givers(&self) -> impl Iterator<Item = CompIdx> + '_ {
        let rows = self.hidden_with.values().map(|&(of, _)| of);
        let pieces = self.pieces.values().flatten().flatten().copied();
        let operands = self
            .operands
            .values()
            .flatten()
            .flatten()
            .map(|&(of, _)| of);
        let around = self
            .hidden_around
            .values()
            .chain(self.operand_around.values());
        rows.chain(pieces).chain(operands).chain(around.copied())
    }

    /// The component children of `c`, in order.
    pub fn held(&self, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        let start = self.child_start[c.index()] as usize;
        let children = &self.child_list[start..start + self.child_count[c.index()] as usize];
        children.iter().filter_map(|e| e.as_comp())
    }

    /// Per component, whether it is rendered, and whether a sticky group
    /// is above it, walking children down from `root`, as a
    /// renderer does: the root is rendered, and a child is when its parent
    /// is and its type's rule ([`Renders`](crate::components::Renders)) allows it where it is, `InGraph`
    /// only with a `<graph>` above it. A component no children list
    /// reaches (an iterate's tuple) is not rendered.
    /// The third: drawn in text as its value
    /// ([`Flags::value_in_text`](crate::components::Flags)): a function or
    /// a line outside a graph, or in math notation.
    pub fn placement(&self, root: CompIdx) -> (Vec<bool>, Vec<bool>, Vec<bool>) {
        use crate::components::Renders;
        let n = self.component_type.len();
        let (mut rendered, mut in_sticky) = (vec![false; n], vec![false; n]);
        let mut as_value = vec![false; n];
        let mut stack = vec![(root, false, false, false)];
        // The components in a graph, for the labels their parents hold apart.
        let mut in_graphs = vec![false; n];
        let mut apart = false;
        loop {
            let Some((c, in_graph, notation, sticky)) = stack.pop() else {
                if std::mem::replace(&mut apart, true) {
                    break;
                }
                for c in CompIdx::below(n) {
                    let parent = self.parent[c.index()];
                    if rendered[c.index()] || parent == CompIdx::NONE {
                        continue;
                    }
                    let ty = self.component_type[parent.index()];
                    // (A chart's series is read by the view, and placed below.)
                    if (rendered[parent.index()] || ty.def().flags.read_by_view)
                        && ty.structure_kind().is_none()
                        && self.component_type[c.index()].drawn_apart(ty)
                    {
                        stack.push((c, in_graphs[parent.index()], false, false));
                    }
                }
                continue;
            };
            let ty = self.component_type[c.index()];
            match ty.renders() {
                // One the view reads for its parent: placed, its parts not,
                // as the compile's walk has it (`place_comps`).
                Renders::Never if ty.def().flags.read_by_view => {
                    rendered[c.index()] = true;
                    in_sticky[c.index()] = sticky;
                    continue;
                }
                Renders::Never if !ty.def().flags.drawn_by_parent => continue,
                Renders::InGraph | Renders::InGraphAlone if !in_graph => {
                    as_value[c.index()] = ty.def().flags.value_in_text;
                    continue;
                }
                _ => {}
            }
            rendered[c.index()] = true;
            in_graphs[c.index()] = in_graph && !notation;
            as_value[c.index()] = (!in_graph || notation) && ty.def().flags.value_in_text;
            in_sticky[c.index()] = sticky;
            // Its children are parts it draws.
            if ty.renders() == Renders::InGraphAlone {
                continue;
            }
            // Math notation holds what a graph draws, by its value.
            let notation = notation || ty.is_notation();
            let in_graph = in_graph || ty.graph_bounds().is_some() || notation;
            let sticky = sticky || ty.is_sticky_group();
            let start = self.child_start[c.index()] as usize;
            for e in &self.child_list[start..start + self.child_count[c.index()] as usize] {
                if let Some(k) = e.as_comp() {
                    stack.push((k, in_graph, notation, sticky));
                }
            }
        }
        // One its parent holds apart from its children (a chart's
        // `<shortDescription>`) is read there too, or by a copy of the
        // parent.
        for c in CompIdx::below(n) {
            let parent = self.parent[c.index()];
            if self.component_type[c.index()].def().flags.read_by_view
                && parent != CompIdx::NONE
                && !self.held(parent).any(|x| x == c)
            {
                rendered[c.index()] = true;
            }
        }
        (rendered, in_sticky, as_value)
    }

    /// The heap memory the table holds, in bytes.
    pub fn heap_bytes(&self) -> usize {
        self.component_type.capacity() * std::mem::size_of::<ComponentType>()
            + 4 * (self.name.capacity()
                + self.parent.capacity()
                + self.prop_base.capacity()
                + self.prop_cells.capacity()
                + self.child_start.capacity()
                + self.child_count.capacity()
                + self.child_list.capacity()
                + self.dast_node.capacity()
                + self.scope.capacity()
                + self.referent.capacity())
            + self.own_entries.capacity() * 8
            + self.settings_from.capacity() * 8
            + self.made_as_another.capacity() * 8
            + self.of_property.capacity() * 4
            + self.shared_places.capacity() * 4
            + self.holds_input.capacity() * 4
            + self.unscored.capacity() * 4
            + self.hidden_with.capacity() * 12
            + self.hidden_around.capacity() * 8
            + self.pieces.capacity() * 28
            + self.operands.capacity() * 28
            + self.operand_around.capacity() * 12
            + self.entry_of.capacity() * 12
            + self.row_of_entry.capacity() * 12
            + self.entry_by_cell.capacity() * 24
            + self.settings_by_cell.capacity() * 64
            + self
                .settings_by_cell
                .values()
                .map(|s| s.of.capacity() * 8 + s.index.capacity() * 8)
                .sum::<usize>()
            + self.shown_as_value.capacity() * 4
            + self.response_digits.capacity() * 8
            + self.ref_node.capacity() * 8
    }
}

/// A `child_list` entry: a component, or a text child's string id, stored
/// with `TEXT_BIT` set. A renderer reads the list as `u32`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ChildEntry(u32);

impl ChildEntry {
    pub fn comp(c: CompIdx) -> ChildEntry {
        debug_assert_eq!(
            c.get() & TEXT_BIT,
            0,
            "component {c} collides with TEXT_BIT"
        );
        ChildEntry(c.get())
    }

    pub fn text(s: StrId) -> ChildEntry {
        ChildEntry(TEXT_BIT | s.get())
    }

    pub fn as_comp(self) -> Option<CompIdx> {
        (self.0 & TEXT_BIT == 0).then_some(CompIdx::new(self.0))
    }

    pub fn as_text(self) -> Option<StrId> {
        (self.0 & TEXT_BIT != 0).then_some(StrId::new(self.0 & !TEXT_BIT))
    }
}

/// A child of a component, as a renderer reads it: a component, or text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Child<'a> {
    /// A component child.
    Component(CompIdx),
    /// A text child.
    Text(&'a str),
}

/// The component table, as a renderer reads it: types, names, children and prop
/// cells, and the value of a cell.
impl Built {
    /// The number of components.
    pub fn n_components(&self) -> usize {
        self.components.len()
    }

    /// The type of component `c`.
    pub fn component_type(&self, c: CompIdx) -> ComponentType {
        self.components.component_type[c.index()]
    }

    /// The name of component `c`, trimmed, if it has one.
    pub fn name(&self, c: CompIdx) -> Option<&str> {
        let s = self.components.name[c.index()];
        (s != StrId::NONE).then(|| self.strings.get(s).trim())
    }

    /// The parent of component `c`; none for the root.
    pub fn parent(&self, c: CompIdx) -> Option<CompIdx> {
        let p = self.components.parent[c.index()];
        (p != CompIdx::NONE).then_some(p)
    }

    /// The children of component `c`, in order, as they are shown: what an
    /// option or a case holds as written, not the value the normalizer
    /// writes of it beside (`dast/mixed_cases.rs`).
    pub fn children(&self, c: CompIdx) -> impl Iterator<Item = Child<'_>> + '_ {
        let list = self.child_entries(c);
        let parts = |k: usize| self.parts_held(list.get(k)?.as_comp()?);
        (0..list.len())
            .filter(move |&k| k == 0 || parts(k - 1).is_none())
            .flat_map(move |k| parts(k).unwrap_or(&list[k..=k]))
            .map(move |&e| match e.as_comp() {
                Some(k) => Child::Component(k),
                None => Child::Text(self.strings.get(e.as_text().unwrap())),
            })
    }

    fn child_entries(&self, c: CompIdx) -> &[ChildEntry] {
        let (s, n) = (
            self.components.child_start[c.index()] as usize,
            self.components.child_count[c.index()] as usize,
        );
        &self.components.child_list[s..s + n]
    }

    /// What the `<_parts>` in setup `k` holds; None for any other component.
    fn parts_held(&self, k: CompIdx) -> Option<&[ChildEntry]> {
        if !self.component_type(k).is_defined_not_shown() {
            return None;
        }
        let parts = self.child_entries(k).first()?.as_comp()?;
        (self.component_type(parts).gathered_as_parts()).then(|| self.child_entries(parts))
    }

    /// Cells of the single-cell props of `c`: its type table's, in
    /// `component_type.prop_defs()` order, then two per point of its list.
    pub fn comp_cells(&self, c: CompIdx) -> &[CellIdx] {
        self.components.comp_cells(c)
    }

    /// The cell of `c`'s echo `name` planned in a port of no table, where
    /// the document reads it (ADR 0124, 0127); none where it was not.
    pub fn echo_cell(&self, c: CompIdx, name: &str) -> Option<CellIdx> {
        if self.components.echo_cells.is_empty() {
            return None;
        }
        let (op, _) = crate::components::derived::echoes_of(self.component_type(c))
            .find(|(_, d)| d.name == name)?;
        self.components.echo_cells.get(&(c, op)).copied()
    }

    /// Cells of a prop, including combined props such as a point's `coords`
    /// and list props such as a line's `points` (items flattened, live
    /// items only).
    pub fn prop_cells(&self, comp: CompIdx, prop: &str) -> Option<Vec<CellIdx>> {
        let cells = self.comp_cells(comp);
        self.prop_slots(comp, prop)
            .map(|slots| slots.into_iter().map(|i| cells[i]).collect())
    }

    /// Whether point `c`, its coordinates at props `x` and `y`, was
    /// written as one math that is no point, which `x` holds (#4070).
    fn whole_point(&self, c: CompIdx, x: usize, y: usize) -> bool {
        let cells = self.comp_cells(c);
        let at = |pi: usize| cells.get(pi).map_or(0.0, |cell| self.cells[cell.index()]);
        crate::program::is_whole(at(x), at(y))
    }

    /// Where a prop's cells are among `comp_cells(comp)`, as
    /// [`prop_cells`](Self::prop_cells) finds them.
    pub fn prop_slots(&self, comp: CompIdx, prop: &str) -> Option<Vec<usize>> {
        let component_type = self.component_type(comp);
        if let Some(parts) = component_type.combined_prop(prop) {
            // A point's coordinates are as many as it has (#2989).
            let parts = match component_type.text_kind() {
                // One written as a math that is no point is that math
                // alone (#4070).
                Some(TextKind::Coords(_, x, y, ..)) if self.whole_point(comp, x, y) => &parts[..1],
                Some(TextKind::Coords(n, ..)) => {
                    // A made point (a list's row) has two.
                    let n = self.cells[self.comp_cells(comp)[n].index()];
                    let n = if n.is_nan() { 2 } else { n as usize };
                    &parts[..n.clamp(1, parts.len())]
                }
                _ => parts,
            };
            return parts
                .iter()
                .map(|p| self.prop_slots(comp, p).map(|v| v[0]))
                .collect();
        }
        if let Some(items) = component_type.table_list(prop) {
            return items
                .iter()
                .map(|[x, y]| Some([self.prop_slots(comp, x)?[0], self.prop_slots(comp, y)?[0]]))
                .collect::<Option<Vec<_>>>()
                .map(|v| v.concat());
        }
        // The vertices of a shape over a repeat's points are the points'
        // (ADR 0075): what `$pl.vertices` reads whole holds their values,
        // none of its own, so a write of them is of the points.
        if (component_type.def().items_named).is_some_and(|i| i.names.contains(&prop)) {
            return None;
        }
        let n = self.comp_cells(comp).len();
        let shape = self.components.shape(comp);
        let coord = |k: usize, j: usize| shape.list_slot(n, k, j);
        match component_type.prop_at(prop)? {
            PropAt::Position(i) => Some(vec![i]),
            PropAt::Item(k) => (0..shape.width()).map(|j| coord(k, j)).collect(),
            PropAt::Coord(k, j) => Some(vec![coord(k, j)?]),
            PropAt::List => (1..=shape.list_len(n))
                .flat_map(|k| (0..shape.width()).map(move |j| (k, j)))
                .map(|(k, j)| coord(k, j))
                .collect(),
            PropAt::Sequence(s) => Some(shape.sequence_slots(n, s).collect()),
        }
    }

    /// Whether prop `prop` of `comp` is points: a point's coordinates (a
    /// combined prop of two parts, such as `coords`, `center` or `head`),
    /// or a list of points or one of them (`vertices`, `vertex2`). The core
    /// API moves one request's changes on such props as one point group
    /// (ADR 0006, ADR 0120).
    pub fn is_point_prop(&self, comp: CompIdx, prop: &str) -> bool {
        let component_type = self.component_type(comp);
        if component_type.combined_prop(prop).is_some() {
            // A point's or a vector's coordinates as many as it has: a
            // point of the plane when two (#2989).
            return self.prop_slots(comp, prop).is_some_and(|s| s.len() == 2);
        }
        let Some(list) = component_type.list() else {
            return false;
        };
        // Points given, or a fixed number of the table's (a segment's
        // two endpoints, #3369).
        let points = self.components.shape(comp).width() == 2
            || matches!(list.points, crate::components::ListPoints::Table(_));
        if list.names.contains(&prop) {
            return points;
        }
        points && matches!(component_type.prop_at(prop), Some(PropAt::Item(_)))
    }

    /// Whether prop `prop` of `comp` is a point's or a vector's own
    /// coordinates, as many as it has (`coords`, `head`, `displacement`,
    /// #2989), which a write of a point in the plane moves.
    pub fn is_coords_prop(&self, comp: CompIdx, prop: &str) -> bool {
        let component_type = self.component_type(comp);
        component_type.combined_prop(prop).is_some_and(|parts| {
            parts.len() == crate::limits::MAX_POINT_DIMS
                && !component_type
                    .resolve_prop(prop)
                    .is_some_and(|sel| sel.is_list_parts())
                && matches!(
                    component_type.text_kind(),
                    Some(crate::components::TextKind::Coords(..))
                )
        })
    }

    /// The name of item `k` (1-based) of list prop `prop` of `comp`
    /// (`vertex2` of `vertices`), when it has one: how the core API writes
    /// one item of a list (`PropChange.index`, ADR 0120).
    pub fn item_prop(&self, comp: CompIdx, prop: &str, k: usize) -> Option<String> {
        let list = self.component_type(comp).list()?;
        if !list.names.contains(&prop) || k == 0 {
            return None;
        }
        let name = format!("{}{k}", list.item);
        self.prop_slots(comp, &name).map(|_| name)
    }

    /// The prop a consumer's request on prop `prop` of `comp` writes: the
    /// prop itself, or the one its type's drag declaration renames it to
    /// (a circle's `center`, its `numericalCenter`; ADR 0125).
    pub fn write_prop<'p>(&self, comp: CompIdx, prop: &'p str) -> &'p str {
        self.component_type(comp).def().drag.rename(prop)
    }

    /// The props a consumer's request on prop `prop` of `comp` asks for
    /// where they are, unless the same request writes them: its type's
    /// drag anchors (one point of a ray, its other; ADR 0125). The core
    /// API adds them to the request's point group.
    pub fn held_with(&self, comp: CompIdx, prop: &str) -> &'static [&'static str] {
        self.component_type(comp).def().drag.anchors_of(prop)
    }

    /// What the changes `asked` on `comp` write instead, by its type's drag
    /// rule (a whole drag of a line given by a slope, its first point; ADR
    /// 0125), or `None` to write them as asked.
    pub fn drag_rule(
        &self,
        comp: CompIdx,
        asked: &[crate::components::Asked],
    ) -> Option<Vec<crate::components::Asked>> {
        let rule = self.component_type(comp).def().drag.rule?;
        let prop = |name: &str| {
            self.prop_cells(comp, name)
                .map(|cells| cells.iter().map(|c| self.cells[c.index()]).collect())
        };
        rule(&prop, asked)
    }

    /// The actions a consumer's request on prop `prop` of `comp` runs in
    /// place of a write, the first with the requested value as its
    /// argument; none for a plain write. An input that keeps the edit being
    /// typed apart from its value (#3277) takes a request for the edit,
    /// `immediateValue`, as its `updateImmediateValue`. One whose edit is
    /// entered into its `value` (a text input's, a code editor's) takes a
    /// request for `value` as that edit entered (`updateValue`), so an
    /// entry its value refuses snaps back, as Enter does; a math input's
    /// `value` is a plain write of its `expr`, as the bridge writes what
    /// is entered with its text. A request for the edit may be made when
    /// one for `value` may (ADR 0120).
    pub fn write_actions(&self, comp: CompIdx, prop: &str) -> &'static [&'static str] {
        const TYPING: &str = "updateImmediateValue";
        const ENTERING: &str = "updateValue";
        let component_type = self.component_type(comp);
        let actions = component_type.def().actions;
        let has = |name: &str| actions.iter().any(|a| a.name == name);
        if !has(TYPING) || !has(ENTERING) {
            return &[];
        }
        match prop {
            "immediateValue" => &[TYPING],
            "value" if component_type.prop_index("expr").is_none() => &[TYPING, ENTERING],
            _ => &[],
        }
    }

    /// The flag of the part a consumer's request on prop `prop` of `comp`
    /// moves, when it moves one part: one item of a list (`item`, a vertex
    /// or an end) its parts' flag (`verticesDraggable`,
    /// `endpointsDraggable`), a vector's `head` or `tail` its own.
    pub fn drag_part(&self, comp: CompIdx, prop: &str, item: bool) -> Option<&'static str> {
        let own = |flag: &'static str| self.prop_slots(comp, flag).map(|_| flag);
        match (prop, item) {
            ("vertices", true) => own("verticesDraggable"),
            ("endpoints", true) => own("endpointsDraggable"),
            ("head", _) => own("headDraggable"),
            ("tail", _) => own("tailDraggable"),
            _ => None,
        }
    }

    /// Whether a consumer's request on prop `prop` of `comp` moves one part
    /// of it, one with a flag of its own ([`drag_part`](Self::drag_part)) or
    /// one that holds others where they are when it moves alone (a ray's
    /// endpoint): a drag of several is of the whole, which one that can't
    /// move keeps where it was (INTERACTION-1.4, #5438).
    pub fn is_drag_part(&self, comp: CompIdx, prop: &str, item: bool) -> bool {
        self.drag_part(comp, prop, item).is_some()
            || (self.component_type(comp).def().drag.anchors.iter()).any(|&(part, _)| part == prop)
    }

    /// The 0/1 flag of `comp` that says whether a consumer's request on its
    /// prop `prop` may move it (ADR 0070, ADR 0120), as the current core's
    /// move actions read them: a part moved alone (`alone`, the only part of
    /// `comp` its request moves) its own ([`drag_part`](Self::drag_part)),
    /// anything else, the whole or more than one part, `draggable`. A type
    /// without the flag has none. Unlike a hold, it governs this
    /// component's requests only: an input bound to the same cells still
    /// writes them.
    pub fn drag_flag(
        &self,
        comp: CompIdx,
        prop: &str,
        item: bool,
        alone: bool,
    ) -> Option<&'static str> {
        let part = self.drag_part(comp, prop, item).filter(|_| alone);
        part.or_else(|| self.prop_slots(comp, "draggable").map(|_| "draggable"))
    }

    /// Whether a consumer may request prop `prop` of `comp`, unless a hold
    /// refuses it ([`is_held`](Self::is_held)): it has cells, its
    /// component's definition marks each one interactive, and none is a
    /// cell whose request is always refused ([`is_refused`](Self::is_refused)).
    /// The core API's `writable` (ADR 0120). A cell's own interactive bit is
    /// not enough: a constant is shared, so one an input's prop marks would
    /// make every prop holding the same constant look writable. An anchor
    /// held in a constant is not writable: a value's anchor outside a
    /// graph, which nothing draws or drags (ADR 0019); in a graph it is a
    /// given point or another's.
    pub fn is_writable_prop(&self, comp: CompIdx, prop: &str) -> bool {
        let Some(slots) = self.prop_slots(comp, prop) else {
            return false;
        };
        let cells = self.comp_cells(comp);
        let component_type = self.component_type(comp);
        !slots.is_empty()
            && slots.iter().all(|&i| {
                component_type.is_interactive_prop(cells.len(), i)
                    && !(cells[i].index() < self.n_const
                        && component_type.prop_defs().get(i).is_some_and(|d| {
                            matches!(d.from, crate::components::PropFrom::Anchor { .. })
                        }))
                    && !self.is_refused(cells[i])
            })
    }

    /// The single cell behind `path.prop`.
    pub fn cell(&self, path: &str, prop: &str) -> Option<CellIdx> {
        let cells = self.prop_cells(self.resolve_path(path)?, prop)?;
        (cells.len() == 1).then(|| cells[0])
    }

    /// The value of the single cell behind `name.prop` (see [`Built::cell`]).
    pub fn value(&self, name: &str, prop: &str) -> Option<f64> {
        self.cell(name, prop).map(|c| self.cells[c.index()])
    }
}

/// The component table, as text: what a component shows, read as the current
/// core reads its `text`; and the document's memory estimate.
impl Document {
    /// The string a `<text>` value cell holds (an interned string or a
    /// typed one), or "".
    pub fn text_value(&self, cell: CellIdx) -> String {
        let v = self.cells[cell.index()];
        if crate::program::is_missing(v) {
            BLANK.into()
        } else {
            self.text_of(v).unwrap_or_default().to_string()
        }
    }

    /// The math cell component `c` shows, of its prop `expr` (port
    /// index): that cell where it holds an expression, else, for a math
    /// lowered to numbers, its text as written with its leaves' values in
    /// it (`written`, #3471); none where it shows its number.
    pub(crate) fn shown_expr(&self, c: CompIdx, expr: usize) -> Option<CellIdx> {
        let cells = self.comp_cells(c);
        let held = |pi: usize| {
            cells
                .get(pi)
                .copied()
                .filter(|cell| !self.cells[cell.index()].is_nan())
        };
        held(expr).or_else(|| held(self.component_type(c).prop_index("written")?))
    }

    /// The text component `c` draws though nothing is written in it, one
    /// written to it since (a `<latex/>` an input is bound to, #5506).
    pub(crate) fn drawn_in_empty(&self, c: CompIdx) -> Option<CellIdx> {
        let ty = self.component_type(c);
        if !ty.def().flags.text_drawn
            || ty.prop_index(ty.drawn_text_prop()) != ty.prop_index("value")
            || self.children(c).next().is_some()
        {
            return None;
        }
        let cell = *self.comp_cells(c).get(ty.prop_index("value")?)?;
        self.is_essential(cell).then_some(cell)
    }

    /// The cell of the text component `c` draws in place of the one text
    /// written in it, where a change can be written to it
    /// ([`Flags::text_drawn`](crate::components::Flags::text_drawn)).
    pub(crate) fn drawn_text(&self, c: CompIdx) -> Option<CellIdx> {
        let ty = self.component_type(c);
        if !ty.def().flags.text_drawn {
            return None;
        }
        let mut children = self.children(c);
        if !matches!(
            (children.next(), children.next()),
            (Some(Child::Text(_)), None)
        ) {
            return None;
        }
        let cell = *self
            .comp_cells(c)
            .get(ty.prop_index(ty.drawn_text_prop())?)?;
        self.is_essential(cell).then_some(cell)
    }

    /// The children of `k`, one run per iteration, where it is a repeat
    /// whose iterations each hold as many: what a shuffle of components
    /// moves whole, an iteration one item (LISTS-2.5, #3163). A select's, one
    /// run per pick, each of one component (#5316). None for anything else.
    pub(crate) fn iteration_runs(&self, k: CompIdx) -> Option<Vec<Vec<Child<'_>>>> {
        if self.component_type(k).chooses_at_load() {
            let picks = self
                .children(k)
                .filter(|c| matches!(c, Child::Component(_)));
            return Some(picks.map(|c| vec![c]).collect());
        }
        let Some(crate::components::StructureKind::Repeat { count }) =
            self.component_type(k).structure_kind()
        else {
            return None;
        };
        let n = self.cells[self.comp_cells(k).get(count)?.index()];
        if n.is_nan() || n < 0.0 {
            return None;
        }
        let n = n as usize;
        let kids: Vec<Child<'_>> = self.children(k).collect();
        if n == 0 {
            return kids.is_empty().then(Vec::new);
        }
        if !kids.len().is_multiple_of(n) {
            return None;
        }
        Some(kids.chunks(kids.len() / n).map(<[_]>::to_vec).collect())
    }

    /// The children of `c`, each a part of what it shows: in a list of
    /// components, where a select is, its picks, each an item as
    /// `numItems` counts them (LISTS-2.5), where each is one component.
    pub(crate) fn listed_children(&self, c: CompIdx) -> Vec<Child<'_>> {
        let list = self
            .component_type(c)
            .plays(crate::components::Role::ItemList);
        let mut out = Vec::new();
        for child in self.children(c) {
            if let Child::Component(k) = child
                && list
                && self.component_type(k).chooses_at_load()
                && !crate::view::read::hides(self, k)
            {
                let mut picks: Vec<_> = self.component_children(k).collect();
                let scopes = picks.len();
                picks.dedup_by_key(|p| self.components.scope[p.index()]);
                if picks.len() == scopes {
                    out.extend(picks.into_iter().map(Child::Component));
                    continue;
                }
            }
            out.push(child);
        }
        out
    }

    /// The text a component shows, as the current core's `text` state
    /// variable reads it: text children and inline values, through the
    /// active case of a reactive choice only.
    pub fn rendered_text(&self, c: CompIdx) -> String {
        let mut out = String::new();
        self.push_text(c, &mut out);
        out
    }

    /// Whether `c` is a list of components made from a name the cases of a
    /// conditional declare, none of them shown: one blank (LISTS-1.8,
    /// #3840).
    pub(crate) fn lists_no_case(&self, c: CompIdx) -> bool {
        self.case_gates(c)
            .is_some_and(|gates| gates.iter().all(|cell| self.cells[cell.index()] != 1.0))
    }

    /// Where `c` is a list of components made from a name the cases of a
    /// conditional declare, whether each case is shown: what
    /// [`lists_no_case`](Self::lists_no_case) reads.
    pub(crate) fn case_gates(&self, c: CompIdx) -> Option<Vec<CellIdx>> {
        use crate::components::Role;
        if !self.component_type(c).plays(Role::ItemList) {
            return None;
        }
        let mut items = self.component_children(c);
        let (Some(choice), None) = (items.next(), items.next()) else {
            return None;
        };
        let gates: Vec<CellIdx> = self
            .component_children(choice)
            .map(|case| {
                let ty = self.component_type(case);
                let mut held = self.component_children(case);
                let list = held
                    .next()
                    .is_some_and(|k| self.component_type(k).plays(Role::ItemList));
                if !ty.plays(Role::Case) || !list || held.next().is_some() {
                    return None;
                }
                self.comp_cells(case).get(ty.gate_prop()?).copied()
            })
            .collect::<Option<_>>()?;
        (!gates.is_empty()).then_some(gates)
    }

    fn push_text(&self, c: CompIdx, out: &mut String) {
        if self.extends_none(c) {
            out.push('＿');
            return;
        }
        let cells = self.comp_cells(c);
        let value = |pi: usize| cells.get(pi).map(|cell| self.cells[cell.index()]);
        let ty = self.component_type(c);
        // A hidden list shows nothing (ADR 0041, decision 9).
        if (ty.list_entry().is_some() || ty.lists_items())
            && ty
                .prop_index("hide")
                .and_then(value)
                .is_some_and(|h| h != 0.0 && !h.is_nan())
        {
            return;
        }
        // A `<sort>` or `<shuffle>` of components (LISTS-2.5) shows them
        // in its order (`componentOrder`, after its entries): separated by
        // commas unless one is a block.
        if ty
            .prop_index("inOrderOfComponents")
            .and_then(value)
            .is_some_and(|v| v == 1.0)
        {
            // Its items: a copied list of components among its children
            // its items (LISTS-2.5).
            // A repeat's iterations each one, moved whole (#3163).
            let mut kids: Vec<Vec<Child<'_>>> = Vec::new();
            let mut todo: Vec<CompIdx> = self
                .children(c)
                .filter_map(|ch| match ch {
                    Child::Component(k) => Some(k),
                    Child::Text(_) => None,
                })
                .collect();
            todo.reverse();
            while let Some(k) = todo.pop() {
                // A collect's, what it gathers (#5528).
                if self
                    .component_type(k)
                    .plays(crate::components::Role::ItemList)
                    || self.component_type(k).def().machinery
                        == Some(crate::components::Machinery::Collect)
                {
                    let mut more: Vec<CompIdx> = self
                        .children(k)
                        .filter_map(|ch| match ch {
                            Child::Component(k) => Some(k),
                            Child::Text(_) => None,
                        })
                        .collect();
                    more.reverse();
                    todo.extend(more);
                } else if let Some(runs) = self.iteration_runs(k) {
                    kids.extend(runs);
                } else {
                    kids.push(vec![Child::Component(k)]);
                }
            }
            let n = kids.len();
            let start = ty.prop_defs().len() + n;
            let order = cells.get(start..start + n).unwrap_or(&[]);
            // A block among them turns the commas off (LISTS-2.1).
            let block = kids.iter().flatten().any(|ch| match *ch {
                Child::Component(k) => self.shows_block(k),
                Child::Text(_) => false,
            });
            for (i, cell) in order.iter().enumerate() {
                let at = self.cells[cell.index()];
                let Some(item) = (at >= 1.0).then(|| kids.get(at as usize - 1)).flatten() else {
                    continue;
                };
                if i > 0 && !block {
                    out.push_str(", ");
                }
                let mut text = String::new();
                for ch in item {
                    match *ch {
                        Child::Component(k) => self.push_text(k, &mut text),
                        Child::Text(t) => text.push_str(t),
                    }
                }
                out.push_str(text.trim());
            }
            return;
        }
        let shape = self.components.shape(c);
        // A value list shows its entries, separated by commas (ADR 0041).
        // A point list's own points (`(1, 2), (3, 4)`) likewise; a shape's
        // vertices are no text of it.
        if let Some(kind) = shape
            .entry()
            .filter(|&k| k != EntryKind::Point || ty.entry_row().is_some())
            .filter(|_| shape.width() > 0)
        {
            let n_table = ty.prop_defs().len();
            let end = n_table + shape.width() * shape.list_len(cells.len());
            let entries = &cells[n_table.min(cells.len())..end.min(cells.len())];
            // Commas between the entries, unless the list says not.
            let separator = match self.attr_through(c, "asList") {
                Some(t) if t.trim().eq_ignore_ascii_case("false") => "",
                _ => ", ",
            };
            // A capped list's entries stop at its live length (ADR 0041).
            let live = ty
                .live_len()
                .and_then(value)
                .map_or(usize::MAX, |l| if l > 0.0 { l as usize } else { 0 });
            // Each entry shows rounded by its display settings: its row's,
            // the list's filling in the rest (ADR 0071).
            let rows: Vec<CompIdx> = self
                .children(c)
                .filter_map(|ch| match ch {
                    Child::Component(k) => Some(k),
                    Child::Text(_) => None,
                })
                .collect();
            let mut first = true;
            for (k, entry) in entries.chunks(shape.width().max(1)).take(live).enumerate() {
                // A hidden entry is skipped, whatever hides it (LISTS-1.5).
                if rows
                    .get(k)
                    .is_some_and(|&row| crate::view::read::hides(self, row))
                {
                    continue;
                }
                let cell = entry[0];
                let v = self.cells[cell.index()];
                let display = || self.display_settings(rows.get(k).copied().unwrap_or(c)).0;
                // An entry that is an empty list (a list of its own written
                // in it, set to none) shows nothing, and no separator.
                let held = matches!(kind, EntryKind::Number | EntryKind::Math | EntryKind::Any)
                    .then(|| self.held_display_text(cell, &display()));
                if held.as_deref() == Some("") {
                    continue;
                }
                if !first {
                    out.push_str(separator);
                }
                first = false;
                match kind {
                    EntryKind::Number | EntryKind::Math | EntryKind::Any => {
                        out.push_str(held.as_deref().unwrap_or_default())
                    }
                    EntryKind::Text => out.push_str(&self.text_value(cell)),
                    EntryKind::Boolean => out.push_str(boolean_text(v)),
                    // A point that is one math (#4070) is that math.
                    EntryKind::Point
                        if entry.get(1).is_some_and(|y| {
                            crate::program::is_whole(v, self.cells[y.index()])
                        }) =>
                    {
                        out.push_str(&self.held_display_text(cell, &display()));
                    }
                    EntryKind::Point => {
                        let y = entry.get(1).map_or(f64::NAN, |&c| self.shown_value(c));
                        let v = self.shown_value(cell);
                        // An entry that is no coordinates (a list of
                        // vectors' `[5,6]`, row 70) is the blank.
                        if crate::program::is_missing(v) && crate::program::is_missing(y) {
                            out.push_str(BLANK);
                        } else {
                            // Rounded as the point itself is (ADR 0107), a
                            // coordinate that is no number as its math
                            // (ADR 0139).
                            let display = display();
                            let shown = |cell: Option<&CellIdx>| match cell {
                                Some(&cell) => self.held_display_text(cell, &display),
                                None => format_number(f64::NAN),
                            };
                            let (x, y) = (shown(entry.first()), shown(entry.get(1)));
                            out.push_str(&format!("({x}, {y})"));
                        }
                    }
                }
            }
            return;
        }
        // A repeat (a structural sequence's numbers among them, ADR 0041)
        // and a collect show their items as a list: an iteration's
        // children, or a gathered one, each one item, separated by
        // commas unless the list says not or an item is a block (LISTS-1.1),
        // as the bridge draws them.
        if ty.text_kind().is_none() && ty.lists_items() {
            self.push_items_text(c, ty, out);
            return;
        }
        let shown =
            |pi: usize| (cells.get(pi)).map_or(f64::NAN, |&cell| self.shown_value_of(c, cell));
        if let Some(cell) = self.drawn_in_empty(c) {
            out.push_str(self.text_of(self.cells[cell.index()]).unwrap_or_default());
            return;
        }
        match ty.text_kind() {
            // A line is its equation in text (REFERENCES-2.2, #5187).
            None if ty.shows_equation() => {
                let cell = (ty.prop_index("equation")).and_then(|pi| cells.get(pi));
                match cell.filter(|cell| !self.cells[cell.index()].is_nan()) {
                    Some(&cell) => {
                        out.push_str(&self.held_display_text(cell, &self.display_settings(c).0))
                    }
                    None => out.push_str(BLANK),
                }
            }
            // One whose text the load doesn't keep (an atom's, drawn from its
            // LaTeX) shows that: its text is none there, not empty.
            Some(TextKind::Text(pi)) if !self.is_live(cells[pi]) => {
                let latex = ty.prop_index("latex").and_then(|pi| cells.get(pi));
                out.push_str(&self.text_value(*latex.unwrap_or(&cells[pi])));
            }
            Some(TextKind::Text(pi)) => out.push_str(&self.text_value(cells[pi])),
            // A type with display settings shows its number rounded by
            // them (ADR 0058, ADR 0071).
            Some(TextKind::Number(pi)) if self.has_display_settings(c) => {
                let v = value(pi).unwrap_or(f64::NAN);
                if crate::program::is_missing(v) {
                    out.push_str(BLANK);
                } else if let Some(h) = self.number_shown_math(c, shown(pi)) {
                    // A coordinate that is no number, `$P.x` of `(a, 2)`,
                    // which the current core holds as math (#3441).
                    let display = self.display_settings(c).0;
                    out.push_str(&self.math.engine.display_text(h, &display));
                } else if crate::program::is_blank_number(v) {
                    out.push_str(BLANK);
                } else {
                    out.push_str(&self.display_settings(c).0.number_text(v));
                }
            }
            Some(TextKind::Number(pi)) => {
                let v = value(pi).unwrap_or(f64::NAN);
                match self.number_shown_math(c, shown(pi)) {
                    // A coordinate that is no number (#3441).
                    Some(h) => out.push_str(&self.math.engine.text(h)),
                    None if crate::program::is_blank_number(v) => out.push_str(BLANK),
                    None => out.push_str(&format_number(v)),
                }
            }
            // The exact number a reader typed, beside its number (ADR 0141).
            // Where the math shows no formula of its own (`2 * 25`, #3471).
            Some(TextKind::Math(expr, pi))
                if self.shown_expr(c, expr).is_none()
                    && let Some(&h) = cells.get(pi).and_then(|cell| self.sym.exact.get(cell)) =>
            {
                let (display, _) = self.display_settings(c);
                out.push_str(&self.math.engine.display_text(h.typed(), &display));
            }
            Some(TextKind::Math(expr, pi)) if self.has_display_settings(c) => {
                let (display, _) = self.display_settings(c);
                match self.shown_expr(c, expr) {
                    Some(e) => out.push_str(&self.display_text(e, &display)),
                    _ => {
                        let v = value(pi).unwrap_or(f64::NAN);
                        if crate::program::is_missing(v) {
                            out.push_str(BLANK);
                        } else if let Some(h) = crate::program::symbolic_handle(v) {
                            // A math that is no number, `$P.x` of `(a, 2)` (#3441).
                            out.push_str(
                                &self
                                    .math
                                    .engine
                                    .display_text(crate::sym::Handle::new(h), &display),
                            );
                        } else {
                            out.push_str(&display.number_text(v));
                        }
                    }
                }
            }
            Some(TextKind::Boolean(pi)) => out.push_str(boolean_text(value(pi).unwrap_or(0.0))),
            // A math value shows rounded by its settings as the bridge
            // draws it: an entry of a list by the list's, else by the
            // defaults (ADR 0071).
            Some(TextKind::Held(pi)) => {
                if let Some(&cell) = cells.get(pi) {
                    out.push_str(&self.held_display_text(cell, &self.display_settings(c).0));
                }
            }
            Some(TextKind::Math(expr, pi)) => match self.shown_expr(c, expr) {
                Some(e) => out.push_str(&self.math_text(e)),
                None => {
                    let v = value(pi).unwrap_or(f64::NAN);
                    match crate::program::symbolic_handle(v) {
                        // A math that is no number (#3441).
                        Some(h) => out.push_str(&self.math.engine.text(crate::sym::Handle::new(h))),
                        None => out.push_str(&format_number(v)),
                    }
                }
            },
            // A point written as one math that is no point: that math (#4070).
            Some(TextKind::Pair(x, y) | TextKind::Coords(_, x, y, ..))
                if self.whole_point(c, x, y) =>
            {
                out.push_str(&self.held_display_text(cells[x], &self.display_settings(c).0));
            }
            // Rounded by its settings, as a math value (ADR 0071): a
            // point's or a vector's coordinates (ADR 0107).
            Some(TextKind::Pair(x, y)) => {
                let display = self.display_settings(c).0;
                let shown = |pi: usize| match cells.get(pi) {
                    Some(&cell) => self.held_display_text(cell, &display),
                    None => format_number(f64::NAN),
                };
                out.push_str(&format!("({}, {})", shown(x), shown(y)));
            }
            // A vector whose pieces disagree has no value: the blank (#2989);
            // so has a point of no coordinates (an extend of a math holding
            // no pair), as the current core shows it (CORE-REQUESTS row 93).
            Some(TextKind::Coords(n, ..))
                if value(n).is_some_and(|v| crate::program::is_missing(v) || v.is_nan()) =>
            {
                out.push_str(BLANK)
            }
            Some(TextKind::Coords(n, x, y, z, x4)) => {
                let display = self.display_settings(c).0;
                let n = value(n)
                    .filter(|n| *n > 0.0)
                    .map_or(2, |n| (n as usize).min(crate::limits::MAX_POINT_DIMS));
                // A coordinate that is a math whose value is a list (a
                // `<convertSetToList>`) is one, in its brackets among the
                // others, as a math's tuple shows it (#4534, #4315).
                let entries: Vec<String> = [x, y, z, x4][..n]
                    .iter()
                    .map(|&pi| match cells.get(pi) {
                        Some(&cell) if n > 1 && self.holds_a_list(cell) => {
                            format!("({})", self.held_display_text(cell, &display))
                        }
                        Some(&cell) => self.held_display_text(cell, &display),
                        None => format_number(f64::NAN),
                    })
                    .collect();
                // In angle brackets where a vector says so (#3428).
                let angled = self.component_type(c).angle_position().and_then(value) == Some(1.0);
                match &entries[..] {
                    [one] => out.push_str(one),
                    _ if angled => out.push_str(&format!("⟨{}⟩", entries.join(", "))),
                    _ => out.push_str(&format!("({})", entries.join(", "))),
                }
            }
            Some(TextKind::Tuple(n, x1)) => {
                let n = value(n).filter(|n| *n > 0.0).map_or(0, |n| n as usize);
                let entries: Vec<String> = (x1..x1 + n)
                    .map(|pi| {
                        cells
                            .get(pi)
                            .map_or(BLANK.into(), |&cell| self.held_text(cell))
                    })
                    .collect();
                out.push_str(&format!("({})", entries.join(", ")));
            }
            Some(TextKind::Delimited(before, after)) => {
                out.push_str(before);
                self.push_children_text(c, out);
                out.push_str(after);
            }
            Some(TextKind::Separated(separator)) => {
                let mut first = true;
                for ch in self.children(c) {
                    let text = match ch {
                        Child::Text(t) => t.trim().to_string(),
                        Child::Component(k) if self.never_rendered(k) => continue,
                        Child::Component(k) => self.rendered_text(k).trim().to_string(),
                    };
                    if text.is_empty() {
                        continue;
                    }
                    if !first {
                        out.push_str(separator);
                    }
                    out.push_str(&text);
                    first = false;
                }
            }
            None if ty
                .gate_prop()
                .is_some_and(|active| value(active) != Some(1.0)) => {}
            None if matches!(ty.structure_kind(), Some(StructureKind::Transparent { .. }))
                && ty
                    .prop_index("hide")
                    .and_then(value)
                    .is_some_and(|h| h != 0.0 && !h.is_nan()) => {}
            // `<group displayWithCommas>`, or a list of components: its
            // children are a list (LISTS-1.1), as the bridge draws it.
            None if (matches!(ty.structure_kind(), Some(StructureKind::Transparent { .. }))
                || ty.plays(crate::components::Role::ItemList))
                && self
                    .attr_through(c, "asList")
                    .map_or(ty.plays(crate::components::Role::ItemList), |t| {
                        !t.trim().eq_ignore_ascii_case("false")
                    }) =>
            {
                self.push_group_list_text(c, out)
            }
            None => self.push_children_text(c, out),
        }
    }

    /// The text of what `cell` holds, as [`Self::held_text`], a number or
    /// an expression rounded and written by `display`.
    /// Whether `cell` holds a math whose value is a list (`1, 2`): a math
    /// cell's, or a number cell's that holds a math that is no number.
    fn holds_a_list(&self, cell: CellIdx) -> bool {
        let v = self.shown_value(cell);
        let h = match self.value_types[cell.index()] {
            crate::program::ValueType::Math => v,
            crate::program::ValueType::Number => match crate::program::symbolic_handle(v) {
                Some(h) => f64::from(h),
                None => return false,
            },
            _ => return false,
        };
        self.math.engine.is_list(h)
    }

    fn held_display_text(&self, cell: CellIdx, display: &crate::sym::Display) -> String {
        let v = self.shown_value(cell);
        match self.value_types[cell.index()] {
            crate::program::ValueType::Math if v.is_nan() => BLANK.into(),
            crate::program::ValueType::Math => self.display_text(cell, display),
            crate::program::ValueType::Number if crate::program::is_missing(v) => BLANK.into(),
            crate::program::ValueType::Number if v.is_finite() => display.number_text(v),
            // A math that is no number, a point's `a` (#3441).
            crate::program::ValueType::Number
                if let Some(h) = crate::program::symbolic_handle(v) =>
            {
                self.math
                    .engine
                    .display_text(crate::sym::Handle::new(h), display)
            }
            _ => self.held_text(cell),
        }
    }

    /// The text of what `cell` holds: a math cell's expression (the blank
    /// one for none), a string, or a number.
    fn held_text(&self, cell: CellIdx) -> String {
        match self.value_types[cell.index()] {
            crate::program::ValueType::Math if self.cells[cell.index()].is_nan() => {
                "\u{ff3f}".into()
            }
            crate::program::ValueType::Math => self.math_text(cell),
            crate::program::ValueType::Text => self.text_value(cell),
            crate::program::ValueType::Number => {
                match crate::program::symbolic_handle(self.shown_value(cell)) {
                    // A math that is no number, a point's `a` (#3441).
                    Some(h) => self.math.engine.text(crate::sym::Handle::new(h)),
                    None => format_number(self.cells[cell.index()]),
                }
            }
        }
    }

    /// The text of list-like `c` (`lists_items`): each item's text, its
    /// whitespace around it dropped, an empty one skipped, separated by
    /// commas unless `asList="false"` or an item holds a block (a `<p>` in
    /// an iteration).
    fn push_items_text(&self, c: CompIdx, ty: ComponentType, out: &mut String) {
        let per_scope = matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }));
        let children: Vec<Child<'_>> = self.children(c).collect();
        let iterations = if per_scope {
            self.iteration_chunks(&children)
        } else {
            None
        };
        let mut items: Vec<String> = Vec::new();
        let mut block = false;
        let mut last_scope = None;
        // The iteration the last item is, where they are plain.
        let mut last_iteration = None;
        for (i, ch) in children.iter().enumerate() {
            let (text, scope) = match *ch {
                Child::Text(t) => (t.to_string(), None),
                Child::Component(k) if self.never_rendered(k) => continue,
                // A hidden item is skipped (LISTS-1.1, ADR 0071).
                Child::Component(k)
                    if self.hidden_value(k)
                        || ty.lists_iterations_points() && crate::view::read::hides(self, k) =>
                {
                    continue;
                }
                Child::Component(k) => {
                    block |= self.shows_block(k);
                    let scope = per_scope.then(|| self.components.scope[k.index()]);
                    (self.rendered_text(k), scope)
                }
            };
            match (items.last_mut(), iterations) {
                // Each iteration's children are one item, the text before
                // its first component included.
                (Some(last), Some(m)) if last_iteration == Some(i / m) => last.push_str(&text),
                (_, Some(m)) => {
                    items.push(text);
                    last_iteration = Some(i / m);
                }
                // Text, or a component of the iteration before it, is part
                // of the item it follows.
                (Some(last), None) if per_scope && (scope.is_none() || scope == last_scope) => {
                    last.push_str(&text)
                }
                _ if !per_scope && text.trim().is_empty() => {}
                _ => items.push(text),
            }
            if scope.is_some() {
                last_scope = scope;
            }
        }
        // A copy in an extend of what holds it reads its original's
        // (REFERENCES-2.1, #4643).
        let as_list = self.attr_through(c, "asList").or_else(|| {
            let source = self.copied_row(c)?;
            self.attr_through(source, "asList")
        });
        let separator = match as_list {
            Some(t) if t.trim().eq_ignore_ascii_case("false") => "",
            _ if block => "",
            _ => ", ",
        };
        crate::program::texts::join_items(items.iter().map(String::as_str), separator, out);
    }

    /// The text of a container that lists its children (`<group
    /// displayWithCommas>`): each text child and each component one part of
    /// [`join_listed`](crate::program::texts::join_listed); with a block
    /// among them, one after the other.
    fn push_group_list_text(&self, c: CompIdx, out: &mut String) {
        if self.lists_no_case(c) {
            out.push_str(BLANK);
            return;
        }
        let mut parts: Vec<String> = Vec::new();
        let mut block = false;
        for ch in self.listed_children(c) {
            parts.push(match ch {
                Child::Text(t) => t.to_string(),
                Child::Component(k)
                    if self.never_rendered(k)
                        || self.hidden_value(k)
                        || self.revealed(k) != crate::document::Revealed::Shown =>
                {
                    String::new()
                }
                Child::Component(k) => {
                    let text = self.rendered_text(k);
                    block |= !text.trim().is_empty() && self.shows_block(k);
                    text
                }
            });
        }
        if block {
            for text in parts {
                out.push_str(&text);
            }
            return;
        }
        crate::program::texts::join_listed(&parts, out);
    }

    /// Whether item `c` of a list is a block, or a composite that shows
    /// one: a repeat, a group or a chosen case in it (LISTS-2.1).
    fn shows_block(&self, c: CompIdx) -> bool {
        let ty = self.component_type(c);
        if ty.structure_kind().is_none() && !ty.plays(crate::components::Role::ItemList) {
            return ty.is_block();
        }
        ty.gate_prop()
            .and_then(|active| self.comp_cells(c).get(active))
            .is_none_or(|cell| self.cells[cell.index()] == 1.0)
            && self.children(c).any(|ch| match ch {
                Child::Component(k) => {
                    !self.never_rendered(k)
                        && !self.hidden_value(k)
                        && self.revealed(k) == crate::document::Revealed::Shown
                        && self.shows_block(k)
                }
                Child::Text(_) => false,
            })
    }

    fn push_children_text(&self, c: CompIdx, out: &mut String) {
        for ch in self.children(c) {
            match ch {
                Child::Text(t) => {
                    let drawn = self.drawn_text(c).map(|k| self.cells[k.index()]);
                    out.push_str(drawn.and_then(|id| self.text_of(id)).unwrap_or(t));
                }
                // A step a cascade holds back, or a message it does not
                // show, is not in the text (ADR 0062).
                Child::Component(k) if self.revealed(k) != crate::document::Revealed::Shown => {}
                Child::Component(k) if self.never_rendered(k) => {}
                // A value its `hide` hides is not in its parent's text
                // (ADR 0071).
                Child::Component(k) if self.hidden_value(k) => {}
                // A footnote is a note on the text, not in it
                // (footnote.marker).
                Child::Component(k) if self.component_type(k).is_a_note() => {}
                Child::Component(k) => self.push_text(k, out),
            }
        }
    }

    /// How many of a repeat's `children` each iteration contributes, when
    /// that is plain: every iteration contributes as many as its template
    /// has, so where the children divide evenly among the iterations their
    /// components name, each in its own run, that share is one iteration's.
    /// None when no component names an iteration, or they do not divide so.
    fn iteration_chunks(&self, children: &[Child<'_>]) -> Option<usize> {
        let scope_of = |ch: &Child<'_>| match *ch {
            Child::Component(k) => Some(self.components.scope[k.index()]),
            Child::Text(_) => None,
        };
        let mut scopes: Vec<_> = children.iter().filter_map(scope_of).collect();
        scopes.dedup();
        let n = scopes.len();
        if n == 0 || !children.len().is_multiple_of(n) {
            return None;
        }
        let m = children.len() / n;
        children
            .chunks(m)
            .zip(&scopes)
            .all(|(chunk, s)| chunk.iter().filter_map(scope_of).all(|k| k == *s))
            .then_some(m)
    }

    /// Whether child `k` is never rendered (a `<setup>`, in a repeat's body
    /// as anywhere): the current core's `text` leaves it out.
    fn never_rendered(&self, k: CompIdx) -> bool {
        self.component_type(k).renders() == crate::components::Renders::Never
    }

    /// The heap memory the document holds, in bytes, by part.
    pub fn memory_estimate(&self) -> MemoryEstimate {
        MemoryEstimate {
            cells: self.cells.capacity() * 8,
            program: self.program.instrs.capacity() * std::mem::size_of::<crate::program::Instr>()
                + self.program.producer.capacity() * 4
                + self.math.engine.heap_bytes(),
            components: self.components.heap_bytes() + self.interactive.capacity() * 8,
            strings: self.strings.heap_bytes(),
            structure: self.session.heap_bytes()
                + self.structure.essential_slots.capacity() * 8
                + self.structure.essential_keys.capacity() * 8
                + self.loaded.keys.heap_bytes(),
            attrs: self.loaded.literal_attrs.heap_bytes(),
        }
    }
}

/// A number as text the way the current core shows one: integers without a
/// decimal point, otherwise up to ten significant digits.
/// How the missing value shows (ADR 0046): `＿`, as DoenetML prints a
/// blank.
pub(crate) const BLANK: &str = "\u{ff3f}";

/// A boolean as text: `true`, `false`, or the blank for a missing one.
fn boolean_text(v: f64) -> &'static str {
    if crate::program::is_missing(v) {
        BLANK
    } else if v == 1.0 {
        "true"
    } else {
        "false"
    }
}

/// A number as text, as the current core formats one; the missing value is
/// the blank and the NaN of a computation with no value `NaN`.
pub(crate) fn format_number(v: f64) -> String {
    if crate::program::is_missing(v) {
        return BLANK.into();
    }
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let s = format!(
        "{:.*}",
        (9 - fmath::log10(v.abs()).floor() as i32).clamp(0, 15) as usize,
        v
    );
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
#[path = "table.test.rs"]
mod tests;
