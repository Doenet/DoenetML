/**
 * The cells core's `HeadlessCore` (`@doenet/utils`) as a thin adapter over
 * the core API (ADR 0120, migration steps 4 and 7): the cells core's only
 * `HeadlessCore`. The principle cases and the docs examples run the cells
 * core through it, beside the JavaScript core.
 *
 * Every call goes through one `DoenetDocument` that renders, for its flat
 * DAST, and computes every property too (the internal `prune: false`), so
 * every property is read. A renderer action becomes the
 * request or the verb it means; the translation is the adapter's, not the
 * API's, which has no renderer actions (ADR 0120, Decision 4).
 *
 * It grades: the API keeps credit as last submitted (Decision 5), so the
 * credit if submitted now is read from a second document loaded from the
 * state and submitted there. An answer that takes no submission there (just
 * submitted, out of attempts, disabled) keeps the credit the state says it
 * has. An answer's stable key is its path where that reaches it and nothing
 * else (`stableKey`). It has no `loadState` (a
 * saved state is restored when a core is created) and no `notUnique`.
 */
import { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import {
    cidFromText,
    type HeadlessAction,
    type HeadlessAnswer,
    type HeadlessComponent,
    type HeadlessCore,
    type HeadlessCoreFactory,
    type HeadlessCoreOptions,
    type HeadlessFlatDast,
    type HeadlessFlatDastElement,
    type HeadlessFlatDastError,
} from "@doenet/utils";
import {
    loadCore,
    type CreateDocumentOptions,
    type LoadCoreOptions,
} from "../../../doenetml-core/src/cells/core";
import { FATAL_PREFIX } from "../../../doenetml-core/src/cells/document";
import type {
    Update,
    DocumentAnswer,
    DoenetDocument,
    Drag,
    Flags,
    PropertyRequest,
    Snapshot,
    Tree,
} from "../../../doenetml-core/src/index";
import { flatDastTree } from "./flatDast";

export type CellsApiHeadlessCoreFactoryOptions = {
    /** The cells core's wasm (`cells_wasm_bg.wasm`); see `loadCore`. */
    wasm?: LoadCoreOptions["wasm"] | (() => Promise<LoadCoreOptions["wasm"]>);
};

/** The core API's name for a property the headless contract reads by the
 * JavaScript core's name. */
const HEADLESS_PROPERTY_NAMES: Record<string, string> = { xs: "coords" };

/** What `serializeState` writes into `coreInfo`, and creation reads back. */
type CellsCoreInfo = {
    variantIndex?: number;
    /** The document's clock, in ms, when the state was saved: the state has
     * when each running animation last stepped, by that clock. Only from a
     * core whose clock has been used (`advanceTime`). */
    time?: number;
};

/** The most times one `advanceTime` tells the document, past which it
 * rejects: an animation with a very small interval would otherwise hold it
 * for good. */
const MAX_STEPS_PER_ADVANCE = 10_000;

/** What a math input's editor holds (its LaTeX), or a text input's text,
 * typed and not entered, and, as JSON, the input's value after the last
 * keystroke (`value`) and before the first (`start`), and its edit after
 * the last (`edit`). */
type TypedLatex = { latex: string; value: string; start: string; edit: string };

/** The renderers' actions that move what a graph draws at an anchor. */
const ANCHOR_MOVES = new Set([
    "moveText",
    "moveLabel",
    "moveNumber",
    "moveMath",
    "moveInput",
    "moveButton",
    "moveImage",
]);

/** The types an answer's own inputs are. */
const INPUT_TYPE = /Input$/;

/** The viewer flags the API takes as flags; the host's cap on attempts
 * it takes as an attempt option. The others change nothing here. */
const API_FLAGS = [
    "showCorrectness",
    "showFeedback",
    "showHints",
    "solutionDisplayMode",
    "readOnly",
] as const;

/**
 * The cells core's `HeadlessCoreFactory` over the core API. Its
 * `dataFormatVersion` names the core's release, as the cells worker's
 * does: the core restores only a state a core of the same release saved.
 */
export async function createCellsApiHeadlessCoreFactory({
    wasm,
}: CellsApiHeadlessCoreFactoryOptions = {}): Promise<HeadlessCoreFactory> {
    const core = await loadCore({
        wasm: typeof wasm === "function" ? await wasm() : wasm,
    });
    const dataFormatVersion = `cells-${Core.release_id()}`;
    return {
        dataFormatVersion,
        async create(options) {
            // A copy of it too (`submittedNow`): an answer's path is the
            // view's, which a document that doesn't render hasn't got.
            const newDocument = () =>
                core.createDocument({
                    render: true,
                    prune: false,
                } as CreateDocumentOptions);
            const doc = newDocument();
            try {
                return await createCore(
                    doc,
                    options,
                    dataFormatVersion,
                    newDocument,
                );
            } catch (e) {
                doc.dispose();
                throw e;
            }
        },
    };
}

/** A call's failure as an error: its `failure`'s message. A fatal
 * result, a panic in the core, is a `RuntimeError` with the panic's
 * message, the trap a call into the wasm throws for one. */
function failed(result: Update): Error {
    const message =
        result.failure?.message ??
        ((result.diagnostics ?? []).map((d) => d.message).join("\n") ||
            "The call failed.");
    return message.startsWith(FATAL_PREFIX)
        ? new WebAssembly.RuntimeError(`unreachable: ${message}`)
        : Error(message);
}

async function createCore(
    doc: DoenetDocument,
    {
        doenetML,
        variantIndex = 1,
        flags = {},
        savedState,
        references,
        styleOverrides,
        localeData,
        seed,
    }: HeadlessCoreOptions,
    dataFormatVersion: string,
    newDocument: () => DoenetDocument,
): Promise<HeadlessCore> {
    const apiFlags: Flags = {};
    for (const name of API_FLAGS) {
        if (flags[name] !== undefined) {
            (apiFlags as Record<string, unknown>)[name] = flags[name];
        }
    }
    // The document's clock, in ms, which only `advanceTime` moves. The
    // document isn't told the time before then, so its state is what it would
    // be without a clock.
    let now = 0;
    // Whether the clock is in the state: it has moved, here or before.
    let clockUsed = false;
    // Whether the state was last changed by a submission: what a viewer's
    // report of the state says (`onSubmission`), so a state this core
    // writes says what the viewer's would. A core made from a saved state
    // has made no report, so its state says false, as the JavaScript
    // core's does.
    let onSubmission = false;
    let saved: Snapshot | undefined;
    if (savedState && isCellsReport(savedState)) {
        // A cells viewer's report (the cells worker's `stateReport`), as a
        // host stores it: the core API's saved state, with the attempt's
        // names beside it.
        saved = {
            data_format_version: savedState.data_format_version,
            coreKind: savedState.coreKind,
            release: savedState.release,
            variantIndex: savedState.variantIndex,
            state: savedState.state,
        } as Snapshot;
        variantIndex = savedState.variantIndex;
    } else if (savedState) {
        if (typeof savedState.coreState !== "string") {
            throw Error("The saved state has no `coreState` string.");
        }
        saved = JSON.parse(savedState.coreState) as Snapshot;
        const info = readCoreInfo(savedState.coreInfo);
        if (typeof info.variantIndex === "number") {
            variantIndex = info.variantIndex;
        }
        if (typeof info.time === "number") {
            now = info.time;
            clockUsed = true;
        }
    }
    // The host's cap on each answer's submissions, which the API takes
    // with the attempt as a whole number (#3675): `null` (the default) or
    // infinity is none, a number written as text is that number, a
    // fraction rounds down, and one below 0 allows none, as the
    // JavaScript core reads the flag.
    const flag: unknown = flags.maxNumAttempts;
    const cap =
        typeof flag === "string" && flag.trim() !== "" ? Number(flag) : flag;
    const attempt =
        typeof cap === "number" && !Number.isNaN(cap) && cap !== Infinity
            ? { maxNumAttempts: Math.max(0, Math.floor(cap)) }
            : undefined;
    // The reader's style overrides, drawn from the load on.
    if (styleOverrides) doc.setStyleOverrides?.(styleOverrides);
    const loaded = doc.load({
        source: doenetML,
        flags: apiFlags,
        variantIndex,
        ...(attempt ? { attempt } : {}),
        ...(localeData ? { locale: localeData } : {}),
        // The load's seed, when the caller fixes it (ADR 0120, A11); the
        // load draws one otherwise.
        ...(seed !== undefined ? { seed } : {}),
        // The references `showReference` will be asked about, compiled with
        // the document and apart from it.
        references: (references ?? []).map(({ ref, at }) => ({
            ref,
            ...(at !== undefined ? { at } : {}),
        })),
    });
    if (!loaded.ok) throw failed(loaded);
    // The seed and anchor salt the load used, for a copy of it (A11).
    const drawn = { seed: loaded.seed, anchorSalt: loaded.anchorSalt };
    if (saved) {
        // The host's cap is this session's flag, as the JavaScript core
        // reads it, not the one the state was saved under.
        const { maxNumAttempts: _, ...rest } = saved.attempt ?? {};
        saved.attempt = { ...rest, ...attempt };
        // A state is restored as the core saved it, or not at all.
        const restored = doc.restore(saved);
        if (!restored.ok) throw failed(restored);
        // A state saved by another clock (a viewer's) doesn't say what the
        // time was: go on from when its next animation step is due. That is
        // found only when every animation on has stepped or been told the
        // time: with one that hasn't, or with none on, the clock starts at 0,
        // and one that last stepped later than that waits for that time. The
        // API doesn't say when each last stepped.
        if (!clockUsed) now = restored.nextWakeAt ?? 0;
    }
    const cid = await cidFromText(doenetML);
    const attemptNumber =
        typeof savedState?.attemptNumber === "number"
            ? savedState.attemptNumber
            : 1;
    let terminated = false;
    /** The LaTeX each math input's editor holds, typed and not entered
     * (`updateRawValue`), which Enter enters as the editor holds it, and
     * the input's value when it was typed. */
    const typedLatex = new Map<number, TypedLatex>();
    /** Each component's type, by index, as a path or a children read named
     * it: the API names a component's type where it names the component,
     * and an action is on a component the caller found that way. */
    const types = new Map<number, string>();

    function live() {
        if (terminated) {
            throw Error("This headless core has been terminated.");
        }
    }

    function toComponent({
        component,
        componentType,
    }: {
        component: number;
        componentType: string;
    }): HeadlessComponent {
        types.set(component, componentType);
        return { componentIdx: component, componentType };
    }

    /** The credit each answer, and the document, would have if every
     * answer were submitted now: the API keeps credit as last submitted,
     * so it is read from a second document loaded from this one's state
     * and submitted there (ADR 0120, Decision 5), leaving this one as it
     * is. The second has no attempt limit of the host's: what an answer
     * would get is its credit, submitted or not. Nor is it read only,
     * whatever the host's flags say: it is submitted to be read, and no
     * reader sees it. `answers` is by this document's indices, without
     * those whose credit could not be read. */
    function submittedNow(): {
        answers: Map<number, number>;
        document: number;
    } {
        const copy = newDocument();
        try {
            const loaded = copy.load({
                source: doenetML,
                flags: { ...apiFlags, readOnly: false },
                variantIndex: doc.variant.index,
                // The same draws as the document it copies (A11).
                ...drawn,
            });
            if (!loaded.ok) throw failed(loaded);
            const state = doc.snapshot();
            if (state.attempt?.maxNumAttempts != null) {
                const { maxNumAttempts: _, ...rest } = state.attempt;
                state.attempt = rest;
            }
            const restored = copy.restore(state);
            if (!restored.ok) throw failed(restored);
            // Before the submission, which can show or make other answers.
            const inCopy = sameAnswers(doc.getAnswers(), copy.getAnswers());
            const submitted = copy.submit();
            if (!submitted.ok) throw failed(submitted);
            const credits = new Map(
                copy
                    .getAnswers()
                    .map(({ component, creditAchieved }) => [
                        component,
                        creditAchieved,
                    ]),
            );
            return {
                answers: new Map(
                    [...inCopy].flatMap(([own, other]) => {
                        const credit = credits.get(other);
                        return credit === undefined ? [] : [[own, credit]];
                    }),
                ),
                document: copy.getDocumentCredit().creditAchieved,
            };
        } finally {
            copy.dispose();
        }
    }

    /** An answer's stable key: its path from the root (`a`, `r[2].a`),
     * when that path reaches it and nothing else; else null. */
    function stableKey({
        component,
        path,
    }: {
        component: number;
        path?: string;
    }): string | null {
        if (path === undefined) return null;
        const resolved = doc.resolvePath(path);
        return resolved.status === "resolved" &&
            resolved.component.component === component
            ? path
            : null;
    }

    return {
        capabilities: {
            loadState: false,
            grading: true,
            showReference: true,
            clock: true,
            styleOverrides: true,
        },
        variantIndex: doc.variant.index,
        numVariants: doc.variant.count,
        variantNames: doc.getDocumentStructure()
            .allPossibleVariants as string[],

        async setStyleOverrides(overrides) {
            live();
            const result = doc.setStyleOverrides?.(overrides ?? null);
            if (result && !result.ok) throw failed(result);
        },

        async dispatchAction(action) {
            live();
            const type = types.get(action.componentIdx);
            if (type === undefined) {
                throw Error(
                    `No component with index ${action.componentIdx} was found by a path or as a child.`,
                );
            }
            const result = runAction(doc, type, action, typedLatex);
            if (result && !result.ok) {
                const error = failed(result);
                // A component with nothing to submit refuses the check-work
                // button's action: the headless contract's error for an
                // action a component does not have.
                if (
                    action.actionName === "submitAllAnswers" &&
                    !(error instanceof WebAssembly.RuntimeError)
                ) {
                    throw Error(
                        `A <${type}> has no action "submitAllAnswers". ${error.message}`,
                    );
                }
                throw error;
            }
            if (result?.snapshotChanged) {
                onSubmission = (result.answers ?? []).some(
                    (answer) => answer.submitted !== undefined,
                );
            }
            return {
                refusedChanges: (result?.refusedRequests ?? []).flatMap(
                    ({ component, property, reason }) =>
                        property !== undefined &&
                        (reason === "fixed" || reason === "fixLocation")
                            ? [
                                  {
                                      componentIdx: component,
                                      stateVariable: property,
                                      reason,
                                  },
                              ]
                            : [],
                ),
            };
        },

        async resolvePath(path) {
            live();
            const written = path.startsWith("$") ? path.slice(1) : path;
            if (
                !/^[A-Za-z_][\w-]*(\[\d+\])*(\.[A-Za-z_][\w-]*(\[\d+\])*)*$/.test(
                    written,
                )
            ) {
                throw Error(
                    `"${path}" is not a path of names joined by "." with literal indices.`,
                );
            }
            const resolved = doc.resolvePath(written);
            if (resolved.status !== "resolved") {
                return { status: resolved.status };
            }
            return {
                status: "resolved",
                component: toComponent(resolved.component),
            };
        },

        async getChildren(componentIdx) {
            live();
            const children = doc.getChildren(componentIdx);
            // A matrix input's children are its boxes, row by row, as the
            // JavaScript core gives them; the cells core holds them in a
            // `_matrixInputRow` a row.
            const boxes =
                types.get(componentIdx) === "matrixInput" ||
                children.some((c) => c.componentType === "_matrixInputRow")
                    ? children.flatMap((row) =>
                          row.componentType === "_matrixInputRow"
                              ? doc.getChildren(row.component)
                              : [row],
                      )
                    : children;
            return boxes.map(toComponent);
        },

        async readProperties(componentIdx, propertyNames) {
            live();
            // The headless contract reads a point's coordinates by the
            // JavaScript core's name, `xs`; the core API names them
            // `coords`.
            const names = propertyNames.map(
                (name) => HEADLESS_PROPERTY_NAMES[name] ?? name,
            );
            const read = doc.readProperties(componentIdx, names);
            for (const [i, name] of propertyNames.entries()) {
                if (names[i] !== name && names[i] in read) {
                    read[name] = read[names[i]];
                    if (!propertyNames.includes(names[i])) {
                        delete read[names[i]];
                    }
                }
            }
            return read;
        },

        async getFlatDast() {
            live();
            return toHeadlessFlatDast(doc.getTree());
        },

        async getAnswers() {
            live();
            const now = submittedNow();
            const elements = doc.getTree().elements;
            return doc.getAnswers().map((answer): HeadlessAnswer => {
                // A component's index is its element's id (ADR 0120).
                const element = elements[answer.component];
                const componentType =
                    types.get(answer.component) ??
                    (element?.kind === "component" ? element.type : "answer");
                types.set(answer.component, componentType);
                const credit = now.answers.get(answer.component);
                return {
                    componentIdx: answer.component,
                    componentType,
                    stableKey: stableKey(answer),
                    ...(answer.position ? { position: answer.position } : {}),
                    creditAchievedIfSubmit: credit ?? answer.creditAchieved,
                    ...(credit === undefined ? { error: CREDIT_NOT_READ } : {}),
                    stored: {
                        creditAchieved: answer.creditAchieved,
                        numSubmissions: answer.numSubmissions,
                    },
                    // The inputs that are its own children, in order: none
                    // for a part scored as a whole (a `<pretzel>`).
                    inputs:
                        componentType === "answer"
                            ? doc
                                  .getChildren(answer.component)
                                  .filter(({ componentType }) =>
                                      INPUT_TYPE.test(componentType),
                                  )
                                  .map(toComponent)
                            : [],
                };
            });
        },

        async getDocumentCredit() {
            live();
            return {
                creditAchievedIfSubmit: submittedNow().document,
                stored: {
                    creditAchieved: doc.getDocumentCredit().creditAchieved,
                },
            };
        },

        async showReference(ref, at) {
            live();
            const shown = doc.showReference(ref, at);
            return {
                flatDast: toHeadlessFlatDast(shown.tree),
                value: shown.value,
                diagnostics: shown.diagnostics as unknown as Awaited<
                    ReturnType<HeadlessCore["showReference"]>
                >["diagnostics"],
            };
        },

        async getDiagnostics() {
            live();
            return doc.getDiagnostics() as unknown as Awaited<
                ReturnType<HeadlessCore["getDiagnostics"]>
            >;
        },

        async serializeState() {
            live();
            const state = doc.snapshot();
            const coreInfo: CellsCoreInfo = {
                variantIndex: state.variantIndex,
                ...(clockUsed ? { time: now } : {}),
            };
            return {
                data_format_version: dataFormatVersion,
                cid,
                coreInfo: JSON.stringify(coreInfo),
                coreState: JSON.stringify(state),
                attemptNumber,
                onSubmission,
            };
        },

        async advanceTime(ms) {
            live();
            if (!Number.isFinite(ms) || ms < 0) {
                throw Error(
                    `The time that passes is a number of ms, at least 0, not ${ms}.`,
                );
            }
            const end = now + ms;
            clockUsed = true;
            // The time now first, from which an animation started since the
            // last call counts; then each time the document asks to be told,
            // so that an animation another's step starts counts from that step.
            for (let steps = 0; ; steps++) {
                const told = doc.setTime(now);
                if (!told.ok) throw failed(told);
                if (told.snapshotChanged) onSubmission = false;
                if (told.nextWakeAt === null || told.nextWakeAt > end) {
                    break;
                }
                if (steps === MAX_STEPS_PER_ADVANCE) {
                    throw Error(
                        `More than ${MAX_STEPS_PER_ADVANCE} animation steps are due in ${ms} ms.`,
                    );
                }
                now = Math.max(now, told.nextWakeAt);
            }
            now = end;
        },

        async terminate() {
            if (terminated) return;
            terminated = true;
            doc.dispose();
        },
    };
}

/**
 * What a renderer action means through the API, as the cells bridge's
 * table resolves it (`./cells/bridge/actions.ts`), for the
 * actions the cases and the headless consumers send: a request, a verb,
 * or nothing. Undefined is an action that changes nothing.
 */
function runAction(
    doc: DoenetDocument,
    type: string,
    { componentIdx: c, actionName, args = {} }: HeadlessAction,
    typedLatex: Map<number, TypedLatex>,
): Update | undefined {
    // A move of a reader's drag names the drag, and its last move ends it
    // (ADR 0120 A20): the request carries it.
    const drag = dragOf(args.drag);
    const request = (...changes: Omit<PropertyRequest, "component">[]) =>
        doc.request(
            changes.map((change) => ({ component: c, ...change })),
            drag && { drag },
        );
    /** The edit typed into input `c` entered: a request for `value` of
     * its `immediateValue`, when they differ (an edit made stale by a
     * change of `value` is `value` again). With nothing typed into it, the
     * `immediateValue` of a math input bound to a number reads null
     * (#3460): Enter leaves its value as it is. */
    const enter = () => {
        const { value, immediateValue } = doc.readProperties(c, [
            "value",
            "immediateValue",
        ]);
        return immediateValue == null || immediateValue === value
            ? undefined
            : request({ property: "value", value: immediateValue });
    };
    // A container's check-work button (`sectionWideCheckWork`: a
    // `<section>`, `<p>`, `<li>`, `<document>`, ...), which submits every
    // answer in it (#3675); the API refuses a component that has none.
    // The document's, with section-wide check work its button, and without
    // one every answer in it, as the JavaScript core's.
    if (actionName === "submitAllAnswers") {
        const result = doc.submit(c);
        return !result.ok && type === "document" ? doc.submit() : result;
    }
    // A drag of what a graph draws at an anchor (a text, a math, a number, a
    // label, an input, a button), by whichever name its renderer calls it:
    // a write of its anchor, which the core refuses where it has none.
    if (ANCHOR_MOVES.has(actionName)) {
        return request({ property: "anchor", value: [args.x, args.y] });
    }
    switch (`${type}.${actionName}`) {
        // Typing is a request for the edit, `immediateValue`; Enter or
        // leaving the input, one for `value`, of what was typed (#3277,
        // ADR 0120).
        case "textInput.updateImmediateValue": {
            const text = String(args.text);
            const start =
                typedLatex.get(c)?.start ??
                JSON.stringify(doc.readProperties(c, ["value"]).value);
            const result = request({ property: "immediateValue", value: text });
            if (result.ok) {
                const { value, immediateValue } = doc.readProperties(c, [
                    "value",
                    "immediateValue",
                ]);
                typedLatex.set(c, {
                    latex: text,
                    value: JSON.stringify(value),
                    start,
                    edit: JSON.stringify(immediateValue),
                });
            }
            return result;
        }
        // An edit equal to the value is entered where the keystrokes left
        // the value and the edit alone: it ends the following of a prefill
        // (INTERACTION-1.8), as a math input's.
        case "textInput.updateValue": {
            const typed = typedLatex.get(c);
            typedLatex.delete(c);
            const { value, immediateValue } = doc.readProperties(c, [
                "value",
                "immediateValue",
            ]);
            const equalEntry =
                typed !== undefined &&
                immediateValue != null &&
                immediateValue === value &&
                JSON.stringify(value) === typed.value &&
                JSON.stringify(immediateValue) === typed.edit &&
                typed.value === typed.start;
            return equalEntry
                ? request({ property: "value", value: immediateValue })
                : enter();
        }
        // Enter, or leaving the input: the LaTeX its editor holds is
        // entered, read as the input reads it from its editor (#3597), as
        // the cells bridge enters it; an edit made stale by a change of
        // `value` is `value` again. With text, the text is the value.
        // A matrix input's box (`_matrixComponentInput`), and a fraction
        // input's (`_fractionInputComponent`), is typed into as its
        // renderer types into it: its keystrokes and its Enter are the
        // core's actions on it, which no request reaches (its value is not
        // writable). So is a pretzel's box; and a subset of the reals, an
        // orbital diagram, a matching and a card sort take their renderer's
        // actions, as the viewer sends them.
        case "_pretzelResponse.updateImmediateValue":
        case "_pretzelResponse.updateValue":
        case "subsetOfRealsInput.addPoint":
        case "subsetOfRealsInput.deletePoint":
        case "subsetOfRealsInput.movePoint":
        case "subsetOfRealsInput.togglePoint":
        case "subsetOfRealsInput.toggleInterval":
        case "subsetOfRealsInput.clear":
        case "subsetOfRealsInput.setToR":
        case "orbitalDiagramInput.addRow":
        case "orbitalDiagramInput.removeRow":
        case "orbitalDiagramInput.addBox":
        case "orbitalDiagramInput.removeBox":
        case "orbitalDiagramInput.addUpArrow":
        case "orbitalDiagramInput.addDownArrow":
        case "orbitalDiagramInput.removeArrow":
        case "orbitalDiagramInput.updateRowText":
        case "matching.setMatch":
        case "matching.clearMatches":
        case "matching.submitAnswer":
        case "cardSort.setMatch":
        case "cardSort.setMatchWith":
        case "cardSort.clearMatches":
        case "cardSort.submitAnswer":
        case "_matrixComponentInput.updateRawValue":
        case "_matrixComponentInput.updateValue":
        case "_fractionInputComponent.updateRawValue":
        case "_fractionInputComponent.updateValue":
            return rendererAction(doc, { componentIdx: c, actionName, args });
        // A spreadsheet is typed into as its renderer types into it: its
        // `changes` are the core's `onChange` on it, which writes the
        // places a reader types at (ADR 0134); a place no cell fills has
        // no prop a request names.
        case "spreadsheet.onChange":
            return rendererAction(doc, { componentIdx: c, actionName, args });
        // A curve through points is dragged by one of its points or by a
        // control vector of one, as its renderer drags it: the bridge finds
        // what each writes.
        case "curve.moveThroughPoint":
        case "curve.moveControlVector":
            return rendererAction(doc, { componentIdx: c, actionName, args });
        // A click switches an equilibrium point, line or curve while it is
        // `switchable`, as the bridge reads it. One whose `stable` can't
        // change now (it is `fixed`, or a comparison) is asked for it
        // instead: that changes nothing too, and says what refused it.
        case "equilibriumPoint.switchPoint":
        case "equilibriumLine.switchLine":
        case "equilibriumCurve.switchCurve": {
            const element = doc.getTree().elements[c];
            const refused =
                element?.kind === "component" &&
                element.properties?.switchable === true &&
                !element.editableProperties?.some(
                    ({ property }) => property === "stable",
                );
            return refused
                ? request({
                      property: "stable",
                      value: !doc.readProperties(c, ["stable"]).stable,
                  })
                : rendererAction(doc, { componentIdx: c, actionName, args });
        }
        // A click, as a renderer sends it: what waits on it acts (#5903).
        case "equilibriumPoint.pointClicked":
        case "equilibriumLine.lineClicked":
        // A focus (#5903), as a renderer sends it: what waits on it acts.
        case "equilibriumPoint.pointFocused":
        case "equilibriumLine.lineFocused":
        case "equilibriumCurve.curveFocused":
        case "point.pointFocused":
        case "text.textFocused":
        case "number.numberFocused":
        case "math.mathFocused":
        case "label.labelFocused":
        case "image.imageFocused":
        case "line.lineFocused":
        case "lineSegment.lineSegmentFocused":
        case "ray.rayFocused":
        case "vector.vectorFocused":
        case "circle.circleFocused":
        case "polygon.polygonFocused":
        case "triangle.polygonFocused":
        case "rectangle.polygonFocused":
        case "regularPolygon.polygonFocused":
        case "polyline.polylineFocused":
        case "curve.curveFocused":
        // A click on or a focus of what a graph draws as a curve (#3346).
        case "function.curveClicked":
        case "function.curveFocused":
        case "piecewiseFunction.curveClicked":
        case "piecewiseFunction.curveFocused":
        case "derivative.curveClicked":
        case "derivative.curveFocused":
        case "clampFunction.curveClicked":
        case "clampFunction.curveFocused":
        case "wrapFunctionPeriodic.curveClicked":
        case "wrapFunctionPeriodic.curveFocused":
        case "parabola.curveClicked":
        case "parabola.curveFocused":
            return rendererAction(doc, { componentIdx: c, actionName, args });
        case "mathInput.updateValue": {
            if (args.text !== undefined) {
                return request({ property: "value", value: String(args.text) });
            }
            const typed = typedLatex.get(c);
            typedLatex.delete(c);
            if (typed === undefined) return enter();
            const { value, immediateValue } = doc.readProperties(c, [
                "value",
                "immediateValue",
            ]);
            // Stale: the value changed since the LaTeX was typed; the edit
            // did (replaced by an entry elsewhere); or the keystrokes
            // entered the edit already (content made as the reader types,
            // #4436), which Enter leaves as it is. An edit equal to a value
            // the keystrokes left alone is entered: it ends the following
            // of a prefill (INTERACTION-1.8).
            const stale =
                JSON.stringify(value) !== typed.value ||
                JSON.stringify(immediateValue) !== typed.edit ||
                (immediateValue != null &&
                    immediateValue === value &&
                    typed.value !== typed.start);
            return stale
                ? undefined
                : request({ property: "value", value: { latex: typed.latex } });
        }
        // A keystroke in the editor: the LaTeX it now holds, the input's
        // edit and not its value until it is entered (#3277), read with
        // the input's options; LaTeX that does not parse is the blank
        // (#3597), as the cells bridge reads it.
        case "mathInput.updateRawValue": {
            const latex = String(args.rawRendererValue ?? "");
            const start =
                typedLatex.get(c)?.start ??
                JSON.stringify(doc.readProperties(c, ["value"]).value);
            const result = request({
                property: "immediateValue",
                value: { latex },
            });
            if (result.ok) {
                const { value, immediateValue } = doc.readProperties(c, [
                    "value",
                    "immediateValue",
                ]);
                typedLatex.set(c, {
                    latex,
                    value: JSON.stringify(value),
                    start,
                    edit: JSON.stringify(immediateValue),
                });
            }
            return result;
        }
        case "booleanInput.updateBoolean":
            return request({ property: "value", value: Boolean(args.boolean) });
        // The core snaps and clamps (ADR 0003).
        case "slider.changeValue": {
            // A slider of texts takes a text (slider.items).
            const { value } = doc.readProperties(c, ["value"]);
            return request({
                property: "value",
                value:
                    typeof value === "string"
                        ? String(args.value)
                        : Number(args.value),
            });
        }
        case "numberInput.updateValue":
            return request({ property: "value", value: args.value ?? NaN });
        case "choiceInput.updateSelectedIndices":
            return request({
                property: "selectedIndices",
                value: (args.selectedIndices as unknown[]).map(Number),
            });
        // A code editor's typing is its edit, entered on Enter or blur, as
        // a text input's (#4435).
        case "codeEditor.updateImmediateValue":
            return request({
                property: "immediateValue",
                value: String(args.text ?? ""),
            });
        case "codeEditor.updateValue":
            return enter();
        case "matrixInput.updateNumRows":
            return request({
                property: "numRows",
                value: Number(args.numRows),
            });
        case "matrixInput.updateNumColumns":
            return request({
                property: "numColumns",
                value: Number(args.numColumns),
            });
        case "orbitalDiagramInput.selectRow":
            return request({
                property: "selectedRowIndex",
                value: Number(args.index),
            });
        case "orbitalDiagramInput.selectBox":
            return request({
                property: "selectedBoxIndex",
                value: Number(args.index),
            });
        // The rows in the places the blocks are shown in, then their
        // indents: each block keeps its indent through the first request,
        // and the second sets them.
        case "parsons.updateArrangement": {
            const { order, indents } = args;
            if (
                !Array.isArray(order) ||
                !Array.isArray(indents) ||
                order.length !== indents.length
            ) {
                return undefined;
            }
            const arranged = request({
                property: "solutionOrder",
                value: order.map(Number),
            });
            return arranged.ok
                ? request({
                      property: "solutionIndents",
                      value: indents.map(Number),
                  })
                : arranged;
        }
        case "graph.changeBoundingBox":
            return request(
                { property: "xMin", value: args.xMin },
                { property: "xMax", value: args.xMax },
                { property: "yMin", value: args.yMin },
                { property: "yMax", value: args.yMax },
            );
        // A division a reader opens and closes (ADR 0084, #4084): its own
        // open state (its `open`, which the core writes to it), which shows
        // while it is collapsible.
        case "section.revealSection":
        case "aside.revealSection":
        case "proof.revealSection":
            return request({ property: "open", value: true });
        case "section.closeSection":
        case "aside.closeSection":
        case "proof.closeSection":
            return request({ property: "open", value: false });
        // A paginator's page, which its controls' buttons ask it for.
        case "paginator.setPage":
            return request({ property: "currentPage", value: args.number });
        case "hint.toggle":
            return request({ property: "open", value: Boolean(args.open) });
        case "hint.revealHint":
            return request({ property: "open", value: true });
        case "hint.closeHint":
            return request({ property: "open", value: false });
        // A headless core is a host that lets every solution be viewed.
        case "solution.revealSolution":
        case "givenAnswer.revealSolution": {
            const asked = doc.revealSolution(c);
            return asked.questions?.some((r) => r.type === "solutionView")
                ? doc.grantSolutionView(c)
                : asked;
        }
        case "solution.closeSolution":
        case "givenAnswer.closeSolution":
            return request({ property: "open", value: false });
        case "answer.submitAnswer":
        case "pretzel.submitAnswer":
            return doc.submit(c);

        case "updateValue.updateValue":
        case "callAction.callAction":
        case "triggerSet.triggerActions":
        case "point.pointClicked":
        case "text.textClicked":
        case "number.numberClicked":
        case "label.labelClicked":
        case "image.imageClicked":
        // A click on a graph object (#3346): what waits on it acts.
        case "line.lineClicked":
        case "lineSegment.lineSegmentClicked":
        case "ray.rayClicked":
        case "vector.vectorClicked":
        case "circle.circleClicked":
        case "polygon.polygonClicked":
        case "triangle.polygonClicked":
        case "rectangle.polygonClicked":
        case "regularPolygon.polygonClicked":
        case "polyline.polylineClicked":
        case "curve.curveClicked":
            return doc.trigger(c);
        // A drag writes what was dragged, and nothing else: what the rest
        // of the shape does, and whether its drag flags let it move, is the
        // core's (#3369). A whole drag is a write of the whole prop, which
        // `draggable` governs; one part's, of that item, which the part's
        // flag governs.
        // `move` as the cells renderer names it, `movePoint` as the
        // JavaScript core's renderer and a headless `setValue` do, with a
        // `z` for a point of three dimensions.
        case "point.move":
        case "point.movePoint":
        case "equilibriumPoint.move":
            return request({
                property: "coords",
                value:
                    args.z === undefined
                        ? [args.x, args.y]
                        : [args.x, args.y, args.z],
            });
        case "line.moveLine":
        case "equilibriumLine.moveLine":
            return request({
                property: "points",
                value: [args.point1coords, args.point2coords],
            });
        case "lineSegment.moveLineSegment": {
            const ends = [args.point1coords, args.point2coords];
            const moved = ends.filter(Boolean).length;
            return moved === 2
                ? request({ property: "endpoints", value: ends })
                : request(
                      ...ends.flatMap((value, i) =>
                          value
                              ? [{ property: "endpoints", index: i + 1, value }]
                              : [],
                      ),
                  );
        }
        case "vector.moveVector": {
            const { tailcoords, headcoords } = args;
            return request(
                ...(tailcoords
                    ? [{ property: "tail", value: tailcoords }]
                    : []),
                ...(headcoords
                    ? [{ property: "head", value: headcoords }]
                    : []),
            );
        }
        case "ray.moveRay": {
            const { endpointcoords, throughcoords } = args;
            return request(
                ...(endpointcoords
                    ? [{ property: "endpoint", value: endpointcoords }]
                    : []),
                ...(throughcoords
                    ? [{ property: "through", value: throughcoords }]
                    : []),
            );
        }
        case "circle.moveCircle":
            return request({ property: "center", value: args.center });
        case "polygon.movePolygon":
        case "triangle.movePolygon":
        case "rectangle.movePolygon":
        case "regularPolygon.movePolygon":
        case "polyline.movePolyline":
        case "cobwebPolyline.movePolyline": {
            const moves = Object.entries(
                (args.pointCoords ?? {}) as Record<string, number[]>,
            );
            const n =
                (doc.readProperties(c, ["vertices"]).vertices as number[])
                    .length / 2;
            if (moves.length > 1 && moves.length === n) {
                const value: number[][] = [];
                for (const [i, at] of moves) value[Number(i)] = at;
                return request({ property: "vertices", value });
            }
            return request(
                ...moves.map(([i, value]) => ({
                    property: "vertices",
                    index: Number(i) + 1,
                    value,
                })),
            );
        }
    }
    // An action the adapter has no translation for: a renderer's that
    // the API has no request or verb for yet (a point's focus, a shape's
    // reflection, a box of a fraction or matrix input, a number line's).
    throw Error(
        `the cells bridge has no renderer action ${type}.${actionName} that the core API's adapter translates`,
    );
}

/** The API's tree as `HeadlessCore` has its flat DAST (`./flatDast`):
 * elements in an array by id, each element with its (empty)
 * `attributes`. */
function toHeadlessFlatDast(tree: Tree): HeadlessFlatDast {
    const { children, elements } = flatDastTree(tree);
    const list: HeadlessFlatDast["elements"] = [];
    for (const [id, element] of Object.entries(elements)) {
        list[Number(id)] =
            element.type === "element"
                ? ({
                      ...element,
                      attributes: {},
                  } as unknown as HeadlessFlatDastElement)
                : (element as unknown as HeadlessFlatDastError);
    }
    return {
        type: "root",
        children: children as HeadlessFlatDast["children"],
        elements: list,
    };
}

/**
 * Whether `saved` is a cells viewer's state report (the cells worker's
 * `stateReport`, as a host stores it): the core's state under `state`, with
 * its format, release and variant, where this core's own `serializeState`
 * writes `coreState` and `coreInfo`.
 */
export function isCellsReport(saved: unknown): saved is {
    data_format_version: string;
    coreKind: "cells";
    release: string;
    variantIndex: number;
    state: string;
} {
    if (typeof saved !== "object" || saved === null) return false;
    const s = saved as Record<string, unknown>;
    return (
        s.coreKind === "cells" &&
        typeof s.state === "string" &&
        typeof s.release === "string" &&
        typeof s.data_format_version === "string" &&
        Number.isInteger(s.variantIndex)
    );
}

/** What an answer says whose credit if submitted could not be read. */
const CREDIT_NOT_READ =
    "The credit this answer would have if submitted now could not be read: it isn't in the copy of the document submitted to read it. The credit given is the stored one, not recomputed.";

/**
 * Of two documents at one state, the component in `others` that each of
 * `answers` is, by component. Not by index: a document numbers what it makes
 * as it goes (a repeat that grew, a case shown), and one loaded at that state
 * numbers it all at once. By the path that reaches it; those left, which no
 * path reaches in one or the other, by where they are written, in order, when
 * both have as many from there. An answer with no pair is left out: another's
 * credit would be a wrong grade with nothing to tell it by. One can have
 * none, as the copy has no limit of attempts and isn't read only, and what a
 * document shows can hang on either.
 */
function sameAnswers(
    answers: DocumentAnswer[],
    others: DocumentAnswer[],
): Map<number, number> {
    const pairs = new Map<number, number>();
    const byPath = new Map(
        others.flatMap((other) =>
            other.path === undefined ? [] : [[other.path, other] as const],
        ),
    );
    const taken = new Set<DocumentAnswer>();
    const left: DocumentAnswer[] = [];
    for (const answer of answers) {
        const other =
            answer.path === undefined ? undefined : byPath.get(answer.path);
        if (other) {
            pairs.set(answer.component, other.component);
            taken.add(other);
        } else {
            left.push(answer);
        }
    }
    const byPlace = (list: DocumentAnswer[]) => {
        const places = new Map<string, number[]>();
        for (const { position, component } of list) {
            const place = JSON.stringify(position ?? null);
            const there = places.get(place);
            if (there) there.push(component);
            else places.set(place, [component]);
        }
        return places;
    };
    const theirs = byPlace(others.filter((other) => !taken.has(other)));
    for (const [place, own] of byPlace(left)) {
        const there = theirs.get(place);
        if (there?.length !== own.length) continue;
        own.forEach((component, i) => pairs.set(component, there[i]));
    }
    return pairs;
}

function readCoreInfo(coreInfo: unknown): CellsCoreInfo {
    if (typeof coreInfo !== "string") return {};
    try {
        const info = JSON.parse(coreInfo);
        return typeof info === "object" && info !== null ? info : {};
    } catch {
        return {};
    }
}

/** The drag an action's args name (`{ id, end? }`), or none. */
function dragOf(arg: unknown): Drag | undefined {
    if (typeof arg !== "object" || arg === null) return undefined;
    const { id, end } = arg as { id?: unknown; end?: unknown };
    if (typeof id !== "number" || !Number.isFinite(id)) return undefined;
    return end === true ? { id, end: true } : { id };
}

/** A renderer's action on `doc`, as the viewer sends it: the bridge's
 * translation of it (`RENDERER_ACTIONS`). A document made by the cells
 * core's API has one; none, and the action is refused. */
function rendererAction(
    doc: DoenetDocument,
    action: { componentIdx: number; actionName: string; args: object },
): Update {
    const run = (doc as { _rendererAction?: (a: typeof action) => Update })
        ._rendererAction;
    if (!run)
        throw Error(
            `this document takes no renderer action ${action.actionName}`,
        );
    return run.call(doc, action);
}
