//! `<answer>`: what it checks and against which response.
//!
//! The forms, as DoenetML sugars them:
//!
//! - `<answer response="$mi">x</answer>`: the response is the named
//!   input's expression; `x` is the correct expression.
//! - `<answer>x</answer>`: the answer owns an implicit `<mathInput>`,
//!   a synthetic child outlining makes.
//! - `<answer><mathInput name="mi"/>x</answer>`: the input child is the
//!   response.
//! - `<answer><award>x</award><award credit="0.5">y</award></answer>`:
//!   each award compares the submitted response with its content; the
//!   response is as above (an implicit input when nothing names one).
//! - `<answer><award><when>$mi = x</when></award></answer>`: each award
//!   holds when its condition does. A `$mi` naming an input stands for the
//!   answer's *submitted* copy of that input (a `response` component,
//!   one per input referenced, which outlining makes), so credit changes
//!   only on submit. No implicit input is made.
//!
//! In every form `credit` is what a submit earns: equality with `correct`,
//! or the most any award gives (`credit` × holds). Other content is
//! refused, never left blank.

use super::Planning;
use super::condition::{OnOff, as_subset};
use crate::compile::ir::MathRead;
use crate::compile::*;
use crate::components::parts::Wrapper;
use crate::components::prop::{
    answer, award, boolean, boolean_input, choice, choice_input, math_input, response, text_input,
    when,
};
use crate::limits::{MAX_CHOICES, MAX_VEC_IN};
use crate::order::Gather as _;

/// The text of the response at `one`, of kind `kind`, to `digits`.
fn shown_to_digits(
    wiring: &mut ElemWiring,
    one: Port,
    kind: Option<ValueKind>,
    digits: Port,
) -> Port {
    let not_given = wiring.hidden(Source::constant(crate::compile::NO_VALUE));
    let number = kind == Some(ValueKind::Number);
    let mut args = match number {
        true => vec![not_given, one],
        false => vec![one, wiring.hidden(Source::value_of(one, one))],
    };
    args.push(digits);
    args.extend([not_given; 5]);
    wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::MathText {
            latex: false,
            number,
            rounded: false,
            plain: number,
        }),
        args,
    ))
}

/// The most awards that may show feedback an answer joins the feedback of
/// (`Planning::answer_feedback`); past it, the answer shows none.
const MAX_FEEDBACK_AWARDS: usize = 40;

/// Planning, `<answer>`: its response, awards and credit. Reads the record and
/// what outlining settled, never another element's plan (ADR 0029).
impl<'a> Planning<'a> {
    /// What a bare reference to answer `e` reads as (#4016): its submitted
    /// response, a text, a boolean or a math by the answer's kind, as the
    /// type pass types its `submitted`; refused for an answer of several
    /// responses (`doenet-e0102`). A choice answer's submitted response is
    /// the place chosen, not its text: none, and `$a` stays a copy.
    pub(super) fn plan_answer_reads_as(&mut self, t: TemplateId, e: ElemId) {
        let el = self.rd.own_row(t, e).written();
        let children = self.rd.elem_children(t, e);
        let responses =
            self.rd.answer_responses_of(t, e).len() + self.rd.value_responses_of(t, e).len();
        let choice = children.iter().any(|&k| {
            let ty = self.rd.owned_row(t, e, k).component_type;
            matches!(ty.response(), Some(ResponseKind::Index(_)))
                || ty.plays(Role::ImplicitChoiceInput)
        });
        let reads_as = if let Some(ty) = self.rd.one_response_type(&self.ar, t, e) {
            // A point it records is held as one math, a tuple.
            Some(if ty.plays(Role::ListPoint) {
                Role::MathValue.ty()
            } else {
                ty
            })
        } else if matches!(self.rd.answer_is_text(t, e, el), Ok(true)) {
            Some(Role::TextValue.ty())
        } else if self.rd.answer_is_boolean(t, e, el) {
            Some(Role::BooleanValue.ty())
        } else if choice {
            None
        } else {
            Some(Role::MathValue.ty())
        };
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.reads_as = reads_as;
        plan.several_responses = responses > 1;
    }

    /// Whether the text response `r` submitted is something entered
    /// (ANSWERS-1.9): not empty, once `ever` submitted.
    fn text_entered(&mut self, wiring: &mut ElemWiring, r: ElemId, ever: Port) -> Port {
        let sub = wiring.hidden(Source::alias(Arg::Elem(
            r,
            response::Props::PORTS.submitted,
        )));
        let empty = self.ar.intern_literal(self.rd.dast, "");
        let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
        let blank = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: false,
                matching: crate::program::TextMatch::Answer,
                blanks: true,
            }),
            vec![sub, empty],
        ));
        let not_blank = wiring.hidden(Source::computed(OpSpec::Not, vec![blank]));
        wiring.hidden(Source::computed(OpSpec::Min, vec![not_blank, ever]))
    }

    /// Whether the value `p` that response `r` submitted is something
    /// entered (ANSWERS-1.9): a number that is one, a math not wholly
    /// blank, a list with an entry, a text not empty, any boolean.
    fn value_entered(
        &mut self,
        wiring: &mut ElemWiring,
        t: TemplateId,
        (p, r): (RefId, ElemId),
        (ever, hand): (Port, bool),
    ) -> Port {
        // A list held entry by entry: its entries joined.
        let listed = self.rd.entry_response(t, r).is_some();
        if !listed && self.rd.lists_words(&self.ar, t, p) {
            // One whose count is untold records nothing to tell by.
            return match self.splice(t, r, p) {
                super::lists::Splice::Entries(n) if n < crate::limits::MAX_VEC_IN => {
                    self.text_entered(wiring, r, ever)
                }
                _ => ever,
            };
        }
        let kind = if listed {
            Some(ValueKind::Text)
        } else {
            self.recorded_kind(t, p)
        };
        match kind {
            Some(ValueKind::Text) => self.text_entered(wiring, r, ever),
            Some(ValueKind::Number) => {
                let sub = Arg::Elem(r, response::Props::PORTS.submitted);
                let some = wiring.hidden(Source::op(OpSpec::Le, vec![sub, sub]));
                wiring.hidden(Source::computed_k(OpSpec::NanTo, some, 0.0))
            }
            Some(ValueKind::Math | ValueKind::Point) => {
                response_entered(wiring, r, (None, false), (ever, hand))
            }
            Some(ValueKind::List) => response_entered(wiring, r, (None, true), (ever, hand)),
            Some(ValueKind::Boolean) | None => ever,
        }
    }

    /// The digits answer `e` shows its responses to, as a port.
    fn answer_digits(&mut self, t: TemplateId, e: ElemId, wiring: &mut ElemWiring) -> Port {
        let display = RefDisplay::Spelled("(an answer)".into());
        let own = (self.ar).push_ref(RefPlan::made(0, vec![Step::Elem(e)], None, display));
        wiring.hidden(match self.response_digits(t, own) {
            Some(super::lists::Setting::Of(q)) => Source::reference(q),
            Some(super::lists::Setting::Written(v)) => Source::constant(v),
            None => Source::constant(10.0),
        })
    }

    /// The kind of response `r` where it shows to some digits: a math or a
    /// number.
    fn digits_kind(&self, t: TemplateId, r: ElemId) -> Option<ValueKind> {
        let input = (self.response_kinds.iter()).find(|k| (k.0, k.1) == (t, r));
        if let Some(&(_, _, kind)) = input {
            return matches!(kind, ResponseKind::Math(_)).then_some(ValueKind::Math);
        }
        let (_, e, _) = self.rd.enclosing_row(t, r)?;
        let &(p, _) = (self.rd.value_responses_of(t, e).iter()).find(|v| v.1 == r)?;
        self.recorded_kind(t, p)
            .filter(|k| matches!(k, ValueKind::Math | ValueKind::Number))
    }

    /// An answer's `currentResponses` and `submittedResponses` where its
    /// responses are one per iteration of repeats whose counts are written
    /// (`record`, [`iteration_record`](crate::compile::read::SourceReader::iteration_record)):
    /// each iteration's values joined, iteration by iteration, the
    /// submitted ones once it was submitted (`ever`), else the empty text
    /// (#3680).
    fn iteration_listed(
        &mut self,
        d: &crate::dast::Dast,
        wiring: &mut ElemWiring,
        record: &crate::compile::read::IterationRecord,
        (t, e): (TemplateId, ElemId),
        ever: Port,
    ) -> (Source, Source) {
        let mut live = Vec::new();
        let mut sent = Vec::new();
        let mut kinds = Vec::new();
        for (rep, _, responses) in record {
            if let Body::Repeat { template } = self.rd.own_row(t, *rep).body {
                kinds.extend(
                    (responses.iter()).map(|&(r, _)| ((*rep, r), self.digits_kind(template, r))),
                );
            }
        }
        let digits =
            (kinds.iter().any(|k| k.1.is_some())).then(|| self.answer_digits(t, e, wiring));
        for (rep, n, responses) in record {
            for k in 1..=*n {
                for &(r, boolean) in responses {
                    let kind = kinds.iter().find(|k| k.0 == (*rep, r)).and_then(|k| k.1);
                    for (port, into) in [
                        (response::Props::AT.response, &mut live),
                        (response::Props::AT.submitted, &mut sent),
                    ] {
                        let q = self.ar.push_ref(RefPlan::made(
                            0,
                            vec![
                                Step::Elem(*rep),
                                Step::Iter(IndexPlan {
                                    terms: vec![IndexTerm::Const(k as i64)],
                                }),
                                Step::Elem(r),
                            ],
                            Some(RefProp::of(
                                Role::Response.ty(),
                                crate::components::PropSel::At(
                                    crate::components::PropAt::Position(port),
                                ),
                            )),
                            RefDisplay::Spelled("(an iteration's response)".into()),
                        ));
                        let one = wiring.hidden(Source::reference(q));
                        // A boolean is `true` or `false` among them.
                        into.push(if boolean {
                            wiring.hidden(crate::components::values::join(vec![one], true))
                        } else if let Some(digits) = digits.filter(|_| kind.is_some()) {
                            shown_to_digits(wiring, one, kind, digits)
                        } else {
                            one
                        });
                    }
                }
            }
        }
        let current = crate::components::values::join(live, false);
        let sent = wiring.hidden(crate::components::values::join(sent, false));
        let empty = self.ar.intern_literal(d, "");
        let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
        let at = wiring.hidden(Source::computed_k(OpSpec::Add, ever, 1.0));
        (
            current,
            Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![at, empty, sent]),
        )
    }

    /// The kind of value reference `p` gives a response to record: a list
    /// where it names what gathers one (#3668).
    fn recorded_kind(&self, t: TemplateId, p: RefId) -> Option<ValueKind> {
        self.rd.ref_value_kind(&self.ar, t, p).or_else(|| {
            let r = &self.ar.refs[p.index()];
            let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
            (r.prop.is_none() && self.rd.own_row(rt, re).component_type.gathers())
                .then_some(ValueKind::List)
        })
    }

    /// An extend of an answer, or of what holds one, is named as its
    /// referent is, as are the responses in it: `$k` is the one response,
    /// a boolean's as `true` or `false` (ANSWERS-1.2, REFERENCES-1.9).
    pub(super) fn settle_extended_answers(&mut self, planned: &[(TemplateId, ElemId)]) {
        for &(t, e) in planned {
            let ty = self.rd.own_row(t, e).component_type;
            if !(ty.plays(Role::Response)
                || ty.def().machinery == Some(crate::components::Machinery::Answer))
            {
                continue;
            }
            let (mut at, mut left) = ((t, e), 16);
            while let Some(p) = self.rd.own_row(at.0, at.1).extend
                && self.rd.own_row(at.0, at.1).copy == crate::dast::CopyKind::Extend
                && let Some(next) = self.rd.static_target(&self.ar, at.0, p)
                && left > 0
            {
                (at, left) = (next, left - 1);
            }
            if at != (t, e) {
                let from = &self.tables[at.0.index()].plans[at.1.index()];
                let (reads_as, several) = (from.reads_as, from.several_responses);
                let plan = &mut self.tables[t.index()].plans[e.index()];
                plan.reads_as = plan.reads_as.or(reads_as);
                plan.several_responses |= several;
            }
        }
    }

    /// The error of answer copy `e` of template `t`, written inline, whose
    /// source has an input in a choice: a dropdown shows a choice as text,
    /// so it can't show the input (REFERENCES-1.11). Its choice input is
    /// planned as the source's, which is not inline, so the copy is.
    pub(super) fn inline_answer_copy_error(&self, t: TemplateId, e: ElemId) -> Option<Error> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let el = row.node;
        if el == NodeId::NONE
            || row.component_type.def().machinery != Some(crate::components::Machinery::Answer)
            || d.copy_kind(el).is_none()
            || d.attr_peek(el, "inline").is_none()
            || !self.rd.attr_flag(el, "inline")
        {
            return None;
        }
        let input = self.source_answer_input_in_choice(t, e)?;
        Some(Error::InputNotShown {
            input,
            tag: "choice".into(),
        })
    }

    /// The tag of an input written in a `<choice>` of what answer copy `e`
    /// of template `t` is made from, followed through copies: in its own
    /// choices or a choice input's.
    fn source_answer_input_in_choice(&self, t: TemplateId, e: ElemId) -> Option<String> {
        let d = self.rd.dast;
        let (mut t, mut p) = (t, self.rd.own_row(t, e).extend?);
        for _ in 0..32 {
            let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
            let row = self.rd.referent_row(rt, re);
            let n = row.node;
            if n != NodeId::NONE {
                let found =
                    std::iter::once(n)
                        .chain(d.children(n).iter().copied().filter(|&k| {
                            d.kind(k) == NodeKind::Element && d.str(k) == "choiceInput"
                        }))
                        .find_map(|k| super::ctx::input_in(d, k, "choice"));
                if let Some((_, tag)) = found {
                    return Some(tag);
                }
            }
            (t, p) = (rt, row.extend?);
        }
        None
    }

    /// An attribute the source of answer copy `e` writes and it doesn't
    /// ([`crate::dast::Dast::write_choice_repeats`] gives it those of a
    /// source it names by name).
    fn setting_not_copied(&self, t: TemplateId, e: ElemId) -> Option<String> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (copy, mut t, mut p) = (row.node, t, row.extend?);
        for _ in 0..32 {
            let lacks = |n: NodeId| {
                (d.attrs(n).map(|a| d.attr_name(a)))
                    .find(|&name| {
                        d.is_setting_copied(copy, name) && d.attr_peek(copy, name).is_none()
                    })
                    .map(str::to_string)
            };
            let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
                // Which iteration's is not told here: any of its name.
                let &[m] = d.attr_children(d.attr_peek(copy, "extend")?) else {
                    return None;
                };
                let name = d.strings.get(*d.macro_path(m).last()?).trim();
                return (d.elements())
                    .filter(|&n| d.str(n) == "answer" && d.written_name(n) == Some(name))
                    .find_map(lacks);
            };
            let source = self.rd.referent_row(rt, re);
            let n = source.node;
            if n != NodeId::NONE
                && let Some(name) = lacks(n)
            {
                return Some(name);
            }
            (t, p) = (rt, source.extend?);
        }
        None
    }

    pub(super) fn plan_answer(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let d = self.rd.dast;
        let Elem {
            node: el,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        // The answer a case holding none gives an extend or a copy of its
        // conditional is written nowhere, so nothing says what it checks.
        if el == NodeId::NONE {
            return Err(Error::Unsupported(
                "an <answer> made from a conditional, one of whose cases holds no answer".into(),
            ));
        }
        // An extend of an answer would be the same answer again (REFERENCES-1.9);
        // planned from its own children it was a second answer graded on
        // its own, with no diagnostic. Refused until it is the same one.
        // A copy is an answer of its own (ADR 0056): planned from its
        // referent's children, cloned, and its own.
        if d.copy_kind(el) == Some(crate::dast::CopyKind::Extend) {
            return Err(Error::Banned(
                "extend on an <answer>: reference its properties instead, as $a.creditAchieved"
                    .into(),
            ));
        }
        // A copy that writes an attribute deciding how it grades and no
        // content is its source's, written again (`dast/copied_answers.rs`),
        // or has its source's inputs and awards, cloned. One whose source has
        // neither is refused, not an answer with nothing to check.
        let content = (d.children(el).iter()).any(|&n| match d.kind(n) {
            NodeKind::Element => !self.rd.is_presentation_child(n),
            NodeKind::Macro => true,
            NodeKind::Text => !d.str(n).trim().is_empty(),
            NodeKind::Other => false,
        });
        let made = (self.rd.elem_children(t, e).into_iter()).any(|k| {
            let ty = self.rd.owned_row(t, e, k).component_type;
            ty.plays(Role::Award) || ty.response().is_some()
        });
        if d.copy_kind(el).is_some() && !content && !made {
            return Err(Error::Unsupported(
                "a copy of an <answer> that writes an attribute deciding how it grades: write the answer out"
                    .into(),
            ));
        }
        // Nor is one that lacks a setting its source writes, which a source
        // named by an index gives: it would grade otherwise than its source.
        if let Some(attr) = self.setting_not_copied(t, e) {
            return Err(Error::Unsupported(format!(
                "a copy of an <answer> named by an index, whose '{attr}' it doesn't write: write '{attr}' on the copy"
            )));
        }
        // A copy of an answer of `<choice>`s that writes choices of its
        // own would add them to the choice input it makes, which this core
        // doesn't do yet (#5386): refused. An input in one of its choices,
        // shown inline, is that error at the input too (REFERENCES-1.11).
        if d.copy_kind(el).is_some() && self.rd.answer_choices(el).is_some() {
            let refused = Error::Unsupported(
                "a copy of an <answer> that writes <choice>s of its own: write the answer out (#5386)"
                    .into(),
            );
            let source = (self.rd.own_row(t, e).extend)
                .and_then(|p| self.rd.static_target(&self.ar, t, p))
                .map(|(rt, re)| self.rd.referent_row(rt, re).node)
                .filter(|&n| n != NodeId::NONE);
            let inline = match d.attr_peek(el, "inline") {
                Some(_) => self.rd.attr_flag(el, "inline"),
                None => source.is_some_and(|n| self.rd.attr_flag(n, "inline")),
            };
            return Err(
                match inline
                    .then(|| super::ctx::input_in(d, el, "choice"))
                    .flatten()
                {
                    Some((mark, input)) => Error::Several(vec![
                        refused,
                        Error::AtNode {
                            mark,
                            error: Box::new(Error::InputNotShown {
                                input,
                                tag: "choice".into(),
                            }),
                        },
                    ]),
                    None => refused,
                },
            );
        }
        // `<choice>`s are sugar for a choice input only as an answer's
        // content alone (ADR 0088); beside other content they are refused,
        // not read as the booleans a bare reference to one is (#3979).
        if self.rd.answer_choices(el).is_none()
            && d.children(el)
                .iter()
                .any(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "choice")
        {
            return Err(Error::Unsupported(
                "<choice>s beside other content in an <answer>".into(),
            ));
        }
        // The input it makes for itself, which no name reaches, is
        // reported at the answer (DIAGNOSTICS-1.3, #4246).
        let makes_input = self.rd.elem_children(t, e).into_iter().any(|k| {
            let row = self.rd.owned_row(t, e, k);
            row.written() == NodeId::NONE
                && matches!(
                    row.component_type.def().needs,
                    Some(crate::components::Needs::Label)
                )
        });
        if makes_input {
            let naming = self
                .ar
                .answer_naming
                .get_or_insert_with(|| crate::compile::stages::lint::AnswerNaming::of(d));
            if let Some(found) = crate::compile::stages::lint::answer_input(d, el, naming) {
                self.ar.report(found);
            }
        }
        let text_answer = self.rd.answer_is_text(t, e, el)?;
        for (code, message, args) in self.rd.answer_type_diagnostics(t, e, el) {
            self.ar
                .warn_at_attr_with(el, "type", code, &message, args.into_iter().gathered());
            // A type that names no type is an error at it, and the input or
            // content decides (DIAGNOSTICS-2.8, #5234).
            if code == "doenet-w0078"
                && let Some(w) = (self.ar.warnings.iter_mut())
                    .rev()
                    .find(|w| w.code == code && w.node == Some(el))
            {
                w.kind = crate::diagnostics::Kind::Error;
            }
        }
        let credited = self.rd.num_awards_credited(el)?;
        let text_child = self.rd.answer_text_child(t, e, el);
        let boolean_answer = !text_answer && self.rd.answer_is_boolean(t, e, el);
        let mut inputs = Vec::new();
        let mut awards = Vec::new();
        // One left with nothing has its warning, at what was left out.
        let mut boxed_awards = self.rd.dast.leaves_out_of(el);
        // Whether a child is boxed for a tag inside it that is no component.
        let mut lost_tag = false;
        let mut considered = Vec::new();
        // The synthetic children outlining made are planned below.
        for k in self.rd.elem_children(t, e) {
            let node = self.rd.owned_row(t, e, k).written();
            // A `<label>` is the answer's, and the input it makes shows it
            // (ADR 0077); a `<shortDescription>` the same.
            if node == NodeId::NONE || self.rd.is_presentation_child(node) {
                continue;
            }
            // Else it would earn nothing, and say nothing (#3709).
            if self.rd.dast.unread_award_in(node) {
                return Err(Error::Unsupported(format!(
                    "an <award> in this <{}> in an <answer>",
                    self.rd.dast.str(node)
                )));
            }
            match self.rd.owned_row(t, e, k).component_type {
                ty if ty.response().is_some() => inputs.push(k),
                // An award made with `extend` or `copyWithState` is an
                // error at it, boxed in its place (ANSWERS-2.2); the
                // answer plans its other awards.
                ty if ty.plays(Role::Award) => match self.made_by_reference(node, "answer") {
                    Some(error) => {
                        self.box_in_place(t, k, error);
                        boxed_awards = true;
                    }
                    // One reading its own answer is an error at the
                    // reference, boxed in its place (#3682).
                    None => match self.reads_own_answer(el, node) {
                        Some((m, error)) => {
                            self.ar.error_at(m, &error);
                            let quiet = Error::BoxedReferent(self.rd.dast.macro_display(m));
                            self.box_in_place(t, k, quiet);
                            boxed_awards = true;
                        }
                        None => awards.push(k),
                    },
                },
                // The values it records beside its inputs (ADR 0098).
                ty if ty.plays(Role::ConsiderAsResponses) => considered.push(k),
                // An input recording a value at a submission: its response
                // a value response, planned with the others (#5244).
                ty if ty.records_on_submit() => {}
                // A child boxed as an error (an unknown tag, NAMES-1.1): the
                // error is at it, as at an award boxed for how it is made.
                ty if ty.plays(Role::Refused) => {
                    boxed_awards = true;
                    lost_tag = true;
                }
                // The text a text answer compares with (ADR 0067).
                _ if text_child == Some(self.rd.owned_row(t, e, k).written()) => {}
                // The boolean a boolean answer compares with (ADR 0077).
                ty if boolean_answer && ty.plays(Role::BooleanValue) => {}
                // Content, or a group, holding inputs: its inputs the
                // answer's (ANSWERS-1.2).
                // Content written as a value (ADR 0113).
                _ if self.rd.is_answer_value_child(t, k) => {}
                other => match self.rd.inputs_inside(t, k) {
                    Some(inside) => inputs.extend(inside),
                    None => {
                        return Err(Error::Unsupported(format!(
                            "a <{}> inside an <answer>",
                            other.tag()
                        )));
                    }
                },
            }
        }
        // A group or a repeat of values alone is what an answer compares;
        // one it doesn't read as that would be shown, with nothing to type
        // in: the answer given away (ANSWERS-1.3).
        if inputs.is_empty()
            && awards.is_empty()
            && !boxed_awards
            && let Some(tag) = self.values_it_would_show(t, e)
        {
            return Err(Error::Unsupported(format!(
                "a <{tag}> of this content as what an <answer> compares: write a <math>, <text> or <list>"
            )));
        }
        self.warn_answer_label(t, e, el, &inputs);
        let text_nodes = self.rd.answer_content(t, e, el);
        // One left with nothing to check can earn nothing for what the
        // author wrote: it is no scored item (#4818).
        if lost_tag
            && awards.is_empty()
            && text_child.is_none()
            && text_nodes.iter().all(|&n| self.rd.is_blank(n))
        {
            self.ar.unscored.push(el);
        }
        let refuse_considered = |considered: &[ElemId]| {
            if considered.is_empty() {
                Ok(())
            } else {
                Err(Error::Unsupported(
                    "a <considerAsResponses> in an <answer> with no <award> with a <when>".into(),
                ))
            }
        };
        // An input in a conditional's case is one only a `<when>` reads:
        // content beside it is compared with none, not with an input the
        // answer adds, which the reader would type into instead.
        let in_cases = inputs.is_empty()
            && (self.rd.elem_children(t, e).into_iter())
                .any(|k| self.rd.inputs_in_cases(t, k) == Some(true));
        if in_cases {
            let content = text_nodes.iter().filter(|&&n| !self.rd.is_blank(n));
            let read = (content.copied()).all(|n| self.rd.is_when_node(n))
                && awards
                    .iter()
                    .all(|&a| (self.rd.award_form(&self.ar, t, a)).is_ok_and(|f| f.when.is_some()));
            if !read || self.rd.hand_graded(el)? {
                return Err(Error::Unsupported(
                    "an <answer> whose <conditionalContent> or <select> holds its input, with \
                     anything but a <when> to check it"
                        .into(),
                ));
            }
        }
        // The choice input its `<choice>`s are sugar for, which outlining
        // made and the answer plans (ADR 0088).
        if let Some(ci) = self.rd.elem_children(t, e).into_iter().find(|&k| {
            let row = self.rd.owned_row(t, e, k);
            row.written() == NodeId::NONE && row.component_type.plays(Role::ImplicitChoiceInput)
        }) {
            refuse_considered(&considered)?;
            self.plan_implicit_choice_input(t, ci)?;
            self.plan_written_responses(t, e, &mut Vec::new());
            self.plan_considered(t, e, &[], &[])?;
            return self.plan_choice_answer(t, e, el, ci);
        }
        // A choice input: the submitted index earns its choice's credit.
        let mut whens_read_choice = false;
        if let [ci] = inputs.as_slice()
            && matches!(
                self.rd.owned_row(t, e, *ci).component_type.response(),
                Some(ResponseKind::Index(_))
            )
        {
            // Awards each decided by a `<when>`, which reads the choice
            // input as the text of the choice chosen (#4604), credit as
            // any answer's whens do (#3754).
            if !text_nodes.is_empty() {
                return Err(Error::Unsupported(
                    "an <answer> with a <choiceInput> and content of its own".into(),
                ));
            }
            // One with content and no `<when>` can't earn credit: an error
            // at it, and the answer records what is chosen all the same
            // (ANSWERS-1.3).
            let has_awards = !awards.is_empty();
            for a in std::mem::take(&mut awards) {
                match self.rd.award_form(&self.ar, t, a) {
                    Ok(f) if f.when.is_none() => {
                        let error = Error::Unsupported(
                            "the content of an <award> of an <answer> with a <choiceInput>: compare the choice input's value in a <when>"
                                .into(),
                        );
                        self.box_in_place(t, a, error);
                        boxed_awards = true;
                    }
                    _ => awards.push(a),
                }
            }
            if !has_awards {
                // What a `<parsons>` in it records, beside its choice.
                self.plan_written_responses(t, e, &mut Vec::new());
                self.plan_considered(t, e, &[], &[])?;
                return self.plan_choice_answer(t, e, el, *ci);
            }
            whens_read_choice = true;
        }
        // So one with no input, whose awards are all conditions: outlining
        // makes it none (`Outliner::conditions_alone`).
        let conditions_alone = inputs.is_empty()
            && !self.rd.elem_children(t, e).into_iter().any(|k| {
                let row = self.rd.owned_row(t, e, k);
                row.written() == NodeId::NONE
                    && (row.component_type.plays(Role::ImplicitTextInput)
                        || row.component_type.plays(Role::ImplicitBooleanInput))
            });
        // Then only its whens compare: it is no text or boolean answer.
        let whens_read = whens_read_choice || in_cases || conditions_alone;
        let text_answer = text_answer && !whens_read;
        let boolean_answer = boolean_answer && !whens_read;
        // A math answer's content beside a `<considerAsResponses>`, with
        // no award, is compared with the input it adds, or with none
        // beside a `forAnswer` input (ANSWERS-1.3, #3667); a hand-graded
        // one records what it considers as responses (ADR 0098).
        if text_answer || boolean_answer {
            refuse_considered(&considered)?;
        }
        // With several inputs, an award with content is compared with none
        // of them (ANSWERS-1.3): only `<when>`s read them, as a math
        // answer's do, whatever their type.
        let several = inputs.len() >= 2;
        // Content beside a `forAnswer` input is compared with the input the
        // answer adds, of its content's type (ANSWERS-1.3, #3667).
        if (text_answer || boolean_answer)
            && inputs.is_empty()
            && considered.is_empty()
            && !self.rd.for_answer(t, e).is_empty()
        {
            let added = if text_answer {
                "textInput"
            } else {
                "booleanInput"
            };
            for &a in &awards {
                if let Ok(form) = self.rd.award_form(&self.ar, t, a)
                    && form.when.is_none()
                {
                    self.warn_for_answer_content_of(form.el, true, false, added);
                }
            }
            let is_when = |k: ElemId| {
                let row = self.rd.owned_row(t, e, k);
                row.component_type.plays(Role::When)
            };
            let kids = self.rd.elem_children(t, e);
            let typed = kids.iter().any(|&k| {
                let node = self.rd.owned_row(t, e, k).written();
                node != NodeId::NONE && !self.rd.is_presentation_child(node)
            });
            let content = typed || text_nodes.iter().any(|&n| !self.rd.is_blank(n));
            if awards.is_empty()
                && !boxed_awards
                && content
                && !kids.into_iter().any(is_when)
                && !text_nodes.iter().any(|&n| self.rd.is_when_node(n))
            {
                self.warn_for_answer_content_of(el, true, true, added);
            }
        }
        // What is typed in an input its cases hold must be a response of it
        // (ANSWERS-1.2): of one nothing here reads, `held_inputs` made one
        // where the cases hold one input alike.
        if awards.is_empty()
            && !boxed_awards
            && self.rd.dast.a_case_holds_input(el)
            && self.rd.responses_in_order(&self.ar, t, e).is_empty()
            && self.rd.iteration_responses_of(t, e).next().is_none()
            && (self.rd.answer_content(t, e, el).iter()).all(|&n| self.rd.is_blank(n))
        {
            return Err(Error::Unsupported(
                "an <answer> whose cases hold an input that nothing in it reads".into(),
            ));
        }
        if self.holds_nothing(t, e, el)? {
            // Or the reference that would say whether a person grades it.
            let by_hand = self.hand_graded_by_reference(el);
            return Err(by_hand.unwrap_or_else(|| Error::UnsupportedFor {
                reason: "nothingToCheck",
                message: "an <answer> with nothing to check".into(),
            }));
        }
        if text_answer && !several {
            let forms: Vec<_> = awards
                .iter()
                .filter_map(|&a| self.rd.award_form(&self.ar, t, a).ok())
                .collect();
            self.warn_award_type_mix(t, e, el, scope, &inputs, &forms);
            return self.plan_text_answer(t, e, el, text_child, &inputs, &awards);
        }
        if boolean_answer && !several {
            return self.plan_boolean_answer(t, e, el, &inputs, &awards, credited);
        }
        // How its math is read (ADR 0098), refused here when not a literal.
        self.rd.answer_math_read(el)?;
        // A `<textInput>` beside other inputs is read only by `<when>`s,
        // which compare its submitted text (VALUES-1.4): an award with
        // content compares the answer's math response.
        let whens_only = !awards.is_empty()
            && awards.iter().all(|&a| {
                self.rd
                    .award_form(&self.ar, t, a)
                    .is_ok_and(|f| f.when.is_some())
            });
        if !whens_only
            && !several
            && inputs.iter().any(|&k| {
                matches!(
                    self.rd.owned_row(t, e, k).component_type.response(),
                    Some(ResponseKind::Text(_))
                )
            })
        {
            return Err(Error::Unsupported(
                "a <textInput> in an <answer> that is not type=\"text\"".into(),
            ));
        }
        // A `<when>` that is all of an answer's content, with no award, is
        // its condition, as an award's is (answer.when-condition, #3667).
        let lone_when = self
            .rd
            .lone_when(t, e, &text_nodes)
            .filter(|_| awards.is_empty());
        let text_nodes = if lone_when.is_some() {
            Vec::new()
        } else {
            text_nodes
        };
        // Content beside several inputs is compared with none of them: a
        // warning at the answer, and it earns nothing (ANSWERS-1.3).
        let own_ignored = several
            && !text_nodes.is_empty()
            && !text_nodes.iter().any(|&n| self.rd.is_when_node(n));
        if own_ignored {
            self.warn_several_inputs(el, inputs.len(), true);
        }
        let text_nodes = if several { Vec::new() } else { text_nodes };
        if !text_nodes.is_empty() && !awards.is_empty() {
            return Err(Error::Unsupported(
                "an <answer> with both content and <award> children".into(),
            ));
        }
        // One with nothing to check records what is typed in its input, if it
        // has one, and earns nothing, as the current core draws it (#2928),
        // graded by hand (ADR 0098) or not.
        let nothing = text_nodes.is_empty() && awards.is_empty() && lone_when.is_none();
        let mut forms = Vec::with_capacity(awards.len());
        for &a in &awards {
            forms.push(self.rd.award_form(&self.ar, t, a)?);
        }
        // A `<when>` beside other content is content, compared with none
        // of several inputs (#3667); beside one, what it compares is not
        // modelled.
        if !several && forms.iter().any(|f| f.when_beside) {
            return Err(Error::Unsupported(
                "an <award> with both a <when> and content".into(),
            ));
        }
        let plain = self.one_plain_input(t, e, &inputs);
        let full = self.awards_giving_all(t, el, &forms, plain);
        let mut never = Vec::new();
        if several {
            for form in forms.iter().filter(|f| f.when.is_none()) {
                // One reference to what holds a `<when>` (an iteration of
                // a repeat of whens) is a condition, not content; one to a
                // `<when>` or a `<boolean>` is its value, content.
                let condition = match form
                    .nodes
                    .iter()
                    .copied()
                    .filter(|&n| !self.rd.is_blank(n))
                    .collect::<Vec<_>>()[..]
                {
                    [m] if d.kind(m) == crate::dast::NodeKind::Macro => {
                        match self.rd.plan_ref(&mut self.ar, t, scope, m) {
                            Ok(p) => {
                                let boolean = self.rd.ref_value_kind(&self.ar, t, p)
                                    == Some(crate::compile::read::ValueKind::Boolean);
                                let value =
                                    self.rd
                                        .static_target(&self.ar, t, p)
                                        .is_some_and(|(rt, x)| {
                                            let ty = self.rd.referent_row(rt, x).component_type;
                                            ty.plays(Role::When) || ty.plays(Role::BooleanValue)
                                        });
                                (boolean && !value)
                                    || self.rd.group_shown_when(&self.ar, t, p).is_some()
                            }
                            Err(_) => false,
                        }
                    }
                    _ => false,
                };
                // Or a copy of a group showing a `<when>` (#3667).
                let condition = condition
                    || self
                        .rd
                        .content_group_when(&mut self.ar, t, form.e, &form.nodes)
                        .is_some();
                if !condition {
                    self.warn_several_inputs(form.el, inputs.len(), false);
                    never.push(form.e);
                }
            }
        } else {
            never = self.warn_award_type_mix(t, e, el, scope, &inputs, &forms);
            self.warn_list_with_one_value((t, e, el), scope, &inputs, &forms, &text_nodes, &full);
        }
        // Content beside an input written elsewhere with `forAnswer` is
        // compared with an input of the answer's own, not that one,
        // which only a `<when>` reaches (ANSWERS-1.3): a warning at it.
        // With a `<considerAsResponses>`, an answer with a `forAnswer` input
        // adds no input, and its content is compared with none.
        let compared_with_none =
            inputs.is_empty() && !self.rd.for_answer(t, e).is_empty() && !considered.is_empty();
        if inputs.is_empty() && !self.rd.for_answer(t, e).is_empty() {
            let added = !compared_with_none;
            for form in forms.iter().filter(|f| f.when.is_none()) {
                self.warn_for_answer_content(form.el, added, false);
                if compared_with_none {
                    never.push(form.e);
                }
            }
            if !text_nodes.is_empty() && !text_nodes.iter().any(|&n| self.rd.is_when_node(n)) {
                self.warn_for_answer_content(el, added, true);
            }
        }
        // One whose every condition is boxed for reading the answer has no
        // input either: outlining makes it none (`conditions_alone`).
        // Nor has one whose input is another, or that holds nothing.
        // A choice input whose awards are all boxed is one only a `<when>`
        // reads: it is recorded as a response below, and earns nothing.
        let nothing_beside_input = nothing
            && !whens_read_choice
            && (!inputs.is_empty()
                || (self.rd.elem_children(t, e).into_iter()).any(|k| {
                    let row = self.rd.owned_row(t, e, k);
                    row.written() == NodeId::NONE && row.component_type.plays(Role::ImplicitInput)
                }));
        // An award comparing an expression needs a response to compare; one
        // naming a group of a `<when>` is a condition (#5091).
        let compared = |f: &AwardForm| {
            f.when.is_none()
                && self
                    .rd
                    .content_group_when(&mut self.ar, t, f.e, &f.nodes)
                    .is_none()
        };
        let needs_input = !several
            && (nothing_beside_input || !text_nodes.is_empty() || forms.iter().any(compared));

        let ports = answer::Props::PORTS;
        let mut wiring = ElemWiring::of(self.rd.own_row(t, e).component_type);
        let response_attr = d.attr(el, "response");
        // Its `forAnswer` inputs (ADR 0094), a response each, first.
        let mut responses: Vec<((u32, ElemId), ElemId)> = Vec::new();
        for &(key, p) in self.rd.for_answer(t, e) {
            let Some((_, input_type)) = self.rd.for_answer_input(&self.ar, t, p) else {
                continue;
            };
            let r = self.outlined_response(t, e, key)?;
            self.plan_response(t, r, p, input_type);
            responses.push((key, r));
        }
        let mut made_input = false;
        // Whether its own response is a list input's.
        let mut own_list = false;
        // Content beside a `forAnswer` input, with a `<considerAsResponses>`
        // and no input added, is compared with no input (ANSWERS-1.3).
        let mut response = match (needs_input, response_attr, inputs.as_slice()) {
            (true, None, []) if compared_with_none => Source::absent(),
            (true, Some(a), []) => self.rd.plan_value(
                &mut self.ar,
                t,
                scope,
                "response",
                d.attr_children(a),
                Some("expr"),
            )?,
            (true, Some(_), _) => {
                return Err(Error::Unsupported(
                    "an <answer> with both response= and an input child".into(),
                ));
            }
            (true, None, [mi]) => {
                // The expression the input declares its response
                // (`response: Math(expr)`): a mathInput's, a fractionInput's.
                let Some(ResponseKind::Math(expr)) =
                    self.rd.owned_row(t, e, *mi).component_type.response()
                else {
                    return Err(Error::Unsupported(
                        "an <answer> comparing a <booleanInput>: <answer type=\"boolean\">".into(),
                    ));
                };
                let live = Arg::Elem(*mi, Port::table(expr));
                own_list = self.rd.is_list_input(&self.ar, t, *mi);
                if own_list {
                    empty_list_if_missing(live)
                } else {
                    Source::alias(live)
                }
            }
            // Beside an input whose value is a set or a diagram, which only
            // a `<when>` compares: not with an input added beside it.
            (true, None, [])
                if let Some(ty) = (self.rd.elem_children(t, e).into_iter())
                    .map(|k| self.rd.owned_row(t, e, k).component_type)
                    .find(|ty| ty.is_shown_input() && !ty.is_input()) =>
            {
                let tag = ty.tag();
                return Err(Error::Unsupported(format!(
                    "content compared with a <{tag}>: compare the input's value in a <when>"
                )));
            }
            (true, None, []) => {
                made_input = true;
                // The input takes a list where what it is compared with is
                // one (ANSWERS-1.8).
                // Each read where it is written: an award's, in a copy of
                // the answer, is what its source names.
                let contents: Vec<(ElemId, Vec<NodeId>)> =
                    std::iter::once((scope, text_nodes.clone()))
                        .chain(
                            (forms.iter())
                                .filter(|f| f.when.is_none() && f.content_el == f.el)
                                .map(|f| (self.rd.own_row(t, f.e).name_scope, f.nodes.clone())),
                        )
                        .collect();
                if contents
                    .iter()
                    .any(|(scope, nodes)| self.content_is_list(t, *scope, nodes))
                {
                    self.ar.list_answers.push(el);
                }
                let mi = self.plan_implicit_input(t, e)?;
                Source::alias(Arg::Elem(mi, math_input::Props::PORTS.expr))
            }
            (true, None, _) => {
                return Err(Error::Unsupported(
                    "an <answer> with several input children".into(),
                ));
            }
            (false, Some(_), _) => {
                return Err(Error::Unsupported(
                    "response= on an <answer> whose awards have a <when>".into(),
                ));
            }
            // Set from the first referenced input below.
            (false, None, _) => Source::absent(),
        };
        // The variable of the subset of the reals it is compared with.
        let mut subset = None;
        // Whether its content is no math that can be read, equal to nothing.
        let mut unread = false;
        let correct = if text_nodes.is_empty() {
            Source::absent()
        } else if let Some((k, branches)) = self.lone_conditional(t, e, &text_nodes) {
            // The content of the case shown (CHOICES-1.8, #5218): the math
            // of each case, the shown one's picked, missing while none
            // holds.
            let ty = self.rd.own_row(t, k).component_type;
            let choice = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(k)],
                RefProp::named(ty, "choice"),
                RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
            ));
            let pick = wiring.hidden(Source::op(
                OpSpec::Add,
                vec![Arg::Ref(choice, Sel::Whole), Arg::Const(1.0)],
            ));
            let mut args = vec![
                pick,
                wiring.hidden(Source::constant(crate::program::MISSING)),
            ];
            for nodes in &branches {
                self.warn_dangling(el, nodes);
                let id = self.answer_math(t, scope, &[el], nodes)?;
                args.push(wiring.hidden(Source::sym_expr(id, Post::None)));
            }
            let n = crate::limits::byte(args.len() - 1);
            Source::vector(VecOp::Choose { n }, args)
        } else {
            // An operator written with nothing on one side (`x^`) is
            // likely a typo: a warning at the answer (#3700,
            // DIAGNOSTICS-2.2).
            self.warn_dangling(el, &text_nodes);
            match self.answer_math_read_at(t, scope, &[el], &text_nodes, el)? {
                Some(id) => {
                    subset = self.math_subset_variable(t, id);
                    Source::sym_expr(id, Post::None)
                }
                None => {
                    unread = true;
                    Source::constant(crate::program::MISSING)
                }
            }
        };
        let mut submitted = Source::Leaf(Leaf::given_math(None));
        let weight = wiring.held_weight(self.plan_weight(t, e, el)?);

        if forms.is_empty() && lone_when.is_none() && !whens_read_choice {
            self.plan_written_responses(t, e, &mut responses);
            self.plan_iteration_responses(t, e);
            self.plan_considered(t, e, &considered, &responses)?;
            let scope = self.rd.own_row(t, e).name_scope;
            let compare = self.compare_attrs(t, scope, &[el])?;
            let compare = self.with_operands(t, scope, compare, &mut wiring)?;
            let one_input = made_input || inputs.len() == 1;
            // A subset of the reals is compared as the set it is (#5542).
            let (given, right) = match subset {
                Some(v) => (
                    as_subset(&mut wiring, Arg::Own(ports.submitted), v),
                    as_subset(&mut wiring, Arg::Own(ports.correct), v),
                ),
                None => (ports.submitted, ports.correct),
            };
            let sides = [Arg::Own(given), Arg::Own(right)];
            let compared =
                self.content_compared((t, scope, e), &text_nodes, compare, &mut wiring, sides)?;
            let props = self.answer_props(
                t,
                e,
                el,
                &mut wiring,
                Formed {
                    response,
                    correct,
                    submitted,
                    credit: if nothing || unread || never.contains(&e) {
                        Source::constant(0.0)
                    } else {
                        compared
                    },
                    weight,
                    kind: Kind::Math { list: own_list },
                    entered_by: Vec::new(),
                    despite_blank: None,
                    own: true,
                },
                one_input,
            )?;
            wiring.set_public_sources(props);
            self.keep_given(t, e, &wiring);
            self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
            return Ok(());
        }

        // Awards. Inputs the whens reference get a `response` child each.
        let mut reads = Vec::with_capacity(forms.len());
        let awards: Vec<ElemId> = forms.iter().map(|f| f.e).collect();
        for (j, form) in forms.iter().enumerate() {
            // Content of another type than the input, or compared with
            // none of several, can never earn credit (ANSWERS-1.3).
            reads.push(self.plan_award(
                t,
                e,
                el,
                form,
                (never.contains(&form.e), several),
                &mut responses,
                (&awards, j, credited),
                &full,
            )?);
        }
        // The inputs written in it its awards read none of, a response
        // each too, after those (ANSWERS-1.2).
        let read = responses.len();
        self.plan_written_responses(t, e, &mut responses);
        let apart = self.rd.color_inputs_separately(el)?;
        if let Some(a) = self.rd.dast.attr_peek(el, "colorInputsSeparately")
            && self.rd.attr_text(a).is_none()
        {
            let attr = "colorInputsSeparately".into();
            (self.ar).error_at(el, &Error::AttributeWrittenAsReference { attr });
        }
        // Its one input, a fraction input made a response to hold its boxes'
        // credits, is its response all the same (#5821).
        let read = match responses[..] {
            [(_, r)] if apart && read == 0 && self.digits_kind(t, r) == Some(ValueKind::Math) => 1,
            _ => read,
        };
        self.plan_iteration_responses(t, e);
        // The values it records (ADR 0098), after its inputs.
        let records_values = !self.rd.value_responses_of(t, e).is_empty();
        self.plan_considered(t, e, &considered, &responses)?;
        if apart {
            self.plan_input_credits(t, (e, el), &awards, &reads, &responses, credited)?;
        }
        let best = match lone_when {
            Some((w, w_el)) => {
                let compare = self.compare_attrs(t, w, &[w_el, el])?;
                self.plan_when(t, w, w_el, compare)?;
                wiring.hidden(Source::alias(Arg::Elem(w, when::Props::PORTS.met)))
            }
            None => credited_awards(&mut wiring, &awards, credited),
        };
        let despite_blank = if lone_when.is_none() {
            self.credit_despite_blank(&mut wiring, t, e, el, &awards, credited)?
        } else {
            None
        };
        // The answer's own response is its first math or boolean one: a
        // text response is its input's alone.
        let first = responses.iter().take(read).find(|&&(_, r)| {
            !self.tables[t.index()].plans[r.index()].props.is_empty()
                && !matches!(
                    self.tables[t.index()].plans[r.index()].props
                        [response::Props::PORTS.submitted.index()],
                    Source::Leaf(Leaf::GivenText(_))
                )
        });
        // Its one math input, which no award reads (`credit="$m1 != 5"`
        // beside `<when>true</when>`), is still its response, so nothing
        // entered earns nothing (ANSWERS-1.9, #3759).
        let mut own_input = false;
        let mut kind = Kind::Math { list: false };
        if !needs_input
            && read > 0
            && let Some(&(_, r)) = first
        {
            response = Source::alias(Arg::Elem(r, response::Props::PORTS.response));
            submitted = Source::alias(Arg::Elem(r, response::Props::PORTS.submitted));
            own_list = self.list_responses.contains(&(t, r));
        } else if !needs_input
            && let Some((input, r)) = self.rd.one_outside_input(t, e)
            && !matches!(input, ResponseKind::Index(_))
        {
            // The one input it reads, elsewhere, a text or through a tag's
            // `extend`: its response (ANSWERS-1.2).
            response = Source::alias(Arg::Elem(r, response::Props::PORTS.response));
            submitted = Source::alias(Arg::Elem(r, response::Props::PORTS.submitted));
            own_list = self.list_responses.contains(&(t, r));
            kind = match input {
                ResponseKind::Text(_) => Kind::Text,
                ResponseKind::Boolean(_) => Kind::Other,
                _ => kind,
            };
        } else if !needs_input && let Some((p, r)) = self.rd.one_value_response(t, e) {
            // The one value it records is its response (ANSWERS-1.2).
            response = Source::alias(Arg::Elem(r, response::Props::PORTS.response));
            submitted = Source::alias(Arg::Elem(r, response::Props::PORTS.submitted));
            kind = match self.rd.ref_value_kind(&self.ar, t, p) {
                Some(ValueKind::Text) => Kind::Text,
                Some(ValueKind::Number | ValueKind::Boolean) => Kind::Other,
                _ => kind,
            };
        } else if !needs_input
            && responses.is_empty()
            && !records_values
            && let [mi] = inputs.as_slice()
            && let Some(ResponseKind::Math(expr)) =
                self.rd.owned_row(t, e, *mi).component_type.response()
        {
            let live = Arg::Elem(*mi, Port::table(expr));
            own_list = self.rd.is_list_input(&self.ar, t, *mi);
            response = if own_list {
                empty_list_if_missing(live)
            } else {
                Source::alias(live)
            };
            own_input = true;
        } else if !needs_input && responses.is_empty() && !records_values {
            // It records nothing: a blank, as what is submitted is.
            response = Source::Leaf(Leaf::given_math(None));
        }
        let one_input = made_input || inputs.len() == 1;
        let props = self.answer_props(
            t,
            e,
            el,
            &mut wiring,
            Formed {
                response,
                correct,
                submitted,
                credit: Source::own(best),
                weight,
                kind: match kind {
                    Kind::Math { .. } => Kind::Math { list: own_list },
                    kind => kind,
                },
                despite_blank,
                entered_by: responses.iter().map(|&(_, r)| r).collect(),
                own: needs_input || own_input,
            },
            one_input,
        )?;
        wiring.set_public_sources(props);
        self.keep_given(t, e, &wiring);
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        Ok(())
    }

    /// An answer's props from what its form planned (`formed`): its
    /// submissions counted, and what section-wide check work reads of it
    /// (ADR 0097). `justSubmitted` is essential: its submit sets it, and a
    /// tick changing what its credit depends on clears it
    /// (`Document::clear_just_submitted`); its check work is the nearest
    /// enclosing container's while that one suppresses its answers'
    /// buttons, else its input's when it has `one_input` child; and its
    /// attempts left are that container's then, else its own
    /// `maxNumAttempts` less its submissions.
    #[allow(clippy::too_many_arguments)]
    /// The error of an `<award>` or a `<choice>` at `node` made with
    /// `extend` or `copyWithState`, inside an `<owner>`: it records that
    /// one's submissions, so only `copy` writes it again (ANSWERS-2.2).
    /// None for one written or copied.
    pub(super) fn made_by_reference(&self, node: NodeId, owner: &str) -> Option<Error> {
        award_or_choice_by_reference(self.rd.dast, node, owner)
    }

    /// A warning at `at` when its content `nodes` writes an operator with
    /// nothing on one side (`cells-missing-operand`), as a math's text
    /// is (#3509, #3700).
    fn warn_dangling(&mut self, at: NodeId, nodes: &[NodeId]) {
        use crate::compile::ir::expr::{Token, dangling_operator, tokenize};
        let d = self.rd.dast;
        let mut toks = Vec::new();
        let mut text = String::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    if tokenize(d.str(n), &mut toks).is_err() {
                        return;
                    }
                    text.push_str(d.str(n));
                }
                NodeKind::Element | NodeKind::Macro => {
                    toks.push(Token::Ident("x".into()));
                    text.push('…');
                }
                _ => {}
            }
        }
        if dangling_operator(&toks) {
            self.warn_of_blank(at, &text);
        }
    }

    /// The warning at `at` that math `text` has an operator with nothing on
    /// one side.
    fn warn_of_blank(&mut self, at: NodeId, text: &str) {
        self.ar.warn_with(
            at,
            crate::compile::ir::expr::MISSING_OPERAND,
            &crate::compile::ir::expr::missing_operand(text),
            [("text", text.trim().to_string())].into(),
        );
    }

    /// The first reference in award `award` (written in answer `answer`)
    /// to that answer itself (#3682), with its error: reading the
    /// answer's current responses is a cycle (`doenet-e0005`), since the
    /// award decides the answer they are read from; anything else of it
    /// (the answer, its submitted record) is refused, since a submission
    /// writes that record from the award.
    fn reads_own_answer(&self, answer: NodeId, award: NodeId) -> Option<(NodeId, Error)> {
        let d = self.rd.dast;
        let name = d
            .attr_peek(answer, "name")
            .map(|a| {
                d.attr_children(a)
                    .iter()
                    .filter(|&&n| d.kind(n) == NodeKind::Text)
                    .map(|&n| d.str(n))
                    .collect::<String>()
            })
            .filter(|n| !n.trim().is_empty())?;
        let mut todo = vec![award];
        while let Some(n) = todo.pop() {
            match d.kind(n) {
                NodeKind::Macro => {
                    let path = d.macro_path(n);
                    // The answer bare, or its record; any other name after
                    // it is that name's own error (a name by position).
                    let second = path.get(1).map(|&p| d.strings.get(p).to_ascii_lowercase());
                    let record = match second.as_deref() {
                        None => Some(false),
                        Some("currentresponse" | "currentresponses") => Some(true),
                        Some("submittedresponse" | "submittedresponses") => Some(false),
                        Some(_) => None,
                    };
                    if path
                        .first()
                        .is_some_and(|&p| d.strings.get(p) == name.trim())
                        && let Some(current) = record
                    {
                        let display = d.macro_display(n);
                        let error = if current {
                            Error::CycleAt {
                                label: display,
                                marks: vec![n],
                                boxes: Vec::new(),
                            }
                        } else {
                            Error::Banned(format!(
                                "'${display}' is read by an award of that answer, whose credit its submission records: an award reads the answer's inputs, not the answer"
                            ))
                        };
                        return Some((n, error));
                    }
                }
                NodeKind::Element => {
                    todo.extend(d.children(n).iter().copied());
                    for a in d.attrs(n) {
                        todo.extend(d.attr_children(a).iter().copied());
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Whether one of answer `e`'s inputs has the reader's focus, as the
    /// current core's `focused`: its inputs (its children, made or
    /// written, and those inside its content, `inputs_inside`), each one's own
    /// `focused` (`focusChanged`); false with none.
    fn answer_focused(&mut self, t: TemplateId, e: ElemId, wiring: &mut ElemWiring) -> Source {
        let mut inputs = Vec::new();
        for k in self.rd.elem_children(t, e) {
            let row = self.rd.owned_row(t, e, k);
            // Written, or made by the answer (`<answer>x</answer>`).
            if row.component_type.response().is_some() {
                inputs.push(k);
            } else if let Some(more) = self.rd.inputs_inside(t, k) {
                inputs.extend(more);
            }
        }
        let mut focused: Option<Port> = None;
        for k in inputs {
            let ty = self.rd.owned_row(t, e, k).component_type;
            let Some(pi) = ty.prop_index("focused") else {
                continue;
            };
            let one = wiring.hidden(Source::alias(Arg::Elem(k, Port::table(pi))));
            focused = Some(match focused {
                None => one,
                Some(before) => wiring.hidden(Source::computed(OpSpec::Max, vec![before, one])),
            });
        }
        focused.map_or(Source::constant(0.0), Source::own)
    }

    /// The factors `creditByAttempt` gives the credit (#3760), and
    /// whether any is below 1: a literal list of numbers; none without
    /// it, or where a reference gives it, an error at it (DIAGNOSTICS-2.8).
    fn credit_factors(&mut self, el: NodeId) -> Result<Vec<f64>> {
        let d = self.rd.dast;
        let Some(a) = d.attr(el, "creditByAttempt") else {
            return Ok(Vec::new());
        };
        let Some(text) = self.rd.attr_text(a) else {
            let attr = d.attr_name(a).to_string();
            (self.ar).error_at(el, &Error::AttributeWrittenAsReference { attr });
            return Ok(Vec::new());
        };
        let factors: Vec<f64> = text
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|w| !w.is_empty())
            .map(|w| w.parse::<f64>().unwrap_or(f64::NAN).clamp(0.0, 1.0))
            .collect();
        if factors.len() >= crate::limits::MAX_VEC_IN {
            return Err(Error::Unsupported(format!(
                "'creditByAttempt' of more than {} factors",
                crate::limits::MAX_VEC_IN - 1
            )));
        }
        Ok(factors)
    }

    /// The factor of `factors` at the count of incorrect submissions own
    /// port `count` holds: its entry there, the last entry past the list;
    /// 1 with none.
    fn credit_factor(factors: &[f64], count: Port, wiring: &mut ElemWiring) -> Port {
        match factors[..] {
            [] => wiring.hidden(Source::constant(1.0)),
            [one] => wiring.hidden(Source::constant(one)),
            _ => {
                let last = (factors.len() - 1) as f64;
                let at = wiring.hidden(Source::op(
                    OpSpec::Min,
                    vec![Arg::Own(count), Arg::Const(last)],
                ));
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, at, 1.0));
                let mut args = vec![pick];
                args.extend(factors.iter().map(|&f| wiring.hidden(Source::constant(f))));
                wiring.hidden(Source::computed(
                    OpSpec::Vec(VecOp::Choose {
                        n: byte(factors.len()),
                    }),
                    args,
                ))
            }
        }
    }

    /// The named givens an answer's wiring holds in hidden ports (its
    /// capped literal `maxNumAttempts`), for saved state to name them by
    /// (#3786).
    fn keep_given(&mut self, t: TemplateId, e: ElemId, wiring: &ElemWiring) {
        if !wiring.given().is_empty() {
            self.planned
                .given
                .entry((t, e))
                .or_default()
                .extend(wiring.given().iter().map(|(&k, &v)| (k, v)));
        }
    }

    /// The `maxNumAttempts` of the nearest container around answer `e` of
    /// template `t` that writes one, which passes to an answer with none
    /// of its own (ANSWERS-1.4, #3221); None when none does. Whatever type
    /// has no such prop reports the attribute itself.
    pub(super) fn passed_max_attempts(&mut self, t: TemplateId, e: ElemId) -> Option<Source> {
        const NAME: &str = "maxNumAttempts";
        let ((mut t, mut e), placed) = self.sits(t, e);
        let mut hops = 0u32;
        loop {
            let (at, ae, row) = self.rd.enclosing_row(t, e)?;
            hops += u32::from(at != t);
            (t, e) = (at, ae);
            if self.setting_node(t, e, NAME).is_none() {
                continue;
            }
            let Some(prop) = RefProp::named(row.component_type, NAME) else {
                continue;
            };
            let plan = RefPlan {
                then: None,
                hops,
                steps: vec![Step::Elem(ae)],
                prop: Some(prop),
                entries: Vec::new(),
                display: RefDisplay::Spelled(
                    format!(
                        "(the {NAME} of the enclosing <{}>)",
                        row.component_type.tag()
                    )
                    .into(),
                ),
                node: NodeId::NONE,
            };
            let p = self.ar.push_ref(plan);
            self.keep_placed(p, placed);
            return Some(Source::reference(p));
        }
    }

    /// Where element `e` of template `t` sits, for what its containers set:
    /// itself, or the clone planned from it ([`super::Placing`]), and whether it is
    /// that.
    pub(super) fn sits(&self, t: TemplateId, e: ElemId) -> ((TemplateId, ElemId), bool) {
        match &self.placing {
            Some(placing) if placing.original == (t, e) => (placing.clone, true),
            _ => ((t, e), false),
        }
    }

    /// Reference `p` names a container of the clone, where `placed`.
    pub(super) fn keep_placed(&mut self, p: RefId, placed: bool) {
        if let Some(placing) = self.placing.as_mut().filter(|_| placed) {
            placing.refs.push(p);
        }
    }

    /// The node of the nearest tag that writes attribute `name`, from
    /// answer `e` of template `t` itself up through its containers
    /// (INHERITANCE-1.5): what a copied container's source writes is the
    /// container's (INHERITANCE-1.7).
    pub(super) fn nearest_setting(&self, t: TemplateId, e: ElemId, name: &str) -> Option<NodeId> {
        let own = self.setting_node(t, e, name);
        let ((mut t, mut e), _) = self.sits(t, e);
        own.or_else(|| {
            loop {
                if let Some(node) = self.setting_node(t, e, name) {
                    return Some(node);
                }
                let (at, ae, _) = self.rd.enclosing_row(t, e)?;
                if at != t
                    && let Some(case) = self.rd.case_writing(t, name)
                {
                    return Some(case);
                }
                (t, e) = (at, ae);
            }
        })
    }

    /// The `lang` of the document element `e` of template `t` is or is in:
    /// the nearest one that writes any (document.language), and whether that
    /// is a document in another.
    pub(super) fn document_lang(&self, t: TemplateId, e: ElemId) -> Option<(bool, String)> {
        let ((mut t, mut e), _) = self.sits(t, e);
        loop {
            let row = self.rd.own_row(t, e);
            if row.component_type.plays(Role::Root)
                && let Some(node) = self.setting_node(t, e, "lang")
                && let Some(lang) = (self.rd.dast.attr(node, "lang"))
                    .and_then(|a| self.rd.attr_text(a))
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
            {
                return Some((self.rd.enclosing_row(t, e).is_some(), lang));
            }
            let (at, ae, _) = self.rd.enclosing_row(t, e)?;
            (t, e) = (at, ae);
        }
    }

    /// Which of the host's words are in the language of the document element
    /// `e` of template `t` is in ([`crate::Words::at`]).
    fn words_place(&self, t: TemplateId, e: ElemId) -> u16 {
        let words = &self.host.words;
        if !words.has_nested() {
            return 0;
        }
        (self.document_lang(t, e))
            .filter(|(nested, _)| *nested)
            .map_or(0, |(_, lang)| words.place_of(&lang))
    }

    /// The host's words in the language of the document element `e` of
    /// template `t` is in (document.language).
    pub(super) fn words_at(&self, t: TemplateId, e: ElemId) -> &crate::Words {
        self.host.words.at(self.words_place(t, e))
    }

    /// Has the instructions of element `e` of template `t` that make words
    /// make them in the language of the document it is in, where that is a
    /// document in another (#5574).
    pub(super) fn words_in_its_language(&mut self, t: TemplateId, e: ElemId) {
        let place = self.words_place(t, e);
        if place == 0 {
            return;
        }
        for source in &mut self.tables[t.index()].plans[e.index()].props {
            if let Source::Flow(Flow::Op(op, _)) = source {
                **op = op.in_language(place);
            }
        }
    }

    /// The node that writes attribute `name` of element `e` of template
    /// `t`: its own, else its source's, through what it extends or copies.
    pub(super) fn setting_node(&self, t: TemplateId, e: ElemId, name: &str) -> Option<NodeId> {
        if let Some(node) = self.own_setting_node(t, e, name) {
            return Some(node);
        }
        let (mut t, mut from) = (t, self.rd.own_row(t, e).extend);
        for _ in 0..32 {
            let p = from?;
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return None;
            }
            let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
            if let Some(node) = self.own_setting_node(rt, re, name) {
                return Some(node);
            }
            (t, from) = (rt, self.rd.referent_row(rt, re).extend);
        }
        None
    }

    /// The node that writes attribute `name` of element `e` of template `t`
    /// where that is its own, or, for a copy a container's copy made of an
    /// extend, the extend's (`Settled::copied_extends`).
    pub(super) fn own_setting_node(&self, t: TemplateId, e: ElemId, name: &str) -> Option<NodeId> {
        let d = self.rd.dast;
        let mut at = (t, e);
        for _ in 0..32 {
            let node = self.rd.referent_row(at.0, at.1).attr_node(d, name);
            if node != NodeId::NONE && d.attr(node, name).is_some() {
                return Some(node);
            }
            at = self.rd.copied_extend(at)?;
        }
        None
    }

    /// [`Self::setting_on_copy`] of the copy of answer `e` of template `t`
    /// being planned. None for the answer itself.
    fn setting_of_copy(&mut self, t: TemplateId, e: ElemId, name: &str) -> Option<Source> {
        let ((ct, ce), placed) = self.sits(t, e);
        let source = (placed).then(|| self.setting_on_copy(ct, ce, name))??;
        if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = &source {
            self.keep_placed(*p, true);
        }
        Some(source)
    }

    /// The `submitLabel` of a copy of answer `e` of template `t`, text, as
    /// written nearest it.
    fn label_of_copy(&mut self, t: TemplateId, e: ElemId) -> Option<Source> {
        let ((ct, ce), placed) = self.sits(t, e);
        let node = (placed).then(|| self.setting_node(ct, ce, "submitLabel"))??;
        let d = self.rd.dast;
        let text = self.rd.attr_text(d.attr(node, "submitLabel")?);
        if text.is_none() && Some(node) == self.own_setting_node(ct, ce, "submitLabel") {
            let attr = "submitLabel".into();
            self.ar
                .error_at(node, &Error::AttributeWrittenAsReference { attr });
        }
        Some(Source::Leaf(Leaf::GivenText(Some(
            self.ar.intern_literal(d, &text?),
        ))))
    }

    fn answer_props(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        wiring: &mut ElemWiring,
        formed: Formed,
        one_input: bool,
    ) -> Result<answer::Props<Source>> {
        let d = self.rd.dast;
        let ports = answer::Props::PORTS;
        let num_responses =
            self.count_with_iterations(t, e, self.response_count(t, e), None, wiring);
        let num_responses = self.count_collected(t, e, num_responses, wiring);
        let scope = self.rd.own_row(t, e).name_scope;
        let max = match d.attr(el, "maxNumAttempts") {
            Some(a) => self.rd.plan_number_attr(&mut self.ar, t, scope, el, a)?,
            None => None,
        };
        // Where the document may write it, a literal, or no limit when not
        // written, is held in a hidden port, which saved state names by the
        // attribute, so a write to it is kept through a reload (#3786), and
        // stored rounded (#3678). Else a literal under the host's cap is
        // held so.
        // With none of its own, the nearest container's that writes one
        // (ANSWERS-1.4, #3221); a write to the answer's is stored in a
        // given of its own, read over the container's.
        let passed = match max {
            None => self.passed_max_attempts(t, e),
            Some(_) => None,
        };
        let max = if let Some(passed) = passed {
            if d.mentions_part("maxNumAttempts") {
                let id = GivenId::Attr(Attr::declared("maxNumAttempts", u8::MAX), 0);
                let own = wiring.hidden_wire(Wire::given(id, f64::NAN));
                let own = wiring.hidden(Source::computed(OpSpec::Round, vec![own]));
                let passed = wiring.hidden(passed);
                Some(Source::computed(OpSpec::NanTo, vec![own, passed]))
            } else {
                Some(passed)
            }
        } else if d.mentions_part("maxNumAttempts") {
            Some(crate::components::containers::check_work::stored_max(
                wiring, max,
            ))
        } else {
            match max {
                Some(Source::Leaf(Leaf::Given(v, _))) if self.host.max_num_attempts.is_some() => {
                    let id = GivenId::Attr(Attr::declared("maxNumAttempts", u8::MAX), 0);
                    Some(Source::own(wiring.hidden_wire(Wire::given(id, v))))
                }
                max => max,
            }
        };
        // Under the host's cap (#2498).
        let max = crate::components::containers::check_work::capped_max(
            wiring,
            max,
            self.host.max_num_attempts,
        );
        // Whether it was ever submitted.
        let ever = wiring.hidden(Source::op(
            OpSpec::Lt,
            vec![Arg::Const(0.0), Arg::Own(ports.numSubmissions)],
        ));
        // The nearest container whose check work it may be under.
        // With several responses, each one's value joined (row 100): the
        // live ones, and the submitted ones once it was submitted, else the
        // empty text, as the current core's empty list shows.
        let listed = {
            let made = self.rd.responses_in_order(&self.ar, t, e);
            if let Some(record) = self.rd.iteration_record(t, e) {
                self.iteration_listed(d, wiring, &record, (t, e), ever)
            } else if made.len() > 1 && made.len() < crate::limits::MAX_VEC_IN {
                // A number or a math to the digits the answer asks.
                let kinds: Vec<(ElemId, Option<ValueKind>)> =
                    made.iter().map(|&r| (r, self.digits_kind(t, r))).collect();
                let kind_of = |r: ElemId| kinds.iter().find(|k| k.0 == r).and_then(|k| k.1);
                let digits =
                    (kinds.iter().any(|k| k.1.is_some())).then(|| self.answer_digits(t, e, wiring));
                let mut ports = |port: Port| -> Vec<Port> {
                    made.iter()
                        .map(|&r| {
                            let one = wiring.hidden(Source::alias(Arg::Elem(r, port)));
                            // A boolean is `true` or `false` among them.
                            let boolean = self.tables[t.index()].plans[r.index()].reads_as
                                == Some(Role::BooleanValue.ty());
                            if boolean {
                                wiring.hidden(crate::components::values::join(vec![one], true))
                            } else if let Some(digits) = digits.filter(|_| kind_of(r).is_some()) {
                                shown_to_digits(wiring, one, kind_of(r), digits)
                            } else {
                                one
                            }
                        })
                        .collect()
                };
                let live = ports(response::Props::PORTS.response);
                let sent = ports(response::Props::PORTS.submitted);
                let current = crate::components::values::join(live, false);
                let sent = wiring.hidden(crate::components::values::join(sent, false));
                let empty = self.ar.intern_literal(d, "");
                let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
                let at = wiring.hidden(Source::computed_k(OpSpec::Add, ever, 1.0));
                (
                    current,
                    Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![at, empty, sent]),
                )
            } else {
                (Source::absent(), Source::absent())
            }
        };
        let under = self.check_work_ancestor(t, e, "suppressAnswerSubmitButtons");
        let left = self.check_work_ancestor(t, e, "numAttemptsLeft");
        let own_left = if max.is_some() {
            let less = wiring.hidden(Source::computed(
                OpSpec::Sub,
                vec![ports.maxNumAttempts, ports.numSubmissions],
            ));
            Source::computed_k(OpSpec::Max, less, 0.0)
        } else {
            Source::constant(f64::INFINITY)
        };
        let (to_ancestor, num_attempts_left) = match (under, left) {
            (Some(under), Some(left)) => {
                let own = wiring.hidden(own_left);
                let left = wiring.hidden(left);
                let pick = wiring.hidden(Source::computed_k(
                    OpSpec::Add,
                    ports.delegateCheckWorkToAncestor,
                    1.0,
                ));
                (
                    under,
                    Source::vector(VecOp::Choose { n: 2 }, vec![pick, own, left]),
                )
            }
            _ => (Source::constant(0.0), own_left),
        };
        // Whether it takes no more submissions (ADR 0122): none left, or,
        // with `disableAfterCorrect`, a submission earned full credit
        // (INHERITANCE-1.10).
        // Its own `disableAfterCorrect`, else the nearest container's that
        // writes one (ANSWERS-1.4, #3221).
        const AFTER_CORRECT: &str = "disableAfterCorrect";
        let after_correct = self.stops_when_correct(t, e);
        // One written with a reference is as not written: an error at it, a
        // container's its own (DIAGNOSTICS-2.8).
        if self.nearest_setting(t, e, AFTER_CORRECT) == Some(el)
            && (d.attr_peek(el, AFTER_CORRECT)).is_some_and(|a| self.rd.attr_text(a).is_none())
        {
            let attr = AFTER_CORRECT.into();
            (self.ar).error_at(el, &Error::AttributeWrittenAsReference { attr });
        }
        // `$a.disableAfterCorrect` is the value that applies, as
        // `$a.maxNumAttempts` is.
        let passed_after_correct = if d.attr(el, AFTER_CORRECT).is_none() && after_correct {
            Source::constant(1.0)
        } else {
            Source::absent()
        };
        let closed = if after_correct {
            let none_left =
                wiring.hidden(Source::computed_k(OpSpec::Lt, ports.numAttemptsLeft, 1.0));
            // Correct: the credit recorded is all the factor it was
            // earned at allows (`creditByAttempt`, #3760), and not 0.
            let at_factor = wiring.hidden(Source::computed(
                OpSpec::Le,
                vec![ports.creditFactorUsed, ports.credit],
            ));
            let some = wiring.hidden(Source::op(
                OpSpec::Lt,
                vec![Arg::Const(0.0), Arg::Own(ports.credit)],
            ));
            let full = wiring.hidden(Source::computed(OpSpec::Min, vec![at_factor, some]));
            let full_submitted = wiring.hidden(Source::computed(OpSpec::Mul, vec![full, ever]));
            Source::computed(OpSpec::Max, vec![none_left, full_submitted])
        } else {
            Source::computed_k(OpSpec::Lt, ports.numAttemptsLeft, 1.0)
        };
        let to_input = if one_input {
            Source::computed(OpSpec::Not, vec![ports.delegateCheckWorkToAncestor])
        } else {
            Source::constant(0.0)
        };
        let Formed {
            response,
            correct,
            submitted,
            credit,
            weight,
            kind,
            entered_by,
            despite_blank,
            own,
        } = formed;
        // A hand-graded answer earns nothing; it was answered once what it
        // last submitted is not blank: a math, an expression; a text, one
        // not all white space; anything else, a submit (ADR 0098).
        let hand = self.rd.hand_graded(el)?;
        if let Some(error) = self.hand_graded_by_reference(el) {
            self.ar.error_at(el, &error);
        }
        // Its responses, read from it, show the digits it asks (#2991):
        // read where the document shows them (`Document::display_settings`).
        self.rd.dast.attr(el, "displayDigitsForResponses");
        let credit = if hand { Source::constant(0.0) } else { credit };
        let responded = match kind {
            Kind::Math { list } => math_entered(wiring, ports.submitted, (list, hand)),
            Kind::Text => {
                let empty = self.ar.intern_literal(d, "");
                let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
                let blank = wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::TextEquals {
                        case_insensitive: false,
                        matching: crate::program::TextMatch::Answer,
                        blanks: true,
                    }),
                    vec![ports.submitted, empty],
                ));
                Source::computed(OpSpec::Not, vec![blank])
            }
            Kind::Choice => {
                let chosen = wiring.hidden(Source::op(
                    OpSpec::Lt,
                    vec![Arg::Const(0.0), Arg::Own(ports.submitted)],
                ));
                Source::computed_k(OpSpec::NanTo, chosen, 0.0)
            }
            Kind::Other => Source::own(ports.responseHasBeenSubmitted),
        };
        // An answer with nothing entered earns no credit (ANSWERS-1.9):
        // every response it reads wholly blank, or never submitted. Its
        // awards still hold or not, so their feedback shows.
        let responded_port = wiring.hidden(responded);
        // With `matchBlanks`, nothing entered may match (ANSWERS-1.9): no
        // guard.
        let scope = self.rd.own_row(t, e).name_scope;
        let (match_blanks, despite_if) = match self.on_off(t, scope, &[el], "matchBlanks")? {
            OnOff::Is(on) => (on, None),
            OnOff::Live(live) => (
                false,
                match despite_blank {
                    None => Some(self.live_port(t, scope, live, wiring)?),
                    Some(_) => None,
                },
            ),
        };
        // Its responses in a repeat's iterations, and the values it
        // records, which may be blank too.
        let below = self.rd.iteration_responses_of(t, e).next().is_some();
        let values = self.rd.value_responses_of(t, e);
        let entered_by = if hand {
            // Whatever its form reads of them: any completes it.
            let kinds = self.response_kinds.iter().filter(|k| k.0 == t);
            kinds
                .map(|k| k.1)
                .filter(|&r| {
                    (self.rd.enclosing_row(t, r)).is_some_and(|(at, of, _)| (at, of) == (t, e))
                })
                .collect()
        } else {
            entered_by
        };
        let any = own || below || !entered_by.is_empty() || !values.is_empty();
        let guarded = !hand && any && (!match_blanks || despite_blank.is_some());
        // A hand-graded one is complete once any of them is (ADR 0098).
        let entered_below = if (guarded || hand) && below {
            Source::given(0.0)
        } else {
            Source::absent()
        };
        let entered = if !guarded && !(hand && any) {
            None
        } else {
            let mut entered = own.then_some(responded_port);
            if below {
                let one = answer::Props::PORTS.enteredBelow;
                entered = Some(match entered {
                    None => one,
                    Some(b) => wiring.hidden(Source::computed(OpSpec::Max, vec![b, one])),
                });
            }
            for r in entered_by {
                let kind = self
                    .response_kinds
                    .iter()
                    .find(|&&(tr, er, _)| tr == t && er == r)
                    .map(|&(_, _, k)| k);
                let one = match kind {
                    // A text: entered when not empty (VALUES-2.4); a choice
                    // input's, the text of the choice chosen (#4604), too.
                    Some(ResponseKind::Text(_) | ResponseKind::Index(_)) => {
                        self.text_entered(wiring, r, ever)
                    }
                    _ => response_entered(
                        wiring,
                        r,
                        (kind, self.list_responses.contains(&(t, r))),
                        (ever, hand),
                    ),
                };
                entered = Some(match entered {
                    None => one,
                    Some(b) => wiring.hidden(Source::computed(OpSpec::Max, vec![b, one])),
                });
            }
            for &(p, r) in values {
                let one = self.value_entered(wiring, t, (p, r), (ever, hand));
                entered = Some(match entered {
                    None => one,
                    Some(b) => wiring.hidden(Source::computed(OpSpec::Max, vec![b, one])),
                });
            }
            entered
        };
        let responded = Source::own(match entered {
            Some(entered) if hand => entered,
            _ => responded_port,
        });
        let (credit, entered) = match entered.filter(|_| guarded) {
            None => (credit, Source::constant(1.0)),
            Some(entered) => {
                let credit = wiring.hidden(credit);
                // Or while a value its `matchBlanks` reads is true.
                let counts = match despite_if {
                    None => ports.entered,
                    Some(on) => {
                        wiring.hidden(Source::computed(OpSpec::Max, vec![ports.entered, on]))
                    }
                };
                let earned = Source::computed(OpSpec::Mul, vec![credit, counts]);
                let credit = match despite_blank {
                    None => earned,
                    Some(kept) => {
                        let earned = wiring.hidden(earned);
                        Source::computed(OpSpec::Max, vec![earned, kept])
                    }
                };
                (credit, Source::own(entered))
            }
        };
        // No credit before the first submission (ANSWERS-1.9, #3009): a
        // credit is a record of a submission.
        let raw = wiring.hidden(credit);
        // The factor the last submission took, by the incorrect ones
        // before it; the one the next takes, by every incorrect one.
        let factors = self.credit_factors(el)?;
        let factor = Self::credit_factor(&factors, ports.incorrectBeforeLast, wiring);
        let next_factor = Self::credit_factor(&factors, ports.numIncorrectSubmissions, wiring);
        // `numAwardsCredited` given by a reference: its value now, and the
        // count a submission takes, 1 before the first (#3760).
        let (live_count, submitted_count) = match d.attr(el, "numAwardsCredited") {
            Some(a) if self.rd.attr_text(a).is_none() => (
                self.rd.plan_value(
                    &mut self.ar,
                    t,
                    scope,
                    "numAwardsCredited",
                    d.attr_children(a),
                    None,
                )?,
                Source::given(1.0),
            ),
            _ => (Source::absent(), Source::absent()),
        };
        // Whether the last submission earned less than full credit, which
        // only `creditByAttempt` counts.
        let last_incorrect = if d.attr(el, "creditByAttempt").is_some() {
            Source::op(OpSpec::Lt, vec![Arg::Own(raw), Arg::Const(1.0)])
        } else {
            Source::constant(0.0)
        };
        // Every incorrect submission, the last included once it was
        // submitted: only `creditByAttempt` counts them.
        let num_incorrect = if d.attr(el, "creditByAttempt").is_some() {
            let last_counted = wiring.hidden(Source::computed(
                OpSpec::Mul,
                vec![ports.lastIncorrect, ports.responseHasBeenSubmitted],
            ));
            Source::computed(OpSpec::Add, vec![ports.incorrectBeforeLast, last_counted])
        } else {
            Source::own(ports.incorrectBeforeLast)
        };
        // The factor only where `creditByAttempt` gives one: else the
        // credit as before, with no instruction more.
        let credit = if d.attr(el, "creditByAttempt").is_some() {
            let credited = wiring.hidden(Source::computed(OpSpec::Mul, vec![raw, ever]));
            Source::computed(OpSpec::Mul, vec![credited, factor])
        } else {
            Source::computed(OpSpec::Mul, vec![raw, ever])
        };
        let feedbacks = self.answer_feedback(t, e, wiring);
        let own = self
            .parsed
            .record_ref(t, e)
            .map(answer::Attrs::of)
            .map_or((None, None), |a| (a.showCorrectness, a.colorCorrectness));
        // What a copy writes, before its source's.
        let own = (
            self.setting_of_copy(t, e, "showCorrectness").or(own.0),
            self.setting_of_copy(t, e, "colorCorrectness").or(own.1),
        );
        let correctness = self.correctness(
            t,
            e,
            own,
            hand,
            (ports.showCorrectness, ports.colorCorrectnessWritten),
        );
        let submit_label = match self.label_of_copy(t, e) {
            Some(label) => label,
            None => self.submit_label(t, e, hand, Some(wiring)),
        };
        Ok(answer::Props {
            response,
            correct,
            submitted,
            // Recorded at a submission, from `creditLive` (#3009).
            credit: Source::given(0.0),
            creditLive: credit,
            entered,
            enteredBelow: entered_below,
            weight,
            handGraded: Source::constant(if hand { 1.0 } else { 0.0 }),
            responded,
            responseHasBeenSubmitted: Source::own(ever),
            colorInputsSeparately: Source::constant(if self.rd.color_inputs_separately(el)? {
                1.0
            } else {
                0.0
            }),
            numSubmissions: Source::given(0.0),
            numIncorrectSubmissions: num_incorrect,
            incorrectBeforeLast: Source::given(0.0),
            creditFactorUsed: Source::own(factor),
            nextCreditFactor: Source::own(next_factor),
            creditIsReducedByAttempt: Source::constant(if factors.iter().any(|&f| f < 1.0) {
                1.0
            } else {
                0.0
            }),
            lastIncorrect: last_incorrect,
            awardsCreditedLive: live_count,
            awardsCreditedSubmitted: submitted_count,
            justSubmitted: Source::given(0.0),
            maxNumAttempts: max.unwrap_or(Source::constant(f64::INFINITY)),
            numAttemptsLeft: num_attempts_left,
            closed,
            delegateCheckWorkToAncestor: to_ancestor,
            delegateCheckWorkToInput: to_input,
            delegateCheckWork: Source::computed(
                OpSpec::Max,
                vec![
                    ports.delegateCheckWorkToAncestor,
                    ports.delegateCheckWorkToInput,
                ],
            ),
            numFeedbacks: feedbacks.count,
            feedback: feedbacks.first,
            feedbacks: feedbacks.all,
            feedbackEntries: feedbacks.entries,
            showCorrectness: correctness.show,
            colorCorrectness: correctness.color,
            colorCorrectnessWritten: correctness.color_written,
            focused: self.answer_focused(t, e, wiring),
            numSubmittedResponses: Source::computed(
                OpSpec::Mul,
                vec![ports.responseHasBeenSubmitted, ports.numResponses],
            ),
            submitLabel: submit_label,
            numResponses: num_responses,
            currentResponses: listed.0,
            submittedResponses: listed.1,
            matchPartial: Source::absent(),
            disableAfterCorrect: passed_after_correct,
            displayDigitsForResponses: Source::absent(),
            displayDigitsForCreditAchieved: Source::absent(),
            inline: Source::absent(),
            symbolicEquality: Source::absent(),
            forceFullCheckWorkButton: Source::absent(),
            forceSmallCheckWorkButton: Source::absent(),
            simplifyOnCompare: Source::absent(),
            expandOnCompare: Source::absent(),
            unorderedCompare: Source::absent(),
            matchByExactPositions: Source::absent(),
            numAwardsCredited: Source::absent(),
            allowedErrorInNumbers: Source::absent(),
            includeErrorInNumberExponents: Source::absent(),
            allowedErrorIsAbsolute: Source::absent(),
            numSignErrorsMatched: Source::absent(),
            numPeriodicSetMatchesRequired: Source::absent(),
            caseInsensitiveMatch: Source::absent(),
            matchBlanks: Source::absent(),
            selectMultiple: Source::absent(),
            shuffleOrder: Source::absent(),
            preserveLastChoice: Source::absent(),
            disableWrongChoices: Source::absent(),
            splitSymbols: Source::absent(),
            parseScientificNotation: Source::absent(),
            expanded: Source::absent(),
            showPreview: Source::absent(),
            labelIsName: Source::absent(),
            label: Source::absent(),
        })
    }

    /// An answer's feedbacks (the structure-pages group): how many its
    /// awards show, the first, from the first award showing one, else the
    /// empty text, and all of them, each award's in the order written,
    /// joined by spaces (the current core's `feedbacks`, each a feedback,
    /// #2991). A choice answer's are its choice input's: its submitted
    /// choice's (`feedback.choice-feedback`, #2993). It reads only the
    /// awards that may show one ([`Self::may_show_feedback`]), three
    /// ports each, and none past [`MAX_FEEDBACK_AWARDS`] of them: an
    /// element has fewer than 256 ports (`Port`), and the answer's own
    /// grading takes some for each award too.
    fn answer_feedback(
        &mut self,
        t: TemplateId,
        e: ElemId,
        wiring: &mut ElemWiring,
    ) -> AnswerFeedback {
        let d = self.rd.dast;
        let empty = self.ar.intern_literal(d, "");
        let none = || AnswerFeedback {
            count: Source::constant(0.0),
            first: Source::Leaf(Leaf::GivenText(Some(empty))),
            all: Source::Leaf(Leaf::GivenText(Some(empty))),
            entries: Source::absent(),
        };
        let children = self.rd.elem_children(t, e);
        if let Some(&ci) = children.iter().find(|&&k| {
            let ty = self.rd.owned_row(t, e, k).component_type;
            matches!(ty.response(), Some(ResponseKind::Index(_)))
                || ty.plays(Role::ImplicitChoiceInput)
        }) {
            let at = choice_input::Props::PORTS;
            return AnswerFeedback {
                count: Source::alias(Arg::Elem(ci, at.numFeedbacks)),
                first: Source::Leaf(Leaf::GivenText(Some(empty))),
                all: Source::alias(Arg::Elem(ci, at.feedbacks)),
                entries: Source::alias(Arg::Elem(ci, at.feedbackEntries)),
            };
        }
        let awards: Vec<ElemId> = children
            .into_iter()
            .filter(|&k| self.rd.owned_row(t, e, k).component_type.plays(Role::Award))
            // A boxed award (one made with `extend`, ANSWERS-2.2) gives none.
            .filter(|&k| !self.tables[t.index()].is_box(k))
            .filter(|&k| self.may_show_feedback(t, k))
            .collect();
        if awards.is_empty() || awards.len() > MAX_FEEDBACK_AWARDS {
            return none();
        }
        let at = award::Props::PORTS;
        // How many each shows: 0 when not awarded, so the first award
        // showing one is the first whose count is not 0.
        let counts: Vec<Port> = awards
            .iter()
            .map(|&a| wiring.hidden(Source::alias(Arg::Elem(a, at.numFeedbacks))))
            .collect();
        let total = wiring.hidden(Source::vector(
            VecOp::Reduce {
                op: crate::program::Reduction::Sum,
                n: byte(awards.len()),
            },
            counts.clone(),
        ));
        let first = wiring.hidden(Source::computed(
            OpSpec::Vec(VecOp::First {
                n: byte(awards.len()),
            }),
            counts,
        ));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, first, 1.0));
        let mut branches = vec![
            pick,
            wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty)))),
        ];
        branches.extend(
            awards
                .iter()
                .map(|&a| wiring.hidden(Source::alias(Arg::Elem(a, at.feedback)))),
        );
        // Each award's feedbacks, empty while it shows none; told apart
        // where the document reads them, and joined from those.
        let (all, entries) = if crate::compile::reads_name("feedbacks") {
            let each: Vec<Port> = awards
                .iter()
                .map(|&a| wiring.hidden(Source::alias(Arg::Elem(a, at.feedbackEntries))))
                .collect();
            (
                Source::computed(
                    crate::program::texts::words_joined(1),
                    vec![crate::components::values::answer::Props::PORTS.feedbackEntries],
                ),
                Source::computed(crate::program::texts::entries_joined(each.len()), each),
            )
        } else {
            let each: Vec<Port> = awards
                .iter()
                .map(|&a| wiring.hidden(Source::alias(Arg::Elem(a, at.feedbacks))))
                .collect();
            (
                Source::computed(crate::program::texts::words_joined(each.len()), each),
                Source::absent(),
            )
        };
        AnswerFeedback {
            count: Source::own(total),
            first: Source::computed(
                OpSpec::Vec(VecOp::Choose {
                    n: byte(awards.len() + 1),
                }),
                branches,
            ),
            all,
            entries,
        }
    }

    /// Whether award `a` of template `t` may show feedback: whether it, or
    /// an award it extends, writes `feedbackCodes` or `feedbackText`, which
    /// [`Self::award_feedback`] reads. One that writes neither shows none.
    /// An award whose form cannot be read is kept: its own planning
    /// reports it.
    fn may_show_feedback(&self, t: TemplateId, a: ElemId) -> bool {
        let d = self.rd.dast;
        self.rd.award_form(&self.ar, t, a).map_or(true, |form| {
            form.attr_els().iter().any(|&el| {
                d.attr_peek(el, "feedbackCodes").is_some()
                    || d.attr_peek(el, "feedbackText").is_some()
            })
        })
    }

    /// An award's feedbacks (the structure-pages group), from its
    /// elements `els` (its own and those of the awards it extends): the
    /// texts its `feedbackCodes` name, matched without regard to case, in
    /// the `<feedbackDefinition>`s of the sections around award `a` and
    /// their `<setup>`s (an inner one's over an outer's, the current
    /// core's defaults under all), then its `feedbackText`, as it is now.
    /// The codes are read when compiled: those a reference the DoenetML
    /// doesn't fix gives warn and give none, and the award is graded as
    /// before it had feedback. It shows them while it is awarded.
    fn award_feedback(
        &mut self,
        t: TemplateId,
        a: ElemId,
        els: &[NodeId],
        wiring: &mut ElemWiring,
    ) -> Result<AwardFeedback> {
        let d = self.rd.dast;
        let scope = self.rd.own_row(t, a).name_scope;
        let given = |name: &str| els.iter().find_map(|&el| Some((el, d.attr(el, name)?)));
        let (codes, text) = (given("feedbackCodes"), given("feedbackText"));
        let mut refused = |el: NodeId, name: &str| {
            self.ar.warn_with(
                el,
                "cells-unsupported-attribute",
                &format!(
                    "attribute '{name}' given by a reference is not supported on <award> in this core: feedback is read when the document is compiled, so the award shows none"
                ),
                crate::diagnostics::given_by_reference(name, "award").into(),
            );
        };
        let codes = codes.and_then(|(el, at)| {
            let fixed = self.rd.fixed_text(t, scope, d.attr_children(at));
            if fixed.is_none() {
                refused(el, "feedbackCodes");
            }
            fixed
        });
        // Its text where a reference gives it: what it is now.
        let live = match text {
            Some((_, at)) if self.rd.attr_text(at).is_none() => {
                Some(self.plan_text_of(t, a, scope, wiring, d.attr_children(at), true)?)
            }
            _ => None,
        };
        let text = text.and_then(|(_, at)| self.rd.attr_text(at));
        let mut texts = Vec::new();
        if let Some(codes) = &codes
            && let Some(&el) = els
                .iter()
                .find(|&&el| d.attr_peek(el, "feedbackCodes").is_some())
        {
            texts = self.feedback_code_texts(t, a, el, codes);
        }
        texts.extend(text.clone());
        let empty = self.ar.intern_literal(d, "");
        let text_source = match &text {
            _ if let Some(live) = live => Source::own(live),
            Some(text) => Source::Leaf(Leaf::GivenText(Some(self.ar.intern_literal(d, text)))),
            // Not written, a blank (VALUES-2.3, #4555).
            None => Source::constant(crate::program::MISSING),
        };
        // The host's `showFeedback` false: it gives none, as the current
        // core hides each feedback (#2993).
        if !self.host.show_feedback {
            return Ok(AwardFeedback {
                text: text_source,
                count: Source::constant(0.0),
                first: Source::Leaf(Leaf::GivenText(Some(empty))),
                all: Source::Leaf(Leaf::GivenText(Some(empty))),
                entries: Source::absent(),
            });
        }
        if texts.is_empty() && live.is_none() {
            return Ok(AwardFeedback {
                text: text_source,
                count: Source::constant(0.0),
                first: Source::constant(crate::program::MISSING),
                all: Source::Leaf(Leaf::GivenText(Some(empty))),
                entries: Source::absent(),
            });
        }
        let at = award::Props::PORTS;
        let shows = wiring.hidden(Source::op(
            OpSpec::Lt,
            vec![Arg::Const(0.0), Arg::Own(at.awarded)],
        ));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, shows, 1.0));
        let none = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
        // Its first feedback is missing while it shows none.
        let missing = wiring.hidden(Source::constant(crate::program::MISSING));
        let first = match (texts.first(), live) {
            (None, Some(live)) => live,
            (first, _) => {
                let first = self.ar.intern_literal(d, first.map_or("", |t| t));
                wiring.hidden(Source::Leaf(Leaf::GivenText(Some(first))))
            }
        };
        let reads = crate::compile::reads_name("feedbacks");
        let sep = match reads {
            true => crate::program::texts::Sep::Entries,
            false => crate::program::texts::Sep::Words,
        };
        let count = texts.len() + usize::from(live.is_some());
        let given = self.feedbacks_joined(&texts, live, sep, wiring);
        let given = Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![pick, none, given]);
        // Told apart where the document reads them, and joined from those.
        let (all, entries) = match reads {
            true => (
                Source::computed(
                    crate::program::texts::words_joined(1),
                    vec![at.feedbackEntries],
                ),
                given,
            ),
            false => (given, Source::absent()),
        };
        Ok(AwardFeedback {
            text: text_source,
            count: Source::computed_k(OpSpec::Mul, shows, count as f64),
            first: Source::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![pick, missing, first],
            ),
            all,
            entries,
        })
    }

    /// The feedbacks `texts`, then the one port `live` holds, joined by
    /// `sep`: a hidden port of `wiring`.
    pub(super) fn feedbacks_joined(
        &mut self,
        texts: &[String],
        live: Option<Port>,
        sep: crate::program::texts::Sep,
        wiring: &mut ElemWiring,
    ) -> Port {
        let fixed = (self.ar).intern_literal(self.rd.dast, &texts.join(sep.as_str()));
        match live {
            Some(live) if texts.is_empty() => live,
            live => {
                let fixed = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(fixed))));
                let Some(live) = live else { return fixed };
                let join = match sep {
                    crate::program::texts::Sep::Entries => crate::program::texts::entries_joined(2),
                    _ => crate::program::texts::words_joined(2),
                };
                wiring.hidden(Source::computed(join, vec![fixed, live]))
            }
        }
    }

    /// The texts the codes `codes` (written in `feedbackCodes` on node
    /// `el`) name for element `a` of template `t`, an award or a choice
    /// (`feedback.codes`): each code matched without regard to case in the
    /// definitions around `a` ([`Self::feedback_definitions`]), in the
    /// order written. A code that names no text gives none: a warning at
    /// the attribute.
    pub(super) fn feedback_code_texts(
        &mut self,
        t: TemplateId,
        a: ElemId,
        el: NodeId,
        codes: &str,
    ) -> Vec<String> {
        let defined = self.feedback_definitions(t, a);
        let mut texts = Vec::new();
        let mut unknown = Vec::new();
        for written in codes.split(|c: char| c.is_whitespace() || c == ',') {
            let code = written.trim().to_lowercase();
            if code.is_empty() {
                continue;
            }
            match defined.iter().rev().find(|(c, _)| *c == code) {
                Some((_, text)) => texts.push(text.clone()),
                None => unknown.push(written.trim().to_string()),
            }
        }
        if !unknown.is_empty() {
            let codes = unknown
                .iter()
                .map(|c| format!("`{c}`"))
                .collect::<Vec<_>>()
                .join(", ");
            // An error at the attribute; the other codes are read
            // (DIAGNOSTICS-2.8, #5234).
            let mut error = Diagnostic::warning(
                "cells-unknown-feedback-code",
                Some(el),
                format!(
                    "No feedback is defined for the code{} {codes}: define it with a `<feedbackDefinition>`, or use a built-in code.",
                    if unknown.len() == 1 { "" } else { "s" },
                ),
            );
            error.kind = crate::diagnostics::Kind::Error;
            error.attribute = Some("feedbackCodes".to_string());
            error.args = crate::diagnostics::texts(vec![("codes", codes.clone())]);
            self.ar.report(error);
        }
        texts
    }

    /// The feedback definitions award `a` of template `t` reads, each a
    /// lower-cased code and its text, in the order they apply (a later
    /// one over an earlier of its code): the current core's defaults, then
    /// those of each section around it from the outermost in, each its
    /// `<feedbackDefinition>` children, those of its `<setup>`s, and those
    /// in a group or a module, or in a case, an option or a repeat that
    /// holds `a`.
    fn feedback_definitions(&self, t: TemplateId, a: ElemId) -> Vec<(String, String)> {
        let d = self.rd.dast;
        let mut scopes = Vec::new();
        let (mut at, mut ae) = (t, a);
        while let Some((pt, pe, row)) = self.rd.enclosing_row(at, ae) {
            let ty = row.component_type;
            if row.written() != NodeId::NONE && (ty.plays(Role::Root) || ty.def().flags.style_scope)
            {
                scopes.push(row.written());
            }
            (at, ae) = (pt, pe);
        }
        if !scopes.contains(&Dast::ROOT) {
            scopes.push(Dast::ROOT);
        }
        let mut out: Vec<(String, String)> = DEFAULT_FEEDBACK
            .iter()
            .map(|&(c, t)| (c.to_string(), t.to_string()))
            .collect();
        let scope = self.rd.own_row(t, a).name_scope;
        let literal = |n: NodeId, name: &str| -> Option<String> {
            let at = d.attr_peek(n, name)?;
            self.rd.fixed_text(t, scope, d.attr_children(at))
        };
        // `held`: the innermost case, option or repeat on the way, whose
        // definitions are for what is in it alone.
        fn walk(d: &Dast, n: NodeId, (depth, held): (u8, NodeId), take: Take) {
            for &c in d.children(n) {
                if d.kind(c) != NodeKind::Element {
                    continue;
                }
                match ComponentType::from_tag(d.str(c)) {
                    Some(ty) if ty.def().flags.style_holder && depth < 2 => {
                        walk(d, c, (depth + 1, held), take)
                    }
                    Some(ty) if ty.plays(Role::FeedbackDefinition) => take(c, held),
                    _ => match Wrapper::of(d.str(c)) {
                        Some(Wrapper::Group | Wrapper::Module) => walk(d, c, (depth, held), take),
                        Some(_) => walk(d, c, (depth, c), take),
                        None => {}
                    },
                }
            }
        }
        type Take<'a> = &'a mut dyn FnMut(NodeId, NodeId);
        fn holds(d: &Dast, n: NodeId, x: NodeId) -> bool {
            n == x || d.children(n).iter().any(|&c| holds(d, c, x))
        }
        let own = self.rd.own_row(t, a).written();
        for &scope in scopes.iter().rev() {
            walk(d, scope, (0, NodeId::NONE), &mut |c, held| {
                if held != NodeId::NONE && !holds(d, held, own) {
                    return;
                }
                if let (Some(code), Some(text)) = (literal(c, "code"), literal(c, "text")) {
                    out.push((code.trim().to_lowercase(), text));
                }
            });
        }
        out
    }

    /// An award whose content is a math where the answer's inputs give a
    /// text, or a text where they give a math, can never earn credit: a
    /// warning at the content (`doenet-w0205`), at the `<math>` or `<text>`
    /// child, at the one element written as its value, or at the one
    /// reference the content is. The answer's own content is checked too,
    /// and, with no input written, against the input its `type` adds
    /// (ANSWERS-1.3). Returns the awards that can never earn credit, and the
    /// answer itself where its own content can't.
    /// A list of maths, the answer's content or an award's, compared with
    /// the answer's one `<mathInput>`, which takes one value and refuses a
    /// list entered (LISTS-1.7, ANSWERS-1.8): `doenet-w0221` at the content.
    /// With `matchPartial` it can earn a part: a warning, or an info where
    /// another award, one of `full`, can give all; and of one item it works.
    fn warn_list_with_one_value(
        &mut self,
        (t, e, el): (TemplateId, ElemId, NodeId),
        scope: ElemId,
        inputs: &[ElemId],
        forms: &[crate::compile::read::AwardForm],
        text_nodes: &[NodeId],
        full: &[ElemId],
    ) {
        let d = self.rd.dast;
        if !self.one_plain_input(t, e, inputs) {
            return;
        }
        let mut at: Vec<(ElemId, Vec<NodeId>, Vec<NodeId>, bool)> = Vec::new();
        if !text_nodes.is_empty() {
            at.push((scope, vec![el], text_nodes.to_vec(), false));
        }
        // A `<math>` child is one math, a list written in it an error at
        // it (`doenet-e0098`), no list (#3668).
        for form in forms
            .iter()
            .filter(|f| f.when.is_none() && f.content_el == f.el)
        {
            let mut els = form.attr_els();
            els.push(el);
            let beside = full.iter().any(|&other| other != form.e);
            let scope = self.rd.own_row(t, form.e).name_scope;
            at.push((scope, els, form.nodes.clone(), beside));
        }
        for (scope, els, nodes, beside) in at {
            if !self.content_is_list(t, scope, &nodes) || !self.list_of_maths(&nodes) {
                continue;
            }
            let (n, own) = (els[0], els[0] == el);
            let partial = (els.iter())
                .find(|&&n| d.attr(n, "matchPartial").is_some())
                .is_some_and(|&n| self.rd.attr_on(n, "matchPartial"));
            if self.say_plain_input_against(t, scope, n, &nodes, partial, beside) {
                continue;
            }
            let message = if own {
                "The content of this `<answer>` is a list, which is compared with its `<mathInput>`, which takes one value and refuses a list entered. Add `list` to the input: `<mathInput list>`."
            } else {
                "This `<award>` holds a list, which is compared with the answer's `<mathInput>`, which takes one value and refuses a list entered. Add `list` to the input: `<mathInput list>`."
            };
            let args = Vec::from([("ownContent", own.to_string())]);
            self.ar.warn_with(n, "doenet-w0221", message, args);
        }
    }

    /// Whether the inputs of answer `e` are one `<mathInput>` that takes
    /// one value.
    fn one_plain_input(&self, t: TemplateId, e: ElemId, inputs: &[ElemId]) -> bool {
        let d = self.rd.dast;
        let &[input] = inputs else {
            return false;
        };
        let node = self.rd.owned_row(t, e, input).written();
        node != NodeId::NONE
            && d.str(node) == "mathInput"
            && !(d.attr(node, "list")).is_some_and(|_| self.rd.attr_on(node, "list"))
    }

    /// Whether list content `nodes` holds maths (or numbers): not a
    /// `<list>` written to hold another type.
    fn list_of_maths(&self, nodes: &[NodeId]) -> bool {
        let d = self.rd.dast;
        nodes
            .iter()
            .filter(|&&n| d.kind(n) == crate::dast::NodeKind::Element)
            .all(|&n| match d.str(n) {
                "math" | "number" => true,
                // A list, a collect, a sequence, a select of several, or a
                // composite holding one of maths (#3668).
                _ => self.written_math_list(n),
            })
    }

    /// A collection `n` of texts or booleans (`kind`) in an award of a math
    /// answer can never earn credit: `doenet-w0205` at it, as at one text
    /// written alone or named (#3668, #3311).
    fn warn_no_math(&mut self, n: NodeId, kind: &str) {
        let d = self.rd.dast;
        let ends = "compared with the answer's `<mathInput>`, which gives a `math`, so it can never earn credit.";
        let (message, mut args) = if d.is_macro(n) {
            let reference = format!("${}", d.macro_display(n));
            (
                format!(
                    "`{reference}` gives a `{kind}`, which is {ends} Compare a `math`, or use an input that gives a `{kind}`."
                ),
                Vec::from([
                    ("isReference", "true".to_string()),
                    ("reference", reference),
                    ("type", kind.to_string()),
                ]),
            )
        } else {
            let tag = d.str(n).to_string();
            (
                format!(
                    "This `<{tag}>` is {ends} Write it as a `math`, or use an input of its type."
                ),
                Vec::from([("isReference", "false".to_string()), ("contentType", tag)]),
            )
        };
        args.push(("input", "mathInput".to_string()));
        args.push(("inputType", "math".to_string()));
        self.ar.warn_with(n, "doenet-w0205", &message, args);
    }

    fn warn_award_type_mix(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        scope: ElemId,
        inputs: &[ElemId],
        forms: &[crate::compile::read::AwardForm],
    ) -> Vec<ElemId> {
        use crate::compile::read::{AnswerType, ValueKind};
        let word = |k: ValueKind| match k {
            ValueKind::Math | ValueKind::Number => Some("math"),
            ValueKind::Text => Some("text"),
            _ => None,
        };
        let d = self.rd.dast;
        let written_input = inputs
            .iter()
            .map(|&k| self.rd.owned_row(t, e, k).written())
            .find(|&n| n != NodeId::NONE);
        let (input_kind, input_tag) = match (self.rd.answer_inputs_kind(t, e, el), written_input) {
            (Some(kind), Some(input)) => (kind, d.str(input).to_string()),
            (None, None) => match self.rd.written_answer_type(el) {
                Some(AnswerType::Math) => (ValueKind::Math, "mathInput".to_string()),
                Some(AnswerType::Text) => (ValueKind::Text, "textInput".to_string()),
                _ => return Vec::new(),
            },
            _ => return Vec::new(),
        };
        let Some(input_word) = word(input_kind) else {
            return Vec::new();
        };
        let mut never = Vec::new();
        // The content to check: each award's with no `<when>`, then the
        // answer's own, as (award, nodes).
        let mut contents: Vec<(Option<ElemId>, Vec<NodeId>)> = Vec::new();
        for form in forms.iter().filter(|f| f.when.is_none()) {
            if form.content_el != form.el {
                contents.push((Some(form.e), vec![form.content_el]));
            } else {
                contents.push((Some(form.e), form.nodes.clone()));
            }
        }
        contents.push((None, self.rd.answer_content(t, e, el)));
        // What a group with no attribute, the answer's one content, holds:
        // its content's type is that content's (#3667).
        {
            let kept: Vec<NodeId> = d
                .children(el)
                .iter()
                .copied()
                .filter(|&n| !self.rd.is_blank(n) && !self.rd.is_presentation_child(n))
                .filter(|&n| {
                    !(d.kind(n) == crate::dast::NodeKind::Element
                        && ComponentType::from_tag(d.str(n)).is_some_and(|ty| ty.is_input()))
                })
                .collect();
            if let [g] = kept[..]
                && d.kind(g) == crate::dast::NodeKind::Element
                && ComponentType::from_tag(d.str(g)).is_some_and(|ty| ty.plays(Role::Group))
                && d.attrs(g).next().is_none()
            {
                contents.push((None, d.children(g).to_vec()));
            }
        }
        for (award, nodes) in contents {
            let content: Vec<NodeId> = nodes
                .into_iter()
                .filter(|&n| !self.rd.is_blank(n))
                .collect();
            let [m] = content.as_slice() else {
                continue;
            };
            let m = *m;
            if d.kind(m) == crate::dast::NodeKind::Element {
                let tag = d.str(m);
                let kind = match tag {
                    "math" | "number" | "evaluate" => ValueKind::Math,
                    "text" => ValueKind::Text,
                    // A list of texts (LISTS-2.8), its entries' type.
                    "list"
                        if d.attr(m, "type").is_some_and(|a| {
                            self.rd.attr_text(a).unwrap_or_default().trim() == "text"
                        }) =>
                    {
                        ValueKind::Text
                    }
                    _ => continue,
                };
                if word(kind) == Some(input_word) {
                    continue;
                }
                let message = format!(
                    "This `<{tag}>` is compared with the answer's `<{input_tag}>`, which gives a `{input_word}`, so it can never earn credit. Write it as a `{input_word}`, or use an input of its type."
                );
                let args = Vec::from([
                    ("isReference", "false".to_string()),
                    ("contentType", tag.to_string()),
                    ("input", input_tag.clone()),
                    ("inputType", input_word.to_string()),
                ]);
                self.ar.warn_with(m, "doenet-w0205", &message, args);
                never.push(award.unwrap_or(e));
                continue;
            }
            if d.kind(m) != crate::dast::NodeKind::Macro {
                continue;
            }
            let scope = award.map_or(scope, |a| self.rd.own_row(t, a).name_scope);
            let Ok(p) = self.rd.plan_ref(&mut self.ar, t, scope, m) else {
                continue;
            };
            let Some(kind) = self.rd.ref_value_kind(&self.ar, t, p) else {
                continue;
            };
            // A boolean is no text a text input gives; beside a math it is
            // a type mix where the math is read.
            let kind_word = match kind {
                ValueKind::Boolean if input_word == "text" => "boolean",
                kind => match word(kind) {
                    Some(word) => word,
                    None => continue,
                },
            };
            if kind_word == input_word {
                continue;
            }
            let shown = self.ar.ref_display(d, p).to_string();
            let reference = if shown.starts_with('$') {
                shown
            } else {
                format!("${shown}")
            };
            let message = format!(
                "`{reference}` gives a `{kind_word}`, which is compared with the answer's `<{input_tag}>`, which gives a `{input_word}`, so it can never earn credit. Compare a `{input_word}`, or use an input that gives a `{kind_word}`."
            );
            let args = Vec::from([
                ("isReference", "true".to_string()),
                ("reference", reference),
                ("type", kind_word.to_string()),
                ("input", input_tag.clone()),
                ("inputType", input_word.to_string()),
            ]);
            self.ar.warn_with(m, "doenet-w0205", &message, args);
            never.push(award.unwrap_or(e));
        }
        never
    }

    /// The tag of a group or repeat answer `e` holds that holds values, no
    /// input, and isn't read as the answer's content.
    fn values_it_would_show(&self, t: TemplateId, e: ElemId) -> Option<&'static str> {
        let d = self.rd.dast;
        let holds_value = |n: NodeId| {
            (d.children(n).iter()).any(|&k| match d.kind(k) {
                NodeKind::Macro => true,
                NodeKind::Element => ComponentType::from_tag(d.str(k))
                    .is_some_and(|ty| !ty.is_input() && ty.text_kind().is_some()),
                _ => false,
            })
        };
        self.rd.elem_children(t, e).into_iter().find_map(|k| {
            let node = self.rd.owned_row(t, e, k).written();
            (node != NodeId::NONE
                && matches!(d.str(node), "group" | "repeat" | "repeatForSequence")
                && !self.rd.is_answer_value_child(t, k)
                && self.rd.inputs_inside(t, k).is_some_and(|i| i.is_empty())
                && holds_value(node))
            .then(|| self.rd.owned_row(t, e, k).component_type.tag())
        })
    }

    /// How many responses answer `e` records at a submission: a response
    /// each its outlining made, else its own one, of the input it holds;
    /// none for an answer whose whens read no response (#3679).
    fn response_count(&self, t: TemplateId, e: ElemId) -> usize {
        let kids = self.rd.elem_children(t, e);
        let made = kids
            .iter()
            .filter(|&&k| {
                let row = self.rd.owned_row(t, e, k);
                row.written() == NodeId::NONE && row.component_type.plays(Role::Response)
            })
            .count();
        let holds_input = || {
            self.rd.own_row(t, e).extend.is_some()
                || kids.iter().any(|&k| {
                    self.rd
                        .owned_row(t, e, k)
                        .component_type
                        .response()
                        .is_some()
                        || self
                            .rd
                            .inputs_inside(t, k)
                            .is_some_and(|inside| !inside.is_empty())
                })
        };
        if made == 0 && holds_input() { 1 } else { made }
    }

    /// Content beside an input written elsewhere with `forAnswer`, which
    /// only a `<when>` reaches (`doenet-w0207`, ANSWERS-1.3): compared with
    /// an input the answer adds, when it adds one, else with none; at the
    /// award that holds it or, for the answer's own content, at the answer.
    fn warn_for_answer_content(&mut self, at: NodeId, added: bool, own_content: bool) {
        self.warn_for_answer_content_of(at, added, own_content, "mathInput");
    }

    /// [`Self::warn_for_answer_content`], the input the answer adds a
    /// `<input>` (a text answer's `<textInput>`, #3667).
    fn warn_for_answer_content_of(
        &mut self,
        at: NodeId,
        added: bool,
        own_content: bool,
        input: &str,
    ) {
        let what = if own_content {
            "The content written in this `<answer>`"
        } else {
            "This `<award>`'s content"
        };
        let message = if added {
            format!(
                "{what} is compared with a `<{input}>` the answer adds, not with the input written with `forAnswer`, which is reached only through a `<when>`. Move that input inside the `<answer>`, or compare it in a `<when>`."
            )
        } else {
            format!(
                "{what} is compared with no input: the answer adds none, and the input written with `forAnswer` is reached only through a `<when>`. Compare that input in a `<when>`, or move it inside the `<answer>`."
            )
        };
        let args = Vec::from([
            ("inputAdded", added.to_string()),
            ("ownContent", own_content.to_string()),
            ("input", input.to_string()),
        ]);
        self.ar.warn_with(at, "doenet-w0207", &message, args);
    }

    /// The values answer `e` records (ADR 0098), after its inputs, and its
    /// `<considerAsResponses>` children, checked against its `responses`.
    fn plan_considered(
        &mut self,
        t: TemplateId,
        e: ElemId,
        considered: &[ElemId],
        responses: &[((u32, ElemId), ElemId)],
    ) -> Result<()> {
        for &(p, r) in self.rd.value_responses_of(t, e) {
            self.plan_value_response(t, r, p)?;
        }
        for (_, tb, refs) in self.rd.considered_repeats_of(t, e).to_vec() {
            for (p, r) in refs {
                self.plan_value_response(tb, r, p)?;
            }
        }
        for &k in considered {
            self.check_considered(t, e, k, responses)?;
            let mut n = self
                .rd
                .considered_count(self.rd.owned_row(t, e, k).written());
            // A copy's (or an extend's) source's first (COPIES-1.10, #4965).
            if let Some(p) = self.rd.owned_row(t, e, k).extend
                && let Some((rt, rx)) = self.rd.static_target(&self.ar, t, p)
                && rt == t
                && rx != k
                && (self.rd.referent_row(rt, rx).component_type).plays(Role::ConsiderAsResponses)
            {
                n += self
                    .rd
                    .considered_count(self.rd.referent_row(rt, rx).written());
            }
            let mut w = ElemWiring::of(Role::ConsiderAsResponses.ty());
            let repeats: Vec<ElemId> = self.rd.elem_children(t, k);
            let num = self.count_with_iterations(t, e, n, Some(&repeats), &mut w);
            w.set_public_sources(crate::components::values::consider_as_responses::Props {
                numResponses: num,
            });
            self.tables[t.index()].plans[k.index()].props = w.finish().0;
        }
        Ok(())
    }

    /// `n` responses, and one per iteration for each reference the body
    /// makes of a `<repeat>` written in a `<considerAsResponses>` of
    /// answer `e` (#3680), of those among `among` (of any, with `None`):
    /// a constant without such a repeat, else the repeats' counts, each
    /// times its references, through hidden ports of `wiring`.
    fn count_with_iterations(
        &mut self,
        t: TemplateId,
        e: ElemId,
        n: usize,
        among: Option<&[ElemId]>,
        wiring: &mut ElemWiring,
    ) -> Source {
        let mut repeats: Vec<(ElemId, usize)> = self
            .rd
            .considered_repeats_of(t, e)
            .iter()
            .filter(|(x, _, refs)| !refs.is_empty() && among.is_none_or(|a| a.contains(x)))
            .map(|(x, _, refs)| (*x, refs.len()))
            .collect();
        // Each input in a repeat written in it, one per iteration
        // (ANSWERS-1.2), where all of its responses are counted.
        if among.is_none() {
            for x in self.rd.elem_children(t, e) {
                let Body::Repeat { template } = self.rd.owned_row(t, e, x).body else {
                    continue;
                };
                let per = self
                    .rd
                    .iteration_responses_of(t, e)
                    .filter(|&(tb, _, _)| tb == template)
                    .count();
                if per > 0 && !repeats.iter().any(|&(k, _)| k == x) {
                    repeats.push((x, per));
                }
            }
        }
        let mut sum: Option<Port> = None;
        for (x, per) in repeats {
            let ty = self.rd.owned_row(t, e, x).component_type;
            let Some(sel) = ty.resolve_prop("count") else {
                continue;
            };
            let p = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(x)],
                Some(RefProp::of(ty, sel)),
                RefDisplay::Spelled("(a repeat it considers responses)".into()),
            ));
            let term = wiring.hidden(Source::op(
                OpSpec::Mul,
                vec![Arg::Ref(p, Sel::Whole), Arg::Const(per as f64)],
            ));
            sum = Some(match sum {
                None => term,
                Some(acc) => wiring.hidden(Source::computed(OpSpec::Add, vec![acc, term])),
            });
        }
        match sum {
            None => Source::constant(n as f64),
            Some(acc) => Source::computed_k(OpSpec::Add, acc, n as f64),
        }
    }

    /// `num`, the responses answer `e` records, with each `<collect
    /// isResponse>` in its whens counted as a response per component it
    /// collects, not one (#3668): its count, less the one its response is.
    fn count_collected(
        &mut self,
        t: TemplateId,
        e: ElemId,
        num: Source,
        wiring: &mut ElemWiring,
    ) -> Source {
        let mut num = num;
        for x in self.rd.collect_responses_of(t, e).to_vec() {
            let ty = self.rd.owned_row(t, e, x).component_type;
            let Some(sel) = ty.resolve_prop("count") else {
                continue;
            };
            let p = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(x)],
                Some(RefProp::of(ty, sel)),
                RefDisplay::Spelled("(a collect whose components are responses)".into()),
            ));
            let before = wiring.hidden(num);
            let more = wiring.hidden(Source::op(
                OpSpec::Add,
                vec![Arg::Ref(p, Sel::Whole), Arg::Const(-1.0)],
            ));
            num = Source::computed(OpSpec::Add, vec![before, more]);
        }
        num
    }

    /// Content compared with none of an answer's `n` inputs, at the award
    /// that holds it or, for the answer's own content, at the answer
    /// (`doenet-w0206`, ANSWERS-1.3).
    fn warn_several_inputs(&mut self, at: NodeId, n: usize, own_content: bool) {
        let message = if own_content {
            format!(
                "This `<answer>` has {n} inputs, so the content written in it is compared with none of them and can never earn credit. Compare the inputs in a `<when>`: `<award><when>…</when></award>`."
            )
        } else {
            format!(
                "This `<award>`'s content is compared with none of the answer's {n} inputs, so it can never earn credit. Compare the inputs in a `<when>`: `<award><when>…</when></award>`."
            )
        };
        let args = Vec::from([
            ("ownContent", own_content.to_string()),
            ("numInputs", n.to_string()),
        ]);
        self.ar.warn_with(at, "doenet-w0206", &message, args);
    }

    /// An answer's own `<label>` that labels none of its written `inputs`
    /// (ADR 0077) is a warning at the label (`doenet-w0209`): with two or
    /// more, it labels none of them; with one that has a `<label>` of its
    /// own, that one is shown.
    fn warn_answer_label(&mut self, t: TemplateId, e: ElemId, el: NodeId, inputs: &[ElemId]) {
        let d = self.rd.dast;
        let written: Vec<NodeId> = inputs
            .iter()
            .map(|&k| self.rd.owned_row(t, e, k).written())
            .filter(|&n| n != NodeId::NONE)
            .collect();
        // Its `<shortDescription>` and `<description>` name and describe
        // its one input the same way, with the same warning (#4249).
        for element in ["label", "shortDescription", "description"] {
            let child_of = |n: NodeId| {
                d.children(n)
                    .iter()
                    .copied()
                    .find(|&c| d.kind(c) == crate::dast::NodeKind::Element && d.str(c) == element)
            };
            let Some(given) = child_of(el) else {
                continue;
            };
            let message = match (written.as_slice(), element) {
                ([one], "label") if child_of(*one).is_some() => format!(
                    "The `<{}>` in this `<answer>` has a `<label>` of its own, so the answer's `<label>` is not shown. Remove one of the two labels.",
                    d.str(*one)
                ),
                ([one], _) if child_of(*one).is_some() => format!(
                    "The `<{}>` in this `<answer>` has a `<{element}>` of its own, so the answer's `<{element}>` is not used for it. Remove one of the two.",
                    d.str(*one)
                ),
                ([] | [_], _) => continue,
                (several, "label") => format!(
                    "This `<answer>` has {} inputs, so its `<label>` labels none of them; it is shown only beside the answer's own check-work button, if it has one. Give each input a `<label>` of its own.",
                    several.len()
                ),
                (several, _) => format!(
                    "This `<answer>` has {} inputs, so its `<{element}>` is used for none of them. Give each input a `<{element}>` of its own.",
                    several.len()
                ),
            };
            let mut args = Vec::new();
            args.push(("element", element.to_string()));
            args.push(("numInputs", written.len().to_string()));
            if let [one] = written.as_slice() {
                args.push(("input", d.str(*one).to_string()));
            }
            self.ar.warn_with(given, "doenet-w0209", &message, args);
        }
    }

    /// An answer's `weight` (1 when omitted), its references looked up from
    /// the answer's scope like any other attribute's.
    fn plan_weight(&mut self, t: TemplateId, e: ElemId, el: NodeId) -> Result<Source> {
        let d = self.rd.dast;
        let scope = self.rd.own_row(t, e).name_scope;
        let written = match d.attr(el, "weight") {
            Some(a) => self.rd.plan_number_attr(&mut self.ar, t, scope, el, a)?,
            None => None,
        };
        Ok(written.unwrap_or(Source::constant(1.0)))
    }

    /// `<answer><choiceInput>...</choiceInput></answer>`: the response is
    /// the chosen index, the submitted copy is its own cell, and the credit
    /// is the submitted choice's `credit` (0 while nothing is chosen).
    fn plan_choice_answer(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        ci: ElemId,
    ) -> Result<()> {
        let choices: Vec<ElemId> = self
            .rd
            .elem_children(t, ci)
            .into_iter()
            .filter(|&k| {
                self.rd
                    .owned_row(t, e, k)
                    .component_type
                    .plays(Role::Choice)
            })
            .collect();
        if choices.is_empty() || choices.len() > MAX_CHOICES {
            return Err(Error::Unsupported(format!(
                "a <choiceInput> with {} choices",
                choices.len()
            )));
        }
        let ports = answer::Props::PORTS;
        let mut wiring = ElemWiring::of(self.rd.own_row(t, e).component_type);
        let weight = wiring.held_weight(self.plan_weight(t, e, el)?);
        // The submitted index is a choice's place as shown: with
        // `shuffleOrder` the choice there is the one `choiceOrder` names
        // (ADR 0053), as the current core's `childIndicesSelected`.
        // A `<shuffle>` or a `<sort>` among its choices orders them too
        // (#3694).
        let d = self.rd.dast;
        let ci_nodes = self.choice_input_nodes(t, ci);
        let ci_record = self.choice_input_record(t, ci);
        let ci_record = ci_record.as_ref();
        let ordered = (ci_nodes.iter().flat_map(|&n| d.children(n)))
            .any(|&k| d.kind(k) == NodeKind::Element && matches!(d.str(k), "shuffle" | "sort"));
        let shuffled =
            ordered || ci_record.is_some_and(|r| choice_input::Attrs::of(r).shuffleOrder);
        // Of choices that come and go (#4447), the response is the choice,
        // by its place among them all, not its place as shown: one
        // submitted stays the one it was, and earns what it earned, while
        // others come and go (ANSWERS-1.1). `submittedChoice` reads it so.
        let come_and_go =
            (ci_nodes.iter().flat_map(|&n| d.children(n))).any(|&k| d.choice_cases(k).is_some());
        let multiple = ci_record.is_some_and(choice_input::selects_multiple);
        if multiple {
            // The answer's own `selectMultiple`, which its choice input
            // writes again, is read: it says the same (#5219).
            let _ = d.attr(el, "selectMultiple");
            // `matchPartial` its own, or the answer's (the current core's
            // `fallBackToParentStateVariable`).
            let scope = self.rd.own_row(t, e).name_scope;
            let partial = match ci_record.is_some_and(choice_input::matches_partial) {
                true => OnOff::Is(true),
                false => self.on_off(t, scope, &[el], "matchPartial")?,
            };
            let n = choices.len();
            // The response is a list (ADR 0077, amended): the input's
            // `selectedIndices`, its second named sequence, entry by
            // entry, and the copy a submit takes, missing past its
            // length (an empty list until submitted).
            let ci_type = self.rd.owned_row(t, e, ci).component_type;
            let ci_public = ci_type.prop_defs().len() + ci_type.list_props(n);
            let mut wiring = ElemWiring::with_list(self.rd.own_row(t, e).component_type, n);
            // Of choices that come and go, the choices at those places.
            let first = ci_type.prop_defs().len();
            let response = ci_type
                .sequence_slots(ci_public, 1)
                .map(|pi| {
                    let place = Arg::Elem(ci, Port::table(pi));
                    if !come_and_go {
                        return Source::alias(place).into();
                    }
                    let mut args = vec![place];
                    args.extend((0..n).map(|j| Arg::Elem(ci, Port::table(first + j))));
                    Source::op(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into()
                })
                .collect();
            wiring.set_sequence("responseIndices", response);
            let shuffled = shuffled && !come_and_go;
            wiring.set_sequence(
                "submittedIndices",
                (0..n)
                    .map(|_| Source::given(crate::program::MISSING).into())
                    .collect(),
            );
            // The texts of the choices at those places (#4551): live, the
            // input's `selectedValues`, its third sequence; as submitted,
            // the text of the choice each submitted place shows.
            wiring.set_sequence(
                "responseTexts",
                ci_type
                    .sequence_slots(ci_public, 2)
                    .map(|pi| Source::alias(Arg::Elem(ci, Port::table(pi))).into())
                    .collect(),
            );
            let texts: Vec<Arg> = choices
                .iter()
                .map(|&c| Arg::Elem(c, choice::Props::PORTS.text))
                .collect();
            let places = wiring.sequence_ports("submittedIndices");
            let submitted_texts = places
                .into_iter()
                .map(|place| {
                    let shown =
                        if shuffled {
                            let mut args = vec![Arg::Own(place)];
                            args.extend((0..n).map(|j| Arg::Elem(ci, Port::table(first + j))));
                            Arg::Own(wiring.hidden(Source::op(
                                OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                                args,
                            )))
                        } else {
                            Arg::Own(place)
                        };
                    let mut args = vec![shown];
                    args.extend(texts.iter().copied());
                    Source::op(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into()
                })
                .collect();
            wiring.set_sequence("submittedTexts", submitted_texts);
            let credit_if = |wiring: &mut ElemWiring, partial: bool| {
                Self::multiple_choice_credit(
                    wiring,
                    ci,
                    first,
                    &choices,
                    shuffled,
                    partial,
                    come_and_go,
                )
            };
            let credit = match partial {
                OnOff::Is(partial) => credit_if(&mut wiring, partial),
                // Read from a value: each way, the one it asks for now
                // picked.
                OnOff::Live(live) => {
                    let on = self.live_port(t, scope, live, &mut wiring)?;
                    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, on, 1.0));
                    let (no, yes) = (credit_if(&mut wiring, false), credit_if(&mut wiring, true));
                    let (no, yes) = (wiring.hidden(no), wiring.hidden(yes));
                    Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![pick, no, yes])
                }
            };
            let props = self.answer_props(
                t,
                e,
                el,
                &mut wiring,
                Formed {
                    // The place chosen first, and as submitted: the first
                    // entries of the list.
                    response: Source::alias(Arg::Elem(
                        ci,
                        choice_input::Props::PORTS.selectedIndex,
                    )),
                    correct: Source::absent(),
                    submitted: Source::given(0.0),
                    credit,
                    weight,
                    // Nothing chosen submits an empty list, its first
                    // entry missing: nothing entered (ANSWERS-1.9).
                    kind: Kind::Choice,
                    entered_by: Vec::new(),
                    despite_blank: None,
                    own: true,
                },
                true,
            )?;
            wiring.set_public_sources(props);
            let (props, list) = wiring.finish();
            let plan = &mut self.tables[t.index()].plans[e.index()];
            plan.props = props;
            plan.list = list;
            return Ok(());
        }
        let submitted = if shuffled && !come_and_go {
            let first = self.rd.owned_row(t, e, ci).component_type.prop_defs().len();
            let mut order = vec![Arg::Own(ports.submitted)];
            order.extend((0..choices.len()).map(|k| Arg::Elem(ci, Port::table(first + k))));
            Arg::Own(wiring.hidden(Source::op(
                OpSpec::Vec(VecOp::Choose {
                    n: byte(choices.len()),
                }),
                order,
            )))
        } else {
            Arg::Own(ports.submitted)
        };
        let mut args = vec![submitted];
        args.extend(
            choices
                .iter()
                .map(|&c| Arg::Elem(c, choice::Props::PORTS.credit)),
        );
        let chosen = wiring.hidden(Source::op(
            OpSpec::Vec(VecOp::Choose {
                n: byte(choices.len()),
            }),
            args,
        ));
        let props = self.answer_props(
            t,
            e,
            el,
            &mut wiring,
            Formed {
                response: Source::alias(Arg::Elem(
                    ci,
                    if come_and_go {
                        choice_input::Props::PORTS.selectedChoice
                    } else {
                        choice_input::Props::PORTS.selectedIndex
                    },
                )),
                correct: Source::absent(),
                submitted: Source::given(0.0),
                credit: Source::computed_k(OpSpec::NanTo, chosen, 0.0),
                weight,
                kind: Kind::Choice,
                entered_by: Vec::new(),
                despite_blank: None,
                own: true,
            },
            true,
        )?;
        wiring.set_public_sources(props);
        self.keep_given(t, e, &wiring);
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        Ok(())
    }

    /// Where `content_el`'s content is one `<list>` of texts (written or
    /// a reference, answer.text-list): the text typed (`typed`, split at
    /// commas outside brackets) compared with its entries one by one, as
    /// the settings of `els` (nearest first) say: `matchPartial` per entry,
    /// `unorderedCompare`, `caseInsensitiveMatch`. None for other content.
    fn text_list_compare(
        &mut self,
        (t, e, scope): (TemplateId, ElemId, ElemId),
        content_el: NodeId,
        els: &[NodeId],
        typed: Arg,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        let d = self.rd.dast;
        // The list itself (an answer's one child), or its one content.
        let kept: Vec<NodeId> = if d.str(content_el) == "list" {
            vec![content_el]
        } else {
            d.children(content_el)
                .iter()
                .copied()
                .filter(|&n| !self.rd.is_blank(n))
                .collect()
        };
        let [n] = kept[..] else {
            return Ok(None);
        };
        let p = match d.kind(n) {
            NodeKind::Element if d.str(n) == "list" => match self.rd.value_elem(t, n) {
                Some(x) => self.rd.plan_value_elem(&mut self.ar, x, n),
                None => return Ok(None),
            },
            // What no plan names (a select of several, read as its picks,
            // #3668) is no text list.
            NodeKind::Macro => match self.rd.plan_ref(&mut self.ar, t, scope, n) {
                Ok(p) => p,
                Err(_) if self.rd.select_picks(&mut self.ar, t, scope, n).is_some() => {
                    return Ok(None);
                }
                Err(error) => return Err(error),
            },
            _ => return Ok(None),
        };
        let texts = self
            .rd
            .static_target(&self.ar, t, p)
            .is_some_and(|(rt, x)| {
                matches!(
                    self.rd.own_row(rt, x).component_type.list_entry(),
                    Some(crate::components::EntryKind::Text)
                )
            });
        if !texts {
            return Ok(None);
        }
        let count = match self.splice(t, e, p) {
            super::lists::Splice::Entries(k) if k < crate::limits::MAX_VEC_IN => k,
            _ => {
                return Err(Error::Unsupported(
                    "a list of texts compared whose count is not known at load".into(),
                ));
            }
        };
        // A list `unordered` itself is compared so, as one of maths is.
        let content = self.content_unordered(t, scope, &kept);
        let compare = self.compare_attrs(t, scope, els)?.beside_content(content);
        let mut args = vec![typed];
        for k in 1..=count {
            let q = self.entry_ref(t, p, k);
            args.push(Arg::Own(wiring.hidden(Source::reference(q))));
        }
        self.each_way(t, scope, compare, wiring, &mut |_, compare, wiring| {
            Ok(wiring.hidden(Source::op(
                OpSpec::Sym(SymKind::TextListEquals {
                    typed: 0,
                    n: byte(count),
                    case_insensitive: compare.case_insensitive,
                    partial: compare.partial,
                    unordered: compare.unordered,
                    exact: compare.exact_positions,
                    live: 0,
                }),
                args.clone(),
            )))
        })
        .map(Some)
    }

    /// The credit a `selectMultiple` choice input's submitted list earns
    /// (the answer's `submittedIndices`, each entry a place as shown, the
    /// missing value past its length), by the current core's
    /// `ChoiceInput.js`: a choice is correct when its credit is 1; with
    /// `partial` the correct ones chosen over those chosen and the correct
    /// ones not chosen (1 when there are none), else 1 when the chosen are
    /// exactly the correct ones. Nothing until submitted. `first` is the
    /// position of the input's `choiceOrder`. A submit records distinct
    /// places, so the entries count the choices chosen. Of choices that
    /// come and go, the entries are the choices themselves.
    fn multiple_choice_credit(
        wiring: &mut ElemWiring,
        ci: ElemId,
        first: usize,
        choices: &[ElemId],
        shuffled: bool,
        partial: bool,
        come_and_go: bool,
    ) -> Source {
        let ports = answer::Props::PORTS;
        let n = choices.len();
        let credits: Vec<Arg> = choices
            .iter()
            .map(|&c| Arg::Elem(c, choice::Props::PORTS.credit))
            .collect();
        let mut chosen = Vec::with_capacity(n);
        let mut right_chosen = Vec::with_capacity(n);
        for place in wiring.sequence_ports("submittedIndices") {
            // The choice shown there: with `shuffleOrder`, the one
            // `choiceOrder` names.
            let choice = if shuffled {
                let mut args = vec![Arg::Own(place)];
                args.extend((0..n).map(|j| Arg::Elem(ci, Port::table(first + j))));
                Arg::Own(wiring.hidden(Source::op(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args)))
            } else {
                Arg::Own(place)
            };
            let mut args = vec![choice];
            args.extend(credits.iter().copied());
            let credit = wiring.hidden(Source::op(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args));
            // A missing entry, past the length, is no choice (`Lt` and
            // `Eq` are 0 on the missing value).
            chosen.push(wiring.hidden(Source::op(
                OpSpec::Lt,
                vec![Arg::Const(0.0), Arg::Own(place)],
            )));
            right_chosen.push(wiring.hidden(Source::computed_k(OpSpec::Eq, credit, 1.0)));
        }
        let correct: Vec<Port> = credits
            .iter()
            .zip(choices)
            .map(|(c, &choice)| {
                let right = wiring.hidden(Source::op(OpSpec::Eq, vec![*c, Arg::Const(1.0)]));
                if !come_and_go {
                    return right;
                }
                // One not shown when the answer was submitted isn't asked
                // for (#4447): its `submittedRank` is then -1.
                let there = wiring.hidden(Source::op(
                    OpSpec::Le,
                    vec![
                        Arg::Const(0.0),
                        Arg::Elem(choice, choice::Props::PORTS.submittedRank),
                    ],
                ));
                wiring.hidden(Source::computed(OpSpec::Mul, vec![right, there]))
            })
            .collect();
        let sum = |wiring: &mut ElemWiring, ports: Vec<Port>| {
            wiring.hidden(Source::vector(
                VecOp::Reduce {
                    op: crate::program::Reduction::Sum,
                    n: byte(n),
                },
                ports,
            ))
        };
        let chosen = sum(wiring, chosen);
        let right = sum(wiring, correct);
        let right_chosen = sum(wiring, right_chosen);
        // Chosen or correct: right chosen, wrong chosen, right not chosen.
        let all = wiring.hidden(Source::computed(OpSpec::Add, vec![chosen, right]));
        let earned = if partial {
            let counted = wiring.hidden(Source::computed(OpSpec::Sub, vec![all, right_chosen]));
            let ratio = wiring.hidden(Source::computed(OpSpec::Div, vec![right_chosen, counted]));
            wiring.hidden(Source::computed_k(OpSpec::NanTo, ratio, 1.0))
        } else {
            let twice = wiring.hidden(Source::computed_k(OpSpec::Mul, right_chosen, 2.0));
            let wrong = wiring.hidden(Source::computed(OpSpec::Sub, vec![all, twice]));
            wiring.hidden(Source::computed_k(OpSpec::Eq, wrong, 0.0))
        };
        Source::computed(OpSpec::Mul, vec![earned, ports.responseHasBeenSubmitted])
    }

    /// `<answer type="text">`: a `<textInput>` child's value is the
    /// response (a string id), or, with none, the value of the one the
    /// answer makes (ADR 0067); the submitted copy is compared with the
    /// answer's content, literal text or one reference, or with each
    /// award's literal text, as the current core compares texts
    /// (`SymKind::TextEquals`).
    fn plan_text_answer(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        text_child: Option<NodeId>,
        inputs: &[ElemId],
        awards: &[ElemId],
    ) -> Result<()> {
        let credited = self.rd.num_awards_credited(el)?;
        let ti = match inputs {
            [ti] if matches!(
                self.rd.owned_row(t, e, *ti).component_type.response(),
                Some(ResponseKind::Text(_))
            ) =>
            {
                *ti
            }
            [] => self.plan_implicit_text_input(t, e)?,
            _ => {
                return Err(Error::Unsupported(
                    "<answer type=\"text\"> with an input other than one <textInput>".into(),
                ));
            }
        };
        // A `<text>` child's content is the answer's (ADR 0067).
        let content_el = text_child.unwrap_or(el);
        let content = match text_child {
            Some(_) => self.rd.content_nodes(content_el),
            None => self.rd.answer_content(t, e, el),
        };
        let mut wiring = ElemWiring::of(self.rd.own_row(t, e).component_type);
        let weight = wiring.held_weight(self.plan_weight(t, e, el)?);
        if awards.is_empty() {
            // A hand-graded answer may have nothing to check (ADR 0098).
            // So may one holding an input, which earns nothing (#2928), and
            // one whose awards are `boxed`, the error at them.
            let lone_when = self.rd.lone_when(t, e, &content);
            let nothing = content.is_empty() && text_child.is_none() && lone_when.is_none();
            let ports = answer::Props::PORTS;
            let credit = if let Some((w, w_el)) = lone_when {
                // Its condition, as a boolean answer's.
                let compare = self.compare_attrs(t, w, &[w_el, el])?;
                self.plan_when(t, w, w_el, compare)?;
                Source::alias(Arg::Elem(w, when::Props::PORTS.met))
            } else if nothing {
                Source::constant(0.0)
            } else {
                let scope = self.rd.own_row(t, e).name_scope;
                // A list of texts, of what it holds too (a repeat): compared
                // entry by entry (answer.text-list).
                let listed = self.text_list_compare(
                    (t, e, scope),
                    content_el,
                    &[el],
                    Arg::Own(ports.submitted),
                    &mut wiring,
                )?;
                let correct = match text_child {
                    _ if let Some(listed) = listed => listed,
                    // A `<text>` child with no content of its own (an
                    // extend): its value.
                    Some(node) if content.is_empty() => {
                        let k = self
                            .rd
                            .elem_children(t, e)
                            .into_iter()
                            .find(|&k| self.rd.owned_row(t, e, k).written() == node)
                            .ok_or_else(|| Error::Internal("a text answer's <text>".into()))?;
                        let value = wiring.hidden(Source::alias(Arg::Elem(
                            k,
                            Port::table(text_value_prop(
                                self.rd.owned_row(t, e, k).component_type,
                            )?),
                        )));
                        let sides = [Arg::Own(ports.submitted), Arg::Own(value)];
                        self.text_compared(t, scope, &[el], &mut wiring, sides)?
                    }
                    _ => {
                        let correct =
                            self.plan_text_content(t, e, scope, &mut wiring, content_el)?;
                        let sides = [Arg::Own(ports.submitted), Arg::Own(correct)];
                        self.text_compared(t, scope, &[el], &mut wiring, sides)?
                    }
                };
                Source::own(correct)
            };
            // What a `<parsons>` in it records, beside its input.
            self.plan_written_responses(t, e, &mut Vec::new());
            self.plan_considered(t, e, &[], &[])?;
            let props = self.answer_props(
                t,
                e,
                el,
                &mut wiring,
                Formed {
                    response: Source::alias(Arg::Elem(ti, text_input::Props::PORTS.value)),
                    correct: Source::absent(),
                    // Nothing submitted yet: the missing value, shown
                    // blank (＿), as an unsubmitted math is (#3743).
                    submitted: Source::Leaf(Leaf::missing_text()),
                    credit,
                    weight,
                    kind: Kind::Text,
                    entered_by: Vec::new(),
                    despite_blank: None,
                    own: true,
                },
                true,
            )?;
            wiring.set_public_sources(props);
            self.keep_given(t, e, &wiring);
            self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
            return Ok(());
        }
        if !content.is_empty() {
            return Err(Error::Unsupported(
                "an <answer type=\"text\"> with both content and <award> children".into(),
            ));
        }
        self.plan_written_responses(t, e, &mut Vec::new());
        self.plan_considered(t, e, &[], &[])?;
        let mut planned: Vec<ElemId> = Vec::new();
        for (j, &a) in awards.iter().enumerate() {
            let form = self.rd.award_form(&self.ar, t, a)?;
            if form.boolean.is_some() {
                return Err(Error::Unsupported("a <boolean> inside an <award>".into()));
            }
            if form.when_beside {
                return Err(Error::Unsupported(
                    "an <award> with both a <when> and content".into(),
                ));
            }
            self.check_references_are_responses(t, e, &form)?;
            let mut award_wiring = ElemWiring::of(Role::Award.ty());
            let credit = self.award_credit(t, a, &form.attr_els(), &mut award_wiring)?;
            let (written, credit) = clamp_credit(&mut award_wiring, credit);
            let holds = match form.when {
                // A condition, its `$ti` the submitted text (outlining's
                // `text_reads`).
                Some((w, w_el)) => {
                    // The when's own settings, then its award's, then its
                    // answer's.
                    let mut els = vec![w_el];
                    els.extend(form.attr_els());
                    els.push(el);
                    let compare = self.compare_attrs(t, w, &els)?;
                    self.plan_when(t, w, w_el, compare)?;
                    self.plan_superseded_whens(t, &form.superseded);
                    award_wiring.hidden(Source::alias(Arg::Elem(w, when::Props::PORTS.met)))
                }
                None => {
                    // The award's, which a copy of the answer reads where
                    // its source writes it.
                    let scope = self.rd.own_row(t, a).name_scope;
                    let mut els = form.attr_els();
                    els.push(el);
                    // A list of texts: compared entry by entry
                    // (answer.text-list).
                    if let Some(listed) = self.text_list_compare(
                        (t, e, scope),
                        form.content_el,
                        &els,
                        Arg::Elem(e, answer::Props::PORTS.submitted),
                        &mut award_wiring,
                    )? {
                        listed
                    } else {
                        let correct = self.plan_text_content(
                            t,
                            e,
                            scope,
                            &mut award_wiring,
                            form.content_el,
                        )?;
                        // Without regard to case as the award, else its
                        // answer, says.
                        let sides = [
                            Arg::Elem(e, answer::Props::PORTS.submitted),
                            Arg::Own(correct),
                        ];
                        self.text_compared(t, scope, &els, &mut award_wiring, sides)?
                    }
                }
            };
            let feedback = self.award_feedback(t, a, &form.attr_els(), &mut award_wiring)?;
            let awarded = award_awarded(&mut award_wiring, e, awards, j, credited);
            award_wiring.set_public_sources(award::Props {
                credit,
                writtenCredit: written,
                fractionSatisfied: Source::given(0.0),
                fractionSatisfiedIfSubmit: Source::own(holds),
                creditAchieved: Source::given(0.0),
                awarded: Source::given(0.0),
                creditAchievedIfSubmit: Source::computed(
                    OpSpec::Mul,
                    vec![
                        award::Props::PORTS.credit,
                        award::Props::PORTS.fractionSatisfiedIfSubmit,
                    ],
                ),
                awardedIfSubmit: awarded,
                feedbackText: feedback.text,
                numFeedbacks: feedback.count,
                feedback: feedback.first,
                feedbacks: feedback.all,
                feedbackEntries: feedback.entries,
                matchPartial: Source::absent(),
                symbolicEquality: Source::absent(),
                expandOnCompare: Source::absent(),
                simplifyOnCompare: Source::absent(),
                unorderedCompare: Source::absent(),
                matchByExactPositions: Source::absent(),
                allowedErrorInNumbers: Source::absent(),
                includeErrorInNumberExponents: Source::absent(),
                allowedErrorIsAbsolute: Source::absent(),
                numSignErrorsMatched: Source::absent(),
                numPeriodicSetMatchesRequired: Source::absent(),
                caseInsensitiveMatch: Source::absent(),
                matchBlanks: Source::absent(),
                splitSymbols: Source::absent(),
                parseScientificNotation: Source::absent(),
            });
            self.tables[t.index()].plans[a.index()].props = award_wiring.finish().0;
            planned.push(a);
        }
        let despite_blank = self.credit_despite_blank(&mut wiring, t, e, el, &planned, credited)?;
        let best = credited_awards(&mut wiring, &planned, credited);
        let props = self.answer_props(
            t,
            e,
            el,
            &mut wiring,
            Formed {
                response: Source::alias(Arg::Elem(ti, text_input::Props::PORTS.value)),
                correct: Source::absent(),
                // Nothing submitted yet: the missing value, shown blank
                // (ANSWERS-1.2).
                submitted: Source::Leaf(Leaf::missing_text()),
                credit: Source::own(best),
                weight,
                kind: Kind::Text,
                entered_by: Vec::new(),
                despite_blank,
                own: true,
            },
            true,
        )?;
        wiring.set_public_sources(props);
        self.keep_given(t, e, &wiring);
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        Ok(())
    }

    /// What a boolean answer or an award of one holds as its content
    /// `nodes`, compared with the submitted value: a condition, or one
    /// boolean that may be missing as it is, since a blank equals nothing,
    /// an unchecked box included (VALUES-1.3, #4455).
    fn correct_boolean(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        (nodes, at): (&[NodeId], NodeId),
        compare: super::condition::Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        // Nothing written is false, as an empty `<boolean>` is.
        if nodes.iter().all(|&n| self.rd.is_blank(n)) {
            return Ok(wiring.hidden(Source::constant(0.0)));
        }
        let mut written = nodes.iter().copied().filter(|&n| !self.rd.is_blank(n));
        if let (Some(m), None) = (written.next(), written.next())
            && self.rd.dast.kind(m) == crate::dast::NodeKind::Macro
        {
            let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            if self.may_be_missing(p)
                && self.rd.ref_value_kind(&self.ar, t, p)
                    == Some(crate::compile::read::ValueKind::Boolean)
            {
                return Ok(wiring.hidden(Source::reference(p)));
            }
        }
        // A number that is itself a type mix (`<number>$b</number>`) is one
        // error, at what is mixed (VALUES-1.4, #3311).
        let mut written = nodes.iter().copied().filter(|&n| !self.rd.is_blank(n));
        if let (Some(n), None) = (written.next(), written.next())
            && let Some(m) = self.boolean_in_a_number(t, scope, n)
        {
            let message = crate::compile::read::boolean_as_number(&self.rd.dast.macro_display(m));
            self.ar.type_mix(m, &message);
            return Ok(wiring.hidden(Source::constant(0.0)));
        }
        let mixes = |p: &Self| {
            let of = |d: &&crate::Diagnostic| d.code == "doenet-w0203";
            p.ar.warnings.iter().filter(of).count()
        };
        let before = mixes(self);
        let words = nodes
            .iter()
            .all(|&n| self.rd.dast.kind(n) == NodeKind::Text || self.rd.is_blank(n));
        match self.plan_condition_content(t, scope, nodes, compare, wiring) {
            // Words that can't be read (`Is it true?`), or are no boolean
            // (`Is it`, `2`), equal nothing, false or not, and are an error
            // at `at` or the one they have (ANSWERS-1.3, #5964). A
            // reference of another type is a blank, so what it is in is
            // read as false (VALUES-1.4).
            Ok(_) if words && mixes(self) > before => {
                Ok(wiring.hidden(Source::constant(crate::program::MISSING)))
            }
            Err(error @ Error::BadMath { .. }) => {
                self.ar.error_at(at, &error);
                Ok(wiring.hidden(Source::constant(crate::program::MISSING)))
            }
            read => read,
        }
    }

    /// Whether `nodes` are one reference to a boolean.
    fn lone_boolean_ref(&mut self, t: TemplateId, scope: ElemId, nodes: &[NodeId]) -> bool {
        let mut written = nodes.iter().copied().filter(|&n| !self.rd.is_blank(n));
        let (Some(m), None) = (written.next(), written.next()) else {
            return false;
        };
        self.rd.dast.is_macro(m)
            && (self.rd.plan_ref(&mut self.ar, t, scope, m)).is_ok_and(|p| {
                self.rd.ref_value_kind(&self.ar, t, p)
                    == Some(crate::compile::read::ValueKind::Boolean)
            })
    }

    /// The reference to a boolean that `<number>` or `<integer>` `n`
    /// holds alone and doesn't count (`convertBoolean`).
    fn boolean_in_a_number(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Option<NodeId> {
        let d = self.rd.dast;
        if d.kind(n) != crate::dast::NodeKind::Element
            || !matches!(d.str(n), "number" | "integer")
            || self.rd.attr_on(n, "convertBoolean")
        {
            return None;
        }
        let mut held = (d.children(n).iter().copied()).filter(|&k| !self.rd.is_blank(k));
        let (Some(m), None) = (held.next(), held.next()) else {
            return None;
        };
        if !d.is_macro(m) {
            return None;
        }
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m).ok()?;
        (self.rd.ref_value_kind(&self.ar, t, p) == Some(crate::compile::read::ValueKind::Boolean))
            .then_some(m)
    }

    /// A boolean answer (ADR 0077): a `<booleanInput>` child's value is
    /// the response, or, with none, the value of the one the answer makes;
    /// the submitted copy is compared with the answer's content (a
    /// condition, `not $b`, or a lone `<boolean>` child), or with each
    /// award's: credit when they are both true or both false.
    fn plan_boolean_answer(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        inputs: &[ElemId],
        awards: &[ElemId],
        credited: u8,
    ) -> Result<()> {
        let value = boolean_input::Props::PORTS.value;
        let bi = match inputs {
            [bi] if matches!(
                self.rd.owned_row(t, e, *bi).component_type.response(),
                Some(ResponseKind::Boolean(_))
            ) =>
            {
                *bi
            }
            [] => {
                let bi = self
                    .rd
                    .elem_children(t, e)
                    .into_iter()
                    .find(|&k| {
                        let row = self.rd.owned_row(t, e, k);
                        row.written() == NodeId::NONE
                            && row.component_type.plays(Role::ImplicitBooleanInput)
                    })
                    .ok_or_else(|| {
                        Error::Internal("an implicit input outlining did not make".into())
                    })?;
                self.tables[t.index()].plans[bi.index()].props = boolean_input::Props {
                    // Not written: shown (`plan_display`).
                    hide: Source::absent(),
                    value: Source::given(0.0),
                    valueChanged: Source::given(0.0),
                    // Its default (`plan_display`).
                    labelPosition: Source::absent(),
                    label: Source::absent(),
                    labelIsName: Source::absent(),
                    // Stored, as the input's own (`focusChanged`).
                    focused: Source::given(0.0),
                    asToggleButton: Source::absent(),
                    positionFromAnchor: Source::absent(),
                    // Placed nowhere: at the origin, as unwritten.
                    anchorX: Source::constant(0.0),
                    anchorY: Source::constant(0.0),
                }
                .into_vec();
                self.hold_made_input(t, bi)?;
                bi
            }
            _ => {
                return Err(Error::Unsupported(
                    "<answer type=\"boolean\"> with an input other than one <booleanInput>".into(),
                ));
            }
        };
        let scope = self.rd.own_row(t, e).name_scope;
        let compare = self.compare_attrs(t, scope, &[el])?;
        let mut wiring = ElemWiring::of(self.rd.own_row(t, e).component_type);
        let weight = wiring.held_weight(self.plan_weight(t, e, el)?);
        let ports = answer::Props::PORTS;
        // The `<boolean>` child that is the answer's content, if any.
        let boolean_child = self.rd.elem_children(t, e).into_iter().find(|&k| {
            let row = self.rd.owned_row(t, e, k);
            row.written() != NodeId::NONE && row.component_type.plays(Role::BooleanValue)
        });
        let content = self.rd.answer_content(t, e, el);
        // The `<boolean>` child alone, or content (ADR 0113: with it among
        // the content as its value).
        let boolean_child = boolean_child
            .filter(|&b| content.is_empty() || content == [self.rd.owned_row(t, e, b).written()]);
        let content = if boolean_child.is_some() {
            Vec::new()
        } else {
            content
        };
        // One holding an input and nothing to check earns nothing (#2928);
        // so does a hand-graded one with nothing to check (ADR 0098, #3716),
        // and one whose awards are `boxed`, the error at them.
        let lone_when = (self.rd.lone_when(t, e, &content)).filter(|_| awards.is_empty());
        let credit = if let Some((w, w_el)) = lone_when {
            // A `<when>` that is all it holds is its condition, compared
            // with nothing (answer.when-condition).
            let compare = self.compare_attrs(t, w, &[w_el, el])?;
            self.plan_when(t, w, w_el, compare)?;
            Source::alias(Arg::Elem(w, when::Props::PORTS.met))
        } else if awards.is_empty() && boolean_child.is_none() && content.is_empty() {
            Source::constant(0.0)
        } else if awards.is_empty() {
            let correct = match boolean_child {
                Some(b) if content.is_empty() => {
                    wiring.hidden(Source::alias(Arg::Elem(b, boolean::Props::PORTS.value)))
                }
                Some(_) => {
                    return Err(Error::Unsupported(
                        "a boolean <answer> with both a <boolean> and other content".into(),
                    ));
                }
                None => self.correct_boolean(t, scope, (&content, el), compare, &mut wiring)?,
            };
            Source::computed(OpSpec::Eq, vec![ports.submitted, correct])
        } else {
            if !content.is_empty() || boolean_child.is_some() {
                return Err(Error::Unsupported(
                    "a boolean <answer> with both content and <award> children".into(),
                ));
            }
            let mut planned = Vec::with_capacity(awards.len());
            let mut responses: Vec<((u32, ElemId), ElemId)> = Vec::new();
            for (j, &a) in awards.iter().enumerate() {
                let form = self.rd.award_form(&self.ar, t, a)?;
                if form.when_beside {
                    return Err(Error::Unsupported(
                        "an <award> with both a <when> and content".into(),
                    ));
                }
                let mut award_wiring = ElemWiring::of(Role::Award.ty());
                let mut els = form.attr_els();
                els.push(el);
                let compare = self.compare_attrs(t, self.rd.own_row(t, a).name_scope, &els)?;
                let credit = self.award_credit(t, a, &form.attr_els(), &mut award_wiring)?;
                let (written, credit) = clamp_credit(&mut award_wiring, credit);
                let holds = match form.when {
                    // A condition (`<when>$bi</when>`, CORE-REQUESTS row
                    // 180): it holds or not, as a text answer's does; the
                    // answer's credit is recorded at the submission.
                    Some((w, w_el)) => {
                        let mut els = vec![w_el];
                        els.extend(form.attr_els());
                        els.push(el);
                        let compare = self.compare_attrs(t, w, &els)?;
                        // Each input a `$bi` in it names has its response,
                        // planned once (as a math answer's are).
                        for (m, scope) in form.when_macros(&self.rd, t)? {
                            let p = match self.rd.when_ref((t, scope, m)) {
                                Some(p) => p,
                                None => self.rd.plan_ref(&mut self.ar, t, scope, m)?,
                            };
                            let Some((key, input_type)) = self.rd.input_named(&self.ar, t, p)
                            else {
                                continue;
                            };
                            if !responses.iter().any(|&(k, _)| k == key)
                                && let Some(r) = self.rd.answer_response(t, e, key)
                            {
                                self.plan_response(t, r, p, input_type);
                                responses.push((key, r));
                            }
                        }
                        self.plan_when(t, w, w_el, compare)?;
                        self.plan_superseded_whens(t, &form.superseded);
                        award_wiring.hidden(Source::alias(Arg::Elem(w, when::Props::PORTS.met)))
                    }
                    // What it holds, compared with the submitted value.
                    None => {
                        let correct = match form.boolean {
                            Some(b) => award_wiring
                                .hidden(Source::alias(Arg::Elem(b, boolean::Props::PORTS.value))),
                            None => self.correct_boolean(
                                t,
                                a,
                                (&form.nodes, form.content_el),
                                compare,
                                &mut award_wiring,
                            )?,
                        };
                        award_wiring.hidden(Source::op(
                            OpSpec::Eq,
                            vec![Arg::Elem(e, ports.submitted), Arg::Own(correct)],
                        ))
                    }
                };
                let feedback = self.award_feedback(t, a, &form.attr_els(), &mut award_wiring)?;
                let awarded = award_awarded(&mut award_wiring, e, awards, j, credited);
                award_wiring.set_public_sources(award::Props {
                    credit,
                    writtenCredit: written,
                    fractionSatisfied: Source::given(0.0),
                    fractionSatisfiedIfSubmit: Source::own(holds),
                    creditAchieved: Source::given(0.0),
                    awarded: Source::given(0.0),
                    creditAchievedIfSubmit: Source::computed(
                        OpSpec::Mul,
                        vec![
                            award::Props::PORTS.credit,
                            award::Props::PORTS.fractionSatisfiedIfSubmit,
                        ],
                    ),
                    awardedIfSubmit: awarded,
                    feedbackText: feedback.text,
                    numFeedbacks: feedback.count,
                    feedback: feedback.first,
                    feedbacks: feedback.all,
                    feedbackEntries: feedback.entries,
                    matchPartial: Source::absent(),
                    symbolicEquality: Source::absent(),
                    expandOnCompare: Source::absent(),
                    simplifyOnCompare: Source::absent(),
                    unorderedCompare: Source::absent(),
                    matchByExactPositions: Source::absent(),
                    allowedErrorInNumbers: Source::absent(),
                    includeErrorInNumberExponents: Source::absent(),
                    allowedErrorIsAbsolute: Source::absent(),
                    numSignErrorsMatched: Source::absent(),
                    numPeriodicSetMatchesRequired: Source::absent(),
                    caseInsensitiveMatch: Source::absent(),
                    matchBlanks: Source::absent(),
                    splitSymbols: Source::absent(),
                    parseScientificNotation: Source::absent(),
                });
                self.tables[t.index()].plans[a.index()].props = award_wiring.finish().0;
                planned.push(a);
            }
            // Its own input's among them, beside one a `<when>` names.
            self.plan_written_responses(t, e, &mut responses);
            Source::own(credited_awards(&mut wiring, &planned, credited))
        };
        // What a `<parsons>` in it records, beside its input.
        if awards.is_empty() {
            self.plan_written_responses(t, e, &mut Vec::new());
        }
        self.plan_considered(t, e, &[], &[])?;
        let props = self.answer_props(
            t,
            e,
            el,
            &mut wiring,
            Formed {
                response: Source::alias(Arg::Elem(bi, value)),
                correct: Source::absent(),
                // Nothing submitted yet: the missing value, shown blank
                // (ANSWERS-1.2), which a boolean made from it reads as false.
                submitted: Source::given(crate::program::MISSING),
                credit,
                weight,
                kind: Kind::Other,
                entered_by: Vec::new(),
                despite_blank: None,
                own: true,
            },
            true,
        )?;
        wiring.set_public_sources(props);
        self.keep_given(t, e, &wiring);
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        Ok(())
    }

    /// The `<when>`s an award does not read, written before its last
    /// (`AwardForm::superseded`): each a constant 0, never holding.
    fn plan_superseded_whens(&mut self, t: TemplateId, whens: &[ElemId]) {
        for &w in whens {
            let mut wiring = ElemWiring::of(Role::When.ty());
            wiring.set_public_sources(when::Props {
                value: Source::constant(0.0),
                fractionSatisfied: Source::constant(0.0),
                met: Source::constant(0.0),
                symbolicEquality: Source::absent(),
                expandOnCompare: Source::absent(),
                simplifyOnCompare: Source::absent(),
                unorderedCompare: Source::absent(),
                matchByExactPositions: Source::absent(),
                allowedErrorInNumbers: Source::absent(),
                includeErrorInNumberExponents: Source::absent(),
                allowedErrorIsAbsolute: Source::absent(),
                numSignErrorsMatched: Source::absent(),
                numPeriodicSetMatchesRequired: Source::absent(),
                caseInsensitiveMatch: Source::absent(),
                matchBlanks: Source::absent(),
                matchPartial: Source::absent(),
            });
            self.tables[t.index()].plans[w.index()].props = wiring.finish().0;
        }
    }

    /// Whether `sides`, a response and the math written as `nodes` of
    /// element `e`, compare as `compare` says, its references read from
    /// `scope`.
    fn content_compared(
        &mut self,
        (t, scope, e): (TemplateId, ElemId, ElemId),
        nodes: &[NodeId],
        compare: super::condition::Compare,
        wiring: &mut ElemWiring,
        sides: [Arg; 2],
    ) -> Result<Source> {
        let written_in = self.rd.own_row(t, e).name_scope;
        let content = self.content_unordered(t, written_in, nodes);
        let sets = self.content_is_set(nodes);
        let compare = compare.beside_content(content);
        let one = |cp: &mut Self, compare: super::condition::Compare, wiring: &mut _| {
            cp.warn_exact_unneeded(&compare, sets);
            let compared = compare.content_operands(wiring, sides);
            Source::op(OpSpec::Sym(compare.content_equals()), compared)
        };
        if !compare.is_live() {
            return Ok(one(self, compare, wiring));
        }
        let port = self.each_way(t, scope, compare, wiring, &mut |cp, compare, wiring| {
            let compared = one(cp, compare, wiring);
            Ok(wiring.hidden(compared))
        })?;
        Ok(Source::own(port))
    }

    /// Whether `sides`, a response and a text, are the same, without
    /// regard to case as the nearest of `els` says, read from `scope`.
    fn text_compared(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        els: &[NodeId],
        wiring: &mut ElemWiring,
        sides: [Arg; 2],
    ) -> Result<Port> {
        let compare = self.compare_attrs(t, scope, els)?.of_case();
        self.each_way(t, scope, compare, wiring, &mut |_, compare, wiring| {
            let equals = OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: compare.case_insensitive,
                matching: crate::program::TextMatch::Answer,
                blanks: true,
            });
            Ok(wiring.hidden(Source::op(equals, sides.to_vec())))
        })
    }

    /// `<when>` `w` (at `w_el`): its condition, its value.
    pub(super) fn plan_when(
        &mut self,
        t: TemplateId,
        w: ElemId,
        w_el: NodeId,
        compare: super::condition::Compare,
    ) -> Result<()> {
        self.rd.refuse_when_elements(t, w_el)?;
        let nodes = self.rd.value_content_nodes(t, w_el);
        let mut when_wiring = ElemWiring::of(Role::When.ty());
        // What an award planned of its settings is in its own wiring: the
        // when plans them again in this one.
        let compare = super::condition::Compare {
            live_texts: Some(self.live_texts_at(w_el)),
            error_port: None,
            level_port: None,
            ..compare
        };
        // A `<when>` inside a `<when>` is weighed by the one around it as
        // how far it holds: its value stays that fraction
        // (answer.match-partial).
        let nested = self
            .rd
            .enclosing_row(t, w)
            .is_some_and(|(_, _, row)| row.component_type.plays(Role::When));
        let partial = compare.partial && !nested;
        // With nothing in it, or a condition that doesn't parse (`$m = `), it
        // never holds, a warning at it for the second, as a `<boolean>`'s
        // (VALUES-1.2).
        let mut unread = nodes.iter().all(|&n| self.rd.is_blank(n));
        let read = match unread {
            true => Ok(when_wiring.hidden(Source::constant(0.0))),
            false => self.plan_condition_content(t, w, &nodes, compare, &mut when_wiring),
        };
        let met = match read {
            // Text missing something is no condition; any other the core
            // can't read may be one, and is refused, not false.
            Err(Error::BadMath { text, reason })
                if !text.contains('|')
                    && (reason.starts_with("expected") || reason.starts_with("missing")) =>
            {
                let error = Error::BadMath { text, reason };
                unread = true;
                (self.ar).warn_with(w_el, error.code(), &error.to_string(), error.args());
                when_wiring.hidden(Source::constant(0.0))
            }
            met => met?,
        };
        if !unread && let Some(text) = self.blank_in_condition(t, w, &nodes) {
            self.warn_of_blank(w_el, &text);
        }
        // `$w` is whether its condition holds of the values it names now,
        // while its award's credit is of what the answer submitted.
        let port = if unread || self.rd.own_row(t, w).name == StrId::NONE {
            met
        } else {
            let warned = self.ar.warnings.len();
            // The walks kept are of the submitted ones.
            let walks = self.ar.walks.take();
            let was = std::mem::replace(&mut self.ar.live_when, true);
            let now = self.plan_condition_content(t, w, &nodes, compare, &mut when_wiring);
            self.ar.live_when = was;
            self.ar.walks = walks;
            self.ar.warnings.truncate(warned);
            now?
        };
        // Whether it holds is whether all of it does: only a partial
        // match holds a fraction.
        when_wiring.set_public_sources(when::Props {
            value: match partial {
                true => Source::computed_k(OpSpec::Eq, port, 1.0),
                false => Source::own(port),
            },
            fractionSatisfied: Source::own(port),
            met: Source::own(met),
            symbolicEquality: Source::absent(),
            expandOnCompare: Source::absent(),
            simplifyOnCompare: Source::absent(),
            unorderedCompare: Source::absent(),
            matchByExactPositions: Source::absent(),
            allowedErrorInNumbers: Source::absent(),
            includeErrorInNumberExponents: Source::absent(),
            allowedErrorIsAbsolute: Source::absent(),
            numSignErrorsMatched: Source::absent(),
            numPeriodicSetMatchesRequired: Source::absent(),
            caseInsensitiveMatch: Source::absent(),
            matchBlanks: Source::absent(),
            matchPartial: Source::absent(),
        });
        let capped = when_wiring.capped().to_vec();
        let plan = &mut self.tables[t.index()].plans[w.index()];
        plan.set_capped(capped);
        plan.props = when_wiring.finish().0;
        Ok(())
    }

    /// `awarded` of one award: its `credit` times whether it holds.
    #[allow(clippy::too_many_arguments)]
    fn plan_award(
        &mut self,
        t: TemplateId,
        answer_e: ElemId,
        answer_el: NodeId,
        form: &AwardForm,
        (never, several): (bool, bool),
        responses: &mut Vec<((u32, ElemId), ElemId)>,
        (awards, j, credited): (&[ElemId], usize, u8),
        full: &[ElemId],
    ) -> Result<Vec<ReadInput>> {
        let mut wiring = ElemWiring::of(Role::Award.ty());
        let mut reads: Vec<ReadInput> = Vec::new();
        let credit = self.award_credit(t, form.e, &form.attr_els(), &mut wiring)?;
        let (written, credit) = clamp_credit(&mut wiring, credit);
        // The nearest setting holds: the `<when>`'s own, then the award's,
        // then the answer's.
        let mut els: Vec<NodeId> = form.when.iter().map(|&(_, w_el)| w_el).collect();
        els.extend(form.attr_els());
        els.push(answer_el);
        let scope = self.rd.own_row(t, form.e).name_scope;
        let compare = self.compare_attrs(t, scope, &els)?;
        let mut compare = self.with_operands(t, scope, compare, &mut wiring)?;
        compare.beside_full = full.iter().any(|&other| other != form.e);
        let holds = match form.when {
            Some((w, w_el)) => {
                self.rd.refuse_when_elements(t, w_el)?;
                // Each input a `$mi` names has a response, planned once.
                for (m, scope) in form.when_macros(&self.rd, t)? {
                    // Planned when outlining made the responses.
                    let p = match self.rd.when_ref((t, scope, m)) {
                        Some(p) => p,
                        None => self.rd.plan_ref(&mut self.ar, t, scope, m)?,
                    };
                    // With `forAnswer` inputs (ADR 0094), a reference is a
                    // response only where outlining made one (a choice
                    // input's too, #3879).
                    let Some((key, input_type)) = self.rd.for_answer_input(&self.ar, t, p) else {
                        // An input read through its `immediateValue` is one
                        // the award reads, for its own credit (#4453); so is
                        // a fraction input's box by its name (#5821).
                        let r = &self.ar.refs[p.index()];
                        let boxes = r.prop.and_then(|q| {
                            if q.is("immediateValue") {
                                Some(WHOLE)
                            } else {
                                ["numerator", "denominator"]
                                    .map(|name| q.is(name))
                                    .into_iter()
                                    .position(|is| is)
                                    .map(|k| 1 << k)
                            }
                        });
                        if let Some(boxes) = boxes
                            && let Some((rt, x)) = self.rd.static_target(&self.ar, t, p)
                            && rt == t
                            && self
                                .rd
                                .referent_row(rt, x)
                                .component_type
                                .response()
                                .is_some()
                        {
                            add_read(&mut reads, (r.hops, x), boxes);
                        }
                        continue;
                    };
                    add_read(&mut reads, key, WHOLE);
                    if !responses.iter().any(|(k, _)| *k == key)
                        && let Some(r) = self.rd.answer_response(t, answer_e, key)
                    {
                        self.plan_response(t, r, p, input_type);
                        responses.push((key, r));
                    }
                }
                // Each such `$mi` is planned as its response when the
                // condition plans it (`Settled::submitted`). A copied when
                // is planned in the copy, its references read there (ADR
                // 0130): the when is its source's, planned there.
                if form.copied_when() {
                    let nodes = self.rd.value_content_nodes(t, w_el);
                    // A `<math simplify>` read as its content (ADR 0130)
                    // changes nothing an equality by value compares, but
                    // what a symbolic one does: refused there.
                    let d = self.rd.dast;
                    let mut stack = vec![w_el];
                    let mut simplified = false;
                    while let Some(n) = stack.pop() {
                        for &k in d.children(n) {
                            if self.rd.transparent_in_copied_when(k) {
                                simplified |= d.attr(k, "simplify").is_some();
                                stack.push(k);
                            }
                        }
                    }
                    if compare.syntactic && simplified {
                        return Err(Error::Unsupported(
                            "a copy of an award whose <when> holds a <math simplify>, compared symbolically"
                                .into(),
                        ));
                    }
                    let was = std::mem::replace(&mut self.ar.copied_when, true);
                    let port = self.plan_condition_content(t, form.e, &nodes, compare, &mut wiring);
                    self.ar.copied_when = was;
                    port?
                } else {
                    self.plan_when(t, w, w_el, compare)?;
                    self.plan_superseded_whens(t, &form.superseded);
                    wiring.hidden(Source::alias(Arg::Elem(w, when::Props::PORTS.met)))
                }
            }
            None if form.from_text => {
                // A text beside a math input equals no math entered: an
                // error at it, and compared with nothing (ANSWERS-1.3).
                if !never {
                    self.warn_no_math(form.content_el, "text");
                }
                wiring.hidden(Source::constant(0.0))
            }
            None if form.boolean.is_some() => {
                return Err(Error::Unsupported("a <boolean> inside an <award>".into()));
            }
            // A `<list>` that can never earn credit (a list of texts
            // compared with a math input, warned) is compared with nothing.
            None if never
                && form.nodes.iter().any(|&n| {
                    self.rd.dast.kind(n) == crate::dast::NodeKind::Element
                        && self.rd.dast.str(n) == "list"
                }) =>
            {
                wiring.hidden(Source::constant(0.0))
            }
            // One reference to a group showing a `<when>`: that when is
            // the condition (answer.when-condition, #3667), whatever
            // inputs the answer has (#5091).
            None if let Some(w) =
                self.rd
                    .content_group_when(&mut self.ar, t, form.e, &form.nodes) =>
            {
                // A copy of the group, in the award, holds a clone of
                // that when, which the award plans as its own.
                let cloned = self.rd.elem_children(t, form.e).into_iter().find_map(|g| {
                    if !self.rd.referent_row(t, g).component_type.plays(Role::Group) {
                        return None;
                    }
                    self.rd
                        .elem_children(t, g)
                        .into_iter()
                        .find(|&k| self.rd.referent_row(t, k).component_type.plays(Role::When))
                });
                match cloned {
                    Some(cw) => {
                        let w_el = self.rd.referent_row(t, w).node;
                        let compare = self.compare_attrs(t, cw, &[w_el, answer_el])?;
                        self.plan_when(t, cw, w_el, compare)?;
                        wiring.hidden(Source::alias(Arg::Elem(cw, when::Props::PORTS.met)))
                    }
                    None => wiring.hidden(Source::alias(Arg::Elem(w, when::Props::PORTS.met))),
                }
            }
            // Beside several inputs, content that can never earn credit
            // (warned) is compared with nothing (#3667).
            None if several
                && never
                && form.nodes.iter().any(|&n| {
                    self.rd.dast.kind(n) == crate::dast::NodeKind::Element
                        && self.rd.dast.str(n) == "group"
                }) =>
            {
                wiring.hidden(Source::constant(0.0))
            }
            // So too a reference to a boolean, which is one error, at the
            // award, and no type mix besides (#3311).
            None if several && never && self.lone_boolean_ref(t, form.e, &form.nodes) => {
                wiring.hidden(Source::constant(0.0))
            }
            // Beside several inputs, content that can earn credit is one
            // reference to what holds a `<when>` (an iteration of a repeat
            // of whens): the condition it holds (answer.when-condition,
            // #3667).
            None if several && !never => {
                self.plan_condition_content(t, form.e, &form.nodes, compare, &mut wiring)?
            }
            // A collection of texts or booleans compared with a math input
            // can never earn credit: compared with nothing (#3668).
            None if matches!(
                self.rd.answer_inputs_kind(t, answer_e, answer_el),
                Some(
                    crate::compile::read::ValueKind::Math | crate::compile::read::ValueKind::Number
                )
            ) && let Some((kind, at)) =
                self.written_non_math_collection(t, form.e, &form.nodes) =>
            {
                for n in at {
                    self.warn_no_math(n, kind);
                }
                wiring.hidden(Source::constant(0.0))
            }
            // A `<collect>` with no `componentType`, an error at it, is
            // compared with nothing (#3668).
            None if self.lone_untyped_collect(&form.nodes) => wiring.hidden(Source::constant(0.0)),
            None if let Some((k, branches)) = self.lone_conditional(t, form.e, &form.nodes) => {
                // The content of the case shown (CHOICES-1.8, #5218): each
                // case's compared, the comparison of the shown one picked,
                // none while no case holds.
                let mut els = form.attr_els();
                if !els.contains(&form.content_el) {
                    els.insert(0, form.content_el);
                }
                els.push(answer_el);
                let ty = self.rd.own_row(t, k).component_type;
                let choice = self.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(k)],
                    RefProp::named(ty, "choice"),
                    RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
                ));
                let pick = wiring.hidden(Source::op(
                    OpSpec::Add,
                    vec![Arg::Ref(choice, Sel::Whole), Arg::Const(1.0)],
                ));
                let mut args = vec![pick, wiring.hidden(Source::constant(0.0))];
                for nodes in &branches {
                    if form.content_el == form.el {
                        self.warn_dangling(form.el, nodes);
                    }
                    let id = self.answer_math(t, form.e, &els, nodes)?;
                    let correct = wiring.hidden(Source::sym_expr(id, Post::None));
                    let submitted = Arg::Elem(answer_e, answer::Props::PORTS.submitted);
                    let sides = [submitted, Arg::Own(correct)];
                    let at = (t, scope, form.e);
                    let compared = self.content_compared(at, nodes, compare, &mut wiring, sides)?;
                    args.push(wiring.hidden(compared));
                }
                let n = crate::limits::byte(args.len() - 1);
                wiring.hidden(Source::vector(VecOp::Choose { n }, args))
            }
            None => {
                // Read as a `<math>` that is its content says, else the
                // award, else its answer (ADR 0098, #3704).
                let mut els = form.attr_els();
                if !els.contains(&form.content_el) {
                    els.insert(0, form.content_el);
                }
                els.push(answer_el);
                // As an answer's own content; a `<math>` in it warns at
                // itself (answer.compare).
                if form.content_el == form.el {
                    self.warn_dangling(form.el, &form.nodes);
                }
                let at = form.content_el;
                match self.answer_math_read_at(t, form.e, &els, &form.nodes, at)? {
                    None => wiring.hidden(Source::constant(0.0)),
                    Some(id) => {
                        let correct = wiring.hidden(Source::sym_expr(id, Post::None));
                        let mut sides = [
                            Arg::Elem(answer_e, answer::Props::PORTS.submitted),
                            Arg::Own(correct),
                        ];
                        // A subset of the reals is compared as the set it is (#5542).
                        if let Some(v) = self.math_subset_variable(t, id) {
                            sides = sides.map(|s| Arg::Own(as_subset(&mut wiring, s, v)));
                        }
                        let at = (t, scope, form.e);
                        let compared =
                            self.content_compared(at, &form.nodes, compare, &mut wiring, sides)?;
                        wiring.hidden(compared)
                    }
                }
            }
        };
        // One held in a case or an option is there while that is (#3709).
        let own = self.rd.own_row(t, form.e).written();
        let holds = match self
            .rd
            .dast
            .attr_peek(own, crate::dast::held_awards::SHOWN_WHEN)
        {
            Some(when) => {
                let when = self.rd.dast.attr_children(when);
                self.caps_live_items((t, form.e, form.e), when, &mut wiring)?;
                let there = self.plan_condition(t, form.e, &mut wiring, when)?;
                wiring.hidden(Source::computed(OpSpec::Mul, vec![there, holds]))
            }
            None => holds,
        };
        self.check_references_are_responses(t, answer_e, form)?;
        let feedback = self.award_feedback(t, form.e, &form.attr_els(), &mut wiring)?;
        let awarded = award_awarded(&mut wiring, answer_e, awards, j, credited);
        wiring.set_public_sources(award::Props {
            credit,
            writtenCredit: written,
            fractionSatisfied: Source::given(0.0),
            fractionSatisfiedIfSubmit: if never {
                Source::constant(0.0)
            } else {
                Source::own(holds)
            },
            creditAchieved: Source::given(0.0),
            awarded: Source::given(0.0),
            creditAchievedIfSubmit: Source::computed(
                OpSpec::Mul,
                vec![
                    award::Props::PORTS.credit,
                    award::Props::PORTS.fractionSatisfiedIfSubmit,
                ],
            ),
            awardedIfSubmit: awarded,
            feedbackText: feedback.text,
            numFeedbacks: feedback.count,
            feedback: feedback.first,
            feedbacks: feedback.all,
            feedbackEntries: feedback.entries,
            matchPartial: Source::absent(),
            symbolicEquality: Source::absent(),
            expandOnCompare: Source::absent(),
            simplifyOnCompare: Source::absent(),
            unorderedCompare: Source::absent(),
            matchByExactPositions: Source::absent(),
            allowedErrorInNumbers: Source::absent(),
            includeErrorInNumberExponents: Source::absent(),
            allowedErrorIsAbsolute: Source::absent(),
            numSignErrorsMatched: Source::absent(),
            numPeriodicSetMatchesRequired: Source::absent(),
            caseInsensitiveMatch: Source::absent(),
            matchBlanks: Source::absent(),
            splitSymbols: Source::absent(),
            parseScientificNotation: Source::absent(),
        });
        let capped = wiring.capped().to_vec();
        let plan = &mut self.tables[t.index()].plans[form.e.index()];
        plan.set_capped(capped);
        plan.props = wiring.finish().0;
        Ok(reads)
    }

    /// Each input's own credit, for an answer that colors its inputs
    /// separately (`colorInputsSeparately`, ADR 0077), as the current
    /// core's `creditAchievedPerInput`: for each response its awards'
    /// `<when>`s read (`reads`, per award, the inputs it reads), the most
    /// that the awards reading it which the answer credits earn
    /// (`Reduction::AwardCredited`) over the most they give, in its
    /// `creditAchieved`. A response no award reads keeps none, as does one
    /// whose awards give nothing (a renderer then shows the answer's). A
    /// fraction input's is its numerator's, by the awards that read that or
    /// the fraction, its denominator's in `denominatorCredit` (#5821).
    fn plan_input_credits(
        &mut self,
        t: TemplateId,
        (answer_e, answer_el): (ElemId, NodeId),
        awards: &[ElemId],
        reads: &[Vec<ReadInput>],
        responses: &[((u32, ElemId), ElemId)],
        credited: u8,
    ) -> Result<()> {
        let m = awards.len();
        if 2 * m + 1 > MAX_VEC_IN {
            return Err(Error::Unsupported(format!(
                "<answer colorInputsSeparately> with more than {} <award>s",
                MAX_VEC_IN / 2
            )));
        }
        let at = award::Props::PORTS;
        let matching = self.awards_matching_blanks(t, answer_e, answer_el, awards)?;
        for &(key, r) in responses {
            // The awards that read a box of it: its one, or its numerator
            // and its denominator.
            let reading = |of: u8| -> Vec<usize> {
                (0..m)
                    .filter(|&j| {
                        reads[j]
                            .iter()
                            .any(|&(k, boxes)| k == key && boxes & of != 0)
                    })
                    .collect()
            };
            if reading(WHOLE).is_empty() {
                continue;
            }
            // Told apart only where an award reads one of the two.
            let apart = reads
                .iter()
                .flatten()
                .any(|&(k, boxes)| k == key && boxes != WHOLE);
            let planned = std::mem::take(&mut self.tables[t.index()].plans[r.index()].props);
            let mut w = ElemWiring::of(Role::Response.ty());
            // Whether each award matches blanks, where a value says.
            let mut blanks = vec![None; m];
            for (j, matching) in matching.iter().enumerate() {
                if let OnOff::Live(live) = *matching {
                    let scope = self.rd.owned_row(t, answer_e, awards[j]).name_scope;
                    blanks[j] = Some(self.live_port(t, scope, live, &mut w)?);
                }
            }
            let mut every = Vec::with_capacity(2 * m + 1);
            if credited == 0 {
                every.push(credited_count(&mut w, answer_e));
            }
            for &a in awards {
                every.push(award_earned(&mut w, a));
            }
            for &a in awards {
                every.push(w.hidden(Source::alias(Arg::Elem(a, at.fractionSatisfiedIfSubmit))));
            }
            let mut credit_of = |reading: Vec<usize>| -> Source {
                let (mut earned, mut most) = (None, None);
                for j in reading {
                    let credited_j = w.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Reduce {
                            op: crate::program::Reduction::AwardCredited {
                                k: credited,
                                j: byte(j),
                            },
                            n: byte(every.len()),
                        }),
                        every.clone(),
                    ));
                    // Nothing entered earns nothing (ANSWERS-1.9).
                    let credited_j = if matches!(matching[j], OnOff::Is(true)) {
                        credited_j
                    } else {
                        let entered = Arg::Elem(answer_e, answer::Props::PORTS.entered);
                        let mut entered = w.hidden(Source::alias(entered));
                        if let Some(on) = blanks[j] {
                            entered = w.hidden(Source::computed(OpSpec::Max, vec![entered, on]));
                        }
                        w.hidden(Source::computed(OpSpec::Mul, vec![credited_j, entered]))
                    };
                    let gives = w.hidden(Source::alias(Arg::Elem(awards[j], at.credit)));
                    let mut fold = |acc: Option<Port>, p: Port| {
                        Some(match acc {
                            None => p,
                            Some(b) => w.hidden(Source::computed(OpSpec::Max, vec![b, p])),
                        })
                    };
                    earned = fold(earned, credited_j);
                    most = fold(most, gives);
                }
                match (earned, most) {
                    (Some(earned), Some(most)) => Source::computed(OpSpec::Div, vec![earned, most]),
                    // No award reads it: the answer's.
                    _ => Source::absent(),
                }
            };
            let (credit, denominator) = if apart {
                (credit_of(reading(1)), credit_of(reading(2)))
            } else {
                let both = Source::own(response::Props::PORTS.creditAchieved);
                (credit_of(reading(WHOLE)), both)
            };
            let mut planned = planned.into_iter();
            let mut next = || planned.next().unwrap_or_else(Source::absent);
            let (response, submitted, value) = (next(), next(), next());
            let recorded = planned
                .nth(response::Props::AT.recorded - response::Props::AT.creditAchieved)
                .unwrap_or_else(Source::absent);
            w.set_public_sources(response::Props {
                response,
                submitted,
                value,
                creditAchieved: credit,
                denominatorCredit: denominator,
                recorded,
            });
            self.tables[t.index()].plans[r.index()].props = w.finish().0;
        }
        Ok(())
    }

    /// `referencesAreResponses="$mi1 $mi2"` on an award (ADR 0077): each
    /// reference an input or a value its `<when>` or its content reads,
    /// which outlining made a response. A reference to anything else is
    /// refused.
    fn check_references_are_responses(
        &mut self,
        t: TemplateId,
        answer_e: ElemId,
        form: &AwardForm,
    ) -> Result<()> {
        let d = self.rd.dast;
        let Some(a) = form
            .attr_els()
            .into_iter()
            .find_map(|el| d.attr(el, "referencesAreResponses"))
        else {
            return Ok(());
        };
        let refused = || {
            Error::Unsupported(
                "<award referencesAreResponses> naming other than an input or a value it reads"
                    .into(),
            )
        };
        // A value that is no input is recorded by a response of its own
        // (ADR 0098), which outlining made for it. A reference through an
        // index is one only where a when reads it by the same path, and is
        // no response, nor refused, where none does (#3679).
        // Written as text alone, with no reference (`"n1 n2"`): it names
        // nothing, an error at it, and the answer works as if it weren't
        // written (DIAGNOSTICS-2.8, #5234).
        let children = d.attr_children(a);
        if !children.is_empty()
            && children.iter().all(|&n| d.kind(n) == NodeKind::Text)
            && children.iter().any(|&n| !d.str(n).trim().is_empty())
        {
            let text: String = children.iter().map(|&n| d.str(n)).collect();
            let el = (form.attr_els().into_iter())
                .find(|&el| d.attr_peek(el, "referencesAreResponses").is_some())
                .unwrap_or(NodeId::NONE);
            if el != NodeId::NONE {
                let mut error = crate::diagnostics::Diagnostic::warning(
                    "doenet-e0113",
                    Some(el),
                    format!(
                        "`referencesAreResponses` is `{}`, which names nothing: write each response as a reference, such as `$mi`. It is read as not written.",
                        text.trim()
                    ),
                );
                error.kind = crate::diagnostics::Kind::Error;
                error.attribute = Some("referencesAreResponses".to_string());
                error.args = crate::diagnostics::texts(vec![("value", text.trim().to_string())]);
                self.ar.report(error);
            }
            return Ok(());
        }
        let values: Vec<ValueKey> = self
            .rd
            .value_responses_of(t, answer_e)
            .iter()
            .filter_map(|&(p, _)| {
                (self.rd.value_key(&self.ar, t, p))
                    .or_else(|| self.rd.considered_key(&self.ar, t, p))
                    .or_else(|| self.rd.entries_key(&self.ar, t, p))
            })
            .collect();
        for &n in d.attr_children(a) {
            match d.kind(n) {
                // One a `<list>` in the when holds alone: the list is its
                // response (#3668).
                NodeKind::Macro if self.rd.response_as_list(n) => {}
                NodeKind::Macro => {
                    let p = self.rd.plan_ref(&mut self.ar, t, form.e, n)?;
                    let p = self.rd.through_groups_of_one(&mut self.ar, t, p)?;
                    let named = self.rd.input_named(&self.ar, t, p);
                    // An input no when reads by a reference, as one a
                    // `<math extend>` in a when reads (#3679), is a response
                    // outlining made all the same; one no reference in a
                    // when names is none, nor refused (#3705).
                    let input = named.is_some();
                    // A list, one response holding it (#5323).
                    let list = || {
                        (self.rd.considered_key(&self.ar, t, p))
                            .or_else(|| self.rd.entries_key(&self.ar, t, p))
                            .is_some_and(|v| values.contains(&v))
                    };
                    let value = named.is_none()
                        && (self.rd.value_key(&self.ar, t, p).is_some_and(|v| {
                            matches!(v, ValueKey::Path(_)) || values.contains(&v)
                        }) || list());
                    if !input && !value {
                        return Err(refused());
                    }
                }
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Other => {}
                _ => return Err(refused()),
            }
        }
        Ok(())
    }

    /// Refuse a `<considerAsResponses>` `k` of answer `e` that names
    /// other than an input the answer records or a value it records (ADR
    /// 0098): a list of texts, or a structure.
    fn check_considered(
        &mut self,
        t: TemplateId,
        answer_e: ElemId,
        k: ElemId,
        responses: &[((u32, ElemId), ElemId)],
    ) -> Result<()> {
        let d = self.rd.dast;
        let refused = || {
            Error::Unsupported(
                "a <considerAsResponses> naming other than an input, a point, number, boolean, text or math, or a list"
                    .into(),
            )
        };
        // A value's response, as outlining keyed it: an entry of a list
        // (`$tl[2]`) by its path (#3679).
        let values: Vec<ValueKey> = self
            .rd
            .value_responses_of(t, answer_e)
            .iter()
            .filter_map(|&(p, _)| {
                (self.rd.considered_key(&self.ar, t, p))
                    .or_else(|| self.rd.entries_key(&self.ar, t, p))
            })
            .collect();
        let node = self.rd.owned_row(t, answer_e, k).written();
        for &n in d.children(node) {
            match d.kind(n) {
                NodeKind::Macro => {
                    let p = self.rd.plan_ref(&mut self.ar, t, k, n)?;
                    // A reference that names nothing is an error at it,
                    // reported where it is written; no response.
                    if self.ar.refs[p.index()].names_nothing() {
                        continue;
                    }
                    let p = self.rd.through_groups_of_one(&mut self.ar, t, p)?;
                    let named = self.rd.input_named(&self.ar, t, p);
                    let input =
                        named.is_some_and(|(key, _)| responses.iter().any(|(k, _)| *k == key));
                    // A conditional's cases of one each: the shown one.
                    let q = self.rd.through_cases_of_ones(&mut self.ar, t, p);
                    let q = self.rd.as_recorded(&mut self.ar, t, q);
                    let value = named.is_none()
                        && (self.rd.considered_key(&self.ar, t, q))
                            .or_else(|| self.rd.entries_key(&self.ar, t, q))
                            .is_some_and(|v| values.contains(&v));
                    // An input in an iteration of a `<repeat>` in the
                    // answer, a response per iteration (ANSWERS-1.2).
                    // So is each a repeat named whole holds.
                    let iteration = !self
                        .rd
                        .iteration_inputs(&self.ar, t, answer_e, p)
                        .is_empty();
                    if !input && !value && !iteration {
                        return Err(refused());
                    }
                }
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Other => {}
                // A `<repeat>` whose body is references, and components of
                // one value: each a response per iteration (#3680, #3412).
                NodeKind::Element
                    if self
                        .rd
                        .considered_repeats_of(t, answer_e)
                        .iter()
                        .any(|(x, tb, _)| {
                            self.rd.owned_row(t, answer_e, *x).written() == n
                                && d.children(n).iter().all(|&c| {
                                    d.kind(c) == NodeKind::Macro
                                        || self.rd.is_blank(c)
                                        || self.rd.one_value_elem(*tb, c).is_some()
                                })
                        }) => {}
                // A `<conditionalContent>` whose cases hold one element
                // each of one type, a response of the shown one (#3680),
                // or one boxed for cases of several types (CHOICES-1.5).
                NodeKind::Element
                    if self.rd.elem_children(t, k).into_iter().any(|x| {
                        self.rd.owned_row(t, answer_e, x).node == n
                            && (self.rd.cases_of_ones(t, x).is_some()
                                || self.tables[t.index()].is_box(x))
                    }) => {}
                // A component written in it: a response of its value,
                // which outlining made where it is one value (#3680).
                NodeKind::Element
                    if self.rd.elem_children(t, k).into_iter().any(|x| {
                        let row = self.rd.owned_row(t, answer_e, x);
                        row.written() == n
                            && row.component_type.structure_kind().is_none()
                            // A list outlining made no response of.
                            && (!matches!(
                                row.component_type.type_decl(),
                                crate::components::TypeDecl::ListOf(_)
                            ) || self
                                .rd
                                .value_responses_of(t, answer_e)
                                .iter()
                                .any(|&(p, _)| {
                                    self.rd.static_target(&self.ar, t, p) == Some((t, x))
                                }))
                            && (row.component_type.default_prop().is_some()
                                || row.component_type.shows_equation()
                                // What an answer records of one with no
                                // value (a polygon's, #3680).
                                || row.component_type.prop_index("responseText").is_some())
                    }) => {}
                _ => return Err(refused()),
            }
        }
        Ok(())
    }

    /// The awards `forms` of the answer at `el` that can give full credit:
    /// one whose `credit` isn't written, is 1 or more or can change, and
    /// which no comparison of one value with a list limits to a part or to
    /// none (LISTS-1.7), its content's with a `plain` input among them.
    /// Asked, and so worked out, only of several with `matchPartial`.
    fn awards_giving_all(
        &mut self,
        t: TemplateId,
        el: NodeId,
        forms: &[AwardForm],
        plain: bool,
    ) -> Vec<ElemId> {
        let d = self.rd.dast;
        let partial = |f: &AwardForm| {
            (f.when.iter().map(|&(_, w)| w))
                .chain(f.attr_els())
                .chain([el])
                .any(|n| d.attr(n, "matchPartial").is_some())
        };
        if forms.len() < 2 || !forms.iter().any(partial) {
            return Vec::new();
        }
        let mut all = Vec::new();
        for form in forms {
            let credit = (form.attr_els().iter()).find_map(|&n| d.attr(n, "credit"));
            let part = credit
                .and_then(|c| self.rd.attr_text(c))
                .and_then(|s| (s.trim().parse().ok()).or_else(|| constant_number(s.trim())))
                .is_some_and(|v: f64| v < 1.0);
            let scope = self.rd.own_row(t, form.e).name_scope;
            let holds = match form.when {
                Some((_, when)) => self.condition_can_hold(t, scope, d.children(when)),
                None => {
                    !plain
                        || !self.content_is_list(t, scope, &form.nodes)
                        || self.content_can_hold(t, scope, &form.nodes)
                }
            };
            if !part && holds {
                all.push(form.e);
            }
        }
        all
    }

    /// An award's `credit`: what the attribute says (1 without one), which
    /// is not state, so a literal is a constant.
    fn award_credit(
        &mut self,
        t: TemplateId,
        a: ElemId,
        els: &[NodeId],
        wiring: &mut ElemWiring,
    ) -> Result<Source> {
        let d = self.rd.dast;
        Ok(match els.iter().find_map(|&el| d.attr(el, "credit")) {
            // Literal math (`1/6`): its number, as the current core
            // evaluates a credit (ADR 0077). A given, as a choice's
            // credit, so a write sets it (#3758).
            Some(c)
                if let Some(v) = self
                    .rd
                    .attr_text(c)
                    .and_then(|text| constant_number(text.trim())) =>
            {
                Source::given(v)
            }
            // A comparison (`$mi > 2`): the boolean it is, 1 or 0, as the
            // current core reads a credit (VALUES, "credit takes a
            // boolean").
            // So is one of logic (`$t and not $f`, #3759).
            Some(c)
                if d.attr_children(c).iter().any(|&n| {
                    d.kind(n) == NodeKind::Text && super::ctx::reads_as_condition(d.str(n))
                }) =>
            {
                let nodes = d.attr_children(c).to_vec();
                let port = self.plan_condition(t, a, wiring, &nodes)?;
                Source::alias(Arg::Own(port))
            }
            // Text alone that is no number (`credit="abc"`): no credit,
            // a warning at it (#3734).
            Some(c)
                if d.attr_children(c)
                    .iter()
                    .all(|&n| d.kind(n) == NodeKind::Text)
                    && self.rd.attr_text(c).is_some_and(|t| {
                        let t = t.trim();
                        // `true` and `false` are a boolean credit, 1 or 0.
                        !t.is_empty()
                            && t.parse::<f64>().is_err()
                            && !t.eq_ignore_ascii_case("true")
                            && !t.eq_ignore_ascii_case("false")
                    }) =>
            {
                let value = self.rd.attr_text(c).unwrap_or_default().trim().to_string();
                let at = els
                    .iter()
                    .copied()
                    .find(|&el| d.attr_peek(el, "credit").is_some())
                    .unwrap_or(NodeId::NONE);
                let tag = d.str(at).to_string();
                let warning = crate::diagnostics::credit_not_a_number_written(at, tag, value);
                self.ar.warnings.push(warning);
                Source::given(0.0)
            }
            Some(c) => {
                let nodes = d.attr_children(c);
                let v = (self.rd).plan_value(&mut self.ar, t, a, "credit", nodes, None)?;
                // A text is the number it spells, else no credit (#5739).
                let v = self.rd.number_of_text_ref(&mut self.ar, t, v);
                if let Some(&at) = els.iter().find(|&&el| d.attr_peek(el, "credit").is_some()) {
                    self.rd.warn_credit_of_blank(&mut self.ar, t, at, &v);
                    self.rd.note_credit(&mut self.ar, at, &v);
                    crate::compile::diagnostics::credit_out_of_range(&mut self.ar, d, at);
                }
                v
            }
            None => Source::given(1.0),
        })
    }

    /// Each response outlining made in answer `e` of template `t` that is
    /// not planned yet (one for an input written in it that its awards
    /// read none of, ANSWERS-1.2): its input's live value, and the copy a
    /// submit takes.
    fn plan_written_responses(
        &mut self,
        t: TemplateId,
        e: ElemId,
        responses: &mut Vec<((u32, ElemId), ElemId)>,
    ) {
        for &(key, r) in self.rd.answer_responses_of(t, e) {
            if responses.iter().any(|&(k, _)| k == key) {
                continue;
            }
            // An input outside the answer, which a `referencesAreResponses`
            // names, is no row of the answer's.
            let rt = self.rd.template_up(t, key.0);
            let input_type = self.rd.referent_row(rt, key.1).component_type;
            if input_type.response().is_none() {
                continue;
            }
            let p = self.ar.push_ref(RefPlan::made(
                key.0,
                vec![Step::Elem(key.1)],
                None,
                RefDisplay::Spelled("(an input written in this answer)".into()),
            ));
            self.plan_response(t, r, p, input_type);
            responses.push((key, r));
        }
    }

    /// Whether each of `awards`, of answer `e` (written at `el`), matches
    /// blanks: its own `matchBlanks`, or else the answer's.
    fn awards_matching_blanks(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        awards: &[ElemId],
    ) -> Result<Vec<OnOff>> {
        awards
            .iter()
            .map(|&a| {
                let row = self.rd.owned_row(t, e, a);
                let (node, scope) = (row.node, row.name_scope);
                self.on_off(t, scope, &[node, el], "matchBlanks")
            })
            .collect()
    }

    /// The credit `awards`, of answer `e` (written at `el`), earn with
    /// nothing entered: that of those with `matchBlanks`, their own or else
    /// the answer's (ANSWERS-1.9). None where they are as the answer says.
    fn credit_despite_blank(
        &mut self,
        wiring: &mut ElemWiring,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        awards: &[ElemId],
        credited: u8,
    ) -> Result<Option<Port>> {
        let scope = self.rd.own_row(t, e).name_scope;
        let answers = self.on_off(t, scope, &[el], "matchBlanks")?;
        let matching = self.awards_matching_blanks(t, e, el, awards)?;
        if let OnOff::Is(answers) = answers
            && (matching.iter()).all(|m| matches!(m, OnOff::Is(on) if *on == answers))
        {
            return Ok(None);
        }
        let mut earned = Vec::with_capacity(awards.len());
        for (&a, matching) in awards.iter().zip(matching) {
            match matching {
                OnOff::Is(false) => {}
                OnOff::Is(true) => earned.push(award_earned(wiring, a)),
                OnOff::Live(live) => {
                    let scope = self.rd.owned_row(t, e, a).name_scope;
                    let on = self.live_port(t, scope, live, wiring)?;
                    let one = award_earned(wiring, a);
                    earned.push(wiring.hidden(Source::computed(OpSpec::Mul, vec![one, on])));
                }
            }
        }
        Ok(Some(match earned.is_empty() {
            true => wiring.hidden(Source::constant(0.0)),
            false => credited_of(wiring, earned, credited),
        }))
    }

    /// The responses answer `e` of template `t` owns in the iterations of
    /// a `<repeat>` in it, one per input of its body (ANSWERS-1.2): each
    /// that iteration's input's live value, and the copy a submit takes.
    pub(super) fn plan_iteration_responses(&mut self, t: TemplateId, e: ElemId) {
        let mine: Vec<(TemplateId, ElemId, ElemId)> =
            self.rd.iteration_responses_of(t, e).collect();
        for (tb, x, r) in mine {
            let input_type = self.rd.referent_row(tb, x).component_type;
            let p = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(x)],
                None,
                RefDisplay::Spelled("(an input in this answer's repeat)".into()),
            ));
            self.plan_response(tb, r, p, input_type);
        }
    }

    /// The `response` outlining made in answer `e` for the input `key`
    /// names.
    fn outlined_response(&self, t: TemplateId, e: ElemId, key: (u32, ElemId)) -> Result<ElemId> {
        self.rd
            .answer_response(t, e, key)
            .ok_or_else(|| Error::Internal("a response outlining did not make".into()))
    }

    /// What a host is told of the value reference `p` reads, recorded by an
    /// answer: its type, and after a space the name of the component it is
    /// the value of, where it is a component's own value (TYPES-2.2,
    /// ANSWERS-1.2). None where the type isn't known when compiled.
    fn recorded_as(&mut self, t: TemplateId, p: RefId) -> Option<StrId> {
        use crate::compile::read::Typed;
        use crate::components::PropType;
        let read = match self.rd.ref_type(&self.ar, t, p) {
            Typed::Is(read) => read,
            _ => return None,
        };
        let plan = &self.ar.refs[p.index()];
        let node = plan.node;
        let iterated = plan.prop.is_none()
            && plan.entries.is_empty()
            && plan.steps.iter().any(|s| matches!(s, Step::Iter(_)));
        let whole = (plan.prop.is_none() && plan.entries.is_empty())
            .then(|| self.rd.static_target(&self.ar, t, p))
            .flatten()
            .map(|(rt, x)| self.rd.own_row(rt, x));
        let mut told = match (read, whole, plan.prop) {
            // Held as its equation.
            (PropType::Is(ty), ..) if ty.shows_equation() => "math".to_string(),
            // A value of several parts, by its tag, as that core has it.
            (_, Some(row), _) if matches!(row.component_type.tag(), "matrix" | "interval") => {
                row.component_type.tag().to_string()
            }
            // A coordinate and a slope are maths in that core, and a point's
            // `coords` their own type.
            (PropType::Is(_), _, Some(prop)) if is_math_there(&prop.name()) => "math".to_string(),
            (_, _, Some(prop)) if prop.name() == "coords" => "coords".to_string(),
            (PropType::Is(ty), ..) => ty.tag().to_string(),
            // A property's entries are a response each in that core.
            (PropType::ListOf(ty), _, Some(_)) => format!("each {}", ty.tag()),
            // There is no list tag of anything else.
            (PropType::ListOf(ty), ..) => match ty.tag() {
                "number" | "integer" => "numberList",
                "text" => "textList",
                "boolean" => "booleanList",
                _ => "mathList",
            }
            .to_string(),
            _ => return None,
        };
        // An object drawn, a function and a list have no value of their own
        // there, so no name is told.
        let valued = |ty: ComponentType| {
            !ty.shows_equation()
                && ty.tag() != "function"
                && !matches!(told.as_str(), "point" | "vector")
                && !told.ends_with("List")
        };
        let d = self.rd.dast;
        if let Some(&name) = self.rd.marked_name(node) {
            told.push(' ');
            told.push_str(d.strings.get(name));
        } else if let Some(row) = whole.filter(|row| valued(row.component_type)) {
            if row.name != StrId::NONE {
                told.push(' ');
                told.push_str(d.strings.get(row.name));
            }
        } else if iterated && node != NodeId::NONE && d.kind(node) == crate::dast::NodeKind::Macro {
            // By an iteration the DoenetML fixes (`$r[2].m`), as written.
            let written = d.macro_written(node).to_string();
            if !written.contains('$') {
                told.push(' ');
                told.push_str(&written);
            }
        }
        Some(self.ar.intern_literal(self.rd.dast, &told))
    }

    /// Response `r` for the value reference `p` reads (ADR 0098): a
    /// number or a boolean as it is, a math or a point as an expression (a
    /// point's the tuple of its coordinates), the submitted copy one of
    /// the same, and the copy's value.
    fn plan_value_response(&mut self, t: TemplateId, r: ElemId, p: RefId) -> Result<()> {
        if let Some(items) = self.rd.entry_response(t, r) {
            self.plan_entry_response(t, r, items, None);
            return Ok(());
        }
        // Past an end the DoenetML fixes (`$l[3] = c` alone in a condition),
        // an error where it is written, though it is recorded as missing
        // (DIAGNOSTICS-2.7, #2674).
        self.error_past_fixed_end(t, p);
        // A list of texts or booleans is held entry by entry, where the
        // DoenetML gives its count.
        if self.rd.lists_words(&self.ar, t, p) {
            if let super::lists::Splice::Entries(n) = self.splice(t, r, p)
                && n < crate::limits::MAX_VEC_IN
            {
                let items: Vec<RefId> = (1..=n).map(|k| self.entry_ref(t, p, k)).collect();
                self.plan_entry_response(t, r, &items, None);
                return Ok(());
            }
            // One whose count only the run knows: the first entries of it,
            // each past its end missing, and none of those recorded.
            let record = self.parsed.record(t, r)?;
            let mut ctx = super::ctx::PlanCtx::new(self, t, r, record, Vec::new(), None);
            let cap = ctx.live_cap().min(crate::limits::MAX_VEC_IN - 1);
            let live = ctx.capped_items(p, cap).or_else(|| {
                let (count, items, _) = ctx.collect_items_shown(p, cap, false)?;
                Some((super::lists::LiveCount::of(count), items))
            });
            if let Some((count, items)) = live.filter(|(_, items)| !items.is_empty()) {
                self.plan_entry_response(t, r, &items, Some((count, cap)));
                return Ok(());
            }
            let untold = self.ar.intern_literal(self.rd.dast, "untold");
            self.tables[t.index()].plans[r.index()].props = response::Props {
                response: Source::Leaf(Leaf::missing_text()),
                submitted: Source::Leaf(Leaf::missing_text()),
                value: Source::Leaf(Leaf::missing_text()),
                creditAchieved: Source::absent(),
                denominatorCredit: Source::absent(),
                recorded: Source::Leaf(Leaf::GivenText(Some(untold))),
            }
            .into_vec();
            return Ok(());
        }
        let recorded = Source::Leaf(Leaf::GivenText(self.recorded_as(t, p)));
        // A line: its equation, as a math reads it (#4481).
        let object = self.rd.object_read(&self.ar, t, p);
        let p = match object.and_then(|(_, _, ty)| RefProp::named(ty, "equation")) {
            Some(equation) => {
                let mut plan = self.ar.refs[p.index()].clone();
                plan.prop = Some(equation);
                self.ar.push_ref(plan)
            }
            None => p,
        };
        let at = response::Props::PORTS;
        // What a `<collect isResponse>` collects, read whole: the list of
        // their values (#3668).
        let kind = self.recorded_kind(t, p);
        // The element a whole reference to an input names, through a
        // case's interface the one in the case the name finds, and its
        // type: a list input's response is a list of none where none is
        // (one in a case not shown, ANSWERS-1.2, #3681), not the blank.
        let named_input = {
            let r = &self.ar.refs[p.index()];
            match self.rd.ref_target(&self.ar, t, p) {
                Ok((Some(ty), Some(last))) if r.prop.is_none() && r.entries.is_empty() => {
                    let at = match r.steps.last() {
                        Some(Step::Iface(cid, id)) => self.rd.iface_path_target(*cid, id),
                        _ => Some(last),
                    };
                    at.and_then(|(rt, re)| self.rd.outlined_elem(rt, re).ok())
                        .map(|el| (ty, el.node))
                        .filter(|&(_, node)| node != NodeId::NONE)
                }
                _ => None,
            }
        };
        let list_input = |attr: &str, ok: fn(ComponentType) -> bool| {
            named_input.is_some_and(|(ty, node)| ok(ty) && self.rd.attr_on(node, attr))
        };
        let props = match kind {
            Some(ValueKind::Number | ValueKind::Boolean) => response::Props {
                // A boolean with no value is false (VALUES-1.3).
                response: if kind == Some(ValueKind::Boolean) {
                    Source::op(
                        OpSpec::Truthy,
                        vec![Arg::Ref(p, crate::compile::ir::Sel::Whole)],
                    )
                } else {
                    Source::reference(p)
                },
                // Nothing submitted yet: the missing value, shown blank.
                submitted: Source::given(crate::program::MISSING),
                value: Source::own(at.submitted),
                creditAchieved: Source::absent(),
                denominatorCredit: Source::absent(),
                recorded: recorded.clone(),
            },
            // A list (`<list isResponse>`), one math holding its values
            // (#3668), as a list reads in math.
            Some(ValueKind::Math | ValueKind::Point | ValueKind::List) => {
                let id = self.ar.arena.push(Expr::Cell(p));
                self.ar.sym_text.insert(id, SymText::Leaf(p));
                let list_input = self.names_list_input(t, p);
                let response = if list_input {
                    // Its math, as an input written in the answer is read:
                    // whole, it is a number, which a list is not.
                    let mut held = self.ar.refs[p.index()].clone();
                    held.prop = named_input
                        .and_then(|(ty, _)| Some((ty, ty.response()?.prop())))
                        .map(|(ty, at)| RefProp::of(ty, PropSel::At(PropAt::Position(at))));
                    let held = self.ar.push_ref(held);
                    empty_list_if_missing(Arg::Ref(held, crate::compile::ir::Sel::Whole))
                } else {
                    Source::sym_expr(id, Post::None)
                };
                response::Props {
                    response,
                    submitted: Source::Leaf(Leaf::given_math(None)),
                    value: Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.submitted]),
                    creditAchieved: Source::absent(),
                    denominatorCredit: Source::absent(),
                    recorded: recorded.clone(),
                }
            }
            // A text (a `<label>`'s, a `<text>`'s), its submitted copy a
            // text (ANSWERS-2.1).
            Some(ValueKind::Text) => response::Props {
                // A choice input selecting several: the empty text where
                // it is not shown (#3681).
                response: if list_input("selectMultiple", crate::components::is_choice_input) {
                    Source::op(
                        OpSpec::Sym(SymKind::EmptyIfMissing { text: true }),
                        vec![Arg::Ref(p, crate::compile::ir::Sel::Whole)],
                    )
                } else if named_input.is_some_and(|(ty, _)| crate::components::is_choice_input(ty))
                {
                    // One selecting one: the blank while none is chosen
                    // (#3706).
                    Source::op(
                        OpSpec::Sym(SymKind::TextOnBlank),
                        vec![
                            Arg::Ref(p, crate::compile::ir::Sel::Whole),
                            Arg::Const(crate::program::MISSING),
                        ],
                    )
                } else {
                    Source::reference(p)
                },
                // Nothing submitted yet: the missing value, shown blank.
                submitted: Source::Leaf(Leaf::missing_text()),
                value: Source::own(at.submitted),
                creditAchieved: Source::absent(),
                denominatorCredit: Source::absent(),
                recorded: recorded.clone(),
            },
            _ => {
                return Err(Error::Unsupported("a response that is a list".into()));
            }
        };
        let plan = &mut self.tables[t.index()].plans[r.index()];
        plan.props = props.into_vec();
        // Named, it is true or false, as a boolean input's response is.
        if kind == Some(ValueKind::Boolean) {
            plan.reads_as = Some(Role::BooleanValue.ty());
        }
        Ok(())
    }

    /// Response `r` for a list of texts marked isResponse, written as the
    /// references `items` (#3668): its entries, live and as submitted (the
    /// missing text until a submit), one cell each, and its `response` and
    /// `submitted` the entries joined by commas, as the texts of several
    /// choices are.
    /// `live` is, of one whose count only the run knows, that count and the
    /// most entries read here.
    fn plan_entry_response(
        &mut self,
        t: TemplateId,
        r: ElemId,
        items: &[RefId],
        live: Option<(super::lists::LiveCount, usize)>,
    ) {
        let n = items.len();
        let mut w = ElemWiring::with_list(Role::Response.ty(), n);
        let of_live_count = live.is_some();
        if let Some((count, cap)) = live {
            let count = count.port(&mut w);
            if n == cap {
                w.caps(count, n, crate::limits::MAX_VEC_IN - 1);
            }
        }
        // A list of booleans keeps its entries as booleans, in its flags;
        // of texts, as texts. The other pair is blank.
        let booleans = items
            .first()
            .is_some_and(|&q| self.rd.ref_value_kind(&self.ar, t, q) == Some(ValueKind::Boolean));
        let (own, other) = if booleans {
            (
                ("responseFlags", "submittedFlags"),
                ("responseEntries", "submittedEntries"),
            )
        } else {
            (
                ("responseEntries", "submittedEntries"),
                ("responseFlags", "submittedFlags"),
            )
        };
        // Nothing yet: a boolean's missing value, or a text's.
        let blank = |boolean: bool| -> Wire {
            if boolean {
                Source::given(crate::program::MISSING).into()
            } else {
                Source::Leaf(Leaf::missing_text()).into()
            }
        };
        w.set_sequence(
            own.0,
            items.iter().map(|&q| Source::reference(q).into()).collect(),
        );
        w.set_sequence(own.1, (0..n).map(|_| blank(booleans)).collect());
        for name in [other.0, other.1] {
            w.set_sequence(name, (0..n).map(|_| blank(!booleans)).collect());
        }
        let live = w.sequence_ports(own.0);
        let submitted = w.sequence_ports(own.1);
        let past = of_live_count.then(|| self.ar.intern_literal(self.rd.dast, ""));
        // The entries joined by commas, a boolean's as `true` or `false`.
        let joined = |w: &mut ElemWiring, ports: Vec<Port>| -> Source {
            if booleans {
                let texts: Vec<Port> = ports
                    .into_iter()
                    .map(|p| {
                        let text = w.hidden(crate::components::values::join(vec![p], true));
                        let Some(empty) = past else {
                            return text;
                        };
                        // Past the end the empty text, which the join leaves
                        // out.
                        let zero = w.hidden(Source::constant(0.0));
                        let two = w.hidden(Source::constant(2.0));
                        let one = w.hidden(Source::constant(1.0));
                        let none = w.hidden(Source::computed(OpSpec::Mul, vec![p, zero]));
                        let held = w.hidden(Source::computed(OpSpec::Add, vec![none, one]));
                        let pick = w.hidden(Source::computed(OpSpec::NanTo, vec![held, two]));
                        let empty = w.hidden(Source::constant(empty.to_value()));
                        w.hidden(Source::vector(
                            crate::program::VecOp::Choose { n: 2 },
                            vec![pick, text, empty],
                        ))
                    })
                    .collect();
                Source::computed(
                    OpSpec::Sym(SymKind::JoinWith {
                        n: n as u8,
                        kinds: 0,
                        sep: crate::program::texts::Sep::Commas,
                    }),
                    texts,
                )
            } else {
                Source::computed(
                    OpSpec::Sym(SymKind::JoinWith {
                        n: n as u8,
                        kinds: 0,
                        sep: crate::program::texts::Sep::Commas,
                    }),
                    ports,
                )
            }
        };
        let response_joined = joined(&mut w, live);
        let submitted_joined = joined(&mut w, submitted);
        let told = match (of_live_count, booleans) {
            (false, false) => "textList",
            (false, true) => "booleanList",
            (true, false) => "live textList",
            (true, true) => "live booleanList",
        };
        let told = self.ar.intern_literal(self.rd.dast, told);
        let at = response::Props::PORTS;
        w.set_public_sources(response::Props {
            response: response_joined,
            submitted: submitted_joined,
            value: Source::own(at.submitted),
            creditAchieved: Source::absent(),
            denominatorCredit: Source::absent(),
            recorded: Source::Leaf(Leaf::GivenText(Some(told))),
        });
        let (props, list) = w.finish();
        let plan = &mut self.tables[t.index()].plans[r.index()];
        plan.props = props;
        plan.list = list;
    }

    /// The name of the component marked `isResponse` made from the input
    /// that response `r` reads by reference `p`, in the answer that has it
    /// (`Settled::marked_inputs`).
    fn marked_input(&self, t: TemplateId, r: ElemId, p: RefId) -> Option<StrId> {
        let (key, _) = self.rd.input_named(&self.ar, t, p)?;
        self.rd.marked_inputs().find_map(|(&(at, e, k), &name)| {
            (at == t && k == key && self.rd.answer_response(t, e, k) == Some(r)).then_some(name)
        })
    }

    /// Response `r` for the input plan `p` names: its live expression (or
    /// a boolean input's value), the submitted copy, and the copy's value.
    fn plan_response(&mut self, t: TemplateId, r: ElemId, p: RefId, input_type: ComponentType) {
        let mut live = self.ar.refs[p.index()].clone();
        // Told only the name a component marked `isResponse` gives it: the
        // input says the rest.
        let marked = self.marked_input(t, r, p).map(|name| {
            let told = format!("input {}", self.rd.dast.strings.get(name));
            self.ar.intern_literal(self.rd.dast, &told)
        });
        let response = input_type.response().expect("an answer's input");
        self.response_kinds.push((t, r, response));
        let math = matches!(response, ResponseKind::Math(_));
        // A choice input beside other inputs (#4604): its response the
        // text of the choice chosen, or of those chosen, joined by commas,
        // as the current core records a choice input's response.
        let choice_text = matches!(response, ResponseKind::Index(_))
            .then(|| {
                let multiple = self
                    .rd
                    .static_target(&self.ar, t, p)
                    .and_then(|(rt, x)| self.parsed.record_ref(rt, x))
                    .is_some_and(choice_input::selects_multiple);
                let name = if multiple {
                    "responseValues"
                } else {
                    "responseValue"
                };
                // Private: read by position.
                input_type
                    .prop_index(name)
                    .map(|pi| PropSel::At(PropAt::Position(pi)))
            })
            .flatten();
        live.prop = Some(RefProp::of(
            input_type,
            choice_text.unwrap_or(PropSel::At(PropAt::Position(response.prop()))),
        ));
        // A `<mathInput list>` holding nothing: a list of none, not the
        // blank, once submitted (ANSWERS-1.2, #3706).
        let holds_list = math && self.names_list_input(t, p);
        let chosen = self
            .rd
            .static_target(&self.ar, t, p)
            .and_then(|(rt, x)| self.rd.recorded_choices(&self.ar, rt, x))
            .zip(input_type.resolve_prop("selectedValues"));
        let chosen: Vec<Wire> = match chosen {
            Some((n, values)) => (1..=n)
                .map(|k| {
                    let mut one = live.clone();
                    one.prop = Some(RefProp::of(input_type, values));
                    one.entries = vec![EntryIndex {
                        index: IndexPlan::constant(k as i64),
                        width: 1,
                    }];
                    Source::reference(self.ar.push_ref(one)).into()
                })
                .collect(),
            None => Vec::new(),
        };
        let q = self.ar.push_ref(live);
        let live = if holds_list {
            self.list_responses.insert((t, r));
            empty_list_if_missing(Arg::Ref(q, crate::compile::ir::Sel::Whole))
        } else {
            Source::reference(q)
        };
        let submitted_port = response::Props::PORTS.submitted;
        let (submitted, value) = if math {
            (
                Source::Leaf(Leaf::given_math(None)),
                Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![submitted_port]),
            )
        } else if matches!(response, ResponseKind::Text(_)) || choice_text.is_some() {
            // A `<textInput>`'s submitted text (VALUES-1.4).
            // Nothing submitted yet: the missing value, shown blank, as an
            // unsubmitted math is.
            (
                Source::Leaf(Leaf::missing_text()),
                Source::own(submitted_port),
            )
        } else if matches!(response, ResponseKind::Boolean(_)) {
            // A `<booleanInput>`'s: nothing submitted yet is the missing
            // value, shown blank (ANSWERS-1.2), which a boolean made from
            // it reads as false.
            (
                Source::given(crate::program::MISSING),
                Source::own(submitted_port),
            )
        } else {
            (Source::given(0.0), Source::own(submitted_port))
        };
        let props = response::Props {
            response: live,
            submitted,
            value,
            creditAchieved: Source::absent(),
            denominatorCredit: Source::absent(),
            recorded: match marked {
                Some(told) => Source::Leaf(Leaf::GivenText(Some(told))),
                None => Source::absent(),
            },
        };
        let plan = &mut self.tables[t.index()].plans[r.index()];
        if chosen.is_empty() {
            plan.props = props.into_vec();
        } else {
            let n = chosen.len();
            let mut w = ElemWiring::with_list(Role::Response.ty(), n);
            w.set_sequence("responseEntries", chosen);
            let of = |blank: Source| (0..n).map(|_| blank.clone().into()).collect();
            w.set_sequence("submittedEntries", of(Source::Leaf(Leaf::missing_text())));
            for name in ["responseFlags", "submittedFlags"] {
                w.set_sequence(name, of(Source::given(crate::program::MISSING)));
            }
            w.set_public_sources(props);
            (plan.props, plan.list) = w.finish();
        }
        // A boolean input's response is a boolean where it is named
        // (`$a.currentResponses.bi`, #3688), as a boolean answer is.
        if matches!(response, ResponseKind::Boolean(_)) {
            plan.reads_as = Some(Role::BooleanValue.ty());
        }
    }

    /// Whether reference `p` of template `t` names a `<mathInput list>`
    /// whole, through a case's interface the one in the case the name
    /// finds.
    fn names_list_input(&self, t: TemplateId, p: RefId) -> bool {
        let r = &self.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return false;
        }
        let Ok((_, Some(last))) = self.rd.ref_target(&self.ar, t, p) else {
            return false;
        };
        let at = match r.steps.last() {
            Some(Step::Iface(cid, id)) => self.rd.iface_path_target(*cid, id),
            _ => Some(last),
        };
        at.is_some_and(|(rt, x)| self.rd.is_list_input(&self.ar, rt, x))
    }

    /// Plans answer `e`'s implicit input, which outlining made.
    /// Whether content `nodes`, an answer's or an award's, is a list
    /// (ANSWERS-1.8): one `<list>`, one reference to a list, or values
    /// separated by a comma outside brackets.
    fn content_is_list(&mut self, t: TemplateId, scope: ElemId, nodes: &[NodeId]) -> bool {
        let d = self.rd.dast;
        let kept: Vec<NodeId> = nodes
            .iter()
            .copied()
            .filter(|&n| !self.rd.is_blank(n))
            .collect();
        if let [n] = kept[..] {
            match d.kind(n) {
                crate::dast::NodeKind::Element => return self.written_math_list(n),
                crate::dast::NodeKind::Macro => {
                    // A select picking several maths, named whole (#3668).
                    if self.rd.select_picks(&mut self.ar, t, scope, n).is_some() {
                        return self
                            .rd
                            .plan_whole_select(&mut self.ar, t, scope, n)
                            .is_some_and(|(_, cid)| {
                                self.rd.option_types(cid).iter().all(|ty| {
                                    ty.and_then(|ty| ty.text_kind()).is_some_and(|k| {
                                        matches!(
                                            k,
                                            crate::components::TextKind::Number(_)
                                                | crate::components::TextKind::Math(..)
                                                | crate::components::TextKind::Held(_)
                                        )
                                    })
                                })
                            });
                    }
                    let Ok(p) = self.rd.plan_ref(&mut self.ar, t, scope, n) else {
                        return false;
                    };
                    // A group of one reference is what it names (#3668).
                    let p = self.rd.group_of_one_ref(&mut self.ar, t, p).unwrap_or(p);
                    if self.rd.names_a_list(&self.ar, t, p) {
                        return true;
                    }
                    // A point's or a vector's coordinates as a list
                    // (`$P.xs`, #2989, #3668).
                    let r = &self.ar.refs[p.index()];
                    if r.entries.is_empty() && r.prop.is_some_and(|rp| rp.sel.is_list_parts()) {
                        return true;
                    }
                    // A select's pick, every option holding one list of
                    // maths (#3668).
                    if let [
                        ..,
                        Step::Elem(x),
                        Step::Item(crate::components::Collection::Picks, _),
                    ] = self.ar.refs[p.index()].steps[..]
                        && self.ar.refs[p.index()].prop.is_none()
                        && self.ar.refs[p.index()].hops == 0
                        && let Body::Choice(cid) = self.rd.referent_row(t, x).body
                    {
                        let branches = self.rd.choice(cid).branches.clone();
                        if !branches.is_empty()
                            && branches.iter().all(|&b| {
                                self.rd.one_elem(b).is_some_and(|k| {
                                    let node = self.rd.referent_row(b, k).node;
                                    node != NodeId::NONE && self.written_math_list(node)
                                })
                            })
                        {
                            return true;
                        }
                        // Options of text alone, each a math with a comma
                        // outside brackets (`<option>1, 2</option>`).
                        let (t, x) = self.written_at(t, x);
                        let sel = self.rd.referent_row(t, x).node;
                        if sel == NodeId::NONE {
                            return false;
                        }
                        let options: Vec<NodeId> = d
                            .children(sel)
                            .iter()
                            .copied()
                            .filter(|&o| d.kind(o) == crate::dast::NodeKind::Element)
                            .collect();
                        return !options.is_empty()
                            && options.iter().all(|&o| {
                                d.str(o) == "option"
                                    && d.children(o)
                                        .iter()
                                        .all(|&c| d.kind(c) == crate::dast::NodeKind::Text)
                                    && crate::components::one_value::comma_outside_brackets(
                                        &d.children(o)
                                            .iter()
                                            .map(|&c| d.str(c))
                                            .collect::<String>(),
                                    )
                            });
                    }
                    // A collection of maths, or a group of one, named
                    // whole (#3668).
                    let plan = &self.ar.refs[p.index()];
                    return plan.prop.is_none()
                        && plan.entries.is_empty()
                        && self
                            .rd
                            .static_target(&self.ar, t, p)
                            .is_some_and(|(rt, re)| {
                                let node = self.rd.referent_row(rt, re).node;
                                node != NodeId::NONE
                                    && d.str(node) != "list"
                                    && self.written_math_list(node)
                            });
                }
                _ => {}
            }
        }
        let mut text = String::new();
        for &n in &kept {
            match d.kind(n) {
                crate::dast::NodeKind::Text => text.push_str(d.str(n)),
                // A reference or an element is one value here.
                _ => text.push_str(" x "),
            }
        }
        crate::components::one_value::comma_outside_brackets(&text)
    }

    /// Whether `nodes`, an award's content, is a collection whose items are
    /// texts or booleans, by what is written: a collect of `<text>`s, a
    /// sequence of letters, a select, repeat or group of texts or
    /// booleans, or a reference to one (#3668). Compared with a math input
    /// it can never earn credit (ANSWERS-1.3): the type of its items, and
    /// what is in error, each `<list>` written in it, in a group or a
    /// select written there, else the collection written, else it itself.
    fn written_non_math_collection(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Option<(&'static str, Vec<NodeId>)> {
        let d = self.rd.dast;
        let content: Vec<NodeId> = nodes
            .iter()
            .copied()
            .filter(|&n| !self.rd.is_blank(n))
            .collect();
        let [n] = content[..] else {
            return None;
        };
        // A text or boolean alone is warned (`doenet-w0205`), not this.
        if d.kind(n) == crate::dast::NodeKind::Element && matches!(d.str(n), "text" | "boolean") {
            return None;
        }
        let kind = match self.written_item_kind(t, scope, n, 0)? {
            crate::compile::read::ValueKind::Text => "text",
            crate::compile::read::ValueKind::Boolean => "boolean",
            _ => return None,
        };
        // What a group holding one collection alone is.
        let mut alone = n;
        while d.kind(alone) == crate::dast::NodeKind::Element
            && d.str(alone) == "group"
            && let mut held = (d.children(alone).iter().copied()).filter(|&k| !self.rd.is_blank(k))
            && let (Some(one), None) = (held.next(), held.next())
        {
            alone = one;
        }
        let mut lists = Vec::new();
        let mut stack = vec![n];
        while let Some(k) = stack.pop() {
            if d.kind(k) != crate::dast::NodeKind::Element {
                continue;
            }
            match d.str(k) {
                "list" => lists.push(k),
                "group" | "select" | "option" => stack.extend(d.children(k).iter().copied()),
                _ => {}
            }
        }
        lists.order();
        // Said at the collection, not of a group of groups, nor of a group
        // that holds a reference to one, named (ANSWERS-1.8): the award
        // earns nothing there, silently.
        let depth = std::iter::successors(Some(n), |&k| {
            let is_group = d.kind(k) == crate::dast::NodeKind::Element && d.str(k) == "group";
            is_group.then(|| (d.children(k).iter().copied()).find(|&k| !self.rd.is_blank(k)))?
        })
        .count();
        let named_group_of_a_reference = d.is_macro(n)
            && self.named_whole(t, scope, n).is_some_and(|(rt, re)| {
                let node = self.rd.own_row(rt, re).written();
                node != NodeId::NONE
                    && d.str(node) == "group"
                    && (d.children(node).iter())
                        .filter(|&&k| !self.rd.is_blank(k))
                        .all(|&k| d.is_macro(k))
            });
        if lists.is_empty() && depth <= 2 && !named_group_of_a_reference {
            lists.push(alone);
        }
        Some((kind, lists))
    }

    /// Whether `nodes` are one `<collect>` with no `componentType`, which is
    /// an error at it (`cells-bad-collect`).
    fn lone_untyped_collect(&self, nodes: &[NodeId]) -> bool {
        let d = self.rd.dast;
        let mut content = nodes.iter().copied().filter(|&n| !self.rd.is_blank(n));
        matches!(
            (content.next(), content.next()),
            (Some(n), None) if d.kind(n) == crate::dast::NodeKind::Element
                && d.str(n) == "collect"
                && d.attr_peek(n, "componentType").is_none()
        )
    }

    /// The element reference `m` (in `scope` of template `t`) names whole:
    /// an element, or the select whose pick it is (`$s` of a select of
    /// one, read as its pick, whose options tell its kind).
    fn named_whole(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(TemplateId, ElemId)> {
        let Ok(p) = self.rd.plan_ref(&mut self.ar, t, scope, m) else {
            // A select of several picks, which no one reference reads.
            return self.rd.select_named(t, scope, m);
        };
        let r = &self.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return None;
        }
        match &r.steps[..] {
            [crate::compile::ir::Step::Elem(e), rest @ ..]
                if rest.iter().all(|s| {
                    matches!(
                        s,
                        crate::compile::ir::Step::Item(crate::components::Collection::Picks, _)
                    )
                }) =>
            {
                Some((self.rd.template_up(t, r.hops), *e))
            }
            _ => None,
        }
    }

    /// The one kind of value every item node `n` (in `scope` of template
    /// `t`) gives is of, by what is written, a reference by what it names:
    /// none when they differ or what is written can't tell.
    fn written_item_kind(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        depth: u32,
    ) -> Option<crate::compile::read::ValueKind> {
        use crate::compile::read::ValueKind as K;
        let d = self.rd.dast;
        if depth > 8 {
            return None;
        }
        let (t, scope, n) = match d.kind(n) {
            crate::dast::NodeKind::Element => (t, scope, n),
            // What it names, read from there.
            crate::dast::NodeKind::Macro => {
                let (rt, re) = self.named_whole(t, scope, n)?;
                (rt, re, self.rd.own_row(rt, re).written())
            }
            _ => return None,
        };
        if n == NodeId::NONE || d.kind(n) != crate::dast::NodeKind::Element {
            return None;
        }
        let named = |attr: &str| {
            d.attr_peek(n, attr)
                .and_then(|a| self.rd.attr_text(a))
                .map(|s| s.trim().to_ascii_lowercase())
        };
        let kind_named = |s: &str| match s {
            "text" | "letters" => Some(K::Text),
            "boolean" => Some(K::Boolean),
            "math" | "number" | "integer" => Some(K::Math),
            _ => None,
        };
        match d.str(n) {
            "text" => Some(K::Text),
            "boolean" => Some(K::Boolean),
            "math" | "number" | "integer" => Some(K::Math),
            "list" => match named("type") {
                Some(s) => kind_named(&s),
                // Untyped, it is of what its items are.
                None => (self.items_kind(t, scope, n, depth)).or(Some(K::Math)),
            },
            "collect" => named("componentType").and_then(|s| kind_named(&s)),
            "sequence" => named("type").map_or(Some(K::Math), |s| kind_named(&s)),
            "select" | "group" | "repeat" | "option" => self.items_kind(t, scope, n, depth),
            _ => None,
        }
    }

    /// The one [kind](Self::written_item_kind) every item written in
    /// element `n` is of.
    fn items_kind(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        depth: u32,
    ) -> Option<crate::compile::read::ValueKind> {
        let mut kind = None;
        for k in self.rd.dast.children(n).to_vec() {
            if self.rd.is_blank(k) {
                continue;
            }
            let kk = self.written_item_kind(t, scope, k, depth + 1)?;
            if kind.is_some_and(|x| x != kk) {
                return None;
            }
            kind = Some(kk);
        }
        kind
    }

    /// Whether element `n`, written as an answer's or an award's content,
    /// is a list of maths: a typed list, a `<collect>` of maths or
    /// numbers, or a `<group>` of one of those (ANSWERS-1.8, #3668).
    fn written_math_list(&self, n: NodeId) -> bool {
        let d = self.rd.dast;
        if d.kind(n) != crate::dast::NodeKind::Element {
            return false;
        }
        match d.str(n) {
            // A sequence of numbers or maths (not letters).
            "sequence" => d.attr_peek(n, "type").is_none_or(|a| {
                self.rd.attr_text(a).is_some_and(|ty| {
                    matches!(ty.trim().to_ascii_lowercase().as_str(), "number" | "math")
                })
            }),
            // A chooser of a literal number of several from a sequence of
            // numbers or maths (not letters): the list of them (#3668).
            "selectFromSequence" => {
                let several = d
                    .attr_peek(n, "numToSelect")
                    .and_then(|a| self.rd.attr_text(a))
                    .is_some_and(|k| k.trim().parse::<u32>().is_ok_and(|k| k > 1));
                let letters = d
                    .attr_peek(n, "type")
                    .and_then(|a| self.rd.attr_text(a))
                    .is_some_and(|ty| ty.trim().eq_ignore_ascii_case("letters"));
                several && !letters
            }
            // A select of one whose options each hold one list of maths.
            "select"
                if d.attr_peek(n, "numToSelect")
                    .and_then(|a| self.rd.attr_text(a))
                    .is_none_or(|k| k.trim() == "1") =>
            {
                let options: Vec<NodeId> = d
                    .children(n)
                    .iter()
                    .copied()
                    .filter(|&o| d.kind(o) == crate::dast::NodeKind::Element)
                    .collect();
                !options.is_empty()
                    && options.iter().all(|&o| {
                        let mut kids =
                            d.children(o).iter().copied().filter(|&k| !self.rd.is_blank(k));
                        matches!((kids.next(), kids.next()), (Some(one), None) if self.written_math_list(one))
                    })
            }
            // A select of a literal number of several picks: the list of
            // them (#3668).
            "select" => {
                let several = d
                    .attr_peek(n, "numToSelect")
                    .and_then(|a| self.rd.attr_text(a))
                    .is_some_and(|k| k.trim().parse::<u32>().is_ok_and(|k| k > 1));
                // Of maths or numbers: options holding one, or text a
                // `type` of math or number reads.
                let typed_math = d
                    .attr_peek(n, "type")
                    .and_then(|a| self.rd.attr_text(a))
                    .is_some_and(|ty| {
                        matches!(
                            ty.trim().to_ascii_lowercase().as_str(),
                            "math" | "number" | "integer"
                        )
                    });
                several
                    && d.children(n)
                        .iter()
                        .copied()
                        .filter(|&o| d.kind(o) == crate::dast::NodeKind::Element)
                        .all(|o| {
                            let mut kids = d
                                .children(o)
                                .iter()
                                .copied()
                                .filter(|&k| !self.rd.is_blank(k));
                            match (kids.next(), kids.next()) {
                                (Some(one), None)
                                    if d.kind(one) == crate::dast::NodeKind::Element =>
                                {
                                    matches!(d.str(one), "math" | "number" | "integer")
                                }
                                (Some(one), None) => {
                                    typed_math && d.kind(one) == crate::dast::NodeKind::Text
                                }
                                _ => false,
                            }
                        })
            }
            "collect" => d
                .attr_peek(n, "componentType")
                .and_then(|a| self.rd.attr_text(a))
                .is_some_and(|ty| {
                    matches!(
                        ty.trim().to_ascii_lowercase().as_str(),
                        "math" | "number" | "integer"
                    )
                }),
            // One of texts or booleans written in it is of those.
            "list"
                if d.attr_peek(n, "type").is_none()
                    && (d.children(n).iter()).any(|&k| {
                        d.kind(k) == crate::dast::NodeKind::Element
                            && matches!(d.str(k), "text" | "boolean")
                    }) =>
            {
                false
            }
            // A `<list>` with no type is one of maths (LISTS-1.8).
            "list" => d.attr_peek(n, "type").is_none_or(|a| {
                self.rd.attr_text(a).is_some_and(|ty| {
                    matches!(
                        ty.trim().to_ascii_lowercase().as_str(),
                        "math" | "number" | "integer" | "point" | "vector" | "tuple"
                    )
                })
            }),
            // A conditional whose every case holds one list (#3668).
            "conditionalContent" => {
                let cases: Vec<NodeId> = d
                    .children(n)
                    .iter()
                    .copied()
                    .filter(|&c| d.kind(c) == crate::dast::NodeKind::Element)
                    .collect();
                !cases.is_empty()
                    && cases.iter().all(|&c| {
                        matches!(d.str(c), "case" | "else") && {
                            let mut kids =
                                d.children(c).iter().copied().filter(|&k| !self.rd.is_blank(k));
                            matches!((kids.next(), kids.next()), (Some(one), None) if self.written_math_list(one))
                        }
                    })
            }
            "group" if d.attrs(n).all(|a| d.attr_name(a) == "name") => {
                let mut kids = d
                    .children(n)
                    .iter()
                    .copied()
                    .filter(|&c| !self.rd.is_blank(c));
                match (kids.next(), kids.next()) {
                    // Text with a comma outside brackets, a list of what
                    // it writes (`<group>1, 2</group>`).
                    (Some(one), None) if d.kind(one) == crate::dast::NodeKind::Text => {
                        crate::components::one_value::comma_outside_brackets(d.str(one))
                    }
                    (Some(one), None) => self.written_math_list(one),
                    _ => false,
                }
            }
            tag => crate::components::ComponentType::from_tag(tag)
                .is_some_and(crate::components::values::list::is_list),
        }
    }

    fn plan_implicit_input(&mut self, t: TemplateId, e: ElemId) -> Result<ElemId> {
        let mi = self
            .rd
            .elem_children(t, e)
            .into_iter()
            .find(|&k| {
                let el = self.rd.owned_row(t, e, k);
                el.written() == NodeId::NONE && el.component_type.plays(Role::ImplicitInput)
            })
            .ok_or_else(|| Error::Internal("an implicit input outlining did not make".into()))?;
        let value = Source::computed(
            OpSpec::Sym(SymKind::Evaluate),
            vec![math_input::Props::PORTS.expr],
        );
        let expr = Source::Leaf(Leaf::given_math(None));
        // At the default least width (mathInput.min-width).
        let min_width = crate::components::inputs::math_input::Texts {
            min_width: self.ar.intern_literal(self.rd.dast, "50px"),
            empty: self.ar.intern_literal(self.rd.dast, ""),
            prefill_latex: None,
        };
        self.tables[t.index()].plans[mi.index()].props =
            crate::components::inputs::math_input::wiring_of(min_width, value.into(), expr.into())
                .finish()
                .0;
        self.hold_made_input(t, mi)?;
        Ok(mi)
    }

    /// Plans the `<choiceInput>` outlining made of an answer's `<choice>`s
    /// (ADR 0088): as its type's planner plans one written, from the
    /// record parsing read off the answer (its `shuffleOrder` and
    /// `preserveLastChoice`, its choices), and held as the answer's
    /// children are.
    fn plan_implicit_choice_input(&mut self, t: TemplateId, ci: ElemId) -> Result<()> {
        let record = self.parsed.record(t, ci)?;
        let super::planner::Planner::Plan(plan) = Self::planner(Role::ImplicitChoiceInput.ty())
        else {
            return Err(Error::Internal(
                "a choice input planned by its table".into(),
            ));
        };
        let wiring = plan(&mut super::ctx::PlanCtx::new(
            self,
            t,
            ci,
            record,
            Vec::new(),
            None,
        ))?;
        self.store_wiring(t, ci, wiring);
        self.hold_made_input(t, ci)
    }

    /// The text the value of reference `p`, of kind `kind`, shows as, as a
    /// `<text>` of it shows it: read for answer `e`.
    fn text_shown(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        kind: ValueKind,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        let record = self.parsed.record(t, e)?;
        let mut ctx = super::ctx::PlanCtx::new(self, t, e, record, Vec::new(), None);
        let source = crate::components::values::text::shown(&mut ctx, wiring, p, kind)
            .unwrap_or_else(|| Source::reference(p));
        Ok(wiring.hidden(source))
    }

    /// The error at a `handGraded` of answer `el` written with a reference:
    /// it is read as the document loads (ANSWERS), as not written.
    fn hand_graded_by_reference(&self, el: NodeId) -> Option<Error> {
        let written = self.rd.dast.attr(el, "handGraded")?;
        let attr = "handGraded".into();
        (self.rd.attr_text(written).is_none())
            .then_some(Error::AttributeWrittenAsReference { attr })
    }

    /// Whether answer `e`, written as `el`, has nothing in it to grade a
    /// response by, a label aside, nor an input that names it: an error
    /// (answer.added-input). Not one a person grades, nor one that holds
    /// what gives nothing now (a case not shown) or is in error itself.
    fn holds_nothing(&self, t: TemplateId, e: ElemId, el: NodeId) -> Result<bool> {
        let d = self.rd.dast;
        let blank = |&n: &NodeId| self.rd.is_blank(n) || self.rd.is_presentation_child(n);
        Ok(d.children(el).iter().all(blank)
            && d.copy_kind(el).is_none()
            && self.rd.own_row(t, e).extend.is_none()
            && !self.rd.hand_graded(el)?
            && self.rd.for_answer(t, e).is_empty()
            && !self.rd.has_for_answer_recorder(t, e))
    }

    /// The text the content of `el` (a text answer or one of its awards)
    /// writes, as a hidden port of `wiring`: literal text as written, one
    /// reference what it names, and text and references together their
    /// texts one after the other, white space between them kept, joined in
    /// the tick (ADR 0067, ADR 0053).
    fn plan_text_content(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        wiring: &mut ElemWiring,
        el: NodeId,
    ) -> Result<Port> {
        let d = self.rd.dast;
        // A `<text>` holding an element that is no value here (a `<math>`
        // in an award's `<text>`): the text it is itself.
        if d.str(el) == "text"
            && d.children(el).iter().any(|&n| {
                d.kind(n) == NodeKind::Element
                    && !self.rd.is_not_content(n)
                    && self.rd.value_elem(t, n).is_none()
            })
            && let Some((k, ty)) = self.rd.text_element(t, el)
        {
            let at = text_value_prop(ty)?;
            return Ok(wiring.hidden(Source::alias(Arg::Elem(k, Port::table(at)))));
        }
        // Text, references, and elements written as values (ADR 0113).
        let nodes: Vec<NodeId> = d
            .children(el)
            .iter()
            .copied()
            .filter(|&n| match d.kind(n) {
                NodeKind::Text | NodeKind::Macro => true,
                // One outlining marked a value (ADR 0113), a lone text
                // beside text among them (#3666).
                NodeKind::Element => self.rd.value_elem(t, n).is_some(),
                NodeKind::Other => false,
            })
            .collect();
        self.plan_text_of(t, e, scope, wiring, &nodes, d.str(el) == "text")
    }

    /// The text `nodes` write, text, references and values together, as a
    /// hidden port of `wiring`, for element `e`. `shows`: a number, a math
    /// or a boolean that stands alone is the text it shows, not itself.
    pub(super) fn plan_text_of(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        wiring: &mut ElemWiring,
        nodes: &[NodeId],
        shows: bool,
    ) -> Result<Port> {
        let d = self.rd.dast;
        if nodes.iter().all(|&n| d.kind(n) == NodeKind::Text) {
            let text: String = nodes.iter().map(|&n| d.str(n)).collect();
            let id = self.ar.intern_literal(d, text.trim());
            return Ok(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))));
        }
        // Text around a lone reference is white space, which a comparison
        // trims: the reference alone.
        let is_ref = |n: NodeId| d.kind(n) != NodeKind::Text;
        let lone = nodes
            .iter()
            .all(|&n| is_ref(n) || d.str(n).trim().is_empty())
            && nodes.iter().filter(|&&n| is_ref(n)).count() == 1;
        let mut parts = Vec::new();
        for &n in nodes {
            let source = if is_ref(n) {
                let p = self
                    .rd
                    .plan_value_ref(&mut self.ar, t, scope, n, "a text")?;
                // One that names nothing is the missing text, held as a
                // text (its error is at it).
                if self.ar.refs[p.index()].names_nothing() {
                    parts.push(wiring.hidden(Source::Leaf(Leaf::missing_text())));
                    continue;
                }
                // A group or a conditional is what it holds or shows
                // (LISTS-2.4, CHOICES-1.8).
                let p = (self.rd.stand_in_plan_each_case(&mut self.ar, t, p))
                    .unwrap_or_else(|| self.rd.word_shown(&mut self.ar, t, p));
                let p = match self.rd.ref_value_kind(&self.ar, t, p) {
                    // A number, a math or a boolean is the text it shows
                    // (`<text>$n</text>`), alone or among text (`<math>x</math>
                    // y`, #3666): never the number it is, which no text
                    // equals. Written alone with no `<text>` around it, it
                    // is one, compared with a text: it never earns credit
                    // (`doenet-w0205`).
                    Some(kind @ (ValueKind::Number | ValueKind::Math | ValueKind::Boolean))
                        if (!lone || shows) && !self.rd.names_a_list(&self.ar, t, p) =>
                    {
                        parts.push(self.text_shown(t, e, p, kind, wiring)?);
                        continue;
                    }
                    // A list is the text of its entries, as a text shows
                    // it (a `<textList>`'s words, joined).
                    _ if self.rd.names_a_list(&self.ar, t, p) => self
                        .rd
                        .plan_with_prop(&mut self.ar, t, p, "text")
                        .unwrap_or(p),
                    _ => p,
                };
                Source::reference(p)
            } else if lone {
                continue;
            } else {
                Source::Leaf(Leaf::GivenText(Some(self.ar.intern_literal(d, d.str(n)))))
            };
            parts.push(wiring.hidden(source));
        }
        if let [one] = parts[..] {
            return Ok(one);
        }
        if parts.len() > usize::from(u8::MAX) {
            return Err(Error::Unsupported("a text of more than 255 pieces".into()));
        }
        let join = SymKind::JoinWith {
            n: byte(parts.len()),
            kinds: 0,
            sep: crate::program::texts::Sep::Empty,
        };
        Ok(wiring.hidden(Source::computed(OpSpec::Sym(join), parts)))
    }

    /// Plans text answer `e`'s implicit `<textInput>`, which outlining
    /// made (ADR 0067): an unbound input holding the empty text.
    fn plan_implicit_text_input(&mut self, t: TemplateId, e: ElemId) -> Result<ElemId> {
        let ti = self
            .rd
            .elem_children(t, e)
            .into_iter()
            .find(|&k| {
                let el = self.rd.owned_row(t, e, k);
                el.written() == NodeId::NONE && el.component_type.plays(Role::ImplicitTextInput)
            })
            .ok_or_else(|| Error::Internal("an implicit input outlining did not make".into()))?;
        let empty = self.ar.intern_literal(self.rd.dast, "");
        let value = Source::Leaf(Leaf::GivenText(Some(empty)));
        // An expanded answer's input is expanded (textInput.expanded), at
        // the default sizes.
        use crate::components::inputs::text_input::{
            Sizes, default_size, follow_expanded, wiring_of,
        };
        let node = self.rd.own_row(t, e).written();
        let written = (node != NodeId::NONE)
            .then(|| self.rd.dast.attr(node, "expanded"))
            .flatten();
        // Written with a reference, followed.
        let follows = written
            .filter(|&a| self.rd.attr_text(a).is_none())
            .map(|a| self.rd.dast.attr_children(a).to_vec());
        let expanded =
            follows.is_some() || written.is_some() && self.rd.attr_flag(node, "expanded");
        let sizes = Sizes {
            expanded,
            width: self
                .ar
                .intern_literal(self.rd.dast, default_size("width", expanded)),
            height: self
                .ar
                .intern_literal(self.rd.dast, default_size("height", expanded)),
        };
        let width = Source::Leaf(Leaf::GivenText(Some(sizes.width)));
        let mut wiring = wiring_of(value.into(), empty, sizes);
        if let Some(nodes) = follows {
            let record = self.parsed.record(t, ti)?;
            let mut ctx = super::ctx::PlanCtx::new(self, t, ti, record, Vec::new(), None);
            follow_expanded(&mut ctx, &mut wiring, &nodes, width, None)?;
            self.store_wiring(t, ti, wiring);
        } else {
            self.tables[t.index()].plans[ti.index()].props = wiring.finish().0;
        }
        self.hold_made_input(t, ti)?;
        Ok(ti)
    }

    /// Holds input `made`, which an answer made for itself, as one written
    /// in it is held: disabled with the answer, or by what holds that, and
    /// once no attempts are left (INHERITANCE-1.4, INHERITANCE-1.10).
    fn hold_made_input(&mut self, t: TemplateId, made: ElemId) -> Result<()> {
        let hold = self.plan_hold(t, made)?;
        self.tables[t.index()].plans[made.index()].hold = hold;
        Ok(())
    }

    /// [`Self::answer_math`], or None where it is no math that can be read
    /// (`What is it?`), an error at `at`, or the warning a `<math>` of it
    /// has where that is `at`: it equals nothing, and the rest of the answer
    /// stands (ANSWERS-1.3, #5964).
    fn answer_math_read_at(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        els: &[NodeId],
        nodes: &[NodeId],
        at: NodeId,
    ) -> Result<Option<ExprId>> {
        match self.answer_math(t, scope, els, nodes) {
            Err(error @ Error::BadMath { .. }) => {
                if self.rd.dast.str(at) == "math" {
                    self.ar
                        .warn_with(at, error.code(), &error.to_string(), error.args());
                } else {
                    self.ar.error_at(at, &error);
                }
                Ok(None)
            }
            read => read.map(Some),
        }
    }

    /// The math text `nodes` of an answer (its content or an award's),
    /// planned from `scope`, read as the literal `splitSymbols` and
    /// `parseScientificNotation` of `els` say, nearest first: an award's,
    /// then its answer's (ADR 0098).
    fn answer_math(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        els: &[NodeId],
        nodes: &[NodeId],
    ) -> Result<ExprId> {
        // Content holding an element is that element's value, which reads
        // the answer's options itself (`scientific_answer`, #2986).
        let read = self.rd.math_read_over(els)?.filter(|_| {
            !nodes
                .iter()
                .any(|&n| self.rd.dast.kind(n) == crate::dast::NodeKind::Element)
        });
        let id = match read {
            None => match self.rd.plan_sym_math(&mut self.ar, t, scope, nodes) {
                // Text this parser does not read, a unit such as `40%` or
                // `$98.89`, read as a `<math>`'s own text is (`ctx.rs`), so
                // what the engine reads is the content too (#4015).
                Err(Error::BadMath { .. }) => {
                    let mt = self.rd.own_math_text(nodes, MathRead::default())?;
                    self.rd.parse_math_text(&mut self.ar, t, scope, &mt)
                }
                planned => planned,
            },
            Some(read) => {
                let mt = self.rd.own_math_text(nodes, read)?;
                self.rd.parse_math_text(&mut self.ar, t, scope, &mt)
            }
        }?;
        // A line alone is its equation, as in a math (REFERENCES-2.2).
        if let &Expr::Cell(p) = self.ar.arena.get(id) {
            self.read_shown_equations(t, &[Token::Cell(p)]);
        }
        Ok(id)
    }
}

/// The number literal math text with no reference evaluates to (`1/6`),
/// when it is a finite one; None for a plain number, which a value reads
/// as given.
fn constant_number(text: &str) -> Option<f64> {
    if text.is_empty() || text.parse::<f64>().is_ok() || text.contains('$') {
        return None;
    }
    let mut engine = crate::sym::Engine::new();
    let h = engine.parse(text).ok()?;
    let v = engine.evaluate(h, None);
    v.is_finite().then_some(v)
}

/// An award's credit as given or written (its `writtenCredit`, named so a
/// write saves and reloads, #3758), and that credit as it counts
/// ([`ElemWiring::held_credit`]).
pub(in crate::compile) fn clamp_credit(
    wiring: &mut ElemWiring,
    credit: Source,
) -> (Source, Source) {
    let held = wiring.held_credit(&credit, award::Props::PORTS.writtenCredit);
    (credit, held)
}

/// An award's feedback props, as `Planning::award_feedback` plans them.
/// An answer's feedbacks ([`Planning::answer_feedback`]).
struct AnswerFeedback {
    /// How many it shows.
    count: Source,
    /// The first, else the empty text.
    first: Source,
    /// All of them, joined by spaces.
    all: Source,
    /// The same, as an index takes one ([`Sep::Entries`](crate::program::texts::Sep::Entries)).
    entries: Source,
}

struct AwardFeedback {
    /// Its `feedbackText`, as written.
    text: Source,
    /// How many feedbacks it shows.
    count: Source,
    /// The first it shows, else the empty text.
    first: Source,
    /// Every one it shows, joined by a space, else the empty text.
    all: Source,
    /// The same, as an index takes one ([`Sep::Entries`](crate::program::texts::Sep::Entries)).
    entries: Source,
}

/// The current core's feedback definitions, under every document's own
/// (`returnDefaultFeedbackDefinitions`).
const DEFAULT_FEEDBACK: &[(&str, &str)] = &[
    (
        "numericalerror",
        "Credit reduced because numbers in your answer weren't quite right.  Did you round too much?",
    ),
    ("goodjob", "Good job!"),
    (
        "onesignerror",
        "Credit reduced because it appears that you made a sign error.",
    ),
    (
        "twosignerrors",
        "Credit reduced because it appears that you made two sign errors.",
    ),
];

/// Award `a`'s `creditAchieved` (its `credit` times its
/// `fractionSatisfied`), as a hidden port of `wiring`.
fn award_earned(wiring: &mut ElemWiring, a: ElemId) -> Port {
    wiring.hidden(Source::alias(Arg::Elem(
        a,
        award::Props::PORTS.creditAchievedIfSubmit,
    )))
}

/// The `awarded` of award `j` of `awards` (an answer crediting
/// `credited` of them), planned in that award's `wiring`: whether the last
/// submission used it (`Reduction::AwardUsed`), so an award with credit 0
/// that holds is awarded while a place is left (`answer.awards-credited`).
/// With more awards than one vector takes, whether it earned anything.
fn award_awarded(
    wiring: &mut ElemWiring,
    answer: ElemId,
    awards: &[ElemId],
    j: usize,
    credited: u8,
) -> Source {
    let at = award::Props::PORTS;
    let m = awards.len();
    // Nothing is awarded before the answer's first submission, though a
    // condition may hold of blank responses (`answer.awards-credited`).
    let ever = wiring.hidden(Source::alias(Arg::Elem(
        answer,
        answer::Props::PORTS.responseHasBeenSubmitted,
    )));
    let dynamic = usize::from(credited == 0);
    if j >= m || 2 * m + dynamic > MAX_VEC_IN {
        let earned = wiring.hidden(Source::op(
            OpSpec::Lt,
            vec![Arg::Const(0.0), Arg::Own(at.creditAchievedIfSubmit)],
        ));
        return Source::computed(OpSpec::Mul, vec![earned, ever]);
    }
    let mut inputs = Vec::with_capacity(2 * m + dynamic);
    if credited == 0 {
        inputs.push(credited_count(wiring, answer));
    }
    for (i, &a) in awards.iter().enumerate() {
        inputs.push(if i == j {
            at.creditAchievedIfSubmit
        } else {
            award_earned(wiring, a)
        });
    }
    for (i, &a) in awards.iter().enumerate() {
        inputs.push(if i == j {
            at.fractionSatisfiedIfSubmit
        } else {
            wiring.hidden(Source::alias(Arg::Elem(a, at.fractionSatisfiedIfSubmit)))
        });
    }
    let used = wiring.hidden(Source::computed(
        OpSpec::Vec(VecOp::Reduce {
            op: crate::program::Reduction::AwardUsed {
                k: credited,
                j: byte(j),
            },
            n: byte(inputs.len()),
        }),
        inputs,
    ));
    Source::computed(OpSpec::Mul, vec![used, ever])
}

/// The credit of an answer's awards: the best one's, or with
/// `numAwardsCredited` above 1 the sum of the best that many, 1 within
/// round-off of it (`Reduction::TopSum`, ADR 0077).
/// With `credited` 0 (`numAwardsCredited` given by a reference, #3760),
/// the count the answer's last submission took is the first input.
fn credited_awards(wiring: &mut ElemWiring, awards: &[ElemId], credited: u8) -> Port {
    // Each of its awards boxed: nothing it can earn.
    if awards.is_empty() {
        return wiring.hidden(Source::constant(0.0));
    }
    let counted = credited != 1 && awards.len() < usize::from(u8::MAX);
    if !counted {
        return best_award(wiring, awards);
    }
    let earned = awards.iter().map(|&a| award_earned(wiring, a)).collect();
    credited_of(wiring, earned, credited)
}

/// [`credited_awards`] of what each of the awards earned.
fn credited_of(wiring: &mut ElemWiring, earned: Vec<Port>, credited: u8) -> Port {
    if credited == 1 || earned.len() >= usize::from(u8::MAX) {
        let best = earned
            .into_iter()
            .reduce(|b, one| wiring.hidden(Source::computed(OpSpec::Max, vec![b, one])));
        return best.expect("an award");
    }
    let mut awarded: Vec<Port> = Vec::with_capacity(earned.len() + 1);
    if credited == 0 {
        awarded.push(answer::Props::PORTS.awardsCreditedSubmitted);
    }
    awarded.extend(earned);
    wiring.hidden(Source::computed(
        OpSpec::Vec(VecOp::Reduce {
            op: crate::program::Reduction::TopSum { k: credited },
            n: byte(awarded.len()),
        }),
        awarded,
    ))
}

/// The count of awards answer `answer` credits, as an input of `wiring`:
/// the one its last submission took (`numAwardsCredited` given by a
/// reference, #3760).
fn credited_count(wiring: &mut ElemWiring, answer: ElemId) -> Port {
    wiring.hidden(Source::alias(Arg::Elem(
        answer,
        answer::Props::PORTS.awardsCreditedSubmitted,
    )))
}

/// The best of an answer's awards: the largest `awarded` among them, as a
/// hidden port of `wiring`, folded pairwise.
fn best_award(wiring: &mut ElemWiring, awards: &[ElemId]) -> Port {
    let mut best = None;
    for &a in awards {
        let awarded = award_earned(wiring, a);
        best = Some(match best {
            None => awarded,
            Some(b) => wiring.hidden(Source::computed(OpSpec::Max, vec![b, awarded])),
        });
    }
    best.expect("an award")
}

/// An input an award reads, and which of its boxes, by bit: a fraction
/// input's numerator and denominator, or [`WHOLE`].
type ReadInput = ((u32, ElemId), u8);

/// All of an input's boxes.
const WHOLE: u8 = 3;

/// Adds that an award reads `boxes` of input `key` to `reads`.
fn add_read(reads: &mut Vec<ReadInput>, key: (u32, ElemId), boxes: u8) {
    match reads.iter_mut().find(|(k, _)| *k == key) {
        Some((_, read)) => *read |= boxes,
        None => reads.push((key, boxes)),
    }
}

/// Whether response `r` (reading its input as `kind`) holds something
/// entered: a math not missing, a text not empty, a choice selected; a
/// boolean, once its answer was submitted (`ever`); for an answer graded by
/// `hand`, not a matrix of blanks either. As a hidden port of `wiring`.
fn response_entered(
    wiring: &mut ElemWiring,
    r: ElemId,
    (kind, list): (Option<ResponseKind>, bool),
    (ever, hand): (Port, bool),
) -> Port {
    let sub = wiring.hidden(Source::alias(Arg::Elem(
        r,
        response::Props::PORTS.submitted,
    )));
    match kind {
        Some(ResponseKind::Math(_)) | None => {
            let entered = math_entered(wiring, sub, (list, hand));
            wiring.hidden(entered)
        }
        Some(ResponseKind::Index(_)) => {
            let chosen =
                wiring.hidden(Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(sub)]));
            wiring.hidden(Source::computed_k(OpSpec::NanTo, chosen, 0.0))
        }
        Some(ResponseKind::Boolean(_) | ResponseKind::Text(_)) => ever,
    }
}

/// A list input's live response, `live` a list of none where it is missing
/// (nothing entered): not the blank an unsubmitted response is
/// (ANSWERS-1.2, #3706).
fn empty_list_if_missing(live: Arg) -> Source {
    Source::op(
        OpSpec::Sym(SymKind::EmptyIfMissing { text: false }),
        vec![live],
    )
}

/// Whether the math submitted at `port` is something entered (ANSWERS-1.9):
/// not missing, as a wholly blank one is submitted
/// (`ActionView::submitted_value`), and a `list` input's with an entry. For
/// an answer graded by `hand`, not a matrix of blanks either, as a matrix
/// input left as it was submits (#5825).
fn math_entered(wiring: &mut ElemWiring, port: Port, (list, hand): (bool, bool)) -> Source {
    if hand && !list {
        let blank = OpSpec::Sym(SymKind::IsBlank { matrix: true });
        let blank = wiring.hidden(Source::computed(blank, vec![port]));
        return Source::computed(OpSpec::Not, vec![blank]);
    }
    let finite = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![port]));
    let entered = if list {
        let count = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::ListCount),
            vec![port],
        ));
        wiring.hidden(Source::computed(OpSpec::Min, vec![finite, count]))
    } else {
        finite
    };
    Source::computed_k(OpSpec::NanTo, entered, 0.0)
}

/// What an answer's form planned of it, beside what every form plans alike
/// ([`Planning::answer_props`]).
struct Formed {
    response: Source,
    correct: Source,
    submitted: Source,
    credit: Source,
    weight: Source,
    /// What its submitted response is, for whether it is blank.
    kind: Kind,
    /// The responses whose submitted values decide whether anything was
    /// entered (ANSWERS-1.9), when its awards' `<when>`s read them; with
    /// `own`, its own submitted response too; the values it records are
    /// looked up. None of them: no guard.
    entered_by: Vec<ElemId>,
    /// The credit its awards with `matchBlanks` earn, kept with nothing
    /// entered, where some of its awards have it and others don't.
    despite_blank: Option<Port>,
    own: bool,
}

/// What an answer's submitted response is, for whether it is blank.
#[derive(Clone, Copy)]
enum Kind {
    /// An expression: blank while missing, and a `list` input's while it
    /// holds nothing.
    Math { list: bool },
    /// A text: blank while all white space.
    Text,
    /// A choice: blank while none is selected.
    Choice,
    /// A boolean: never blank once submitted.
    Other,
}

/// The position of the text value of a `<text>`-like type.
fn text_value_prop(ty: ComponentType) -> Result<usize> {
    match ty.text_kind() {
        Some(crate::components::TextKind::Text(pi)) => Ok(pi),
        _ => Err(Error::Unsupported(format!(
            "a <{}> as a text answer's content",
            ty.tag()
        ))),
    }
}

/// Whether prop `name` is a coordinate, `x`, `y`, `z` or `x1`, or a slope:
/// a math in the JavaScript core.
fn is_math_there(name: &str) -> bool {
    matches!(name, "x" | "y" | "z" | "slope")
        || name
            .strip_prefix('x')
            .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

/// The error of an `<award>` or a `<choice>` at `node` made with `extend`
/// or `copyWithState`, inside an `<owner>` (ANSWERS-2.2); None for one
/// written or copied.
pub(in crate::compile) fn award_or_choice_by_reference(
    d: &crate::dast::Dast,
    node: NodeId,
    owner: &str,
) -> Option<Error> {
    let (how, a) = d.attrs(node).find_map(|a| {
        let name = d.attr_name(a);
        ["extend", "copyWithState"]
            .into_iter()
            .find(|how| name.eq_ignore_ascii_case(how))
            .map(|how| (how, a))
    })?;
    let written: String = d
        .attr_children(a)
        .iter()
        .map(|&m| match d.kind(m) {
            NodeKind::Macro => format!("${}", d.macro_display(m)),
            _ => d.str(m).to_string(),
        })
        .collect();
    Some(Error::ExtendAwardOrChoice {
        tag: d.str(node).to_string(),
        owner: owner.to_string(),
        how: how.to_string(),
        written: written.trim().to_string(),
    })
}

/// `error`, a choice input's own at `input`, with the error of each choice
/// written in it made by reference, each at that choice (ANSWERS-2.2,
/// DIAGNOSTICS-2.3): boxing the input hides none of them.
pub(in crate::compile) fn with_choices_by_reference(
    d: &crate::dast::Dast,
    input: NodeId,
    error: Error,
) -> Error {
    if input == NodeId::NONE {
        return error;
    }
    let mut list = vec![error];
    list.extend(
        (d.children(input).iter().copied())
            .filter(|&k| d.kind(k) == NodeKind::Element && d.str(k).eq_ignore_ascii_case("choice"))
            .filter_map(|k| {
                let error = award_or_choice_by_reference(d, k, "choiceInput")?;
                Some(Error::AtNode {
                    mark: k,
                    error: Box::new(error),
                })
            }),
    );
    match list.len() {
        1 => list.pop().expect("one"),
        _ => Error::Several(list),
    }
}

/// What `doenet-e0114` and `doenet-w0278` say, of a weight below 0.
pub(crate) const WEIGHT_BELOW_ZERO: &str =
    "This `weight` is below 0, so it counts as 0. Write a weight of 0 or more.";

impl Planning<'_> {
    /// The diagnostics of a `weight` an answer, a problem or a section
    /// writes (#4813): one written as a number below 0 is an error at it,
    /// counting as 0 (DIAGNOSTICS-2.8); one that is a reference to a
    /// number nothing changes, below 0, a warning; one that reads what a
    /// reader enters, which may be no number (counted as 1) or a number
    /// below 0 (counted as 0), an info at load, there for good
    /// (DIAGNOSTICS-2.9).
    pub(super) fn diagnose_weights(&mut self, elems: &[(TemplateId, ElemId)]) {
        let d = self.rd.dast;
        let mut seen: crate::fx::HashSet<NodeId> = Default::default();
        for &(t, e) in elems {
            let row = self.rd.own_row(t, e);
            let (node, scope) = (row.node, row.name_scope);
            if node == NodeId::NONE
                || d.kind(node) != NodeKind::Element
                || row.component_type.prop_index("weight").is_none()
                || !seen.insert(node)
            {
                continue;
            }
            let Some(a) = d.attr_peek(node, "weight") else {
                continue;
            };
            if let Some(text) = self.rd.attr_text(a) {
                if text.trim().parse::<f64>().is_ok_and(|w| w < 0.0) {
                    let mut error = crate::Diagnostic::warning(
                        "doenet-e0114",
                        Some(node),
                        WEIGHT_BELOW_ZERO.into(),
                    );
                    error.kind = crate::diagnostics::Kind::Error;
                    error.attribute = Some("weight".into());
                    self.ar.report(error);
                }
                continue;
            }
            if let Some((reference, ty, input)) = self.weight_input(t, scope, a) {
                let taken = crate::components::inputs::slider::values_taken(ty, |name| {
                    d.attr_peek(input, name)
                        .map(|a| self.rd.attr_text(a).unwrap_or_else(|| "$".into()))
                });
                let (message, meanwhile) = match taken {
                    Some(values) if values.iter().all(|&v| v >= 0.0) => continue,
                    Some(_) => (
                        format!(
                            "`weight` is read from `{reference}`, which a reader may make a number below 0: while it is one, the weight is 0"
                        ),
                        "0",
                    ),
                    None => (
                        format!(
                            "`weight` is read from `{reference}`, which a reader enters: while that is no number, the weight is 1, and while it is below 0, 0"
                        ),
                        "1",
                    ),
                };
                let mut info =
                    crate::Diagnostic::info("cells-setting-default", Some(node), message);
                info.args = crate::diagnostics::texts(crate::diagnostics::meanwhile_args(
                    "weight",
                    crate::diagnostics::Meanwhile::Default(meanwhile),
                ));
                info.attribute = Some("weight".into());
                self.ar.report(info);
                continue;
            }
            if let Some(m) = self.rd.single_macro(a)
                && let Ok(p) = self.rd.plan_ref_naming(&mut self.ar, t, scope, m)
                && self.ar.refs[p.index()].prop.is_none()
                && let Some((rt, re)) = self.rd.static_target(&self.ar, t, p)
                && let ty = self.rd.own_row(rt, re).component_type
                && let Some(pi) = ty.default_prop().and_then(|n| ty.prop_index(n))
                && !ty.is_input()
                && let Some(Source::Leaf(Leaf::Const(w) | Leaf::Given(w, _))) = self.tables
                    [rt.index()]
                .plans
                .get(re.index())
                .and_then(|p| p.props.get(pi))
                && w.min(0.0) < 0.0
            {
                let mut warning = crate::Diagnostic::warning(
                    "doenet-w0278",
                    Some(node),
                    WEIGHT_BELOW_ZERO.into(),
                );
                warning.attribute = Some("weight".into());
                self.ar.report(warning);
            }
        }
    }

    /// The input `weight` attribute `a` reads, by a reference written in
    /// it, in the scope of element `scope` of template `t`: as the
    /// reference shows it, its type and its node.
    fn weight_input(
        &self,
        t: TemplateId,
        scope: ElemId,
        a: crate::dast::AttrId,
    ) -> Option<(String, ComponentType, NodeId)> {
        let d = self.rd.dast;
        if !self.rd.reads_an_input(t, scope, d.attr_children(a)) {
            return None;
        }
        let direct = d.attr_children(a).iter().copied().find_map(|k| {
            if d.kind(k) != NodeKind::Macro {
                return None;
            }
            let names = d.macro_path(k);
            let (hops, e) = self
                .rd
                .lookup_in_doc(t, scope, names[0], 0, k)
                .ok()
                .flatten()?;
            let el = self.rd.own_row(self.rd.template_up(t, hops), e);
            (el.component_type.is_input() && names.len() == 1).then(|| {
                (
                    format!("${}", d.macro_written(k)),
                    el.component_type,
                    el.node,
                )
            })
        });
        // An input read through other values: the reference itself.
        direct.or_else(|| {
            let text = d.attr_children(a).iter().map(|&k| match d.kind(k) {
                NodeKind::Macro => format!("${}", d.macro_written(k)),
                _ => d.str(k).to_string(),
            });
            Some((
                text.collect::<String>().trim().to_string(),
                crate::components::Role::MathValue.ty(),
                NodeId::NONE,
            ))
        })
    }
}

impl Planning<'_> {
    /// Award content `nodes` that is one `<conditionalContent>` and blank
    /// text (#5218): the choice element and each case's content as
    /// written, where it is reactive and no case names an element of its
    /// own, which a reference from the award couldn't reach.
    fn lone_conditional(
        &self,
        t: TemplateId,
        award: ElemId,
        nodes: &[NodeId],
    ) -> Option<(ElemId, Vec<Vec<NodeId>>)> {
        let d = self.rd.dast;
        let mut content = nodes.iter().copied().filter(|&n| !self.rd.is_blank(n));
        let (Some(n), None) = (content.next(), content.next()) else {
            return None;
        };
        if d.kind(n) != NodeKind::Element || d.str(n) != "conditionalContent" {
            return None;
        }
        let k = (self.rd.elem_children(t, award).into_iter())
            .find(|&x| self.rd.own_row(t, x).node == n)?;
        let Body::Choice(cid) = self.rd.own_row(t, k).body else {
            return None;
        };
        let def = self.rd.choice(cid);
        if !def.reactive || def.branches.len() + 2 > crate::limits::MAX_VEC_IN {
            return None;
        }
        let branches: Vec<Vec<NodeId>> =
            if def.branches.len() == 1 && d.attr_peek(n, "condition").is_some() {
                vec![d.children(n).to_vec()]
            } else {
                d.children(n)
                    .iter()
                    .copied()
                    .filter(|&c| d.kind(c) == NodeKind::Element)
                    .map(|c| d.children(c).to_vec())
                    .collect()
            };
        fn names_any(d: &crate::dast::Dast, nodes: &[NodeId]) -> bool {
            nodes.iter().any(|&c| {
                d.kind(c) == NodeKind::Element
                    && (d.attr_peek(c, "name").is_some() || names_any(d, d.children(c)))
            })
        }
        (branches.len() == def.branches.len()
            && !branches.iter().any(|b| names_any(d, b))
            && !self.rd.cases_hold_elements(cid))
        .then_some((k, branches))
    }
}
