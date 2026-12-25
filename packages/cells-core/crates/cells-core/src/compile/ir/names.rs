//! The name table: made while outlining, read by every later stage.

use crate::compile::*;

/// A name-table entry naming more than one element.
pub(in crate::compile) const AMBIGUOUS: ElemId = ElemId::NONE;

crate::index::index_type! {
    /// An element name, trimmed, as the name table numbers it
    /// ([`NameTable::ids`], [`NameTable::texts`]).
    pub(crate) struct NameId;
}

/// The name table.
#[derive(Default)]
pub(in crate::compile) struct NameTable {
    /// By (template, scope, name), the one descendant of the scope (or
    /// `ROOT_SCOPE`) carrying the name, or `AMBIGUOUS` when several do. A
    /// name is registered at every ancestor of its element.
    pub(in crate::compile) by_scope: HashMap<(TemplateId, ElemId, NameId), ElemId>,
    /// Each element name, trimmed, by its id in `by_scope`.
    pub(in crate::compile) ids: HashMap<Box<str>, NameId>,
    /// Each name by its id: the inverse of `ids`.
    pub(in crate::compile) texts: Vec<Box<str>>,
    /// The id of each DAST string an element is named by, by string id
    /// (`NO_NAME` for the rest).
    pub(in crate::compile) by_str: Vec<NameId>,
    /// By (template, edge, name), as `by_scope`, the names of content
    /// another document gave (`copy="doenet:…"`, NAMES-1.6), at the
    /// element of the document around it that holds it: its edge. They
    /// are sealed from the document around it: a reference reaches them
    /// only by naming the edge (`$s.p`), and one inside reaches no further
    /// out than the edge. Empty for a document of one source.
    pub(in crate::compile) sealed: HashMap<(TemplateId, ElemId, NameId), ElemId>,
}

/// A string no element is named by exactly.
pub(in crate::compile) const NO_NAME: NameId = NameId::NONE;

impl NameTable {
    /// The table a name is registered in at a scope: `sealed` at the edge
    /// of the document that gave it, else `by_scope`.
    pub(in crate::compile) fn table(
        &mut self,
        edge: bool,
    ) -> &mut HashMap<(TemplateId, ElemId, NameId), ElemId> {
        if edge {
            &mut self.sealed
        } else {
            &mut self.by_scope
        }
    }

    /// The name with id `id`.
    pub(in crate::compile) fn text(&self, id: NameId) -> &str {
        &self.texts[id.index()]
    }

    /// The id of `name`, when some element carries it.
    pub(in crate::compile) fn id(&self, name: &str) -> Option<NameId> {
        self.ids.get(name.trim()).copied()
    }

    /// The id of the DAST string `s` as a name, when some element carries
    /// it: from `by_str` when an element is named by `s` itself, else by
    /// its trimmed text (`s` spelled with spaces, or naming nothing).
    pub(in crate::compile) fn id_of(&self, dast: &Dast, s: StrId) -> Option<NameId> {
        match self.by_str.get(s.index()) {
            Some(&id) if id != NO_NAME => Some(id),
            _ => self.id(dast.strings.get(s)),
        }
    }

    /// What name `id` names from `scope` of template `t`.
    pub(in crate::compile) fn at_id(&self, t: TemplateId, scope: ElemId, id: NameId) -> NameHit {
        match self.entry(t, scope, id) {
            None => NameHit::None,
            Some(AMBIGUOUS) => NameHit::Ambiguous,
            Some(e) => NameHit::One(e),
        }
    }

    /// The entry for name `id` at `scope` of template `t`: an element, or
    /// `AMBIGUOUS`.
    pub(in crate::compile) fn entry(
        &self,
        t: TemplateId,
        scope: ElemId,
        id: NameId,
    ) -> Option<ElemId> {
        self.by_scope.get(&(t, scope, id)).copied()
    }

    /// What `name` names from `scope` of template `t`: the one descendant
    /// carrying it, or that several do.
    pub(in crate::compile) fn at(&self, t: TemplateId, scope: ElemId, name: &str) -> NameHit {
        match self.id(name).and_then(|id| self.entry(t, scope, id)) {
            None => NameHit::None,
            Some(AMBIGUOUS) => NameHit::Ambiguous,
            Some(e) => NameHit::One(e),
        }
    }
}

impl NameTable {
    /// What interface path `path` names in template `t`: its first name
    /// from the template's root, each other from the element the one
    /// before it named.
    pub(in crate::compile) fn at_path(&self, t: TemplateId, path: &[NameId]) -> NameHit {
        let mut scope = ROOT_SCOPE;
        let mut hit = NameHit::None;
        for &id in path {
            hit = match self.entry(t, scope, id) {
                None => NameHit::None,
                Some(AMBIGUOUS) => NameHit::Ambiguous,
                Some(e) => NameHit::One(e),
            };
            match hit {
                NameHit::One(e) => scope = e,
                _ => return hit,
            }
        }
        hit
    }

    /// An interface path as written: its names joined by dots, the key of
    /// a branch interface ([`ChoiceDef::iface`]).
    pub(in crate::compile) fn path_text(&self, path: &[NameId]) -> String {
        path.iter()
            .map(|&id| self.text(id))
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// What a name names from a scope.
pub(in crate::compile) enum NameHit {
    None,
    One(ElemId),
    Ambiguous,
}

/// The name table, read: the name a scope sees at a node. Run by reference
/// planning in every stage after outlining made the table.
impl SourceReader<'_> {
    /// What `name` names from `scope` of template `t`: the one descendant
    /// carrying it, or that several do.
    pub(in crate::compile) fn name_at(&self, t: TemplateId, scope: ElemId, name: &str) -> NameHit {
        self.names().at(t, scope, name)
    }
}

impl NameTable {
    /// What name `id` names among the content another document gave
    /// that edge `edge` of template `t` holds ([`Self::sealed`]).
    pub(in crate::compile) fn sealed_at(&self, t: TemplateId, edge: ElemId, id: NameId) -> NameHit {
        match self.sealed.get(&(t, edge, id)).copied() {
            None => NameHit::None,
            Some(AMBIGUOUS) => NameHit::Ambiguous,
            Some(e) => NameHit::One(e),
        }
    }
}

/// The source document element `e` of `tpl` came from (NAMES-1.6): its
/// node's, or, for an element made with no node of its own, the nearest
/// enclosing element's; the template's at its root. 0 for the document
/// itself.
pub(in crate::compile) fn elem_doc(dast: &Dast, tpl: &Outlined, mut e: ElemId) -> u32 {
    if !dast.has_source_docs() {
        return 0;
    }
    loop {
        if e == ROOT_SCOPE {
            return tpl.doc;
        }
        let el = &tpl.elems[e.index()];
        if el.node != NodeId::NONE {
            return dast.source_doc(el.node);
        }
        e = el.name_scope;
    }
}

/// The scopes of `tpl` a name from source document `doc` is seen at, from
/// `scope` outward to the root, each with whether it is the edge of that
/// document: there the name is sealed, and no scope further out sees it
/// (NAMES-1.6).
pub(in crate::compile) fn scopes_outward<'a>(
    dast: &'a Dast,
    tpl: &'a Outlined,
    scope: ElemId,
    doc: u32,
) -> impl Iterator<Item = (ElemId, bool)> + 'a {
    let mut next = Some(scope);
    std::iter::from_fn(move || {
        let a = next?;
        let edge = elem_doc(dast, tpl, a) != doc;
        next = (a != ROOT_SCOPE && !edge).then(|| tpl.elems[a.index()].name_scope);
        (a != ROOT_SCOPE || !edge).then_some((a, edge))
    })
}
