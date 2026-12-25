/**
 * `CellsSession`: a move that a newer one of the same kind superseded while
 * it waited is answered with no updates, and any other action runs (ADR
 * 0020); recovery from a trap in the core, for the session and for those
 * sharing its instance; and the debug dump.
 */
import { beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import {
    initCellsCore,
    takeCellsPanicMessage,
} from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { DOCUMENT_BUILD_ERROR_NAME } from "../src/documentBuildError";
import { CellsSession } from "../src/cells/session";
import { loadCore } from "../../doenetml-core/src";

/** Panic in the core, in a method that holds it mutably borrowed, as a bug
 * in a tick would: `Core.panic_for_test`, which only the test build has
 * (test-trap, ADR 0114, proposed in #3117), so the shipped binding's types lack it. */
function trap(core: object, message: string) {
    (core as { panic_for_test(message: string): void }).panic_for_test(message);
}

beforeAll(async () => {
    await initCellsCore(
        fs.readFileSync(
            path.resolve(
                __dirname,
                // The test build, with `Core.panic_for_test` (test-trap).
                "../../cells-core/pkg-test/cells_wasm_bg.wasm",
            ),
        ),
    );
});

async function open(source: string) {
    const session = new CellsSession();
    session.setSource(normalizeDocumentDast(lezerToDast(source)), source);
    const root = await session.load();
    const id = (name: string, i = 0) =>
        (root.elements as any[]).filter((e) => e?.name === name)[i].data.id;
    return { session, id };
}

describe("superseded moves", () => {
    it("answers a move a newer move of the same point superseded", async () => {
        const { session, id } = await open(
            `<graph><point>(0,0)</point><point>(5,5)</point></graph>`,
        );
        const move = (i: number, x: number) => ({
            component: "point",
            actionName: "move",
            componentIdx: id("point", i),
            args: { x, y: 0 },
        });
        // Three moves arrive before any runs: two of the first point, one
        // of the second.
        const a = move(0, 1);
        const b = move(1, 2);
        const c = move(0, 3);
        const [ca, cb, cc] = [a, b, c].map((m) => session.claim(m));
        expect(session.dispatch(a, ca).response).toEqual({ payload: {} });
        expect(
            Object.keys(session.dispatch(b, cb).response.payload).length,
        ).toBeGreaterThan(0);
        expect(
            session.dispatch(c, cc).response.payload[id("point", 0)],
        ).toEqual({
            type: "elementUpdate",
            changedState: { x: { math_object: "3" } },
        });
    });

    it("keeps moves that set different parts, and every other action", async () => {
        const { session, id } = await open(
            `<graph><lineSegment endpoints="(0,0) (1,0)"/></graph><booleanInput/>`,
        );
        const end = (key: string, at: number[]) => ({
            component: "lineSegment",
            actionName: "moveLineSegment",
            componentIdx: id("lineSegment"),
            args: { [key]: at },
        });
        const first = session.claim(end("point1coords", [2, 2]));
        const second = session.claim(end("point2coords", [3, 3]));
        expect(first()).toBe(true);
        expect(second()).toBe(true);
        const check = {
            component: "booleanInput",
            actionName: "updateBoolean",
            componentIdx: id("booleanInput"),
            args: { boolean: true },
        };
        const once = session.claim(check);
        session.claim(check);
        expect(once()).toBe(true);
    });
});

/** A trap in a call on the session's document, as a bug in a tick would
 * be: the document turns it into its fatal result, which the session
 * answers. */
function trapIn(session: CellsSession, message: string) {
    const doc = session.doc!;
    const core = doc._bridge!.core;
    return session._throwIfFailed(
        doc._run(() => trap(core, message))!,
        { load: false },
    );
}

/** The new instance a trap's reset makes is ready after a turn of the
 * event loop. */
const restarted = () => new Promise((r) => setTimeout(r, 0));

describe("recovery from a trap", () => {
    it("reports the panic, then loads another document in the same worker", async () => {
        const { session } = await open(`<p>first</p>`);
        const core = session.bridge!.core;
        let thrown: any;
        try {
            trapIn(session, "boom in a tick");
        } catch (e) {
            thrown = e;
        }
        expect(thrown.name).toBe(DOCUMENT_BUILD_ERROR_NAME);
        expect(thrown.message).toContain("boom in a tick");
        // The poisoned document is dropped.
        expect(session.doc).toBeUndefined();
        // Its objects belong to the old instance.
        expect(() => core.root()).toThrow(/stale/);

        // The worker goes on: the next document loads in a new instance,
        // and its panic message slot starts empty.
        await restarted();
        const { session: next, id } = await open(
            `<booleanInput name="b"/><boolean copy="$b"/>`,
        );
        const { response } = next.dispatch(
            {
                component: "booleanInput",
                actionName: "updateBoolean",
                componentIdx: id("booleanInput"),
                args: { boolean: true },
            },
            () => true,
        );
        expect(Object.keys(response.payload).length).toBeGreaterThan(0);
        expect(takeCellsPanicMessage()).toBeUndefined();
    });

    it("answers a refused call that is no trap as it is, keeping the document", async () => {
        const { session } = await open(`<p>kept</p>`);
        const doc = session.doc!;
        const result = doc._run(() => {
            throw new Error("not a trap");
        })!;
        expect(result.ok).toBe(false);
        expect(() =>
            session._throwIfFailed(result, { load: false }),
        ).not.toThrow();
        expect(session.doc).toBe(doc);
    });

    it("loads again after a trap, on the new instance", async () => {
        const { session } = await open(`<p/>`);
        expect(() => trapIn(session, "boom after load")).toThrow(
            /boom after load/,
        );
        await restarted();
        const root = await session.load();
        expect(root.type).toBe("root");
    });

    it("refuses a call until the next load once a trap dropped the document", async () => {
        // A trap that is not a panic (an abort, an allocation failure) runs
        // no hook, so it is told apart by its type alone.
        const { session } = await open(`<p>no message</p>`);
        const doc = session.doc!;
        let thrown: any;
        try {
            session._throwIfFailed(
                doc._run(() => {
                    throw new WebAssembly.RuntimeError("unreachable");
                })!,
                { load: false },
            );
        } catch (e) {
            thrown = e;
        }
        expect(thrown.name).toBe(DOCUMENT_BUILD_ERROR_NAME);
        expect(thrown.message).toContain("unreachable");
        expect(session.doc).toBeUndefined();
        // Until the next load, a call is refused, not sent to the new
        // instance with the old one's indices.
        expect(() =>
            session.resolvePath([{ name: "p", index: [] }] as any),
        ).toThrow(/before returning dast/);
        expect(session.submitAllAnswers()).toBeUndefined();
        await restarted();
        const root = await session.load();
        expect(root.type).toBe("root");
    });
});

describe("cores sharing one instance", () => {
    it("ends a sibling's document when another's trap resets the instance", async () => {
        const { session: sibling, id } = await open(
            `<booleanInput name="b"/><boolean copy="$b"/>`,
        );
        const { session } = await open(`<p>traps</p>`);
        expect(() => trapIn(session, "boom")).toThrow(/boom/);

        // The sibling's core belonged to the dropped instance: its next call
        // says so, and its core is dropped without reaching the new one.
        const siblingCore = sibling.bridge!.core;
        const free = vi.spyOn(siblingCore, "free");
        let thrown: any;
        try {
            sibling.dispatch(
                {
                    component: "booleanInput",
                    actionName: "updateBoolean",
                    componentIdx: id("booleanInput"),
                    args: { boolean: true },
                },
                () => true,
            );
        } catch (e) {
            thrown = e;
        }
        expect(thrown.name).toBe(DOCUMENT_BUILD_ERROR_NAME);
        expect(thrown.message).toMatch(/restarted/);
        expect(sibling.doc).toBeUndefined();
        sibling.free();
        expect(free).not.toHaveBeenCalled();

        // It loads again, on the new instance.
        await restarted();
        const root = await sibling.load();
        expect(root.type).toBe("root");
    });

    it("reads the new instance in the API's core after the worker's trap, and in the worker after the API's (#3865)", async () => {
        // The API's core and the worker's sessions hold one instance; a
        // reset by either is the other's too, or it reads the dropped
        // instance's memory (a walk up its parents looped).
        const core = await loadCore();
        const { session } = await open(`<p>traps</p>`);
        expect(() => trapIn(session, "boom")).toThrow(/boom/);
        await restarted();

        const doc = core.createDocument();
        expect(doc.load({ source: `<p>after the worker's trap</p>` }).ok).toBe(
            true,
        );
        expect(JSON.stringify(doc.getFlatDast())).toContain(
            "after the worker's trap",
        );
        const run = doc as unknown as {
            _run(f: () => void): unknown;
            _bridge: { core: object };
        };
        run._run(() => trap(run._bridge.core, "boom in the API"));
        await restarted();

        const next = new CellsSession();
        const source = `<p>after the API's trap</p>`;
        next.setSource(normalizeDocumentDast(lezerToDast(source)), source);
        expect(JSON.stringify(await next.load())).toContain(
            "after the API's trap",
        );
        next.free();
    });
});

describe("the debug dump (#2948)", () => {
    const byName = (dump: Record<number, any>, name: string) =>
        Object.values(dump).find((c: any) => c.componentName === name) as any;

    it("lists every component with its props' values", async () => {
        const { session } = await open(
            `<number name="n">2+3</number><text name="t">hi</text><math name="m">x+1</math><booleanInput name="b"/>`,
        );
        const dump = await session.allStateVariables();
        const n = byName(dump, "n");
        expect(n).toMatchObject({ componentType: "number" });
        expect(n.componentIdx).toBe(
            Number(Object.keys(dump).find((k) => dump[+k] === n)),
        );
        expect(n.stateValues.value).toBe(5);
        expect(byName(dump, "t").stateValues.value).toBe("hi");
        // A math's value is a number, NaN when symbolic; its expression
        // is its `expr`.
        expect(byName(dump, "m").stateValues.expr).toBe("x + 1");
        expect(byName(dump, "b").stateValues.value).toBe(0);
        const root = Object.values(dump).find(
            (c: any) => c.componentType === "document",
        ) as any;
        expect(root.activeChildren).toContain(n.componentIdx);
    });

    it("lists a list prop's values under list", async () => {
        const { session } = await open(
            `<graph><polygon name="q" vertices="(0,0) (1,0) (0,1)"/></graph>`,
        );
        const dump = await session.allStateVariables();
        expect(byName(dump, "q").stateValues.list).toHaveLength(6);
    });

    it("computes every prop unpruned, at the state the document is in, and leaves it as it was", async () => {
        const { session, id } = await open(
            `<booleanInput name="b"/><number name="n">2+3</number>`,
        );
        session.dispatch(
            {
                component: "booleanInput",
                actionName: "updateBoolean",
                componentIdx: id("booleanInput"),
                args: { boolean: true },
            },
            () => true,
        );
        const pruned = await session.allStateVariables();
        const unpruned = await session.allStateVariables(true);
        // A pruned prop holds no value (NaN); the unpruned load computes it.
        const doc = (dump: Record<number, any>) =>
            Object.values(dump).find(
                (c: any) => c.componentType === "document",
            ) as any;
        expect(doc(pruned).stateValues.percentCreditAchieved).toBeNaN();
        expect(doc(unpruned).stateValues.percentCreditAchieved).toBe(100);
        // Every value the loaded document computes, the unpruned one has.
        for (const [k, c] of Object.entries(pruned) as [string, any][]) {
            for (const [name, v] of Object.entries(c.stateValues)) {
                if (v === null || Number.isNaN(v)) continue;
                expect(unpruned[+k].stateValues[name], `${k}.${name}`).toEqual(
                    v,
                );
            }
        }
        expect(byName(unpruned, "b").stateValues.value).toBe(1);
        // The loaded document still answers.
        expect(
            (await session.allStateVariables())[id("booleanInput")],
        ).toBeDefined();
    });
});

describe("a math input as it is typed into (#3359)", () => {
    it("is sent back the LaTeX being typed, half typed or not, until entered", async () => {
        const { session, id } = await open(
            `<mathInput name="mi" prefill="x"/>`,
        );
        const mi = id("mathInput");
        const act = (actionName: string, args: Record<string, unknown>) =>
            (
                session.dispatch(
                    {
                        component: "mathInput",
                        actionName,
                        componentIdx: mi,
                        args,
                    },
                    () => true,
                ).response.payload[mi] as {
                    changedState?: Record<string, unknown>;
                }
            )?.changedState ?? {};
        expect(
            act("updateRawValue", { rawRendererValue: "\\frac{1}{" }),
        ).toMatchObject({ rawRendererValue: "\\frac{1}{" });
        expect(
            act("updateRawValue", { rawRendererValue: "\\frac{1}{2}" }),
        ).toMatchObject({ rawRendererValue: "\\frac{1}{2}", text: "1/2" });
        act("updateValue", {});
        const root = JSON.parse(session.bridge!.core.view_flat_dast_json()!);
        const props = root.elements[mi].data.props;
        expect(props.rawRendererValue).toBe(props.latex);
        expect(props.text).toBe("1/2");
    });
});

describe("a trap while a document loads", () => {
    it("loads the next document in the same worker at once", async () => {
        const { CellsDocument } =
            await import("../../doenetml-core/src/cells/document");
        const original = CellsDocument.prototype._loadDocument;
        // The load builds the document, then traps in it, as a stack
        // overflow in a build would.
        const spy = vi
            .spyOn(CellsDocument.prototype, "_loadDocument")
            .mockImplementationOnce(function (this: any, ...args: any[]) {
                original.apply(this, args as any);
                trap(this._bridge.core, "boom in a load");
            });
        const bad = new CellsSession();
        const source = `<p>traps on load</p>`;
        bad.setSource(normalizeDocumentDast(lezerToDast(source)), source);
        await expect(bad.load()).rejects.toThrow(/boom in a load/);
        spy.mockRestore();
        // No turn of the event loop between: the author's corrected
        // source, the activity's next page.
        const { session, id } = await open(
            `<booleanInput name="b"/><boolean copy="$b"/>`,
        );
        const { response } = session.dispatch(
            {
                component: "booleanInput",
                actionName: "updateBoolean",
                componentIdx: id("booleanInput"),
                args: { boolean: true },
            },
            () => true,
        );
        expect(Object.keys(response.payload).length).toBeGreaterThan(0);
    });
});
