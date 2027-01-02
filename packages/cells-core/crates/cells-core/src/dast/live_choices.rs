//! The choices a `<repeat>` among a `<choiceInput>`'s choices gives when how
//! many changes as the document runs (`<repeatForSequence length="$n">`,
//! #3694). A choice input has the choices its DoenetML writes, each there or
//! not as a `<conditionalContent>` around it says, so the repeat's values are
//! a `<sequence>` or a `<list>` of their own, and it is written as a repeat
//! over as many of its entries as the input can hold
//! ([`super::choice_repeats`]), each there while the list has that entry. So
//! are the awards such a repeat in an `<answer>` gives (ANSWERS-1.3).
//!
//! The choices a `<select>` among them gives are written the same way: what
//! it picks is a list of their own, and each of its places a
//! `<conditionalContent>` with a case for each option.

use super::choice_repeats::{Copier, Iteration};
use super::held_awards::{Held, SHOWN_WHEN};
use super::{Dast, NodeId, NodeKind, StrId};
use crate::order::InOrder;

/// Such a repeat.
pub(super) struct LiveChoices {
    repeat: NodeId,
    /// What holds it: the choice input, or a group in it.
    parent: NodeId,
    /// What holds the input, where the list of values is written.
    holder: NodeId,
    /// The most iterations written.
    most: usize,
}

/// A `<select>` among choices.
pub(super) struct PickedChoices {
    select: NodeId,
    /// What holds it: the choice input, or a group in it.
    parent: NodeId,
    /// What holds the input, where what it picks is written.
    holder: NodeId,
    /// How many options it takes.
    count: usize,
    options: Vec<Held>,
}

/// What may hold one more component, not drawn, and be as it was.
const HOLDERS: &[&str] = &[
    "document",
    "setup",
    "section",
    "problem",
    "p",
    "div",
    "repeat",
    "repeatForSequence",
];

/// What holds something in one case only.
const SCOPES: &[&str] = &["conditionalContent", "select", "case", "else", "option"];

/// The most choices of an input with such a repeat: fewer than a choice
/// input takes, so one written beside them fits.
const MOST: usize = 60;

/// The most of one that selects several, as many as it tells apart while they
/// come and go.
const MOST_OF_SEVERAL: usize = crate::components::inputs::choice_input::MAX_LIVE_RANKS;

const NAME: &str = "_liveChoices";

impl Dast {
    pub(super) fn live_choices(&self) -> Vec<LiveChoices> {
        let mut out = Vec::new();
        for input in self.elements() {
            let item = match self.str(input) {
                "choiceInput" => "choice",
                "answer" => "award",
                _ => continue,
            };
            let several = self.attr_peek(input, "selectMultiple").is_some()
                && !(self.word(input, "selectMultiple"))
                    .is_some_and(|v| v.eq_ignore_ascii_case("false"));
            let limit = if several { MOST_OF_SEVERAL } else { MOST };
            let (mut found, mut others) = (Vec::new(), 0);
            self.live_in(input, item, &mut found, &mut others);
            if item == "award" {
                // An answer takes any number of awards.
                others = 0;
            }
            let per: usize = found.iter().map(|&(.., per)| per).sum();
            if found.is_empty() || others + per > limit {
                continue;
            }
            let (most, Some(holder)) = ((limit - others) / per, self.holder_of(input)) else {
                continue;
            };
            out.extend(found.into_iter().map(|(repeat, parent, _)| LiveChoices {
                repeat,
                parent,
                holder,
                most,
            }));
        }
        out
    }

    /// Adds the live repeats of choices `n` holds to `found`, with what holds
    /// each and how many choices it holds, and how many more elements it
    /// holds to `others`.
    fn live_in(
        &self,
        n: NodeId,
        item: &str,
        found: &mut Vec<(NodeId, NodeId, usize)>,
        others: &mut usize,
    ) {
        for &k in self.children(n) {
            if self.kind(k) != NodeKind::Element {
                continue;
            }
            match self.str(k) {
                "group" => self.live_in(k, item, found, others),
                "repeat" | "repeatForSequence" => match self.live_repeat(k, item) {
                    Some(per) => found.push((k, n, per)),
                    None => *others += MOST,
                },
                _ => *others += 1,
            }
        }
    }

    /// How many `item`s repeat `n` holds, where its values are read from
    /// elsewhere and nothing but that keeps it from being written out.
    fn live_repeat(&self, n: NodeId, item: &str) -> Option<usize> {
        let of: &[&str] = match self.str(n) {
            "repeat" => &["for"],
            _ => &["from", "to", "step", "length"],
        };
        let reads = of
            .iter()
            .filter_map(|name| self.attr_peek(n, name))
            .flat_map(|a| self.attr_children(a))
            .find(|&&k| self.kind(k) == NodeKind::Macro)?;
        if self.unrolled(n, &[item]).is_some() {
            return None;
        }
        self.items_over(n, item, *reads)
    }

    /// The nearest element around `n` that can hold the list, not past one
    /// that holds it in a case.
    fn holder_of(&self, n: NodeId) -> Option<NodeId> {
        let mut around: Vec<(usize, NodeId)> = (self.elements())
            .filter(|&a| a != n && self.holds(a, n))
            .map(|a| (self.elements().filter(|&b| self.holds(b, a)).count(), a))
            .collect();
        around.order_by_key(|&(depth, _)| std::cmp::Reverse(depth));
        for (_, a) in around {
            if HOLDERS.contains(&self.str(a)) {
                return Some(a);
            }
            if SCOPES.contains(&self.str(a)) {
                return None;
            }
        }
        Some(Dast::ROOT)
    }

    /// The selects among choice inputs' choices that hold choices alone.
    pub(super) fn picked_choices(&self) -> Vec<PickedChoices> {
        let mut out = Vec::new();
        for input in self.elements().filter(|&n| self.str(n) == "choiceInput") {
            let mut parents = vec![input];
            while let Some(n) = parents.pop() {
                for &k in self.children(n) {
                    if self.is_tag(k, "group") {
                        parents.push(k);
                    } else if self.is_tag(k, "select")
                        && let Some((count, options)) = self.options_of(k, "choice")
                        && count * options.iter().map(|(_, c)| c.len()).sum::<usize>() <= MOST
                        && let Some(holder) = self.holder_of(input)
                    {
                        out.push(PickedChoices {
                            select: k,
                            parent: n,
                            holder,
                            count,
                            options,
                        });
                    }
                }
            }
        }
        out
    }

    /// How many iterations over list `name` are written, where it is one
    /// written for a live repeat.
    pub(super) fn live_choice_count(&self, name: StrId) -> Option<usize> {
        let (_, most) = self.strings.get(name).strip_prefix(NAME)?.split_once('_')?;
        most.parse().ok()
    }

    /// [`Self::live_choice_count`], of a reference to such a list.
    pub(crate) fn live_choice_macro(&self, m: NodeId) -> Option<usize> {
        self.live_choice_count(*self.macro_path(m).first()?)
    }
}

impl Copier<'_> {
    /// Writes the list of each one's values, and it as a repeat over that.
    pub(super) fn live_choices(&mut self, found: &[LiveChoices]) {
        let d = self.d;
        let mut setups: Vec<(NodeId, NodeId)> = Vec::new();
        for (j, live) in found.iter().enumerate() {
            let r = live.repeat;
            let none = Iteration::NONE;
            let sequence = d.str(r) == "repeatForSequence";
            let [list_tag, repeat, name_attr, for_attr] = [
                if sequence { "sequence" } else { "list" },
                "repeat",
                "name",
                "for",
            ]
            .map(|s| self.b.intern(s));
            let name = self.b.intern(&format!("{NAME}{j}_{}", live.most));
            let leaf = self.b.leaf(NodeKind::Text, name);
            let leaf = self.wrote(leaf, r);
            let (mut of_list, mut of_repeat) = (vec![(name_attr, vec![leaf])], Vec::new());
            let mut content = Vec::new();
            for a in d.attrs(r).collect::<Vec<_>>() {
                let kids = d.attr_children(a);
                match d.attr_name(a).to_ascii_lowercase().as_str() {
                    "valuename" | "indexname" => of_repeat.push((d.attr_name_id(a), kids.to_vec())),
                    "name" => {}
                    "for" => {
                        content = kids.iter().map(|&k| self.node(k, &none, false)).collect();
                    }
                    _ => {
                        let kids = kids.iter().map(|&k| self.node(k, &none, true)).collect();
                        of_list.push((d.attr_name_id(a), kids));
                    }
                }
            }
            let list = self.b.element(list_tag, of_list, &content);
            setups.push((live.holder, self.wrote(list, r)));
            let over = self.b.macro_(vec![(name, Vec::new())]);
            let over = self.wrote(over, r);
            of_repeat.push((for_attr, vec![over]));
            let made = self.b.element(repeat, of_repeat, d.children(r));
            let made = self.wrote(made, r);
            let kids: Vec<NodeId> = (self.b.dast.children(live.parent).iter())
                .map(|&k| if k == r { made } else { k })
                .collect();
            self.b.set_children(live.parent, &kids);
        }
        let setup = self.b.intern("setup");
        for (holder, list) in setups {
            let made = self.b.element(setup, Vec::new(), &[list]);
            let made = self.wrote(made, list);
            let kids = [self.b.dast.children(holder), &[made]].concat();
            self.b.set_children(holder, &kids);
        }
    }

    /// Writes what each select picks, and in its place the choices of the
    /// option picked at each place.
    pub(super) fn picked_choices(&mut self, found: &[PickedChoices]) {
        for (j, p) in found.iter().enumerate() {
            let name = format!("_choicePick{j}");
            let made = self.pick(p.select, &name, &p.options);
            let kids = [self.b.dast.children(p.holder), &[made]].concat();
            self.b.set_children(p.holder, &kids);
            let name = self.b.intern(&name);
            let several = self.d.attr_peek(p.select, "numToSelect").is_some();
            let mut places = Vec::new();
            for place in 1..=p.count {
                let cases: Vec<NodeId> = (p.options.iter().enumerate())
                    .map(|(i, (o, choices))| {
                        let index = several.then(|| vec![self.text(&place.to_string(), *o)]);
                        let m = self.b.macro_(vec![(name, index.into_iter().collect())]);
                        let m = self.wrote(m, p.select);
                        let is = self.text(&format!(" = {}", i + 1), *o);
                        let held: Vec<NodeId> = (choices.iter())
                            .map(|&c| self.node(c, &Iteration::NONE, false))
                            .collect();
                        self.case(vec![m, is], &held, *o)
                    })
                    .collect();
                places.push(self.cases(&cases, p.select));
            }
            let kids: Vec<NodeId> = (self.b.dast.children(p.parent).iter())
                .flat_map(|&k| {
                    if k == p.select {
                        places.clone()
                    } else {
                        vec![k]
                    }
                })
                .collect();
            self.b.set_children(p.parent, &kids);
        }
    }

    /// Choice or award `c` again in iteration `it`, there while the list
    /// named `name` has an entry at place `k`, from 1.
    pub(super) fn item_while(
        &mut self,
        c: NodeId,
        it: &Iteration,
        of: NodeId,
        name: StrId,
        k: usize,
    ) -> NodeId {
        let count = self.b.intern("numItems");
        let m = self.b.macro_(vec![(name, Vec::new()), (count, Vec::new())]);
        let m = self.wrote(m, of);
        let condition = vec![m, self.text(&format!(" >= {k}"), of)];
        if self.d.str(c) == "award" {
            let shown = self.b.intern(SHOWN_WHEN);
            return self.node_with(c, it, false, Some((shown, condition)));
        }
        let choice = self.node(c, it, false);
        let case = self.case(condition, &[choice], of);
        self.cases(&[case], of)
    }

    fn case(&mut self, condition: Vec<NodeId>, held: &[NodeId], of: NodeId) -> NodeId {
        let [case, when] = ["case", "condition"].map(|s| self.b.intern(s));
        let case = self.b.element(case, vec![(when, condition)], held);
        self.wrote(case, of)
    }

    fn cases(&mut self, cases: &[NodeId], of: NodeId) -> NodeId {
        let conditional = self.b.intern("conditionalContent");
        let made = self.b.element(conditional, Vec::new(), cases);
        self.wrote(made, of)
    }
}
