import type Core from "../Core";
import { reportInternalError } from "../utils/internalErrors";
import type { ComponentIdx } from "@doenet/utils";
import { addComponents } from "./ComponentBuilder";
import { deleteComponents } from "./DeletionEngine";
import { createNewComponentIndices } from "../utils/componentIndices";
import { reportTimerError, TimerLabels } from "../utils/timerErrors";
import { listEntryActionNames } from "./RendererInstructionBuilder";

/**
 * Source-side metadata about *how* an update originated. Indexed by
 * `componentIdx` (string-coerced because that's what `for...in` yields);
 * each entry is a free-form bag of provenance attributes that flows
 * through to renderers via `sourceOfUpdate`.
 */
type SourceInformation = Record<string, any>;

/**
 * One entry in `performUpdate`'s `updateInstructions` array. The shape
 * varies by `updateType`; the explicit fields below are documentation
 * for the most common keys, while the `[k: string]: any` index signature
 * is what TypeScript actually checks against — necessary because the
 * historical call sites mix authored, interactive, and chained
 * instructions on the same array. A discriminated union per `updateType`
 * is deferred (see `CORE_REFACTOR_DEFERRED.md`).
 */
type UpdateInstruction = {
    updateType: string;
    componentIdx?: ComponentIdx;
    stateVariable?: string;
    value?: any;
    serializedComponents?: any;
    parentIdx?: ComponentIdx;
    componentIndices?: ComponentIdx[];
    componentNumber?: number;
    sourceDetails?: Record<string, any>;
    [k: string]: any;
};

type RecordEvent = Record<string, any>;
type Diagnostic = Record<string, any>;

type PerformActionArgs = {
    componentIdx?: ComponentIdx;
    actionName: string;
    args?: Record<string, any>;
    event?: RecordEvent;
    caseInsensitiveMatch?: boolean;
};

type PerformUpdateArgs = {
    updateInstructions: UpdateInstruction[];
    diagnostics?: Diagnostic[];
    actionId?: string;
    event?: RecordEvent;
    /**
     * When true, perform the update even if `core.flags.readOnly` is set.
     * Used by Core's own internal flows (e.g. theme set) where the caller
     * has decided the read-only flag does not apply.
     */
    overrideReadOnly?: boolean;
    /**
     * Skip the debounced state-persistence side effect. The update still
     * mutates state and updates renderers; only the call to
     * `statePersistence.scheduleSave` is suppressed. Used for theme
     * changes and other non-interactions.
     */
    doNotSave?: boolean;
    /**
     * Opt out of *forcing* this update's own target components into the
     * renderer-update set. Normally those components are queued
     * unconditionally so the renderer is re-sent their authoritative
     * `forRenderer` values — even when nothing actually changed — which is
     * how an optimistic renderer edit (text typed into an input, a dragged
     * point) gets confirmed or reverted once core processes or rejects the
     * requested change. Set this only when the targeted state variables are
     * not rendered, so there is no optimistic edit to reconcile and
     * re-sending would be wasted work (e.g. the video component recording
     * watch progress into its non-rendered `segmentsWatched`). It does not
     * suppress renderer updates for *other* state variables that genuinely
     * changed as a result of this update: those are still queued by
     * staleness propagation.
     */
    canSkipUpdatingRenderer?: boolean;
    /**
     * Postpone this update's final `updateAllChangedRenderers` fan-out so a
     * batch of updates can finish before the UI changes, avoiding
     * intermediate states flashing on screen. Components still accumulate in
     * the pending renderer set; the caller is responsible for a later update
     * or action *without* this flag that flushes them. For example, each
     * answer submission defers its fan-out and `submitAllAnswers` flushes
     * once on its final `numSubmissions` update; a lone answer submission
     * flushes via its trailing `triggerChainedActions`. Unrelated to
     * `canSkipUpdatingRenderer`: this only times *when* the fan-out happens,
     * not *which* components it covers.
     */
    skipRendererUpdate?: boolean;
    /**
     * Mark this as one step of a continuous interaction — a drag still in
     * progress — rather than its committed result. The update is performed in
     * full either way; what changes is the renderer fan-out. This update's own
     * targets are sent immediately and the rest wait until the interaction
     * goes quiet, so the thing being dragged keeps up even when the move
     * invalidated much of the document. The commit that ends the interaction
     * arrives without this flag and flushes the remainder.
     *
     * Set by the graph drag handlers (`Point.movePoint` and its siblings
     * forward the renderer's flag), `Slider.changeValue` (both dragging and
     * keyboard stepping), and `SubsetOfRealsInput.movePoint` for the points of
     * a number line. Before this it was accepted and ignored.
     *
     * Set it only for a continuous interaction whose downstream may settle
     * late. A keystroke is not one, however in-progress its value: the
     * feedback beside an input has to keep up with it, so the inputs that
     * commit on blur or enter deliberately do not set this. See the comment
     * at `inputUpdateImmediateValue` in `utils/input.js`.
     */
    transient?: boolean;
    /**
     * Leave everything as it was when two of this update's writes give one
     * value different values (`EssentialValueWriter.writesDisagreeIn`).
     * A graphical object's rigid-translation follow-up sets it: when the
     * writes that would move the rest of the object along disagree, the move
     * can't be rigid, and the object keeps what the drag's own writes gave
     * (INTERACTION-1.4, #2781 decision 5). The renderers of the update's targets are
     * sent core's values.
     */
    cancelIfWritesDisagree?: boolean;
    sourceInformation?: SourceInformation;
};

/**
 * What `performUpdate` tells its caller: whether two of its writes gave one
 * value different values (the first won, INTERACTION-2.4), and whether it
 * then left everything as it was (`cancelIfWritesDisagree`).
 */
export type PerformUpdateResult = {
    writesDisagreed: boolean;
    cancelled: boolean;
};

/**
 * The orchestrators dequeued by `ProcessQueue`:
 *
 *  - `performAction` dispatches a component-defined action method
 *    (e.g. `submitAnswer`, `revealSection`), recording the event,
 *    queuing chained actions, and triggering renderer updates
 *  - `performUpdate` drives an authored or interactive state-variable
 *    update through `EssentialValueWriter.requestComponentChanges`,
 *    flushes follow-on composite-replacement / staleness work, and
 *    schedules the debounced `saveState`
 *
 * They call almost everyone — every Phase 1-4 manager — by going
 * through the back-reference to Core. Holds a back-reference for the
 * hot state and the other extracted managers.
 */
export class UpdateExecutor {
    core: Core;

    constructor({ core }: { core: Core }) {
        this.core = core;
    }

    /**
     * Merge the essential values definitions set since the last update
     * (`essentialValuesSavedInDefinition`) into what is saved
     * (`cumulativeStateVariableChanges`). Done at the start and at the end
     * of each update, and before each save (`StatePersistence.saveState`),
     * so that values a definition drew at random, such as a sampler's, are
     * saved even when no update has come since they were drawn, as when a
     * reader reloads a document they have only looked at (CHOICES-1.1, #2477).
     */
    mergeEssentialValuesSavedInDefinition() {
        if (
            Object.keys(this.core.essentialValuesSavedInDefinition).length > 0
        ) {
            for (const stateId in this.core.essentialValuesSavedInDefinition) {
                const componentIdx = this.core.componentIdxByStateId[stateId];
                const component = this.core._components[componentIdx];
                let essentialState = component?.essentialState;
                // A definition that draws from a seed the variant does not
                // determine -- `<sampleRandomNumbers>` and the other two
                // date-seeded samplers -- produces values a fresh build does
                // not reproduce. They exist nowhere but in the saved state, so
                // they are persisted like the reader's own work rather than
                // dropped as a definition's (see
                // `BaseComponent.definitionEssentialValuesAreReproducible`).
                // A component can also decide it for itself
                // (`definitionEssentialValuesReproducible`): a select whose
                // choices a value decides, such as an input, would choose
                // again on a fresh load once that value changed.
                const reproducible =
                    (component?.constructor as any)
                        ?.definitionEssentialValuesAreReproducible !== false &&
                    (component as any)
                        ?.definitionEssentialValuesReproducible !== false;
                if (essentialState) {
                    for (let varName in this.core
                        .essentialValuesSavedInDefinition[stateId]) {
                        if (essentialState[varName] !== undefined) {
                            // Recorded, not withheld: a later partial write to
                            // an array merges into this entry, and this is what
                            // puts the `mergeObject` base there. What it is not
                            // is the reader's work, so unless they also write
                            // to this component it does not get persisted
                            // (Doenet/DoenetML#1940).
                            if (reproducible) {
                                this.core.definitionSetStateIds.add(stateId);
                            }
                            this.core.essentialValueWriter.mergeIntoCumulative(
                                stateId,
                                varName,
                                essentialState[varName],
                            );
                        }
                    }
                }
            }
            this.core.essentialValuesSavedInDefinition = {};
        }
    }

    /**
     * Run a component-defined action method (e.g. `submitAnswer`,
     * `revealSection`).
     *
     * Special-case branches handled before the main dispatch:
     *   - `actionName === "setTheme"` with no `componentIdx`: re-enters via
     *     `performUpdate` to set `document.theme`. The action mechanism is
     *     co-opted here because the document doesn't expose a real action
     *     surface, but theme is a UI-only state variable that the viewer
     *     needs to be able to set. `doNotSave` is always passed since theme
     *     is not user content.
     *   - Component missing + `actionName === "recordVisibilityChange"`
     *     with `args.isVisible === false`: a "component became hidden"
     *     event for a component that has already been deleted. Recorded
     *     directly via `requestRecordEvent` because there is no live
     *     component to dispatch through.
     *
     * Main path: look up `component.actions[actionName]` (with optional
     * case-insensitive fallback when `caseInsensitiveMatch` is set), record
     * the `event` if provided, and `await` the action. Returns
     * `{ actionId }` on success. If the component exists but the action does
     * not, `{ actionUnavailable: true }` is returned: what an author can be
     * told about that depends on how the action was asked for, and only the
     * caller knows. `<callAction>` turns it into a warning naming the
     * `target` the author wrote; everything else reaches here from a
     * renderer or from the core itself, where there is nothing an author
     * wrote to name, so all that is left is a line on the console.
     */
    async performAction({
        componentIdx,
        actionName,
        args,
        event,
        caseInsensitiveMatch,
    }: PerformActionArgs) {
        if (actionName === "setTheme" && componentIdx === undefined) {
            // For now, co-opting the action mechanism to let the viewer set the theme (dark mode) on document.
            // Don't have an actual action on document as don't want the ability for others to call it.
            // Theme is presentation-only (not user content), but renderers can
            // use it to choose dark-mode style colors and descriptions.
            await this.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.core.documentIdx,
                        stateVariable: "theme",
                        value: args!.theme,
                    },
                ],
                actionId: args!.actionId,
                doNotSave: true, // this isn't an interaction, so don't save doc state
            });

            return { actionId: args!.actionId };
        }

        if (actionName === "setStyleOverrides" && componentIdx === undefined) {
            // Same co-opted mechanism as `setTheme`: reader style overrides
            // are a UI-only state variable on the document that the viewer
            // sets on behalf of the host application (e.g. a reader picking
            // colors they can better distinguish). Not user content, so never
            // saved.
            await this.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.core.documentIdx,
                        stateVariable: "readerStyleOverrides",
                        value: args!.styleOverrides ?? null,
                    },
                ],
                actionId: args!.actionId,
                doNotSave: true, // this isn't an interaction, so don't save doc state
            });

            return { actionId: args!.actionId };
        }

        if (actionName === "recordVisibilityChange" && args) {
            this.core.recordRenderVisibility(componentIdx!, args);
        }

        // An entry of a list component is drawn with a renderer of its own
        // (`RendererInstructionBuilder.rendererIdxForListEntry`), and what
        // that renderer sends goes to the list, with the entry's index.
        const listEntry =
            this.core.rendererInstructionBuilder.listEntryOfRenderer(
                componentIdx!,
            );
        if (listEntry) {
            // Only an action of a component of the entries' type: the list
            // has actions of its own (copying its DoenetML) that are not
            // the entry's.
            const listActions = listEntry.list?.actions ?? {};
            const entryActionNames = listEntryActionNames(
                listEntry.list?.constructor.listEntryComponentType,
            );
            const actionNameLower = actionName.toLowerCase();
            const matched = entryActionNames.find((aName) =>
                caseInsensitiveMatch
                    ? aName.toLowerCase() === actionNameLower
                    : aName === actionName,
            );
            const action = matched ? listActions[matched] : undefined;
            if (action) {
                if (event) {
                    this.core.requestRecordEvent(event);
                }
                await action({
                    ...args,
                    listEntryIndex: listEntry.entryIndex,
                });
                return { actionId: args?.actionId };
            }
            // A `<callAction>` naming an action the entry does not have, as
            // for a component below. An action the renderer of an entry
            // sends that its list does not take is ignored.
            return caseInsensitiveMatch && listEntry.list
                ? { actionUnavailable: true }
                : { actionId: args?.actionId };
        }

        let component = this.core._components[componentIdx!];
        if (component && component.actions) {
            let action = component.actions[actionName];
            if (!action && caseInsensitiveMatch) {
                let actionNameLower = actionName.toLowerCase();
                for (let aName in component.actions) {
                    if (aName.toLowerCase() === actionNameLower) {
                        action = component.actions[aName];
                        actionName = aName;
                        break;
                    }
                }
            }
            if (action) {
                if (event) {
                    this.core.requestRecordEvent(event);
                }
                if (!args) {
                    args = {};
                }
                await action(args);
                return { actionId: args.actionId };
            }
        }

        if (
            !component &&
            actionName === "recordVisibilityChange" &&
            args?.isVisible === false
        ) {
            // We have an action to record that a component is no longer visible
            // and the component has been deleted.
            // Record a visibility changed event
            // Note: don't know componentType, but componentType isn't preserved when summarize visibility events
            this.core.requestRecordEvent({
                verb: "visibilityChanged",
                object: {
                    componentIdx,
                },
                result: { isVisible: false },
            });
            return { actionId: args.actionId };
        }

        if (component) {
            reportInternalError(
                `Cannot run action ${actionName} on component ${componentIdx}`,
            );
            return { actionUnavailable: true };
        }

        return {};
    }

    /**
     * Drive a batch of update instructions through the inverse-definition
     * pipeline, then surface the results to renderers and persistence.
     *
     * The instruction array is processed in order. Each instruction
     * dispatches by `updateType`:
     *   - `updateValue`: hand off to `requestComponentChanges`, accumulating
     *     `newStateVariableValues` for the post-loop flush.
     *   - `addComponents` / `deleteComponents`: structural changes that
     *     synchronously call `Core.addComponents` / `Core.deleteComponents`.
     *   - `executeUpdate`: flush the currently-accumulated
     *     `newStateVariableValues` immediately so subsequent inverse
     *     definitions can read the updated values.
     *   - `recordItemSubmission`: queue the instruction for the
     *     post-loop submission-event recording (and triggers an
     *     immediate save).
     *   - `setComponentNeedingUpdateValue` /
     *     `unsetComponentNeedingUpdateValue`: record which input the reader
     *     is editing (`Core.componentBeingEdited`), whose edit not entered
     *     `Core.commitUnenteredEdits` leaves alone.
     *
     * After the loop, `executeUpdateStateVariables` runs once more on
     * any leftover `newStateVariableValues`. Unless
     * `canSkipUpdatingRenderer` is set, each instruction's target component
     * is queued into `componentsToUpdateRenderers` so an optimistic
     * renderer edit can be confirmed or reverted (see that flag). Then
     * `processStateVariableTriggers` runs, and the final
     * `updateAllChangedRenderers` fan-out runs only when
     * `skipRendererUpdate` is false.
     *
     * A `transient` update reorders that tail: the update's own targets,
     * along with everything rendered on a visible graph
     * (`componentsOnVisibleGraphs`), are sent *before*
     * `processStateVariableTriggers`, and the remainder is
     * handed to `scheduleDeferredRendererUpdate` rather than going out with
     * `updateAllChangedRenderers`. Essential values saved during
     * definitions are merged into the cumulative changes log so they
     * persist on the next save.
     *
     * Persistence side effects:
     *   - Submission updates fire `saveState(true, true)` immediately
     *     (fire-and-forget; failures are logged but do not block).
     *   - Otherwise `statePersistence.scheduleSave(1000)` debounces a
     *     save unless `doNotSave` is set.
     */
    async performUpdate({
        updateInstructions,
        diagnostics,
        actionId,
        event,
        overrideReadOnly = false,
        doNotSave = false,
        canSkipUpdatingRenderer = false,
        skipRendererUpdate = false,
        transient = false,
        cancelIfWritesDisagree = false,
        sourceInformation = {},
    }: PerformUpdateArgs): Promise<PerformUpdateResult | undefined> {
        if (diagnostics) {
            for (let diagnostic of diagnostics) {
                this.core.addDiagnostic(diagnostic);
            }
        }

        if (this.core.flags.readOnly && !overrideReadOnly) {
            if (!canSkipUpdatingRenderer) {
                for (let instruction of updateInstructions) {
                    this._recordSourceDetails(instruction, sourceInformation);
                }

                await this.core.updateRendererInstructions({
                    componentNamesToUpdate: updateInstructions
                        .map((x: UpdateInstruction) => x.componentIdx)
                        .filter((idx): idx is ComponentIdx => idx != undefined),
                    sourceOfUpdate: { sourceInformation },
                    actionId,
                });
            }

            return;
        }

        // Values definitions set since the last update, before this update
        // can delete their component (a `<conditionalContent>` switching
        // cases), which would drop them: an input read after its value
        // changed clears the record of the reader's edit, and that must be
        // saved with it (#2554 item 1).
        this.mergeEssentialValuesSavedInDefinition();

        // Keyed by component-index string (the form `for...in` yields); the
        // inner record is keyed by state-variable name. Indices are coerced
        // to `Number` only when looking up the components array.
        let newStateVariableValues: Record<string, Record<string, any>> = {};
        let newStateVariableValuesProcessed: Record<
            string,
            Record<string, any>
        >[] = [];
        let workspace = {};
        let recordComponentSubmissions: any[] = [];
        // What is written, by `stateId`, until it is merged below: the update
        // can delete a component written to (a `<conditionalContent>`
        // switching cases) while keeping its saved state, which must include
        // these writes (`core.unsavedWrites`). Each update removes only the
        // entries it recorded, as one run by a trigger finishes inside it.
        const unsavedWritesRecorded: [string, Record<string, any>][] = [];
        const recordUnsavedWrites = () => {
            if (doNotSave) {
                return;
            }
            for (const componentIdxStr in newStateVariableValues) {
                const stateId =
                    this.core._components[Number(componentIdxStr)]?.stateId;
                if (stateId === undefined) {
                    continue;
                }
                let writes = this.core.unsavedWrites.get(stateId);
                if (!writes) {
                    writes = [];
                    this.core.unsavedWrites.set(stateId, writes);
                }
                // the values themselves, as merged below once
                // `executeUpdateStateVariables` has processed them
                writes.push(newStateVariableValues[componentIdxStr]);
                unsavedWritesRecorded.push([
                    stateId,
                    newStateVariableValues[componentIdxStr],
                ]);
            }
        };

        for (let instruction of updateInstructions) {
            this._recordSourceDetails(instruction, sourceInformation);

            if (instruction.updateType === "updateValue") {
                await this.core.requestComponentChanges({
                    instruction,
                    workspace,
                    newStateVariableValues,
                });
            } else if (instruction.updateType === "addComponents") {
                const res = createNewComponentIndices(
                    instruction.serializedComponents,
                    this.core._components.length,
                );
                if (res.nComponents > this.core._components.length) {
                    this.core._components[res.nComponents - 1] = undefined;
                }
                await addComponents({
                    core: this.core,
                    serializedComponents: res.components,
                    parentIdx: instruction.parentIdx,
                });
            } else if (instruction.updateType === "deleteComponents") {
                if (instruction.componentIndices!.length > 0) {
                    let componentsToDelete = [];
                    for (let componentIdx of instruction.componentIndices!) {
                        let component = this.core._components[componentIdx];
                        if (component) {
                            componentsToDelete.push(component);
                        } else {
                            reportInternalError(
                                `Cannot delete ${componentIdx} as it doesn't exist.`,
                            );
                        }
                    }

                    if (componentsToDelete.length > 0) {
                        await deleteComponents({
                            core: this.core,
                            components: componentsToDelete,
                        });
                    }
                }
            } else if (instruction.updateType === "executeUpdate") {
                // this should be used only if further updates depend on having all
                // state variables updated,
                // i.e., the subsequent inverse definitions use stateValues
                // in their calculations that need to be updated
                recordUnsavedWrites();
                await this.core.executeUpdateStateVariables(
                    newStateVariableValues,
                );

                newStateVariableValuesProcessed.push(newStateVariableValues);
                newStateVariableValues = {};
            } else if (instruction.updateType === "recordItemSubmission") {
                recordComponentSubmissions.push(instruction);
            } else if (
                instruction.updateType === "setComponentNeedingUpdateValue"
            ) {
                // the input the reader is editing, whose edit is not
                // committed when it is made (SAVING-2.4, `commitUnenteredEdits`)
                this.core.componentBeingEdited = instruction.componentIdx!;
            } else if (
                instruction.updateType === "unsetComponentNeedingUpdateValue"
            ) {
                // the input's edit is entered: it is not being edited, unless
                // the reader is editing another
                if (
                    instruction.componentIdx === undefined ||
                    instruction.componentIdx === this.core.componentBeingEdited
                ) {
                    this.core.componentBeingEdited = null;
                }
            }
        }

        const writesDisagreed = [
            ...newStateVariableValuesProcessed,
            newStateVariableValues,
        ].some((values) =>
            this.core.essentialValueWriter.writesDisagreeIn(values),
        );

        if (
            writesDisagreed &&
            cancelIfWritesDisagree &&
            newStateVariableValuesProcessed.length === 0
        ) {
            // Nothing is written. The targets' renderers get core's values
            // again, so what the reader dragged goes back.
            const componentNamesToUpdate = updateInstructions
                .map((instruction) => instruction.componentIdx)
                .filter(
                    (componentIdx): componentIdx is ComponentIdx =>
                        componentIdx != undefined,
                );
            for (const componentIdx of componentNamesToUpdate) {
                this.core.updateInfo.componentsToUpdateRenderers.add(
                    componentIdx,
                );
            }
            if (!skipRendererUpdate) {
                await this.core.updateAllChangedRenderers(
                    sourceInformation,
                    actionId,
                );
            }
            return { writesDisagreed, cancelled: true };
        }

        recordUnsavedWrites();
        await this.core.executeUpdateStateVariables(newStateVariableValues);

        newStateVariableValuesProcessed.push(newStateVariableValues);

        // Queue each instruction's target component so the renderer is
        // re-sent its authoritative forRenderer values. This send happens
        // even when the requested change was rejected or left the value
        // unchanged, letting a renderer that optimistically showed the edit
        // revert to core's value. canSkipUpdatingRenderer opts out when the
        // targets are not rendered, so there is nothing to reconcile.
        if (!canSkipUpdatingRenderer) {
            updateInstructions.forEach((comp) => {
                if (comp.componentIdx != undefined) {
                    this.core.updateInfo.componentsToUpdateRenderers.add(
                        comp.componentIdx,
                    );
                }
            });
        }

        const targets = updateInstructions
            .map((instruction) => instruction.componentIdx)
            .filter(
                (componentIdx): componentIdx is ComponentIdx =>
                    componentIdx != undefined,
            );

        if (transient && !skipRendererUpdate) {
            // Put the dragged component, and every visible graph it moves, on
            // screen before doing anything with the rest of what its move
            // invalidated.
            await this.core.updateRenderersForComponents(
                this.core.componentsOnVisibleGraphs(targets),
                sourceInformation,
                actionId,
            );
        }

        // While writes are tentative, triggers wait for them to be kept or
        // undone (`EssentialValueWriter.endTentativeWrites`): a drag that is
        // undone sets nothing off, records no triggered event and saves no
        // triggered submission.
        if (!this.core.essentialValueWriter.writesAreTentative) {
            await this.core.processStateVariableTriggers();
        }

        if (!skipRendererUpdate) {
            if (transient) {
                this.core.scheduleDeferredRendererUpdate(
                    sourceInformation,
                    actionId,
                );
            } else {
                // What the reader can see goes out now; the rest waits for
                // the idle lane.
                await this.core.updateOnScreenRenderers(
                    targets,
                    sourceInformation,
                    actionId,
                );
            }
        }

        if (recordComponentSubmissions.length > 0) {
            let componentsSubmitted = [
                ...new Set(
                    recordComponentSubmissions.map((x) => x.componentNumber),
                ),
            ];
            let componentCreditAchieved =
                await this.core.document.stateValues.componentCreditAchieved;

            if (event) {
                if (!event.context) {
                    event.context = {};
                }
                event.context.componentNumber = componentsSubmitted[0];
                event.context.componentCreditAchieved =
                    componentCreditAchieved[componentsSubmitted[0] - 1];

                // Just in case the code gets changed so that more than one component can be submitted at once,
                // record credit achieved for any additional components.
                if (componentsSubmitted.length > 1) {
                    event.context.additionalComponentCreditAchieved = {};
                    for (let componentNumber of componentsSubmitted) {
                        event.context.additionalComponentCreditAchieved[
                            componentNumber
                        ] = componentCreditAchieved[componentNumber - 1];
                    }
                }
                event.context.docCreditAchieved =
                    await this.core.document.stateValues.creditAchieved;
            }
        }

        // start with any essential values saved when calculating definitions
        this.mergeEssentialValuesSavedInDefinition();

        if (!doNotSave) {
            // merge in new state variables set in update
            for (let newValuesProcessed of newStateVariableValuesProcessed) {
                for (const componentIdxStr in newValuesProcessed) {
                    const component =
                        this.core._components[Number(componentIdxStr)];
                    if (!component) {
                        // The update deleted this component after writing to
                        // it — a composite recreating its replacements is the
                        // ordinary way that happens, and `<sort>` does it
                        // whenever it rebuilds rather than moving the
                        // replacements it has. Its saved entry has already been
                        // dropped by `DeletionEngine`, so there is nothing to
                        // merge; before this guard the missing `stateId` threw
                        // here, and because `performAction` catches, the throw
                        // silently took the rest of `performUpdate` with it —
                        // the remaining components' writes were never merged,
                        // and the save this call would have scheduled was not.
                        // What a reader saw of that: typing into a `<sort>`
                        // reorders it, the reorder corrects the input to
                        // whatever now sits in the position it is bound to, and
                        // that correction is on the far side of the throw. The
                        // input's saved state stayed at what they typed, so a
                        // reload showed them a different value from the one
                        // they had just been looking at.
                        continue;
                    }
                    const stateId = component.stateId;
                    // What the reader themselves changed, as opposed to what a
                    // definition computed: this is the set that is persisted
                    // (Doenet/DoenetML#1940).
                    this.core.readerTouchedStateIds.add(stateId);
                    for (let varName in newValuesProcessed[componentIdxStr]) {
                        this.core.essentialValueWriter.mergeIntoCumulative(
                            stateId,
                            varName,
                            newValuesProcessed[componentIdxStr][varName],
                        );
                    }
                }
            }
        }

        for (const [stateId, values] of unsavedWritesRecorded) {
            const writes = this.core.unsavedWrites.get(stateId);
            const remaining = writes?.filter((w) => w !== values) ?? [];
            if (remaining.length > 0) {
                this.core.unsavedWrites.set(stateId, remaining);
            } else {
                this.core.unsavedWrites.delete(stateId);
            }
        }

        if (recordComponentSubmissions.length > 0) {
            // Fire-and-forget: a submission save runs in parallel with the
            // rest of `performUpdate`; failures are logged but must not
            // block the caller.
            this.core
                .saveState(true, true)
                .catch(reportTimerError(TimerLabels.submissionSaveState));
        } else if (!doNotSave) {
            //Debounce the save to localstorage and then to DB with a throttle
            this.core.statePersistence.scheduleSave(1000);
        }

        // evaluate componentCreditAchieved so that will be fresh
        // and can detect changes when it is marked stale
        await this.core.document.stateValues.componentCreditAchieved;

        if (event) {
            this.core.requestRecordEvent(event);
        }

        return { writesDisagreed, cancelled: false };
    }

    /**
     * Merge `instruction.sourceDetails` into the per-component bag inside
     * `sourceInformation`. No-op when `sourceDetails` is absent or when the
     * instruction has no `componentIdx` (e.g. `recordItemSubmission`
     * entries from `Answer.js`/`Pretzel.js`, which would otherwise create
     * a `sourceInformation["undefined"]` sentinel bucket). Used to forward
     * upstream-action provenance ("which input triggered this change?")
     * through the update pipeline.
     */
    _recordSourceDetails(
        instruction: any,
        sourceInformation: Record<string, any>,
    ) {
        if (
            instruction.componentIdx == undefined ||
            !instruction.sourceDetails
        ) {
            return;
        }

        let componentSourceInformation =
            sourceInformation[instruction.componentIdx];
        if (!componentSourceInformation) {
            componentSourceInformation = sourceInformation[
                instruction.componentIdx
            ] = {};
        }

        Object.assign(componentSourceInformation, instruction.sourceDetails);
    }
}
