/**
 * What an orbital diagram draws (`./orbitalDiagrams.ts`), on props written by
 * hand in the form the cores send them, and through the case runner on both
 * cores.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDastElement } from "@doenet/utils";
import type { CoreName } from "../utils/headless-cores";
import {
    describeOrbitalDiagram,
    orbitalDiagramDifferences,
    orbitalsProblems,
} from "./orbitalDiagrams";
import { runCase } from "./runCase";

const sent = [
    { orbitalText: "1s", boxes: ["UD"] },
    { orbitalText: "2p", boxes: ["U", ""] },
];
const orbitals = [
    { label: "1s", boxes: ["UD"] },
    { label: "2p", boxes: ["U", ""] },
];

function element(
    name: string,
    props: Record<string, unknown>,
): HeadlessFlatDastElement {
    return {
        type: "element",
        name,
        attributes: {},
        children: [],
        data: { id: 1, props },
    };
}

describe("describeOrbitalDiagram", () => {
    it("describes the rows sent, from the bottom up", () => {
        expect(
            describeOrbitalDiagram(element("orbitalDiagram", { value: sent })),
        ).toEqual({ kind: "orbitalDiagram", orbitals });
    });

    it("has no rows when none are sent, and describes nothing else", () => {
        for (const props of [{}, { value: "" }, { value: null }]) {
            expect(
                describeOrbitalDiagram(element("orbitalDiagram", props)),
            ).toEqual({ kind: "orbitalDiagram", orbitals: undefined });
        }
        expect(describeOrbitalDiagram(element("text", {}))).toBeNull();
    });

    it("names what differs: a box, a label, how many rows, or none sent", () => {
        const drawn = describeOrbitalDiagram(
            element("orbitalDiagram", { value: sent }),
        )!;
        const differ = (want: unknown) =>
            orbitalDiagramDifferences({ orbitals: want }, drawn);
        expect(differ(orbitals)).toEqual([]);
        expect(
            differ([orbitals[0], { label: "2p", boxes: ["U", "U"] }]),
        ).toEqual([
            'orbitals: "1s [UD], 2p [U][]", expected "1s [UD], 2p [U][U]"',
        ]);
        expect(
            differ([{ label: "", boxes: ["UD"] }, orbitals[1]]),
        ).toHaveLength(1);
        expect(differ([orbitals[0]])).toHaveLength(1);
        expect(
            orbitalDiagramDifferences(
                { orbitals },
                { kind: "orbitalDiagram", orbitals: undefined },
            ),
        ).toEqual(['orbitals: not sent, expected "1s [UD], 2p [U][]"']);
        expect(orbitalDiagramDifferences({ kind: "text" }, drawn)).toHaveLength(
            1,
        );
        expect(orbitalDiagramDifferences({ text: "a" }, drawn)).toEqual([
            "it is drawn as an orbitalDiagram, which has no text",
        ]);
    });

    it("refuses orbitals of another form", () => {
        expect(orbitalsProblems(orbitals)).toEqual([]);
        for (const bad of [
            "1s",
            [{ label: "1s" }],
            [{ label: "1s", boxes: "UD" }],
            [{ label: "1s", boxes: [1] }],
            [{ label: "1s", boxes: [], box: 1 }],
        ]) {
            expect(orbitalsProblems(bad)).toHaveLength(1);
        }
    });
});

describe.each(["js", "cells"] as CoreName[])(
    "renders an orbital diagram (%s)",
    (core) => {
        it("compares the rows drawn, from the bottom up", async () => {
            const run = async (boxes: string[]) =>
                (
                    await runCase(
                        {
                            doenetML:
                                '<orbitalDiagram name="o" labels="1s 2p">(ud) (u, )</orbitalDiagram>',
                            expect: {
                                renders: {
                                    o: {
                                        kind: "orbitalDiagram",
                                        orbitals: [
                                            { label: "1s", boxes: ["UD"] },
                                            { label: "2p", boxes },
                                        ],
                                    },
                                },
                            },
                        },
                        core,
                    )
                ).join("\n");
            expect(await run(["U", ""])).toBe("");
            expect(await run(["U", "D"])).toBe(
                'after the load: renders o: orbitals: "1s [UD], 2p [U][]", expected "1s [UD], 2p [U][D]"',
            );
        });
    },
);
