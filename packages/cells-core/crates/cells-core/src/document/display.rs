//! A number's and a math's display settings (ADR 0058, ADR 0071), as a
//! reader resolves them: the nearest of the component and its referents
//! that writes a setting gives it, digits and decimals together, as the
//! current core's `utils/numberDisplay.js` does and the bridge's
//! `displaySettings` (`contracts.ts`) does for a math's LaTeX. The text
//! the core composes (`rendered_text`) rounds by them.

use super::*;
use crate::components::values::over_value::is_over_value;
use crate::components::{Machinery, Role};
use crate::sym::Display;

/// The props a type declares for its display settings (ADR 0058), in the
/// order of the six numbers a reader passes as settings.
pub(crate) const SETTINGS: [&str; 6] = [
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
];

/// What is written of [`DISPLAY_SETTINGS`], in their order: the value the
/// DoenetML fixes, NaN for none; and whether another value gives it, which
/// the container's echo holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Settings(
    pub(crate) [f64; SETTINGS.len()],
    pub(crate) [bool; SETTINGS.len()],
);

impl Settings {
    pub(crate) const NONE: Settings = Settings([f64::NAN; SETTINGS.len()], [false; SETTINGS.len()]);

    pub(crate) fn writes(&self, k: usize) -> bool {
        !self.0[k].is_nan() || self.1[k]
    }

    pub(crate) fn is_none(&self) -> bool {
        !(0..SETTINGS.len()).any(|k| self.writes(k))
    }

    /// These, filled in by those of the container it is a copy of: digits
    /// and decimals as one, each other by itself.
    pub(crate) fn or(mut self, outer: &Settings) -> Settings {
        let digits = self.writes(0) || self.writes(1);
        for k in 0..SETTINGS.len() {
            if !(self.writes(k) || k < 2 && digits) {
                (self.0[k], self.1[k]) = (outer.0[k], outer.1[k]);
            }
        }
        self
    }
}

/// What the containers around a component say of its display settings.
#[derive(Debug, Clone)]
pub(crate) struct Around<X> {
    /// What the nearest that fixes each says, NaN for none.
    pub(crate) fixed: [f64; SETTINGS.len()],
    /// Those nearer whose echo holds one, by its place, nearest first: each
    /// says it while it is no blank (VALUES-1.7).
    pub(crate) live: Vec<(usize, X)>,
}

impl<X> Around<X> {
    /// What the containers that write `said`, nearest first, say; None where
    /// they write none.
    pub(crate) fn of(said: impl IntoIterator<Item = (X, Settings)>) -> Option<Self>
    where
        X: Copy,
    {
        let mut around = Around {
            fixed: [f64::NAN; SETTINGS.len()],
            live: Vec::new(),
        };
        let mut open = [true; SETTINGS.len()];
        let mut any = false;
        for (x, s) in said {
            any |= !s.is_none();
            for (k, open) in open.iter_mut().enumerate().filter(|(_, open)| **open) {
                if s.1[k] {
                    around.live.push((k, x));
                } else if s.writes(k) || k < 2 && s.writes(1 - k) {
                    // Digits and decimals are one: the other says both.
                    around.fixed[k] = s.0[k];
                    *open = false;
                }
            }
        }
        any.then_some(around)
    }

    /// The containers whose echo may hold setting `k`, farthest first.
    pub(crate) fn live(&self, k: usize) -> impl Iterator<Item = X> + '_
    where
        X: Copy,
    {
        (self.live.iter().rev())
            .filter(move |(at, _)| *at == k)
            .map(|&(_, x)| x)
    }

    /// Whether a container says setting `k`.
    pub(crate) fn says(&self, k: usize) -> bool {
        !self.fixed[k].is_nan() || self.live.iter().any(|(at, _)| *at == k)
    }
}

/// The display settings containers write, by their DAST nodes
/// (INHERITANCE-1.5, #3214): the build, the template graph and the view each
/// read what is around a component here.
#[derive(Debug, Clone, Default)]
pub(crate) struct ContainerSettings {
    /// What each says.
    pub(crate) said: HashMap<NodeId, Settings>,
}

impl ContainerSettings {
    /// What the containers `around`, nearest first, each with its node, say;
    /// none where they write none.
    pub(crate) fn of<X: Copy>(
        &self,
        around: impl IntoIterator<Item = (X, NodeId)>,
    ) -> Option<Around<X>> {
        if self.said.is_empty() {
            return None;
        }
        Around::of((around.into_iter()).filter_map(|(x, n)| Some((x, *self.said.get(&n)?))))
    }
}

/// Display settings, as a reader resolves them.
impl Document {
    /// Whether components of `c`'s type round what they show by their
    /// display settings: the types that declare them (ADR 0058).
    pub fn has_display_settings(&self, c: CompIdx) -> bool {
        self.component_type(c).prop_index(SETTINGS[0]).is_some()
    }

    /// The display settings of `c`: from the nearest of `c` and its
    /// referents that writes digits or decimals, both (the one it does
    /// not write off: digits 0, decimals none), else 3 digits and at
    /// least 2 decimals; each other setting from the nearest that writes
    /// it, else its default. Also the cells read, for a reader that
    /// recomputes when one changes.
    pub fn display_settings(&self, c: CompIdx) -> (Display, Vec<CellIdx>) {
        let mut reads = Vec::new();
        let mut d = Display::default();
        let chain = self.settings_chain(c, &mut reads);
        // Last, what the containers it is in write (INHERITANCE-1.5): in
        // place of the usual default only (INHERITANCE-1.8).
        let parents = std::iter::successors(self.parent(c), |&k| self.parent(k));
        let around = (self.loaded.container_settings)
            .of(parents.map(|k| (k, self.components.dast_node[k.index()])))
            .map_or([f64::NAN; SETTINGS.len()], |around| {
                let mut said = around.fixed;
                for &(k, x) in around.live.iter().rev() {
                    let held = std::iter::successors(Some(x), |&x| self.referent(x))
                        .find_map(|x| self.own_setting(x, SETTINGS[k], 1.0, &mut reads));
                    said[k] = held.unwrap_or(said[k]);
                }
                said
            });
        if !around[0].is_nan() || !around[1].is_nan() {
            d.digits = if around[0].is_nan() { 0.0 } else { around[0] };
            d.decimals = if around[1].is_nan() {
                f64::NEG_INFINITY
            } else {
                around[1]
            };
        }
        // Of an input a function holds as its content, the settings the
        // input writes, not its type's own defaults (#3630).
        let takes = self.components.holds_input.contains(&c)
            && self.component_type(c).plays(Role::Function);
        // A `<round>`'s 14 digits, its own or its value's source's in a
        // list (LISTS-1.5, #4658), where no setting says otherwise.
        if chain
            .iter()
            .any(|&k| self.component_type(k).def().flags.shows_rounded_digits)
        {
            d.digits = 14.0;
            d.decimals = Display::default().decimals;
        }
        // Of a copy of a credit, the component it is of, which has a
        // setting for it, not its others' (answer.credit-display).
        let credited = chain.iter().find_map(|at| {
            let name = self.components.prop_of.get(at)?;
            (crate::components::CREDITS.contains(&&**name))
                .then(|| self.components.settings_from.get(at).copied())?
        });
        for &at in &chain {
            if Some(at) == credited
                && let Some(digits) =
                    self.own_setting(at, "displayDigitsForCreditAchieved", 1.0, &mut reads)
            {
                d.digits = digits;
                d.decimals = f64::NEG_INFINITY;
                break;
            }
            let digits = self
                .own_setting(at, SETTINGS[0], 1.0, &mut reads)
                .filter(|&v| !(takes && self.is_type_default(at, SETTINGS[0], v)));
            let decimals = self.own_setting(at, SETTINGS[1], 1.0, &mut reads);
            if digits.is_some() || decimals.is_some() {
                d.digits = digits.unwrap_or(0.0);
                d.decimals = decimals.unwrap_or(f64::NEG_INFINITY);
                break;
            }
            // A copy of an answer's response: the digits its answer asks
            // for its responses (`displayDigitsForResponses`, #2991).
            if let Some(&owner) = self.components.response_digits.get(&at)
                && let Some(answer) = self.answer_of_response(owner)
            {
                // What it writes, a literal or the echo's cell where a
                // reference planned it, else 10, the attribute's default.
                const NAME: &str = "displayDigitsForResponses";
                // A copied answer's are its source's where it writes none.
                let digits = std::iter::successors(Some(answer), |&c| self.referent(c))
                    .find_map(|answer| {
                        self.attr_text(answer, NAME)
                            .and_then(|text| text.trim().parse::<f64>().ok())
                            .filter(|v| v.is_finite())
                            .or_else(|| self.own_setting(answer, NAME, 1.0, &mut reads))
                    })
                    .unwrap_or(10.0);
                d.digits = digits;
                d.decimals = f64::NEG_INFINITY;
                break;
            }
        }
        let through = |k: usize, if_true: f64, reads: &mut Vec<CellIdx>| {
            let name = SETTINGS[k];
            chain
                .iter()
                .find_map(|&at| {
                    self.own_setting(at, name, if_true, reads)
                        .filter(|&v| !(takes && self.is_type_default(at, name, v)))
                })
                .or_else(|| Some(around[k]).filter(|v| !v.is_nan()))
        };
        if let Some(v) = through(2, d.small_as_zero, &mut reads) {
            d.small_as_zero = v;
        }
        if let Some(v) = through(3, 1.0, &mut reads) {
            d.pad_zeros = v != 0.0;
        }
        if let Some(v) = through(4, 1.0, &mut reads) {
            d.avoid_scientific_notation = v != 0.0;
        }
        if let Some(v) = through(5, 1.0, &mut reads) {
            d.show_blanks = v != 0.0;
        }
        (d, reads)
    }

    /// The answer whose responses `owner` is: itself, or the parent of a
    /// `response` it records.
    fn answer_of_response(&self, owner: CompIdx) -> Option<CompIdx> {
        use crate::components::Role;
        let answer = if self.component_type(owner).plays(Role::Response) {
            self.parent(owner)?
        } else {
            owner
        };
        (self.component_type(answer).def().machinery == Some(Machinery::Answer)).then_some(answer)
    }

    /// Where `c`'s display settings are looked for, nearest first: `c`
    /// and its referents; for an entry of a list (a row, ADR 0041
    /// decision 4), `c`, then the list and its referents, then `c`'s
    /// referents, so what is written on the item wins, then what is
    /// written on the list, then what its value brings (LISTS-1.5,
    /// #4658); then, for a copy of a prop (`<number extend="$c.radius"/>`)
    /// or a row made for a reference or element in a list, the component
    /// it shows and its referents, as the current core's prop copies
    /// shadow their owner's settings (ADR 0107).
    /// `reads` takes the cells that say which operand a sort's entry is.
    /// The text of attribute `name` that `c` or what its settings come
    /// from writes, nearest first: a list's entry shows as its source does
    /// (LISTS-1.5, #5813). `reads` as [`Self::settings_chain`]'s.
    pub(crate) fn written_through_settings(
        &self,
        c: CompIdx,
        name: &str,
        reads: &mut Vec<CellIdx>,
    ) -> Option<String> {
        if let Some(text) = self.attr_through(c, name) {
            return Some(text);
        }
        // A copy of a prop (`$m.value`) has none of its owner's (PROPERTIES-1.1).
        if let Some(&owner) = self.components.settings_from.get(&c)
            && !self.component_type(owner).lists_entries()
        {
            return None;
        }
        (self.settings_chain(c, reads).into_iter()).find_map(|k| self.attr_through(k, name))
    }

    fn settings_chain(&self, c: CompIdx, reads: &mut Vec<CellIdx>) -> Vec<CompIdx> {
        let chain = self.settings_chain_within(c, reads, &mut Vec::new());
        if !self.components.chosen.is_empty() {
            let chosen = chain.iter().filter_map(|k| self.components.chosen.get(k));
            reads.extend(chosen.flat_map(|c| &c.index).map(|&(cell, _)| cell));
        }
        chain
    }

    /// [`Self::settings_chain`] of `c`, asked for those of `within`: one
    /// of these again adds nothing (two answers, each the other's value).
    fn settings_chain_within(
        &self,
        c: CompIdx,
        reads: &mut Vec<CellIdx>,
        within: &mut Vec<CompIdx>,
    ) -> Vec<CompIdx> {
        if within.contains(&c) {
            return Vec::new();
        }
        within.push(c);
        let mut chain = Vec::new();
        let from_each = |start: Option<CompIdx>, chain: &mut Vec<CompIdx>| {
            let mut k = start;
            while let Some(at) = k {
                chain.push(at);
                k = self.referent(at);
            }
        };
        match self.entry_list(c) {
            // An entry of a list: what is written on it, then on the list,
            // then what its value brings, its referents' (LISTS-1.5,
            // decided on #3250, #4658).
            // A copy of a list (`$l`, `<list extend="$l"/>`) has the
            // copied list's entries, and what is written on them.
            Some(list) => {
                let mut rows = vec![c];
                while let Some(row) = self.copied_row(rows[rows.len() - 1])
                    && !rows.contains(&row)
                {
                    rows.push(row);
                }
                chain.extend_from_slice(&rows);
                // The operand a sort's entry is: what is written on it
                // before the sort's own where it is written in the sort.
                let operand = rows
                    .iter()
                    .find_map(|&row| Some((self.parent(row)?, self.operand_of(row, reads)?)));
                if let Some((sort, of)) = operand
                    && self.parent(of) == Some(sort)
                {
                    chain.push(of);
                }
                // An item of another type written in the list (a `<math>` in
                // a list of numbers), whose value a made row holds: what is
                // written on it, before the list's (#4277).
                let written: Vec<CompIdx> = rows
                    .iter()
                    .filter_map(|&row| {
                        self.entry_source(row).filter(|&item| {
                            self.parent(item) == self.parent(row) && !chain.contains(&item)
                        })
                    })
                    .collect();
                chain.extend_from_slice(&written);
                // A list or a sequence written in the list, whose items
                // are the list's: what is written on the item, then on it.
                for &row in &rows {
                    for at in self.written_around(row) {
                        if !chain.contains(&at) {
                            chain.push(at);
                        }
                    }
                }
                from_each(Some(list), &mut chain);
                // A list or a sequence that is an item of a list: what is
                // written on it, nearer the value, then on that list.
                for around in self.lists_around(list) {
                    from_each(Some(around), &mut chain);
                }
                for &row in &rows {
                    from_each(self.referent(row), &mut chain);
                }
                // One a component named whole in the list gives (`$r` of a
                // repeat): what that component's entry shows by.
                if let Some(source) = rows
                    .iter()
                    .find_map(|&row| self.entry_source(row))
                    .filter(|source| written.contains(source) || !chain.contains(source))
                {
                    chain.extend(self.settings_chain_within(source, reads, within));
                }
                if let Some((_, of)) = operand {
                    chain.extend(self.settings_chain_within(of, reads, within));
                }
            }
            None => {
                // What stands in a list as itself (an item of the repeat or
                // sequence that is all a `<list>` holds, of a list over a
                // value): what is written on it, then on the list, then what
                // its value brings, as that shows where it stands
                // (LISTS-1.5). A copy of a list has the copied list's items,
                // with what is written on them.
                let mut k = Some(c);
                while let Some(mut at) = k {
                    chain.push(at);
                    let lists = self.lists_around(at);
                    if let Some(of) = self.referent(at)
                        && let Some(&list) = lists.first()
                        && self.referent(list).is_some()
                        && self.lists_around(of).first() == self.referent(list).as_ref()
                    {
                        chain.push(of);
                        at = of;
                    }
                    for list in lists {
                        from_each(Some(list), &mut chain);
                    }
                    // An item of a list joined from others: what the entry
                    // it comes from shows by (#4658).
                    if let Some(source) = self
                        .entry_source(at)
                        .filter(|source| !chain.contains(source))
                    {
                        chain.extend(self.settings_chain_within(source, reads, within));
                    }
                    k = self.referent(at);
                }
                // An iterate shows as its `<functionIterates>` says.
                let of = chain.iter().find_map(|&at| {
                    self.parent(at).filter(|&p| {
                        let ty = self.component_type(p);
                        ty.plays(crate::components::Role::Iterates)
                            || ty.def().machinery == Some(Machinery::FunctionIterates)
                    })
                });
                if let Some(of) = of {
                    chain.extend(self.settings_chain_within(of, reads, within));
                }
            }
        }
        // One entry of a list (`$l[2]`, `$l[$i]`): what the entry shows by.
        let entry = chain
            .iter()
            .position(|&at| self.names_an_entry(at))
            .and_then(|k| self.entry_shown(chain[k], reads));
        if let Some(source) = entry
            && !chain.contains(&source)
        {
            chain.extend(self.settings_chain_within(source, reads, within));
        }
        // A copy of a prop, after its own and its referents', its owner's
        // (ADR 0107).
        let owner = chain.iter().find_map(|at| {
            let shown = &self.components;
            if let Some(&owner) = shown.settings_from.get(at) {
                return Some(owner);
            }
            let chosen = shown.settings_by_cell.get(at)?;
            reads.extend(chosen.index.iter().map(|&(cell, _)| cell));
            self.chosen_now(chosen)
        });
        // Its own chain, which goes on where it is itself an entry of a list
        // or a copy of a prop (`$ev.number` of an item of a repeat over a
        // list, whose settings are the entry's).
        if let Some(owner) = owner.filter(|o| !chain.contains(o)) {
            chain.extend(self.settings_chain_within(owner, reads, within));
        }
        within.pop();
        chain
    }

    /// Whether `c` shows one entry of a list, by a place written or one a
    /// cell gives.
    fn names_an_entry(&self, c: CompIdx) -> bool {
        let shown = &self.components;
        shown.entry_of.contains_key(&c)
            || shown.row_of_entry.contains_key(&c)
            || shown.entry_by_cell.contains_key(&c)
    }

    /// The entry of a list that `c` shows now, where it shows one (`$l[2]`,
    /// `$l[$i]`): the list's own component there. `reads` takes the cell of
    /// an index a value gives.
    pub(super) fn entry_shown(&self, c: CompIdx, reads: &mut Vec<CellIdx>) -> Option<CompIdx> {
        let shown = &self.components;
        let (of, j) = match shown
            .entry_of
            .get(&c)
            .or_else(|| shown.row_of_entry.get(&c))
        {
            Some(&(of, j)) => (of, j as usize),
            None => {
                let &(of, base, cell) = shown.entry_by_cell.get(&c)?;
                reads.push(cell);
                let k = self.cells[cell.index()] + base as f64;
                if k < 1.0 || k.fract() != 0.0 {
                    return None;
                }
                (of, k as usize - 1)
            }
        };
        self.component_children(of).nth(j).filter(|&source| {
            self.entry_list(source) == Some(of) || is_over_value(self.component_type(of))
        })
    }

    /// What row `c` of a list shows now: the operand a sort's or a
    /// shuffle's order puts there, or the component that gives the entry.
    /// `reads` as [`Self::settings_chain`]'s.
    pub(super) fn shown_by_row(&self, c: CompIdx, reads: &mut Vec<CellIdx>) -> Option<CompIdx> {
        self.operand_of(c, reads)
            .or_else(|| self.row_stands_for(c))
            .or_else(|| self.entry_source(c))
    }

    /// What the index cells of `chosen` name now.
    pub(super) fn chosen_now(&self, chosen: &ChosenSettings) -> Option<CompIdx> {
        let mut k = chosen.base as f64;
        for &(cell, neg) in &chosen.index {
            let v = self.cells[cell.index()];
            k += if neg { -v } else { v };
        }
        if k < 1.0 || k.fract() != 0.0 {
            return None;
        }
        chosen.of.get(k as usize - 1).copied().flatten()
    }

    /// The component `c` is a reference to, if it is one: of what an index
    /// from a value chooses, the one it names now.
    pub fn referent(&self, c: CompIdx) -> Option<CompIdx> {
        (self.components.referent(c)).or_else(|| self.chosen_now(self.components.chosen.get(&c)?))
    }

    /// Whether `c`, content or an input, extends what an index from a value
    /// names, which is nothing now: missing, whatever it adds
    /// (REFERENCES-1.1). One that is a value is a blank of its own.
    pub(crate) fn extends_none(&self, c: CompIdx) -> bool {
        self.labels_none(c)
            || !self.components.chosen.is_empty()
                && (self.components.referent(c))
                    .and_then(|r| self.components.chosen.get(&r))
                    .is_some_and(|chosen| {
                        let ty = self.component_type(c);
                        (ty.is_input() || !crate::components::types::chosen_by_index(ty))
                            && self.chosen_now(chosen).is_none()
                    })
    }

    /// Whether `c` is the `<label>` of a component made from what an index
    /// picks, or extends that label, while the index picks nothing: missing
    /// as its component is (REFERENCES-1.1, #4902), whatever it holds.
    fn labels_none(&self, c: CompIdx) -> bool {
        self.component_missing(c)
            .is_some_and(|cell| self.cells[cell.index()] == 1.0)
    }

    /// The cell that says whether the component of a `<label>` is missing,
    /// where it may be ([`Self::labels_none`]).
    pub(crate) fn component_missing(&self, c: CompIdx) -> Option<CellIdx> {
        let ty = self.component_type(c);
        let pi = ty.prop_index("componentMissing")?;
        let cell = *self.comp_cells(c).get(pi)?;
        self.is_live(cell).then_some(cell)
    }

    /// Where entry `row` of a list is an item of a list or a sequence
    /// written in that list, the item and what holds it there, nearest
    /// first.
    fn written_around(&self, row: CompIdx) -> Vec<CompIdx> {
        let list = self.parent(row);
        let item = match self.components.row_of_entry.get(&row) {
            Some(&(of, j)) => self.component_children(of).nth(j as usize).or(Some(of)),
            None => self.entry_source(row),
        };
        let mut around = Vec::new();
        let mut at = item;
        while let Some(c) = at {
            if self.parent(c) == list {
                // One item written there is the item itself.
                if !around.is_empty() {
                    around.push(c);
                }
                return around;
            }
            around.push(c);
            at = self.parent(c);
        }
        Vec::new()
    }

    /// The lists `c` stands in as itself, nearest first, no entry of
    /// theirs that is a row: through the repeats and collects that hold
    /// it, each `<list>` of components, list over a value and sequence
    /// whose count is a cell.
    fn lists_around(&self, c: CompIdx) -> Vec<CompIdx> {
        let mut lists = Vec::new();
        let mut at = c;
        while let Some(p) = self.parent(at) {
            let ty = self.component_type(p);
            if ty.plays(Role::ItemList)
                || is_over_value(ty)
                || ty.lists_iterations_points()
                || (ty.lists_items() && self.has_display_settings(p))
            {
                lists.push(p);
            } else if !ty.lists_items() {
                break;
            }
            at = p;
        }
        lists
    }

    /// The components that are children of `c`.
    pub(crate) fn component_children(&self, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        self.children(c).filter_map(|ch| match ch {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
    }

    /// The row of the list a copy of a list copies that row `c` of the
    /// copy stands at the place of: the referent's component child at
    /// `c`'s place among the copy's, when `c`'s parent is a copy of its
    /// own type (as the bridge's `copiedRow` reads it).
    pub(crate) fn copied_row(&self, c: CompIdx) -> Option<CompIdx> {
        let p = self.parent(c)?;
        let rp = self.referent(p)?;
        if self.component_type(rp) != self.component_type(p) {
            return None;
        }
        let at = self.component_children(p).position(|k| k == c)?;
        let source = self.component_children(rp).nth(at)?;
        (source != c).then_some(source)
    }

    /// The component row `c` of a list takes its value from, where one
    /// named or written in the list whole gives it (`$r` of a repeat).
    fn entry_source(&self, c: CompIdx) -> Option<CompIdx> {
        if let Some(&(of, j)) = self.components.hidden_with.get(&c) {
            // One row that stands for all of several components (a repeat
            // before another piece): by their settings where all agree.
            let whole = self.component_type(of).lists_items()
                && self.components.settings_from.get(&c) == Some(&of)
                && {
                    let mut each = self
                        .component_children(of)
                        .map(|k| self.display_settings(k).0);
                    let first = each.next();
                    each.any(|d| Some(d) != first)
                };
            return (!whole)
                .then(|| self.entry_component(of, &mut { j }))
                .flatten();
        }
        let list = self.parent(c)?;
        let Some(pieces) = self.components.pieces.get(&list) else {
            // An item of a list that is a joined one again: as that one's.
            let ty = self.component_type(list);
            let of = self
                .referent(list)
                .or_else(|| self.components.settings_from.get(&list).copied())
                .filter(|&of| is_over_value(ty) && self.component_type(of) == ty)?;
            let at = self.component_children(list).position(|k| k == c)?;
            return self.entry_source(self.component_children(of).nth(at)?);
        };
        let mut j = self.component_children(list).position(|k| k == c)? as u32;
        for piece in pieces {
            match piece {
                Some(of) => {
                    if let Some(source) = self.entry_component(*of, &mut j) {
                        return Some(source);
                    }
                }
                None if j == 0 => return None,
                None => j -= 1,
            }
        }
        None
    }

    /// The operand row `c` of a list that orders them itself (a `<sort>`)
    /// shows now, by the list's order.
    fn operand_of(&self, c: CompIdx, reads: &mut Vec<CellIdx>) -> Option<CompIdx> {
        let list = self.parent(c)?;
        let operands = self.components.operands.get(&list)?;
        let k = self.component_children(list).position(|x| x == c)?;
        let order = *self.prop_cells(list, "componentOrder")?.get(k)?;
        reads.push(order);
        let at = self.cells[order.index()];
        if at.is_nan() || at < 1.0 {
            return None;
        }
        match (*operands.get(at as usize - 1)?)? {
            (of, None) => Some(of),
            (of, Some(j)) => self
                .component_children(of)
                .nth(j as usize)
                .filter(|&row| self.entry_list(row) == Some(of)),
        }
    }

    /// The component that is entry `j` (0-based) of `c` read whole into a
    /// list: a list's, a repeat's and a group's are those of what they
    /// hold, in order; any other component is one. Counts `j` down by the
    /// entries passed.
    fn entry_component(&self, c: CompIdx, j: &mut u32) -> Option<CompIdx> {
        let ty = self.component_type(c);
        if let Some(cell) = self.input_items(c) {
            let n = self.cells[cell.index()].max(0.0) as u32;
            if *j < n {
                return Some(c);
            }
            *j -= n;
            return None;
        }
        if ty.entry_row().is_some() || ty.plays(Role::Group) || ty.lists_items() {
            // A capped list's rows past its live length are no entries.
            let live = ty
                .live_len()
                .and_then(|pi| self.comp_cells(c).get(pi))
                .map_or(usize::MAX, |cell| {
                    self.cells[cell.index()].max(0.0) as usize
                });
            return self
                .component_children(c)
                .take(live)
                .find_map(|k| self.entry_component(k, j));
        }
        if *j == 0 {
            return Some(c);
        }
        *j -= 1;
        None
    }

    /// How many items a `<mathInput list>` gives a list it is among the
    /// items of; None for any other component.
    pub(crate) fn input_items(&self, c: CompIdx) -> Option<CellIdx> {
        let ty = self.component_type(c);
        if ty.tag() != "mathInput" || !self.says_list(c) {
            return None;
        }
        self.comp_cells(c).get(ty.prop_index("numItems")?).copied()
    }

    /// The list `c` is an entry of: its parent, when that is a list whose
    /// entries are rows (ADR 0041, decision 4).
    pub fn entry_list(&self, c: CompIdx) -> Option<CompIdx> {
        let p = self.parent(c)?;
        self.components.shape(p).entry_row().map(|_| p)
    }

    /// Whether value `c` is hidden by a `hide` planned as a display setting
    /// is (ADR 0071): the nearest of it and its referents that writes
    /// `hide` gives it, so an extend keeps its referent's unless it says
    /// `hide="false"`. A type whose `hide` is its planner's (a point's)
    /// holds 0 or 1 and gives it alike. A value made from its referent's
    /// value or prop, of another type, takes none from it.
    pub fn hidden_value(&self, c: CompIdx) -> bool {
        // A collect's copy is hidden as the collect's `hide` says, when it
        // is written (the current core passes it to its copies).
        if let Some(p) = self.parent(c)
            && self.component_type(p).def().machinery == Some(crate::components::Machinery::Collect)
            && let Some(v) = self.own_setting(p, "hide", 1.0, &mut Vec::new())
        {
            return v != 0.0;
        }
        if self.shows_a_vertex(c) {
            return false;
        }
        let mut k = Some(c);
        while let Some(at) = k {
            match self.own_setting(at, "hide", 1.0, &mut Vec::new()) {
                Some(v) => return v != 0.0,
                None if self.component_type(at).prop_index("hide").is_none() => return false,
                // Made from its referent's value or a prop of it (`$mi` of
                // an input, `<text extend="$t.value"/>`), not an extend of
                // it: shown wherever it is (INHERITANCE-1.5).
                None if self
                    .referent(at)
                    .is_some_and(|r| self.component_type(r) != self.component_type(at)) =>
                {
                    return false;
                }
                None => k = self.referent(at),
            }
        }
        false
    }

    /// Whether `c`, or what it is made from before any `hide` is written,
    /// refers to a vertex a shape draws itself (`$p.vertices[2]` of a
    /// `<regularPolygon>`, ADR 0091): the vertex is hidden as a point of its
    /// own only where it stands, in the shape, so a reference shows it. So
    /// is a row of a capped list of points (`$i[2]` of an `<intersection>`)
    /// that no component gives: its hide is its list's, or says it is past
    /// the live length, where it is no point and shows the blank.
    pub(crate) fn shows_a_vertex(&self, c: CompIdx) -> bool {
        let mut at = c;
        for _ in 0..self.n_components() {
            if self.attr_text(at, "hide").is_some() {
                return false;
            }
            let Some(of) = self.referent(at) else {
                return false;
            };
            if self.parent(of).is_some_and(|p| {
                let ty = self.component_type(p);
                let shape = self.components.shape(p);
                ty.def().items_named.is_some()
                    && ty.renders() == crate::components::Renders::InGraph
                    || ty.live_len().is_some()
                        && shape.lists_points()
                        && !shape.own_hides()
                        && !self.components.hidden_with.contains_key(&of)
            }) {
                return true;
            }
            at = of;
        }
        false
    }

    /// Whether `v`, setting `name` of `k`, is what the type of `k` gives it
    /// (10 digits on a math input), where no literal of `k` or what it is
    /// made from writes it.
    fn is_type_default(&self, k: CompIdx, name: &str, v: f64) -> bool {
        let ty = self.component_type(k);
        crate::components::has_own_display_defaults(ty)
            && self.attr_through(k, name).is_none()
            && ty
                .prop_index(name)
                .and_then(|pi| crate::components::display_default(ty, pi))
                == Some(v)
    }

    /// Whether `cell`, prop `name` of `k`, is its referent's, where `k` is
    /// what a collect gathered, as it is or as a math of a number
    /// (VALUES-1.8), or is made from it: its source gives that
    /// setting, after the collect does (LISTS-1.5, #3851), not `k`.
    /// What stands for whichever an index chooses gives none of its own.
    fn shares_gathered(&self, k: CompIdx, name: &str, cell: CellIdx) -> bool {
        if self.components.chosen.contains_key(&k) {
            return true;
        }
        let bits = |c: CellIdx| self.cells[c.index()].to_bits();
        let same = self.referent(k).is_some_and(|of| {
            let pi = self.component_type(of).prop_index(name);
            pi.and_then(|pi| self.comp_cells(of).get(pi))
                .is_some_and(|&theirs| {
                    // A constant may have a cell each.
                    let constant = theirs.index().max(cell.index()) < self.n_const;
                    theirs == cell || constant && bits(theirs) == bits(cell)
                })
        });
        let mut at = same.then_some(k);
        while let Some(c) = at {
            if self
                .parent(c)
                .is_some_and(|p| self.component_type(p).gathers_components())
            {
                return true;
            }
            at = self.referent(c);
        }
        false
    }

    /// Setting `name` as `k` writes it, or none. When `k`'s type has a
    /// cell for it (ADR 0058), that cell, not given while NaN (a
    /// reference is no literal attribute, so the cell is what says `k`
    /// writes it); else its literal attribute, a bare or `true` flag
    /// reading as `if_true`, `false` as 0.
    fn own_setting(
        &self,
        k: CompIdx,
        name: &str,
        if_true: f64,
        reads: &mut Vec<CellIdx>,
    ) -> Option<f64> {
        if let Some(pi) = self.component_type(k).prop_index(name)
            && let Some(&cell) = self.comp_cells(k).get(pi)
        {
            reads.push(cell);
            let v = self.cells[cell.index()];
            if !v.is_nan() && !self.shares_gathered(k, name, cell) {
                return Some(v);
            }
        } else if let Some(cell) = self.echo_cell(k, name) {
            // Given by a value on a type with no prop for it (a `<point>`).
            reads.push(cell);
            let v = self.cells[cell.index()];
            if !v.is_nan() {
                return Some(v);
            }
        }
        // Not given, but written on it as a literal: one whose props
        // alias its referent's (an answer's extend, the same answer
        // again) is still shown as it says (REFERENCES-1.9, #4590).
        let text = self.attr_text(k, name)?;
        let t = text.trim().to_ascii_lowercase();
        match t.as_str() {
            // A count of digits takes no `true` (ATTRIBUTES-1.1, #5065).
            "true" | "false" if matches!(name, "displayDigits" | "displayDecimals") => None,
            "" | "true" => Some(if_true),
            "false" => Some(0.0),
            _ => t.parse::<f64>().ok().filter(|v| !v.is_nan()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::document::CompIdx;
    use crate::testing::test_utils::load;

    fn text(src: &str, name: &str) -> String {
        let doc = load(src).unwrap();
        let c = doc.resolve_path(name).unwrap_or_else(|| {
            let all: Vec<_> = (0..doc.n_components())
                .map(|i| {
                    let c = CompIdx::new(i as u32);
                    (doc.component_type(c).tag(), doc.name(c).map(str::to_string))
                })
                .collect();
            panic!("{name}: {all:?}")
        });
        doc.rendered_text(c)
    }

    #[test]
    fn a_number_and_a_math_show_rounded_by_their_settings() {
        let src = r#"<number name="a">5.123456</number>
<number name="b" displayDigits="5">5.123456</number>
<math name="c">5.123456 x</math>
<number name="d" displayDecimals="1">5.123456</number>
<math name="e" padZeros displayDecimals="3">2</math>
<p name="p"><number>5.123456</number> $b $c</p>"#;
        assert_eq!(text(src, "a"), "5.12");
        assert_eq!(text(src, "b"), "5.1235");
        assert_eq!(text(src, "c"), "5.12 x");
        assert_eq!(text(src, "d"), "5.1");
        assert_eq!(text(src, "e"), "2.000");
        // A reference shows by its referent's settings.
        assert_eq!(text(src, "p"), "5.12 5.1235 5.12 x");
    }

    #[test]
    fn an_extend_s_own_setting_wins_and_turns_the_other_off() {
        let src = r#"<number name="n" displayDigits="5">1.23456789</number>
<number name="c" extend="$n" />
<number name="e" extend="$n" displayDecimals="1" />"#;
        assert_eq!(text(src, "c"), "1.2346");
        assert_eq!(text(src, "e"), "1.2");
    }

    #[test]
    fn a_setting_given_by_a_reference_follows_it() {
        let src = r#"<number name="k">2</number>
<number name="n" displayDigits="$k">1.23456789</number>"#;
        assert_eq!(text(src, "n"), "1.2");
    }

    #[test]
    fn a_sole_child_reference_gives_its_settings_but_an_operand_does_not() {
        // value_references.test.ts, "display settings follow a direct
        // reference, not an operand, and yield to the parent's own".
        let src = r#"<number name="n" displayDigits="5">5.123456</number>
<number name="m1">$n</number>
<number name="m2">$n+1</number>
<math name="m3">$n</math>
<number name="m5">2$n</number>
<number name="m6" displayDigits="2">$n</number>
<number name="m7" displayDecimals="1">$n</number>"#;
        assert_eq!(text(src, "m1"), "5.1235");
        assert_eq!(text(src, "m2"), "6.12");
        assert_eq!(text(src, "m3"), "5.1235");
        assert_eq!(text(src, "m5"), "10.25");
        assert_eq!(text(src, "m6"), "5.1");
        assert_eq!(text(src, "m7"), "5.1");
    }

    #[test]
    fn a_hidden_value_is_not_in_its_parent_s_text_nor_is_a_copy_of_it() {
        // extend_references.test.ts, "copy does not ignore hide by
        // default, with copySource".
        let src = r#"<p name="p1">Hidden text: <text name="hidden" hide>secret</text></p>
<p name="p2">Hidden by default: <text extend="$hidden" /></p>
<p name="p3">Hidden by default 2: $hidden</p>
<p name="p4">Force to reveal: <text extend="$hidden" hide="false" /></p>
<boolean name="b">true</boolean>
<p name="p5"><math hide="$b">x</math><number hide="false">2</number></p>"#;
        assert_eq!(text(src, "p1"), "Hidden text: ");
        assert_eq!(text(src, "p2"), "Hidden by default: ");
        assert_eq!(text(src, "p3"), "Hidden by default 2: ");
        assert_eq!(text(src, "p4"), "Force to reveal: secret");
        assert_eq!(text(src, "p5"), "2");
        // A `<p>` and an `<m>` hide alike.
        let src2 = r#"<p name="p">a <m hide>x</m> b</p><p name="h" hide>gone</p>"#;
        assert_eq!(text(src2, "p"), "a  b");
        let doc = load(src2).unwrap();
        assert!(doc.hidden_value(doc.resolve_path("h").unwrap()));
        assert!(!doc.hidden_value(doc.resolve_path("p").unwrap()));
        // Its own text is still its text.
        assert_eq!(text(src, "hidden"), "secret");
    }

    #[test]
    fn a_collects_settings_come_before_its_sources() {
        // LISTS-1.5, #3851: written on the entry, then on the collect,
        // then what its source brings; a reference is followed, and a copy
        // or an extend of what holds the collect has them too.
        let src = r#"<section name="s"><math displayDigits="2">3.14159265</math><math>2.718281828</math></section>
<number name="k">4</number>
<p name="p"><collect componentType="math" from="$s"/></p>
<group name="g"><p name="q"><collect componentType="math" from="$s" displayDigits="5" name="c"/></p></group>
<p name="r"><collect componentType="math" from="$s" displayDigits="$k"/></p>
<p name="e"><math extend="$c[1]"/> <math extend="$c[2]" displayDigits="1"/></p>
<p name="l"><list displayDigits="4">$c</list></p>
<group extend="$g" name="g2"/><group copy="$g" name="g3"/>"#;
        for (name, shows) in [
            ("p", "3.1, 2.72"),
            ("q", "3.1416, 2.7183"),
            ("r", "3.142, 2.718"),
            ("e", "3.1416 3"),
            ("l", "3.142, 2.718"),
            ("g2.q", "3.1416, 2.7183"),
            ("g3.q", "3.1416, 2.7183"),
        ] {
            assert_eq!(text(src, name), shows, "{name}");
        }
    }

    #[test]
    fn a_missing_value_still_shows_the_blank() {
        let src = r#"<number name="n">$nothing</number>"#;
        assert_eq!(text(src, "n"), "\u{ff3f}");
    }

    #[test]
    fn in_a_list_the_item_then_the_list_then_the_value_s_source_decide() {
        // #4658, LISTS-1.5: what the value brings beats the list's usual
        // default; the list's setting beats it; the item's own beats both.
        let src = r#"<math name="a" displayDigits="5">1.41421356</math>
<number displayDigits="5" name="n">3.14159265</number>
<mathInput name="mi" prefill="3.14159265"/>
<p name="p1"><list type="math">$a</list></p>
<p name="p2"><list type="math" displayDigits="2">$a</list></p>
<p name="p3"><list displayDigits="3"><number extend="$n"/></list></p>
<p name="p4"><list displayDigits="3"><number extend="$n" displayDigits="4"/></list></p>
<p name="p5"><list><round numDecimals="4">3.14159265</round> $mi</list></p>
<p name="p6"><list displayDigits="2"><round numDecimals="4">3.14159265</round> $mi</list></p>"#;
        assert_eq!(text(src, "p1"), "1.4142");
        assert_eq!(text(src, "p2"), "1.4");
        assert_eq!(text(src, "p3"), "3.14");
        assert_eq!(text(src, "p4"), "3.142");
        assert_eq!(text(src, "p5"), "3.1416, 3.14159265");
        assert_eq!(text(src, "p6"), "3.1, 3.1");
    }
}
