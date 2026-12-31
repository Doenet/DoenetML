//! The JSON loader, for the DAST `@doenet/parser` emits.

use super::{Dast, DastWriter, MAX_DAST_DEPTH, NodeId, NodeKind, Span, StrId};

impl Dast {
    /// Load from DAST JSON as produced by `@doenet/parser`.
    pub fn from_json(json: &str) -> crate::Result<Dast> {
        let mut b = DastWriter::new();
        let kids = parse_root(&mut b, json)?;
        if !b.spans.is_empty() {
            /// The root's `sources`, by the documents' indices.
            #[derive(serde::Deserialize)]
            struct Root {
                #[serde(default)]
                sources: Vec<String>,
            }
            if let Ok(root) = serde_json::from_str::<Root>(json) {
                b.slice_contents(&root.sources);
            }
        }
        let mut dast = b.finish(&kids);
        dast.take_out_dollar_spaces();
        dast.settle_attributes();
        Ok(dast)
    }
}

// ---- JSON loader -------------------------------------------------------------
//
// A hand-written serde visitor: serde's internally tagged enums buffer every
// node before dispatching on `type`, which doubled deserialization time.
// Children are deserialized recursively into a scratch list and then
// appended to the flat `children` array so each node's range is contiguous.
// Nodes and strings are written in document order through `DastWriter`,
// which is what `scripts/cdast-encode.mjs` does too, so `to_binary`
// reproduces its bytes (`tests/wire.rs`). An element's attributes come before
// its children in that order, whichever key the JSON has first: node ids are
// part of behaviour, and the order of an object's keys is not.

/// One DAST node in JSON, written into `b`: its node and its contents'.
pub(super) fn parse_node(b: &mut DastWriter, json: &str) -> crate::Result<Vec<NodeId>> {
    let wrapped = format!("{{\"children\":[{json}]}}");
    parse_root(b, &wrapped)
}

fn parse_root(b: &mut DastWriter, json: &str) -> crate::Result<Vec<NodeId>> {
    let mut de = serde_json::Deserializer::from_str(json);
    let kids = Seed(
        b,
        Field {
            key: "children",
            what: "a DAST root object",
        },
    )
    .deserialize(&mut de)?;
    Ok(kids)
}

use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;
use std::borrow::Cow;
use std::fmt;

/// One kind of JSON value the builder reads; [`Seed`] adapts it to serde.
trait Item: Copy {
    type Value;
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error>;
}

/// A serde seed that reads one `I` into the writer.
struct Seed<'b, I>(&'b mut DastWriter, I);

impl<'de, I: Item> DeserializeSeed<'de> for Seed<'_, I> {
    type Value = I::Value;
    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        self.1.read(self.0, d)
    }
}

/// A JSON array of items.
#[derive(Clone, Copy)]
struct Seq<I>(I, &'static str);

impl<I: Item> Item for Seq<I> {
    type Value = Vec<I::Value>;
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        struct V<'b, I>(&'b mut DastWriter, Seq<I>);
        impl<'de, I: Item> Visitor<'de> for V<'_, I> {
            type Value = Vec<I::Value>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(self.1.1)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<Self::Value, A::Error> {
                let mut v = Vec::with_capacity(s.size_hint().unwrap_or(0));
                while let Some(x) = s.next_element_seed(Seed(&mut *self.0, self.1.0))? {
                    v.push(x);
                }
                Ok(v)
            }
        }
        d.deserialize_seq(V(b, self))
    }
}

/// An object of which only one key, a node list, matters: the root's and an
/// attribute's `children`, an index's `value`.
#[derive(Clone, Copy)]
struct Field {
    key: &'static str,
    what: &'static str,
}

impl Item for Field {
    type Value = Vec<NodeId>;
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        struct V<'b>(&'b mut DastWriter, Field);
        impl<'de> Visitor<'de> for V<'_> {
            type Value = Vec<NodeId>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(self.1.what)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let mut nodes = Vec::new();
                while let Some(key) = m.next_key::<Cow<str>>()? {
                    if key == self.1.key {
                        nodes = m.next_value_seed(Seed(&mut *self.0, NODES))?;
                    } else {
                        m.next_value::<de::IgnoredAny>()?;
                    }
                }
                Ok(nodes)
            }
        }
        d.deserialize_map(V(b, self))
    }
}

/// A JSON array of nodes, returned as their ids (not yet attached).
const NODES: Seq<Node> = Seq(Node, "an array of DAST nodes");

/// A node's `position`, of which the offsets are read.
#[derive(serde::Deserialize)]
struct Position {
    start: Offset,
    end: Offset,
}

/// One end of a [`Position`].
#[derive(serde::Deserialize)]
struct Offset {
    offset: Option<f64>,
}

/// One DAST node in the JSON, read into the writer.
#[derive(Clone, Copy)]
struct Node;

impl Item for Node {
    type Value = NodeId;
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        struct V<'b>(&'b mut DastWriter);
        impl<'de> Visitor<'de> for V<'_> {
            type Value = NodeId;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a DAST node object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let b = self.0;
                // serde_json's nesting limit starts over in children read
                // late, so the depth is held to the limit here.
                b.depth += 1;
                if b.depth as usize > MAX_DAST_DEPTH {
                    return Err(de::Error::custom("the tree is nested too deeply"));
                }
                let mut kind = NodeKind::Other;
                // A function macro, `$$f(x)`, read as `<evaluate>`.
                let mut function = false;
                // Its arguments, each as its nodes.
                let mut input: Option<Vec<Vec<NodeId>>> = None;
                let mut name: Option<StrId> = None;
                let mut value: Option<StrId> = None;
                // (name, index expressions as node lists) per path part
                let mut path: Vec<(StrId, Vec<Vec<NodeId>>)> = Vec::new();
                // (name, children) per attribute
                let mut attrs: Vec<(StrId, Vec<NodeId>)> = Vec::new();
                let mut kids: Vec<NodeId> = Vec::new();
                // The children, when they come before the attributes: read
                // after them. The parser writes them so in the `<case>` it
                // makes for a `<conditionalContent condition="...">`.
                let mut late_kids: Option<&RawValue> = None;
                let mut attrs_read = false;
                // An error node's sentence, `error_type`, code and the
                // values of its blanks (ADR 0096).
                let mut error = false;
                let mut source_doc: Option<u32> = None;
                let mut position: Option<Position> = None;
                let mut message: Option<String> = None;
                let mut error_type: Option<String> = None;
                let mut code: Option<String> = None;
                let mut args: Vec<(String, String)> = Vec::new();
                while let Some(key) = m.next_key::<Cow<str>>()? {
                    match key.as_ref() {
                        "type" => {
                            let t: Cow<str> = m.next_value()?;
                            kind = match t.as_ref() {
                                "element" => NodeKind::Element,
                                "text" => NodeKind::Text,
                                "macro" => NodeKind::Macro,
                                "function" => {
                                    function = true;
                                    NodeKind::Other
                                }
                                "error" => {
                                    error = true;
                                    NodeKind::Other
                                }
                                _ => NodeKind::Other,
                            };
                        }
                        "input" => input = m.next_value_seed(Seed(&mut *b, Args))?,
                        "name" => {
                            let s: Cow<str> = m.next_value()?;
                            name = Some(b.intern(&s));
                        }
                        "value" => {
                            let s: Cow<str> = m.next_value()?;
                            value = Some(b.intern(&s));
                        }
                        "path" => {
                            path =
                                m.next_value_seed(Seed(&mut *b, Seq(Part, "a macro path array")))?
                        }
                        "attributes" => {
                            attrs = m.next_value_seed(Seed(&mut *b, Attrs))?;
                            attrs_read = true;
                        }
                        "children" if attrs_read => {
                            kids = m.next_value_seed(Seed(&mut *b, NODES))?
                        }
                        "children" => late_kids = Some(m.next_value()?),
                        "source_doc" => source_doc = m.next_value::<Option<u32>>()?,
                        "position" => position = m.next_value::<Option<Position>>()?,
                        "message" => message = m.next_value::<Option<String>>()?,
                        "error_type" => error_type = m.next_value::<Option<String>>()?,
                        "code" => code = m.next_value::<Option<String>>()?,
                        "args" => {
                            let map: Option<serde_json::Map<String, serde_json::Value>> =
                                m.next_value()?;
                            args = map
                                .into_iter()
                                .flatten()
                                .map(|(k, v)| {
                                    let v = match v {
                                        serde_json::Value::String(s) => s,
                                        v => v.to_string(),
                                    };
                                    (k, v)
                                })
                                .collect();
                        }
                        _ => {
                            m.next_value::<de::IgnoredAny>()?;
                        }
                    }
                }
                if let Some(raw) = late_kids {
                    let mut d = serde_json::Deserializer::from_str(raw.get());
                    kids = Seed(&mut *b, NODES)
                        .deserialize(&mut d)
                        .map_err(de::Error::custom)?;
                }
                let id = match kind {
                    NodeKind::Element => {
                        let tag = name.unwrap_or_else(|| b.intern(""));
                        let id = b.element(tag, attrs, &kids);
                        // Content an external reference loaded (NAMES-1.6).
                        b.set_source_doc(id, source_doc.unwrap_or(0));
                        id
                    }
                    NodeKind::Text => {
                        let v = value.unwrap_or_else(|| b.intern(""));
                        b.leaf(NodeKind::Text, v)
                    }
                    NodeKind::Macro => {
                        let id = b.macro_(path);
                        // A reference in content another document gave
                        // resolves among that document's names (NAMES-1.6).
                        b.set_source_doc(id, source_doc.unwrap_or(0));
                        id
                    }
                    NodeKind::Other if function => {
                        let bare = input.is_none();
                        let e = function_macro(
                            b,
                            path,
                            input.unwrap_or_default(),
                            source_doc.unwrap_or(0),
                        );
                        // `$$s`, with no parentheses: it calls nothing (#5118).
                        if bare {
                            b.bare_call(e);
                        }
                        e
                    }
                    NodeKind::Other => b.leaf(NodeKind::Other, StrId::new(0)),
                };
                if let Some(Position {
                    start:
                        Offset {
                            offset: Some(start),
                        },
                    end: Offset { offset: Some(end) },
                }) = position
                {
                    let doc = source_doc.unwrap_or(0);
                    let (start, end) = (start as usize, end as usize);
                    b.spans.push((id, Span { doc, start, end }));
                }
                if error {
                    b.parse_error(super::ParseError {
                        node: id,
                        severity: super::Severity::of(error_type.as_deref()),
                        code,
                        message: message.unwrap_or_default(),
                        args,
                    });
                }
                b.depth -= 1;
                Ok(id)
            }
        }
        d.deserialize_map(V(b))
    }
}

/// A function macro, `$$f(a, b)`, as the `<evaluate>` it stands for:
/// `<evaluate function="$f" input="a, b"/>`, its `function` a macro of
/// the path and its `input` the arguments separated by commas. Written
/// after the arguments' nodes: the macro, then each comma, then the
/// element, whose id is where the function macro stands; then the strings
/// `evaluate`, `function` and `input` (`scripts/cdast-encode.mjs` does the
/// same). An evaluation is planned wherever an `<evaluate>` may stand; in
/// math or in an attribute an element is refused where it is written,
/// never dropped.
fn function_macro(
    b: &mut DastWriter,
    path: Vec<(StrId, Vec<Vec<NodeId>>)>,
    args: Vec<Vec<NodeId>>,
    doc: u32,
) -> NodeId {
    let m = b.macro_(path);
    // In content another document gave, its reference resolves among that
    // document's names (NAMES-1.6), as a `$x`'s does.
    b.set_source_doc(m, doc);
    let mut input = Vec::new();
    for (k, arg) in args.iter().enumerate() {
        if k > 0 {
            let comma = b.intern(",");
            input.push(b.leaf(NodeKind::Text, comma));
        }
        input.extend_from_slice(arg);
    }
    let tag = b.intern("evaluate");
    let mut attrs = vec![(b.intern("function"), vec![m])];
    if !args.is_empty() {
        attrs.push((b.intern("input"), input));
    }
    let e = b.element(tag, attrs, &[]);
    b.set_source_doc(e, doc);
    e
}

/// A function macro's arguments: `null` (none written, `$$s`), or an
/// array of arrays of nodes.
#[derive(Clone, Copy)]
struct Args;

impl Item for Args {
    type Value = Option<Vec<Vec<NodeId>>>;
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        struct V<'b>(&'b mut DastWriter);
        impl<'de> Visitor<'de> for V<'_> {
            type Value = Option<Vec<Vec<NodeId>>>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a function macro's arguments")
            }
            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }
            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(None)
            }
            fn visit_some<D2: de::Deserializer<'de>>(
                self,
                d: D2,
            ) -> Result<Self::Value, D2::Error> {
                Seq(NODES, "an array of arguments")
                    .read(self.0, d)
                    .map(Some)
            }
        }
        d.deserialize_option(V(b))
    }
}

/// One path part: `{name, index: [{value: [nodes]}, ...]}`.
#[derive(Clone, Copy)]
struct Part;

impl Item for Part {
    type Value = (StrId, Vec<Vec<NodeId>>);
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        struct V<'b>(&'b mut DastWriter);
        impl<'de> Visitor<'de> for V<'_> {
            type Value = (StrId, Vec<Vec<NodeId>>);
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a path part object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let mut name = None;
                let mut indices = Vec::new();
                while let Some(key) = m.next_key::<Cow<str>>()? {
                    match key.as_ref() {
                        "name" => {
                            let s: Cow<str> = m.next_value()?;
                            name = Some(self.0.intern(&s));
                        }
                        // Only each index object's `value` node list matters.
                        "index" => {
                            self.0.in_index += 1;
                            let read = m.next_value_seed(Seed(
                                &mut *self.0,
                                Seq(
                                    Field {
                                        key: "value",
                                        what: "an index object",
                                    },
                                    "an index array",
                                ),
                            ));
                            self.0.in_index -= 1;
                            indices = read?;
                        }
                        _ => {
                            m.next_value::<de::IgnoredAny>()?;
                        }
                    }
                }
                let name = name.unwrap_or_else(|| self.0.intern(""));
                Ok((name, indices))
            }
        }
        d.deserialize_map(V(b))
    }
}

/// The attributes object: (name, children) per attribute.
#[derive(Clone, Copy)]
struct Attrs;

impl Item for Attrs {
    type Value = Vec<(StrId, Vec<NodeId>)>;
    fn read<'de, D: de::Deserializer<'de>>(
        self,
        b: &mut DastWriter,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        struct V<'b>(&'b mut DastWriter);
        impl<'de> Visitor<'de> for V<'_> {
            type Value = Vec<(StrId, Vec<NodeId>)>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("an attributes object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let mut v = Vec::new();
                while let Some(key) = m.next_key::<Cow<str>>()? {
                    let name = self.0.intern(&key);
                    // Only each attribute object's `children` matter.
                    let kids = m.next_value_seed(Seed(
                        &mut *self.0,
                        Field {
                            key: "children",
                            what: "an attribute object",
                        },
                    ))?;
                    v.push((name, kids));
                }
                Ok(v)
            }
        }
        d.deserialize_map(V(b))
    }
}
