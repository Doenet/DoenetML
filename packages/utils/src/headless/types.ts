import type { DiagnosticRecord, Position } from "../diagnostics/types";

/**
 * The interface between `@doenet/doenetml-headless` and a DoenetML core.
 *
 * A core that implements this can be run without a browser: created from a
 * document, a variant and an optional saved state, driven by actions, and read
 * for its answers, credit and diagnostics. `@doenet/doenetml-headless` depends
 * on this interface alone, so another core can stand in for the JavaScript one
 * without changing that package's API or CLI. The JavaScript core's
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

    /**
     * Run an action on a component, as a renderer would, and wait for the
     * document to settle. Rejects if the core refuses the action itself.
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
     * What the reference `ref` (`$P.x`, `$m.x[3].y`) would show if an author
     * wrote it at `at`, a path from the root naming where it is written
     * (`$sec2`, `$r[2]`), or at the document's end without one, in the
     * document as it stands now: the flat DAST it would render (as
     * `getFlatDast`'s, with `children` the reference's), and the
     * components it would make, each with its `value` property where it has
     * one (read as `readProperties` reads it). It means the same as writing
     * the reference inside that component, as its last child, so `$x` can
     * be one thing in one scope and another in another.
     *
     * It is read from the document's saved state, so as a reload would
     * restore it: an edit typed and not entered reads as entered, even
     * while the document itself doesn't show it entered.
     *
     * The document is not changed: no component is added to it, and no
     * action is run. `at` names an element written in the document whose
     * content may hold a `<span>`.
     */
    showReference(ref: string, at?: string): Promise<HeadlessReferenceShown>;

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

/** What `HeadlessCore.showReference` gives: the flat DAST the reference
 * renders, its `children` the reference's, and the components it makes. */
export type HeadlessReferenceShown = HeadlessFlatDast & {
    components: (HeadlessComponent & {
        /** The component's `value` property, where it has one (a point's
         * `coords`), as `readProperties` reads it (so as the core writes
         * it). */
        value?: unknown;
    })[];
};
