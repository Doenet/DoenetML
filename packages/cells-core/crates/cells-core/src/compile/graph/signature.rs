//! The input signature (ADR 0017) read off the template graph's
//! definitions (ADR 0032 step 8, ADR 0035), its types in
//! `compile/compare/signature.rs`: what students can act on, and what decides
//! what each input shows and whether it exists or can be acted on, named
//! by stable keys and literals only. An input in any iteration or branch is
//! covered by its template's.
//!
//! The compile has no math engine; the signature makes one of its own, for
//! what a math value or a symbolic template hashes as: its text.

use crate::fx::{HashMap, HashSet};
use crate::order::Gather;
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use super::define::Defined;
use super::*;
use crate::compile::compare::signature::{
    Domain, Input, Signature, bits, canonical_leaves, dast_text, hash_of, prop_label,
};
use crate::program::ValueType;
use crate::sym::Engine;
use crate::sym::engine::template_text;

/// The input signature of `g`, the template graph of `c` as define made
/// it, every key passed through `rename`.
pub(crate) fn sign(
    g: &TemplateGraph,
    d: &Defined,
    c: CompiledRef<'_>,
    picks: &[(ChoiceId, PickCount)],
    rename: &dyn Fn(&str) -> String,
) -> Signature {
    let mut signer = Signer::new(g, d, c, rename);
    signer.picks = picks
        .iter()
        .map(|&(cid, n)| (c.plans.choices[cid.index()].at, n.most))
        .collect();
    signer.sign()
}

/// An input as found: its component's position, the labelled cells its
/// derivation starts from, and how many of them (the first) are its
/// interactive props.
type Found = (usize, Vec<(String, GraphNode, Trail)>, usize);

/// A cell's value as emit will set it: a number (or a string's or a
/// handle's id), or an expression by its text.
#[derive(Clone)]
enum Value {
    Raw(f64),
    Expr(String),
}

/// What the signature is read off: the graph and its definitions, with
/// what emit will make of each cell the signature hashes (its type, its
/// value) and the hashes found so far. A cell is named by the node its
/// aliases merged under.
struct Signer<'a, 'c> {
    g: &'a TemplateGraph,
    d: &'a Defined,
    c: CompiledRef<'c>,
    rename: &'a dyn Fn(&str) -> String,
    engine: Engine,
    types: Vec<ValueType>,
    seeded: HashMap<GraphNode, Value>,
    /// The node each seeded cell takes its value from.
    sources: HashMap<GraphNode, GraphNode>,
    hashes: Vec<Option<u64>>,
    named: HashMap<GraphNode, (String, String)>,
    /// Each select's `numToSelect` as the check evaluated it, by element.
    picks: HashMap<(TemplateId, ElemId), u32>,
    /// What else names what an alias does, by the position of an iteration.
    later: HashMap<GraphNode, Vec<GraphNode>>,
    /// The count of each repeat, by its body.
    counts: HashMap<TemplateId, GraphNode>,
}

/// How a read gets from where it is written to the cell it takes.
#[derive(Default)]
struct Trail {
    /// The indexes it goes through (`$d[$i-1]`), which no cell holds: the
    /// iteration a template stands for is every one.
    indexes: Vec<u64>,
    /// The cells it takes at later iterations, and those that say how many
    /// iterations it takes or entries an index of it has.
    later: Vec<GraphNode>,
}

impl Trail {
    /// A read of a cell of hash `cell` along it, `later` giving the hash of
    /// each of its later ones.
    fn hash(&self, cell: u64, later: impl Fn(GraphNode) -> u64) -> u64 {
        if self.indexes.is_empty() && self.later.is_empty() {
            return cell;
        }
        let later: Vec<u64> = self.later.iter().map(|&n| later(n)).collect();
        hash_of((cell, "at", &self.indexes, later))
    }
}

impl<'a, 'c> Signer<'a, 'c> {
    fn new(
        g: &'a TemplateGraph,
        d: &'a Defined,
        c: CompiledRef<'c>,
        rename: &'a dyn Fn(&str) -> String,
    ) -> Self {
        let n = g.nodes.len();
        let mut types = vec![ValueType::Number; n];
        for &(s, ty) in &g.typed {
            types[d.cell_of(s).index()] = ty;
        }
        let mut signer = Signer {
            g,
            d,
            c,
            rename,
            engine: Engine::new(),
            types,
            seeded: HashMap::default(),
            sources: HashMap::default(),
            hashes: vec![None; n],
            named: HashMap::default(),
            picks: HashMap::default(),
            later: HashMap::default(),
            counts: HashMap::default(),
        };
        for &(t, e) in &g.repeats {
            let row = c.plans.templates[t.index()].row(e);
            if let (Body::Repeat { template }, Some(count)) =
                (&row.body, row.component_type.count_prop())
            {
                signer.counts.insert(*template, g.port(t, e, count));
            }
        }
        for (n, def) in &g.later {
            if let Def::Alias(to) = *def {
                signer.later.entry(*n).or_default().push(to);
            }
        }
        // Seeds read the types the nodes declare, before an operator's
        // output is typed by what it makes.
        signer.seed();
        for s in GraphNode::below(n) {
            let makes_math = match &g.defs[s.index()] {
                Def::Op(op) => match **op {
                    // A lowered math's expression keeps its port's type.
                    GraphOp::Template(i) => !g.templates[i as usize].blank,
                    GraphOp::Spec(OpSpec::Sym(kind)) => kind.makes_math(),
                    GraphOp::Spec(_) => false,
                },
                _ => false,
            };
            if makes_math && d.defines(s) {
                signer.types[d.cell_of(s).index()] = ValueType::Math;
            }
        }
        let keys = &c.plans.keys;
        for s in GraphNode::below(n) {
            if !signer.is_essential_def(s) {
                continue;
            }
            let NodeKind::Port { elem, port } = g.nodes[s.index()].kind else {
                unreachable!("an essential value is an element's port")
            };
            let t = g.nodes[s.index()].template;
            let key = c.plans.templates[t.index()].sealed.elems[elem.index()].key;
            let prop = keys
                .prop_key(key, port)
                .unwrap_or_else(|| format!("(hidden {port})"));
            signer
                .named
                .insert(d.cell_of(s), (rename(keys.key_text(key)), prop));
        }
        signer
    }

    /// The cell a seed takes its value from: `from`'s, or for a counted
    /// value (a copy of the number the build counted) the number itself.
    fn seed_source(&self, from: GraphNode) -> GraphNode {
        let cell = self.d.cell_of(from);
        if let Def::Op(op) = &self.g.defs[self.d.def(cell).index()]
            && matches!(**op, GraphOp::Spec(OpSpec::Copy))
            && op.inputs().len() == 1
            && self.g.counted.iter().any(|&s| self.d.cell_of(s) == cell)
        {
            return self.d.cell_of(op.inputs()[0]);
        }
        cell
    }

    /// What the seeds give: each seeded cell takes its source cell's value,
    /// a number as the expression emit imports it as.
    fn seed(&mut self) {
        for &(s, from) in &self.g.seeds {
            let src = self.seed_source(from);
            let seed = match self.value(src) {
                // A copy with state's (ADR 0056): its source's value as it is.
                v if self.g.copied_seeds.contains(&s) => v,
                Value::Raw(v) if self.types[src.index()] == ValueType::Math || v.is_nan() => {
                    Value::Raw(v)
                }
                Value::Raw(v) => Value::Expr(template_text(&Tree::<u32>::Num(v))),
                expr => expr,
            };
            self.seeded.insert(self.d.cell_of(s), seed);
            self.sources.insert(self.d.cell_of(s), from);
        }
    }

    fn sign(mut self) -> Signature {
        let g = self.g;
        let mut found: Vec<Found> = Vec::new();
        for (ci, comp) in g.comps.iter().enumerate() {
            let (ty, np) = (comp.component_type, comp.n_public as usize);
            let interactive: Vec<usize> = (0..np).filter(|&pi| self.signs(ci, pi)).collect();
            // A choice made at load is an input of its own: its picks.
            if (interactive.is_empty() && !ty.chooses_at_load())
                || self.comp_key(ci) == ElemKey::NONE
            {
                continue;
            }
            let mut seeds: Vec<(String, GraphNode, Trail)> = interactive
                .iter()
                .map(|&pi| self.seed_of(prop_label(ty, np, pi), ci, pi))
                .collect();
            // What an action reads: what an answer submits and what an
            // updateValue sets.
            for pi in 0..np {
                if ty.is_read_by_action_prop(pi) && !interactive.contains(&pi) {
                    seeds.push(self.seed_of(prop_label(ty, np, pi), ci, pi));
                }
            }
            // Whether it exists or can be acted on: the hide of it and its
            // ancestors, the cases, conditionals and repeats around it.
            let mut a = ci;
            loop {
                let ac = g.comps[a];
                let (aty, anp) = (ac.component_type, ac.n_public as usize);
                let label = |s: &Self, p: &str| format!("{p}@{}", s.ancestor_label(a));
                // A `hide` that is constantly false or missing (which hides
                // nothing, VALUES-1.3) decides nothing, so a container that could
                // hide but never does (a `<section>` wrapped around an
                // input) leaves the derivation as it was.
                if let Some(h) = aty.prop_index("hide") {
                    let cell = self.prop_cell(a, h);
                    let never = self.is_const(cell)
                        && matches!(self.value(cell), Value::Raw(v) if v == 0.0 || v.is_nan());
                    if !never {
                        seeds.push(self.seed_of(label(&self, "hide"), a, h));
                    }
                }
                // What a structure around it names: a gate's `active`, a
                // choice's `choice`, and every prop of a repeat.
                let named = match aty.structure_kind() {
                    Some(StructureKind::Gate { active: pi })
                    | Some(StructureKind::Transparent { choice: Some(pi) }) => pi..pi + 1,
                    Some(StructureKind::Repeat { .. }) => 0..anp,
                    Some(StructureKind::Transparent { choice: None }) | None => 0..0,
                };
                for pi in named {
                    seeds.push(self.seed_of(label(&self, &prop_label(aty, anp, pi)), a, pi));
                }
                if ac.parent == u32::MAX {
                    break;
                }
                a = ac.parent as usize;
            }
            let later: Vec<GraphNode> = (seeds.iter())
                .flat_map(|(_, _, trail)| trail.later.iter().map(|&n| self.d.cell_of(n)))
                .collect();
            seeds.extend((later.into_iter()).map(|n| ("later".to_string(), n, Trail::default())));
            found.push((ci, seeds, interactive.len()));
        }
        let closures: Vec<BTreeSet<GraphNode>> = found
            .iter()
            .map(|(_, seeds, _)| self.essential_leaves(seeds.iter().map(|s| s.1)))
            .collect();
        let mut reached: HashMap<GraphNode, u32> = HashMap::default();
        for leaves in &closures {
            for &l in leaves {
                *reached.entry(l).or_default() += 1;
            }
        }
        self.hash_all(found.iter().flat_map(|f| &f.1).map(|s| s.1));
        let mut sig = Signature::default();
        for ((ci, seeds, n_interactive), leaves) in found.iter().zip(&closures) {
            let ci = *ci;
            // A default is the input's starting value only when it is one
            // of the input's props itself, no operator around the input
            // mixes it into anything else, and no other input reaches it.
            let own: BTreeSet<GraphNode> = seeds[..*n_interactive].iter().map(|s| s.1).gathered();
            let mixed = self.read_by_ops(seeds.iter().map(|s| s.1));
            let starting =
                |l: GraphNode| reached[&l] == 1 && own.contains(&l) && !mixed.contains(&l);
            let comp = g.comps[ci];
            let (ty, np) = (comp.component_type, comp.n_public as usize);
            let mut h = DefaultHasher::new();
            for (label, cell, trail) in seeds {
                label.hash(&mut h);
                let cell = self.hash(*cell);
                // The later ones are seeds of their own.
                trail.hash(cell, |_| 0).hash(&mut h);
            }
            let node = comp.elem.map_or(NodeId::NONE, |(t, e)| {
                (self.c.dast).original(self.c.plans.templates[t.index()].row(e).node)
            });
            let input = Input {
                node,
                tag: ty.tag(),
                props: (0..np)
                    .filter(|&pi| self.signs(ci, pi))
                    .map(|pi| {
                        (
                            prop_label(ty, np, pi),
                            self.types[self.prop_cell(ci, pi).index()],
                        )
                    })
                    .gathered(),
                domain: self.domain(ci),
                derivation: h.finish(),
                defaults: leaves
                    .iter()
                    .map(|&l| (self.named[&l].clone(), (self.default_hash(l), starting(l))))
                    .gathered(),
            };
            let key = self.key(self.comp_key(ci));
            sig.inputs.entry(key).or_insert(input);
        }
        sig
    }

    /// Whether prop `pi` of the component at `ci` is one of the signature's
    /// inputs: an input prop, except an anchor that holds no state, a
    /// constant with no graph above it (ADR 0047).
    fn signs(&self, ci: usize, pi: usize) -> bool {
        let comp = self.g.comps[ci];
        let (ty, np) = (comp.component_type, comp.n_public as usize);
        ty.is_input_prop(np, pi)
            && (!ty.anchor_props().is_some_and(|a| a.contains(&pi))
                || !self
                    .essential_leaves(std::iter::once(self.prop_cell(ci, pi)))
                    .is_empty())
    }

    /// The stable key of the component at `ci`; NONE for one no element
    /// makes.
    fn comp_key(&self, ci: usize) -> ElemKey {
        self.g.comps[ci].elem.map_or(ElemKey::NONE, |(t, e)| {
            self.c.plans.templates[t.index()].sealed.elems[e.index()].key
        })
    }

    /// The cell of prop `pi` of the component at `ci`.
    fn prop_cell(&self, ci: usize, pi: usize) -> GraphNode {
        self.d.cell_of(self.g.comps[ci].base.offset(pi))
    }

    /// Whether node `s` defines an essential cell: a given value a
    /// student's action can write.
    fn is_essential_def(&self, s: GraphNode) -> bool {
        self.d.defines(s)
            && matches!(self.g.defs[s.index()], Def::Given(_))
            && self.d.essential[s.index()]
    }

    fn is_essential(&self, cell: GraphNode) -> bool {
        self.is_essential_def(self.d.def(cell))
    }

    /// Whether `cell` is a constant: a constant, or a given value no
    /// student's action can write.
    fn is_const(&self, cell: GraphNode) -> bool {
        let def = self.d.def(cell);
        match self.g.defs[def.index()] {
            Def::Const(_) => true,
            Def::Given(_) => !self.d.essential[def.index()],
            _ => false,
        }
    }

    /// The operator node computing `cell`, and which of its outputs the
    /// cell is; none for an essential cell or a constant.
    fn producer(&self, cell: GraphNode) -> Option<(GraphNode, u8)> {
        let def = self.d.def(cell);
        match self.g.defs[def.index()] {
            Def::Op(..) => Some((def, 0)),
            Def::VecOut(head, k) => Some((self.d.def(self.d.cell_of(head)), k)),
            _ => None,
        }
    }

    /// The cells operator node `op` reads, in its order.
    fn op_inputs(&self, op: GraphNode) -> Vec<GraphNode> {
        let Def::Op(o) = &self.g.defs[op.index()] else {
            unreachable!("an operator node")
        };
        let inputs = o.inputs();
        inputs.iter().map(|&s| self.d.cell_of(s)).collect()
    }

    /// How operator node `op` reads each of its inputs, in its order.
    fn trails(&self, op: GraphNode) -> Vec<Trail> {
        let Def::Op(o) = &self.g.defs[op.index()] else {
            unreachable!("an operator node")
        };
        let inputs = o.inputs();
        (inputs.iter()).map(|&s| self.trail(Some(op), s)).collect()
    }

    /// How a read of `slot`, by `reader` if a node makes it, gets to its
    /// cell.
    fn trail(&self, reader: Option<GraphNode>, slot: GraphNode) -> Trail {
        let mut trail = Trail::default();
        let (mut from, mut at) = (reader, slot);
        loop {
            if let Some(from) = from
                && let Some(&need) = self.g.read_needs.get(&(from, at))
                && let Need::All(conds) = &self.g.needs[need as usize]
            {
                for c in conds {
                    trail.indexes.push(index_hash(&c.terms));
                    // Whether the index names anything.
                    match c.count {
                        Count::Node(n) => trail.later.push(n),
                        Count::Fixed(n) => trail.indexes.push(u64::from(n)),
                        Count::Picks(_) => {}
                    }
                }
            }
            // One of every iteration (a sum) takes as many as there are.
            if let Some(from) = from {
                let mut inner = Some(self.g.nodes[at.index()].template);
                for coord in self.g.label(from, at).iter().rev() {
                    let Some(t) = inner else { break };
                    if *coord == Coord::Reset {
                        trail.later.extend(self.counts.get(&t));
                    }
                    inner = self.g.parent[t.index()];
                }
            }
            trail
                .later
                .extend(self.later.get(&at).into_iter().flatten());
            let Def::Alias(next) = self.g.defs[at.index()] else {
                return trail;
            };
            (from, at) = (Some(at), next);
        }
    }

    /// Prop `pi` of the component at `ci` as a seed of a derivation.
    fn seed_of(&self, label: String, ci: usize, pi: usize) -> (String, GraphNode, Trail) {
        let slot = self.g.comps[ci].base.offset(pi);
        (label, self.d.cell_of(slot), self.trail(None, slot))
    }

    /// The cells of the flags that hold `cell`, each once.
    fn flags(&self, cell: GraphNode) -> Vec<GraphNode> {
        let mut flags = Vec::new();
        for &f in self.d.flags(cell) {
            let f = self.d.cell_of(f);
            if !flags.contains(&f) {
                flags.push(f);
            }
        }
        flags
    }

    /// What `cell` needs: its operator's inputs, then its flags.
    fn needs(&self, cell: GraphNode) -> Vec<GraphNode> {
        let mut all = Vec::new();
        if let Some((op, _)) = self.producer(cell) {
            all = self.op_inputs(op);
            for trail in self.trails(op) {
                all.extend(trail.later.iter().map(|&n| self.d.cell_of(n)));
            }
        }
        all.extend(self.flags(cell));
        all
    }

    /// A cell's value as emit sets it, for a cell no operator computes:
    /// its definition's, a math one by its text, unless a seed replaced
    /// it.
    fn value(&mut self, cell: GraphNode) -> Value {
        if let Some(v) = self.seeded.get(&cell) {
            return v.clone();
        }
        let def = self.d.def(cell);
        match self.g.defs[def.index()] {
            Def::Given(k) | Def::Const(k) => match k.get() {
                Some(v) => Value::Raw(v),
                None => match self.g.math.get(&def) {
                    Some(origin) => Value::Expr(self.math_text(origin)),
                    None => Value::Raw(f64::NAN),
                },
            },
            _ => Value::Raw(f64::NAN),
        }
    }

    /// The text of a math value, as the engine prints the handle a build
    /// makes of it.
    fn math_text(&mut self, origin: &MathOrigin) -> String {
        let h = math_handle(&mut self.engine, self.c, origin);
        self.engine.text(h)
    }

    /// How a seed names ancestor `a`: its key, or its type for one no
    /// element makes.
    fn ancestor_label(&self, a: usize) -> String {
        match self.comp_key(a) {
            ElemKey::NONE => self.g.comps[a].component_type.tag().to_string(),
            key => self.key(key),
        }
    }

    /// A key's text, renamed.
    fn key(&self, key: ElemKey) -> String {
        (self.rename)(self.c.plans.keys.key_text(key))
    }

    /// A string by its id: the source's, or one the compile added.
    fn string(&self, id: StrId) -> &str {
        let strings = &self.c.dast.strings;
        match id.index().checked_sub(strings.len()) {
            None => strings.get(id),
            Some(extra) => &self.c.plans.extra_strings[extra],
        }
    }

    /// The essential cells the closure of `seeds` reads.
    fn essential_leaves(&self, seeds: impl Iterator<Item = GraphNode>) -> BTreeSet<GraphNode> {
        let mut leaves = BTreeSet::new();
        let mut seen: HashSet<GraphNode> = HashSet::default();
        let mut stack: Vec<GraphNode> = seeds.collect();
        while let Some(cell) = stack.pop() {
            if !seen.insert(cell) {
                continue;
            }
            if self.is_essential(cell) {
                leaves.insert(cell);
            }
            stack.extend(self.needs(cell));
        }
        leaves
    }

    /// The essential cells an operator in the closure of `seeds` reads.
    fn read_by_ops(&self, seeds: impl Iterator<Item = GraphNode>) -> BTreeSet<GraphNode> {
        let mut read = BTreeSet::new();
        let mut seen: HashSet<GraphNode> = HashSet::default();
        let mut stack: Vec<GraphNode> = seeds.collect();
        while let Some(cell) = stack.pop() {
            if !seen.insert(cell) {
                continue;
            }
            for i in self.needs(cell) {
                if self.is_essential(i) {
                    read.insert(i);
                }
                stack.push(i);
            }
        }
        read
    }

    /// A cell's hash: what it is, never where it is, and what holds it.
    fn hash(&mut self, cell: GraphNode) -> u64 {
        if self.hashes[cell.index()].is_none() {
            self.hash_all(std::iter::once(cell));
        }
        self.hashes[cell.index()].unwrap()
    }

    /// Find the hash of each of `cells` and of what it reads.
    fn hash_all(&mut self, cells: impl Iterator<Item = GraphNode>) {
        let (members, ends) = super::cycles::components(self.g.nodes.len(), cells, |c| match self
            .hashes[c.index()]
        {
            Some(_) => Vec::new(),
            None => self.needs(c),
        });
        let mut from = 0;
        for end in ends {
            let cells = &members[from..end];
            from = end;
            if let &[c] = cells
                && (self.hashes[c.index()].is_some() || !self.needs(c).contains(&c))
            {
                if self.hashes[c.index()].is_none() {
                    let own = self.own_hash(c);
                    self.hashes[c.index()] = Some(self.hash_with(c, own));
                }
                continue;
            }
            self.hash_loop(cells);
        }
    }

    /// Find the hashes of `cells`, which read each other: an iteration that
    /// reads the one before it (`$c[$i-1]` in `c`). Each is what it is and
    /// reads, a few reads deep, with what all of them are, so none says
    /// which was reached first.
    fn hash_loop(&mut self, cells: &[GraphNode]) {
        let own: Vec<u64> = cells.iter().map(|&c| self.own_hash(c)).collect();
        for &c in cells {
            self.hashes[c.index()] = Some(0);
        }
        for _ in 0..cells.len().min(8) {
            let next: Vec<u64> = (cells.iter().zip(&own))
                .map(|(&c, &own)| self.hash_with(c, own))
                .collect();
            for (c, h) in cells.iter().zip(next) {
                self.hashes[c.index()] = Some(h);
            }
        }
        let all: BTreeSet<Option<u64>> = cells.iter().map(|c| self.hashes[c.index()]).gathered();
        for &c in cells {
            self.hashes[c.index()] = Some(hash_of((self.hashes[c.index()], &all, cells.len())));
        }
    }

    /// The hash of cell `c` from `own`, its own ([`Self::own_hash`]), and the
    /// hashes of what it reads and of what holds it.
    fn hash_with(&self, c: GraphNode, own: u64) -> u64 {
        let hash = |cells: &[GraphNode]| -> Vec<u64> {
            cells
                .iter()
                .map(|&i| self.hashes[i.index()].unwrap())
                .collect()
        };
        let what = match self.producer(c) {
            Some((op, k)) if !self.is_essential(c) && !self.is_const(c) => {
                let ins: Vec<u64> = (self.op_inputs(op).iter().zip(self.trails(op)))
                    .map(|(&i, trail)| {
                        let at = |n: GraphNode| self.hashes[n.index()].unwrap();
                        trail.hash(at(i), |n| at(self.d.cell_of(n)))
                    })
                    .collect();
                // A `ChoiceIndex`'s count of choices (its second input) is
                // the input's domain, which condition 1 compares.
                let ins = match &self.g.defs[op.index()] {
                    Def::Op(planned) if matches!(**planned, GraphOp::Spec(OpSpec::ChoiceIndex)) => {
                        &ins[..1]
                    }
                    _ => &ins[..],
                };
                hash_of(("d", own, k, ins))
            }
            _ => own,
        };
        let holds = hash(&self.flags(c));
        let through: Vec<u64> = (self.d.flags(c).iter())
            .flat_map(|&f| self.trail(Some(self.d.def(c)), f).indexes)
            .collect();
        if holds.is_empty() {
            what
        } else {
            hash_of((what, "held", holds, through))
        }
    }

    /// The hash of cell `c` but for what it reads: an operator's, an
    /// essential cell's name or a constant's value.
    fn own_hash(&mut self, c: GraphNode) -> u64 {
        if self.is_essential(c) {
            hash_of(("e", &self.named[&c], self.types[c.index()] as u8))
        } else if self.is_const(c) {
            let v = self.value(c);
            if let Some(told) = self.recorded(c, &v) {
                return hash_of(("f", told));
            }
            hash_of(("f", self.value_hash(c, &v)))
        } else if let Some((op, _)) = self.producer(c) {
            self.op_hash(op, &self.op_inputs(op))
        } else {
            hash_of("unwritten")
        }
    }

    /// What a response tells a host its value is, without the name after
    /// it (`math m`): a name is not what an answer records.
    fn recorded(&self, c: GraphNode, v: &Value) -> Option<String> {
        let node = self.g.nodes[self.d.def(c).index()];
        let NodeKind::Port { elem, port } = node.kind else {
            return None;
        };
        let ty = self.c.plans.templates[node.template.index()]
            .row(elem)
            .component_type;
        let Value::Raw(v) = *v else { return None };
        if !ty.plays(crate::components::Role::Response)
            || ty.prop_index("recorded") != Some(port as usize)
            || v.is_nan()
        {
            return None;
        }
        let told = self.string(StrId::from_value(v));
        let parts = if told.starts_with("each ") { 2 } else { 1 };
        Some(told.split(' ').take(parts).collect::<Vec<_>>().join(" "))
    }

    /// An operator as what it computes: its kind, and for a symbolic
    /// template its text with leaves numbered by input, as the engine
    /// prints it.
    fn op_hash(&mut self, op: GraphNode, inputs: &[GraphNode]) -> u64 {
        let Def::Op(planned) = &self.g.defs[op.index()] else {
            unreachable!("an operator node")
        };
        match **planned {
            GraphOp::Template(i) => {
                let template = &self.g.templates[i as usize];
                let TemplateOp { post, blank, .. } = template;
                // A lowered math's value comes first, before the leaves.
                let inputs = if *blank { &inputs[1..] } else { inputs };
                // Leaf k is input k: numbered by the first input of its
                // cell.
                let tree = template
                    .tree(self.c, &mut self.engine, &mut |k| {
                        inputs
                            .iter()
                            .position(|&x| x == inputs[k as usize])
                            .map_or(u32::MAX, |p| p as u32)
                    })
                    .expect("a symbolic template parses");
                hash_of((
                    if *blank {
                        "instantiate blank"
                    } else {
                        "instantiate"
                    },
                    canonical_leaves(&template_text(&tree)),
                    *post,
                ))
            }
            GraphOp::Spec(OpSpec::Sym(kind)) => hash_of(format!("{kind:?}")),
            GraphOp::Spec(OpSpec::Vec(v)) => hash_of(format!("{v:?}")),
            GraphOp::Spec(spec) => hash_of(format!("{spec:?}")),
        }
    }

    /// A value as what it means: a number's bits, a string's text, an
    /// expression's text.
    fn value_hash(&self, cell: GraphNode, v: &Value) -> u64 {
        let v = match v {
            Value::Expr(text) => return hash_of(("m", text)),
            Value::Raw(v) => *v,
        };
        if v.is_nan() {
            return hash_of(bits(v));
        }
        match self.types[cell.index()] {
            ValueType::Number => hash_of(bits(v)),
            ValueType::Text => hash_of(("t", self.string(StrId::from_value(v)))),
            // A math value with a known number is no handle the compile
            // made: as a number.
            ValueType::Math => hash_of(bits(v)),
        }
    }

    /// The hash of essential `cell`'s default.
    fn default_hash(&mut self, cell: GraphNode) -> u64 {
        let v = self.value(cell);
        let h = self.value_hash(cell, &v);
        // One the compile doesn't know is what its source computes.
        if let Value::Raw(v) = v
            && v.is_nan()
            && let Some(&from) = self.sources.get(&cell)
        {
            return hash_of((h, self.hash_along(from)));
        }
        h
    }

    /// The hash of what a read of `slot` takes, along its trail.
    fn hash_along(&mut self, slot: GraphNode) -> u64 {
        let trail = self.trail(None, slot);
        let cells: Vec<GraphNode> = (trail.later.iter())
            .chain([&slot])
            .map(|&n| self.d.cell_of(n))
            .collect();
        self.hash_all(cells.into_iter());
        let at = |n: GraphNode| self.hashes[self.d.cell_of(n).index()].unwrap();
        trail.hash(at(slot), at)
    }

    /// What the choice at `k` shows by reference: what decides its text, and
    /// each value in it.
    fn shown_in(&mut self, k: usize) -> Vec<u64> {
        let mut shown = Vec::new();
        for c in 0..self.g.comps.len() {
            let mut a = c;
            while a != k && self.g.comps[a].parent != u32::MAX {
                a = self.g.comps[a].parent as usize;
            }
            if a != k {
                continue;
            }
            let comp = self.g.comps[c];
            for prop in ["text", "value", "expr", "latex", "source"] {
                if let Some(pi) = comp.component_type.prop_index(prop)
                    && pi < comp.n_public as usize
                {
                    shown.push(self.hash_along(comp.base.offset(pi)));
                }
            }
        }
        shown
    }

    /// The values a request on the input at `ci` can take.
    fn domain(&mut self, ci: usize) -> Domain {
        let g = self.g;
        let ty = g.comps[ci].component_type;
        match ty {
            _ if ty.chooses_at_load() => {
                let key = self.comp_key(ci);
                let templates = &self.c.plans.templates;
                let def =
                    self.c.plans.choices.iter().find(|d| {
                        templates[d.at.0.index()].sealed.elems[d.at.1.index()].key == key
                    });
                if let Some(def) = def {
                    return Domain::Options {
                        // As the keys of what they hold begin (`s[a].p`), so a
                        // recorded rename of an option reaches them.
                        keys: (def.branch_keys.iter())
                            .map(|k| {
                                let select = self.c.plans.keys.key_text(key);
                                (self.rename)(&format!("{select}[{k}]"))
                            })
                            .collect(),
                        weights: def.weights.iter().map(|&w| bits(w)).collect(),
                        num_to_select: self.picks.get(&def.at).copied().unwrap_or(0),
                        with_replacement: def.with_replacement,
                    };
                }
                return Domain::Any;
            }
            // An index into its choices, its children.
            _ if matches!(ty.response(), Some(ResponseKind::Index(_))) => {
                let d = self.c.dast;
                return Domain::Choices(
                    (0..g.comps.len())
                        .filter(|&k| g.comps[k].parent as usize == ci)
                        .map(|k| {
                            let key = match self.comp_key(k) {
                                ElemKey::NONE => String::new(),
                                key => self.key(key),
                            };
                            let content = g.comps[k].elem.map_or(0, |(t, e)| {
                                let node = self.c.plans.templates[t.index()].row(e).node;
                                if node == NodeId::NONE {
                                    0
                                } else {
                                    hash_of((dast_text(d, node), self.shown_in(k)))
                                }
                            });
                            (key, content)
                        })
                        .collect(),
                );
            }
            // A graph's own view.
            _ if ty.graph_bounds().is_some() => return Domain::Any,
            _ => {}
        }
        // Inside a graph: its bounds as the author set them.
        let mut a = g.comps[ci].parent;
        let bounds = loop {
            if a == u32::MAX {
                return Domain::Any;
            }
            if let Some(bounds) = g.comps[a as usize].component_type.graph_bounds() {
                break bounds;
            }
            a = g.comps[a as usize].parent;
        };
        let a = a as usize;
        let bounds: Vec<GraphNode> = bounds.iter().map(|&pi| self.prop_cell(a, pi)).collect();
        let graph_key = self.key(self.comp_key(a));
        let mut literal = Some(Vec::with_capacity(4));
        for &bound in &bounds {
            let own = self.is_essential(bound) && self.named[&bound].0 == graph_key;
            if own || self.is_const(bound) {
                let v = match self.value(bound) {
                    Value::Raw(v) => v,
                    Value::Expr(_) => f64::NAN,
                };
                if let Some(l) = literal.as_mut() {
                    l.push(v);
                }
            } else {
                literal = None;
            }
        }
        if let Some(v) = literal {
            return Domain::Bounds([v[0], v[1], v[2], v[3]]);
        }
        let mut h = DefaultHasher::new();
        for &bound in &bounds {
            self.hash(bound).hash(&mut h);
        }
        for l in self.essential_leaves(bounds.into_iter()) {
            self.named[&l].hash(&mut h);
            self.default_hash(l).hash(&mut h);
        }
        Domain::BoundsBy(h.finish())
    }
}

/// An index as what it says, its constants one.
fn index_hash(terms: &[IndexTerm]) -> u64 {
    let (mut by, mut rest) = (0, Vec::new());
    for term in terms {
        match term {
            IndexTerm::Const(k) => by += k,
            // Its cell is read by what it chooses.
            IndexTerm::Cell(..) => {}
            term => rest.push(hash_of(term)),
        }
    }
    rest.order();
    hash_of((by, rest))
}
