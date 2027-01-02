//! Text markup: the inline tags around text (`<em>`, `<q>`, `<c>`, ...),
//! the single characters (`<mdash/>`, `<lq/>`, ...) with the line break and
//! the rule, and the plain blocks (`<pre>`, `<blockQuote>`). None has
//! props: what each looks like is its renderer's. (`<div>`, `<span>` and
//! the lists hold check work, ADR 0097: `check_work.rs`.)
//! Each tag is a type of its own, a row of one of three definitions'
//! tables, so a renderer is told which tag it draws.
//!
//! What each shows in text is the current core's `text`: an inline tag
//! its children's, a `<q>`, `<sq>` or `<tag>` between its delimiters, a
//! character the character, a break a space, a rule nothing.

/// The inline tags: each a container around its children.
pub(crate) mod inline {
    use crate::compile::api::*;
    use crate::components::TextKind;
    use crate::components::define::*;

    component! {
        /// An inline tag around text.
        tags {
            /// `<em>`: emphasized text.
            "em",
            /// `<alert>`: bold text.
            "alert",
            /// `<term>`: a term being defined, drawn as an `<alert>`.
            "term",
            /// `<q>`: double-quoted text; its text is between straight
            /// quotes, as the current core's.
            "q" => .text(TextKind::Delimited("\"", "\"")),
            /// `<sq>`: single-quoted text.
            "sq" => .text(TextKind::Delimited("'", "'")),
            /// `<c>`: inline code.
            "c",
            /// `<attr>`: an attribute name, drawn as code.
            "attr",
            /// `<tag>`: its text as an opening tag, `<text>`.
            "tag" => .text(TextKind::Delimited("<", ">")),
            /// `<tagc>`: its text as a closing tag, `</text>`.
            "tagc" => .text(TextKind::Delimited("</", ">")),
            /// `<tage>`: its text as a self-closing tag, `<text/>`.
            "tage" => .text(TextKind::Delimited("<", "/>")),
            // markup-text group
            /// `<delete>`: text marked as deleted, drawn struck through;
            /// its text is its children's, as the current core's.
            "delete",
            /// `<insert>`: text marked as inserted, drawn underlined; its
            /// text is its children's.
            "insert",
        }
        flags: [container, gathered_whole],
        props {
            // What it shows in text, read back (`$e.text`): its children's
            // text, between its delimiters; made only where read (ADR 0127).
            text: by_planner { text, derived },
        }
        planner: Plan(plan),
    }

    /// Its `text` where a reference reads it: its children's text joined,
    /// between its delimiters (a `<q>`'s quotes).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let text = match ctx.reads_prop("text") {
            false => Wire::absent(),
            true => match ctx.children_joined(&mut wiring)? {
                None => Wire::absent(),
                Some(joined) => match ctx.component_type().text_kind() {
                    Some(TextKind::Delimited(before, after)) => {
                        let joined = wiring.hidden(joined);
                        let [b, a] = [before, after].map(|t| {
                            let id = ctx.intern(t);
                            wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))))
                        });
                        Wire::computed(
                            crate::components::containers::section::join_with(
                                3,
                                crate::program::texts::Sep::Empty,
                            ),
                            vec![b, joined, a],
                        )
                    }
                    _ => Wire::from(joined),
                },
            },
        };
        wiring.set_planned(Planned { text });
        Ok(wiring)
    }
}

impl crate::components::ComponentType {
    /// Whether this is an inline markup tag ([`inline`]): text around its
    /// children, which shows their text.
    pub(crate) fn is_inline_markup(self) -> bool {
        use crate::components::ComponentType as C;
        matches!(
            self,
            C::Em
                | C::Alert
                | C::Term
                | C::Q
                | C::Sq
                | C::C
                | C::Attr
                | C::Tag
                | C::Tagc
                | C::Tage
                | C::Delete
                | C::Insert
        )
    }
}

/// The characters, the break and the rule: no children, no props.
pub(crate) mod character {
    use crate::components::TextKind;
    use crate::components::define::*;

    /// What a character shows in text: itself.
    const fn shows(character: &'static str) -> TextKind {
        TextKind::Delimited(character, "")
    }

    component! {
        /// An empty element: a character, a break or a rule.
        tags {
            /// `<ndash/>`: an en dash.
            "ndash" => .text(shows("–")),
            /// `<mdash/>`: an em dash.
            "mdash" => .text(shows("—")),
            /// `<nbsp/>`: a non-breaking space.
            "nbsp" => .text(shows("\u{a0}")),
            /// `<ellipsis/>`: a horizontal ellipsis.
            "ellipsis" => .text(shows("…")),
            /// `<lq/>`: a left double quotation mark.
            "lq" => .text(shows("“")),
            /// `<rq/>`: a right double quotation mark.
            "rq" => .text(shows("”")),
            /// `<lsq/>`: a left single quotation mark.
            "lsq" => .text(shows("‘")),
            /// `<rsq/>`: a right single quotation mark.
            "rsq" => .text(shows("’")),
            /// `<br/>`: a line break, a space in text (`p.content`).
            "br" => .text(shows(" ")),
            /// `<hr/>`: a horizontal rule, a block; no text.
            "hr" => .text(shows("")),
        }
        // A bare reference makes another (REFERENCES-1.2, #5759).
        flags: [copyable],
        children: None,
        planner: Props,
    }
}

/// The plain blocks: each a container around its children.
pub(crate) mod block {
    use crate::components::define::*;

    component! {
        /// A block around its children.
        tags {
            /// `<pre>`: preformatted text, its whitespace kept.
            "pre",
            /// `<blockQuote>`: a quotation set off as a block.
            "blockQuote",
        }
        flags: [container, gathered_whole],
        list_item: Wrapper,
        planner: Props,
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "markup.spec.rs"]
mod spec;

#[cfg(all(test, feature = "testing"))]
mod tests {
    use crate::testing::test_utils::load;

    /// The text the component named `name` shows.
    fn text(source: &str, name: &str) -> String {
        let doc = load(source).unwrap();
        doc.rendered_text(doc.resolve_path(name).unwrap())
    }

    #[test]
    fn a_character_shows_as_itself() {
        assert_eq!(
            text(r#"<p name="p">1 <ndash/> 2 <mdash/> that's it</p>"#, "p"),
            "1 – 2 — that's it"
        );
        assert_eq!(
            text(r#"<p name="p">act<nbsp/>like<nbsp/>one</p>"#, "p"),
            "act\u{a0}like\u{a0}one"
        );
        assert_eq!(
            text(r#"<p name="p">we could do that<ellipsis/></p>"#, "p"),
            "we could do that…"
        );
        assert_eq!(
            text(r#"<p name="p"><rq/><lq/><rsq/><lsq/></p>"#, "p"),
            "”“’‘"
        );
    }

    #[test]
    fn a_break_shows_as_a_space_and_a_rule_as_nothing() {
        let source = r#"<p name="a">a<br/>b</p><p name="p">$a.text</p>"#;
        assert_eq!(text(source, "a"), "a b");
        assert_eq!(text(source, "p"), "a b");
        assert_eq!(text(r#"<div name="d">a<hr/>b</div>"#, "d"), "ab");
    }

    #[test]
    fn an_inline_tag_shows_its_children_between_its_delimiters() {
        assert_eq!(
            text(
                r#"<p name="p"><em>a</em> <alert>b</alert> <term>c</term> <c>d</c> <attr>e</attr> <span>f</span></p>"#,
                "p"
            ),
            "a b c d e f"
        );
        assert_eq!(
            text(r#"<p name="p"><q>hi</q> <sq>there</sq></p>"#, "p"),
            "\"hi\" 'there'"
        );
        assert_eq!(
            text(
                r#"<p name="p"><tag>p</tag><tagc>p</tagc><tage>br</tage></p>"#,
                "p"
            ),
            "<p></p><br/>"
        );
    }

    // markup-text group
    #[test]
    fn deleted_or_inserted_text_shows_as_itself() {
        assert_eq!(
            text(
                r#"<p name="p">a <delete>b</delete> <insert>c</insert> d</p>"#,
                "p"
            ),
            "a b c d"
        );
    }

    #[test]
    fn a_value_inside_markup_shows_its_value() {
        assert_eq!(
            text(
                r#"<blockQuote name="b"><em><number>3</number></em> and <q><text>x</text></q></blockQuote>"#,
                "b"
            ),
            "3 and \"x\""
        );
    }
}
