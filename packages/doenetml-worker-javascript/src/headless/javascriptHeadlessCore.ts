import init, {
    PublicDoenetMLCore as PublicDoenetMLCoreRust,
    type DastRoot as DastRootInCore,
    type ContentVector,
    type FlatFragment,
    type IndexResolution,
    type NodeList,
    type PathToCheck,
} from "lib-doenetml-worker";
import {
    expandExternalReferences,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import {
    cidFromText,
    data_format_version,
    type DiagnosticRecord,
    type HeadlessActionResult,
    type HeadlessAnswer,
    type HeadlessComponent,
    type HeadlessCore,
    type HeadlessCoreFactory,
    type HeadlessCoreOptions,
    type HeadlessDocumentCredit,
    type HeadlessFlatDast,
    type HeadlessSavedState,
    serializedComponentsReviver,
} from "@doenet/utils";
import { PublicDoenetMLCore } from "../CoreWorker";
import { listEntryActionNames } from "../core/RendererInstructionBuilder";
import { flatDastFromJS } from "../flatDast/flatDastFromJS";
import type { UpdateInstruction } from "../flatDast/flatDastFromJS";
import { removeFunctionsMathExpressionClass } from "../utils/math";
import { isProperty, propertyValue, publicComponentType } from "./publicValues";
import { resolvePathFromRoot, rootNameToPath } from "./resolvePath";
import { showReferenceInCore } from "./showReference";

/**
 * The flags a headless core runs with unless the caller overrides them.
 *
 * The viewer's defaults (`defaultFlags` in `packages/doenetml/src/flags.ts`,
 * which this package cannot import), except that it sends no events
 * (`allowSaveEvents`), since no host is listening. The viewer's defaults
 * already keep no local state (`allowLocalState`), post no messages to a
 * parent frame and do not auto-submit. `allowSaveState` stays on, because
 * `serializeState` reads the state through the same report a host receives.
 * A test keeps these equal to the viewer's but for `allowSaveEvents`, so a
 * change to the viewer's defaults is decided here too.
 */
export const HEADLESS_DEFAULT_FLAGS: Record<string, unknown> = {
    showCorrectness: true,
    readOnly: false,
    solutionDisplayMode: "button",
    showFeedback: true,
    showHints: true,
    allowLoadState: true,
    allowSaveState: true,
    saveRendererState: false,
    allowLocalState: false,
    allowSaveEvents: false,
    messageParent: false,
    autoSubmit: false,
    maxNumAttempts: null,
};

/**
 * What the resolver WASM can be initialized from: its bytes, a compiled
 * module, or a `file:`/`http:` URL that `init` fetches.
 */
export type ResolverWasmSource = BufferSource | WebAssembly.Module | URL;

export type JavascriptHeadlessCoreOptions = HeadlessCoreOptions & {
    /**
     * The resolver WASM (`lib_doenetml_worker_bg.wasm`). The JavaScript core
     * resolves references through it. Initialized once per process; later
     * calls reuse the first initialization and ignore this.
     */
    wasm: ResolverWasmSource | (() => Promise<ResolverWasmSource>);
};

let wasmInitPromise: Promise<unknown> | null = null;

/**
 * Initialize the resolver WASM once per process. wasm-bindgen's `init` guards
 * only a *completed* initialization, so concurrent cores would otherwise
 * instantiate it twice; a failed attempt is forgotten so a later call can
 * retry. The same guard as `ensureWasmInitialized` in `@doenet/doenetml-worker`.
 */
function ensureWasmInitialized(
    wasm: JavascriptHeadlessCoreOptions["wasm"],
): Promise<unknown> {
    if (!wasmInitPromise) {
        wasmInitPromise = (async () => {
            const source = typeof wasm === "function" ? await wasm() : wasm;
            return await init({ module_or_path: source });
        })().catch((e) => {
            wasmInitPromise = null;
            throw e;
        });
    }
    return wasmInitPromise;
}

/** An animation's next step, as the core asks its host for it
 * (`requestAnimationFrame`), and when it is due, by the core's clock. */
type AnimationFrame = {
    due: number;
    animationId: string;
    componentIdx: number;
    actionName: string;
    args: Record<string, any>;
};

/** How long a step asked for with no delay waits: a frame of a 60 Hz screen,
 * as the viewer, which takes such a step at the next frame it draws. */
const SCREEN_FRAME_MS = 1000 / 60;

/** The most steps one `advanceTime` takes, past which it rejects: an
 * animation with a very small interval would otherwise hold it for good. */
const MAX_STEPS_PER_ADVANCE = 10_000;

/**
 * Create a headless JavaScript core: the JavaScript core over the Rust
 * resolver, with no renderer and no host, implementing `HeadlessCore`.
 *
 * A saved state is applied the way `DocViewer` applies one: its `coreState`
 * as the state-variable changes, the variant recorded in its `coreInfo`, and
 * its `initializeCounters`. The attempt number is the one the state records
 * (a viewer has it from its host); it goes back into the state this core
 * writes and changes nothing it computes. The JavaScript core applies saved state only when
 * it is created, so this core has no `loadState`. Nothing here checks that the
 * saved state belongs to this document or variant; that is the caller's job
 * (`gradeState` in `@doenet/doenetml-headless` does it).
 *
 * Throws if the document cannot be built at all. A document that builds with
 * errors in it is not a failure: the errors are among its diagnostics.
 */
export async function createJavascriptHeadlessCore({
    doenetML,
    variantIndex = 1,
    flags = {},
    savedState,
    styleOverrides,
    localeData,
    wasm,
}: JavascriptHeadlessCoreOptions): Promise<HeadlessCore> {
    await ensureWasmInitialized(wasm);

    const rustCore = PublicDoenetMLCoreRust.new();
    const jsCore = new PublicDoenetMLCore();

    // Everything below can throw on a document that cannot be built, and the
    // caller may go on to the next one, so nothing escapes without giving back
    // what the Rust core allocated in the shared WASM memory.
    async function release() {
        try {
            await jsCore.terminate();
        } catch (e) {
            // Best effort: the Rust core is still freed below.
        }
        try {
            rustCore.free();
        } catch (e) {
            // Already freed.
        }
    }

    let lastStateReport: HeadlessSavedState | null = null;
    let allPossibleVariants: string[];

    // The core's clock, in ms, which only `advanceTime` moves, and the
    // animation steps waiting for it. Without `advanceTime` they wait for good.
    let now = 0;
    let frames: AnimationFrame[] = [];

    try {
        const dast = normalizeDocumentDast(
            await expandExternalReferences(
                lezerToDast(doenetML),
                fetchNoExternalDoenetML,
            ),
            true,
        );
        rustCore.set_source(dast as DastRootInCore, doenetML);
        const normalizedRoot = rustCore.return_normalized_dast_root();

        jsCore.setSource(doenetML);
        jsCore.setFlags({ ...HEADLESS_DEFAULT_FLAGS, ...flags });
        if (localeData) jsCore.setLocaleData(localeData);

        const initialized = await jsCore.initializeWorker({
            activityId: "",
            docId: "1",
            requestedVariantIndex: variantIndex,
            attemptNumber:
                typeof savedState?.attemptNumber === "number"
                    ? savedState.attemptNumber
                    : 1,
            normalizedRoot,
            addNodesToResolver(
                flatFragment: FlatFragment,
                indexResolution: IndexResolution,
            ) {
                rustCore.add_nodes_to_resolver(flatFragment, indexResolution);
            },
            replaceIndexResolutionsInResolver(
                components: ContentVector,
                indexResolution: IndexResolution,
            ) {
                rustCore.replace_index_resolutions_in_resolver(
                    components,
                    indexResolution,
                );
            },
            deleteNodesFromResolver(nodeList: NodeList) {
                rustCore.delete_nodes_from_resolver(nodeList);
            },
            resolvePath(
                path: PathToCheck,
                origin: number,
                skipParentSearch: boolean,
            ) {
                return rustCore.resolve_path(path, origin, skipParentSearch);
            },
            updateRootNames(reportAll: boolean) {
                return rustCore.update_root_names(reportAll);
            },
            // As the worker does, so a load that stops on a circular
            // dependency is rebuilt from the resolver as it was before
            // (DIAGNOSTICS-2.5).
            saveResolver() {
                rustCore.save_resolver();
            },
            restoreResolver() {
                return rustCore.restore_resolver();
            },
            releaseSavedResolver() {
                rustCore.release_saved_resolver();
            },
        });
        allPossibleVariants = initialized.allPossibleVariants;

        const { requestedVariant, stateVariableChanges, initializeCounters } =
            savedStateForCore(savedState);

        const result = await jsCore.createCoreGenerateDast(
            {
                coreId: "",
                // The id the viewer gives the document, so a state this core
                // writes carries the `cid` a viewer's would.
                cid: await cidFromText(doenetML),
                initializeCounters,
                requestedVariant,
                stateVariableChanges,
                // What production does with an error reported after load:
                // keep it as a diagnostic rather than fail.
                errorsAfterLoad: "warn",
                // The reader's, from the host, as the viewer passes them.
                styleOverrides: styleOverrides ?? null,
            },
            () => {},
            (report) => {
                // A `pending` report mirrors a payload the save throttle is
                // holding back; the core reports it again, not pending, when
                // the throttle lets it go. `serializeState` lets it go
                // (`saveImmediately`), so only those reports are kept.
                if (
                    !report.pending &&
                    typeof report.state === "object" &&
                    report.state !== null
                ) {
                    lastStateReport = report.state as HeadlessSavedState;
                }
            },
            // requestAnimationFrame
            ({ action, actionArgs, delay, animationId }) => {
                frames.push({
                    due: now + (delay && delay > 0 ? delay : SCREEN_FRAME_MS),
                    animationId,
                    // Its type says text; the core sends the index.
                    componentIdx: Number(action.componentIdx),
                    actionName: action.actionName,
                    args: actionArgs,
                });
            },
            // cancelAnimationFrame
            (animationId) => {
                frames = frames.filter((f) => f.animationId !== animationId);
            },
            () => {},
            () => {},
            async () => ({ allowView: true }),
        );
        if (!result.success) {
            throw Error(result.errMsg);
        }
    } catch (e) {
        await release();
        throw e;
    }

    const core = jsCore.core!;
    const generatedVariant = JSON.parse(
        core.canonicalGeneratedVariantString ?? "{}",
    );
    let terminated = false;

    // The changes refused while the current action runs. Actions on one core
    // run one at a time (`setValue` and `submit` wait for each), so each
    // refusal belongs to the action in progress.
    let refusedChanges: HeadlessActionResult["refusedChanges"] = [];
    core.onChangeRefused = (refusal) => {
        refusedChanges.push(refusal);
    };

    function component(componentIdx: number) {
        if (terminated) {
            throw Error("This headless core has been terminated.");
        }
        const found = core._components[componentIdx];
        if (!found) {
            throw Error(`No component with index ${componentIdx}.`);
        }
        return found;
    }

    /**
     * The tag of what an action on `componentIdx` acts on: a component, or
     * an entry of a list as it is drawn. An entry has no component, but its
     * renderer has an index, as the flat DAST gives it, and the core takes to
     * the list what is sent to that index
     * (`RendererInstructionBuilder.rendererIdxForListEntry`).
     *
     * The core ignores an action on an index that is neither, on an entry it
     * doesn't draw or draws as a blank, and one that an entry doesn't have,
     * so each is an error here.
     */
    function actionTarget(componentIdx: number, actionName: string): string {
        const builder = core.rendererInstructionBuilder;
        const entry = terminated
            ? undefined
            : builder.listEntryOfRenderer(componentIdx);
        if (!entry) {
            return component(componentIdx).componentType;
        }
        const name = `entry ${entry.entryIndex + 1} of a list`;
        if (!entry.list || !(componentIdx in core.componentsToRender)) {
            throw Error(
                `No component with index ${componentIdx}: it is of ${name}, which isn't drawn.`,
            );
        }
        if (builder.listEntryDrawnMissing.get(componentIdx)) {
            throw Error(
                `No action on index ${componentIdx}: it is of ${name}, which is a blank.`,
            );
        }
        const entryType = entry.list.constructor.listEntryComponentType;
        if (!listEntryActionNames(entryType).includes(actionName)) {
            throw noAction(entryType, actionName);
        }
        return entryType;
    }

    function noAction(componentType: string, actionName: string) {
        return Error(`A <${componentType}> has no action "${actionName}".`);
    }

    function stableKeyOf(componentIdx: number): string | null {
        const rootName = core.rootNames[componentIdx];
        return rootName === undefined ? null : rootNameToPath(rootName);
    }

    /**
     * Each component's place in a depth-first walk of the document's active
     * children: the order a reader meets them.
     */
    function documentOrder(): Map<number, number> {
        const order = new Map<number, number>();
        const stack = [core._components[core.documentIdx]];
        while (stack.length > 0) {
            const next = stack.pop();
            if (!next || order.has(next.componentIdx)) {
                continue;
            }
            order.set(next.componentIdx, order.size);
            const children = (next.activeChildren ?? []).filter(
                (child: any) => typeof child === "object" && child,
            );
            for (let i = children.length - 1; i >= 0; i--) {
                stack.push(children[i]);
            }
        }
        return order;
    }

    /**
     * Whether a component is one of the document's scored parts: an
     * `<answer>`, or a component that is scored as a whole, such as a
     * `<pretzel>` (anything built on `_blockScoredComponent`). These are the
     * components the document numbers as its answers
     * (`componentNumberByAnswerName`).
     */
    function isScoredPart(candidate: any): boolean {
        return ["answer", "_blockScoredComponent"].some((baseComponentType) =>
            core.componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: candidate.componentType,
                baseComponentType,
            }),
        );
    }

    /**
     * The flat DAST a renderer would hold now, converted when asked, so a
     * core that is never asked pays nothing for it. The worker
     * (`@doenet/doenetml-worker`'s `CoreWorker`) converts the first batch of
     * renderer instructions with `flatDastFromJS` and each later batch with
     * `flatDastUpdateFromJS`, which the prototype applies on top. The core
     * keeps every batch it has sent, merged, as its renderer state: each
     * component's latest state values and children instructions. Converting
     * that with `flatDastFromJS`, as one first batch, gives the tree the
     * viewer holds.
     * The values are copied (a math as its tree), as a viewer receives them,
     * so the conversion's fixups never touch the core's own.
     */
    function flatDastNow() {
        const rendererState: Record<string, any> = core.rendererState;
        const batch: UpdateInstruction = {
            instructionType: "updateRendererStates",
            rendererStatesToUpdate: Object.entries(rendererState).map(
                ([componentIdx, state]) => ({
                    componentIdx: Number(componentIdx),
                    stateValues: removeFunctionsMathExpressionClass(
                        state.stateValues ?? {},
                    ),
                    ...(state.childrenInstructions
                        ? { childrenInstructions: state.childrenInstructions }
                        : {}),
                }),
            ),
        };
        return flatDastFromJS(core.documentRendererInstructions, [batch]);
    }

    function toComponent(child: any): HeadlessComponent {
        return {
            componentIdx: child.componentIdx,
            componentType: publicComponentType(child),
        };
    }

    // Calls run one at a time, in the order made. `showReference` makes a
    // scratch scope in the core and tears it down across many awaits, and an
    // action changes the core across many awaits: a call made meanwhile, such
    // as a second `showReference` made before the first resolves, would read
    // or change the core halfway, and the scratch scopes' teardown would put
    // back what the other changed.
    let lastCall: Promise<unknown> = Promise.resolve();
    function oneAtATime<Args extends unknown[], Result>(
        call: (...args: Args) => Promise<Result>,
    ): (...args: Args) => Promise<Result> {
        return (...args) => {
            const result = lastCall.then(() => call(...args));
            lastCall = result.catch(() => undefined);
            return result;
        };
    }

    const headless: HeadlessCore = {
        capabilities: {
            loadState: false,
            grading: true,
            showReference: true,
            clock: true,
            styleOverrides: true,
        },
        variantIndex:
            typeof generatedVariant.index === "number"
                ? generatedVariant.index
                : variantIndex,
        numVariants: allPossibleVariants.length,
        variantNames: allPossibleVariants,

        async dispatchAction({ componentIdx, actionName, args = {} }) {
            const componentType = actionTarget(componentIdx, actionName);
            refusedChanges = [];
            const result: any = await jsCore.requestAction({
                componentIdx,
                actionName,
                args,
            });
            if (result?.actionUnavailable) {
                throw noAction(componentType, actionName);
            }
            if (result && result.success === false) {
                throw Error(
                    `The core refused the action "${actionName}"` +
                        (result.errMsg ? `: ${result.errMsg}` : "."),
                );
            }
            return { refusedChanges };
        },

        async resolvePath(path) {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            return resolvePathFromRoot({ path, rustCore, core });
        },

        async getChildren(componentIdx) {
            return component(componentIdx)
                .activeChildren.filter(
                    (child: any) => typeof child === "object" && child,
                )
                .map(toComponent);
        },

        async readProperties(componentIdx, propertyNames) {
            const target = component(componentIdx);
            const values: Record<string, unknown> = {};
            for (const name of propertyNames) {
                // A property is a state variable its class marks public; any
                // other is the core's own, and is absent like an unknown name.
                if (isProperty(target, name)) {
                    values[name] = await propertyValue(target, name);
                }
            }
            return values;
        },

        async getFlatDast() {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            // A drag step (`transient`) sends its dependents' renderer
            // updates only once the drag goes quiet; send them now, so the
            // tree is the document as it stands. With nothing waiting, this
            // does nothing.
            await core.flushPendingRenderers();
            return flatDastNow() as HeadlessFlatDast;
        },

        async getAnswers() {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            const answers: HeadlessAnswer[] = [];
            for (const answer of core._components) {
                // A copy of an answer shadows it and shares its state; the
                // answer itself is the one to report.
                if (!answer || answer.shadows || !isScoredPart(answer)) {
                    continue;
                }
                const values = answer.stateValues;
                answers.push({
                    componentIdx: answer.componentIdx,
                    componentType: answer.componentType,
                    stableKey: stableKeyOf(answer.componentIdx),
                    ...(answer.position ? { position: answer.position } : {}),
                    creditAchievedIfSubmit: await values.creditAchievedIfSubmit,
                    stored: {
                        creditAchieved: await values.creditAchieved,
                        numSubmissions: await values.numSubmissions,
                    },
                    // A part scored as a whole, such as a `<pretzel>`, has no
                    // input children of its own.
                    inputs: ((await values.inputChildren) ?? []).map(
                        toComponent,
                    ),
                });
            }
            // In document order: where each sits in the document as it now
            // stands, which is not where it is written once a repeat or a
            // select has made copies (a repeat's second answer in its first
            // iteration comes before its first answer in the second; a
            // select's options come in the order selected). An answer outside
            // the document's tree goes last, by where it is written.
            const order = documentOrder();
            const rank = (answer: HeadlessAnswer) =>
                order.get(answer.componentIdx) ?? Infinity;
            const offset = (answer: HeadlessAnswer) =>
                answer.position?.start.offset ?? Infinity;
            return answers.sort(
                (a, b) =>
                    compare(rank(a), rank(b)) ||
                    compare(offset(a), offset(b)) ||
                    a.componentIdx - b.componentIdx,
            );
        },

        async getDocumentCredit(): Promise<HeadlessDocumentCredit> {
            const document = component(core.documentIdx);
            return {
                creditAchievedIfSubmit:
                    await document.stateValues.creditAchievedIfSubmit,
                stored: {
                    creditAchieved: await document.stateValues.creditAchieved,
                },
            };
        },

        async getDiagnostics(): Promise<DiagnosticRecord[]> {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            return [...core.diagnostics];
        },

        async showReference(ref, at) {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            // The references declared at load (`options.references`) are
            // not needed: a reference is resolved when asked.
            return showReferenceInCore({ core, rustCore, ref, at });
        },

        async advanceTime(ms) {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            if (!Number.isFinite(ms) || ms < 0) {
                throw Error(
                    `The time that passes is a number of ms, at least 0, not ${ms}.`,
                );
            }
            // What the steps are refused isn't the last action's.
            refusedChanges = [];
            const end = now + ms;
            for (let steps = 0; ; steps++) {
                // The earliest due; of those due together, the first asked for.
                const next = frames.reduce<AnimationFrame | null>(
                    (first, f) => (first && first.due <= f.due ? first : f),
                    null,
                );
                if (!next || next.due > end) break;
                if (steps === MAX_STEPS_PER_ADVANCE) {
                    throw Error(
                        `More than ${MAX_STEPS_PER_ADVANCE} animation steps are due in ${ms} ms.`,
                    );
                }
                frames = frames.filter((f) => f !== next);
                now = next.due;
                // An animation the document no longer has takes no step.
                if (!core._components[next.componentIdx]) continue;
                const result: any = await jsCore.requestAction({
                    componentIdx: next.componentIdx,
                    actionName: next.actionName,
                    args: next.args,
                });
                if (result?.success === false && !result.actionUnavailable) {
                    throw Error(
                        "The core refused an animation's step" +
                            (result.errMsg ? `: ${result.errMsg}` : "."),
                    );
                }
            }
            now = end;
        },

        async setStyleOverrides(overrides) {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            // What the change is refused isn't the last action's.
            refusedChanges = [];
            // The document-level action the viewer sends when its host
            // changes them: no component, and nothing saved.
            const result: any = await jsCore.requestAction({
                componentIdx: undefined,
                actionName: "setStyleOverrides",
                args: { styleOverrides: overrides ?? null },
            });
            if (result && result.success === false) {
                throw Error(
                    "The core refused the reader's style overrides" +
                        (result.errMsg ? `: ${result.errMsg}` : "."),
                );
            }
        },

        async serializeState() {
            if (terminated) {
                throw Error("This headless core has been terminated.");
            }
            await core.saveImmediately();
            if (lastStateReport) {
                return lastStateReport;
            }
            // Nothing has been reported: the core was created from a saved
            // state that nothing has changed since, so a save had nothing to
            // report (or the caller turned `allowSaveState` off). Build the
            // payload a report would carry.
            return core.statePersistence.buildDocStatePayload(false)
                .payload as HeadlessSavedState;
        },

        async terminate() {
            if (terminated) {
                return;
            }
            terminated = true;
            await release();
        },
    };
    for (const key of Object.keys(headless) as (keyof HeadlessCore)[]) {
        const member = headless[key];
        if (typeof member === "function") {
            (headless as any)[key] = oneAtATime(member as any);
        }
    }
    return headless;
}

/**
 * The JavaScript core's `HeadlessCoreFactory`: what `@doenet/doenetml-headless`
 * uses as its default core. `wasm` is the resolver WASM, as
 * `createJavascriptHeadlessCore` takes it.
 */
export function createJavascriptHeadlessCoreFactory({
    wasm,
}: Pick<JavascriptHeadlessCoreOptions, "wasm">): HeadlessCoreFactory {
    return {
        dataFormatVersion: data_format_version,
        create(options) {
            return createJavascriptHeadlessCore({ ...options, wasm });
        },
    };
}

/**
 * External documents (`copy="doenet:..."`) are fetched by a host; a headless
 * core has none, so a reference to one is reported as the document's error,
 * as it is in a viewer whose host cannot supply it.
 */
async function fetchNoExternalDoenetML(sourceUri: string): Promise<string> {
    throw Error(
        `A headless core cannot fetch external DoenetML ("${sourceUri}").`,
    );
}

/**
 * The parts of a saved state the core is created from, read as `DocViewer`'s
 * `processLoadedDocState` reads them.
 */
function savedStateForCore(savedState: HeadlessSavedState | null | undefined) {
    if (!savedState) {
        return {
            requestedVariant: undefined,
            stateVariableChanges: undefined,
            initializeCounters: {},
        };
    }
    if (typeof savedState.coreState !== "string") {
        throw Error("The saved state has no `coreState` string.");
    }
    if (typeof savedState.coreInfo !== "string") {
        throw Error("The saved state has no `coreInfo` string.");
    }
    const coreInfo = JSON.parse(
        savedState.coreInfo,
        serializedComponentsReviver,
    );
    const requestedVariant =
        typeof coreInfo?.generatedVariantString === "string"
            ? JSON.parse(
                  coreInfo.generatedVariantString,
                  serializedComponentsReviver,
              )
            : undefined;
    const initializeCounters =
        typeof savedState.initializeCounters === "object" &&
        savedState.initializeCounters !== null
            ? (savedState.initializeCounters as Record<string, number>)
            : {};
    return {
        requestedVariant,
        stateVariableChanges: savedState.coreState,
        initializeCounters,
    };
}

/** Compare two numbers, either of which may be `Infinity`, for a sort. */
function compare(a: number, b: number): number {
    return a === b ? 0 : a < b ? -1 : 1;
}
