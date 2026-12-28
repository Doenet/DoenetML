/**
 * The DoenetML core API (ADR 0120,
 * `packages/cells-core/docs/adr/0120-one-core-api-a-synchronous-call-returns-its-diff.md`).
 *
 * A consumer loads a document and changes it only by calls. Every call is
 * synchronous and returns a `CallResult`: the flat-DAST diff it caused and
 * everything else it produced. Nothing in a document changes except in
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
    CallResult,
    ComponentIdx,
    DiagnosticRecord,
    DocumentAnswer,
    DocumentComponent,
    DocumentCredit,
    DocumentStructure,
    FlatDastRoot,
    FlatPathPart,
    Flags,
    LoadInput,
    LocaleData,
    PathResolution,
    Position,
    PropChange,
    ReferenceShown,
    SavedState,
    SourceNodeIdx,
    Variant,
    WritableProp,
} from "@doenet/cells-core/pkg/cells_wasm.js";

export type {
    AnalysisResolution,
    AnswerChange,
    Attempt,
    CallResult,
    ComponentIdx,
    DiagnosticBody,
    DiagnosticRecord,
    DocumentAnswer,
    DocumentComponent,
    DocumentCredit,
    DocumentStructure,
    ElementData,
    ElementRef,
    ElementRefAnnotation,
    ErrorData,
    ErrorType,
    ExternalReference,
    FlatDastContent,
    FlatDastDiff,
    FlatDastElement,
    FlatDastElementUpdate,
    FlatDastRoot,
    FlatPathPart,
    Flags,
    GraphRenderer,
    HostRequest,
    LoadInput,
    LocaleData,
    PathResolution,
    Point,
    Position,
    PropChange,
    ReferenceDiagnostic,
    ReferenceShown,
    ReferenceSite,
    ReferenceValue,
    RefusalReason,
    RefusedChange,
    SavedState,
    SolutionDisplayMode,
    SourceNodeIdx,
    Submission,
    Variant,
    WritableProp,
} from "@doenet/cells-core/pkg/cells_wasm.js";

/**
 * A load's two random inputs (ADR 0120, A11): the seed a sampler without
 * `variantDeterminesSeed` draws from (#3011), and the salt of the opaque
 * anchors. A load given neither draws them, and its result reports the
 * values it used, so the same release, load input and calls give the same
 * results. Declared here until the Rust `LoadInput` takes them.
 */
export interface LoadRandomness {
    seed?: number;
    anchorSalt?: number;
}

/** The seed and anchor salt a load used (A11). */
export type LoadRandomnessUsed = Required<LoadRandomness>;

/** A path as the language server writes it: names, each with its indices. */
export type FlatPath = FlatPathPart[];

/**
 * A core, loaded once per thread (its WebAssembly instantiated): what makes
 * documents and analyses.
 */
export interface DoenetCore {
    /**
     * A new, empty document. With `render: false` it builds no flat DAST
     * and returns no diffs, for a consumer that does not render; `render`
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
    /** Load `input`; the result's diff is the whole flat DAST, and it
     * reports the seed and anchor salt the load used (A11). */
    load(input: LoadInput & LoadRandomness): CallResult & LoadRandomnessUsed;
    /**
     * Ask for new values of public properties, in one tick. A property
     * not in its element's `writable` is refused, and so is a whole write
     * its entry marks `whole: false`, or a write of one item its `items`
     * leave out. A math may be given as `{ latex }`, the LaTeX a math
     * input's editor holds, read as the input reads it (#3597): on a
     * `<mathInput>`'s `value` it is typed and entered, as Enter enters it.
     */
    request(changes: PropChange[]): CallResult;
    /**
     * Submit one answer, or every answer not just submitted, of the
     * document or of a container with section-wide check work, as its
     * check-work button does.
     */
    submit(answer?: ComponentIdx): CallResult;
    /**
     * Fire a button, a `<callAction>`, a `<triggerSet>`, an
     * `<updateValue>`, or a point clicked or focused.
     */
    trigger(componentIdx: ComponentIdx): CallResult;
    /** Open a solution, asking the host first when the flags say so. */
    revealSolution(componentIdx: ComponentIdx): CallResult;
    /** The host's answer to a `solutionView` request. */
    grantSolutionView(componentIdx: ComponentIdx): CallResult;
    /** Change flags; a flag left out keeps its value. */
    setFlags(flags: Flags): CallResult;
    /** Change the document's language. */
    setLocale(locale: LocaleData): CallResult;
    /**
     * Give the reader's style overrides (`ReaderStyleOverrides`: a
     * palette, and values by style number), the last layer of every
     * section's styles, as a host's viewer does (INHERITANCE-1.13); `null`
     * clears them. They outlive a load, and are never saved. Given before
     * a load, the load draws with them.
     */
    setStyleOverrides?(overrides: unknown | null): CallResult;
    /** Load again at another variant, from 1. */
    setVariant(variantIndex: number): CallResult;
    /** Replace the document's state with a saved one. */
    loadState(savedState: SavedState): CallResult;
    /** Tell the document the time, in ms; call again at `nextWakeAt`. */
    setTime(now: number): CallResult;

    /** The variant loaded, and how many there are. */
    readonly variant: Variant;
    /**
     * The whole flat DAST as it is now. On a document made with
     * `render: false` it throws a `NotRenderedError`, and builds nothing.
     */
    getFlatDast(): FlatDastRoot;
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
    /** The state to save, in the envelope every core writes. */
    saveState(): SavedState;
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
    /** The name-level diagnostics: lint, references, outlining, the walk. */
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
