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
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    requestedVariantIndex?: number;
    /** The last state report the attempt sent, as the host stored it,
     * which the load restores. The cells worker takes its own reports and
     * refuses any other; the JavaScript worker takes its state through
     * `generateJavascriptDast` instead. */
    initialState?: Record<string, any> | null;
};

export interface DoenetCoreWorker {
    /** Set once, when the worker is created; a worker refuses a core it
     * does not run. */
    setCoreType(coreType: CoreType): void;
    setSource(args: { source: string; dast: DastRoot }): Promise<void>;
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
    /** Free the document and, unless this is a hosted core, end the
     * worker. */
    terminate(): Promise<void>;
    /** Host another core in this worker, exposed on `port`; its id for
     * `destroyCore`. */
    createCore(port: MessagePort): Promise<number>;
    destroyCore(id: number): Promise<void>;
}
