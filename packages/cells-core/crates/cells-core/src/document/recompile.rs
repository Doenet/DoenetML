//! A document compiled again while a reader works in it (#3847): a change
//! that takes a collection past what an element was compiled to read of it
//! has the element compiled to read more, and what the session holds goes
//! over to the new compile.
//!
//! The source is the same, so its nodes, its strings and its styles are,
//! and a scope keeps its id: what is known by those (a view's element ids,
//! an action's targets) needs nothing. What a compile numbers is its
//! elements' keys, their slots and the strings it adds, and each is carried
//! by what names it in every compile: a key by its text, a slot by its
//! element's key and its prop ([`Keys::prop_key`]), as saved state names
//! them.
//!
//! The document is left as it was until the new build is whole, and is so
//! when anything fails. What a reader did that has no place in the new
//! compile is such a failure, never dropped.

use crate::order::InOrder as _;
use std::sync::Arc;

use super::load::settle;
use super::{Document, Loaded};
use crate::Error;
use crate::build::{ScopeId, TemplateSlot};
use crate::compile::Compiled;
use crate::compile::ir::{Body, ElemId, ElemKey, Template, TemplateId};
use crate::compile::keys::Keys;
use crate::dast::NodeId;
use crate::fx::{HashMap, HashSet};
use crate::program::Typed;
use crate::session::Session;

/// The most compiles one change may take: each lets a list grow that an
/// earlier one cut short, so a document needs one per list that is made
/// from a longer one.
const MAX_COMPILES: usize = 4;

/// Where an element is: its template and its place there.
type At = (TemplateId, ElemId);

/// What one compile numbers, by what names it in another.
pub(super) struct Carry<'c> {
    old: &'c Compiled,
    new: &'c Compiled,
    /// Each new key by its text, and the element it names.
    new_keys: HashMap<&'c str, ElemKey>,
    new_at: HashMap<ElemKey, At>,
    /// The old elements whose ports the new compile numbers alike.
    alike: HashSet<ElemKey>,
    /// The template each scope of the session is an instance of, in each
    /// compile; None for one it has no place for.
    old_template: Vec<Option<TemplateId>>,
    new_template: Vec<Option<TemplateId>>,
    /// Each scope's (parent, node, position) in the new compile.
    scopes: Vec<Option<(ScopeId, NodeId, u32)>>,
}

/// The body of each repeat and the branches of each choice, by the template
/// it is in and the node its scopes are keyed by.
enum Under {
    Repeat(TemplateId),
    Choice {
        reactive: bool,
        branches: Vec<TemplateId>,
    },
}

fn bodies(c: &Compiled) -> HashMap<(TemplateId, NodeId), Under> {
    let mut out = HashMap::default();
    for t in TemplateId::below(c.plans.templates.len()) {
        for (e, el) in c.plans.templates[t.index()].elems.iter().enumerate() {
            let under = match &el.body {
                Body::Repeat { template } => Under::Repeat(*template),
                Body::Choice(ci) => {
                    let def = &c.plans.choices[ci.index()];
                    Under::Choice {
                        reactive: def.reactive,
                        branches: def.branches.clone(),
                    }
                }
                _ => continue,
            };
            let node = c.plans.repeat_node(t, ElemId::from_index(e));
            out.insert((t, node), under);
        }
    }
    out
}

/// The template a scope of position `k` under `node` in `parent` is of.
fn template_of(
    bodies: &HashMap<(TemplateId, NodeId), Under>,
    parent: TemplateId,
    node: NodeId,
    k: u32,
) -> Option<TemplateId> {
    match bodies.get(&(parent, node))? {
        Under::Repeat(t) => Some(*t),
        Under::Choice { reactive, branches } => {
            let b = if *reactive {
                k.checked_sub(1)?
            } else {
                k >> crate::compile::keys::PICK_SHIFT
            };
            branches.get(b as usize).copied()
        }
    }
}

impl<'c> Carry<'c> {
    fn new(old: &'c Compiled, new: &'c Compiled, session: &Session) -> Self {
        let mut new_at = HashMap::default();
        for t in TemplateId::below(new.plans.templates.len()) {
            for (e, s) in new.plans.templates[t.index()]
                .sealed
                .elems
                .iter()
                .enumerate()
            {
                new_at.insert(s.key, (t, ElemId::from_index(e)));
            }
        }
        let mut carry = Carry {
            old,
            new,
            new_keys: new.plans.keys.by_text(),
            new_at,
            alike: HashSet::default(),
            old_template: vec![Some(TemplateId::new(0))],
            new_template: vec![Some(TemplateId::new(0))],
            scopes: vec![Some((ScopeId::NONE, NodeId::NONE, 0))],
        };
        let (old_hidden, new_hidden) =
            (old.plans.keys.hidden_names(), new.plans.keys.hidden_names());
        for t in &old.plans.templates {
            for (e, s) in t.sealed.elems.iter().enumerate() {
                let alike = carry.key(s.key).is_some_and(|to| {
                    let (u, f) = carry.new_at[&to];
                    let ports = |t: &Template, e: ElemId| t.tables.plans[e.index()].props.len();
                    old.plans.keys.public_ports(s.key) == new.plans.keys.public_ports(to)
                        && ports(t, ElemId::from_index(e))
                            == ports(&new.plans.templates[u.index()], f)
                        && old_hidden.get(&s.key) == new_hidden.get(&to)
                });
                if alike {
                    carry.alike.insert(s.key);
                }
            }
        }
        let (old_bodies, new_bodies) = (bodies(old), bodies(new));
        // A scope comes after the one it is in.
        for s in 1..session.scopes.len() {
            let (parent, node, k) = session.scopes[ScopeId::from_index(s)];
            let p = parent.index();
            let was = carry.old_template[p].and_then(|t| template_of(&old_bodies, t, node, k));
            let now = carry.node(node);
            let is = now
                .zip(carry.new_template[p])
                .and_then(|(node, t)| template_of(&new_bodies, t, node, k));
            carry.old_template.push(was);
            carry.new_template.push(is);
            carry
                .scopes
                .push(now.filter(|_| is.is_some()).map(|node| (parent, node, k)));
        }
        carry
    }

    fn old_keys(&self) -> &Keys {
        &self.old.plans.keys
    }

    /// The new compile's key for `key`.
    pub(super) fn key(&self, key: ElemKey) -> Option<ElemKey> {
        self.new_keys.get(self.old_keys().key_text(key)).copied()
    }

    /// The node an owner of scopes is known by in the new compile: a node
    /// of the source is itself, one made of a key is made of the new key.
    fn node(&self, node: NodeId) -> Option<NodeId> {
        if node == NodeId::NONE {
            return Some(node);
        }
        match crate::compile::ir::owner_key(node) {
            None => Some(node),
            Some(key) => Some(crate::compile::ir::owner_node(NodeId::NONE, self.key(key)?)),
        }
    }

    /// The new key and port of port `port` of `key`.
    pub(super) fn port(&self, key: ElemKey, port: u32) -> Option<(ElemKey, u32)> {
        let to = self.key(key)?;
        let (old, new) = (self.old_keys(), &self.new.plans.keys);
        if old.key_type(key) != new.key_type(to) {
            return None;
        }
        // An element the compiles made alike, as almost all are.
        if self.alike.contains(&key) {
            return Some((to, port));
        }
        let name = old.prop_key(key, port)?;
        Some((to, new.prop_named(to, &name)?))
    }

    /// The element and port old slot `slot` of `scope` is.
    fn old_port(&self, scope: ScopeId, slot: TemplateSlot) -> Option<(ElemKey, u32)> {
        let t = (*self.old_template.get(scope.index())?)?;
        let elems = &self.old.plans.templates[t.index()].sealed.elems;
        let e = elems
            .partition_point(|s| s.slot_off <= slot)
            .checked_sub(1)?;
        let s = elems[e];
        Some((s.key, (slot.index() - s.slot_off.index()) as u32))
    }

    /// The new slot of old slot `slot` of `scope`, one of the same type.
    pub(super) fn slot(&self, scope: ScopeId, slot: TemplateSlot) -> Option<TemplateSlot> {
        let (key, port) = self.old_port(scope, slot)?;
        let (key, port) = self.port(key, port)?;
        let (t, e) = *self.new_at.get(&key)?;
        if self.new_template.get(scope.index()).copied().flatten() != Some(t) {
            return None;
        }
        let sealed = &self.new.plans.templates[t.index()].sealed;
        let to = sealed.elems[e.index()].slot_off.offset(port as usize);
        let was = self.old_template[scope.index()]?;
        (sealed.types.get(to.index())? == &self.old.plans.port_type(was.index(), slot))
            .then_some(to)
    }

    /// Whether old slot `slot` of `scope` holds a string's id.
    fn holds_text(&self, scope: ScopeId, slot: TemplateSlot) -> bool {
        let Some(t) = self.old_template[scope.index()] else {
            return false;
        };
        if self.old.plans.port_type(t.index(), slot) == crate::compile::ir::PortType::Text {
            return true;
        }
        let Some((key, port)) = self.old_port(scope, slot) else {
            return false;
        };
        let ty = self.old_keys().key_type(key);
        self.old_keys()
            .prop_key(key, port)
            .is_some_and(|name| ty.saved_as_text(&name))
    }

    /// The id in the new compile's table of the string `v` is the id of in
    /// the old one's: the source's strings and what was typed keep theirs,
    /// those interned since load follow the compile's own, and one of the
    /// compile's own is interned.
    fn text(&self, v: f64, runtime: &mut Vec<String>) -> f64 {
        let source = self.old.dast.strings.len();
        if v.is_nan() || v < source as f64 || Typed::is_typed(v) {
            return v;
        }
        let k = v as usize - source;
        let (had, has) = (&self.old.plans.extra_strings, &self.new.plans.extra_strings);
        let first = source + has.len();
        if let Some(own) = had.get(k) {
            if let Some(at) = has.iter().position(|s| s == own) {
                return (source + at) as f64;
            }
            let at = runtime.iter().position(|s| s == own).unwrap_or_else(|| {
                runtime.push(own.clone());
                runtime.len() - 1
            });
            return (first + at) as f64;
        }
        (k - had.len() + first) as f64
    }

    /// The session `was` of the old compile, for a build of the new one.
    fn session(&self, was: &Session) -> crate::Result<Session> {
        let lost = || {
            Error::TooLarge(
                "a list this long has no place for something already entered".to_string(),
            )
        };
        let mut runtime_strings = was.runtime_strings.clone();
        let mut values: Vec<Vec<Option<f64>>> = vec![Vec::new(); was.values.len()];
        for (s, row) in was.values.iter().enumerate() {
            let scope = ScopeId::from_index(s);
            for (k, v) in row.iter().enumerate() {
                let Some(v) = *v else { continue };
                let slot = TemplateSlot::from_index(k);
                // One no reader changed starts as the new compile has it.
                let Some(to) = self.slot(scope, slot) else {
                    continue;
                };
                let v = if self.holds_text(scope, slot) {
                    self.text(v, &mut runtime_strings)
                } else {
                    v
                };
                let new = &mut values[s];
                if new.len() <= to.index() {
                    new.resize(to.index() + 1, None);
                }
                new[to.index()] = Some(v);
            }
        }
        let slot = |&(scope, slot): &(ScopeId, TemplateSlot)| {
            self.slot(scope, slot)
                .map(|to| (scope, to))
                .ok_or_else(lost)
        };
        let key =
            |(scope, key): (ScopeId, ElemKey)| self.key(key).map(|to| (scope, to)).ok_or_else(lost);
        let port = |(scope, key, at): (ScopeId, ElemKey, u32)| {
            self.port(key, at)
                .map(|(to, at)| (scope, to, at))
                .ok_or_else(lost)
        };
        let mut parked = HashMap::default();
        // In order, as a text may be interned.
        let mut waiting: Vec<_> = was.parked.iter().map(|(&at, &p)| (at, p)).collect();
        waiting.order_by_key(|&(at, _)| at);
        for ((scope, key, prop), mut p) in waiting {
            let keys = self.old_keys();
            if p.ty == crate::ValueType::Text
                || keys
                    .prop_key(key, prop)
                    .is_some_and(|name| keys.key_type(key).saved_as_text(&name))
            {
                p.value = self.text(p.value, &mut runtime_strings);
            }
            parked.insert(port((scope, key, prop))?, p);
        }
        let mut withheld = HashMap::default();
        #[allow(clippy::iter_over_hash_type, reason = "each goes over by itself")]
        for (&at, entry) in was.withheld.iter() {
            withheld.insert(port(at)?, entry.clone());
        }
        let mut typed = was.typed.clone();
        if typed.held().0 > 0 {
            Arc::make_mut(&mut typed).rekey(|owner| slot(&owner))?;
        }
        Ok(Session {
            scopes: was.scopes.rekeyed(&self.scopes),
            values: Arc::new(values),
            counts: Arc::new(was.counts.rekeyed(|node| self.node(node))),
            parked,
            withheld: Arc::new(withheld),
            touched: Arc::new(was.touched.iter().map(slot).collect::<crate::Result<_>>()?),
            submitted: Arc::new(
                was.submitted
                    .iter()
                    .map(|(at, &reads)| Ok((slot(at)?, reads)))
                    .collect::<crate::Result<_>>()?,
            ),
            made: Arc::new(
                was.made
                    .iter()
                    .copied()
                    .map(key)
                    .collect::<crate::Result<_>>()?,
            ),
            runtime_strings,
            typed,
            // The constants are the new compile's.
            pool: Arc::default(),
            ..was.clone()
        })
    }
}

impl Document {
    /// Take the change made to the document's cells, which `needs` says
    /// takes collections past what elements were compiled to read of them,
    /// in the document compiled again to read more. The document is left as
    /// it was on an error: when an element can't be compiled to read so
    /// many, or a collection still holds more. `past` are the elements past
    /// what they read before the change, which it doesn't answer for.
    pub(super) fn recompile_for_request(
        &mut self,
        past: &HashSet<NodeId>,
        mut found: Vec<(NodeId, u32)>,
        refused: &Error,
    ) -> crate::Result<u32> {
        let (Some(old), Some(options)) =
            (self.loaded.compiled.clone(), self.loaded.options.clone())
        else {
            return Err(refused.clone());
        };
        let mut needs = old.plans.live_needs.clone();
        let mut total = 0;
        for _ in 0..MAX_COMPILES {
            let mut roomy = needs.clone();
            crate::compile::add_needs(&mut needs, found.iter().copied());
            // Room to grow, where the element may have it, so that a list
            // that gains an item at a time is not compiled for each.
            crate::compile::add_needs(
                &mut roomy,
                found.iter().map(|&(node, n)| (node, with_room(n))),
            );
            let compiled = match self.compiled_as_whole(&old, &options, &roomy) {
                Some(c) => {
                    needs = roomy;
                    c
                }
                None => self
                    .compiled_as_whole(&old, &options, &needs)
                    .ok_or_else(|| refused.clone())?,
            };
            match self.settle_in(&old, &options, compiled, past)? {
                Settled::Taken(passes) => return Ok(total + passes),
                Settled::More(passes, more) => {
                    total += passes;
                    found = more;
                }
            }
        }
        Err(refused.clone())
    }

    /// Where an element is an error for a collection the load found too long
    /// for it, and the collection now may be shorter: the document compiled
    /// again with the element reading it, and how many passes that took.
    /// None, the document as it was, where none would be whole again.
    pub(super) fn recompile_for_shorter(&mut self) -> Option<u32> {
        if self.loaded.overfull.is_empty() {
            return None;
        }
        let old = self.loaded.compiled.clone()?;
        let options = self.loaded.options.clone()?;
        let past = self.past_cap();
        let mut needs = old.plans.live_needs.clone();
        needs
            .items
            .retain(|node, _| !self.loaded.overfull.contains(node));
        let mut total = 0;
        for _ in 0..MAX_COMPILES {
            let compiled = Self::compile(old.dast.clone(), &options, needs.clone()).ok()?;
            // Still too long for each: an error again.
            if errors(&compiled) >= errors(&old) {
                return None;
            }
            match self.settle_in(&old, &options, compiled, &past).ok()? {
                Settled::Taken(passes) => return Some(total + passes),
                Settled::More(passes, found) => {
                    total += passes;
                    if !crate::compile::add_needs(&mut needs, found) {
                        return None;
                    }
                }
            }
        }
        None
    }

    /// The document built from `compiled`, another compile of its source
    /// than `old`, with all its session holds; left as it was where a
    /// collection holds more than an element not in `past` reads, or on an
    /// error.
    fn settle_in(
        &mut self,
        old: &Compiled,
        options: &Arc<super::LoadOptions>,
        compiled: Arc<Compiled>,
        past: &HashSet<NodeId>,
    ) -> crate::Result<Settled> {
        let carry = Carry::new(old, &compiled, &self.session);
        let session = carry.session(&self.session)?;
        let counts = (*session.counts).clone();
        // The source's constants are known by the compile's numbers.
        // Every other handle stays, and a failed build only adds some.
        let constants = std::mem::take(&mut self.math.constants);
        let settled = settle(&compiled, &session, &mut self.math, counts, false);
        let (built, mut session, passes) = match settled {
            Ok(settled) => settled,
            Err(e) => {
                self.math.constants = constants;
                return Err(e.error);
            }
        };
        let found: Vec<_> = built
            .past_cap()
            .filter(|(node, ..)| !past.contains(node))
            .map(|(node, _, n)| (node, n.min(f64::from(u32::MAX)) as u32))
            .collect();
        if !found.is_empty() {
            self.math.constants = constants;
            return Ok(Settled::More(passes, found));
        }
        self.withhold(&built, &mut session, Some(&carry));
        self.forget_dropped(&built, &mut session);
        let mut loaded = Loaded::of(compiled.clone());
        loaded.literal_attrs = self.loaded.literal_attrs.clone();
        loaded.options = Some(options.clone());
        self.loaded = loaded;
        self.built = built;
        self.session = session;
        self.math.engine.mark_permanent();
        self.restyle_rebuilt();
        Ok(Settled::Taken(passes))
    }

    /// The document compiled to read what `needs` says, where that makes no
    /// error the document does not have.
    fn compiled_as_whole(
        &self,
        old: &Compiled,
        options: &super::LoadOptions,
        needs: &crate::compile::LiveNeeds,
    ) -> Option<Arc<Compiled>> {
        let compiled = Self::compile(old.dast.clone(), options, needs.clone()).ok()?;
        (errors(&compiled) == errors(old)).then_some(compiled)
    }
}

/// What a build of another compile came to, after so many passes.
enum Settled {
    /// It is the document's now.
    Taken(u32),
    /// Not taken: elements would have to read more items, each so many.
    More(u32, Vec<(NodeId, u32)>),
}

/// The errors a compile of the document has, each by its code and its
/// node: another compile with as many errors of other kinds (one refused
/// where the document's is a type mix) is not the same document.
fn errors(c: &Compiled) -> Vec<(&'static str, Option<NodeId>)> {
    (c.diagnostics.iter())
        .filter(|d| d.kind == crate::DiagnosticKind::Error)
        .map(|d| (d.code, d.node))
        .collect()
}

/// `n` items and room for more.
fn with_room(n: u32) -> u32 {
    n.checked_next_power_of_two().unwrap_or(n)
}
