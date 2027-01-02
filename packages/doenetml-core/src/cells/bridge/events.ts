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
import { readProperty } from "./properties";
import { matchingOrders, writtenPlace } from "./actions";
import { SCORED_BLOCKS } from "./bridge";

/** `SCORED_BLOCKS` as the source writes them, in lower case. */
const SCORED_BLOCK_TAGS = new Set(
    [...SCORED_BLOCKS].map((t) => t.toLowerCase()),
);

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

/** A matching's matches, each premise's responses in the order written
 * (a card sort's: each card's pile, none for the pool), as the current
 * core records them; none for any other component. */
export function matchesOf(
    bridge: CellsBridge,
    action: { componentIdx: number },
): number[][] | undefined {
    const t = bridge.table;
    t.sync();
    // A card sort's renderer names its actions as a matching's.
    const type = t.componentType(action.componentIdx);
    if (type !== "matching" && type !== "cardSort") {
        return undefined;
    }
    const cells = Array.from(
        bridge.core.prop_cells(action.componentIdx, "matchState"),
    );
    return cells.map((cell) => {
        const v = Number(t.value(cell));
        if (!Number.isInteger(v) || v <= 0) return [];
        if (type === "cardSort") return [v];
        // A premise's responses, a mask: bit `r - 1` for response `r`.
        const responses: number[] = [];
        for (let r = 1, m = v; m > 0; r++, m = Math.floor(m / 2)) {
            if (m % 2 === 1) responses.push(r);
        }
        return responses;
    });
}

/** The `interacted` event the current core records for a match changed
 * (`Matching.js`, `CardSort.js`): what the move names, in the places
 * written, and every premise's matches after it. None for a move that
 * changed nothing. */
export function matchEvent(
    bridge: CellsBridge,
    action: {
        component: string;
        actionName: string;
        componentIdx: number;
        args?: Record<string, any>;
    },
    before: number[][] | undefined,
): EventBody | null {
    const matches = matchesOf(bridge, action);
    if (!before || !matches) return null;
    if (JSON.stringify(before) === JSON.stringify(matches)) return null;
    const args = action.args ?? {};
    const { premises, responses } = matchingOrders(
        bridge.table,
        action.componentIdx,
    );
    const card = writtenPlace(premises, args.premiseSlot);
    const pileOf = (k: number | undefined) =>
        k === undefined ? undefined : (matches[k - 1]?.[0] ?? 0);
    const matched = args.matched !== false;
    const type = bridge.table.componentType(action.componentIdx);
    let result: Record<string, unknown>;
    if (action.actionName === "clearMatches") {
        result = { cleared: true };
    } else if (type === "cardSort") {
        result =
            action.actionName === "setMatchWith"
                ? {
                      card,
                      ontoCard: writtenPlace(premises, args.ontoPremiseSlot),
                      pile: pileOf(card),
                  }
                : { card, pile: pileOf(card), matched };
    } else {
        result = {
            premise: card,
            response: writtenPlace(responses, args.responseSlot),
            matched,
        };
    }
    return {
        verb: "interacted",
        object: {
            componentIdx: action.componentIdx,
            componentType: type,
        },
        result: { ...result, matches },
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

/** The renderer actions that enter an input's value, which the current
 * core records as `answered` (what was typed) or `selected` (what was
 * chosen), each with the prop the value is read from and, for a choice,
 * the prop its text is. */
export const INPUT_ENTRIES: Record<
    string,
    {
        verb: "answered" | "selected";
        prop: string;
        textProp?: string;
        /** A box, whose value is its expression (`boxValue`). */
        box?: true;
        /** A box whose value each keystroke writes: its entry is compared
         * with the value last entered, not the one before the action, and
         * recorded as the type the current core gives it. */
        entered?: { as: string };
    }
> = {
    "mathInput.updateValue": { verb: "answered", prop: "value" },
    "textInput.updateValue": { verb: "answered", prop: "value" },
    "codeEditor.updateValue": { verb: "answered", prop: "value" },
    // A matrix or a fraction input's box: the box, as the current core
    // records it (`mathComponentInputUpdateValue`); a number input records
    // nothing there.
    "_matrixComponentInput.updateValue": {
        verb: "answered",
        prop: "expr",
        box: true,
    },
    "_fractionInputComponent.updateValue": {
        verb: "answered",
        prop: "expr",
        box: true,
    },
    "booleanInput.updateBoolean": { verb: "selected", prop: "value" },
    "slider.changeValue": { verb: "selected", prop: "value" },
    // A pretzel problem's box, a text input there.
    "_pretzelResponse.updateValue": {
        verb: "answered",
        prop: "value",
        entered: { as: "textInput" },
    },
    "choiceInput.updateSelectedIndices": {
        verb: "selected",
        prop: "selectedIndices",
        textProp: "selectedValues",
    },
};

/**
 * The component type an action is on, as the table has it: a matrix or a
 * fraction input's box is rendered as a `mathInput`, so its action names
 * that, but the current core records the box.
 */
export function actionComponentType(
    bridge: CellsBridge,
    action: { component: string; componentIdx: number },
): string {
    const c = bridge._componentById.get(action.componentIdx);
    return c === undefined || c === null
        ? action.component
        : bridge.table.componentType(c);
}

/** A box's value, which no public property gives: its expression, as
 * text. */
export function boxValue(bridge: CellsBridge, componentIdx: number): unknown {
    const c = bridge._componentById.get(componentIdx);
    if (c === undefined || c === null) return undefined;
    return readProperty(bridge.core, bridge.table, c, "expr", {
        type: "math",
        isArray: false,
    });
}

/** The value an entry (`INPUT_ENTRIES`) leaves in a math input or a box,
 * as the current core records it: the math's tree (`expr_ast`, the blank
 * `＿` for none), or a pretzel box's text. Undefined for any other entry,
 * whose property is read as a renderer reads it. */
export function entryValue(
    bridge: CellsBridge,
    action: { component: string; actionName: string; componentIdx: number },
): unknown {
    const entry = inputEntry(bridge, action);
    const c = bridge._componentById.get(action.componentIdx);
    if (!entry || c === undefined || c === null) return undefined;
    // A math input's expression is its `expr` cell (ADR 0043), a box's
    // the prop it names.
    const cell =
        bridge.table.cell(c, "expr") ?? bridge.table.cell(c, entry.prop);
    if (
        entry.verb === "answered" &&
        cell !== undefined &&
        bridge.core.cell_holds(cell) === "math"
    ) {
        const ast = bridge.core.expr_ast(cell);
        return ast === "" ? "＿" : JSON.parse(ast);
    }
    // A box whose keystrokes write its text, which no public property
    // gives.
    const own = bridge.table.cell(c, entry.prop);
    if (entry.entered && own !== undefined) {
        const v = bridge.table.value(own);
        return Number.isNaN(v) ? "" : bridge.table.string(v);
    }
    return undefined;
}

/** The value last entered in each box whose value each keystroke writes
 * (`entered`), by its element, for each bridge. */
const ENTERED = new WeakMap<CellsBridge, Map<number, unknown>>();
function lastEntered(bridge: CellsBridge): Map<number, unknown> {
    let last = ENTERED.get(bridge);
    if (!last) ENTERED.set(bridge, (last = new Map()));
    return last;
}

/** The entry an action is (`INPUT_ENTRIES`), if any. */
export function inputEntry(
    bridge: CellsBridge,
    action: { component: string; actionName: string; componentIdx: number },
) {
    return INPUT_ENTRIES[
        `${actionComponentType(bridge, action)}.${action.actionName}`
    ];
}

/**
 * The `answered` or `selected` event of an input whose value an entry
 * changed (`INPUT_ENTRIES`), in the current core's shape
 * (`buildInputResponseEvent`): the input, the value it now holds and its
 * text, and the answer it is in, if any. Nothing when the value is as it
 * was: the current core records only a change.
 */
export function inputEvent(
    bridge: CellsBridge,
    action: { component: string; actionName: string; componentIdx: number },
    before: unknown,
    after: { value: unknown; text?: unknown },
): EventBody | null {
    const entry = inputEntry(bridge, action);
    if (!entry) return null;
    if (entry.entered) {
        const last = lastEntered(bridge);
        before = last.get(action.componentIdx) ?? "";
        last.set(action.componentIdx, after.value);
    }
    if (JSON.stringify(after.value) === JSON.stringify(before)) {
        return null;
    }
    const c = bridge._componentById.get(action.componentIdx);
    // A math's text, as its expression reads (`expr_text`).
    const exprCell =
        entry.verb === "answered" && c != null
            ? (bridge.table.cell(c, "expr") ?? bridge.table.cell(c, entry.prop))
            : undefined;
    const mathText =
        exprCell !== undefined && bridge.core.cell_holds(exprCell) === "math"
            ? bridge.core.expr_text(exprCell)
            : undefined;
    // A choice's text as it is shown (`x²`, where its submission's is
    // `x^2`), by its place.
    const text =
        mathText !== undefined
            ? mathText
            : entry.textProp && Array.isArray(after.value) && c != null
              ? after.value.map(
                    (place) =>
                        bridge.core.choice_shown_text(c, Number(place)) ?? "",
                )
              : after.text !== undefined
                ? after.text
                : Array.isArray(after.value)
                  ? after.value.map(String)
                  : String(after.value);
    const event: EventBody = {
        verb: entry.verb,
        object: {
            componentIdx: action.componentIdx,
            componentType:
                entry.entered?.as ??
                (c != null && bridge.core.takes_list(c)
                    ? // A math input that takes a list, as the current core
                      // names it.
                      "_mathListInput"
                    : actionComponentType(bridge, action)),
        },
        result: { response: after.value, responseText: text },
    };
    // The answer it is in, as the current core names it (its element);
    // it names none for a matrix's or a fraction input's box.
    if (entry.box) return event;
    const { table } = bridge;
    let at = bridge._componentById.get(action.componentIdx);
    while (at !== undefined && at !== null) {
        const parent = table.parent(at);
        if (parent === null) break;
        if (table.componentType(parent) === "answer") {
            const id = bridge._idByComponent.get(parent);
            if (id !== undefined) event.context = { answerAncestor: id };
            break;
        }
        at = parent;
    }
    return event;
}

/** The `experienced` event of a document shown, in the current core's
 * shape (`onDocumentFirstVisible`): the document, by its element. */
export function experiencedEvent(bridge: CellsBridge): EventBody | null {
    const id = bridge._idByComponent.get(bridge.table.root());
    if (id === undefined) return null;
    return {
        verb: "experienced",
        object: { componentIdx: id, componentType: "document" },
        result: {},
    };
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

/**
 * The `submitted` event of each submission since this was last asked, in
 * turn: what it submitted, its credit and its attempts, in the current
 * core's shape (`Answer.js`'s `submitAnswer`). Whatever submitted it, a
 * button, a check work or `autoSubmit`. An answer and its extends are one
 * answer, whose submissions are counted together: an event is of the one
 * pressed, and a check work's of each, not of each place it is shown.
 */
export function submittedEvents(
    bridge: CellsBridge,
    numbers: Map<number, number>,
): EventBody[] {
    const { table } = bridge;
    table.sync();
    const scored = new Set(bridge.scored());
    const told = bridge.core.take_submitters();
    const out: EventBody[] = [];
    for (let k = 0; k < told.length; k += 3) {
        const [c, number, left] = told.slice(k, k + 3);
        if (!scored.has(c)) {
            // A container's check work (a section's, the document's, which
            // counts its presses in no cell): its own event, before its
            // answers'.
            out.push(checkWorkEvent(bridge, c, number));
            continue;
        }
        // A submission the tick undid is none.
        const count = table.cell(c, "numSubmissions");
        if (count === undefined || !(number <= table.value(count))) continue;
        const answerNumber = numbers.get(table.node(c));
        const event =
            table.componentType(c) === "answer"
                ? submittedEvent(bridge, c, answerNumber, number, left)
                : blockSubmittedEvent(bridge, c, answerNumber, number);
        out.push({ ...event, context: submissionContext(bridge, c) });
    }
    return out;
}

/**
 * What a submission of `c` counts toward, as the current core tells a host
 * (`UpdateExecutor`), which records the response under it: the document's
 * scored item it is in (an aggregating section, else the answer), by its
 * place from 1, that item's credit, and the document's; one that is no part
 * of the score has only the document's. A check work's submissions are one
 * press, so each tells the credit once all are in.
 */
function submissionContext(
    bridge: CellsBridge,
    c: number,
): Record<string, unknown> {
    const [componentNumber, item] = bridge.core.scored_item(c);
    return {
        ...(item === undefined
            ? {}
            : {
                  componentNumber,
                  componentCreditAchieved: bridge.credit(item) || 0,
              }),
        docCreditAchieved: bridge.credit(bridge.table.root()),
    };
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
        const name = String(n.name).toLowerCase();
        if (name === "answer" || SCORED_BLOCK_TAGS.has(name)) {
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
    // What the submission left where it is the answer's own attempts that
    // it took: a later one of the same press leaves fewer.
    attemptsLeft: number,
): EventBody {
    const { core, table } = bridge;
    const value = (prop: string) => {
        const cell = table.cell(c, prop);
        return cell === undefined ? NaN : table.value(cell);
    };
    const responses: {
        response: unknown;
        text: string;
        componentType: string;
        source: string | null;
    }[] = JSON.parse(core.answer_submission_json(c));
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
            response: responses.map((r) => r.response),
            responseText: responses.map((r) => r.text),
            // The path of each response's source from the answer, null for
            // none, as the JavaScript core's `Answer.js` sends it.
            responseSources: responses.map((r) => r.source),
            componentTypes: responses.map((r) => r.componentType),
            creditAchieved: bridge.credit(c),
            numSubmissions,
            maxNumAttempts: finite(value("maxNumAttempts")),
            numAttemptsLeft: finite(
                Number.isNaN(attemptsLeft)
                    ? value("numAttemptsLeft")
                    : attemptsLeft,
            ),
        },
    };
}

/** The `submitted` event of a container's check work (a section's, the
 * document's), in the current core's shape (`submitAllAnswers`): the
 * credit it gives, its press, and the attempts it has left after it. */
function checkWorkEvent(
    bridge: CellsBridge,
    c: number,
    numSubmissions: number,
): EventBody {
    const { core, table } = bridge;
    const type = table.componentType(c);
    // A `<problem>` is a section to the core, and a `<subsection>` a
    // `<division type="subsection">` once the source is read.
    let tag = type === "section" ? core.written_tag(c) : undefined;
    if (tag === "division") tag = table.attrThrough(c, "type") ?? undefined;
    const value = (prop: string) => {
        const cell = table.cell(c, prop);
        return cell === undefined ? NaN : table.value(cell);
    };
    const finite = (x: number) => (Number.isFinite(x) ? x : null);
    return {
        verb: "submitted",
        object: {
            componentIdx: bridge._idByComponent.get(c) ?? -1,
            componentType: tag ?? type,
        },
        result: {
            creditAchieved: bridge.credit(c),
            numSubmissions,
            maxNumAttempts: finite(value("maxNumAttempts")),
            numAttemptsLeft: finite(value("numAttemptsLeft")),
        },
    };
}

/** A letter for the `n`th item shown, from 1: A, …, Z, AA, … */
function letterFor(n: number): string {
    let s = "";
    for (let k = n; k > 0; k = Math.floor((k - 1) / 26)) {
        s = String.fromCharCode(65 + ((k - 1) % 26)) + s;
    }
    return s;
}

/**
 * The `submitted` event of a component scored as one block (a
 * `<matching>`, a `<cardSort>`, a `<pretzel>`), in the current core's shape
 * (`submitScoredComponentResponses`): its submitted responses, for a
 * matching each premise's responses by their written numbers, a list, each
 * named by its text or else the letter it is shown with; a card sort's
 * as each card's pile number, described with the card's text; a
 * pretzel's as text. No response sources: the current core sends none for a block.
 */
function blockSubmittedEvent(
    bridge: CellsBridge,
    c: number,
    answerNumber: number | undefined,
    numSubmissions: number,
): EventBody {
    const { core, table } = bridge;
    const type = table.componentType(c);
    const value = (prop: string) => {
        const cell = table.cell(c, prop);
        return cell === undefined ? NaN : table.value(cell);
    };
    const cells = (prop: string) =>
        Array.from(core.prop_cells(c, prop) as Uint32Array);
    const one = (cell: number): unknown => {
        if (table.isMissing(cell)) return null;
        const v = table.value(cell);
        if (core.cell_holds(cell) === "text") {
            return Number.isNaN(v) ? "" : table.string(v);
        }
        return Number.isNaN(v) ? null : v;
    };
    let response = cells("submittedResponses").map(one);
    let responseText: string[];
    if (type === "matching") {
        // Each premise's responses by the places written, a list: the bits
        // of what its submit took (`submittedState`).
        const matched = cells("submittedState").map((cell) => {
            const mask = table.value(cell);
            const places: number[] = [];
            for (let k = 0; k < 53; k++) {
                if (Math.floor(mask / 2 ** k) % 2 === 1) places.push(k + 1);
            }
            return places;
        });
        response = matched;
        // Its responses as written, each one's text, and the order shown.
        const responses: number[] = [];
        const stack = [...table.children(c)].reverse();
        while (stack.length > 0) {
            const child = stack.pop()!;
            if (!("component" in child)) continue;
            const k = child.component;
            const kind = table.componentType(k);
            if (kind === "matchResponse" || kind === "response") {
                responses.push(k);
            } else stack.push(...[...table.children(k)].reverse());
        }
        // The letters go to the responses shown: a hidden one has none.
        const shown = (matchingOrders(table, c).responses ?? []).filter((r) => {
            const k = responses[r - 1];
            const hide = k === undefined ? undefined : table.cell(k, "hide");
            return hide === undefined || table.value(hide) !== 1;
        });
        responseText = matched.map((places) =>
            places
                .map((r) => {
                    const k = responses[r - 1];
                    const text =
                        k === undefined ? "" : core.component_text(k).trim();
                    return text || letterFor(shown.indexOf(r) + 1);
                })
                .join(", "),
        );
    } else if (type === "cardSort") {
        // Each card's pile, with the card's text, as the current core's
        // `describeResponse`.
        const cards: number[] = [];
        const stack = [...table.children(c)].reverse();
        while (stack.length > 0) {
            const child = stack.pop()!;
            if (!("component" in child)) continue;
            const k = child.component;
            if (table.componentType(k) === "card") {
                cards.push(k);
            } else stack.push(...[...table.children(k)].reverse());
        }
        responseText = response.map((pile, ind) => {
            const k = cards[ind];
            const text =
                k === undefined
                    ? ""
                    : core.component_text(k).replace(/\s+/g, " ").trim();
            return `${typeof pile === "number" && pile > 0 ? `pile ${pile}` : "no pile"}: ${text}`;
        });
    } else {
        responseText = response.map((r) => (r === null ? "＿" : String(r)));
    }
    const finite = (x: number) => (Number.isFinite(x) ? x : null);
    return {
        verb: "submitted",
        object: {
            componentIdx: bridge._idByComponent.get(c) ?? -1,
            componentType: type,
            answerNumber,
            rootName: bridge.rootName(c),
        },
        result: {
            response,
            responseText,
            componentTypes: response.map(() =>
                type === "matching"
                    ? "numberList"
                    : type === "cardSort"
                      ? "integer"
                      : "text",
            ),
            creditAchieved: bridge.credit(c),
            numSubmissions,
            maxNumAttempts: finite(value("maxNumAttempts")),
            numAttemptsLeft: finite(value("numAttemptsLeft")),
        },
    };
}
