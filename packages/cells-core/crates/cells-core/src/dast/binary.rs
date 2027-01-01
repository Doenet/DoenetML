//! The binary wire format (`CDST`, little-endian).

use super::MAX_DAST_DEPTH;
use super::{Dast, NodeId, NodeKind, ReadFlags, StrId, StringTable};

impl Dast {
    /// Load from the binary wire format.
    ///
    /// The bytes come from outside the core, so nothing in them is
    /// trusted: every count, offset and index is checked before it is used,
    /// in arithmetic that cannot wrap on wasm32, and bytes that are not a
    /// DAST the writer could have made are a [`crate::Error::WireFormat`],
    /// never a panic. What the accessors then index without checking is
    /// checked here: each string's range lies in the table and on
    /// character boundaries, each index names a row, each range lies in
    /// its table, the nodes form one tree under the root (each child
    /// written before its parent, as both writers write them, and claimed
    /// by one parent), and the tree is at most
    /// [`MAX_DAST_DEPTH`] deep, so every walk of it that recurses fits on
    /// the stack.
    pub fn from_binary(bytes: &[u8]) -> crate::Result<Dast> {
        let bad = |what: &str| crate::Error::WireFormat(what.to_string());
        if bytes.get(0..4) != Some(b"CDST") {
            return Err(bad("missing CDST magic"));
        }
        let mut r = Reader { b: bytes, pos: 4 };
        if r.u32()? != 2 {
            return Err(bad("unsupported version"));
        }
        let n_strings = r.len()?;
        let strings_len = r.len()?;
        let n_nodes = r.len()?;
        let n_attrs = r.len()?;
        let n_children = r.len()?;
        let n_path = r.len()?;
        let n_index = r.len()?;
        let n_offsets = n_strings
            .checked_add(1)
            .ok_or_else(|| bad("too many strings"))?;
        let offsets = r.u32s(n_offsets)?;
        let string_bytes = String::from_utf8(r.bytes(strings_len)?.to_vec())
            .map_err(|_| bad("strings are not UTF-8"))?;
        r.align4()?;
        let kind = r.bytes(n_nodes)?.to_vec();
        r.align4()?;
        let dast = Dast {
            strings: StringTable {
                offsets,
                bytes: string_bytes,
            },
            kind,
            str_: StrId::from_u32s(r.u32s(n_nodes)?),
            a_start: r.u32s(n_nodes)?,
            a_count: r.u32s(n_nodes)?,
            c_start: r.u32s(n_nodes)?,
            c_count: r.u32s(n_nodes)?,
            attr_name: StrId::from_u32s(r.u32s(n_attrs)?),
            attr_c_start: r.u32s(n_attrs)?,
            attr_c_count: r.u32s(n_attrs)?,
            attr_read: ReadFlags::with_len(n_attrs),
            attrs_of: Default::default(),
            children: NodeId::from_u32s(r.u32s(n_children)?),
            path: StrId::from_u32s(r.u32s(n_path)?),
            path_i_start: r.u32s(n_path)?,
            path_i_count: r.u32s(n_path)?,
            idx_c_start: r.u32s(n_index)?,
            idx_c_count: r.u32s(n_index)?,
            // The binary format carries no parser error nodes, source
            // documents only in its last section, and no sites: they are
            // appended after (`Dast::append_sites`).
            rare: None,
            sites: Vec::new(),
            document: None,
            written: None,
        };
        let mut dast = dast;
        // An optional last section: the elements another document gave
        // (NAMES-1.6), as (node, document) pairs in node order, written
        // only when there are some.
        if r.pos < r.b.len() {
            let n_docs = r.len()?;
            let pairs = r.u32s(
                n_docs
                    .checked_mul(2)
                    .ok_or_else(|| bad("too many source documents"))?,
            )?;
            let mut last = None;
            for pair in pairs.chunks_exact(2) {
                let (node, doc) = (pair[0] as usize, pair[1]);
                if node >= n_nodes || doc == 0 || last.is_some_and(|l| l >= node) {
                    return Err(bad("bad source documents"));
                }
                last = Some(node);
                dast.rare_mut()
                    .source_docs
                    .push((NodeId::from_index(node), doc));
            }
            // And after it the source some elements' content was written
            // as (`Dast::content_source`), as (element, string) pairs in
            // node order.
            if r.pos < r.b.len() {
                let n_contents = r.len()?;
                let pairs = r.u32s(
                    n_contents
                        .checked_mul(2)
                        .ok_or_else(|| bad("too many contents"))?,
                )?;
                let mut last = None;
                for pair in pairs.chunks_exact(2) {
                    let (node, s) = (pair[0] as usize, pair[1] as usize);
                    if node >= n_nodes || s >= n_strings || last.is_some_and(|l| l >= node) {
                        return Err(bad("bad contents"));
                    }
                    last = Some(node);
                    dast.rare_mut()
                        .contents
                        .push((NodeId::from_index(node), StrId::from_index(s)));
                }
            }
            if r.pos != r.b.len() {
                return Err(bad("bytes after the last section"));
            }
        }
        dast.check_strings().map_err(bad)?;
        dast.check_tree().map_err(bad)?;
        dast.take_out_dollar_spaces();
        dast.settle_attributes();
        Ok(dast)
    }

    /// Whether the string table is one the accessors can slice: offsets
    /// that start at 0, never fall, end at the end of the bytes and fall
    /// on character boundaries; and every string index names a string.
    fn check_strings(&self) -> Result<(), &'static str> {
        let t = &self.strings;
        if t.offsets.first() != Some(&0) || *t.offsets.last().unwrap() as usize != t.bytes.len() {
            return Err("string offsets do not span the string bytes");
        }
        if t.offsets.windows(2).any(|w| w[0] > w[1]) {
            return Err("string offsets fall");
        }
        if !t
            .offsets
            .iter()
            .all(|&o| t.bytes.is_char_boundary(o as usize))
        {
            return Err("a string offset splits a character");
        }
        let ns = StrId::from_index(t.len());
        if self.str_.iter().any(|&s| s >= ns)
            || self.attr_name.iter().any(|&s| s >= ns)
            || self.path.iter().any(|&s| s >= ns)
        {
            return Err("string index out of range");
        }
        Ok(())
    }

    /// Whether the nodes form one tree under the root that the accessors
    /// can walk: every kind known, every range inside its table, every
    /// row (a child, an attribute, a path part, an index) claimed by at
    /// most one owner, every child written before its parent (the root
    /// first, its children after it) and no deeper than
    /// [`MAX_DAST_DEPTH`].
    fn check_tree(&self) -> Result<(), &'static str> {
        let n_nodes = self.kind.len();
        if n_nodes == 0 || self.kind[0] != NodeKind::Element as u8 {
            return Err("missing the root element");
        }
        if self.kind.iter().any(|&k| k > NodeKind::Other as u8) {
            return Err("unknown node kind");
        }
        // A row no node claims is walked too, by what reads the table whole.
        if self.children.iter().any(|c| c.index() >= n_nodes) {
            return Err("a child is out of order or out of range");
        }
        let mut claims = Claims::default();
        // Each node's height: 1, or one more than its tallest child's.
        let mut height = vec![0u32; n_nodes];
        let mut kids = Vec::new();
        // The root's children are written after it, so it comes last.
        for n in (1..n_nodes).chain([0]) {
            kids.clear();
            let (start, count) = (self.a_start[n], self.a_count[n]);
            match NodeKind::from_u8(self.kind[n]) {
                NodeKind::Element => {
                    for a in claims.take(Table::Attr, start, count, self.attr_name.len())? {
                        let (s, c) = (self.attr_c_start[a], self.attr_c_count[a]);
                        kids.extend(claims.take(Table::Child, s, c, self.children.len())?);
                    }
                }
                NodeKind::Macro => {
                    for p in claims.take(Table::Path, start, count, self.path.len())? {
                        let (s, c) = (self.path_i_start[p], self.path_i_count[p]);
                        for i in claims.take(Table::Index, s, c, self.idx_c_start.len())? {
                            let (s, c) = (self.idx_c_start[i], self.idx_c_count[i]);
                            kids.extend(claims.take(Table::Child, s, c, self.children.len())?);
                        }
                    }
                }
                NodeKind::Text | NodeKind::Other => {}
            }
            let (s, c) = (self.c_start[n], self.c_count[n]);
            kids.extend(claims.take(Table::Child, s, c, self.children.len())?);
            let mut tallest = 0;
            for &k in &kids {
                let child = self.children[k].index();
                // Written before its parent and never the root, which
                // comes first: so no node is its own descendant.
                let ordered = child > 0 && (n == 0 || child < n);
                if child >= n_nodes || !ordered {
                    return Err("a child is out of order or out of range");
                }
                if !claims.node(child) {
                    return Err("a node has two parents");
                }
                tallest = tallest.max(height[child]);
            }
            height[n] = tallest + 1;
            if height[n] as usize > MAX_DAST_DEPTH {
                return Err("the tree is nested too deeply");
            }
        }
        Ok(())
    }

    /// Serialize to the binary wire format.
    #[cfg(feature = "testing")]
    pub fn to_binary(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.strings.bytes.len() + self.len() * 24);
        out.extend_from_slice(b"CDST");
        for v in [
            2u32,
            self.strings.len() as u32,
            self.strings.bytes.len() as u32,
            self.len() as u32,
            self.attr_name.len() as u32,
            self.children.len() as u32,
            self.path.len() as u32,
            self.idx_c_start.len() as u32,
        ] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        fn u32s(out: &mut Vec<u8>, v: impl IntoIterator<Item = u32>) {
            for x in v {
                out.extend_from_slice(&x.to_le_bytes())
            }
        }
        u32s(&mut out, self.strings.offsets.iter().copied());
        out.extend_from_slice(self.strings.bytes.as_bytes());
        while out.len() % 4 != 0 {
            out.push(0);
        }
        out.extend_from_slice(&self.kind);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        // A condition loading settled is written as it was, to be settled
        // again (`Dast::settle_conditions`).
        let mut str_ = self.str_.clone();
        for &(n, was) in self.rare.iter().flat_map(|r| &r.settled) {
            str_[n.index()] = was;
        }
        u32s(&mut out, StrId::u32s(&str_));
        // An attribute written empty, or one of the parser's bookkeeping,
        // is written where it stands, past its element's others
        // (`Dast::hide_empty_values`), which loading hides again.
        let mut a_count = self.a_count.clone();
        let rejected = self.rejected().iter().map(|&(n, ..)| n);
        for n in (self.emptied().iter().chain(self.bookkeeping()))
            .map(|&(n, _)| n)
            .chain(rejected)
        {
            a_count[n.index()] += 1;
        }
        for v in [&self.a_start, &a_count, &self.c_start, &self.c_count] {
            u32s(&mut out, v.iter().copied());
        }
        u32s(&mut out, StrId::u32s(&self.attr_name));
        // An attribute written with no value is written so, which loading
        // gives its `true` again (`Dast::write_bare_true`).
        let mut attr_c_count = self.attr_c_count.clone();
        for (a, count) in attr_c_count.iter_mut().enumerate() {
            let a = super::AttrId::from_index(a);
            if let [k] = self.attr_children(a)
                && self.is_bare_true(*k)
            {
                *count = 0;
            }
        }
        for v in [&self.attr_c_start, &attr_c_count] {
            u32s(&mut out, v.iter().copied());
        }
        u32s(&mut out, NodeId::u32s(&self.children));
        u32s(&mut out, StrId::u32s(&self.path));
        for v in [
            &self.path_i_start,
            &self.path_i_count,
            &self.idx_c_start,
            &self.idx_c_count,
        ] {
            u32s(&mut out, v.iter().copied());
        }
        // The elements another document gave, only when there are some.
        let docs = self.source_docs();
        let contents = self.contents();
        if !docs.is_empty() || !contents.is_empty() {
            out.extend_from_slice(&(docs.len() as u32).to_le_bytes());
            for &(n, doc) in docs {
                u32s(&mut out, [n.index() as u32, doc]);
            }
        }
        // The source some elements' content was written as.
        if !contents.is_empty() {
            out.extend_from_slice(&(contents.len() as u32).to_le_bytes());
            for &(n, s) in contents {
                u32s(&mut out, [n.index() as u32, s.index() as u32]);
            }
        }
        out
    }
}

/// The rows of the tables a node's ranges point into.
#[derive(Clone, Copy)]
enum Table {
    Attr,
    Child,
    Path,
    Index,
}

/// Which rows of each table, and which nodes, an owner has claimed.
#[derive(Default)]
struct Claims {
    rows: [Vec<bool>; 4],
    nodes: Vec<bool>,
}

impl Claims {
    /// Claims rows `start..start + count` of a table of `len` rows and
    /// returns them; an error when the range leaves the table or a row
    /// is claimed already.
    fn take(
        &mut self,
        table: Table,
        start: u32,
        count: u32,
        len: usize,
    ) -> Result<std::ops::Range<usize>, &'static str> {
        let (start, count) = (start as usize, count as usize);
        let end = start
            .checked_add(count)
            .filter(|&end| end <= len)
            .ok_or("a range out of range")?;
        let rows = &mut self.rows[table as usize];
        if rows.len() < len {
            rows.resize(len, false);
        }
        for row in &mut rows[start..end] {
            if std::mem::replace(row, true) {
                return Err("two owners share a range");
            }
        }
        Ok(start..end)
    }

    /// Claims node `n` as a child; false when it is claimed already.
    fn node(&mut self, n: usize) -> bool {
        if self.nodes.len() <= n {
            self.nodes.resize(n + 1, false);
        }
        !std::mem::replace(&mut self.nodes[n], true)
    }
}

/// A cursor over the binary wire format: every read checks that the
/// bytes hold it.
struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> crate::Result<&'a [u8]> {
        let s = self
            .pos
            .checked_add(n)
            .and_then(|end| self.b.get(self.pos..end))
            .ok_or_else(|| crate::Error::WireFormat("truncated".into()))?;
        self.pos += n;
        Ok(s)
    }
    fn u32(&mut self) -> crate::Result<u32> {
        let b = self.bytes(4)?;
        Ok(u32::from_le_bytes(b.try_into().unwrap()))
    }
    /// A count, as an index type.
    fn len(&mut self) -> crate::Result<usize> {
        usize::try_from(self.u32()?).map_err(|_| crate::Error::WireFormat("too large".into()))
    }
    /// `n` words: checked against the bytes before anything is allocated,
    /// so a count no larger than the input allocates no more than it.
    fn u32s(&mut self, n: usize) -> crate::Result<Vec<u32>> {
        let len = n
            .checked_mul(4)
            .ok_or_else(|| crate::Error::WireFormat("truncated".into()))?;
        let b = self.bytes(len)?;
        Ok(b.as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect())
    }
    fn align4(&mut self) -> crate::Result<()> {
        let pad = self.pos.next_multiple_of(4) - self.pos;
        self.bytes(pad).map(|_| ())
    }
}
