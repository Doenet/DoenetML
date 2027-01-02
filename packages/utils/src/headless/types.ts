import type { DiagnosticRecord, Position } from "../diagnostics/types";
import type { ReaderStyleOverrides } from "../style/readerOverrides";
import type { LocaleData } from "@doenet/i18n";

/**
 * The interface between `@doenet/doenetml-headless` and a DoenetML core.
 *
 * A core that implements this can be run without a browser: created from a
 * document, a variant and an optional saved state, driven by actions, and read
 * for its answers, credit and diagnostics. `@doenet/doenetml-headless` depends
 * on this interface alone, so another core can stand in for the one it runs
 * without changing that package's API or CLI. It runs the cells core's
 * (`packages/doenetml-worker/src/cells/headless.ts`); the JavaScript core's
 * implementation is `createJavascriptHeadlessCoreFactory` in
 * `@doenet/doenetml-worker-javascript/headless`.
 *
 * It lives here, rather than in either package, so that both can import it
 * without depending on each other.
 */
export interface HeadlessCore {
    /** What this core can do beyond the required members. */
    readonly capabilities: HeadlessCoreCapabilities;

    /** The variant this core is running, numbered from 1. */
    readonly variantIndex: number;

    /** How many variants the document has. */
    readonly numVariants: number;

    /** The variants' names in order, so that variant `i` is the entry at
     * `i - 1`. */
    readonly variantNames: readonly string[];

    /**
     * Run an action on a component, as a renderer would, and wait for the
     * document to settle. The component may be an entry of a list as it is
     * drawn, by the index the flat DAST gives it.
     * Rejects if the core refuses the action itself.
     * Resolves with the changes the action asked for that the core refused
     * because a component, or a source it shadows, is `fixed` or has
     * `fixLocation`: the action ran, and those changes did not happen.
     */
    dispatchAction(action: HeadlessAction): Promise<HeadlessActionResult>;

    /**
     * Resolve a reference path such as `r[3].g.p` (with or without the leading
     * `$`) from the document root, expanding whatever composites the path runs
     * through. A path resolves only if each step resolves uniquely from the one
     * before it, which is what makes it a stable key for the component.
     * Throws if `path` is not written as names joined by `.` with literal
     * indices.
     */
    resolvePath(path: string): Promise<HeadlessPathResolution>;

    /** The component's children, in order, as the document holds them now. */
    getChildren(componentIdx: number): Promise<HeadlessComponent[]>;

    /**
     * The current values of the named properties of a component. A property
     * is a public state variable: what an author reads as `$c.name`, the
     * names the schema lists as the component's `properties`. A name the
     * component does not have, and the name of a state variable that is not
     * public, are absent from the result. `setValue` reads `disabled`,
     * `fixed`, `fixLocation`, `draggable`, `numChoices`, `selectMultiple`,
     * `inline`, `numRows`, `numColumns`, `numDimensions`, `xs`, `value`,
     * `immediateValue` and `selectedIndices`. How a value is written (a math
     * as a tree or as text) is the core's; compare one core's values with
     * each other, not across cores.
     */
    readProperties(
        componentIdx: number,
        propertyNames: string[],
    ): Promise<Record<string, unknown>>;

    /**
     * The document as flat DAST: the tree a renderer would hold now, after
     * the load and every action since, as the core's worker sends it to the
     * prototype's renderers (elements, their children, and the props each
     * draws). An element that draws a component has that component's
     * `componentIdx` as its `data.id`; an error the core draws is an element
     * of type `"error"`, or one named `_error`. Computed when asked, so a
     * caller that never asks pays nothing for it.
     */
    getFlatDast(): Promise<HeadlessFlatDast>;

    /**
     * The document's scored parts, in the order a reader meets them (a
     * repeat's iteration by iteration, a select's in the order selected):
     * each `<answer>`, and each component scored as a whole, such as a
     * `<pretzel>`, the parts the document numbers as its answers. Not
     * included: a copy that shadows one (the part itself is reported once), a
     * part whose content has not been created (inside an unopened
     * `<solution>`), and the `<answer>` that gives each of a pretzel's
     * problems' answer, which the pretzel turns into text.
     *
     * Rejects, saying so, on a core whose `capabilities.grading` is `false`.
     */
    getAnswers(): Promise<HeadlessAnswer[]>;

    /**
     * The document's own credit. Like `getAnswers`, present on every core
     * but supported only where `capabilities.grading` is `true`; elsewhere
     * it rejects, saying the core does not support it.
     */
    getDocumentCredit(): Promise<HeadlessDocumentCredit>;

    /**
     * What the reference `ref` (`$P.x`, `$m.x[3].y`, `$l[2]`: one reference,
     * with literal indices) shows and is now, as if an author had written it
     * as the last child of the component `at` names: `at` is a path from the
     * root, as `resolvePath` takes it (`$sec2`, `$r[2]`, `$g.p`), and the
     * document's root when left out. The reference is in `at`'s scope, and
     * in the iteration or pick `at` names, and reads the live document,
     * after the load and every action since.
     *
     * Asking changes nothing in the document: no component is added, and
     * what it shows (`getFlatDast`), saves (`serializeState`) and reports
     * (`getDiagnostics`) is the same after as before, even when `at` names
     * a component made from its content (a `<math>`, a `<text>`, a
     * self-closing `<point>`), which the reference is not made part of.
     *
     * A core may need the references declared when it is created
     * (`HeadlessCoreOptions.references`): on such a core, asking about a
     * reference and place not declared rejects, saying so. A reference that
     * names nothing is not a rejection: it resolves to what the core makes
     * of it, with its diagnostics. Rejects if `at` does not name one
     * component, if `ref` is not one reference with literal indices, and,
     * saying so, on a core whose `capabilities.showReference` is `false`.
     */
    showReference(ref: string, at?: string): Promise<HeadlessReferenceShown>;

    /** Every diagnostic the document has reported so far, of every type. */
    getDiagnostics(): Promise<DiagnosticRecord[]>;

    /**
     * The document's state as the viewer reports it to a host
     * (`reportScoreAndState`'s `state`), including its `data_format_version`.
     */
    serializeState(): Promise<HeadlessSavedState>;

    /**
     * Replace the running document's state with a saved one. Present only on a
     * core whose `capabilities.loadState` is `true`; a core without it applies
     * a saved state only when it is created, so a caller makes a new core for
     * each state instead.
     */
    loadState?(savedState: HeadlessSavedState): Promise<void>;

    /**
     * Let `ms` milliseconds pass for the document: each running animation
     * (`<animateFromSequence>`) takes the steps that fall due in that time,
     * in the order they are due (steps due at the same time run in an order
     * of the core's own), and the call resolves when the document has
     * settled. The time is the document's own, not the computer's: it passes
     * only in this call, so an animation never steps in a core whose caller
     * doesn't make it, and the steps taken don't depend on how long anything
     * takes to compute. Present only on a core whose `capabilities.clock` is
     * `true`. Rejects if `ms` is not a finite number at least 0, and then no
     * time passes. Rejects partway if a step fails, or if more steps are due
     * than the core takes in one call (thousands): the steps taken stand, and
     * the time is the last one's.
     */
    advanceTime?(ms: number): Promise<void>;

    /**
     * Replace the reader's style overrides the document is drawn with
     * (`HeadlessCoreOptions.styleOverrides`), as a viewer does when its host
     * changes them: every style they touch is drawn anew, and `null` clears
     * them. Resolves when the document has settled. They are the host's, not
     * the document's: the state saved (`serializeState`) doesn't hold them,
     * so a core made from it has them only if its caller gives them again.
     * Present only on a core whose `capabilities.styleOverrides` is `true`.
     */
    setStyleOverrides?(
        styleOverrides: ReaderStyleOverrides | null,
    ): Promise<void>;

    /** Release everything the core holds. The core cannot be used after. */
    terminate(): Promise<void>;
}

export type HeadlessCoreCapabilities = {
    /** Whether `loadState` is implemented. */
    readonly loadState: boolean;
    /**
     * Whether `getAnswers` and `getDocumentCredit` are supported. A core
     * without grading still has both, and they reject with an error that says
     * the core does not support them.
     */
    readonly grading: boolean;
    /**
     * Whether `showReference` is supported. A core without it still has
     * `showReference`, and it rejects with an error that says the core does
     * not support it.
     */
    readonly showReference: boolean;
    /** Whether `advanceTime` is implemented; left out, it is not. */
    readonly clock?: boolean;
    /**
     * Whether the core draws a document with a reader's style overrides:
     * it takes `HeadlessCoreOptions.styleOverrides` and implements
     * `setStyleOverrides`. Left out, it does neither, and a core may ignore
     * the option.
     */
    readonly styleOverrides?: boolean;
};

export type HeadlessCoreOptions = {
    /** The DoenetML source of the document. */
    doenetML: string;
    /** The variant to run, numbered from 1. Defaults to 1. */
    variantIndex?: number;
    /** Viewer flags, as `DoenetViewer` takes them. */
    flags?: Record<string, unknown>;
    /**
     * A saved state to start from: a `reportScoreAndState` payload, as the
     * viewer reported it. A core applies it as it is; checking that it
     * belongs to this document and variant is the caller's job.
     */
    savedState?: HeadlessSavedState | null;
    /**
     * The references the caller will ask about with `showReference`, each
     * with its place. A core that resolves references only when it compiles
     * the document compiles these with it, still apart from the document:
     * not in its source or saved state, drawing nothing, reporting nothing
     * in its diagnostics and changing no component. A core that resolves a
     * reference when asked may ignore them. On a core that needs them,
     * `showReference` rejects a reference and place not declared here.
     */
    references?: HeadlessReferenceSite[];
    /**
     * A reader's style overrides, as `DoenetViewer` takes them
     * (`styleOverrides`): a palette the whole document is drawn with and
     * values for each style number, which win over the author's
     * `<stylePalette>` and `<styleDefinition>`s. They are the host's, not
     * the document's: not in its saved state. Only a core whose
     * `capabilities.styleOverrides` is `true` draws them; another may
     * ignore them.
     */
    styleOverrides?: ReaderStyleOverrides | null;
    /**
     * The host's locale and the catalogs it loaded, as the viewer sends
     * them. A `<document lang>` names its own language, whose words are
     * shown only with that language's catalog here. None: English.
     */
    localeData?: LocaleData;
    /**
     * The load's random seed: what a sampler without
     * `variantDeterminesSeed` draws from. Left out, a new load draws one,
     * so it draws again (#3011). A test runner gives one, so that its runs
     * are the same. A core that draws otherwise may ignore it.
     */
    seed?: number;
};

/** A reference and its place, as `showReference` takes them. */
export type HeadlessReferenceSite = {
    /** The reference, as an author writes it: `$P.x`, `$l[2]`. */
    ref: string;
    /** A path from the root to the component it is written in, as
     * `resolvePath` takes it; the document's root when left out. */
    at?: string;
};

/** What `showReference` gives: what the reference shows, what it is, and
 * the diagnostics it causes. */
export type HeadlessReferenceShown = {
    /**
     * What the reference shows: the flat DAST it is drawn as, read as
     * `getFlatDast`'s is, its root's children being what the reference
     * draws, in order. An element's `data.id` is the core's own, made for
     * the call; nothing else in the document has it.
     */
    flatDast: HeadlessFlatDast;
    /**
     * What the reference makes, in order: each component, with its `value`
     * property, or its `coords` where it has no `value` (a point's), as
     * `readProperties` reads them (each core writes a math its own way). A
     * component with neither that holds others (a list) stands for what it
     * holds; one with neither that holds nothing has no `value`.
     */
    value: HeadlessReferenceValue[];
    /**
     * The diagnostics the reference causes where it is written, as the
     * document would report them if it had the reference (an error for a
     * reference that names nothing). None of them is among the document's
     * diagnostics.
     */
    diagnostics: HeadlessReferenceDiagnostic[];
};

/** A diagnostic a reference causes (`HeadlessReferenceShown.diagnostics`). */
export type HeadlessReferenceDiagnostic = DiagnosticRecord & {
    /**
     * Whether it is marked in the reference: its `position` is then in
     * `ref`, and its `sourceDoc` means nothing. Otherwise it is marked in
     * the document's source, as `getDiagnostics`' are.
     */
    inReference: boolean;
};

/** One component a reference makes (`HeadlessReferenceShown.value`). */
export type HeadlessReferenceValue = {
    /** Its type as an author knows it. */
    componentType: string;
    /** Its `value` property, or its `coords`; absent with neither. */
    value?: unknown;
};

/** Creates cores. Each core implementation provides one. */
export type HeadlessCoreFactory = {
    /**
     * The `data_format_version` the cores write into a saved state, and the
     * only one they read back. On the factory rather than on a core, so that a
     * saved state can be checked before a core is made from it.
     */
    readonly dataFormatVersion: string;
    create(options: HeadlessCoreOptions): Promise<HeadlessCore>;
};

/**
 * A saved state: the payload the viewer delivers through
 * `reportScoreAndState` (and `SPLICE.reportScoreAndState`). Opaque except for
 * the fields named here, which are the ones a caller checks before using it.
 */
export type HeadlessSavedState = {
    data_format_version?: unknown;
    cid?: unknown;
    coreInfo?: unknown;
    coreState?: unknown;
    attemptNumber?: unknown;
    onSubmission?: unknown;
    [key: string]: unknown;
};

export type HeadlessAction = {
    componentIdx: number;
    actionName: string;
    args?: Record<string, unknown>;
};

export type HeadlessActionResult = {
    /**
     * Each change the action asked for that was refused because
     * `componentIdx` (the component the action changed, or a source it
     * shadows) is `fixed` or has `fixLocation`. A change asked for by an
     * action it set off (an `<updateValue>` or `<callAction>` triggered by
     * the change) is not among them.
     */
    refusedChanges: {
        componentIdx: number;
        stateVariable: string;
        reason: "fixed" | "fixLocation";
    }[];
};

export type HeadlessComponent = {
    /**
     * The component's index in this core. Stable only while the document
     * source does not change, so not a key to store.
     */
    componentIdx: number;
    componentType: string;
};

export type HeadlessPathResolution =
    | { status: "resolved"; component: HeadlessComponent }
    /** Nothing in the document answers to the path. */
    | { status: "notFound" }
    /**
     * More than one component answers to some step of the path, so the path
     * is not a stable key for anything.
     */
    | { status: "notUnique" };

export type HeadlessAnswer = HeadlessComponent & {
    /**
     * The answer's stable key: the shortest path from the document root that
     * reaches it and nothing else, written as a reference without the `$`
     * (`r[3].g.ans`). `null` when no such path exists, which is the case for a
     * name that is not unique from the root and for an answer with no name on
     * its way from the root.
     */
    stableKey: string | null;
    /** Where the answer is written in the source, when the core knows. */
    position?: Position;
    /**
     * The credit the answer would get if it were submitted now, computed from
     * its current inputs. It ignores attempt limits and is not reduced by
     * `creditByAttempt`.
     */
    creditAchievedIfSubmit: number;
    /**
     * Given when `creditAchievedIfSubmit` could not be computed, and says so:
     * it is then `stored.creditAchieved`, not recomputed.
     */
    error?: string;
    /**
     * Values the document holds as they were stored, not recomputed: after a
     * saved state is loaded, these are whatever the saved state said.
     */
    stored: {
        creditAchieved: number;
        numSubmissions: number;
    };
    /**
     * The inputs that are the answer's own children, in order, so that
     * `inputs[n - 1]` is the input at position `n`; none for a part scored as
     * a whole, such as a `<pretzel>`. An input the answer uses
     * through `forAnswer` is not here; it is reached by its own path.
     */
    inputs: HeadlessComponent[];
};

export type HeadlessDocumentCredit = {
    /**
     * The document's credit if every answer were submitted now. 1 when the
     * document weighs nothing (no scored part, or every weight 0), as in
     * `creditAchieved`. A `<problem>` or other aggregating section in it that
     * weighs nothing (no answers, or every weight 0) has full credit of its
     * own but carries no weight in the document.
     */
    creditAchievedIfSubmit: number;
    /** The document's credit from the stored credit of its parts. */
    stored: {
        creditAchieved: number;
    };
};

/**
 * A child of a flat DAST element: text, or a reference to another element by
 * its `id` (its index in `HeadlessFlatDast.elements`).
 */
export type HeadlessFlatDastContent =
    string | { id: number; annotation?: string };

/** An element of a flat DAST: a component as its renderer draws it. */
export type HeadlessFlatDastElement = {
    type: "element";
    /** The renderer it is drawn by (a component type, or the prototype's
     * name for it, such as `division` for a `<section>`). */
    name: string;
    attributes: Record<string, unknown>;
    children: HeadlessFlatDastContent[];
    data: {
        id: number;
        /** What the renderer draws: the component's state for its renderer. */
        props?: Record<string, unknown>;
        action_names?: string[];
        [key: string]: unknown;
    };
};

/** An error the core draws as a box in the document. */
export type HeadlessFlatDastError = {
    type: "error";
    message: string;
    children?: HeadlessFlatDastContent[];
    data?: { id: number; [key: string]: unknown };
    [key: string]: unknown;
};

/**
 * A document as flat DAST: the root's children, and every element by its id.
 * `elements` may have holes, and elements no child reaches (drawn before an
 * action removed them).
 */
export type HeadlessFlatDast = {
    type: "root";
    children: HeadlessFlatDastContent[];
    elements: (
        HeadlessFlatDastElement | HeadlessFlatDastError | null | undefined
    )[];
    warnings?: unknown[];
};
