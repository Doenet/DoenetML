import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";
import me from "math-expressions";
import {
    calculateSequenceParameters,
    returnSequenceValueForIndex,
} from "../../utils/sequence";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    componentOrListEntry,
    childrenAsPresented,
} from "../utils/list-entries";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Sequence tag tests @group1", async () => {
    it("number sequence, no parameters", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(10);
        for (let i = 0; i < 10; i++) {
            expect(children[i].stateValues.value).eq(i + 1);
        }
    });

    it("number sequence, just from", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence from="-4"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(10);
        for (let i = 0; i < 10; i++) {
            expect(children[i].stateValues.value).eq(i - 4);
        }
    });

    it("number sequence, just to", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence to="3"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(3);
        for (let i = 0; i < 3; i++) {
            expect(children[i].stateValues.value).eq(3 + i - 2);
        }
    });

    it("number sequence, just step", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence step="-2"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(10);
        for (let i = 0; i < 10; i++) {
            expect(children[i].stateValues.value).eq(1 + i * -2);
        }
    });

    it("number sequence, just length", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence length="5"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(5);
        for (let i = 0; i < 5; i++) {
            expect(children[i].stateValues.value).eq(1 + i);
        }
    });

    it("number sequence, from and to", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence from="-3" to="4"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        for (let i = 0; i < 8; i++) {
            expect(children[i].stateValues.value).eq(-3 + i);
        }
    });

    it(
        "number sequence, from and to, not matching",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="-3" to="4.1"/></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(8);
            for (let i = 0; i < 8; i++) {
                expect(children[i].stateValues.value).eq(-3 + i);
            }
        },
    );

    it(
        "number sequence, from and to, adjust for round-off error",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="1" to="(0.1+0.7)*10"/></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(8);
            for (let i = 0; i < 8; i++) {
                expect(children[i].stateValues.value).eq(i + 1);
            }
        },
    );

    it(
        "math sequence, from and to, adjust for round-off error",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence type="math" from="1" to="(0.1+0.7)*10"/></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(8);
            for (let i = 0; i < 8; i++) {
                expect(children[i].stateValues.value.tree).eq(i + 1);
            }
        },
    );

    it("number sequence, from and step", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence from="2" step="-4"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(10);
        for (let i = 0; i < 10; i++) {
            expect(children[i].stateValues.value).eq(2 + i * -4);
        }
    });

    it("number sequence, from and length", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence from="11" length="3"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(3);
        for (let i = 0; i < 3; i++) {
            expect(children[i].stateValues.value).eq(11 + i);
        }
    });

    it("number sequence, to and step", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence to="21" step="3"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        for (let i = 0; i < 7; i++) {
            expect(children[i].stateValues.value).eq(21 + 3 * (i - 6));
        }
    });

    it(
        "number sequence, to and step, adjust for round-off error",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence to="1.4" step="0.1"/></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(5);
            for (let i = 0; i < 5; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - (1 + i * 0.1)),
                ).lessThan(1e-14);
            }
        },
    );

    it(
        "math sequence, to and step, adjust for round-off error",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence type="math" to="1.4" step="0.1"/></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(5);
            for (let i = 0; i < 5; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - (1 + i * 0.1)),
                ).lessThan(1e-14);
            }
        },
    );

    it("number sequence, to and length", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence to="-8" length="4"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(4);
        for (let i = 0; i < 4; i++) {
            expect(children[i].stateValues.value).eq(-8 + (i - 3));
        }
    });

    it("number sequence, step and length", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence step="5" length="6"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(6);
        for (let i = 0; i < 6; i++) {
            expect(children[i].stateValues.value).eq(1 + 5 * i);
        }
    });

    it(
        "number sequence, from, to, and step",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="9" to="2" step="-2" /></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(4);
            for (let i = 0; i < 4; i++) {
                expect(children[i].stateValues.value).eq(9 - 2 * i);
            }
        },
    );

    it(
        "number sequence, from, to, and step, adjust for round-off errors",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="0.2" to="0.5" step="0.1" /></p>
    `,
            });

            let sequence = [0.2, 0.3, 0.4, 0.5];

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(4);
            for (let i = 0; i < 4; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - sequence[i]),
                ).lessThan(1e-14);
            }
        },
    );

    it(
        "math sequence, from, to, and step, adjust for round-off errors",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence type="math" from="0.2" to="0.5" step="0.1" /></p>
    `,
            });

            let sequence = [0.2, 0.3, 0.4, 0.5];

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(4);
            for (let i = 0; i < 4; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - sequence[i]),
                ).lessThan(1e-14);
            }
        },
    );

    it(
        "number sequence, from, to, and length",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="-5" to="5" length="6" /></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(6);
            for (let i = 0; i < 6; i++) {
                expect(children[i].stateValues.value).eq(-5 + 2 * i);
            }
        },
    );

    it(
        "number sequence, from, step, and length",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="8" step="-2" length="5" /></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(5);
            for (let i = 0; i < 5; i++) {
                expect(children[i].stateValues.value).eq(8 - 2 * i);
            }
        },
    );

    it(
        "number sequence, to, step, and length",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence to="8" step="-2" length="5" /></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(5);
            for (let i = 0; i < 5; i++) {
                expect(children[i].stateValues.value).eq(8 - 2 * (i - 4));
            }
        },
    );

    it("letters sequence, lowercase", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="letters" from="c" to="Q" length="5" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(5);
        expect(children[0].stateValues.value).eq("c");
        expect(children[1].stateValues.value).eq("f");
        expect(children[2].stateValues.value).eq("i");
        expect(children[3].stateValues.value).eq("l");
        expect(children[4].stateValues.value).eq("o");
    });

    it("letters sequence, uppercase", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="letters" from="Y" to="f" step="-4" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(5);
        expect(children[0].stateValues.value).eq("Y");
        expect(children[1].stateValues.value).eq("U");
        expect(children[2].stateValues.value).eq("Q");
        expect(children[3].stateValues.value).eq("M");
        expect(children[4].stateValues.value).eq("I");
    });

    it("letters sequence, multicharacter", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="letters" from="aZ" step="3" length="4" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(4);
        expect(children[0].stateValues.value).eq("az");
        expect(children[1].stateValues.value).eq("bc");
        expect(children[2].stateValues.value).eq("bf");
        expect(children[3].stateValues.value).eq("bi");
    });

    it("letters sequence, stays valid", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="letters" to="q" step="3" length="10" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(6);
        expect(children[0].stateValues.value).eq("b");
        expect(children[1].stateValues.value).eq("e");
        expect(children[2].stateValues.value).eq("h");
        expect(children[3].stateValues.value).eq("k");
        expect(children[4].stateValues.value).eq("n");
        expect(children[5].stateValues.value).eq("q");
    });

    it("letters sequence, no parameters", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="letters"/></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(10);
        expect(children[0].stateValues.value).eq("a");
        expect(children[1].stateValues.value).eq("b");
        expect(children[2].stateValues.value).eq("c");
        expect(children[3].stateValues.value).eq("d");
        expect(children[4].stateValues.value).eq("e");
        expect(children[5].stateValues.value).eq("f");
        expect(children[6].stateValues.value).eq("g");
        expect(children[7].stateValues.value).eq("h");
        expect(children[8].stateValues.value).eq("i");
        expect(children[9].stateValues.value).eq("j");
    });

    it("math sequence, calculate step", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="math" from="3x" to="3y" length="4" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(4);
        expect(children[0].stateValues.value.tree).eqls(["*", 3, "x"]);
        expect(children[1].stateValues.value.tree).eqls([
            "+",
            ["*", 2, "x"],
            "y",
        ]);
        expect(children[2].stateValues.value.tree).eqls([
            "+",
            "x",
            ["*", 2, "y"],
        ]);
        expect(children[3].stateValues.value.tree).eqls(["*", 3, "y"]);
    });

    it("number sequence, excludes", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence from="-1" length="10" exclude="$exclude2  0 6" /></p>
    <p>Also exclude: <mathInput name="exclude2" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        let ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 7) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(i - 1);
            ind++;
        }

        // also exclude 7
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("exclude2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 7 || i == 8) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(i - 1);
            ind++;
        }

        // also exclude 6 twice
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("exclude2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 7) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(i - 1);
            ind++;
        }

        // also exclude 12
        await updateMathInputValue({
            latex: "12",
            componentIdx: await resolvePathToNodeIdx("exclude2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 7) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(i - 1);
            ind++;
        }

        // also exclude 3
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("exclude2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 7 || i == 4) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(i - 1);
            ind++;
        }

        // don't exclude anything else
        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("exclude2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 7) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(i - 1);
            ind++;
        }
    });

    it(
        "number sequence, excludes, adjust for round-off errors",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from='.1' to=' .8' step=' .1' exclude='.3 .6 .7' /></p>
    `,
            });

            let sequence = [0.1, 0.2, 0.4, 0.5, 0.8];

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(5);
            for (let i = 0; i < 5; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - sequence[i]),
                ).lessThan(1e-14);
            }
        },
    );

    it("letters sequence, excludes", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="letters" length="10" exclude="$e  b f" /></p>
    <p>Also exclude: <textInput name="e" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        let ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(
                String.fromCharCode(97 + i),
            );
            ind++;
        }

        // also exclude i
        await updateTextInputValue({
            text: "i",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5 || i == 8) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(
                String.fromCharCode(97 + i),
            );
            ind++;
        }

        // also exclude f twice
        await updateTextInputValue({
            text: "f",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(
                String.fromCharCode(97 + i),
            );
            ind++;
        }

        // also exclude l
        await updateTextInputValue({
            text: "l",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(
                String.fromCharCode(97 + i),
            );
            ind++;
        }

        // also exclude C
        await updateTextInputValue({
            text: "C",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5 || i == 2) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(
                String.fromCharCode(97 + i),
            );
            ind++;
        }

        // don't exclude anything else
        await updateTextInputValue({
            text: "",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(children[ind].stateValues.value).eq(
                String.fromCharCode(97 + i),
            );
            ind++;
        }
    });

    it("math sequence, excludes", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence type="math" length="10" from="x" step="x" exclude="2x 6x  $e" /></p>
    <p>Also exclude: <mathInput name="e" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        let ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(
                me
                    .fromAst(children[ind].stateValues.value)
                    .equals(me.fromText((1 + i).toString() + "x")),
            ).eq(true);
            ind++;
        }

        // also exclude 9x
        await updateMathInputValue({
            latex: "9x",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5 || i == 8) {
                continue;
            }
            expect(
                me
                    .fromAst(children[ind].stateValues.value)
                    .equals(me.fromText((1 + i).toString() + "x")),
            ).eq(true);
            ind++;
        }

        // also exclude 6x twice
        await updateMathInputValue({
            latex: "6x",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(
                me
                    .fromAst(children[ind].stateValues.value)
                    .equals(me.fromText((1 + i).toString() + "x")),
            ).eq(true);
            ind++;
        }

        // also exclude 12x
        await updateMathInputValue({
            latex: "12x",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(
                me
                    .fromAst(children[ind].stateValues.value)
                    .equals(me.fromText((1 + i).toString() + "x")),
            ).eq(true);
            ind++;
        }

        // also exclude 3x
        await updateMathInputValue({
            latex: "3x",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(7);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5 || i == 2) {
                continue;
            }
            expect(
                me
                    .fromAst(children[ind].stateValues.value)
                    .equals(me.fromText((1 + i).toString() + "x")),
            ).eq(true);
            ind++;
        }

        // don't exclude anything else
        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("e"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(8);
        ind = 0;
        for (let i = 0; i < 10; i++) {
            if (i == 1 || i == 5) {
                continue;
            }
            expect(
                me
                    .fromAst(children[ind].stateValues.value)
                    .equals(me.fromText((1 + i).toString() + "x")),
            ).eq(true);
            ind++;
        }
    });

    it(
        "math sequence, excludes, adjust for round-off errors",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence type="math" from='.1' to=' .8' step=' .1' exclude='.3 .6 .7' /></p>
    `,
            });

            let sequence = [0.1, 0.2, 0.4, 0.5, 0.8];

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(5);
            for (let i = 0; i < 5; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - sequence[i]),
                ).lessThan(1e-14);
            }
        },
    );

    it(
        "sequence of decimals rounds on display",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence step="0.1" from="0" to="1" /></p>
    `,
            });

            // Round when displaying to show 10ths correctly
            // But, don't round internally
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(11);

            for (let i = 0; i < 11; i++) {
                // Note: i/10 is rounded to have one decimal
                // but 0.1*i can have extra decimals due to round-off errors
                expect(children[i].stateValues.valueForDisplay).eq(i / 10);
                expect(children[i].stateValues.value).eq(0.1 * i);
            }
        },
    );

    it("sequence with number operators", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="n">5</math>
    <number name="m">10</number>
    <p name="p"><sequence from="$min" to="$max"/></p>
    <number name="min">
      <min>$n<number>11</number></min>
    </number>
    <number name="max">
      <max><math>$m+3</math><number>11</number></max>
    </number>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(9);

        for (let i = 0; i < 9; i++) {
            expect(children[i].stateValues.valueForDisplay).eq(i + 5);
            expect(children[i].stateValues.value).eq(i + 5);
        }
    });

    it("initially invalid to", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <mathInput name="n"/>
  <p name="p"><sequence name="seq" from="2" to="$n" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("seq")].stateValues
                .validSequence,
        ).eq(false);
        let children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(0);

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        children = childrenAsPresented(
            core,
            stateVariables,
            await resolvePathToNodeIdx("p"),
        );
        expect(children.length).eq(1);
        expect(children[0].stateValues.value).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("seq")].stateValues
                .validSequence,
        ).eq(true);
    });

    it("number sequence, excluding every 3 plus another", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p"><sequence name="every3" hide from="2" to="10" step="3" /><sequence from="1" to="10" exclude="$every3 9" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("1, 3, 4, 6, 7, 10");
    });

    it("number sequence, excluding from different sources", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="e1">4 6</mathList><numberList name="e2">2 8</numberList><number name="e3">7</number>
    <p name="p"><sequence from="1" to="10" exclude="$e1 $e2 $e3" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("1, 3, 5, 9, 10");
    });

    it("sequences hide dynamically", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <booleanInput name='h1' prefill="false" >
      <label>Hide first sequence</label>
    </booleanInput>
    <booleanInput name='h2' prefill="true" >
      <label>Hide second sequence</label>
    </booleanInput>
    <p>Length of sequence 1: <mathInput name="n1" prefill="4" /></p>
    <p>Length of sequence 2: <mathInput name="n2" prefill="4" /></p>

    <p name="s1">sequence 1: <sequence hide="$h1" length="$n1" /></p>
    <p name="s2">sequence 2: <sequence hide="$h2" length="$n2" /></p>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: 1, 2, 3, 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: ");

        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("n1"),
            core,
        });
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("n2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: 1, 2, 3, 4, 5, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: ");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("h1"),
            core,
        });
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("h2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: 1, 2, 3, 4, 5, 6");

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("n1"),
            core,
        });
        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("n2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: 1, 2, 3, 4, 5, 6, 7, 8");

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("h1"),
            core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("h2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: 1, 2, 3, 4, 5, 6, 7, 8");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: ");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n1"),
            core,
        });
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: 1, 2, 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: ");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("h1"),
            core,
        });
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("h2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: 1, 2, 3");

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n1"),
            core,
        });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("s1")].stateValues.text,
        ).eq("sequence 1: ");
        expect(
            stateVariables[await resolvePathToNodeIdx("s2")].stateValues.text,
        ).eq("sequence 2: 1, 2, 3, 4");
    });

    it("sequence fixed by default", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>From: <mathInput name="from" prefill="1" /></p>
    <p>Step: <mathInput name="step" prefill="2" /></p>

    <p name="theList"><sequence name="s" from="$from" step="$step" to="7" /></p>

    <p>Change first: <mathInput name="a2" bindValueTo="$s[1]" /></p>
    <p>Change second: <mathInput name="b2" bindValueTo="$s[2]" /></p>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(3);

        await updateMathInputValue({
            latex: "21",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(3);

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(3);

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("from"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(6);

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(6);

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 6");

        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq("＿");

        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq("＿");

        await updateMathInputValue({
            latex: "41",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(4);
        // past the end there is no entry to take the value, so the input goes
        // on showing nothing, as one bound to `$l[5]` of a three-number
        // `<numberList>` does (`value_references.test.ts`)
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq("＿");
    });

    it("can override fixed property", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>From: <mathInput name="from" prefill="1" /></p>
    <p>Step: <mathInput name="step" prefill="2" /></p>
    <p>Fixed: <booleanInput name="fx" /></p>

    <p name="theList"><sequence name="s" from="$from" step="$step" to="7" fixed="$fx" /></p>

    <p>Change first: <mathInput name="a2" bindValueTo="$s[1]" /></p>
    <p>Change second: <mathInput name="b2" bindValueTo="$s[2]" /></p>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");

        await updateMathInputValue({
            latex: "21",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("21, 3, 5, 7");

        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("21, 0, 5, 7");

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("from"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 6");

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("8, 6");

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("8, 2");

        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");

        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("9");

        await updateMathInputValue({
            latex: "41",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("9");

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("fx"),
            core,
        });

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 5, 6, 7");

        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 5, 6, 7");

        await updateMathInputValue({
            latex: "41",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 5, 6, 7");

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("fx"),
            core,
        });

        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("9, 5, 6, 7");

        await updateMathInputValue({
            latex: "41",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("9, 41, 6, 7");
    });

    it("unlinked copies are not fixed", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>From: <mathInput name="from" prefill="1" /></p>
    <p>Step: <mathInput name="step" prefill="2" /></p>

    <p name="theList"><sequence name="s" from="$from" step="$step" to="7" /></p>


    <p>Change first: <mathInput name="a2"> <number copy="$s[1]" name="a" /></mathInput></p>
    <p>Change second: <mathInput name="b2" > <number copy="$s[2]" name="b" /></mathInput></p>

    <p>Copy of a2: <math extend="$a2" name="a3" /></p>
    <p>Copy of b2: <math extend="$b2" name="b3" /></p>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(1);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(3);

        await updateMathInputValue({
            latex: "21",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(21);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(21);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(3);

        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("1, 3, 5, 7");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(21);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(21);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(0);

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("from"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(21);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(21);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(0);

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(8);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(8);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(0);

        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(8);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(8);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(0);

        await updateMathInputValue({
            latex: "9",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(9);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(9);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(0);

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(9);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(9);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(2);

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("from"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(9);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(9);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(2);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(2);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("step"),
            core,
        });
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("from"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("0, 3, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(2);

        await updateMathInputValue({
            latex: "8",
            componentIdx: await resolvePathToNodeIdx("a2"),
            core,
        });
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("b2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("theList")].stateValues
                .text,
        ).eq("0, 3, 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("a2")].stateValues.value
                .tree,
        ).eq(8);
        expect(
            stateVariables[await resolvePathToNodeIdx("b2")].stateValues.value
                .tree,
        ).eq(7);
        expect(
            stateVariables[await resolvePathToNodeIdx("a3")].stateValues.value
                .tree,
        ).eq(8);
        expect(
            stateVariables[await resolvePathToNodeIdx("b3")].stateValues.value
                .tree,
        ).eq(7);
    });

    it(
        "number sequence, from and to using strings with operators",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="2-5" to="3+1"/></p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(8);
            for (let i = 0; i < 8; i++) {
                expect(children[i].stateValues.value).eq(-3 + i);
            }
        },
    );

    it(
        "number sequence, excludes with operators from macros",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <number name="n1">2</number>
    <number name="n2">6</number>
    <p name="p"><sequence from="0" to="8" exclude="$n1 $n2-$n1 $n2/$n1 $n2+1" /></p>
    `,
            });

            let nums = [0, 1, 5, 6, 8];

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(nums.length);
            for (let [ind, child] of children.entries()) {
                expect(child.stateValues.value).eq(nums[ind]);
            }
        },
    );

    it("warnings", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <sequence length="-1"/>
    <sequence step="x"/>
    <sequence type="letters" step="x" />
    <sequence from="y" />
    <sequence type="letters" from="1" />
    <sequence type="math" from="$nan" />
    <sequence to="y" />
    <sequence type="letters" to="1" />
    <sequence type="math" to="$nan" />

    <number name="nan" />
    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.infos.length).eq(9);

        expect(diagnosticsByType.infos[0].message).contain(
            `Invalid length of sequence.  Must be a non-negative integer`,
        );
        expect(diagnosticsByType.infos[0].position.start.line).eq(2);
        expect(diagnosticsByType.infos[0].position.start.column).eq(5);
        expect(diagnosticsByType.infos[0].position.end.line).eq(2);
        expect(diagnosticsByType.infos[0].position.end.column).eq(28);

        expect(diagnosticsByType.infos[1].message).contain(
            `Invalid step of sequence.  Must be a number for sequence of type number`,
        );
        expect(diagnosticsByType.infos[1].position.start.line).eq(3);
        expect(diagnosticsByType.infos[1].position.start.column).eq(5);
        expect(diagnosticsByType.infos[1].position.end.line).eq(3);
        expect(diagnosticsByType.infos[1].position.end.column).eq(25);

        expect(diagnosticsByType.infos[2].message).contain(
            `Invalid step of sequence.  Must be a number for sequence of type letters`,
        );
        expect(diagnosticsByType.infos[2].position.start.line).eq(4);
        expect(diagnosticsByType.infos[2].position.start.column).eq(5);
        expect(diagnosticsByType.infos[2].position.end.line).eq(4);
        expect(diagnosticsByType.infos[2].position.end.column).eq(41);

        expect(diagnosticsByType.infos[3].message).contain(
            `Invalid "from" of number sequence.  Must be a number`,
        );
        expect(diagnosticsByType.infos[3].position.start.line).eq(5);
        expect(diagnosticsByType.infos[3].position.start.column).eq(5);
        expect(diagnosticsByType.infos[3].position.end.line).eq(5);
        expect(diagnosticsByType.infos[3].position.end.column).eq(26);

        expect(diagnosticsByType.infos[4].message).contain(
            `Invalid "from" of letters sequence.  Must be a letter combination`,
        );
        expect(diagnosticsByType.infos[4].position.start.line).eq(6);
        expect(diagnosticsByType.infos[4].position.start.column).eq(5);
        expect(diagnosticsByType.infos[4].position.end.line).eq(6);
        expect(diagnosticsByType.infos[4].position.end.column).eq(41);

        expect(diagnosticsByType.infos[5].message).contain(
            `Invalid "from" of sequence`,
        );
        expect(diagnosticsByType.infos[5].position.start.line).eq(7);
        expect(diagnosticsByType.infos[5].position.start.column).eq(5);
        expect(diagnosticsByType.infos[5].position.end.line).eq(7);
        expect(diagnosticsByType.infos[5].position.end.column).eq(41);

        expect(diagnosticsByType.infos[6].message).contain(
            `Invalid "to" of number sequence.  Must be a number.`,
        );
        expect(diagnosticsByType.infos[6].position.start.line).eq(8);
        expect(diagnosticsByType.infos[6].position.start.column).eq(5);
        expect(diagnosticsByType.infos[6].position.end.line).eq(8);
        expect(diagnosticsByType.infos[6].position.end.column).eq(24);

        expect(diagnosticsByType.infos[7].message).contain(
            `Invalid "to" of letters sequence.  Must be a letter combination`,
        );
        expect(diagnosticsByType.infos[7].position.start.line).eq(9);
        expect(diagnosticsByType.infos[7].position.start.column).eq(5);
        expect(diagnosticsByType.infos[7].position.end.line).eq(9);
        expect(diagnosticsByType.infos[7].position.end.column).eq(39);

        expect(diagnosticsByType.infos[8].message).contain(
            `Invalid "to" of sequence`,
        );
        expect(diagnosticsByType.infos[8].position.start.line).eq(10);
        expect(diagnosticsByType.infos[8].position.start.column).eq(5);
        expect(diagnosticsByType.infos[8].position.end.line).eq(10);
        expect(diagnosticsByType.infos[8].position.end.column).eq(39);
    });

    it("sequence displays as list by default", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="pdefault"><sequence name="default" /></p>
    <p name="pnocommas"><sequence asList="false" name="nocommas" /></p>
    <p name="pwithcommas"><sequence asList name="withcommas" /></p>
    <p name="pdefault2">$default</p>
    <p name="pnocommas2">$nocommas</p>
    <p name="pwithcommas2">$withcommas</p>
    <p name="pnocommas3"><sequence extend="$default" asList="false" /></p>
    <p name="pnocommas3a"><sequence extend="$withcommas" asList="false" /></p>
    <p name="pwithcommas3"><sequence extend="$nocommas" asList="true" /></p>
    <p name="pdefault4" extend="$pdefault" />
    <p name="pnocommas4" extend="$pnocommas" />
    <p name="pwithcommas4" extend="$pwithcommas" />
    <p name="pdefault5" extend="$pdefault2" />
    <p name="pnocommas5" extend="$pnocommas2" />
    <p name="pwithcommas5" extend="$pwithcommas2" />
    <p name="pnocommas6" extend="$pnocommas3" />
    <p name="pnocommas6a" extend="$pnocommas3a" />
    <p name="pwithcommas6" extend="$pwithcommas3" />

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("pdefault")].stateValues
                .text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdefault2")].stateValues
                .text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdefault4")].stateValues
                .text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pdefault5")].stateValues
                .text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas")].stateValues
                .text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas2")].stateValues
                .text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas3")].stateValues
                .text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas3a")]
                .stateValues.text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas4")].stateValues
                .text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas5")].stateValues
                .text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas6")].stateValues
                .text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pnocommas6a")]
                .stateValues.text,
        ).eq("12345678910");
        expect(
            stateVariables[await resolvePathToNodeIdx("pwithcommas")]
                .stateValues.text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pwithcommas2")]
                .stateValues.text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pwithcommas3")]
                .stateValues.text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pwithcommas4")]
                .stateValues.text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pwithcommas5")]
                .stateValues.text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
        expect(
            stateVariables[await resolvePathToNodeIdx("pwithcommas6")]
                .stateValues.text,
        ).eq("1, 2, 3, 4, 5, 6, 7, 8, 9, 10");
    });

    it("rounding", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p><sequence name="s1" from="10.12345" length="3" step="0.03257" displayDigits="10" /></p>
    <p><sequence name="s2" from="10.12345" length="3" step="0.03257" displayDigits="3" /></p>
    <p><sequence name="s3" from="10.12345" length="3" step="0.03257" displayDecimals="3" /></p>
    <p><sequence name="s4" from="10" length="3" displayDigits="3" padZeros /></p>

    <p><number name="n1a1">$s1[1]</number> <number name="n1b1">$s1[2]</number> <number name="n1c1">$s1[3]</number></p>
    <p><number name="n2a1">$s2[1]</number> <number name="n2b1">$s2[2]</number> <number name="n2c1">$s2[3]</number></p>
    <p><number name="n3a1">$s3[1]</number> <number name="n3b1">$s3[2]</number> <number name="n3c1">$s3[3]</number></p>
    <p><number name="n4a1">$s4[1]</number> <number name="n4b1">$s4[2]</number> <number name="n4c1">$s4[3]</number></p>

    `,
        });

        let na = 10.12345;
        let nb = na + 0.03257;
        let nc = nb + 0.03257;

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s1[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(na * 10 ** 8) / 10 ** 8));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s1[2]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(nb * 10 ** 8) / 10 ** 8));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s1[3]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(nc * 10 ** 8) / 10 ** 8));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s2[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(na * 10 ** 1) / 10 ** 1));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s2[2]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(nb * 10 ** 1) / 10 ** 1));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s2[3]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(nc * 10 ** 1) / 10 ** 1));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(na * 10 ** 3) / 10 ** 3));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[2]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(nb * 10 ** 3) / 10 ** 3));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[3]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(nc * 10 ** 3) / 10 ** 3));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s4[1]",
                )
            ).stateValues.text,
        ).eq("10.0");
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s4[2]",
                )
            ).stateValues.text,
        ).eq("11.0");
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s4[3]",
                )
            ).stateValues.text,
        ).eq("12.0");

        expect(
            stateVariables[await resolvePathToNodeIdx("n1a1")].stateValues.text,
        ).eq(String(Math.round(na * 10 ** 8) / 10 ** 8));
        expect(
            stateVariables[await resolvePathToNodeIdx("n1b1")].stateValues.text,
        ).eq(String(Math.round(nb * 10 ** 8) / 10 ** 8));
        expect(
            stateVariables[await resolvePathToNodeIdx("n1c1")].stateValues.text,
        ).eq(String(Math.round(nc * 10 ** 8) / 10 ** 8));
        expect(
            stateVariables[await resolvePathToNodeIdx("n2a1")].stateValues.text,
        ).eq(String(Math.round(na * 10 ** 1) / 10 ** 1));
        expect(
            stateVariables[await resolvePathToNodeIdx("n2b1")].stateValues.text,
        ).eq(String(Math.round(nb * 10 ** 1) / 10 ** 1));
        expect(
            stateVariables[await resolvePathToNodeIdx("n2c1")].stateValues.text,
        ).eq(String(Math.round(nc * 10 ** 1) / 10 ** 1));
        expect(
            stateVariables[await resolvePathToNodeIdx("n3a1")].stateValues.text,
        ).eq(String(Math.round(na * 10 ** 3) / 10 ** 3));
        expect(
            stateVariables[await resolvePathToNodeIdx("n3b1")].stateValues.text,
        ).eq(String(Math.round(nb * 10 ** 3) / 10 ** 3));
        expect(
            stateVariables[await resolvePathToNodeIdx("n3c1")].stateValues.text,
        ).eq(String(Math.round(nc * 10 ** 3) / 10 ** 3));
        expect(
            stateVariables[await resolvePathToNodeIdx("n4a1")].stateValues.text,
        ).eq("10.0");
        expect(
            stateVariables[await resolvePathToNodeIdx("n4b1")].stateValues.text,
        ).eq("11.0");
        expect(
            stateVariables[await resolvePathToNodeIdx("n4c1")].stateValues.text,
        ).eq("12.0");
    });

    it(
        "number sequence, exclude with roundoff error on zero excluded value",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><sequence from="-1.8" step="0.6" to="1.8" exclude="0" /></p>
    `,
            });

            let sequence = [-1.8, -1.2, -0.6, 0.6, 1.2, 1.8];

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let children = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p"),
            );
            expect(children.length).eq(6);
            for (let i = 0; i < 6; i++) {
                expect(
                    Math.abs(children[i].stateValues.value - sequence[i]),
                ).lessThan(1e-14);
            }
        },
    );

    it(
        "a count within floating point of a whole number is that number",
        { tags: ["internal"] },
        async () => {
            // `(1000.3 - 1000) / 0.1 + 1` is 3.99999999999954 in floating point,
            // which an author means as 4 (`sequenceLengthOf`); a count that
            // isn't near a whole number is still rounded down
            const cases: [string, number[]][] = [
                [
                    `from="1000" to="1000.3" step="0.1"`,
                    [1000, 1000.1, 1000.2, 1000.3],
                ],
                [
                    `type="math" from="1000" to="1000.3" step="0.1"`,
                    [1000, 1000.1, 1000.2, 1000.3],
                ],
                [
                    `from="127+1/3" to="128+1/3" step="1/3"`,
                    [127 + 1 / 3, 127 + 2 / 3, 128, 128 + 1 / 3],
                ],
                [
                    `to="1000.3" step="0.1" length="4"`,
                    [1000, 1000.1, 1000.2, 1000.3],
                ],
                [`from="0.1" to="0.3" step="0.1"`, [0.1, 0.2, 0.3]],
                [`from="1" to="1.25" step="0.1"`, [1, 1.1, 1.2]],
                [`from="1000" to="1000.25" step="0.1"`, [1000, 1000.1, 1000.2]],
                [`from="1" to="3.999999"`, [1, 2, 3]],
            ];
            for (const [attributes, values] of cases) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<p name="p"><sequence ${attributes}/></p>`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const children = childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p"),
                );
                expect(children.length, attributes).eq(values.length);
                for (let i = 0; i < values.length; i++) {
                    const value = children[i].stateValues.value;
                    const number =
                        typeof value === "number"
                            ? value
                            : value.evaluate_to_constant();
                    expect(Math.abs(number - values[i]), attributes).lessThan(
                        1e-9,
                    );
                }
            }
        },
    );

    it(
        "a count is rounded up only within the floating point of its parameters, and the values never go past `to`",
        { tags: ["internal"] },
        async () => {
            // A count is rounded up to a whole number only when it is short of
            // it by the error of holding and computing `from` and `to`
            // (`sequenceCountTolerance`); then its last value is `to` (unless
            // `from` and the step are whole numbers, whose values are whole
            // numbers), and, counted back from `to`, its first is not before 1.
            // Whole numbers and a `to` off the step's grid keep their counts.
            // Each value is compared exactly.
            const number = (x: string) => me.fromText(x).evaluate_to_constant();
            const cases: [
                Record<string, string>,
                number,
                number[],
                number[],
            ][] = [
                // [parameters, how many, first values, last values]
                [
                    { from: "1000", to: "1000.3", step: "0.1" },
                    4,
                    [1000],
                    [1000.3],
                ],
                [{ from: "0", to: "0.3", step: "0.1" }, 4, [0], [0.2, 0.3]],
                // 0.1 + 0.1 * 7 is 0.7999999999999999: rounded up, the last is `to`
                [{ from: "0.1", to: "0.8", step: "0.1" }, 8, [0.1], [0.8]],
                [{ from: "1000", to: "1000.3", step: "-0.1" }, 0, [], []],
                [
                    { from: "1000.3", to: "1000", step: "-0.1" },
                    4,
                    [1000.3],
                    [1000],
                ],
                [{ to: "1.3", step: "0.1" }, 4, [1], [1.3]],
                [{ to: "1000+0.3", step: "0.1" }, 9994, [1], [1000.3]],
                [{ from: "1", to: "(0.1+0.7)*10" }, 8, [1, 2], [7, 8]],
                [
                    { from: "1", to: "1000000000", step: "1000000" },
                    1000,
                    [1],
                    [999000001],
                ],
                [{ to: "1000000000", step: "1000000" }, 1000, [1000000], [1e9]],
                [
                    { from: "0.7", to: "1000000000", step: "1000000" },
                    1000,
                    [0.7],
                    [999000000.7],
                ],
                [
                    { from: "1", to: "2000000000", step: "1000000000" },
                    2,
                    [1],
                    [1000000001],
                ],
                [{ from: "0", to: "0.9999999999", step: "1" }, 1, [0], [0]],
                [{ to: "2.9999999999" }, 2, [1.9999999999], [2.9999999999]],
                [
                    { from: "1000", to: "1000.25", step: "0.1" },
                    3,
                    [1000],
                    [1000.2],
                ],
            ];
            for (const [parameters, length, first, last] of cases) {
                const label = JSON.stringify(parameters);
                const read = (name: string) =>
                    parameters[name] === undefined
                        ? null
                        : number(parameters[name]);
                const sequence = calculateSequenceParameters({
                    from: read("from"),
                    to: read("to"),
                    step: read("step"),
                    length: null,
                    type: "number",
                });
                expect(sequence.length, label).eq(length);
                const valueAt = (index: number) =>
                    returnSequenceValueForIndex({
                        index,
                        ...sequence,
                        exclude: [],
                        type: "number",
                    });
                expect(
                    first.map((_, i) => valueAt(i)),
                    label,
                ).eqls(first);
                expect(
                    last.map((_, i) => valueAt(length - last.length + i)),
                    label,
                ).eqls(last);
            }

            // and so in documents, of numbers and of maths
            for (const [attributes, values] of [
                [`from="0" to="0.3" step="0.1"`, [0, 0.1, 0.2, 0.3]],
                [`to="1.3" step="0.1"`, [1, 1.1, 1.2, 1.3]],
                [`from="1" to="(0.1+0.7)*10"`, [1, 2, 3, 4, 5, 6, 7, 8]],
                [
                    `type="math" from="0" to="0.3" step="0.1"`,
                    [0, 0.1, 0.2, 0.3],
                ],
                [
                    `type="math" from="1000" to="1000.3" step="0.1"`,
                    [1000, 1000.1, 1000.2, 1000.3],
                ],
            ] as [string, number[]][]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<sequence name="s" ${attributes}/>`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sequenceValues =
                    stateVariables[await resolvePathToNodeIdx("s")].stateValues
                        .sequenceValues;
                expect(
                    sequenceValues.map((v: any) =>
                        typeof v === "number" ? v : v.evaluate_to_constant(),
                    ),
                    attributes,
                ).eqls(values);
            }
        },
    );

    // The same cycle `<selectFromSequence>` hits in Doenet/DoenetML#1665: the
    // exclusion is one of the values the sequence has yet to produce. It is
    // an error at the reference, decided when the document loads (#2473).
    // See `src/test/diagnostics/circularReferences.test.ts` for the wider
    // family.
    it("self-referential exclude is reported as circular", async () => {
        const { core } = await createTestCore({
            doenetML: `<sequence name="a" from="1" to="10" exclude="$a[1]"/>`,
        });
        expect(
            getDiagnosticsByType(core).errors.map(
                (e) =>
                    `${e.code} ${e.position?.start.column}-${e.position?.end.column}`,
            ),
        ).eqls(["doenet-e0005 46-51"]);
    });
});
