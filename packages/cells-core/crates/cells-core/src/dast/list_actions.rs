//! A list's own actions (ACTIONS-1.5, #2690): a `<callAction>` of one is
//! the `<updateValue>` write it stands for, and is written as that. `append`
//! of `$x` is `newValue="$l $x"`, `prepend` is `"$x $l"`, `clear` is `""`,
//! and a removal is a repeat over the entries that stay.

use super::{AttrId, Dast, DastWriter, NodeId, NodeKind, StrId};
use crate::components::ComponentType;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    Append,
    Prepend,
    RemoveFirst,
    RemoveLast,
    Clear,
    /// Another component's action of a number, its `value` its `number`.
    Number,
    /// What a `<callAction>` made from one of the others is.
    Again,
}

/// The actions a list has, by name; `append` and `prepend` take a `value`.
const ACTIONS: &[(&str, Act)] = &[
    ("append", Act::Append),
    ("prepend", Act::Prepend),
    ("removeFirst", Act::RemoveFirst),
    ("removeLast", Act::RemoveLast),
    ("clear", Act::Clear),
];

/// The action of a list called `name`, and whether it takes a value.
pub(crate) fn action_of_a_list(name: &str) -> Option<bool> {
    (ACTIONS
        .iter()
        .find(|(a, _)| a.eq_ignore_ascii_case(name.trim())))
    .map(|(_, act)| matches!(act, Act::Append | Act::Prepend))
}

/// Whether `tag` is a list's.
pub(crate) fn is_list(tag: &str) -> bool {
    tag == "list" || tag.ends_with("List") && ComponentType::from_tag(tag).is_some()
}

impl Dast {
    /// Each `<callAction>` to write as another element, in node order.
    pub(crate) fn list_actions(&self) -> Vec<(NodeId, Act)> {
        let calls: Vec<NodeId> = NodeId::below(self.len())
            .filter(|&n| self.is_tag(n, "callAction"))
            .collect();
        if calls.is_empty() {
            return Vec::new();
        }
        let names = crate::compile::Names::default();
        let named = |a: AttrId| match self.attr_children(a) {
            &[m] if self.kind(m) == NodeKind::Macro && !self.macro_has_index(m) => {
                let last = *self.macro_path(m).last()?;
                names.only(self, self.strings.get(last).trim())
            }
            _ => None,
        };
        let mut found: Vec<(NodeId, Act)> = Vec::new();
        for &n in &calls {
            let action = self
                .attr_peek(n, "actionName")
                .and_then(|a| self.literal(self.attr_children(a)));
            let Some(action) = action else { continue };
            let value = self.attr_peek(n, "value").is_some();
            let is = |name: &str| action.trim().eq_ignore_ascii_case(name);
            if value && (is("deleteChildren") || is("setPage")) {
                found.push((n, Act::Number));
                continue;
            }
            let Some(&(_, act)) = ACTIONS.iter().find(|(name, _)| is(name)) else {
                continue;
            };
            let list =
                (self.attr_peek(n, "target").and_then(named)).filter(|&l| is_list(self.str(l)));
            // A repeat of texts or booleans is no list yet.
            let removes = matches!(act, Act::RemoveFirst | Act::RemoveLast);
            let list = list.is_some_and(|l| {
                let ty = (self.attr_peek(l, "type"))
                    .and_then(|a| self.literal(self.attr_children(a)))
                    .unwrap_or_else(|| self.str(l).trim_end_matches("List").to_string());
                !removes || !matches!(&*ty.trim().to_ascii_lowercase(), "text" | "boolean")
            });
            if list && value == matches!(act, Act::Append | Act::Prepend) {
                found.push((n, act));
            }
        }
        // One made from such a one is it again.
        let mut from = 0;
        while from < found.len() {
            let sources = found[from..].to_vec();
            from = found.len();
            for &n in &calls {
                let source = (self.attrs(n))
                    .find(|&a| super::CopyKind::of_attr(self.attr_name(a)).is_some())
                    .and_then(named);
                if sources
                    .iter()
                    .any(|&(s, act)| Some(s) == source && act != Act::Number)
                    && found.iter().all(|&(f, _)| f != n)
                {
                    found.push((n, Act::Again));
                }
            }
        }
        found
    }

    /// Writes each `<callAction>` that [`Self::list_actions`] finds as what
    /// it stands for. The version hash stays the document's.
    pub(crate) fn write_list_actions(&mut self) {
        let found = self.list_actions();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        for (n, act) in found {
            self.write_list_action(n, act);
        }
    }

    fn write_list_action(&mut self, n: NodeId, act: Act) {
        let place = |d: &Dast, name| d.attr_peek(n, name).map(|a| a.index());
        if act == Act::Number {
            let number = self.intern_late("number");
            if let Some(at) = place(self, "value") {
                self.attr_name[at] = number;
            }
            return;
        }
        self.str_[n.index()] = self.intern_late("updateValue");
        let (Some(action), Some(target)) = (place(self, "actionName"), place(self, "target"))
        else {
            return;
        };
        let list: Vec<StrId> = (self.attr_children(AttrId::from_index(target)).first())
            .map(|&m| self.macro_path(m).to_vec())
            .unwrap_or_default();
        let value: Vec<NodeId> = (place(self, "value"))
            .map(|at| self.attr_children(AttrId::from_index(at)).to_vec())
            .unwrap_or_default();
        let between = if self.has_a_comma(&value) { ", " } else { " " };
        let mut b = DastWriter::resume(std::mem::take(self));
        let whole =
            |b: &mut DastWriter| b.macro_(list.iter().map(|&name| (name, Vec::new())).collect());
        let text = |b: &mut DastWriter, s: &str| {
            let s = b.intern(s);
            b.leaf(NodeKind::Text, s)
        };
        let mut setup = None;
        let new: Vec<NodeId> = match act {
            Act::Append => {
                let l = whole(&mut b);
                [l, text(&mut b, between)]
                    .into_iter()
                    .chain(value)
                    .collect()
            }
            Act::Prepend => {
                let between = text(&mut b, between);
                let l = whole(&mut b);
                value.into_iter().chain([between, l]).collect()
            }
            Act::RemoveFirst | Act::RemoveLast => {
                let [name, length, index_name, count] =
                    ["name", "length", "indexName", "numItems"].map(|s| b.intern(s));
                let own = b.intern(&format!("..={}", n.index()));
                let index = b.intern("_i");
                let own_name = b.leaf(NodeKind::Text, own);
                let named = b.leaf(NodeKind::Text, index);
                let mut path: Vec<_> = list.iter().map(|&p| (p, Vec::new())).collect();
                path.push((count, Vec::new()));
                let stay = [b.macro_(path), text(&mut b, "-1")];
                let mut at = vec![b.macro_(vec![(index, Vec::new())])];
                if act == Act::RemoveFirst {
                    at.push(text(&mut b, "+1"));
                }
                let mut path: Vec<_> = list.iter().map(|&p| (p, Vec::new())).collect();
                if let Some(last) = path.last_mut() {
                    last.1 = vec![at];
                }
                let entry = b.macro_(path);
                let tag = b.intern("repeatForSequence");
                let attrs = vec![
                    (name, vec![own_name]),
                    (length, stay.to_vec()),
                    (index_name, vec![named]),
                ];
                let repeat = b.element(tag, attrs, &[entry]);
                let tag = b.intern("setup");
                setup = Some(b.element(tag, Vec::new(), &[repeat]));
                vec![b.macro_(vec![(own, Vec::new())])]
            }
            _ => Vec::new(),
        };
        *self = b.dast;
        // In place of `actionName`, and of the value.
        self.attr_name[action] = self.intern_late("newValue");
        self.attr_c_start[action] = self.children.len() as u32;
        self.attr_c_count[action] = new.len() as u32;
        self.children.extend(new);
        if let Some(at) = place(self, "value") {
            self.leave_out_attr(n, at);
        }
        if let Some(setup) = setup {
            let mut at = Some(n);
            while let Some(k) = at {
                if let Some((p, before)) = self.setup_place(k) {
                    let mut held = self.children(p).to_vec();
                    let i = held.iter().position(|&c| c == before).unwrap_or(0);
                    held.insert(i, setup);
                    self.write_children(p, held);
                    break;
                }
                at = NodeId::below(self.len()).find(|&p| self.children(p).contains(&k));
            }
        }
    }

    /// Takes the attribute at place `at` out of those `n` writes: the last
    /// one takes its place.
    fn leave_out_attr(&mut self, n: NodeId, at: usize) {
        let last = (self.a_start[n.index()] + self.a_count[n.index()]) as usize - 1;
        self.attr_name.swap(at, last);
        self.attr_c_start.swap(at, last);
        self.attr_c_count.swap(at, last);
        self.a_count[n.index()] -= 1;
    }

    /// Whether `nodes`, a list's content, hold a comma outside brackets.
    fn has_a_comma(&self, nodes: &[NodeId]) -> bool {
        let mut depth = 0i32;
        (nodes.iter())
            .filter(|&&k| self.kind(k) == NodeKind::Text)
            .flat_map(|&k| self.str(k).chars())
            .any(|c| {
                depth += i32::from(matches!(c, '(' | '[' | '{'))
                    - i32::from(matches!(c, ')' | ']' | '}'));
                c == ',' && depth == 0
            })
    }
}
