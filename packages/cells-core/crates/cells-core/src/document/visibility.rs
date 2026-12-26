//! How long each component a reader can see is on screen (CORE-REQUESTS
//! row 136), as the current core's `VisibilityTracker` measures it: a
//! renderer reports its component coming into view and leaving it
//! (`recordVisibilityChange`), and the totals since the last send go out
//! as one `isVisible` event on the document, in whole seconds.
//!
//! Wall time is the host's: every call takes `now`, in milliseconds, as
//! [`Document::animation_due`] does. So are the timers the current core
//! runs: a send every minute, and a suspension after three minutes without
//! the reader acting. None of it is a cell: no value of the document
//! follows it, and a save does not keep it.

use crate::order::Gather;
use std::collections::BTreeMap;

use super::{CompIdx, Document};

/// The measuring: when each component in view came into view, the seconds
/// counted since the last send, when that was, and whether measuring is
/// suspended.
#[derive(Debug, Clone, Default)]
pub(crate) struct Visibility {
    /// Each component in view, by when it came into view (ms).
    visible: BTreeMap<CompIdx, f64>,
    /// Seconds each component was in view since the last send, for the
    /// spells that have ended.
    pending: BTreeMap<CompIdx, f64>,
    /// When the totals were last sent (ms); none before the first.
    last_sent: Option<f64>,
    suspended: bool,
}

impl Visibility {
    /// When a spell that began at `begin` counts from: its beginning, or
    /// the last send when that is later.
    fn counted_from(&self, begin: f64) -> f64 {
        self.last_sent.map_or(begin, |sent| sent.max(begin))
    }
}

impl Document {
    /// Whether components of `comp`'s type report their visibility: the
    /// current core gives them `recordVisibilityChange`.
    pub fn records_visibility(&self, comp: CompIdx) -> bool {
        comp.index() < self.n_components()
            && crate::components::current_actions::has(
                self.component_type(comp).tag(),
                "recordVisibilityChange",
            )
    }

    /// A renderer's `recordVisibilityChange`: `comp` came into view
    /// (`visible`) or left it, at `now` (ms). A component of a type that
    /// does not report its visibility is passed over: false.
    pub fn record_visibility(&mut self, comp: CompIdx, visible: bool, now: f64) -> bool {
        if !self.records_visibility(comp) || !now.is_finite() {
            return false;
        }
        let v = &mut self.visibility;
        if visible {
            v.visible.entry(comp).or_insert(now);
        } else if let Some(begin) = v.visible.remove(&comp) {
            let seconds = (now - v.counted_from(begin)) / 1000.0;
            *v.pending.entry(comp).or_insert(0.0) += seconds;
        }
        true
    }

    /// The totals since the last send, at `now` (ms), as the `isVisible`
    /// event's body the current core sends on the document: its `object`
    /// the document, its `result` each component's whole seconds in view
    /// (rounded, those that round to none left out), keyed by component.
    /// None when nothing is to be sent. The totals start again from `now`.
    pub fn take_visibility_event(&mut self, now: f64) -> Option<serde_json::Value> {
        let root = self.root;
        let n = self.n_components();
        let v = &mut self.visibility;
        // A rebuild may leave a component measured past the components.
        v.visible.retain(|comp, _| comp.index() < n);
        v.pending.retain(|comp, _| comp.index() < n);
        let mut totals = std::mem::take(&mut v.pending);
        for (&comp, &begin) in &v.visible {
            let from = v.last_sent.map_or(begin, |sent| sent.max(begin));
            *totals.entry(comp).or_insert(0.0) += (now - from) / 1000.0;
        }
        v.last_sent = Some(now);
        let result: serde_json::Map<String, serde_json::Value> = totals
            .into_iter()
            .map(|(comp, seconds)| (comp, seconds.round()))
            .filter(|&(_, seconds)| seconds.is_finite() && seconds != 0.0)
            .map(|(comp, seconds)| (comp.get().to_string(), serde_json::Value::from(seconds)))
            .gathered();
        if result.is_empty() {
            return None;
        }
        Some(serde_json::json!({
            "verb": "isVisible",
            "object": { "componentIdx": root.get(), "componentType": "document" },
            "result": result,
        }))
    }

    /// The current core's `suspendVisibilityMeasuring`: the totals so far
    /// as the last event ([`Self::take_visibility_event`]), once; then
    /// nothing is sent until measuring resumes.
    pub fn suspend_visibility(&mut self, now: f64) -> Option<serde_json::Value> {
        if self.visibility.suspended {
            return None;
        }
        self.visibility.suspended = true;
        self.take_visibility_event(now)
    }

    /// The current core's `resumeVisibilityMeasuring`: a suspended
    /// measuring counts again from `now`, the time it was suspended left
    /// out.
    pub fn resume_visibility(&mut self, now: f64) {
        if self.visibility.suspended {
            self.visibility.suspended = false;
            self.visibility.last_sent = Some(now);
        }
    }

    /// Whether measuring is suspended: the host sends nothing on its timer
    /// while it is.
    pub fn visibility_suspended(&self) -> bool {
        self.visibility.suspended
    }
}

#[cfg(all(test, feature = "testing"))]
mod tests {
    use crate::document::Document;

    fn load(source: &str) -> Document {
        crate::testing::test_utils::load(source).expect("loads")
    }

    #[test]
    fn spells_in_view_are_totalled_in_whole_seconds() {
        let mut doc = load(r#"<p>a</p><figure name="f"><caption>c</caption></figure>"#);
        let f = doc.resolve_path("f").unwrap();
        let root = doc.root;
        assert!(doc.record_visibility(root, true, 0.0));
        assert!(doc.record_visibility(f, true, 1_000.0));
        assert!(doc.record_visibility(f, false, 3_400.0));
        // Again in view: counted from the new spell.
        assert!(doc.record_visibility(f, true, 10_000.0));
        let event = doc.take_visibility_event(12_000.0).unwrap();
        assert_eq!(event["verb"], "isVisible");
        assert_eq!(event["object"]["componentType"], "document");
        assert_eq!(event["result"][root.get().to_string()], 12.0);
        // 2.4 seconds, then 2 still in view.
        assert_eq!(event["result"][f.get().to_string()], 4.0);
        // The next send counts from this one.
        let event = doc.take_visibility_event(15_000.0).unwrap();
        assert_eq!(event["result"][f.get().to_string()], 3.0);
    }

    #[test]
    fn a_type_without_the_action_and_a_short_spell_send_nothing() {
        let mut doc = load(r#"<p>a</p><number name="n">1</number>"#);
        let n = doc.resolve_path("n").unwrap();
        assert!(!doc.record_visibility(n, true, 0.0));
        let root = doc.root;
        doc.record_visibility(root, true, 0.0);
        doc.record_visibility(root, false, 400.0);
        assert_eq!(doc.take_visibility_event(500.0), None);
    }

    /// Every tag the current core measures is measured, those that inherit
    /// the action too (CORE-REQUESTS row 249).
    #[test]
    fn a_tag_that_inherits_the_action_is_measured() {
        for (tag, outer) in [
            ("section", ""),
            ("subsection", ""),
            ("subsubsection", ""),
            ("paragraphs", ""),
            ("aside", ""),
            ("problem", ""),
            ("exercise", ""),
            ("question", ""),
            ("task", "problem"),
            ("part", "problem"),
            ("example", ""),
            ("definition", ""),
            ("note", ""),
            ("theorem", ""),
            ("proof", ""),
            ("objectives", ""),
            ("introduction", ""),
            ("conclusion", ""),
            ("statement", "problem"),
            ("solution", ""),
            ("givenAnswer", ""),
            ("div", ""),
            ("ol", ""),
            ("ul", ""),
            ("li", "ol"),
            ("sbsGroup", ""),
            ("sideBySide", ""),
            ("stack", "sideBySide"),
            ("pre", ""),
            ("paginator", ""),
        ] {
            let inner = format!(r#"<{tag} name="x">a</{tag}>"#);
            let doc = load(&match outer {
                "" => inner,
                _ => format!("<{outer}>{inner}</{outer}>"),
            });
            let x = doc.resolve_path("x").unwrap_or_else(|| panic!("<{tag}>"));
            assert!(doc.records_visibility(x), "<{tag}>");
            assert!(doc.records_visibility(doc.root), "the document");
        }
    }

    #[test]
    fn suspended_time_is_left_out() {
        let mut doc = load("<p>a</p>");
        let root = doc.root;
        doc.record_visibility(root, true, 0.0);
        let last = doc.suspend_visibility(5_000.0).unwrap();
        assert_eq!(last["result"][root.get().to_string()], 5.0);
        assert_eq!(doc.suspend_visibility(6_000.0), None);
        assert!(doc.visibility_suspended());
        doc.resume_visibility(60_000.0);
        let event = doc.take_visibility_event(62_000.0).unwrap();
        assert_eq!(event["result"][root.get().to_string()], 2.0);
    }
}
