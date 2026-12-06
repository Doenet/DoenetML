import type { RootNameChanges } from "@doenet/doenetml-worker";
import ParameterStack from "./ParameterStack";
import { fieldPathOfResponseSource } from "./utils/responseFieldPath";
import { codedDiagnostic } from "./utils/diagnostics";
// `Numerics.js` is still JavaScript; cast at the import site once.
// eslint-disable-next-line @typescript-eslint/no-var-requires
import Numerics from "./Numerics";
import seedrandom from "seedrandom";
import {
    serializedComponentsReplacer,
    serializedComponentsReviver,
    deepClone,
    findAllNewlines,
    type ComponentIdx,
    type ReaderStyleOverrides,
} from "@doenet/utils";
import {
    createTranslatorFromLocaleData,
    DEFAULT_LOCALE_DATA,
    type DiagnosticArgs,
    type DiagnosticCode,
    type LocaleData,
    type Translator,
} from "@doenet/i18n";
import { getNumVariants } from "./utils/variants";
import { removeFunctionsMathExpressionClass } from "./utils/math";
import { reportTimerError, TimerLabels } from "./utils/timerErrors";
import {
    doenetMLStringForReference,
    getSourceLocationForComponent,
    narrowPositionToOpeningTag,
} from "./utils/sourceLocation";
import type { ComponentInstance } from "./types/componentInstance";
import { DependencyHandler } from "./core/dependencies";
import { ActionTriggerScheduler } from "./core/ActionTriggerScheduler";
import { AutoSubmitManager } from "./core/AutoSubmitManager";
import { addComponents } from "./core/ComponentBuilder";
import {
    componentsReferencedWhole,
    unexpandedReferenceWouldFit,
} from "./core/ChildMatcher";
import { ENTERED_BY_CORE, hasUnenteredEdit } from "./utils/input";
import { CircularDependencyError } from "./core/dependencies/CircularDependencyError";
import { CompositeReplacementUpdater } from "./core/CompositeReplacementUpdater";
import {
    DiagnosticsManager,
    type ErrorsAfterLoad,
} from "./core/DiagnosticsManager";
import { EssentialValueWriter } from "./core/EssentialValueWriter";
import { navigateToTarget } from "./core/NavigationHandler";
import { ProcessQueue } from "./core/ProcessQueue";
import { refreshRootNames } from "./core/ResolverAdapter";
import { RendererInstructionBuilder } from "./core/RendererInstructionBuilder";
import { StalenessPropagator } from "./core/StalenessPropagator";
import { StatePersistence } from "./core/StatePersistence";
import { StateVariableEvaluator } from "./core/StateVariableEvaluator";
import { UpdateExecutor } from "./core/UpdateExecutor";
import { VisibilityTracker } from "./core/VisibilityTracker";
import * as nameResolver from "./StateVariableNameResolver";
import { numberAnswers } from "./utils/answer";
import { buildReaderWritableIndex } from "./utils/readerWritable";
import { changeContext } from "./utils/decidedByDoenetML";

/** A coded diagnostic `ChildMatcher` recorded for `Core` to raise later. */
type UnmatchedChildren = {
    code: DiagnosticCode;
    args: DiagnosticArgs;
    /**
     * Where the first child it names is written, to mark it at when the
     * parent is the `<document>`, which is written nowhere or around
     * everything (DIAG-4).
     */
    child?: { position?: any; sourceDoc?: number };
};

/**
 * Constructor arguments passed in from `CoreWorker`. The resolver callbacks
 * are optional because `CoreWorker` types them as optional fields and spreads
 * them into the constructor bag — they may be `undefined` until
 * `initializeWorker` has run. Extra fields (e.g. `userId`) are forwarded
 * untouched by the spread and accepted via the index signature.
 */
export interface CoreOptions {
    doenetML: string;
    serializedDocument: any;
    nComponentsInit: number;
    componentInfoObjects: any;
    flags: Record<string, any>;
    allDoenetMLs: string[];
    preliminaryDiagnostics?: any;
    /**
     * What happens to an error reported after load (DIAG-7,
     * `ErrorsAfterLoad`). Left out, `"assert"` in tests and `"warn"` in a
     * browser (`defaultErrorsAfterLoad`).
     */
    errorsAfterLoad?: ErrorsAfterLoad;
    activityId: string;
    cid: string | null;
    docId: string;
    attemptNumber?: number;
    requestedVariant?: Record<string, any>;
    requestedVariantIndex?: number;
    initializeCounters?: Record<string, number>;
    theme?: "dark" | "light";
    localeData?: LocaleData;
    styleOverrides?: ReaderStyleOverrides | null;
    prerender?: boolean;
    stateVariableChanges?: string;
    coreId: string;
    addNodesToResolver?: (...args: any[]) => any;
    replaceIndexResolutionsInResolver?: (...args: any[]) => any;
    deleteNodesFromResolver?: (...args: any[]) => any;
    resolvePath?: (...args: any[]) => any;
    updateRootNames?: (reportAll: boolean) => RootNameChanges;
    updateRenderersCallback: (...args: any[]) => any;
    reportScoreAndStateCallback: (...args: any[]) => any;
    requestAnimationFrame: (...args: any[]) => any;
    cancelAnimationFrame: (...args: any[]) => any;
    copyToClipboard: (...args: any[]) => any;
    sendEvent: (payload: any) => any;
    requestSolutionView: (componentIdx: ComponentIdx) => Promise<any>;
    [k: string]: any;
}

export interface UpdateInfo {
    componentsToUpdateRenderers: Set<ComponentIdx>;
    compositesToExpand: Set<ComponentIdx>;
    compositesToUpdateReplacements: Set<ComponentIdx>;
    inactiveCompositesToUpdateReplacements: Set<ComponentIdx>;
    componentsToUpdateActionChaining: Record<string, any>;
    unresolvedDependencies: Record<string, any>;
    unresolvedByDependent: Record<string, any>;
    deletedStateVariables: Record<string, any>;
    deletedComponents: Record<ComponentIdx, any>;
    compositesBeingExpanded: ComponentIdx[];
    stateVariableUpdatesForMissingComponents: Record<string, any>;
    stateVariablesToEvaluate: any[];
}

export interface CoreInfo {
    generatedVariantString: string;
    allPossibleVariants: any;
    rendererTypesInDocument: any;
    documentToRender: any;
}

/**
 * Component lookup conventions:
 * - String → componentClass: `this.componentInfoObjects.allComponentClasses["string"]`.
 * - componentClass → string: `componentClass.componentType`.
 *
 * Nearly all of Core's prior responsibilities have been extracted into their
 * own modules. Some are class instances held on Core (DiagnosticsManager,
 * VisibilityTracker, StatePersistence, AutoSubmitManager,
 * RendererInstructionBuilder, ProcessQueue, ActionTriggerScheduler,
 * StateVariableEvaluator, StalenessPropagator, EssentialValueWriter,
 * CompositeReplacementUpdater, UpdateExecutor, and the `nameResolver`
 * namespace); others (NavigationHandler, ResolverAdapter, ComponentLifecycle,
 * ChildMatcher, DeletionEngine, CompositeExpander, ComponentBuilder,
 * StateVariableInitializer, StateVariableDefinitionFactory) are plain
 * module-level functions imported directly by callers. Each delegating
 * block still held on Core is grouped near its original location and tagged
 * with a `// → managerName` marker; see the corresponding module for details.
 */
export default class Core {
    // ─── Identity / configuration ─────────────────────────────────────────
    coreId: string;
    activityId: string;
    docId: string;
    attemptNumber: number;
    doenetML: string;
    allDoenetMLs: string[];
    serializedDocument: any;
    /**
     * The components a reader can write to, found from the serialized
     * document at load (`buildReaderWritableIndex`): the pass that marks
     * what a reader can change.
     */
    readerWritable: Set<ComponentIdx> = new Set();
    /**
     * The components a reader drags in a graph only to place them (a
     * `<number>`, a `<math>`), which changes their `anchor` alone, found
     * with {@link readerWritable} and, like it, kept current as components
     * are made after load (an iteration of a repeat).
     */
    readerPlaced: Set<ComponentIdx> = new Set();
    /**
     * The components the DoenetML references whole (`$aw`, `copy="$aw"`),
     * so a tag placed where no parent uses it is not warned of when it is
     * defined there to be used where it is referenced (`ChildMatcher.ts`).
     * Found from the serialized document at load, and, like
     * {@link readerWritable}, kept current as components are made after load
     * (an iteration of a repeat, whose references name its own components).
     * A name read after an index (`$r[1].aw`) is kept as the text
     * `"<index of r>.aw"` (`referencedAfterIndex` in `ChildMatcher.ts`).
     */
    componentsReferencedWhole: Set<ComponentIdx | string> = new Set();
    nComponentsInit: number;
    cid: string | null;
    flags: Record<string, any>;
    theme?: "dark" | "light";
    /**
     * The content locale and message catalogs supplied by the hosting page.
     * Read via the `locale` dependency type; fixed for the core's lifetime.
     */
    localeData: LocaleData;
    /**
     * Content translators, one per locale actually asked for.
     *
     * The catalogs are fixed for the core's lifetime but the locale is not:
     * a nested `<document lang="de">` resolves its own, and the state
     * variables that compute prose ask for the one belonging to the document
     * they sit in. Building a `FluentBundle` per locale is not free, and every
     * style description in the document wants the same one, so they are cached
     * here rather than rebuilt per definition call.
     */
    _contentTranslators = new Map<string, Translator>();
    /**
     * The content translator for `locale`, built once and reused.
     *
     * An arrow property rather than a method because it is handed out whole as
     * the value of the `translator` dependency, and has to stay bound and
     * stable across calls — dependency values are compared by identity.
     */
    getContentTranslator = (locale?: string): Translator => {
        const tag = locale || this.localeData.locale;
        let translator = this._contentTranslators.get(tag);
        if (translator === undefined) {
            translator = createTranslatorFromLocaleData(this.localeData, tag);
            this._contentTranslators.set(tag, translator);
        }
        return translator;
    };
    styleOverrides?: ReaderStyleOverrides | null;
    initializeCounters: Record<string, number>;

    // ─── Resolver callbacks (from CoreWorker) ─────────────────────────────
    addNodesToResolver?: (...args: any[]) => any;
    replaceIndexResolutionsInResolver?: (...args: any[]) => any;
    deleteNodesFromResolver?: (...args: any[]) => any;
    resolvePath?: (...args: any[]) => any;
    updateRootNames?: (reportAll: boolean) => RootNameChanges;
    rootNames: Record<ComponentIdx, string>;

    // ─── Host callbacks ───────────────────────────────────────────────────
    updateRenderersCallback: (...args: any[]) => any;
    reportScoreAndStateCallback: (...args: any[]) => any;
    requestAnimationFrame: (...args: any[]) => any;
    cancelAnimationFrame: (...args: any[]) => any;
    copyToClipboard: (...args: any[]) => any;
    sendEvent: (payload: any) => any;
    requestSolutionViewCallback: (componentIdx: ComponentIdx) => Promise<any>;

    // ─── Bound entry points ───────────────────────────────────────────────
    coreFunctions: Record<string, (...args: any[]) => any>;

    // ─── Variant / state ──────────────────────────────────────────────────
    requestedVariantIndex?: number;
    requestedVariant?: Record<string, any>;
    receivedStateVariableChanges: boolean;
    cumulativeStateVariableChanges: any;
    /**
     * The `stateId`s a reader's own action has written to, in this session or
     * a previous one, and the `stateId`s whose entries were merged in from
     * `essentialValuesSavedInDefinition` — the values ordinary *definitions*
     * computed, which the reader's first interaction anywhere flushes into
     * `cumulativeStateVariableChanges` document-wide.
     *
     * `StatePersistence` saves an entry unless it is in the second set and not
     * in the first: what a definition computed and no reader ever touched. That
     * is what made working one exercise persist state for every other exercise
     * on a page — none of it the reader's, and all of it recomputed identically
     * on a fresh load of the same document under the same variant
     * (Doenet/DoenetML#1940).
     *
     * Two sets rather than one, and phrased as "drop what is known to be only a
     * definition's" rather than "keep what is known to be the reader's", so an
     * entry that arrives by some route neither set knows about is saved rather
     * than silently dropped. The failure mode of a bookkeeping slip should not
     * be losing a reader's work.
     *
     * The values stay in `cumulativeStateVariableChanges` either way: a partial
     * write to an array merges into whatever entry is recorded there, and the
     * definition path is what puts the `mergeObject` base in place (see
     * `EssentialValueWriter.mergeIntoCumulative`). The filter is applied on the
     * way out, in `buildDocStatePayload`, where both of `performUpdate`'s
     * passes have already run — so a component touched for the first time in
     * the current update is already accounted for.
     */
    readerTouchedStateIds!: Set<string>;
    definitionSetStateIds!: Set<string>;
    /**
     * The input the reader is editing: the last to receive an edit not yet
     * entered (`setComponentNeedingUpdateValue`), until it is entered, is
     * withheld or deleted (`inputNoLongerFocused`), or is disabled
     * (`_stopEditingIfDisabled`), none of which it can be while focused.
     * Kept only in memory: after a reload nothing is being edited (D50).
     */
    componentBeingEdited: number | null = null;
    /**
     * Called each time a change an action asks for is refused because a
     * component, or a source it shadows, is `fixed` or has `fixLocation`. Not
     * called for a change asked for by an action that action set off (one
     * triggered by a change, or chained to it). Unset in a viewer, where a
     * refused change is only logged; the headless core sets it to reject the
     * action that asked for the change.
     */
    onChangeRefused?: (refusal: {
        componentIdx: ComponentIdx;
        stateVariable: string;
        reason: "fixed" | "fixLocation";
    }) => void;
    /**
     * Inputs made, or shown again, since unentered edits were last committed
     * (`commitUnenteredEdits`, D50), and the input an `extend` withheld or
     * deleted while edited extends (`inputNoLongerFocused`), and the input
     * being edited once it is disabled (`_stopEditingIfDisabled`): each of
     * those that shows an edit not entered, other than the edit of the input
     * being edited, is committed.
     */
    inputsToCommit: Set<number> = new Set();
    /**
     * What an update has written to each `stateId` but not yet merged into
     * `cumulativeStateVariableChanges`, which it does at its end
     * (`performUpdate`): the values written, in the order written. A component
     * deleted before then with its saved state kept (`deleteComponents`'
     * `keepSavedStateFor`) has them merged as it is deleted, so they are kept
     * with the rest.
     */
    unsavedWrites!: Map<string, Record<string, any>[]>;
    canonicalGeneratedVariantString?: string;
    canonicalDocVariantStrings?: string[];
    coreInfoString?: string;
    doenetMLNewlines?: any;

    // ─── Component graph ──────────────────────────────────────────────────
    componentInfoObjects: any;
    /** Sparse array of components keyed by `componentIdx`. May contain
     * undefined slots from sparse-array bookkeeping (`_components[i] =
     * undefined` is used to extend the array; reads on those slots return
     * undefined). Typed as `any[]` because the strict
     * `(ComponentInstance | undefined)[]` shape would force null-checking
     * at hundreds of read sites — that wider tightening waits until the
     * component-class refactor lands. */
    _components!: any[];
    document!: ComponentInstance;
    documentIdx!: ComponentIdx;
    componentIdxByStateId!: Record<string, ComponentIdx>;
    createComponentIdxMapping: Record<number, number>;
    errorComponentsToAdd!: any[];
    essentialValuesSavedInDefinition!: Record<string, any>;
    rendererVariablesByComponentType!: Record<string, any>;
    /**
     * The diagnostic to raise for each parent whose children did not match,
     * keyed by parent index. `ChildMatcher` writes it and `Core` raises it a
     * pass later, so the two are typed rather than left to agree by hand.
     */
    unmatchedChildren!: Record<number, UnmatchedChildren>;
    updateInfo: UpdateInfo;
    /** Set by `ComponentBuilder` once the document renderer tree exists. */
    documentRendererInstructions?: any;
    /** Counter mutated by `ComponentBuilder.addComponents`. */
    nTimesAddedComponents?: number;
    /** Set by `ComponentBuilder.addComponents`; read by state-variable
     * evaluation to gate definition arguments during initial document
     * construction. */
    initialAddPhase?: boolean;
    /** Wall-clock milliseconds of each phase of the initial document build,
     * keyed by phase name with a `total`, recorded by
     * `ComponentBuilder.addComponents` on `initialAdd`. Read by the
     * performance harness (Doenet/DoenetML#2026, #2126); diagnostic only. */
    loadPhaseTimings?: Record<string, number>;

    // ─── Manager instances ────────────────────────────────────────────────
    diagnosticsManager: DiagnosticsManager;
    visibilityTracker: VisibilityTracker;
    autoSubmitManager: AutoSubmitManager;
    rendererInstructionBuilder: RendererInstructionBuilder;
    processQueue: ProcessQueue;
    actionTriggerScheduler: ActionTriggerScheduler;
    stateVariableEvaluator: StateVariableEvaluator;
    stalenessPropagator: StalenessPropagator;
    essentialValueWriter: EssentialValueWriter;
    compositeReplacementUpdater: CompositeReplacementUpdater;
    updateExecutor: UpdateExecutor;
    statePersistence: StatePersistence;

    // ─── Utility services (still untyped JS) ──────────────────────────────
    numerics: any;
    parameterStack: ParameterStack;

    // ─── Dependencies ────────────────────────────────────────────────────
    dependencies!: DependencyHandler;

    constructor({
        doenetML,
        serializedDocument,
        nComponentsInit,
        componentInfoObjects,
        flags,
        allDoenetMLs,
        preliminaryDiagnostics,
        errorsAfterLoad,
        activityId,
        cid,
        docId,
        attemptNumber = 1,
        requestedVariant,
        requestedVariantIndex,
        initializeCounters = {},
        theme,
        localeData = DEFAULT_LOCALE_DATA,
        styleOverrides,
        prerender = false,
        stateVariableChanges: stateVariableChangesString,
        coreId,
        addNodesToResolver,
        replaceIndexResolutionsInResolver,
        deleteNodesFromResolver,
        resolvePath,
        updateRootNames,
        updateRenderersCallback,
        reportScoreAndStateCallback,
        requestAnimationFrame,
        cancelAnimationFrame,
        copyToClipboard,
        sendEvent,
        requestSolutionView,
    }: CoreOptions) {
        this.coreId = coreId;
        this.activityId = activityId;
        this.docId = docId;
        this.attemptNumber = attemptNumber;
        this.doenetML = doenetML;
        this.allDoenetMLs = allDoenetMLs;
        this.serializedDocument = serializedDocument;
        this.nComponentsInit = nComponentsInit;
        this.createComponentIdxMapping = {};

        this.addNodesToResolver = addNodesToResolver;
        this.replaceIndexResolutionsInResolver =
            replaceIndexResolutionsInResolver;
        this.deleteNodesFromResolver = deleteNodesFromResolver;
        this.resolvePath = resolvePath;
        this.updateRootNames = updateRootNames;

        this.rootNames = {};
        refreshRootNames(this, true);

        this.updateRenderersCallback = updateRenderersCallback;
        this.reportScoreAndStateCallback = reportScoreAndStateCallback;
        this.requestAnimationFrame = requestAnimationFrame;
        this.cancelAnimationFrame = cancelAnimationFrame;
        this.copyToClipboard = copyToClipboard;
        this.sendEvent = sendEvent;
        this.requestSolutionViewCallback = requestSolutionView;

        this.cid = cid;

        this.diagnosticsManager = new DiagnosticsManager({
            preliminaryDiagnostics,
            errorsAfterLoad,
        });
        this.diagnosticsManager.isShown = (componentIdx: number) =>
            this.isComponentShown(componentIdx);
        this.diagnosticsManager.sources = allDoenetMLs;

        this.numerics = new (Numerics as any)();
        this.flags = flags;
        this.theme = theme;
        this.localeData = localeData;
        this.styleOverrides = styleOverrides;

        this.getStateVariableValue = this.getStateVariableValue.bind(this);

        this.componentInfoObjects = componentInfoObjects;

        this.initializeCounters = initializeCounters;

        const stateVariableChanges = stateVariableChangesString
            ? JSON.parse(
                  stateVariableChangesString,
                  serializedComponentsReviver,
              )
            : {};

        this.receivedStateVariableChanges = Boolean(stateVariableChangesString);

        this.coreFunctions = {
            requestUpdate: this.requestUpdate.bind(this),
            performUpdate: this.performUpdate.bind(this),
            requestAction: this.requestAction.bind(this),
            performAction: this.performAction.bind(this),
            triggerChainedActions: this.triggerChainedActions.bind(this),
            updateRenderers: this.updateRenderers.bind(this),
            // Writes a component can undo: a `rigid` polyline's drag that
            // couldn't be rigid (`EssentialValueWriter.beginTentativeWrites`).
            beginTentativeWrites: () =>
                this.essentialValueWriter.beginTentativeWrites(),
            endTentativeWrites: (args: any) =>
                this.essentialValueWriter.endTentativeWrites(args),
            undoTentativeWrites: (args: any) =>
                this.essentialValueWriter.undoTentativeWrites(args),
            requestRecordEvent: this.requestRecordEvent.bind(this),
            requestAnimationFrame: this.requestAnimationFrame.bind(this),
            cancelAnimationFrame: this.cancelAnimationFrame.bind(this),
            requestSolutionView: this.requestSolutionView.bind(this),
            requestComponentDoenetML: this.requestComponentDoenetML.bind(this),
            copyToClipboard: this.copyToClipboard.bind(this),
            navigateToTarget: (args: any) =>
                navigateToTarget({ core: this, args }),
            // The DoenetML behind a reference a component holds, so a
            // component can name a `target` back to the author as they wrote
            // it. The source text lives on core; the resolved path a
            // component has is the half that needs looking up in it.
            doenetMLStringForReference: (originalPath: any) =>
                doenetMLStringForReference(originalPath, this.allDoenetMLs),
            // State-variable runtime plumbing, not component-facing API:
            // the shared state-variable functions in StateVariableInitializer
            // reach core through `svComponent.coreFunctions`.
            getStateVariableValue: this.getStateVariableValue, // bound above
            addDiagnostic: this.addDiagnostic.bind(this),
            // The path of the source of an `<answer>`'s response, from the
            // answer, for the `submitted` event (D84 item 6).
            fieldPathOfResponseSource: ({
                answerIdx,
                sourceIdx,
            }: {
                answerIdx: number;
                sourceIdx: number;
            }) =>
                fieldPathOfResponseSource({
                    rootNames: this.rootNames,
                    resolvePath: this.resolvePath,
                    answerIdx,
                    sourceIdx,
                }),
            // Whether the component at `componentIdx` is withheld from what
            // is shown (a case not shown, an iteration a repeat no longer
            // has), for an action not to act on it (SAVE-4, #2152). An index
            // with no component, as one reserved for a list entry, is not.
            componentIsWithheld: async (componentIdx: number) =>
                Boolean(
                    await this._components[componentIdx]?.stateValues
                        .isInactiveCompositeReplacement,
                ),
            // What a save holds of an unlinked copy, by the copy's stateId:
            // its snapshot, with what decided what it made
            // (`heldCopySnapshot`, `readHeldCopySnapshot`).
            savedCopySnapshot: (stateId: string) =>
                this.cumulativeStateVariableChanges?.__copySnapshots?.[stateId],
            // The component with `stateId`, if one is made, for an unlinked
            // copy to find the `<conditionalContent>` a save held it was
            // made through (`heldSourceInCase` in `Copy.js`).
            // What can change as a reader works, for a component to decide
            // the level of a diagnostic it reports (DIAG-2,
            // `utils/decidedByDoenetML.ts`). Good only while the components
            // stay as they are.
            changeContext: () => changeContext(this),
            componentOfStateId: (stateId: string) => {
                const component =
                    this._components[this.componentIdxByStateId[stateId]];
                return component?.stateId === stateId ? component : undefined;
            },
        };

        this.updateInfo = {
            componentsToUpdateRenderers: new Set<ComponentIdx>(),
            compositesToExpand: new Set<ComponentIdx>(),
            compositesToUpdateReplacements: new Set<ComponentIdx>(),
            inactiveCompositesToUpdateReplacements: new Set<ComponentIdx>(),
            componentsToUpdateActionChaining: {},

            unresolvedDependencies: {},
            unresolvedByDependent: {},
            deletedStateVariables: {},
            deletedComponents: {},
            compositesBeingExpanded: [],
            // `stateVariableUpdatesForMissingComponents` is the set of
            // updates whose target component does not yet exist (e.g. it
            // hasn't been created by a composite). The original
            // `JSON.stringify`/`JSON.parse` round-trip with the
            // replacer/reviver pair is preserved verbatim — `deepClone`
            // would not invoke the replacer.
            stateVariableUpdatesForMissingComponents: JSON.parse(
                JSON.stringify(
                    stateVariableChanges,
                    serializedComponentsReplacer,
                ),
                serializedComponentsReviver,
            ),
            stateVariablesToEvaluate: [],
        };

        this.cumulativeStateVariableChanges = JSON.parse(
            JSON.stringify(stateVariableChanges, serializedComponentsReplacer),
            serializedComponentsReviver,
        );

        // Everything restored from a previous session was saved as the
        // reader's work, so it stays theirs now — otherwise re-saving would
        // quietly drop it. A `__`-prefixed key (`__componentTypes`) is
        // reserved, rather than a component's entry, and
        // `buildDocStatePayload` carries every `__` key across regardless.
        this.readerTouchedStateIds = new Set(
            Object.keys(this.cumulativeStateVariableChanges).filter(
                (stateId) => !stateId.startsWith("__"),
            ),
        );
        this.definitionSetStateIds = new Set();
        this.unsavedWrites = new Map();

        this.requestedVariantIndex = requestedVariantIndex;
        this.requestedVariant = requestedVariant;

        this.visibilityTracker = new VisibilityTracker({ core: this });
        this.autoSubmitManager = new AutoSubmitManager({ core: this });
        this.rendererInstructionBuilder = new RendererInstructionBuilder({
            core: this,
        });
        this.processQueue = new ProcessQueue({ core: this });
        this.actionTriggerScheduler = new ActionTriggerScheduler({
            core: this,
        });
        this.stateVariableEvaluator = new StateVariableEvaluator({
            core: this,
        });
        this.stalenessPropagator = new StalenessPropagator({ core: this });
        this.essentialValueWriter = new EssentialValueWriter({ core: this });
        this.compositeReplacementUpdater = new CompositeReplacementUpdater({
            core: this,
        });
        this.updateExecutor = new UpdateExecutor({ core: this });
        // `StatePersistence` is grouped with the other lifecycle managers
        // here (deferred §"`statePersistence` instantiation position");
        // its `terminate()` awaits `saveImmediately()`, so it must be
        // present before the first `terminate()` call.
        this.statePersistence = new StatePersistence({ core: this });

        this.parameterStack = new ParameterStack();

        this.parameterStack.parameters.rngClass = seedrandom.alea;
        this.parameterStack.parameters.prerender = prerender;
    }

    /**
     * Construct core from the DoenetML in order to generate the Dast that can be used
     * to render the document.
     *
     * Creates all components and resolves all dependencies necessary to determine
     * state variables that are marked `forRenderer`.
     *
     * The dast is communicated back to the renderer via calls to `updateRenderersCallback`.
     */
    async generateDast(): Promise<{ coreInfo: CoreInfo; diagnostics?: any }> {
        this.doenetMLNewlines = findAllNewlines(this.allDoenetMLs[0]);

        let serializedComponents = [deepClone(this.serializedDocument)];

        // What a reader can write to, read from the whole document, the
        // content of a case not shown included, before it is dropped. It
        // marks the serialized components it finds, so a component made
        // from one later (an iteration of a repeat) is added as it is made.
        this.readerPlaced = new Set();
        this.readerWritable = buildReaderWritableIndex(
            serializedComponents[0],
            this.componentInfoObjects,
            this.readerPlaced,
        );

        this.componentsReferencedWhole = componentsReferencedWhole(
            serializedComponents[0],
        );

        // The serialized document is consumed only by the clone above;
        // release it so the worker does not retain a full serialized copy
        // of the document for the life of the session.
        this.serializedDocument = undefined;

        numberAnswers(serializedComponents, this.componentInfoObjects);

        this.documentIdx = serializedComponents[0].componentIdx;

        if (!serializedComponents[0].state) {
            serializedComponents[0].state = {};
        }
        serializedComponents[0].state.theme = this.theme;
        if (this.styleOverrides != null) {
            serializedComponents[0].state.readerStyleOverrides =
                this.styleOverrides;
        }

        serializedComponents[0].doenetAttributes.cid = this.cid;

        this._components = [];
        this.componentIdxByStateId = {};
        this._components[this.nComponentsInit - 1] = undefined;
        this.errorComponentsToAdd = [];

        // Reset action-trigger registries managed by `this.actionTriggerScheduler`
        // (see ActionTriggerScheduler.ts) so a previous run does not leak in.
        this.actionTriggerScheduler.reset();

        this.essentialValuesSavedInDefinition = {};

        // Cancel any pending saves and clear the buffered payload managed
        // by `this.statePersistence` (see StatePersistence.ts) so a
        // previous run does not leak into this document.
        this.statePersistence.reset();

        // Reset renderer state managed by `this.rendererInstructionBuilder`
        // (see RendererInstructionBuilder.ts) so a previous run does not leak
        // into this document.
        this.rendererInstructionBuilder.reset();

        // `rendererVariablesByComponentType` is a description of the variables
        // sent to the renderers, keyed by componentType.
        this.rendererVariablesByComponentType = {};
        for (let componentType in this.componentInfoObjects
            .allComponentClasses) {
            Object.defineProperty(
                this.rendererVariablesByComponentType,
                componentType,
                {
                    get: function (this: Core) {
                        let varDescriptions =
                            this.componentInfoObjects.allComponentClasses[
                                componentType
                            ].returnStateVariableInfo({
                                onlyForRenderer: true,
                            }).stateVariableDescriptions;
                        delete this.rendererVariablesByComponentType[
                            componentType
                        ];
                        return (this.rendererVariablesByComponentType[
                            componentType
                        ] = varDescriptions);
                    }.bind(this),
                    configurable: true,
                },
            );
        }

        // Reset the process queue (see ProcessQueue.ts) so a previous
        // run does not leak into this document.
        this.processQueue.reset();
        this.componentBeingEdited = null;
        this.inputsToCommit = new Set();

        this.dependencies = new DependencyHandler({
            _components: this._components,
            componentInfoObjects: this.componentInfoObjects,
            core: this,
        });

        this.unmatchedChildren = {};

        // No `infoDiagnostics` buffer: info diagnostics were already emitted
        // and pushed into `preliminaryDiagnostics` during the earlier
        // `returnAllPossibleVariants` call in `CoreWorker.initializeWorker`.
        // Passing one here would duplicate those records.
        let numVariants = getNumVariants({
            serializedComponent: serializedComponents[0],
            componentInfoObjects: this.componentInfoObjects,
        }).numVariants;

        if (!this.requestedVariant) {
            // Don't have full variant, just requested variant index.
            this.requestedVariantIndex =
                ((((this.requestedVariantIndex! - 1) % numVariants) +
                    numVariants) %
                    numVariants) +
                1;

            if (serializedComponents[0].variants.uniqueVariants) {
                let docClass =
                    this.componentInfoObjects.allComponentClasses[
                        serializedComponents[0].componentType
                    ];

                let result = docClass.getUniqueVariant({
                    serializedComponent: serializedComponents[0],
                    variantIndex: this.requestedVariantIndex,
                    componentInfoObjects: this.componentInfoObjects,
                });

                if (result.success) {
                    this.requestedVariant = result.desiredVariant;
                }
            }

            // Either didn't have unique variants or getting unique variant
            // failed, so just set variant index — the rest of the variant
            // is generated from that index.
            if (!this.requestedVariant) {
                this.requestedVariant = { index: this.requestedVariantIndex };
            }
        }

        this.parameterStack.parameters.variant = this.requestedVariant;
        serializedComponents[0].variants.desiredVariant =
            this.parameterStack.parameters.variant;

        await addComponents({
            core: this,
            serializedComponents,
            initialAdd: true,
        });

        this.updateInfo.componentsToUpdateRenderers.clear();

        // Evaluate `componentCreditAchieved` so it's fresh and changes
        // can be detected when it's marked stale.
        await this.document.stateValues.componentCreditAchieved;

        this.canonicalGeneratedVariantString = JSON.stringify(
            await this.document.stateValues.generatedVariantInfo,
            serializedComponentsReplacer,
        );
        this.canonicalDocVariantStrings = (
            await this.document.stateValues.docVariantInfo
        ).map((x: any) => JSON.stringify(x, serializedComponentsReplacer));

        // Note: `coreInfo` is fixed even though `this.rendererTypesInDocument`
        // could change. Both the canonical variant strings and the original
        // `rendererTypesInDocument` could differ depending on the initial state.
        // Only the JSON string is retained on the instance (for saved-state
        // payloads); keeping the object as well would duplicate the initial
        // renderer instructions for the life of the session.
        const coreInfo: CoreInfo = {
            generatedVariantString: this.canonicalGeneratedVariantString!,
            allPossibleVariants: deepClone(
                await this.document.sharedParameters!.allPossibleVariants,
            ),
            rendererTypesInDocument: deepClone(this.rendererTypesInDocument),
            documentToRender: this.documentRendererInstructions,
        };

        this.coreInfoString = JSON.stringify(
            coreInfo,
            serializedComponentsReplacer,
        );

        // An input restored with an edit not entered shows it no longer
        // (D50): nothing is being edited after a reload.
        await this.commitUnenteredEdits();

        if (!this.receivedStateVariableChanges) {
            // TODO: find a way to delay this until after sending the result.
            // Fire-and-forget by design; surface rejections instead of
            // letting them slip past `unhandledRejection`.
            this.saveState().catch(
                reportTimerError(TimerLabels.generateDastSaveState),
            );
        }

        // The circular-check memos now hold one entry per state variable
        // created during the load; drop them and let them regrow with the
        // (typically few) components involved in later updates.
        this.dependencies.clearCircularCheckMemos();

        const returnResult = {
            coreInfo,
        };

        // Warn about any unmatched children.
        if (Object.keys(this.unmatchedChildren).length > 0) {
            for (const componentIdxStr in this.unmatchedChildren) {
                let parent = this._components[Number(componentIdxStr)];
                const unmatched =
                    this.unmatchedChildren[Number(componentIdxStr)];
                if (
                    this.isInsideError(parent) &&
                    (parent.activeChildren ?? []).every((child: any) =>
                        unexpandedReferenceWouldFit({
                            core: this,
                            parent,
                            child,
                        }),
                    )
                ) {
                    // A component in error, such as an `<evaluate>` whose
                    // `input` is `doenet-e0094`, is not expanded, so a
                    // reference in its attributes is left a `_copy`, which
                    // nothing matches. Its error is reported at its cause:
                    // one cause, one diagnostic (DIAG-4). A reference to
                    // what wouldn't fit there either (`grid="$P"` of a
                    // point) has a cause of its own, and is reported.
                    continue;
                }
                // at the parent, or, for the `<document>` (written nowhere,
                // or written around everything), at the first child it
                // names (DIAG-4)
                const where =
                    parent.position && parent.componentType !== "document"
                        ? parent
                        : (unmatched.child ?? parent);
                this.addDiagnostic(
                    codedDiagnostic({
                        type: "warning",
                        code: unmatched.code,
                        args: unmatched.args,
                        position: where?.position,
                        sourceDoc: where?.sourceDoc,
                    }),
                );
            }
        }

        // The document has loaded: every error is decided by now (DIAG-7).
        this.diagnosticsManager.markLoaded();

        let diagnostics: any = undefined;
        if (this.hasPendingDiagnostics) {
            diagnostics = this.getDiagnostics().diagnostics;
        }

        return { ...returnResult, diagnostics };
    }

    /**
     * Whether `component` or a component it is in (as a child or as an
     * attribute) has become an `_error` in its place.
     */
    isInsideError(component: any): boolean {
        const seen = new Set<number>();
        let current = component;
        while (current && !seen.has(current.componentIdx)) {
            seen.add(current.componentIdx);
            const live = this._components[current.componentIdx];
            if (live?.componentType === "_error") {
                return true;
            }
            const parentIdx = (live ?? current).parentIdx;
            current =
                parentIdx === undefined
                    ? undefined
                    : this._components[parentIdx];
        }
        return false;
    }

    async onDocumentFirstVisible(): Promise<void> {
        this.requestRecordEvent({
            verb: "experienced",
            object: {
                componentIdx: this.document.componentIdx,
                componentType: "document",
            },
        });

        await this.document.stateValues.scoredDescendants; // evaluate scoredDescendants

        // `sendVisibilityChangedEvents()` returns a Promise; the bare
        // `setTimeout` call would discard rejections. Wrap so unhandled
        // errors surface (deferred §"Pre-existing fire-and-forget calls").
        setTimeout(() => {
            this.sendVisibilityChangedEvents()?.catch(
                reportTimerError(TimerLabels.firstVisibleSend),
            );
        }, this.visibilityInfo.saveDelay);
    }

    // → rendererInstructionBuilder
    get componentsToRender(): any {
        return this.rendererInstructionBuilder.componentsToRender;
    }

    get componentsWithChangedChildrenToRender(): any {
        return this.rendererInstructionBuilder
            .componentsWithChangedChildrenToRender;
    }

    /**
     * The variables whose change `component`'s renderer is sent, keyed by
     * name: those of its type (`rendererVariablesByComponentType`), or, for
     * a value reference (`_ref`), the ones it names, which are none unless
     * it is drawn (`ValueRef.rendererVariables`).
     */
    rendererVariablesOf(component: any): Record<string, any> {
        return (
            component.rendererVariables ??
            this.rendererVariablesByComponentType[component.componentType]
        );
    }

    get rendererState(): any {
        return this.rendererInstructionBuilder.rendererState;
    }

    callUpdateRenderers(args: any, init: boolean = false): any {
        return this.rendererInstructionBuilder.callUpdateRenderers(args, init);
    }

    // → diagnosticsManager
    get diagnostics(): any {
        return this.diagnosticsManager.diagnostics;
    }

    get hasPendingDiagnostics(): boolean {
        return this.diagnosticsManager.hasPendingDiagnostics;
    }

    getDiagnostics(): any {
        return this.diagnosticsManager.getDiagnostics();
    }

    addDiagnostic(diagnostic: any): any {
        // Accessibility records typically point at an entire element span;
        // shrink that range to just the opening tag so the editor squiggle /
        // hover only triggers over `<tagname` rather than the whole component.
        // Already-narrow positions (e.g. the attribute-value ranges from the
        // style-contrast checker, whose start char is not `<`) are returned
        // unchanged by the helper; non-accessibility records skip this block
        // entirely.
        if (diagnostic?.type === "accessibility" && diagnostic.position) {
            const source = this.allDoenetMLs[diagnostic.sourceDoc ?? 0];
            const narrowed = narrowPositionToOpeningTag(
                diagnostic.position,
                source,
            );
            if (narrowed !== diagnostic.position) {
                diagnostic = { ...diagnostic, position: narrowed };
            }
        }
        return this.diagnosticsManager.addDiagnostic(diagnostic);
    }

    /**
     * Whether component `componentIdx` exists and is not inside content a
     * composite withholds (`replacementsToWithhold`), as a
     * `<conditionalContent>` withholds a case that is not chosen: neither it
     * nor any component it is inside, through parents and the composites
     * that made them, is withheld.
     */
    isComponentShown(componentIdx: number): boolean {
        let component: any = this._components[componentIdx];
        if (!component) {
            return false;
        }
        while (component) {
            let replacement = component;
            while (replacement.replacementOf) {
                const composite = replacement.replacementOf;
                const withheld = composite.replacementsToWithhold ?? 0;
                if (withheld > 0) {
                    const ind = composite.replacements.findIndex(
                        (x: any) =>
                            x?.componentIdx === replacement.componentIdx,
                    );
                    if (ind >= composite.replacements.length - withheld) {
                        return false;
                    }
                }
                replacement = composite;
            }
            component =
                component.parentIdx === undefined
                    ? undefined
                    : this._components[component.parentIdx];
        }
        return true;
    }

    getSourceLocationForComponent(component: ComponentInstance): {
        position: any;
        sourceDoc: number | undefined;
    } {
        return getSourceLocationForComponent(component, this._components);
    }

    async updateRendererInstructions(args: any): Promise<any> {
        return this.rendererInstructionBuilder.updateRendererInstructions(args);
    }

    componentsOnVisibleGraphs(targets: number[]): Set<number> {
        return this.rendererInstructionBuilder.componentsOnVisibleGraphs(
            targets,
        );
    }

    async updateRenderersForComponents(
        componentIndices: Iterable<number>,
        sourceInformation: any = {},
        actionId?: string,
    ): Promise<void> {
        return this.rendererInstructionBuilder.updateRenderersForComponents(
            componentIndices,
            sourceInformation,
            actionId,
        );
    }

    scheduleDeferredRendererUpdate(
        sourceInformation: any = {},
        actionId?: string,
    ): void {
        return this.rendererInstructionBuilder.scheduleDeferredRendererUpdate(
            sourceInformation,
            actionId,
        );
    }

    async updateOnScreenRenderers(
        targets: number[],
        sourceInformation: any = {},
        actionId?: string,
    ): Promise<void> {
        return this.rendererInstructionBuilder.updateOnScreenRenderers(
            targets,
            sourceInformation,
            actionId,
        );
    }

    async flushPendingRenderers(): Promise<void> {
        return this.rendererInstructionBuilder.flushPendingRenderers();
    }

    /**
     * Record whether a block is near the viewport, and when it has just come
     * near, wake the idle lane so anything it was holding there goes out first.
     */
    recordRenderVisibility(
        componentIdx: number,
        report: { isVisible?: boolean; isNear?: boolean },
    ): void {
        if (
            this.visibilityTracker.recordRenderVisibility(componentIdx, report)
        ) {
            this.rendererInstructionBuilder.scheduleIdleRendererFlush();
        }
    }

    async initializeRenderedComponentInstruction(
        component: any,
        componentsWithChangedChildrenToRenderInProgress?: Set<number>,
    ): Promise<any> {
        return this.rendererInstructionBuilder.initializeRenderedComponentInstruction(
            component,
            componentsWithChangedChildrenToRenderInProgress,
        );
    }

    getRendererId(component: ComponentInstance): any {
        return this.rendererInstructionBuilder.getRendererId(component);
    }

    deleteFromComponentsToRender(args: any): any {
        return this.rendererInstructionBuilder.deleteFromComponentsToRender(
            args,
        );
    }

    // → actionTriggerScheduler
    get stateVariableChangeTriggers(): any {
        return this.actionTriggerScheduler.stateVariableChangeTriggers;
    }

    get actionsChangedToActions(): any {
        return this.actionTriggerScheduler.actionsChangedToActions;
    }

    get originsOfActionsChangedToActions(): any {
        return this.actionTriggerScheduler.originsOfActionsChangedToActions;
    }

    async processStateVariableTriggers(
        updateRenderersIfTriggered: boolean = false,
    ): Promise<any> {
        return this.actionTriggerScheduler.processStateVariableTriggers(
            updateRenderersIfTriggered,
        );
    }

    recordStateVariablesMustEvaluate(componentIdx: ComponentIdx): any {
        return this.actionTriggerScheduler.recordStateVariablesMustEvaluate(
            componentIdx,
        );
    }

    async checkForActionChaining(args: any): Promise<any> {
        return this.actionTriggerScheduler.checkForActionChaining(args);
    }

    // → stateVariableEvaluator
    async getStateVariableValue(args: any): Promise<any> {
        return this.stateVariableEvaluator.getStateVariableValue(args);
    }

    async getStateVariableDefinitionArguments(args: any): Promise<any> {
        return this.stateVariableEvaluator.getStateVariableDefinitionArguments(
            args,
        );
    }

    async recordActualChangeInStateVariable(args: any): Promise<any> {
        return this.stateVariableEvaluator.recordActualChangeInStateVariable(
            args,
        );
    }

    matchPublicStateVariables({
        stateVariables,
        componentClass,
    }: {
        stateVariables: any;
        componentClass: any;
    }): any {
        return nameResolver.matchPublicStateVariables({
            stateVariables,
            componentClass,
            componentInfoObjects: this.componentInfoObjects,
        });
    }

    substituteAliases({
        stateVariables,
        componentClass,
    }: {
        stateVariables: any;
        componentClass: any;
    }): any {
        return nameResolver.substituteAliases({
            stateVariables,
            componentClass,
            componentInfoObjects: this.componentInfoObjects,
        });
    }

    publicAliasSubstitutions({
        stateVariables,
        componentClass,
    }: {
        stateVariables: any;
        componentClass: any;
    }): any {
        return nameResolver.publicAliasSubstitutions({
            stateVariables,
            componentClass,
            componentInfoObjects: this.componentInfoObjects,
        });
    }

    checkIfArrayEntry({
        stateVariable,
        component,
    }: {
        stateVariable: any;
        component: any;
    }): any {
        return nameResolver.checkIfArrayEntry({ stateVariable, component });
    }

    // → stalenessPropagator
    async createFromArrayEntry(args: any): Promise<any> {
        return this.stalenessPropagator.createFromArrayEntry(args);
    }

    async markDescendantsToUpdateRenderers(
        component: ComponentInstance,
    ): Promise<any> {
        return this.stalenessPropagator.markDescendantsToUpdateRenderers(
            component,
        );
    }

    async markStateVariableAndUpstreamDependentsStale(args: any): Promise<any> {
        return this.stalenessPropagator.markStateVariableAndUpstreamDependentsStale(
            args,
        );
    }

    async lookUpCurrentFreshness(args: any): Promise<any> {
        return this.stalenessPropagator.lookUpCurrentFreshness(args);
    }

    async processMarkStale(args: any): Promise<any> {
        return this.stalenessPropagator.processMarkStale(args);
    }

    async markUpstreamDependentsStale(args: any): Promise<any> {
        return this.stalenessPropagator.markUpstreamDependentsStale(args);
    }

    // → compositeReplacementUpdater

    async updateCompositeReplacements(args: any): Promise<any> {
        return this.compositeReplacementUpdater.updateCompositeReplacements(
            args,
        );
    }

    async setErrorReplacements(args: any): Promise<any> {
        return this.compositeReplacementUpdater.setErrorReplacements(args);
    }

    async deleteReplacementsFromShadowsThenComposite(args: any): Promise<any> {
        return this.compositeReplacementUpdater.deleteReplacementsFromShadowsThenComposite(
            args,
        );
    }

    async createShadowedReplacements(args: any): Promise<any> {
        return this.compositeReplacementUpdater.createShadowedReplacements(
            args,
        );
    }

    async adjustReplacementsToWithhold(args: any): Promise<any> {
        return this.compositeReplacementUpdater.adjustReplacementsToWithhold(
            args,
        );
    }

    get rendererTypesInDocument(): any {
        return this.document.allPotentialRendererTypes;
    }

    get components(): any[] {
        return this._components;
    }

    // → processQueue

    /**
     * Run an action, and say in the reply whether a renderer batch was sent
     * for it (`rendererUpdateSent`). The reply and the batch reach the viewer
     * on different message channels, so the reply can arrive first; the
     * viewer then keeps the value an input showed ahead of core until the
     * batch arrives, and when no batch was sent it lets go of the value at
     * once instead of waiting for one that is not coming.
     */
    async requestAction(args: any): Promise<any> {
        const actionId: string | undefined = args?.args?.actionId;
        try {
            const result = await this.processQueue.requestAction(args);
            if (
                actionId !== undefined &&
                result !== null &&
                typeof result === "object"
            ) {
                return {
                    ...result,
                    rendererUpdateSent:
                        this.rendererInstructionBuilder.actionsWithRendererUpdate.has(
                            actionId,
                        ),
                };
            }
            return result;
        } finally {
            if (actionId !== undefined) {
                this.rendererInstructionBuilder.actionsWithRendererUpdate.delete(
                    actionId,
                );
            }
        }
    }

    async requestUpdate(args: any): Promise<any> {
        return this.processQueue.requestUpdate(args);
    }

    requestRecordEvent(event: any): any {
        return this.processQueue.requestRecordEvent(event);
    }

    // → updateExecutor

    async performAction(args: any): Promise<any> {
        return this.updateExecutor.performAction(args);
    }

    async performUpdate(args: any): Promise<any> {
        return this.updateExecutor.performUpdate(args);
    }

    /**
     * Commit the edit not entered of each input made, or shown again, since
     * this was last run (`inputsToCommit`), other than the input being edited
     * (`componentBeingEdited`): its `immediateValue` becomes its `value`, as
     * when the reader enters it (its `updateValue` action), so an input that
     * isn't focused never shows an edit that wasn't entered (D50, SAVE-1).
     * Such an input was made from saved state (at load, or in a case shown
     * again), carried by a `copyWithState` of an input with an edit not
     * entered, or withheld while the reader edited it; or it is extended by
     * an input withheld or deleted while the reader edited it.
     *
     * A disabled input can't be focused, so it is treated as one withheld
     * (D50 decision 2): one made disabled is committed as it is made, and
     * the input being edited is committed once it is disabled, and is no
     * longer being edited. Its edit is entered with the `answered` event a
     * blur would record. Under `flags.readOnly`, an edit is entered with no
     * event and nothing saved (D50 decision 3). Both are asked of the action
     * with `ENTERED_BY_CORE`, which a reader's action can't carry.
     *
     * Run at the end of load and after each update or action request
     * (`ProcessQueue`), never during an update. Each input is committed on
     * its own: an error committing one is logged, and the others are still
     * committed (#2614 item 6). A cycle is not caught: at load, the
     * document is built again around it (D57, `rebuildAroundLoadCycle`);
     * after load, it stops the document, as anywhere else. Skipped: an input withheld (committed when
     * shown again), and an input showing the edit of the input being edited,
     * with the same source (`sourceOfInput`): the input itself, what it
     * extends, or an `extend` of either.
     */
    async commitUnenteredEdits(): Promise<void> {
        while (true) {
            // checked again after each round: committing an input can
            // disable the input being edited
            await this._stopEditingIfDisabled();
            if (this.inputsToCommit.size === 0) {
                break;
            }
            const candidates = [...this.inputsToCommit];
            this.inputsToCommit.clear();
            const edited =
                this.componentBeingEdited === null
                    ? null
                    : this.sourceOfInput(this.componentBeingEdited);
            for (const componentIdx of candidates) {
                try {
                    await this._commitUnenteredEdit(componentIdx, edited);
                } catch (e) {
                    if (e instanceof CircularDependencyError) {
                        throw e;
                    }
                    console.error(e);
                }
            }
        }
    }

    /**
     * Commit the edit not entered of the input `componentIdx`, unless it is
     * gone, withheld, shows no such edit, or shows the edit of the input
     * being edited, whose source is `edited` (`commitUnenteredEdits`).
     */
    async _commitUnenteredEdit(
        componentIdx: number,
        edited: number | null,
    ): Promise<void> {
        const component = this._components[componentIdx];
        if (
            !component ||
            this.sourceOfInput(componentIdx) === edited ||
            (await component.stateValues.isInactiveCompositeReplacement) ||
            !(await hasUnenteredEdit(component))
        ) {
            return;
        }
        await this.performAction({
            componentIdx,
            actionName: "updateValue",
            args: {
                [ENTERED_BY_CORE]: { readOnly: Boolean(this.flags.readOnly) },
            },
        });
    }

    /**
     * If the input being edited is now disabled, it isn't focused: nothing
     * is being edited, and it is committed (D50 decision 2,
     * `commitUnenteredEdits`).
     */
    async _stopEditingIfDisabled(): Promise<void> {
        const editedIdx = this.componentBeingEdited;
        if (editedIdx === null) {
            return;
        }
        const edited = this._components[editedIdx];
        let disabled = false;
        try {
            disabled = Boolean(await edited?.stateValues.disabled);
        } catch (e) {
            if (e instanceof CircularDependencyError) {
                throw e;
            }
            console.error(e);
        }
        if (disabled) {
            this.componentBeingEdited = null;
            this.inputsToCommit.add(editedIdx);
        }
    }

    /**
     * The input whose edit the input `componentIdx` shows: the input it
     * shadows (an `extend`), at any depth, or itself.
     */
    sourceOfInput(componentIdx: number): number {
        let component = this._components[componentIdx];
        while (component?.shadows) {
            const source = this._components[component.shadows.componentIdx];
            if (!source) {
                break;
            }
            component = source;
        }
        return component?.componentIdx ?? componentIdx;
    }

    /**
     * The input `componentIdx` is withheld or deleted, and so isn't focused:
     * if it is the input being edited, nothing is, and the input whose edit
     * it showed (`sourceOfInput`, an input it extends, which may still be
     * shown) is committed (D50, `commitUnenteredEdits`).
     */
    inputNoLongerFocused(componentIdx: number): void {
        if (this.componentBeingEdited !== componentIdx) {
            return;
        }
        this.componentBeingEdited = null;
        const source = this.sourceOfInput(componentIdx);
        if (source !== componentIdx) {
            this.inputsToCommit.add(source);
        }
    }

    // → actionTriggerScheduler (cont.)

    async triggerChainedActions(args: any): Promise<any> {
        return this.actionTriggerScheduler.triggerChainedActions(args);
    }

    // → rendererInstructionBuilder (cont.) — `updateRenderers` is the
    // public entry point that wraps `updateAllChangedRenderers`.

    async updateRenderers({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }: {
        actionId?: string;
        sourceInformation?: any;
        skipRendererUpdate?: boolean;
    }): Promise<void> {
        if (!skipRendererUpdate) {
            await this.updateAllChangedRenderers(sourceInformation, actionId);
        }
    }

    async updateAllChangedRenderers(
        sourceInformation: any = {},
        actionId?: string,
    ): Promise<any> {
        return this.rendererInstructionBuilder.updateAllChangedRenderers(
            sourceInformation,
            actionId,
        );
    }

    // Event emission — assembles the event payload and dispatches it
    // through the host-provided `sendEvent`.

    async performRecordEvent({ event }: { event: any }): Promise<void> {
        if (!this.flags.allowSaveEvents) {
            return;
        }

        if (!event.result) {
            event.result = {};
        }
        if (!event.context) {
            event.context = {};
        }

        const payload = {
            activityId: this.activityId,
            cid: this.cid,
            docId: this.docId,
            attemptNumber: this.attemptNumber,
            variantIndex: this.requestedVariant!.index,
            verb: event.verb,
            object: JSON.stringify(event.object, serializedComponentsReplacer),
            result: JSON.stringify(
                removeFunctionsMathExpressionClass(event.result),
                serializedComponentsReplacer,
            ),
            context: JSON.stringify(
                event.context,
                serializedComponentsReplacer,
            ),
            // ISO 8601 UTC, such as "2026-11-07T22:21:06.123Z". Before
            // version 0.2.0 it was "YYYY-MM-DD HH:MM:SS", UTC with no zone.
            timestamp: new Date().toISOString(),
            version: "0.2.0",
        };

        this.sendEvent(payload);
    }

    // → visibilityTracker

    get visibilityInfo(): any {
        return this.visibilityTracker.info;
    }

    processVisibilityChangedEvent(event: any): any {
        return this.visibilityTracker.processVisibilityChangedEvent(event);
    }

    sendVisibilityChangedEvents(): any {
        return this.visibilityTracker.sendVisibilityChangedEvents();
    }

    async suspendVisibilityMeasuring(): Promise<any> {
        return this.visibilityTracker.suspendVisibilityMeasuring();
    }

    resumeVisibilityMeasuring(): any {
        return this.visibilityTracker.resumeVisibilityMeasuring();
    }

    async saveImmediately(): Promise<any> {
        return this.statePersistence.saveImmediately();
    }

    /**
     * Flush-state-on-demand (Doenet/DoenetML#1440): wait briefly for
     * in-flight action processing to settle (the same bounded wait
     * `terminate` uses), then push any pending state through the normal
     * `reportScoreAndState` pipeline so a persistence host saves it. Returns
     * whether the viewer held any state. Hosts use this to unmount the
     * document losslessly.
     */
    async flushState(): Promise<boolean> {
        if (this.processQueue.processing) {
            const pause100 = () =>
                new Promise<void>((resolve) => setTimeout(resolve, 100));
            for (let i = 0; i < 10; i++) {
                await pause100();
                if (!this.processQueue.processing) {
                    break;
                }
            }
        }
        return this.statePersistence.flushState();
    }

    async saveState(
        overrideThrottle: boolean = false,
        onSubmission: boolean = false,
    ): Promise<any> {
        return this.statePersistence.saveState(overrideThrottle, onSubmission);
    }

    async saveChangesToDatabase(overrideThrottle: boolean): Promise<any> {
        return this.statePersistence.saveChangesToDatabase(overrideThrottle);
    }

    // → essentialValueWriter

    async executeUpdateStateVariables(
        newStateVariableValues: any,
    ): Promise<any> {
        return this.essentialValueWriter.executeUpdateStateVariables(
            newStateVariableValues,
        );
    }

    async replacementChangesFromCompositesToUpdate(): Promise<any> {
        return this.essentialValueWriter.replacementChangesFromCompositesToUpdate();
    }

    async processNewStateVariableValues(
        newStateVariableValues: any,
        newComponent: boolean = false,
    ): Promise<any> {
        return this.essentialValueWriter.processNewStateVariableValues(
            newStateVariableValues,
            newComponent,
        );
    }

    async requestComponentChanges(args: any): Promise<any> {
        return this.essentialValueWriter.requestComponentChanges(args);
    }

    /**
     * Poll `requestSolutionViewCallback` to determine whether the user is
     * allowed to view the solution. Only fires when `solutionDisplayMode`
     * is set to "buttonRequirePermission".
     */
    async requestSolutionView(
        componentIdx: ComponentIdx,
    ): Promise<{ allowView: boolean }> {
        const requestResult =
            await this.requestSolutionViewCallback(componentIdx);

        return {
            allowView: requestResult.allowView,
        };
    }

    get scoredComponentWeights(): Promise<any[]> {
        return (async () =>
            (await this.document.stateValues.scoredDescendants).map(
                (x: any) => x.stateValues.weight,
            ))();
    }

    handleVisibilityChange(documentIsVisible: boolean): void {
        if (documentIsVisible) {
            this.resumeVisibilityMeasuring();
        } else {
            // Not awaited, so a failure is logged here. Once the document
            // has stopped, the queue rejects the visibility event this sends;
            // that rejection is expected and dropped.
            this.suspendVisibilityMeasuring().catch((e) => {
                if (this.processQueue.stoppedByError === null) {
                    reportTimerError(TimerLabels.visibilityHideSuspend)(e);
                }
            });
        }
    }

    /**
     * Rethrow `e` unless a circular dependency has stopped the document (see
     * `ProcessQueue.executeProcesses`), in which case the request queue
     * rejects whatever is sent to it and the rejection is expected.
     */
    ignoreIfStopped(e: unknown): void {
        if (this.processQueue.stoppedByError === null) {
            throw e;
        }
    }

    /**
     * Tell the viewer that an update after load raised a circular dependency
     * and the document has stopped (see `ProcessQueue.executeProcesses`). The
     * viewer shows `message` in place of the document, as it shows the cause
     * of a document that could not be built.
     */
    reportDocumentStopped(message: string): void {
        // The viewer's callback is a proxy across the worker boundary, so it
        // can fail either way: by throwing or by rejecting.
        try {
            Promise.resolve(
                this.updateRenderersCallback({
                    updateInstructions: [],
                    documentStopped: message,
                }),
            ).catch((e) => console.error(e));
        } catch (e) {
            console.error(e);
        }
    }

    /**
     * This core's load stopped on a circular dependency, and the document is
     * being built again by another (D57, `rebuildAroundLoadCycle`): stop
     * what this one started without saving anything, as nothing it made was
     * shown.
     */
    abandonLoad(): void {
        this.processQueue.stopProcessingRequests = true;
        this.rendererInstructionBuilder.cancelDeferredRendererUpdate();
        this.rendererInstructionBuilder.cancelIdleRendererFlush();
        this.statePersistence.reset();
        this.actionTriggerScheduler.reset();
    }

    async terminate(): Promise<void> {
        let pause100 = function () {
            return new Promise<void>((resolve) => {
                setTimeout(resolve, 100);
            });
        };

        // Once a circular dependency has stopped the document, the request
        // queue rejects the visibility events and auto-submits sent here.
        // Both clear their timers before sending, so drop the rejection and
        // finish the teardown: a terminate that throws reads to the viewer
        // as a wedged core.
        const ignoreIfStopped = (e: unknown) => this.ignoreIfStopped(e);

        // Suspend visibility measuring so remaining times collected are saved.
        await this.suspendVisibilityMeasuring().catch(ignoreIfStopped);

        await this.autoSubmitManager.flush().catch(ignoreIfStopped);

        this.processQueue.stopProcessingRequests = true;

        // A drag interrupted by teardown can leave a deferred renderer flush
        // pending, and any update can leave offscreen components waiting in
        // the idle lane; the viewer is going away, so drop both rather than
        // push an update into it.
        //
        // The `saveImmediately` below therefore serializes a `rendererState`
        // that is behind for the components those batches would have
        // covered, and `DocViewer` skips core's init batch when it restores a
        // saved one — so those components would come back drawn from the
        // dropped state until something re-renders them. `coreState` is
        // complete either way, and this needs `saveRendererState` (off in
        // every package today) plus teardown before the batches went out, but
        // it is the reason to look here first if a restored document ever
        // comes back stale. `skipRendererUpdate` leaves the same kind of gap.
        this.rendererInstructionBuilder.cancelDeferredRendererUpdate();
        this.rendererInstructionBuilder.cancelIdleRendererFlush();

        if (this.processQueue.processing) {
            for (let i = 0; i < 10; i++) {
                await pause100();
                if (!this.processQueue.processing) {
                    break;
                }
            }
        }

        // A request still running past the wait can stop the document with
        // a circular dependency, which rejects the save's queued work
        await this.saveImmediately().catch(ignoreIfStopped);

        // The core is done: clear the save debounce and the 60-second
        // throttle the final save just armed, and arm no more, so no timer
        // keeps this core in memory or a Node process from exiting.
        this.statePersistence.dispose();
    }

    // → autoSubmitManager
    recordAnswerToAutoSubmit(componentIdx: ComponentIdx): void {
        this.autoSubmitManager.recordAnswer(componentIdx);
    }

    async autoSubmitAnswers(): Promise<any> {
        return this.autoSubmitManager.submitNow();
    }

    /**
     * The DoenetML a component was written with: the whole component, or
     * only its children (`displayOnlyChildren`). It is shaped for showing to
     * a reader (the gutter around the children and the indentation the
     * lines share are removed) unless `raw`, which returns the source
     * exactly as written.
     */
    requestComponentDoenetML(
        componentIdx: ComponentIdx,
        displayOnlyChildren: boolean,
        raw = false,
    ): string | null {
        let component = this.components[componentIdx];

        if (!component) {
            return null;
        }

        let position = component.position;

        if (!position) {
            return null;
        }
        let sourceDoc = component.sourceDoc ?? 0;

        let startInd: number, endInd: number;

        if (displayOnlyChildren) {
            if (!component.childrenPosition) {
                return "";
            }
            startInd = component.childrenPosition.start.offset;
            endInd = component.childrenPosition.end.offset;
        } else {
            startInd = position.start.offset;
            endInd = position.end.offset;
        }

        let componentDoenetML = this.allDoenetMLs[sourceDoc].slice(
            startInd,
            endInd,
        );

        if (raw) {
            return componentDoenetML;
        }

        if (displayOnlyChildren) {
            // Remove any leading linebreak or trailing linebreak
            // (possibly followed by spaces or tabs) to drop the
            // gutter spacing introduced by the enclosing parent tags.
            if (componentDoenetML[0] === "\n") {
                componentDoenetML = componentDoenetML.slice(1);
            }
            componentDoenetML = componentDoenetML.replace(
                /\n[ \t]*$(?!\n)/,
                "",
            );
        }

        let lines = componentDoenetML.split("\n");

        // Min number of leading spaces (ignore the first line and
        // any all-whitespace lines).
        let minSpaces = lines
            .slice(1)
            .reduce(
                (a, c) =>
                    Math.min(
                        a,
                        c.trim().length > 1 ? c.search(/\S|$/) : Infinity,
                    ),
                Infinity,
            );

        // Check the first line if no number of spaces was found in the rest.
        if (minSpaces === Infinity && lines[0].trim().length > 1) {
            minSpaces = lines[0].search(/\S|$/);
        }

        if (Number.isFinite(minSpaces) && minSpaces > 0) {
            lines = lines.map((s) => {
                let nStrip = Math.min(minSpaces, s.search(/\S|$/));
                return s.slice(nStrip);
            });
            componentDoenetML = lines.join("\n");
        }

        return componentDoenetML;
    }
}
