import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A `<list>` with no `type` and nothing written in it, written directly as
 * an item of a `<list>` or typed list, takes that list's type (D46 part 1
 * item 16's amendment, #2735), so that D85's idiom of appending to a list
 * of references works: through other such lists, math when every list in
 * the chain is so, never through a reference (TYPE-1), and not in other
 * surroundings.
 */
describe("an empty <list> takes the type of the list it is in @group3", async () => {
    async function load(doenetML: string, initialState?: string) {
        const created = await createTestCore({ doenetML, initialState });
        const { core, resolvePathToNodeIdx } = created;
        async function component(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)];
        }
        async function textOf(name: string) {
            return (await component(name)).stateValues.text;
        }
        async function typeOf(name: string) {
            return (await component(name)).componentType;
        }
        return {
            ...created,
            component,
            textOf,
            typeOf,
            diagnostics: getDiagnosticsByType(core),
        };
    }

    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    it("probe", async () => {
        const W = (x: any) => process.stderr.write(JSON.stringify(x) + "\n");
        for (const doenetML of [
            `<mathList name="l2">1 2</mathList><updateValue name="u" target="$l2" newValue="$l2 4"/><p name="p">$l2</p>`,
            `<mathList name="l2"/><updateValue name="u" target="$l2" newValue="$l2 4"/><p name="p">$l2</p>`,
            `<textList name="l2">a b</textList><updateValue name="u" target="$l2" newValue="$l2 z" type="text"/><p name="p">$l2</p>`,
            `<textList name="l2">a b</textList><updateValue name="u" target="$l2" newValue="$l2 z"/><p name="p">$l2</p>`,
            `<list name="l2" type="text"/><updateValue name="u" target="$l2" newValue="$l2 z"/><p name="p">$l2</p>`,
        ]) {
            const { core, resolvePathToNodeIdx, textOf, diagnostics } =
                await load(doenetML);
            W([
                doenetML,
                diagnostics.errors.map((e) => e.code),
                diagnostics.warnings.map((e) => e.code + e.message),
            ]);
            try {
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("u"),
                    core,
                });
                W([await textOf("p")]);
                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("u"),
                    core,
                });
                W([await textOf("p")]);
            } catch (e) {
                W(String(e));
            }
        }
    });
});
