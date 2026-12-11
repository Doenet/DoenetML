/**
 * The events the cells worker records for a host, as the JavaScript core
 * records them (`Core.performRecordEvent`): an xAPI-like statement per
 * thing a student did, sent through the host's `sendEvent`. The envelope and
 * each verb's `object` and `result` take the current core's shapes, so a host
 * reads both cores' events alike.
 */
import type { CellsBridge } from "./bridge";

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
): EventBody[] {
    const after = submissionCounts(bridge);
    const answers = [...after.keys()].sort((a, b) => a - b);
    const out: EventBody[] = [];
    for (const [i, c] of answers.entries()) {
        const n = after.get(c)!;
        if (n <= (before.get(c) ?? 0)) continue;
        out.push(submittedEvent(bridge, c, i + 1, n));
    }
    return out;
}

function submittedEvent(
    bridge: CellsBridge,
    c: number,
    answerNumber: number,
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
    const credit = bridge.credits().answerCredits[answerNumber - 1] ?? 0;
    return {
        verb: "submitted",
        object: {
            componentIdx: bridge._idByComponent.get(c) ?? -1,
            componentType: "answer",
            answerNumber,
            rootName: table.name(c),
        },
        result: {
            response,
            responseText,
            componentTypes,
            creditAchieved: credit,
            numSubmissions,
            maxNumAttempts: finite(value("maxNumAttempts")),
            numAttemptsLeft: finite(value("numAttemptsLeft")),
        },
    };
}
