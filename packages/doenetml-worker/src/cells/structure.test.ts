/**
 * The structure components through the cells bridge (ADR 0020): a paginator
 * sends its current page alone and its controls turn it, an animation's
 * actions round-trip (its renderer is its clock, ADR 0116), a module stands
 * as its content, and what is read at load (`moduleAttributes`,
 * `feedbackDefinition`) is not sent.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { initCellsCore, loadCellsDocument } from "./loadCellsCore";
import { CellsBridge } from "./bridge";

const CELLS_CORE = path.resolve(__dirname, "../../../cells-core");

beforeAll(async () => {
    await initCellsCore(
        fs.readFileSync(path.join(CELLS_CORE, "pkg/cells_wasm_bg.wasm")),
    );
});

function load(source: string) {
    return loadCellsDocument(normalizeDocumentDast(lezerToDast(source)));
}

type Root = ReturnType<CellsBridge["flatDast"]>;

/** The element a name path names, as the bridge last sent it. */
function element(bridge: CellsBridge, name: string): any {
    const c = bridge.core.resolve_path(name);
    const id = bridge._idByComponent.get(c)!;
    return bridge._sent.get(id);
}

/** The element ids among an element's children. */
function childIds(el: any): number[] {
    return (el.children as any[])
        .filter((c) => typeof c !== "string")
        .map((c) => c.id);
}

/** Every element name a flat DAST reaches from its root. */
function reachedNames(root: Root): string[] {
    const names: string[] = [];
    const visit = (id: number) => {
        const el = root.elements[id] as any;
        if (!el) return;
        names.push(el.type === "element" ? el.name : el.type);
        for (const c of el.children ?? []) {
            if (typeof c !== "string") visit(c.id);
        }
    };
    visit((root.children[0] as { id: number }).id);
    return names;
}

describe("structure viewer group", () => {
    it("a paginator sends its current page alone, which its controls turn", async () => {
        const bridge = await load(
            `<paginatorControls name="pc" paginator="$pgn" nextLabel="Onward"/>
<paginator name="pgn"><p name="one">one</p><p name="two">two</p><p name="three">three</p></paginator>`,
        );
        bridge.flatDast();
        const pgn = element(bridge, "pgn");
        expect(pgn.name).toBe("paginator");
        expect(pgn.data.props).toEqual({ currentPage: 1, numPages: 3 });
        expect(childIds(pgn)).toEqual([element(bridge, "one").data.id]);
        expect(element(bridge, "pc").data.props).toEqual({
            currentPage: 1,
            numPages: 3,
            disabled: false,
            previousLabel: null,
            nextLabel: "Onward",
            pageLabel: null,
        });

        const { payload } = bridge.dispatch({
            component: "paginatorControls",
            actionName: "setPage",
            componentIdx: element(bridge, "pc").data.id,
            args: { number: 2 },
        });
        const two = element(bridge, "two");
        expect(payload[pgn.data.id]).toMatchObject({
            changedState: { currentPage: 2 },
            newChildren: [{ id: two.data.id, annotation: "original" }],
        });
        expect(payload[element(bridge, "pc").data.id]).toMatchObject({
            changedState: { currentPage: 2 },
        });
        // The page now shown reaches the renderer as a new element.
        expect(payload[two.data.id]).toMatchObject({
            newFlatDastElement: { name: "p" },
        });

        // On the paginator itself, held to its pages.
        bridge.dispatch({
            component: "paginator",
            actionName: "setPage",
            componentIdx: pgn.data.id,
            args: { number: 9 },
        });
        expect(element(bridge, "pgn").data.props.currentPage).toBe(3);
        expect(childIds(element(bridge, "pgn"))).toEqual([
            element(bridge, "three").data.id,
        ]);
    });

    it("an animation's actions round-trip, each step one renderer call", async () => {
        const bridge = await load(
            `<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="3" animationInterval="250"/>`,
        );
        bridge.flatDast();
        const a = element(bridge, "a");
        expect(a.name).toBe("animateFromSequence");
        expect(a.children).toEqual([]);
        expect(a.data.props).toEqual({
            animationOn: false,
            animationInterval: 250,
        });
        const act = (actionName: string) =>
            bridge.dispatch({
                component: "animateFromSequence",
                actionName,
                componentIdx: a.data.id,
                args: {},
            }).payload;
        const n = () => element(bridge, "n").data.props.text;

        // A step while it is off does nothing.
        act("advanceAnimation");
        expect(n()).toBe("1");
        expect(act("startAnimation")[a.data.id]).toMatchObject({
            changedState: { animationOn: true },
        });
        act("advanceAnimation");
        expect(n()).toBe("2");
        act("advanceAnimation");
        expect(n()).toBe("3");
        // It loops.
        act("advanceAnimation");
        expect(n()).toBe("1");
        expect(act("toggleAnimation")[a.data.id]).toMatchObject({
            changedState: { animationOn: false },
        });
        act("advanceAnimation");
        expect(n()).toBe("1");
        act("toggleAnimation");
        expect(element(bridge, "a").data.props.animationOn).toBe(true);
        act("stopAnimation");
        expect(element(bridge, "a").data.props.animationOn).toBe(false);
    });

    it("a module stands as its content; its attributes and feedback definitions are not sent", async () => {
        const bridge = await load(
            `<setup><feedbackDefinition code="close" text="Very close"/></setup>
<feedbackDefinition code="far" text="Far off"/>
<module name="m"><moduleAttributes><text name="item">who?</text></moduleAttributes><p name="hello">Hello $item!</p></module>
<module copy="$m" item="plant"/>
<answer name="ans"><mathInput name="mi"/><award credit="0.5" feedbackCodes="close"><math>x</math></award></answer>
<p name="fb">$ans.feedback</p>`,
        );
        const root = bridge.flatDast();
        const names = reachedNames(root);
        expect(names).not.toContain("module");
        expect(names).not.toContain("moduleAttributes");
        expect(names).not.toContain("feedbackDefinition");
        expect(names.filter((n) => n === "error")).toEqual([]);
        // Each module's paragraph, with the item its attribute gives.
        const paragraphs = (root.elements as any[]).filter(
            (e) => e?.type === "element" && e.name === "p",
        );
        const texts = paragraphs.map((p) =>
            p.children
                .map((c: any) =>
                    typeof c === "string"
                        ? c
                        : ((root.elements[c.id] as any).data.props.value ??
                          (root.elements[c.id] as any).data.props.text),
                )
                .join(""),
        );
        expect(texts).toContain("Hello who?!");
        expect(texts).toContain("Hello plant!");

        // An answer's feedback shows where the author references it, as
        // in the current core (`$ans.feedback`); the answer itself draws
        // none.
        expect(element(bridge, "ans").data.props).not.toHaveProperty(
            "feedback",
        );
        const mi = element(bridge, "mi");
        bridge.dispatch({
            component: "mathInput",
            actionName: "updateValue",
            componentIdx: mi.data.id,
            args: { text: "x" },
        });
        bridge.dispatch({
            component: "answer",
            actionName: "submitAnswer",
            componentIdx: element(bridge, "ans").data.id,
            args: {},
        });
        const fb = element(bridge, "fb");
        const shown = fb.children
            .map((c: any) =>
                typeof c === "string"
                    ? c
                    : (bridge._sent.get(c.id) as any).data.props.value,
            )
            .join("");
        expect(shown).toBe("Very close");
    });
});
