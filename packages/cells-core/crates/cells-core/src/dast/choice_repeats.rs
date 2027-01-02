//! The choices a `<repeat>` among a `<choiceInput>`'s choices gives
//! (`<repeat for="cat dog" type="text" valueName="v"><choice>$v</choice>
//! </repeat>`, choiceInput.order, #3694). A choice input has as many
//! choices as its DoenetML gives when it loads, so a repeat whose values
//! are written in it is its choices, written once a value with the value
//! where its `valueName` was, as if the author had. So is one over a list
//! whose length is written (`for="$l"`), each value the reference to its
//! entry (`$l[2]`). Any other stays a repeat, which the choice input
//! refuses. What a plain `<group>` among the choices holds is written in its
//! place too; one with attributes, or a name that is read, is refused. The
//! awards a repeat in an `<answer>` gives are written out the same way
//! ([`super::held_awards`]).

use super::answer_runs::AnswerRuns;
use super::math_cases::MathCases;
use super::{Dast, DastWriter, DocumentPart, NodeId, NodeKind, StrId};

/// The nodes written for the choices repeats give, and what each copies.
#[derive(Debug, Clone)]
pub(crate) struct ChoiceCopies {
    /// The first of them; the rest follow it.
    first: NodeId,
    /// The document's node each was written from.
    of: Vec<NodeId>,
    /// Each repeat over no values, which wrote no choices, and the element
    /// it was among: its choices still tell their input's type (TYPES-2.1,
    /// #3694).
    emptied: Vec<(NodeId, NodeId)>,
}

impl ChoiceCopies {
    /// The document's node that `n` was written from; None for one of the
    /// document's own.
    pub(crate) fn original(&self, n: NodeId) -> Option<NodeId> {
        let at = n.index().checked_sub(self.first.index())?;
        self.of.get(at).copied()
    }
}

/// What stands for a repeat's names in one iteration.
pub(super) struct Iteration {
    /// The repeat's `valueName`, and its value.
    value: Option<(StrId, Value)>,
    /// Its `indexName`, and the iteration's place, from 1.
    index: Option<(StrId, f64)>,
    /// The iterations an award copied out of them is read in.
    pub(super) within: Vec<Within>,
}

/// An iteration of a repeat, whose names what is copied out of it reads by
/// the iteration ([`super::copied_awards`]).
#[derive(Clone)]
pub(super) struct Within {
    /// The names the repeat holds, its `valueName` and `indexName` too.
    pub(super) names: Vec<String>,
    /// The reference that names the iteration, by its first `parts` parts.
    pub(super) path: NodeId,
    pub(super) parts: usize,
}

impl Unrolled {
    pub(super) fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

impl Iteration {
    /// No repeat's.
    pub(super) const NONE: Iteration = Iteration {
        value: None,
        index: None,
        within: Vec::new(),
    };
}

#[derive(Clone, Copy)]
enum Value {
    /// The element the parser made of a piece of `for`.
    Piece(NodeId),
    /// A number of a `<repeatForSequence>`.
    Number(f64),
    /// The entry at this place, from 1, of the list this reference names,
    /// or, at 0, the one value it names (a select of one).
    Entry(NodeId, usize),
}

/// A `<repeat>` whose choices can be written out.
pub(super) struct Unrolled {
    node: NodeId,
    choices: Vec<NodeId>,
    value_name: Option<StrId>,
    index_name: Option<StrId>,
    values: Vec<Value>,
}

/// One child of a choice input, or of a `<shuffle>` or `<sort>` in it.
enum Kid {
    Same(NodeId),
    Repeat(Unrolled),
}

/// What an element of `tag` holds that a repeat or a group in it may give,
/// as written there: a choice input's choices, a problem's blocks (#4925),
/// a card sort's cards and a matching's premises and responses, each as many
/// as the DoenetML gives when it loads.
fn items_of(tag: &str) -> Option<&'static [&'static str]> {
    Some(match tag {
        "choiceInput" => &["choice"],
        "parsons" | "anyOrder" => &["block"],
        "cardSort" => &["card", "pile"],
        "pile" => &["card"],
        "matching" => &["match", "premise", "response"],
        "match" => &["premise", "response"],
        _ => return None,
    })
}

/// The most choices written out: past it the repeat stays one, refused.
const MOST: usize = 1000;

/// The most times wrappers in what was in a wrapper are written out.
const WRAPPED: usize = 8;

impl Dast {
    /// What was written for the choices repeats give, if any.
    pub(crate) fn choice_copies(&self) -> Option<&ChoiceCopies> {
        self.rare.as_ref()?.choice_copies.as_deref()
    }

    /// The document's node that `n` stands for: `n`, or the one a choice a
    /// repeat gives was written from.
    pub(crate) fn original(&self, n: NodeId) -> NodeId {
        self.choice_copies()
            .and_then(|c| c.original(n))
            .unwrap_or(n)
    }

    /// The repeats over no values that were among `n`'s children, which
    /// wrote nothing in their place.
    pub(crate) fn emptied_repeats(&self, n: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        (self.choice_copies().into_iter())
            .flat_map(|c| &c.emptied)
            .filter(move |&&(at, _)| at == n)
            .map(|&(_, r)| r)
    }

    /// Each element that holds repeats to write out ([`items_of`]), with its
    /// children.
    fn choice_repeats(&self) -> Vec<(NodeId, Vec<Kid>)> {
        let mut out = Vec::new();
        for n in NodeId::below(self.len()) {
            if self.kind(n) == NodeKind::Element
                && let Some(items) = items_of(self.str(n))
            {
                self.repeats_in(n, items, &mut out);
            }
        }
        out
    }

    fn repeats_in(&self, n: NodeId, items: &[&str], out: &mut Vec<(NodeId, Vec<Kid>)>) {
        let mut kids = Vec::new();
        let ungroup = items_of(self.str(n)).is_some();
        if self.kids_in(n, items, ungroup, &mut kids, out) {
            out.push((n, kids));
        }
    }

    /// Adds what `n` holds to `kids`: a repeat of `items` written out
    /// and, where `ungroup`, what a `<group>` holds in its place
    /// (PLACEMENT-1.2). Whether there is one of either.
    fn kids_in(
        &self,
        n: NodeId,
        items: &[&str],
        ungroup: bool,
        kids: &mut Vec<Kid>,
        out: &mut Vec<(NodeId, Vec<Kid>)>,
    ) -> bool {
        let mut found = false;
        for &k in self.children(n) {
            if self.kind(k) == NodeKind::Element {
                match self.str(k) {
                    "group" if ungroup && self.is_only_its_children(k) => {
                        self.kids_in(k, items, true, kids, out);
                        found = true;
                        continue;
                    }
                    "shuffle" | "sort" | "group" if items == ["choice"] => {
                        self.repeats_in(k, items, out)
                    }
                    "repeat" | "repeatForSequence" => {
                        if let Some(r) = self.unrolled(k, items) {
                            found = true;
                            kids.push(Kid::Repeat(r));
                            continue;
                        }
                    }
                    _ => {}
                }
            }
            kids.push(Kid::Same(k));
        }
        found
    }

    /// Whether group `n` has no attribute but a name no reference reads.
    pub(super) fn is_only_its_children(&self, n: NodeId) -> bool {
        self.attrs(n).all(|a| {
            self.attr_name(a).eq_ignore_ascii_case("name")
                && self
                    .literal(self.attr_children(a))
                    .is_some_and(|name| !self.mentions_part(name.trim()))
        })
    }

    /// The literal text of `nodes`; None where they hold more.
    pub(super) fn literal(&self, nodes: &[NodeId]) -> Option<String> {
        nodes
            .iter()
            .map(|&k| (self.kind(k) == NodeKind::Text).then(|| self.str(k)))
            .collect()
    }

    /// Repeat `n`'s choices (its `items`) and values, when both are written in it and
    /// nothing else is: no name that is read, by which an iteration could
    /// be, and nothing a copy could not hold.
    pub(super) fn unrolled(&self, n: NodeId, items: &[&str]) -> Option<Unrolled> {
        let values = match self.str(n) == "repeatForSequence" {
            true => self.numbers(n)?,
            false => self.pieces(n)?,
        };
        self.unrolled_over(n, items, values)
    }

    /// How many `item`s repeat `n` holds, where over the entries of the list
    /// `m` names it could be written out.
    pub(super) fn items_over(&self, n: NodeId, item: &str, m: NodeId) -> Option<usize> {
        let over = self.unrolled_over(n, &[item], vec![Value::Entry(m, 1)])?;
        Some(over.choices.len())
    }

    /// Repeat `n`'s choices over `values`, its others being as
    /// [`Self::unrolled`] says.
    fn unrolled_over(&self, n: NodeId, items: &[&str], values: Vec<Value>) -> Option<Unrolled> {
        let sequence = self.str(n) == "repeatForSequence";
        let (mut value_name, mut index_name) = (None, None);
        for a in self.attrs(n) {
            let named = || match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => Some(self.str_id(k)),
                _ => None,
            };
            match self.attr_name(a).to_ascii_lowercase().as_str() {
                "valuename" => value_name = Some(named()?),
                "indexname" => index_name = Some(named()?),
                "name" if self.is_unread_name(a) => {}
                "for" | "type" if !sequence => {}
                "from" | "to" | "step" | "length" if sequence => {}
                "type" if self.literal(self.attr_children(a))?.trim() == "number" => {}
                _ => return None,
            }
        }
        let mut choices = Vec::new();
        for &k in self.children(n) {
            match self.kind(k) {
                NodeKind::Text if self.str(k).trim().is_empty() => {}
                NodeKind::Element if items.contains(&self.str(k)) => choices.push(k),
                // The parser's own, for the names in the repeat.
                NodeKind::Element if self.str(k) == "_repeatSetup" => {}
                _ => return None,
            }
        }
        // One over no values gives no choices, as written (#3694).
        let count = values.len() * choices.len();
        if choices.is_empty() || count > MOST {
            return None;
        }
        let unrolled = Unrolled {
            node: n,
            choices,
            value_name,
            index_name,
            values,
        };
        let holds = |k| {
            unrolled
                .values
                .iter()
                .all(|&v| self.copies(k, &unrolled, v))
        };
        unrolled
            .choices
            .iter()
            .all(|&k| holds(k))
            .then_some(unrolled)
    }

    /// The elements the parser made of a `<repeat>`'s literal `for`.
    fn pieces(&self, n: NodeId) -> Option<Vec<Value>> {
        let mut out = Vec::new();
        let given = self.attr_children(self.attr_peek(n, "for")?);
        if let &[list] = given
            && self.kind(list) == NodeKind::Macro
        {
            let places = self.entries_written(list)?;
            return Some(places.map(|k| Value::Entry(list, k)).collect());
        }
        for &k in given {
            match self.kind(k) {
                NodeKind::Text if self.str(k).trim().is_empty() => {}
                NodeKind::Element if self.literal(self.children(k)).is_some() => {
                    out.push(Value::Piece(k));
                }
                _ => return None,
            }
        }
        Some(out)
    }

    /// The places of the entries the list reference `m` names has, where what is
    /// written says it for good: a `<list>`'s text or its elements of one
    /// value each, a `<sequence>`'s numbers, how many a select takes. None
    /// for anything else, and for a list whose name another element or a
    /// repeat's value has, or that is made again in each iteration.
    fn entries_written(&self, m: NodeId) -> Option<std::ops::RangeInclusive<usize>> {
        let &[name] = self.macro_path(m) else {
            return None;
        };
        if self.macro_has_index(m) {
            return None;
        }
        if let Some(most) = self.live_choice_count(name) {
            return Some(1..=most);
        }
        let name = self.strings.get(name).trim();
        let elements = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        let mut found = None;
        for n in elements() {
            for a in self.attrs(n) {
                let of = self.attr_name(a);
                let names = |x: &str| of.eq_ignore_ascii_case(x);
                if (names("name") || names("valueName") || names("indexName"))
                    && (self.literal(self.attr_children(a)))
                        .is_some_and(|x| x.trim().eq_ignore_ascii_case(name))
                    && (!names("name") || found.replace(n).is_some())
                {
                    return None;
                }
            }
        }
        let list = found?;
        let remade = |n: NodeId| {
            matches!(
                self.str(n),
                "repeat" | "repeatForSequence" | "select" | "conditionalContent"
            ) && n != list
                && self.holds(n, list)
        };
        if elements().any(remade) {
            return None;
        }
        let only = |allowed: &[&str]| {
            self.attrs(list).all(|a| {
                (allowed.iter()).any(|x| self.attr_name(a).eq_ignore_ascii_case(x))
                    && self.literal(self.attr_children(a)).is_some()
            })
        };
        let value_type = || {
            self.attr_peek(list, "type").is_none_or(|a| {
                self.literal(self.attr_children(a))
                    .is_some_and(|ty| ["text", "number", "math", "boolean"].contains(&ty.trim()))
            })
        };
        // An option gives an entry when it holds one value.
        let one_value = |o: NodeId| {
            self.kind(o) == NodeKind::Text && self.str(o).trim().is_empty()
                || matches!(self.str(o), "text" | "number" | "math" | "boolean")
                || self.str(o) == "option"
                    && matches!(self.children(o), &[k]
                        if matches!(self.str(k), "text" | "number" | "math" | "boolean"))
        };
        let count = match self.str(list) {
            "list" if only(&["name", "type"]) && value_type() => {
                let kids = self.children(list);
                match self.literal(kids) {
                    Some(text) => crate::components::values::list::split_pieces(&text).len(),
                    None => (kids.iter())
                        .map(|&k| match self.kind(k) {
                            NodeKind::Text => self.str(k).trim().is_empty().then_some(0),
                            // One value each: a `<math>` may hold several.
                            NodeKind::Element => {
                                matches!(self.str(k), "text" | "number").then_some(1)
                            }
                            _ => None,
                        })
                        .sum::<Option<usize>>()?,
                }
            }
            "sequence" if only(&["name", "from", "to", "step", "length"]) => {
                self.numbers(list)?.len()
            }
            "select" if !self.children(list).iter().all(|&o| one_value(o)) => return None,
            "select" | "selectFromSequence" => {
                let count = match self.attr_peek(list, "numToSelect") {
                    None => 1,
                    Some(a) => self.literal(self.attr_children(a))?.trim().parse().ok()?,
                };
                if count == 1 {
                    // One value, no list of one.
                    return Some(0..=0);
                }
                count
            }
            _ => return None,
        };
        (count <= MOST).then_some(1..=count)
    }

    /// The numbers of a `<repeatForSequence>` whose parameters are written
    /// as numbers.
    fn numbers(&self, n: NodeId) -> Option<Vec<Value>> {
        let read = |name: &str| -> Option<Option<f64>> {
            let Some(a) = self.attr_peek(n, name) else {
                return Some(None);
            };
            let v: f64 = self.literal(self.attr_children(a))?.trim().parse().ok()?;
            v.is_finite().then_some(Some(v))
        };
        let (from, to, step, length) = (read("from")?, read("to")?, read("step")?, read("length")?);
        let length = length.map(crate::program::js_round);
        let (first, step, count) = match (from, to, step, length) {
            (_, Some(_), Some(_), Some(_)) if from.is_some() => return None,
            (Some(from), Some(to), None, Some(n)) if n > 1.0 => (from, (to - from) / (n - 1.0), n),
            (_, Some(_), _, Some(n)) if n < 2.0 => return None,
            (None, Some(to), step, Some(n)) => {
                let step = step.unwrap_or(1.0);
                (to - step * (n - 1.0), step, n)
            }
            (from, None, step, Some(n)) => (from.unwrap_or(1.0), step.unwrap_or(1.0), n),
            (from, Some(to), step, None) => {
                let (from, step) = (from.unwrap_or(1.0), step.unwrap_or(1.0));
                let n = ((to - from) / step + 1e-10).floor() + 1.0;
                (from, step, n)
            }
            // Ten values, as a `<sequence>` has (#3793).
            (from, None, step, None) => (from.unwrap_or(1.0), step.unwrap_or(1.0), 10.0),
            _ => return None,
        };
        if !(count >= 1.0 && count <= MOST as f64) {
            return None;
        }
        Some(
            (0..count as usize)
                .map(|k| Value::Number(first + step * k as f64))
                .collect(),
        )
    }

    /// Whether node `n` can be written again with `value` where the
    /// repeat's `valueName` is.
    fn copies(&self, n: NodeId, r: &Unrolled, value: Value) -> bool {
        match self.kind(n) {
            NodeKind::Macro => self.macro_copies(n, r, value),
            NodeKind::Element if self.str(n) == "_repeatSetup" => true,
            NodeKind::Element => {
                self.attrs(n).all(|a| {
                    let kids = self.attr_children(a);
                    let is = |x: &str| self.attr_name(a).eq_ignore_ascii_case(x);
                    if is("name") {
                        // A name no reference reads is left out; one that
                        // is read would be each copy's.
                        return self
                            .literal(kids)
                            .is_some_and(|name| !self.mentions_part(name.trim()));
                    }
                    if is("valueName") || is("indexName") {
                        // A repeat in it that takes one of the names again.
                        return self.literal(kids).is_some_and(|name| {
                            [r.value_name, r.index_name].into_iter().flatten().all(|o| {
                                !self.strings.get(o).trim().eq_ignore_ascii_case(name.trim())
                            })
                        });
                    }
                    self.attr_copies(kids, r, value)
                }) && self.children(n).iter().all(|&k| self.copies(k, r, value))
            }
            NodeKind::Text => true,
            _ => false,
        }
    }

    fn attr_copies(&self, kids: &[NodeId], r: &Unrolled, value: Value) -> bool {
        (0..kids.len()).all(|i| {
            self.copies(kids[i], r, value)
                && (self.stands_for(kids[i], r).is_none()
                    || self.value_text(kids, i, r, value).is_some())
        })
    }

    fn macro_copies(&self, n: NodeId, r: &Unrolled, value: Value) -> bool {
        let first = self.strings.get(self.macro_path(n)[0]).trim();
        let ours = [r.value_name, r.index_name]
            .into_iter()
            .flatten()
            .any(|name| self.strings.get(name).trim().eq_ignore_ascii_case(first));
        // The value whole (`$v`), not a property or an entry of it.
        if ours {
            return self.stands_for(n, r).is_some();
        }
        self.macro_parts(n).all(|part| {
            self.part_indices(part)
                .all(|kids| self.attr_copies(kids, r, value))
        })
    }

    /// Which of repeat `r`'s names reference `n` is, whole: its value
    /// (true) or its index (false).
    fn stands_for(&self, n: NodeId, r: &Unrolled) -> Option<bool> {
        let &[name] = self.macro_path(n) else {
            return None;
        };
        if self.macro_has_index(n) {
            return None;
        }
        let is = |other: Option<StrId>| {
            other.is_some_and(|o| self.strings.get(o).trim() == self.strings.get(name).trim())
        };
        match (is(r.value_name), is(r.index_name)) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }

    /// The text that stands for reference `i` of an attribute's `kids`, the
    /// value or the index: as written where it is all there is, or a plain
    /// number among text that ends beside it; empty for a reference to an
    /// entry, which is written as one. None where the text would read as something else (`2$v`).
    fn value_text(&self, kids: &[NodeId], i: usize, r: &Unrolled, value: Value) -> Option<String> {
        let text = match (self.stands_for(kids[i], r)?, value) {
            (false, _) => "1".to_string(),
            (true, Value::Number(v)) => v.to_string(),
            (true, Value::Piece(p)) => self.literal(self.children(p))?.trim().to_string(),
            // A reference, which stands wherever the one to the value does.
            (true, Value::Entry(..)) => return Some(String::new()),
        };
        if kids.len() == 1 {
            return Some(text);
        }
        let plain = text.chars().all(|c| c.is_ascii_digit() || c == '.');
        let apart = |k: Option<&NodeId>, last: bool| {
            k.is_none_or(|&k| {
                self.kind(k) == NodeKind::Text && {
                    let mut chars = self.str(k).chars();
                    let c = match last {
                        true => chars.next_back(),
                        false => chars.next(),
                    };
                    c.is_none_or(|c| c.is_whitespace() || "=<>(),+-*/".contains(c))
                }
            })
        };
        let before = i.checked_sub(1).and_then(|b| kids.get(b));
        (plain && apart(before, true) && apart(kids.get(i + 1), false)).then_some(text)
    }

    /// Write out each repeat that gives a choice input choices, their nodes
    /// after the document's and the choice input's children theirs; and each
    /// math with conditionals among its text ([`Dast::math_cases`]) and
    /// answer with content beside its awards ([`Dast::answer_runs`]). The
    /// version hash stays the document's.
    pub(crate) fn write_choice_repeats(&mut self) {
        // First, so that the rest find each part where it is. What is written
        // again may hold wrappers of its own, so until there is none.
        for _ in 0..WRAPPED {
            let wrapped = self.wrapped_items();
            if wrapped.is_empty() {
                break;
            }
            self.write_again(&mut |w| w.wrapped_items(&wrapped));
        }
        // Then, so that what a copy adds to is told from what it adds.
        let added_to = self.runs_added_to();
        if !added_to.is_empty() {
            self.write_again(&mut |w| added_to.iter().for_each(|runs| w.answer_of_runs(runs)));
        }
        // Then, so that what it is made of is written as any answer's is.
        let copies = self.copied_answers();
        if !copies.is_empty() {
            self.write_again(&mut |w| w.copied_answers(&copies));
        }
        // Then, so that an award copied is one of its answer's.
        let copies = self.copied_awards();
        if !copies.is_empty() {
            self.write_again(&mut |w| w.copied_awards(&copies));
        }
        // Then, so that an award's content is told from the rest.
        let strays = self.award_strays();
        if !strays.is_empty() {
            self.write_again(&mut |w| w.award_strays(&strays));
        }
        let options = self.indexed_options();
        if !options.is_empty() {
            self.write_again(&mut |w| w.indexed_options(&options));
        }
        // Then, as the awards it writes are in cases.
        let conditions = self.cases_of_conditions();
        if !conditions.is_empty() {
            self.write_again(&mut |w| conditions.iter().for_each(|c| w.conditions_in_cases(c)));
        }
        let picked = self.picked_choices();
        if !picked.is_empty() {
            self.write_again(&mut |w| w.picked_choices(&picked));
        }
        // Then, as what it writes are repeats over a list of written length.
        let live = self.live_choices();
        if !live.is_empty() {
            self.write_again(&mut |w| w.live_choices(&live));
        }
        // Then, so that an answer's content is told from its awards.
        let held = self.held_awards();
        if !held.is_empty() {
            let mut picks = 0;
            self.write_again(&mut |w| {
                for lifted in &held {
                    w.lift_awards(lifted, &mut picks);
                }
            });
        }
        let words = self.answers_of_words();
        if !words.is_empty() {
            self.write_again(&mut |w| w.answers_of_words(&words));
        }
        let lists = self.answer_lists();
        if !lists.is_empty() {
            self.write_again(&mut |w| w.answer_lists(&lists));
        }
        let found = self.choice_repeats();
        let maths = self.math_cases();
        let runs = self.answer_runs();
        if !(found.is_empty() && maths.is_empty() && runs.is_empty()) {
            self.write_repeats_and_cases(&found, &maths, &runs);
        }
        // Then, as the awards an answer's content is written as are there.
        let held = self.held_inputs();
        if !held.is_empty() {
            self.write_again(&mut |w| {
                for (k, held) in held.iter().enumerate() {
                    w.compare_with_held(held, k);
                }
            });
        }
        // Last, so that a math's cases are as they are written again.
        let kept = self.no_cases();
        if !kept.is_empty() {
            self.write_again(&mut |w| kept.iter().for_each(|c| w.keeps_entry(c)));
        }
        let points = self.shown_points();
        if !points.is_empty() {
            self.write_again(&mut |w| {
                for (k, point) in points.iter().enumerate() {
                    w.point_as_repeat(point, k);
                }
            });
        }
    }

    /// Writes what [`Self::write_choice_repeats`] found.
    fn write_repeats_and_cases(
        &mut self,
        found: &[(NodeId, Vec<Kid>)],
        maths: &[(NodeId, MathCases)],
        runs: &[AnswerRuns],
    ) {
        self.write_again(&mut |w| {
            for (n, kids) in found {
                let mut written = Vec::new();
                for kid in kids {
                    match kid {
                        Kid::Same(k) => written.push(*k),
                        Kid::Repeat(r) if r.values.is_empty() => w.emptied.push((*n, r.node)),
                        Kid::Repeat(r) => w.unrolled(r, &mut written),
                    }
                }
                w.b.set_children(*n, &written);
            }
            for (n, cases) in maths {
                w.math_with_cases(*n, cases);
            }
            for runs in runs {
                w.answer_of_runs(runs);
            }
        });
    }

    /// Lets `write` write nodes after the document's, and change its
    /// elements' children to them.
    fn write_again(&mut self, write: &mut dyn FnMut(&mut Copier)) {
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
        let source = self.clone();
        // Those written before, by an earlier call, are the first of them.
        let (first, of, emptied) = match source.choice_copies() {
            Some(c) => (c.first, c.of.clone(), c.emptied.clone()),
            None => (NodeId::from_index(self.len()), Vec::new(), Vec::new()),
        };
        let mut w = Copier {
            d: &source,
            b: DastWriter::resume(std::mem::take(self)),
            of,
            emptied,
        };
        write(&mut w);
        let (of, emptied) = (w.of, w.emptied);
        *self = w.b.dast;
        self.rare_mut().choice_copies = Some(Box::new(ChoiceCopies { first, of, emptied }));
    }
}

/// Writes nodes of a tree again after it.
pub(super) struct Copier<'a> {
    pub(super) d: &'a Dast,
    pub(super) b: DastWriter,
    /// The node each one written is of.
    of: Vec<NodeId>,
    /// [`ChoiceCopies::emptied`].
    emptied: Vec<(NodeId, NodeId)>,
}

impl Copier<'_> {
    /// Node `n` again, in iteration `it`; `text` where an attribute or an
    /// index holds it, so that a value there is its text.
    pub(super) fn node(&mut self, n: NodeId, it: &Iteration, text: bool) -> NodeId {
        self.node_with(n, it, text, None)
    }

    /// `r`'s choices, once for each of its values, added to `written`.
    pub(super) fn unrolled(&mut self, r: &Unrolled, written: &mut Vec<NodeId>) {
        for (k, &value) in r.values.iter().enumerate() {
            let it = Iteration {
                value: r.value_name.map(|name| (name, value)),
                index: r.index_name.map(|name| (name, (k + 1) as f64)),
                within: Vec::new(),
            };
            let live = match value {
                Value::Entry(list, k) => {
                    let name = self.d.macro_path(list)[0];
                    (self.d.live_choice_count(name)).map(|_| (list, name, k))
                }
                _ => None,
            };
            for &c in &r.choices {
                written.push(match live {
                    Some((list, name, k)) => self.item_while(c, &it, list, name, k),
                    None => self.node(c, &it, false),
                });
            }
        }
    }

    /// As [`Copier::node`], an element with one more attribute.
    pub(super) fn node_with(
        &mut self,
        n: NodeId,
        it: &Iteration,
        text: bool,
        more: Option<(StrId, Vec<NodeId>)>,
    ) -> NodeId {
        let d = self.d;
        let written = match d.kind(n) {
            NodeKind::Element => {
                let attrs = d
                    .attrs(n)
                    .filter(|&a| {
                        d.str(n) == "_placeholder" || !d.attr_name(a).eq_ignore_ascii_case("name")
                    })
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|a| {
                        let kids = d.attr_children(a);
                        let kids = kids.iter().map(|&k| self.node(k, it, true)).collect();
                        (d.attr_name_id(a), kids)
                    })
                    .chain(more)
                    .collect();
                // A text that is a choice's is as if typed in it, so that
                // a `<sort>` of the choices reads it.
                let choice = d.str(n) == "choice";
                let typed = |k| {
                    choice
                        && matches!(self.standing(k, it), Some(Value::Piece(p)) if d.str(p) == "text")
                };
                let typed: Vec<bool> = d.children(n).iter().map(|&k| typed(k)).collect();
                let kids: Vec<NodeId> = d
                    .children(n)
                    .iter()
                    .zip(typed)
                    .map(|(&k, typed)| self.node(k, it, typed))
                    .collect();
                self.b.element(d.str_id(n), attrs, &kids)
            }
            NodeKind::Macro => match self.standing(n, it) {
                Some(value) => return self.value(n, value, text),
                None => {
                    // A name of an iteration this is copied out of, by it.
                    let head = d.strings.get(d.macro_path(n)[0]).trim();
                    let within = (it.within.iter().rev())
                        .find(|w| w.names.iter().any(|x| x == head))
                        .cloned();
                    let mut path = Vec::new();
                    if let Some(w) = within {
                        self.path_of(w.path, w.parts, &Iteration::NONE, &mut path);
                    }
                    self.path_of(n, usize::MAX, it, &mut path);
                    self.b.macro_(path)
                }
            },
            kind => self.b.leaf(kind, d.str_id(n)),
        };
        self.wrote(written, n)
    }

    /// Adds the first `parts` parts of reference `n` to `path`.
    fn path_of(
        &mut self,
        n: NodeId,
        parts: usize,
        it: &Iteration,
        path: &mut Vec<(StrId, Vec<Vec<NodeId>>)>,
    ) {
        let d = self.d;
        for (&name, part) in d.macro_path(n).iter().zip(d.macro_parts(n)).take(parts) {
            let indices = (d.part_indices(part))
                .map(|kids| kids.iter().map(|&k| self.node(k, it, true)).collect())
                .collect();
            path.push((name, indices));
        }
    }

    /// Records that `written`, the last node, is of `n`.
    pub(super) fn wrote(&mut self, written: NodeId, n: NodeId) -> NodeId {
        let of = match self.d.choice_copies() {
            Some(c) => c.original(n).unwrap_or(n),
            None => n,
        };
        self.of.push(of);
        self.b.set_source_doc(written, self.d.source_doc(n));
        written
    }

    /// What stands for reference `n` in iteration `it`, when it is one of
    /// the repeat's names.
    fn standing(&self, n: NodeId, it: &Iteration) -> Option<Value> {
        let &[name] = self.d.macro_path(n) else {
            return None;
        };
        let is = |other: StrId| self.d.strings.get(other).trim() == self.d.strings.get(name).trim();
        match (it.value, it.index) {
            (Some((v, value)), _) if is(v) => Some(value),
            (_, Some((i, place))) if is(i) => Some(Value::Number(place)),
            _ => None,
        }
    }

    /// `value` where reference `n` was: its element, its text, or a reference.
    fn value(&mut self, n: NodeId, value: Value, text: bool) -> NodeId {
        let d = self.d;
        let (tag, content) = match value {
            Value::Entry(list, k) => {
                let index = (k > 0).then(|| {
                    let place = self.b.intern(&k.to_string());
                    let place = self.b.leaf(NodeKind::Text, place);
                    vec![self.wrote(place, n)]
                });
                let name = d.macro_path(list)[0];
                let entry = self.b.macro_(vec![(name, index.into_iter().collect())]);
                return self.wrote(entry, n);
            }
            Value::Number(v) => ("number".to_string(), v.to_string()),
            Value::Piece(p) => {
                let content = d.literal(d.children(p)).unwrap_or_default();
                (d.str(p).to_string(), content)
            }
        };
        let content = match text {
            true => content.trim(),
            false => &content,
        };
        let content = self.b.intern(content);
        let leaf = self.b.leaf(NodeKind::Text, content);
        self.wrote(leaf, n);
        if text {
            return leaf;
        }
        let tag = self.b.intern(&tag);
        let written = self.b.element(tag, Vec::new(), &[leaf]);
        self.wrote(written, n)
    }
}
