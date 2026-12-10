import { describe, expect, it } from "vitest";
import { principle } from "../principles/principle";
import { createComponentInfoObjects } from "../../utils/componentInfoObjects";
import {
    isOneShownThingAtLoad,
    isWrapperOfOneAtLoad,
} from "../../utils/dast/oneShownAtLoad";
import type { SerializedComponent } from "../../utils/dast/types";

/**
 * The one definition of a one-shown-thing at load (`oneShownAtLoad.ts`, D72
 * item 5): a `<conditionalContent>`, a chooser or sampler that picks one,
 * also written with `copy` or `extend` (LISTS-1.3), and a wrapper of one
 * (LISTS-2.4).
 */
describe("one definition of a one-shown-thing at load", () => {
    const componentInfoObjects = createComponentInfoObjects();
    let nextIdx = 0;
    const byIdx = new Map<number, SerializedComponent>();
    const componentAt = (idx: number) => byIdx.get(idx);

    function attribute(name: string, value: string) {
        return {
            type: "primitive",
            name,
            primitive: { type: "string", value },
        };
    }

    function tag(
        componentType: string,
        children: (SerializedComponent | string)[] = [],
        attributes: Record<string, string> = {},
    ): SerializedComponent {
        const component = {
            type: "serialized",
            componentType,
            componentIdx: nextIdx++,
            attributes: Object.fromEntries(
                Object.entries(attributes).map(([name, value]) => [
                    name,
                    attribute(name, value),
                ]),
            ),
            children,
            doenetAttributes: {},
            state: {},
        } as unknown as SerializedComponent;
        byIdx.set(component.componentIdx, component);
        return component;
    }

    /** `<componentType copy="$target" …attributes/>`, as the load makes it. */
    function copyOf(
        target: SerializedComponent,
        componentType: string,
        attributes: Record<string, string> = {},
    ): SerializedComponent {
        const component = tag("_copy", [], attributes);
        component.attributes!._createComponentOfType = attribute(
            "_createComponentOfType",
            componentType,
        ) as any;
        (component as any).extending = {
            Ref: {
                nodeIdx: target.componentIdx,
                unresolvedPath: null,
                originalPath: [],
            },
        };
        return component;
    }

    const option = () => tag("option", [tag("math")]);
    const shown = (node: SerializedComponent) =>
        isOneShownThingAtLoad(node, componentAt, componentInfoObjects);

    it(
        "a conditionalContent, also with copy or extend",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            const cc = tag("conditionalContent", [tag("case", [tag("math")])]);
            expect(shown(cc)).toBe(true);
            expect(shown(copyOf(cc, "conditionalContent"))).toBe(true);
        },
    );

    it(
        "a select with no numToSelect or a literal 1; another literal or a reference is a collection",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            expect(shown(tag("select", [option(), option()]))).toBe(true);
            expect(
                shown(
                    tag("select", [option(), option()], { numToSelect: "1" }),
                ),
            ).toBe(true);
            expect(
                shown(
                    tag("select", [option(), option()], { numToSelect: " 1 " }),
                ),
            ).toBe(true);
            expect(
                shown(
                    tag("select", [option(), option()], { numToSelect: "2" }),
                ),
            ).toBe(false);
            expect(
                shown(
                    tag("select", [option(), option()], { numToSelect: "$n" }),
                ),
            ).toBe(false);
        },
    );

    it(
        "the other choosers and samplers pick one by default",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            for (const chooser of [
                "selectFromSequence",
                "selectPrimeNumbers",
                "selectRandomNumbers",
            ]) {
                expect(shown(tag(chooser))).toBe(true);
                expect(shown(tag(chooser, [], { numToSelect: "1" }))).toBe(
                    true,
                );
                expect(shown(tag(chooser, [], { numToSelect: "3" }))).toBe(
                    false,
                );
            }
            for (const sampler of [
                "sampleRandomNumbers",
                "samplePrimeNumbers",
            ]) {
                expect(shown(tag(sampler))).toBe(true);
                expect(shown(tag(sampler, [], { numSamples: "1" }))).toBe(true);
                expect(shown(tag(sampler, [], { numSamples: "$n" }))).toBe(
                    false,
                );
            }
            // not a chooser
            expect(shown(tag("sequence"))).toBe(false);
            expect(shown(tag("group", [tag("math")]))).toBe(false);
        },
    );

    it(
        "a copy of a chooser picks as its own count says, else as its source, through a chain of copies",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            const one = tag("select", [option(), option()]);
            const two = tag("select", [option(), option()], {
                numToSelect: "2",
            });
            const c1 = copyOf(one, "select");
            const c2 = copyOf(c1, "select");
            const c3 = copyOf(c2, "select");
            expect(shown(c1)).toBe(true);
            expect(shown(c3)).toBe(true);
            expect(shown(copyOf(one, "select", { numToSelect: "2" }))).toBe(
                false,
            );
            expect(shown(copyOf(one, "select", { numToSelect: "$n" }))).toBe(
                false,
            );
            expect(shown(copyOf(two, "select"))).toBe(false);
            expect(shown(copyOf(copyOf(two, "select"), "select"))).toBe(false);
            expect(shown(copyOf(two, "select", { numToSelect: "1" }))).toBe(
                true,
            );
            // a chain through another tag is not a copy of the chooser
            expect(shown(copyOf(copyOf(one, "group"), "select"))).toBe(false);
            // a bare reference is a reference, not what it names
            const bare = copyOf(one, "select");
            delete bare.attributes!._createComponentOfType;
            expect(shown(bare)).toBe(false);
        },
    );

    it(
        "a wrapper of one: a group whose written content is one component",
        { tags: [...principle("LISTS-2.4"), "internal"] },
        () => {
            const one = tag("group", [" ", tag("mathList", ["1 2"]), "\n"]);
            const several = tag("group", [
                tag("mathList", ["1 2"]),
                tag("mathList", ["3"]),
            ]);
            const withSetup = tag("group", [tag("setup"), tag("mathList")]);
            const text = tag("group", ["1 2"]);
            const textAndList = tag("group", ["1", tag("mathList")]);
            expect(isWrapperOfOneAtLoad(one)).toBe(true);
            expect(isWrapperOfOneAtLoad(several)).toBe(false);
            expect(isWrapperOfOneAtLoad(withSetup)).toBe(true);
            expect(isWrapperOfOneAtLoad(text)).toBe(true);
            expect(isWrapperOfOneAtLoad(textAndList)).toBe(false);
            expect(isWrapperOfOneAtLoad(tag("group"))).toBe(false);
            // not a wrapper, and not a one-shown-thing
            expect(isWrapperOfOneAtLoad(tag("select", [option()]))).toBe(false);
            expect(shown(one)).toBe(false);
        },
    );
});
