//! The words a document shows in its own language (#2945).
//!
//! The core holds no translated text. The words it makes into the
//! document — a section's name in its automatic title ("Problem 3") — are
//! keyed by `@doenet/i18n`'s catalog message ids (`section-name.problem`),
//! and a host that shows the document in another language renders those
//! messages and hands them to the load ([`crate::LoadOptions::words`]).
//! Without a word, the core shows the English it always has.
//!
//! A message that composes other text (Fluent's `section-title-prefix`,
//! whose `$parts` selector picks the order and punctuation of a section's
//! name and number) comes as a template: the message rendered once per
//! variant, with [`NAME`] and [`NUMBER`] standing for the arguments, keyed
//! by its message id and the variant in brackets
//! (`section-title-prefix[name-number]`). The core fills the placeholders
//! in, so no Fluent selector or plural rule is run here.
//!
//! The placeholders are private-use characters, which no catalog writes; a
//! word that holds one, or a template that holds another or one twice,
//! would be misread, so it is refused and its English stays.

//!
//! A style's description (`$l.styleDescription`, #2983) is not a word but a
//! phrase, whose adjectives agree with its noun and its place, and whose
//! noun may take a plural by a count known only as the document runs. So
//! the host renders each as it is needed ([`Words::describing`]), from what
//! it describes ([`crate::style`]'s words, in English).

use crate::order::InOrder as _;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Stands for the name (`$sectionName`) in a template.
pub const NAME: char = '\u{E000}';
/// Stands for the number (`$sectionNumber`) in a template.
pub const NUMBER: char = '\u{E001}';

/// The private-use characters the placeholders are drawn from.
fn reserved(c: char) -> bool {
    ('\u{E000}'..='\u{E0FF}').contains(&c)
}

/// A piece of a template: its text, or where an argument goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece<'a> {
    /// Text shown as written.
    Text(&'a str),
    /// Where the name goes.
    Name,
    /// Where the number goes.
    Number,
}

/// The pieces of `template` in order, with no empty text between them.
pub fn pieces(template: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (at, c) in template.char_indices() {
        let piece = match c {
            NAME => Piece::Name,
            NUMBER => Piece::Number,
            _ => continue,
        };
        if at > start {
            out.push(Piece::Text(&template[start..at]));
        }
        out.push(piece);
        start = at + c.len_utf8();
    }
    if start < template.len() {
        out.push(Piece::Text(&template[start..]));
    }
    out
}

/// Renders a style's text prop in the document's language: from a JSON
/// object of the prop, the kind of thing it describes, its noun, whether it
/// is filled and the style's words in English, and a regular polygon's side
/// count, NaN for anything else. None, the English stays.
pub type Describe = dyn Fn(&str, f64) -> Option<String> + Send + Sync;

/// A host's [`Describe`], shared.
#[derive(Clone)]
struct Describer(Arc<Describe>);

impl std::fmt::Debug for Describer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Describer")
    }
}

impl PartialEq for Describer {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Describer {}

/// The words a host rendered for the document's language, by catalog
/// message id; empty for English.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    by_id: BTreeMap<String, String>,
    refused: Vec<String>,
    describer: Option<Describer>,
    /// The words of each language a document in the document writes, by its
    /// `lang` in lower case (#5574); none for almost every document.
    nested: Option<Arc<BTreeMap<String, Words>>>,
}

impl Words {
    /// The words of `entries`, refusing each that would be misread: a word
    /// that holds a placeholder character, or a template (an id ending in
    /// `]`) that holds any other, or one of them twice.
    pub fn new(entries: impl IntoIterator<Item = (String, String)>) -> Words {
        let mut words = Words::default();
        for (id, text) in entries {
            let template = id.ends_with(']');
            let mut seen = Vec::new();
            let ok = text.chars().filter(|&c| reserved(c)).all(|c| {
                let fine = template && (c == NAME || c == NUMBER) && !seen.contains(&c);
                seen.push(c);
                fine
            });
            if ok {
                words.by_id.insert(id, text);
            } else {
                words.refused.push(id);
            }
        }
        words.refused.order();
        words
    }

    /// The words of a JSON object of strings, `{"section-name.problem":
    /// "Problema", ...}`.
    pub fn from_json(json: &str) -> Result<Words, String> {
        let map: BTreeMap<String, String> =
            serde_json::from_str(json).map_err(|e| format!("words: {e}"))?;
        Ok(Words::new(map))
    }

    /// The same words, with what renders a style's descriptions.
    pub fn describing(mut self, describe: Arc<Describe>) -> Words {
        self.describer = Some(Describer(describe));
        self
    }

    /// The words of each language of a JSON object of such objects, by
    /// `lang`.
    pub fn nested_from_json(json: &str) -> Result<BTreeMap<String, Words>, String> {
        let maps: BTreeMap<String, BTreeMap<String, String>> =
            serde_json::from_str(json).map_err(|e| format!("nested words: {e}"))?;
        Ok((maps.into_iter())
            .map(|(lang, map)| (lang, Words::new(map)))
            .collect())
    }

    /// The same words, with those of the documents in the document.
    pub fn with_nested(mut self, nested: BTreeMap<String, Words>) -> Words {
        self.nested = (!nested.is_empty()).then(|| Arc::new(nested));
        self
    }

    /// Whether a document in the document writes a language.
    pub(crate) fn has_nested(&self) -> bool {
        self.nested.is_some()
    }

    /// Which of these words those of a document in the document that writes
    /// `lang` are, for [`Words::at`]: 0, the document's own, where the host
    /// gave none for it.
    pub(crate) fn place_of(&self, lang: &str) -> u16 {
        let lang = lang.trim().to_lowercase();
        (self.nested.iter().flat_map(|n| n.keys()))
            .position(|l| *l == lang)
            .map_or(0, |k| u16::try_from(k + 1).unwrap_or(0))
    }

    /// The words at `place`: the document's own at 0, else those of a
    /// document in it ([`Words::place_of`]).
    pub(crate) fn at(&self, place: u16) -> &Words {
        (usize::from(place).checked_sub(1))
            .and_then(|k| self.nested.as_ref()?.values().nth(k))
            .unwrap_or(self)
    }

    /// Whether the host renders a style's descriptions.
    pub(crate) fn describes(&self) -> bool {
        self.describer.is_some()
    }

    /// The host's rendering of the description `request` asks for
    /// ([`Describe`]).
    pub(crate) fn describe(&self, request: &str, sides: f64) -> Option<String> {
        (self.describer.as_ref()?.0)(request, sides)
    }

    /// The word for message `id`, if the host gave one that was not refused.
    pub fn get(&self, id: &str) -> Option<&str> {
        self.by_id.get(id).map(String::as_str)
    }

    /// The ids refused because they held a placeholder character where it
    /// would be misread, in order.
    pub fn refused(&self) -> &[String] {
        &self.refused
    }

    /// Whether the host gave no word (the document shows English).
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty() && self.describer.is_none() && self.nested.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_splits_into_its_pieces() {
        let t = format!("{NUMBER}. {NAME}");
        assert_eq!(
            pieces(&t),
            vec![Piece::Number, Piece::Text(". "), Piece::Name]
        );
        assert_eq!(pieces(&format!("{NAME}")), vec![Piece::Name]);
        assert_eq!(pieces("Abschnitt"), vec![Piece::Text("Abschnitt")]);
    }

    #[test]
    fn a_word_or_template_that_would_be_misread_is_refused() {
        let words = Words::new([
            ("section-name.problem".to_string(), "Problema".to_string()),
            ("section-name.note".to_string(), format!("No{NAME}ta")),
            (
                "section-title-prefix[name-number]".to_string(),
                format!("{NAME} {NUMBER}"),
            ),
            (
                "section-title-prefix[name]".to_string(),
                format!("{NAME}{NAME}"),
            ),
            (
                "section-title-prefix[number]".to_string(),
                "\u{E005}".to_string(),
            ),
        ]);
        assert_eq!(words.get("section-name.problem"), Some("Problema"));
        assert_eq!(
            words.get("section-title-prefix[name-number]"),
            Some(format!("{NAME} {NUMBER}").as_str())
        );
        assert_eq!(
            words.refused(),
            [
                "section-name.note",
                "section-title-prefix[name]",
                "section-title-prefix[number]"
            ]
        );
        assert_eq!(words.get("section-name.note"), None);
    }

    #[test]
    fn words_read_from_json() {
        let words = Words::from_json(r#"{"section-name.part": "Teil"}"#).unwrap();
        assert_eq!(words.get("section-name.part"), Some("Teil"));
        assert!(Words::from_json("[1]").is_err());
    }
}
