import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The composites exercised here expand to copies of whatever the author put
 * inside them (or, for `<setup>`, to nothing at all), so they are legal
 * wherever their content is legal — including inside a container that accepts
 * one concrete component type, such as `<math>` or `<numberList>`.
 *
 * The schema encodes that with `allowInSchemaAnywhere`. These tests pin the
 * runtime behavior that mark asserts: if core stops expanding one of these
 * inside a typed container, the schema mark becomes a lie and the LSP goes
 * quiet about real authoring errors.
 */
describe("Content-transparent composites inside typed containers @group2", () => {
    /** The `<math>` expression the named component evaluates to, as a string. */
    async function mathValueOf(doenetML: string, name: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[
            await resolvePathToNodeIdx(name)
        ].stateValues.value.toString();
    }

    /**
     * The value as `mathValueOf` gives it, and how many type mismatches
     * (`doenet-w0203`) the document has.
     */
    async function mathValueAndMismatches(doenetML: string, name: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        return {
            value: stateVariables[
                await resolvePathToNodeIdx(name)
            ].stateValues.value.toString(),
            mismatches: core.core!.diagnostics.filter(
                (diagnostic: any) => diagnostic.code === "doenet-w0203",
            ).length,
        };
    }

    // A `<repeat>`, `<repeatForSequence>` or `<collect>` of several is a list,
    // and a list in a math outside brackets is a type mismatch, the blank
    // with `doenet-w0203` (F decisions 1, LISTS-1.7); in brackets it expands
    // to its items (LISTS-2.9), which is what these tests guard.

    /** The numbers a `<numberList>` expands to. */
    async function numbersOf(doenetML: string, name: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx(name)].stateValues
            .numbers;
    }

    it(
        "<group> inside <math>",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            expect(
                await mathValueOf(
                    `<math name="m">1 + <group>2 3</group></math>`,
                    "m",
                ),
            ).eq("1 + 2 * 3");
        },
    );

    it(
        "<group> inside <numberList>",
        { tags: [...principle("PLACEMENT-1.1"), "internal"] },
        async () => {
            expect(
                await numbersOf(
                    `<numberList name="nl"><group><number>1</number><number>2</number></group> 5</numberList>`,
                    "nl",
                ),
            ).eqls([1, 2, 5]);
        },
    );

    it(
        "<repeat> inside <math>",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            expect(
                await mathValueAndMismatches(
                    `<math name="m"><repeat for="1 2 3" valueName="v">$v</repeat></math>`,
                    "m",
                ),
            ).eqls({ value: "＿", mismatches: 1 });
            expect(
                await mathValueAndMismatches(
                    `<math name="m">(<repeat for="1 2 3" valueName="v">$v</repeat>)</math>`,
                    "m",
                ),
            ).eqls({ value: "(1, 2, 3)", mismatches: 0 });
        },
    );

    it(
        "<repeatForSequence> inside <math>",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            expect(
                await mathValueAndMismatches(
                    `<math name="m"><repeatForSequence to="2" valueName="v">$v</repeatForSequence></math>`,
                    "m",
                ),
            ).eqls({ value: "＿", mismatches: 1 });
            expect(
                await mathValueAndMismatches(
                    `<math name="m">(<repeatForSequence to="2" valueName="v">$v</repeatForSequence>)</math>`,
                    "m",
                ),
            ).eqls({ value: "(1, 2)", mismatches: 0 });
        },
    );

    it(
        "<select> inside <math>",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            expect(
                await mathValueOf(
                    `<math name="m"><select><option><math>1</math></option></select></math>`,
                    "m",
                ),
            ).eq("1");
        },
    );

    it(
        "<module> inside <math>",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            expect(
                await mathValueOf(
                    `<math name="m"><module><math>1</math></module></math>`,
                    "m",
                ),
            ).eq("1");
        },
    );

    it(
        "<shuffle> inside <numberList>",
        { tags: [...principle("PLACEMENT-1.1"), "internal"] },
        async () => {
            // Order is by definition unpredictable; what the schema mark asserts is
            // that all three numbers reach the `<numberList>`.
            expect(
                [
                    ...(await numbersOf(
                        `<numberList name="nl"><shuffle>1 2 3</shuffle></numberList>`,
                        "nl",
                    )),
                ].sort(),
            ).eqls([1, 2, 3]);
        },
    );

    it(
        "<sort> inside <numberList>",
        { tags: [...principle("PLACEMENT-1.1"), "internal"] },
        async () => {
            expect(
                await numbersOf(
                    `<numberList name="nl"><sort>3 1 2</sort></numberList>`,
                    "nl",
                ),
            ).eqls([1, 2, 3]);
        },
    );

    it(
        "<collect> inside <math>",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            expect(
                await mathValueAndMismatches(
                    `<graph name="g"><point name="P">(1,2)</point><point name="Q">(3,4)</point></graph>
                 <math name="m"><collect from="$g" componentType="point" /></math>`,
                    "m",
                ),
            ).eqls({ value: "＿", mismatches: 1 });
            expect(
                await mathValueAndMismatches(
                    `<graph name="g"><point name="P">(1,2)</point><point name="Q">(3,4)</point></graph>
                 <math name="m">(<collect from="$g" componentType="point" />)</math>`,
                    "m",
                ),
            ).eqls({ value: "((1, 2), (3, 4))", mismatches: 0 });
        },
    );

    it(
        "<setup> contributes nothing inside <math>",
        { tags: principle("PLACEMENT-1.1", "PLACEMENT-1.4") },
        async () => {
            expect(
                await mathValueOf(
                    `<math name="m">1+<setup><number name="n">5</number></setup>2</math>`,
                    "m",
                ),
            ).eq("1 + 2");
        },
    );

    it(
        "<setup> contributes nothing inside <numberList>",
        { tags: ["internal"] },
        async () => {
            expect(
                await numbersOf(
                    `<numberList name="nl"><setup><number name="q">3</number></setup>1 2</numberList>`,
                    "nl",
                ),
            ).eqls([1, 2]);
        },
    );
});

/**
 * The mirror image of the tests above. `<split>` and `<intersection>` are not
 * content-transparent: whatever they are given, they expand to `text` and to
 * `point` respectively. The schema says so with
 * `allowInSchemaAsComponent = ["text"]` / `["point"]`, which is what keeps
 * `<split>` out of a graphical-only container such as `<constrainTo>`. If the
 * replacement type ever changes, that mark has to change with it.
 */
describe("Composites with a fixed replacement type @group2", () => {
    /** The component types of the named component's non-string children. */
    async function childComponentTypes(doenetML: string, name: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx(name)].activeChildren
            .filter((child: any) => child.componentIdx !== undefined)
            .map(
                (child: any) =>
                    stateVariables[child.componentIdx].componentType,
            );
    }

    it("<split> expands to text", { tags: ["internal"] }, async () => {
        expect(
            await childComponentTypes(
                `<p name="p"><split>a b</split></p>`,
                "p",
            ),
        ).eqls(["text", "text", "text"]);
    });

    it("<intersection> expands to point", { tags: ["internal"] }, async () => {
        expect(
            await childComponentTypes(
                `<graph name="g"><line name="l1">y=x</line><line name="l2">y=-x</line><intersection>$l1 $l2</intersection></graph>`,
                "g",
            ),
        ).eqls(["line", "line", "point"]);
    });
});
