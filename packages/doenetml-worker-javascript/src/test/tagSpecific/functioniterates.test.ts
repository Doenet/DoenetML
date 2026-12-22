import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { cleanLatex } from "../utils/math";
import { updateMathInputValue } from "../utils/actions";
import me from "math-expressions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { entriesOrReplacements } from "../utils/list-entries";
import type {
    index as IndexType,
    matrix as MatrixType,
    multiply as MultiplyType,
    subset as SubsetType,
} from "mathjs";
const { index, matrix, multiply, subset } = me.math as {
    index: IndexType;
    matrix: MatrixType;
    multiply: MultiplyType;
    subset: SubsetType;
};

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("FunctionIterates tag tests @group2", async () => {
    // TODO: test forceNumeric and forceSymbolic?

    it("1D user-defined function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>Choose variable for function: <mathInput name="x" prefill="x" />.
  Let <m>f($x) =</m> <mathInput name="fformula" prefill="ax" />.
  Let <m>u = </m> <mathInput name="u" prefill="3v" />.  Let <m>n=</m> <mathInput name="n" prefill="3" />
  Then</p>
  <ul>
  <repeatForSequence name="ls" length="$n" indexName="i">
    <li name="li"><m>f^{$i}(u) = <math extend="$iterates[$i]" name="iter" /></m></li>
  </repeatForSequence>
  </ul>

  <p hide><function name="f" variables="$x" symbolic simplify expand>$fformula</function><functionIterates function="$f" initialValue="$u" numIterates="$n" name="fis" /><mathList extend="$fis.iterates" name="iterates" /></p>
  

  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = 3 a v");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = 3 a² v");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = 3 a³ v");

        // change function, numIterates, and initial
        await updateMathInputValue({
            latex: "bx^2",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await updateMathInputValue({
            latex: "w",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = b w²");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = b³ w⁴");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = b⁷ w⁸");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[4].li")].stateValues
                .text,
        ).eq("f⁴(u) = b¹⁵ w¹⁶");

        // change variable
        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("x"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = b x²");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = b x²");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = b x²");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[4].li")].stateValues
                .text,
        ).eq("f⁴(u) = b x²");

        // change function to match variable
        await updateMathInputValue({
            latex: "y+q",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });
        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = q + w");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = 2 q + w");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = 3 q + w");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[4].li")].stateValues
                .text,
        ).eq("f⁴(u) = 4 q + w");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[5].li")].stateValues
                .text,
        ).eq("f⁵(u) = 5 q + w");
    });

    it("1D user-defined numerical function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>Choose variable for function: <mathInput name="x" prefill="x" />.
  Let <m>f($x) =</m> <mathInput name="fformula" prefill="3x" />.
  Let <m>u = </m> <mathInput name="u" prefill="2" />.  Let <m>n=</m> <mathInput name="n" prefill="3" />
  Then</p>
  <ul>
  <repeatForSequence name="ls" length="$n" indexName="i">
    <li name="li"><m>f^{$i}(u) =  <math extend="$iterates[$i]" name="iter" displayDigits="10" /></m></li>
  </repeatForSequence>
  </ul>

  <p hide><function name="f" variables="$x" symbolic="false">$fformula</function><functionIterates function="$f" initialValue="$u" numIterates="$n" name="fis" /><mathList extend="$fis.iterates" name="iterates" /></p>
  

  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = 6");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = 18");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = 54");

        // change function, numIterates, and initial
        await updateMathInputValue({
            latex: "2x^2",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await updateMathInputValue({
            latex: "1/4",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = 0.125");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = 0.03125");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = 0.001953125");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[4].li")].stateValues
                .text,
        ).eq("f⁴(u) = 0.000007629394531");

        // change variable
        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("x"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        // Ideally wouldn't have spaces in N a N, but get it from
        // parsing the latex of the `<m>` and converting to text
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = N a N");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = N a N");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = N a N");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[4].li")].stateValues
                .text,
        ).eq("f⁴(u) = N a N");

        // change function to match variable
        await updateMathInputValue({
            latex: "y+5",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });
        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[1].li")].stateValues
                .text,
        ).eq("f¹(u) = 5.25");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[2].li")].stateValues
                .text,
        ).eq("f²(u) = 10.25");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[3].li")].stateValues
                .text,
        ).eq("f³(u) = 15.25");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[4].li")].stateValues
                .text,
        ).eq("f⁴(u) = 20.25");
        expect(
            stateVariables[await resolvePathToNodeIdx("ls[5].li")].stateValues
                .text,
        ).eq("f⁵(u) = 25.25");
    });

    async function test_2d_linear(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function checkIterates({ a, b, c, d, u1, u2, n }) {
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            let A = matrix([
                [a, b],
                [c, d],
            ]);
            let x = matrix([[u1], [u2]]);

            let iterates = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("iterates"),
            );

            for (let i = 0; i < n; i++) {
                x = multiply(A, x);
                let x1 = subset(x, index(0, 0));
                let x2 = subset(x, index(1, 0));
                expect(iterates[i].stateValues.value.tree).eqls([
                    "vector",
                    x1,
                    x2,
                ]);
            }
        }

        await checkIterates({ a: 3, b: -2, c: 1, d: 4, u1: 2, u2: 1, n: 3 });

        // change values
        await updateMathInputValue({
            latex: "q",
            componentIdx: await resolvePathToNodeIdx("x"),
            core,
        });
        await updateMathInputValue({
            latex: "r",
            componentIdx: await resolvePathToNodeIdx("y"),
            core,
        });
        await updateMathInputValue({
            latex: "-4",
            componentIdx: await resolvePathToNodeIdx("a"),
            core,
        });
        await updateMathInputValue({
            latex: "7",
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("c"),
            core,
        });
        await updateMathInputValue({
            latex: "-1",
            componentIdx: await resolvePathToNodeIdx("d"),
            core,
        });
        await updateMathInputValue({
            latex: "(-8,9)",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });
        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });

        await checkIterates({ a: -4, b: 7, c: 6, d: -1, u1: -8, u2: 9, n: 5 });
    }

    it("2D linear function", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>variables: <mathInput name="x" prefill="x" /> and <mathInput name="y" prefill="y" />.
  <m>a = </m> <mathInput name="a" prefill="3" />, <m>b = </m> <mathInput name="b" prefill="-2" />, <m>c = </m> <mathInput name="c" prefill="1" />, <m>d = </m> <mathInput name="d" prefill="4" />.
  <m>f($x, $y) =</m> <function name="f" simplify variables="$x $y">($a$x+$b$y, $c$x+$d$y)</function>
  <m>u = </m> <mathInput name="u" prefill="(2,1)" /> <m>n=</m> <mathInput name="n" prefill="3" /></p>

  <functionIterates function="$f" initialValue="$u" numIterates="$n" name="fis" />
  <p>Iterates: <mathList extend="$fis.iterates" name="iterates" /></p>

  `,
        });

        await test_2d_linear(core, resolvePathToNodeIdx);
    });

    it(
        "2D linear function, with alt vectors",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p>variables: <mathInput name="x" prefill="x" /> and <mathInput name="y" prefill="y" />.
  <m>a = </m> <mathInput name="a" prefill="3" />, <m>b = </m> <mathInput name="b" prefill="-2" />, <m>c = </m> <mathInput name="c" prefill="1" />, <m>d = </m> <mathInput name="d" prefill="4" />.
  <m>f($x, $y) =</m> <function name="f" simplify variables="$x $y">⟨$a$x+$b$y, $c$x+$d$y⟩</function>
  <m>u = </m> <mathInput name="u" prefill="⟨2,1⟩" /> <m>n=</m> <mathInput name="n" prefill="3" /></p>

  <functionIterates function="$f" initialValue="$u" numIterates="$n" name="fis" />
  <p>Iterates: <mathList extend="$fis.iterates" name="iterates" /></p>

  `,
            });
            await test_2d_linear(core, resolvePathToNodeIdx);
        },
    );

    it("warning for scalar function of two variables", async () => {
        let { core } = await createTestCore({
            doenetML: `
  <m>f(x, y) =</m> <function name="f" variables="x y">x+y</function>

  <functionIterates function="$f" initialValue="(0,0)" numIterates="5" name="fis" />
  <p>Iterates: $fis.iterates</p>

  `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);

        expect(diagnosticsByType.warnings[0].message).contain(
            "Function iterates are possible only if the number of inputs of the function is equal to the number of outputs. This function has 2 inputs and 1 output",
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(4);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(21);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(4);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(34);
    });

    it("change dimensions", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>variables: <mathInput list name="vars" prefill="x,y" />.
  <m>f($vars) =</m> <mathInput name="fformula" prefill="(xy, x+y)" />.
  <m>u = </m> <mathInput name="u" prefill="(2,1)" /></p>

  <p>Iterates: <mathList extend="$fis.iterates" name="iterates" /></p>

  <p hide><mathList name="varList">$vars.list</mathList><function name="f" variables="$varList" symbolic simplify expand>$fformula</function><functionIterates function="$f" initialValue="$u" numIterates="3" name="fis" /></p>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        let iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(2);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq(`(2,3)`);
        expect(cleanLatex(iterates[1].stateValues.latex)).eq(`(6,5)`);
        expect(cleanLatex(iterates[2].stateValues.latex)).eq(`(30,11)`);

        await updateMathInputValue({
            latex: "(xy, x+yz, x-z)",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(0);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[1].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[2].stateValues.latex)).eq("\uff3f");

        // add variable to function
        await updateMathInputValue({
            latex: "x, y, z",
            componentIdx: await resolvePathToNodeIdx("vars"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(3);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[1].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[2].stateValues.latex)).eq("\uff3f");

        // add component to initial condition
        await updateMathInputValue({
            latex: "(2,1,-4)",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );
        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(3);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq(`(2,-2,6)`);
        expect(cleanLatex(iterates[1].stateValues.latex)).eq(`(-4,-10,-4)`);
        expect(cleanLatex(iterates[2].stateValues.latex)).eq(`(40,36,0)`);
    });

    it("change dimensions, numerical", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>variables: <mathInput list name="vars" prefill="x,y" />.
  <m>f($vars) =</m> <mathInput name="fformula" prefill="(xy, x+y)" />.
  <m>u = </m> <mathInput name="u" prefill="(2,1)" /></p>

  <p>Iterates: <mathList extend="$fis.iterates" name="iterates" /></p>

  <p hide><mathList name="varList">$vars.list</mathList><function name="f" variables="$varList" symbolic="false">$fformula</function><functionIterates function="$f" initialValue="$u" numIterates="3" name="fis" /></p>

  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        let iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(2);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq(`(2,3)`);
        expect(cleanLatex(iterates[1].stateValues.latex)).eq(`(6,5)`);
        expect(cleanLatex(iterates[2].stateValues.latex)).eq(`(30,11)`);

        // non-numeric initial condition
        await updateMathInputValue({
            latex: "(2,1a)",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(2);

        expect(cleanLatex(iterates[0].stateValues.latex)).eq(`(NaN,NaN)`);
        expect(cleanLatex(iterates[1].stateValues.latex)).eq(`(NaN,NaN)`);
        expect(cleanLatex(iterates[2].stateValues.latex)).eq(`(NaN,NaN)`);

        // add component to function
        await updateMathInputValue({
            latex: "(2,1)",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });
        await updateMathInputValue({
            latex: "(xy, x+yz, x-z)",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(0);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[1].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[2].stateValues.latex)).eq("\uff3f");

        // add variable to function
        await updateMathInputValue({
            latex: "x, y, z",
            componentIdx: await resolvePathToNodeIdx("vars"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(3);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[1].stateValues.latex)).eq("\uff3f");
        expect(cleanLatex(iterates[2].stateValues.latex)).eq("\uff3f");

        // add component to initial condition
        await updateMathInputValue({
            latex: "(2,1,-4)",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        iterates = entriesOrReplacements(
            core,
            stateVariables,
            await resolvePathToNodeIdx("iterates"),
        );

        expect(
            stateVariables[await resolvePathToNodeIdx("fis")].stateValues
                .numDimensions,
        ).eq(3);
        expect(cleanLatex(iterates[0].stateValues.latex)).eq(`(2,-2,6)`);
        expect(cleanLatex(iterates[1].stateValues.latex)).eq(`(-4,-10,-4)`);
        expect(cleanLatex(iterates[2].stateValues.latex)).eq(`(40,36,0)`);
    });
    /**
     * An initial value with a component that has no numeric value must not
     * produce a *number*. While `evaluate_to_constant()` answered `null` for
     * `(a,b)`, `null` was `0` to the numerical function, so the
     * multi-dimensional branch reported the orbit of the **origin** as the
     * student's answer with no sign that anything was wrong. `iterates` is
     * public and feeds `<answer>`.
     *
     * The two branches spell "no value" differently and both spellings are
     * pinned here: one dimension fills a blank `＿`, several fill `(NaN, …)`.
     * (`change dimensions, numerical` above pins the multi-dimensional one
     * too; this test is about the *initial value* being the thing with no
     * numeric value.)
     */
    it(
        "a symbolic initial value never yields the orbit of the origin",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="f" simplify variables="x y">⟨2x, 3y⟩</function>
  <functionIterates function="$f" initialValue="(a,b)" numIterates="2" name="fis" forceNumeric />
  <mathList extend="$fis.iterates" name="iterates" />
  <function name="g" variables="x">2x</function>
  <functionIterates function="$g" initialValue="a" numIterates="2" name="gis" forceNumeric />
  <mathList extend="$gis.iterates" name="giterates" />
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            const iterates = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("iterates"),
            );
            expect(iterates.length).eq(2);
            for (const n of iterates) {
                // `(NaN,NaN)`, and in particular not `(0,0)`.
                expect(n.stateValues.value.tree).eqls(["vector", NaN, NaN]);
            }

            const gIterates = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("giterates"),
            );
            expect(gIterates.length).eq(2);
            for (const n of gIterates) {
                expect(n.stateValues.value.tree).eq("\uff3f");
            }
        },
    );

    it("is a collection: shows its iterates as a list, and an index selects one (LISTS-1.3)", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<function name="f">2x</function>
<mathInput name="n" prefill="3"/>
<p name="p1"><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></p>
<p name="p2">$fi[2] $fi.numItems</p>
<p name="p3">$fi</p>
<p name="p4"><sum>$fi</sum></p>
<p name="p5">$fi.iterates</p>
<p name="p6">$fi.finalIterate</p>
`,
        });
        async function texts() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const result: Record<string, string> = {};
            for (const name of ["p1", "p2", "p3", "p4", "p5", "p6"]) {
                result[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.text;
            }
            return result;
        }
        expect(await texts()).eqls({
            p1: "2, 4, 8",
            p2: "4 3",
            p3: "2, 4, 8",
            p4: "14",
            p5: "2, 4, 8",
            p6: "8",
        });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        expect(await texts()).eqls({
            p1: "2, 4, 8, 16",
            p2: "4 4",
            p3: "2, 4, 8, 16",
            p4: "30",
            p5: "2, 4, 8, 16",
            p6: "16",
        });
    });
});
