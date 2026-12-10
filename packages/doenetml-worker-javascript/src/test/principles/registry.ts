/**
 * The principles of `docs/principles/*.md`, one entry per id, and the Vitest
 * tags they register (`docs/principles/testing-principles.md` §2).
 *
 * `registry.test.ts` holds this file to the docs: every principle there has
 * an entry here with the same tiers and statement, and every entry here is a
 * principle there. A principle renamed, added or re-tiered in the docs fails
 * that test until this file follows.
 *
 * - `tier` is the principle's tier, or the first tier its heading names.
 * - `parts` names the second tier of a split principle ("Tier 1 to read,
 *   Tier 2 to write"). A test of that part is tagged with the part's sub-id
 *   (`VAL-7.write`) and counted in the part's tier: `principle("VAL-7",
 *   "write")`.
 * - `note` is required where the heading names no tier, and says why the
 *   entry has the one it has.
 *
 * `D…` decisions are not principles. A test pinning a decision is tagged with
 * the principle the decision serves; a test whose old behavior a decision
 * changed is tagged `changed:D…` (add the decision to `changedDecisions`).
 */

export type PrincipleTier = 1 | 2 | 3;

export type PrincipleEntry = {
    tier: PrincipleTier;
    parts?: Record<string, PrincipleTier>;
    family: string;
    /** The file under `docs/principles/` that states it. */
    doc: string;
    statement: string;
    note?: string;
};

// prettier-ignore
export const principles = {
    "COMP-1": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "a composite disappears; its content sits where it was written" },
    "COMP-2": { tier: 1, parts: { nesting: 2 }, family: "COMP", doc: "composites-and-lists.md", statement: "a list-like composite separates its items with commas" },
    "COMP-3": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "a list is read, shown and indexed as its entries" },
    "COMP-4": { tier: 2, family: "COMP", doc: "composites-and-lists.md", statement: "whether a composite or a list component is built is invisible" },
    "COLL-1": { tier: 1, family: "COLL", doc: "composites-and-lists.md", statement: "one thing or many things" },
    "COLL-2": { tier: 2, family: "COLL", doc: "composites-and-lists.md", statement: "a collection is indexed by item; a name or property after it is its own" },
    "COLL-3": { tier: 2, family: "COLL", doc: "composites-and-lists.md", statement: "a wrapper stands for its one component; with several, it is only a container" },
    "COLL-4": { tier: 2, family: "COLL", doc: "composites-and-lists.md", statement: "`<sort>` and `<shuffle>` take one type, decided at load" },
    "COLL-5": { tier: 2, family: "COLL", doc: "composites-and-lists.md", statement: "a repeat's `for` holds one type, decided at load" },
    "COMP-5": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "a repeat writes its template once per item; `valueName` and `indexName` are per iteration" },
    "COMP-6": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "`$r[k]` is iteration k, and `$r[k].x` is the `x` inside it" },
    "COMP-7": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "a shorter repeat hides iterations; a longer one brings them back as they were" },
    "COMP-8": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "a selection is made once, from the variant, and is never made again" },
    "SEL": { tier: 1, family: "SEL", doc: "composites-and-lists.md", statement: "what a random choice chooses from is the author's, and every choice can be made" },
    "SEL-1": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "what a choice chooses from comes from the DoenetML, the variant and the choice's position" },
    "SEL-2": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "whether a choice exists may depend on the reader" },
    "SEL-3": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "a choice made later is the one its position gives" },
    "SEL-4": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "a choice never fails by chance" },
    "SEL-5": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "feasibility is proven at load, over every value the parameters can take" },
    "SEL-6": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "a parameter is in an analysable form" },
    "SEL-7": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "choices depending on each other form an order" },
    "SEL-8": { tier: 2, family: "SEL", doc: "composites-and-lists.md", statement: "every option, case and iteration template is checked, picked or not" },
    "COMP-9": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "`conditionalContent` shows the first case whose condition is true, else the `<else>`" },
    "COMP-10": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "what a reader entered in a case stays with that case, through switches and reloads" },
    "COMP-11": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "a name inside a choice is visible when every branch declares it, with the same type" },
    "COMP-12": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "`<group>`" },
    "COMP-13": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "`<module>`" },
    "COMP-14": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "`<setup>`" },
    "COMP-15": { tier: 1, family: "COMP", doc: "composites-and-lists.md", statement: "`<solution>`" },
    "DIAG-1": { tier: 2, family: "DIAG", doc: "diagnostics.md", statement: "a diagnostic's level says what the author should do" },
    "DIAG-2": { tier: 2, family: "DIAG", doc: "diagnostics.md", statement: "the level follows where the condition comes from, not the code" },
    "DIAG-3": { tier: 2, family: "DIAG", doc: "diagnostics.md", statement: "a diagnostic names what the author wrote, never an internal type" },
    "DIAG-4": { tier: 2, family: "DIAG", doc: "diagnostics.md", statement: "a diagnostic is located where the author wrote the cause" },
    "DIAG-5": { tier: 2, family: "DIAG", doc: "diagnostics.md", statement: "an error does not stop the rest of the document" },
    "DIAG-6": { tier: 2, family: "DIAG", doc: "diagnostics.md", statement: "the diagnostics are the same after a reload" },
    "DIAG-7": { tier: 1, family: "DIAG", doc: "diagnostics.md", statement: "an error is decided at load, from the DoenetML alone" },
    "DIAG-8": { tier: 1, family: "DIAG", doc: "diagnostics.md", statement: "every error shows as a box in the rendered document" },
    "EDIT-1": { tier: 2, family: "EDIT", doc: "editor.md", statement: "autocomplete offers what the DoenetML accepts there, no more and no less" },
    "EDIT-2": { tier: 2, family: "EDIT", doc: "editor.md", statement: "one source; the editor reads the core's resolution" },
    "EDIT-3": { tier: 2, family: "EDIT", doc: "editor.md", statement: "help covers everything autocomplete offers, at every depth of a chain" },
    "EDIT-4": { tier: 2, family: "EDIT", doc: "editor.md", statement: "help on something with members lists them" },
    "EDIT-5": { tier: 2, family: "EDIT", doc: "editor.md", statement: "editor text follows the author-facing words" },
    "EDIT-6": { tier: 2, family: "EDIT", doc: "editor.md", statement: "the editor follows the text, not the viewer's last update" },
    "CTX-1": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "`fixed`: it follows what defines it, and nothing can push a change into it" },
    "CTX-2": { tier: 1, parts: { location: 2 }, family: "CTX", doc: "inherited-attributes.md", statement: "`fixLocation`: it cannot move, by drag or by any other write" },
    "CTX-3": { tier: 1, parts: { write: 2 }, family: "CTX", doc: "inherited-attributes.md", statement: "`draggable=\"false\"`: the reader cannot drag it; other writes still move it" },
    "CTX-4": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "`disabled`: an input, button or answer takes no input and does not act" },
    "CTX-5": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "an attribute on a container applies to its content, and an item inside opts out with its own attribute" },
    "CTX-6": { tier: 2, family: "CTX", doc: "inherited-attributes.md", statement: "generated values are fixed by default" },
    "CTX-7": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "a reference is fixed when its source is fixed or where it sits is fixed" },
    "CTX-8": { tier: 2, family: "CTX", doc: "inherited-attributes.md", statement: "other attributes follow where the reference sits, not the source's container" },
    "CTX-9": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "an unlinked copy takes the attributes written on its source, not where the source sits" },
    "CTX-10": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "display settings travel with the value, not down from containers" },
    "CTX-11": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "labels" },
    "CTX-12": { tier: 1, family: "CTX", doc: "inherited-attributes.md", statement: "`disableAfterCorrect`" },
    "INT-1": { tier: 1, family: "INT", doc: "interaction-and-state.md", statement: "an input shows the value it is bound to; editing it asks that value to change" },
    "INT-2": { tier: 1, parts: { storage: 2 }, family: "INT", doc: "interaction-and-state.md", statement: "a change travels back to what the author or reader set; derived values are never stored" },
    "INT-3": { tier: 1, parts: { edges: 2 }, family: "INT", doc: "interaction-and-state.md", statement: "a formula runs backward coordinate by coordinate, when each coordinate depends on one changeable value through `+ − × ÷` by constants" },
    "INT-4": { tier: 1, family: "INT", doc: "interaction-and-state.md", statement: "dragging a whole object moves it rigidly, or not at all" },
    "INT-5": { tier: 2, family: "INT", doc: "interaction-and-state.md", statement: "operators that snap a value invert by projecting" },
    "INT-6": { tier: 1, family: "INT", doc: "interaction-and-state.md", statement: "what blocks a change" },
    "SAVE-1": { tier: 2, family: "SAVE", doc: "interaction-and-state.md", statement: "a reload restores exactly what the reader saw" },
    "SAVE-2": { tier: 2, family: "SAVE", doc: "interaction-and-state.md", statement: "a shadow's state is its source's, and is saved once; only the reader's work is saved" },
    "SAVE-3": { tier: 2, family: "SAVE", doc: "interaction-and-state.md", statement: "saved state is keyed by a document-derived id, not by build order" },
    "SAVE-4": { tier: 1, family: "SAVE", doc: "interaction-and-state.md", statement: "hidden or withheld content keeps the reader's work" },
    "SAVE-5": { tier: 3, family: "SAVE", doc: "interaction-and-state.md", statement: "a component's index is allocation order, and is not guaranteed to stay the same", note: "\"not a guarantee\": a test of it pins today's allocation order" },
    "ACT-1": { tier: 1, family: "ACT", doc: "interaction-and-state.md", statement: "an action acts when clicked or triggered, unless it is disabled" },
    "ACT-2": { tier: 1, family: "ACT", doc: "interaction-and-state.md", statement: "`newValue` is evaluated when the action runs, and changes its target through the target's inverse" },
    "ACT-2a": { tier: 1, family: "ACT", doc: "interaction-and-state.md", statement: "`newValue` is read as the target's type" },
    "ACT-3": { tier: 2, family: "ACT", doc: "interaction-and-state.md", statement: "actions run one after another, and each sees the result of the previous one" },
    "ACT-4": { tier: 2, family: "ACT", doc: "interaction-and-state.md", statement: "a bare `$uv` is the same button; an `extend` or `copy` is a new button that carries no triggers" },
    "ANS-1": { tier: 1, family: "ANS", doc: "interaction-and-state.md", statement: "credit records the last submission; it is not a live grade" },
    "ANS-2": { tier: 1, parts: { references: 2 }, family: "ANS", doc: "interaction-and-state.md", statement: "an answer's responses are its inputs; with no inputs, the references inside its awards" },
    "ANS-4": { tier: 1, family: "ANS", doc: "interaction-and-state.md", statement: "an answer's type comes from its input" },
    "ANS-3": { tier: 1, family: "ANS", doc: "interaction-and-state.md", statement: "`maxNumAttempts` and `disableAfterCorrect` stop submission" },
    "ANS-5": { tier: 1, family: "ANS", doc: "interaction-and-state.md", statement: "a part with nothing to weigh carries no weight" },
    "VAR-1": { tier: 1, family: "VAR", doc: "interaction-and-state.md", statement: "the same variant index gives the same selections" },
    "VAR-2": { tier: 1, family: "VAR", doc: "interaction-and-state.md", statement: "adding content that is not random does not change a variant's selections" },
    "VAR-3": { tier: 3, family: "VAR", doc: "interaction-and-state.md", statement: "with unique variants (the default), adding any random component re-maps every variant" },
    "NAME-0": { tier: 1, family: "NAME", doc: "references-extend-copy.md", statement: "every name is matched exactly, as written" },
    "NAME-1": { tier: 1, family: "NAME", doc: "references-extend-copy.md", statement: "nearest match wins; a tie is an error, not a guess" },
    "NAME-2": { tier: 1, family: "NAME", doc: "references-extend-copy.md", statement: "paths walk down through names, copies and indices" },
    "NAME-3": { tier: 1, family: "NAME", doc: "references-extend-copy.md", statement: "names inside a copy or a repeat iteration are private" },
    "NAME-4": { tier: 1, family: "NAME", doc: "references-extend-copy.md", statement: "a reference resolves where it is written, among what is written" },
    "NAME-5": { tier: 2, family: "NAME", doc: "references-extend-copy.md", statement: "an attribute resolves as if it were written in a child of its component" },
    "NAME-6": { tier: 1, family: "NAME", doc: "references-extend-copy.md", statement: "external content is sealed" },
    "NAME-7": { tier: 1, parts: { reporting: 3 }, family: "NAME", doc: "references-extend-copy.md", statement: "cycles terminate and are reported" },
    "REF-0": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "a tag you write makes that tag" },
    "REF-1": { tier: 1, parts: { parity: 2 }, family: "REF", doc: "references-extend-copy.md", statement: "`$x` is shorthand for the unadorned `extend`" },
    "REF-1a": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "a bare reference to an input is the input's value" },
    "REF-2": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "a reference is linked in both directions" },
    "REF-3": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "an attribute written on an extend replaces the source's; the rest are inherited" },
    "REF-3a": { tier: 2, family: "REF", doc: "references-extend-copy.md", statement: "alternative pairs" },
    "REF-4": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "children written inside an extend are appended after the source's" },
    "REF-4a": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "of a child a component uses only one of, the last one written wins" },
    "REF-5": { tier: 2, family: "REF", doc: "references-extend-copy.md", statement: "a different tag is allowed only between related types; any other pair is an error" },
    "REF-6": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "a reference inside an extend means what it means in the source, or its counterpart in the extend" },
    "REF-7": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "an extend is the same component again; it cannot change what a tag makes" },
    "REF-8": { tier: 1, family: "REF", doc: "references-extend-copy.md", statement: "an extend's descendants are reached through the extend's own name, and an unnamed reference creates no names" },
    "REF-9": { tier: 2, family: "REF", doc: "references-extend-copy.md", statement: "an extend shares state, not identity" },
    "REF-10": { tier: 2, family: "REF", doc: "references-extend-copy.md", statement: "an extend re-derives from the source's definition; an extend of a property takes the computed value" },
    "CPY-1": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "a copy behaves as the source's DoenetML pasted in place" },
    "CPY-2": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "`copyWithState` starts from the source's current reader state, and keeps that snapshot" },
    "CPY-8": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "`copyWithState` keeps its source's random choices, however deeply nested; a child added to a copy draws its own" },
    "CPY-3": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "references inside a copy stay live; ones that pointed into the source now point into the copy" },
    "CPY-4": { tier: 2, family: "CPY", doc: "references-extend-copy.md", statement: "a copy of a reference pastes what the reference points to" },
    "CPY-5": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "a copy of a property or a list entry holds a value" },
    "CPY-6": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "references to names outside the copied part keep their referents" },
    "CPY-7": { tier: 1, family: "CPY", doc: "references-extend-copy.md", statement: "to start from another component's current value, copy its value, not the component" },
    "VAL-1": { tier: 1, family: "VAL", doc: "values-and-attributes.md", statement: "`$x.prop` is a new value, not the component" },
    "VAL-2": { tier: 1, family: "VAL", doc: "values-and-attributes.md", statement: "a property reference is two-way" },
    "TYPE": { tier: 1, family: "TYPE", doc: "values-and-attributes.md", statement: "every value a reference reaches has one type, decided from the DoenetML" },
    "TYPE-1": { tier: 2, family: "TYPE", doc: "values-and-attributes.md", statement: "a property's type is fixed by its component, or worked out at load" },
    "TYPE-2": { tier: 2, family: "TYPE", doc: "values-and-attributes.md", statement: "entries may differ in type, each decided at load" },
    "TYPE-3": { tier: 2, family: "TYPE", doc: "values-and-attributes.md", statement: "a type that can't be decided is an error at load" },
    "TYPE-4": { tier: 2, family: "TYPE", doc: "values-and-attributes.md", statement: "saved state never decides a type" },
    "TYPE-5": { tier: 2, family: "TYPE", doc: "values-and-attributes.md", statement: "a type, tag or property named in an attribute is written literally" },
    "VAL-3": { tier: 1, family: "VAL", doc: "values-and-attributes.md", statement: "a reference where a value is read acts as that value written there" },
    "VAL-4": { tier: 2, family: "VAL", doc: "values-and-attributes.md", statement: "number formatting follows a reference that is the whole content, not one used as an operand" },
    "VAL-5": { tier: 1, family: "VAL", doc: "values-and-attributes.md", statement: "a reference to one thing that isn't there is missing, and shows as a blank" },
    "VAL-10": { tier: 2, family: "VAL", doc: "values-and-attributes.md", statement: "`hide` and `fixed` do not pass through value positions" },
    "VAL-6": { tier: 1, parts: { write: 2 }, family: "VAL", doc: "values-and-attributes.md", statement: "plain text is parsed as the attribute's type; a reader's write over it is kept" },
    "VAL-7": { tier: 1, parts: { write: 2 }, family: "VAL", doc: "values-and-attributes.md", statement: "an attribute that is exactly one reference *is* that reference, in both directions" },
    "VAL-8": { tier: 1, parts: { write: 2 }, family: "VAL", doc: "values-and-attributes.md", statement: "an attribute written as an expression is recomputed from its references" },
    "VAL-11": { tier: 2, family: "VAL", doc: "values-and-attributes.md", statement: "a write lands on whoever supplied the value" },
    "VAL-12": { tier: 1, family: "VAL", doc: "values-and-attributes.md", statement: "a list written as text is split by one rule: commas if there is one, spaces otherwise" },
    "VAL-9": { tier: 1, parts: { targets: 2 }, family: "VAL", doc: "values-and-attributes.md", statement: "a list entry stands for the component it came from" },
    "VAL-9a": { tier: 1, parts: { hide: 2 }, family: "VAL", doc: "values-and-attributes.md", statement: "a hidden entry is not drawn but still counts; a list's own attributes act as a container's" },
} as const satisfies Record<string, PrincipleEntry>;

export type PrincipleId = keyof typeof principles;

/** Tags that are not principle ids. */
export const otherTags = {
    tier1: "checks a Tier 1 principle, an author guarantee: a new core must pass it before it ships",
    tier2: "checks a Tier 2 principle, a consistency invariant: a new core should hold it",
    tier3: "pins incidental behavior (Tier 3): a rewrite may change it",
    internal:
        "reads private state (core.core, componentInfoObjects, state variables that are not public properties, census counts), so another core need not pass it",
    rendering: "checks what is rendered, not a principle",
    math: "checks math or feature correctness, not a principle",
} as const;

/**
 * Decisions whose tests are tagged `changed:D…`: tests of behavior the
 * decision deliberately changed, counted as expected changes rather than
 * gaps. Add a decision here before tagging a test with it.
 */
export const changedDecisions: readonly string[] = [
    "D59",
    "D75",
    "D80",
    "D88",
    "D89",
];

/** Every tag a test may carry, as Vitest's `test.tags` registers them. */
export function principleTagDefinitions(): {
    name: string;
    description: string;
}[] {
    const tags: { name: string; description: string }[] = [];
    for (const [id, entry] of Object.entries(principles) as [
        string,
        PrincipleEntry,
    ][]) {
        tags.push({
            name: id,
            description: `Tier ${entry.tier}: ${entry.statement} (${entry.doc})`,
        });
        for (const [part, tier] of Object.entries(entry.parts ?? {})) {
            tags.push({
                name: `${id}.${part}`,
                description: `Tier ${tier}: the ${part} part of ${id}`,
            });
        }
    }
    for (const [name, description] of Object.entries(otherTags)) {
        tags.push({ name, description });
    }
    for (const decision of changedDecisions) {
        tags.push({
            name: `changed:${decision}`,
            description: `behavior ${decision} deliberately changed (docs/principles/decisions.md)`,
        });
    }
    return tags;
}
