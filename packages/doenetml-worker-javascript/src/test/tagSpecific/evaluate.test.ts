import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { cleanLatex } from "../utils/math";
import {
    movePoint,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";
import me from "math-expressions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { createFunctionFromDefinition } from "@doenet/utils";
import type { round as RoundType } from "mathjs";
const { round } = me.math as { round: RoundType };

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Evaluate tag tests @group2", async () => {
    it("evaluate numeric and symbolic", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>Variable: <mathInput name="variable" prefill="x" /></p>
  <p>Function: <mathInput name="formula" prefill="sin(x)"/></p>
  <p>Input value: <mathInput name="input" prefill="0" /></p>

  <function name="f_symbolic" variables="$variable" simplify="none">$formula</function>

  <function name="f_numeric" variables="$variable" symbolic="false" simplify="none">$formula</function>

  <p>Evaluate symbolic: 
    <evaluate name="result_symbolic" function="$f_symbolic" input="$input" />
  </p>

  <p name="p_symbolic2">Evaluate symbolic using macro:  <m name="result_symbolic2">$$f_symbolic($input)</m></p>

  <p>Evaluated symbolic result again: <evaluate extend="$result_symbolic" name="result_symbolic3" /></p>


  <p>Evaluate numeric: 
    <evaluate name="result_numeric" function="$f_numeric" input="$input" />
  </p>

  <p>Evaluate numeric using macro:  <m name="result_numeric2">$$f_numeric($input)</m></p>


  <p>Evaluated numeric result again: <evaluate extend="$result_numeric" name="result_numeric3" /></p>


  <p>Force evaluate symbolic: 
  <evaluate forceSymbolic name="result_force_symbolic" function="$f_symbolic" input="$input" />
  </p>

  <p>Force evaluate symbolic numeric function: 
  <evaluate forceSymbolic name="result_force_symbolic_numeric" function="$f_numeric" input="$input" />
  </p>

  <p>Force evaluate numeric: 
  <evaluate forceNumeric name="result_force_numeric" function="$f_numeric" input="$input" />
  </p>

  <p>Force evaluate numeric symbolic function: 
  <evaluate forceNumeric name="result_force_numeric_symbolic" function="$f_symbolic" input="$input" />
  </p>


  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", 0]);
        let result_symbolic2_name =
            stateVariables[await resolvePathToNodeIdx("result_symbolic2")]
                .activeChildren[0].componentIdx;
        expect(
            stateVariables[result_symbolic2_name].stateValues.value.tree,
        ).eqls(["apply", "sin", 0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", 0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric")]
                .stateValues.value.tree,
        ).eq(0);
        let result_numeric2_name =
            stateVariables[await resolvePathToNodeIdx("result_numeric2")]
                .activeChildren[0].componentIdx;
        expect(stateVariables[result_numeric2_name].stateValues.value.tree).eq(
            0,
        );
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                .stateValues.value.tree,
        ).eq(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", 0]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_symbolic_numeric")
            ].stateValues.value.tree,
        ).eqls(["apply", "sin", 0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_numeric")]
                .stateValues.value.tree,
        ).eq(0);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_numeric_symbolic")
            ].stateValues.value.tree,
        ).eq(0);

        // evaluate at pi
        await updateMathInputValue({
            latex: "\\pi",
            componentIdx: await resolvePathToNodeIdx("input"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[result_symbolic2_name].stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric")]
                .stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[result_numeric2_name].stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                .stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_symbolic_numeric")
            ].stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_numeric")]
                .stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_numeric_symbolic")
            ].stateValues.value.tree,
        ).closeTo(0, 1e-10);

        // change variable
        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("variable"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "x"]);
        expect(
            stateVariables[result_symbolic2_name].stateValues.value.tree,
        ).eqls(["apply", "sin", "x"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "x"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric")]
                .stateValues.value.tree,
        ).eqls(NaN);
        expect(
            stateVariables[result_numeric2_name].stateValues.value.tree,
        ).eqls(NaN);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                .stateValues.value.tree,
        ).eqls(NaN);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "x"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_symbolic_numeric")
            ].stateValues.value.tree,
        ).eqls(["apply", "sin", "x"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_numeric")]
                .stateValues.value.tree,
        ).eqls(NaN);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_numeric_symbolic")
            ].stateValues.value.tree,
        ).eqls(NaN);

        // change formula to match variable
        await updateMathInputValue({
            latex: "\\sin(y)",
            componentIdx: await resolvePathToNodeIdx("formula"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[result_symbolic2_name].stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric")]
                .stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[result_numeric2_name].stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                .stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_symbolic")]
                .stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_symbolic_numeric")
            ].stateValues.value.tree,
        ).eqls(["apply", "sin", "pi"]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result_force_numeric")]
                .stateValues.value.tree,
        ).closeTo(0, 1e-10);
        expect(
            stateVariables[
                await resolvePathToNodeIdx("result_force_numeric_symbolic")
            ].stateValues.value.tree,
        ).closeTo(0, 1e-10);
    });

    it("user-defined function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>Choose variable for function: <mathInput name="x" prefill="x" />.
  Let <m>f($x) =</m> <mathInput name="fformula" prefill="ax" />.
  Let <m>u = </m> <mathInput name="u" prefill="3v" />.
  Then <m name="result">f(u) = f($u) = $$f($u)</m>.</p>

  <p hide><function name="f" variables="$x" symbolic simplify expand>$fformula</function></p>
  

  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("result")].stateValues
                    .latex,
            ),
        ).eq("f(u)=f(3v)=3av");

        // change function
        await updateMathInputValue({
            latex: "bx^2",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("result")].stateValues
                    .latex,
            ),
        ).eq("f(u)=f(3v)=9bv^{2}");

        // change u
        await updateMathInputValue({
            latex: "cq^2",
            componentIdx: await resolvePathToNodeIdx("u"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("result")].stateValues
                    .latex,
            ),
        ).eq("f(u)=f(cq^{2})=bc^{2}q^{4}");

        // change variable
        await updateMathInputValue({
            latex: "y",
            componentIdx: await resolvePathToNodeIdx("x"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("result")].stateValues
                    .latex,
            ),
        ).eq("f(u)=f(cq^{2})=bx^{2}");

        // change function to match variable
        await updateMathInputValue({
            latex: "ay+by^2",
            componentIdx: await resolvePathToNodeIdx("fformula"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("result")].stateValues
                    .latex,
            ),
        ).eq("f(u)=f(cq^{2})=bc^{2}q^{4}+acq^{2}");
    });

    it("evaluate function when input is replaced", async () => {
        // catch bug where child dependency was not recalculated
        // when a skipComponentIndices = true
        // and the number of active children did not change
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function variables="u" symbolic name="f" simplify="false">1+u</function>
  <answer name="ans1">
    <mathInput name="mi" />
    <award><math>1</math></award>
  </answer>
  <p><evaluate name="eval" function="$f" input="$ans1.submittedResponse" /></p>

  `,
        });

        // initial state: no response yet, so the input is one blank entry
        // (VALUES-2.3), which takes part in the expression (VALUES-2.3)

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("eval")].stateValues.value
                .tree,
        ).eqls(["+", 1, "＿"]);

        // submit answer
        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        await submitAnswer({
            componentIdx: await resolvePathToNodeIdx("ans1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("eval")].stateValues.value
                .tree,
        ).eqls(["+", 1, 4]);
    });

    it("rounding on display", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function displayDigits="5" name="f1" symbolic="false">100sin(x)</function>
  <function displayDecimals="4" name="f2" symbolic="false">100sin(x)</function>
  <function displaySmallAsZero="1E-13" name="f3" symbolic="false">100sin(x)</function>
  <function name="f4" symbolic="false">100sin(x)</function>

  <p>Input: <mathInput name="input" prefill="1" /></p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1" />
  <evaluate function="$f2" input="$input" name="ef2" />
  <evaluate function="$f3" input="$input" name="ef3" />
  <evaluate function="$f4" input="$input" name="ef4" />
  <evaluate extend="$ef1" name="ef1a" />
  <evaluate extend="$ef2" name="ef2a" />
  <evaluate extend="$ef3" name="ef3a" />
  <evaluate extend="$ef4" name="ef4a" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dg6" displayDigits="6" />
  <evaluate function="$f2" input="$input" name="ef2dg6" displayDigits="6" />
  <evaluate function="$f3" input="$input" name="ef3dg6" displayDigits="6" />
  <evaluate function="$f4" input="$input" name="ef4dg6" displayDigits="6" />
  <evaluate extend="$ef1dg6" name="ef1dg6a" />
  <evaluate extend="$ef2dg6" name="ef2dg6a" />
  <evaluate extend="$ef3dg6" name="ef3dg6a" />
  <evaluate extend="$ef4dg6" name="ef4dg6a" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dc6" displayDecimals="6" />
  <evaluate function="$f2" input="$input" name="ef2dc6" displayDecimals="6" />
  <evaluate function="$f3" input="$input" name="ef3dc6" displayDecimals="6" />
  <evaluate function="$f4" input="$input" name="ef4dc6" displayDecimals="6" />
  <evaluate extend="$ef1dc6" name="ef1dc6a" />
  <evaluate extend="$ef2dc6" name="ef2dc6a" />
  <evaluate extend="$ef3dc6" name="ef3dc6a" />
  <evaluate extend="$ef4dc6" name="ef4dc6a" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dsz" displaySmallAsZero="1E-13" />
  <evaluate function="$f2" input="$input" name="ef2dsz" displaySmallAsZero="1E-13" />
  <evaluate function="$f3" input="$input" name="ef3dsz" displaySmallAsZero="1E-13" />
  <evaluate function="$f4" input="$input" name="ef4dsz" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef1dsz" name="ef1dsza" />
  <evaluate extend="$ef2dsz" name="ef2dsza" />
  <evaluate extend="$ef3dsz" name="ef3dsza" />
  <evaluate extend="$ef4dsz" name="ef4dsza" />
  </p>

  <p>
  <m name="ef1m">$$f1($input)</m>
  <m name="ef2m">$$f2($input)</m>
  <m name="ef3m">$$f3($input)</m>
  <m name="ef4m">$$f4($input)</m>
  <m extend="$ef1m" name="ef1ma" />
  <m extend="$ef2m" name="ef2ma" />
  <m extend="$ef3m" name="ef3ma" />
  <m extend="$ef4m" name="ef4ma" />
  </p>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1a")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2a")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3a")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4a")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1m")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2m")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3m")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4m")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1ma")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2ma")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3ma")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4ma")].stateValues
                    .latex,
            ),
        ).eq("84.15");

        await updateMathInputValue({
            latex: "\\pi",
            componentIdx: await resolvePathToNodeIdx("input"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1")].stateValues
                    .latex,
            ).slice(0, 5),
        ).eq(Math.sin(Math.PI).toString().slice(0, 5));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1a")].stateValues
                    .latex,
            ).slice(0, 5),
        ).eq(Math.sin(Math.PI).toString().slice(0, 5));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2a")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3a")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4a")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1m")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2m")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3m")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4m")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1ma")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2ma")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3ma")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4ma")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
    });

    it("rounding on display, overwrite on copy", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function displayDigits="5" name="f1" symbolic="false">100sin(x)</function>
  <function displayDecimals="4" name="f2" symbolic="false">100sin(x)</function>
  <function displaySmallAsZero="1E-13" name="f3" symbolic="false">100sin(x)</function>
  <function name="f4" symbolic="false">100sin(x)</function>

  <p>Input: <mathInput name="input" prefill="1" /></p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1" />
  <evaluate function="$f2" input="$input" name="ef2" />
  <evaluate function="$f3" input="$input" name="ef3" />
  <evaluate function="$f4" input="$input" name="ef4" />
  <evaluate extend="$ef1" name="ef1dg6" displayDigits="6" />
  <evaluate extend="$ef2" name="ef2dg6" displayDigits="6" />
  <evaluate extend="$ef3" name="ef3dg6" displayDigits="6" />
  <evaluate extend="$ef4" name="ef4dg6" displayDigits="6" />
  <evaluate extend="$ef1" name="ef1dc6" displayDecimals="6" />
  <evaluate extend="$ef2" name="ef2dc6" displayDecimals="6" />
  <evaluate extend="$ef3" name="ef3dc6" displayDecimals="6" />
  <evaluate extend="$ef4" name="ef4dc6" displayDecimals="6" />
  <evaluate extend="$ef1" name="ef1dsz" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef2" name="ef2dsz" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef3" name="ef3dsz" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef4" name="ef4dsz" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef1dc6" name="ef1dg6a" displayDigits="6" />
  <evaluate extend="$ef2dc6" name="ef2dg6a" displayDigits="6" />
  <evaluate extend="$ef3dc6" name="ef3dg6a" displayDigits="6" />
  <evaluate extend="$ef4dc6" name="ef4dg6a" displayDigits="6" />
  <evaluate extend="$ef1dg6" name="ef1dc6a" displayDecimals="6" />
  <evaluate extend="$ef2dg6" name="ef2dc6a" displayDecimals="6" />
  <evaluate extend="$ef3dg6" name="ef3dc6a" displayDecimals="6" />
  <evaluate extend="$ef4dg6" name="ef4dc6a" displayDecimals="6" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dg6b" displayDigits="6" />
  <evaluate function="$f2" input="$input" name="ef2dg6b" displayDigits="6" />
  <evaluate function="$f3" input="$input" name="ef3dg6b" displayDigits="6" />
  <evaluate function="$f4" input="$input" name="ef4dg6b" displayDigits="6" />
  <evaluate extend="$ef1dg6b" name="ef1dg8" displayDigits="8" />
  <evaluate extend="$ef2dg6b" name="ef2dg8" displayDigits="8" />
  <evaluate extend="$ef3dg6b" name="ef3dg8" displayDigits="8" />
  <evaluate extend="$ef4dg6b" name="ef4dg8" displayDigits="8" />
  <evaluate extend="$ef1dg6b" name="ef1dc6b" displayDecimals="6" />
  <evaluate extend="$ef2dg6b" name="ef2dc6b" displayDecimals="6" />
  <evaluate extend="$ef3dg6b" name="ef3dc6b" displayDecimals="6" />
  <evaluate extend="$ef4dg6b" name="ef4dc6b" displayDecimals="6" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dc6c" displayDecimals="6" />
  <evaluate function="$f2" input="$input" name="ef2dc6c" displayDecimals="6" />
  <evaluate function="$f3" input="$input" name="ef3dc6c" displayDecimals="6" />
  <evaluate function="$f4" input="$input" name="ef4dc6c" displayDecimals="6" />
  <evaluate extend="$ef1dc6c" name="ef1dc7" displayDecimals="7" />
  <evaluate extend="$ef2dc6c" name="ef2dc7" displayDecimals="7" />
  <evaluate extend="$ef3dc6c" name="ef3dc7" displayDecimals="7" />
  <evaluate extend="$ef4dc6c" name="ef4dc7" displayDecimals="7" />
  <evaluate extend="$ef1dc6c" name="ef1dg6c" displayDigits="6" />
  <evaluate extend="$ef2dc6c" name="ef2dg6c" displayDigits="6" />
  <evaluate extend="$ef3dc6c" name="ef3dg6c" displayDigits="6" />
  <evaluate extend="$ef4dc6c" name="ef4dg6c" displayDigits="6" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dsza" displaySmallAsZero="1E-13" />
  <evaluate function="$f2" input="$input" name="ef2dsza" displaySmallAsZero="1E-13" />
  <evaluate function="$f3" input="$input" name="ef3dsza" displaySmallAsZero="1E-13" />
  <evaluate function="$f4" input="$input" name="ef4dsza" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef1dsza" name="ef1dsz0a" displaySmallAsZero="0" />
  <evaluate extend="$ef2dsza" name="ef2dsz0a" displaySmallAsZero="0" />
  <evaluate extend="$ef3dsza" name="ef3dsz0a" displaySmallAsZero="0" />
  <evaluate extend="$ef4dsza" name="ef4dsz0a" displaySmallAsZero="0" />
  </p>


  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6b")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6b")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6b")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6b")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6c")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6c")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6c")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6c")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6b")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6b")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6b")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6b")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6c")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6c")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6c")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6c")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg8")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg8")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg8")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg8")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc7")].stateValues
                    .latex,
            ),
        ).eq("84.1470985");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc7")].stateValues
                    .latex,
            ),
        ).eq("84.1470985");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc7")].stateValues
                    .latex,
            ),
        ).eq("84.1470985");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc7")].stateValues
                    .latex,
            ),
        ).eq("84.1470985");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz0a")]
                    .stateValues.latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz0a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz0a")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz0a")]
                    .stateValues.latex,
            ),
        ).eq("84.15");

        await updateMathInputValue({
            latex: "\\pi",
            componentIdx: await resolvePathToNodeIdx("input"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6b")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6b")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6b")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6b")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6c")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6c")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6c")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6c")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6b")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6b")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6b")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6b")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6c")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6c")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6c")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6c")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg8")].stateValues
                    .latex,
            ).slice(0, 8),
        ).eq(Math.sin(Math.PI).toString().slice(0, 8));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg8")].stateValues
                    .latex,
            ).slice(0, 8),
        ).eq(Math.sin(Math.PI).toString().slice(0, 8));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg8")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg8")].stateValues
                    .latex,
            ).slice(0, 8),
        ).eq(Math.sin(Math.PI).toString().slice(0, 8));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc7")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc7")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc7")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc7")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz0a")]
                    .stateValues.latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz0a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz0a")]
                    .stateValues.latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz0a")]
                    .stateValues.latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
    });

    it("rounding on display, overwrite on copy functions", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function extend="$f2" displayDigits="5" name="f1" />
  <function extend="$f4" displayDecimals="4" name="f2" />
  <function displaySmallAsZero="1E-13" name="f3" symbolic="false">100sin(x)</function>
  <function extend="$f3" displaySmallAsZero="0" name="f4" />

  <p>Input: <mathInput name="input" prefill="1" /></p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1" />
  <evaluate function="$f2" input="$input" name="ef2" />
  <evaluate function="$f3" input="$input" name="ef3" />
  <evaluate function="$f4" input="$input" name="ef4" />
  <evaluate extend="$ef1" name="ef1a" />
  <evaluate extend="$ef2" name="ef2a" />
  <evaluate extend="$ef3" name="ef3a" />
  <evaluate extend="$ef4" name="ef4a" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dg6" displayDigits="6" />
  <evaluate function="$f2" input="$input" name="ef2dg6" displayDigits="6" />
  <evaluate function="$f3" input="$input" name="ef3dg6" displayDigits="6" />
  <evaluate function="$f4" input="$input" name="ef4dg6" displayDigits="6" />
  <evaluate extend="$ef1dg6" name="ef1dg6a" />
  <evaluate extend="$ef2dg6" name="ef2dg6a" />
  <evaluate extend="$ef3dg6" name="ef3dg6a" />
  <evaluate extend="$ef4dg6" name="ef4dg6a" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dc6" displayDecimals="6" />
  <evaluate function="$f2" input="$input" name="ef2dc6" displayDecimals="6" />
  <evaluate function="$f3" input="$input" name="ef3dc6" displayDecimals="6" />
  <evaluate function="$f4" input="$input" name="ef4dc6" displayDecimals="6" />
  <evaluate extend="$ef1dc6" name="ef1dc6a" />
  <evaluate extend="$ef2dc6" name="ef2dc6a" />
  <evaluate extend="$ef3dc6" name="ef3dc6a" />
  <evaluate extend="$ef4dc6" name="ef4dc6a" />
  </p>

  <p>
  <evaluate function="$f1" input="$input" name="ef1dsz" displaySmallAsZero="1E-13" />
  <evaluate function="$f2" input="$input" name="ef2dsz" displaySmallAsZero="1E-13" />
  <evaluate function="$f3" input="$input" name="ef3dsz" displaySmallAsZero="1E-13" />
  <evaluate function="$f4" input="$input" name="ef4dsz" displaySmallAsZero="1E-13" />
  <evaluate extend="$ef1dsz" name="ef1dsza" />
  <evaluate extend="$ef2dsz" name="ef2dsza" />
  <evaluate extend="$ef3dsz" name="ef3dsza" />
  <evaluate extend="$ef4dsz" name="ef4dsza" />
  </p>

  <p>
  <m name="ef1m">$$f1($input)</m>
  <m name="ef2m">$$f2($input)</m>
  <m name="ef3m">$$f3($input)</m>
  <m name="ef4m">$$f4($input)</m>
  <m extend="$ef1m" name="ef1ma" />
  <m extend="$ef2m" name="ef2ma" />
  <m extend="$ef3m" name="ef3ma" />
  <m extend="$ef4m" name="ef4ma" />
  </p>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1a")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2a")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3a")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4a")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6a")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6")].stateValues
                    .latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6a")]
                    .stateValues.latex,
            ),
        ).eq("84.147098");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsza")]
                    .stateValues.latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1m")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2m")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3m")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4m")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1ma")].stateValues
                    .latex,
            ),
        ).eq("84.147");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2ma")].stateValues
                    .latex,
            ),
        ).eq("84.1471");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3ma")].stateValues
                    .latex,
            ),
        ).eq("84.15");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4ma")].stateValues
                    .latex,
            ),
        ).eq("84.15");

        await updateMathInputValue({
            latex: "\\pi",
            componentIdx: await resolvePathToNodeIdx("input"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1")].stateValues
                    .latex,
            ).slice(0, 5),
        ).eq(Math.sin(Math.PI).toString().slice(0, 5));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1a")].stateValues
                    .latex,
            ).slice(0, 5),
        ).eq(Math.sin(Math.PI).toString().slice(0, 5));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2a")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3a")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4a")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6")].stateValues
                    .latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dg6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dg6a")]
                    .stateValues.latex,
            ).slice(0, 6),
        ).eq(Math.sin(Math.PI).toString().slice(0, 6));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dc6a")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsz")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4dsza")]
                    .stateValues.latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1m")].stateValues
                    .latex,
            ).slice(0, 5),
        ).eq(Math.sin(Math.PI).toString().slice(0, 5));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2m")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3m")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4m")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef1ma")].stateValues
                    .latex,
            ).slice(0, 5),
        ).eq(Math.sin(Math.PI).toString().slice(0, 5));
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef2ma")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef3ma")].stateValues
                    .latex,
            ),
        ).eq("0");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ef4ma")].stateValues
                    .latex,
            ).slice(0, 3),
        ).eq(Math.sin(Math.PI).toString().slice(0, 3));
    });

    it(
        "evaluate numeric and symbolic for function of two variables",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p>Variable 1: <mathInput name="variable1" prefill="x" /></p>
  <p>Variable 2: <mathInput name="variable2" prefill="y" /></p>
  <p>Function: <mathInput name="formula" prefill="sin(x+y)"/></p>
  <p>Input 1 value: <mathInput name="input1" prefill="0" /></p>
  <p>Input 2 value: <mathInput name="input2" prefill="0" /></p>

  <function name="f_symbolic" variables="$variable1 $variable2" simplify="false">$formula</function>

  <function name="f_numeric" variables="$variable1 $variable2" symbolic="false" simplify="false">$formula</function>

  <p>Evaluate symbolic: 
    <evaluate name="result_symbolic" function="$f_symbolic" input="$input1 $input2" />
  </p>

  <p name="p_symbolic2">Evaluate symbolic using macro:  <m name="result_symbolic2">$$f_symbolic($input1, $input2)</m></p>

  <p>Evaluated symbolic result again: <evaluate extend="$result_symbolic" name="result_symbolic3" /></p>


  <p>Evaluate numeric: 
    <evaluate name="result_numeric" function="$f_numeric" input="$input1 $input2" />
  </p>

  <p>Evaluate numeric using macro:  <m name="result_numeric2">$$f_numeric($input1, $input2)</m></p>

  <p>Evaluated numeric result again: <evaluate extend="$result_numeric" name="result_numeric3" /></p>

  <p>Force evaluate symbolic numeric function: 
  <evaluate forceSymbolic name="result_force_symbolic_numeric" function="$f_numeric" input="$input1 $input2" />
  </p>

  <p>Force evaluate numeric symbolic function: 
  <evaluate forceNumeric name="result_force_numeric_symbolic" function="$f_symbolic" input="$input1 $input2" />
  </p>


  `,
            });

            // initial state

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", 0, 0]]);
            let result_symbolic2_name =
                stateVariables[await resolvePathToNodeIdx("result_symbolic2")]
                    .activeChildren[0].componentIdx;
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", 0, 0]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", 0, 0]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree,
            ).eq(0);
            let result_numeric2_name =
                stateVariables[await resolvePathToNodeIdx("result_numeric2")]
                    .activeChildren[0].componentIdx;
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree,
            ).eq(0);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree,
            ).eq(0);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", 0, 0]]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree,
            ).eq(0);

            // evaluate at (pi, 2pi)
            await updateMathInputValue({
                latex: "\\pi",
                componentIdx: await resolvePathToNodeIdx("input1"),
                core,
            });
            await updateMathInputValue({
                latex: "2\\pi",
                componentIdx: await resolvePathToNodeIdx("input2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree,
            ).closeTo(0, 1e-10);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree,
            ).closeTo(0, 1e-10);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree,
            ).closeTo(0, 1e-10);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree,
            ).closeTo(0, 1e-10);

            // change variable
            await updateMathInputValue({
                latex: "u",
                componentIdx: await resolvePathToNodeIdx("variable1"),
                core,
            });
            await updateMathInputValue({
                latex: "v",
                componentIdx: await resolvePathToNodeIdx("variable2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "x", "y"]]);
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "x", "y"]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "x", "y"]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree,
            ).eqls(NaN);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree,
            ).eqls(NaN);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree,
            ).eqls(NaN);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "x", "y"]]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree,
            ).eqls(NaN);

            // change formula to use new variables
            await updateMathInputValue({
                latex: "\\sin(u+v)",
                componentIdx: await resolvePathToNodeIdx("formula"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree,
            ).closeTo(0, 1e-10);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree,
            ).closeTo(0, 1e-10);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree,
            ).closeTo(0, 1e-10);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls(["apply", "sin", ["+", "pi", ["*", 2, "pi"]]]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree,
            ).closeTo(0, 1e-10);
        },
    );

    it("function of multiple variables", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>Variables: <mathInput list name="variablesOrig" prefill="x,y" /></p>
  <p>Function: <mathInput name="formula" prefill="sin(x+y)"/></p>
  <p>Input: <mathInput list name="inputOrig" prefill="0,0" /></p>
  <mathList name="input" hide>$inputOrig.list</mathList>
  <mathList name="variables" hide>$variablesOrig.list</mathList>

  <function name="f" variables="$variables" symbolic simplify>$formula</function>

  <p>Evaluate 1: 
    <evaluate name="result1" function="$f" input="$input" />
  </p>

  <p>Evaluate 2:  <m name="result2">$$f($input)</m></p>

  <p>Evaluate 3: <evaluate extend="$result1" name="result3" /></p>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls(0);
        let result2Name =
            stateVariables[await resolvePathToNodeIdx("result2")]
                .activeChildren[0].componentIdx;
        expect(stateVariables[result2Name].stateValues.value.tree).eqls(0);
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls(0);

        // evaluate at (pi, pi/2)
        await updateMathInputValue({
            latex: "\\pi, \\pi/2",
            componentIdx: await resolvePathToNodeIdx("inputOrig"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls(-1);
        expect(stateVariables[result2Name].stateValues.value.tree).eqls(-1);
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls(-1);

        // change variables to 3D
        await updateMathInputValue({
            latex: "x,y,z",
            componentIdx: await resolvePathToNodeIdx("variablesOrig"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls("＿");
        expect(stateVariables[result2Name].stateValues.value.tree).eqls("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls("＿");

        // change input to 3D
        await updateMathInputValue({
            latex: "\\pi, \\pi/2,3",
            componentIdx: await resolvePathToNodeIdx("inputOrig"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls(-1);
        expect(stateVariables[result2Name].stateValues.value.tree).eqls(-1);
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls(-1);

        // change formula to use all variables
        await updateMathInputValue({
            latex: "z\\sin(x+y)",
            componentIdx: await resolvePathToNodeIdx("formula"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls(-3);
        expect(stateVariables[result2Name].stateValues.value.tree).eqls(-3);
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls(-3);

        // add fourth variable to formula
        await updateMathInputValue({
            latex: "z\\sin(x+y/w)",
            componentIdx: await resolvePathToNodeIdx("formula"),
            core,
        });

        // `-3sin(pi/(2w))`, not `3sin(pi + pi/(2w))`: simplify knows
        // `sin(pi + x) = -sin(x)`. Legacy's did not, so the old expectation
        // recorded the unreduced substitution. Same value, one fewer term.
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls(["*", -3, ["apply", "sin", ["/", "pi", ["*", 2, "w"]]]]);
        expect(stateVariables[result2Name].stateValues.value.tree).eqls([
            "*",
            -3,
            ["apply", "sin", ["/", "pi", ["*", 2, "w"]]],
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls(["*", -3, ["apply", "sin", ["/", "pi", ["*", 2, "w"]]]]);

        // add 4th input
        await updateMathInputValue({
            latex: "\\pi, \\pi/2,3,3",
            componentIdx: await resolvePathToNodeIdx("inputOrig"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls("＿");
        expect(stateVariables[result2Name].stateValues.value.tree).eqls("＿");
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls("＿");

        // add 4th variable
        await updateMathInputValue({
            latex: "x,y,z,w",
            componentIdx: await resolvePathToNodeIdx("variablesOrig"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("result1")].stateValues
                .value.tree,
        ).eqls(["/", -3, 2]);
        expect(stateVariables[result2Name].stateValues.value.tree).eqls([
            "/",
            -3,
            2,
        ]);
        expect(
            stateVariables[await resolvePathToNodeIdx("result3")].stateValues
                .value.tree,
        ).eqls(["/", -3, 2]);
    });

    // A tuple, written or entered, is one math, and so one argument (LISTS-1.7): given alone to a function of two variables (forms 1, 5 and 7)
    // it is missing the second, and the result is a blank. A list, or two
    // maths, gives the two arguments.
    it(
        "different input forms for function of two variables",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="f" variables="x y" symbolic simplify>x^2/y^3</function>
  <p>Input as vector: <mathInput name="input1" prefill="(2,3)" /></p>
  <p>Input as list: <mathInput list name="input2Orig" prefill="2,3" /></p>
  <mathList name="input2" hide>$input2Orig.list</mathList>
 
  <graph>
    <point name="A" x="2" y="5" />
    <point name="B" x="3" y="6" />
  </graph>
  <collect name="col" componentType="point" from="$_graph1" />
  <mathList name="input3"><repeat for="$col" valueName="cItem">$cItem.x</repeat></mathList>

  <p>Separate inputs: <mathInput name="input4a" prefill="2" /> 
  <mathInput name="input4b" prefill="3" /></p>


  <p>Evaluate 1a: 
    <evaluate name="result1a" function="$f" input="$input1" />
  </p>
  <p>Evaluate 1b:  <m name="result1b">$$f($input1)</m></p>

  <p>Evaluate 2a: 
    <evaluate name="result2a" function="$f" input="$input2" />
  </p>
  <!-- a list given as the one argument gives its items as the
  arguments, as <evaluate input> reads it (LISTS-1.7) -->
  <p>Evaluate 2b:  <m name="result2b">$$f($input2)</m></p>

  <p>Evaluate 3a: 
    <evaluate name="result3a" function="$f" input="$input3" />
  </p>
  <p>Evaluate 3b:  <m name="result3b">$$f($input3)</m></p>

  <p>Evaluate 4a: 
    <evaluate name="result4a" function="$f" input="$input4a $input4b" />
  </p>
  <p>Evaluate 4b:  <m name="result4b">$$f($input4a,$input4b)</m></p>
  <p>Evaluate 4c:  <m name="result4c">$$f($input4a, $input4b)</m></p>

  <p>Evaluate 5a: 
    <evaluate name="result5a" function="$f" input="($input4a,$input4b)" />
  </p>
  <p>Evaluate 5b:  <m name="result5b">$$f(($input4a,$input4b))</m></p>
  <p>Evaluate 5c:  <m name="result5c">$$f(($input4a, $input4b))</m></p>
  <p>Evaluate 5d: 
    <evaluate name="result5d" function="$f" input="($input4a, $input4b)" />
  </p>

  <p>Evaluate 6a: 
    <evaluate name="result6a" function="$f" input="2 3" />
  </p>
  <p>Evaluate 6b:  <m name="result6b">$$f(2,3)</m></p>
  <p>Evaluate 6c:  <m name="result6c">$$f(2, 3)</m></p>

  <p>Evaluate 7a: 
    <evaluate name="result7a" function="$f" input="(2,3)" />
  </p>
  <p>Evaluate 7b:  <m name="result7b">$$f((2,3))</m></p>
  <p>Evaluate 7c:  <m name="result7c">$$f((2, 3))</m></p>
  <p>Evaluate 7d: 
    <evaluate name="result7d" function="$f" input="(2, 3)" />
  </p>

  `,
            });

            // initial state

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("result1a")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result1b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[await resolvePathToNodeIdx("result2a")]
                    .stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result2b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3a")]
                    .stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result3b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result4a")]
                    .stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result4b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result4c")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result5a")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result5b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result5c")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[await resolvePathToNodeIdx("result5d")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[await resolvePathToNodeIdx("result6a")]
                    .stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result6b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result6c")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 4, 27]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result7a")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result7b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result7c")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[await resolvePathToNodeIdx("result7d")]
                    .stateValues.value.tree,
            ).eqls("＿");

            // change inputs, use altvector
            await updateMathInputValue({
                latex: "\\langle -3,5\\rangle",
                componentIdx: await resolvePathToNodeIdx("input1"),
                core,
            });
            await updateMathInputValue({
                latex: "-3,5",
                componentIdx: await resolvePathToNodeIdx("input2Orig"),
                core,
            });
            await updateMathInputValue({
                latex: "-3",
                componentIdx: await resolvePathToNodeIdx("input4a"),
                core,
            });
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("input4b"),
                core,
            });

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("A"),
                x: -3,
                y: 7,
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("B"),
                x: 5,
                y: -9,
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1a")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result1b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[await resolvePathToNodeIdx("result2a")]
                    .stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result2b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3a")]
                    .stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result3b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result4a")]
                    .stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result4b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result4c")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls(["/", 9, 125]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result5a")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result5b")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[
                    stateVariables[await resolvePathToNodeIdx("result5c")]
                        .activeChildren[0].componentIdx
                ].stateValues.value.tree,
            ).eqls("＿");
            expect(
                stateVariables[await resolvePathToNodeIdx("result5d")]
                    .stateValues.value.tree,
            ).eqls("＿");
        },
    );

    it(
        "evaluate numeric and symbolic for vector-valued function of two variables",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p>Variable 1: <mathInput name="variable1" prefill="x" /></p>
  <p>Variable 2: <mathInput name="variable2" prefill="y" /></p>
  <p>Function: <mathInput name="formula" prefill="(sin(x+y), cos(x-y))"/></p>
  <p>Input 1 value: <mathInput name="input1" prefill="0" /></p>
  <p>Input 2 value: <mathInput name="input2" prefill="0" /></p>

  <function name="f_symbolic" variables="$variable1 $variable2" simplify="numbersPreserveOrder" displaySmallAsZero >$formula</function>

  <function name="f_numeric" variables="$variable1 $variable2" symbolic="false" simplify="numbersPreserveOrder" displaySmallAsZero >$formula</function>

  <p>Evaluate symbolic: 
    <evaluate name="result_symbolic" function="$f_symbolic" input="$input1 $input2" />
  </p>

  <p name="p_symbolic2">Evaluate symbolic using macro:  <m name="result_symbolic2">$$f_symbolic($input1, $input2)</m></p>

  <p>Evaluated symbolic result again: <evaluate extend="$result_symbolic" name="result_symbolic3" /></p>


  <p>Evaluate numeric: 
    <evaluate name="result_numeric" function="$f_numeric" input="$input1 $input2" />
  </p>

  <p>Evaluate numeric using macro:  <m name="result_numeric2">$$f_numeric($input1, $input2)</m></p>

  <p>Evaluated numeric result again: <evaluate extend="$result_numeric" name="result_numeric3" /></p>

  <p>Force evaluate symbolic numeric function: 
  <evaluate forceSymbolic name="result_force_symbolic_numeric" function="$f_numeric" input="$input1 $input2" />
  </p>

  <p>Force evaluate numeric symbolic function: 
  <evaluate forceNumeric name="result_force_numeric_symbolic" function="$f_symbolic" input="$input1 $input2" />
  </p>


  `,
            });

            // initial state
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls(["vector", ["apply", "sin", 0], ["apply", "cos", 0]]);
            let result_symbolic2_name =
                stateVariables[await resolvePathToNodeIdx("result_symbolic2")]
                    .activeChildren[0].componentIdx;
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls(["vector", ["apply", "sin", 0], ["apply", "cos", 0]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls(["vector", ["apply", "sin", 0], ["apply", "cos", 0]]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree,
            ).eqls(["vector", 0, 1]);
            let result_numeric2_name =
                stateVariables[await resolvePathToNodeIdx("result_numeric2")]
                    .activeChildren[0].componentIdx;
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree,
            ).eqls(["vector", 0, 1]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 0, 1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls(["vector", ["apply", "sin", 0], ["apply", "cos", 0]]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree,
            ).eqls(["vector", 0, 1]);

            // evaluate at (pi, 2pi)
            await updateMathInputValue({
                latex: "\\pi",
                componentIdx: await resolvePathToNodeIdx("input1"),
                core,
            });
            await updateMathInputValue({
                latex: "2\\pi",
                componentIdx: await resolvePathToNodeIdx("input2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_numeric")
                ].stateValues.value.tree.map((x) =>
                    typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree.map(
                    (x) =>
                        typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_numeric3")
                ].stateValues.value.tree.map((x) =>
                    typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree.map((x) =>
                    typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);

            // change variable
            await updateMathInputValue({
                latex: "u",
                componentIdx: await resolvePathToNodeIdx("variable1"),
                core,
            });
            await updateMathInputValue({
                latex: "v",
                componentIdx: await resolvePathToNodeIdx("variable2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "x", "y"]],
                ["apply", "cos", ["+", "x", ["-", "y"]]],
            ]);
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "x", "y"]],
                ["apply", "cos", ["+", "x", ["-", "y"]]],
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "x", "y"]],
                ["apply", "cos", ["+", "x", ["-", "y"]]],
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree[1],
            ).eqls(NaN);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric")]
                    .stateValues.value.tree[2],
            ).eqls(NaN);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree[1],
            ).eqls(NaN);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree[2],
            ).eqls(NaN);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree[1],
            ).eqls(NaN);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_numeric3")]
                    .stateValues.value.tree[2],
            ).eqls(NaN);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "x", "y"]],
                ["apply", "cos", ["+", "x", ["-", "y"]]],
            ]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree[1],
            ).eqls(NaN);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree[2],
            ).eqls(NaN);

            // change formula to use new variables
            await updateMathInputValue({
                latex: "(\\sin(u+v), \\cos(u-v))",
                componentIdx: await resolvePathToNodeIdx("formula"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic")]
                    .stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[result_symbolic2_name].stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result_symbolic3")]
                    .stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_numeric")
                ].stateValues.value.tree.map((x) =>
                    typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
            expect(
                stateVariables[result_numeric2_name].stateValues.value.tree.map(
                    (x) =>
                        typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_numeric3")
                ].stateValues.value.tree.map((x) =>
                    typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_symbolic_numeric")
                ].stateValues.value.tree,
            ).eqls([
                "vector",
                ["apply", "sin", ["+", "pi", ["*", 2, "pi"]]],
                ["apply", "cos", ["+", "pi", ["*", -2, "pi"]]],
            ]);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("result_force_numeric_symbolic")
                ].stateValues.value.tree.map((x) =>
                    typeof x === "number" && round(x, 10) === 0 ? 0 : x,
                ),
            ).eqls(["vector", 0, -1]);
        },
    );

    it(
        "vector-valued function of multiple variables",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p>Variables: <mathInput list name="variablesOrig" prefill="x,y" /></p>
  <p>Function: <mathInput name="formula" prefill="(x+y, x-y)"/></p>
  <p>Input: <mathInput list name="inputOrig" prefill="0,0" /></p>
  <mathList name="input" hide>$inputOrig.list</mathList>
  <mathList name="variables" hide>$variablesOrig.list</mathList>

  <function name="f" variables="$variables" symbolic simplify displaySmallAsZero>$formula</function>

  <p>Evaluate 1: 
    <evaluate name="result1" function="$f" input="$input" />
  </p>

  <p>Evaluate 2:  <m name="result2">$$f($input)</m></p>

  <p>Evaluate 3: <evaluate extend="$result1" name="result3" /></p>
  `,
            });

            // initial state
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 0, 0]);
            let result2Name =
                stateVariables[await resolvePathToNodeIdx("result2")]
                    .activeChildren[0].componentIdx;
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                0,
                0,
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 0, 0]);

            // evaluate at (7,3)
            await updateMathInputValue({
                latex: "7,3",
                componentIdx: await resolvePathToNodeIdx("inputOrig"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 10, 4]);
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                10,
                4,
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 10, 4]);

            // change variables to 3D
            await updateMathInputValue({
                latex: "x,y,z",
                componentIdx: await resolvePathToNodeIdx("variablesOrig"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(stateVariables[result2Name].stateValues.value.tree).eqls(
                "＿",
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls("＿");

            // change input to 3D
            await updateMathInputValue({
                latex: "7,3,2",
                componentIdx: await resolvePathToNodeIdx("inputOrig"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 10, 4]);
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                10,
                4,
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 10, 4]);

            // change formula to use all variables
            await updateMathInputValue({
                latex: "(zx+y, x-yz)",
                componentIdx: await resolvePathToNodeIdx("formula"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1]);
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                17,
                1,
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1]);

            // add third dimension
            await updateMathInputValue({
                latex: "(zx+y, x-yz,xyz)",
                componentIdx: await resolvePathToNodeIdx("formula"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1, 42]);
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                17,
                1,
                42,
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1, 42]);

            // add fourth variable and 4th dimension to formula
            await updateMathInputValue({
                latex: "(zx+y, x-yz,xyzw,w)",
                componentIdx: await resolvePathToNodeIdx("formula"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numInputs,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numOutputs,
            ).eq(4);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1, ["*", 42, "w"], "w"]);
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                17,
                1,
                ["*", 42, "w"],
                "w",
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1, ["*", 42, "w"], "w"]);

            // add 4th input
            await updateMathInputValue({
                latex: "7,3,2,5",
                componentIdx: await resolvePathToNodeIdx("inputOrig"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls("＿");
            expect(stateVariables[result2Name].stateValues.value.tree).eqls(
                "＿",
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls("＿");

            // add 4th variable
            await updateMathInputValue({
                latex: "x,y,z,w",
                componentIdx: await resolvePathToNodeIdx("variablesOrig"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("result1")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1, 210, 5]);
            expect(stateVariables[result2Name].stateValues.value.tree).eqls([
                "vector",
                17,
                1,
                210,
                5,
            ]);
            expect(
                stateVariables[await resolvePathToNodeIdx("result3")]
                    .stateValues.value.tree,
            ).eqls(["vector", 17, 1, 210, 5]);
        },
    );

    // A function whose formula evaluates a vector-valued function at its own
    // variable has the outputs of that vector, one each, also when a tuple is
    // the one argument that makes it a vector (`$$f2((x,1))` of `f2 = 2x`).
    // Each output used to be the whole vector or a blank: `((6, 2), ＿)`.
    it("function defined by evaluating a vector-valued function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function name="f1">(2x,2)</function>
  <function name="f2">2x</function>
  <function name="h" variables="s t">(s+t, s t)</function>
  <function name="g1">$$f1(x)</function>
  <function name="g2">$$f2((x,1))</function>
  <function name="g3" variables="x y">$$h(x,y)</function>
  <function name="g4">$$f1(x)+(1,1)</function>
  <math name="r1">$$g1(3)</math>
  <math name="r2">$$g2(3)</math>
  <math name="r3">$$g3(2,3)</math>
  <math name="r4">$$g4(3)</math>
  <evaluate name="r5" function="$g1" input="3" forceSymbolic />
  <function name="h1">x^2</function>
  <function name="k">(x,x^2,x^3)</function>
  <function name="g6" numOutputs="2">$$h1(x)</function>
  <function name="g7" numOutputs="3">$$f1(x)</function>
  <function name="g8" numOutputs="2">$$k(x)</function>
  <math name="r6">$$g6(3)</math>
  <math name="r7">$$g7(3)</math>
  <math name="r8">$$g8(3)</math>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const value = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.value
                .tree;
        expect(await value("r1")).eqls(["vector", 6, 2]);
        expect(await value("r2")).eqls(["vector", 6, 2]);
        expect(await value("r3")).eqls(["vector", 5, 6]);
        expect(await value("r4")).eqls(["vector", 7, 3]);
        expect(await value("r5")).eqls(["vector", 6, 2]);
        // A `numOutputs` written different from the formula's: the same
        // outputs as a formula without an `<evaluate>` gives.
        expect(await value("r6")).eqls(["vector", 9, "\uff3f"]);
        expect(await value("r7")).eqls(["vector", 6, 2, "\uff3f"]);
        expect(await value("r8")).eqls(["vector", 3, 9]);
    });

    // The same, evaluated numerically: each output a number, not NaN
    // (#2781).
    it("function defined by evaluating a vector-valued function, numerically", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function name="f1">(2x,2)</function>
  <function name="h" variables="s t">(s+t, s t)</function>
  <function name="h1">x^2</function>
  <function name="g1" symbolic="false">$$f1(x)</function>
  <function name="g3" variables="x y" symbolic="false">$$h(x,y)</function>
  <function name="g5">$$f1(x)</function>
  <function name="g6" numOutputs="2" symbolic="false">$$h1(x)</function>
  <function name="g7" numOutputs="3" symbolic="false">$$f1(x)</function>
  <math name="r1">$$g1(3)</math>
  <math name="r3">$$g3(2,3)</math>
  <evaluate name="r5" function="$g5" input="3" forceNumeric />
  <math name="r6">$$g6(3)</math>
  <math name="r7">$$g7(3)</math>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const value = async (name: string) =>
            stateVariables[await resolvePathToNodeIdx(name)].stateValues.value
                .tree;
        expect(await value("r1")).eqls(["vector", 6, 2]);
        expect(await value("r3")).eqls(["vector", 5, 6]);
        expect(await value("r5")).eqls(["vector", 6, 2]);
        // a `numOutputs` written different from the formula's: as the
        // symbolic route gives, a number missing as NaN
        expect(await value("r6")).eqls(["vector", 9, NaN]);
        expect(await value("r7")).eqls(["vector", 6, 2, NaN]);
    });

    it("change variables of symbolic function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function name="f" variables="s t" symbolic simplify expand>st^2</function></p>
  <p>g: <function name="g" variables="t s" simplify expand>$f.formula</function></p>

  <p name="pf1">f(u, v+w) = $$f(u, v+w)</p>
  <p name="pf2">f(a+b, c) = $$f(a+b, c)</p>
  <p name="pg1">g(u, v+w) = $$g(u, v+w)</p>
  <p name="pg2">g(a+b, c) = $$g(a+b, c)</p>

  `,
        });

        // initial state
        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("pf1")].stateValues.text,
        ).eq("f(u, v+w) = u v² + 2 u v w + u w²");
        expect(
            stateVariables[await resolvePathToNodeIdx("pf2")].stateValues.text,
        ).eq("f(a+b, c) = a c² + b c²");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg1")].stateValues.text,
        ).eq("g(u, v+w) = u² v + u² w");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg2")].stateValues.text,
        ).eq("g(a+b, c) = a² c + 2 a b c + b² c");
    });

    it("change variables of numeric function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function name="f" variables="s t" symbolic="false">st^2</function></p>
  <p>g: <function name="g" variables="t s" symbolic="false">$f.formula</function></p>

  <p name="pf">f(2, -3) = $$f(2, -3)</p>
  <p name="pg">g(2, -3) = $$g(2, -3)</p>

  `,
        });

        // initial state
        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("pf")].stateValues.text,
        ).eq("f(2, -3) = 18");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg")].stateValues.text,
        ).eq("g(2, -3) = -12");
    });

    it("change variables of interpolated function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function name="f" variables="s" maxima="(3,4)" /></p>
  <p>g: <function name="g" variables="t">$f</function></p>

  <p name="pf1">f(3) = $$f(3)</p>
  <p name="pf2">f(4) = $$f(4)</p>
  <p name="pf3">f(5) = $$f(5)</p>
  <p name="pg1">g(3) = $$g(3)</p>
  <p name="pg2">g(4) = $$g(4)</p>
  <p name="pg3">g(5) = $$g(5)</p>

  `,
        });

        // initial state
        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("pf1")].stateValues.text,
        ).eq("f(3) = 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("pf2")].stateValues.text,
        ).eq("f(4) = 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("pf3")].stateValues.text,
        ).eq("f(5) = 0");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg1")].stateValues.text,
        ).eq("g(3) = 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg2")].stateValues.text,
        ).eq("g(4) = 3");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg3")].stateValues.text,
        ).eq("g(5) = 0");
    });

    it("evaluate at asymptotes", { timeout: 200000 }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f1: <function name="f1" symbolic="false">1/x</function></p>
  <p>f2: <function name="f2" symbolic="false">1/(-x)</function></p>
  <p>f3: <function name="f3" symbolic="false">-1/x</function></p>
  <p>f4: <function name="f4" symbolic="false">-1/(-x)</function></p>
  <p>f5: <function name="f5" symbolic="false">1/(x(x-1))</function></p>
  <p>f6: <function name="f6" symbolic="false">1/(x(x+1))</function></p>
  <p>f7: <function name="f7" symbolic="false">1/(x(x+1)(x-1))</function></p>
  <p>f5a: <function name="f5a" symbolic="false">1/x*1/(x-1)</function></p>
  <p>f6a: <function name="f6a" symbolic="false">1/x*1/(x+1)</function></p>
  <p>f7a: <function name="f7a" symbolic="false">1/x*1/(x+1)*1/(x-1)</function></p>

  <p><evaluate function="$f1" input="0" name="f10n" /></p>
  <p><evaluate function="$f1" input="0" name="f10s" forceSymbolic simplify /></p>
  <p><evaluate function="$f2" input="0" name="f20n" /></p>
  <p><evaluate function="$f2" input="0" name="f20s" forceSymbolic simplify /></p>
  <p><evaluate function="$f3" input="0" name="f30n" /></p>
  <p><evaluate function="$f3" input="0" name="f30s" forceSymbolic simplify /></p>
  <p><evaluate function="$f4" input="0" name="f40n" /></p>
  <p><evaluate function="$f4" input="0" name="f40s" forceSymbolic simplify /></p>

  <p><evaluate function="$f5" input="0" name="f50n" /></p>
  <p><evaluate function="$f5" input="0" name="f50s" forceSymbolic simplify /></p>
  <p><evaluate function="$f5" input="1" name="f51n" /></p>
  <p><evaluate function="$f5" input="1" name="f51s" forceSymbolic simplify /></p>

  <p><evaluate function="$f6" input="0" name="f60n" /></p>
  <p><evaluate function="$f6" input="0" name="f60s" forceSymbolic simplify /></p>
  <p><evaluate function="$f6" input="-1" name="f6n1n" /></p>
  <p><evaluate function="$f6" input="-1" name="f6n1s" forceSymbolic simplify /></p>

  <p><evaluate function="$f7" input="0" name="f70n" /></p>
  <p><evaluate function="$f7" input="0" name="f70s" forceSymbolic simplify /></p>
  <p><evaluate function="$f7" input="1" name="f71n" /></p>
  <p><evaluate function="$f7" input="1" name="f71s" forceSymbolic simplify /></p>
  <p><evaluate function="$f7" input="-1" name="f7n1n" /></p>
  <p><evaluate function="$f7" input="-1" name="f7n1s" forceSymbolic simplify /></p>


  <p><evaluate function="$f5a" input="0" name="f5a0n" /></p>
  <p><evaluate function="$f5a" input="0" name="f5a0s" forceSymbolic simplify /></p>
  <p><evaluate function="$f5a" input="1" name="f5a1n" /></p>
  <p><evaluate function="$f5a" input="1" name="f5a1s" forceSymbolic simplify /></p>

  <p><evaluate function="$f6a" input="0" name="f6a0n" /></p>
  <p><evaluate function="$f6a" input="0" name="f6a0s" forceSymbolic simplify /></p>
  <p><evaluate function="$f6a" input="-1" name="f6an1n" /></p>
  <p><evaluate function="$f6a" input="-1" name="f6an1s" forceSymbolic simplify /></p>

  <p><evaluate function="$f7a" input="0" name="f7a0n" /></p>
  <p><evaluate function="$f7a" input="0" name="f7a0s" forceSymbolic simplify /></p>
  <p><evaluate function="$f7a" input="1" name="f7a1n" /></p>
  <p><evaluate function="$f7a" input="1" name="f7a1s" forceSymbolic simplify /></p>
  <p><evaluate function="$f7a" input="-1" name="f7an1n" /></p>
  <p><evaluate function="$f7a" input="-1" name="f7an1s" forceSymbolic simplify /></p>

  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f10n")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f10s")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f20n")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f20s")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f30n")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f30s")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f40n")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f40s")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f50n")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f50s")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f51n")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f51s")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f60n")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f60s")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f6n1n")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f6n1s")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f70n")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f70s")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f71n")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f71s")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7n1n")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7n1s")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5a0n")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5a0s")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5a1n")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5a1s")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f6a0n")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f6a0s")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f6an1n")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f6an1s")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7a0n")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7a0s")].stateValues
                .text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7a1n")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7a1s")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7an1n")].stateValues
                .text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f7an1s")].stateValues
                .text,
        ).eq("∞");
    });

    it("evaluate at infinity", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f1: <function name="f1" symbolic="false">1/x</function></p>
  <p>f2: <function name="f2" symbolic="false">1/(-x)</function></p>
  <p>f3: <function name="f3" symbolic="false">x^3</function></p>
  <p>f4: <function name="f4" symbolic="false">(-x)^3</function></p>
  <p>f5: <function name="f5" symbolic="false">sin(x)</function></p>

  <p><evaluate function="$f1" input="Infinity" name="f1pn" /></p>
  <p><evaluate function="$f1" input="Infinity" name="f1ps" forceSymbolic simplify /></p>
  <p><evaluate function="$f1" input="-Infinity" name="f1mn" /></p>
  <p><evaluate function="$f1" input="-Infinity" name="f1ms" forceSymbolic simplify /></p>

  <p><evaluate function="$f2" input="Infinity" name="f2pn" /></p>
  <p><evaluate function="$f2" input="Infinity" name="f2ps" forceSymbolic simplify /></p>
  <p><evaluate function="$f2" input="-Infinity" name="f2mn" /></p>
  <p><evaluate function="$f2" input="-Infinity" name="f2ms" forceSymbolic simplify /></p>

  <p><evaluate function="$f3" input="Infinity" name="f3pn" /></p>
  <p><evaluate function="$f3" input="Infinity" name="f3ps" forceSymbolic simplify /></p>
  <p><evaluate function="$f3" input="-Infinity" name="f3mn" /></p>
  <p><evaluate function="$f3" input="-Infinity" name="f3ms" forceSymbolic simplify /></p>

  <p><evaluate function="$f4" input="Infinity" name="f4pn" /></p>
  <p><evaluate function="$f4" input="Infinity" name="f4ps" forceSymbolic simplify /></p>
  <p><evaluate function="$f4" input="-Infinity" name="f4mn" /></p>
  <p><evaluate function="$f4" input="-Infinity" name="f4ms" forceSymbolic simplify /></p>

  <p><evaluate function="$f5" input="Infinity" name="f5pn" /></p>
  <p><evaluate function="$f5" input="Infinity" name="f5ps" forceSymbolic simplify /></p>
  <p><evaluate function="$f5" input="-Infinity" name="f5mn" /></p>
  <p><evaluate function="$f5" input="-Infinity" name="f5ms" forceSymbolic simplify /></p>

  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f1pn")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1ps")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1mn")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1ms")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2pn")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ps")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2mn")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ms")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3pn")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ps")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3mn")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ms")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4pn")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ps")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4mn")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ms")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5pn")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5ps")].stateValues.text,
        ).eq("sin(∞)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5mn")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5ms")].stateValues.text,
        ).eq("sin(-∞)");
    });

    it("evaluate at infinity, interpolated functions", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f1: <function name="f1" through="(-10,2) (10,2)" /></p>
  <p>f2: <function name="f2" through="(-10,2) (10,4)" /></p>
  <p>f3: <function name="f3" through="(-10,2) (10,-4)" /></p>
  <p>f4: <function name="f4" minima="(-5,2)" maxima="(5,8)" /></p>
  <p>f5: <function name="f5" minima="(5,2)" maxima="(-5,8)" /></p>

  <p><evaluate function="$f1" input="Infinity" name="f1pn" /></p>
  <p><evaluate function="$f1" input="-Infinity" name="f1mn" /></p>

  <p><evaluate function="$f2" input="Infinity" name="f2pn" /></p>
  <p><evaluate function="$f2" input="-Infinity" name="f2mn" /></p>

  <p><evaluate function="$f3" input="Infinity" name="f3pn" /></p>
  <p><evaluate function="$f3" input="-Infinity" name="f3mn" /></p>

  <p><evaluate function="$f4" input="Infinity" name="f4pn" /></p>
  <p><evaluate function="$f4" input="-Infinity" name="f4mn" /></p>

  <p><evaluate function="$f5" input="Infinity" name="f5pn" /></p>
  <p><evaluate function="$f5" input="-Infinity" name="f5mn" /></p>

  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f1pn")].stateValues.text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1mn")].stateValues.text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2pn")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2mn")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3pn")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3mn")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4pn")].stateValues.text,
        ).eq("-∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4mn")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5pn")].stateValues.text,
        ).eq("∞");
        expect(
            stateVariables[await resolvePathToNodeIdx("f5mn")].stateValues.text,
        ).eq("-∞");
    });

    it(
        "evaluate at domain boundary, numeric",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p>f1: <function name="f1" domain="(-pi,pi)" displaySmallAsZero symbolic="false">sin(x)</function></p>
  <p>f2: <function name="f2" domain="(-pi,pi]" displaySmallAsZero symbolic="false">sin(x)</function></p>
  <p>f3: <function name="f3" domain="[-pi,pi]" displaySmallAsZero symbolic="false">sin(x)</function></p>
  <p>f4: <function name="f4" domain="[-pi,pi)" displaySmallAsZero symbolic="false">sin(x)</function></p>

  <p><evaluate function="$f1" input="-pi" name="f1l" /></p>
  <p><evaluate function="$f1" input="pi" name="f1r" /></p>
  <p><evaluate function="$f1" input="0" name="f1m" /></p>

  <p><evaluate function="$f2" input="-pi" name="f2l" /></p>
  <p><evaluate function="$f2" input="pi" name="f2r" /></p>
  <p><evaluate function="$f2" input="0" name="f2m" /></p>

  <p><evaluate function="$f3" input="-pi" name="f3l" /></p>
  <p><evaluate function="$f3" input="pi" name="f3r" /></p>
  <p><evaluate function="$f3" input="0" name="f3m" /></p>

  <p><evaluate function="$f4" input="-pi" name="f4l" /></p>
  <p><evaluate function="$f4" input="pi" name="f4r" /></p>
  <p><evaluate function="$f4" input="0" name="f4m" /></p>

  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("f1l")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1r")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1m")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2l")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2r")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2m")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3l")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3r")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3m")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4l")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4r")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4m")].stateValues
                    .text,
            ).eq("0");

            // test functions
            let f1 = (
                await core.core!.components![await resolvePathToNodeIdx("f1")]
                    .stateValues.fs
            )[0];
            let f2 = (
                await core.core!.components![await resolvePathToNodeIdx("f2")]
                    .stateValues.fs
            )[0];
            let f3 = (
                await core.core!.components![await resolvePathToNodeIdx("f3")]
                    .stateValues.fs
            )[0];
            let f4 = (
                await core.core!.components![await resolvePathToNodeIdx("f4")]
                    .stateValues.fs
            )[0];

            expect(f1(-Math.PI)).eqls(NaN);
            expect(f1(0)).eqls(0);
            expect(f1(Math.PI)).eqls(NaN);
            expect(f2(-Math.PI)).eqls(NaN);
            expect(f2(0)).eqls(0);
            expect(f2(Math.PI)).closeTo(0, 1e-14);
            expect(f3(-Math.PI)).closeTo(0, 1e-14);
            expect(f3(0)).eqls(0);
            expect(f3(Math.PI)).closeTo(0, 1e-14);
            expect(f4(-Math.PI)).closeTo(0, 1e-14);
            expect(f4(0)).eqls(0);
            expect(f4(Math.PI)).eqls(NaN);
        },
    );

    it("evaluate at domain boundary, symbolic", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f1: <function name="f1" domain="(-pi,pi)" displaySmallAsZero>sin(x)</function></p>
  <p>f2: <function name="f2" domain="(-pi,pi]" displaySmallAsZero>sin(x)</function></p>
  <p>f3: <function name="f3" domain="[-pi,pi]" displaySmallAsZero>sin(x)</function></p>
  <p>f4: <function name="f4" domain="[-pi,pi)" displaySmallAsZero>sin(x)</function></p>

  <p><evaluate function="$f1" input="-pi" name="f1l" /></p>
  <p><evaluate function="$f1" input="pi" name="f1r" /></p>
  <p><evaluate function="$f1" input="0" name="f1m" /></p>
  <p><evaluate function="$f1" input="10y" name="f1y" /></p>

  <p><evaluate function="$f2" input="-pi" name="f2l" /></p>
  <p><evaluate function="$f2" input="pi" name="f2r" /></p>
  <p><evaluate function="$f2" input="0" name="f2m" /></p>
  <p><evaluate function="$f2" input="10y" name="f2y" /></p>

  <p><evaluate function="$f3" input="-pi" name="f3l" /></p>
  <p><evaluate function="$f3" input="pi" name="f3r" /></p>
  <p><evaluate function="$f3" input="0" name="f3m" /></p>
  <p><evaluate function="$f3" input="10y" name="f3y" /></p>

  <p><evaluate function="$f4" input="-pi" name="f4l" /></p>
  <p><evaluate function="$f4" input="pi" name="f4r" /></p>
  <p><evaluate function="$f4" input="0" name="f4m" /></p>
  <p><evaluate function="$f4" input="10y" name="f4y" /></p>

  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f1l")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1r")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1m")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1y")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2l")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2r")].stateValues.text,
        ).eq("0"); // the engine simplifies sin(pi), which is the "eventually" this comment used to wait for
        expect(
            stateVariables[await resolvePathToNodeIdx("f2m")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2y")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3l")].stateValues.text,
        ).eq("0"); // likewise for sin(-pi)
        expect(
            stateVariables[await resolvePathToNodeIdx("f3r")].stateValues.text,
        ).eq("0"); // the engine simplifies sin(pi), which is the "eventually" this comment used to wait for
        expect(
            stateVariables[await resolvePathToNodeIdx("f3m")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3y")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4l")].stateValues.text,
        ).eq("0"); // likewise for sin(-pi)
        expect(
            stateVariables[await resolvePathToNodeIdx("f4r")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4m")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4y")].stateValues.text,
        ).eq("sin(10 y)");
    });

    it(
        "evaluate at domain boundary, numeric, multidimensional",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <p>f1: <function name="f1" domain="(-pi,pi) (-pi, pi)" displaySmallAsZero symbolic="false" variables="x y">sin(x+y)</function></p>
  <p>f2: <function name="f2" domain="(-pi,pi] (-pi, pi]" displaySmallAsZero symbolic="false" variables="x y">sin(x+y)</function></p>
  <p>f3: <function name="f3" domain="[-pi,pi] [-pi, pi]" displaySmallAsZero symbolic="false" variables="x y">sin(x+y)</function></p>
  <p>f4: <function name="f4" domain="[-pi,pi) [-pi, pi)" displaySmallAsZero symbolic="false" variables="x y">sin(x+y)</function></p>

  <p><evaluate function="$f1" input="-pi -pi" name="f1ll" /></p>
  <p><evaluate function="$f1" input="-pi pi" name="f1lr" /></p>
  <p><evaluate function="$f1" input="-pi 0" name="f1lm" /></p>
  <p><evaluate function="$f1" input="pi -pi" name="f1rl" /></p>
  <p><evaluate function="$f1" input="pi pi" name="f1rr" /></p>
  <p><evaluate function="$f1" input="pi 0" name="f1rm" /></p>
  <p><evaluate function="$f1" input="0 -pi" name="f1ml" /></p>
  <p><evaluate function="$f1" input="0 pi" name="f1mr" /></p>
  <p><evaluate function="$f1" input="0 0" name="f1mm" /></p>

  <p><evaluate function="$f2" input="-pi -pi" name="f2ll" /></p>
  <p><evaluate function="$f2" input="-pi pi" name="f2lr" /></p>
  <p><evaluate function="$f2" input="-pi 0" name="f2lm" /></p>
  <p><evaluate function="$f2" input="pi -pi" name="f2rl" /></p>
  <p><evaluate function="$f2" input="pi pi" name="f2rr" /></p>
  <p><evaluate function="$f2" input="pi 0" name="f2rm" /></p>
  <p><evaluate function="$f2" input="0 -pi" name="f2ml" /></p>
  <p><evaluate function="$f2" input="0 pi" name="f2mr" /></p>
  <p><evaluate function="$f2" input="0 0" name="f2mm" /></p>

  <p><evaluate function="$f3" input="-pi -pi" name="f3ll" /></p>
  <p><evaluate function="$f3" input="-pi pi" name="f3lr" /></p>
  <p><evaluate function="$f3" input="-pi 0" name="f3lm" /></p>
  <p><evaluate function="$f3" input="pi -pi" name="f3rl" /></p>
  <p><evaluate function="$f3" input="pi pi" name="f3rr" /></p>
  <p><evaluate function="$f3" input="pi 0" name="f3rm" /></p>
  <p><evaluate function="$f3" input="0 -pi" name="f3ml" /></p>
  <p><evaluate function="$f3" input="0 pi" name="f3mr" /></p>
  <p><evaluate function="$f3" input="0 0" name="f3mm" /></p>

  <p><evaluate function="$f4" input="-pi -pi" name="f4ll" /></p>
  <p><evaluate function="$f4" input="-pi pi" name="f4lr" /></p>
  <p><evaluate function="$f4" input="-pi 0" name="f4lm" /></p>
  <p><evaluate function="$f4" input="pi -pi" name="f4rl" /></p>
  <p><evaluate function="$f4" input="pi pi" name="f4rr" /></p>
  <p><evaluate function="$f4" input="pi 0" name="f4rm" /></p>
  <p><evaluate function="$f4" input="0 -pi" name="f4ml" /></p>
  <p><evaluate function="$f4" input="0 pi" name="f4mr" /></p>
  <p><evaluate function="$f4" input="0 0" name="f4mm" /></p>


  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("f1ll")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1lr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1lm")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1rl")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1rr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1rm")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1ml")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1mr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f1mm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2ll")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2lr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2lm")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2rl")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2rr")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2rm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2ml")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2mr")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f2mm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3ll")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3lr")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3lm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3rl")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3rr")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3rm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3ml")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3mr")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f3mm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4ll")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4lr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4lm")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4rl")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4rr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4rm")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4ml")].stateValues
                    .text,
            ).eq("0");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4mr")].stateValues
                    .text,
            ).eq("NaN");
            expect(
                stateVariables[await resolvePathToNodeIdx("f4mm")].stateValues
                    .text,
            ).eq("0");

            // test functions
            let f1 = (
                await core.core!.components![await resolvePathToNodeIdx("f1")]
                    .stateValues.fs
            )[0];
            let f2 = (
                await core.core!.components![await resolvePathToNodeIdx("f2")]
                    .stateValues.fs
            )[0];
            let f3 = (
                await core.core!.components![await resolvePathToNodeIdx("f3")]
                    .stateValues.fs
            )[0];
            let f4 = (
                await core.core!.components![await resolvePathToNodeIdx("f4")]
                    .stateValues.fs
            )[0];

            expect(f1(-Math.PI, -Math.PI)).eqls(NaN);
            expect(f1(-Math.PI, 0)).eqls(NaN);
            expect(f1(-Math.PI, Math.PI)).eqls(NaN);
            expect(f1(0, -Math.PI)).eqls(NaN);
            expect(f1(0, 0)).eqls(0);
            expect(f1(0, Math.PI)).eqls(NaN);
            expect(f1(Math.PI, -Math.PI)).eqls(NaN);
            expect(f1(Math.PI, 0)).eqls(NaN);
            expect(f1(Math.PI, Math.PI)).eqls(NaN);

            expect(f2(-Math.PI, -Math.PI)).eqls(NaN);
            expect(f2(-Math.PI, 0)).eqls(NaN);
            expect(f2(-Math.PI, Math.PI)).eqls(NaN);
            expect(f2(0, -Math.PI)).eqls(NaN);
            expect(f2(0, 0)).eqls(0);
            expect(f2(0, Math.PI)).closeTo(0, 1e-14);
            expect(f2(Math.PI, -Math.PI)).eqls(NaN);
            expect(f2(Math.PI, 0)).closeTo(0, 1e-14);
            expect(f2(Math.PI, Math.PI)).closeTo(0, 1e-14);

            expect(f3(-Math.PI, -Math.PI)).closeTo(0, 1e-14);
            expect(f3(-Math.PI, 0)).closeTo(0, 1e-14);
            expect(f3(-Math.PI, Math.PI)).closeTo(0, 1e-14);
            expect(f3(0, -Math.PI)).closeTo(0, 1e-14);
            expect(f3(0, 0)).eqls(0);
            expect(f3(0, Math.PI)).closeTo(0, 1e-14);
            expect(f3(Math.PI, -Math.PI)).closeTo(0, 1e-14);
            expect(f3(Math.PI, 0)).closeTo(0, 1e-14);
            expect(f3(Math.PI, Math.PI)).closeTo(0, 1e-14);

            expect(f4(-Math.PI, -Math.PI)).closeTo(0, 1e-14);
            expect(f4(-Math.PI, 0)).closeTo(0, 1e-14);
            expect(f4(-Math.PI, Math.PI)).eqls(NaN);
            expect(f4(0, -Math.PI)).closeTo(0, 1e-14);
            expect(f4(0, 0)).eqls(0);
            expect(f4(0, Math.PI)).eqls(NaN);
            expect(f4(Math.PI, -Math.PI)).eqls(NaN);
            expect(f4(Math.PI, 0)).eqls(NaN);
            expect(f4(Math.PI, Math.PI)).eqls(NaN);
        },
    );

    it("evaluate at domain boundary, symbolic, multidimensional", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f1: <function name="f1" domain="(-pi,pi) (-pi, pi)" displaySmallAsZero variables="x y">sin(x+y)</function></p>
  <p>f2: <function name="f2" domain="(-pi,pi] (-pi, pi]" displaySmallAsZero variables="x y">sin(x+y)</function></p>
  <p>f3: <function name="f3" domain="[-pi,pi] [-pi, pi]" displaySmallAsZero variables="x y">sin(x+y)</function></p>
  <p>f4: <function name="f4" domain="[-pi,pi) [-pi, pi)" displaySmallAsZero variables="x y">sin(x+y)</function></p>

  <p><evaluate function="$f1" input="-pi -pi" name="f1ll" /></p>
  <p><evaluate function="$f1" input="-pi pi" name="f1lr" /></p>
  <p><evaluate function="$f1" input="-pi 0" name="f1lm" /></p>
  <p><evaluate function="$f1" input="-pi 10y" name="f1ly" /></p>
  <p><evaluate function="$f1" input="pi -pi" name="f1rl" /></p>
  <p><evaluate function="$f1" input="pi pi" name="f1rr" /></p>
  <p><evaluate function="$f1" input="pi 0" name="f1rm" /></p>
  <p><evaluate function="$f1" input="pi 10y" name="f1ry" /></p>
  <p><evaluate function="$f1" input="0 -pi" name="f1ml" /></p>
  <p><evaluate function="$f1" input="0 pi" name="f1mr" /></p>
  <p><evaluate function="$f1" input="0 0" name="f1mm" /></p>
  <p><evaluate function="$f1" input="0 10y" name="f1my" /></p>
  <p><evaluate function="$f1" input="10y -pi" name="f1yl" /></p>
  <p><evaluate function="$f1" input="10y pi" name="f1yr" /></p>
  <p><evaluate function="$f1" input="10y 0" name="f1ym" /></p>
  <p><evaluate function="$f1" input="10y 10y" name="f1yy" /></p>

  <p><evaluate function="$f2" input="-pi -pi" name="f2ll" /></p>
  <p><evaluate function="$f2" input="-pi pi" name="f2lr" /></p>
  <p><evaluate function="$f2" input="-pi 0" name="f2lm" /></p>
  <p><evaluate function="$f2" input="-pi 10y" name="f2ly" /></p>
  <p><evaluate function="$f2" input="pi -pi" name="f2rl" /></p>
  <p><evaluate function="$f2" input="pi pi" name="f2rr" /></p>
  <p><evaluate function="$f2" input="pi 0" name="f2rm" /></p>
  <p><evaluate function="$f2" input="pi 10y" name="f2ry" /></p>
  <p><evaluate function="$f2" input="0 -pi" name="f2ml" /></p>
  <p><evaluate function="$f2" input="0 pi" name="f2mr" /></p>
  <p><evaluate function="$f2" input="0 0" name="f2mm" /></p>
  <p><evaluate function="$f2" input="0 10y" name="f2my" /></p>
  <p><evaluate function="$f2" input="10y -pi" name="f2yl" /></p>
  <p><evaluate function="$f2" input="10y pi" name="f2yr" /></p>
  <p><evaluate function="$f2" input="10y 0" name="f2ym" /></p>
  <p><evaluate function="$f2" input="10y 10y" name="f2yy" /></p>

  <p><evaluate function="$f3" input="-pi -pi" name="f3ll" /></p>
  <p><evaluate function="$f3" input="-pi pi" name="f3lr" /></p>
  <p><evaluate function="$f3" input="-pi 0" name="f3lm" /></p>
  <p><evaluate function="$f3" input="-pi 10y" name="f3ly" /></p>
  <p><evaluate function="$f3" input="pi -pi" name="f3rl" /></p>
  <p><evaluate function="$f3" input="pi pi" name="f3rr" /></p>
  <p><evaluate function="$f3" input="pi 0" name="f3rm" /></p>
  <p><evaluate function="$f3" input="pi 10y" name="f3ry" /></p>
  <p><evaluate function="$f3" input="0 -pi" name="f3ml" /></p>
  <p><evaluate function="$f3" input="0 pi" name="f3mr" /></p>
  <p><evaluate function="$f3" input="0 0" name="f3mm" /></p>
  <p><evaluate function="$f3" input="0 10y" name="f3my" /></p>
  <p><evaluate function="$f3" input="10y -pi" name="f3yl" /></p>
  <p><evaluate function="$f3" input="10y pi" name="f3yr" /></p>
  <p><evaluate function="$f3" input="10y 0" name="f3ym" /></p>
  <p><evaluate function="$f3" input="10y 10y" name="f3yy" /></p>

  <p><evaluate function="$f4" input="-pi -pi" name="f4ll" /></p>
  <p><evaluate function="$f4" input="-pi pi" name="f4lr" /></p>
  <p><evaluate function="$f4" input="-pi 0" name="f4lm" /></p>
  <p><evaluate function="$f4" input="-pi 10y" name="f4ly" /></p>
  <p><evaluate function="$f4" input="pi -pi" name="f4rl" /></p>
  <p><evaluate function="$f4" input="pi pi" name="f4rr" /></p>
  <p><evaluate function="$f4" input="pi 0" name="f4rm" /></p>
  <p><evaluate function="$f4" input="pi 10y" name="f4ry" /></p>
  <p><evaluate function="$f4" input="0 -pi" name="f4ml" /></p>
  <p><evaluate function="$f4" input="0 pi" name="f4mr" /></p>
  <p><evaluate function="$f4" input="0 0" name="f4mm" /></p>
  <p><evaluate function="$f4" input="0 10y" name="f4my" /></p>
  <p><evaluate function="$f4" input="10y -pi" name="f4yl" /></p>
  <p><evaluate function="$f4" input="10y pi" name="f4yr" /></p>
  <p><evaluate function="$f4" input="10y 0" name="f4ym" /></p>
  <p><evaluate function="$f4" input="10y 10y" name="f4yy" /></p>


  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f1ll")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1lr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1lm")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1ly")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1rl")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1rr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1rm")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1ry")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1ml")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1mr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1mm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1my")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1yl")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1yr")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1ym")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1yy")].stateValues.text,
        ).eq("sin(20 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ll")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2lr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2lm")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ly")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2rl")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2rr")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2rm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ry")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ml")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2mr")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2mm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2my")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2yl")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2yr")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2ym")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2yy")].stateValues.text,
        ).eq("sin(20 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ll")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3lr")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3lm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ly")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3rl")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3rr")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3rm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ry")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ml")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3mr")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3mm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3my")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3yl")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3yr")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3ym")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3yy")].stateValues.text,
        ).eq("sin(20 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ll")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4lr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4lm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ly")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4rl")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4rr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4rm")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ry")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ml")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4mr")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4mm")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4my")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4yl")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4yr")].stateValues.text,
        ).eq("-sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4ym")].stateValues.text,
        ).eq("sin(10 y)");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4yy")].stateValues.text,
        ).eq("sin(20 y)");
    });

    it("evaluate interpolated at domain boundary", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f1: <function name="f1" domain="(-4, 3)" through="(-4,1) (-3,5) (3,-1)" /></p>
  <p>f2: <function name="f2" domain="(-4, 3]" through="(-4,1) (-3,5) (3,-1)" /></p>
  <p>f3: <function name="f3" domain="[-4, 3]" through="(-4,1) (-3,5) (3,-1)" /></p>
  <p>f4: <function name="f4" domain="[-4, 3)" through="(-4,1) (-3,5) (3,-1)" /></p>

  <p><evaluate function="$f1" input="-4" name="f1l" /></p>
  <p><evaluate function="$f1" input="3" name="f1r" /></p>
  <p><evaluate function="$f1" input="-3" name="f1m" /></p>

  <p><evaluate function="$f2" input="-4" name="f2l" /></p>
  <p><evaluate function="$f2" input="3" name="f2r" /></p>
  <p><evaluate function="$f2" input="-3" name="f2m" /></p>

  <p><evaluate function="$f3" input="-4" name="f3l" /></p>
  <p><evaluate function="$f3" input="3" name="f3r" /></p>
  <p><evaluate function="$f3" input="-3" name="f3m" /></p>

  <p><evaluate function="$f4" input="-4" name="f4l" /></p>
  <p><evaluate function="$f4" input="3" name="f4r" /></p>
  <p><evaluate function="$f4" input="-3" name="f4m" /></p>

  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f1l")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1r")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1m")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2l")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2r")].stateValues.text,
        ).eq("-1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2m")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3l")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3r")].stateValues.text,
        ).eq("-1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3m")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4l")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4r")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f4m")].stateValues.text,
        ).eq("5");
    });

    it("evaluate functions based on functions, symbolic", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function name="f" domain="(0,2]">x^2</function></p>
  <p>fa: <function name="fa">$$f(x)</function></p>
  <p>fxp1: <function name="fxp1">$$f(x+1)</function></p>
  <p>fp1: <function name="fp1">$$f(x)+1</function></p>
  <p>fp1a: <function name="fp1a">$$f(x)+<math>1</math></function></p>
  <p>fxp1p1: <function name="fxp1p1">$$f(x+1)+1</function></p>
  <p>fm: <function name="fm"><math>$$f(x)</math></function></p>
  <p>fp1m: <function name="fp1m"><math>$$f(x)+1</math></function></p>

  <p><evaluate function="$f" input="0" name="f0" /></p>
  <p><evaluate function="$f" input="1" name="f1" /></p>
  <p><evaluate function="$f" input="2" name="f2" /></p>
  <p><evaluate function="$f" input="3" name="f3" /></p>

  <p><evaluate function="$fa" input="0" name="fa0" /></p>
  <p><evaluate function="$fa" input="1" name="fa1" /></p>
  <p><evaluate function="$fa" input="2" name="fa2" /></p>
  <p><evaluate function="$fa" input="3" name="fa3" /></p>

  <p><evaluate function="$fxp1" input="0" name="fxp10" /></p>
  <p><evaluate function="$fxp1" input="1" name="fxp11" /></p>
  <p><evaluate function="$fxp1" input="2" name="fxp12" /></p>
  <p><evaluate function="$fxp1" input="3" name="fxp13" /></p>

  <p><evaluate function="$fp1" input="0" name="fp10" /></p>
  <p><evaluate function="$fp1" input="1" name="fp11" /></p>
  <p><evaluate function="$fp1" input="2" name="fp12" /></p>
  <p><evaluate function="$fp1" input="3" name="fp13" /></p>

  <p><evaluate function="$fp1a" input="0" name="fp1a0" /></p>
  <p><evaluate function="$fp1a" input="1" name="fp1a1" /></p>
  <p><evaluate function="$fp1a" input="2" name="fp1a2" /></p>
  <p><evaluate function="$fp1a" input="3" name="fp1a3" /></p>

  <p><evaluate function="$fxp1p1" input="0" name="fxp1p10" /></p>
  <p><evaluate function="$fxp1p1" input="1" name="fxp1p11" /></p>
  <p><evaluate function="$fxp1p1" input="2" name="fxp1p12" /></p>
  <p><evaluate function="$fxp1p1" input="3" name="fxp1p13" /></p>

  <p><evaluate function="$fm" input="0" name="fm0" /></p>
  <p><evaluate function="$fm" input="1" name="fm1" /></p>
  <p><evaluate function="$fm" input="2" name="fm2" /></p>
  <p><evaluate function="$fm" input="3" name="fm3" /></p>

  <p><evaluate function="$fp1m" input="0" name="fp1m0" /></p>
  <p><evaluate function="$fp1m" input="1" name="fp1m1" /></p>
  <p><evaluate function="$fp1m" input="2" name="fp1m2" /></p>
  <p><evaluate function="$fp1m" input="3" name="fp1m3" /></p>


  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f0")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa0")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa3")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp10")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp11")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp12")].stateValues
                .text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp13")].stateValues
                .text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp10")].stateValues.text,
        ).eq("\uff3f + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp11")].stateValues.text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp12")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp13")].stateValues.text,
        ).eq("\uff3f + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a0")].stateValues
                .text,
        ).eq("\uff3f + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a1")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a2")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a3")].stateValues
                .text,
        ).eq("\uff3f + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p10")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p11")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p12")].stateValues
                .text,
        ).eq("\uff3f + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p13")].stateValues
                .text,
        ).eq("\uff3f + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm0")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm3")].stateValues.text,
        ).eq("9");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m0")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m1")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m2")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m3")].stateValues
                .text,
        ).eq("10");
    });

    it("evaluate functions based on functions, numeric", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function symbolic="false" name="f" domain="(0,2]">x^2</function></p>
  <p>fa: <function symbolic="false" name="fa">$$f(x)</function></p>
  <p>fxp1: <function symbolic="false" name="fxp1">$$f(x+1)</function></p>
  <p>fp1: <function symbolic="false" name="fp1">$$f(x)+1</function></p>
  <p>fp1a: <function symbolic="false" name="fp1a">$$f(x)+<math>1</math></function></p>
  <p>fxp1p1: <function symbolic="false" name="fxp1p1">$$f(x+1)+1</function></p>
  <p>fm: <function symbolic="false" name="fm"><math>$$f(x)</math></function></p>
  <p>fp1m: <function symbolic="false" name="fp1m"><math>$$f(x)+1</math></function></p>

  <p><evaluate function="$f" input="0" name="f0" /></p>
  <p><evaluate function="$f" input="1" name="f1" /></p>
  <p><evaluate function="$f" input="2" name="f2" /></p>
  <p><evaluate function="$f" input="3" name="f3" /></p>

  <p><evaluate function="$fa" input="0" name="fa0" /></p>
  <p><evaluate function="$fa" input="1" name="fa1" /></p>
  <p><evaluate function="$fa" input="2" name="fa2" /></p>
  <p><evaluate function="$fa" input="3" name="fa3" /></p>

  <p><evaluate function="$fxp1" input="0" name="fxp10" /></p>
  <p><evaluate function="$fxp1" input="1" name="fxp11" /></p>
  <p><evaluate function="$fxp1" input="2" name="fxp12" /></p>
  <p><evaluate function="$fxp1" input="3" name="fxp13" /></p>

  <p><evaluate function="$fp1" input="0" name="fp10" /></p>
  <p><evaluate function="$fp1" input="1" name="fp11" /></p>
  <p><evaluate function="$fp1" input="2" name="fp12" /></p>
  <p><evaluate function="$fp1" input="3" name="fp13" /></p>

  <p><evaluate function="$fp1a" input="0" name="fp1a0" /></p>
  <p><evaluate function="$fp1a" input="1" name="fp1a1" /></p>
  <p><evaluate function="$fp1a" input="2" name="fp1a2" /></p>
  <p><evaluate function="$fp1a" input="3" name="fp1a3" /></p>

  <p><evaluate function="$fxp1p1" input="0" name="fxp1p10" /></p>
  <p><evaluate function="$fxp1p1" input="1" name="fxp1p11" /></p>
  <p><evaluate function="$fxp1p1" input="2" name="fxp1p12" /></p>
  <p><evaluate function="$fxp1p1" input="3" name="fxp1p13" /></p>

  <p><evaluate function="$fm" input="0" name="fm0" /></p>
  <p><evaluate function="$fm" input="1" name="fm1" /></p>
  <p><evaluate function="$fm" input="2" name="fm2" /></p>
  <p><evaluate function="$fm" input="3" name="fm3" /></p>

  <p><evaluate function="$fp1m" input="0" name="fp1m0" /></p>
  <p><evaluate function="$fp1m" input="1" name="fp1m1" /></p>
  <p><evaluate function="$fp1m" input="2" name="fp1m2" /></p>
  <p><evaluate function="$fp1m" input="3" name="fp1m3" /></p>


  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp10")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp11")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp12")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp13")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp10")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp11")].stateValues.text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp12")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp13")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a0")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a1")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a2")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a3")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p10")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p11")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p12")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p13")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm1")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm2")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m0")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m1")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m2")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m3")].stateValues
                .text,
        ).eq("NaN");

        // test functions
        let f =
            stateVariables[await resolvePathToNodeIdx("f")].stateValues.fs[0];
        let fa =
            stateVariables[await resolvePathToNodeIdx("fa")].stateValues.fs[0];
        let fxp1 =
            stateVariables[await resolvePathToNodeIdx("fxp1")].stateValues
                .fs[0];
        let fp1 =
            stateVariables[await resolvePathToNodeIdx("fp1")].stateValues.fs[0];
        let fp1a =
            stateVariables[await resolvePathToNodeIdx("fp1a")].stateValues
                .fs[0];
        let fxp1p1 =
            stateVariables[await resolvePathToNodeIdx("fxp1p1")].stateValues
                .fs[0];
        let fm =
            stateVariables[await resolvePathToNodeIdx("fm")].stateValues.fs[0];
        let fp1m =
            stateVariables[await resolvePathToNodeIdx("fp1m")].stateValues
                .fs[0];

        expect(f(0)).eqls(NaN);
        expect(f(1)).eqls(1);
        expect(f(2)).eqls(4);
        expect(f(3)).eqls(NaN);

        expect(fa(0)).eqls(NaN);
        expect(fa(1)).eqls(1);
        expect(fa(2)).eqls(4);
        expect(fa(3)).eqls(NaN);

        expect(fxp1(0)).eqls(1);
        expect(fxp1(1)).eqls(4);
        expect(fxp1(2)).eqls(NaN);
        expect(fxp1(3)).eqls(NaN);

        expect(fp1(0)).eqls(NaN);
        expect(fp1(1)).eqls(2);
        expect(fp1(2)).eqls(5);
        expect(fp1(3)).eqls(NaN);

        expect(fp1a(0)).eqls(NaN);
        expect(fp1a(1)).eqls(2);
        expect(fp1a(2)).eqls(5);
        expect(fp1a(3)).eqls(NaN);

        expect(fxp1p1(0)).eqls(2);
        expect(fxp1p1(1)).eqls(5);
        expect(fxp1p1(2)).eqls(NaN);
        expect(fxp1p1(3)).eqls(NaN);

        expect(fm(0)).eqls(NaN);
        expect(fm(1)).eqls(NaN);
        expect(fm(2)).eqls(NaN);
        expect(fm(3)).eqls(NaN);

        expect(fp1m(0)).eqls(NaN);
        expect(fp1m(1)).eqls(NaN);
        expect(fp1m(2)).eqls(NaN);
        expect(fp1m(3)).eqls(NaN);
    });

    it("evaluate functions based on functions, numeric then symbolic", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function symbolic="false" name="f" domain="(0,2]">x^2</function></p>
  <p>fa: <function name="fa">$$f(x)</function></p>
  <p>fxp1: <function name="fxp1">$$f(x+1)</function></p>
  <p>fpy: <function name="fpy">$$f(x)+y</function></p>
  <p>fpya: <function name="fpya">$$f(x)+<math>y</math></function></p>
  <p>fxp1py: <function name="fxp1py">$$f(x+1)+y</function></p>
  <p>fm: <function name="fm"><math>$$f(x)</math></function></p>
  <p>fpym: <function name="fpym"><math>$$f(x)+y</math></function></p>

  <p><evaluate function="$f" input="0" name="f0" /></p>
  <p><evaluate function="$f" input="1" name="f1" /></p>
  <p><evaluate function="$f" input="2" name="f2" /></p>
  <p><evaluate function="$f" input="3" name="f3" /></p>

  <p><evaluate function="$fa" input="0" name="fa0" /></p>
  <p><evaluate function="$fa" input="1" name="fa1" /></p>
  <p><evaluate function="$fa" input="2" name="fa2" /></p>
  <p><evaluate function="$fa" input="3" name="fa3" /></p>

  <p><evaluate function="$fxp1" input="0" name="fxp10" /></p>
  <p><evaluate function="$fxp1" input="1" name="fxp11" /></p>
  <p><evaluate function="$fxp1" input="2" name="fxp12" /></p>
  <p><evaluate function="$fxp1" input="3" name="fxp13" /></p>

  <p><evaluate function="$fpy" input="0" name="fpy0" /></p>
  <p><evaluate function="$fpy" input="1" name="fpy1" /></p>
  <p><evaluate function="$fpy" input="2" name="fpy2" /></p>
  <p><evaluate function="$fpy" input="3" name="fpy3" /></p>

  <p><evaluate function="$fpya" input="0" name="fpya0" /></p>
  <p><evaluate function="$fpya" input="1" name="fpya1" /></p>
  <p><evaluate function="$fpya" input="2" name="fpya2" /></p>
  <p><evaluate function="$fpya" input="3" name="fpya3" /></p>

  <p><evaluate function="$fxp1py" input="0" name="fxp1py0" /></p>
  <p><evaluate function="$fxp1py" input="1" name="fxp1py1" /></p>
  <p><evaluate function="$fxp1py" input="2" name="fxp1py2" /></p>
  <p><evaluate function="$fxp1py" input="3" name="fxp1py3" /></p>

  <p><evaluate function="$fm" input="0" name="fm0" /></p>
  <p><evaluate function="$fm" input="1" name="fm1" /></p>
  <p><evaluate function="$fm" input="2" name="fm2" /></p>
  <p><evaluate function="$fm" input="3" name="fm3" /></p>

  <p><evaluate function="$fpym" input="0" name="fpym0" /></p>
  <p><evaluate function="$fpym" input="1" name="fpym1" /></p>
  <p><evaluate function="$fpym" input="2" name="fpym2" /></p>
  <p><evaluate function="$fpym" input="3" name="fpym3" /></p>


  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp10")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp11")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp12")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp13")].stateValues
                .text,
        ).eq("NaN");
        // `NaN`, not `y + NaN`: `simplify` absorbs NaN through a sum, so an
        // out-of-domain `f` takes the whole expression with it however many
        // free symbols sit beside it. Only NaN folds this way — `y + ∞` keeps
        // both terms — and only through `simplify`; `fromAst(["+","y",NaN])`
        // still prints `y + NaN`. Same call as the `Infinity i` fold recorded
        // in `number.test.ts`: nothing substituted for `y` makes the sum
        // defined, so naming `y` in the output claimed more than was true.
        expect(
            stateVariables[await resolvePathToNodeIdx("fpy0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpy1")].stateValues.text,
        ).eq("y + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpy2")].stateValues.text,
        ).eq("y + 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpy3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpya0")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpya1")].stateValues
                .text,
        ).eq("y + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpya2")].stateValues
                .text,
        ).eq("y + 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpya3")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1py0")].stateValues
                .text,
        ).eq("y + 1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1py1")].stateValues
                .text,
        ).eq("y + 4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1py2")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1py3")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm1")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm2")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpym0")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpym1")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpym2")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fpym3")].stateValues
                .text,
        ).eq("NaN");
    });

    it("evaluate functions based on functions, symbolic then numeric", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function name="f" domain="(0,2]">x^2</function></p>
  <p>fa: <function symbolic="false" name="fa">$$f(x)</function></p>
  <p>fxp1: <function symbolic="false" name="fxp1">$$f(x+1)</function></p>
  <p>fp1: <function symbolic="false" name="fp1">$$f(x)+1</function></p>
  <p>fp1a: <function symbolic="false" name="fp1a">$$f(x)+<math>1</math></function></p>
  <p>fxp1p1: <function symbolic="false" name="fxp1p1">$$f(x+1)+1</function></p>
  <p>fm: <function symbolic="false" name="fm"><math>$$f(x)</math></function></p>
  <p>fp1m: <function symbolic="false" name="fp1m"><math>$$f(x)+1</math></function></p>

  <p><evaluate function="$f" input="0" name="f0" /></p>
  <p><evaluate function="$f" input="1" name="f1" /></p>
  <p><evaluate function="$f" input="2" name="f2" /></p>
  <p><evaluate function="$f" input="3" name="f3" /></p>

  <p><evaluate function="$fa" input="0" name="fa0" /></p>
  <p><evaluate function="$fa" input="1" name="fa1" /></p>
  <p><evaluate function="$fa" input="2" name="fa2" /></p>
  <p><evaluate function="$fa" input="3" name="fa3" /></p>

  <p><evaluate function="$fxp1" input="0" name="fxp10" /></p>
  <p><evaluate function="$fxp1" input="1" name="fxp11" /></p>
  <p><evaluate function="$fxp1" input="2" name="fxp12" /></p>
  <p><evaluate function="$fxp1" input="3" name="fxp13" /></p>

  <p><evaluate function="$fp1" input="0" name="fp10" /></p>
  <p><evaluate function="$fp1" input="1" name="fp11" /></p>
  <p><evaluate function="$fp1" input="2" name="fp12" /></p>
  <p><evaluate function="$fp1" input="3" name="fp13" /></p>

  <p><evaluate function="$fp1a" input="0" name="fp1a0" /></p>
  <p><evaluate function="$fp1a" input="1" name="fp1a1" /></p>
  <p><evaluate function="$fp1a" input="2" name="fp1a2" /></p>
  <p><evaluate function="$fp1a" input="3" name="fp1a3" /></p>

  <p><evaluate function="$fxp1p1" input="0" name="fxp1p10" /></p>
  <p><evaluate function="$fxp1p1" input="1" name="fxp1p11" /></p>
  <p><evaluate function="$fxp1p1" input="2" name="fxp1p12" /></p>
  <p><evaluate function="$fxp1p1" input="3" name="fxp1p13" /></p>

  <p><evaluate function="$fm" input="0" name="fm0" /></p>
  <p><evaluate function="$fm" input="1" name="fm1" /></p>
  <p><evaluate function="$fm" input="2" name="fm2" /></p>
  <p><evaluate function="$fm" input="3" name="fm3" /></p>

  <p><evaluate function="$fp1m" input="0" name="fp1m0" /></p>
  <p><evaluate function="$fp1m" input="1" name="fp1m1" /></p>
  <p><evaluate function="$fp1m" input="2" name="fp1m2" /></p>
  <p><evaluate function="$fp1m" input="3" name="fp1m3" /></p>


  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f0")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3")].stateValues.text,
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa0")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa3")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp10")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp11")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp12")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp13")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp10")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp11")].stateValues.text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp12")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp13")].stateValues.text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a0")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a1")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a2")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a3")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p10")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p11")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p12")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p13")].stateValues
                .text,
        ).eq("NaN");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm0")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm1")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fm3")].stateValues.text,
        ).eq("9");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m0")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m1")].stateValues
                .text,
        ).eq("2");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m2")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1m3")].stateValues
                .text,
        ).eq("10");

        // test functions
        let f =
            stateVariables[await resolvePathToNodeIdx("f")].stateValues.fs[0];
        let fa =
            stateVariables[await resolvePathToNodeIdx("fa")].stateValues.fs[0];
        let fxp1 =
            stateVariables[await resolvePathToNodeIdx("fxp1")].stateValues
                .fs[0];
        let fp1 =
            stateVariables[await resolvePathToNodeIdx("fp1")].stateValues.fs[0];
        let fp1a =
            stateVariables[await resolvePathToNodeIdx("fp1a")].stateValues
                .fs[0];
        let fxp1p1 =
            stateVariables[await resolvePathToNodeIdx("fxp1p1")].stateValues
                .fs[0];
        let fm =
            stateVariables[await resolvePathToNodeIdx("fm")].stateValues.fs[0];
        let fp1m =
            stateVariables[await resolvePathToNodeIdx("fp1m")].stateValues
                .fs[0];

        // Note: function from definition is numeric for all but f itself
        expect(f(me.fromAst(0)).tree).eqls("\uff3f");
        expect(f(me.fromAst(1)).tree).eqls(1);
        expect(f(me.fromAst(2)).tree).eqls(4);
        expect(f(me.fromAst(3)).tree).eqls("\uff3f");

        expect(fa(0)).eqls(NaN);
        expect(fa(1)).eqls(1);
        expect(fa(2)).eqls(4);
        expect(fa(3)).eqls(NaN);

        expect(fxp1(0)).eqls(1);
        expect(fxp1(1)).eqls(4);
        expect(fxp1(2)).eqls(NaN);
        expect(fxp1(3)).eqls(NaN);

        expect(fp1(0)).eqls(NaN);
        expect(fp1(1)).eqls(2);
        expect(fp1(2)).eqls(5);
        expect(fp1(3)).eqls(NaN);

        expect(fp1a(0)).eqls(NaN);
        expect(fp1a(1)).eqls(2);
        expect(fp1a(2)).eqls(5);
        expect(fp1a(3)).eqls(NaN);

        expect(fxp1p1(0)).eqls(2);
        expect(fxp1p1(1)).eqls(5);
        expect(fxp1p1(2)).eqls(NaN);
        expect(fxp1p1(3)).eqls(NaN);

        expect(fm(0)).eqls(0);
        expect(fm(1)).eqls(1);
        expect(fm(2)).eqls(4);
        expect(fm(3)).eqls(9);

        expect(fp1m(0)).eqls(1);
        expect(fp1m(1)).eqls(2);
        expect(fp1m(2)).eqls(5);
        expect(fp1m(3)).eqls(10);
    });

    it("an evaluate copied into a function can be reevaluated", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function symbolic="false" name="f">2x</function>
  <evaluate function="$f" input="x" name="fx" />
  <function symbolic="false" name="g">$$f(x)</function>
  <function symbolic="false" name="ga">$fx</function>
  <function symbolic="false" name="h">$$f(x)+1</function>
  <function symbolic="false" name="ha">$fx+1</function>
  <p name="pg">$$g(2)</p>
  <p name="pga">$$ga(2)</p>
  <p name="ph">$$h(2)</p>
  <p name="pha">$$ha(2)</p>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .latex,
            ),
        ).eq("2x");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("fx")].stateValues
                    .latex,
            ),
        ).eq("NaN");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("g")].stateValues
                    .latex,
            ),
        ).eq("\uff3f");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ga")].stateValues
                    .latex,
            ),
        ).eq("\uff3f");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("h")].stateValues
                    .latex,
            ),
        ).eq("\uff3f");
        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("ha")].stateValues
                    .latex,
            ),
        ).eq("\uff3f");
        expect(
            stateVariables[await resolvePathToNodeIdx("pg")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("pga")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("ph")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("pha")].stateValues.text,
        ).eq("5");
    });

    it(
        "a function evaluating a symbolic function at its variable compiles to one formula",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="normalpdf" variables="x mu sigma">
    1/(sigma*sqrt(2pi))*e^(-0.5*((x-mu)/sigma)^2)
  </function>
  <function name="direct">1/sqrt(2pi)*e^(-0.5*x^2)</function>
  <function name="f">$$normalpdf(x, 0, 1)</function>
  <function name="g" variables="t">2$$normalpdf(t, 1, 2) + 1</function>
  <function name="h"><evaluate function="$normalpdf" input="x 0 1" /></function>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function sv(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }

            const direct = (await sv("direct")).numericalfs[0];
            function pdf(x: number, mu: number, sigma: number) {
                return (
                    Math.exp(-0.5 * ((x - mu) / sigma) ** 2) /
                    (sigma * Math.sqrt(2 * Math.PI))
                );
            }

            for (const name of ["f", "g", "h"]) {
                expect((await sv(name)).fDefinitions[0].functionType).eq(
                    "formula",
                );
            }

            const f = (await sv("f")).numericalfs[0];
            const g = (await sv("g")).numericalfs[0];
            const h = (await sv("h")).numericalfs[0];
            // Out in the tail too, where the value is tiny and evaluating the
            // symbolic result per sample used to lose its precision.
            for (const x of [-3, 0, 0.5, 2, 11.15, 40]) {
                expect(f(x)).closeTo(
                    direct(x),
                    1e-14 * Math.max(direct(x), 1e-300),
                );
                expect(h(x)).closeTo(
                    direct(x),
                    1e-14 * Math.max(direct(x), 1e-300),
                );
                expect(g(x)).closeTo(2 * pdf(x, 1, 2) + 1, 1e-14);
            }

            // A graph builds the function from `fDefinitions`: same values
            for (const name of ["f", "g", "h"]) {
                const { fDefinitions, numericalfs } = await sv(name);
                const drawn = createFunctionFromDefinition(fDefinitions[0]);
                for (const x of [-3, 0, 0.5, 2, 11.15, 40]) {
                    expect(drawn(x)).toBe(numericalfs[0](x));
                }
            }

            // Precision in the tail is what keeps the search from reporting
            // minima the function does not have.
            expect((await sv("f")).minima).eqls([]);
            expect((await sv("f")).maxima.length).eq(1);
            expect((await sv("f")).maxima[0][0]).closeTo(0, 1e-10);
            expect((await sv("g")).minima).eqls([]);
            expect((await sv("g")).maxima[0][0]).closeTo(1, 1e-10);
        },
    );

    it(
        "a function evaluating a function with a domain applies that domain",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="g" domain="[0,4]">sqrt(x)</function>
  <function name="f">$$g(x-1)</function>
  <function name="f2">$$g(x-1) + 1</function>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function sv(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }

            for (const name of ["f", "f2"]) {
                expect((await sv(name)).fDefinitions[0].functionType).eq(
                    "reevaluatedFormula",
                );
            }

            const f = (await sv("f")).numericalfs[0];
            const f2 = (await sv("f2")).numericalfs[0];
            expect(f(0)).toBeNaN();
            expect(f(1)).eq(0);
            expect(f(5)).eq(2);
            expect(f(6)).toBeNaN();
            expect(f2(0)).toBeNaN();
            expect(f2(5)).eq(3);
            expect(f2(6)).toBeNaN();

            // A graph builds the function from `fDefinitions`: same values
            for (const name of ["f", "f2"]) {
                const { fDefinitions, numericalfs } = await sv(name);
                const drawn = createFunctionFromDefinition(fDefinitions[0]);
                for (const x of [0, 1, 3, 5, 6]) {
                    expect(drawn(x)).toBe(numericalfs[0](x));
                }
            }
        },
    );

    it(
        "a function evaluating a function with a domain is evaluated numerically at each sample",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="normalpdf" variables="x mu sigma" domain="[-50,50] [-50,50] [0.1,50]">
    1/(sigma*sqrt(2pi))*e^(-0.5*((x-mu)/sigma)^2)
  </function>
  <function name="direct" domain="[-50,50]">1/sqrt(2pi)*e^(-0.5*x^2)</function>
  <function name="f">$$normalpdf(x, 0, 1)</function>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function sv(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }

            expect((await sv("f")).fDefinitions[0].functionType).eq(
                "reevaluatedFormula",
            );

            const direct = (await sv("direct")).numericalfs[0];
            const f = (await sv("f")).numericalfs[0];
            for (const x of [-3, 0, 2, 11.15, 40]) {
                expect(f(x)).closeTo(direct(x), 1e-14 * direct(x));
            }
            expect(f(51)).toBeNaN();

            expect((await sv("f")).minima).eqls((await sv("direct")).minima);
            expect((await sv("f")).maxima).eqls((await sv("direct")).maxima);
        },
    );

    it(
        "a free symbol in the evaluated function is not captured by the function's variable",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="g" variables="t">t + x</function>
  <function name="f">$$g(x)</function>
  <p name="p">$$f(2)</p>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const f =
                stateVariables[await resolvePathToNodeIdx("f")].stateValues
                    .numericalfs[0];
            expect(f(2)).toBeNaN();
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("x + 2");
        },
    );

    it(
        "a function evaluating another function compiles to one formula with subscripted variables",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="g" variables="x_1">x_1^2</function>
  <function name="f">$$g(x+1)</function>
  <function name="h">x^2</function>
  <function name="k" variables="x_1">$$h(x_1+1) + x_1</function>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function sv(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }

            for (const name of ["f", "k"]) {
                expect((await sv(name)).fDefinitions[0].functionType).eq(
                    "formula",
                );
            }
            expect((await sv("f")).numericalfs[0](2)).eq(9);
            expect((await sv("k")).numericalfs[0](2)).eq(11);
        },
    );

    it(
        "a function mixing a substituted evaluate with one that is reevaluated",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="g">x^2</function>
  <function name="k" domain="[0,10]">x^3</function>
  <function name="f">$$g(x+1) + $$k(x)</function>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const fSVs =
                stateVariables[await resolvePathToNodeIdx("f")].stateValues;
            expect(fSVs.fDefinitions[0].functionType).eq("reevaluatedFormula");
            // Only `k`, whose domain has to be applied at each sample, is reevaluated
            expect(
                Object.keys(fSVs.fDefinitions[0].evaluateChildrenToReevaluate)
                    .length,
            ).eq(1);

            const f = fSVs.numericalfs[0];
            expect(f(2)).eq(17);
            expect(f(-1)).toBeNaN();

            // A graph builds the function from `fDefinitions`: same values
            const drawn = createFunctionFromDefinition(fSVs.fDefinitions[0]);
            for (const x of [-1, 0, 2, 10, 11]) {
                expect(drawn(x)).toBe(f(x));
            }
        },
    );

    it(
        "a one-input function evaluated at a tuple takes it as one argument",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="g">x</function>
  <function name="f">$$g((x, 1))</function>
  <function name="f2">$$g((x, 1)) + 1</function>
  <p name="p">$$g((2, 1))</p>
  `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function sv(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }

            // A tuple is one argument (LISTS-1.7), so `g` of it is the tuple.
            // `f2`'s value, a tuple plus one, has no number at any point. `f` has
            // two outputs, `x` and `1` (`$$f(2)` is `(2, 1)`), but the numeric
            // route of a function made from an `<evaluate>` of a vector-valued
            // function gives no number for its entries yet (`(NaN, NaN)`)
            expect((await sv("p")).text).eq("(2, 1)");
            expect((await sv("f")).numericalfs[0](2)).toBeNaN();
            expect((await sv("f2")).numericalfs[0](2)).toBeNaN();
        },
    );

    it("a PreFigure graph draws a function that evaluates another function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function name="g">e^(-x^2)</function>
  <graph name="graph" renderer="prefigure">
    <function>$$g(x-1)</function>
  </graph>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const prefigureXML =
            stateVariables[await resolvePathToNodeIdx("graph")].stateValues
                .prefigureXML;

        expect(prefigureXML).toContain(
            'function="curve_0_f(x)=e^(-(x - 1)^2)"',
        );
        expect(getDiagnosticsByType(core).warnings).toHaveLength(0);
    });

    it("evaluate functions based on interpolated function", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <p>f: <function maxima="(5,4)" name="f">x^2</function></p>
  <p>fa: <function name="fa">$$f(x)</function></p>
  <p>fxp1: <function name="fxp1">$$f(x+1)</function></p>
  <p>fp1: <function name="fp1">$$f(x)+1</function></p>
  <p>fp1a: <function name="fp1a">$$f(x)+<math>1</math></function></p>
  <p>fxp1p1: <function name="fxp1p1">$$f(x+1)+1</function></p>

  <p><evaluate function="$f" input="3" name="f0" /></p>
  <p><evaluate function="$f" input="4" name="f1" /></p>
  <p><evaluate function="$f" input="5" name="f2" /></p>
  <p><evaluate function="$f" input="6" name="f3" /></p>

  <p><evaluate function="$fa" input="3" name="fa0" /></p>
  <p><evaluate function="$fa" input="4" name="fa1" /></p>
  <p><evaluate function="$fa" input="5" name="fa2" /></p>
  <p><evaluate function="$fa" input="6" name="fa3" /></p>

  <p><evaluate function="$fxp1" input="3" name="fxp10" /></p>
  <p><evaluate function="$fxp1" input="4" name="fxp11" /></p>
  <p><evaluate function="$fxp1" input="5" name="fxp12" /></p>
  <p><evaluate function="$fxp1" input="6" name="fxp13" /></p>

  <p><evaluate function="$fp1" input="3" name="fp10" /></p>
  <p><evaluate function="$fp1" input="4" name="fp11" /></p>
  <p><evaluate function="$fp1" input="5" name="fp12" /></p>
  <p><evaluate function="$fp1" input="6" name="fp13" /></p>

  <p><evaluate function="$fp1a" input="3" name="fp1a0" /></p>
  <p><evaluate function="$fp1a" input="4" name="fp1a1" /></p>
  <p><evaluate function="$fp1a" input="5" name="fp1a2" /></p>
  <p><evaluate function="$fp1a" input="6" name="fp1a3" /></p>

  <p><evaluate function="$fxp1p1" input="3" name="fxp1p10" /></p>
  <p><evaluate function="$fxp1p1" input="4" name="fxp1p11" /></p>
  <p><evaluate function="$fxp1p1" input="5" name="fxp1p12" /></p>
  <p><evaluate function="$fxp1p1" input="6" name="fxp1p13" /></p>


  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("f0")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("f1")].stateValues.text,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("f2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("f3")].stateValues.text,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa0")].stateValues.text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa1")].stateValues.text,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa2")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fa3")].stateValues.text,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp10")].stateValues
                .text,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp11")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp12")].stateValues
                .text,
        ).eq("3");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp13")].stateValues
                .text,
        ).eq("0");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp10")].stateValues.text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp11")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp12")].stateValues.text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp13")].stateValues.text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a0")].stateValues
                .text,
        ).eq("1");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a1")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a2")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fp1a3")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p10")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p11")].stateValues
                .text,
        ).eq("5");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p12")].stateValues
                .text,
        ).eq("4");
        expect(
            stateVariables[await resolvePathToNodeIdx("fxp1p13")].stateValues
                .text,
        ).eq("1");

        // test functions
        let f =
            stateVariables[await resolvePathToNodeIdx("f")].stateValues.fs[0];
        let fa =
            stateVariables[await resolvePathToNodeIdx("fa")].stateValues.fs[0];
        let fxp1 =
            stateVariables[await resolvePathToNodeIdx("fxp1")].stateValues
                .fs[0];
        let fp1 =
            stateVariables[await resolvePathToNodeIdx("fp1")].stateValues.fs[0];
        let fp1a =
            stateVariables[await resolvePathToNodeIdx("fp1a")].stateValues
                .fs[0];
        let fxp1p1 =
            stateVariables[await resolvePathToNodeIdx("fxp1p1")].stateValues
                .fs[0];

        expect(f(me.fromAst(3)).tree).eqls(0);
        expect(f(me.fromAst(4)).tree).eqls(3);
        expect(f(me.fromAst(5)).tree).eqls(4);
        expect(f(me.fromAst(6)).tree).eqls(3);

        expect(fa(me.fromAst(3)).tree).eqls(0);
        expect(fa(me.fromAst(4)).tree).eqls(3);
        expect(fa(me.fromAst(5)).tree).eqls(4);
        expect(fa(me.fromAst(6)).tree).eqls(3);

        expect(fxp1(me.fromAst(3)).tree).eqls(3);
        expect(fxp1(me.fromAst(4)).tree).eqls(4);
        expect(fxp1(me.fromAst(5)).tree).eqls(3);
        expect(fxp1(me.fromAst(6)).tree).eqls(0);

        expect(fp1(me.fromAst(3)).tree).eqls(1);
        expect(fp1(me.fromAst(4)).tree).eqls(4);
        expect(fp1(me.fromAst(5)).tree).eqls(5);
        expect(fp1(me.fromAst(6)).tree).eqls(4);

        expect(fp1a(me.fromAst(3)).tree).eqls(1);
        expect(fp1a(me.fromAst(4)).tree).eqls(4);
        expect(fp1a(me.fromAst(5)).tree).eqls(5);
        expect(fp1a(me.fromAst(6)).tree).eqls(4);

        expect(fxp1p1(me.fromAst(3)).tree).eqls(4);
        expect(fxp1p1(me.fromAst(4)).tree).eqls(5);
        expect(fxp1p1(me.fromAst(5)).tree).eqls(4);
        expect(fxp1p1(me.fromAst(6)).tree).eqls(1);
    });

    it("No warning when evaluate a function depending on a reference", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <function name="f">x^2</function>
    <function name="g">$f</function>
    <p name="p">$$g(2)</p>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("4");

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
    });

    it(
        "evaluating one function at several inputs uses that function's compiled form",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <mathInput name="mi" prefill="2600" />
  <function name="func" symbolic="false">(8x sin($mi/(3.5*100^x)+5x), 5x cos($mi/(3.5*100^x)+5x))</function>
  <function name="funcSym">(8x sin($mi/(3.5*100^x)+5x), 5x cos($mi/(3.5*100^x)+5x))</function>
  <evaluate name="e1" function="$func" input="0.3" />
  <evaluate name="e2" function="$func" input="0.4" />
  <evaluate name="e3" function="$funcSym" input="0.5" />
  <evaluate name="e4" function="$funcSym" input="0.6" />
  <point name="P">$$func(1.2)</point>
  `,
            });

            const inner = (core as any).core;
            async function component(name: string) {
                return inner._components[await resolvePathToNodeIdx(name)];
            }

            function expected(t: number, x: number) {
                const angle = t / (3.5 * 100 ** x) + 5 * x;
                return [8 * x * Math.sin(angle), 5 * x * Math.cos(angle)];
            }

            async function check(t: number) {
                const func = await component("func");
                const funcSym = await component("funcSym");
                for (const [name, source, x] of [
                    ["e1", func, 0.3],
                    ["e2", func, 0.4],
                    ["e3", funcSym, 0.5],
                    ["e4", funcSym, 0.6],
                ] as const) {
                    const evaluate = await component(name);
                    const value = (await evaluate.stateValues.value).tree;
                    expect(value[0]).eq("vector");
                    const [x1, x2] = expected(t, x);
                    expect(me.fromAst(value[1]).evaluate_to_constant()).closeTo(
                        x1,
                        1e-10,
                    );
                    expect(me.fromAst(value[2]).evaluate_to_constant()).closeTo(
                        x2,
                        1e-10,
                    );

                    // The copy of the function in the evaluate takes the
                    // function's compiled forms rather than compiling its own
                    const copy = evaluate.attributes.function.component;
                    for (const varName of ["numericalfs", "symbolicfs"]) {
                        const fs = await copy.stateValues[varName];
                        const sourceFs = await source.stateValues[varName];
                        expect(fs.length).eq(2);
                        expect(fs[0]).toBe(sourceFs[0]);
                        expect(fs[1]).toBe(sourceFs[1]);
                    }
                }

                const P = await component("P");
                const [x1, x2] = expected(t, 1.2);
                expect(
                    await P.stateValues.xs[0].evaluate_to_constant(),
                ).closeTo(x1, 1e-10);
                expect(
                    await P.stateValues.xs[1].evaluate_to_constant(),
                ).closeTo(x2, 1e-10);
            }

            await check(2600);

            await updateMathInputValue({
                latex: "3000",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await check(3000);
        },
    );

    it(
        "a copy of a function that changes it computes its own function",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <function name="f" symbolic="false">x^2</function>
  <function name="plain" extend="$f" />
  <function name="copyOfCopy" extend="$plain" />
  <function name="unlinked" copy="$f" />
  <function name="withDomain" extend="$f" domain="[0,1]" />
  <function name="withVariables" extend="$f" variables="y" />
  <function name="withVariable" extend="$f" variable="y" />
  <function name="withNumInputs" extend="$f" numInputs="2" />
  <function name="withSymbolic" extend="$f" symbolic />
  <function name="withSimplify" extend="$f" simplify="none" />
  <function name="interp" through="(0,0) (1,1) (2,0)" />
  <function name="interpCopy" extend="$interp" />
  <function name="interpThrough" extend="$interp" through="(0,1) (1,0) (2,1)" />
  <function name="interpMaxima" extend="$interp" maxima="(1.5,3)" />
  <function name="interpExtrema" maxima="(1,1)" minima="(3,0)" />
  <function name="interpXscale" extend="$interpExtrema" xScale="5" />
  <function name="interpYscale" extend="$interpExtrema" yScale="5" />
  <graph>
    <curve><function name="inCurve" extend="$f" /></curve>
    <curve variable="t"><function name="inCurveT" extend="$f" /></curve>
  </graph>
  `,
            });

            const inner = (core as any).core;
            async function sv(name: string) {
                return inner._components[await resolvePathToNodeIdx(name)]
                    .stateValues;
            }
            async function numericalf(name: string) {
                return (await (await sv(name)).numericalfs)[0];
            }

            const f = await numericalf("f");
            expect(await numericalf("plain")).toBe(f);
            expect(await numericalf("copyOfCopy")).toBe(f);
            // A curve whose variable is the function's changes nothing
            expect(await numericalf("inCurve")).toBe(f);

            for (const name of [
                "unlinked",
                "withDomain",
                "withVariables",
                "withVariable",
                "withNumInputs",
                "withSymbolic",
                "withSimplify",
                "inCurveT",
            ]) {
                expect(await numericalf(name), name).not.toBe(f);
            }

            expect((await numericalf("unlinked"))(3)).eq(9);
            expect((await numericalf("withDomain"))(0.5)).eq(0.25);
            expect((await numericalf("withDomain"))(3)).eqls(NaN);
            // With the variable renamed, `x` is a free symbol
            expect((await numericalf("withVariables"))(3)).eqls(NaN);
            expect((await numericalf("withVariable"))(3)).eqls(NaN);
            expect(await (await sv("withNumInputs")).numInputs).eq(2);
            expect(await (await sv("withSymbolic")).symbolic).eq(true);
            expect((await numericalf("withSymbolic"))(3)).eq(9);
            expect((await numericalf("withSimplify"))(3)).eq(9);
            // The curve's variable `t` leaves `x` a free symbol
            expect((await numericalf("inCurveT"))(3)).eqls(NaN);

            const interp = await numericalf("interp");
            expect(await numericalf("interpCopy")).toBe(interp);
            expect((await numericalf("interpCopy"))(1)).closeTo(1, 1e-12);
            expect(await numericalf("interpThrough")).not.toBe(interp);
            expect((await numericalf("interpThrough"))(1)).closeTo(0, 1e-12);
            expect(await numericalf("interpMaxima")).not.toBe(interp);
            expect((await numericalf("interpMaxima"))(1.5)).closeTo(3, 1e-12);
            // The scales set the points added beyond the given extrema
            expect((await numericalf("interpExtrema"))(-2)).closeTo(-8, 1e-12);
            expect((await numericalf("interpXscale"))(-2)).closeTo(0.64, 1e-12);
            expect((await numericalf("interpYscale"))(-2)).closeTo(-44, 1e-12);
        },
    );

    it("a function whose inputs depend on its own outputs", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function name="f" numInputs="$f.numOutputs" variables="x y">(x+y, x-y)</function>
  <function name="g" extend="$f" />
  <math name="m1">$$f(3,1)</math>
  <math name="m2">$$g(5,2)</math>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("f")].stateValues
                .numInputs,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1")].stateValues.value
                .tree,
        ).eqls(["vector", 4, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2")].stateValues.value
                .tree,
        ).eqls(["vector", 7, 3]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
    });

    it("a function whose inputs depend on its copy's outputs", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <function name="f" numInputs="$g.numOutputs" variables="x y">(x+y, x-y)</function>
  <function name="g" extend="$f" />
  <math name="m1">$$f(3,1)</math>
  <math name="m2">$$g(5,2)</math>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("g")].stateValues
                .numInputs,
        ).eq(2);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1")].stateValues.value
                .tree,
        ).eqls(["vector", 4, 2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("m2")].stateValues.value
                .tree,
        ).eqls(["vector", 7, 3]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
    });

    it("evaluate switches form when the function's symbolic changes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <booleanInput name="bi" prefill="true" />
  <function name="f" symbolic="$bi">x^2</function>
  <evaluate name="e" function="$f" input="y" />
  <evaluate name="eNum" function="$f" input="3" />
  <evaluate name="eSym" function="$f" input="y" forceSymbolic />
  <evaluate name="eForceNum" function="$f" input="y" forceNumeric />
  <math name="m">$$f(y)</math>
  `,
        });

        async function check(symbolic: boolean) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const value = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .value.tree;
            const y2 = symbolic ? ["^", "y", 2] : NaN;
            expect(await value("e")).eqls(y2);
            expect(await value("eNum")).eq(9);
            expect(await value("eSym")).eqls(["^", "y", 2]);
            expect(await value("eForceNum")).eqls(NaN);
            expect(await value("m")).eqls(y2);
        }

        await check(true);

        const biIdx = await resolvePathToNodeIdx("bi");
        await updateBooleanInputValue({
            boolean: false,
            componentIdx: biIdx,
            core,
        });
        await check(false);

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: biIdx,
            core,
        });
        await check(true);
    });
});
