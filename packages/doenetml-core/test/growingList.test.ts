/**
 * A list a reader makes longer than its document was compiled to read
 * (#3847): the core compiles it again within the change, and a viewer that
 * keeps its page by the diffs alone has the right page, with the elements
 * it had under the ids they had.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { loadCore, type CallResult, type DoenetCore } from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);
let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

const SOURCE = `
<mathInput name="n" prefill="3"/>
<textInput name="ti" prefill="was"/>
<mathInput name="mi" prefill="x"/>
<setup><repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence></setup>
<p name="q"><sort>$r</sort></p>
<p name="c"><cumulativeSum>$r</cumulativeSum></p>
<repeatForSequence name="s" length="$n" valueName="v"><p><mathInput name="own"/></p></repeatForSequence>
<answer name="a"><mathInput name="ai"/><award><math>2</math></award></answer>
<graph name="g"><point name="P">(1,2)</point></graph>
<problem name="pr"><title>T</title><hint name="h"><p>hinted</p></hint><solution name="so"><p>solved</p></solution></problem>`;

/** The page a viewer keeps by the changes it is sent: the root, the
 * document element, is the same for the document's life (A2). */
class Page {
    elements: Record<string, any> = {};
    root: any[] = [];
    take(result: CallResult, root: number) {
        this.root = [root];
        const diff = result.changes as any;
        if (!diff) return;
        for (const [id, u] of Object.entries<any>(diff.elements)) {
            if (u.element) {
                this.elements[id] = structuredClone(u.element);
                continue;
            }
            const e = this.elements[id];
            if (u.children) e.children = u.children;
            if (u.properties) Object.assign(e.properties, u.properties);
            if (u.editableProperties)
                e.editableProperties = u.editableProperties;
        }
    }
    /** The elements the root reaches, by id. */
    reached() {
        const out: Record<string, any> = {};
        const visit = (children: any[]) => {
            for (const c of children) {
                if (typeof c === "string") continue;
                out[c] = this.elements[c];

                visit(this.elements[c].children ?? []);
            }
        };
        visit(this.root);
        return out;
    }
}

function open(flags?: any) {
    const doc = core.createDocument();
    const page = new Page();
    const id = (name: string) => {
        const at: any = doc.resolvePath(name);
        expect(at.status, name).toBe("resolved");
        return at.component.component as number;
    };
    const first = doc.load({ source: SOURCE, flags });
    expect(first.ok).toBe(true);
    page.take(first, doc.getTree().root);
    const check = (r: CallResult) => {
        const flat = doc.getTree() as any;
        page.take(r, flat.root);
        const whole = new Page();
        whole.root = [flat.root];
        whole.elements = flat.elements;
        expect(page.reached()).toEqual(whole.reached());
        return r;
    };
    return { doc, page, id, check };
}

describe("a list grown past what its document was compiled to read", () => {
    it("sends the right page, elements keeping their ids", () => {
        const { doc, page, id, check } = open();
        const names = ["n", "ti", "mi", "q", "a", "ai", "g", "P", "s[2].own"];
        const ids = names.map(id);
        const set = (name: string, prop: string, value: any) =>
            check(
                doc.request([{ component: id(name), property: prop, value }]),
            );
        set("ti", "immediateValue", "half typ");
        set("mi", "value", "y^2");
        set("s[2].own", "value", "z");
        set("ai", "value", "2");
        check(doc.submit(id("a")));
        for (const n of [40, 3, 100, 101, 2, 100]) {
            const r = set("n", "value", String(n));
            expect(r.ok).toBe(true);
            expect((r as any).refusedRequests, `${n}`).toEqual([]);
            expect(names.map(id)).toEqual(ids);
            // What the change does not touch is not sent anew: its renderer,
            // with the reader's focus in it, stays.
            for (const name of ["n", "ti", "mi", "ai", "g", "P"]) {
                const u = (r.changes as any).elements[id(name)];
                expect(u?.element, `${name} at ${n}`).toBe(undefined);
            }
        }
        const props = (name: string) => page.elements[id(name)].properties;
        expect(props("ti").immediateValue).toBe("half typ");
        expect(JSON.stringify(page.elements)).toContain("5050");
        expect(props("mi").latex ?? props("mi").rawRendererValue).toMatch(/y/);
    });

    it("sends nothing the flags withhold", () => {
        const { doc, page, id, check } = open({
            showCorrectness: false,
            showFeedback: false,
            showHints: false,
            solutionDisplayMode: "none",
        });
        const r = check(
            doc.request([
                { component: id("n"), property: "value", value: "90" },
            ]),
        );
        expect((r as any).refusedRequests).toEqual([]);
        expect(Object.keys((r.changes as any).elements).length).toBeGreaterThan(
            80,
        );
        const sent = JSON.stringify([r.changes, page.elements, r.diagnostics]);
        expect(sent).not.toContain("hinted");
        expect(sent).not.toContain("solved");
    });

    it("refuses one longer than can be read, and nothing changes", () => {
        const { doc, page, id, check } = open();
        const before = structuredClone(page.reached());
        const r = check(
            doc.request([
                { component: id("n"), property: "value", value: "400" },
            ]),
        );
        expect(JSON.stringify(r)).toContain("cells-too-large");
        const now: any = page.reached();
        expect(now[id("q")]).toEqual(before[id("q")]);
    });
});
