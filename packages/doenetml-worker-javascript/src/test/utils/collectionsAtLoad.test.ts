import { describe, expect, it } from "vitest";
import { createComponentInfoObjects } from "../../utils/componentInfoObjects";
import { documentReferents } from "../../utils/dast/valueReferences";
import { collectionDescriber } from "../../utils/dast/collectionsAtLoad";
import type { SerializedComponent } from "../../utils/dast/types";
import { principle } from "../principles/principle";

/**
 * The one description of a collection at load (`collectionsAtLoad.ts`,
 * #2712 item 2), read from serialized components as a pass sees them:
 * whether a component is a collection (LISTS-1.3), the one type of its items
 * (D46 part 2), and its count where the DoenetML decides it.
 */
describe("one description of a collection at load", () => {
    const componentInfoObjects = createComponentInfoObjects();
    let nextIdx = 0;

    function tag(
        componentType: string,
        children: (SerializedComponent | string)[] = [],
        attributes: Record<string, string> = {},
    ): SerializedComponent {
        return {
            type: "serialized",
            componentType,
            componentIdx: nextIdx++,
            attributes: Object.fromEntries(
                Object.entries(attributes).map(([name, value]) => [
                    name,
                    {
                        type: "primitive",
                        name,
                        primitive: { type: "string", value },
                    },
                ]),
            ),
            children,
            doenetAttributes: {},
            state: {},
        } as unknown as SerializedComponent;
    }

    function reference(target: SerializedComponent): SerializedComponent {
        return {
            ...tag("_copy"),
            extending: {
                Ref: {
                    nodeIdx: target.componentIdx,
                    unresolvedPath: null,
                    originalPath: [],
                },
            },
        } as unknown as SerializedComponent;
    }

    function describer(document: SerializedComponent[]) {
        return collectionDescriber({
            componentInfoObjects,
            referents: documentReferents({
                serializedComponents: [tag("document", document)],
                componentInfoObjects,
            }),
        });
    }

    it(
        "a typed list: its tag, the type of its entries, and its count",
        { tags: ["internal"] },
        () => {
            const list = tag("mathList", ["1 2 3"]);
            const { describe } = describer([list]);
            expect(describe(list)).toEqual({
                tag: "mathList",
                itemType: "math",
                count: { kind: "written", count: 3 },
            });
        },
    );

    it(
        "a sort of text, read before the sugar, holds what its sugar makes",
        { tags: ["internal"] },
        () => {
            const numbers = tag("sort", ["3 1 2"]);
            const texts = tag("shuffle", ["b a"], { type: "text" });
            // text pieces are maths unless `type` says otherwise (D46 part 1
            // item 8): letters and tuples too
            const letters = tag("sort", ["b a"]);
            const tuples = tag("shuffle", ["(3,4) (1,2)"]);
            const { describe, itemsOf } = describer([
                numbers,
                texts,
                letters,
                tuples,
            ]);
            expect(describe(numbers)).toEqual({
                tag: "sort",
                itemType: "math",
            });
            expect(itemsOf(numbers).items).toHaveLength(3);
            expect(describe(texts)).toEqual({
                tag: "shuffle",
                itemType: "text",
            });
            expect(describe(letters)).toEqual({
                tag: "sort",
                itemType: "math",
            });
            expect(describe(tuples)).toEqual({
                tag: "shuffle",
                itemType: "math",
            });
        },
    );

    it("a reference stands for what it names", { tags: ["internal"] }, () => {
        const sort = tag("sort", [tag("point"), tag("point")]);
        const ref = reference(sort);
        const { describe, namesList } = describer([sort, ref]);
        expect(describe(ref)).toEqual({ tag: "sort", itemType: "point" });
        expect(namesList(ref)).toBe(true);
    });

    it(
        "a chooser is a collection unless it picks one",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            const option = () => tag("option", [tag("math")]);
            const several = tag("select", [option(), option()], {
                numToSelect: "2",
            });
            const one = tag("select", [option(), option()]);
            const { isCollection, showsOne } = describer([several, one]);
            expect(isCollection(several)).toBe(true);
            expect(showsOne(several)).toBe(false);
            expect(isCollection(one)).toBe(false);
            expect(showsOne(one)).toBe(true);
        },
    );

    it(
        "a group and a conditionalContent are not collections",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            const group = tag("group", [tag("math"), tag("math")]);
            const cc = tag("conditionalContent", [tag("case", [tag("math")])]);
            const { describe, showsOne } = describer([group, cc]);
            expect(describe(group)).toEqual({ tag: undefined });
            expect(describe(cc)).toEqual({ tag: undefined });
            expect(showsOne(group)).toBe(false);
            expect(showsOne(cc)).toBe(true);
        },
    );

    it(
        "a copy of a one-pick select shows one, and a reference to it names a list as it does (CHOICES-1.8)",
        { tags: [...principle("LISTS-1.3"), "internal"] },
        () => {
            const option = () => tag("option", [tag("mathList", ["1 2"])]);
            const s = tag("select", [option(), option()]);
            const c = {
                ...reference(s),
                attributes: {
                    _createComponentOfType: {
                        type: "primitive",
                        name: "_createComponentOfType",
                        primitive: { type: "string", value: "select" },
                    },
                },
            } as unknown as SerializedComponent;
            const several = {
                ...c,
                componentIdx: nextIdx++,
                attributes: {
                    ...c.attributes,
                    numToSelect: {
                        type: "primitive",
                        name: "numToSelect",
                        primitive: { type: "string", value: "2" },
                    },
                },
            } as unknown as SerializedComponent;
            const refC = reference(c);
            const refSeveral = reference(several);
            const { showsOne, namesList, isCollection } = describer([
                s,
                c,
                several,
                refC,
                refSeveral,
            ]);
            expect(showsOne(c)).toBe(true);
            expect(isCollection(c)).toBe(false);
            expect(namesList(refC)).toBe(true);
            expect(namesList(refC, false)).toBe(false);
            expect(showsOne(several)).toBe(false);
            expect(isCollection(several)).toBe(true);
            expect(namesList(refSeveral, false)).toBe(true);
        },
    );

    it(
        "the tag of a list's entries, also by a `type` it is written with",
        { tags: ["internal"] },
        () => {
            const list = tag("textList", ["a b"]);
            const letters = tag("sequence", [], { type: "letters" });
            const numbers = tag("sequence");
            const picks = tag("selectFromSequence", [], { type: "letters" });
            const group = tag("group", [tag("math")]);
            const { entryTagOf } = describer([
                list,
                letters,
                numbers,
                picks,
                group,
            ]);
            expect(entryTagOf(list)).toBe("text");
            expect(entryTagOf(letters)).toBe("text");
            expect(entryTagOf(numbers)).toBe("number");
            expect(entryTagOf(picks)).toBe("text");
            expect(entryTagOf(group)).toBeUndefined();
        },
    );
});
