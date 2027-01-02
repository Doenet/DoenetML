//! `<functionIterates>` and the `<repeat for>` over its iterates: the
//! planners of types whose contents follow a list.

use super::Planning;
use super::lists::Splice;
use crate::compile::*;
use crate::components::MAX_TUPLE;
use crate::components::prop::function_iterates;
use crate::components::{AggOp, Aggregate, Collection};
use crate::diagnostics::{LIMIT, limit_args, texts};
use crate::limits::{MAX_INPUT_DEPTH, MAX_INPUT_NODES};

/// The name of an iteration's item's prop at position `i`, from its
/// table.
fn item_prop(i: usize) -> &'static str {
    Role::Item.ty().prop_defs()[i].name
}

/// Item prop `i` as a reference names it.
fn item_ref_prop(i: usize) -> RefProp {
    RefProp::of(Role::Item.ty(), PropSel::At(PropAt::Position(i)))
}

/// A repeat's `values`: the list of its iterations' values (ADR 0041
/// decision 5, #3822), as its table declares it.
/// A repeat's list of its iterations' products (ADR 0136).
pub(super) fn repeat_products() -> Source {
    Source::aggregate(crate::components::Aggregate {
        op: AggOp::Products,
        over: crate::components::Collection::Iterations,
    })
}

pub(super) fn repeat_values() -> Source {
    Source::aggregate(crate::components::Aggregate {
        op: AggOp::Values { first: None },
        over: crate::components::Collection::Iterations,
    })
}

/// How many functions of functions (`<function>$f</function>`, an extend)
/// are looked through for the one with a formula.
const MAX_FUNCTIONS_THROUGH: usize = 32;

/// Planning, `<functionIterates>` and `<repeat for>` over its iterates. Reads
/// the record and what outlining settled, never another element's plan (ADR
/// 0029).
impl<'a> Planning<'a> {
    fn attr_macro(&self, el: NodeId, tag: &str, attr: &str) -> Result<NodeId> {
        self.rd
            .dast
            .attr(el, attr)
            .and_then(|a| self.rd.single_macro(a))
            .ok_or_else(|| Error::Unsupported(format!("<{tag}> needs {attr}=\"$name\"")))
    }

    /// `<functionIterates>`: the count chain from the prop table, the
    /// initial value and its entries in its table, then the hidden
    /// tuple of its body (element 0), iteration `k` the `k`-th iterate.
    /// Entry `j` of iteration `k` is `f`'s entry `j` with each variable
    /// replaced by the matching entry of the initial value when `k` is 1,
    /// else of iteration `k - 1`, lowered to numeric operators. The
    /// function's text is re-planned from the body, so its references
    /// resolve from the `<functionIterates>`. Its lists are the values of
    /// its iterations ([`Collection::Iterations`]).
    pub(super) fn plan_function_iterates(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        self.plan_table(t, e, None, true)?;
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (el, scope, fi_ty) = (row.made_from(), row.name_scope, row.component_type);
        let Body::Repeat { template: sub } = self.rd.own_row(t, e).body else {
            unreachable!("a functionIterates has a body template")
        };
        // No `numIterates`: an error at the tag, and no iterates (its
        // default 0). One below 0, written, an error at it, and none
        // either; the clamp makes it 0 (#4299).
        match d.attr(el, "numIterates") {
            None => self.ar.error_at(
                el,
                &Error::IteratesCannot {
                    message: "<functionIterates> needs `numIterates`, how many iterates it makes: it has none"
                        .into(),
                    args: vec![("reason", "noCount".into())],
                },
            ),
            Some(a) => {
                if let Some(text) = self.rd.attr_text(a)
                    && text.trim().parse::<f64>().is_ok_and(|v| v < 0.0)
                {
                    self.ar.error_at(
                        el,
                        &Error::BadNumber {
                            attr: d.attr_name(a).to_string(),
                            text: text.trim().to_string(),
                        },
                    );
                }
            }
        }
        self.say_reader_decides(t, scope, el);
        // No `function`: an error at the tag, and no iterates (#4299).
        if d.attr(el, "function").is_none() {
            self.ar.error_at(
                el,
                &Error::IteratesCannot {
                    message: "<functionIterates> needs `function`, the function it iterates: it has no iterates"
                        .into(),
                    args: vec![("reason", "noFunction".into())],
                },
            );
            // Its initial value is read all the same, so it is no
            // attribute nothing reads.
            let _ = self.plan_initial_value(t, scope, el, 1);
            self.plan_blank_iterates(t, e, sub, true);
            return Ok(());
        }
        if d.attr(el, "initialValue").is_none() {
            self.ar.error_at(
                el,
                &Error::IteratesCannot {
                    message: "<functionIterates> needs `initialValue`, the value its function is first applied to: it has no iterates"
                        .into(),
                    args: vec![("reason", "noInitialValue".into())],
                },
            );
            self.plan_blank_iterates(t, e, sub, true);
            return Ok(());
        }
        let fm = self.attr_macro(el, "functionIterates", "function")?;
        let fp = self.rd.plan_ref(&mut self.ar, t, scope, fm)?;
        self.rd.referent_type(
            &self.ar,
            self.boxes.visible(&self.tables),
            &mut self.planned.reads,
            t,
            e,
            fp,
        )?;
        let (ft, fe) = self
            .rd
            .read_target(&self.ar, t, fp)
            .filter(|&(ft, fe)| {
                let ty = self.rd.referent_row(ft, fe).component_type;
                crate::components::FUNCTION_PROPS
                    .iter()
                    .all(|name| ty.prop_index(name).is_some())
            })
            .ok_or_else(|| {
                Error::Unsupported("<functionIterates function> must name a <function>".into())
            })?;
        if let Some((inputs, outputs)) = self.evaluated_iterates(t, scope, el, ft, fe)? {
            if inputs.max(outputs) > MAX_TUPLE {
                return Err(Error::Unsupported(format!(
                    "iterating a function of {inputs} variables with {outputs} values (at most {MAX_TUPLE})"
                )));
            }
            if self.iterates_mismatch(t, e, sub, inputs, outputs)? {
                return Ok(());
            }
            return self.plan_evaluated_iterates(t, e, sub, fp, inputs);
        }
        let fnode = self.rd.referent_row(ft, fe).node;
        let vars = self.function_variables(fnode);
        let nodes: Vec<NodeId> = d.children(fnode).to_vec();
        let (toks, src) = self.rd.math_tokens(&mut self.ar, sub, ROOT_SCOPE, &nodes)?;
        let n = match expr::vector_entries(&toks) {
            Some(entries) if entries.len() > 1 => entries.len(),
            _ => 1,
        };
        if n > MAX_TUPLE || vars.len() > MAX_TUPLE {
            return Err(Error::Unsupported(format!(
                "iterating a function of {} variables with {} values (at most {MAX_TUPLE})",
                vars.len(),
                n
            )));
        }
        if self.iterates_mismatch(t, e, sub, vars.len(), n)? {
            return Ok(());
        }
        // The initial value's entries, in its table.
        let firsts = self.plan_initial_value(t, scope, el, n)?;
        let ports = function_iterates::Props::PORTS;
        let entry_ports = [
            ports.initialEntry1,
            ports.initialEntry2,
            ports.initialEntry3,
            ports.initialEntry4,
            ports.initialEntry5,
            ports.initialEntry6,
            ports.initialEntry7,
            ports.initialEntry8,
        ];
        let initial = if n == 1 {
            Source::computed(
                OpSpec::Sym(SymKind::NumberAsMath {
                    writes: false,
                    symbolic: false,
                }),
                vec![entry_ports[0]],
            )
        } else {
            Source::computed(
                OpSpec::Sym(SymKind::Tuple {
                    n: crate::limits::byte(n),
                    kinds: 0,
                }),
                entry_ports[..n].to_vec(),
            )
        };
        {
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            let mut firsts = firsts.into_iter();
            for port in entry_ports {
                // An entry is a number (its type), which the iterates are
                // too: one that may hold an expression (a blank entry, a
                // coordinate of a math, `x + 1`) is the number it
                // evaluates to, read through a hidden port. Held as the
                // expression, the item of iteration 1 would read a later
                // iteration's number as an expression's handle.
                props[port.index()] = match firsts.next() {
                    Some(source @ Source::Leaf(Leaf::Const(_) | Leaf::Given(_, _))) => source,
                    Some(source) => {
                        let held = Port::table(props.len());
                        props.push(source);
                        Source::value_of(held, held)
                    }
                    None => Source::constant(f64::NAN),
                };
            }
            props[ports.numDimensions.index()] = Source::constant(n as f64);
        }
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        props[ports.initialValue.index()] = initial;
        props[ports.iterates.index()] = Source::aggregate(Aggregate {
            op: AggOp::Values { first: None },
            over: Collection::Iterations,
        });
        props[ports.allIteratesWithInitial.index()] = Source::aggregate(Aggregate {
            op: AggOp::Values {
                first: Some(crate::limits::byte(ports.initialValue.index())),
            },
            over: Collection::Iterations,
        });
        // Variable j is entry j of the initial value in iteration 1, else
        // of the previous iterate: `$fi[k-1]`'s item, whose entries are
        // `x1`, `x2`, ... in its table.
        let first_entry = Role::Item
            .ty()
            .prop_index("x1")
            .expect("an item's first entry");
        let initial_refs: Vec<RefId> = (0..n)
            .map(|j| {
                self.ar.push_ref(RefPlan {
                    then: None,
                    hops: 1,
                    steps: vec![Step::Elem(e)],
                    prop: Some(RefProp::of(
                        fi_ty,
                        PropSel::At(PropAt::Position(entry_ports[j].index())),
                    )),
                    entries: Vec::new(),
                    display: RefDisplay::Spelled(format!("(initial value).{}", vars[j]).into()),
                    node: NodeId::NONE,
                })
            })
            .collect();
        let prev: Vec<RefId> = (0..n)
            .map(|j| {
                let plan = RefPlan {
                    then: None,
                    hops: 1,
                    steps: vec![
                        Step::Elem(e),
                        Step::Iter(IndexPlan {
                            terms: vec![IndexTerm::Iter(0), IndexTerm::Const(-1)],
                        }),
                        Step::Elem(ElemId::new(0)),
                    ],
                    prop: Some(item_ref_prop(first_entry + j)),
                    entries: Vec::new(),
                    display: RefDisplay::Spelled(format!("(previous iterate).{}", vars[j]).into()),
                    node: NodeId::NONE,
                };
                self.ar.push_ref(plan)
            })
            .collect();
        let mut entries = Vec::with_capacity(n);
        let firsts = self.iterate_exprs(&toks, &vars, &initial_refs, src)?;
        let rests = self.iterate_exprs(&toks, &vars, &prev, src)?;
        for (first, rest) in firsts.into_iter().zip(rests) {
            entries.push(Source::Specialize(
                ScopePred::FirstIteration,
                Box::new(Source::math(first)),
                Box::new(Source::math(rest)),
            ));
        }
        self.tables[sub.index()].plans[0].props = prop::tuple::props_of(entries);
        Ok(())
    }

    /// Whether math tokens `toks`, planned from template `t`, read a math,
    /// which may hold a symbol.
    fn reads_a_math(&self, t: TemplateId, toks: &[Token]) -> bool {
        toks.iter().any(|tok| {
            matches!(tok, Token::Cell(p)
                if self.rd.ref_value_kind(&self.ar, t, *p) == Some(ValueKind::Math))
        })
    }

    /// Whether reference `p` of template `t` names a `<functionIterates>`
    /// whole.
    fn names_iterates_whole(&self, t: TemplateId, p: RefId) -> bool {
        self.ar.refs[p.index()].entries.is_empty()
            && (self.rd.read_target(&self.ar, t, p)).is_some_and(|(rt, x)| {
                self.rd.referent_row(rt, x).component_type.def().machinery
                    == Some(Machinery::FunctionIterates)
            })
    }

    /// Whether the function of `<functionIterates>` `e` of template `t`,
    /// of `inputs` inputs and `outputs` outputs, can't be iterated: it must
    /// have as many of each, and an initial value written with as many
    /// entries. Else an error at `function`, and each iterate, in body
    /// `sub`, a blank (#4299).
    fn iterates_mismatch(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        inputs: usize,
        outputs: usize,
    ) -> Result<bool> {
        let row = self.rd.own_row(t, e);
        let (el, scope) = (row.made_from(), row.name_scope);
        // Only the values say how many of each there are.
        if inputs == 0 {
            return Ok(false);
        }
        let written = self.written_initial_entries(t, scope, el)?;
        let why = if inputs != outputs {
            Error::IteratesSizes { inputs, outputs }
        } else if let Some(m) = written.filter(|&m| m != outputs) {
            Error::IteratesCannot {
                message: format!(
                    "the function has {inputs} inputs, and the initial value {m} entries: each iterate is a blank"
                ),
                args: vec![
                    ("reason", "initialValue".into()),
                    ("expected", inputs.to_string()),
                    ("found", m.to_string()),
                ],
            }
        } else {
            return Ok(false);
        };
        self.ar.error_at(
            el,
            &Error::AtAttr {
                attr: "function".into(),
                error: Box::new(why),
            },
        );
        self.plan_blank_iterates(t, e, sub, false);
        Ok(true)
    }

    /// How many inputs and outputs the function of `<functionIterates>`
    /// node `el` of template `t` has, element `fe` of `ft`, when it is not
    /// one whose formula can be computed as numbers in place: one with a
    /// domain, with no formula or a free symbol in it, of another function
    /// or an extend of one, or one that, or whose initial value, holds a
    /// symbol or reads a math, which may, or is no decimal but what math
    /// keeps (`1/3`, `sqrt(2)`). None for a plain one; 0 and 0 where only
    /// values say (variables from a list input, and a formula from a math,
    /// #4404).
    fn evaluated_iterates(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        el: NodeId,
        mut ft: TemplateId,
        mut fe: ElemId,
    ) -> Result<Option<(usize, usize)>> {
        let d = self.rd.dast;
        let mut plain = true;
        // Whether the initial value or the formula holds a free symbol.
        let mut symbolic = false;
        // The function its formula is written in.
        for _ in 0..MAX_FUNCTIONS_THROUGH {
            // In a copied container, what its original there writes.
            if let Some((original, _)) = self.clones.origin(ft, fe) {
                plain = false;
                (ft, fe) = original;
            }
            let row = self.rd.referent_row(ft, fe);
            if !row.component_type.plays(Role::Function)
                || !row.planned_as.plays(Role::Function)
                || row.node == NodeId::NONE
            {
                return Ok(Some((1, 1)));
            }
            let node = row.node;
            if ["through", "minima", "maxima", "extrema"]
                .iter()
                .any(|a| d.attr_peek(node, a).is_some())
            {
                return Ok(Some((1, 1)));
            }
            plain &= d.attr_peek(node, "domain").is_none();
            let of = match row.extend {
                Some(q) => Some(q),
                None => {
                    let nodes: Vec<NodeId> = d.children(node).to_vec();
                    match self.rd.math_tokens(&mut self.ar, ft, fe, &nodes) {
                        Ok((toks, _)) => match toks[..] {
                            [Token::Cell(q)] => Some(q),
                            _ => None,
                        },
                        Err(_) => None,
                    }
                }
            };
            let next = of
                .and_then(|q| self.rd.read_target(&self.ar, ft, q))
                .filter(|&(qt, qe)| {
                    let ty = self.rd.referent_row(qt, qe).component_type;
                    crate::components::FUNCTION_PROPS
                        .iter()
                        .all(|name| ty.prop_index(name).is_some())
                });
            let Some(next) = next else { break };
            plain = false;
            (ft, fe) = next;
        }
        // An initial value with a symbol in it, which the iterates hold.
        if let Some(a) = d.attr_peek(el, "initialValue")
            && self.rd.single_macro(a).is_none()
        {
            let nodes: Vec<NodeId> = d.attr_children(a).to_vec();
            let (toks, src) = self.rd.math_tokens(&mut self.ar, t, scope, &nodes)?;
            let id = self.rd.parse_tokens(&mut self.ar, &toks, src)?;
            symbolic = !self.ar.arena.is_numeric(id);
            plain &= !symbolic && expr::is_decimal_polynomial(&toks, &[]);
            plain &= !self.reads_a_math(t, &toks);
        } else if let Some(m) = d
            .attr_peek(el, "initialValue")
            .and_then(|a| self.rd.single_macro(a))
        {
            let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            plain &= !self.reads_a_math(t, &[Token::Cell(p)]);
            symbolic = self.names_a_symbol(t, p)?;
        }
        // Its formula, a free symbol of which the iterates hold too.
        let node = self.rd.referent_row(ft, fe).node;
        // Whether how many there are only a value says too (a list input).
        let mut open = false;
        let mut vars = match self.referenced_variables(ft, fe, node)? {
            // Which symbol each is, only a value says: an evaluation binds it.
            Some((vars, live)) => {
                (plain, open) = (false, live);
                vars
            }
            None => self.function_variables(node),
        };
        let nodes: Vec<NodeId> = d.children(node).to_vec();
        let (toks, src) = self.rd.math_tokens(&mut self.ar, ft, fe, &nodes)?;
        plain &= !self.reads_a_math(ft, &toks);
        let parts = match expr::vector_entries(&toks) {
            Some(entries) if entries.len() > 1 => entries,
            _ => vec![toks],
        };
        // Only as many as the formula has entries can be iterated: with
        // another number an evaluation is a blank.
        // A formula that is a math's value has as many as that, which has
        // to be as many as there are variables.
        let held = matches!(parts[..], [ref part] if matches!(part[..], [Token::Cell(_)])
            && self.reads_a_math(ft, part));
        if held && (open || vars.len() > 1) {
            let n = if open { 0 } else { vars.len() };
            return Ok(Some((n, n)));
        }
        if open {
            vars.extend((vars.len()..parts.len()).map(nameless));
        }
        // An iterate of a linear function is a linear one of the first.
        let mut linear = true;
        let mut sizes = Vec::with_capacity(parts.len());
        for part in &parts {
            let id = self.rd.parse_tokens(&mut self.ar, part, src)?;
            let mut syms = Vec::new();
            self.ar.arena.symbols(id, &mut syms);
            syms.retain(|s| !vars.iter().any(|v| v[..] == s[..]));
            plain &= syms.is_empty() && expr::is_decimal_polynomial(part, &vars);
            linear &= self.ar.arena.is_linear(id, &vars);
            symbolic |= syms.iter().any(|s| expr::named_constant(s).is_none());
            let mut uses = vec![0; vars.len()];
            let size = self.ar.arena.size(id, &vars, &mut uses);
            sizes.push((size, uses, id));
        }
        if symbolic && !linear && sizes.len() == vars.len() {
            self.say_iterates_grow(el, &sizes, &vars);
        }
        Ok((!plain).then_some((vars.len(), parts.len())))
    }

    /// Whether reference `p`, read from template `t`, names a math
    /// written with a free symbol.
    fn names_a_symbol(&mut self, t: TemplateId, p: RefId) -> Result<bool> {
        if self.rd.ref_value_kind(&self.ar, t, p) != Some(ValueKind::Math) {
            return Ok(false);
        }
        let Some((mt, me)) = self.rd.read_target(&self.ar, t, p) else {
            return Ok(false);
        };
        let row = self.rd.referent_row(mt, me);
        if row.node == NodeId::NONE {
            return Ok(false);
        }
        let nodes: Vec<NodeId> = self.rd.dast.children(row.node).to_vec();
        let (toks, src) = self.rd.math_tokens(&mut self.ar, mt, me, &nodes)?;
        // What is no math says so where it is written.
        let Ok(id) = self.rd.parse_tokens(&mut self.ar, &toks, src) else {
            return Ok(false);
        };
        let mut syms = Vec::new();
        self.ar.arena.symbols(id, &mut syms);
        Ok(syms.iter().any(|s| expr::named_constant(s).is_none()))
    }

    /// The infos at load of `<functionIterates>` node `el`, in the scope
    /// of `scope` of template `t`, where what a reader enters decides
    /// (DIAGNOSTICS-2.9, #5180): at `numIterates` read from an input,
    /// which may be below 0 or no number, when there are none; at
    /// `function` where its function or its initial value is, whose sizes
    /// may then disagree, when the iterates are blank.
    fn say_reader_decides(&mut self, t: TemplateId, scope: ElemId, el: NodeId) {
        let d = self.rd.dast;
        let reads = |name: &str| {
            d.attr(el, name)
                .is_some_and(|a| self.rd.reads_an_input(t, scope, d.attr_children(a)))
        };
        // A function's sizes are fixed when it loads, whatever a reader
        // enters into its formula; an initial value a reader enters can
        // be of any size (functionIterates.md, saving.md).
        let (count, initial) = (reads("numIterates"), reads("initialValue"));
        if count {
            let mut said = Diagnostic::info(
                "cells-setting-default",
                Some(el),
                "`numIterates` is read from what a reader enters: while that is below 0 or no number, there are no iterates".into(),
            );
            said.args = texts(crate::diagnostics::setting_default(
                "numIterates",
                Some("0".into()),
            ));
            said.attribute = Some("numIterates".into());
            self.ar.report(said);
        }
        if initial {
            let mut said = Diagnostic::info(
                "cells-iterates-cannot",
                Some(el),
                "the initial value is read from what a reader enters: while its entries and the function's inputs and outputs don't agree in number, the iterates are blank".into(),
            );
            said.args = texts(vec![("reason", "readerSizes".into())]);
            said.attribute = Some("function".into());
            self.ar.report(said);
        }
    }

    /// An info at the `numIterates` of `<functionIterates>` node `el`, the
    /// iterates of which hold a symbol, where the last would be too large
    /// an expression (`MAX_INPUT_NODES`, `MAX_INPUT_DEPTH`), which leaves
    /// a blank: the function's entries, expressions in `vars`, have
    /// `sizes` nodes, and use each variable so many times. Said at load, as
    /// every diagnostic is (ADR 0013), so for a count written as a number.
    fn say_iterates_grow(
        &mut self,
        el: NodeId,
        sizes: &[(usize, Vec<usize>, ExprId)],
        vars: &[String],
    ) {
        let d = self.rd.dast;
        let count = d
            .attr_peek(el, "numIterates")
            .and_then(|a| self.rd.attr_text(a))
            .and_then(|text| text.trim().parse::<f64>().ok());
        let Some(count) = count.filter(|&n| n >= 1.0) else {
            return;
        };
        // Each entry of the next iterate has the one before in place of
        // each use of a variable.
        let mut at = vec![1usize; sizes.len()];
        let mut deep = vec![1usize; sizes.len()];
        for k in 1..=(count.min(1e6) as usize) {
            let next: Vec<usize> = sizes
                .iter()
                .map(|(size, uses, _)| {
                    let put_in = uses.iter().zip(&at).map(|(&n, &s)| n.saturating_mul(s));
                    put_in.fold(*size, usize::saturating_add)
                })
                .collect();
            let deeper: Vec<usize> = sizes
                .iter()
                .map(|&(_, _, id)| self.ar.arena.depth_with(id, vars, &deep))
                .collect();
            // No longer nor deeper than before: they don't grow.
            if next == at && deeper == deep {
                return;
            }
            (at, deep) = (next, deeper);
            if at.iter().any(|&s| s > MAX_INPUT_NODES) || deep.iter().any(|&h| h > MAX_INPUT_DEPTH)
            {
                let mut said = Diagnostic::info(
                    LIMIT,
                    Some(el),
                    format!(
                        "the iterates hold a symbol and grow longer each time: from about iterate {k} on they are too long to compute, and show blanks"
                    ),
                );
                said.args = texts(limit_args(self.rd.dast.str(el), Some(k)));
                said.attribute = Some("numIterates".into());
                self.ar.report(said);
                return;
            }
        }
    }

    /// `<functionIterates>` `e` of template `t`, its body `sub`, whose
    /// iterates of `n` entries are its function's evaluations, each at the
    /// one before, as an `<evaluate>` of it computes one (ADR 0081): a
    /// blank outside its domain, which the next holds, and symbolic as
    /// the function is.
    fn plan_evaluated_iterates(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        fp: RefId,
        n: usize,
    ) -> Result<()> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (el, fi_ty, scope) = (row.made_from(), row.component_type, row.name_scope);
        let entry = || OpSpec::Sym(SymKind::Entry);
        // The initial value, one math, and its entries' numbers.
        let a = d
            .attr(el, "initialValue")
            .ok_or_else(|| Error::Unsupported("<functionIterates> needs initialValue".into()))?;
        let nodes: Vec<NodeId> = d.attr_children(a).to_vec();
        let (toks, src) = self.rd.math_tokens(&mut self.ar, t, scope, &nodes)?;
        let id = self.rd.parse_tokens(&mut self.ar, &toks, src)?;
        self.ar
            .sym_text
            .insert(id, SymText::Spelled(crate::compile::read::spelled(&toks)));
        let ports = function_iterates::Props::PORTS;
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        props[ports.initialValue.index()] = Source::sym_expr(id, crate::program::Post::None);
        for (j, port) in [
            ports.initialEntry1,
            ports.initialEntry2,
            ports.initialEntry3,
            ports.initialEntry4,
            ports.initialEntry5,
            ports.initialEntry6,
            ports.initialEntry7,
            ports.initialEntry8,
        ]
        .into_iter()
        .enumerate()
        {
            props[port.index()] = if n > 0 && j >= n {
                Source::constant(f64::NAN)
            } else {
                let mut held = ports.initialValue;
                if n != 1 {
                    let k = Port::table(props.len());
                    props.push(Source::constant((j + 1) as f64));
                    held = Port::table(props.len());
                    props.push(Source::computed(entry(), vec![ports.initialValue, k]));
                }
                Source::value_of(held, held)
            };
        }
        props[ports.numDimensions.index()] = match n {
            0 => Source::computed(OpSpec::Sym(SymKind::CoordCount), vec![ports.initialValue]),
            _ => Source::constant(n as f64),
        };
        props[ports.iterates.index()] = Source::aggregate(Aggregate {
            op: AggOp::Values { first: None },
            over: Collection::Iterations,
        });
        props[ports.allIteratesWithInitial.index()] = Source::aggregate(Aggregate {
            op: AggOp::Values {
                first: Some(crate::limits::byte(ports.initialValue.index())),
            },
            over: Collection::Iterations,
        });
        // The value before: the initial one, else the last iterate's.
        let value_at = Role::Item
            .ty()
            .prop_index("value")
            .expect("an item's value");
        let initial = self.ar.push_ref(RefPlan {
            then: None,
            hops: 1,
            steps: vec![Step::Elem(e)],
            prop: Some(RefProp::of(
                fi_ty,
                PropSel::At(PropAt::Position(ports.initialValue.index())),
            )),
            entries: Vec::new(),
            display: RefDisplay::Spelled("(initial value)".into()),
            node: NodeId::NONE,
        });
        let prev = self.ar.push_ref(RefPlan {
            then: None,
            hops: 1,
            steps: vec![
                Step::Elem(e),
                Step::Iter(IndexPlan {
                    terms: vec![IndexTerm::Iter(0), IndexTerm::Const(-1)],
                }),
                Step::Elem(ElemId::new(0)),
            ],
            prop: Some(item_ref_prop(value_at)),
            entries: Vec::new(),
            display: RefDisplay::Spelled("(previous iterate)".into()),
            node: NodeId::NONE,
        });
        // The function's props, as read from an iteration.
        let base = self.ar.refs[fp.index()].clone();
        let (rt, re) = self
            .rd
            .read_target(&self.ar, t, fp)
            .expect("the function was found");
        let ty = self.rd.referent_row(rt, re).component_type;
        let shown = display_of(d, &base);
        let mut wiring = ElemWiring::of(Role::Item.ty());
        let mut of = |wiring: &mut ElemWiring, name: &str| -> Option<Port> {
            let mut plan = base.clone();
            plan.prop = Some(RefProp::of(ty, ty.resolve_prop(name)?));
            plan.hops += 1;
            plan.display = RefDisplay::Spelled(format!("{shown}.{name}").into());
            Some(wiring.hidden(Source::reference(self.ar.push_ref(plan))))
        };
        let [variable, lo, hi, lo_closed, hi_closed] = crate::components::FUNCTION_PROPS
            .map(|name| of(&mut wiring, name).expect("a function's prop"));
        let expr = of(&mut wiring, "expr")
            .or_else(|| of(&mut wiring, "functionExpr"))
            .ok_or_else(|| Error::Unsupported("iterating a function of no formula".into()))?;
        let eval = of(&mut wiring, "evalExpr").unwrap_or(expr);
        let variables = of(&mut wiring, "variablesExpr").unwrap_or(variable);
        let domains = of(&mut wiring, "domainsExpr");
        let post = of(&mut wiring, "substitutePost");
        // Symbolic as the function is, or as it is forced to be, as an
        // `<evaluate>` of it (functionIterates.symbolic).
        let forced = match ["forceNumeric", "forceSymbolic"].map(|a| self.rd.attr_flag(el, a)) {
            [true, _] => Some(0.0),
            [false, true] => Some(1.0),
            _ => None,
        };
        let symbolic = match forced {
            Some(v) => Some(wiring.hidden(Source::constant(v))),
            None => of(&mut wiring, "symbolic"),
        };
        let kind = match forced {
            Some(v) => (v != 0.0).then_some(expr),
            None => of(&mut wiring, "symbolicExpr"),
        };
        let constant = |wiring: &mut ElemWiring, v: f64| wiring.hidden(Source::constant(v));
        let input = wiring.hidden(Source::Specialize(
            ScopePred::FirstIteration,
            Box::new(Source::reference(initial)),
            Box::new(Source::reference(prev)),
        ));
        let mut at = vec![
            symbolic.unwrap_or_else(|| constant(&mut wiring, 1.0)),
            post.unwrap_or_else(|| constant(&mut wiring, 1.0)),
            lo,
            hi,
            lo_closed,
            hi_closed,
            domains.unwrap_or_else(|| wiring.hidden(Source::absent())),
            expr,
            variables,
            eval,
        ];
        at.push(input);
        // One of several entries is one instruction, whose outputs are the
        // tuple and its entries: a long run of them stays small.
        let step = OpSpec::Sym(if n == 1 {
            SymKind::SubstituteFunction { k: 1, lists: 0 }
        } else {
            SymKind::IterateFunction {
                n: crate::limits::byte(n),
            }
        });
        let outputs = step.n_out();
        let substituted = wiring.hidden(Source::computed(step, at));
        let mut entries = Vec::with_capacity(n);
        let value = if n == 1 {
            let number = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::Evaluate),
                vec![input],
            ));
            let mut f = vec![number, lo, hi, lo_closed, hi_closed, eval, variable];
            for v in [f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0] {
                f.push(constant(&mut wiring, v));
            }
            // A blank where the function isn't defined (VALUES-1.2), NaN where a
            // symbol is left in it (evaluate.symbolic, #5841).
            let numeric = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::EvalIterate), f));
            let as_math = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::NumberAsMath {
                    writes: false,
                    symbolic: false,
                }),
                vec![numeric],
            ));
            match kind {
                Some(kind) => {
                    let none = wiring.hidden(Source::absent());
                    let held = wiring.hidden(Source::held_by(kind, substituted, none));
                    entries.push(Source::value_of(held, numeric));
                    Source::held_by(kind, substituted, as_math)
                }
                None => {
                    entries.push(Source::own(numeric));
                    Source::own(as_math)
                }
            }
        } else if n == 0 {
            entries.push(Source::value_of(substituted, substituted));
            Source::own(substituted)
        } else {
            for x in wiring.outputs(substituted, outputs).split_off(1) {
                entries.push(Source::value_of(x, x));
            }
            Source::own(substituted)
        };
        self.tables[sub.index()].plans[0].props = prop::tuple::props_with(wiring, entries, value);
        Ok(())
    }

    /// Repeat `e` of template `t` (body `sub`) whose `for` names nothing:
    /// no iterations; its item a blank, of its kind where it has one,
    /// else a tuple of a blank.
    pub(super) fn plan_repeat_of_nothing(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Some((sub, _)) = self.rd.body_rows(t, e) else {
            return Err(Error::Unsupported(format!(
                "a copy of a <{}> whose body could not be built",
                self.rd.own_row(t, e).component_type.tag()
            )));
        };
        // Read, so a written `type` is not refused as unread.
        let el = self.rd.own_row(t, e).attr_node(self.rd.dast, "type");
        self.rd.dast.attr(el, "type");
        if let Ok(kind) = self.item_kind(t, e) {
            return self.plan_repeat_over_pieces(t, e, kind, Vec::new(), false, false);
        }
        self.plan_repeat_over_pieces(t, e, EntryKind::Number, Vec::new(), false, false)?;
        let blank = Source::constant(crate::program::MISSING);
        self.tables[sub.index()].plans[0].props = prop::tuple::props_of(vec![blank]);
        Ok(())
    }

    /// `<functionIterates>` `e` of template `t` with blank iterates, its
    /// body `sub`: none at all with `none` (its count 0), else as many as
    /// its count, each a blank (#4299).
    fn plan_blank_iterates(&mut self, t: TemplateId, e: ElemId, sub: TemplateId, none: bool) {
        let ports = function_iterates::Props::PORTS;
        let blank = Source::constant(crate::program::MISSING);
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        for port in [
            ports.initialEntry1,
            ports.initialEntry2,
            ports.initialEntry3,
            ports.initialEntry4,
            ports.initialEntry5,
            ports.initialEntry6,
            ports.initialEntry7,
            ports.initialEntry8,
        ] {
            props[port.index()] = blank.clone();
        }
        props[ports.numDimensions.index()] = Source::constant(1.0);
        props[ports.initialValue.index()] = Source::computed(
            OpSpec::Sym(SymKind::NumberAsMath {
                writes: false,
                symbolic: false,
            }),
            vec![ports.initialEntry1],
        );
        if none {
            props[ports.count.index()] = Source::constant(0.0);
        }
        props[ports.iterates.index()] = Source::aggregate(Aggregate {
            op: AggOp::Values { first: None },
            over: Collection::Iterations,
        });
        props[ports.allIteratesWithInitial.index()] = Source::aggregate(Aggregate {
            op: AggOp::Values {
                first: Some(crate::limits::byte(ports.initialValue.index())),
            },
            over: Collection::Iterations,
        });
        self.tables[sub.index()].plans[0].props = prop::tuple::props_of(vec![blank]);
    }

    /// How many entries a `<functionIterates>`' `initialValue` is written
    /// with, when it is math text (`1`, `(1, 2)`); None for a reference,
    /// whose size the run may decide.
    fn written_initial_entries(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        el: NodeId,
    ) -> Result<Option<usize>> {
        let d = self.rd.dast;
        let Some(a) = d.attr(el, "initialValue") else {
            return Ok(None);
        };
        if self.rd.single_macro(a).is_some() {
            return Ok(None);
        }
        let nodes: Vec<NodeId> = d.attr_children(a).to_vec();
        let (toks, _) = self.rd.math_tokens(&mut self.ar, t, scope, &nodes)?;
        Ok(Some(match expr::vector_entries(&toks) {
            Some(entries) if entries.len() > 1 => entries.len(),
            _ => 1,
        }))
    }

    /// The entries of `f`'s text `toks`, each variable replaced by the
    /// cell `cells` holds at its position, parsed: numeric, or refused.
    fn iterate_exprs(
        &mut self,
        toks: &[Token],
        vars: &[String],
        cells: &[RefId],
        src: MathSrc,
    ) -> Result<Vec<ExprId>> {
        let mut toks = toks.to_vec();
        for tok in &mut toks {
            if let Token::Ident(s) = tok
                && let Some(j) = vars.iter().position(|v| v == s)
            {
                *tok = Token::Cell(cells[j]);
            }
        }
        let parts = match expr::vector_entries(&toks) {
            Some(entries) if entries.len() > 1 => entries,
            _ => vec![toks.clone()],
        };
        let mut exprs = Vec::with_capacity(parts.len());
        for part in &parts {
            let id = self.rd.parse_tokens(&mut self.ar, part, src)?;
            let mut syms = Vec::new();
            self.ar.arena.symbols(id, &mut syms);
            if !syms.is_empty() {
                return Err(Error::BadMath {
                    text: src.text(self.rd.dast),
                    reason: format!(
                        "an iterated function must be numeric; '{}' is not a variable",
                        syms[0]
                    ),
                });
            }
            exprs.push(id);
        }
        Ok(exprs)
    }

    /// The `n` entries of a `<functionIterates>`' `initialValue`, planned
    /// from its body: a reference (`$x0`, a number, point or tuple) or math
    /// text (`0.5`, `(1, $a, 0)`). Written numbers are constants, not state.
    fn plan_initial_value(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        el: NodeId,
        n: usize,
    ) -> Result<Vec<Source>> {
        let d = self.rd.dast;
        let a = d
            .attr(el, "initialValue")
            .ok_or_else(|| Error::Unsupported("<functionIterates> needs initialValue".into()))?;
        if let Some(m) = self.rd.single_macro(a) {
            let init = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            return Ok(if n == 1 {
                vec![Source::reference(init)]
            } else {
                (0..n).map(|j| Source::coord(init, j)).collect()
            });
        }
        let nodes: Vec<NodeId> = d.attr_children(a).to_vec();
        let (toks, src) = self.rd.math_tokens(&mut self.ar, t, scope, &nodes)?;
        let parts = match expr::vector_entries(&toks) {
            Some(entries) if n > 1 => entries,
            _ => vec![toks.clone()],
        };
        if parts.len() != n {
            return Err(Error::BadMath {
                text: src.text(self.rd.dast),
                reason: format!("expected an initial value of {n} entries"),
            });
        }
        parts
            .iter()
            .map(|part| {
                let id = self.rd.parse_tokens(&mut self.ar, part, src)?;
                Ok(match self.rd.plan_from_expr(&self.ar, id) {
                    Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
                    other => other,
                })
            })
            .collect()
    }

    /// A `<function>`'s `variables`, split at spaces and commas; `x` when
    /// absent.
    pub(super) fn function_variables(&self, fnode: NodeId) -> Vec<String> {
        crate::compile::ir::expr::function_variables(
            self.rd
                .dast
                .attr(fnode, "variables")
                .and_then(|a| self.rd.attr_text(a)),
        )
    }

    /// The variables of `<function>` node `fnode` when references give some
    /// of them (`variables="$x $y"`, `variables="$vars"`, #4404), read from
    /// template `t` in `scope`: each reference one, or as many as the list
    /// it names has, by names no formula writes; and whether one names a
    /// list whose length only the run knows. None when all are written.
    fn referenced_variables(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        fnode: NodeId,
    ) -> Result<Option<(Vec<String>, bool)>> {
        let d = self.rd.dast;
        let Some(a) = d.attr_peek(fnode, "variables") else {
            return Ok(None);
        };
        let pieces = d.attr_children(a);
        if !pieces.iter().any(|&c| d.kind(c) != NodeKind::Text) {
            return Ok(None);
        }
        let mut vars = Vec::new();
        let mut open = false;
        for &c in pieces {
            if d.kind(c) == NodeKind::Text {
                let names = d.str(c).split(|c: char| c.is_whitespace() || c == ',');
                vars.extend(names.filter(|v| !v.is_empty()).map(str::to_string));
                continue;
            }
            let mut n = 1;
            if d.kind(c) == NodeKind::Macro {
                let p = self.rd.plan_ref(&mut self.ar, t, scope, c)?;
                if let Some(entries) = self.static_entries(t, p) {
                    n = entries;
                } else if self.rd.names_a_list_value(&self.ar, t, p) {
                    (n, open) = (0, true);
                }
            }
            vars.extend((vars.len()..vars.len() + n).map(nameless));
        }
        Ok(Some((vars, open)))
    }

    /// Repeat `e` of template `t` over the picks of select `cid`, which
    /// reference `p` names whole: the item a bare copy of the component
    /// pick `i` holds (REPEATS-2.1).
    pub(super) fn plan_repeat_of_picks(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        cid: ChoiceId,
    ) -> Result<()> {
        let Some((sub, body)) = self.rd.body_rows(t, e) else {
            return Err(Error::Unsupported(format!(
                "a copy of a <{}> whose body could not be built",
                self.rd.own_row(t, e).component_type.tag()
            )));
        };
        crate::compile::read::record_read(&mut self.planned.reads, t, e, p);
        // As many as it picks: a literal, or its `numItems`.
        let count = match self.rd.choice(cid).num_to_select {
            Some(n) => Source::constant(f64::from(n)),
            None => {
                let ty = crate::components::ComponentType::from_tag("select");
                let mut counted = self.ar.refs[p.index()].clone();
                counted.prop =
                    ty.and_then(|ty| Some(RefProp::of(ty, ty.resolve_prop("numItems")?)));
                Source::reference(self.ar.push_ref(counted))
            }
        };
        let item = self.has_item(t, e).then(|| body[0].component_type);
        let types = self.rd.option_types(cid);
        if item.is_some_and(|it| types.iter().any(|&ty| ty != Some(it))) {
            return Err(Error::Unsupported(
                "<repeat for> over a <select> whose options hold several components".into(),
            ));
        }
        let base = self.ar.refs[p.index()].clone();
        let spelled = display_of(self.rd.dast, &base);
        let mut steps = base.steps.clone();
        steps.push(Step::Item(
            crate::components::Collection::Picks,
            IndexPlan {
                terms: vec![IndexTerm::Iter(0)],
            },
        ));
        self.plan_item_copy(t, e, sub, count, base.hops + 1, steps, &spelled);
        Ok(())
    }

    /// `<repeat for="$fi.iterates">`: `count` aliases the number of
    /// iterates, and the item `$x` of iteration `k` aliases every prop of
    /// the tuple of iteration `k` of the `<functionIterates>`. Over
    /// `allIteratesWithInitial`, one more: the item of iteration 1 is the
    /// initial value, its entries evaluated from it, and of iteration `k`
    /// the `<functionIterates>`' iteration `k - 1`.
    pub(super) fn plan_repeat_for(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let row = self.rd.own_row(t, e).clone();
        let scope = row.name_scope;
        // `for` as written, or as the repeat a copy rebuilds writes it.
        let el = row.attr_node(self.rd.dast, "for");
        // A copy of a repeat whose outline was refused (its error is
        // there) has none: refused too, not planned.
        let Some((sub, body)) = self.rd.body_rows(t, e) else {
            return Err(Error::Unsupported(format!(
                "a copy of a <{}> whose body could not be built",
                row.component_type.tag()
            )));
        };
        // Items that are content: as many as its item has cases, the
        // item planned as the choice it is (ADR 0144).
        if let Some(first) = body.first()
            && let Body::Choice(cid) = first.body
            && self.rd.choice(cid).by_iteration
        {
            self.rd.dast.attr(el, "for");
            let n = self.rd.choice(cid).branches.len();
            let own_type = self.rd.own_row(t, e).component_type;
            let mut wiring = ElemWiring::of(own_type);
            wiring.set_public_sources(prop::repeat_for::Props {
                count: Source::constant(n as f64),
                numItems: Source::own(prop::repeat_for::Props::PORTS.count),
                values: repeat_values(),
                products: repeat_products(),
                hide: self.repeat_hide(t, e),
            });
            self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
            return Ok(());
        }
        // A literal list in `for` (`for="1 2 3"`): an anonymous static
        // list (ADR 0074).
        if let Some(kind) = super::literal_for(&self.rd, &row) {
            // Of maths or numbers, brackets that don't all match leave an
            // entry no valid value: an error at the `for`, and the repeat is
            // made as if it weren't written, making nothing (DIAGNOSTICS-2.8,
            // #5234). Of texts, where such a bracket is text, the parser's
            // info explains the reading.
            if !matches!(
                kind,
                crate::components::EntryKind::Text | crate::components::EntryKind::Boolean
            ) && super::for_brackets_unmatched(self.rd.dast, &row)
            {
                return Err(Error::UnusableParameters {
                    code: "cells-bad-attribute-value",
                    attr: Some("for".into()),
                    message: "the brackets in the `for` of `<repeat>` don't all match, so it gives no values to repeat over: balance the brackets".into(),
                    args: crate::diagnostics::unbalanced("for").to_vec(),
                });
            }
            return self.plan_repeat_for_literal(t, e, kind);
        }
        // Several references (`for="$l $m8 $m7"`): their items, as a
        // literal list's references are (REPEATS-2.1).
        if (self.rd)
            .several_refs_for(&mut self.ar, t, scope, el)
            .is_some()
        {
            // Read, so a written `type` is not refused as unread.
            self.rd.dast.attr(el, "type");
            // Items that each hold several components: as many as there
            // are, read only by the names after the item (CHOICES-1.5).
            if let Some(set) = self.rd.record_set(sub) {
                return self.plan_record_items(t, e, el, sub, set, body);
            }
            // Components of one object type: an item of that type.
            if self.has_item(t, e)
                && body[0]
                    .component_type
                    .typing()
                    .is_some_and(|k| k.kind == crate::components::types::TypeKind::Object)
            {
                return self.plan_object_items(t, e, el, sub, body[0].component_type);
            }
            let kind = self.item_kind(t, e)?;
            return self.plan_repeat_for_literal(t, e, kind);
        }
        // Written empty, it names nothing to repeat over: an error at the
        // tag (DIAGNOSTICS-2.8), as the current core's.
        let d = self.rd.dast;
        if let Some(a) = d.attr(el, "for")
            && (d.attr_is_blank(a) || d.attr_children(a).iter().all(|&n| d.is_bare_true(n)))
        {
            // The error is at the repeat written. One made from it where a
            // conditional's name is read (`$cc.r`) has no tag, and is a
            // reader of it (DIAGNOSTICS-2.4, #5079).
            let row = self.rd.referent_row(t, e);
            return Err(if row.node == NodeId::NONE && row.extend.is_some() {
                Error::BoxedReferent("repeat".into())
            } else {
                Error::EmptyAttribute { attr: "for".into() }
            });
        }
        let m = self.attr_macro(el, "repeat", "for")?;
        if let Some(set) = self.rd.record_set(sub) {
            return self.plan_record_items(t, e, el, sub, set, body);
        }
        // Over a `<sort>` or `<shuffle>` of components (LISTS-2.5) outlining
        // made no cases for: which one an iteration holds is the run's.
        {
            let n = self.ar.refs.len();
            let ordered = self
                .rd
                .plan_ref_naming(&mut self.ar, t, scope, m)
                .ok()
                .filter(|p| self.ar.refs[p.index()].prop.is_none())
                .and_then(|p| self.rd.read_target(&self.ar, t, p))
                .is_some_and(|(rt, x)| {
                    // Of groups, a name after the item is an error at each
                    // reference instead (CHOICES-1.5).
                    let groups = (self.rd.elem_children(rt, x).iter())
                        .any(|&k| self.rd.own_row(rt, k).component_type.plays(Role::Group));
                    self.rd.orders_components(rt, x).is_some()
                        && !(groups && self.names_only_past_item(el))
                });
            self.ar.truncate_refs(n);
            if ordered {
                return Err(Error::Unsupported(
                    "<repeat for> over a <sort> or <shuffle> of components".into(),
                ));
            }
        }
        // Over a `<select>`, its picks: the item is a bare copy of the
        // component pick `i` holds (REPEATS-2.1).
        if let Some((p, cid)) = self.rd.plan_whole_select(&mut self.ar, t, scope, m) {
            return self.plan_repeat_of_picks(t, e, p, cid);
        }
        let fp = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        let fp = self.rd.sequence_of_an_iteration(&mut self.ar, t, fp);
        // A reference that names nothing, or a component in error: no
        // iterations, and no error but the reference's own or its cause's
        // (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5); the item, which nothing
        // reads, a blank of its type. A math or a number in error is one
        // value still, the blank: one iteration (VALUES-1.2, #3311).
        let one_blank = self.ar.refs[fp.index()].prop.is_none()
            && (self.rd.read_target(&self.ar, t, fp)).is_some_and(|(rt, re)| {
                let ty = self.rd.referent_row(rt, re).component_type;
                let kind = crate::components::PropType::Is(ty).value_kind();
                matches!(kind, Some(ValueKind::Math | ValueKind::Number))
            });
        let in_error = self.names_error(t, fp);
        if in_error && !one_blank {
            return self.plan_repeat_of_nothing(t, e);
        }
        // Over a list of components, its items, objects of one type
        // (LISTS-2.5, REPEATS-2.1): as over several references to them.
        if self.has_item(t, e)
            && body[0]
                .component_type
                .typing()
                .is_some_and(|k| k.kind == crate::components::types::TypeKind::Object)
            && let Some(refs) = self.item_refs(t, fp)
        {
            crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
            for &q in &refs {
                crate::compile::read::record_read(&mut self.planned.reads, t, e, q);
            }
            return self.plan_object_refs(t, e, sub, body[0].component_type, refs);
        }
        // One math, a tuple too, number, text or boolean: one item, as a
        // literal list's reference is (REPEATS-2.1). A list input's maths
        // are an item each.
        // So is each response of an answer's record of several (#3706).
        let one_value = self.rd.names_one_value(&self.ar, t, fp);
        // So is each entry of one list by an index (`$r[2]`).
        let indexed_list = self
            .names_indexed_list(t, fp)
            .is_some_and(|ty| !ty.lists_points())
            && self.static_entries(t, fp).is_some();
        // So is each coordinate of a point (`$P.xs`, #2989).
        let coordinates = self.rd.names_parts(&self.ar, fp)
            && (self.static_entries(t, fp).is_some() || self.indexed_dims(t, fp).is_some());
        // So is each of a named sequence of as many values as are written
        // (a slider's `items`).
        let (rp, whole) = {
            let plan = &self.ar.refs[fp.index()];
            (plan.prop, plan.entries.is_empty())
        };
        let sequence = whole
            && rp.is_some_and(|rp| {
                rp.of.item_values() && matches!(rp.sel, PropSel::At(PropAt::Sequence(_)))
            })
            && self.static_entries(t, fp).is_some();
        // So is one entry of a sort or a shuffle (`$so[2]`, #3858).
        if one_value
            || in_error
            || self.rd.one_entry_kind(&self.ar, t, fp).is_some()
            || indexed_list
            || coordinates
            || sequence
            || self.rd.record_responses(&self.ar, t, fp).is_some()
        {
            self.rd.dast.attr(el, "type");
            let kind = self.item_kind(t, e)?;
            return self.plan_repeat_for_literal(t, e, kind);
        }
        // Over a collection each of whose items is a list (REPEATS-2.1: a
        // `for`'s items are found as a `<sort>`'s).
        if let Some(error) = self.list_of_lists(t, fp) {
            return Err(error);
        }
        // Over the list it is an item of: a cycle (NAMES-1.7, #4533).
        if let Some(cycle) = self.reads_its_list(t, e, fp, self.ar.refs[fp.index()].node) {
            return Err(cycle);
        }
        let unsupported = || {
            Error::Unsupported(
                "<repeat for> takes a list, a sequence, a sampler or a <functionIterates>' \
                 allIteratesWithInitial or iterates"
                    .into(),
            )
        };
        // Over `allIteratesWithInitial`, iteration 1 is the initial value
        // and iteration `k` the `<functionIterates>`' iteration `k - 1`.
        let with_initial = match self.ar.refs[fp.index()].prop {
            Some(p) if p.is("allIteratesWithInitial") => true,
            Some(p) if p.is("iterates") => false,
            // Named whole, it is its iterates.
            None if self.names_iterates_whole(t, fp) => false,
            _ => {
                if let Some(planned) = self.plan_repeat_for_group(t, e, fp) {
                    return planned;
                }
                return self
                    .plan_repeat_for_sequence(t, e, sub, fp)
                    .ok_or_else(unsupported);
            }
        };
        let mut base = self.ar.refs[fp.index()].clone();
        base.prop = None;
        let base_id = self.ar.push_ref(base.clone()).index();
        let fi_ty = match self.rd.read_target(&self.ar, t, RefId::from_index(base_id)) {
            Some((ft, fe))
                if self.rd.referent_row(ft, fe).component_type.def().machinery
                    == Some(Machinery::FunctionIterates) =>
            {
                self.rd.referent_row(ft, fe).component_type
            }
            _ => return Err(unsupported()),
        };
        let fi_prop = |name: &str| {
            let mut plan = base.clone();
            plan.prop = Some(RefProp::of(
                fi_ty,
                fi_ty.resolve_prop(name).expect("a functionIterates prop"),
            ));
            plan
        };
        let count = self.ar.push_ref(fi_prop(if with_initial {
            "numItemsWithInitial"
        } else {
            "count"
        }));
        self.tables[t.index()].plans[e.index()].props = prop::repeat_for::Props {
            count: Source::reference(count),
            numItems: Source::own(prop::repeat_for::Props::PORTS.count),
            values: repeat_values(),
            products: repeat_products(),
            hide: self.repeat_hide(t, e),
        }
        .into_vec();
        let has_item = body
            .first()
            .is_some_and(|x| x.node == NodeId::NONE && x.component_type.plays(Role::Item));
        if has_item {
            let offset = if with_initial { -1 } else { 0 };
            let mut steps = base.steps.clone();
            steps.push(Step::Iter(IndexPlan {
                terms: vec![IndexTerm::Iter(0), IndexTerm::Const(offset)],
            }));
            steps.push(Step::Elem(ElemId::new(0)));
            let item_ty = Role::Item.ty();
            let defs = item_ty.prop_defs();
            let mut props: Vec<Source> = (0..defs.len())
                .map(|i| {
                    let prop = item_prop(i);
                    let plan = RefPlan {
                        then: None,
                        hops: base.hops + 1,
                        steps: steps.clone(),
                        prop: Some(item_ref_prop(i)),
                        entries: Vec::new(),
                        display: RefDisplay::Spelled(
                            format!("({}[i]).{prop}", display_of(self.rd.dast, &base)).into(),
                        ),
                        node: NodeId::NONE,
                    };
                    Source::reference(self.ar.push_ref(plan))
                })
                .collect();
            if with_initial {
                // Iteration 1: the initial value, its count and entries the
                // `<functionIterates>`' own.
                let first_entry = item_ty.prop_index("x1").expect("an item's first entry");
                let n_at = item_ty.prop_index("n").expect("an item's count");
                let value_at = item_ty.prop_index("value").expect("an item's value");
                for (i, p) in props.iter_mut().enumerate() {
                    let name = if i == n_at {
                        "numDimensions".to_string()
                    } else if i == value_at {
                        "initialValue".to_string()
                    } else if (first_entry..first_entry + MAX_TUPLE).contains(&i) {
                        format!("initialEntry{}", i - first_entry + 1)
                    } else {
                        continue;
                    };
                    let mut plan = fi_prop(&name);
                    plan.hops += 1;
                    plan.display = RefDisplay::Spelled(
                        format!("{}.{name}", display_of(self.rd.dast, &base)).into(),
                    );
                    let first = Source::reference(self.ar.push_ref(plan));
                    let rest = std::mem::replace(p, Source::absent());
                    *p = Source::Specialize(
                        ScopePred::FirstIteration,
                        Box::new(first),
                        Box::new(rest),
                    );
                }
            }
            self.tables[sub.index()].plans[0].props = props;
        }
        Ok(())
    }

    /// A `<repeat>`'s `hide`, 1 when it hides it and what it holds: a
    /// literal one (bare, `true` or `false`), one reference a tick may
    /// change (`hide="$h"`), else 0: an expression is planned after
    /// ([`Self::hide_condition`]).
    pub(super) fn repeat_hide(&mut self, t: TemplateId, e: ElemId) -> Source {
        let row = self.rd.own_row(t, e);
        let scope = row.name_scope;
        let d = self.rd.dast;
        let el = row.attr_node(d, "hide");
        let Some(a) = d.attr_peek(el, "hide") else {
            return Source::constant(0.0);
        };
        let literal =
            self.rd
                .attr_text(a)
                .and_then(|text| match text.trim().to_ascii_lowercase().as_str() {
                    "" | "true" => Some(1.0),
                    "false" => Some(0.0),
                    _ => None,
                });
        if let Some(v) = literal {
            d.attr(el, "hide");
            return Source::constant(v);
        }
        if let Some(m) = self.rd.single_macro(a)
            && let Ok(p) = self.rd.plan_ref(&mut self.ar, t, scope, m)
        {
            d.attr(el, "hide");
            return Source::reference(p);
        }
        Source::constant(0.0)
    }

    /// The item of iterations `sub`, entry `q` of the list `base` names,
    /// shows by that entry's display settings, then by the list's
    /// (LISTS-1.4, #3810).
    fn item_shows_by_entry(&mut self, sub: TemplateId, base: &RefPlan, q: RefId) {
        let mut of = self.ar.one_down(base);
        of.prop = None;
        of.entries.clear();
        of.node = NodeId::NONE;
        let of = self.ar.push_ref(of);
        let item = &mut self.tables[sub.index()].plans[0];
        item.set_settings(Some(SettingsOf {
            from: of,
            entry: Some(q),
        }));
    }

    /// The item of iterations `sub` holds the display settings it shows by,
    /// for a text made of it in the tick (`<text>$v.</text>`), which shows as
    /// the item does (#3214).
    pub(super) fn item_holds_settings(&mut self, sub: TemplateId) {
        if !self.settings_said.contains(&true) {
            return;
        }
        let item = ElemId::new(0);
        let ty = self.rd.own_row(sub, item).component_type;
        for name in crate::document::DISPLAY_SETTINGS {
            let Some(pi) = ty.prop_index(name) else {
                continue;
            };
            if let Ok(Some(held)) = self.owner_setting(sub, item, name) {
                self.item_takes_setting(sub, pi, held);
            }
        }
    }

    /// [`Self::item_holds_settings`] over a list, which `base` names in the
    /// repeat's template `t`: where it has `entries` the DoenetML fixes, each
    /// item has those of its own entry, as `$l[2]` does.
    fn item_holds_entries_settings(
        &mut self,
        t: TemplateId,
        sub: TemplateId,
        base: &RefPlan,
        entries: Option<usize>,
    ) {
        if !self.settings_said.contains(&true) {
            return;
        }
        let Some(n) = entries.filter(|&n| (1..=super::repeat_literal::MOST_VALUES).contains(&n))
        else {
            return self.item_holds_settings(sub);
        };
        let named: Vec<Option<RefId>> = (1..=n)
            .map(|k| {
                let mut one = base.clone();
                one.node = NodeId::NONE;
                one.entries.push(EntryIndex {
                    index: IndexPlan::constant(k as i64),
                    width: 1,
                });
                Some(self.ar.push_ref(one))
            })
            .collect();
        let settings = self.settings_of_pieces(t, &named);
        let item = self.rd.own_row(sub, ElemId::new(0)).component_type;
        let position = Port::table(self.tables[sub.index()].plans[0].props.len());
        let mut read = false;
        for (at, name) in crate::document::DISPLAY_SETTINGS.iter().enumerate() {
            if let Some(pi) = item.prop_index(name)
                && let Some(by) = self.setting_by_piece(&settings, at, position)
            {
                self.item_takes_setting(sub, pi, by);
                read = true;
            }
        }
        if read {
            (self.tables[sub.index()].plans[0].props)
                .push(Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)));
        }
    }

    /// The item of iterations `sub` has `held` as its setting `pi`, where it
    /// has none.
    fn item_takes_setting(&mut self, sub: TemplateId, pi: usize, held: Source) {
        let props = &mut self.tables[sub.index()].plans[0].props;
        if let Some(own @ Source::Leaf(Leaf::Const(_))) = props.get_mut(pi)
            && matches!(own, Source::Leaf(Leaf::Const(v)) if v.is_nan())
        {
            *own = held;
        }
    }

    /// The item of repeat `e` of template `t` holds setting `name` that the
    /// repeat itself has from a value (a `<repeatForSequence
    /// displayDigits="$k">`), as [`Self::item_holds_settings`].
    pub(super) fn item_holds_repeats(&mut self, t: TemplateId, e: ElemId, name: &'static str) {
        let ty = self.rd.own_row(t, e).component_type;
        let Some((sub, _)) = self.rd.body_rows(t, e).filter(|_| self.has_item(t, e)) else {
            return;
        };
        let item = self.rd.own_row(sub, ElemId::new(0)).component_type;
        let (Some(at), Some(pi)) = (ty.prop_index(name), item.prop_index(name)) else {
            return;
        };
        let held = self.ar.push_ref(RefPlan::made(
            1,
            vec![Step::Elem(e)],
            Some(RefProp::of(ty, PropSel::At(PropAt::Position(at)))),
            RefDisplay::Spelled(format!("(repeat).{name}").into()),
        ));
        self.item_takes_setting(sub, pi, Source::reference(held));
    }

    /// A reference to the cell of the index outlining made beside a
    /// repeat's item (`body`, its body's rows), read from the iteration.
    pub(super) fn iteration_index(&mut self, body: &[Elem]) -> Option<RefId> {
        let index = (1..body.len()).find(|&i| body[i].is_iteration_index())?;
        let index_ty = body[index].component_type;
        Some(self.ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Elem(ElemId::from_index(index))],
            prop: Some(RefProp::of(
                index_ty,
                PropSel::At(PropAt::Position(index_ty.scalar_prop()?)),
            )),
            entries: Vec::new(),
            display: RefDisplay::Spelled("(iteration index)".into()),
            node: NodeId::NONE,
        }))
    }

    /// `<repeat for="$l">` over a sequence (ADR 0041, decision 2): one
    /// iteration per entry. Over a static sequence (a value list, a list
    /// operator, a `<sequence>` or sampler of literal count) the count is
    /// a constant and the item's value `$l[i]`, an entry step by the
    /// iteration's index; over a structural sequence (a `<sequence>` whose
    /// count follows a value) the count is its count's cell and the item
    /// aliases each prop of iteration `i`'s item. The item is of the type
    /// outlining settled from the sequence (`settle_repeat_items`). None
    /// for anything else.
    pub(super) fn plan_repeat_for_sequence(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        fp: RefId,
    ) -> Option<()> {
        // One list by an index (`$c[$i]`), each the same type as another.
        let target = self.rd.read_target(&self.ar, t, fp);
        let by_index = target.is_none();
        let (rt, re) = target
            .or_else(|| self.lists_by_index(t, fp).first().copied())
            .or_else(|| self.points_by_index(t, fp))
            .or_else(|| self.lists_declared(fp)?.first().copied())
            .or_else(|| {
                (self.rd.target_in_iteration(&self.ar, t, fp)).filter(|&(rt, re)| {
                    self.rd.is_list_input(&self.ar, rt, re)
                        || self.rd.referent_row(rt, re).component_type.is_sequence()
                })
            })?;
        let ty = self.rd.referent_row(rt, re).component_type;
        let base = self.ar.refs[fp.index()].clone();
        let (_, body) = self.rd.body_rows(t, e)?;
        let item = self.has_item(t, e).then(|| body[0].component_type);
        let spelled = display_of(self.rd.dast, &base);
        // The maths a list input holds: as many iterations as there are, a
        // count that follows its value, and the item's value entry `i`
        // inside its handle.
        if let Some(sel) = ty
            .handle_sel()
            .filter(|&sel| base.entries.is_empty() && base.prop.is_none_or(|p| p.sel == sel))
        {
            let count = ty.prop_index("numItems")?;
            let mut counted = base.clone();
            counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(count))));
            let count = Source::reference(self.ar.push_ref(counted));
            let props = item.and_then(|it| {
                let [port] = it.entry_ports()[..] else {
                    return None;
                };
                let index = self.iteration_index(body)?;
                let mut plan = self.ar.one_down(&base);
                plan.prop = Some(RefProp::of(ty, sel));
                plan.entries.push(EntryIndex {
                    index: IndexPlan {
                        terms: vec![IndexTerm::Cell(index, false)],
                    },
                    width: EntryIndex::ITEM,
                });
                plan.display = RefDisplay::Spelled(format!("{spelled}[i]").into());
                plan.node = NodeId::NONE;
                let q = self.ar.push_ref(plan);
                self.item_shows_by_entry(sub, &base, q);
                let n_table = it.prop_defs().len();
                let (entry, hidden) = self.typed_entry(t, e, it, q, EntriesOf::Handle)?;
                Some(
                    (0..n_table)
                        .map(|i| {
                            if i == port {
                                entry.clone()
                            } else {
                                Source::absent()
                            }
                        })
                        .chain(hidden)
                        .collect::<Vec<_>>(),
                )
            });
            let hide = self.repeat_hide(t, e);
            self.tables[t.index()].plans[e.index()].props = prop::repeat_for::Props {
                count,
                numItems: Source::own(prop::repeat_for::Props::PORTS.count),
                values: repeat_values(),
                products: repeat_products(),
                hide,
            }
            .into_vec();
            if let Some(props) = props {
                self.tables[sub.index()].plans[0].props = props;
                self.item_holds_settings(sub);
            }
            return Some(());
        }
        // Over the words of a text or the values a choice input has chosen
        // (`$t.words`, `$ci.selectedValues`): as many as there are now.
        if let Some((live, width, kind)) = self.rd.counted_entries(&self.ar, t, fp) {
            crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
            let mut counted = base.clone();
            counted.prop = Some(live);
            let count = Source::reference(self.ar.push_ref(counted));
            let props = item.and_then(|it| {
                let [port] = it.entry_ports()[..] else {
                    return None;
                };
                let index = self.iteration_index(body)?;
                let mut plan = base.clone();
                plan.hops += 1;
                plan.entries.push(EntryIndex {
                    index: IndexPlan {
                        terms: vec![IndexTerm::Cell(index, false)],
                    },
                    width,
                });
                plan.display = RefDisplay::Spelled(format!("{spelled}[i]").into());
                plan.node = NodeId::NONE;
                let q = self.ar.push_ref(plan);
                let (entry, hidden) = self.typed_entry(t, e, it, q, EntriesOf::List(Some(kind)))?;
                Some(
                    (0..it.prop_defs().len())
                        .map(|i| match i == port {
                            true => entry.clone(),
                            false => Source::absent(),
                        })
                        .chain(hidden)
                        .collect::<Vec<_>>(),
                )
            });
            let hide = self.repeat_hide(t, e);
            self.tables[t.index()].plans[e.index()].props = prop::repeat_for::Props {
                count,
                numItems: Source::own(prop::repeat_for::Props::PORTS.count),
                values: repeat_values(),
                products: repeat_products(),
                hide,
            }
            .into_vec();
            if let Some(props) = props {
                self.tables[sub.index()].plans[0].props = props;
                self.item_holds_settings(sub);
            }
            return Some(());
        }
        // Over a `<collect>`, the item is the `i`-th component it gathers,
        // a bare copy of it (REPEATS-2.1).
        if let Body::Collect { component_type, .. } = self.rd.referent_row(rt, re).body
            && base.prop.is_none()
            && base.entries.is_empty()
        {
            if item != Some(component_type) {
                return None;
            }
            crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
            let mut counted = base.clone();
            counted.prop = Some(RefProp::of(ty, ty.resolve_prop("count")?));
            let count = Source::reference(self.ar.push_ref(counted));
            let mut steps = base.steps.clone();
            steps.push(Step::Item(
                crate::components::Collection::Gathered,
                IndexPlan {
                    terms: vec![IndexTerm::Iter(0)],
                },
            ));
            self.plan_item_copy(t, e, sub, count, base.hops + 1, steps, &spelled);
            return Some(());
        }
        // Over a list of points, one iteration per point, as many as it
        // has now; the item a point whose coordinates are those of entry
        // `i`, as `$pl[$i]` reads them (ADR 0041, #3825).
        // Over a sort of points, likewise; and over a shape's points
        // (`$pg.vertices`, #2989), each with as many coordinates as the
        // shape has (ADR 0137).
        let whole = |sel| base.prop == Some(RefProp::of(ty, sel)) && base.entries.is_empty();
        // Those of a shape of a fixed few (a segment's endpoints).
        let table = (ty.table_points()).filter(|_| whole(PropSel::TableList));
        let shapes = table.is_some() || (ty.lists_points() && whole(PropSel::At(PropAt::List)));
        if (shapes
            || (ty.lists_points() || self.rd.orders_only_points(rt, re))
                && base.prop.is_none()
                && base.entries.is_empty())
            && let Some(it) = item
            && let [x, y] = it.entry_ports()[..]
            && let Some(len) = ty
                .prop_defs()
                .iter()
                .position(|d| d.from == PropFrom::ListLen)
                .or_else(|| ty.live_len())
                // A circle's count; of a curve or a parabola, as many as it
                // was given.
                .or_else(|| {
                    let count = ty.prop_index("numThroughPoints")?;
                    (!ty.prop_defs()[count].derived).then_some(count)
                })
                .map(Ok)
                .or_else(|| {
                    let given = table.map(|points| points.len());
                    given.or_else(|| self.static_points(t, fp)).map(Err)
                })
        {
            let sel = match table {
                None => PropSel::At(PropAt::List),
                Some(points) => {
                    let flat: Vec<&str> = points.iter().flatten().copied().collect();
                    if flat.len() > crate::components::MAX_PARTS {
                        return None;
                    }
                    ty.parts_sel(&flat)
                }
            };
            let index = self.iteration_index(body)?;
            crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
            let count = match len {
                Err(n) => Source::constant(n as f64),
                Ok(len) => {
                    let mut counted = base.clone();
                    counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(len))));
                    Source::reference(self.ar.push_ref(counted))
                }
            };
            let coord = |this: &mut Self, j: usize| {
                let mut plan = this.ar.one_down(&base);
                plan.prop = Some(RefProp::of(ty, sel));
                plan.entries = vec![
                    EntryIndex {
                        index: IndexPlan {
                            terms: vec![IndexTerm::Cell(index, false)],
                        },
                        width: 2,
                    },
                    EntryIndex {
                        index: IndexPlan::constant(j as i64),
                        width: 1,
                    },
                ];
                plan.display = RefDisplay::Spelled(format!("{spelled}[i][{j}]").into());
                plan.node = NodeId::NONE;
                Source::reference(this.ar.push_ref(plan))
            };
            let (cx, cy) = (coord(self, 1), coord(self, 2));
            // The third of a point of a shape in space, and how many
            // coordinates it has.
            let at = IndexPlan {
                terms: vec![IndexTerm::Cell(index, false)],
            };
            let space = shapes
                .then(|| self.rd.vertex_in_space(&mut self.ar, t, fp, at))
                .flatten();
            // A vector's ends and its length are those of entry `i`, as
            // `$vl[$i].tail` reads them (#5307).
            let names = ["tailX", "tailY", "headX", "headY", "magnitude"];
            let ends: Vec<(usize, Source)> = (names.iter())
                .filter(|_| ty.holds_list_points() && base.prop.is_none())
                .filter_map(|name| it.prop_index(name))
                .map(|pi| {
                    let mut plan = self.ar.one_down(&base);
                    let at = IndexPlan {
                        terms: vec![IndexTerm::Cell(index, false)],
                    };
                    plan.steps.push(Step::Item(Collection::ListPoints, at));
                    plan.prop = Some(RefProp::of(it, PropSel::At(PropAt::Position(pi))));
                    let name = it.prop_defs()[pi].name;
                    plan.display = RefDisplay::Spelled(format!("{spelled}[i].{name}").into());
                    plan.node = NodeId::NONE;
                    (pi, Source::reference(self.ar.push_ref(plan)))
                })
                .collect();
            // Of two coordinates, the third the blank; shown, and not
            // dragged where it stands for an entry.
            let fixed = |name: &str| match name {
                "numDimensions" if let Some([_, dims]) = space => Some(Source::reference(dims)),
                "z" if let Some([z, _]) = space => Some(Source::op(
                    OpSpec::Sym(crate::program::SymKind::Evaluate),
                    vec![Arg::Ref(z, Sel::Whole)],
                )),
                "numDimensions" => Some(Source::constant(2.0)),
                "z" => Some(Source::constant(f64::NAN)),
                "hide" | "draggable" | "constraintUsed" => Some(Source::constant(0.0)),
                _ => None,
            };
            let props = it
                .prop_defs()
                .iter()
                .enumerate()
                .map(|(i, d)| match i {
                    _ if i == x => cx.clone(),
                    _ if i == y => cy.clone(),
                    _ if let Some((_, end)) = ends.iter().find(|&&(pi, _)| pi == i) => end.clone(),
                    _ => fixed(d.name).unwrap_or_else(Source::absent),
                })
                .collect();
            let hide = self.repeat_hide(t, e);
            let mut own = prop::repeat_for::Props {
                count,
                numItems: Source::own(prop::repeat_for::Props::PORTS.count),
                values: repeat_values(),
                products: repeat_products(),
                hide,
            }
            .into_vec();
            if by_index && table.is_none() {
                // One iteration, a blank, while the index names none
                // (LISTS-2.5).
                let at = prop::repeat_for::Props::PORTS.count.index();
                let one = Source::computed_k(OpSpec::BlankTo, Port::table(own.len()), 1.0);
                let held = std::mem::replace(&mut own[at], one);
                own.push(held);
            }
            self.tables[t.index()].plans[e.index()].props = own;
            self.tables[sub.index()].plans[0].props = props;
            return Some(());
        }
        // Over a repeat whose iterations each hold one component, the
        // item is that component of iteration `i` (REPEATS-2.1).
        if let Some(count) = ty.count_prop()
            && matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }))
            && (self.rd.one_per_iteration(rt, re).is_some()
                || (self.rd.body_rows(rt, re))
                    .is_some_and(|(_, rows)| rows.iter().any(|x| x.node != NodeId::NONE)))
            && base.prop.is_none()
            && base.entries.is_empty()
        {
            let Some((bt, x)) = self.rd.one_per_iteration(rt, re) else {
                // Iterations of several components: the item is a record,
                // read only by the names after it (CHOICES-1.5).
                if !self.rd.item_is_record(sub) {
                    return None;
                }
                crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
                let mut counted = base.clone();
                counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(count))));
                let count = Source::reference(self.ar.push_ref(counted));
                let hide = self.repeat_hide(t, e);
                self.tables[t.index()].plans[e.index()].props = prop::repeat_for::Props {
                    count,
                    numItems: Source::own(prop::repeat_for::Props::PORTS.count),
                    values: repeat_values(),
                    products: repeat_products(),
                    hide,
                }
                .into_vec();
                // The item row itself holds nothing.
                if let Some(it) = item {
                    self.tables[sub.index()].plans[0].props =
                        vec![Source::absent(); it.prop_defs().len()];
                }
                return Some(());
            };
            let it = item?;
            if self.rd.referent_row(bt, x).component_type != it {
                return None;
            }
            crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
            // The item is a bare copy of that component, every prop
            // aliased (as a clone's is).
            let mut counted = base.clone();
            counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(count))));
            let count = Source::reference(self.ar.push_ref(counted));
            let mut steps = base.steps.clone();
            steps.push(Step::Iter(IndexPlan {
                terms: vec![IndexTerm::Iter(0)],
            }));
            steps.push(Step::Elem(x));
            self.plan_item_copy(t, e, sub, count, base.hops + 1, steps, &spelled);
            return Some(());
        }
        let mut settings_from = None;
        // How many entries a static sequence has.
        let mut entries = None;
        let (count, props) = if let (Some(declared), Some(count)) = (ty.def().item, ty.count_prop())
        {
            // A structural sequence: its count's cell, and iteration `i`'s
            // item, element 0 of its body.
            if base.prop.is_some() || !base.entries.is_empty() {
                return None;
            }
            // A repeat with a body of its own (a `<repeatForSequence>`
            // holding a template) is the iterations of that body, not the
            // numbers it counts: over one whose iterations hold one
            // component, planned above; over any other, not done.
            if matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }))
                && self
                    .rd
                    .body_rows(rt, re)
                    .is_some_and(|(_, rows)| rows.iter().any(|x| x.node != NodeId::NONE))
            {
                return None;
            }
            let mut counted = base.clone();
            counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(count))));
            let counted = self.ar.push_ref(counted);
            let count = match by_index {
                // One blank item while the index names no sequence.
                true => Source::op(
                    OpSpec::BlankTo,
                    vec![Arg::Ref(counted, Sel::Whole), Arg::Const(1.0)],
                ),
                false => Source::reference(counted),
            };
            let mut steps = self.ar.one_down(&base).steps;
            steps.push(Step::Iter(IndexPlan {
                terms: vec![IndexTerm::Iter(0)],
            }));
            steps.push(Step::Elem(ElemId::new(0)));
            // Iterations that hold no component, such as text alone, give
            // an item that is blank.
            let none = self
                .rd
                .body_rows(rt, re)
                .is_some_and(|(_, rows)| rows.is_empty());
            // An item of another type, which the repeat's `type` gives: the
            // entry read as that type.
            let converted = match item {
                Some(it) if it != declared.ty && !none => {
                    let q = self.ar.push_ref(RefPlan {
                        then: None,
                        hops: base.hops + 1,
                        steps: steps.clone(),
                        prop: declared
                            .ty
                            .default_sel()
                            .map(|s| RefProp::of(declared.ty, s)),
                        entries: Vec::new(),
                        display: RefDisplay::Spelled(format!("{spelled}[i]").into()),
                        node: NodeId::NONE,
                    });
                    let have = [
                        EntryKind::Number,
                        EntryKind::Text,
                        EntryKind::Boolean,
                        EntryKind::Math,
                    ]
                    .into_iter()
                    .find(|&k| super::repeat_literal::item_type(k) == declared.ty);
                    match it.entry_ports()[..] {
                        [port] if have.is_some() => self
                            .typed_entry(t, e, it, q, EntriesOf::List(have))
                            .map(|(entry, hidden)| {
                                let mut props = vec![Source::absent(); it.prop_defs().len()];
                                props[port] = entry;
                                props.extend(hidden);
                                props
                            }),
                        _ => None,
                    }
                }
                _ => None,
            };
            let props = item.filter(|&it| it == declared.ty).map(|it| {
                (0..it.prop_defs().len())
                    .map(|i| {
                        if none {
                            return match it.default_sel() {
                                Some(PropSel::At(PropAt::Position(v))) if v == i => {
                                    Source::constant(crate::program::MISSING)
                                }
                                _ => Source::absent(),
                            };
                        }
                        // A presentation setting written as a text (an
                        // echo, ADR 0124): the item writes none, so its
                        // own default, planned with the display settings.
                        let d = it.prop_defs()[i];
                        if d.from == PropFrom::Display && (d.choices.is_some() || d.echo.is_some())
                        {
                            return Source::absent();
                        }
                        let plan = RefPlan {
                            then: None,
                            hops: base.hops + 1,
                            steps: steps.clone(),
                            prop: Some(RefProp::of(it, PropSel::At(PropAt::Position(i)))),
                            entries: Vec::new(),
                            display: RefDisplay::Spelled(
                                format!("({spelled}[i]).{}", it.prop_defs()[i].name).into(),
                            ),
                            node: NodeId::NONE,
                        };
                        Source::reference(self.ar.push_ref(plan))
                    })
                    .collect::<Vec<_>>()
            });
            (count, props.or(converted))
        } else {
            // A static sequence: as many iterations as it has entries; a
            // named sequence with a live length of its own (a cobweb's
            // `iterateValues`): as many as that length. Either way the
            // item's value is its entry `i`.
            let count = match self.live_sequence_count(ty, &base) {
                Some(count) => {
                    crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
                    count
                }
                None => match self.splice(t, e, fp) {
                    Splice::Entries(n) => {
                        entries = Some(n);
                        Source::constant(n as f64)
                    }
                    // A list whose length follows a value (a list
                    // operator over a sequence of live length, #3822): as
                    // many iterations as its length, or its count of
                    // components, now.
                    _ if base.prop.is_none()
                        && base.entries.is_empty()
                        && ty.list_width() == 1
                        && let Some(len) = ty
                            .prop_defs()
                            .iter()
                            .position(|d| d.from == PropFrom::ListLen)
                            .or_else(|| ty.prop_index("numComponents")) =>
                    {
                        crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
                        let mut counted = base.clone();
                        counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(len))));
                        let count = self.ar.push_ref(counted);
                        match by_index {
                            // One blank item while the index names no list.
                            true => Source::op(
                                OpSpec::BlankTo,
                                vec![Arg::Ref(count, Sel::Whole), Arg::Const(1.0)],
                            ),
                            false => Source::reference(count),
                        }
                    }
                    _ => return None,
                },
            };
            let props = item.and_then(|it| {
                let [port] = it.entry_ports()[..] else {
                    return None;
                };
                let mut plan = self.ar.one_down(&base);
                if plan.prop.is_none() {
                    plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::List)));
                }
                // By the iteration's index, a cell (as `$l[$i]` is): the
                // index outlining made beside the item.
                let index = (1..body.len()).find(|&i| body[i].is_iteration_index())?;
                let index_ty = body[index].component_type;
                let index = self.ar.push_ref(RefPlan {
                    then: None,
                    hops: 0,
                    steps: vec![Step::Elem(ElemId::from_index(index))],
                    prop: Some(RefProp::of(
                        index_ty,
                        PropSel::At(PropAt::Position(index_ty.scalar_prop()?)),
                    )),
                    entries: Vec::new(),
                    display: RefDisplay::Spelled("(iteration index)".into()),
                    node: NodeId::NONE,
                });
                // It shows by its entry's display settings, the list's row
                // at the iteration's place (LISTS-2.3).
                let mut shows = plan.clone();
                shows.entries.push(EntryIndex {
                    index: IndexPlan {
                        terms: vec![IndexTerm::Iter(0)],
                    },
                    width: 1,
                });
                shows.display = RefDisplay::Spelled(format!("{spelled}[i]").into());
                shows.node = NodeId::NONE;
                settings_from = Some(self.ar.push_ref(shows));
                // Where `fixed` written on the repeat or around it lets the
                // index take a write, the value stays its entry at the
                // iteration's place (INHERITANCE-2.3, #4847).
                let owner = self.rd.own_row(t, e).node;
                let index_writable = owner != NodeId::NONE
                    && (self.rd.dast.attr_peek(owner, "fixed").is_some()
                        || self.rd.nearest_attr(t, e, "fixed", true).is_some());
                let term = if index_writable {
                    IndexTerm::Iter(0)
                } else {
                    IndexTerm::Cell(index, false)
                };
                plan.entries.push(EntryIndex {
                    index: IndexPlan { terms: vec![term] },
                    width: 1,
                });
                plan.display = RefDisplay::Spelled(format!("{spelled}[i]").into());
                plan.node = NodeId::NONE;
                let q = self.ar.push_ref(plan);
                self.item_shows_by_entry(sub, &base, q);
                let n_table = it.prop_defs().len();
                let (entry, hidden) = {
                    let have = self
                        .rd
                        .own_entry_kind(ty, self.rd.referent_row(rt, re).node);
                    self.typed_entry(t, e, it, q, EntriesOf::List(have))?
                };
                Some(
                    (0..n_table)
                        .map(|i| {
                            if i == port {
                                entry.clone()
                            } else {
                                Source::absent()
                            }
                        })
                        .chain(hidden)
                        .collect::<Vec<_>>(),
                )
            });
            (count, props)
        };
        let hide = self.repeat_hide(t, e);
        self.tables[t.index()].plans[e.index()].props = prop::repeat_for::Props {
            count,
            numItems: Source::own(prop::repeat_for::Props::PORTS.count),
            values: repeat_values(),
            products: repeat_products(),
            hide,
        }
        .into_vec();
        if let Some(props) = props {
            self.tables[sub.index()].plans[0].props = props;
            self.item_holds_entries_settings(t, sub, &base, entries);
            self.tables[sub.index()].plans[0]
                .set_settings(settings_from.map(|from| SettingsOf { from, entry: None }));
        }
        Some(())
    }

    /// The value of item `it` of repeat `e` of template `t` over a list of
    /// type `ty`, whose entry `i` reference `q` reads: the entry itself,
    /// or, under a written `type`, which made the item of another value
    /// type, the entry read as the item's type, as a typed `<list>` reads it (repeat.type, LISTS-2.8):
    /// a math as its number, a text as the number it writes, a number or a
    /// math as the text it shows, a text as the expression it writes. With
    /// the item's hidden ports after its table ports. Where a
    /// boolean meets another type, an error at the repeat and a blank.
    fn typed_entry(
        &mut self,
        t: TemplateId,
        e: ElemId,
        it: ComponentType,
        q: RefId,
        from: EntriesOf,
    ) -> Option<(Source, Vec<Source>)> {
        let in_handle = from == EntriesOf::Handle;
        let n_table = it.prop_defs().len();
        use super::repeat_literal::item_type;
        use crate::components::EntryKind;
        // Read, so a written `type` is not refused as unread; the item's
        // type, which outlining settled from it, says what to read.
        let row = self.rd.own_row(t, e).clone();
        let d = self.rd.dast;
        let written = d.attr(row.attr_node(d, "type"), "type").is_some();
        let want = [
            EntryKind::Number,
            EntryKind::Text,
            EntryKind::Boolean,
            EntryKind::Math,
        ]
        .into_iter()
        .find(|&k| item_type(k) == it);
        let entry = Source::reference(q);
        // A handle's entries (a math's value) are maths.
        let have = match from {
            EntriesOf::Handle => Some(EntryKind::Math),
            EntriesOf::List(have) => have,
        };
        let (true, Some(want), Some(have)) = (written, want, have) else {
            return Some((entry, Vec::new()));
        };
        let whole = || vec![Arg::Ref(q, Sel::Whole)];
        let math_cell = |this: &mut Self| {
            let id = this.ar.arena.push(Expr::Cell(q));
            this.ar.sym_text.insert(id, SymText::Leaf(q));
            Source::sym_expr(id, Post::None)
        };
        Some(match (want, have) {
            _ if want == have => (entry, Vec::new()),
            (EntryKind::Math, EntryKind::Number) => (entry, Vec::new()),
            (EntryKind::Number, EntryKind::Math) => (
                Source::op(OpSpec::Sym(SymKind::Evaluate), whole()),
                Vec::new(),
            ),
            (EntryKind::Number, EntryKind::Text) => (
                Source::op(
                    OpSpec::Sym(SymKind::TextAsNumber {
                        nan: false,
                        latex: false,
                    }),
                    whole(),
                ),
                Vec::new(),
            ),
            (EntryKind::Math, EntryKind::Text) => (math_cell(self), Vec::new()),
            (EntryKind::Text, EntryKind::Number | EntryKind::Boolean) => (
                Source::op(
                    OpSpec::Sym(SymKind::Join {
                        n: 1,
                        kinds: 0,
                        booleans: have == EntryKind::Boolean,
                        writes: false,
                    }),
                    whole(),
                ),
                Vec::new(),
            ),
            // An entry of a math is read as the item of type math is,
            // which a cell for the math would print whole (#3826).
            (EntryKind::Text, EntryKind::Math) => {
                let math = match in_handle {
                    true => entry,
                    false => math_cell(self),
                };
                (
                    Source::op(
                        OpSpec::Sym(SymKind::Join {
                            n: 1,
                            kinds: 0,
                            booleans: false,
                            writes: false,
                        }),
                        vec![Arg::Own(Port::table(n_table))],
                    ),
                    vec![math],
                )
            }
            // A boolean beside another type: the type mix of VALUES-1.4
            // is not planned here. An error
            // at the repeat, and a blank of the item's type, never a value
            // read as another.
            _ => {
                let name = |k: EntryKind| match k {
                    EntryKind::Number => "number",
                    EntryKind::Text => "text",
                    EntryKind::Boolean => "boolean",
                    _ => "math",
                };
                self.ar.error_at(
                    row.node,
                    &Error::Unsupported(format!(
                        "<repeat type=\"{}\"> over {} {}s: the cells core does not read one as the other",
                        name(want),
                        if in_handle { "the entries of a math, which are" } else { "a list of" },
                        name(have)
                    )),
                );
                let blank = match want {
                    EntryKind::Text => Source::Leaf(Leaf::GivenText(None)),
                    _ => Source::constant(crate::program::MISSING),
                };
                (blank, Vec::new())
            }
        })
    }

    /// Repeat `e` of template `t` (element `el`, body `sub`) over the
    /// components its `for`'s references name, each of type `it`
    /// (REPEATS-2.1): as many iterations as references, its item of that
    /// type, each prop chosen among theirs by the iteration's position,
    /// a stand-in that reads them as a choice's does.
    fn plan_object_items(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        sub: TemplateId,
        it: ComponentType,
    ) -> Result<()> {
        let d = self.rd.dast;
        d.attr(el, "for");
        let scope = self.rd.own_row(t, e).name_scope;
        let macros = super::repeat_literal::refs_of_for(d, el).expect("references");
        let mut refs = Vec::with_capacity(macros.len());
        for m in macros {
            let q = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            crate::compile::read::record_read(&mut self.planned.reads, t, e, q);
            refs.push(q);
        }
        self.plan_object_refs(t, e, sub, it, refs)
    }

    /// Repeat `e` of template `t` (body `sub`) over the components `refs`
    /// name, each of type `it`: as many iterations as references, its
    /// item of that type, each prop chosen among theirs by the
    /// iteration's position.
    fn plan_object_refs(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        it: ComponentType,
        refs: Vec<RefId>,
    ) -> Result<()> {
        let n = refs.len();
        let own_type = self.rd.own_row(t, e).component_type;
        let mut wiring = ElemWiring::of(own_type);
        wiring.set_public_sources(prop::repeat_for::Props {
            count: Source::constant(n as f64),
            numItems: Source::own(prop::repeat_for::Props::PORTS.count),
            values: repeat_values(),
            products: repeat_products(),
            hide: self.repeat_hide(t, e),
        });
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        let defs = it.prop_defs();
        let n_table = defs.len();
        // Each component's own type, whose prop of a name need not be where
        // the item's is: a rectangle among polygons is read as a polygon
        // (LISTS-2.8).
        let own_types: Vec<ComponentType> = refs
            .iter()
            .map(|&q| {
                self.rd
                    .read_target(&self.ar, t, q)
                    .map_or(it, |(rt, x)| self.rd.referent_row(rt, x).component_type)
            })
            .collect();
        let mut hidden = vec![Source::Leaf(Leaf::Scope(ScopeConst::IterIndex))];
        let mut props = Vec::with_capacity(n_table);
        for (i, def) in defs.iter().enumerate() {
            if matches!(def.from, PropFrom::Hold | PropFrom::Style) {
                props.push(Source::absent());
                continue;
            }
            let places: Option<Vec<usize>> = own_types
                .iter()
                .map(|&ty| {
                    if ty == it {
                        Some(i)
                    } else {
                        ty.prop_index(def.name)
                    }
                })
                .collect();
            let Some(places) = places else {
                props.push(Source::absent());
                continue;
            };
            let base = hidden.len();
            for ((&q, &ty), &place) in refs.iter().zip(&own_types).zip(&places) {
                let r = self.ar.refs[q.index()].clone();
                let mut r = self.ar.one_down(&r);
                r.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(place))));
                r.node = NodeId::NONE;
                hidden.push(Source::reference(self.ar.push_ref(r)));
            }
            let mut args = vec![Arg::Own(Port::table(n_table))];
            args.extend((0..n).map(|k| Arg::Own(Port::table(n_table + base + k))));
            props.push(Source::op(
                OpSpec::Vec(VecOp::Choose {
                    n: crate::limits::byte(n),
                }),
                args,
            ));
        }
        props.extend(hidden);
        self.tables[sub.index()].plans[0].props = props;
        Ok(())
    }

    /// Repeat `e` of template `t` (element `el`, body `sub` of rows
    /// `body`) over items that each hold several components (`set`,
    /// CHOICES-1.5): as many iterations as there are, the item read only
    /// by the names after it.
    fn plan_record_items(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        sub: TemplateId,
        set: &RecordSet,
        body: &[Elem],
    ) -> Result<()> {
        self.rd.dast.attr(el, "for");
        let own_type = self.rd.own_row(t, e).component_type;
        let mut wiring = ElemWiring::of(own_type);
        let mut count = wiring.hidden(Source::constant(f64::from(set.ones)));
        for &q in &set.repeats {
            crate::compile::read::record_read(&mut self.planned.reads, t, e, q);
            let mut counted = self.ar.refs[q.index()].clone();
            let Some((rt, re)) = self.rd.read_target(&self.ar, t, q) else {
                unreachable!("outlining found the repeat")
            };
            let ty = self.rd.referent_row(rt, re).component_type;
            let at = ty.count_prop().expect("a repeat counts");
            counted.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(at))));
            let n = wiring.hidden(Source::reference(self.ar.push_ref(counted)));
            count = wiring.hidden(Source::computed(OpSpec::Add, vec![count, n]));
        }
        wiring.set_public_sources(prop::repeat_for::Props {
            count: Source::own(count),
            numItems: Source::own(prop::repeat_for::Props::PORTS.count),
            values: repeat_values(),
            products: repeat_products(),
            hide: self.repeat_hide(t, e),
        });
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        if self.has_item(t, e) {
            let it = body[0].component_type;
            self.tables[sub.index()].plans[0].props = vec![Source::absent(); it.prop_defs().len()];
        }
        Ok(())
    }

    /// Whether every reference written in the repeat at `el` to its item goes
    /// on past it to a name (`$d.P`), and there is one.
    fn names_only_past_item(&self, el: NodeId) -> bool {
        let d = self.rd.dast;
        let Some(item) = (d.attr_peek(el, "valueName")).and_then(|a| self.rd.attr_text(a)) else {
            return false;
        };
        let mut past = false;
        let mut stack = d.children(el).to_vec();
        while let Some(n) = stack.pop() {
            if d.is_macro(n) {
                match d.macro_path(n) {
                    [first, rest @ ..] if d.strings.get(*first).eq_ignore_ascii_case(&item) => {
                        if rest.is_empty() {
                            return false;
                        }
                        past = true;
                    }
                    _ => {}
                }
            }
            stack.extend_from_slice(d.children(n));
            for a in d.attrs(n) {
                stack.extend_from_slice(d.attr_children(a));
            }
        }
        past
    }

    /// Repeat `e` of template `t` whose item, element 0 of its body
    /// `sub`, is a bare copy of the component the path `steps` (`hops` up
    /// from the body) names in iteration `i`, every prop aliased as a
    /// clone's is; its count `count`.
    #[allow(clippy::too_many_arguments)]
    fn plan_item_copy(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        count: Source,
        hops: u32,
        steps: Vec<Step>,
        spelled: &str,
    ) {
        let path = self.ar.push_ref(RefPlan {
            then: None,
            hops,
            steps,
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Spelled(format!("{spelled}[i]").into()),
            node: NodeId::NONE,
        });
        let hide = self.repeat_hide(t, e);
        self.tables[t.index()].plans[e.index()].props = prop::repeat_for::Props {
            count,
            numItems: Source::own(prop::repeat_for::Props::PORTS.count),
            values: repeat_values(),
            products: repeat_products(),
            hide,
        }
        .into_vec();
        // No item where nothing names one.
        if self.has_item(t, e) {
            self.tables[sub.index()].plans[0].extend = Some(path);
            self.plan_bare_copy(sub, ElemId::new(0));
        }
    }

    /// The live length of the named sequence `base` names as a whole,
    /// when it has one of its own ([`crate::components::ListProp::sequence_lives`]),
    /// as a reference to the prop holding it.
    fn live_sequence_count(&mut self, ty: ComponentType, base: &RefPlan) -> Option<Source> {
        if !base.entries.is_empty() {
            return None;
        }
        let PropSel::At(PropAt::Sequence(k)) = base.prop?.sel else {
            return None;
        };
        let list = ty.def().list.as_ref()?;
        let name = *list.sequences.get(k)?;
        let &(_, live) = list.sequence_lives.iter().find(|(s, _)| *s == name)?;
        let mut counted = base.clone();
        counted.prop = Some(RefProp::of(
            ty,
            PropSel::At(PropAt::Position(ty.prop_index(live)?)),
        ));
        Some(Source::reference(self.ar.push_ref(counted)))
    }
}

/// Where the entries a repeat's item reads come from, for
/// [`Planning::typed_entry`]: a math's value, whose entries inside the
/// handle are maths, or a list, whose entries are of the kind it lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntriesOf {
    Handle,
    List(Option<crate::components::EntryKind>),
}

/// A name for the `k`-th variable of a function, given by a reference,
/// which no formula writes.
fn nameless(k: usize) -> String {
    format!("$ {k}")
}
