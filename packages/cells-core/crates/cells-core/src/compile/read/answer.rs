//! What both outlining and planning read of an `<answer>`'s source:
//! which of its attributes are out of scope, each award's form (its
//! `<when>`, or its content), and which input a reference names.

use crate::compile::*;

const REFS: &str = "referencesAreFunctionSymbols";

/// The attributes that say how a math's text is read, as
/// [`SourceReader::math_read_again`] takes them.
pub(in crate::compile) const TEXT_READS: [&str; 5] = [
    "format",
    "splitSymbols",
    "functionSymbols",
    "parseScientificNotation",
    REFS,
];

/// What tells apart the values an answer records (ADR 0098): the element
/// a reference names, in its template, and the prop it reads; or, for a
/// reference through an index, its path as `Reader::value_key` writes
/// it (#3679).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::compile) enum ValueKey {
    Static(TemplateId, ElemId, Option<RefProp>),
    Path(String),
}

/// The `type` of an `<answer>`: what it compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::compile) enum AnswerType {
    /// An expression, the default.
    Math,
    /// A text (ADR 0067).
    Text,
    /// A boolean (ADR 0077).
    Boolean,
}

/// An `<award>` as read from the DAST: its `<when>`, or its content.
pub(in crate::compile) struct AwardForm {
    pub(in crate::compile) e: ElemId,
    pub(in crate::compile) el: NodeId,
    pub(in crate::compile) when: Option<(ElemId, NodeId)>,
    pub(in crate::compile) nodes: Vec<NodeId>,
    /// The element whose children are the content: the award, or its
    /// `<math>` or `<text>` child.
    pub(in crate::compile) content_el: NodeId,
    /// Whether the content is a `<text>` child's, which only a text
    /// answer compares (ADR 0067).
    pub(in crate::compile) from_text: bool,
    /// The awards it extends (`<award extend="$aw" credit="0.5"/>`, ADR
    /// 0077), nearest first: where an attribute it does not give is read.
    pub(in crate::compile) based_on: Vec<NodeId>,
    /// Its one `<boolean>` child, which only a boolean answer compares
    /// (ADR 0077).
    pub(in crate::compile) boolean: Option<ElemId>,
    /// The `<when>`s written before the last, which the award does not
    /// read: of several, the last is used.
    pub(in crate::compile) superseded: Vec<ElemId>,
    /// Whether it writes a `<when>` beside other content, which is then
    /// content, not its condition (answer.when-condition, #3667): the
    /// content is the rest.
    pub(in crate::compile) when_beside: bool,
}

impl AwardForm {
    /// Each reference in its `<when>`, with the scope it is read under:
    /// where the when is written, or, for an award copied from one, the
    /// copy, so its answer maps it to a response of its own (ADR 0130).
    /// A copied when's plain `<math>` is read as its content there, its
    /// references the copy's too; any other element written as a value is
    /// refused.
    pub(in crate::compile) fn when_macros(
        &self,
        rd: &SourceReader<'_>,
        t: TemplateId,
    ) -> Result<Vec<(NodeId, ElemId)>> {
        let Some((w, w_el)) = self.when else {
            return Ok(Vec::new());
        };
        if self.based_on.is_empty() {
            return Ok(rd.when_macros(t, w, w_el));
        }
        rd.copied_when_macros(t, w_el, self.e)
    }

    /// Whether its `<when>` is another award's, copied.
    pub(in crate::compile) fn copied_when(&self) -> bool {
        self.when.is_some() && !self.based_on.is_empty()
    }

    /// The award's own node, then each it extends: where its attributes
    /// are read, nearest first.
    pub(in crate::compile) fn attr_els(&self) -> Vec<NodeId> {
        let mut els = vec![self.el];
        els.extend(&self.based_on);
        els
    }
}

/// Reading the source, an `<answer>`: the attributes out of scope, each award's
/// form and the input a reference names. Read-only; run by outlining and
/// planning.
/// A diagnostic of an answer's `type`: its code, its message and the
/// values that fill its entry's blanks.
type TypeDiagnostic = (&'static str, String, Vec<(&'static str, String)>);

impl SourceReader<'_> {
    /// The type an answer's `type` names, trimmed and in any case (a case
    /// other than the type's is a warning the planner reports,
    /// [`Self::answer_type_diagnostics`]): None with no `type`, or one
    /// that names no type, which then decides nothing (ANSWERS-1.3).
    pub(in crate::compile) fn written_answer_type(&self, el: NodeId) -> Option<AnswerType> {
        let a = self.dast.attr_peek(el, "type")?;
        match self
            .attr_text(a)
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "math" => Some(AnswerType::Math),
            "text" => Some(AnswerType::Text),
            "boolean" => Some(AnswerType::Boolean),
            _ => None,
        }
    }

    /// What answer `e` (at `el`) compares, as ANSWERS-1.3 decides it: the
    /// type of the inputs written in it, else its `type`, else what is
    /// written as its content; None where that decides nothing (a math
    /// answer, or a boolean one the caller tells apart).
    fn decided_kind(&self, t: TemplateId, e: ElemId, el: NodeId) -> Option<AnswerType> {
        match self.answer_inputs_kind(t, e, el) {
            Some(ValueKind::Text) => return Some(AnswerType::Text),
            Some(ValueKind::Boolean) => return Some(AnswerType::Boolean),
            Some(_) => return Some(AnswerType::Math),
            None => {}
        }
        self.written_answer_type(el)
    }

    /// The diagnostics of answer `el`'s `type`, at the attribute
    /// (ANSWERS-1.3): one that names no type (`doenet-w0078`), one
    /// written in another case than the type it names (`doenet-w0197`),
    /// and one that disagrees with the input written in it
    /// (`doenet-e0092`), which is ignored.
    pub(in crate::compile) fn answer_type_diagnostics(
        &self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
    ) -> Vec<TypeDiagnostic> {
        let Some(a) = self.dast.attr_peek(el, "type") else {
            return Vec::new();
        };
        let raw = self.attr_text(a).unwrap_or_default();
        let trimmed = raw.trim();
        let lower = trimmed.to_ascii_lowercase();
        // `videoWatched`, read without case and trimmed (ANSWERS-1.3).
        if lower == "videowatched" {
            return Vec::new();
        }
        let Some(written) = self.written_answer_type(el) else {
            return vec![(
                "doenet-w0078",
                format!("Invalid type for answer: {raw}"),
                vec![("type", raw.clone())],
            )];
        };
        let mut out = Vec::new();
        if trimmed != lower {
            out.push((
                "doenet-w0197",
                format!(
                    "Names are case-sensitive: write `type=\"{lower}\"`, not `type=\"{trimmed}\"`, on an `<answer>`. It is applied for now, but will be an error in a later release."
                ),
                vec![
                    ("kind", "value".to_string()),
                    ("attribute", "type".to_string()),
                    ("suggestion", lower.clone()),
                    ("value", trimmed.to_string()),
                    ("componentType", "answer".to_string()),
                ],
            ));
        }
        let input = match self.answer_inputs_kind(t, e, el) {
            Some(ValueKind::Text) => Some(AnswerType::Text),
            Some(ValueKind::Boolean) => Some(AnswerType::Boolean),
            Some(_) => Some(AnswerType::Math),
            None => None,
        };
        if let Some(input) = input
            && input != written
        {
            let name = |ty: AnswerType| match ty {
                AnswerType::Math => "math",
                AnswerType::Text => "text",
                AnswerType::Boolean => "boolean",
            };
            let tag = self
                .elem_children(t, e)
                .into_iter()
                .map(|k| &self.outlined(t).elems[k.index()])
                .find(|k| k.written() != NodeId::NONE && k.component_type.response().is_some())
                .map_or("input", |k| k.component_type.tag());
            out.push((
                "doenet-e0092",
                format!(
                    "This `<answer>` has `type=\"{trimmed}\"`, but the `<{tag}>` written in it gives a `{}`, and its awards compare their content with that input. The `type` is ignored: remove it, or use an input that gives a `{}`.",
                    name(input),
                    name(written),
                ),
                vec![
                    ("typeWritten", trimmed.to_string()),
                    ("input", tag.to_string()),
                    ("inputType", name(input).to_string()),
                    ("type", name(written).to_string()),
                ],
            ));
        }
        out
    }

    /// What an answer with no `type` compares as its inputs decide (ANSWERS-1.3):
    /// the one type the inputs written in it share, through composites
    /// (ANSWERS-1.2), as the "same as" graph resolved it
    /// (`compile/read/same_as.rs`); an input's type beats a `type`
    /// written. `None` with no input written, or with inputs of no one
    /// type.
    pub(in crate::compile) fn answer_inputs_kind(
        &self,
        t: TemplateId,
        e: ElemId,
        _el: NodeId,
    ) -> Option<ValueKind> {
        match self.same_as(t, e, crate::components::Place::Children)? {
            super::same_as::Resolved::Is(ty) => crate::components::PropType::Is(*ty).value_kind(),
            _ => None,
        }
    }

    /// Whether answer `e` (at `el`) compares a text (ADR 0067): its inputs
    /// are texts, or, with none, it is `type="text"`, or, with neither, its
    /// one element child is a `<text>`, or its awards' typed content is
    /// (ANSWERS-1.3). Attributes out of scope are refused.
    pub(in crate::compile) fn answer_is_text(
        &self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
    ) -> Result<bool> {
        if let Some(a) = self.dast.attr(el, "type")
            && self
                .attr_text(a)
                .unwrap_or_default()
                .trim()
                .eq_ignore_ascii_case("videowatched")
        {
            // The parser writes its award, whose credit is the fraction of the
            // video watched, and what shows and submits it (`answerSugar`).
            // One it couldn't write has its error in it. It has read these.
            self.dast.attr(el, "video");
            self.dast.attr(el, "videoCreditLabel");
            return Ok(false);
        }
        let text = match self.decided_kind(t, e, el) {
            Some(kind) => kind == AnswerType::Text,
            None => {
                self.answer_text_child(t, e, el).is_some()
                    || self.answer_value_kind(t, e, el) == Some(ValueKind::Text)
                    || self.awards_typed_text(t, e, el)
                    || self.settled.answer_ref_kind.get(&(t, e)) == Some(&ValueKind::Text)
                    || self.dast.cases_are_texts(el)
            }
        };
        Ok(text)
    }

    /// The children of award `a`: its own, then, for a copy, those of the
    /// award it is made from, as the written-out award has them (#3705).
    fn award_children(&self, t: TemplateId, a: ElemId) -> Vec<ElemId> {
        let mut kids = self.elem_children(t, a);
        let mut at = a;
        while let Some(&source) = self.settled.award_sources.get(&(t, at)) {
            kids.extend(self.elem_children(t, source));
            at = source;
        }
        kids
    }

    /// Whether answer `e` (at `el`), with no `type` and no input written in
    /// it, has an award whose typed content is a `<text>`: the awards'
    /// typed content then decides a text answer, and every award's plain
    /// text is a text too (ANSWERS-1.3).
    fn awards_typed_text(&self, t: TemplateId, e: ElemId, el: NodeId) -> bool {
        if self.written_answer_type(el).is_some() {
            return false;
        }
        let kids = self.elem_children(t, e);
        let row = |k: ElemId| &self.outlined(t).elems[k.index()];
        if kids.iter().any(|&k| {
            row(k).written() != NodeId::NONE && row(k).component_type.response().is_some()
        }) {
            return false;
        }
        kids.iter().any(|&a| {
            row(a).component_type.plays(Role::Award)
                && self.award_children(t, a).into_iter().any(|k| {
                    let kid = row(k);
                    kid.written() != NodeId::NONE
                        && (kid.component_type.plays(Role::TextValue)
                            || kid.component_type.list_entry()
                                == Some(crate::components::EntryKind::Text))
                })
        })
    }

    /// The `<when>` that is all answer `e` holds, `content` being what it
    /// would compare: its condition, as an award's is
    /// (answer.when-condition, #3667). Written there, or shown by a
    /// composite there.
    pub(in crate::compile) fn lone_when(
        &self,
        t: TemplateId,
        e: ElemId,
        content: &[NodeId],
    ) -> Option<(ElemId, NodeId)> {
        let mut whens = self
            .elem_children(t, e)
            .into_iter()
            .map(|k| (k, &self.outlined(t).elems[k.index()]))
            .filter(|(_, row)| row.component_type.plays(Role::When))
            .map(|(k, row)| (k, row.written()));
        let one = whens.next().filter(|_| whens.next().is_none())?;
        let mut kept = content.iter().filter(|&&n| !self.is_blank(n));
        match (kept.next(), kept.next()) {
            (None, _) => Some(one),
            (Some(&w), None) if w == one.1 => Some(one),
            _ => None,
        }
    }

    /// Whether answer `e` (at `el`) compares a boolean (ADR 0077): it is
    /// `type="boolean"`, or, with no `type`, its inputs are booleans (ANSWERS-1.3),
    /// or its one element child is a
    /// `<boolean>` with no other content, or each of its awards holds a
    /// `<boolean>` alone, as the current core infers one.
    pub(in crate::compile) fn answer_is_boolean(
        &self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
    ) -> bool {
        // Its inputs are booleans, else its `type` says so (ANSWERS-1.3).
        if let Some(kind) = self.decided_kind(t, e, el) {
            return kind == AnswerType::Boolean;
        }
        if self.answer_value_kind(t, e, el) == Some(ValueKind::Boolean)
            || self.settled.answer_ref_kind.get(&(t, e)) == Some(&ValueKind::Boolean)
        {
            return true;
        }
        let kids: Vec<(ElemId, &Elem)> = self
            .elem_children(t, e)
            .into_iter()
            .map(|k| (k, &self.outlined(t).elems[k.index()]))
            .filter(|(_, k)| {
                k.written() != NodeId::NONE && !self.is_presentation_child(k.written())
            })
            .collect();
        // A typed component beside other content decides the type
        // (ANSWERS-1.3, #3666): `not <boolean>false</boolean>`.
        let lone_boolean = |k: ElemId, _node: NodeId| {
            let kids = self.award_children(t, k);
            kids.len() == 1
                && self.outlined(t).elems[kids[0].index()]
                    .component_type
                    .plays(Role::BooleanValue)
        };
        match kids[..] {
            [(_, k)] if k.component_type.plays(Role::BooleanValue) => true,
            [] => false,
            _ => kids.iter().all(|&(k, row)| {
                row.component_type.plays(Role::Award) && lone_boolean(k, row.written())
            }),
        }
    }

    /// The `<choice>` children of answer `el` when they are its content
    /// alone (ADR 0088): no text or reference, and no element child but
    /// them and its presentation children. The current core wraps them in
    /// a `<choiceInput>`.
    pub(in crate::compile) fn answer_choices(&self, el: NodeId) -> Option<Vec<NodeId>> {
        let d = self.dast;
        if !self.content_nodes(el).is_empty() {
            return None;
        }
        let choices: Vec<NodeId> = d
            .children(el)
            .iter()
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Element && !self.is_presentation_child(n))
            .collect();
        (!choices.is_empty() && choices.iter().all(|&n| d.str(n) == "choice")).then_some(choices)
    }

    /// How answer `el` reads its math text and what is typed into the
    /// input it makes (ADR 0098): with a literal `splitSymbols="false"`,
    /// multi-letter symbols whole; one written with a reference is as if
    /// not written, with an error at it (TYPES-2.5).
    pub(in crate::compile) fn answer_math_read(&self, el: NodeId) -> Result<Option<MathRead>> {
        self.math_read_over(&[el])
    }

    /// [`Self::answer_math_read`] over `els`, nearest first: each setting
    /// as the first that writes it says (an award's content, the award's,
    /// then its answer's).
    pub(in crate::compile) fn math_read_over(&self, els: &[NodeId]) -> Result<Option<MathRead>> {
        let writes = |name: &str| {
            els.iter()
                .copied()
                .find(|&el| self.dast.attr_peek(el, name).is_some())
        };
        // A literal flag. One written with a reference is left unread, an
        // error at it, and its math read without it (#2986, #2990).
        let flag = |name: &str, on_when: fn(&str) -> bool| {
            let (el, a) = writes(name).and_then(|el| Some((el, self.dast.attr_peek(el, name)?)))?;
            let text = self.attr_text(a)?;
            self.dast.attr(el, name);
            Some(on_when(text.trim()))
        };
        let no_split = flag("splitSymbols", |t| t.eq_ignore_ascii_case("false")) == Some(true);
        // `parseScientificNotation` (#2986): `2E3` is 2000.
        let scientific = flag("parseScientificNotation", |t| {
            !t.eq_ignore_ascii_case("false")
        }) == Some(true);
        // What only a `<math>` that is the content writes: its `format`
        // and `functionSymbols` (#4484). On an answer or an award they are
        // attributes it doesn't have, an error at them, and its input
        // doesn't read by them either.
        let text = |name: &str| {
            els.iter()
                .copied()
                .filter(|&el| !matches!(self.dast.str(el), "answer" | "award"))
                .find_map(|el| self.dast.attr(el, name))
                .and_then(|a| self.attr_text(a))
        };
        let latex = text("format").is_some_and(|f| f.trim().eq_ignore_ascii_case("latex"));
        let function_symbols = text("functionSymbols").map(|s| {
            s.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|f| !f.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        });
        if !no_split && !scientific && !latex && function_symbols.is_none() {
            return Ok(None);
        }
        Ok(Some(MathRead {
            opts: Some(crate::sym::ParseOpts {
                latex,
                no_split,
                scientific,
                function_symbols,
                ..Default::default()
            }),
        }))
    }

    /// The references in content `nodes`, by their place among them, that
    /// attribute `a` (a `referencesAreFunctionSymbols`) lists: each one
    /// written as one of its own.
    pub(in crate::compile) fn references_listed(
        &self,
        a: crate::dast::AttrId,
        nodes: &[NodeId],
    ) -> Vec<u32> {
        use crate::compile::{spell_math, spliced};
        let d = self.dast;
        let spelled = |nodes: &[NodeId]| -> Vec<String> {
            (nodes.iter())
                .filter(|&&n| d.kind(n) == NodeKind::Macro)
                .map(|&n| spell_math(d, &[n]))
                .collect()
        };
        let listed = spelled(d.attr_children(a));
        (spelled(&spliced(d, nodes)).iter().enumerate())
            .filter(|(_, n)| listed.contains(n))
            .map(|(i, _)| i as u32)
            .collect()
    }

    /// How a math whose text is read as `read` reads it where `els`, the
    /// extends of it nearest first, write settings of their own
    /// (REFERENCES-2.4): each as the nearest that writes it says, else as
    /// `read` does. None where they write none. `nodes` is the text.
    pub(in crate::compile) fn math_read_again(
        &self,
        els: &[NodeId],
        read: Option<&MathRead>,
        nodes: &[NodeId],
    ) -> Result<Option<MathRead>> {
        let d = self.dast;
        let writes = |name: &str| (els.iter()).find_map(|&el| d.attr_peek(el, name));
        let [format, split, functions, scientific, refs] = TEXT_READS.map(writes);
        if [format, split, functions, scientific, refs] == [None; 5] {
            return Ok(None);
        }
        let own = (self.math_read_over(els)?.and_then(|r| r.opts)).unwrap_or_default();
        let mut opts = read.and_then(|r| r.opts.clone()).unwrap_or_default();
        if format.is_some() {
            opts.latex = own.latex;
        }
        if split.is_some() {
            opts.no_split = own.no_split;
        }
        if functions.is_some() {
            opts.function_symbols = own.function_symbols;
        }
        if scientific.is_some() {
            opts.scientific = own.scientific;
        }
        if let Some(a) = refs {
            opts.ref_functions = self.references_listed(a, nodes);
        }
        Ok(Some(MathRead {
            opts: (!opts.is_default()).then_some(opts),
        }))
    }

    /// How a math list reads the text of its items (#2986): its literal
    /// `splitSymbols`, `functionSymbols` and `parseScientificNotation`,
    /// read; none when it writes none (or none literally). Each is as the
    /// nearest of `els` that writes it says: the list, what it is a copy
    /// of, and for a matrix's row or column, its matrix.
    pub(in crate::compile) fn list_read_opts(
        &self,
        els: &[NodeId],
    ) -> Option<crate::sym::ParseOpts> {
        let d = self.dast;
        let text = |name: &str| {
            // Each read, so none is told unread.
            let mut written = els.iter().filter_map(|&el| {
                // A list with no node (one a module's attribute made)
                // writes none.
                (el != NodeId::NONE).then(|| d.attr(el, name)).flatten()
            });
            let nearest = written.next();
            written.for_each(drop);
            nearest.and_then(|a| self.attr_text(a))
        };
        let opts = crate::sym::ParseOpts {
            no_split: text("splitSymbols").is_some_and(|s| s.trim().eq_ignore_ascii_case("false")),
            function_symbols: text("functionSymbols").map(|s| {
                s.split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|f| !f.is_empty())
                    .map(str::to_string)
                    .collect()
            }),
            scientific: text("parseScientificNotation")
                .is_some_and(|s| !s.trim().eq_ignore_ascii_case("false")),
            ..Default::default()
        };
        (!opts.is_default()).then_some(opts)
    }

    /// Whether answer `el` is hand graded (ADR 0098): `handGraded`, a
    /// literal flag; one written with a reference is read as not written,
    /// with an error at it (the planner's).
    pub(in crate::compile) fn hand_graded(&self, el: NodeId) -> Result<bool> {
        let Some(a) = self.dast.attr(el, "handGraded") else {
            return Ok(false);
        };
        match self.attr_text(a) {
            Some(text) => Ok(!matches!(
                text.trim().to_ascii_lowercase().as_str(),
                "false" | "none"
            )),
            None => Ok(false),
        }
    }

    /// Whether answer `el` colors each input by its own credit
    /// (`colorInputsSeparately`, ADR 0077): a literal flag, false
    /// without one; one written with a reference is read as not written,
    /// with an error at it (the planner's).
    pub(in crate::compile) fn color_inputs_separately(&self, el: NodeId) -> Result<bool> {
        let Some(a) = self.dast.attr(el, "colorInputsSeparately") else {
            return Ok(false);
        };
        let Some(text) = self.attr_text(a) else {
            return Ok(false);
        };
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "true" => Ok(true),
            "false" => Ok(false),
            other => Err(Error::Unsupported(format!(
                "<answer colorInputsSeparately=\"{other}\">: only true or false is modelled"
            ))),
        }
    }

    /// How many of answer `el`'s awards are credited (`numAwardsCredited`,
    /// 1 without one): a literal positive integer (ADR 0077), or 0 for one
    /// given by a reference.
    pub(in crate::compile) fn num_awards_credited(&self, el: NodeId) -> Result<u8> {
        let Some(a) = self.dast.attr(el, "numAwardsCredited") else {
            return Ok(1);
        };
        // Given by a reference: 0, the count the last submission took
        // (#3760).
        let Some(text) = self.attr_text(a) else {
            return Ok(0);
        };
        match text.trim().parse::<u8>() {
            Ok(n) if n >= 1 => Ok(n),
            _ => Err(Error::Unsupported(format!(
                "<answer numAwardsCredited=\"{}\">: only a literal positive integer is modelled",
                text.trim()
            ))),
        }
    }

    /// The `<text>` child that makes answer `e` (at `el`) a text answer
    /// without `type="text"`, as the current core infers one (ADR 0067):
    /// its one element child, a `<text>`, with no other content, and no
    /// `type` but `text`.
    pub(in crate::compile) fn answer_text_child(
        &self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
    ) -> Option<NodeId> {
        if self
            .written_answer_type(el)
            .is_some_and(|ty| ty != AnswerType::Text)
        {
            return None;
        }
        let kids: Vec<&Elem> = self
            .elem_children(t, e)
            .into_iter()
            .map(|k| &self.outlined(t).elems[k.index()])
            .filter(|k| k.written() != NodeId::NONE && !self.is_presentation_child(k.written()))
            .collect();
        // A `<text>`, or a list of texts (answer.text-list).
        let texts = |ty: ComponentType| {
            ty.plays(Role::TextValue) || ty.list_entry() == Some(crate::components::EntryKind::Text)
        };
        match kids[..] {
            [k] if texts(k.component_type) && self.content_nodes(el).is_empty() => {
                Some(k.written())
            }
            _ => None,
        }
    }

    /// The `<text>` outlining made for `el` in template `t`, and its type.
    pub(in crate::compile) fn text_element(
        &self,
        t: TemplateId,
        el: NodeId,
    ) -> Option<(ElemId, ComponentType)> {
        let elems = &self.outlined(t).elems;
        let k = elems
            .iter()
            .position(|x| x.written() == el && x.component_type.plays(Role::TextValue))?;
        Some((ElemId::from_index(k), elems[k].component_type))
    }

    pub(in crate::compile) fn award_form(
        &self,
        ar: &Arenas,
        t: TemplateId,
        a: ElemId,
    ) -> Result<AwardForm> {
        self.award_form_within(ar, t, a, 0)
    }

    /// An award's form, `depth` extends in.
    fn award_form_within(
        &self,
        ar: &Arenas,
        t: TemplateId,
        a: ElemId,
        depth: usize,
    ) -> Result<AwardForm> {
        let d = self.dast;
        let el = self.outlined(t).elems[a.index()].written();
        if d.attr(el, "feedback").is_some() {
            return Err(Error::Unsupported("<award feedback>".into()));
        }
        // `<award extend="$aw" credit="0.5"/>`: the content of the award it
        // names, an award beside it in the same scope, compared under its
        // own attributes, else that award's (ADR 0077).
        if d.attr(el, "extend").is_some() {
            let unsupported = |what: &str| Error::Unsupported(format!("<award extend> {what}"));
            let r = self.outlined(t).elems[a.index()]
                .extend
                .and_then(|p| self.plan_elem_target(ar, t, p))
                .filter(|&r| {
                    r != a
                        && self.outlined(t).elems[r.index()]
                            .component_type
                            .plays(Role::Award)
                })
                .ok_or_else(|| unsupported("of other than an award in the same scope"))?;
            if depth > 8 {
                return Err(unsupported("of a chain of more than 8 awards"));
            }
            let own_content =
                !self.elem_children(t, a).is_empty() || !self.content_nodes(el).is_empty();
            let base = self.award_form_within(ar, t, r, depth + 1)?;
            let mut based_on = vec![base.el];
            based_on.extend(base.based_on);
            if own_content {
                // A copy of an award holding a `<when>` alone, with
                // content of its own: the content is what it compares,
                // not the copied condition (COPIES-1.1, #3705).
                if base.when.is_none() || !base.nodes.is_empty() || base.boolean.is_some() {
                    return Err(unsupported("with content of its own"));
                }
                let own = self.written_award_form(t, a, el)?;
                if own.when.is_some() {
                    return Err(unsupported("with content of its own"));
                }
                return Ok(AwardForm { based_on, ..own });
            }
            return Ok(AwardForm {
                e: a,
                el,
                based_on,
                ..base
            });
        }
        self.written_award_form(t, a, el)
    }

    /// The form of award `a` (at `el`) from what is written in it.
    fn written_award_form(&self, t: TemplateId, a: ElemId, el: NodeId) -> Result<AwardForm> {
        let mut when: Option<(ElemId, NodeId)> = None;
        let mut superseded = Vec::new();
        // `<award><math>2 + $a</math></award>`: the math is the content;
        // `<award><text>yes</text></award>`, the text, for a text answer
        // (ADR 0067).
        let mut math_child = None;
        let mut boolean = None;
        // Any other element written as a value in it (ADR 0113): the
        // content is then its text, references and those elements.
        let mut values = Vec::new();
        for k in self.elem_children(t, a) {
            let ty = self.outlined(t).elems[k.index()].component_type;
            // A `<math>`.
            let math = matches!(ty.def().settle, Some(Settle::FromMathText(_)))
                || ty.plays(Role::TextValue);
            match ty {
                // Of several, the last is used: the award declares that
                // it reads one (REFERENCES-1.7).
                _ if ty.plays(Role::When) => {
                    if self.superseded(t, k) {
                        superseded.push(k);
                    } else {
                        when = Some((k, self.outlined(t).elems[k.index()].written()));
                    }
                }
                _ if ty.plays(Role::BooleanValue)
                    && boolean.is_none()
                    && math_child.is_none()
                    && when.is_none() =>
                {
                    boolean = Some(k)
                }
                _ if math && math_child.is_none() && when.is_none() => {
                    math_child = Some(self.outlined(t).elems[k.index()].written())
                }
                _ if when.is_none() && boolean.is_none() && self.is_answer_value_child(t, k) => {
                    values.push(self.outlined(t).elems[k.index()].written())
                }
                // A conditional is the value of the case shown (CHOICES-1.8,
                // #5218): in an award it holds no awards.
                _ if when.is_none()
                    && boolean.is_none()
                    && self.outlined(t).elems[k.index()].node != NodeId::NONE
                    && self.dast.str(self.outlined(t).elems[k.index()].node)
                        == "conditionalContent"
                    && self.inputs_inside(t, k).is_none_or(|i| i.is_empty()) =>
                {
                    values.push(self.outlined(t).elems[k.index()].written())
                }
                // A group with no attribute and no input in it is content,
                // as what it holds is (#3667).
                _ if when.is_none()
                    && ty.plays(Role::Group)
                    // Written plain, or a copy of a group (#3667).
                    && self
                        .dast
                        .attrs(self.outlined(t).elems[k.index()].written())
                        .all(|a| {
                            let name = self.dast.attr_name(a);
                            name.starts_with('_') || name.eq_ignore_ascii_case("copy")
                        })
                    && self.inputs_inside(t, k).is_none_or(|i| i.is_empty()) =>
                {
                    values.push(self.outlined(t).elems[k.index()].written())
                }
                // A `<collect>` with no `componentType` is content: its
                // own error is reported at it (#3668).
                _ if when.is_none()
                    && boolean.is_none()
                    && self.outlined(t).elems[k.index()].written() != NodeId::NONE
                    && self.dast.str(self.outlined(t).elems[k.index()].written()) == "collect" =>
                {
                    values.push(self.outlined(t).elems[k.index()].written())
                }
                // No part of it, as in an answer.
                _ if ty.tag() == "setup" => {}
                // One boxed as an error: the error is at it.
                _ if ty.plays(Role::Refused) => {
                    let of = self.outlined(t).elems[k.index()].written();
                    return Err(Error::BoxedReferent(self.dast.str(of).to_string()));
                }
                other => {
                    return Err(Error::Unsupported(format!(
                        "a <{}> inside an <award>",
                        other.tag()
                    )));
                }
            }
        }
        // Elements written as values, the math among them: the award's
        // own content, each element read as a reference to it. So is a
        // lone math or text beside text or references (`$x+<math>y</math>`,
        // #3666).
        let beside_text = !self.content_nodes(el).is_empty() && when.is_none();
        // A `<math>` made by `copy` or `extend`, holding nothing of its own,
        // is its value, read as a reference to it (#3668).
        let copied_math = math_child.is_some_and(|m| {
            self.content_nodes(m).is_empty()
                && self
                    .dast
                    .attrs(m)
                    .any(|a| crate::dast::is_extend_attr(self.dast.attr_name(a)))
        });
        // So is one holding elements (`<math>$$f(2) + 1</math>`), which its
        // text and references alone don't say (#5626).
        let held_math = math_child.is_some_and(|m| self.is_math_of_elements(m));
        if !values.is_empty()
            || copied_math
            || held_math
            || (beside_text && (math_child.is_some() || boolean.is_some()))
        {
            values.extend(math_child.take());
            // A boolean beside text is part of the condition its content
            // is (`not <boolean>false</boolean>`, #3666).
            if beside_text {
                values.extend(
                    boolean
                        .take()
                        .map(|k| self.outlined(t).elems[k.index()].written()),
                );
            }
            let d = self.dast;
            // The spaces between the pieces are kept, a text's content
            // (#3666); only those at either end are not.
            let mut nodes: Vec<NodeId> = d
                .children(el)
                .iter()
                .copied()
                .filter(|&n| match d.kind(n) {
                    NodeKind::Element => values.contains(&n),
                    _ => true,
                })
                .collect();
            while nodes.first().is_some_and(|&n| self.is_blank(n)) {
                nodes.remove(0);
            }
            while nodes.last().is_some_and(|&n| self.is_blank(n)) {
                nodes.pop();
            }
            return Ok(AwardForm {
                superseded: superseded.clone(),
                e: a,
                el,
                when: None,
                nodes,
                content_el: el,
                from_text: false,
                based_on: Vec::new(),
                boolean: None,
                when_beside: false,
            });
        }
        let content_el = math_child.unwrap_or(el);
        let from_text = math_child.is_some_and(|m| {
            self.elem_children(t, a).into_iter().any(|k| {
                let kid = &self.outlined(t).elems[k.index()];
                kid.written() == m && kid.component_type.plays(Role::TextValue)
            })
        });
        let nodes = match math_child {
            Some(m) if self.content_nodes(el).is_empty() => self.content_nodes(m),
            Some(_) => {
                return Err(Error::Unsupported(
                    "an <award> with both a <math> and text".into(),
                ));
            }
            None => self.content_nodes(el),
        };
        if boolean.is_some() {
            if math_child.is_some() || when.is_some() || !nodes.is_empty() {
                return Err(Error::Unsupported(
                    "an <award> with both a <boolean> and other content".into(),
                ));
            }
            return Ok(AwardForm {
                superseded: superseded.clone(),
                e: a,
                el,
                when,
                nodes,
                content_el,
                from_text,
                based_on: Vec::new(),
                boolean,
                when_beside: false,
            });
        }
        match (when, nodes.is_empty()) {
            // A `<when>` beside other content is content (#3667): the
            // answer compares the rest, or, beside several inputs, nothing.
            (Some(_), false) => Ok(AwardForm {
                superseded,
                e: a,
                el,
                when: None,
                nodes,
                content_el,
                from_text,
                based_on: Vec::new(),
                boolean: None,
                when_beside: true,
            }),
            // One with nothing in it, as a `<text>` or `<math>` in it with
            // nothing (#4488), is compared with the empty text or the blank.
            _ => Ok(AwardForm {
                superseded,
                e: a,
                el,
                when,
                nodes,
                content_el,
                from_text,
                based_on: Vec::new(),
                boolean: None,
                when_beside: false,
            }),
        }
    }

    /// What tells apart the values an answer records (ADR 0098): the
    /// element reference `p` names and the prop it reads, or, through an
    /// index, its path (#3679). None for a reference that names nothing,
    /// or a value that is a list, which no math holds.
    pub(in crate::compile) fn value_key(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ValueKey> {
        // A component with no value that shows its equation (a `<line>`) is
        // a response itself (TYPES-2.2, #4481).
        if let Some((at, x, _)) = self.object_read(ar, t, p) {
            return Some(ValueKey::Static(at, x, None));
        }
        match self.ref_value_kind(ar, t, p)? {
            ValueKind::Number
            | ValueKind::Math
            | ValueKind::Point
            | ValueKind::Boolean
            | ValueKind::Text => {}
            ValueKind::List => return None,
        }
        if let Some((at, x, prop)) = self.value_target(ar, t, p) {
            return Some(ValueKey::Static(at, x, prop));
        }
        self.path_key(ar, t, p, 0).map(ValueKey::Path)
    }

    /// [`value_key`](Self::value_key) of a value a `<considerAsResponses>`
    /// holds, where a list of maths, numbers or points is one too: one
    /// response holding the list, whatever its length as the document runs
    /// (answer.consider-as-responses). None for a list of texts or of
    /// booleans, which a math doesn't hold.
    pub(in crate::compile) fn considered_key(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ValueKey> {
        if self.ref_value_kind(ar, t, p) != Some(ValueKind::List) {
            return self.value_key(ar, t, p);
        }
        let Typed::Is(ty) = self.ref_type(ar, t, p) else {
            return None;
        };
        use crate::components::PropType;
        // Its items' type: a prop's (`vertices`), or a list tag's.
        let item = match ty {
            PropType::ListOf(item) => item,
            PropType::Is(ty) => ty.list_item_type()?,
            _ => return None,
        };
        if !matches!(
            PropType::Is(item).value_kind(),
            Some(ValueKind::Math | ValueKind::Number | ValueKind::Point)
        ) {
            return None;
        }
        self.path_key(ar, t, p, 0).map(ValueKey::Path)
    }

    /// The key of a list of texts or of booleans, which a response holds
    /// entry by entry; none for any other value.
    pub(in crate::compile) fn entries_key(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ValueKey> {
        self.lists_words(ar, t, p)
            .then(|| self.path_key(ar, t, p, 0).map(ValueKey::Path))?
    }

    /// Whether `p` names a list of texts or of booleans.
    pub(in crate::compile) fn lists_words(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        use crate::components::PropType;
        let Typed::Is(ty) = self.ref_type(ar, t, p) else {
            return false;
        };
        let item = match ty {
            PropType::ListOf(item) => Some(item),
            PropType::Is(ty) => ty.list_item_type(),
            _ => None,
        };
        item.is_some_and(|item| {
            matches!(
                PropType::Is(item).value_kind(),
                Some(ValueKind::Text | ValueKind::Boolean)
            )
        })
    }

    /// The path reference `p`, planned from template `t`, takes, as text
    /// that is the same for two references reaching the same component by
    /// the same path however written (ANSWERS-2.1, #3679): an index that
    /// reads a cell is the element it reads, `$mis[$holder.hk]` the same
    /// as `$mis[$hk]`; an index of several terms is its terms.
    fn path_key(&self, ar: &Arenas, t: TemplateId, p: RefId, depth: u32) -> Option<String> {
        use std::fmt::Write;
        let plan = &ar.refs[p.index()];
        if depth > 8 || plan.names_nothing() {
            return None;
        }
        let index = |ix: &IndexPlan| -> Option<String> {
            let mut s = String::new();
            for term in &ix.terms {
                match term {
                    IndexTerm::Const(k) => write!(s, "{k};").ok()?,
                    IndexTerm::Iter(h) => write!(s, "i{h};").ok()?,
                    IndexTerm::Holding(h) => write!(s, "{h:?};").ok()?,
                    IndexTerm::Cell(q, neg) => {
                        if *neg {
                            write!(s, "-").ok()?;
                        }
                        let q_plan = &ar.refs[q.index()];
                        match self.static_target(ar, t, *q) {
                            Some((qt, x)) => {
                                write!(s, "c{}.{}.{:?};", qt.index(), x.index(), q_plan.prop)
                                    .ok()?
                            }
                            None => {
                                write!(s, "({});", self.path_key(ar, t, *q, depth + 1)?).ok()?
                            }
                        }
                    }
                }
            }
            Some(s)
        };
        let mut s = format!("t{}", self.template_up(t, plan.hops).index());
        for step in &plan.steps {
            match step {
                Step::Elem(e) => write!(s, "/e{}", e.index()).ok()?,
                Step::Iter(ix) => write!(s, "/[{}]", index(ix)?).ok()?,
                Step::Item(c, ix) => write!(s, "/{c:?}[{}]", index(ix)?).ok()?,
                Step::Iface(c, names) => write!(s, "/{c:?}{names:?}").ok()?,
                Step::Named(map) => write!(s, "/n{map:?}").ok()?,
                Step::InOption(b) => write!(s, "/o{}", b.index()).ok()?,
                Step::Nothing => return None,
            }
        }
        write!(s, "/{:?}", plan.prop).ok()?;
        for entry in &plan.entries {
            write!(s, "/w{}[{}]", entry.width, index(&entry.index)?).ok()?;
        }
        Some(s)
    }

    /// The value reference `p` reads, as an answer records it (ADR 0098):
    /// the element it names, in its template, and the prop it reads; None
    /// with an index.
    pub(in crate::compile) fn value_target(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId, Option<RefProp>)> {
        let plan = &ar.refs[p.index()];
        // No index, into a list or a collection.
        if !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            || (plan.node != NodeId::NONE && self.dast.macro_has_index(plan.node))
        {
            return None;
        }
        let (at, x) = self.static_target(ar, t, p)?;
        Some((at, x, plan.prop))
    }

    /// The component with no value that shows its equation (a `<line>`) a
    /// bare reference `p`, planned from template `t`, names, with its type:
    /// a response of its own type, which holds its equation (TYPES-2.2,
    /// #4481).
    pub(in crate::compile) fn object_read(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId, ComponentType)> {
        let (at, x, prop) = self.value_target(ar, t, p)?;
        let ty = self.outlined(at).elems[x.index()].component_type;
        (prop.is_none() && ty.shows_equation()).then_some((at, x, ty))
    }

    /// The component response `r` of template `t` records, where it is one
    /// with no value ([`object_read`](Self::object_read)): the reference to
    /// it, and its type.
    pub(in crate::compile) fn object_response(
        &self,
        ar: &Arenas,
        t: TemplateId,
        r: ElemId,
    ) -> Option<(RefId, ComponentType)> {
        let &(p, _) = self
            .settled
            .value_responses
            .iter()
            .filter(|((at, _), _)| *at == t)
            .flat_map(|(_, made)| made.iter())
            .find(|&&(_, x)| x == r)?;
        Some((p, self.object_read(ar, t, p)?.2))
    }

    /// Value reference `p`, planned from template `t`, as a response
    /// reads it (#3680): at a `<conditionalContent>` each of whose cases
    /// holds one element, all of one type, the element its chosen case
    /// holds, through its interface (ADR 0076 §5), so the response is of
    /// that type; else `p` itself. With no else, its value, missing while
    /// no case is shown: read by its default prop, never the case whole.
    pub(in crate::compile) fn through_cases_of_ones(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> RefId {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return p;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return p;
        };
        let rt = self.template_up(t, plan.hops);
        let Some((cid, no_else)) = self.cases_of_ones(rt, x) else {
            return p;
        };
        let mut plan = plan.clone();
        plan.steps.push(Step::Iface(cid, Box::new([])));
        if no_else {
            let b = self.choice(cid).branches[0];
            let one = self.one_elem(b);
            let ty = one.map(|one| self.outlined(b).elems[one.index()].component_type);
            let Some((ty, sel)) = ty.and_then(|ty| Some((ty, ty.default_sel()?))) else {
                return p;
            };
            plan.prop = Some(RefProp::of(ty, sel));
        }
        ar.push_ref(plan)
    }

    /// Value reference `p`, planned from template `t`, as a
    /// `<considerAsResponses>` holds it: at an input with no value a
    /// reference gives (a `<parsons>`), what that input records at a
    /// submission, as written in the answer it does; else `p` itself.
    pub(in crate::compile) fn as_recorded(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> RefId {
        let plan = &ar.refs[p.index()];
        let (None, &[Step::Elem(x)]) = (&plan.prop, &plan.steps[..]) else {
            return p;
        };
        let ty = self.outlined(self.template_up(t, plan.hops)).elems[x.index()].component_type;
        let Some(prop) = (ty.recorded_prop()).and_then(|prop| RefProp::named(ty, prop)) else {
            return p;
        };
        if !plan.entries.is_empty() {
            return p;
        }
        let mut plan = plan.clone();
        plan.prop = Some(prop);
        ar.push_ref(plan)
    }

    /// The `<when>` composite `n` shows, in an award or an answer
    /// (answer.when-condition, #3667): a `<group>` with no attribute, or a
    /// `<conditionalContent>` whose condition is a literal `true` (or its
    /// one `<case>` so), holding nothing but that when (and blank text).
    /// Its when is then the award's condition, as one written there is.
    pub(in crate::compile) fn shown_when(&self, n: NodeId) -> Option<NodeId> {
        self.shown_when_of(n, false)
    }

    /// [`Self::shown_when`], a `name` allowed on the group: one a
    /// reference names (`<award>$g</award>`).
    pub(in crate::compile) fn named_group_shown_when(&self, n: NodeId) -> Option<NodeId> {
        self.shown_when_of(n, true)
    }

    /// The `<when>` group `p` names shows (`<group name="g"><when>…</when>
    /// </group>`, #3667), in the template the reference is planned in.
    pub(in crate::compile) fn group_shown_when(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ElemId> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.static_target(ar, t, p)?;
        if rt != t {
            return None;
        }
        let el = &self.outlined(rt).elems[x.index()];
        if !el.component_type.plays(Role::Group) || el.written() == NodeId::NONE {
            return None;
        }
        let w_el = self.named_group_shown_when(el.written())?;
        self.elem_children(rt, x)
            .into_iter()
            .find(|&k| self.outlined(rt).elems[k.index()].written() == w_el)
    }

    /// Award content `nodes` (of award `a`) that is one reference to a
    /// group showing a `<when>`: that when ([`Self::group_shown_when`]).
    pub(in crate::compile) fn content_group_when(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        a: ElemId,
        nodes: &[NodeId],
    ) -> Option<ElemId> {
        let d = self.dast;
        let mut kept = nodes.iter().copied().filter(|&n| !self.is_blank(n));
        let (Some(m), None) = (kept.next(), kept.next()) else {
            return None;
        };
        let scope = self.outlined(t).elems[a.index()].name_scope;
        let p = match d.kind(m) {
            NodeKind::Macro => self.plan_ref(ar, t, scope, m).ok()?,
            // A copy of a group (`<group copy="$h"/>`): the group it copies.
            NodeKind::Element if d.str(m) == "group" && d.attr_peek(m, "copy").is_some() => {
                let mac = self.single_macro(d.attr_peek(m, "copy")?)?;
                self.plan_ref(ar, t, scope, mac).ok()?
            }
            _ => return None,
        };
        self.group_shown_when(ar, t, p)
    }

    /// Reference `p` of template `t`, or, where it names a group that holds
    /// one component or one reference and nothing else, what that is, which
    /// the group stands for (LISTS-2.4): a response of an answer is that
    /// component's (#5411).
    pub(in crate::compile) fn through_groups_of_one(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Result<RefId> {
        let mut p = self.through_groups_of_a_ref(ar, t, p)?;
        loop {
            let plan = &ar.refs[p.index()];
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                return Ok(p);
            };
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return Ok(p);
            }
            let Some((rt, _)) = self.static_target(ar, t, p) else {
                return Ok(p);
            };
            let group = self.outlined(rt).elems[x.index()].component_type;
            let Some(k) = self.one_held(rt, x).filter(|_| group.plays(Role::Group)) else {
                return Ok(p);
            };
            let mut plan = plan.clone();
            *plan.steps.last_mut().expect("a step") = Step::Elem(k);
            p = ar.push_ref(plan);
        }
    }

    fn shown_when_of(&self, n: NodeId, named: bool) -> Option<NodeId> {
        let d = self.dast;
        if d.kind(n) != NodeKind::Element {
            return None;
        }
        let ty = ComponentType::from_tag(d.str(n))?;
        // Attributes the normalizer adds (`_madeBySugar`) aren't written.
        let written = |el: NodeId| {
            d.attrs(el)
                .filter(|&a| !d.attr_name(a).starts_with('_'))
                .count()
        };
        let literal_true = |el: NodeId| {
            written(el) == 1
                && d.attr_peek(el, "condition").is_some_and(|a| {
                    self.attr_text(a)
                        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
                })
        };
        let only = |el: NodeId| -> Option<NodeId> {
            let mut kids = d
                .children(el)
                .iter()
                .copied()
                .filter(|&c| !(d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty()))
                .filter(|&c| d.kind(c) != NodeKind::Other);
            match (kids.next(), kids.next()) {
                (Some(one), None) if d.kind(one) == NodeKind::Element => Some(one),
                _ => None,
            }
        };
        let plain = d
            .attrs(n)
            .all(|a| d.attr_name(a).starts_with('_') || (named && d.attr_name(a) == "name"));
        let inner = if ty.plays(Role::Group) && plain {
            only(n)?
        } else if d.str(n) == "conditionalContent" {
            let one = only(n)?;
            if d.str(one) == "case" && (literal_true(n) || literal_true(one)) {
                // The normalizer wraps a case's children in a group.
                let inner = only(one)?;
                if d.str(inner) == "group" && written(inner) == 0 {
                    only(inner)?
                } else {
                    inner
                }
            } else if literal_true(n) {
                one
            } else {
                return None;
            }
        } else {
            return None;
        };
        ComponentType::from_tag(d.str(inner))
            .is_some_and(|ty| ty.plays(Role::When))
            .then_some(inner)
    }

    /// Whether `n` is a `<group>`, with no attribute, holding awards and
    /// nothing else but blank text: in an answer, its awards are the
    /// answer's (#3709, #3668).
    pub(in crate::compile) fn is_group_of_awards(&self, n: NodeId) -> bool {
        let d = self.dast;
        if d.kind(n) != NodeKind::Element
            || !ComponentType::from_tag(d.str(n)).is_some_and(|ty| ty.plays(Role::Group))
            || d.attrs(n).next().is_some()
        {
            return false;
        }
        let mut awards = 0;
        for &c in d.children(n) {
            match d.kind(c) {
                NodeKind::Element
                    if ComponentType::from_tag(d.str(c))
                        .is_some_and(|ty| ty.plays(Role::Award)) =>
                {
                    awards += 1
                }
                NodeKind::Text if d.str(c).trim().is_empty() => {}
                NodeKind::Other => {}
                _ => return false,
            }
        }
        awards > 0
    }

    /// How many references a `<considerAsResponses>` (at `el`) holds.
    pub(in crate::compile) fn considered_count(&self, el: NodeId) -> usize {
        self.dast
            .children(el)
            .iter()
            .filter(|&&n| self.dast.kind(n) == NodeKind::Macro)
            .count()
    }

    /// The input a reference plan names (`$mi`, `$mi.value`), as (hops,
    /// element) and its type; None for anything else.
    /// The inputs written inside child `k` of an answer, in template `t`,
    /// where `k` is content or a group of several that holds them as
    /// written (ANSWERS-1.2): every input under it, in order, not into an
    /// answer in it. `None` for any other child, or one holding an award,
    /// which belongs to the answer itself.
    /// Whether what sits in child `k` of an answer, a conditional or a
    /// select or content holding one, has an input in a case, which only a
    /// `<when>` reaches (`$cc.i`). `None` where a case holds an award,
    /// which would be the answer's.
    pub(in crate::compile) fn inputs_in_cases(&self, t: TemplateId, k: ElemId) -> Option<bool> {
        self.inputs_in_cases_of(t, k, false)
    }

    fn inputs_in_cases_of(&self, t: TemplateId, k: ElemId, cased: bool) -> Option<bool> {
        let el = &self.outlined(t).elems[k.index()];
        let ty = el.component_type;
        if cased && (ty.plays(Role::Award) || ty.plays(Role::When)) {
            return None;
        }
        if ty.def().machinery == Some(Machinery::Answer) {
            return Some(false);
        }
        if ty.response().is_some() {
            return Some(cased && el.written() != NodeId::NONE);
        }
        let mut found = false;
        if let Body::Choice(cid) = el.body {
            for &b in &self.settled.choices[cid.index()].branches {
                for c in &self.outlined(b).children {
                    if let Child::Elem(c) = *c {
                        found |= self.inputs_in_cases_of(b, c, true)?;
                    }
                }
            }
            return Some(found);
        }
        for c in self.elem_children(t, k) {
            found |= self.inputs_in_cases_of(t, c, cased)?;
        }
        Some(found)
    }

    pub(in crate::compile) fn inputs_inside(
        &self,
        t: TemplateId,
        k: ElemId,
    ) -> Option<Vec<ElemId>> {
        use crate::components::types::TypeKind;
        let el = &self.outlined(t).elems[k.index()];
        let ty = el.component_type;
        // A `<repeat>`: its inputs are each iteration's, a response per
        // iteration (`iteration_responses`), none the answer's own.
        if matches!(el.body, Body::Repeat { .. }) && el.written() != NodeId::NONE {
            return Some(Vec::new());
        }
        // A conditional or a select: its inputs are its cases', each a
        // response of the `<when>` that names it.
        if matches!(el.body, Body::Choice(_)) && self.inputs_in_cases(t, k) == Some(true) {
            return Some(Vec::new());
        }
        let content = ty.typing().is_some_and(|x| x.kind == TypeKind::Content);
        let group = ty.type_decl() == crate::components::TypeDecl::ByElement
            && ty.structure_kind().is_some()
            && matches!(el.body, Body::Plain);
        if !(content || group) || ty.def().machinery == Some(Machinery::Answer) {
            return None;
        }
        let mut out = Vec::new();
        for c in self.elem_children(t, k) {
            let kid = &self.outlined(t).elems[c.index()];
            if kid.component_type.plays(Role::Award) {
                return None;
            }
            if kid.written() != NodeId::NONE && kid.component_type.response().is_some() {
                out.push(c);
            } else if let Some(more) = self.inputs_inside(t, c) {
                out.extend(more);
            }
        }
        Some(out)
    }

    /// The input reference `p`, planned from template `t`, names in an
    /// iteration of a `<repeat>` that is a child of answer `e` (`$r[1].mi`):
    /// the body template and the input there. None for any other.
    pub(in crate::compile) fn iteration_input(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let r = &ar.refs[p.index()];
        if r.hops != 0 || !r.prop.is_none_or(|p| p.is("value")) || !r.entries.is_empty() {
            return None;
        }
        let [.., Step::Elem(rep), Step::Iter(_), Step::Elem(x)] = r.steps[..] else {
            return None;
        };
        if !self.elem_children(t, e).contains(&rep) {
            return None;
        }
        let Body::Repeat { template: tb } = self.outlined(t).elems[rep.index()].body else {
            return None;
        };
        let input = self.outlined(tb).elems[x.index()].component_type;
        matches!(
            input.response(),
            Some(ResponseKind::Math(_) | ResponseKind::Boolean(_))
        )
        .then_some((tb, x))
    }

    /// The inputs of a `<repeat>` that is a child of answer `e` which
    /// reference `p` names, planned from template `t`, each with the body
    /// template it is in: the one in an iteration ([`Self::iteration_input`]),
    /// or, where `p` is the repeat whole (`$r`), each its iterations hold.
    /// Empty for any other, and where the repeat holds an input that isn't
    /// recorded one per iteration.
    pub(in crate::compile) fn iteration_inputs(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Vec<(TemplateId, ElemId)> {
        if let Some(one) = self.iteration_input(ar, t, e, p) {
            return vec![one];
        }
        let r = &ar.refs[p.index()];
        let &[.., Step::Elem(rep)] = &r.steps[..] else {
            return Vec::new();
        };
        if r.hops != 0
            || r.prop.is_some()
            || !r.entries.is_empty()
            || !self.elem_children(t, e).contains(&rep)
        {
            return Vec::new();
        }
        let Body::Repeat { template: tb } = self.outlined(t).elems[rep.index()].body else {
            return Vec::new();
        };
        let inputs: Vec<(ElemId, ComponentType)> = (self.outlined(tb).children.iter())
            .filter_map(|c| match *c {
                Child::Elem(x) => {
                    let ty = self.outlined(tb).elems[x.index()].component_type;
                    ty.is_input().then_some((x, ty))
                }
                _ => None,
            })
            .collect();
        let recorded = |ty: ComponentType| {
            matches!(
                ty.response(),
                Some(ResponseKind::Math(_) | ResponseKind::Boolean(_))
            )
        };
        if !inputs.iter().all(|&(_, ty)| recorded(ty)) {
            return Vec::new();
        }
        inputs.into_iter().map(|(x, _)| (tb, x)).collect()
    }

    /// The responses answer `e` of template `t` makes one per iteration of
    /// a `<repeat>` among its children, where they are all it records and
    /// each repeat's count is written (`for="1 2"`): by repeat, its count
    /// and its inputs' responses, each with whether it is a boolean's, in
    /// order (#3680). None where it records
    /// any other, or a count only the run knows.
    pub(in crate::compile) fn iteration_record(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<IterationRecord> {
        if !self.answer_responses_of(t, e).is_empty()
            || !self.value_responses_of(t, e).is_empty()
            || !self.considered_repeats_of(t, e).is_empty()
        {
            return None;
        }
        let mut out: IterationRecord = Vec::new();
        let mut total = 0;
        for (tb, x, r) in self.iteration_responses_of(t, e) {
            let boolean = matches!(
                self.outlined(tb).elems[x.index()].component_type.response(),
                Some(ResponseKind::Boolean(_))
            );
            let rep = self.elem_children(t, e).into_iter().find(
                |&k| matches!(self.outlined(t).elems[k.index()].body, Body::Repeat { template } if template == tb),
            )?;
            let n = usize::try_from(self.written_iterations(t, rep)?).ok()?;
            match out.iter_mut().find(|(x, _, _)| *x == rep) {
                Some((_, _, rs)) => rs.push((r, boolean)),
                None => out.push((rep, n, vec![(r, boolean)])),
            }
            total += n;
        }
        (!out.is_empty() && total < crate::limits::MAX_VEC_IN).then_some(out)
    }

    pub(in crate::compile) fn input_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<((u32, ElemId), ComponentType)> {
        self.input_named_of(ar, t, p, false)
    }

    /// The input a `forAnswer` reference names, as
    /// [`input_named`](Self::input_named), a choice input too: its
    /// response the text of the choice chosen (#4604), so the award
    /// reading it colors it (#2995, #3879).
    pub(in crate::compile) fn for_answer_input(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<((u32, ElemId), ComponentType)> {
        self.input_named_of(ar, t, p, true)
    }

    fn input_named_of(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
        choice: bool,
    ) -> Option<((u32, ElemId), ComponentType)> {
        let r = &ar.refs[p.index()];
        if !r.prop.is_none_or(|p| p.is("value")) {
            return None;
        }
        let (cur_t, x) = self.static_target(ar, t, p)?;
        let input_type = self.outlined(cur_t).elems[x.index()].component_type;
        match input_type.response() {
            Some(ResponseKind::Math(_) | ResponseKind::Boolean(_) | ResponseKind::Text(_)) => true,
            Some(ResponseKind::Index(_)) => choice,
            _ => false,
        }
        .then_some(((r.hops, x), input_type))
    }
}

/// An answer's responses one per iteration of its repeats
/// ([`SourceReader::iteration_record`]): by repeat, its count and its inputs'
/// responses, each with whether it is a boolean's.
pub(in crate::compile) type IterationRecord = Vec<(ElemId, usize, Vec<(ElemId, bool)>)>;
