//! The binary wire format has two writers, `Dast::to_binary` and the
//! JavaScript encoder, pinned to each other byte for byte.
use cells_core::dast::Dast;
use cells_core::testing::test_utils::{dast_binary, dast_json};

const SOURCES: &[&str] = &[
    "<point name=\"p\" x=\"1\"/>",
    // Attributes with macros and text, references with indices and props,
    // a macro with a path, nested elements, text children.
    "<numberInput name=\"n\" value=\"3\"/>\n\
<graph name=\"g\">\n\
  <repeatForSequence name=\"r\" from=\"1\" step=\"2\" length=\"$n\" valueName=\"v\" indexName=\"i\">\n\
    <math name=\"h\">0.5 $v + $r[$i-2].h</math>\n\
    <point name=\"p\" x=\"$v\" y=\"$h\"/>\n\
  </repeatForSequence>\n\
</graph>\n\
<number name=\"second\">$r[2].p.x</number>\n\
<p>Value <number>$second</number> and <text>words</text>, $g.r[1].p[1].x</p>\n\
<function name=\"f\" variables=\"S I\">(S - 2 S I, I + S I)</function>\n\
<p><conditionalContent name=\"c\"><case condition=\"$n > 0\">yes <m>x^2</m></case><else>no</else></conditionalContent></p>",
    // A condition of the conditional's own, moved to a `<case>` the parser
    // makes, whose children it writes before its attributes.
    "<booleanInput name=\"b\"/><conditionalContent name=\"c\" condition=\"$b\"><p>a $b</p>\
<conditionalContent condition=\"$b\"><p>b</p></conditionalContent></conditionalContent><p>c</p>",
    "<text>unicode: ü ∑ 日本</text>",
    // Function macros, read as the `<evaluate>` each stands for (ADR
    // 0075): one argument, two, an index in the path, none.
    "<function name=\"f\">x^2</function><group name=\"g\">$f</group>\n\
<p>$$f(3), $$f(1, $f[1]) and $$g[1](2 x) $$f</p>",
    "",
    // Content that is source, not components, as it was written: with an
    // astral character before it, indices in UTF-16 units.
    "<text>𝑥é</text><codeEditor name=\"c\">\n  <p  a='1'>𝑥<!-- c --></p>\n  $x[1]\n</codeEditor>\n\
<displayDoenetML><m>x</m ></displayDoenetML><displayDoenetML/><CODEEDITOR>y</CODEEDITOR>",
];

#[test]
fn rust_encoder_matches_javascript_encoder_byte_for_byte() {
    for src in SOURCES {
        let dast = Dast::from_json(&dast_json(src)).unwrap();
        let rust = dast.to_binary();
        let js = dast_binary(src);
        assert_eq!(
            rust.len(),
            js.len(),
            "length differs for {src:?}: rust {} bytes, js {} bytes",
            rust.len(),
            js.len()
        );
        if let Some(at) = rust.iter().zip(&js).position(|(a, b)| a != b) {
            panic!(
                "byte {at} differs for {src:?}: rust {:?}, js {:?}",
                &rust[at..(at + 16).min(rust.len())],
                &js[at..(at + 16).min(js.len())]
            );
        }
        // And the Rust decoder reads the JavaScript encoder's bytes back
        // to the same DAST (re-encoded, since `Dast` has no equality).
        assert_eq!(
            Dast::from_binary(&js).unwrap().to_binary(),
            js,
            "decode of {src:?}"
        );
    }
}

/// Children written before the attributes are read after them, each by a
/// deserializer of its own: the depth is still limited.
#[test]
fn json_deeper_than_the_limit_is_refused_whatever_its_keys_order() {
    let nested = |depth: usize| {
        let open = r#"{"type":"element","name":"p","children":["#;
        let close = r#"],"attributes":{}}"#;
        format!(
            r#"{{"children":[{}{}]}}"#,
            open.repeat(depth),
            close.repeat(depth)
        )
    };
    assert!(Dast::from_json(&nested(90)).is_ok());
    assert!(Dast::from_json(&nested(101)).is_err());
    assert!(Dast::from_json(&nested(5000)).is_err());
}

// --- Bytes from outside the core (#3036) ---
//
// The binary loader reads bytes the core did not write: every malformed
// input is a `WireFormat` error, never a panic, an out-of-range slice or an
// allocation the input does not pay for.

mod bad_bytes {
    use cells_core::Error;
    use cells_core::dast::{Dast, NodeId};
    use cells_core::testing::dast::{document, el, mac, part};

    /// A document with every kind of row: attributes, children, text, a
    /// macro with a path and an index, and a string outside ASCII.
    fn valid() -> Vec<u8> {
        document([
            el("point").name("p").attr("x", "1"),
            el("number")
                .name("n")
                .child(mac("p.x"))
                .text(" + ü")
                .child([part("r").index("2"), part("y")]),
        ])
        .to_binary()
    }

    /// Where each section of a binary DAST starts, read from its header.
    struct Layout {
        counts: [usize; 7],
        offsets: usize,
        strings: usize,
        kinds: usize,
        /// The node columns, then the attribute, child, path and index
        /// columns, in the order the format writes them.
        columns: usize,
    }

    const N_STRINGS: usize = 0;
    const STRINGS_LEN: usize = 1;
    const N_NODES: usize = 2;
    const N_ATTRS: usize = 3;

    fn layout(b: &[u8]) -> Layout {
        let word = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
        let counts = std::array::from_fn(|k| word(8 + 4 * k));
        let offsets = 36;
        let strings = offsets + 4 * (counts[N_STRINGS] + 1);
        let kinds = (strings + counts[STRINGS_LEN]).next_multiple_of(4);
        let columns = (kinds + counts[N_NODES]).next_multiple_of(4);
        Layout {
            counts,
            offsets,
            strings,
            kinds,
            columns,
        }
    }

    fn set(b: &mut [u8], at: usize, v: u32) {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn get(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    }

    /// The error `bytes` load with, which must be a wire-format error.
    #[track_caller]
    fn refused(bytes: &[u8]) -> String {
        match Dast::from_binary(bytes) {
            Err(Error::WireFormat(why)) => why,
            Err(e) => panic!("not a wire-format error: {e}"),
            Ok(_) => panic!("loaded"),
        }
    }

    /// Every accessor of every node, which must not panic on a DAST the
    /// loader accepted.
    fn walk(d: &Dast) {
        for n in 0..d.len() {
            let n = NodeId::from_index(n);
            let _ = (d.kind(n), d.str(n));
            for &c in d.children(n) {
                let _ = d.kind(c);
            }
            for a in d.attrs(n) {
                let _ = d.attr_name(a);
            }
        }
    }

    #[test]
    fn the_valid_bytes_load() {
        walk(&Dast::from_binary(&valid()).unwrap());
    }

    #[test]
    fn every_truncation_is_refused() {
        let b = valid();
        for len in 0..b.len() {
            let why = refused(&b[..len]);
            assert!(!why.is_empty(), "at {len}");
        }
    }

    #[test]
    fn counts_larger_than_the_bytes_are_refused_before_allocating() {
        // Counts whose sizes wrap a 32-bit `usize` when multiplied out:
        // each is refused as truncated, not read past the end.
        for k in 0..7 {
            for huge in [u32::MAX, 0x4000_0000, 0x5555_5556, 0x1555_5556] {
                let mut b = valid();
                set(&mut b, 8 + 4 * k, huge);
                refused(&b);
            }
        }
    }

    #[test]
    fn string_offsets_must_rise_within_the_table_on_character_boundaries() {
        let b = valid();
        let l = layout(&b);
        let n = l.counts[N_STRINGS];
        // An offset past the end of the string bytes.
        let mut past = b.clone();
        set(&mut past, l.offsets + 4, l.counts[STRINGS_LEN] as u32 + 1);
        assert!(refused(&past).contains("string"));
        // Two offsets that fall.
        let mut falling = b.clone();
        let (o1, o2) = (get(&b, l.offsets + 4), get(&b, l.offsets + 4 * 2));
        assert!(o1 < o2);
        set(&mut falling, l.offsets + 4, o2);
        set(&mut falling, l.offsets + 4 * 2, o1);
        assert!(refused(&falling).contains("string"));
        // An offset inside the two bytes of `ü`.
        let strings = &b[l.strings..l.strings + l.counts[STRINGS_LEN]];
        let u = strings
            .windows(2)
            .position(|w| w == "ü".as_bytes())
            .expect("ü in the strings");
        let i = (1..n)
            .find(|&i| get(&b, l.offsets + 4 * i) as usize > u)
            .expect("a string after ü starts");
        let mut split = b.clone();
        set(&mut split, l.offsets + 4 * i, (u + 1) as u32);
        assert!(refused(&split).contains("character"));
        // Bytes that are not UTF-8.
        let mut bad_utf8 = b.clone();
        bad_utf8[l.strings + u] = 0xff;
        assert!(refused(&bad_utf8).contains("UTF-8"));
        // A first offset that is not 0.
        let mut shifted = b.clone();
        set(&mut shifted, l.offsets, 1);
        assert!(refused(&shifted).contains("string"));
    }

    #[test]
    fn an_unknown_node_kind_is_refused() {
        let mut b = valid();
        let l = layout(&b);
        b[l.kinds + 1] = 7;
        assert!(refused(&b).contains("kind"));
    }

    /// The column of node `n`'s children, (start, count), and where in
    /// the bytes each is.
    fn children_at(l: &Layout, n: usize) -> (usize, usize) {
        let n_nodes = l.counts[N_NODES];
        // str_, a_start, a_count, c_start, c_count.
        (
            l.columns + 4 * (3 * n_nodes + n),
            l.columns + 4 * (4 * n_nodes + n),
        )
    }

    /// The node with children written last: the root's last child.
    fn parent_with_children(b: &[u8], l: &Layout) -> usize {
        (1..l.counts[N_NODES])
            .rev()
            .find(|&n| get(b, children_at(l, n).1) > 0)
            .expect("a node with children")
    }

    #[test]
    fn a_child_cycle_is_refused() {
        let b = valid();
        let l = layout(&b);
        let n = parent_with_children(&b, &l);
        let (start_at, _) = children_at(&l, n);
        let start = get(&b, start_at) as usize;
        let child_at = l.columns + 4 * (5 * l.counts[N_NODES] + 3 * l.counts[N_ATTRS] + start);
        // The node its own child.
        let mut own = b.clone();
        set(&mut own, child_at, n as u32);
        assert!(refused(&own).contains("order"));
        // The root a child.
        let mut root = b.clone();
        set(&mut root, child_at, 0);
        assert!(refused(&root).contains("order"));
        // A child written after its parent: an ancestor below it.
        let mut later = b.clone();
        set(&mut later, child_at, (l.counts[N_NODES] - 1) as u32);
        refused(&later);
    }

    #[test]
    fn a_node_with_two_parents_is_refused() {
        let b = valid();
        let l = layout(&b);
        // The root's children, and the last child of them, given the
        // root's first child's range too.
        let (root_start_at, root_count_at) = children_at(&l, 0);
        let n = parent_with_children(&b, &l);
        let (start_at, count_at) = children_at(&l, n);
        let mut shared = b.clone();
        set(&mut shared, start_at, get(&b, root_start_at));
        set(&mut shared, count_at, get(&b, root_count_at));
        refused(&shared);
    }

    #[test]
    fn a_range_out_of_its_table_is_refused() {
        let b = valid();
        let l = layout(&b);
        let n = parent_with_children(&b, &l);
        let (start_at, count_at) = children_at(&l, n);
        // A start and a count each in range whose sum wraps 32 bits.
        let mut wraps = b.clone();
        set(&mut wraps, start_at, u32::MAX);
        set(&mut wraps, count_at, 2);
        assert!(refused(&wraps).contains("range"));
        let mut past = b.clone();
        set(&mut past, count_at, 1000);
        assert!(refused(&past).contains("range"));
    }

    #[test]
    fn a_tree_deeper_than_the_limit_is_refused() {
        fn nested(depth: usize) -> Vec<u8> {
            let mut e = el("p");
            for _ in 1..depth {
                e = el("p").child(e);
            }
            document([e]).to_binary()
        }
        // The root, `<document>` and the paragraphs.
        let ok = cells_core::dast::MAX_DAST_DEPTH - 2;
        walk(&Dast::from_binary(&nested(ok)).unwrap());
        assert!(refused(&nested(ok + 1)).contains("deeply"));
        assert!(refused(&nested(1_000)).contains("deeply"));
        // A document as deep as the loader reads loads on a 1 MB stack,
        // wasm32's: the compile's walks of it recurse. An optimized build
        // needs under 192 KB of it; an unoptimized one's frames are about
        // five times as large (the outline's walk alone, about 8.7 KB a
        // level, 860 KB at the limit), so a debug test gets 4 MB.
        let bytes = nested(ok);
        let stack = if cfg!(debug_assertions) {
            4 << 20
        } else {
            1 << 20
        };
        std::thread::Builder::new()
            .stack_size(stack)
            .spawn(move || cells_core::Document::from_bytes(&bytes).map(|_| ()))
            .unwrap()
            .join()
            .expect("loads on a 1 MB stack")
            .unwrap();
    }

    /// Bytes with one word or byte changed, at every position, in a
    /// fixed pseudo-random order: each loads or is refused, and what loads
    /// can be walked.
    #[test]
    fn flipped_bytes_load_or_are_refused() {
        let b = valid();
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..20_000 {
            let mut m = b.clone();
            let at = next() as usize % m.len();
            match next() % 3 {
                0 => m[at] ^= 1 << (next() % 8),
                1 => m[at] = next() as u8,
                _ if at + 4 <= m.len() => set(&mut m, at, next() as u32 % 64),
                _ => m[at] = 0,
            }
            match Dast::from_binary(&m) {
                Ok(d) => walk(&d),
                Err(Error::WireFormat(_)) => {}
                Err(e) => panic!("not a wire-format error: {e}"),
            }
        }
    }
}
