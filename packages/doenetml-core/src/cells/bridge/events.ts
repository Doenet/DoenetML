/**
 * The events the cells worker records for a host, as the JavaScript core
 * records them (`Core.performRecordEvent`): an xAPI-like statement per
 * thing a student did, sent through the host's `sendEvent`. The envelope and
 * each verb's `object` and `result` take the current core's shapes, so a host
 * reads both cores' events alike.
 */
import type { DastRoot } from "@doenet/parser";
import type { CellsBridge } from "./bridge";
import { dastNodes } from "./diagnostics";

/** One event as a host receives it: the current core's payload, `object`,
 * `result` and `context` JSON-encoded. */
export type CellsEvent = {
    activityId?: string;
    /** The source's content id, which the cells worker is not given: null. */
    cid: null;
    docId?: string;
    attemptNumber?: number;
    variantIndex: number;
    verb: string;
    object: string;
    result: string;
    context: string;
    /** ISO 8601 UTC. */
    timestamp: string;
    version: "0.2.0";
};

/** What an event says, before its envelope. */
export type EventBody = {
    verb: string;
    object: Record<string, unknown>;
    result: Record<string, unknown>;
    context?: Record<string, unknown>;
};

/** The envelope of an event, as the current core makes it. */
export function eventPayload(
    body: EventBody,
    attempt: { activityId?: string; docId?: string; attemptNumber?: number },
    variantIndex: number,
): CellsEvent {
    return {
        activityId: attempt.activityId,
        cid: null,
        docId: attempt.docId,
        attemptNumber: attempt.attemptNumber,
        variantIndex,
        verb: body.verb,
        object: JSON.stringify(body.object),
        result: JSON.stringify(body.result),
        context: JSON.stringify(body.context ?? {}),
        timestamp: new Date().toISOString(),
        version: "0.2.0",
    };
}

/** A renderer action that moves something, and the `interacted` event the
 * current core records for it: a point's `move`, its new coordinates. */
export function interactedEvent(action: {
    component: string;
    actionName: string;
    componentIdx: number;
    args?: Record<string, any>;
}): EventBody | null {
    if (action.component !== "point" || action.actionName !== "move") {
        return null;
    }
    const { x, y, z } = action.args ?? {};
    return {
        verb: "interacted",
        object: { componentIdx: action.componentIdx, componentType: "point" },
        result: z === undefined ? { x, y } : { x, y, z },
    };
}

/** A video's renderer action and the event the current core records for
 * it (`Video.js`): `played` as it starts, `watched` for a stretch played,
 * `paused`, `skipped` and `completed`, each with the video's `duration`
 * and, in `context`, where it starts or ends. Its other actions (ready, a
 * source changed, a time set) record none. */
export function videoEvent(action: {
    component: string;
    actionName: string;
    componentIdx: number;
    args?: Record<string, any>;
}): EventBody | null {
    if (action.component !== "video") return null;
    const { beginTime, endTime, duration, rate, rates } = action.args ?? {};
    const object = {
        componentIdx: action.componentIdx,
        componentType: "video",
        duration,
    };
    switch (action.actionName) {
        case "recordVideoStarted":
            return {
                verb: "played",
                object,
                result: {},
                context: { startingPoint: beginTime, rate },
            };
        case "recordVideoWatched":
            return {
                verb: "watched",
                object,
                result: {},
                context: {
                    startingPoint: beginTime,
                    endingPoint: endTime,
                    rates,
                },
            };
        case "recordVideoPaused":
            return {
                verb: "paused",
                object,
                result: {},
                context: { endingPoint: endTime },
            };
        case "recordVideoSkipped":
            return {
                verb: "skipped",
                object,
                result: {},
                context: { startingPoint: beginTime, endingPoint: endTime },
            };
        case "recordVideoCompleted":
            return { verb: "completed", object, result: {} };
        default:
            return null;
    }
}

/** The event the current core records for a renderer action, if any: a
 * point's `interacted`, a video's played, watched, paused, skipped or
 * completed. */
export function actionEvent(action: {
    component: string;
    actionName: string;
    componentIdx: number;
    args?: Record<string, any>;
}): EventBody | null {
    return interactedEvent(action) ?? videoEvent(action);
}

/** Each answer's `numSubmissions`, by component: what a tick is compared
 * against to tell which answers it submitted. */
export function submissionCounts(bridge: CellsBridge): Map<number, number> {
    const table = bridge.table;
    table.sync();
    const counts = new Map<number, number>();
    for (let c = 0; c < table.length; c++) {
        if (table.componentType(c) !== "answer") continue;
        const cell = table.cell(c, "numSubmissions");
        if (cell !== undefined) counts.set(c, table.value(cell));
    }
    return counts;
}

/**
 * The `submitted` event of each answer a tick submitted, its
 * `numSubmissions` higher than `before`'s: what it submitted, its credit and
 * its attempts, in the current core's shape (`Answer.js`'s `submitAnswer`).
 * Whatever submitted it, a button, a check work or `autoSubmit`.
 */
export function submittedEvents(
    bridge: CellsBridge,
    before: Map<number, number>,
    numbers: Map<number, number>,
): EventBody[] {
    const after = submissionCounts(bridge);
    const out: EventBody[] = [];
    for (const c of bridge.answers()) {
        const n = after.get(c);
        if (n === undefined || n <= (before.get(c) ?? 0)) continue;
        out.push(
            submittedEvent(bridge, c, numbers.get(bridge.table.node(c)), n),
        );
    }
    return out;
}

/**
 * The `answerNumber` of each `<answer>` written in `dast`, by its DAST node
 * (the cells core's ids, `dastNodes`), as the JavaScript core numbers them
 * (`numberAnswers`, on the document before it is expanded): 1, 2, … in the
 * source's order, not counting an answer inside another. So the answers a
 * `<repeat>` makes of one share its number, and an answer in a
 * `<conditionalContent>` case not taken keeps its own. An
 * `<answer extend>` is a copy there, with no number.
 */
export function answerNumbers(dast: DastRoot): Map<number, number> {
    const ids = new Map<unknown, number>();
    dastNodes(dast).forEach((n, id) => ids.set(n, id));
    const numbers = new Map<number, number>();
    const visit = (n: any) => {
        if (n?.type !== "element") return;
        if (String(n.name).toLowerCase() === "answer") {
            const copy = Object.keys(n.attributes ?? {}).some(
                (a) => a.toLowerCase() === "extend",
            );
            const id = ids.get(n);
            if (!copy && id !== undefined) numbers.set(id, numbers.size + 1);
            return;
        }
        for (const child of n.children ?? []) visit(child);
    };
    for (const child of dast.children) visit(child);
    return numbers;
}

function submittedEvent(
    bridge: CellsBridge,
    c: number,
    answerNumber: number | undefined,
    numSubmissions: number,
): EventBody {
    const { core, table } = bridge;
    const value = (prop: string) => {
        const cell = table.cell(c, prop);
        return cell === undefined ? NaN : table.value(cell);
    };
    const booleanInputs = [...core.answer_inputs(c)].some(
        (input) => table.componentType(input) === "booleanInput",
    );
    const response: unknown[] = [];
    const responseText: string[] = [];
    const componentTypes: string[] = [];
    for (const cell of core.answer_submitted(c)) {
        const v = table.value(cell);
        switch (core.cell_holds(cell)) {
            case "math": {
                const ast = core.expr_ast(cell);
                response.push(ast === "" ? "＿" : JSON.parse(ast));
                responseText.push(core.expr_text(cell));
                componentTypes.push("math");
                break;
            }
            case "text": {
                const text = Number.isNaN(v) ? "" : table.string(v);
                response.push(text);
                responseText.push(text);
                componentTypes.push("text");
                break;
            }
            default:
                if (booleanInputs) {
                    response.push(v === 1);
                    responseText.push(v === 1 ? "true" : "false");
                    componentTypes.push("boolean");
                } else {
                    response.push(v);
                    responseText.push(String(v));
                    componentTypes.push("number");
                }
        }
    }
    const finite = (x: number) => (Number.isFinite(x) ? x : null);
    return {
        verb: "submitted",
        object: {
            componentIdx: bridge._idByComponent.get(c) ?? -1,
            componentType: "answer",
            answerNumber,
            rootName: bridge.rootName(c),
        },
        result: {
            response,
            responseText,
            // The path of each response's source from the answer, null for
            // none, as the JavaScript core's `Answer.js` sends it.
            responseSources: [...core.answer_response_sources(c)].map(
                (s) => s || null,
            ),
            componentTypes,
            creditAchieved: bridge.credit(c),
            numSubmissions,
            maxNumAttempts: finite(value("maxNumAttempts")),
            numAttemptsLeft: finite(value("numAttemptsLeft")),
        },
    };
}
