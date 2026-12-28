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

use crate::order::InOrder as _;
use std::collections::BTreeMap;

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

/// The words a host rendered for the document's language, by catalog
/// message id; empty for English.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words {
    by_id: BTreeMap<String, String>,
    refused: Vec<String>,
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
        self.by_id.is_empty()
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
