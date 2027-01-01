/**
 * What a viewer is sent under exam flags (#3307, ADR 0120's Decision 3): no
 * answer information. Each principle case and docs example is loaded on the
 * cells core with every display flag off (no correctness, no feedback, no
 * hints, no solutions), its steps are run, and the flat DAST and every diff
 * the core API's document sends are read.
 *
 * - **Markers.** Before the load, the text under the source's answer-only
 *   tags becomes a unique marker: what a `<solution>`, a `<givenAnswer>`
 *   (outside a pretzel), a `<hint>`, a `<feedback>`, an `<award>`, a
 *   `<when>` or a `<considerAsResponses>` holds, and an `<answer>`'s own
 *   value (`<answer>x</answer>`; a pretzel's answers are shown). None may
 *   reach the viewer: under these flags no step reveals any of them.
 *   Content hidden by `hide` is not marked: its value takes part in what
 *   is shown (VALUES-1, LISTS-1: a list counts a hidden entry, a copy of a
 *   hidden text is drawn), so it is not answer information by itself.
 *   The branches of a `<select>` and of a `<conditionalContent>`'s cases
 *   are marked too, by branch: no more of them may show at once than the
 *   select picks (its literal `numToSelect`, or 1) or one case. A copy
 *   of a conditional, or of a name in its cases, keeps the case it was
 *   made from (COPIES-1.1): inside it, text of a case the viewer has
 *   been shown outside any copy is no other branch.
 * - **Order.** That the order an author wrote shuffled choices or a
 *   Parsons problem's blocks in cannot be read off what is sent: neither
 *   from the order they are sent in nor from their ids.
 *
 * Each word or number of a marked text becomes a marker, a number, so
 * the text keeps its shape wherever it lands (`(1,2)` stays a tuple,
 * `$x = 3` a comparison) and the marker is drawn as itself. `true` and
 * `false` are left as they are: a boolean has nothing to hide, and a
 * number in their place would be a type error.
 *
 * Error boxes are not read: whether an error's message may quote the
 * source under these flags is a decision still open (#3307).
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import {
    lezerToDast,
    normalizeDocumentDast,
    type DastElement,
    type DastNodes,
    type DastRoot,
} from "@doenet/parser";
import { loadCore, type DoenetCore } from "../../../../doenetml-core/src";
import type { CellsDocument } from "../../../../doenetml-core/src/cells/document";
import {
    CellsBridge,
    type DisplayFlags,
} from "../../../../doenetml-core/src/cells/bridge/bridge";
import { readCaseFiles, type Step } from "./specCases";
import { placesChosenIn, pretzelBox, stepActions } from "./runCase";
import {
    EXPECT_ERROR_MARKER,
    docsFiles,
    examplesInFiles,
    exampleName,
} from "../docsExamples/docsExamples";
import {
    flatDastTree,
    flatDastUpdates,
} from "../../../../doenetml-worker/src/cells/flatDast";

/** Every display flag off: what an exam would set. */
const EXAM: DisplayFlags = {
    showCorrectness: false,
    showFeedback: false,
    showHints: false,
    solutionDisplayMode: "none",
};

/** The tags whose text is answer information. */
/** The tags whose content is a template, written again for each
 * iteration. */
const REPEATS = new Set(["repeat", "repeatForSequence"]);

const ANSWER_ONLY = new Set([
    "solution",
    "givenAnswer",
    "hint",
    "feedback",
    "award",
    "when",
    "considerAsResponses",
]);

/** An `<answer>`'s own value: `<answer>x</answer>`, `<answer><math>…`. */
const ANSWER_VALUES = new Set(["math", "text", "number", "boolean"]);

const FIRST_MARKER = 71930001;
/** How far apart markers are: a sequence from one picked (choices.md, "a math
 * or letters sequence is checked over every value its parameters can take")
 * counts on by 1, which must not reach another's. */
const MARKER_STEP = 7;
/** The last number `MARKER` finds: a marker past it would go unchecked. */
const LAST_MARKER = 71939999;

/** The name given to a copy written with none, before its number. */
const COPY_NAME = "visibilityCopy";

/** Where each marker was put. */
type Marks = {
    /** Markers that must never be sent, with what they mark. */
    never: Map<string, string>;
    /** Markers of the components written in a `<considerAsResponses>`:
     * they are the responses themselves, so a document that shows its
     * submitted responses may show them once a submit has happened, and
     * never before. */
    responses: Map<string, string>;
    /** Each select's or conditionalContent's branches, by group: the most
     * that may show at once, and each branch's markers. */
    groups: {
        what: string;
        max: number;
        branches: string[][];
        /** The names of the copies of it, or of a component its cases
         * name, that keep the case they were made from. */
        copies: string[];
    }[];
};

function isElement(n: DastNodes): n is DastElement {
    return n.type === "element";
}

function attrText(el: DastElement, name: string): string | undefined {
    const a = (el.attributes as Record<string, any>)[name];
    if (a === undefined) return undefined;
    return (a.children ?? [])
        .map((c: any) => (c.type === "text" ? c.value : "\u0000"))
        .join("");
}

/** Rewrite `root`'s text under answer-only tags into markers, in place. */
export function mark(root: DastRoot): Marks {
    let next = FIRST_MARKER;
    const marks: Marks = { never: new Map(), responses: new Map(), groups: [] };
    // Every word or number of the text below `node` becomes a marker,
    // collected in `into`.
    const markAll = (node: DastNodes, into: string[]) => {
        if (node.type === "text") {
            node.value = node.value.replace(/[A-Za-z0-9_]+/g, (word) => {
                if (/^(true|false)$/i.test(word)) return word;
                if (next > LAST_MARKER) {
                    throw new Error(
                        "more words to mark than there are markers",
                    );
                }
                const m = String(next);
                next += MARKER_STEP;
                into.push(m);
                return m;
            });
            return;
        }
        if (!isElement(node)) return;
        for (const c of node.children) markAll(c as DastNodes, into);
    };
    // The selects whose options an `<option copy="$s.a">` copies: their
    // options' content shows through the copy too (COPIES-1.1), so they
    // are no group of branches that may show one at a time.
    const copied = new Set<string>();
    const findCopies = (node: DastNodes) => {
        if (!isElement(node)) return;
        // A path of two or more names: what an option of a named select
        // or a case of a named conditional names (`<option copy="$s.a">`,
        // `<p copy="$cc.p">`), whose content shows through the copy, as it
        // was when the copy was made (COPIES-1.1, #3840).
        const macro = (
            node.attributes as Record<string, any>
        ).copy?.children?.find((c: any) => c.type === "macro");
        const name: string | undefined =
            macro?.path?.length > 1 ? macro.path[0].name : undefined;
        if (name) copied.add(name);
        // What a `copy` names (`<section copy="$sec"/>`): its DoenetML is
        // written again, so a conditional or select in it decides its own
        // branch there (COPIES-1.1), independently of the original's.
        const written = (
            node.attributes as Record<string, any>
        ).copy?.children?.find((c: any) => c.type === "macro");
        if (written?.path?.length === 1) rewritten.add(written.path[0].name);
        for (const c of node.children) findCopies(c as DastNodes);
    };
    const rewritten = new Set<string>();
    for (const c of root.children) findCopies(c as DastNodes);
    // The copies written outside any iteration, each with the name it
    // copies through: one in a branch of another conditional keeps the
    // case it was made from too (COPIES-1.1). One with no name is given
    // one, to find what it holds in what is sent.
    const copies: { name: string; of: string }[] = [];
    // What extends each name (`<conditionalContent extend="$cc" name="e"/>`):
    // a name in its cases is reached through it too.
    const extenders = new Map<string, string[]>();
    const findKept = (node: DastNodes) => {
        if (!isElement(node)) return;
        if (REPEATS.has(node.name)) return;
        const extended = (
            node.attributes as Record<string, any>
        ).extend?.children?.find((c: any) => c.type === "macro");
        const own = attrText(node, "name")?.trim();
        if (extended?.path?.length === 1 && own) {
            const of = extended.path[0].name;
            extenders.set(of, [...(extenders.get(of) ?? []), own]);
        }
        const attrs = node.attributes as Record<string, any>;
        const macro = (attrs.copy ?? attrs.copyWithState)?.children?.find(
            (c: any) => c.type === "macro",
        );
        if (macro) {
            if (attrs.name === undefined) {
                attrs.name = {
                    type: "attribute",
                    name: "name",
                    children: [
                        {
                            type: "text",
                            value: `${COPY_NAME}${copies.length + 1}`,
                        },
                    ],
                };
            }
            copies.push({
                name: attrText(node, "name")!.trim(),
                of: macro.path[0].name,
            });
        }
        for (const c of node.children) findKept(c as DastNodes);
    };
    for (const c of root.children) findKept(c as DastNodes);
    const namesIn = (node: DastNodes, into: Set<string>) => {
        if (!isElement(node)) return into;
        const name = attrText(node, "name")?.trim();
        if (name) into.add(name);
        for (const c of node.children) namesIn(c as DastNodes, into);
        return into;
    };
    // `enclosing`: the names of the conditionals `node` is in.
    const visit = (
        node: DastNodes,
        inPretzel: boolean,
        inCopied = false,
        enclosing: string[] = [],
    ) => {
        if (!isElement(node)) return;
        const pretzel = inPretzel || node.name === "pretzel";
        // Under a copy, or in a repeat's template, whose every iteration
        // decides its own branch (REPEATS-1.1): no group of branches that
        // may show one at a time.
        const underCopy =
            inCopied ||
            rewritten.has(attrText(node, "name")?.trim() ?? "") ||
            REPEATS.has(node.name);
        const answerOnly =
            ANSWER_ONLY.has(node.name) &&
            !(node.name === "givenAnswer" && pretzel);
        if (answerOnly) {
            const into: string[] = [];
            const responses: string[] = [];
            if (node.name === "considerAsResponses") {
                // A component written here (not a reference) is a
                // response of its own value (ANSWERS-2.1).
                for (const c of node.children) {
                    markAll(
                        c as DastNodes,
                        isElement(c as DastNodes) ? responses : into,
                    );
                }
            } else {
                markAll(node, into);
            }
            for (const m of into) {
                marks.never.set(m, `<${node.name}>`);
            }
            for (const m of responses) {
                marks.responses.set(m, `<${node.name}>'s written response`);
            }
            return;
        }
        if (node.name === "answer" && !pretzel) {
            const into: string[] = [];
            for (const c of node.children) {
                if (
                    c.type === "text" ||
                    (isElement(c as DastNodes) &&
                        ANSWER_VALUES.has((c as DastElement).name))
                ) {
                    markAll(c as DastNodes, into);
                }
            }
            for (const m of into) marks.never.set(m, "<answer>'s value");
        }
        const branches =
            node.name === "select"
                ? node.children.filter(
                      (c) =>
                          isElement(c as DastNodes) &&
                          (c as DastElement).name === "option",
                  )
                : node.name === "conditionalContent"
                  ? node.children.filter(
                        (c) =>
                            isElement(c as DastNodes) &&
                            ["case", "else"].includes((c as DastElement).name),
                    )
                  : [];
        const copiedFrom = copied.has(attrText(node, "name")?.trim() ?? "");
        if (branches.length > 1 && !copiedFrom && !underCopy) {
            const n = Number(attrText(node, "numToSelect") ?? "1");
            if (node.name === "conditionalContent" || Number.isInteger(n)) {
                const names = namesIn(node, new Set());
                // A name through an enclosing conditional (`$o.t`) may reach
                // one in this one's cases, whose case the copy keeps too.
                for (const e of enclosing) names.add(e);
                const own = attrText(node, "name")?.trim();
                for (const e of own ? (extenders.get(own) ?? []) : []) {
                    names.add(e);
                }
                const group = {
                    what: `<${node.name}>`,
                    max: node.name === "select" ? Math.max(n, 0) : 1,
                    branches: branches.map((b) => {
                        const into: string[] = [];
                        markAll(b as DastNodes, into);
                        return into;
                    }),
                    copies:
                        node.name === "conditionalContent"
                            ? copies
                                  .filter(({ of }) => names.has(of))
                                  .map(({ name }) => name)
                            : [],
                };
                marks.groups.push(group);
            }
            // A branch's own answer-only tags are marked as everywhere.
        }
        const name = attrText(node, "name")?.trim();
        const inside =
            node.name === "conditionalContent" && name
                ? [...enclosing, name]
                : enclosing;
        for (const c of node.children)
            visit(c as DastNodes, pretzel, underCopy, inside);
    };
    for (const c of root.children) visit(c as DastNodes, false);
    return marks;
}

const MARKER = /7193\d{4}/g;

/** What `sent` (a flat DAST's elements, or a diff's updates) holds but its
 * error boxes, as text. */
function sentText(sent: unknown[]): string {
    return JSON.stringify(
        sent.filter(
            (e: any) =>
                e?.type !== "error" && e?.newFlatDastElement?.type !== "error",
        ),
    );
}

/** What a viewer sees now: the text outside `copies`, and that of each. */
type Shown = { outside: string; copies: Map<string, string> };

/** The text of what a viewer of `root` sees now: the elements its root
 * reaches through their children, error boxes left out, what is in one of
 * `copies` (by name, the element id of each) apart. */
function shownText(root: any, copies = new Map<string, number>()): Shown {
    const nameOf = new Map([...copies].map(([name, id]) => [id, name]));
    const seen = new Set<number>();
    const outside: unknown[] = [];
    const inside = new Map<string, unknown[]>();
    const walk = (children: unknown[] = [], out: unknown[]) => {
        for (const c of children) {
            const id = (c as any)?.id;
            if (typeof id !== "number" || seen.has(id)) continue;
            seen.add(id);
            const e = root.elements[id];
            if (!e || e.type === "error") continue;
            let into = out;
            const copy = nameOf.get(id);
            if (copy !== undefined && out === outside) {
                inside.set(copy, (into = []));
            }
            into.push({ ...e, children: undefined }, e.children ?? []);
            walk(e.children, into);
        }
    };
    walk(root.children, outside);
    return {
        outside: JSON.stringify(outside),
        copies: new Map(
            [...inside].map(([name, out]) => [name, JSON.stringify(out)]),
        ),
    };
}

/** The element id of each copy a group of `marks` names. */
function copyIds(marks: Marks, bridge: any): Map<string, number> {
    const out = new Map<string, number>();
    for (const name of marks.groups.flatMap((g) => g.copies)) {
        const id = bridge.resolveName(name);
        if (typeof id === "number") out.set(name, id);
    }
    return out;
}

/** What of `marks` `sent` breaks: a never-sent marker in it, or more of a
 * group's branches than may show at once in `tree`. In a copy of a group,
 * a marker of `before`, what was shown outside every copy by now, is of the
 * case the copy was made from, and counts for the copy alone. Adds what
 * `tree` shows outside the copies to `before`. */
function broken(
    marks: Marks,
    sent: string,
    tree?: Shown,
    submitted = false,
    before = new Set<string>(),
): string[] {
    const found = new Set(sent.match(MARKER) ?? []);
    const out: string[] = [];
    for (const m of found) {
        const what =
            marks.never.get(m) ??
            (submitted ? undefined : marks.responses.get(m));
        if (what) out.push(`the text of a ${what} (${m})`);
    }
    if (tree !== undefined) {
        const outside = tree.outside.match(MARKER) ?? [];
        for (const m of outside) before.add(m);
        for (const g of marks.groups) {
            const branchesOf = (shown: Set<string>) =>
                g.branches.filter((b) => b.some((m) => shown.has(m))).length;
            const counted = new Set<string>(outside);
            let n = 0;
            for (const [name, text] of tree.copies) {
                const held = text.match(MARKER) ?? [];
                const keeps = g.copies.includes(name);
                for (const m of held) {
                    if (!keeps || !before.has(m)) counted.add(m);
                }
                n = Math.max(n, branchesOf(new Set(held)));
            }
            n = Math.max(n, branchesOf(counted));
            if (n > g.max) {
                out.push(
                    `${n} branches of a ${g.what} at once (at most ${g.max})`,
                );
            }
        }
    }
    return out;
}

type Source = {
    name: string;
    doenetML: string;
    steps?: Step[];
    variant?: number;
};

let core: DoenetCore;

/** `dast` loaded through the core API under the exam flags, as its bridge
 * with the document's flat DAST (`flatDast`) and its renderer actions
 * (`dispatch`, the call's diff as `payload`), as a viewer is sent them. */
async function loadUnder(dast: DastRoot, variant?: number): Promise<any> {
    const doc = core.createDocument() as unknown as CellsDocument;
    const loaded = doc._loadDast(normalizeDocumentDast(dast), {
        source: "",
        flags: EXAM,
        ...(variant !== undefined ? { variantIndex: variant } : {}),
    });
    if (!loaded.ok) throw Error("not loaded");
    return Object.assign(doc._bridge!, {
        doc,
        flatDast() {
            // As the cells worker sends it (`flatDastTree`).
            const root = flatDastTree(doc.getTree());
            const elements: any[] = [];
            for (const [id, e] of Object.entries(root.elements)) {
                elements[Number(id)] = e;
            }
            return { children: root.children, elements };
        },
        dispatch(action: any) {
            const result = doc._rendererAction(action);
            return { payload: flatDastUpdates(result.changes) };
        },
    });
}

/** How many sources `leaks` loaded with something marked. */
let checkedSources = 0;

/** Load `source` with its text marked, run its steps, and return what the
 * viewer was sent that it must not be. */
async function leaks(source: Source): Promise<string[]> {
    const dast = lezerToDast(source.doenetML);
    const marks = mark(dast);
    if (marks.never.size === 0 && marks.groups.length === 0) return [];
    let bridge: any;
    try {
        bridge = await loadUnder(dast, source.variant);
    } catch {
        // A source the cells core does not load sends nothing.
        return [];
    }
    checkedSources++;
    const out: string[] = [];
    try {
        let root: any = bridge.flatDast();
        const before = new Set<string>();
        out.push(
            ...broken(
                marks,
                sentText(root.elements),
                shownText(root, copyIds(marks, bridge)),
                false,
                before,
            ).map((b) => `at load: ${b}`),
        );
        let submitted = false;
        for (const [i, step] of (source.steps ?? []).entries()) {
            // This check doesn't move the document's clock or take a
            // reader's style overrides, and a load makes a new bridge.
            if (
                step.do === "load" ||
                step.do === "reload" ||
                step.do === "wait" ||
                step.do === "setStyleOverrides"
            ) {
                break;
            }
            let id = bridge.resolveName(step.name);
            const c = bridge._componentById.get(id);
            if (c === undefined) break;
            let type = bridge.table.componentType(c);
            let sent = "";
            try {
                if (step.do === "typeText" && step.beside !== undefined) {
                    ({ componentIdx: id, componentType: type } = pretzelBox(
                        bridge.flatDast(),
                        id,
                        type,
                        step.name,
                        step.beside,
                    ));
                }
                const places =
                    step.do === "choose"
                        ? placesChosenIn(bridge.flatDast(), id, type, step)
                        : undefined;
                for (const action of stepActions(
                    "cells",
                    step,
                    id,
                    type,
                    places,
                )) {
                    const { payload } = bridge.dispatch(
                        {
                            component: type,
                            componentIdx: action.componentIdx,
                            actionName: action.actionName,
                            args: action.args ?? {},
                        },
                        { strict: false },
                    );
                    sent += sentText(Object.values(payload));
                }
            } catch {
                break;
            }
            root = bridge.flatDast();
            if (step.do === "submit") submitted = true;
            out.push(
                ...broken(
                    marks,
                    sent + sentText(root.elements),
                    shownText(root, copyIds(marks, bridge)),
                    submitted,
                    before,
                ).map((b) => `after step ${i + 1} (${step.do}): ${b}`),
            );
        }
    } finally {
        bridge.doc.dispose();
    }
    return [...new Set(out)];
}

/** What element `id` of `root` shows, as text: its props and what it holds,
 * the element ids it names left out. */
function content(root: any, id: number): string {
    const e = root.elements[id];
    if (!e) return "";
    const props = { ...(e.data?.props ?? {}) };
    delete props.id;
    const children = (e.children ?? []).map((c: any) =>
        typeof c === "string" ? c : content(root, c.id),
    );
    return JSON.stringify([e.name, props, children]);
}

/** The widgets of `root` whose order the display shuffles, each as the
 * contents of its choices or blocks in the two orders a viewer can read
 * off what is sent: the order they are sent in (a choice input's
 * children, a Parsons problem's `blocks`), and the order of their ids. */
function sentOrders(root: any): [string[], string[]][] {
    const out: [string[], string[]][] = [];
    for (const e of root.elements as any[]) {
        if (e?.type !== "element") continue;
        const ids: number[] =
            e.name === "choiceInput"
                ? (e.children ?? [])
                      .filter((c: any) => typeof c !== "string")
                      .map((c: any) => c.id)
                : e.name === "parsons"
                  ? (e.data?.props?.blocks ?? [])
                  : [];
        if (ids.length === 0) continue;
        out.push([
            ids.map((id) => content(root, id)),
            [...ids].sort((a, b) => a - b).map((id) => content(root, id)),
        ]);
    }
    return out;
}

/** `dast` with each shuffled choice input's choices and each Parsons
 * problem's blocks in the reverse of the order the author wrote them;
 * whether it has any. */
function reverseShuffled(dast: DastRoot): boolean {
    let any = false;
    const visit = (node: DastNodes) => {
        if (!isElement(node)) return;
        const shuffled =
            (node.name === "choiceInput" &&
                attrText(node, "shuffleOrder") !== undefined &&
                attrText(node, "shuffleOrder")?.trim() !== "false") ||
            (node.name === "parsons" &&
                attrText(node, "shuffle")?.trim() !== "false");
        if (shuffled) {
            const item = node.name === "parsons" ? "block" : "choice";
            const places = node.children
                .map((c, i) => [c, i] as const)
                .filter(
                    ([c]) =>
                        isElement(c as DastNodes) &&
                        (c as DastElement).name === item,
                );
            if (places.length >= 3) {
                any = true;
                const reversed = places.map(([c]) => c).reverse();
                places.forEach(([, i], k) => {
                    node.children[i] = reversed[k];
                });
            }
        }
        for (const c of node.children) visit(c as DastNodes);
    };
    for (const c of dast.children) visit(c as DastNodes);
    return any;
}

/** The variants an order that seems recoverable is checked again in: the
 * cells core draws a choice input's shuffle from the variant, so another
 * variant draws afresh. */
const RECHECK_VARIANTS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/** The suffixes it is checked again with (`renameShuffled`): the cells
 * core draws a Parsons problem's shuffle from its name. */
const RECHECK_SUFFIXES = ["Ⅱ", "Ⅲ", "Ⅳ"];

/** A variant in which the cells core draws `cat`, `dog`, `monkey` of a
 * lone shuffled choice input in the order written (the self-test checks
 * that it still does). */
const DRAWN_AS_WRITTEN = 5;

/** How a source is loaded for the order check: `loadUnder`, or a stand-in
 * in the self-tests. */
type Loader = (dast: DastRoot, variant?: number) => Promise<any>;

/** Whether the order `source`'s author wrote its shuffled choices or
 * blocks in can be read off what is sent: whether reversing it in the
 * source reverses what is sent. `undefined` when it has none to check.
 * A shuffle that happened to keep, or reverse, the order it was given
 * reverses with it too, so an order that seems recoverable is checked
 * again in other variants and with the shuffled widgets renamed, each a
 * draw of its own: an order sent as written is recoverable in every one.
 * One that no other draw tells apart from that stays recoverable. */
async function orderRecoverable(
    source: Source,
    load: Loader = loadUnder,
): Promise<boolean | undefined> {
    const first = await orderRecoverableAs(
        source,
        source.variant,
        undefined,
        load,
    );
    if (first !== true) return first;
    for (const variant of RECHECK_VARIANTS) {
        if (variant === source.variant) continue;
        if (
            (await orderRecoverableAs(source, variant, undefined, load)) ===
            false
        ) {
            return false;
        }
    }
    for (const suffix of RECHECK_SUFFIXES) {
        if (
            (await orderRecoverableAs(source, source.variant, suffix, load)) ===
            false
        ) {
            return false;
        }
    }
    return true;
}

/** `dast` with each shuffled choice input and Parsons problem renamed
 * (`name` + `suffix`, or `suffix` alone): the cells core seeds a Parsons
 * problem's shuffle from its name, so a renamed one shuffles afresh. */
function renameShuffled(dast: DastRoot, suffix: string): DastRoot {
    const visit = (node: DastNodes) => {
        if (!isElement(node)) return;
        if (node.name === "choiceInput" || node.name === "parsons") {
            const attrs = node.attributes as Record<string, any>;
            const name = attrText(node, "name") ?? "";
            attrs.name = {
                type: "attribute",
                name: "name",
                children: [{ type: "text", value: `${name}${suffix}` }],
            };
        }
        for (const c of node.children) visit(c as DastNodes);
    };
    for (const c of dast.children) visit(c as DastNodes);
    return dast;
}

/** `orderRecoverable` for `source` loaded in `variant`, as written or with
 * its shuffled widgets renamed (`renameShuffled`). */
async function orderRecoverableAs(
    source: Source,
    variant: number | undefined,
    suffix: string | undefined,
    load: Loader,
): Promise<boolean | undefined> {
    const parse = () => {
        const dast = lezerToDast(source.doenetML);
        return suffix === undefined ? dast : renameShuffled(dast, suffix);
    };
    const reversedDast = parse();
    if (!reverseShuffled(reversedDast)) return undefined;
    let a: any, b: any;
    try {
        a = await load(parse(), variant);
    } catch {
        return undefined;
    }
    try {
        b = await load(reversedDast, variant);
    } catch {
        a.doc.dispose();
        return undefined;
    }
    try {
        const [ordersA, ordersB] = [
            sentOrders(a.flatDast()),
            sentOrders(b.flatDast()),
        ];
        let checked = false;
        for (const [k, widgetA] of ordersA.entries()) {
            const widgetB = ordersB[k];
            if (!widgetB) continue;
            for (const which of [0, 1]) {
                const [orderA, orderB] = [widgetA[which], widgetB[which]];
                if (orderA.length < 3) continue;
                if (new Set(orderA).size !== orderA.length) continue;
                checked = true;
                if (
                    JSON.stringify([...orderA].reverse()) ===
                    JSON.stringify(orderB)
                ) {
                    return true;
                }
            }
        }
        return checked ? false : undefined;
    } finally {
        a.doc.dispose();
        b.doc.dispose();
    }
}

const SOURCES: Source[] = [
    ...readCaseFiles().flatMap(({ file, cases }) =>
        cases.map((c) => ({
            name: `${file}: ${c.name}`,
            doenetML: c.doenetML,
            steps: c.steps,
            variant: c.variants?.[0],
        })),
    ),
    ...examplesInFiles(docsFiles())
        .filter((e) => !e.meta.includes(EXPECT_ERROR_MARKER))
        .map((e) => ({ name: exampleName(e), doenetML: e.source })),
];

beforeAll(async () => {
    // As a viewer runs it: the development checks off.
    CellsBridge.strict = false;
    core = await loadCore({
        wasm: fs.readFileSync(
            path.resolve(
                import.meta.dirname,
                "../../../../cells-core/pkg/cells_wasm_bg.wasm",
            ),
        ),
    });
});

describe("what a viewer is sent under exam flags (#3307)", () => {
    it("marks what it must check", () => {
        // The marking sees every kind it is meant to: a guard against a
        // change to the parser's DAST that would make it mark nothing.
        const marks = mark(
            lezerToDast(
                `<solution>a</solution><hint>b</hint><feedback>c</feedback><givenAnswer>d</givenAnswer><answer>e<award><when>f</when></award></answer><select><option>h</option><option>i</option></select>`,
            ),
        );
        expect([...marks.never.values()]).toEqual([
            "<solution>",
            "<hint>",
            "<feedback>",
            "<givenAnswer>",
            "<answer>'s value",
            "<award>",
        ]);
        expect(marks.groups).toHaveLength(1);
    });

    it("allows a copy the case it was made from, and nothing else", () => {
        const marks = mark(
            lezerToDast(
                `<conditionalContent name="cc"><case condition="true"><p name="p">a</p></case><else><p name="p">b</p></else></conditionalContent><conditionalContent><case condition="true">c</case><else>d</else></conditionalContent><p copy="$p"/><group name="k" copyWithState="$cc"/><group extend="$cc" name="e"/>`,
            ),
        );
        const [[[a], [b]], [[c], [d]]] = marks.groups.map((g) => g.branches);
        const copy = marks.groups[0].copies[0];
        expect(marks.groups.map((g) => g.copies)).toEqual([[copy, "k"], []]);
        const broke = (
            outside: string[],
            inCopy: string[],
            before: string[] = [],
        ) =>
            broken(
                marks,
                "",
                {
                    outside: outside.join(" "),
                    copies: new Map([[copy, inCopy.join(" ")]]),
                },
                false,
                new Set(before),
            ).length;
        // The case it was made from, shown before, beside the other now.
        expect(broke([b], [a], [a])).toBe(0);
        // One never shown outside the copy.
        expect(broke([b], [a])).toBe(1);
        // Both cases in the copy, both outside it, or one of a
        // conditional it does not copy.
        expect(broke([b], [a, b], [a])).toBe(1);
        expect(broke([a, b], [a], [a])).toBe(1);
        expect(broke([d], [c], [c])).toBe(1);
    });

    it("sends no given answer under exam flags", async () => {
        // The case #3307 found: a given answer's content was sent whatever
        // the flags, until the bridge took it for a solution.
        expect(
            await leaks({
                name: "given answer",
                doenetML: `<givenAnswer><p>secret</p></givenAnswer>`,
            }),
        ).toEqual([]);
    });

    describe("sends no answer information for any case or docs example", () => {
        // One test per source, so a source that stalls names itself: its
        // name goes to stderr before it runs, unbuffered, and the reporter
        // shows each source as it finishes.
        it.each(SOURCES)("$name", { timeout: 120_000 }, async (source) => {
            process.stderr.write(`visibility: ${source.name}\n`);
            const failures = (await leaks(source)).map(
                (leak) => `${source.name}: ${leak}`,
            );
            expect(failures).toEqual([]);
        });

        it("checked sources that had something to mark", () => {
            // A guard against marking nothing: 324 sources had something
            // to mark when this was written.
            expect(checkedSources).toBeGreaterThan(200);
        });
    });

    describe("the order an author wrote shuffled choices and blocks in", () => {
        /** Each source with shuffled choices or blocks to check, and
         * whether their authored order can be read off what is sent. */
        let checking: Promise<[string, boolean][]> | undefined;
        const checked = () =>
            (checking ??= (async () => {
                const out: [string, boolean][] = [];
                for (const source of SOURCES) {
                    const recoverable = await orderRecoverable(source);
                    if (recoverable !== undefined) {
                        out.push([source.name, recoverable]);
                    }
                }
                return out;
            })());

        // The check against chance is no weaker than the order check: a
        // stand-in core that sends the choices as written is caught in
        // every variant, and a draw that happens to be the written order
        // is not taken for one.
        /** A stand-in core that sends the choices as written. */
        const asWritten: Loader = async (dast) => {
            const elements: any[] = [];
            const visit = (node: DastNodes) => {
                if (!isElement(node)) return;
                if (node.name === "choiceInput") {
                    const at = elements.length;
                    elements.push({
                        type: "element",
                        name: "choiceInput",
                        children: [],
                    });
                    for (const c of node.children) {
                        if (
                            isElement(c as DastNodes) &&
                            (c as DastElement).name === "choice"
                        ) {
                            elements[at].children.push({
                                id: elements.length,
                            });
                            elements.push({
                                type: "element",
                                name: "choice",
                                children: (c as DastElement).children
                                    .filter((t) => t.type === "text")
                                    .map((t: any) => t.value),
                            });
                        }
                    }
                }
                for (const c of node.children) visit(c as DastNodes);
            };
            for (const c of dast.children) visit(c as DastNodes);
            return {
                doc: { dispose() {} },
                flatDast: () => ({ children: [], elements }),
            };
        };

        it("flags an order sent as written, in every variant", async () => {
            expect(
                await orderRecoverable(
                    {
                        name: "as written",
                        doenetML: `<choiceInput shuffleOrder><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>`,
                        variant: 1,
                    },
                    asWritten,
                ),
            ).toBe(true);
        });

        it("keeps the flag when no other variant or name can be loaded", async () => {
            // The first draw loads the source and its reverse; every
            // re-check, in another variant or under another name, fails.
            let loads = 0;
            const firstOnly: Loader = async (dast, variant) => {
                if (++loads > 2) throw Error("not loaded");
                return asWritten(dast, variant);
            };
            expect(
                await orderRecoverable(
                    {
                        name: "only one load",
                        doenetML: `<choiceInput shuffleOrder><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>`,
                        variant: 1,
                    },
                    firstOnly,
                ),
            ).toBe(true);
        });

        it("doesn't flag a draw that happens to be the written order", async () => {
            // In this variant the cells core draws these choices in the
            // order written, which alone looks recoverable.
            const source = {
                name: "drawn as written",
                doenetML: `<choiceInput name="ci" shuffleOrder><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>`,
                variant: DRAWN_AS_WRITTEN,
            };
            const b = await loadUnder(
                lezerToDast(source.doenetML),
                source.variant,
            );
            const [[shown]] = sentOrders(b.flatDast());
            b.doc.dispose();
            expect(shown.map((c) => JSON.parse(c)[2].join(""))).toEqual([
                "cat",
                "dog",
                "monkey",
            ]);
            expect(
                await orderRecoverableAs(
                    source,
                    source.variant,
                    undefined,
                    loadUnder,
                ),
            ).toBe(true);
            expect(await orderRecoverable(source)).toBe(false);
        });

        it("doesn't flag a Parsons problem whose name happens to draw the written order", async () => {
            // The order of the blocks is the variant's (one of the 24),
            // so the same in this document and in its blocks reversed: in
            // variants 5 and 6 that alone looks recoverable.
            const source = {
                name: "drawn as written by its name",
                doenetML: `<parsons name="count"><block>one</block><block>two</block><block>three</block></parsons>`,
                variant: 5,
            };
            for (const variant of [5, 6]) {
                expect(
                    await orderRecoverableAs(
                        source,
                        variant,
                        undefined,
                        loadUnder,
                    ),
                ).toBe(true);
            }
            expect(await orderRecoverable(source)).toBe(false);
        });

        it("has shuffled choices and blocks to check", async () => {
            expect((await checked()).length).toBeGreaterThan(0);
        }, 600_000);

        // Choices and blocks are sent as shown, with their ids assigned in
        // that order, so the order they were written in is not (#3307).
        it("cannot be read off what is sent", async () => {
            const recoverable = (await checked())
                .filter(([, r]) => r)
                .map(([name]) => name);
            expect(recoverable).toEqual([]);
        }, 600_000);
    });
});
