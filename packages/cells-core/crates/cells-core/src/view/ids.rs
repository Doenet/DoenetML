//! Each element's html id (ADR 0120, step 5), as the JavaScript core's
//! `getRendererId` gives it: the component's root name, the shortest
//! reference to it from the document (`a.b:2.c` for `$a.b[2].c`), from the
//! core's own name resolution ([`Built::root_names`]); for a component with
//! none, `_id_<n>` with `n` its element id, which a rebuild keeps.
//!
//! A component whose name or place would tell the order its author wrote
//! it in (inside a type that hides it, `Flags::hides_authored_order`) gets
//! an opaque id instead of an indexed name, the same for as long as the
//! view lives. A withheld component gets none and does not count when a
//! name is unique: a hidden `<hint>`'s `P` does not take `P` from a shown one.
//!
//! [`Built::root_names`]: crate::Built::root_names

use crate::fx::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};

use crate::document::{Child, CompIdx, Document};

use super::View;
use super::read::NO_ID;

/// The html id of an element: its root name, unless the name holds an
/// index and the component hides its authored order, when `opaque` gives
/// it one; `_id_<id>` when it has no root name.
pub(super) fn html_id(
    root_name: Option<&str>,
    hides_order: bool,
    id: u32,
    opaque: impl FnOnce() -> String,
) -> String {
    match root_name {
        Some(name) if !has_index(name) => name.to_string(),
        _ if hides_order => opaque(),
        Some(name) => name.to_string(),
        None => format!("_id_{id}"),
    }
}

/// Whether a root name picks something by its place (`r:2`).
fn has_index(name: &str) -> bool {
    name.as_bytes()
        .windows(2)
        .any(|w| w[0] == b':' && w[1].is_ascii_digit())
}

/// The opaque ids a view hands out, by stable component key: twelve hex
/// digits from a keyed hash, so nothing in one tells where its component
/// is or was written, and the same component keeps its id for as long as
/// the view lives.
#[derive(Debug, Default)]
pub(super) struct Opaque {
    /// The hash's key: the host's entropy, so ids differ between runs.
    salt: u64,
    by_key: HashMap<String, String>,
    taken: HashSet<String>,
}

impl Opaque {
    pub(super) fn new(salt: u64) -> Opaque {
        Opaque {
            salt,
            ..Opaque::default()
        }
    }

    /// The opaque id of the component with stable key `key`.
    pub(super) fn of(&mut self, key: &str) -> String {
        if let Some(id) = self.by_key.get(key) {
            return id.clone();
        }
        let mut attempt = 0u64;
        let id = loop {
            let mut h = std::hash::BuildHasherDefault::<Fnv>::default().build_hasher();
            h.write_u64(self.salt);
            h.write_u64(attempt);
            h.write(key.as_bytes());
            let candidate = format!("_oid_{:012x}", mix(h.finish()) & 0xffff_ffff_ffff);
            if self.taken.insert(candidate.clone()) {
                break candidate;
            }
            attempt += 1;
        };
        self.by_key.insert(key.to_string(), id.clone());
        id
    }
}

/// FNV-1a, a hash with no state of its own beyond its input.
#[derive(Debug)]
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// SplitMix64's finalizer: spreads every input bit over the output.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl View {
    /// Each component's html id in this build, by component index: none
    /// for one no walk reaches or the flags withhold. `keys` are the
    /// components' stable keys, by component index.
    pub(super) fn html_ids(&mut self, doc: &Document, keys: &[String]) -> Vec<Option<String>> {
        let n = doc.n_components();
        let mut withheld = vec![false; n];
        let mut hides = vec![false; n];
        let mut stack = vec![(doc.root, false, false)];
        while let Some((c, w, h)) = stack.pop() {
            let w = w || self.withholds(doc, c);
            if let Some(slot) = withheld.get_mut(c.index()) {
                *slot = w;
            }
            if let Some(slot) = hides.get_mut(c.index()) {
                *slot = h;
            }
            // What it holds; its own place tells nothing of their order, and
            // its id names it on its `submitted` event, the same on every
            // load (SAVING-2.5, #3349).
            let h = h || doc.component_type(c).def().flags.hides_authored_order;
            for child in doc.children(c) {
                if let Child::Component(k) = child {
                    stack.push((k, w, h));
                }
            }
        }
        let names = doc.root_names(
            &|c| !withheld.get(c.index()).copied().unwrap_or(true),
            // A component the build made is of the document its nearest
            // ancestor came from.
            &|c| {
                let mut at = Some(c);
                while let Some(k) = at {
                    if let Some(d) = doc.source_doc(k) {
                        return Some(d);
                    }
                    at = doc.parent(k);
                }
                None
            },
        );
        (0..n)
            .map(|i| {
                let id = self.ids.get(i).copied().filter(|&id| id != NO_ID)?;
                if withheld.get(i).copied().unwrap_or(true) {
                    return None;
                }
                // A component the walk names nothing that the author named,
                // and whose name reaches it from the document, as `$name`
                // would (one in a matrix input's label, whose children the
                // walk takes for its rows', #3348): that name. Not one
                // several components bear, as a repeat's instances do: the
                // lenient `resolve_path` takes an unnamed repeat's first,
                // which is reached only through the repeat (NAMES-1.2).
                let own = || {
                    let c = CompIdx::from_index(i);
                    let own = doc.name(c)?;
                    (doc.resolve_path(own) == Some(c)
                        && doc.resolve_root_path(own) != crate::document::RootPath::NotUnique)
                        .then_some(own)
                };
                let name = names.get(i).and_then(Option::as_deref).or_else(own);
                let opaque = &mut self.opaque;
                let key = keys.get(i).map_or("", String::as_str);
                Some(html_id(
                    name,
                    hides.get(i).copied().unwrap_or(false),
                    id,
                    || opaque.of(key),
                ))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_id_and_an_index_unless_it_hides_order() {
        let opaque = || "_oid_x".to_string();
        assert_eq!(html_id(Some("s.P"), false, 3, opaque), "s.P");
        assert_eq!(html_id(Some("s.P"), true, 3, opaque), "s.P");
        assert_eq!(html_id(Some("r:2:1"), false, 3, opaque), "r:2:1");
        assert_eq!(html_id(Some("r:2:1"), true, 3, opaque), "_oid_x");
        assert_eq!(html_id(None, false, 7, opaque), "_id_7");
        assert_eq!(html_id(None, true, 7, opaque), "_oid_x");
    }

    #[test]
    fn an_opaque_id_is_kept_and_unique() {
        let mut o = Opaque::new(42);
        let a = o.of("3:0");
        let b = o.of("4:0");
        assert_ne!(a, b);
        assert_eq!(o.of("3:0"), a);
        assert!(a.starts_with("_oid_") && a.len() == 17);
        // Another run's salt gives other ids.
        assert_ne!(Opaque::new(43).of("3:0"), a);
    }
}
