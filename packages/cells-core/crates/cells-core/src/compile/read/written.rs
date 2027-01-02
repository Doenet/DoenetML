//! Well-formedness on written entries (ADR 0105 §3): a literal index into
//! an element written with its entries names one of them, or is an error
//! at load (`cells-no-entry`, DIAGNOSTICS-2.7).
//!
//! This is a check, not an analysis. It reads two literals the author
//! wrote, the element's own text and the index, and no fact about a value:
//! an element that takes its value from somewhere else (a reference in its
//! text, an extend of a prop) is not written with its entries, and any
//! index into it loads, the missing value where it names nothing (ADR
//! 0041). An extend that writes no value of its own is its referent, whose
//! text is read (CHOICES-1.8, #4584).

use crate::compile::*;

impl SourceReader<'_> {
    /// How many entries element `e` of template `t` is written with: a
    /// `<math>` whose own text is a parenthesized tuple has its entries,
    /// one whose own text has no brackets or top-level commas none, and one
    /// of a reference alone those of what it names, where that is written
    /// so ([`Self::entries_of_named`]). `None`
    /// for an element not written with its entries: one with no text of its
    /// own or its referent's, a reference in its text, a bracketed value,
    /// any other type.
    pub(in crate::compile) fn written_entries(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<usize> {
        self.written_entries_at(ar, t, e, &[])
    }

    /// [`Self::written_entries`] of the entry `path` names, entry inside
    /// entry from 1 (`$tt[1]` of `((1,2),(3,4))` is written with 2): none
    /// where an entry on the way is past those written.
    pub(in crate::compile) fn written_entries_at(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        path: &[usize],
    ) -> Option<usize> {
        self.entries_followed(ar, t, e, path, 0)
    }

    fn entries_followed(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        path: &[usize],
        depth: usize,
    ) -> Option<usize> {
        // What is made from another may be simplified, where that isn't.
        let as_written = depth == 0 && (self.elem(t, e).cloned || self.elem(t, e).extend.is_none());
        let (t, e) = self.written_as(ar, t, e);
        let el = self.elem(t, e);
        if el.node != NodeId::NONE && el.component_type.tag() == "matrix" {
            return self.written_matrix_entries(t, e, path);
        }
        if el.node == NodeId::NONE
            || el.extend.is_some()
            || !matches!(el.planned_as.def().settle, Some(Settle::FromMathText(_)))
        {
            return None;
        }
        if let Some(n) = self.written_latex_matrix_entries(el.node, path) {
            return Some(n);
        }
        let children = self.dast.children(el.node);
        if let &[m] = children
            && self.dast.is_macro(m)
        {
            return self.entries_of_named(ar, t, e, m, path, depth);
        }
        if path.is_empty()
            && (self.computes_one_value(ar, (t, e), children, depth)
                || as_written && self.is_an_operation(el.node))
        {
            return Some(0);
        }
        self.entries_in_text(children, path)
    }

    /// Whether the `<math>` at `node` writes an operation outside brackets
    /// (`2$t`, `$t+(1,1)`, `sin($n)`), which has no entries whatever its
    /// operands are (#5378): terms, calls and factors joined by `+`, `-`,
    /// `*` or `/`. Not one simplified or expanded, which may come to a
    /// tuple, nor one holding any other notation (a power, a transpose, a
    /// relation), nor a list's.
    fn is_an_operation(&self, node: NodeId) -> bool {
        let d = self.dast;
        if [
            "simplify",
            "expand",
            "format",
            "createVectors",
            "createIntervals",
        ]
        .iter()
        .any(|a| d.attr_peek(node, a).is_some())
        {
            return false;
        }
        // Each bracketed group, reference, word and number is a part.
        let (mut depth, mut parts, mut named, mut in_word) = (0usize, 0, false, false);
        for &n in d.children(node) {
            if d.is_macro(n) {
                named = true;
                in_word = false;
                parts += usize::from(depth == 0);
                continue;
            }
            if d.kind(n) != NodeKind::Text {
                return false;
            }
            for c in d.str(n).chars() {
                let word = c.is_ascii_alphanumeric() || c == '.';
                match c {
                    '(' => {
                        parts += usize::from(depth == 0);
                        depth += 1;
                    }
                    ')' if depth > 0 => depth -= 1,
                    _ if depth > 0 => {}
                    _ if word => parts += usize::from(!in_word),
                    '+' | '-' | '*' | '/' | ' ' | '\n' | '\t' => {}
                    _ => return false,
                }
                in_word = word && depth == 0;
            }
        }
        named && depth == 0 && parts > 1
    }

    /// Whether `nodes`, the content of math `at`, compute one value from
    /// references to single ones (`$n+1`): no brackets or commas beside
    /// them, and each written with no entries, or a math a reader enters,
    /// which the graph tells may change (#5378).
    fn computes_one_value(
        &self,
        ar: &Arenas,
        (t, e): (TemplateId, ElemId),
        nodes: &[NodeId],
        depth: usize,
    ) -> bool {
        let d = self.dast;
        let mut named = false;
        nodes.iter().all(|&n| match d.kind(n) {
            NodeKind::Text => !d
                .str(n)
                .contains(['(', ')', '[', ']', '{', '}', '⟨', '⟩', '|', ',', '\\']),
            NodeKind::Macro if d.is_macro(n) => {
                named = true;
                self.entries_of_named(ar, t, e, n, &[], depth) == Some(0)
                    || matches!(d.macro_path(n), [_])
                        && !d.macro_has_index(n)
                        && self
                            .source_named(t, self.elem(t, e).name_scope, n)
                            .is_some_and(|(of, _)| {
                                d.str(of) == "mathInput" && d.says_list(of) != Some(true)
                            })
            }
            _ => false,
        }) && named
    }

    /// [`Self::written_entries_at`] of math `e` of template `t` made of
    /// reference `m` alone, by what that names: a math as it is written, a
    /// `<text>` as its text is as math, and one number none, a `<number>`
    /// or a coordinate of a point written with its own (#5378).
    fn entries_of_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        m: NodeId,
        path: &[usize],
        depth: usize,
    ) -> Option<usize> {
        let d = self.dast;
        if depth > 64 || d.macro_has_index(m) {
            return None;
        }
        let (of, (rt, r)) = self.source_named(t, self.elem(t, e).name_scope, m)?;
        if d.copy_kind(of).is_some() {
            return None;
        }
        match (d.str(of), d.macro_path(m)) {
            ("math", [_]) => self.entries_followed(ar, rt, r, path, depth + 1),
            ("number", [_]) => path.is_empty().then_some(0),
            ("text", [_]) => self.entries_in_text(d.children(of), path),
            ("point", &[_, prop]) if matches!(d.strings.get(prop), "x" | "y") => {
                let numbers = |&n: &NodeId| {
                    d.kind(n) == NodeKind::Text && !d.str(n).contains(char::is_alphabetic)
                };
                (path.is_empty()
                    && d.children(of).iter().all(numbers)
                    && self.written_dims(rt, r) == Some(2))
                .then_some(0)
            }
            _ => None,
        }
    }

    /// [`Self::written_entries_at`] of the math text `nodes`; none with a
    /// reference in it.
    fn entries_in_text(&self, nodes: &[NodeId], path: &[usize]) -> Option<usize> {
        let mt = self.math_text(nodes).ok()?;
        if !mt.macros.is_empty() {
            return None;
        }
        let mut toks = mt.tokens().to_vec();
        // No text of its own is no entries written, not none.
        if toks.is_empty() {
            return None;
        }
        for &k in path {
            toks = expr::tuple_entries(&toks)?
                .into_iter()
                .nth(k.checked_sub(1)?)?;
        }
        if let Some(entries) = expr::tuple_entries(&toks) {
            return Some(entries.len());
        }
        let bracketed = toks
            .iter()
            .any(|t| t.opens() || t.closes() || *t == Token::Comma);
        (!bracketed).then_some(0)
    }

    /// The element whose DoenetML writes the value of math `e` of template
    /// `t`: itself, or along the extends that write none of their own.
    fn written_as(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> (TemplateId, ElemId) {
        let (mut t, mut e) = (t, e);
        for _ in 0..64 {
            // In a choice shown again, the element it is made from.
            (t, e) = self.linked_member(ar, t, e);
            let el = self.elem(t, e);
            let own = el.node != NodeId::NONE
                && self.dast.kind(el.node) == NodeKind::Element
                && (!self.dast.children(el.node).is_empty()
                    || self.dast.attr_peek(el.node, "format").is_some());
            let Some(p) = el.extend.filter(|_| !own) else {
                break;
            };
            if ar.refs[p.index()].prop.is_some() {
                break;
            }
            match self.static_target(ar, t, p) {
                Some((rt, r)) if self.elem(rt, r).planned_as.same_tag_as(el.planned_as) => {
                    (t, e) = (rt, r)
                }
                _ => break,
            }
        }
        (t, e)
    }

    /// A math written `format="latex"` as one matrix of literal entries
    /// (`\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}`): its rows, the
    /// entries of row `path[0]`, and none inside an entry that is a number
    /// (#4547). `None` for anything else.
    fn written_latex_matrix_entries(&self, node: NodeId, path: &[usize]) -> Option<usize> {
        let d = self.dast;
        let format: String = d
            .attr_children(d.attr_peek(node, "format")?)
            .iter()
            .map(|&c| d.str(c))
            .collect();
        if !format.trim().eq_ignore_ascii_case("latex") {
            return None;
        }
        let kids = d.children(node);
        if kids.iter().any(|&k| d.kind(k) != NodeKind::Text) {
            return None;
        }
        let text: String = kids.iter().map(|&k| d.str(k)).collect();
        let body = text.trim();
        let kind = [
            "bmatrix", "pmatrix", "matrix", "vmatrix", "Bmatrix", "Vmatrix",
        ]
        .into_iter()
        .find(|k| body.starts_with(&format!("\\begin{{{k}}}")))?;
        let inner = body
            .strip_prefix(&format!("\\begin{{{kind}}}"))?
            .strip_suffix(&format!("\\end{{{kind}}}"))?;
        if inner.contains("\\begin") {
            return None;
        }
        let rows: Vec<Vec<&str>> = inner
            .split("\\\\")
            .filter(|r| !r.trim().is_empty())
            .map(|r| r.split('&').map(str::trim).collect())
            .collect();
        match path {
            [] => Some(rows.len()),
            [r] => rows.get(r.checked_sub(1)?).map(Vec::len),
            [r, c] => {
                let entry = rows.get(r.checked_sub(1)?)?.get(c.checked_sub(1)?)?;
                entry.parse::<f64>().is_ok().then_some(0)
            }
            _ => None,
        }
    }

    /// A `<matrix>` written as `<row>`s of literal text alone, its rows as
    /// long as the longest: its rows, or the entries of row `path[0]`
    /// (`$M[1]`). `None` for one sized by `numRows` or `numColumns`, with
    /// an `extend`, columns, or a reference in a row.
    fn written_matrix_entries(&self, t: TemplateId, e: ElemId, path: &[usize]) -> Option<usize> {
        let el = self.elem(t, e);
        let d = self.dast;
        if el.extend.is_some()
            || ["numRows", "numColumns", "copy"]
                .iter()
                .any(|a| d.attr_peek(el.node, a).is_some())
        {
            return None;
        }
        let mut rows = Vec::new();
        for &c in d.children(el.node) {
            match d.kind(c) {
                NodeKind::Text if d.str(c).trim().is_empty() => {}
                NodeKind::Element if d.str(c).eq_ignore_ascii_case("row") => {
                    let kids = d.children(c);
                    if kids.iter().any(|&k| d.kind(k) != NodeKind::Text) {
                        return None;
                    }
                    let text: String = kids.iter().map(|&k| d.str(k)).collect();
                    rows.push(
                        crate::components::values::list::split_pieces(&text)
                            .iter()
                            .filter(|p| !p.trim().is_empty())
                            .count(),
                    );
                }
                _ => return None,
            }
        }
        if rows.is_empty() {
            return None;
        }
        match path {
            [] => Some(rows.len()),
            [r] if (1..=rows.len()).contains(r) => rows.iter().max().copied(),
            _ => None,
        }
    }

    /// [`Self::entry_written_at`] of the element's own entries.
    pub(in crate::compile) fn entry_written(
        &self,
        index: &IndexPlan,
        n: usize,
        t: TemplateId,
        e: ElemId,
        display: impl std::fmt::Display,
    ) -> Result<()> {
        self.entry_written_at(index, n, t, e, display, &[])
    }

    /// An error when `index` is a written literal that names none of the
    /// `n` entries element `e` is written with, or holds in cells of its
    /// own, inside its entry `path` (DIAGNOSTICS-2.7). An index that is not a literal is never one.
    pub(in crate::compile) fn entry_written_at(
        &self,
        index: &IndexPlan,
        n: usize,
        t: TemplateId,
        e: ElemId,
        display: impl std::fmt::Display,
        path: &[usize],
    ) -> Result<()> {
        let Some(entry) = index.constant_value() else {
            return Ok(());
        };
        if index.entry_in(n).is_some() {
            return Ok(());
        }
        // Inside entry `path` (`$tt[1]`), named so.
        let inside: String = path.iter().map(|k| format!("[{k}]")).collect();
        Err(Error::NoEntry {
            display: format!("{display}{inside}"),
            entry,
            referent: match self.elem_label(t, e).to_string() {
                // One with no name, reached through what holds it.
                tag if tag.starts_with('<') => format!("the `{tag}`"),
                name => format!("${name}{inside}"),
            },
            has: crate::error::Holds::Entries(n),
        })
    }

    /// The type a `<repeatForSequence>` is, by its attributes, each found
    /// by `attr`: which values it goes over, and where they are counted.
    pub(in crate::compile) fn repeat_for_sequence_type(
        &self,
        attr: &dyn Fn(&str) -> Option<crate::dast::AttrId>,
    ) -> ComponentType {
        use crate::components::values::typed_sequence::SeqKind;
        let text = |name: &str| attr(name).map(|a| self.attr_text(a));
        let literal = ["from", "to", "step", "length", "exclude"]
            .iter()
            .all(|name| text(name).is_none_or(|t| t.is_some()));
        let kind = SeqKind::of(text("type").flatten().as_deref());
        ComponentType::repeat_for_sequence(kind, literal, attr("exclude").is_some())
    }

    /// The count of sequence `row` (a `<sequence>`, a
    /// `<repeatForSequence>`) when its parameters are written literally,
    /// as numbers or, of letters, as letters, and it excludes none; None otherwise.
    pub(in crate::compile) fn literal_sequence_count(&self, row: &Elem) -> Option<f64> {
        self.literal_sequence_run(row).map(|(_, _, n)| n)
    }

    /// [`Self::literal_sequence_count`] of the sequence written at `n`,
    /// which is made from no other.
    pub(in crate::compile) fn sequence_written(&self, n: NodeId) -> Option<usize> {
        let made = self.dast.copy_kind(n).is_some();
        let (_, _, count) = (!made).then(|| self.sequence_run(|_| n))??;
        (count >= 0.0 && count.is_finite()).then_some(count as usize)
    }

    /// Its first value, its step and how many it has, where
    /// [`Self::literal_sequence_count`] is known: of letters, their numbers.
    pub(in crate::compile) fn literal_sequence_run(&self, row: &Elem) -> Option<(f64, f64, f64)> {
        self.sequence_run(|name| row.attr_node(self.dast, name))
    }

    /// The same of the sequence whose attributes are each written at `at`.
    fn sequence_run(&self, at: impl Fn(&str) -> NodeId) -> Option<(f64, f64, f64)> {
        let d = self.dast;
        let letters = d
            .attr_peek(at("type"), "type")
            .and_then(|a| self.attr_text(a))
            .is_some_and(|ty| ty.trim().eq_ignore_ascii_case("letters"));
        let number = |name: &str| -> Option<Option<f64>> {
            match d.attr_peek(at(name), name) {
                None => Some(None),
                Some(a) => {
                    let text = self.attr_text(a)?;
                    let text = text.trim();
                    match letters && matches!(name, "from" | "to") {
                        true => crate::program::texts::letters_number(text).map(Some),
                        false => text.parse::<f64>().ok().map(Some),
                    }
                }
            }
        };
        let written = |name: &str| d.attr_peek(at(name), name).is_some();
        if written("exclude")
            // Letters round their step, and drop a length no whole step
            // makes (`letter_run`).
            || (letters
                && (written("from") || written("to"))
                && (written("step") || written("length")))
        {
            return None;
        }
        crate::program::sequence_parameters(
            number("from")?,
            number("to")?,
            number("step")?,
            number("length")?,
        )
    }

    /// The first number of the sequence that element `e` of template `t`,
    /// the value of an iteration, goes through, when the DoenetML fixes it
    /// and it counts by ones: value `v` is then the iteration's position
    /// moved by it. `None` for any other element.
    pub(in crate::compile) fn counts_from(&self, t: TemplateId, e: ElemId) -> Option<i64> {
        let d = self.dast;
        if !self.outlined(t).elems[e.index()].is_iteration_value() {
            return None;
        }
        let (pt, pe) = self.outlined(t).parent?;
        let mut row = &self.outlined(pt).elems[pe.index()];
        // `<repeat for="$s">`: the sequence it names.
        if row.component_type.def().machinery == Some(crate::components::Machinery::RepeatFor) {
            let a = d.attr_peek(row.attr_node(d, "for"), "for")?;
            let &[n] = d.attr_children(a) else {
                return None;
            };
            if d.kind(n) != NodeKind::Macro || d.macro_path(n).len() != 1 || d.macro_has_index(n) {
                return None;
            }
            let (hops, s) = self.lookup(pt, row.name_scope, d.macro_path(n)[0]).ok()??;
            row = &self.outlined(self.template_up(pt, hops)).elems[s.index()];
            if row.extend.is_some() || row.node == NodeId::NONE || d.str(row.node) != "sequence" {
                return None;
            }
        }
        let written = |name: &str| d.attr_peek(row.attr_node(d, name), name);
        if written("exclude").is_some()
            || written("type").is_some()
            || (written("to").is_some() && written("length").is_some())
        {
            return None;
        }
        let whole = |name: &str| match written(name) {
            None => Some(1),
            Some(a) => self.attr_text(a)?.trim().parse::<i64>().ok(),
        };
        (whole("step")? == 1).then(|| whole("from")).flatten()
    }

    /// How many iterations repeat `e` of template `t` makes, when its
    /// DoenetML fixes it: a `<repeatForSequence>` with literal parameters,
    /// a `<repeat>` over literal pieces (`for="1 2"`). `None` otherwise.
    pub(in crate::compile) fn written_iterations(&self, t: TemplateId, e: ElemId) -> Option<i64> {
        let d = self.dast;
        let row = &self.outlined(t).elems[e.index()];
        // A `<functionIterates>` with its `numIterates` written: rounded, as
        // it counts them.
        if row.component_type.def().machinery
            == Some(crate::components::Machinery::FunctionIterates)
        {
            let node = row.attr_node(d, "numIterates");
            if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
                return None;
            }
            let n: f64 = self
                .attr_text(d.attr_peek(node, "numIterates")?)?
                .trim()
                .parse()
                .ok()?;
            return n
                .is_finite()
                .then(|| (n + 0.5).floor().clamp(0.0, 10_000.0) as i64);
        }
        let node = row.attr_node(d, "for");
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return None;
        }
        if d.str(node).eq_ignore_ascii_case("repeatForSequence") {
            return self
                .literal_sequence_count(row)
                .filter(|n| n.is_finite() && *n >= 0.0)
                .map(|n| n as i64);
        }
        if !d.str(node).eq_ignore_ascii_case("repeat") {
            return None;
        }
        let mut n = 0;
        for &c in d.attr_children(d.attr_peek(node, "for")?) {
            match d.kind(c) {
                NodeKind::Text if d.str(c).trim().is_empty() => {}
                // A piece the normalizer made an element, one value each.
                NodeKind::Element
                    if matches!(d.str(c), "math" | "number" | "text" | "boolean")
                        && d.children(c).iter().all(|&k| d.kind(k) == NodeKind::Text) =>
                {
                    n += 1;
                }
                _ => return None,
            }
        }
        (n > 0).then_some(n)
    }

    /// The number attribute `a`, read from `scope` of template `t`, says
    /// when it is one reference to a `<number>` or an `<integer>` whose
    /// content is a number written alone, which nothing changes (a
    /// `numToSelect="$n"`, #3893). None for any other.
    pub(in crate::compile) fn known_number(
        &self,
        t: TemplateId,
        scope: ElemId,
        a: crate::dast::AttrId,
    ) -> Option<f64> {
        self.known_number_at(t, scope, a).map(|(v, _)| v)
    }

    /// [`Self::known_number`], and the component written with it.
    pub(in crate::compile) fn known_number_at(
        &self,
        t: TemplateId,
        scope: ElemId,
        a: crate::dast::AttrId,
    ) -> Option<(f64, (TemplateId, ElemId))> {
        let d = self.dast;
        let &[m] = d.attr_children(a) else {
            return None;
        };
        if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
            return None;
        }
        let (at, x) = self.literal_target(t, scope, m)?;
        let row = &self.outlined(at).elems[x.index()];
        let node = row.node;
        if row.extend.is_some()
            || row.cloned
            || node == NodeId::NONE
            || d.kind(node) != NodeKind::Element
            || !matches!(d.str(node), "number" | "integer")
            || !d
                .attrs(node)
                .all(|a| matches!(d.attr_name(a), "name" | "hide"))
        {
            return None;
        }
        let text: String = (d.children(node).iter())
            .map(|&k| (d.kind(k) == NodeKind::Text).then(|| d.str(k)))
            .collect::<Option<String>>()?;
        let value = text.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
        Some((value, (at, x)))
    }

    /// The component the reference `m` names, read from `scope`, and the
    /// template it is in (one around `t`, for a name outside a branch or
    /// an iteration): each part of its path a name, looked up in turn.
    pub(in crate::compile) fn literal_target(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(TemplateId, ElemId)> {
        let path = self.dast.macro_path(m);
        let (&first, rest) = path.split_first()?;
        let (hops, mut at) = self.lookup(t, scope, first).ok()??;
        let t = self.template_up(t, hops);
        for &part in rest {
            let (0, next) = self.lookup(t, at, part).ok()?? else {
                return None;
            };
            at = next;
        }
        Some((t, at))
    }

    /// How many iterations repeat `e` of template `t` makes when it is
    /// loaded, where the DoenetML tells: those it writes
    /// ([`Self::written_iterations`]), or one for each value of the list
    /// its `for` names, written there as text alone, or for each pick of
    /// the `<select>` it names.
    pub(in crate::compile) fn iterations_at_load(&self, t: TemplateId, e: ElemId) -> Option<i64> {
        if let Some(n) = self.written_iterations(t, e) {
            return Some(n);
        }
        let d = self.dast;
        let row = &self.outlined(t).elems[e.index()];
        let node = row.attr_node(d, "for");
        if node == NodeId::NONE
            || d.kind(node) != NodeKind::Element
            || !d.str(node).eq_ignore_ascii_case("repeat")
        {
            return None;
        }
        let m = self.single_macro(d.attr_peek(node, "for")?)?;
        if d.macro_has_index(m) {
            return None;
        }
        let (lt, l) = self.literal_target(t, row.name_scope, m)?;
        let list = &self.outlined(lt).elems[l.index()];
        if let Body::Choice(cid) = list.body {
            let def = self.choice(cid);
            return (def.num_to_select.filter(|_| !def.reactive)).map(i64::from);
        }
        let written = list.node != NodeId::NONE
            && !list.cloned
            && list.extend.is_none()
            && list.component_type.list_entry().is_some()
            && d.str(list.node) == "list"
            && d.attrs(list.node)
                .all(|a| matches!(d.attr_name(a), "name" | "type"))
            && d.children(list.node)
                .iter()
                .all(|&c| d.kind(c) == NodeKind::Text);
        if !written {
            return None;
        }
        let text: String = d.children(list.node).iter().map(|&c| d.str(c)).collect();
        i64::try_from(crate::components::values::list::split_pieces(&text).len()).ok()
    }
}
