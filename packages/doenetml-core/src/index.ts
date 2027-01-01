/**
 * The DoenetML core API (ADR 0120,
 * `packages/cells-core/docs/adr/0120-one-core-api-a-synchronous-call-returns-its-diff.md`).
 *
 * A consumer loads a document and changes it only by calls. Every call is
 * synchronous and returns an `Update` (A17): what changed since the consumer's
 * last call (the tree, the answers), the small state whole (the credit, the
 * wake time), and what this call caused (its questions, what it refused). Nothing in a document changes except in
 * response to a call.
 *
 * The data types are the contract, and they are declared in Rust, in the
 * cells core's `api` module (`packages/cells-core/crates/cells-core/src/api.rs`).
 * Their TypeScript is generated from those declarations with `tsify-next`
 * into the core's WebAssembly binding, and re-exported here, so the two
 * cannot drift. The interfaces below are the API's calls over that data.
 * They are declared here until the binding's own generated signatures take
 * their place.
 *
 * The cells core implements them (`loadCore`, `./cells/`), part by part in
 * migration step 3.
 */
import type {
    AnalysisResolution,
    Update,
    ComponentIdx,
    DiagnosticRecord,
    DocumentAnswer,
    DocumentComponent,
    DocumentCredit,
    DocumentStructure,
    FlatPathPart,
    Flags,
    LoadInput,
    LocaleData,
    PathResolution,
    Position,
    PropertyRequest,
    ReferenceShown,
    RequestOptions,
    Drag,
    Snapshot,
    SourceNodeIdx,
    Tree,
    Variant,
    EditableProperty,
} from "@doenet/cells-core/pkg/cells_wasm.js";

export type {
    AnalysisResolution,
    AnswerChange,
    SubmissionContext,
    Attempt,
    Update,
    ComponentIdx,
    DiagnosticBody,
    DiagnosticRecord,
    DocumentAnswer,
    DocumentComponent,
    DocumentCredit,
    DocumentStructure,
    Failure,
    Child,
    Element,
    ElementChange,
    ElementParts,
    ExternalReference,
    FlatPathPart,
    Flags,
    GraphRenderer,
    HostQuestion,
    LoadInput,
    LocaleData,
    PathResolution,
    Point,
    Position,
    PropertyRequest,
    RequestOptions,
    Drag,
    ReferenceDiagnostic,
    ReferenceShown,
    ReferenceSite,
    ReferenceValue,
    RefusalReason,
    RefusedRequest,
    Snapshot,
    Severity,
    SolutionDisplayMode,
    SourceNodeIdx,
    Submission,
    Tree,
    TreeChanges,
    Variant,
    EditableProperty,
} from "@doenet/cells-core/pkg/cells_wasm.js";

/** The seed and anchor salt a load used (ADR 0120, A11): its result
 * always reports both. */
export type LoadRandomnessUsed = Required<Pick<Update, "seed" | "anchorSalt">>;

/** A path as the language server writes it: names, each with its indices. */
export type FlatPath = FlatPathPart[];

/**
 * A core, loaded once per thread (its WebAssembly instantiated): what makes
 * documents and analyses.
 */
export interface DoenetCore {
    /**
     * A new, empty document. With `render: false` it builds no tree
     * and returns no changes, for a consumer that does not render; `render`
     * is fixed for the document's life.
     */
    createDocument(options?: { render?: boolean }): DoenetDocument;
    /**
     * The names in `source`, resolved without evaluating anything: the
     * compile as far as outlining, and the references walked for the name
     * diagnostics (Decision 7).
     */
    analyze(source: string): DocumentAnalysis;
}

/**
 * A document. Every call that changes it is one tick, with its follow-up
 * ticks, and returns everything it produced; every read changes nothing.
 */
export interface DoenetDocument {
    /** Load `input`; the update's `tree` is the whole tree, and it
     * reports the seed and anchor salt the load used (A11). */
    load(input: LoadInput): Update & LoadRandomnessUsed;
    /**
     * Ask for new values of public properties, in one tick. A property
     * not in its element's `editableProperties` is refused, and so is a whole write
     * its entry marks `whole: false`, or a write of one item its `items`
     * leave out. A math may be given as `{ latex }`, the LaTeX a math
     * input's editor holds, read as the input reads it (#3597): on a
     * `<mathInput>`'s `value` it is typed and entered, as Enter enters it.
     *
     * The moves of a reader's drag carry `options.drag`: one id for every
     * move of the drag, and `end` on its last, or on a call of no changes
     * at the release (A20). While it is open, a `<sort>` keeps the order
     * it had as the drag opened (#4314); a new id, a request with no drag
     * and any verb end it, and an end of a drag that isn't open does
     * nothing. A host saves and records events once a drag ends.
     */
    request(changes: PropertyRequest[], options?: RequestOptions): Update;
    /**
     * Submit one answer, or every answer not just submitted, of the
     * document or of a container with section-wide check work, as its
     * check-work button does.
     */
    submit(answer?: ComponentIdx): Update;
    /**
     * Fire a button, a `<callAction>`, a `<triggerSet>`, an
     * `<updateValue>`, or a point clicked or focused.
     */
    trigger(componentIdx: ComponentIdx): Update;
    /** Open a solution, asking the host first when the flags say so. */
    revealSolution(componentIdx: ComponentIdx): Update;
    /** The host's answer to a `solutionView` request. */
    grantSolutionView(componentIdx: ComponentIdx): Update;
    /** Change flags; a flag left out keeps its value. */
    setFlags(flags: Flags): Update;
    /** Change the document's language. */
    setLocale(locale: LocaleData): Update;
    /**
     * Give the reader's style overrides (`ReaderStyleOverrides`: a
     * palette, and values by style number), the last layer of every
     * section's styles, as a host's viewer does (INHERITANCE-1.13); `null`
     * clears them. They outlive a load, and are never saved. Given before
     * a load, the load draws with them.
     */
    setStyleOverrides?(overrides: unknown | null): Update;
    /** Load again at another variant, from 1. */
    setVariant(variantIndex: number): Update;
    /** Replace the document's state with a snapshot's (A18). */
    restore(snapshot: Snapshot): Update;
    /** Tell the document the time, in ms; call again at `nextWakeAt`. */
    setTime(now: number): Update;

    /** The variant loaded, and how many there are. */
    readonly variant: Variant;
    /**
     * The whole tree as it is now. On a document made with
     * `render: false` it throws a `NotRenderedError`, and builds nothing.
     */
    getTree(): Tree;
    /** Resolve a path from the root, or from `origin`. */
    resolvePath(path: string | FlatPath, origin?: ComponentIdx): PathResolution;
    /** A component's children, in order. */
    getChildren(componentIdx: ComponentIdx): DocumentComponent[];
    /**
     * The values of public properties, by name; a name that is not one is
     * left out.
     */
    readProperties(
        componentIdx: ComponentIdx,
        names: string[],
    ): Record<string, unknown>;
    /** The scored parts, each with its credit as last submitted. */
    getAnswers(): DocumentAnswer[];
    /** The document's credit as last submitted. */
    getDocumentCredit(): DocumentCredit;
    /** Every diagnostic so far. */
    getDiagnostics(): DiagnosticRecord[];
    /**
     * What reference `ref` (`$P.x`, one reference with literal indices)
     * shows and is now, as if written as the last child of the component
     * the path `at` names (the root when left out), in its scope and
     * iteration: one of the references the load declared
     * (`LoadInput.references`), which change nothing the document shows,
     * saves or reports. A reference that names nothing gives its
     * diagnostics; one not declared, a malformed one, or an `at` that
     * names no one component throws.
     */
    showReference(ref: string, at?: string): ReferenceShown;
    /** The variants and component counts a host records. */
    getDocumentStructure(): DocumentStructure;
    /** A snapshot to store, so a student can resume, in the envelope every
     * core writes (A18). */
    snapshot(): Snapshot;
    /** Free the document; it cannot be used again. */
    dispose(): void;
}

/** The names of a source, resolved without evaluating it. */
export interface DocumentAnalysis {
    /** Resolve `path` from the source node `origin`. */
    resolvePath(
        path: FlatPath,
        origin: SourceNodeIdx,
        options?: { skipParentSearch?: boolean },
    ): AnalysisResolution;
    /** The names reachable under a node. */
    namesUnder(node: SourceNodeIdx): string[];
    /** Where every source node is, including those that failed. */
    positions(): [SourceNodeIdx, Position][];
    /** Every diagnostic a load would report, whatever the seed (the
     * exhaustive view): the name-level ones (lint, references, outlining,
     * the walk) and the build's (an unsupported attribute, a cycle). A
     * source with a parser error has the name-level ones alone. */
    diagnostics(): DiagnosticRecord[];
    /** Free the analysis. */
    dispose(): void;
}

export { loadCore, type LoadCoreOptions } from "./cells/core";
export { NotRenderedError } from "./cells/document";
export {
    compareVersions,
    type EditFailure,
    type EditReport,
} from "./cells/compareVersions";
/**
 * The widget edits a viewer computes as whole values (ADR 0120, Decision
 * 4): the number line's and the orbital diagram's, as the core's actions
 * of the same names make them.
 */
export {
    numberLineEdit,
    numberLineShown,
    type NumberLine,
    type NumberLineEdit,
    type NumberLineValue,
    type ShownInterval,
    type ShownPoint,
} from "./edits/numberLine";
export {
    orbitalDiagramEdit,
    type OrbitalDiagram,
    type OrbitalDiagramEdit,
    type OrbitalRow,
} from "./edits/orbitalDiagram";
