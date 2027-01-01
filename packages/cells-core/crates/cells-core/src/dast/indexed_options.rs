//! `<option copy="$g[$k]"/>` in a `<select>`, where `g` is a `<collect>` of
//! options and `k` a selection: the option is the one `k` picks (COPIES-1.1,
//! #5403), which is settled when the document loads, as the select's own
//! picks are. It is written again as an option of one conditional, a case
//! for each option gathered.

use super::choice_repeats::{Copier, Iteration};
use super::{Dast, NodeId, NodeKind};

/// An option that copies one of those a collect gathers, by an index.
pub(super) struct IndexedOption {
    /// The select that holds it.
    parent: NodeId,
    option: NodeId,
    /// What is written as the index.
    index: Vec<NodeId>,
    /// The options gathered, in order.
    gathered: Vec<NodeId>,
}

/// The tags whose value is settled at load, so an index by one is too.
const SELECTIONS: [&str; 3] = ["selectFromSequence", "select", "selectRandomNumbers"];

/// The most options written as cases: past it, the copy is refused.
const MOST: usize = 50;

impl Dast {
    pub(crate) fn has_indexed_options(&self) -> bool {
        !self.indexed_options().is_empty()
    }

    pub(super) fn indexed_options(&self) -> Vec<IndexedOption> {
        let mut out = Vec::new();
        for parent in self.elements().filter(|&n| self.str(n) == "select") {
            let options = || {
                let kids = self.children(parent).iter().copied();
                kids.filter(|&k| self.is_tag(k, "option"))
            };
            // Where an option names variants, one may have no option to
            // take: the copy is refused (CHOICES-2.5).
            if options().any(|o| self.attr_peek(o, "selectForVariants").is_some()) {
                continue;
            }
            out.extend(options().filter_map(|option| self.indexed_option(parent, option)));
        }
        out
    }

    fn indexed_option(&self, parent: NodeId, option: NodeId) -> Option<IndexedOption> {
        let a = self.attr_peek(option, "copy")?;
        let &[m] = self.attr_children(a) else {
            return None;
        };
        if self.kind(m) != NodeKind::Macro || self.macro_path(m).len() != 1 {
            return None;
        }
        let named = self.named_elements();
        let only = |name: &str| {
            let mut found = named.iter().filter(|&&(x, _)| x == name);
            match (found.next(), found.next()) {
                (Some(&(_, n)), None) => Some(n),
                _ => None,
            }
        };
        let of = |m: NodeId| only(self.strings.get(self.macro_path(m)[0]).trim());
        let part = self.macro_parts(m).next()?;
        let mut indices = self.part_indices(part);
        let (Some(index), None) = (indices.next(), indices.next()) else {
            return None;
        };
        let &[by] = index else {
            return None;
        };
        let settled = match self.kind(by) {
            NodeKind::Text => self.str(by).trim().parse::<usize>().is_ok(),
            NodeKind::Macro => {
                self.macro_path(by).len() == 1
                    && !self.macro_has_index(by)
                    && of(by).is_some_and(|n| {
                        SELECTIONS.contains(&self.str(n))
                            && self.attr_peek(n, "numToSelect").is_none()
                    })
            }
            _ => false,
        };
        let collect = of(m)?;
        if !settled
            || !self.is_tag(collect, "collect")
            || self.word(collect, "componentType")? != "option"
        {
            return None;
        }
        let &[from] = self.attr_children(self.attr_peek(collect, "from")?) else {
            return None;
        };
        if self.kind(from) != NodeKind::Macro
            || self.macro_path(from).len() != 1
            || self.macro_has_index(from)
        {
            return None;
        }
        let gathered = self.options_in(of(from)?)?;
        // One with a setting of its own, a weight or its variants, which
        // the option would take from the one picked, is left refused.
        let plain = |&o: &NodeId| {
            (self.attrs(o)).all(|a| self.attr_name(a).eq_ignore_ascii_case("name"))
                && !self.holds(o, option)
        };
        (gathered.len() <= MOST && !gathered.is_empty() && gathered.iter().all(plain)).then(|| {
            IndexedOption {
                parent,
                option,
                index: index.to_vec(),
                gathered,
            }
        })
    }

    /// The options written in element `n`, groups looked through; None where
    /// something else in it may hold some, whose count is not told here.
    fn options_in(&self, n: NodeId) -> Option<Vec<NodeId>> {
        let mut out = Vec::new();
        for &k in self.children(n) {
            if self.is_layout(k) {
                continue;
            }
            match (self.kind(k) == NodeKind::Element).then(|| self.str(k)) {
                Some("option") => out.push(k),
                Some("group") => out.extend(self.options_in(k)?),
                _ => return None,
            }
        }
        Some(out)
    }
}

impl Copier<'_> {
    /// Writes each option as the one its index picks.
    pub(super) fn indexed_options(&mut self, options: &[IndexedOption]) {
        for (i, c) in options.iter().enumerate() {
            // Each select once, with all its options.
            if options[..i].iter().any(|b| b.parent == c.parent) {
                continue;
            }
            let kids: Vec<NodeId> = (self.d.children(c.parent).to_vec().into_iter())
                .map(|k| match options.iter().find(|b| b.option == k) {
                    Some(b) => self.indexed_option(b),
                    None => k,
                })
                .collect();
            self.b.set_children(c.parent, &kids);
        }
    }

    fn indexed_option(&mut self, c: &IndexedOption) -> NodeId {
        let d = self.d;
        let again = Iteration::NONE;
        let condition = self.b.intern("condition");
        let case = self.b.intern("case");
        let cases: Vec<NodeId> = (c.gathered.iter().enumerate())
            .map(|(k, &o)| {
                let mut held: Vec<NodeId> = (c.index.iter())
                    .map(|&i| self.node(i, &again, true))
                    .collect();
                held.push(self.text(&format!(" = {}", k + 1), c.option));
                let content: Vec<NodeId> = (d.children(o).iter())
                    .map(|&n| self.node(n, &again, false))
                    .collect();
                let written = self.b.element(case, vec![(condition, held)], &content);
                self.wrote(written, c.option)
            })
            .collect();
        let tag = self.b.intern("conditionalContent");
        let picked = self.b.element(tag, Vec::new(), &cases);
        let picked = self.wrote(picked, c.option);
        // What the copy writes itself: its attributes, and its content
        // after the option's.
        let attrs = (d.attrs(c.option))
            .filter(|&a| !d.attr_name(a).eq_ignore_ascii_case("copy"))
            .map(|a| {
                let kids = (d.attr_children(a).iter())
                    .map(|&k| self.node(k, &again, true))
                    .collect();
                (d.attr_name_id(a), kids)
            })
            .collect();
        let mut kids = vec![picked];
        kids.extend((d.children(c.option).iter()).map(|&k| self.node(k, &again, false)));
        let written = self.b.element(d.str_id(c.option), attrs, &kids);
        self.wrote(written, c.option)
    }
}
