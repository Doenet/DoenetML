import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { PublicDoenetMLCore } from "../../CoreWorker";
import { updateBooleanInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

async function revealSolution({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        actionName: "revealSolution",
        componentIdx,
        args: {},
    });
}
async function closeSolution({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        actionName: "closeSolution",
        componentIdx,
        args: {},
    });
}

/**
 * The component indices of the component children the renderer is sent for
 * `parentIdx`, read from the core's renderer state.
 */
function renderedChildIndices(core: PublicDoenetMLCore, parentIdx: number) {
    const rendererState = (core as any).core.rendererInstructionBuilder
        .rendererState;
    return rendererState[parentIdx].childrenInstructions
        .filter((child: any) => child?.componentType)
        .map((child: any) => child.componentIdx);
}

describe("Solution tag tests @group4", async () => {
    it("solution isn't created before opening", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <solution name="sol">
    <p name="solutionText">This is the text of the solution.</p>
  </solution>
  `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[await resolvePathToNodeIdx("solutionText")]).be
            .undefined;

        await revealSolution({
            componentIdx: await resolvePathToNodeIdx("sol"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solutionText")]
                .stateValues.text,
        ).eq("This is the text of the solution.");
    });

    it("Can open solution in read only mode", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
      <solution name="solution1">
        <title name="title">Hello</title>
        <p name="p">Content</p>
      </solution>

      <p><textInput name="ti" /></p>
    `,
            flags: { readOnly: true },
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("title")].stateValues
                .text,
        ).eq("Hello");
        expect(stateVariables[await resolvePathToNodeIdx("p")]).be.undefined;
        expect(
            stateVariables[await resolvePathToNodeIdx("ti")].stateValues
                .disabled,
        ).eq(true);

        await revealSolution({
            componentIdx: await resolvePathToNodeIdx("solution1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("title")].stateValues
                .text,
        ).eq("Hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("Content");
    });

    it("empty solution", async () => {
        // an empty solution was creating an infinite loop
        // as the zero replacements were always treated as uninitialized
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <solution name="sol" />
  <boolean name="solOpen" extend="$sol.open" />
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(false);

        await revealSolution({
            componentIdx: await resolvePathToNodeIdx("sol"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(true);

        await closeSolution({
            componentIdx: await resolvePathToNodeIdx("sol"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(false);
    });

    it("solution display mode = displayed", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <solution name="sol">
    <p name="p">The solution</p>
  </solution>
  <boolean name="solOpen" extend="$sol.open" />
  `,
            flags: { solutionDisplayMode: "displayed" },
        });

        // Solution starts out open
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("The solution");

        // The solution cannot be closed
        await closeSolution({
            componentIdx: await resolvePathToNodeIdx("sol"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(true);
    });

    it("solution display mode = none", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <solution name="sol">
    <p name="p">The solution</p>
  </solution>
  <boolean name="solOpen" extend="$sol.open" />
  `,
            flags: { solutionDisplayMode: "none" },
        });

        // Solution is hidden
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("sol")].stateValues
                .hidden,
        ).eq(true);
        expect(stateVariables[await resolvePathToNodeIdx("p")]).be.undefined;

        // The solution cannot be opened
        await revealSolution({
            componentIdx: await resolvePathToNodeIdx("sol"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("solOpen")].stateValues
                .value,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("sol")].stateValues
                .hidden,
        ).eq(true);
        expect(stateVariables[await resolvePathToNodeIdx("p")]).be.undefined;
    });

    it(
        "request solution view, solution display mode = buttonRequirePermission",
        { tags: principle("PLACEMENT-1.5") },
        async () => {
            // an empty solution was creating an infinite loop
            // as the zero replacements were always treated as uninitialized
            let numRequests = 0;

            const doenetML = `
  <solution name="sol">
    <p name="p">The solution</p>
  </solution>
  <boolean name="solOpen" extend="$sol.open" />
  `;

            // first, we allow solution views
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                flags: { solutionDisplayMode: "buttonRequirePermission" },
                requestSolutionView: async () => {
                    numRequests++;
                    return { allowView: true };
                },
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("solOpen")]
                    .stateValues.value,
            ).eq(false);
            expect(stateVariables[await resolvePathToNodeIdx("p")]).be
                .undefined;
            expect(numRequests).eq(0);

            await revealSolution({
                componentIdx: await resolvePathToNodeIdx("sol"),
                core,
            });
            expect(numRequests).eq(1);
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("solOpen")]
                    .stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("The solution");

            await closeSolution({
                componentIdx: await resolvePathToNodeIdx("sol"),
                core,
            });
            expect(numRequests).eq(1);
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("solOpen")]
                    .stateValues.value,
            ).eq(false);

            // second, we do not allow solution views
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                flags: { solutionDisplayMode: "buttonRequirePermission" },
                requestSolutionView: async () => {
                    numRequests++;
                    return { allowView: false };
                },
            }));

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("solOpen")]
                    .stateValues.value,
            ).eq(false);
            expect(stateVariables[await resolvePathToNodeIdx("p")]).be
                .undefined;
            expect(numRequests).eq(1);

            await revealSolution({
                componentIdx: await resolvePathToNodeIdx("sol"),
                core,
            });
            expect(numRequests).eq(2);
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("solOpen")]
                    .stateValues.value,
            ).eq(false);
            expect(stateVariables[await resolvePathToNodeIdx("p")]).be
                .undefined;
        },
    );

    it("referenced solution", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <section name="s1"><solution name="sol">This is the text of the solution.</solution></section>

  <section name="s2">$sol</section>
  `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);

        const sol = await resolvePathToNodeIdx("sol");
        const sol2 =
            stateVariables[await resolvePathToNodeIdx("s2")].activeChildren[0]
                .componentIdx;

        expect(stateVariables[sol].activeChildren.length).eq(0);
        expect(stateVariables[sol2].activeChildren.length).eq(0);

        await revealSolution({
            componentIdx: sol2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[sol].activeChildren).eqls([
            "This is the text of the solution.",
        ]);
        expect(stateVariables[sol2].activeChildren).eqls([
            "This is the text of the solution.",
        ]);
    });

    it("extended solution", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <solution name="sol"><p name="p1">This is the text of the solution.</p></solution>

  <solution name="sol2" extend="$sol"><p name="p2">More solution</p></solution>

  <p name="p11" extend="$sol.p1" />
  <p name="p21" extend="$sol2.p1" />
  <p name="p22" extend="$sol2.p2" />
  `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);

        const sol = await resolvePathToNodeIdx("sol");
        const sol2 = await resolvePathToNodeIdx("sol2");

        expect(stateVariables[sol].activeChildren.length).eq(0);
        expect(stateVariables[sol2].activeChildren.length).eq(0);
        expect(stateVariables[await resolvePathToNodeIdx("sol.p1")]).be
            .undefined;
        expect(stateVariables[await resolvePathToNodeIdx("sol2.p1")]).be
            .undefined;
        expect(stateVariables[await resolvePathToNodeIdx("sol2.p2")]).be
            .undefined;

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p22")].stateValues.text,
        ).eq("");

        await revealSolution({
            componentIdx: sol2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[sol].activeChildren.length).eq(1);
        expect(stateVariables[sol2].activeChildren.length).eq(2);

        expect(
            stateVariables[await resolvePathToNodeIdx("sol.p1")].stateValues
                .text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("sol2.p1")].stateValues
                .text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("sol2.p2")].stateValues
                .text,
        ).eq("More solution");

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("This is the text of the solution.");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("This is the text of the solution.");
        expect(
            stateVariables[await resolvePathToNodeIdx("p22")].stateValues.text,
        ).eq("More solution");
    });

    it("copied solution", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <solution name="sol"><p name="p1">This is the text of the solution.</p></solution>

  <solution name="sol2" copy="$sol"><p name="p2">More solution</p></solution>

  <p name="p11" extend="$sol.p1" />
  <p name="p21" extend="$sol2.p1" />
  <p name="p22" extend="$sol2.p2" />
  `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);

        const sol = await resolvePathToNodeIdx("sol");
        const sol2 = await resolvePathToNodeIdx("sol2");

        expect(stateVariables[sol].activeChildren.length).eq(0);
        expect(stateVariables[sol2].activeChildren.length).eq(0);
        expect(stateVariables[await resolvePathToNodeIdx("sol.p1")]).be
            .undefined;
        expect(stateVariables[await resolvePathToNodeIdx("sol2.p1")]).be
            .undefined;
        expect(stateVariables[await resolvePathToNodeIdx("sol2.p2")]).be
            .undefined;

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p22")].stateValues.text,
        ).eq("");

        await revealSolution({
            componentIdx: sol2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[sol].activeChildren.length).eq(0);
        expect(stateVariables[sol2].activeChildren.length).eq(2);

        expect(stateVariables[await resolvePathToNodeIdx("sol.p1")]).be
            .undefined;

        expect(
            stateVariables[await resolvePathToNodeIdx("sol2.p1")].stateValues
                .text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("sol2.p2")].stateValues
                .text,
        ).eq("More solution");

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("This is the text of the solution.");
        expect(
            stateVariables[await resolvePathToNodeIdx("p22")].stateValues.text,
        ).eq("More solution");

        await revealSolution({
            componentIdx: sol,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[sol].activeChildren.length).eq(1);
        expect(stateVariables[sol2].activeChildren.length).eq(2);

        expect(
            stateVariables[await resolvePathToNodeIdx("sol.p1")].stateValues
                .text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("sol2.p1")].stateValues
                .text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("sol2.p2")].stateValues
                .text,
        ).eq("More solution");

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("This is the text of the solution.");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("This is the text of the solution.");
        expect(
            stateVariables[await resolvePathToNodeIdx("p22")].stateValues.text,
        ).eq("More solution");
    });

    it(
        "extend section containing solution",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <section name="sec">
        <solution name="sol"><p name="p1">This is the text of the solution.</p></solution>
    </section>

    <section name="sec2" extend="$sec" />

    <p name="p11" extend="$sol.p1" />
    <p name="p21" extend="$sec2.sol.p1" />
  `,
            });
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const sol = await resolvePathToNodeIdx("sol");
            const sol2 = await resolvePathToNodeIdx("sec2.sol");

            expect(stateVariables[sol].activeChildren.length).eq(0);
            expect(stateVariables[sol2].activeChildren.length).eq(0);
            expect(stateVariables[await resolvePathToNodeIdx("sol.p1")]).be
                .undefined;
            expect(stateVariables[await resolvePathToNodeIdx("sec2.sol.p1")]).be
                .undefined;

            expect(
                stateVariables[await resolvePathToNodeIdx("p11")].stateValues
                    .text,
            ).eq("");
            expect(
                stateVariables[await resolvePathToNodeIdx("p21")].stateValues
                    .text,
            ).eq("");

            await revealSolution({
                componentIdx: sol2,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);

            expect(stateVariables[sol].activeChildren.length).eq(1);
            expect(stateVariables[sol2].activeChildren.length).eq(1);

            expect(
                stateVariables[await resolvePathToNodeIdx("sol.p1")].stateValues
                    .text,
            ).eq("This is the text of the solution.");

            expect(
                stateVariables[await resolvePathToNodeIdx("sec2.sol.p1")]
                    .stateValues.text,
            ).eq("This is the text of the solution.");

            expect(
                stateVariables[await resolvePathToNodeIdx("p11")].stateValues
                    .text,
            ).eq("This is the text of the solution.");
            expect(
                stateVariables[await resolvePathToNodeIdx("p21")].stateValues
                    .text,
            ).eq("This is the text of the solution.");
        },
    );

    it("copy section containing solution", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <section name="sec">
        <solution name="sol"><p name="p1">This is the text of the solution.</p></solution>
    </section>

    <section name="sec2" copy="$sec" />

    <p name="p11" extend="$sol.p1" />
    <p name="p21" extend="$sec2.sol.p1" />
  `,
        });
        let stateVariables = await core.returnAllStateVariables(false, true);

        const sol = await resolvePathToNodeIdx("sol");
        const sol2 = await resolvePathToNodeIdx("sec2.sol");

        expect(stateVariables[sol].activeChildren.length).eq(0);
        expect(stateVariables[sol2].activeChildren.length).eq(0);
        expect(stateVariables[await resolvePathToNodeIdx("sol.p1")]).be
            .undefined;
        expect(stateVariables[await resolvePathToNodeIdx("sec2.sol.p1")]).be
            .undefined;

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("");

        await revealSolution({
            componentIdx: sol2,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[sol].activeChildren.length).eq(0);
        expect(stateVariables[sol2].activeChildren.length).eq(1);

        expect(stateVariables[await resolvePathToNodeIdx("sol.p1")]).be
            .undefined;

        expect(
            stateVariables[await resolvePathToNodeIdx("sec2.sol.p1")]
                .stateValues.text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("This is the text of the solution.");

        await revealSolution({
            componentIdx: sol,
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(stateVariables[sol].activeChildren.length).eq(1);
        expect(stateVariables[sol2].activeChildren.length).eq(1);

        expect(
            stateVariables[await resolvePathToNodeIdx("sol.p1")].stateValues
                .text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("sec2.sol.p1")]
                .stateValues.text,
        ).eq("This is the text of the solution.");

        expect(
            stateVariables[await resolvePathToNodeIdx("p11")].stateValues.text,
        ).eq("This is the text of the solution.");
        expect(
            stateVariables[await resolvePathToNodeIdx("p21")].stateValues.text,
        ).eq("This is the text of the solution.");
    });

    it(
        "a hidden solution is not sent to the renderer",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <booleanInput name="hideSol" />
  <div name="container">
    <solution name="sol" hide="$hideSol">
      <p>The solution</p>
    </solution>
    <givenAnswer name="ans" hide="$hideSol">
      <p>The answer</p>
    </givenAnswer>
  </div>
  `,
            });

            const container = await resolvePathToNodeIdx("container");
            const sol = await resolvePathToNodeIdx("sol");
            const ans = await resolvePathToNodeIdx("ans");
            const hideSol = await resolvePathToNodeIdx("hideSol");

            expect(renderedChildIndices(core, container)).eqls([sol, ans]);

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: hideSol,
                core,
            });
            expect(renderedChildIndices(core, container)).eqls([]);

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: hideSol,
                core,
            });
            expect(renderedChildIndices(core, container)).eqls([sol, ans]);
        },
    );

    it(
        "solution display mode none: solution is not sent to the renderer",
        { tags: [...principle("PLACEMENT-1.5"), "internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <div name="container">
    <p name="p">Before</p>
    <solution name="sol">
      <p>The solution</p>
    </solution>
  </div>
  `,
                flags: { solutionDisplayMode: "none" },
            });

            expect(
                renderedChildIndices(
                    core,
                    await resolvePathToNodeIdx("container"),
                ),
            ).eqls([await resolvePathToNodeIdx("p")]);
        },
    );
});
