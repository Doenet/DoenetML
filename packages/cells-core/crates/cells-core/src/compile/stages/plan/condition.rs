//! Conditions: comparisons and boolean operators over math, planned as
//! hidden ports of an element.
//!
//! An operand that lowers to numeric operators is compared numerically.
//! One that does not is a symbolic math source: `=` and `!=` then compare
//! the two expressions in the engine, and `<`, `>` and a lone operand
//! evaluate the expression to a number first.

use super::Planning;
use crate::compile::*;
use crate::program::{EQ_TOL, NormalizeFor, TextMatch};

mod against_list;
mod constant;
mod counted;
pub(crate) use constant::constant_condition;

/// How many references deep a comparison follows a math that holds one
/// reference to find whether it is written `unordered` (ADR 0104).
const UNORDERED_DEPTH: usize = 8;

/// How `=` compares two expressions that are not both numeric: as written
/// (`symbolicEquality`) or by value, after `post` on both sides, and how
/// values with entries match (`matchPartial`, `unorderedCompare`,
/// `matchByExactPositions`; ADR 0041, decision 7).
#[derive(Debug, Clone, Copy)]
pub(super) struct Compare {
    pub(super) syntactic: bool,
    pub(super) post: Post,
    /// Some entries matching gives a fraction (`matchPartial`).
    pub(super) partial: bool,
    /// Whether another award of the answer can give full credit, where
    /// `partial` ([`Planning::say_one_value_against_a_list`]).
    pub(super) beside_full: bool,
    /// Entries match in any order (`unorderedCompare`).
    pub(super) unordered: bool,
    /// Entries match only where they stand (`matchByExactPositions`).
    pub(super) exact_positions: bool,
    /// `unorderedCompare="false"` written nearest: ordered, a value
    /// written `unordered` included (#3710).
    pub(super) ordered: bool,
    /// The answer, award or when whose `matchByExactPositions` this is,
    /// where it is written on one ([`Planning::warn_exact_unneeded`]).
    pub(super) exact_at: Option<NodeId>,
    /// How far numbers may differ (`allowedErrorInNumbers`, ADR 0077),
    /// relative unless `error_is_absolute`, in exponents too with
    /// `error_in_exponents`: 0 for exact, None where it isn't written, or
    /// says the default, roundoff alone.
    pub(super) allowed_error: Option<f64>,
    /// The reference `allowedErrorInNumbers` is written as, alone
    /// (`"$tol"`), in place of `allowed_error` (#5580): the comparison
    /// takes it as a third operand ([`Planning::with_error_operand`]).
    pub(super) error_ref: Option<NodeId>,
    /// `error_ref` planned in the wiring compared in
    /// ([`Planning::with_error_operand`]): a number.
    pub(super) error_port: Option<Port>,
    pub(super) error_is_absolute: bool,
    pub(super) error_in_exponents: bool,
    /// A blank matches a blank (`matchBlanks`, ANSWERS-1.9, VALUES-2.5).
    pub(super) match_blanks: bool,
    /// Texts match without regard to case (`caseInsensitiveMatch`).
    pub(super) case_insensitive: bool,
    /// How many sign errors a match forgives (`numSignErrorsMatched`).
    pub(super) sign_errors: u8,
    /// How many items of a list must match a periodic set
    /// (`numPeriodicSetMatchesRequired`), 0 for the default.
    pub(super) periodic_matches: u8,
    /// How many entries of a list of texts whose length only the run knows
    /// are compared (`PlanCtx::live_cap`), where the element is one compiled
    /// again to read more. None refuses such a list.
    pub(super) live_texts: Option<usize>,
    /// The attribute `simplifyOnCompare` and the element it is written on,
    /// where it is one reference, in place of `post`'s simplify: the
    /// comparison is symbolic, and each side is simplified as what it reads
    /// says as the document runs ([`Planning::with_operands`]).
    pub(super) level_ref: Option<(NodeId, AttrId)>,
    /// `level_ref` planned in the wiring compared in, a text.
    pub(super) level_port: Option<Port>,
    /// `expandOnCompare`, where `level_ref` is.
    pub(super) level_expand: bool,
    /// How far a literal `simplifyOnCompare` simplifies.
    pub(super) simplify: crate::program::Simplify,
    /// The on/off settings read from a value (`symbolicEquality="$b"`),
    /// each by its place in [`FLAGS`]: every field above is as with these
    /// on, and [`Planning::each_way`] plans the comparison with each on and
    /// off.
    pub(super) live: [Option<Live>; FLAGS.len()],
}

/// The on/off settings of a comparison.
const FLAGS: [&str; 9] = [
    "symbolicEquality",
    "expandOnCompare",
    "unorderedCompare",
    "matchPartial",
    "matchByExactPositions",
    "allowedErrorIsAbsolute",
    "includeErrorInNumberExponents",
    "matchBlanks",
    "caseInsensitiveMatch",
];

/// The most of them a comparison reads from values: each doubles what is
/// planned.
const MAX_LIVE_FLAGS: usize = 5;

/// What an on/off setting reads, which can change as the document runs.
#[derive(Debug, Clone, Copy)]
pub(super) enum Live {
    /// One reference to a boolean.
    Ref(RefId),
    /// A condition (`"not $b"`, `"$n > 2"`).
    Written(AttrId),
}

/// An on/off setting (ATTRIBUTES-1.4).
#[derive(Debug, Clone, Copy)]
pub(super) enum OnOff {
    Is(bool),
    Live(Live),
}

impl Default for Compare {
    fn default() -> Self {
        Compare {
            syntactic: false,
            post: Post::None,
            partial: false,
            beside_full: false,
            unordered: false,
            exact_positions: false,
            ordered: false,
            exact_at: None,
            allowed_error: None,
            error_ref: None,
            error_port: None,
            error_is_absolute: false,
            error_in_exponents: false,
            match_blanks: false,
            case_insensitive: false,
            sign_errors: 0,
            periodic_matches: 0,
            live_texts: None,
            level_ref: None,
            level_port: None,
            level_expand: false,
            simplify: crate::program::Simplify::None,
            live: [None; FLAGS.len()],
        }
    }
}

impl Compare {
    /// Whether a setting is read from a value.
    pub(super) fn is_live(&self) -> bool {
        self.live.iter().any(Option::is_some)
    }

    /// Compared with content that is `unordered` itself as `content` says,
    /// where no `unorderedCompare` is written `false`.
    pub(super) fn beside_content(mut self, content: OnOff) -> Compare {
        if self.live[2].is_none() && !self.unordered && !self.ordered {
            match content {
                OnOff::Is(on) => self.unordered = on,
                OnOff::Live(live) => {
                    self.unordered = true;
                    self.live[2] = Some(live);
                }
            }
        }
        self
    }

    /// Of its settings read from values, only `caseInsensitiveMatch`: two
    /// texts compared whole read no other.
    pub(super) fn of_case(mut self) -> Compare {
        self.live[..8].fill(None);
        self
    }

    /// With the setting at `k` of [`FLAGS`], read from a value, on or off.
    fn with_flag(mut self, k: usize, on: bool) -> Compare {
        self.live[k] = None;
        match FLAGS[k] {
            "symbolicEquality" if !on => {
                self.syntactic = false;
                self.post = Post::None;
                (self.level_ref, self.level_port) = (None, None);
                // It does nothing but where the comparison is symbolic.
                self.live[1] = None;
            }
            "symbolicEquality" => {}
            "expandOnCompare" => {
                self.level_expand = on;
                if self.syntactic && self.level_ref.is_none() {
                    self.post = Post::of_level(self.simplify, on);
                }
            }
            "unorderedCompare" => (self.unordered, self.ordered) = (on, !on),
            "matchPartial" => self.partial = on,
            "matchByExactPositions" => self.exact_positions = on,
            "allowedErrorIsAbsolute" => self.error_is_absolute = on,
            "includeErrorInNumberExponents" => self.error_in_exponents = on,
            "matchBlanks" => self.match_blanks = on,
            _ => self.case_insensitive = on,
        }
        self
    }

    /// As the engine's options.
    pub(super) fn opts(&self) -> crate::sym::CompareOpts {
        crate::sym::CompareOpts {
            unordered: self.unordered,
            partial: self.partial,
            exact_positions: self.exact_positions,
            syntactic: self.syntactic,
            allowed_error_bits: self.allowed_error.and_then(crate::sym::error_bits),
            error_is_absolute: self.error_is_absolute,
            error_in_exponents: self.error_in_exponents,
            simplify: crate::program::Simplify::None,
            expand: false,
            match_blanks: self.match_blanks,
            case_insensitive: self.case_insensitive,
            sign_errors: self.sign_errors,
            periodic_matches: self.periodic_matches,
            error_from_arg: self.error_port.is_some(),
        }
    }

    /// Side `a` of a condition's symbolic comparison, simplified as the
    /// value `simplifyOnCompare` names says (ATTRIBUTES-1.4, #5713).
    fn side(&self, wiring: &mut ElemWiring, a: Port) -> Port {
        match self.leveled(wiring, Arg::Own(a), NormalizeFor::Side) {
            Arg::Own(a) => a,
            _ => a,
        }
    }

    /// The operands of [`Compare::content_equals`], a response and the
    /// content it is compared with: each simplified as the value
    /// `simplifyOnCompare` names says (ATTRIBUTES-1.4, #5713), and the
    /// allowed error read from a value (#5580).
    pub(super) fn content_operands(&self, wiring: &mut ElemWiring, sides: [Arg; 2]) -> Vec<Arg> {
        let mut args: Vec<Arg> = sides
            .into_iter()
            .map(|a| self.leveled(wiring, a, NormalizeFor::Content))
            .collect();
        args.extend(self.error_port.map(Arg::Own));
        args
    }

    /// `a` simplified as `level_port` says, itself where there is none.
    fn leveled(&self, wiring: &mut ElemWiring, a: Arg, to: NormalizeFor) -> Arg {
        let Some(level) = self.level_port else {
            return a;
        };
        let by = SymKind::NormalizeBy {
            expand: self.level_expand,
            to,
        };
        Arg::Own(wiring.hidden(Source::op(OpSpec::Sym(by), vec![a, Arg::Own(level)])))
    }

    /// The operands of a comparison of `a` and `b` in the engine
    /// ([`Compare::equals`]): with the allowed error read from a value,
    /// that too (#5580).
    pub(super) fn operands(&self, a: Port, b: Port) -> Vec<Port> {
        let mut ports = vec![a, b];
        ports.extend(self.error_port);
        ports
    }

    /// As the engine's options for a pair of references compared in the
    /// engine ([`Post::ComparePair`]), each side simplified and expanded
    /// as `post` says, where nothing before did (ADR 0095).
    pub(super) fn pair_opts(&self) -> crate::sym::CompareOpts {
        use crate::program::Simplify;
        let (simplify, expand) = match self.post {
            Post::Simplify => (Simplify::Full, false),
            Post::Expand => (Simplify::None, true),
            Post::SimplifyExpand => (Simplify::Full, true),
            Post::Level { level, expand } => (Simplify::Level(level), expand),
            _ => (Simplify::None, false),
        };
        crate::sym::CompareOpts {
            simplify,
            expand,
            ..self.opts()
        }
    }

    /// The equality in the engine of a submitted response with an
    /// award's or answer's content, each side simplified and expanded as
    /// `simplifyOnCompare` and `expandOnCompare` say (`boolean.symbolic-
    /// equality`, `answer.compare-settings`), as a `<when>` simplifies
    /// both sides of its `=`; else [`Compare::equals`].
    pub(super) fn content_equals(&self) -> SymKind {
        match self.post {
            Post::Simplify | Post::Expand | Post::SimplifyExpand | Post::Level { .. } => {
                SymKind::Compare {
                    opts: self.pair_opts(),
                }
            }
            _ => self.equals(),
        }
    }

    /// The equality in the engine: as written, or by value, and how
    /// entries match when that is asked.
    pub(super) fn equals(&self) -> SymKind {
        if self.partial
            || self.unordered
            || self.exact_positions
            || self.allowed_error.is_some()
            || self.error_ref.is_some()
            || self.match_blanks
            || self.case_insensitive
            || self.sign_errors > 0
            || self.periodic_matches > 0
        {
            SymKind::Compare { opts: self.opts() }
        } else if self.syntactic {
            SymKind::EqualsSyntax
        } else {
            SymKind::Equals
        }
    }
}

/// The most entries of a list of texts of a live length that are compared:
/// two such lists are one instruction's inputs.
pub(super) const MOST_TEXTS: usize = crate::limits::MAX_WIDE_VEC_IN / 2;

/// The values chosen in a choice input, a list of texts whose count follows
/// the choice ([`Planning::chosen_texts`]).
struct ChosenTexts {
    /// How many are chosen.
    count: RefId,
    /// Each entry it can have, the missing value past its end.
    items: Vec<RefId>,
    /// The list of a live length this is, whose first entries alone these
    /// are: a longer one is refused as the document runs, never cut.
    list: Option<RefId>,
}

/// Planning, conditions: comparisons and boolean operators over math, as hidden
/// ports of the element. Never reads another element's plan (ADR 0029).
impl<'a> Planning<'a> {
    /// Where `nodes` is the condition of the first iteration written of a
    /// repeat of choices or awards whose count changes (#3694), that count is
    /// one of a collection as many as the iterations written are read of.
    pub(super) fn caps_live_items(
        &mut self,
        (t, e, scope): (TemplateId, ElemId, ElemId),
        nodes: &[NodeId],
        wiring: &mut ElemWiring,
    ) -> Result<()> {
        if let &[count, place] = nodes
            && let Some(most) = self.rd.dast.live_choice_macro(count)
            && self.rd.dast.str(place).trim() == ">= 1"
        {
            let value = (self.rd).value_children(&mut self.ar, t, scope, vec![count])?;
            let text = super::attrs::TextRead::default();
            let count = self.plan_value_children(t, e, scope, &value, text)?;
            let count = wiring.hidden(count);
            wiring.caps(count, most, most);
        }
        Ok(())
    }

    /// A condition as hidden ports of element `e`; returns the port holding
    /// 1 or 0. Comparisons (`< <= > >= = !=`), `and`/`&&`, `or`/`||`,
    /// `not`/`!`, parentheses, `true`, `false`, and math operands; a bare
    /// operand holds when it is nonzero.
    pub(super) fn plan_condition(
        &mut self,
        t: TemplateId,
        e: ElemId,
        wiring: &mut ElemWiring,
        nodes: &[NodeId],
    ) -> Result<Port> {
        if let Some(port) = self.plan_text_condition(t, e, nodes, Compare::default(), wiring)? {
            return Ok(port);
        }
        let (toks, src) = self.condition_tokens(t, e, nodes)?;
        // An unordered math compares in any order, as the same words in a
        // `<boolean>` do (ATTRIBUTES-1.3, #5356).
        let (unordered, unordered_by_value) = self.unordered_refs(t, &toks);
        let kinds = self.ref_kinds(t, &toks);
        let mut p = CondParser {
            t,
            toks: &toks,
            pos: 0,
            dast: self.rd.dast,
            src,
            compare: Compare::default(),
            unordered,
            unordered_by_value,
            kinds,
            counting: false,
        };
        let port = p.or(self, wiring)?;
        if p.pos != toks.len() {
            return Err(p.err(format!("unexpected {:?}", toks[p.pos])));
        }
        Ok(port)
    }

    /// `math_tokens` for a condition, where a boolean may be read.
    fn condition_tokens<'n>(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &'n [NodeId],
    ) -> Result<(Vec<Token>, MathSrc<'n>)> {
        let was = std::mem::replace(&mut self.ar.booleans_in_math, true);
        let r = self.rd.math_tokens(&mut self.ar, t, scope, nodes);
        self.ar.booleans_in_math = was;
        r.map(|(mut toks, src)| {
            expr::absolute_bars(&mut toks);
            (toks, src)
        })
    }

    /// What each reference among `toks` reads, where the templates tell.
    pub(super) fn ref_kinds(&mut self, t: TemplateId, toks: &[Token]) -> Vec<RefKind> {
        self.read_shown_equations(t, toks);
        toks.iter()
            .filter_map(|tok| match tok {
                Token::Cell(p) => Some(*p),
                _ => None,
            })
            .filter_map(|p| {
                let in_brackets = self.is_list_in_brackets(t, p);
                let kind = (self.kind_in_condition(t, p))
                    .or_else(|| in_brackets.then_some(ValueKind::List))?;
                Some(RefKind {
                    p,
                    kind,
                    node: self.ar.refs[p.index()].node,
                    list: in_brackets
                        || self.rd.names_a_list(&self.ar, t, p)
                        || self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::List),
                })
            })
            .collect()
    }

    /// The kind of value `p` reads in a condition: a line response's its
    /// equation, a math, as the line's is (#4481).
    fn kind_in_condition(&self, t: TemplateId, p: RefId) -> Option<ValueKind> {
        let line = |ty: crate::components::types::PropType| matches!(ty, crate::components::types::PropType::Is(ty) if ty.shows_equation());
        match self.rd.ref_type(&self.ar, t, p) {
            crate::compile::Typed::Is(ty) if line(ty) => Some(ValueKind::Math),
            _ => self.rd.ref_value_kind(&self.ar, t, p),
        }
    }

    /// Each bare reference in condition `toks` to a component with no value
    /// that shows its equation (a `<line>`) reads that equation, as a math
    /// does (REFERENCES-2.2, #4166): `$l = $m` compares two lines.
    pub(super) fn read_shown_equations(&mut self, t: TemplateId, toks: &[Token]) {
        for tok in toks {
            let Token::Cell(p) = *tok else {
                continue;
            };
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
                continue;
            }
            let Ok(Some(ty)) = self.rd.ref_target_type(&self.ar, t, p) else {
                continue;
            };
            if ty.shows_equation()
                && let Some(prop) = RefProp::named(ty, "equation")
            {
                self.ar.ref_mut(p).prop = Some(prop);
            }
        }
    }

    /// A condition over a text value: `$t = rain`, `rain != $t`, `$t = $ti`,
    /// one `=` or `!=` with a lone text reference or literal text on each
    /// side, planned as the texts' equality as written; or such comparisons and others
    /// joined by `and`, `or`, `not` and parentheses (`$mi = x and $ti =
    /// hi`, VALUES-1.4), split on the text as written so a literal text
    /// keeps its spelling. `None` when no text value is involved; any other
    /// use of one is refused.
    fn plan_text_condition(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        self.say_one_value_against_a_list(t, scope, nodes, compare);
        let (spelled, refs) = self.spelled(nodes);
        let clauses = Clauses {
            t,
            scope,
            nodes,
            refs: &refs,
            compare,
        };
        self.plan_spelled_text(&clauses, &spelled, wiring)
    }

    /// `nodes` as text, each reference spelled as a placeholder, so the
    /// sides of a comparison can be split on the text as written; and what
    /// each placeholder stands for.
    fn spelled(&self, nodes: &[NodeId]) -> (String, Vec<NodeId>) {
        let d = self.rd.dast;
        let mut spelled = String::new();
        let mut refs = Vec::new();
        for &n in nodes {
            match d.kind(n) {
                // A placeholder's mark in the text itself is no character of
                // an answer.
                NodeKind::Text => spelled.push_str(
                    &(d.str(n).replace('\u{0}', " "))
                        .replace('≠', "!=")
                        .replace('≤', "<=")
                        .replace('≥', ">="),
                ),
                // A reference, or an element in a value position (ADR 0113).
                NodeKind::Macro | NodeKind::Element => {
                    spelled.push_str(&format!("\u{0}{}\u{0}", refs.len()));
                    refs.push(n);
                }
                _ => {}
            }
        }
        (spelled, refs)
    }

    /// The values written with commas between them, in no brackets, on a side
    /// of a comparison of maths in `nodes` (`1, 2 = $l`): they are no list
    /// (boolean.lists). None where a side is a text or texts, whose commas
    /// are characters of it.
    pub(super) fn commas_on_a_side(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Option<String> {
        let (spelled, refs) = self.spelled(nodes);
        if !spelled.contains(',') {
            return None;
        }
        let mut clauses = vec![Clause::parse(&spelled)];
        while let Some(clause) = clauses.pop() {
            let leaf = match clause {
                Clause::Or(parts) | Clause::And(parts) => {
                    clauses.extend(parts.into_iter().rev());
                    continue;
                }
                Clause::Not(part) => {
                    clauses.push(*part);
                    continue;
                }
                Clause::Leaf(leaf) => leaf,
            };
            let Some((lhs, rhs, _)) = split_equality(&leaf) else {
                continue;
            };
            let several = [&lhs, &rhs]
                .into_iter()
                .find(|side| crate::components::one_value::comma_outside_brackets(side));
            let Some(several) = several else {
                continue;
            };
            if placeholders(&leaf).any(|k| {
                self.reads_text(t, scope, refs[k])
                    || self.chosen_texts(t, scope, refs[k]).is_some()
                    || self.names_text_list(t, scope, refs[k])
            }) {
                continue;
            }
            let mut written = several.trim().to_string();
            for k in placeholders(several) {
                let d = self.rd.dast;
                let name = match d.kind(refs[k]) {
                    NodeKind::Macro => format!("${}", d.macro_written(refs[k])),
                    _ => format!("<{}>", d.str(refs[k])),
                };
                written = written.replace(&format!("\u{0}{k}\u{0}"), &name);
            }
            return Some(written);
        }
        None
    }

    /// Whether reference `m` names an answer whole, which is its response.
    fn names_an_answer(&self, t: TemplateId, scope: ElemId, m: NodeId) -> bool {
        let d = self.rd.dast;
        let &[name] = d.macro_path(m) else {
            return false;
        };
        let Ok(Some((hops, e))) = self.rd.lookup_in_doc(t, scope, name, d.source_doc(m), m) else {
            return false;
        };
        let ty = (self.rd.referent_row(self.rd.template_up(t, hops), e)).component_type;
        ty.def().machinery == Some(crate::components::Machinery::Answer)
    }

    /// Whether node `n` reads a text value, a response of an answer that
    /// is one (`$a.submittedResponse`) among them (#4487).
    fn reads_text(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> bool {
        self.rd.node_reads_text(t, scope, n)
            || self.rd.dast.kind(n) == NodeKind::Macro
                && (crate::compile::names_responses(self.rd.dast, n)
                    || self.names_an_answer(t, scope, n))
                && (self
                    .rd
                    .plan_value_ref(&mut self.ar, t, scope, n, "a condition"))
                .is_ok_and(|p| self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text))
            || (self.rd.dast.names_by_what_holds_it(n) || self.names_in_an_iteration(n))
                && (self.text_ref(t, scope, n)).is_ok_and(|p| {
                    // A conditional's, by what its cases hold.
                    let ty = self.rd.ref_type(&self.ar, t, p);
                    self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text)
                        || matches!(ty, crate::compile::Typed::Is(ty)
                                if ty.value_kind() == Some(ValueKind::Text))
                })
    }

    /// Whether `n` names something in an iteration (`$r[2].x`).
    fn names_in_an_iteration(&self, n: NodeId) -> bool {
        let d = self.rd.dast;
        d.kind(n) == NodeKind::Macro && d.macro_has_index(n) && !d.macro_ends_in_index(n)
    }

    /// The reference of node `n`, which reads a text, or that of the one
    /// text the group it names holds (LISTS-2.4).
    fn text_ref(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Result<RefId> {
        let p = (self.rd).plan_value_ref(&mut self.ar, t, scope, n, "a condition")?;
        self.rd.through_groups_of_one(&mut self.ar, t, p)
    }

    /// [`plan_text_condition`](Self::plan_text_condition) of `spelled`,
    /// all or a part of the text `clauses` is of.
    fn plan_spelled_text(
        &mut self,
        clauses: &Clauses<'_>,
        spelled: &str,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        let &Clauses {
            t,
            scope,
            refs,
            compare,
            ..
        } = clauses;
        // Two lists of texts compared (`<list type="text">$a $b</list> =
        // <list type="text">x y</list>`): entry by entry, each text one
        // entry (answer.text-list).
        if let Some(port) = self.text_lists_compared(clauses, spelled, wiring)? {
            return Ok(Some(port));
        }
        // A list beside a text, plain text or another list, compared or
        // in a membership (boolean.lists, boolean.compare-text, #3536).
        if let Some(port) = self.list_relation(t, scope, spelled, refs, compare, wiring)? {
            return Ok(Some(port));
        }
        // A text read only as `isblank($t)` (VALUES-2.5, VALUES-2.4) is the
        // general parser's: no text is compared.
        // A list of texts in a clause of an `and` or an `or` (#4880).
        if !placeholders(spelled).any(|k| {
            let m = refs[k];
            (self.reads_text(t, scope, m) && !only_in_isblank(spelled, k))
                || self.chosen_texts(t, scope, m).is_some()
                || self.names_text_list(t, scope, m)
        }) {
            return Ok(None);
        }
        match Clause::parse(spelled) {
            Clause::Leaf(_) => self.text_clause(clauses, spelled, wiring).map(Some),
            tree => self.plan_clause(clauses, &tree, wiring).map(Some),
        }
    }

    /// `spelled`, a part of the text `clauses` is of, where it compares two
    /// lists of texts, each written alone on its side: the comparison,
    /// negated for `!=` ([`Self::text_list_condition`]).
    fn text_lists_compared(
        &mut self,
        clauses: &Clauses<'_>,
        spelled: &str,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        let &Clauses {
            t,
            scope,
            refs,
            compare,
            ..
        } = clauses;
        let lone = |s: &str| {
            s.trim()
                .strip_prefix('\u{0}')
                .and_then(|r| r.strip_suffix('\u{0}'))
                .and_then(|k| k.parse::<usize>().ok())
        };
        if let Some((lhs, rhs, negate)) = split_equality(spelled)
            && let (Some(a), Some(b)) = (lone(&lhs), lone(&rhs))
            && let Some(port) =
                self.text_list_condition(t, scope, (refs[a], refs[b]), compare, wiring)?
        {
            return Ok(Some(if negate {
                wiring.hidden(Source::computed(OpSpec::Not, vec![port]))
            } else {
                port
            }));
        }
        Ok(None)
    }

    /// Whether `n`, a reference or an element in a value position, names
    /// a list of texts.
    fn names_text_list(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> bool {
        let refs = self.ar.refs.len();
        let found = self
            .rd
            .plan_value_ref(&mut self.ar, t, scope, n, "a condition")
            .ok()
            // Not a property of one (`$l.numItems`).
            .filter(|p| self.ar.refs[p.index()].prop.is_none())
            .and_then(|p| self.rd.read_target(&self.ar, t, p))
            .is_some_and(|(rt, x)| {
                self.rd.own_row(rt, x).component_type.list_entry()
                    == Some(crate::components::EntryKind::Text)
            });
        self.ar.truncate_refs(refs);
        found
    }

    /// Lists of texts `sides` (each a reference or a `<list>` written in a
    /// value position) compared entry by entry as an answer's texts are,
    /// in order unless `unorderedCompare`, with a fraction under
    /// `matchPartial` (answer.text-list). None unless both are lists of
    /// texts whose counts are known at load.
    fn text_list_condition(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        sides: (NodeId, NodeId),
        compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        // Both sides read first, nothing recorded: a side that is no list
        // of texts leaves the condition to the general parser.
        let mut lists: Vec<RefId> = Vec::with_capacity(2);
        // A list's own `unordered` (LISTS-2.3), as `unorderedCompare`.
        let mut unordered = compare.unordered;
        let mut by_value: Vec<RefId> = Vec::new();
        for n in [sides.0, sides.1] {
            let Ok(p) = self
                .rd
                .plan_value_ref(&mut self.ar, t, scope, n, "a condition")
            else {
                return Ok(None);
            };
            let Some((rt, x)) = self.rd.read_target(&self.ar, t, p) else {
                return Ok(None);
            };
            let row = self.rd.own_row(rt, x);
            if self.ar.refs[p.index()].prop.is_some()
                || row.component_type.list_entry() != Some(crate::components::EntryKind::Text)
            {
                return Ok(None);
            }
            if !compare.ordered {
                match self.list_unordered(p, (rt, x)) {
                    Ok(on) => unordered |= on,
                    Err(flag) => by_value.push(flag),
                }
            }
            lists.push(p);
        }
        let mut entries: Vec<Vec<Port>> = Vec::with_capacity(2);
        for p in lists {
            let count = match self.static_entries(t, p) {
                Some(k) if k > 0 && k < 32 => k,
                _ => return Ok(None),
            };
            entries.push(
                (1..=count)
                    .map(|k| {
                        let q = self.entry_ref(t, p, k);
                        wiring.hidden(Source::reference(q))
                    })
                    .collect(),
            );
        }
        let (typed, wanted) = (entries[0].len(), entries[1].len());
        let mut args = entries.concat();
        let args: Vec<Port> = std::mem::take(&mut args);
        let equal = |wiring: &mut ElemWiring, unordered: bool| {
            let op = SymKind::TextListEquals {
                typed: crate::limits::byte(typed),
                n: crate::limits::byte(wanted),
                case_insensitive: compare.case_insensitive,
                partial: compare.partial,
                unordered,
                exact: compare.exact_positions,
                live: 0,
            };
            wiring.hidden(Source::computed(OpSpec::Sym(op), args.clone()))
        };
        Ok(Some(Self::in_order_or_not(
            wiring, unordered, &by_value, equal,
        )))
    }

    /// One relation with a list on a side (boolean.lists, #3536), whose
    /// entries are known at load: `=` or `!=` between a list of texts and
    /// a text, plain text or another list of texts, entry by entry (a text
    /// is one entry, never split, boolean.compare-text); a membership or a
    /// containment over texts (`elementof`, `subset`, `superset` and their
    /// negations), a text one entry; and `=` or `!=` between two lists of
    /// any type one of which is empty (two empty lists are equal, whatever
    /// the settings). `None` leaves the condition to the rest.
    fn list_relation(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        spelled: &str,
        refs: &[NodeId],
        compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        let (lhs, rel, rhs) = match split_equality(spelled) {
            Some((l, r, negate)) => (l, if negate { "!=" } else { "=" }, r),
            None => match split_set_relation(spelled) {
                Some(x) => x,
                None => return Ok(None),
            },
        };
        enum Side {
            /// The texts chosen in a choice input that selects several, or
            /// its `selectedValues`: a list whose count follows the choice.
            Chosen(ChosenTexts),
            /// A list, by its reference, and whether its entries are texts.
            List(RefId, bool),
            /// A text read by reference: one entry.
            One(NodeId),
            /// Plain text: one entry.
            Lit(String),
        }
        let mut sides = Vec::with_capacity(2);
        for s in [&lhs, &rhs] {
            let lone = s
                .strip_prefix('\u{0}')
                .and_then(|r| r.strip_suffix('\u{0}'))
                .and_then(|k| k.parse::<usize>().ok());
            sides.push(match lone {
                Some(k) => {
                    let n = refs[k];
                    if let Some(chosen) = (self.chosen_texts(t, scope, n))
                        .or_else(|| self.texts_of_a_live_list(t, scope, n, compare.live_texts?))
                    {
                        sides.push(Side::Chosen(chosen));
                        continue;
                    }
                    let list = self
                        .rd
                        .plan_value_ref(&mut self.ar, t, scope, n, "a condition")
                        .ok()
                        .and_then(|p| {
                            let (rt, x) = self.rd.read_target(&self.ar, t, p)?;
                            let ty = self.rd.own_row(rt, x).component_type;
                            ty.list_entry()
                                .map(|e| (p, e == crate::components::EntryKind::Text))
                        });
                    match list {
                        Some((p, true)) => Side::List(p, true),
                        // A text a response records, whose type alone may
                        // hold a list, is one too.
                        _ if self.reads_text(t, scope, n) => Side::One(n),
                        Some((p, text)) => Side::List(p, text),
                        None => return Ok(None),
                    }
                }
                None if s.contains('\u{0}') => return Ok(None),
                None => Side::Lit(s.to_string()),
            });
        }
        let text_list = |s: &Side| matches!(s, Side::List(_, true) | Side::Chosen(_));
        let any_list = |s: &Side| matches!(s, Side::List(..) | Side::Chosen(_));
        let equality = matches!(rel, "=" | "!=");
        // Two lists of any type, compared: only an empty one is decided
        // here, as the engine reads an empty list as a blank.
        let both_lists = any_list(&sides[0]) && any_list(&sides[1]);
        if !(text_list(&sides[0]) || text_list(&sides[1]) || (equality && both_lists)) {
            return Ok(None);
        }
        // A text list's entries are texts: a list of another type beside
        // one is left to the rest.
        if !equality || !both_lists {
            for s in &sides {
                if let Side::List(_, false) = s {
                    return Ok(None);
                }
            }
        }
        let mut counts = [0usize; 2];
        for (k, s) in sides.iter().enumerate() {
            counts[k] = match s {
                Side::List(p, _) => match self.static_entries(t, *p) {
                    Some(n) if n < 32 => n,
                    _ => return Ok(None),
                },
                Side::Chosen(c) => c.items.len(),
                _ => 1,
            };
        }
        let live = |k: usize| matches!(sides[k], Side::Chosen(_));
        let live = [live(0), live(1)];
        let constant = |wiring: &mut ElemWiring, v: bool| {
            wiring.hidden(Source::constant(if v { 1.0 } else { 0.0 }))
        };
        let negated = |wiring: &mut ElemWiring, p: Port, not: bool| {
            if not {
                wiring.hidden(Source::computed(OpSpec::Not, vec![p]))
            } else {
                p
            }
        };
        if equality && (counts[0] == 0 || counts[1] == 0) && live == [false; 2] {
            let eq = counts[0] == counts[1];
            return Ok(Some(constant(wiring, eq == (rel == "="))));
        }
        if both_lists && !(text_list(&sides[0]) && text_list(&sides[1])) {
            return Ok(None);
        }
        // Each side's entries, as ports holding texts.
        let mut unordered = compare.unordered;
        let mut by_value: Vec<RefId> = Vec::new();
        let mut entries: Vec<Vec<Port>> = Vec::with_capacity(2);
        for (k, s) in sides.iter().enumerate() {
            entries.push(match s {
                Side::Chosen(c) => {
                    let mut ports: Vec<Port> = (c.items.iter())
                        .map(|&q| wiring.hidden(Source::reference(q)))
                        .collect();
                    if let Some(p) = c.list {
                        let count = wiring.hidden(Source::reference(c.count));
                        wiring.caps(count, ports.len(), MOST_TEXTS);
                        // The first entry reads the count too: one nothing
                        // reads is no cell, and a longer list would go unseen.
                        let at = wiring.hidden(Source::constant(1.0));
                        let any = wiring.hidden(Source::computed(OpSpec::Le, vec![at, count]));
                        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
                        let none = wiring.hidden(Source::constant(crate::program::MISSING));
                        ports[0] = wiring.hidden(Source::computed(
                            OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
                            vec![pick, none, ports[0]],
                        ));
                        if !compare.ordered
                            && let Some(at) = self.rd.read_target(&self.ar, t, p)
                        {
                            match self.list_unordered(p, at) {
                                Ok(on) => unordered |= on,
                                Err(flag) => by_value.push(flag),
                            }
                        }
                    }
                    ports
                }
                Side::List(p, _) => {
                    let (rt, x) = self
                        .rd
                        .read_target(&self.ar, t, *p)
                        .expect("a list read above");
                    if !compare.ordered {
                        match self.list_unordered(*p, (rt, x)) {
                            Ok(on) => unordered |= on,
                            Err(flag) => by_value.push(flag),
                        }
                    }
                    (1..=counts[k])
                        .map(|j| {
                            let q = self.entry_ref(t, *p, j);
                            wiring.hidden(Source::reference(q))
                        })
                        .collect()
                }
                Side::One(n) => {
                    let p = self
                        .rd
                        .plan_value_ref(&mut self.ar, t, scope, *n, "a condition")?;
                    vec![wiring.hidden(Source::reference(p))]
                }
                Side::Lit(text) => {
                    let id = self.ar.intern_literal(self.rd.dast, text.trim());
                    vec![wiring.hidden(Source::constant(id.to_value()))]
                }
            });
        }
        if equality {
            // A list of none known at load beside one that follows a value:
            // read second, as the first is never counted empty.
            if entries[0].is_empty() {
                entries.swap(0, 1);
            }
            let swapped = counts[0] == 0;
            let live = if swapped { [live[1], live[0]] } else { live };
            let (typed, wanted) = (entries[0].len(), entries[1].len());
            let equal = |wiring: &mut ElemWiring, unordered: bool| {
                let op = SymKind::TextListEquals {
                    typed: crate::limits::byte(typed),
                    n: crate::limits::byte(wanted),
                    case_insensitive: compare.case_insensitive,
                    partial: compare.partial,
                    unordered,
                    exact: compare.exact_positions,
                    live: u8::from(live[0]) | u8::from(live[1]) << 1,
                };
                wiring.hidden(Source::computed(OpSpec::Sym(op), entries.concat()))
            };
            let eq = Self::in_order_or_not(wiring, unordered, &by_value, equal);
            return Ok(Some(negated(wiring, eq, rel == "!=")));
        }
        // A membership or a containment: each entry of the smaller side
        // equals some entry of the larger.
        let (not, rel) = match rel.strip_prefix("not") {
            Some(r) => (true, r),
            None => (false, rel),
        };
        let (inner, outer, at) = match rel {
            "superset" => (
                entries.pop().expect("two sides"),
                entries.pop().expect("two sides"),
                1,
            ),
            // A list is an element of nothing here.
            "elementof" if counts[0] != 1 || live[0] => return Ok(None),
            _ => {
                let outer = entries.pop().expect("two sides");
                (entries.pop().expect("two sides"), outer, 0)
            }
        };
        // How many of the smaller side's entries there are, where that
        // follows a value: one past them is not asked for. (No text equals
        // the missing value past the larger side's.)
        let inner_count = match &sides[at] {
            Side::Chosen(c) => Some(wiring.hidden(Source::reference(c.count))),
            _ => None,
        };
        let text_eq = OpSpec::Sym(SymKind::TextEquals {
            case_insensitive: compare.case_insensitive,
            matching: TextMatch::Whole,
            blanks: compare.match_blanks,
        });
        let mut all: Option<Port> = None;
        for (i, &a) in inner.iter().enumerate() {
            let mut any: Option<Port> = inner_count.map(|count| {
                wiring.hidden(Source::op(
                    OpSpec::Lt,
                    vec![Arg::Own(count), Arg::Const((i + 1) as f64)],
                ))
            });
            for &b in &outer {
                let eq = wiring.hidden(Source::computed(text_eq, vec![a, b]));
                any = Some(match any {
                    None => eq,
                    Some(l) => wiring.hidden(Source::computed(OpSpec::Max, vec![l, eq])),
                });
            }
            let any = any.unwrap_or_else(|| constant(wiring, false));
            all = Some(match all {
                None => any,
                Some(l) => wiring.hidden(Source::computed(OpSpec::Min, vec![l, any])),
            });
        }
        let holds = all.unwrap_or_else(|| constant(wiring, true));
        Ok(Some(negated(wiring, holds, not)))
    }

    /// How many items element `node` reads of each collection whose count
    /// only the run knows: `least`, or as many as the load found there
    /// (`LiveNeeds`), up to `most`.
    pub(super) fn live_cap_at(&self, node: NodeId, least: usize, most: usize) -> usize {
        (self.host.live_needs.items).get(&node).map_or(least, |&n| {
            usize::try_from(n).unwrap_or(usize::MAX).clamp(least, most)
        })
    }

    /// [`Self::live_cap_at`] of a list of texts a condition of `node`
    /// compares.
    pub(super) fn live_texts_at(&self, node: NodeId) -> usize {
        let least = crate::components::operators::sort::MAX_LIVE_ITEMS;
        self.live_cap_at(node, least, MOST_TEXTS)
    }

    /// The texts chosen in the choice input `n` names, one that selects
    /// several (a bare `$ci`), or that `n`'s `$ci.selectedValues` lists
    /// (choiceInput.select-multiple, #3691): how many, and a reference to
    /// each entry it can have, the missing value past its end. None for
    /// anything else, choices of maths among them, and where the records
    /// don't tell how many choices there are.
    fn chosen_texts(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Option<ChosenTexts> {
        let p = self
            .rd
            .plan_value_ref(&mut self.ar, t, scope, n, "a condition")
            .ok()?;
        let seq = self.rd.live_sequence(&self.ar, t, p)?;
        let cap = seq
            .entries
            .filter(|&k| k <= crate::components::operators::sort::MAX_LIVE_ITEMS)?;
        let mut whole = self.ar.refs[p.index()].clone();
        let mut count = whole.clone();
        (whole.prop, count.prop) = (Some(seq.prop), Some(seq.live));
        let (whole, count) = (self.ar.push_ref(whole), self.ar.push_ref(count));
        let items: Vec<RefId> = (1..=cap).map(|k| self.entry_ref(t, whole, k)).collect();
        let first = *items.first()?;
        (self.rd.ref_value_kind(&self.ar, t, first) == Some(ValueKind::Text)).then_some(
            ChosenTexts {
                count,
                items,
                list: None,
            },
        )
    }

    /// The first `most` entries of the list of texts `n` names whole, one
    /// whose length follows a value (a repeat's in it). None for any other.
    fn texts_of_a_live_list(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        most: usize,
    ) -> Option<ChosenTexts> {
        let p = (self.rd)
            .plan_value_ref(&mut self.ar, t, scope, n, "a condition")
            .ok()?;
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || plan.then.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.rd.read_target(&self.ar, t, p)?;
        let ty = self.rd.own_row(rt, x).component_type;
        if ty.list_entry() != Some(crate::components::EntryKind::Text)
            || self.static_entries(t, p).is_some()
        {
            return None;
        }
        let mut count = self.ar.refs[p.index()].clone();
        count.prop = Some(RefProp::of(ty, ty.resolve_prop("numItems")?));
        let count = self.ar.push_ref(count);
        let items = (1..=most).map(|k| self.entry_ref(t, p, k)).collect();
        Some(ChosenTexts {
            count,
            items,
            list: Some(p),
        })
    }

    /// Clause `tree` of a condition holding a text value, as a port.
    fn plan_clause(
        &mut self,
        c: &Clauses<'_>,
        tree: &Clause,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        match tree {
            Clause::Leaf(s) => {
                // Two lists of texts, compared as they are alone (#4880).
                if let Some(port) = self.text_lists_compared(c, s, wiring)? {
                    return Ok(port);
                }
                // A list of texts, the values chosen in a choice input
                // among them, compared as it is alone (#3691).
                if let Some(port) =
                    self.list_relation(c.t, c.scope, s.trim(), c.refs, c.compare, wiring)?
                {
                    return Ok(port);
                }
                let reads_text = placeholders(s)
                    .any(|k| !only_in_isblank(s, k) && self.reads_text(c.t, c.scope, c.refs[k]));
                if reads_text {
                    self.text_clause(c, s, wiring)
                } else {
                    self.math_clause(c, s, wiring)
                }
            }
            Clause::Not(inner) => {
                let a = self.plan_clause(c, inner, wiring)?;
                Ok(wiring.hidden(Source::computed(OpSpec::Not, vec![a])))
            }
            Clause::And(parts) | Clause::Or(parts) => {
                let and = matches!(tree, Clause::And(_));
                let mut ports = Vec::with_capacity(parts.len());
                for part in parts {
                    ports.push(self.plan_clause(c, part, wiring)?);
                }
                // With `matchPartial`, an `and` is the mean of its operands,
                // as the condition parser has it.
                if and && c.compare.partial {
                    if ports.len() > crate::limits::MAX_VEC_IN {
                        return Err(Error::Unsupported("too many operands of `and`".into()));
                    }
                    return Ok(wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Reduce {
                            op: crate::program::Reduction::Mean,
                            n: crate::limits::byte(ports.len()),
                        }),
                        ports,
                    )));
                }
                // A blank operand is not true (VALUES-1.3). With
                // `matchPartial`, an `or` is its best operand (#5719).
                let partial = c.compare.partial;
                let op = match and {
                    true => OpSpec::And,
                    false if partial => OpSpec::Max,
                    false => OpSpec::Or,
                };
                let mut joined: Option<Port> = None;
                for p in ports {
                    let p = if partial { part_held(wiring, p) } else { p };
                    joined = Some(match joined {
                        None => p,
                        Some(lhs) => wiring.hidden(Source::computed(op, vec![lhs, p])),
                    });
                }
                Ok(joined.expect("a connective joins two clauses"))
            }
        }
    }

    /// A clause with no text value in a condition that holds one (`$mi = x`
    /// beside `$ti = hi`): planned as any condition, from its text.
    fn math_clause(&mut self, c: &Clauses<'_>, s: &str, wiring: &mut ElemWiring) -> Result<Port> {
        let mut toks = Vec::new();
        let mut macros = Vec::new();
        for (i, piece) in s.split('\u{0}').enumerate() {
            if i % 2 == 1 {
                let k: usize = piece.parse().expect("a placeholder's index");
                macros.push(c.refs[k]);
                toks.push(Token::Cell(RefId::NONE));
            } else if let Err(reason) = expr::tokenize(piece, &mut toks) {
                return Err(Error::BadMath {
                    text: MathSrc(c.nodes).text(self.rd.dast),
                    reason,
                });
            }
        }
        let mt = MathText {
            toks,
            macros,
            nodes: c.nodes.into(),
            read: None,
        };
        let was = std::mem::replace(&mut self.ar.booleans_in_math, true);
        let resolved = self.rd.resolve_math(&mut self.ar, c.t, c.scope, &mt);
        self.ar.booleans_in_math = was;
        let (toks, _) = resolved?;
        let (unordered, unordered_by_value) = match c.compare.ordered {
            true => Default::default(),
            false => self.unordered_refs(c.t, &toks),
        };
        let kinds = self.ref_kinds(c.t, &toks);
        let mut p = CondParser {
            t: c.t,
            toks: &toks,
            pos: 0,
            dast: self.rd.dast,
            src: MathSrc(c.nodes),
            compare: c.compare,
            unordered,
            unordered_by_value,
            kinds,
            counting: false,
        };
        let port = p.or(self, wiring)?;
        if p.pos != toks.len() {
            return Err(p.err(format!("unexpected {:?}", toks[p.pos])));
        }
        Ok(port)
    }

    /// The conditional of words alone that reference `m`, read from `scope`
    /// of `t`, names whole.
    fn word_cases_at(&mut self, t: TemplateId, scope: ElemId, m: NodeId) -> Option<ChoiceId> {
        if !self.rd.has_word_cases() || self.rd.dast.kind(m) != NodeKind::Macro {
            return None;
        }
        let n = self.ar.refs.len();
        let p = self.rd.plan_ref_naming(&mut self.ar, t, scope, m).ok();
        let cid = p.and_then(|p| self.rd.names_word_cases(&self.ar, t, p));
        self.ar.truncate_refs(n);
        cid
    }

    /// Whether the texts clause `spelled` reads are all conditionals of
    /// words alone, compared with a number or a math, ordered, or in an
    /// expression: written there, their words would be math, and so they
    /// are read (CHOICES-1.8, #5628). Alone, beside another text or beside
    /// plain words they are texts.
    fn words_as_math(&mut self, c: &Clauses<'_>, spelled: &str) -> bool {
        let (t, scope) = (c.t, c.scope);
        let (mut words, mut others) = (0, 0);
        for k in placeholders(spelled) {
            if self.word_cases_at(t, scope, c.refs[k]).is_some() {
                words += 1;
            } else if self.reads_text(t, scope, c.refs[k]) {
                return false;
            } else {
                others += 1;
            }
        }
        if words == 0 || split_set_relation(spelled).is_some() {
            return false;
        }
        let one = |s: &str| {
            let s = s.trim();
            placeholders(s).count() == 1 && s.starts_with('\u{0}') && s.ends_with('\u{0}')
        };
        if others > 0 {
            return true;
        }
        match split_equality(spelled) {
            Some((l, r, _)) => ![&l, &r].into_iter().all(|s| {
                one(s)
                    || !s.contains('\u{0}')
                        && !s.contains(|ch: char| ch.is_ascii_digit() || "+*/^".contains(ch))
            }),
            None => !one(spelled),
        }
    }

    /// One comparison with a text value, `spelled` its text with each
    /// reference a placeholder.
    fn text_clause(
        &mut self,
        c: &Clauses<'_>,
        spelled: &str,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        if self.words_as_math(c, spelled) {
            return self.math_clause(c, spelled, wiring);
        }
        let (t, scope, refs) = (c.t, c.scope, c.refs);
        let d = self.rd.dast;
        let refuse = |what: &str| Error::UnsupportedFor {
            reason: "textCompared",
            message: format!(
                "{what}: a text value compares only as `$t = text`, `$t != text` or `$t = $u`"
            ),
        };
        // One `=` or `!=`, or one membership or containment: in a text, one
        // entry, `within` asks whether the left side occurs in it.
        let relation = match split_equality(spelled).or_else(|| equals_sign_compared(spelled)) {
            Some((l, r, negate)) => Some((l, r, negate, TextMatch::Whole)),
            None => split_set_relation(spelled).map(|(l, rel, r)| {
                let matching = match rel.ends_with("elementof") {
                    true => TextMatch::Within,
                    false => TextMatch::Whole,
                };
                (l, r, rel.starts_with("not"), matching)
            }),
        };
        let Some((lhs, rhs, negate, matching)) = relation else {
            let lone = spelled
                .trim()
                .strip_prefix('\u{0}')
                .and_then(|r| r.strip_suffix('\u{0}'))
                .and_then(|k| k.parse::<usize>().ok());
            // A text alone is not true or false (VALUES-1.4): a type mix.
            if let Some(k) = lone {
                let display = d.macro_display(refs[k]);
                let message = not_a_boolean(&display, ValueKind::Text);
                return Ok(two_valued(wiring, self.ar.type_mix(refs[k], &message)));
            }
            // A text ordered against a value can never hold (VALUES-1.4): a type
            // mix, warned as one.
            if spelled.contains(['<', '>']) {
                // Or a list of texts that holds none.
                let is_macro = |&m: &NodeId| d.kind(m) == NodeKind::Macro;
                let mut each = refs.iter().copied();
                // Or the texts a choice input's choices are (#3536).
                let text = each.clone().find(|&m| {
                    self.reads_text(t, scope, m) || self.chosen_texts(t, scope, m).is_some()
                });
                if let Some(m) = text.or_else(|| each.find(is_macro)) {
                    let message = format!(
                        "`${}` is a text: ordering it with `<` or `>` can never hold. Compare it with `=`, or order a number",
                        d.macro_display(m)
                    );
                    self.ar.warn(m, "doenet-w0204", &message);
                }
                let missing = Source::constant(crate::program::MISSING);
                return Ok(two_valued(wiring, missing));
            }
            // A text beside words or other values, with nothing that compares
            // or tests one, is no truth value either: a type mix (#3540).
            let relates = spelled.contains(['=', '(', '∈', '∉', '⊂', '⊆', '⊄', '⊈'])
                || spelled.split(|c: char| !c.is_alphanumeric()).any(|w| {
                    let w = w.to_ascii_lowercase();
                    w.ends_with("elementof") || w.contains("subset") || w.contains("superset")
                });
            if !relates {
                let at = placeholders(spelled)
                    .map(|k| refs[k])
                    .find(|&m| d.kind(m) == NodeKind::Macro && self.reads_text(t, scope, m));
                // Tags alone, with no word and no reference to a text among
                // them: false, with nothing said, as the current core has it
                // (#3715).
                let words = (spelled.split('\u{0}').step_by(2)).any(|w| !w.trim().is_empty());
                if !words && at.is_none() {
                    let missing = Source::constant(crate::program::MISSING);
                    return Ok(two_valued(wiring, missing));
                }
                let message = "a text beside other content is not true or false: to test one, write a comparison such as `$t = hello`";
                let mix = mix_in(self, c.nodes, at, message);
                return Ok(two_valued(wiring, mix));
            }
            return Err(refuse(
                "a text value in a condition that is not one `=` or `!=`",
            ));
        };
        // Compared with what a reference that names nothing gives, it is
        // never met, and `!=` always: the error stays at the reference
        // (DIAGNOSTICS-2.7).
        let sides = [&lhs, &rhs];
        let mut nothing = false;
        for k in sides.into_iter().flat_map(|s| placeholders(s)) {
            nothing |= !self.reads_text(t, scope, refs[k])
                && (self.rd)
                    .plan_value_ref(&mut self.ar, t, scope, refs[k], "a condition")
                    .is_ok_and(|p| self.ar.refs[p.index()].names_nothing());
        }
        if nothing {
            return Ok(wiring.hidden(Source::constant(f64::from(u8::from(negate)))));
        }
        // A text never equals a number or a math, not even one that shows
        // the same (`$mi = $t`), as the current core compares them.
        let mixed = [&lhs, &rhs].into_iter().any(|s| {
            s.strip_prefix('\u{0}')
                .and_then(|r| r.strip_suffix('\u{0}'))
                .and_then(|k| k.parse::<usize>().ok())
                .is_some_and(|k| {
                    !self.reads_text(t, scope, refs[k])
                        && self
                            .rd
                            .plan_value_ref(&mut self.ar, t, scope, refs[k], "a condition")
                            .is_ok_and(|p| {
                                matches!(
                                    self.rd.ref_value_kind(&self.ar, t, p),
                                    Some(ValueKind::Number | ValueKind::Math)
                                )
                            })
                })
        });
        // So `!=` is true (`boolean.compare-text`, #5153).
        if mixed && split_equality(spelled).is_some() {
            return Ok(wiring.hidden(Source::constant(f64::from(u8::from(negate)))));
        }
        let mut side = |cp: &mut Self, s: &str| -> Result<Port> {
            let lone = s
                .strip_prefix('\u{0}')
                .and_then(|r| r.strip_suffix('\u{0}'))
                .and_then(|k| k.parse::<usize>().ok());
            match lone {
                Some(k) if cp.reads_text(t, scope, refs[k]) => {
                    let p = cp.text_ref(t, scope, refs[k])?;
                    // A conditional of a text in each case: the one shown.
                    let p = cp.rd.through_cases_of_ones(&mut cp.ar, t, p);
                    Ok(wiring.hidden(Source::reference(p)))
                }
                Some(_) => Err(refuse("a text value compared with a number")),
                // Texts side by side: one text, joined as written.
                None if s.contains('\u{0}') => {
                    if !placeholders(s).all(|k| cp.reads_text(t, scope, refs[k])) {
                        return Err(refuse("a text value inside a larger expression"));
                    }
                    let mut parts = Vec::new();
                    for (i, piece) in s.split('\u{0}').enumerate() {
                        let source = if i % 2 == 1 {
                            let k: usize = piece.parse().expect("a placeholder's index");
                            Source::reference(cp.text_ref(t, scope, refs[k])?)
                        } else if piece.is_empty() {
                            continue;
                        } else {
                            let id = cp.ar.intern_literal(cp.rd.dast, piece);
                            Source::Leaf(Leaf::GivenText(Some(id)))
                        };
                        parts.push(wiring.hidden(source));
                    }
                    if parts.len() > usize::from(u8::MAX) {
                        return Err(Error::Unsupported(
                            "more than 255 texts side by side in a condition".into(),
                        ));
                    }
                    let join = SymKind::JoinWith {
                        n: crate::limits::byte(parts.len()),
                        kinds: 0,
                        sep: crate::program::texts::Sep::Empty,
                    };
                    Ok(wiring.hidden(Source::computed(OpSpec::Sym(join), parts)))
                }
                None => {
                    let id = cp.ar.intern_literal(cp.rd.dast, s);
                    Ok(wiring.hidden(Source::constant(id.to_value())))
                }
            }
        };
        let a = side(self, &lhs)?;
        let b = side(self, &rhs)?;
        // By content: a typed text is not interned, so equal texts may
        // have different ids (`program::Typed`).
        let eq = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: c.compare.case_insensitive,
                matching,
                blanks: c.compare.match_blanks,
            }),
            vec![a, b],
        ));
        Ok(if negate {
            wiring.hidden(Source::computed(OpSpec::Not, vec![eq]))
        } else {
            eq
        })
    }

    /// A condition from tokens already made, with a say in
    /// how expressions compare.
    pub(super) fn plan_condition_tokens(
        &mut self,
        t: TemplateId,
        wiring: &mut ElemWiring,
        toks: &[Token],
        src: MathSrc<'_>,
        compare: Compare,
        kinds: Vec<RefKind>,
    ) -> Result<Port> {
        let mut p = CondParser {
            t,
            toks,
            pos: 0,
            dast: self.rd.dast,
            src,
            compare,
            unordered: Vec::new(),
            unordered_by_value: Vec::new(),
            kinds,
            counting: false,
        };
        let port = p.or(self, wiring)?;
        if p.pos != toks.len() {
            return Err(p.err(format!("unexpected {:?}", toks[p.pos])));
        }
        Ok(port)
    }

    /// A condition from an element's content nodes (a `<boolean>`'s, a
    /// `<when>`'s) as hidden ports of `wiring`; returns the port holding 1 or
    /// 0. Text the numeric tokenizer cannot read (`%`, `'`, `_`) can still
    /// be one `=` between two expressions for the engine.
    pub(super) fn plan_condition_content(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        let compare = self.with_operands(t, scope, compare, wiring)?;
        self.each_way(t, scope, compare, wiring, &mut |cp, compare, wiring| {
            cp.plan_condition_compared(t, scope, nodes, compare, wiring)
        })
    }

    /// A comparison under `compare`, as `plan` makes it: where some of its
    /// on/off settings are read from values (`symbolicEquality="$b"`,
    /// ATTRIBUTES-1.4), made with each on and off, and the one those values
    /// ask for now picked.
    pub(super) fn each_way(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        compare: Compare,
        wiring: &mut ElemWiring,
        plan: &mut dyn FnMut(&mut Self, Compare, &mut ElemWiring) -> Result<Port>,
    ) -> Result<Port> {
        if !compare.is_live() {
            return plan(self, compare, wiring);
        }
        if compare.live.iter().flatten().count() > MAX_LIVE_FLAGS {
            return Err(Error::Unsupported(format!(
                "a comparison with more than {MAX_LIVE_FLAGS} of its on/off settings read from values"
            )));
        }
        let mut ports = [None; FLAGS.len()];
        for (port, live) in ports.iter_mut().zip(compare.live) {
            if let Some(live) = live {
                *port = Some(self.live_port(t, scope, live, wiring)?);
            }
        }
        self.each_way_of(compare, &ports, wiring, plan)
    }

    fn each_way_of(
        &mut self,
        compare: Compare,
        ports: &[Option<Port>; FLAGS.len()],
        wiring: &mut ElemWiring,
        plan: &mut dyn FnMut(&mut Self, Compare, &mut ElemWiring) -> Result<Port>,
    ) -> Result<Port> {
        let next = (0..FLAGS.len()).find(|&k| compare.live[k].is_some());
        let Some((k, port)) = next.and_then(|k| Some((k, ports[k]?))) else {
            return plan(self, compare, wiring);
        };
        let on = self.each_way_of(compare.with_flag(k, true), ports, wiring, plan)?;
        // What it says of the content is said once.
        let said = self.ar.warnings.len();
        let off = self.each_way_of(compare.with_flag(k, false), ports, wiring, plan)?;
        self.ar.warnings.truncate(said);
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, port, 1.0));
        Ok(wiring.hidden(Source::computed(
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            vec![pick, off, on],
        )))
    }

    /// Whether the value an on/off setting reads is true, 1 or 0: one with
    /// no value is false (VALUES-1.3).
    pub(super) fn live_port(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        live: Live,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        let read = match live {
            Live::Ref(p) => Arg::Ref(p, Sel::Whole),
            Live::Written(a) => {
                let nodes = self.rd.dast.attr_children(a);
                Arg::Own(self.plan_condition(t, scope, wiring, nodes)?)
            }
        };
        Ok(wiring.hidden(Source::op(OpSpec::Truthy, vec![read])))
    }

    /// On/off setting `name` from the nearest of `els` that writes it, read
    /// from `scope` (ATTRIBUTES-1.4): a boolean is its value; a value of
    /// another type, or a name of nothing, is an error at it, and the setting
    /// is as if not written there.
    pub(super) fn on_off(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        els: &[NodeId],
        name: &str,
    ) -> Result<OnOff> {
        let d = self.rd.dast;
        for &el in els {
            let Some(a) = (el != NodeId::NONE).then(|| d.attr(el, name)).flatten() else {
                continue;
            };
            if self.rd.attr_text(a).is_some() {
                return Ok(OnOff::Is(self.rd.attr_on(el, name)));
            }
            let Some(m) = self.rd.single_macro(a) else {
                return Ok(OnOff::Live(Live::Written(a)));
            };
            let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            if self.ar.refs[p.index()].names_nothing() {
                continue;
            }
            match self.rd.ref_value_kind(&self.ar, t, p) {
                Some(
                    kind @ (ValueKind::Number
                    | ValueKind::Math
                    | ValueKind::Text
                    | ValueKind::Point),
                ) => {
                    let message = crate::compile::read::not_a_boolean(&d.macro_display(m), kind);
                    self.ar.type_mix(m, &message);
                }
                _ => return Ok(OnOff::Live(Live::Ref(p))),
            }
        }
        Ok(OnOff::Is(false))
    }

    fn plan_condition_compared(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Port> {
        if let Some(port) = self.plan_text_condition(t, scope, nodes, compare, wiring)? {
            return Ok(port);
        }
        match self.condition_tokens(t, scope, nodes) {
            Ok((toks, src)) => {
                let (unordered, unordered_by_value) = match compare.ordered {
                    true => Default::default(),
                    false => self.unordered_refs(t, &toks),
                };
                let mut c = compare;
                c.unordered |= !unordered.is_empty() || !unordered_by_value.is_empty();
                self.warn_exact_unneeded(&c, false);
                let kinds = self.ref_kinds(t, &toks);
                let mut p = CondParser {
                    t,
                    toks: &toks,
                    pos: 0,
                    dast: self.rd.dast,
                    src,
                    compare,
                    unordered,
                    unordered_by_value,
                    kinds,
                    counting: false,
                };
                let port = p.or(self, wiring)?;
                if p.pos != toks.len() {
                    return Err(p.err(format!("unexpected {:?}", toks[p.pos])));
                }
                Ok(port)
            }
            Err(Error::BadMath { text, reason }) => {
                let sym = self.sym_spelling(t, scope, nodes)?;
                let Some((lhs, rhs, negate)) = split_equality(&sym) else {
                    return Err(Error::BadMath { text, reason });
                };
                let a = self.sym_operand(wiring, lhs, compare.post);
                let b = self.sym_operand(wiring, rhs, compare.post);
                let (a, b) = (compare.side(wiring, a), compare.side(wiring, b));
                let eq = wiring.hidden(Source::computed(
                    OpSpec::Sym(compare.equals()),
                    compare.operands(a, b),
                ));
                Ok(if negate {
                    wiring.hidden(Source::computed(OpSpec::Not, vec![eq]))
                } else {
                    eq
                })
            }
            Err(e) => Err(e),
        }
    }

    /// The text of condition `nodes`, planned from `scope`, when a math in it
    /// has an operator with nothing on one side (`2+ = 3`,
    /// `boolean.written-blanks`), each reference spelled `…`. The words a
    /// text is compared with are no math: `$t = A+` holds no blank.
    pub(super) fn blank_in_condition(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Option<String> {
        fn leaves(tree: Clause, out: &mut Vec<String>) {
            match tree {
                Clause::Leaf(s) => out.push(s),
                Clause::Not(inner) => leaves(*inner, out),
                Clause::And(parts) | Clause::Or(parts) => {
                    parts.into_iter().for_each(|part| leaves(part, out));
                }
            }
        }
        let dangles = |s: &str| {
            let mut toks = Vec::new();
            for (i, piece) in s.split('\u{0}').enumerate() {
                if i % 2 == 1 {
                    toks.push(Token::Ident("x".into()));
                } else if expr::tokenize(piece, &mut toks).is_err() {
                    return false;
                }
            }
            expr::dangling_operator(&toks)
        };
        let (spelled, refs) = self.spelled(nodes);
        let mut clauses = Vec::new();
        leaves(Clause::parse(&spelled), &mut clauses);
        clauses.retain(|s| dangles(s));
        let whole = dangles(&spelled);
        if !whole && clauses.is_empty() {
            return None;
        }
        // What reading them plans or says was said as the condition was
        // planned.
        let (planned, said) = (self.ar.refs.len(), self.ar.warnings.len());
        let texts: Vec<bool> = (refs.iter())
            .map(|&m| self.reads_text(t, scope, m) || self.names_text_list(t, scope, m))
            .collect();
        self.ar.truncate_refs(planned);
        self.ar.warnings.truncate(said);
        // Only a condition with a text in it is read clause by clause:
        // elsewhere a `||` may be the bars of two absolute values.
        let blank = match texts.contains(&true) {
            true => (clauses.iter()).any(|s| !placeholders(s).any(|k| texts[k])),
            false => whole,
        };
        blank.then(|| {
            let shown = |(i, piece)| if i % 2 == 1 { "…" } else { piece };
            spelled.split('\u{0}').enumerate().map(shown).collect()
        })
    }

    /// `simplifyOnCompare` and `expandOnCompare` act only under
    /// `symbolicEquality`: one written on an answer, an award, a when or a
    /// boolean
    /// whose comparison isn't symbolic changes nothing, a warning at it
    /// (`answer.compare-settings`, DIAGNOSTICS-2.8; `doenet-w0071`, which
    /// the current core gives at the answer). Warned once per attribute.
    fn warn_needs_symbolic(&mut self, els: &[NodeId]) {
        let d = self.rd.dast;
        // An `unorderedCompare` beside a `matchByExactPositions` is
        // ignored: a warning at it (`answer.compare-settings`).
        let first = |name: &str| {
            els.iter()
                .copied()
                .find(|&el| d.attr(el, name).is_some())
                .filter(|&el| {
                    self.rd.attr_on(el, name) && matches!(d.str(el), "answer" | "award" | "when")
                })
        };
        if let Some(exact) = first("matchByExactPositions")
            && (d.attr(exact, "matchByExactPositions"))
                .is_some_and(|a| self.rd.attr_text(a).is_some())
            && let Some(el) = first("unorderedCompare")
        {
            self.ar.warn_at_attribute(
                el,
                "unorderedCompare",
                crate::diagnostics::IGNORED,
                "unorderedCompare is ignored beside matchByExactPositions: entries match only where they stand",
                crate::diagnostics::ignored_beside("unorderedCompare", "matchByExactPositions")
                    .into_iter()
                    .collect(),
            );
        }
        // Each attribute is judged by the `symbolicEquality` in force where
        // it is written, there or outside: one on the answer acts in an
        // award that keeps it on, though another award turns it off
        // (#5220).
        let symbolic = |from: usize| {
            els[from..]
                .iter()
                .find(|&&el| d.attr(el, "symbolicEquality").is_some())
                .is_some_and(|&el| self.rd.attr_on(el, "symbolicEquality"))
        };
        if symbolic(0) {
            return;
        }
        for (i, &el) in els.iter().enumerate() {
            // A `<boolean>` compares as they do (#5292).
            if !matches!(d.str(el), "answer" | "award" | "when" | "boolean") || symbolic(i) {
                continue;
            }
            for name in ["simplifyOnCompare", "expandOnCompare"] {
                if d.attr(el, name).is_some() {
                    let message = format!(
                        "The {name} attribute will have no effect without symbolicEquality set."
                    );
                    let args = std::iter::once((
                        "attributes",
                        crate::diagnostics::Arg::List(vec![name.to_string()]),
                    ))
                    .collect();
                    self.ar
                        .warn_at_attribute_args(el, name, "doenet-w0071", &message, args);
                }
            }
        }
    }

    /// Attribute `name` of `el`, a count read as the document loads. One
    /// given by a reference is an error at it, and is as not written: the
    /// answer is made (DIAGNOSTICS-2.8).
    fn literal_count(&mut self, el: NodeId, name: &str) -> Option<AttrId> {
        let a = self.rd.dast.attr(el, name)?;
        if self.rd.attr_text(a).is_none() {
            let attr = self.rd.dast.attr_name(a).to_string();
            (self.ar).error_at(el, &Error::AttributeWrittenAsReference { attr });
            return None;
        }
        Some(a)
    }

    /// A `matchByExactPositions` that changes nothing: without
    /// `matchPartial` and with nothing unordered to compare, or where the
    /// written value is a set, whose elements have no positions
    /// (`sets`): a warning at it (`answer.compare-settings`,
    /// DIAGNOSTICS-2.8).
    pub(super) fn warn_exact_unneeded(&mut self, c: &Compare, sets: bool) {
        let Some(el) = c.exact_at else { return };
        if (!c.partial && !c.unordered) || sets {
            self.ar.warn_at_attribute(
                el,
                "matchByExactPositions",
                crate::diagnostics::IGNORED,
                match sets {
                    true => "matchByExactPositions changes nothing here: a set's elements have no positions",
                    false => "matchByExactPositions changes nothing here: without matchPartial, nothing compared is unordered",
                },
                crate::diagnostics::ignored(
                    "matchByExactPositions",
                    if sets { "set" } else { "ordered" },
                )
                .into_iter()
                .collect(),
            );
        }
    }

    /// Whether content `nodes` is a set written as text (`{1,2,3}`).
    pub(super) fn content_is_set(&self, nodes: &[NodeId]) -> bool {
        let d = self.rd.dast;
        let mut text = String::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => text.push_str(d.str(n)),
                _ => return false,
            }
        }
        let text = text.trim();
        text.starts_with('{') && text.ends_with('}')
    }

    /// `compare` with its allowed error read from a value
    /// (`allowedErrorInNumbers="$tol"`, #5580) planned in `wiring` from
    /// `scope`, as a number: a math is evaluated; one that is neither is
    /// refused.
    pub(super) fn with_error_operand(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        mut compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Compare> {
        let Some(m) = compare.error_ref else {
            return Ok(compare);
        };
        if compare.error_port.is_some() {
            return Ok(compare);
        }
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        let port = match self.rd.ref_value_kind(&self.ar, t, p) {
            Some(ValueKind::Number) => {
                wiring.hidden(Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))))
            }
            // The number a math evaluates to, never its handle.
            Some(ValueKind::Math) => wiring.hidden(Source::op(
                OpSpec::Sym(SymKind::Evaluate),
                vec![Arg::Ref(p, Sel::Whole)],
            )),
            _ => {
                return Err(Error::Unsupported(
                    "allowedErrorInNumbers written with a reference to what is no number or math"
                        .into(),
                ));
            }
        };
        compare.error_port = Some(port);
        Ok(compare)
    }

    /// `compare` with what it reads from values planned in `wiring` from
    /// `scope`: its allowed error ([`Self::with_error_operand`]), and how
    /// far a symbolic comparison simplifies ([`Self::with_level_operand`]).
    pub(super) fn with_operands(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Compare> {
        let compare = self.with_error_operand(t, scope, compare, wiring)?;
        self.with_level_operand(t, scope, compare, wiring)
    }

    /// `compare` with `simplifyOnCompare` read from the value it names, as
    /// a `<math>`'s `simplify` is (ATTRIBUTES-1.4, #5713): one that is none
    /// of its words is read as not written, a warning at the attribute for
    /// a text that can't change, an error at the reference for another
    /// type.
    fn with_level_operand(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        mut compare: Compare,
        wiring: &mut ElemWiring,
    ) -> Result<Compare> {
        use crate::components::values::math::SIMPLIFY;
        let Some((el, a)) = compare.level_ref.filter(|_| compare.level_port.is_none()) else {
            return Ok(compare);
        };
        let Some(m) = self.rd.single_macro(a) else {
            return Err(Error::Unsupported(
                "simplifyOnCompare written with a reference beside other text".into(),
            ));
        };
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        let nothing = self.ar.refs[p.index()].names_nothing();
        let p = self.rd.word_shown(&mut self.ar, t, p);
        let level = match self.rd.ref_value_kind(&self.ar, t, p) {
            _ if nothing => None,
            Some(ValueKind::Text) => {
                match self.rd.fixed_text(t, scope, self.rd.dast.attr_children(a)) {
                    Some(text) if !super::display::is_setting_word(&text, SIMPLIFY) => {
                        self.say_text_not_a_word(el, a, &text, SIMPLIFY);
                        None
                    }
                    _ => Some(self.word_of_text(wiring, p, SIMPLIFY)),
                }
            }
            Some(ValueKind::Boolean) => self.word_of_boolean(wiring, p, SIMPLIFY),
            _ => {
                self.setting_type_mix(m, "simplifyOnCompare");
                None
            }
        };
        let level = level.unwrap_or_else(|| self.choice_text("none"));
        compare.level_port = Some(wiring.hidden(level));
        Ok(compare)
    }

    /// How `=` compares, from the first of `els` that gives each attribute
    /// (`symbolicEquality`, `simplifyOnCompare`, `expandOnCompare`): an
    /// award's say, then its answer's. A reference in one is read from
    /// `scope`.
    pub(super) fn compare_attrs(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        els: &[NodeId],
    ) -> Result<Compare> {
        self.warn_needs_symbolic(els);
        // The nearest written decides; one read from a value is on here,
        // and planned both ways ([`Self::each_way`]).
        let mut live = [None; FLAGS.len()];
        let mut is_on = [false; FLAGS.len()];
        for (k, name) in FLAGS.into_iter().enumerate() {
            is_on[k] = match self.on_off(t, scope, els, name)? {
                OnOff::Is(on) => on,
                OnOff::Live(read) => {
                    live[k] = Some(read);
                    true
                }
            };
        }
        // Each setting further out than the nearest written is read too: it
        // passes down to the awards that don't write it again, so an
        // answer's that every award writes again is no attribute nothing
        // reads (answer.compare-settings, #5219).
        for &el in els {
            for name in COMPARE_SETTINGS {
                let _ = self.rd.dast.attr(el, name);
            }
        }
        // The nearest written decides.
        let [signs, shown] = ["numSignErrorsMatched", "numPeriodicSetMatchesRequired"]
            .map(|name| els.iter().find_map(|&el| self.literal_count(el, name)));
        let on = |name: &str| {
            FLAGS
                .iter()
                .position(|&f| f == name)
                .is_some_and(|k| is_on[k])
        };
        let syntactic = on("symbolicEquality");
        // Read either way: it does nothing but where the comparison is
        // symbolic, as in the current core.
        let expand = on("expandOnCompare");
        // How far each side is simplified first: full when bare or `true`,
        // or a level short of it (ADR 0095).
        let simplify_attr = els
            .iter()
            .find_map(|&el| Some((el, self.rd.dast.attr(el, "simplifyOnCompare")?)));
        // One written as a reference says how far as the document runs, and
        // acts, as a literal does, where the comparison is symbolic alone.
        let level_ref = simplify_attr.filter(|&(_, a)| syntactic && self.rd.attr_text(a).is_none());
        let simplify = match simplify_attr {
            None => crate::program::Simplify::None,
            Some((_, a)) if self.rd.attr_text(a).is_none() => crate::program::Simplify::None,
            Some((_, a)) => {
                let text = self.rd.attr_text(a).unwrap_or_default();
                crate::program::simplify_level(&text).ok_or_else(|| {
                    Error::Unsupported(format!(
                        "simplifyOnCompare=\"{}\": not none, full, numbers, numbersPreserveOrder or normalizeOrder",
                        text.trim()
                    ))
                })?
            }
        };
        // The allowed error in numbers, the nearest given (an award's, else
        // its answer's): a literal number, as the attribute is a constant
        // of the comparison (ADR 0077).
        let mut error_ref = None;
        let allowed_error = match els
            .iter()
            .find_map(|&el| self.rd.dast.attr(el, "allowedErrorInNumbers"))
        {
            None => None,
            Some(a) => match self.rd.attr_text(a) {
                // Written with a reference, which a reader's change could
                // move: one reference alone is the comparison's third
                // operand (#5580).
                None => {
                    let d = self.rd.dast;
                    let mut real =
                        d.attr_children(a).iter().copied().filter(|&k| {
                            !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty())
                        });
                    match (real.next(), real.next()) {
                        (Some(m), None) if d.kind(m) == NodeKind::Macro => error_ref = Some(m),
                        _ => {
                            return Err(Error::Unsupported(
                                "allowedErrorInNumbers written with a reference beside other text: only a literal number or one reference is modelled".into(),
                            ));
                        }
                    }
                    None
                }
                Some(text) => match text.trim().parse::<f64>() {
                    Ok(v) if v.is_finite() && v >= 0.0 => Some(v),
                    _ => {
                        return Err(Error::Unsupported(format!(
                            "allowedErrorInNumbers=\"{}\": only a literal number is modelled",
                            text.trim()
                        )));
                    }
                },
            },
        };
        // The sign errors a match forgives, the nearest given: a literal
        // count, as the allowed error is. As written (`symbolicEquality`),
        // the current core matches nothing with one (#2818): refused.
        let sign_errors = match signs {
            None => 0,
            Some(a) => {
                let text = self.rd.attr_text(a).unwrap_or_default();
                match text.trim().parse::<u8>() {
                    Ok(0) => 0,
                    Ok(n) if !syntactic => n,
                    Ok(_) => {
                        return Err(Error::Unsupported(
                            "numSignErrorsMatched with symbolicEquality (#2818)".into(),
                        ));
                    }
                    Err(_) => {
                        return Err(Error::Unsupported(format!(
                            "numSignErrorsMatched=\"{}\": only a literal count is modelled",
                            text.trim()
                        )));
                    }
                }
            }
        };
        // How many items a list shows of a periodic set, the nearest given:
        // a literal count, as the allowed error is. Fewer than 1 is 1, as
        // a list with no items matches none.
        let periodic_matches = match shown {
            None => 0,
            Some(a) => {
                let text = self.rd.attr_text(a).unwrap_or_default();
                match text.trim().parse::<u8>() {
                    Ok(3) => 0,
                    Ok(n) => n.max(1),
                    Err(_) => {
                        return Err(Error::Unsupported(format!(
                            "numPeriodicSetMatchesRequired=\"{}\": only a literal count is modelled",
                            text.trim()
                        )));
                    }
                }
            }
        };
        // What changes nothing is not planned both ways.
        if !syntactic {
            live[1] = None;
        }
        if allowed_error.is_none_or(|e| e == 0.0) && error_ref.is_none() {
            (live[5], live[6]) = (None, None);
        }
        Ok(Compare {
            simplify,
            live,
            sign_errors,
            periodic_matches,
            live_texts: None,
            allowed_error,
            error_ref,
            error_port: None,
            error_is_absolute: on("allowedErrorIsAbsolute"),
            error_in_exponents: on("includeErrorInNumberExponents"),
            syntactic,
            partial: on("matchPartial"),
            beside_full: false,
            unordered: on("unorderedCompare"),
            exact_positions: on("matchByExactPositions"),
            ordered: els
                .iter()
                .any(|&el| self.rd.dast.attr(el, "unorderedCompare").is_some())
                && !on("unorderedCompare"),
            exact_at: els
                .iter()
                .copied()
                .find(|&el| self.rd.dast.attr(el, "matchByExactPositions").is_some())
                .filter(|&el| {
                    live[4].is_none()
                        && self.rd.attr_on(el, "matchByExactPositions")
                        && matches!(self.rd.dast.str(el), "answer" | "award" | "when")
                }),
            match_blanks: on("matchBlanks"),
            case_insensitive: on("caseInsensitiveMatch"),
            level_ref,
            level_port: None,
            level_expand: expand,
            post: match syntactic {
                false => Post::None,
                true if level_ref.is_some() => Post::None,
                true => Post::of_level(simplify, expand),
            },
        })
    }

    /// The references among `toks` that name a math written `unordered`:
    /// a comparison with one of them alone on a side matches entries in
    /// any order (ADR 0041, decision 7: the flag is the comparison's, read
    /// from the source, never the value's).
    ///
    /// Beside them, each reference to a math whose `unordered` is written
    /// as a value, with a reference to that math's `unordered`: a
    /// comparison with one alone on a side is planned both ways and
    /// chooses by that value where it runs (ADR 0041, decision 7,
    /// amended).
    fn unordered_refs(
        &mut self,
        t: TemplateId,
        toks: &[Token],
    ) -> (Vec<RefId>, Vec<(RefId, RefId)>) {
        let mut fixed = Vec::new();
        let mut by_value = Vec::new();
        for tok in toks {
            let Token::Cell(p) = tok else { continue };
            let (written, ty) = match self.rd.read_target(&self.ar, t, *p) {
                // A property of it is a new value, compared in order
                // (PROPERTIES-1.1, #4451).
                Some((tt, e)) if self.spells_a_prop(tt, e, *p) => continue,
                Some((tt, e)) => (
                    self.unordered_as_written(tt, e),
                    self.rd.referent_row(tt, e).component_type,
                ),
                // A list by an index is so as the one named is.
                None if self.rd.names_list_by_index(&self.ar, t, *p)
                    && self.ar.refs[p.index()].prop.is_none() =>
                {
                    match self.rd.ref_target_type(&self.ar, t, *p) {
                        Ok(Some(ty)) => (None, ty),
                        _ => continue,
                    }
                }
                None => continue,
            };
            match written {
                Some(true) => fixed.push(*p),
                Some(false) => {}
                None => {
                    if let Some(sel) = ty.resolve_prop("unordered") {
                        let mut plan = self.ar.refs[p.index()].clone();
                        plan.prop = Some(RefProp::of(ty, sel));
                        let flag = self.ar.push_ref(plan);
                        by_value.push((*p, flag));
                    }
                }
            }
        }
        (fixed, by_value)
    }

    /// Whether the list `at` of texts, which reference `p` names, is written
    /// `unordered`; where that is written as a value, a reference to it.
    fn list_unordered(
        &mut self,
        p: RefId,
        (rt, x): (TemplateId, ElemId),
    ) -> std::result::Result<bool, RefId> {
        let row = self.rd.own_row(rt, x);
        let (node, ty) = (row.node, row.component_type);
        let written = (node != NodeId::NONE)
            .then(|| self.rd.dast.attr_peek(node, "unordered"))
            .flatten();
        match (written, ty.resolve_prop("unordered")) {
            (Some(a), Some(sel)) if self.rd.attr_text(a).is_none() => {
                let mut plan = self.ar.refs[p.index()].clone();
                plan.prop = Some(RefProp::of(ty, sel));
                Err(self.ar.push_ref(plan))
            }
            (written, _) => Ok(written.is_some() && self.rd.attr_on(node, "unordered")),
        }
    }

    /// The comparison `equal` makes, in any order where `unordered` is; else
    /// in any order while one of the values `by_value` is true.
    fn in_order_or_not(
        wiring: &mut ElemWiring,
        unordered: bool,
        by_value: &[RefId],
        mut equal: impl FnMut(&mut ElemWiring, bool) -> Port,
    ) -> Port {
        let mut on: Option<Port> = None;
        for &flag in by_value.iter().filter(|_| !unordered) {
            let one = vec![Arg::Ref(flag, Sel::Whole)];
            let one = wiring.hidden(Source::op(OpSpec::Truthy, one));
            on = Some(match on {
                None => one,
                Some(on) => wiring.hidden(Source::computed(OpSpec::Max, vec![on, one])),
            });
        }
        let Some(on) = on else {
            return equal(wiring, unordered);
        };
        let (ordered, any) = (equal(wiring, false), equal(wiring, true));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, on, 1.0));
        wiring.hidden(Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, ordered, any],
        ))
    }

    /// Whether reference `p`, which names element `e` of template `t`, is
    /// written with a property of it at its end (`$m.value`).
    fn spells_a_prop(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let d = self.rd.dast;
        let node = self.ar.refs[p.index()].node;
        if node == NodeId::NONE || d.kind(node) != NodeKind::Macro {
            return false;
        }
        let [_, .., last] = d.macro_path(node) else {
            return false;
        };
        let row = self.rd.referent_row(t, e);
        let last = d.strings.get(*last);
        let its_name = row.node != NodeId::NONE
            && (d.attr(row.node, "name"))
                .is_some_and(|a| self.rd.attr_text(a).as_deref() == Some(last));
        !its_name
            && !row.component_type.def().flags.compares_unordered
            && row.component_type.resolve_prop(last).is_some()
    }

    /// Whether content `nodes`, an award's or an answer's, read in
    /// `scope`, is one value written `unordered` (a `<list unordered>`, or a reference alone to
    /// one, [`Self::unordered_as_written`]): compared with the response in any
    /// order, as such a value alone on a side of a `<when>` is.
    /// Where that is written as a value, what it reads.
    pub(super) fn content_unordered(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> OnOff {
        let d = self.rd.dast;
        let mut sole = None;
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                _ if sole.is_none() => sole = Some(n),
                _ => return OnOff::Is(false),
            }
        }
        let named = sole.and_then(|n| match d.kind(n) {
            NodeKind::Element => self.rd.value_elem(t, n).map(|e| (0, e)),
            NodeKind::Macro if d.macro_path(n).len() == 1 && !d.macro_has_index(n) => (self
                .rd
                .lookup_in_doc(t, scope, d.macro_path(n)[0], d.source_doc(n), n))
            .ok()
            .flatten(),
            _ => None,
        });
        let Some((hops, e)) = named else {
            return OnOff::Is(false);
        };
        let rt = self.rd.template_up(t, hops);
        if let Some(on) = self.unordered_as_written(rt, e) {
            return OnOff::Is(on);
        }
        let ty = self.rd.referent_row(rt, e).component_type;
        if ty.resolve_prop("unordered").is_none() {
            return OnOff::Is(false);
        }
        OnOff::Live(Live::Ref(self.ar.push_ref(RefPlan::made(
            hops,
            vec![Step::Elem(e)],
            RefProp::named(ty, "unordered"),
            RefDisplay::Spelled("(whether a list is unordered)".into()),
        ))))
    }

    /// Whether element `e` of template `t` is a math written `unordered`,
    /// or a `<math>` whose content is one bare reference to one (ADR 0104:
    /// `<math name="m">$u</math>` is unordered as `u` is, as its `unordered`
    /// prop follows a sole child's), read from the source, at most
    /// [`UNORDERED_DEPTH`] references deep.
    ///
    /// Three ways: `Some` where the source
    /// writes it literally (or not at all), `None` where it is written as a
    /// value (`unordered="$b"`), which the comparison reads where it runs
    /// (ADR 0041, decision 7, amended).
    fn unordered_as_written(&self, mut t: TemplateId, mut e: ElemId) -> Option<bool> {
        let d = self.rd.dast;
        for _ in 0..UNORDERED_DEPTH {
            let row = self.rd.referent_row(t, e);
            let node = row.node;
            if node == NodeId::NONE {
                return Some(false);
            }
            if row.component_type.def().flags.compares_unordered {
                return Some(true);
            }
            if let Some(a) = d.attr(node, "unordered") {
                return self
                    .rd
                    .attr_text(a)
                    .map(|_| self.rd.attr_on(node, "unordered"));
            }
            // An extend of a list by an index is so as the one named is.
            if self.rd.extends_as_content(t, e) {
                return None;
            }
            // An extend or a copy that writes no `unordered` is so as its
            // source is (REFERENCES-1.5, COPIES-1.1, #5413).
            if let Some(m) = crate::dast::EXTEND_ATTRS
                .iter()
                .find_map(|a| d.attr_peek(node, a))
                .and_then(|a| self.rd.single_macro(a))
                .filter(|&m| d.macro_path(m).len() == 1 && !d.macro_has_index(m))
            {
                let Ok(Some((hops, next))) = self.rd.lookup_in_doc(
                    t,
                    row.name_scope,
                    d.macro_path(m)[0],
                    d.source_doc(m),
                    m,
                ) else {
                    return Some(false);
                };
                t = self.rd.template_up(t, hops);
                e = next;
                continue;
            }
            // A type with the setting takes a sole child's (a `<math>`).
            if row.component_type.prop_index("unordered").is_none() {
                return Some(false);
            }
            let mut sole = None;
            for &n in d.children(node) {
                match d.kind(n) {
                    NodeKind::Text if d.str(n).trim().is_empty() => {}
                    NodeKind::Macro | NodeKind::Element if sole.is_none() => sole = Some(n),
                    _ => return Some(false),
                }
            }
            let Some(m) = sole else {
                return Some(false);
            };
            // A math written as the whole content (`<math><math
            // unordered>…</math></math>`, #3478): its own.
            if d.kind(m) == NodeKind::Element {
                match self
                    .rd
                    .elem_children(t, e)
                    .into_iter()
                    .find(|&k| self.rd.own_row(t, k).node == m)
                {
                    Some(k) => {
                        e = k;
                        continue;
                    }
                    None => return Some(false),
                }
            }
            if d.macro_path(m).len() != 1 || d.macro_has_index(m) {
                return Some(false);
            }
            let Ok(Some((hops, next))) =
                self.rd
                    .lookup_in_doc(t, row.name_scope, d.macro_path(m)[0], d.source_doc(m), m)
            else {
                return Some(false);
            };
            t = self.rd.template_up(t, hops);
            e = next;
        }
        Some(false)
    }

    /// The content as the engine spells it: text as written, each `$ref`
    /// as its `cellN<plan>` leaf.
    fn sym_spelling(&mut self, t: TemplateId, scope: ElemId, nodes: &[NodeId]) -> Result<String> {
        let d = self.rd.dast;
        let mut sym = String::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    // The author's own word is no reference's leaf.
                    if let Some(word) = crate::sym::engine::reserved_leaf(d.str(n)) {
                        return Err(Error::BadMath {
                            text: MathSrc(nodes).text(d),
                            reason: crate::sym::engine::reserved_leaf_reason(word),
                        });
                    }
                    sym.push_str(d.str(n));
                }
                NodeKind::Macro | NodeKind::Element => {
                    let p = self
                        .rd
                        .plan_value_ref(&mut self.ar, t, scope, n, "a condition")?;
                    sym.push_str(&format!(
                        " {} ",
                        crate::sym::engine::leaf_name(p.get(), false)
                    ));
                }
                _ => {}
            }
        }
        Ok(sym)
    }

    /// A reference to `p`'s math as written (`asWritten`, #3471) where
    /// `p` names, itself, a type that has one (a `<math>`), no prop or
    /// entry of it; else `p`.
    fn as_written(&mut self, t: TemplateId, p: RefId) -> RefId {
        let r = &self.ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return p;
        }
        let Ok(Some(ty)) = self.rd.ref_target_type(&self.ar, t, p) else {
            return p;
        };
        // A private prop, which no reference names: read by position.
        let Some(at) = ty.prop_at("asWritten") else {
            return p;
        };
        let mut plan = self.ar.refs[p.index()].clone();
        plan.prop = Some(crate::compile::RefProp::of(
            ty,
            crate::components::PropSel::At(at),
        ));
        self.ar.push_ref(plan)
    }

    /// The variable of the `<subsetOfReals>` that `p` names, itself or by
    /// its `value`, as a reference to it: a comparison with one reads both
    /// sides as sets in that variable, whatever its `displayMode`
    /// (`subsetOfReals.display-mode`, #5542). None where `p` names anything
    /// else.
    pub(super) fn subset_variable(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let plan = &self.ar.refs[p.index()];
        let whole = plan.entries.is_empty()
            && plan.then.is_none()
            && plan
                .prop
                .is_none_or(|prop| matches!(&*prop.name(), "value" | "expr"));
        let ty = (self.rd.ref_target_type(&self.ar, t, p).ok().flatten())
            .filter(|ty| whole && ty.is_subset_of_reals())?;
        let mut plan = self.ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::named(ty, "variable")?);
        Some(self.ar.push_ref(plan))
    }

    /// [`Self::subset_variable`] of math `id`, where it is one reference
    /// alone (an award's content).
    pub(super) fn math_subset_variable(&mut self, t: TemplateId, id: ExprId) -> Option<RefId> {
        match *self.ar.arena.get(id) {
            Expr::Cell(p) => self.subset_variable(t, p),
            _ => None,
        }
    }

    /// A symbolic math source from the engine's spelling of an operand
    /// (each `$ref` written `cellN<plan>`), as a hidden port of `wiring`.
    pub(super) fn sym_operand(&mut self, wiring: &mut ElemWiring, sym: String, post: Post) -> Port {
        // The arena only needs an id to key the text by; the engine parses
        // the text itself when the element expands (`sym_source`).
        let id = self.ar.arena.push(Expr::Sym(sym.clone()));
        self.ar.sym_text.insert(id, SymText::Spelled(sym));
        wiring.hidden(Source::sym_expr(id, post))
    }
}

/// `side`, a side of a comparison, as the subset of the reals it names in
/// `variable`, or as it is where it names none (#5542).
pub(super) fn as_subset(wiring: &mut ElemWiring, side: Arg, variable: RefId) -> Port {
    let variable = Arg::Ref(variable, Sel::Whole);
    wiring.hidden(Source::op(
        OpSpec::Sym(SymKind::Subset {
            part: crate::sym::SubsetPart::Compared,
            inequalities: false,
        }),
        vec![side, variable],
    ))
}

/// Recursive descent over a condition's tokens. Operands are math, planned
/// as hidden ports of the element.
struct CondParser<'t> {
    /// The template the condition is planned in.
    t: TemplateId,
    toks: &'t [Token],
    pos: usize,
    dast: &'t Dast,
    src: MathSrc<'t>,
    compare: Compare,
    /// References to a math written `unordered` (`Planning::unordered_refs`).
    unordered: Vec<RefId>,
    /// References to a math whose `unordered` is written as a value, each
    /// with a reference to that value (`Planning::unordered_refs`).
    unordered_by_value: Vec<(RefId, RefId)>,
    /// What each reference reads, where the templates tell
    /// (`Planning::ref_kinds`): a boolean, or a value that is not one.
    kinds: Vec<RefKind>,
    /// Whether each boolean in an operand counts as 1 or 0 (`counted`): in
    /// a `<number convertBoolean>`.
    counting: bool,
}

/// How a side of `=` that is a condition starts
/// ([`CondParser::condition_side`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConditionSide {
    Not,
    Parens { close: usize },
}

/// What a reference in a condition reads, and where it is written.
#[derive(Debug, Clone, Copy)]
pub(super) struct RefKind {
    p: RefId,
    kind: ValueKind,
    node: NodeId,
    /// Whether it names a list, whose entries only the engine compares.
    list: bool,
}

/// Whether element `x` of template `t` is a list of booleans.
fn is_of_booleans(rd: super::Rows<'_>, t: TemplateId, x: ElemId) -> bool {
    rd.own_row(t, x).component_type.list_entry() == Some(crate::components::EntryKind::Boolean)
}

/// One side of a comparison: the tokens it spans, and its source when it
/// lowers to numeric operators (a constant is not state).
#[derive(Clone)]
struct Operand {
    span: std::ops::Range<usize>,
    numeric: Option<Source>,
}

/// Operand `p` of a connective where conditions earn partial credit: how
/// far it holds, a blank not (VALUES-1.3).
fn part_held(wiring: &mut ElemWiring, p: Port) -> Port {
    wiring.hidden(Source::computed_k(OpSpec::NanTo, p, 0.0))
}

/// A port that tells operand `p` of an `xor` holds from that it doesn't, a
/// blank not (VALUES-1.3): its `not`, or where it earns `partial` credit,
/// whether it earns it all.
fn two_truths(wiring: &mut ElemWiring, partial: bool, p: Port) -> Port {
    wiring.hidden(match partial {
        true => Source::computed_k(OpSpec::Eq, p, 1.0),
        false => Source::computed(OpSpec::Not, vec![p]),
    })
}

impl<'t> CondParser<'t> {
    /// What reference `p` reads, where the templates tell, and its node.
    fn kind_of(&self, p: RefId) -> Option<RefKind> {
        self.kinds.iter().find(|k| k.p == p).copied()
    }

    /// The node of a text reference in operand `a`, and whether it is the
    /// operand alone, for one the typing tells but the text condition's
    /// reading by name did not (`$a.response` of a text answer).
    fn text_in(&self, a: &Operand) -> Option<(NodeId, bool)> {
        let toks = &self.toks[a.span.clone()];
        toks.iter().find_map(|tok| match tok {
            Token::Cell(p) => self
                .kind_of(*p)
                .filter(|k| k.kind == ValueKind::Text)
                .map(|k| (k.node, toks.len() == 1)),
            _ => None,
        })
    }

    /// A refusal of text `m` in a condition other than a text compared
    /// with `=` or `!=`: a condition compares a text as a text, never as
    /// the number or the expression it writes.
    fn text_refused(&self, m: NodeId) -> Error {
        Error::UnsupportedFor {
            reason: "textCompared",
            message: format!(
                "a text value (${}) in a condition: a text value compares only as `$t = text`, `$t != text` or `$t = $u`",
                self.dast.macro_display(m)
            ),
        }
    }

    /// The node of the boolean reference operand `a` is alone, if it is one.
    fn boolean_ref(&self, a: &Operand) -> Option<NodeId> {
        match &self.toks[a.span.clone()] {
            [Token::Cell(p)] => self
                .kind_of(*p)
                .filter(|k| k.kind == ValueKind::Boolean)
                .map(|k| k.node),
            _ => None,
        }
    }

    /// Where and why operand `a` is not true or false, where `b` is the
    /// word `true` or `false` (#3539): a number, a math or a list by a
    /// reference, or an expression of them. A call that tells
    /// (`isblank(v)`) is true or false.
    fn mixed_with_word(&self, a: &Operand, b: &Operand) -> Option<(Option<NodeId>, String)> {
        let word = |o: &Operand| {
            matches!(&self.toks[o.span.clone()], [Token::Ident(w)]
                if w.eq_ignore_ascii_case("true") || w.eq_ignore_ascii_case("false"))
        };
        if !word(b) || word(a) || self.is_telling_call(&a.span) {
            return None;
        }
        let toks = &self.toks[a.span.clone()];
        if let [Token::Cell(p)] = toks {
            let k = self.kind_of(*p)?;
            return match k.kind {
                ValueKind::List => {
                    let display = self.dast.macro_display(k.node);
                    let at = if display.starts_with('<') { "" } else { "$" };
                    let message = format!("`{at}{display}` is a list, not true or false");
                    Some((Some(k.node), message))
                }
                ValueKind::Text => None,
                _ => self.not_boolean(a),
            };
        }
        self.expression_not_boolean(a)
    }

    /// Where and why operand `a`, an expression of numbers and maths (`$n +
    /// 0`, #3553), is not true or false: at the first reference in it, or,
    /// with none, at what holds the condition. None for one reference, for
    /// one holding a text, which is compared, or refused, as a text, and
    /// for one holding a value the records don't tell the type of.
    fn expression_not_boolean(&self, a: &Operand) -> Option<(Option<NodeId>, String)> {
        let toks = &self.toks[a.span.clone()];
        let other = |t: &Token| {
            matches!(t, Token::Cell(p)
                if self.kind_of(*p).is_none_or(|k| k.kind == ValueKind::Text))
        };
        if matches!(toks, [] | [Token::Cell(_)])
            || toks.iter().any(other)
            || self.is_telling_call(&a.span)
        {
            return None;
        }
        let at = toks.iter().find_map(|t| match t {
            Token::Cell(p) => self.kind_of(*p).map(|k| k.node),
            _ => None,
        });
        let message = "a number or a math is read as true or false, which it is not: to test it, write a comparison such as `$n != 0`";
        Some((at, message.to_string()))
    }

    /// Where and why operand `a` is not true or false, when it is surely
    /// a value of another type: a reference to a number, a math or a text
    /// alone, or a literal number (VALUES-1.4).
    fn not_boolean(&self, a: &Operand) -> Option<(Option<NodeId>, String)> {
        match &self.toks[a.span.clone()] {
            [Token::Cell(p)] => {
                let k = self.kind_of(*p)?;
                match k.kind {
                    ValueKind::Number | ValueKind::Math | ValueKind::Text | ValueKind::Point => {
                        let display = self.dast.macro_display(k.node);
                        Some((Some(k.node), not_a_boolean(&display, k.kind)))
                    }
                    ValueKind::Boolean | ValueKind::List => None,
                }
            }
            [Token::Num(v)] => Some((
                None,
                format!("`{v}` is a number, not true or false: write `true` or `false`"),
            )),
            _ => None,
        }
    }

    /// The booleans read as numbers inside larger operands (`$b + 1`,
    /// `$a$b`), a type mix with a warning at each (VALUES-1.4, #4368):
    /// the missing value in their place, or None where there are none.
    fn booleans_mixed(&self, cp: &mut Planning, operands: &[&Operand]) -> Option<Source> {
        let mut mix = None;
        for a in operands {
            let toks = &self.toks[a.span.clone()];
            if toks.len() < 2 {
                continue;
            }
            for tok in toks {
                if let Token::Cell(p) = tok
                    && let Some(k) = self.kind_of(*p)
                    && k.kind == ValueKind::Boolean
                {
                    let message = boolean_as_number(&self.dast.macro_display(k.node));
                    mix = Some(cp.ar.type_mix(k.node, &message));
                }
            }
        }
        mix
    }

    /// Whether boolean `a`, by reference or written, is an entry of `b`, a
    /// list of booleans (`$b elementof $bl`): one of them is it (LISTS-2.8).
    /// None for anything else.
    fn among_booleans(
        &self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        a: &Operand,
        b: &Operand,
    ) -> Option<Port> {
        let one = match self.lone(&a.span) {
            Lone::Boolean => match self.toks[a.span.clone()] {
                [Token::Cell(p)] => Source::reference(p),
                _ => return None,
            },
            Lone::Literal(l) => Source::constant(f64::from(u8::from(l))),
            _ => return None,
        };
        let [Token::Cell(list)] = self.toks[b.span.clone()] else {
            return None;
        };
        let plan = &cp.ar.refs[list.index()];
        let of_booleans = match plan.steps.last() {
            // One by its name in each case.
            Some(Step::Iface(cid, path)) if plan.prop.is_none() => {
                (cp.rd.choice(*cid).branches.iter()).all(|&b| {
                    (cp.rd.iface_member(b, path)).is_some_and(|x| is_of_booleans(cp.rd, b, x))
                })
            }
            _ => (cp.rd.read_target(&cp.ar, self.t, list))
                .is_some_and(|(rt, x)| is_of_booleans(cp.rd, rt, x)),
        };
        if !of_booleans {
            return None;
        }
        let Some(n) = cp.static_entries(self.t, list).filter(|&n| n < 32) else {
            // As many as it has now: the set of its entries, each 1 or 0 as
            // `a` is.
            let one = match self.lone(&a.span) {
                Lone::Literal(l) => render_tokens(&[Token::Num(f64::from(u8::from(l)))]),
                _ => render_tokens(&self.toks[a.span.clone()]),
            };
            let one = cp.sym_operand(wiring, one, Post::None);
            let all = render_tokens(&self.toks[b.span.clone()]);
            let all = cp.sym_operand(wiring, all, Post::None);
            let relation = SymKind::SetRelation {
                rel: crate::sym::SetRel::ElementOf,
                lists: 2,
                opts: crate::sym::CompareOpts {
                    partial: false,
                    ..self.compare.opts()
                },
            };
            return Some(wiring.hidden(Source::computed(OpSpec::Sym(relation), vec![one, all])));
        };
        let one = wiring.hidden(one);
        let mut any = wiring.hidden(Source::constant(0.0));
        for k in 1..=n {
            let q = cp.entry_ref(self.t, list, k);
            let entry = wiring.hidden(Source::reference(q));
            let eq = wiring.hidden(Source::computed(OpSpec::Eq, vec![one, entry]));
            any = wiring.hidden(Source::computed(OpSpec::Max, vec![any, eq]));
        }
        Some(any)
    }

    /// The type mix of a boolean that `a` reads where `b`, which it is asked
    /// to be in or to hold, has none.
    fn boolean_beside(&self, cp: &mut Planning, a: &Operand, b: &Operand) -> Option<Source> {
        let boolean = |tok: &Token| match tok {
            Token::Cell(p) => (self.kind_of(*p)).filter(|k| k.kind == ValueKind::Boolean),
            _ => None,
        };
        let other = &self.toks[b.span.clone()];
        if other.iter().any(|tok| {
            boolean(tok).is_some()
                || matches!(tok, Token::Ident(w)
                    if w.eq_ignore_ascii_case("true") || w.eq_ignore_ascii_case("false"))
        }) {
            return None;
        }
        let k = self.toks[a.span.clone()].iter().find_map(boolean)?;
        let message = boolean_as_number(&self.dast.macro_display(k.node));
        Some(cp.ar.type_mix(k.node, &message))
    }

    fn err(&self, reason: String) -> Error {
        Error::BadMath {
            text: self.src.text(self.dast),
            reason,
        }
    }

    fn peek(&self, k: usize) -> Option<&Token> {
        self.toks.get(self.pos + k)
    }

    /// Whether the next token is the operator word `w`, in any case
    /// (VALUES-1.6).
    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek(0), Some(Token::Ident(s)) if s.eq_ignore_ascii_case(w))
    }

    fn is_op(&self, k: usize, c: char) -> bool {
        matches!(self.peek(k), Some(Token::Op(x)) if *x == c)
    }

    fn or(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Port> {
        self.chain(cp, wiring, "or", '|', Self::xor)
    }

    /// `a xor b` (#3211), between `or` and `and`: true when exactly one
    /// holds. With one of them fixed it runs backward to the other (#3208);
    /// two changeable operands don't.
    fn xor(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Port> {
        let mut lhs = self.and(cp, wiring)?;
        while self.is_word("xor") {
            self.pos += 1;
            let rhs = self.and(cp, wiring)?;
            let partial = self.compare.partial;
            let (a, b) = (
                two_truths(wiring, partial, lhs),
                two_truths(wiring, partial, rhs),
            );
            lhs = same_truth(wiring, a, "!=", b);
        }
        Ok(lhs)
    }

    /// What the tokens of `span` are alone: one boolean reference, a
    /// literal `true` or `false`, or anything else.
    fn lone(&self, span: &std::ops::Range<usize>) -> Lone {
        match &self.toks[span.clone()] {
            [Token::Cell(p)]
                if self
                    .kind_of(*p)
                    .is_some_and(|k| k.kind == ValueKind::Boolean) =>
            {
                Lone::Boolean
            }
            [Token::Ident(w)] if w.eq_ignore_ascii_case("true") => Lone::Literal(true),
            [Token::Ident(w)] if w.eq_ignore_ascii_case("false") => Lone::Literal(false),
            _ => Lone::Other,
        }
    }

    /// With `matchPartial`, the mean of its operands, how far they hold
    /// together, as the current core's `evaluateLogic`; else the least.
    fn and(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Port> {
        if !self.compare.partial {
            return self.chain(cp, wiring, "and", '&', Self::not);
        }
        let mut operands = vec![self.not(cp, wiring)?];
        loop {
            if self.is_word("and") {
                self.pos += 1;
            } else if self.is_op(0, '&') {
                self.pos += if self.is_op(1, '&') { 2 } else { 1 };
            } else {
                break;
            }
            operands.push(self.not(cp, wiring)?);
        }
        if operands.len() == 1 {
            return Ok(operands[0]);
        }
        if operands.len() > crate::limits::MAX_VEC_IN {
            return Err(self.err("too many operands of `and`".into()));
        }
        Ok(wiring.hidden(Source::computed(
            OpSpec::Vec(VecOp::Reduce {
                op: crate::program::Reduction::Mean,
                n: crate::limits::byte(operands.len()),
            }),
            operands,
        )))
    }

    /// `next`s joined by `word` (`and` or `or`), `c` or `cc`, folded left.
    /// What is left once its fixed operands are filled in runs backward
    /// (`$b or false`, INTERACTION-2.2, #3208).
    fn chain(
        &mut self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        word: &str,
        c: char,
        next: fn(&mut Self, &mut Planning, &mut ElemWiring) -> Result<Port>,
    ) -> Result<Port> {
        let (op, settled, settles) = match word {
            "and" => (OpSpec::And, OpSpec::AndBoth, false),
            _ => (OpSpec::Or, OpSpec::OrBoth, true),
        };
        let start = self.pos;
        let mut lhs = next(self, cp, wiring)?;
        // A written `false` among an `and`'s: nothing can change it.
        let decides = |me: &Self, span| matches!(me.lone(&span), Lone::Literal(l) if l == settles);
        let mut decided = decides(self, start..self.pos);
        let mut joined = false;
        loop {
            if self.is_word(word) {
                self.pos += 1;
            } else if self.is_op(0, c) {
                self.pos += if self.is_op(1, c) { 2 } else { 1 };
            } else {
                return Ok(lhs);
            }
            // A blank operand is not true (VALUES-1.3): `＿ or true` is
            // true, `＿ and true` false. With `matchPartial`, an `or` is
            // its best operand (#5719), and an `and` doesn't come here.
            let start = self.pos;
            let rhs = next(self, cp, wiring)?;
            let joined_by = if self.compare.partial {
                if !joined {
                    lhs = part_held(wiring, lhs);
                    joined = true;
                }
                let rhs = part_held(wiring, rhs);
                Source::computed(OpSpec::Max, vec![lhs, rhs])
            } else {
                decided |= decides(self, start..self.pos);
                let op = if decided { settled } else { op };
                Source::computed(op, vec![lhs, rhs])
            };
            lhs = wiring.hidden(joined_by);
        }
    }

    fn not(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Port> {
        if self.is_word("not") || (self.is_op(0, '!') && !matches!(self.peek(1), Some(Token::Eq))) {
            self.pos += 1;
            // `not $b` of one boolean reference negates it directly, so a
            // request runs backward to `$b` (#3208); a boolean is never
            // blank, so it needs no `Truthy`.
            if let Some(&Token::Cell(p)) = self.peek(0)
                && matches!(self.peek(1), None | Some(Token::RParen | Token::Ident(_)))
                && self
                    .kind_of(p)
                    .is_some_and(|k| k.kind == ValueKind::Boolean)
            {
                self.pos += 1;
                let b = wiring.hidden(Source::reference(p));
                return Ok(wiring.hidden(Source::computed(OpSpec::Not, vec![b])));
            }
            let a = self.not(cp, wiring)?;
            return Ok(wiring.hidden(Source::computed(OpSpec::Not, vec![a])));
        }
        self.cmp(cp, wiring)
    }

    /// A parenthesized condition, or a comparison of two operands, or a
    /// lone operand.
    fn cmp(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Port> {
        if let Some(held) = self.condition_first(cp, wiring)? {
            return Ok(held);
        }
        if let Some(Token::LParen) = self.peek(0) {
            let close = self.matching(self.pos)?;
            // Where booleans count, `($n > 1) + 1` is an operand.
            let alone = !self.counting
                || match self.toks.get(close + 1) {
                    Some(Token::Op(c)) => matches!(c, '&' | '|'),
                    Some(Token::Ident(w)) => ["and", "or", "xor"]
                        .iter()
                        .any(|k| w.eq_ignore_ascii_case(k)),
                    next => next.is_none_or(Token::closes),
                };
            if alone
                && self.toks[self.pos + 1..close]
                    .iter()
                    .any(is_condition_token)
            {
                self.pos += 1;
                let inner = self.or(cp, wiring)?;
                if self.pos != close {
                    return Err(self.err("missing ')'".into()));
                }
                self.pos += 1;
                return Ok(inner);
            }
        }
        let a = self.operand(cp, wiring)?;
        // `a ∈ b`, `a ⊂ b` and their negations, compared in the engine as
        // sets (ANSWERS-1.6), a blank operand false and its negation true.
        if let Some(Token::Ident(w)) = self.peek(0)
            && let Some((rel, negated)) = set_relation(w)
        {
            self.pos += 1;
            let b = self.operand(cp, wiring)?;
            for o in [&a, &b] {
                if let Some((m, _)) = self.text_in(o) {
                    return Err(self.text_refused(m));
                }
            }
            if rel == crate::sym::SetRel::ElementOf
                && let Some(port) = self.among_booleans(cp, wiring, &a, &b)
            {
                return Ok(match negated {
                    true => wiring.hidden(Source::computed(OpSpec::Not, vec![port])),
                    false => port,
                });
            }
            // A boolean is no number or math: a type mix, in no set of them
            // (VALUES-1.4, #2854).
            if !self.counting
                && let Some(mix) =
                    (self.boolean_beside(cp, &a, &b)).or_else(|| self.boolean_beside(cp, &b, &a))
            {
                return Ok(mix_compared(wiring, mix, if negated { "!=" } else { "=" }));
            }
            // A side naming a list is the set of its entries
            // (boolean.lists, #3536).
            let post = match self.compare.syntactic {
                true => self.compare.post,
                false => Post::None,
            };
            let lists = u8::from(self.names_list(&a)) | (u8::from(self.names_list(&b)) << 1);
            // A subset of the reals is the set it is (#5542): what may be an
            // element of it stays as it is.
            use crate::sym::SetRel;
            let (va, vb) = (self.subset_variable(cp, &a), self.subset_variable(cp, &b));
            let subsets = match rel {
                SetRel::ElementOf | SetRel::Contains => (va, vb),
                SetRel::Subset | SetRel::Superset => (va.or(vb), vb.or(va)),
            };
            let (a, b) = (
                self.symbolic(cp, wiring, &a, post),
                self.symbolic(cp, wiring, &b, post),
            );
            let mut set = |side, variable: Option<RefId>| match variable {
                Some(v) => as_subset(wiring, Arg::Own(side), v),
                None => side,
            };
            let (a, b) = (set(a, subsets.0), set(b, subsets.1));
            let (a, b) = (self.compare.side(wiring, a), self.compare.side(wiring, b));
            // An element matches as the comparison's settings say, whole.
            // An allowed error read from a value isn't carried into a set
            // relation: refused (#5580).
            if self.compare.error_port.is_some() {
                return Err(Error::Unsupported(
                    "allowedErrorInNumbers written with a reference, in a set relation".into(),
                ));
            }
            let opts = crate::sym::CompareOpts {
                partial: false,
                ..self.compare.opts()
            };
            let holds = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::SetRelation { rel, lists, opts }),
                vec![a, b],
            ));
            return Ok(if negated {
                wiring.hidden(Source::computed(OpSpec::Not, vec![holds]))
            } else {
                holds
            });
        }
        let Some((rel, width)) = self.relation() else {
            // `isblank(v)`: whether `v` is wholly blank (VALUES-2.5),
            // never blank itself.
            if let Some(inner) = self.is_blank_call(&a) {
                // A text is blank when it is `＿` or empty (VALUES-2.4).
                if let [Token::Cell(p)] = inner
                    && self.kind_of(*p).is_some_and(|k| k.kind == ValueKind::Text)
                {
                    let text = wiring.hidden(Source::reference(*p));
                    let empty = cp.ar.intern_literal(self.dast, "");
                    let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(empty))));
                    let text = wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::TextOnBlank),
                        vec![text, empty],
                    ));
                    return Ok(wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::TextEquals {
                            case_insensitive: false,
                            matching: TextMatch::Answer,
                            blanks: true,
                        }),
                        vec![text, empty],
                    )));
                }
                let h = cp.sym_operand(wiring, render_tokens(inner), Post::None);
                return Ok(wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::IsBlank { matrix: false }),
                    vec![h],
                )));
            }
            // `isnumber(v)` and `isinteger(v)`: whether `v`, read as
            // written, is a finite number, or an integer (VALUES-2.9), the
            // name in any case (VALUES-1.6): a free symbol is no number, so
            // `isnumber(x-x)` is false.
            for (name, op) in [
                ("isnumber", OpSpec::IsFinite),
                ("isinteger", OpSpec::IsInteger),
            ] {
                if let Some(span) = self.call_of(&a, name) {
                    let numeric = if self.counts(&span) {
                        Some(self.counted(cp, wiring, span.clone(), Vec::new())?)
                    } else {
                        self.numeric_of(cp, span.clone())?
                    };
                    let inner = Operand { numeric, span };
                    let v = self.number(cp, wiring, &inner);
                    return Ok(wiring.hidden(Source::computed(op, vec![v])));
                }
            }
            // A sum of what counts is a number.
            if self.counts(&a.span) && !self.is_telling_call(&a.span) {
                return Err(self.err(format!(
                    "`{}` is a number, not true or false",
                    render_tokens(&self.toks[a.span.clone()])
                )));
            }
            // A lone operand holds only when it is a boolean: a number, a
            // math or a text is a type mix (VALUES-1.4).
            if let Some(mix) = self.not_boolean(&a) {
                return Ok(two_valued(wiring, self.mix_at(cp, mix.0, &mix.1)));
            }
            if let Some(mix) = self.booleans_mixed(cp, &[&a]) {
                return Ok(two_valued(wiring, mix));
            }
            if let Some((m, _)) = self.text_in(&a) {
                return Err(self.text_refused(m));
            }
            // A `<when>` read with partial credit is the part it holds
            // (`matchPartial` passes into it, answer.match-partial).
            let when_part = self.compare.partial
                && matches!(&self.toks[a.span.clone()], [Token::Cell(p)]
                    if self.kind_of(*p).is_some_and(|k| k.kind == ValueKind::Boolean
                        && self.dast.kind(k.node) == NodeKind::Element
                        && self.dast.str(k.node) == "when"));
            // A word, a symbol or a number written as an expression, with
            // no reference in it, is no boolean: a type mix at the tag
            // that holds it, false (VALUES-1.4, #3540, #3553).
            if self.literal_not_boolean(&a) {
                let written = render_tokens(&self.toks[a.span.clone()]);
                let message = format!(
                    "`{}` is not true or false: write `true` or `false`, or compare it",
                    written.trim()
                );
                return Ok(two_valued(wiring, self.mix_at(cp, None, &message)));
            }
            // Nor is one with a reference in it, `$n + 0` (#3553).
            if !self.counting
                && let Some((node @ Some(_), message)) = self.expression_not_boolean(&a)
            {
                return Ok(two_valued(wiring, self.mix_at(cp, node, &message)));
            }
            let truth = self.boolean_ref(&a).is_some();
            let a = self.number(cp, wiring, &a);
            if when_part {
                return Ok(a);
            }
            // A boolean runs backward (#3208).
            if truth {
                return Ok(wiring.hidden(Source::computed_k(OpSpec::SameTruth, a, 1.0)));
            }
            return Ok(wiring.hidden(Source::computed(OpSpec::Truthy, vec![a])));
        };
        self.pos += width;
        // A boolean compared with a condition, `$b = not $c` or
        // `$b = ($n > 1)` (VALUES-1.3, #2992).
        if matches!(rel, "=" | "!=")
            && let Some(starts) = self.condition_side(self.pos)
            && (self.is_boolean(&a.span) || starts == ConditionSide::Not)
        {
            let mix = self.not_boolean(&a);
            if mix.is_none() && !self.is_boolean(&a.span) {
                return Err(self.err("expected a value".into()));
            }
            let b = self.condition_operand(cp, wiring)?;
            // What is not true or false equals no condition (VALUES-1.4).
            if let Some((node, message)) = mix {
                return Ok(two_valued(wiring, self.mix_at(cp, node, &message)));
            }
            let a = self.number(cp, wiring, &a);
            return Ok(same_truth(wiring, a, rel, b));
        }
        let b = self.operand(cp, wiring)?;
        let mut held = self.relate(cp, wiring, a, rel, b.clone())?;
        // A chain, `-1 < $a <= 4`, holds when each link does, every middle
        // operand read by the links on both sides of it (CORE-REQUESTS
        // row 11).
        let mut a = b;
        let mut chained = false;
        while let Some((rel, width)) = self.relation() {
            self.pos += width;
            let b = self.operand(cp, wiring)?;
            let next = self.relate(cp, wiring, a, rel, b.clone())?;
            if !chained {
                held = wiring.hidden(Source::computed(OpSpec::Truthy, vec![held]));
                chained = true;
            }
            let next = wiring.hidden(Source::computed(OpSpec::Truthy, vec![next]));
            held = wiring.hidden(Source::computed(OpSpec::Min, vec![held, next]));
            a = b;
        }
        Ok(held)
    }

    /// Whether a side of `=` starting at token `at` is a condition: `not`
    /// and what it negates, or one in parentheses that is the whole side.
    fn condition_side(&self, at: usize) -> Option<ConditionSide> {
        match self.toks.get(at)? {
            Token::Ident(w) if w.eq_ignore_ascii_case("not") => Some(ConditionSide::Not),
            Token::LParen if !self.counting => {
                let close = self.matching(at).ok()?;
                let whole = match self.toks.get(close + 1) {
                    None | Some(Token::Eq | Token::Op('&' | '|' | '!')) => true,
                    Some(Token::Ident(w)) => ["and", "or", "xor"]
                        .iter()
                        .any(|k| w.eq_ignore_ascii_case(k)),
                    Some(next) => next.closes(),
                };
                // Commas make it a tuple, compared as a math.
                (whole
                    && self.toks[at + 1..close].iter().any(is_condition_token)
                    && !self.toks[at + 1..close].contains(&Token::Comma))
                .then_some(ConditionSide::Parens { close })
            }
            _ => None,
        }
    }

    /// Whether the tokens in `span` are one boolean: a reference to one, or
    /// `true` or `false`.
    fn is_boolean(&self, span: &std::ops::Range<usize>) -> bool {
        !matches!(self.lone(span), Lone::Other)
    }

    /// The condition that is the side of `=` at the cursor
    /// ([`Self::condition_side`]): whether it holds, wholly.
    fn condition_operand(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Port> {
        // A boolean equals one that holds, not the part of it that does.
        let partial = std::mem::replace(&mut self.compare.partial, false);
        let held = self.not(cp, wiring);
        self.compare.partial = partial;
        Ok(wiring.hidden(Source::computed_k(OpSpec::SameTruth, held?, 1.0)))
    }

    /// A condition in parentheses compared with a boolean after it,
    /// `($n > 1) = $b`, or with another condition that starts with `not`;
    /// None where the tokens at the cursor are no such comparison.
    fn condition_first(
        &mut self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Port>> {
        let Some(ConditionSide::Parens { close }) = self.condition_side(self.pos) else {
            return Ok(None);
        };
        let start = std::mem::replace(&mut self.pos, close + 1);
        let relation = self
            .relation()
            .filter(|(rel, _)| matches!(*rel, "=" | "!="));
        self.pos = start;
        let Some((rel, width)) = relation else {
            return Ok(None);
        };
        let after = close + 1 + width;
        let not = self.condition_side(after) == Some(ConditionSide::Not);
        // One boolean, up to what ends the side.
        let boolean = after < self.toks.len()
            && self.is_boolean(&(after..after + 1))
            && self
                .toks
                .get(after + 1)
                .is_none_or(|t| t.closes() || is_condition_token(t));
        if !not && !boolean {
            return Ok(None);
        }
        self.pos += 1;
        let partial = std::mem::replace(&mut self.compare.partial, false);
        let held = self.or(cp, wiring);
        self.compare.partial = partial;
        let held = wiring.hidden(Source::computed_k(OpSpec::SameTruth, held?, 1.0));
        if self.pos != close {
            return Err(self.err("missing ')'".into()));
        }
        self.pos = after;
        let other = if not {
            self.condition_operand(cp, wiring)?
        } else {
            let b = self.operand(cp, wiring)?;
            self.number(cp, wiring, &b)
        };
        Ok(Some(same_truth(wiring, held, rel, other)))
    }

    /// The relation the tokens at the cursor write, and how many tokens
    /// it spans.
    fn relation(&self) -> Option<(&'static str, usize)> {
        relation_at(&self.toks[self.pos..])
    }

    /// Whether `a rel b` holds: one link of a comparison.
    fn relate(
        &mut self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        a: Operand,
        rel: &'static str,
        b: Operand,
    ) -> Result<Port> {
        // A boolean compared with a number, `$b = 1`, is a type mix
        // (VALUES-1.4), unless it counts as one.
        if !self.counting
            && let Some(mix) = self.booleans_mixed(cp, &[&a, &b])
        {
            return Ok(mix_compared(wiring, mix, rel));
        }
        // A number compared with `true` or `false` (#3539).
        if !self.counting
            && let Some((node, message)) = self
                .mixed_with_word(&a, &b)
                .or_else(|| self.mixed_with_word(&b, &a))
        {
            return Ok(mix_compared(wiring, self.mix_at(cp, node, &message), rel));
        }
        let mix = match (self.boolean_ref(&a), self.boolean_ref(&b)) {
            _ if self.counting => None,
            (Some(m), None) if self.not_boolean(&b).is_some() => Some(m),
            (None, Some(m)) if self.not_boolean(&a).is_some() => Some(m),
            _ => None,
        };
        if let Some(m) = mix {
            let display = self.dast.macro_display(m);
            let message = match self.kinds.iter().find(|k| k.node == m) {
                Some(k) if k.kind == ValueKind::Number => not_a_boolean(&display, k.kind),
                _ => boolean_as_number(&display),
            };
            return Ok(mix_compared(wiring, cp.ar.type_mix(m, &message), rel));
        }
        // A text compared alone is compared as a text, never as the number
        // it writes (VALUES-1.4): ordered, it can never hold, a type mix; `=` and
        // `!=` compare texts only where the text condition reads them.
        if let Some((m, alone)) = self.text_in(&a).or_else(|| self.text_in(&b)) {
            if alone && rel != "=" && rel != "!=" {
                let message = format!(
                    "`${}` is a text: ordering it with `<` or `>` can never hold. Compare it with `=`, or order a number",
                    self.dast.macro_display(m)
                );
                cp.ar.warn(m, "doenet-w0204", &message);
                return Ok(two_valued(
                    wiring,
                    Source::constant(crate::program::MISSING),
                ));
            }
            return Err(self.text_refused(m));
        }
        // A side that is one reference to a math written `unordered` makes
        // the comparison unordered.
        let alone_unordered = |o: &Operand| matches!(&self.toks[o.span.clone()], [Token::Cell(p)] if self.unordered.contains(p));
        let unordered = alone_unordered(&a) || alone_unordered(&b);
        let (a_op, b_op) = (
            Operand {
                span: a.span.clone(),
                numeric: a.numeric.clone(),
            },
            Operand {
                span: b.span.clone(),
                numeric: b.numeric.clone(),
            },
        );
        let equality = matches!(rel, "=" | "!=");
        // Two booleans, or one and a literal, run backward (#3208).
        if equality && !self.counting && self.is_boolean(&a.span) && self.is_boolean(&b.span) {
            let (a, b) = (self.number(cp, wiring, &a), self.number(cp, wiring, &b));
            return Ok(same_truth(wiring, a, rel, b));
        }
        // `=` between expressions compares them in the engine; every other
        // comparison is numeric, with an expression evaluated first. Two
        // numbers with an allowed error are compared in the engine too,
        // which allows it (`boolean.allowed-error`, #3535).
        // As written (`symbolicEquality`), always: `2 + 3 = 5` is false,
        // and a reference is its math as written (#3471).
        // So is an amount of dollars, `$5`, which isn't the number its value
        // is (`boolean.compare`, #5576).
        // What counts booleans is always a number.
        let dollars = |o: &Operand| self.toks[o.span.clone()].contains(&Token::Op('$'));
        // A subset of the reals is compared as the set it is (#5542).
        let subsets = match equality {
            true => (self.subset_variable(cp, &a), self.subset_variable(cp, &b)),
            false => (None, None),
        };
        // Two truth values are 1 or 0 however a setting compares maths:
        // the engine reads the word `true` as a symbol.
        let truths = [&a, &b].iter().any(|o| self.boolean_ref(o).is_some())
            && [&a, &b]
                .iter()
                .all(|o| self.boolean_ref(o).is_some() || !self.literal_not_boolean(o));
        // A number written past the whole numbers a float tells apart is
        // the engine's, which holds it exactly (`10^20+1`).
        let whole_past_floats = |o: &Operand| {
            let v = match &o.numeric {
                Some(Source::Leaf(Leaf::Const(v))) => Some(*v),
                Some(Source::Flow(Flow::Math(id))) => {
                    super::display::constant_expr(&cp.ar.arena, *id)
                }
                _ => None,
            };
            v.is_some_and(|v| v.abs() >= (1_u64 << 53) as f64)
        };
        let in_engine = equality
            && !truths
            && !self.counts(&a.span)
            && !self.counts(&b.span)
            && (a.numeric.is_none()
                || subsets.0.is_some()
                || subsets.1.is_some()
                || b.numeric.is_none()
                || self.compare.allowed_error.is_some()
                || whole_past_floats(&a)
                || whole_past_floats(&b)
                || self.compare.error_ref.is_some()
                || self.compare.syntactic
                || dollars(&a)
                || dollars(&b));
        let (a, b) = if in_engine {
            let post = self.compare.post;
            let sides = (
                self.symbolic(cp, wiring, &a, post),
                self.symbolic(cp, wiring, &b, post),
            );
            let (a, b) = Self::as_subsets(wiring, sides, subsets);
            (self.compare.side(wiring, a), self.compare.side(wiring, b))
        } else {
            (self.number(cp, wiring, &a), self.number(cp, wiring, &b))
        };
        let mut compare = self.compare;
        compare.unordered |= unordered;
        if !equality {
            // A side with a reference that is no number as it stands
            // (`5xy-5xy+9`) is ordered by its simplified value (#3698).
            let (a, b) = if in_engine {
                (a, b)
            } else {
                (
                    self.simplified_number(cp, wiring, &a_op, a),
                    self.simplified_number(cp, wiring, &b_op, b),
                )
            };
            return Ok(match rel {
                "<" => wiring.hidden(Source::computed(OpSpec::Lt, vec![a, b])),
                "<=" => wiring.hidden(Source::computed(OpSpec::Le, vec![a, b])),
                ">" => wiring.hidden(Source::computed(OpSpec::Lt, vec![b, a])),
                _ => wiring.hidden(Source::computed(OpSpec::Le, vec![b, a])),
            });
        }
        // A side that is one reference to a math whose `unordered` is
        // written as a value (`unordered="$b"`): compared both ways, and
        // the one its value chooses where it runs (ADR 0041, decision 7,
        // amended); either side's is enough.
        let by_value = |o: &Operand| match &self.toks[o.span.clone()] {
            [Token::Cell(p)] => self
                .unordered_by_value
                .iter()
                .find(|(q, _)| q == p)
                .map(|&(_, flag)| flag),
            _ => None,
        };
        let flags: Vec<RefId> = [&a_op, &b_op].into_iter().filter_map(by_value).collect();
        let equal = |wiring: &mut ElemWiring, unordered: bool| {
            let compare = Compare {
                unordered,
                ..compare
            };
            self.equal(cp, wiring, (&a_op, &b_op), (a, b), in_engine, compare)
        };
        let eq = Planning::in_order_or_not(wiring, compare.unordered, &flags, equal);
        Ok(match rel {
            "=" => eq,
            _ => wiring.hidden(Source::computed(OpSpec::Not, vec![eq])),
        })
    }

    /// The variable of the subset of the reals operand `a` names alone
    /// ([`Planning::subset_variable`]).
    fn subset_variable(&self, cp: &mut Planning, a: &Operand) -> Option<RefId> {
        let mut toks = &self.toks[a.span.clone()];
        while let [Token::LParen, inner @ .., Token::RParen] = toks {
            toks = inner;
        }
        match toks {
            [Token::Cell(p)] => cp.subset_variable(self.t, *p),
            _ => None,
        }
    }

    /// Operands `a` and `b`, planned as `ports`, as the sets they name
    /// where one of them is a `<subsetOfReals>`: each in its own variable,
    /// any other side in the subset's (#5542).
    fn as_subsets(
        wiring: &mut ElemWiring,
        (a, b): (Port, Port),
        variables: (Option<RefId>, Option<RefId>),
    ) -> (Port, Port) {
        let (Some(va), Some(vb)) = (variables.0.or(variables.1), variables.1.or(variables.0))
        else {
            return (a, b);
        };
        (
            as_subset(wiring, Arg::Own(a), va),
            as_subset(wiring, Arg::Own(b), vb),
        )
    }

    /// Whether operands `a` and `b`, planned as `ports`, are equal as
    /// `compare` says: in the engine where `in_engine`; else as numbers,
    /// unless a reference among them stands for an expression, which the
    /// type pass tells (`Flow::ValueOf`).
    fn equal(
        &self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        (a_op, b_op): (&Operand, &Operand),
        (a, b): (Port, Port),
        in_engine: bool,
        compare: Compare,
    ) -> Port {
        // Two numeric operands with a reference among them, `$a = $b`, may
        // stand for expressions, which the type pass tells: compared in
        // the engine if one does, else as numbers (`Flow::ValueOf`).
        if !in_engine && let Some(pair) = self.pair_expr(cp, a_op, b_op) {
            let by_engine = wiring.hidden(Source::math_handle(
                pair,
                Post::ComparePair(compare.pair_opts()),
            ));
            let by_number = wiring.hidden(Source::computed(OpSpec::Eq, vec![a, b]));
            return wiring.hidden(Source::value_of(by_engine, by_number));
        }
        if in_engine {
            let eq = OpSpec::Sym(compare.equals());
            return wiring.hidden(Source::computed(eq, compare.operands(a, b)));
        }
        wiring.hidden(Source::computed(OpSpec::Eq, vec![a, b]))
    }

    /// Two numeric operands as one pair of math text for the engine, `((a),
    /// (b))`, over their expressions: `None` unless a reference is among
    /// them.
    fn pair_expr(&self, cp: &mut Planning, a: &Operand, b: &Operand) -> Option<ExprId> {
        let ar = &mut cp.ar;
        let mut id = |s: &Option<Source>| match s {
            Some(Source::Flow(Flow::Math(id) | Flow::Symbol(id))) => Some(*id),
            Some(Source::Leaf(Leaf::Const(v))) => Some(ar.arena.push(Expr::Num(*v))),
            _ => None,
        };
        let (ia, ib) = (id(&a.numeric)?, id(&b.numeric)?);
        let mut leaves = Vec::new();
        ar.arena.cell_leaves(ia, &mut leaves);
        ar.arena.cell_leaves(ib, &mut leaves);
        if leaves.is_empty() {
            return None;
        }
        let spell = |o: &Operand| render_tokens(&self.toks[o.span.clone()]);
        let text = format!("(({}), ({}))", spell(a), spell(b));
        let pair = ar.arena.push(Expr::Operator(vec![ia, ib]));
        ar.sym_text.insert(pair, SymText::Spelled(text));
        Some(pair)
    }

    /// Math up to the next comparison or connective outside parentheses.
    fn operand(&mut self, cp: &mut Planning, wiring: &mut ElemWiring) -> Result<Operand> {
        let start = self.pos;
        let mut depth = 0i32;
        while let Some(t) = self.peek(0) {
            match t {
                t if t.opens() => depth += 1,
                t if t.closes() && depth == 0 => break,
                t if t.closes() => depth -= 1,
                _ if depth == 0 && is_condition_token(t) => break,
                _ => {}
            }
            self.pos += 1;
        }
        // Parentheses around one boolean say nothing: `($b) = true`.
        let mut span = start..self.pos;
        while span.len() > 2
            && self.toks[span.start] == Token::LParen
            && self.matching(span.start).ok() == Some(span.end - 1)
        {
            span = span.start + 1..span.end - 1;
        }
        if span.len() == 1 && self.is_boolean(&span) {
            let numeric = self.numeric_of(cp, span.clone())?;
            return Ok(Operand { span, numeric });
        }
        // A call that tells a boolean, alone, is `cmp`'s to read.
        let alone = self.is_telling_call(&(start..self.pos))
            && self.relation().is_none()
            && !start
                .checked_sub(1)
                .is_some_and(|k| matches!(self.toks[k], Token::Eq | Token::Op('<' | '>')));
        let numeric = if self.counts(&(start..self.pos)) && !alone {
            Some(self.counted(cp, wiring, start..self.pos, Vec::new())?)
        } else {
            self.numeric_of(cp, start..self.pos)?
        };
        Ok(Operand {
            span: start..self.pos,
            numeric,
        })
    }

    /// The tokens in `span` as a lowered numeric source, `None` when the
    /// engine reads them (a free symbol, a function it reads, or a list).
    fn numeric_of(
        &self,
        cp: &mut Planning,
        span: std::ops::Range<usize>,
    ) -> Result<Option<Source>> {
        let toks = &self.toks[span];
        // A list is compared in the engine, as a tuple of its entries is
        // (#3668).
        // So is a point, its coordinates a tuple (`$P = $Q`).
        let names_list = toks.iter().any(|tok| {
            matches!(tok, Token::Cell(p) if self.kind_of(*p)
                .is_some_and(|k| k.list || k.kind == ValueKind::Point))
        });
        Ok(match toks {
            [] => return Err(self.err("expected a value".into())),
            _ if names_list => None,
            [Token::Ident(w)] if w.eq_ignore_ascii_case("true") => Some(Source::constant(1.0)),
            [Token::Ident(w)] if w.eq_ignore_ascii_case("false") => Some(Source::constant(0.0)),
            _ => match crate::compile::ir::lower::parse(toks, &mut cp.ar.arena) {
                Ok(id) if cp.ar.arena.is_numeric(id) && !expr::names_engine_math(toks) => {
                    Some(match cp.ar.arena.get(id) {
                        // A constant in a condition is not state.
                        Expr::Num(v) => Source::constant(*v),
                        // A lone reference too, so expand checks it is a
                        // number; it lowers to an alias of the referent.
                        _ => Source::math(id),
                    })
                }
                // A free symbol, or a function the engine reads (`abs`,
                // `cos`, `mod`) or `e` (ADR 0083): the engine's.
                _ => None,
            },
        })
    }

    /// The operand as a numeric port: its lowered source, else its
    /// expression evaluated (NaN with free symbols).
    fn number(&mut self, cp: &mut Planning, wiring: &mut ElemWiring, a: &Operand) -> Port {
        match &a.numeric {
            Some(p) => wiring.hidden(p.clone()),
            None => {
                let h = self.symbolic(cp, wiring, a, Post::None);
                wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![h]))
            }
        }
    }

    /// Number `n` of operand `a`, else, where `a` is math written there or
    /// holds a reference to a math and `n` is no number, the value of `a`
    /// simplified (#3698).
    fn simplified_number(
        &mut self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        a: &Operand,
        n: Port,
    ) -> Port {
        // Only a math can be an expression that is no number as it
        // stands, a reference to one or one with a letter written there; a
        // number, a boolean or a text reference can't.
        let toks = &self.toks[a.span.clone()];
        let written = a.numeric.is_none()
            && !self.names_list(a)
            && toks.iter().enumerate().any(|(i, t)| {
                matches!(t, Token::Ident(w) if !matches!(w.as_str(), "pi" | "e" | "infinity"))
                    && toks.get(i + 1) != Some(&Token::LParen)
            });
        let reads_math = written
            || toks.iter().any(|t| match t {
                Token::Cell(p) => self.kind_of(*p).is_some_and(|k| k.kind == ValueKind::Math),
                _ => false,
            });
        if !reads_math {
            return n;
        }
        let h = self.symbolic(cp, wiring, a, Post::Simplify);
        let v = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![h]));
        wiring.hidden(Source::computed(OpSpec::NanTo, vec![n, v]))
    }

    /// The operand as a math cell.
    fn symbolic(
        &mut self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        a: &Operand,
        post: Post,
    ) -> Port {
        let toks = &self.toks[a.span.clone()];
        let text = if self.compare.syntactic {
            // Compared as written, a reference to a math reads it as
            // written (#3471).
            let written: Vec<Token> = toks
                .iter()
                .map(|tok| match tok {
                    Token::Cell(p) => Token::Cell(cp.as_written(self.t, *p)),
                    tok => tok.clone(),
                })
                .collect();
            render_tokens(&written)
        } else {
            render_tokens(toks)
        };
        // Within less than roundoff, a decimal written is what is written.
        let strict = self.compare.error_ref.is_some()
            || self.compare.allowed_error.is_some_and(|e| e < EQ_TOL);
        if strict && !toks.iter().any(|t| matches!(t, Token::Cell(_))) {
            let text = self.with_decimal_pi(a).unwrap_or(text);
            let id = cp.ar.arena.push(Expr::Sym(text.clone()));
            cp.ar.sym_text.insert(id, SymText::Exact(text));
            return wiring.hidden(Source::sym_expr(id, post));
        }
        cp.sym_operand(wiring, text, post)
    }

    /// Operand `a` spelled with each π its content writes in decimals
    /// written so, where it writes one: one token says both.
    fn with_decimal_pi(&self, a: &Operand) -> Option<String> {
        const PI: f64 = std::f64::consts::PI;
        let text = self.src.text(self.dast);
        let written: Vec<bool> = text
            .split(|c: char| !c.is_alphanumeric() && c != '.')
            .filter_map(|w| match w.parse::<f64>() {
                Ok(v) => (v == PI).then_some(true),
                Err(_) => w.ends_with("pi").then_some(false),
            })
            .collect();
        let is_pi = |t: &Token| *t == Token::Num(PI);
        if !written.contains(&true)
            || written.len() != self.toks.iter().filter(|t| is_pi(t)).count()
        {
            return None;
        }
        let mut k = self.toks[..a.span.start]
            .iter()
            .filter(|t| is_pi(t))
            .count();
        let toks: Vec<Token> = self.toks[a.span.clone()]
            .iter()
            .map(|t| {
                k += usize::from(is_pi(t));
                match is_pi(t) && written[k - 1] {
                    true => Token::Ident(PI.to_string()),
                    false => t.clone(),
                }
            })
            .collect();
        Some(render_tokens(&toks))
    }

    /// Whether operand `a`, standing alone where a boolean is read, is
    /// written with no reference and is not `true` or `false`: a word, a
    /// symbol or a number.
    fn literal_not_boolean(&self, a: &Operand) -> bool {
        let toks = &self.toks[a.span.clone()];
        !toks.iter().any(|t| matches!(t, Token::Cell(_)))
            && !matches!(toks, [Token::Ident(w)]
                if w.eq_ignore_ascii_case("true") || w.eq_ignore_ascii_case("false"))
    }

    /// A type mix at reference `node`; at the whole tag or attribute that
    /// holds the condition where it is of what is written there (VALUES-1.4,
    /// #4485).
    fn mix_at(&self, cp: &mut Planning, node: Option<NodeId>, message: &str) -> Source {
        mix_in(cp, self.src.0, node, message)
    }

    /// Whether operand `a` is one reference to a list.
    fn names_list(&self, a: &Operand) -> bool {
        matches!(self.toks[a.span.clone()], [Token::Cell(p)]
            if self.kind_of(p).is_some_and(|k| k.list))
    }

    /// The argument of an operand that is one call `isblank(...)`.
    fn is_blank_call(&self, a: &Operand) -> Option<&'t [Token]> {
        self.call_of(a, "isblank").map(|span| &self.toks[span])
    }

    /// The span of the argument of an operand that is one call `name(...)`,
    /// the name in any case.
    fn call_of(&self, a: &Operand, name: &str) -> Option<std::ops::Range<usize>> {
        let span = a.span.clone();
        match &self.toks[span.clone()] {
            [Token::Ident(w), Token::LParen, .., Token::RParen]
                if w.eq_ignore_ascii_case(name)
                    && self.matching(span.start + 1).ok() == Some(span.end - 1)
                    && span.end - span.start > 3 =>
            {
                Some(span.start + 2..span.end - 1)
            }
            _ => None,
        }
    }

    fn matching(&self, open: usize) -> Result<usize> {
        let mut depth = 0i32;
        for (i, t) in self.toks.iter().enumerate().skip(open) {
            if t.opens() {
                depth += 1;
            } else if t.closes() {
                depth -= 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
        }
        Err(self.err("missing ')'".into()))
    }
}

/// Whether two sides that are each true or false are the same (`rel` is
/// `=`) or not.
fn same_truth(wiring: &mut ElemWiring, a: Port, rel: &str, b: Port) -> Port {
    let same = wiring.hidden(Source::computed(OpSpec::SameTruth, vec![a, b]));
    match rel {
        "=" => same,
        _ => wiring.hidden(Source::computed(OpSpec::Not, vec![same])),
    }
}

/// A condition holding a type mix (a blank) as a hidden port of `wiring`:
/// it reports its blank, and does not hold (VALUES-1.3: a boolean is never
/// blank).
fn two_valued(wiring: &mut ElemWiring, blank: Source) -> Port {
    let blank = wiring.hidden(blank);
    wiring.hidden(Source::computed(OpSpec::Truthy, vec![blank]))
}

/// A comparison by `rel` with a type mix (a blank) on a side: a blank
/// equals nothing, so only `!=` holds (VALUES-1.3).
fn mix_compared(wiring: &mut ElemWiring, blank: Source, rel: &str) -> Port {
    let held = two_valued(wiring, blank);
    match rel {
        "!=" => wiring.hidden(Source::computed(OpSpec::Not, vec![held])),
        _ => held,
    }
}

/// Where a condition holding a text value is planned from, for its
/// clauses.
struct Clauses<'c> {
    t: TemplateId,
    scope: ElemId,
    nodes: &'c [NodeId],
    /// The reference each placeholder stands for.
    refs: &'c [NodeId],
    compare: Compare,
}

/// A condition's text, each reference a placeholder (`\0k\0`), split at
/// its connectives outside brackets: `or` binds loosest, then `and`, then
/// `not`; parentheses group.
#[derive(Debug)]
enum Clause {
    Or(Vec<Clause>),
    And(Vec<Clause>),
    Not(Box<Clause>),
    Leaf(String),
}

impl Clause {
    fn parse(s: &str) -> Clause {
        let parts = split_connective(s, "or", "||");
        if parts.len() > 1 {
            return Clause::Or(parts.iter().map(|p| Clause::parse(p)).collect());
        }
        let parts = split_connective(s, "and", "&&");
        if parts.len() > 1 {
            return Clause::And(parts.iter().map(|p| Clause::parse(p)).collect());
        }
        let tr = s.trim();
        if let Some(rest) = tr.strip_prefix("not")
            && rest.starts_with(|c: char| c.is_whitespace() || c == '(')
        {
            return Clause::Not(Box::new(Clause::parse(rest)));
        }
        if let Some(rest) = tr.strip_prefix('!')
            && !rest.starts_with('=')
        {
            return Clause::Not(Box::new(Clause::parse(rest)));
        }
        if tr.starts_with('(') && close_of_open(tr) == Some(tr.len() - 1) {
            return Clause::parse(&tr[1..tr.len() - 1]);
        }
        Clause::Leaf(tr.to_string())
    }
}

/// The byte index of the bracket closing the one `s` opens with.
fn close_of_open(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// `s` split at `word` (a word on its own) or `sym` outside brackets.
fn split_connective(s: &str, word: &str, sym: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut i = 0;
    let bytes = s.as_bytes();
    let apart =
        |c: Option<&u8>| c.is_none_or(|&c| c.is_ascii_whitespace() || c == b'(' || c == b')');
    while i < s.len() {
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 && bytes[i..].starts_with(sym.as_bytes()) => {
                parts.push(s[start..i].to_string());
                i += sym.len();
                start = i;
                continue;
            }
            _ if depth == 0
                && bytes[i..].starts_with(word.as_bytes())
                && apart(i.checked_sub(1).and_then(|j| bytes.get(j)))
                && apart(bytes.get(i + word.len())) =>
            {
                parts.push(s[start..i].to_string());
                i += word.len();
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(s[start..].to_string());
    parts
}

/// Whether placeholder `k` of `spelled` stands only as `isblank($t)`, which
/// the general parser reads.
fn only_in_isblank(spelled: &str, k: usize) -> bool {
    let lower = spelled.to_ascii_lowercase();
    let at = format!("\u{0}{k}\u{0}");
    lower.match_indices(&at).all(|(i, _)| {
        let before = lower[..i].trim_end();
        let after = lower[i + at.len()..].trim_start();
        (before.strip_suffix('(')).is_some_and(|b| b.trim_end().ends_with("isblank"))
            && after.starts_with(')')
    })
}

/// The placeholder indices in `s`.
fn placeholders(s: &str) -> impl Iterator<Item = usize> + '_ {
    s.split('\u{0}')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .filter_map(|(_, k)| k.parse().ok())
}

/// `lhs = rhs` or `lhs != rhs` with exactly one equality outside brackets:
/// the two sides and whether it is negated.
fn split_equality(s: &str) -> Option<(String, String, bool)> {
    let chars: Vec<char> = s.chars().collect();
    let mut depth = 0i32;
    let mut found: Option<(usize, usize, bool)> = None;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '!' if depth == 0 && chars.get(i + 1) == Some(&'=') => {
                if found.is_some() {
                    return None;
                }
                found = Some((i, i + 2, true));
                i += 1;
            }
            '=' if depth == 0 => {
                if found.is_some() {
                    return None;
                }
                let width = if chars.get(i + 1) == Some(&'=') { 2 } else { 1 };
                found = Some((i, i + width, false));
                i += width - 1;
            }
            '<' | '>' if depth == 0 => return None,
            _ => {}
        }
        i += 1;
    }
    let (at, after, negate) = found?;
    let lhs: String = chars[..at].iter().collect();
    let rhs: String = chars[after..].iter().collect();
    (!lhs.trim().is_empty() && !rhs.trim().is_empty())
        .then(|| (lhs.trim().to_string(), rhs.trim().to_string(), negate))
}

/// `s` a text compared with the sign `=` itself (`$op = =`, `$op != =`):
/// the side before the comparison, `"="`, and whether it is `!=`; `None`
/// otherwise.
fn equals_sign_compared(s: &str) -> Option<(String, String, bool)> {
    let rest = s.trim().strip_suffix('=')?.trim_end();
    let (lhs, negate) = match rest.strip_suffix("!=") {
        Some(l) => (l, true),
        None => (rest.strip_suffix('=')?, false),
    };
    let lhs = lhs.trim();
    (!lhs.is_empty() && !lhs.contains(['=', '<', '>']))
        .then(|| (lhs.to_string(), "=".to_string(), negate))
}

/// `s` split at its one set relation outside parentheses, written as a
/// word or a symbol (`elementof`, `∈`, `subset`, `⊂`, ...), into the
/// sides and the relation's word; `None` with none, more than one, or
/// another comparison beside it.
fn split_set_relation(s: &str) -> Option<(String, &'static str, String)> {
    const WORDS: [(&str, &str); 12] = [
        ("notelementof", "notelementof"),
        ("elementof", "elementof"),
        ("notsubset", "notsubset"),
        ("subset", "subset"),
        ("notsuperset", "notsuperset"),
        ("superset", "superset"),
        ("∉", "notelementof"),
        ("∈", "elementof"),
        ("⊄", "notsubset"),
        ("⊂", "subset"),
        ("⊅", "notsuperset"),
        ("⊃", "superset"),
    ];
    if s.contains(['=', '<', '>']) {
        return None;
    }
    let mut found: Option<(usize, usize, &'static str)> = None;
    let mut depth = 0i32;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < s.len() {
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 && s.is_char_boundary(i) => {
                let rest = &s[i..];
                if let Some(&(w, rel)) = WORDS.iter().find(|(w, _)| rest.starts_with(w)) {
                    let end = i + w.len();
                    // A word stands apart from the text around it.
                    let apart = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
                    let word = w.is_ascii();
                    if !word
                        || (apart(s[..i].chars().next_back()) && apart(s[end..].chars().next()))
                    {
                        if found.is_some() {
                            return None;
                        }
                        found = Some((i, end, rel));
                        i = end;
                        continue;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    let (at, end, rel) = found?;
    let (lhs, rhs) = (s[..at].trim(), s[end..].trim());
    (!lhs.is_empty() && !rhs.is_empty()).then(|| (lhs.to_string(), rel, rhs.to_string()))
}

/// The comparison `toks` start with, and how many of them write it.
fn relation_at(toks: &[Token]) -> Option<(&'static str, usize)> {
    match toks {
        [Token::Op('<'), Token::Eq, ..] => Some(("<=", 2)),
        [Token::Op('>'), Token::Eq, ..] => Some((">=", 2)),
        [Token::Op('!'), Token::Eq, ..] => Some(("!=", 2)),
        [Token::Eq, Token::Eq, ..] => Some(("=", 2)),
        [Token::Op('<'), ..] => Some(("<", 1)),
        [Token::Op('>'), ..] => Some((">", 1)),
        [Token::Eq, ..] => Some(("=", 1)),
        _ => None,
    }
}

/// Tokens that only appear in conditions, never in their math operands.
fn is_condition_token(t: &Token) -> bool {
    match t {
        Token::Eq => true,
        Token::Op(c) => matches!(c, '<' | '>' | '!' | '&' | '|'),
        Token::Ident(w) => {
            ["and", "or", "xor", "not"]
                .iter()
                .any(|k| w.eq_ignore_ascii_case(k))
                || set_relation(w).is_some()
        }
        _ => false,
    }
}

/// A set relation written as a word (or a symbol the tokenizer spells as
/// one): the relation, and whether it is negated (ANSWERS-1.6; VALUES-1.3: a
/// negated relation is the negation of its relation).
fn set_relation(w: &str) -> Option<(crate::sym::SetRel, bool)> {
    use crate::sym::SetRel::*;
    Some(match w {
        "elementof" => (ElementOf, false),
        "notelementof" | "notin" => (ElementOf, true),
        "containselement" => (Contains, false),
        "notcontainselement" => (Contains, true),
        "subset" | "subseteq" => (Subset, false),
        "notsubset" | "notsubseteq" => (Subset, true),
        "superset" | "supseteq" | "superseteq" => (Superset, false),
        "notsuperset" | "notsupseteq" | "notsuperseteq" => (Superset, true),
        _ => return None,
    })
}

/// Tokens back as math text for the engine, each `$ref` as its
/// `cellN<plan>` leaf. Tokens are separated by spaces, which the engine
/// reads as juxtaposition; `pi` goes back to its name so it stays exact.
fn render_tokens(toks: &[Token]) -> String {
    let mut out = String::new();
    for (i, t) in toks.iter().enumerate() {
        // `<=`, `>=`, `!=` and `==` are one operator, which a space breaks.
        let joined = matches!(t, Token::Eq)
            && i > 0
            && matches!(toks[i - 1], Token::Op('<' | '>' | '!') | Token::Eq);
        if i > 0 && !joined {
            out.push(' ');
        }
        out.push_str(&match t {
            Token::Num(v) if *v == std::f64::consts::PI => "pi".to_string(),
            Token::Num(v) => format!("{v}"),
            Token::Ident(s) => s.clone(),
            Token::Cell(p) => crate::sym::engine::leaf_name(p.get(), false),
            Token::Op(c) => c.to_string(),
            Token::Factorial => "!".into(),
            Token::LParen => "(".into(),
            Token::RParen => ")".into(),
            Token::Comma => ",".into(),
            Token::Eq => "=".into(),
            Token::Open(c) | Token::Close(c) => c.to_string(),
            // Only a `<math>`'s own text holds one (ADR 0083), which no
            // condition reads.
            Token::Opaque(_) | Token::Latex(_) => "\u{ff3f}".into(),
        });
    }
    out
}

/// What an operand is alone ([`CondParser::lone`]).
enum Lone {
    Boolean,
    Literal(bool),
    Other,
}

/// A type mix in the condition content `nodes` writes: at reference `node`,
/// or at the whole tag or attribute that holds it.
fn mix_in(cp: &mut Planning, nodes: &[NodeId], node: Option<NodeId>, message: &str) -> Source {
    if let Some(node) = node {
        return cp.ar.type_mix(node, message);
    }
    let d = cp.rd.dast;
    let Some(&first) = nodes.first() else {
        return Source::constant(crate::program::MISSING);
    };
    let elements = || NodeId::below(d.len()).filter(|&n| d.kind(n) == NodeKind::Element);
    if let Some(tag) = elements().find(|&n| d.children(n).contains(&first)) {
        return cp.ar.type_mix(tag, message);
    }
    let written = elements()
        .flat_map(|n| d.attrs(n).map(move |a| (n, a)))
        .find(|&(_, a)| d.attr_children(a).contains(&first));
    let Some((n, a)) = written else {
        return cp.ar.type_mix(first, message);
    };
    // At an attribute: an error at it, read as not written where its
    // planner can (DIAGNOSTICS-2.8, #5234).
    let mut w = crate::Diagnostic::warning("doenet-w0203", Some(n), message.to_string());
    w.kind = crate::diagnostics::Kind::Error;
    w.attribute = Some(d.attr_name(a).to_string());
    cp.ar.report(w);
    Source::constant(crate::program::MISSING)
}

/// The comparison settings an answer, an award or a when writes, each
/// passed down to what is inside unless written again nearer
/// (answer.compare-settings).
const COMPARE_SETTINGS: [&str; 13] = [
    "allowedErrorInNumbers",
    "allowedErrorIsAbsolute",
    "caseInsensitiveMatch",
    "expandOnCompare",
    "includeErrorInNumberExponents",
    "matchBlanks",
    "matchByExactPositions",
    "matchPartial",
    "numPeriodicSetMatchesRequired",
    "numSignErrorsMatched",
    "simplifyOnCompare",
    "symbolicEquality",
    "unorderedCompare",
];
