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

    /// The id of the DAST string `name` as an element's name, made if it
    /// has none.
    pub(in crate::compile) fn intern(&mut self, dast: &Dast, name: StrId) -> NameId {
        let s = dast.strings.get(name).trim();
        let id = match self.ids.get(s) {
            Some(&id) => id,
            None => {
                let id = NameId::from_index(self.ids.len());
                self.ids.insert(s.into(), id);
                self.texts.push(s.into());
                id
            }
        };
        if self.by_str.len() <= name.index() {
            (self.by_str).resize(dast.strings.len().max(name.index() + 1), NO_NAME);
        }
        self.by_str[name.index()] = id;
        id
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

/// The iteration names in the body of a copy of a repeat (COPIES-1.12). Its
/// template is what the source holds, then what each copy on the way to it
/// does, and what is written in each sees the names that one gives the
/// iteration's value and index (NAMES-1.4): a copy that names them anew
/// leaves its source's `$v` what it was.
#[derive(Debug, Default)]
pub(in crate::compile) struct CopyNames {
    /// The value and the index of the iteration, those that are named.
    pub(in crate::compile) items: [Option<ElemId>; 2],
    /// What each level names them, the source first and the copy last.
    pub(in crate::compile) levels: Vec<[Option<NameId>; 2]>,
    /// The level each reference in the body is written at.
    pub(in crate::compile) level_of: HashMap<NodeId, u32>,
    /// Whether the last level is the copy's own content.
    pub(in crate::compile) own: bool,
}

impl CopyNames {
    /// Whether reference `m` is written in the copy's own content.
    pub(in crate::compile) fn written_in_copy(&self, m: NodeId) -> bool {
        self.own && self.level_of.get(&m).map(|&l| l as usize + 1) == Some(self.levels.len())
    }

    /// What name `id` names at the root of the body for reference `m`,
    /// where it names `hit` by the name table: the item `m`'s level names
    /// so, and none that only another level does.
    pub(in crate::compile) fn seen(&self, m: NodeId, id: NameId, hit: NameHit) -> NameHit {
        let Some(&level) = self.level_of.get(&m) else {
            return hit;
        };
        let named = (self.levels[level as usize].iter())
            .position(|&n| n == Some(id))
            .and_then(|k| self.items[k]);
        match (named, hit) {
            (_, NameHit::Ambiguous) => NameHit::Ambiguous,
            (Some(e), _) => NameHit::One(e),
            (None, NameHit::One(e)) if self.items.contains(&Some(e)) => NameHit::None,
            (None, hit) => hit,
        }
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
