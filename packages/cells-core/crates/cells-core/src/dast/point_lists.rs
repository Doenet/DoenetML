//! Points beside a list of them whose length a value gives, in a shape's
//! `vertices` or a curve's `through` (`vertices="$i (5,5)"` of a list input,
//! `through="$f.maxima $f.minima"`): written as the `<list type="point">`
//! of them, in a `<setup>` before the shape, which the attribute names
//! (#5262). One the shape reads as it is written is left so.

use super::{AttrId, Dast, DastWriter, NodeId, NodeKind};

/// How many lists named in a list are read through.
const DEPTH: u32 = 16;

/// What gives points a value counts.
#[derive(Clone, Copy, PartialEq)]
enum Counted {
    /// Held as one math: a list input's, a function's `extrema`.
    Math,
    /// A repeat's.
    Repeat,
}

impl Dast {
    /// Each curve, polygon or polyline that names such points beside
    /// others, and the attribute.
    pub(crate) fn mixed_points(&self) -> Vec<(NodeId, AttrId)> {
        let mut named = None;
        (self.elements())
            .filter_map(|n| {
                let curve = self.str(n) == "curve";
                let attribute = match self.str(n) {
                    "curve" => "through",
                    "polygon" | "polyline" => "vertices",
                    _ => return None,
                };
                let a = self.attr_peek(n, attribute)?;
                let kids = self.attr_children(a);
                if kids.len() < 2 || !kids.iter().any(|&k| self.kind(k) == NodeKind::Macro) {
                    return None;
                }
                let named = named.get_or_insert_with(|| self.named_elements());
                let (mut depth, mut last, mut counted) = (0, None, Vec::new());
                for &k in kids {
                    if self.kind(k) == NodeKind::Text {
                        if !self.str(k).trim().is_empty() {
                            last = None;
                        }
                        self.str(k).chars().for_each(|c| depth += nests(c));
                        continue;
                    }
                    last = (depth == 0)
                        .then(|| self.counted_points(k, named, DEPTH))
                        .flatten();
                    counted.extend(last);
                }
                // A curve reads one alone, or last; a shape one repeat's
                // wherever it is.
                let read = match curve {
                    true => counted.len() == usize::from(last.is_some()),
                    false => matches!(counted[..], [] | [Counted::Repeat]),
                };
                (!read && self.setup_place(n).is_some()).then_some((n, a))
            })
            .collect()
    }

    /// What gives the points macro `m` names, where a value counts them.
    fn counted_points(&self, m: NodeId, named: &[(&str, NodeId)], depth: u32) -> Option<Counted> {
        let depth = depth.checked_sub(1)?;
        if self.kind(m) != NodeKind::Macro || self.macro_has_index(m) {
            return None;
        }
        if let [.., last] = self.macro_path(m)
            && self.macro_path(m).len() > 1
        {
            return matches!(
                self.strings.get(*last).trim(),
                "minima" | "maxima" | "extrema"
            )
            .then_some(Counted::Math);
        }
        let of = self.one_named(m, named)?;
        match self.str(of) {
            "mathInput" => (self.says_list(of) == Some(true)).then_some(Counted::Math),
            "repeat" | "repeatForSequence" => ["for", "from", "to", "length", "step"]
                .iter()
                .filter_map(|name| self.attr_peek(of, name))
                .any(|a| {
                    self.attr_children(a)
                        .iter()
                        .any(|&k| self.kind(k) != NodeKind::Text)
                })
                .then_some(Counted::Repeat),
            "list" => (self.children(of).iter())
                .any(|&k| self.counted_points(k, named, depth).is_some())
                .then_some(Counted::Math),
            _ => None,
        }
    }

    /// Writes each of [`Self::mixed_points`] as a list. The version hash
    /// stays the document's.
    pub(crate) fn write_point_lists(&mut self) {
        let found = self.mixed_points();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        for (n, a) in found {
            let held = self.attr_children(a).to_vec();
            let mut b = DastWriter::resume(std::mem::take(self));
            let mut depth = 0;
            let held: Vec<NodeId> = (held.into_iter())
                .map(|k| {
                    if b.dast.kind(k) != NodeKind::Text || !b.dast.str(k).contains(',') {
                        return k;
                    }
                    // A comma between two points is a space in a list.
                    let text: String = (b.dast.str(k).chars())
                        .map(|c| {
                            depth += nests(c);
                            if c == ',' && depth == 0 { ' ' } else { c }
                        })
                        .collect();
                    let text = b.intern(&text);
                    b.leaf(NodeKind::Text, text)
                })
                .collect();
            let (list, ty, point) = (b.intern("list"), b.intern("type"), b.intern("point"));
            let point = b.leaf(NodeKind::Text, point);
            let list = b.element(list, vec![(ty, vec![point])], &held);
            *self = b.dast;
            let reference = self.write_before_in_setup(n, list);
            self.attr_c_start[a.index()] = self.children.len() as u32;
            self.attr_c_count[a.index()] = 1;
            self.children.push(reference);
        }
    }
}

/// How much deeper in brackets what follows `c` is.
fn nests(c: char) -> i32 {
    match c {
        '(' | '[' | '{' => 1,
        ')' | ']' | '}' => -1,
        _ => 0,
    }
}
