/**
 * The language server's resolver over the core API (exit criterion 3: each
 * consumer loads a real document through the API). `apiResolverCore` puts
 * the cells core's `analyze` (`@doenet/doenetml-core`, ADR 0120, Decision 7)
 * behind the `ResolverCore` the `RustResolverAdapter` reads, and the
 * completions of a real document come from it.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import { doenetSchema } from "@doenet/static-assets/schema";
import { loadCore, type DoenetCore } from "../../doenetml-core/src";
import { AutoCompleter, RustResolverAdapter, apiResolverCore } from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg/cells_wasm_bg.wasm", import.meta.url),
);

const takesIndexSet = new Set(
    doenetSchema.elements
        .filter((el: any) => el.takesIndex)
        .map((el: any) => el.name as string),
);

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

async function labelsAt(source: string): Promise<string[]> {
    const completer = new AutoCompleter(source);
    const resolver = apiResolverCore(core);
    const adapter = new RustResolverAdapter(completer.sourceObj, {
        core: resolver,
        takesIndexComponentTypes: takesIndexSet,
    });
    await adapter.init();
    completer.setRustResolverAdapter(adapter);
    try {
        const items = await completer.getCompletionItems(source.length);
        return items.map((i) => i.label);
    } finally {
        resolver.dispose();
    }
}

/** An activity: a section with a graph and an answer, and a repeat. */
const ACTIVITY = `<section name="sec">
  <title>Lines</title>
  <graph name="g"><point name="P">(1,2)</point><line name="l" through="$P (3,4)"/></graph>
  <answer name="ans"><mathInput name="mi"/><award>2x</award></answer>
  <repeat name="rep" for="1 2" valueName="v"><math name="inside">$v</math></repeat>
</section>
`;

describe("the language server's resolver through the core API", () => {
    it("offers the names a reference reaches, and not one behind a repeat", async () => {
        const labels = await labelsAt(ACTIVITY + "$");
        expect(labels).toEqual(
            expect.arrayContaining(["sec", "g", "P", "ans"]),
        );
        expect(labels).not.toContain("inside");
    });

    it("offers the names inside a named container after its name", async () => {
        const labels = await labelsAt(ACTIVITY + "$sec.");
        expect(labels).toEqual(expect.arrayContaining(["g", "ans", "rep"]));
    });

    it("offers the names a choice's branches hold after its name", async () => {
        const source = `<conditionalContent name="cc">
  <case condition="true"><math name="x">1</math></case>
  <else><math name="x">2</math></else>
</conditionalContent>
$cc.`;
        expect(await labelsAt(source)).toContain("x");
    });
});
