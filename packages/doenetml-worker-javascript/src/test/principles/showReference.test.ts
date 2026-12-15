import { describe, expect, it } from "vitest";
import { lezerToDast } from "@doenet/parser";
import { headlessFactory, type CoreName } from "../utils/headless-cores";
import { canonicalShows, shows } from "./shows";
import { SHOW_REFERENCE_NAME, writeReferenceInSource } from "@doenet/utils";

function write(doenetML: string, ref: string, at?: string) {
    return writeReferenceInSource({
        doenetML,
        dast: lezerToDast(doenetML),
        ref,
        at,
    });
}

const span = (ref: string) =>
    `<span name="${SHOW_REFERENCE_NAME}">${ref}</span>`;

describe("writeReferenceInSource", () => {
    it("writes the reference at the document's end, or in its <document>", () => {
        expect(write("<p>a</p>", "$x")).eqls({
            doenetML: `<p>a</p>\n${span("$x")}`,
            path: SHOW_REFERENCE_NAME,
        });
        expect(write("<document><p>a</p></document>\n", "$x").doenetML).eq(
            `<document><p>a</p>${span("$x")}</document>\n`,
        );
    });

    it("writes it as the last child of what `at` names", () => {
        const doenetML =
            '<section name="s"><p name="q">a</p></section><p name="q">b</p>';
        expect(write(doenetML, "$q", "$s")).eqls({
            doenetML: `<section name="s"><p name="q">a</p>${span("$q")}</section><p name="q">b</p>`,
            path: `s.${SHOW_REFERENCE_NAME}`,
        });
        // A path's second name is inside its first.
        expect(write(doenetML, "$q", "$s.q").doenetML).eq(
            `<section name="s"><p name="q">a${span("$q")}</p></section><p name="q">b</p>`,
        );
        // A self-closing element gets content.
        expect(write('<section name="s"/>', "$x", "$s").doenetML).eq(
            `<section name="s">${span("$x")}</section>`,
        );
    });

    it("writes it in a repeat's template, and picks the iteration by the path", () => {
        const doenetML =
            '<repeatForSequence name="r" from="1" to="3" valueName="v"><p>$v</p></repeatForSequence>';
        expect(write(doenetML, "$v", "$r[2]")).eqls({
            doenetML: `<repeatForSequence name="r" from="1" to="3" valueName="v"><p>$v</p>${span("$v")}</repeatForSequence>`,
            path: `r[2].${SHOW_REFERENCE_NAME}`,
        });
    });

    it("refuses a place written nowhere, and a document using its name", () => {
        expect(() => write("<p/>", "$x", "$nothing")).toThrow(
            /names no element/,
        );
        expect(() => write(`<p name="${SHOW_REFERENCE_NAME}"/>`, "$x")).toThrow(
            /uses the name/,
        );
    });
});

describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "showReference",
    () => {
        for (const coreName of ["js", "cells"] as CoreName[]) {
            describe(`${coreName} core`, () => {
                async function load(doenetML: string) {
                    return (await headlessFactory(coreName)).create({
                        doenetML,
                    });
                }

                it("shows a property, with its value, and leaves the document as it was", async () => {
                    const core = await load(
                        '<graph><point name="P">(1,2)</point></graph>',
                    );
                    try {
                        const before = shows(await core.getFlatDast());
                        const shown = await core.showReference("$P.x");
                        expect(shows(shown)).eq("1");
                        expect(shown.components.map((c) => c.value)).eqls([1]);
                        expect(shows(await core.getFlatDast())).eq(before);
                        const P = await core.resolvePath("P");
                        expect(P.status).eq("resolved");
                    } finally {
                        await core.terminate();
                    }
                });

                it("shows the document as it stands, after an action", async () => {
                    const core = await load(
                        '<graph><point name="P">(1,2)</point></graph>',
                    );
                    try {
                        const P = await core.resolvePath("P");
                        if (P.status !== "resolved") throw Error("no P");
                        await core.dispatchAction({
                            componentIdx: P.component.componentIdx,
                            actionName:
                                coreName === "js" ? "movePoint" : "move",
                            args: { x: 3, y: 4 },
                        });
                        expect(
                            canonicalShows(
                                shows(await core.showReference("$P")),
                            ),
                        ).eq("(34)");
                    } finally {
                        await core.terminate();
                    }
                });

                // Read from the saved state, as a reload restores it: an
                // edit typed and not entered reads as entered (SAVING-2.4).
                it("reads an edit typed and not entered as entered", async () => {
                    const core = await load('<textInput name="ti"/>');
                    try {
                        const ti = await core.resolvePath("ti");
                        if (ti.status !== "resolved") throw Error("no ti");
                        await core.dispatchAction({
                            componentIdx: ti.component.componentIdx,
                            actionName: "updateImmediateValue",
                            args: { text: "hello" },
                        });
                        expect(shows(await core.showReference("$ti"))).eq(
                            "hello",
                        );
                    } finally {
                        await core.terminate();
                    }
                });

                // Written in a repeat's template, the span is in every
                // iteration, and the JavaScript core's second core loses what
                // was done in the iterations after the first (the first
                // keeps it): a known gap, in `docs/tags/README.md`'s limits.
                // The cells core keeps it.
                (coreName === "js" ? it.fails : it)(
                    "keeps the state of a repeat's iterations when `at` is in the repeat",
                    async () => {
                        const core = await load(
                            '<repeatForSequence name="r" from="1" to="3" valueName="v"><graph><point name="P">($v, 0)</point></graph></repeatForSequence>',
                        );
                        try {
                            const P = await core.resolvePath("r[3].P");
                            if (P.status !== "resolved") throw Error("no P");
                            await core.dispatchAction({
                                componentIdx: P.component.componentIdx,
                                actionName:
                                    coreName === "js" ? "movePoint" : "move",
                                args: { x: 3, y: 8 },
                            });
                            expect(
                                canonicalShows(
                                    shows(await core.showReference("$r[3].P")),
                                ),
                            ).eq("(38)");
                            expect(
                                canonicalShows(
                                    shows(
                                        await core.showReference("$P", "$r[3]"),
                                    ),
                                ),
                            ).eq("(38)");
                        } finally {
                            await core.terminate();
                        }
                    },
                );

                it("resolves the reference from `at`", async () => {
                    const core = await load(
                        '<section name="a"><number name="n">1</number></section><section name="b"><number name="n">2</number></section>',
                    );
                    try {
                        expect(shows(await core.showReference("$n", "$a"))).eq(
                            "1",
                        );
                        expect(shows(await core.showReference("$n", "$b"))).eq(
                            "2",
                        );
                    } finally {
                        await core.terminate();
                    }
                });
            });
        }
    },
);
