import Core from "./Core";
import type { ReaderStyleOverrides } from "@doenet/utils";
import { DEFAULT_LOCALE_DATA, type LocaleData } from "@doenet/i18n";
import { handleNavigatingToComponent } from "./core/NavigationHandler";
import { removeFunctionsMathExpressionClass } from "./utils/math";
import { createComponentInfoObjects } from "./utils/componentInfoObjects";
export { createComponentInfoObjects } from "./utils/componentInfoObjects";
export { expandCompositeComponent } from "./core/CompositeExpander";
import { returnAllPossibleVariants } from "./utils/returnAllPossibleVariants";
import {
    FlatFragment,
    NormalizedRoot,
    PathToCheck,
    NodeList,
    RefResolution,
    IndexResolution,
    ContentVector,
    RootNameChanges,
} from "@doenet/doenetml-worker";
import { normalizedDastToSerializedComponents } from "./utils/dast/convertNormalizedDast";
import type { LoadCycle } from "./utils/dast/referenceCycles";
import { reportTimerError, TimerLabels } from "./utils/timerErrors";
import type { ErrorsAfterLoad } from "./core/DiagnosticsManager";
import { CircularDependencyError } from "./core/dependencies/CircularDependencyError";
import { blameLoadCycle, loadCycleBackstopOn } from "./utils/loadCycleBlame";

// Type signatures for callbacks

/**
 * For a deferred batch, the viewer may return a promise that resolves once it
 * has drawn the batch; core sends its next idle-lane chunk only after that,
 * or after `RENDERER_ACK_TIMEOUT_MS` if it never resolves.
 */
export type UpdateRenderersCallback = (arg: {
    updateInstructions: Record<string, any>[];
    actionId?: string;
    diagnostics?: any[];
    init?: boolean;
    /**
     * This batch is the deferred remainder of an earlier update, whose own
     * batch already reported `actionId` as complete. The viewer applies the
     * state but must not resolve the action a second time.
     */
    deferred?: boolean;
    /**
     * An update after load raised this circular dependency and the document
     * has stopped: the core rejects every later request. The viewer shows the
     * message in place of the document. Sent with no update instructions.
     */
    documentStopped?: string;
}) => void | Promise<void>;
export type ReportScoreAndStateCallback = (data: {
    score: number;
    state: unknown;
    /**
     * A mirror of the payload the 60-second database throttle is currently
     * holding back, not a report to hand to the host (Doenet/DoenetML#1726).
     * `DocViewer` buffers it and delivers it as a real report if the page
     * goes away — or the viewer unmounts — before the throttle expires. A
     * subsequent real report supersedes the buffered copy; a core rebuild
     * discards it along with the document it describes.
     */
    pending?: boolean;
}) => void;
export type RequestAnimationFrame = (args: {
    action: { actionName: string; componentIdx?: string };
    actionArgs: Record<string, any>;
    delay?: number;
    animationId: string;
}) => void;
export type CancelAnimationFrame = (animationId: string) => void;
export type CopyToClipboard = (args: {
    text: string;
    actionId?: string;
}) => void;
export type SendEvent = (data: any) => void;
export type RequestSolutionView = (componentIdx: number) => Promise<{
    allowView: boolean;
}>;

/**
 * How many times a load that stops on a circular dependency is rebuilt, each
 * time with one more node blamed, before the document stops (DIAGNOSTICS-2.5):
 * enough for a few independent cycles, few enough that a pathological
 * document can't take long.
 */
export const MAX_LOAD_CYCLE_REBUILDS = 5;

/**
 * Whether the component `componentIdx` in `document` is an `_error`: written
 * anywhere, also in the index of a reference (`$s.sectionNumber` in
 * `hide="$l[$s.sectionNumber]"`).
 */
function madeAnError(document: any, componentIdx: number): boolean {
    const stack = [document];
    while (stack.length > 0) {
        const component = stack.pop();
        if (typeof component !== "object" || component === null) {
            continue;
        }
        if (component.componentIdx === componentIdx) {
            return component.componentType === "_error";
        }
        for (const attribute of Object.values(
            component.attributes ?? {},
        ) as any[]) {
            stack.push(
                attribute?.component,
                ...(attribute?.references ?? []),
                ...(attribute?.children ?? []),
            );
        }
        const extending = component.extending;
        const reference =
            extending?.Ref ??
            extending?.ExtendAttribute ??
            extending?.CopyAttribute ??
            extending?.CopyWithStateAttribute;
        for (const path of [
            reference?.unresolvedPath,
            reference?.originalPath,
        ]) {
            for (const part of path ?? []) {
                for (const piece of part?.index ?? []) {
                    stack.push(...(piece?.value ?? []));
                }
            }
        }
        stack.push(...(component.children ?? []));
    }
    return false;
}

/**
 * A wrapper around `Core` that contains the arguments for constructing
 * core that are determined from the initial call to `initializeWorker`.
 *
 * TODO: add real types to the pieces that won't be soon obsoleted
 */
export class PublicDoenetMLCore {
    core: Core | null = null;
    // The argument with which to call the Core constructor.
    // TODO: determine which of these are likely to stick around
    // and better document those
    coreBaseArgs?: {
        doenetML: string;
        flags: Record<string, unknown>;
        localeData: LocaleData;
        activityId: string;
        docId: string;
        requestedVariantIndex: number;
        attemptNumber: number;
        serializedDocument: any;
        nComponentsInit: number;
        allDoenetMLs: any;
        preliminaryDiagnostics: any;
        componentInfoObjects: any;
    };
    initialized = false;
    doenetML = "";
    flags: Record<string, unknown> = {};
    localeData: LocaleData = DEFAULT_LOCALE_DATA;
    addNodesToResolver?: (
        flat_fragment: FlatFragment,
        index_resolution: IndexResolution,
    ) => void;
    replaceIndexResolutionsInResolver?: (
        components: ContentVector,
        index_resolution: IndexResolution,
    ) => void;
    deleteNodesFromResolver?: (node_list: NodeList) => void;
    resolvePath?: (
        path: PathToCheck,
        origin: number,
        skip_parent_search: boolean,
    ) => RefResolution;
    updateRootNames?: (reportAll: boolean) => RootNameChanges;
    /**
     * What a load that stops on a circular dependency is rebuilt from (DIAGNOSTICS-2.5,
     * `rebuildAroundLoadCycle`): the resolver as it was before the document
     * was converted (`saveResolver`, put back by `restoreResolver`), and the
     * normalized DAST, converted again. Kept only while the document loads,
     * and only when the host gives both callbacks.
     */
    saveResolver?: () => void;
    restoreResolver?: () => boolean;
    releaseSavedResolver?: () => void;
    _normalizedRootForRebuild?: NormalizedRoot;

    setSource(doenetML: string) {
        this.doenetML = doenetML;
    }

    setFlags(flags: Record<string, unknown>) {
        this.flags = flags;
    }

    /**
     * Set the content locale and the message catalogs to translate with.
     *
     * Catalogs arrive as plain FTL strings rather than URLs: the worker runs
     * from a blob or an inlined script depending on the bundling variant, and
     * cannot reliably resolve a relative fetch in all of them.
     */
    setLocaleData(localeData: LocaleData) {
        this.localeData = localeData;
    }

    async initializeWorker({
        activityId,
        docId,
        requestedVariantIndex,
        attemptNumber,
        normalizedRoot,
        addNodesToResolver,
        replaceIndexResolutionsInResolver,
        deleteNodesFromResolver,
        resolvePath,
        updateRootNames,
        saveResolver,
        restoreResolver,
        releaseSavedResolver,
    }: {
        activityId: string;
        docId: string;
        requestedVariantIndex: number;
        attemptNumber: number;
        normalizedRoot: NormalizedRoot;
        addNodesToResolver: (
            flat_fragment: FlatFragment,
            index_resolution: IndexResolution,
        ) => void;
        replaceIndexResolutionsInResolver?: (
            components: ContentVector,
            index_resolution: IndexResolution,
        ) => void;
        deleteNodesFromResolver: (node_list: NodeList) => void;
        resolvePath: (
            path: PathToCheck,
            origin: number,
            skip_parent_search: boolean,
        ) => RefResolution;
        updateRootNames?: (reportAll: boolean) => RootNameChanges;
        /**
         * Save the resolver, before the document is converted, so that a load
         * that stops on a circular dependency can be rebuilt from it (DIAGNOSTICS-2.5).
         */
        saveResolver?: () => void;
        /** Put back the resolver `saveResolver` saved; whether there was one. */
        restoreResolver?: () => boolean;
        /**
         * Drop the resolver `saveResolver` saved, once the load is over,
         * whether the document loaded or stopped.
         */
        releaseSavedResolver?: () => void;
    }) {
        this.addNodesToResolver = addNodesToResolver;
        this.replaceIndexResolutionsInResolver =
            replaceIndexResolutionsInResolver;
        this.deleteNodesFromResolver = deleteNodesFromResolver;
        this.resolvePath = resolvePath;
        this.updateRootNames = updateRootNames;
        this.saveResolver = saveResolver;
        this.restoreResolver = restoreResolver;
        this.releaseSavedResolver = releaseSavedResolver;
        this._normalizedRootForRebuild = undefined;

        let componentInfoObjects = createComponentInfoObjects();

        if (saveResolver && restoreResolver) {
            // Before the conversion, which adds to the resolver and may
            // change `normalizedRoot`: a rebuild starts from both as they are
            // now (`rebuildAroundLoadCycle`).
            saveResolver();
            this._normalizedRootForRebuild = structuredClone(normalizedRoot);
        }

        const {
            document: root,
            nComponents: nComponentsInit,
            diagnostics,
            sources,
        } = await normalizedDastToSerializedComponents(
            normalizedRoot,
            componentInfoObjects,
            addNodesToResolver,
            { resolvePath: resolvePath as any },
        );

        this.coreBaseArgs = {
            doenetML: this.doenetML,
            flags: this.flags,
            localeData: this.localeData,
            activityId,
            docId,
            requestedVariantIndex,
            attemptNumber,
            serializedDocument: root,
            nComponentsInit,
            allDoenetMLs: sources,
            preliminaryDiagnostics: diagnostics,
            componentInfoObjects,
        };

        this.initialized = true;

        // `returnAllPossibleVariants` walks the variant tree before Core
        // exists, so any info-typed diagnostics emitted along the way are
        // appended to the same `diagnostics` array that becomes
        // `preliminaryDiagnostics` when Core is constructed.
        let allPossibleVariants = await returnAllPossibleVariants(
            this.coreBaseArgs.serializedDocument,
            this.coreBaseArgs.componentInfoObjects,
            diagnostics,
        );

        // count the number of occurrences of each component type from the document's immediate children
        const baseComponentCounts =
            this.coreBaseArgs.serializedDocument.children.reduce(
                (a: any, c: any) => {
                    if (typeof c === "object") {
                        a[c.componentType] = (a[c.componentType] ?? 0) + 1;
                    }
                    return a;
                },
                {},
            );

        return {
            allPossibleVariants,
            baseComponentCounts,
        };
    }

    /**
     * Create the Javascript core, create all the components and resolve all the state variables
     * need to generated the dast for the renderer.
     *
     * Note: the return type for this function is currently in flux as it is a work in progress.
     *
     * TODO: clean up this function
     */
    async createCoreGenerateDast(
        args: {
            coreId: string;
            userId?: string;
            cid: string | null;
            theme?: "dark" | "light";
            styleOverrides?: ReaderStyleOverrides | null;
            requestedVariant?: Record<string, any>;
            stateVariableChanges?: string;
            initializeCounters: Record<string, number>;
            /** What happens to an error reported after load (DIAGNOSTICS-1.1). */
            errorsAfterLoad?: ErrorsAfterLoad;
        },
        updateRenderersCallback: UpdateRenderersCallback,
        reportScoreAndStateCallback: ReportScoreAndStateCallback,
        requestAnimationFrame: RequestAnimationFrame,
        cancelAnimationFrame: CancelAnimationFrame,
        copyToClipboard: CopyToClipboard,
        sendEvent: SendEvent,
        requestSolutionView: RequestSolutionView,
    ) {
        if (this.initialized && !this.coreBaseArgs?.serializedDocument) {
            return {
                success: false as const,
                errMsg: "Cannot create the core a second time from the same worker; the serialized document was released after the first core was created.",
            };
        }

        let coreArgs = {
            ...this.coreBaseArgs!,
            ...args,
            addNodesToResolver: this.addNodesToResolver,
            replaceIndexResolutionsInResolver:
                this.replaceIndexResolutionsInResolver,
            deleteNodesFromResolver: this.deleteNodesFromResolver,
            resolvePath: this.resolvePath,
            updateRootNames: this.updateRootNames,
            updateRenderersCallback,
            reportScoreAndStateCallback,
            requestAnimationFrame,
            cancelAnimationFrame,
            copyToClipboard,
            sendEvent,
            requestSolutionView,
        };

        if (this.initialized) {
            // what the document was converted to, kept for blaming a cycle
            // the load stops on (`rebuildAroundLoadCycle`)
            const serializedDocument = coreArgs.serializedDocument;
            this.core = new Core(coreArgs);
            // The core now owns the only needed reference to the serialized
            // document (and releases it once consumed in `generateDast`);
            // drop this alias so the worker does not retain a full
            // serialized copy of the document for the life of the session.
            this.coreBaseArgs!.serializedDocument = undefined;
            try {
                let result;
                try {
                    result = await this.core.generateDast();
                } catch (e) {
                    if (!(e instanceof CircularDependencyError)) {
                        throw e;
                    }
                    result = await this.rebuildAroundLoadCycle(
                        e,
                        serializedDocument,
                        coreArgs,
                    );
                }
                return { success: true as const, ...result };
            } catch (e) {
                console.error(e);
                // throw e;
                return {
                    success: false as const,
                    errMsg:
                        typeof e === "object" &&
                        e &&
                        "message" in e &&
                        typeof e.message === "string"
                            ? e.message
                            : "",
                };
            } finally {
                this._releaseRebuildData();
            }
        } else {
            let errMsg =
                "Internal error. Cannot create document. Core not initialized.";

            return {
                success: false as const,
                coreId: coreArgs.coreId,
                errMsg,
            };
        }
    }

    /**
     * The load of the document stopped on the circular dependency `error`
     * (DIAGNOSTICS-2.5, NAMES-1.7): a cycle the load-time checks didn't predict. Blame
     * one authored node on it (`blameLoadCycle`), and build the document
     * again, from the resolver and the normalized DAST as they were before
     * the first conversion, with that node made `doenet-e0005` by the cycle
     * check (`breakReferenceCycles`'s `loadCycles`). The rest renders.
     *
     * Repeated while the rebuilt document stops on another cycle (DIAGNOSTICS-2.5):
     * each rebuild keeps the nodes already blamed and blames
     * one more, so independent cycles are each `doenet-e0005`, up to
     * `MAX_LOAD_CYCLE_REBUILDS` rebuilds. The error is thrown, and the
     * document stops as before, past the cap, or if no node can be blamed,
     * the cycle check made the error a node it made before (the rebuild
     * would make no progress), the host gave no way to put the resolver
     * back, the backstop is off (`setLoadCycleBackstop`), or the cycle check
     * could not make a node blamed an error.
     */
    async rebuildAroundLoadCycle(
        error: CircularDependencyError,
        serializedDocument: any,
        coreArgs: any,
    ) {
        const normalizedRoot = this._normalizedRootForRebuild;
        if (
            !loadCycleBackstopOn() ||
            !normalizedRoot ||
            !this.restoreResolver ||
            !serializedDocument
        ) {
            throw error;
        }
        this._normalizedRootForRebuild = undefined;
        const blames: LoadCycle[] = [];
        let failedDocument = serializedDocument;
        for (let rebuild = 1; rebuild <= MAX_LOAD_CYCLE_REBUILDS; rebuild++) {
            const failedCore = this.core!;
            const blame = blameLoadCycle({
                componentIndices: error.componentIndices,
                stateVariables: error.stateVariables,
                components: failedCore._components,
                document: failedDocument,
                componentInfoObjects: coreArgs.componentInfoObjects,
            });
            if (blame === undefined) {
                throw error;
            }
            blames.push(blame);
            failedCore.abandonLoad();
            this.core = null;

            if (!this.restoreResolver()) {
                throw error;
            }
            const { document, nComponents, diagnostics } =
                await normalizedDastToSerializedComponents(
                    // the conversion may change it, and a later rebuild
                    // starts from it as it was
                    rebuild < MAX_LOAD_CYCLE_REBUILDS
                        ? structuredClone(normalizedRoot)
                        : normalizedRoot,
                    coreArgs.componentInfoObjects,
                    this.addNodesToResolver!,
                    {
                        loadCycles: blames,
                        resolvePath: this.resolvePath as any,
                    },
                );
            if (
                blames.some(
                    (one) =>
                        one.made === undefined ||
                        !madeAnError(document, one.made),
                )
            ) {
                // a node blamed wasn't one the cycle check could make an
                // error
                throw error;
            }
            if (new Set(blames.map((one) => one.made)).size < blames.length) {
                // the node made the error is one made before: the document
                // is the one that stopped, so the rebuild made no progress
                throw error;
            }
            // the variant infos `initializeWorker` reported, now of this
            // document
            await returnAllPossibleVariants(
                document,
                coreArgs.componentInfoObjects,
                diagnostics,
            );
            this.core = new Core({
                ...coreArgs,
                serializedDocument: document,
                nComponentsInit: nComponents,
                preliminaryDiagnostics: diagnostics,
            });
            try {
                return await this.core.generateDast();
            } catch (e) {
                if (!(e instanceof CircularDependencyError)) {
                    throw e;
                }
                // another cycle: blamed on the next round
                error = e;
                failedDocument = document;
            }
        }
        throw error;
    }

    /**
     * Drop what a rebuild of the load would need, once the load is over,
     * whether the document loaded or stopped.
     */
    _releaseRebuildData() {
        this._normalizedRootForRebuild = undefined;
        this.releaseSavedResolver?.();
    }

    /**
     * Add the action `actionName` of `componentIdx` to the queue to be executed.
     */
    async requestAction(actionArgs: {
        actionName: string;
        componentIdx: number | undefined;
        args: Record<string, any>;
    }) {
        if (!this.core) {
            return {
                success: false,
                errMsg: "Cannot request action before core is created",
            };
        }

        try {
            return await this.core.requestAction(actionArgs);
        } catch (e) {
            console.error(e);
            // The request queue rejects with the error's message rather than
            // the error itself.
            return {
                success: false,
                errMsg:
                    typeof e === "string"
                        ? e
                        : typeof e === "object" &&
                            e &&
                            "message" in e &&
                            typeof e.message === "string"
                          ? e.message
                          : "",
                actionId: actionArgs.args?.actionId,
            };
        }
    }

    /**
     * A debugging function that returns a list of all components in the document,
     * all their states variables, and additional information about their children,
     * replacements, and shared parameters.
     *
     * If `consoleLogComponents` is `true`, then console.log the entire component tree,
     * which can be useful when debugging in the console.
     *
     * Unless `dontRemoveFunctionsMath` is set, clean state variables that can't be conveniently serialized,
     * i.e., remove functions and replace math-expressions with their tree.
     */
    async returnAllStateVariables(
        consoleLogComponents = false,
        dontRemoveFunctionsMath = false,
    ) {
        if (!this.core?.components) {
            return {};
        }

        // Evaluating every state variable of a document that a circular
        // dependency has stopped would recurse into the cycle until the worker
        // runs out of memory (#2137). This entry point is reached outside the
        // request queue (`DocViewer` installs it as a `window` function), so
        // it checks for the stop itself.
        const stoppedByError = this.core.processQueue.stoppedByError;
        if (stoppedByError !== null) {
            throw Error(stoppedByError);
        }

        const componentsObj: Record<
            string,
            {
                componentIdx: number;
                componentType: string;
                stateValues: Record<string, any>;
                activeChildren: any[];
                replacements?: any[];
                replacementsToWithhold?: number;
                replacementOf?: number;
                sharedParameters: any;
            }
        > = {};
        const components = this.core.components as Record<string, any>;

        if (consoleLogComponents) {
            // console.log the entire components tree so that, when called from the console,
            // one can examine the actual components without serialization, if desired.
            console.log(components);
        }

        for (let componentIdxStr in components) {
            const componentIdx = Number(componentIdxStr);
            let component = components[componentIdx];
            if (!component) {
                continue;
            }
            componentsObj[componentIdx] = {
                componentIdx,
                componentType: component.componentType,
                stateValues: {},
                activeChildren: [],
                sharedParameters: null,
            };
            let compObj = componentsObj[componentIdx];
            for (let vName in component.state) {
                if (
                    [
                        "replacements",
                        "recursiveReplacements",
                        "fullRecursiveReplacements",
                    ].includes(vName) &&
                    this.core.componentInfoObjects.isCompositeComponent({
                        componentType: component.componentType,
                    }) &&
                    !component.isExpanded
                ) {
                    // don't expand a composite to get these replacement state variables
                    continue;
                }
                const value = await component.state[vName].value;
                compObj.stateValues[vName] = dontRemoveFunctionsMath
                    ? value
                    : removeFunctionsMathExpressionClass(value);
            }
            compObj.activeChildren = component.activeChildren.map((x: any) =>
                x.componentIdx
                    ? {
                          componentIdx: x.componentIdx,
                          componentType: x.componentType,
                      }
                    : x,
            );
            if (component.replacements) {
                compObj.replacements = component.replacements.map((x: any) =>
                    x.componentIdx
                        ? {
                              componentIdx: x.componentIdx,
                              componentType: x.componentType,
                          }
                        : x,
                );
                if (component.replacementsToWithhold !== undefined) {
                    compObj.replacementsToWithhold =
                        component.replacementsToWithhold;
                }
            }
            if (component.replacementOf) {
                compObj.replacementOf = component.replacementOf.componentIdx;
            }
            compObj.sharedParameters = dontRemoveFunctionsMath
                ? component.sharedParameters
                : removeFunctionsMathExpressionClass(
                      component.sharedParameters,
                  );
        }

        return componentsObj;
    }
    /**
     * Submit any answers that are waiting to auto-submitted and save all state
     * so that the worker can be terminated without losing data.
     */
    async terminate() {
        if (this.core) {
            await this.core.terminate();
            this.core = null;
        }
    }

    // Turn on or off recording of the visibility of document components,
    // depending if the document itself is visible
    handleVisibilityChange(documentIsVisible: boolean) {
        this.core?.handleVisibilityChange(documentIsVisible);
    }

    // TODO: restore functionality that opens collapsible sections
    // when navigating to them or to items inside them
    navigatingToComponent(componentIdx: number, hash: string) {
        // Currently a no-op (see TODO above), but the call is wired
        // fire-and-forget through a synchronous message handler. The
        // `.catch` ensures any future implementation's rejections surface
        // through the centralized timer-error logger instead of slipping
        // past `unhandledRejection`.
        if (this.core) {
            handleNavigatingToComponent({
                core: this.core,
                componentIdx,
                hash,
            }).catch(reportTimerError(TimerLabels.navigateToComponent));
        }
    }

    /**
     * Call submitAnswer on all answers in the document,
     * then immediately save all document state to the database
     */
    async submitAllAnswers() {
        await this.core?.requestAction({
            componentIdx: this.core.documentIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        await this.core?.saveImmediately();
    }

    /**
     * Immediately save all document state to the database,
     * ignoring any timeouts
     */
    async saveImmediately() {
        await this.core?.saveImmediately();
    }

    /**
     * Flush-state-on-demand (Doenet/DoenetML#1440): after letting in-flight
     * updates settle, push any pending state through the normal
     * `reportScoreAndState` pipeline so a persistence host saves it, letting a
     * host unmount this document losslessly. Returns whether the viewer held
     * any state (`false` when the core/document has not been created yet).
     */
    async flushState(): Promise<boolean> {
        return (await this.core?.flushState()) ?? false;
    }
}
