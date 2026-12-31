/**
 * The calls a viewer makes of a core worker, which every worker answers:
 * `CoreWorker` (`./CoreWorker.ts`), which runs the Rust or the JavaScript
 * core, and the cells core's own worker (`./cells/worker.ts`). A viewer holds
 * a `Comlink.Remote<DoenetCoreWorker>` whichever core it runs, and needs no
 * cast to reach either.
 *
 * Types only, so the cells worker can name it without bundling `CoreWorker`.
 */
import type { DastRoot } from "@doenet/parser";
import type { LocaleData } from "@doenet/i18n";
import type {
    ActionResponse,
    PathToCheck,
    RefResolution,
} from "@doenet/doenetml-worker-rust";
import type { DiagnosticRecord, ReaderStyleOverrides } from "@doenet/utils";
import type { FlatDastRootWithErrors } from "./CoreWorker";

/** Which core a worker runs: `CoreWorker` runs the first two, the cells
 * worker only the last. */
export type CoreType = "rust" | "javascript" | "cells";

/** A renderer's action on an element of the flat DAST. */
export type CoreAction = {
    component: string;
    actionName: string;
    componentIdx: number;
    args?: Record<string, any>;
};

/**
 * What a document is initialized with, before `returnDast`: the flags, the
 * locale's catalogs, and the attempt it is: the activity and document, the
 * attempt number, the variant requested and the state saved from it. A core
 * that has no use for one ignores it.
 */
export type CoreInitializeOptions = {
    flags: Record<string, unknown>;
    localeData?: LocaleData;
    /** The reader's style overrides (`DoenetML`'s `styleOverrides`), which
     * the cells core draws with. The JavaScript worker takes them through
     * `generateJavascriptDast` instead. */
    styleOverrides?: ReaderStyleOverrides | null;
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    requestedVariantIndex?: number;
    /** The number the document's first division on a counter takes, by the
     * type of a division it counts, which the cells core starts at. The
     * JavaScript worker takes them through `generateJavascriptDast`
     * instead. */
    initializeCounters?: Record<string, number>;
    /** The last state report the attempt sent, as the host stored it,
     * which the load restores. The cells worker takes its own reports and
     * refuses any other; the JavaScript worker takes its state through
     * `generateJavascriptDast` instead. */
    initialState?: Record<string, any> | null;
};

/** A report of the document's score and state, for a host to save: what
 * the viewer hands its `reportScoreAndStateCallback`, less the activity and
 * document it adds. Each core's own state, which only that core restores. */
export type ScoreAndStateReport = {
    score: number;
    state: unknown;
};

/** What a host's `generatedVariantCallback` receives: what the document's
 * variant components picked, and every variant it may be. */
export type GeneratedVariant = {
    variantInfo: unknown;
    allPossibleVariants: unknown;
    activityId?: string;
    docId?: string;
};

/** The variant a load chose: its 1-based index and name, and every
 * variant the document may be (`DoenetCoreWorker.variant`). */
export type LoadedVariant = {
    index: number;
    name: string;
    allPossibleVariants: string[];
};

/** What a host's `documentStructureCallback` receives. */
export type DocumentStructure = {
    activityId?: string;
    docId?: string;
    args: {
        allPossibleVariants: unknown;
        baseComponentCounts?: unknown;
    };
};

export interface DoenetCoreWorker {
    /** Set once, when the worker is created; a worker refuses a core it
     * does not run. */
    setCoreType(coreType: CoreType): void;
    setSource(args: { source: string; dast: DastRoot }): Promise<void>;
    /** The cells core's wasm, compiled once by the host for all its
     * workers (`compileCellsWasm`), to instantiate in place of fetching its
     * own; before `initialize`. Only the cells worker takes it; false when
     * it came too late. */
    setWasmModule?(module: WebAssembly.Module): Promise<boolean>;
    initialize(options: CoreInitializeOptions): Promise<void>;
    /** Load the document and return it as flat DAST. `variantIndex`
     * overrides the variant `initialize` requested. */
    returnDast(args?: {
        variantIndex?: number;
    }): Promise<FlatDastRootWithErrors>;
    /** Carry out a renderer action and return the element updates it
     * caused. */
    dispatchAction(action: CoreAction): Promise<ActionResponse>;
    resolvePath(args: {
        path: PathToCheck;
        origin: number;
        skipParentSearch: boolean;
    }): Promise<RefResolution>;
    /** Submit every answer; a core that returns its updates returns them. */
    submitAllAnswers(): Promise<ActionResponse | void>;
    /** Save the document's state now, ignoring any timeouts. */
    saveImmediately(): Promise<void>;
    /** Report any state not yet reported; whether the core held state. */
    flushState(): Promise<boolean>;
    handleVisibilityChange(documentIsVisible: boolean): void;
    /** Send every report of score and state to `reporter` (a
     * `Comlink.proxy`); `null` stops them. Set before `returnDast`. */
    setStateReporter(
        reporter: ((report: ScoreAndStateReport) => unknown) | null,
    ): void;
    /** Send `reporter` a mirror of each report a core's throttle holds back
     * from the host (the JavaScript core's `pending` report), for the viewer
     * to hand the host if the page goes away first (#1726); the next report
     * supersedes it. The cells core's worker has it. */
    setPendingStateReporter?(
        reporter: ((report: ScoreAndStateReport) => unknown) | null,
    ): void;
    /** Send every event the document records (an xAPI-like statement, as
     * the viewer's `sendEvent`) to `send`; `null` stops them. Set before
     * `returnDast`. */
    setEventSender(send: ((event: unknown) => unknown) | null): void;
    /** Ask `request` before a solution opens under `solutionDisplayMode`
     * `"buttonRequirePermission"`. Set before `returnDast`. */
    setSolutionViewRequester(
        request:
            ((componentIdx: number) => Promise<{ allowView: boolean }>) | null,
    ): void;
    /** A debugging dump of every component and its values, keyed by
     * component index; each core lists what it has. With `unpruned`, the
     * cells core first computes every prop, not only those a renderer or
     * a grader reads (#2948); the other cores ignore it. */
    returnAllStateVariables(
        consoleLogComponents?: boolean,
        unpruned?: boolean,
    ): Promise<Record<string, unknown>>;
    /** After a load: the variant it loaded as; `null` where the core does
     * not report one. */
    generatedVariant(): Promise<GeneratedVariant | null>;
    /** After a load: the document's structure; `null` where the core does
     * not report one. */
    documentStructure(): Promise<DocumentStructure | null>;
    /** After a load: the variant it loaded as, even where
     * `generatedVariant` cannot say what each variant component picked;
     * `null` for a load at a seed, or where the core does not report it. */
    variant(): Promise<LoadedVariant | null>;
    /** The document's diagnostics now: the load's, and those the ticks
     * since added (a failed rebuild); `[]` where the core does not report
     * them apart from the load's flat DAST. */
    diagnostics(): Promise<DiagnosticRecord[]>;
    /** Free the document and, unless this is a hosted core, end the
     * worker. */
    terminate(): Promise<void>;
    /** Host another core in this worker, exposed on `port`; its id for
     * `destroyCore`. */
    createCore(port: MessagePort): Promise<number>;
    destroyCore(id: number): Promise<void>;
}
