//! Changes to a document as a tree, for the fuzz targets that read DAST
//! JSON. A byte changed in the JSON keeps the shape of its document at
//! best: it never puts an `<answer>` in a `<repeat>`, which is where the
//! core panicked for weeks with the fuzzer running each night. These move
//! whole elements.

use serde_json::{Map, Value, json};

/// A small generator of numbers (splitmix64), so a change is its seed's.
struct Rng(u64);

impl Rng {
    /// A number below `n`, or 0 where `n` is.
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }

    fn pick<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.below(of.len())]
    }
}

/// What an element is put in: tags whose children the core makes again,
/// chooses among, or reads by itself, each with its attributes.
const WRAPPERS: &[(&str, &[(&str, &str)])] = &[
    ("repeat", &[("for", "1 2"), ("valueName", "v")]),
    ("repeat", &[("for", "1 2"), ("indexName", "i")]),
    ("repeatForSequence", &[("length", "3"), ("valueName", "v")]),
    ("repeatForSequence", &[("length", "0")]),
    ("group", &[]),
    ("group", &[("name", "wrapped"), ("hide", "true")]),
    ("conditionalContent", &[("condition", "true")]),
    ("select", &[("numToSelect", "2")]),
    ("option", &[]),
    ("case", &[("condition", "true")]),
    ("module", &[("name", "wrapped")]),
    ("setup", &[]),
    ("graph", &[]),
    ("list", &[]),
    ("p", &[]),
    ("answer", &[]),
];

/// Texts an element or an attribute is given.
const TEXTS: &[&str] = &[
    "", "0", "1", "3", "33", "300", "-1", "1/2", "x", "x^2", "(1,2)", "1 2 3", "true", "false",
    "NaN", "infinity", "v", "i",
];

fn text(value: &str) -> Value {
    json!({"type": "text", "value": value})
}

fn attribute(name: &str, value: &str) -> Value {
    json!({"type": "attribute", "name": name, "children": [text(value)]})
}

/// `child` in an element of `WRAPPERS`.
fn wrapped(child: Value, rng: &mut Rng) -> Value {
    let (tag, attrs) = *rng.pick(WRAPPERS);
    let attributes: Map<String, Value> = attrs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), attribute(name, value)))
        .collect();
    json!({"type": "element", "name": tag, "attributes": attributes, "children": [child]})
}

/// The JSON pointers of every `children` array under `node`, attributes'
/// too, and of every element.
fn places(node: &Value, at: &str, arrays: &mut Vec<String>, elements: &mut Vec<String>) {
    if node["type"] == "element" {
        elements.push(at.to_owned());
    }
    if let Some(attributes) = node["attributes"].as_object() {
        for (name, value) in attributes {
            // A name with a `/` or `~` needs an escape: skip its value.
            if !name.contains(['/', '~']) {
                places(value, &format!("{at}/attributes/{name}"), arrays, elements);
            }
        }
    }
    if let Some(children) = node["children"].as_array() {
        arrays.push(format!("{at}/children"));
        for (k, child) in children.iter().enumerate() {
            places(child, &format!("{at}/children/{k}"), arrays, elements);
        }
    }
}

/// A child of one of the `arrays` of `doc`, its array's pointer and place.
fn a_child(doc: &Value, arrays: &[String], rng: &mut Rng) -> Option<(String, usize)> {
    // Most arrays hold something: a few tries find one.
    (0..8).find_map(|_| {
        let array = rng.pick(arrays);
        let n = doc.pointer(array)?.as_array()?.len();
        (n > 0).then(|| (array.clone(), rng.below(n)))
    })
}

/// One change to `doc`, some of them taking a part of `donor`. None where
/// the part it would change isn't there.
fn change(doc: &mut Value, donor: &Value, rng: &mut Rng) -> Option<()> {
    let (mut arrays, mut elements) = (Vec::new(), Vec::new());
    places(doc, "", &mut arrays, &mut elements);
    let (mut from_arrays, mut from_elements) = (Vec::new(), Vec::new());
    places(donor, "", &mut from_arrays, &mut from_elements);
    if arrays.is_empty() || from_arrays.is_empty() {
        return None;
    }
    match rng.below(10) {
        // An element (or a text, or a reference) in another.
        0..=2 => {
            let (array, k) = a_child(doc, &arrays, rng)?;
            let child = &mut doc.pointer_mut(&array)?[k];
            *child = wrapped(child.take(), rng);
        }
        // A copy of a part, put anywhere.
        3 | 4 => {
            let (array, k) = a_child(donor, &from_arrays, rng)?;
            let part = donor.pointer(&array)?[k].clone();
            let into = doc.pointer_mut(rng.pick(&arrays))?.as_array_mut()?;
            into.insert(rng.below(into.len() + 1), part);
        }
        // A part in place of another.
        5 => {
            let (array, k) = a_child(donor, &from_arrays, rng)?;
            let part = donor.pointer(&array)?[k].clone();
            let (array, k) = a_child(doc, &arrays, rng)?;
            doc.pointer_mut(&array)?[k] = part;
        }
        // A part left out.
        6 => {
            let (array, k) = a_child(doc, &arrays, rng)?;
            doc.pointer_mut(&array)?.as_array_mut()?.remove(k);
        }
        // Another tag.
        7 => {
            let tag = rng.pick(crate::components::ComponentType::ALL).tag();
            doc.pointer_mut(elements.get(rng.below(elements.len()))?)?["name"] = json!(tag);
        }
        // Another element's attributes.
        8 => {
            let from = donor.pointer(from_elements.get(rng.below(from_elements.len()))?)?;
            let attributes = from["attributes"].as_object()?.clone();
            let to = doc.pointer_mut(elements.get(rng.below(elements.len()))?)?;
            let to = to["attributes"].as_object_mut()?;
            for (name, value) in attributes {
                if name != "name" && rng.below(2) == 0 {
                    to.insert(name, value);
                }
            }
        }
        // Another text.
        _ => {
            let (array, k) = a_child(doc, &arrays, rng)?;
            doc.pointer_mut(&array)?[k] = text(rng.pick(TEXTS));
        }
    }
    Some(())
}

/// `dast`, DAST JSON, with one to three changes, some of them taking a part
/// of `donor` (`dast` itself, or another document). None where either isn't
/// a tree.
pub fn mutate(dast: &[u8], donor: &[u8], seed: u64) -> Option<Vec<u8>> {
    let mut doc: Value = serde_json::from_slice(dast).ok()?;
    let donor: Value = serde_json::from_slice(donor).ok()?;
    if !doc.is_object() || !donor.is_object() {
        return None;
    }
    let mut rng = Rng(seed);
    for _ in 0..=rng.below(3) {
        // One that found nothing to change leaves the document as it was.
        let _ = change(&mut doc, &donor, &mut rng);
    }
    serde_json::to_vec(&doc).ok()
}

/// [`mutate`] of an input of [`load_and_tick`](super::fuzz::load_and_tick):
/// its document is changed and its acts kept. None for a document in the
/// binary format.
pub fn mutate_ticked(input: &[u8], donor: &[u8], seed: u64) -> Option<Vec<u8>> {
    let (dast, acts) = split(input)?;
    let (donor, _) = split(donor)?;
    let dast = mutate(dast, donor, seed)?;
    let mut out = u32::try_from(dast.len()).ok()?.to_le_bytes().to_vec();
    out.extend(dast);
    out.extend(acts);
    Some(out)
}

/// An input's document and its acts.
fn split(input: &[u8]) -> Option<(&[u8], &[u8])> {
    let (len, rest) = input.split_first_chunk::<4>()?;
    rest.split_at_checked(u32::from_le_bytes(*len) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The changes put an `<answer>` in a `<repeat>`, in few tries.
    #[test]
    fn an_answer_gets_into_a_repeat() {
        let doc = br#"{"type":"root","children":[{"type":"element","name":"p","attributes":{},"children":[{"type":"element","name":"answer","attributes":{},"children":[{"type":"text","value":"3"}]}]}]}"#;
        fn in_repeat(v: &Value, within: bool) -> bool {
            if within && v["name"] == "answer" {
                return true;
            }
            let within = within || v["name"] == "repeat";
            v["children"]
                .as_array()
                .is_some_and(|c| c.iter().any(|c| in_repeat(c, within)))
        }
        let found = (0..1000)
            .filter_map(|seed| mutate(doc, doc, seed))
            .filter(|out| in_repeat(&serde_json::from_slice(out).unwrap(), false))
            .count();
        assert!(found > 20, "{found}");
        assert_eq!(mutate(doc, doc, 7), mutate(doc, doc, 7));
        assert_eq!(mutate(b"CDST", doc, 7), None);
    }
}
