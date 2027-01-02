//! What a reference with a written index names nothing of, decided from
//! the DoenetML: an entry past what one case holds, of a math that is one
//! number, of a value a copy takes at the load, or past the extrema a
//! function has (DIAGNOSTICS-2.7, DIAGNOSTICS-2.9, #5180, #5378).

use crate::compile::*;

/// Whether `name` is a function's list of its extrema, each as many as its
/// formula gives.
pub(super) fn is_extrema(name: &str) -> bool {
    matches!(
        name,
        "minima"
            | "minimumLocations"
            | "minimumValues"
            | "maxima"
            | "maximumLocations"
            | "maximumValues"
            | "extrema"
            | "extremumLocations"
            | "extremumValues"
    )
}

/// The entries of the tuple `text` writes, each as written; none for text
/// that is no tuple.
fn tuple_entries(text: &str) -> Option<Vec<String>> {
    crate::compile::tuple_dims(text)?;
    let inner = text.trim().strip_prefix('(')?.strip_suffix(')')?;
    let (mut entries, mut depth) = (vec![String::new()], 0);
    for c in inner.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                entries.push(String::new());
                continue;
            }
            _ => {}
        }
        entries.last_mut().expect("one at least").push(c);
    }
    Some(entries)
}

impl SourceReader<'_> {
    /// The literal index written alone after part `at` of reference `m`.
    fn literal_index_after(&self, m: NodeId, at: usize) -> Option<usize> {
        let d = self.dast;
        let mut indices = d.part_indices(d.macro_parts(m).nth(at)?);
        let &[n] = indices.next()? else { return None };
        (d.kind(n) == NodeKind::Text)
            .then(|| d.str(n).trim().parse().ok())
            .flatten()
    }

    /// The text node `n` holds, where that is text alone.
    fn text_alone(&self, n: NodeId) -> Option<String> {
        let d = self.dast;
        let kids = d.children(n);
        (d.copy_kind(n).is_none() && kids.iter().all(|&k| d.kind(k) == NodeKind::Text))
            .then(|| kids.iter().map(|&k| d.str(k)).collect())
    }

    /// Whether reference `m`'s index is past the entries one case of a
    /// conditional with an `<else>` holds, and not past those another
    /// does: of what each names (`$cc.r[2]`), of a list made from that
    /// (`$l[2]` of `<list name="l" extend="$cc.r"/>`), or of the one math
    /// each holds (`$cc[1]`, `$cc.d[2]`). Only where the DoenetML writes
    /// how many each has. Or the same of a select's options, one of which
    /// each variant picks (DIAGNOSTICS-1.1, #5180): when that is, in words.
    pub(super) fn some_case_is_shorter(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<&'static str> {
        let d = self.dast;
        if !d.macro_has_index(m) {
            return None;
        }
        let path = d.macro_path(m);
        let (mut node, _) = self.source_named(t, scope, m)?;
        let mut name = path.get(1).map(|&w| d.strings.get(w));
        let mut at = 1;
        // Made from what the cases name, each holding its own.
        if d.str(node) == "list"
            && let Some(a) = d.attr_peek(node, "extend")
            && let &[source] = d.attr_children(a)
            && d.is_macro(source)
            && !d.macro_has_index(source)
            && let &[_, held] = d.macro_path(source)
            && let Some((of, _)) = self.source_named(t, scope, source)
        {
            (node, name, at) = (of, Some(d.strings.get(held)), 0);
        }
        let when = match d.str(node) {
            "conditionalContent" => "while the case shown holds fewer: it shows a blank then",
            "select" => "in the variants whose option picked holds fewer: it shows a blank there",
            _ => return None,
        };
        if d.copy_kind(node).is_some() {
            return None;
        }
        let k = match name {
            Some(_) => self.literal_index_after(m, at),
            None => self.literal_index_after(m, 0),
        };
        let k = k?;
        let mut counts = Vec::new();
        let mut has_else = false;
        for &case in d.children(node) {
            if d.kind(case) != NodeKind::Element
                || !matches!(d.str(case), "case" | "else" | "option")
            {
                continue;
            }
            has_else |= d.attr_peek(case, "condition").is_none();
            // What the parse puts a case's content in.
            let content = match d.children(case) {
                &[group] if d.kind(group) == NodeKind::Element && d.str(group) == "group" => group,
                _ => case,
            };
            let mut held = d
                .children(content)
                .iter()
                .copied()
                .filter(|&n| d.kind(n) == NodeKind::Element)
                .filter(|&n| match name {
                    Some(name) => d
                        .attr_peek(n, "name")
                        .and_then(|a| self.attr_text(a))
                        .is_some_and(|own| own.trim() == name),
                    None => true,
                });
            let (Some(n), None) = (held.next(), held.next()) else {
                return None;
            };
            counts.push(self.entries_written(n)?);
        }
        (has_else && counts.iter().any(|&n| n < k) && counts.iter().any(|&n| n >= k))
            .then_some(when)
    }

    /// How many entries the `<list>` written at `n` has, where it holds text
    /// alone and is made from no other: as its text is split, at most its
    /// `maxNumber`.
    pub(super) fn list_written(&self, n: NodeId) -> Option<usize> {
        let d = self.dast;
        if n == NodeId::NONE || d.kind(n) != NodeKind::Element || d.str(n) != "list" {
            return None;
        }
        let held = crate::components::values::list::split_pieces(&self.text_alone(n)?).len();
        match d.attr_peek(n, "maxNumber") {
            None => Some(held),
            Some(a) => {
                let most = self.attr_text(a)?.trim().parse::<f64>().ok()?;
                (most >= 0.0).then(|| held.min(most as usize))
            }
        }
    }

    /// How many entries an index into element `n` can name, where its
    /// DoenetML writes them; a math of one value has none.
    fn entries_written(&self, n: NodeId) -> Option<usize> {
        let d = self.dast;
        let attr = |name| d.attr_peek(n, name).and_then(|a| self.attr_text(a));
        let pieces = |text: &str| crate::components::values::list::split_pieces(text).len();
        if d.copy_kind(n).is_some() {
            return None;
        }
        match d.str(n) {
            // Its `for` as the parse leaves it: an element for each entry.
            "repeat" => (d.attr_children(d.attr_peek(n, "for")?).iter())
                .map(|&k| match d.kind(k) {
                    NodeKind::Text => Some(pieces(d.str(k))),
                    NodeKind::Element if matches!(d.str(k), "math" | "number" | "text") => Some(1),
                    _ => None,
                })
                .sum(),
            "select" => attr("numToSelect")?.trim().parse().ok(),
            "repeatForSequence" | "sequence" => self.sequence_written(n),
            "list" => self.list_written(n),
            "math" => {
                let text = self.text_alone(n)?;
                let one = || text.trim().parse::<f64>().is_ok().then_some(0);
                crate::compile::tuple_dims(&text).or_else(one)
            }
            _ => None,
        }
    }

    /// The element node that the first name of reference `m` names, with
    /// where it is.
    pub(super) fn source_named(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(NodeId, (TemplateId, ElemId))> {
        let d = self.dast;
        let (hops, e) = (self.lookup_in_doc(t, scope, *d.macro_path(m).first()?, 0, m))
            .ok()
            .flatten()?;
        let t = self.template_up(t, hops);
        let node = self.elem(t, e).written();
        (node != NodeId::NONE && d.kind(node) == NodeKind::Element).then_some((node, (t, e)))
    }

    /// Whether element `x` of template `t` is a `<math>` of one reference
    /// to what is always one number: an answer's credit, the numbers a
    /// `<selectFromSequence>` picks one of, a spreadsheet's cell.
    pub(super) fn one_number_given(&self, t: TemplateId, x: ElemId) -> bool {
        let d = self.dast;
        let el = self.elem(t, x);
        if el.node == NodeId::NONE
            || d.kind(el.node) != NodeKind::Element
            || d.str(el.node) != "math"
            || d.copy_kind(el.node).is_some()
        {
            return false;
        }
        let &[m] = d.children(el.node) else {
            return false;
        };
        if !d.is_macro(m) || d.macro_has_index(m) {
            return false;
        }
        let Some((of, _)) = self.source_named(t, el.name_scope, m) else {
            return false;
        };
        let last = d.macro_path(m).get(1).map(|&w| d.strings.get(w));
        match (d.str(of), last) {
            ("answer", Some("creditAchieved" | "credit")) => true,
            ("spreadsheet", Some(cell)) => cell.starts_with("cell") && cell != "cells",
            ("selectFromSequence", None) => ["type", "numToSelect"]
                .iter()
                .all(|name| d.attr_peek(of, name).is_none()),
            _ => false,
        }
    }

    /// Whether function `x` of template `t` finds its extrema in a formula
    /// that reads what a reader enters.
    pub(super) fn formula_from_input(&self, t: TemplateId, x: ElemId) -> bool {
        let el = self.elem(t, x);
        el.node != NodeId::NONE
            && self.dast.kind(el.node) == NodeKind::Element
            && self.dast.str(el.node) == "function"
            && self.reads_an_input(t, el.name_scope, self.dast.children(el.node))
    }

    /// Whether reference `m`, an entry of a math or an input written in a
    /// `copy`, names nothing in the value that has at the load, which the
    /// copy keeps (DIAGNOSTICS-2.6).
    pub(super) fn copied_entry_missing(&self, t: TemplateId, scope: ElemId, m: NodeId) -> bool {
        let d = self.dast;
        if d.macro_path(m).len() != 1 || !d.macro_has_index(m) || !d.in_copy_attribute(m) {
            return false;
        }
        let Some((_, at)) = self.source_named(t, scope, m) else {
            return false;
        };
        let Some(mut value) = self.typed_at_load(at, 0) else {
            return false;
        };
        for part in d.macro_parts(m) {
            for index in d.part_indices(part) {
                let &[n] = index else { return false };
                let Some(k) = (d.kind(n) == NodeKind::Text)
                    .then(|| d.str(n).trim().parse::<usize>().ok())
                    .flatten()
                else {
                    return false;
                };
                if value.contains(['\\', '[', '{']) {
                    return false;
                }
                match tuple_entries(&value).and_then(|e| e.into_iter().nth(k.wrapping_sub(1))) {
                    Some(entry) => value = entry,
                    None => return true,
                }
            }
        }
        false
    }

    /// The text a math input holds at the load, or a math that is one
    /// reference to one does, `depth` read through.
    pub(super) fn typed_at_load(&self, (t, x): (TemplateId, ElemId), depth: u32) -> Option<String> {
        let d = self.dast;
        let el = self.elem(t, x);
        if depth > 8 || el.node == NodeId::NONE || el.extend.is_some() {
            return None;
        }
        match d.str(el.node) {
            "mathInput" => {
                let given = ["bindValueTo", "list", "prefillLatex"];
                if given.iter().any(|a| d.attr_peek(el.node, a).is_some())
                    || !d.children(el.node).is_empty()
                {
                    return None;
                }
                match d.attr_peek(el.node, "prefill") {
                    Some(a) => self.attr_text(a),
                    None => Some(String::new()),
                }
            }
            "math" => {
                let &[k] = d.children(el.node) else {
                    return None;
                };
                if !d.is_macro(k) || d.macro_has_index(k) || d.macro_path(k).len() != 1 {
                    return None;
                }
                let (_, at) = self.source_named(t, el.name_scope, k)?;
                self.typed_at_load(at, depth + 1)
            }
            _ => None,
        }
    }
}
