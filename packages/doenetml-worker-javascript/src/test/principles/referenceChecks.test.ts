/**
 * Reference checks (`./referenceChecks.ts`): how a check is written into
 * the source, in a `<setup>`, and what it reads from the one core loaded
 * from that source, on both cores; and `showsOf` (`./shows.ts`) on both
 * cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import { lezerToDast } from "@doenet/parser";
import type { HeadlessCore } from "@doenet/utils";
import { headlessFactory, type CoreName } from "../utils/headless-cores";
import {
    diagnosticsInSource,
    REFERENCE_CHECK_PREFIX,
    readReference,
    siteKey,
    writeReferenceChecks,
    type ReferenceSite,
} from "./referenceChecks";
import { canonicalShows, shows, showsOf } from "./shows";
import { valueMatches } from "./values";

function write(doenetML: string, ...sites: ReferenceSite[]) {
    return writeReferenceChecks({
        doenetML,
        dast: lezerToDast(doenetML),
        sites,
    });
}

const name = (n: number) => `${REFERENCE_CHECK_PREFIX}${n}`;
const span = (n: number, ref: string) =>
    `<span name="${name(n)}">${ref}</span>`;

describe("writeReferenceChecks", () => {
    it("writes the references in a setup at the document's end, or in its <document>", () => {
        const written = write("<p>a</p>", { ref: "$x" }, { ref: "$y" });
        expect(written.doenetML).eq(
            `<p>a</p>\n<setup>${span(1, "$x")}${span(2, "$y")}</setup>`,
        );
        expect(written.paths.get(siteKey({ ref: "$y" }))).eq(name(2));
        expect(
            write("<document><p>a</p></document>\n", { ref: "$x" }).doenetML,
        ).eq(`<document><p>a</p><setup>${span(1, "$x")}</setup></document>\n`);
    });

    it("writes one span per reference and place, however often it is checked", () => {
        const written = write(
            '<section name="s"/>',
            { ref: "$x" },
            { ref: "$x" },
            { ref: "$x", at: "$s" },
        );
        expect([...written.paths.values()]).eqls([name(1), `s.${name(2)}`]);
    });

    it("writes them as the last child of what `at` names", () => {
        const doenetML =
            '<section name="s"><p name="q">a</p></section><p name="q">b</p>';
        const written = write(doenetML, { ref: "$q", at: "$s" });
        expect(written.doenetML).eq(
            `<section name="s"><p name="q">a</p><setup>${span(1, "$q")}</setup></section><p name="q">b</p>`,
        );
        expect(written.paths.get(siteKey({ ref: "$q", at: "$s" }))).eq(
            `s.${name(1)}`,
        );
        // A path's second name is inside its first.
        expect(write(doenetML, { ref: "$q", at: "$s.q" }).doenetML).eq(
            `<section name="s"><p name="q">a<setup>${span(1, "$q")}</setup></p></section><p name="q">b</p>`,
        );
        // A self-closing element gets content.
        expect(
            write('<section name="s"/>', { ref: "$x", at: "$s" }).doenetML,
        ).eq(`<section name="s"><setup>${span(1, "$x")}</setup></section>`);
    });

    it("writes them in a repeat's template, and picks the iteration by the path", () => {
        const doenetML =
            '<repeatForSequence name="r" from="1" to="3" valueName="v"><p>$v</p></repeatForSequence>';
        const written = write(doenetML, { ref: "$v", at: "$r[2]" });
        expect(written.doenetML).eq(
            `<repeatForSequence name="r" from="1" to="3" valueName="v"><p>$v</p><setup>${span(1, "$v")}</setup></repeatForSequence>`,
        );
        expect(written.paths.get(siteKey({ ref: "$v", at: "$r[2]" }))).eq(
            `r[2].${name(1)}`,
        );
    });

    it("maps an offset back to the case's source, or to null in injected text", () => {
        const doenetML =
            '<section name="s"/><p>a</p><section name="t">b</section>';
        const written = write(
            doenetML,
            { ref: "$x", at: "$s" },
            { ref: "$x", at: "$t" },
            { ref: "$x" },
        );
        // Before every injection.
        expect(written.toOriginal(1)).eq(1);
        // Each piece of the source after the injections is where it was.
        for (const piece of ["<p>a</p>", '<section name="t">b']) {
            expect(written.toOriginal(written.doenetML.indexOf(piece))).eq(
                doenetML.indexOf(piece),
            );
        }
        // The end of a self-closed element is where it was.
        const sEnd = '<section name="s"/>'.length;
        const sEndNow = written.doenetML.indexOf("</section>") + 10;
        expect(written.toOriginal(sEndNow)).eq(sEnd);
        // The document's end.
        expect(written.toOriginal(written.doenetML.length)).eq(doenetML.length);
        // Inside each setup.
        let at = -1;
        while ((at = written.doenetML.indexOf("<setup>", at + 1)) !== -1) {
            expect(written.toOriginal(at + 1)).eq(null);
        }
        expect(written.toOriginal(written.doenetML.length - 1)).eq(null);
        expect(written.injectedStart(written.doenetML.length - 1)).eq(
            doenetML.length,
        );
    });

    it("refuses a place written nowhere, and a document using its names", () => {
        expect(() => write("<p/>", { ref: "$x", at: "$nothing" })).toThrow(
            /names no element/,
        );
        expect(() => write(`<p name="${name(1)}"/>`, { ref: "$x" })).toThrow(
            /uses the name/,
        );
        // With no check, nothing is written, whatever the document's names.
        expect(write(`<p name="${name(1)}"/>`).doenetML).eq(
            `<p name="${name(1)}"/>`,
        );
    });
});

describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "reference checks in a <setup>",
    () => {
        for (const coreName of ["js", "cells"] as CoreName[]) {
            describe(`${coreName} core`, () => {
                const moveAction = coreName === "js" ? "movePoint" : "move";

                /** A core of `doenetML` with `sites` written in, and a
                 * reader of each site's value. */
                async function load(doenetML: string, sites: ReferenceSite[]) {
                    const written = write(doenetML, ...sites);
                    const core = await (
                        await headlessFactory(coreName)
                    ).create({ doenetML: written.doenetML });
                    return {
                        core,
                        written,
                        read: (site: ReferenceSite, on: HeadlessCore = core) =>
                            readReference(
                                on,
                                written.paths.get(siteKey(site))!,
                            ),
                    };
                }

                async function drag(
                    core: HeadlessCore,
                    path: string,
                    x: number,
                    y: number,
                ) {
                    const P = await core.resolvePath(path);
                    if (P.status !== "resolved") throw Error(`no ${path}`);
                    await core.dispatchAction({
                        componentIdx: P.component.componentIdx,
                        actionName: moveAction,
                        args: { x, y },
                    });
                }

                it("reads a property's value, live after an action, and leaves what the document shows", async () => {
                    const doenetML =
                        '<graph><point name="P">(1,2)</point></graph><p>a</p>';
                    const plain = await (
                        await headlessFactory(coreName)
                    ).create({ doenetML });
                    const before = shows(await plain.getFlatDast());
                    await plain.terminate();
                    const site = { ref: "$P.x" };
                    const { core, read } = await load(doenetML, [
                        site,
                        { ref: "$P" },
                    ]);
                    try {
                        // Whitespace aside: the setup comes after a line
                        // break.
                        expect(
                            canonicalShows(shows(await core.getFlatDast())),
                        ).eq(canonicalShows(before));
                        expect(valueMatches(1, await read(site))).eq(true);
                        await drag(core, "P", 3, 4);
                        expect(valueMatches(3, await read(site))).eq(true);
                        expect(
                            valueMatches("(3,4)", await read({ ref: "$P" })),
                        ).eq(true);
                    } finally {
                        await core.terminate();
                    }
                });

                it("gives a text reference as a text, so it is compared as text", async () => {
                    const site = { ref: "$t" };
                    const { core, read } = await load(
                        '<text name="t">a b</text>',
                        [site],
                    );
                    try {
                        const made = await read(site);
                        expect(made.map((m) => m.componentType)).eqls(["text"]);
                        expect(valueMatches("a b", made)).eq(true);
                        // As math, "ab" would be "a b".
                        expect(valueMatches("ab", made)).eq(false);
                    } finally {
                        await core.terminate();
                    }
                });

                it("reads a reference in a repeat's template per iteration, after a drag in one", async () => {
                    const at3 = { ref: "$P", at: "$r[3]" };
                    const at2 = { ref: "$P", at: "$r[2]" };
                    const { core, read } = await load(
                        '<repeatForSequence name="r" from="1" to="3" valueName="v"><graph><point name="P">($v, 0)</point></graph></repeatForSequence>',
                        [at3, at2, { ref: "$r[3].P" }],
                    );
                    try {
                        await drag(core, "r[3].P", 3, 8);
                        expect(valueMatches("(3,8)", await read(at3))).eq(true);
                        expect(valueMatches("(2,0)", await read(at2))).eq(true);
                        expect(
                            valueMatches(
                                "(3,8)",
                                await read({ ref: "$r[3].P" }),
                            ),
                        ).eq(true);
                    } finally {
                        await core.terminate();
                    }
                });

                it("resolves the reference from `at`, in a section, a <p> or a <graph>", async () => {
                    const sites = [
                        { ref: "$n", at: "$a" },
                        { ref: "$n", at: "$b" },
                        { ref: "$n", at: "$pa" },
                        { ref: "$Q", at: "$g" },
                    ];
                    const { core, read } = await load(
                        '<section name="a"><number name="n">1</number><p name="pa">x</p></section><section name="b"><number name="n">2</number></section><graph name="g"><point name="Q">(5,6)</point></graph>',
                        sites,
                    );
                    try {
                        expect(valueMatches(1, await read(sites[0]))).eq(true);
                        expect(valueMatches(2, await read(sites[1]))).eq(true);
                        expect(valueMatches(1, await read(sites[2]))).eq(true);
                        expect(valueMatches("(5,6)", await read(sites[3]))).eq(
                            true,
                        );
                    } finally {
                        await core.terminate();
                    }
                });

                it("leaves what the document shows when `at` names a container", async () => {
                    const doenetML =
                        '<section name="a"><text name="t">ab</text><p name="pa">x</p></section><graph name="g"><point name="Q">(5,6)</point></graph><repeatForSequence name="r" from="1" to="2" valueName="v"><p>$v</p></repeatForSequence><p>$t $Q</p>';
                    const plain = await (
                        await headlessFactory(coreName)
                    ).create({ doenetML });
                    const before = shows(await plain.getFlatDast());
                    await plain.terminate();
                    const sites = [
                        { ref: "$t", at: "$a" },
                        { ref: "$t", at: "$pa" },
                        { ref: "$Q", at: "$g" },
                        { ref: "$v", at: "$r[2]" },
                        { ref: "$t" },
                    ];
                    const { core, read } = await load(doenetML, sites);
                    try {
                        expect(
                            canonicalShows(shows(await core.getFlatDast())),
                        ).eq(canonicalShows(before));
                        expect(valueMatches("ab", await read(sites[0]))).eq(
                            true,
                        );
                        expect(valueMatches(2, await read(sites[3]))).eq(true);
                    } finally {
                        await core.terminate();
                    }
                });

                it("reads the same after a reload from the saved state, and a new load", async () => {
                    const doenetML =
                        '<graph><point name="P">(1,2)</point></graph>';
                    const site = { ref: "$P" };
                    const { core, written, read } = await load(doenetML, [
                        site,
                    ]);
                    const factory = await headlessFactory(coreName);
                    let reloaded: HeadlessCore | undefined;
                    let fresh: HeadlessCore | undefined;
                    try {
                        await drag(core, "P", -3, 5);
                        const savedState = await core.serializeState();
                        reloaded = await factory.create({
                            doenetML: written.doenetML,
                            savedState,
                        });
                        expect(
                            valueMatches("(-3,5)", await read(site, reloaded)),
                        ).eq(true);
                        fresh = await factory.create({
                            doenetML: written.doenetML,
                        });
                        expect(
                            valueMatches("(1,2)", await read(site, fresh)),
                        ).eq(true);
                    } finally {
                        await core.terminate();
                        await reloaded?.terminate();
                        await fresh?.terminate();
                    }
                });

                it("leaves out the diagnostics the injected text causes, and marks the others in the case's source", async () => {
                    // A reference to nothing, in a setup in the section and
                    // at the end, causes diagnostics that aren't the case's;
                    // the case's own, after the section's setup, are marked
                    // where the case wrote them.
                    const doenetML =
                        '<section name="s"><p>a</p></section><p>$nothing1</p><bogus/>';
                    const { core, written } = await load(doenetML, [
                        { ref: "$nothing2", at: "$s" },
                        { ref: "$nothing3" },
                    ]);
                    try {
                        const all = await core.getDiagnostics();
                        // The injected references do cause diagnostics.
                        expect(
                            all.filter((d) =>
                                (d.message ?? "").includes("nothing2"),
                            ).length,
                        ).toBeGreaterThan(0);
                        const found = await diagnosticsInSource(
                            core,
                            doenetML,
                            written,
                        );
                        expect(
                            found.some((d) => /nothing[23]/.test(d.message)),
                        ).eq(false);
                        expect(found.map((d) => d.marks).sort()).eqls(
                            ["$nothing1", "<bogus/>"].sort(),
                        );
                    } finally {
                        await core.terminate();
                    }
                });

                // `$ti` is the input's value, not its immediate value, so an
                // edit typed and not entered isn't in it. The cells core keeps
                // no separate immediate value, so there the edit reads as
                // entered: a known gap, #3277.
                (coreName === "cells" ? it.fails : it)(
                    "doesn't read an edit typed and not entered as entered",
                    async () => {
                        const site = { ref: "$ti" };
                        const { core, read } = await load(
                            '<textInput name="ti"/><p>$ti</p>',
                            [site],
                        );
                        try {
                            const ti = await core.resolvePath("ti");
                            if (ti.status !== "resolved") throw Error("no ti");
                            await core.dispatchAction({
                                componentIdx: ti.component.componentIdx,
                                actionName: "updateImmediateValue",
                                args: { text: "hello" },
                            });
                            expect(valueMatches("", await read(site))).eq(true);
                            expect(
                                canonicalShows(shows(await core.getFlatDast())),
                            ).eq("[hello]");
                        } finally {
                            await core.terminate();
                        }
                    },
                );
            });
        }
    },
);

describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
    "showsOf on both cores",
    () => {
        for (const coreName of ["js", "cells"] as CoreName[]) {
            it(`${coreName} core: reads a drawn component, and nothing for a group, which draws only its children, or what is hidden`, async () => {
                const core = await (
                    await headlessFactory(coreName)
                ).create({
                    doenetML:
                        '<group name="g"><text name="t">hi</text></group><p name="p">$t and $t</p><p hide name="h"><text name="u">z</text></p>',
                });
                try {
                    const flatDast = await core.getFlatDast();
                    const of = async (path: string) => {
                        const r = await core.resolvePath(path);
                        if (r.status !== "resolved") throw Error(`no ${path}`);
                        return showsOf(flatDast, r.component.componentIdx);
                    };
                    expect(await of("t")).eq("hi");
                    expect(await of("p")).eq("hi and hi");
                    expect(await of("g")).eq(null);
                    expect(await of("h")).eq(null);
                    expect(await of("u")).eq(null);
                } finally {
                    await core.terminate();
                }
            });
        }
    },
);
