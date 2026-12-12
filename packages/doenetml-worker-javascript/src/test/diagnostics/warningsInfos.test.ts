import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    movePoint,
    updateMathInputValue,
    updateTextInputValue,
    updateValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Warning Tests @group4", async () => {
    it("Deprecated selectPrimeNumbers attributes", async () => {
        const { core } = await createTestCore({
            doenetML: `
<selectPrimeNumbers minValue="10" maxValue="50" sortResults="true" />
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(3);

        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `minValue` on `<selectPrimeNumbers>` is deprecated; use `from` instead.",
                ),
            ),
        ).eq(true);

        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `maxValue` on `<selectPrimeNumbers>` is deprecated; use `to` instead.",
                ),
            ),
        ).eq(true);

        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `sortResults` on `<selectPrimeNumbers>` is deprecated; use `sort` instead.",
                ),
            ),
        ).eq(true);
    });

    it("Deprecated modifyIndirectly attribute is ignored, suggesting fixed", async () => {
        // `modifyIndirectly="false"` refused the writes that reached the
        // input through the point. It is dropped, so dragging the point now
        // changes the input; `fixed` on the point is what refuses them.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<mathInput name="mi" prefill="1" modifyIndirectly="false" />
<graph><point name="P">($mi, 2)</point></graph>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.warnings[0].message).eq(
            "[deprecation] Attribute `modifyIndirectly` on `<mathInput>` is deprecated and ignored. To keep the components that use this value from changing it, add `fixed` to them. To keep users from changing an input, use `disabled`.",
        );

        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x: 5,
            y: 2,
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("mi")].stateValues.value
                .tree,
        ).eq(5);
    });

    it("Deprecated odeSystem renderMode attribute", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<odeSystem name="ode" renderMode="display">
    <rightHandSide>-x</rightHandSide>
</odeSystem>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        // The deprecation pass drops the attribute before the component sees
        // it, so it is a warning rather than an "invalid attribute" error.
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `renderMode` on `<odeSystem>` is deprecated and ignored.",
                ),
            ),
        ).eq(true);

        // The system still renders as an aligned environment.
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ode")].stateValues
                .renderMode,
        ).eq("align");
    });

    it("Deprecated selectFromSequence sortResults attribute", async () => {
        const { core } = await createTestCore({
            doenetML: `
<selectFromSequence from="1" to="10" sortResults="true" />
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);

        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `sortResults` on `<selectFromSequence>` is deprecated; use `sort` instead.",
                ),
            ),
        ).eq(true);
    });

    it("Deprecated samplePrimeNumbers attributes", async () => {
        const { core } = await createTestCore({
            doenetML: `
<samplePrimeNumbers minValue="10" maxValue="50" />
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(2);

        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `minValue` on `<samplePrimeNumbers>` is deprecated; use `from` instead.",
                ),
            ),
        ).eq(true);

        expect(
            diagnosticsByType.warnings.some((warning) =>
                warning.message.includes(
                    "Attribute `maxValue` on `<samplePrimeNumbers>` is deprecated; use `to` instead.",
                ),
            ),
        ).eq(true);
    });

    it("Deprecated description attribute names the component it was written on", async () => {
        // `descriptionAttributeSugar` covers ten component types and puts the
        // one the attribute was written on into the message, so exercise a
        // couple of them together. `<image>` is covered in `image.test.ts`,
        // which also checks that the rewritten child still supplies the alt
        // text.
        const { core } = await createTestCore({
            doenetML: `
<mathInput description="Enter a number" />
<graph description="A graph" />
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(2);

        expect(
            diagnosticsByType.warnings.map((warning) => warning.message),
        ).contains(
            "[deprecation] Attribute `description` on `<mathInput>` is deprecated; use a `<shortDescription>` child instead.",
        );
        expect(
            diagnosticsByType.warnings.map((warning) => warning.message),
        ).contains(
            "[deprecation] Attribute `description` on `<graph>` is deprecated; use a `<shortDescription>` child instead.",
        );
    });

    it("Deprecated physical labelPosition values are migrated to start/end", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<textInput name="ti" labelPosition="left"><label>Text</label></textInput>
<booleanInput name="bi" labelPosition="RIGHT"><label>Boolean</label></booleanInput>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(2);

        const messages = diagnosticsByType.warnings.map(
            (warning) => warning.message,
        );
        expect(messages).contains(
            "[deprecation] Value `left` of attribute `labelPosition` on `<textInput>` is deprecated; use `start` instead.",
        );
        // Written in another casing: the migration matches the deprecated
        // value case-insensitively, so it is recognized however the author
        // capitalized it, and the message names it in canonical casing.
        expect(messages).contains(
            "[deprecation] Value `right` of attribute `labelPosition` on `<booleanInput>` is deprecated; use `end` instead.",
        );

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ti")].stateValues
                .labelPosition,
        ).eq("start");
        expect(
            stateVariables[await resolvePathToNodeIdx("bi")].stateValues
                .labelPosition,
        ).eq("end");
    });

    it("Deprecated resultsLocation values are migrated to start/end", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<codeEditor name="ce" resultsLocation="left" />
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(
            diagnosticsByType.warnings.map((warning) => warning.message),
        ).contains(
            "[deprecation] Value `left` of attribute `resultsLocation` on `<codeEditor>` is deprecated; use `start` instead.",
        );

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ce")].stateValues
                .resultsLocation,
        ).eq("start");
    });

    it("labelPosition on a graph component keeps its physical values", async () => {
        // A point's label sits in coordinate space, which does not mirror, so
        // `upperLeft` is not up for renaming and must not draw a deprecation.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<graph><point name="P" labelPosition="upperLeft">(1,2)<label>A</label></point></graph>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("P")].stateValues
                .labelPosition,
        ).eq("upperleft");
    });

    it("Deprecated tabular border attributes are migrated to logical names", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular name="t" top="minor" left="medium" hAlign="right">
  <row name="r" left="major">
    <cell name="c" right="minor" bottom="medium">hello</cell>
  </row>
</tabular>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(6);

        const messages = diagnosticsByType.warnings.map(
            (warning) => warning.message,
        );
        expect(messages).contains(
            "[deprecation] Attribute `left` on `<row>` is deprecated; use `startBorder` instead.",
        );
        expect(messages).contains(
            "[deprecation] Attribute `right` on `<cell>` is deprecated; use `endBorder` instead.",
        );
        expect(messages).contains(
            "[deprecation] Attribute `bottom` on `<cell>` is deprecated; use `bottomBorder` instead.",
        );
        expect(messages).contains(
            "[deprecation] Attribute `top` on `<tabular>` is deprecated; use `topBorder` instead.",
        );
        expect(messages).contains(
            "[deprecation] Attribute `left` on `<tabular>` is deprecated; use `startBorder` instead.",
        );
        // On the same element as the `left` → `startBorder` rename: the
        // attribute rename and the value rename are applied in one visit, and
        // `left` as an attribute name and `left` as an `hAlign` value are
        // migrated independently of each other.
        expect(messages).contains(
            "[deprecation] Value `right` of attribute `hAlign` on `<tabular>` is deprecated; use `end` instead.",
        );

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues
                .topBorder,
        ).eq("minor");
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues
                .startBorder,
        ).eq("medium");
        expect(
            stateVariables[await resolvePathToNodeIdx("t")].stateValues.hAlign,
        ).eq("end");
        expect(
            stateVariables[await resolvePathToNodeIdx("r")].stateValues
                .startBorder,
        ).eq("major");
        expect(
            stateVariables[await resolvePathToNodeIdx("c")].stateValues
                .endBorder,
        ).eq("minor");
        expect(
            stateVariables[await resolvePathToNodeIdx("c")].stateValues
                .bottomBorder,
        ).eq("medium");
    });

    it("Deprecated hAlign values are migrated to start/end", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<tabular hAlign="right">
  <row><cell name="c" hAlign="left">hello</cell></row>
</tabular>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(2);

        const messages = diagnosticsByType.warnings.map(
            (warning) => warning.message,
        );
        expect(messages).contains(
            "[deprecation] Value `right` of attribute `hAlign` on `<tabular>` is deprecated; use `end` instead.",
        );
        expect(messages).contains(
            "[deprecation] Value `left` of attribute `hAlign` on `<cell>` is deprecated; use `start` instead.",
        );

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("c")].stateValues.hAlign,
        ).eq("start");
    });

    it("From state variable definitions", async () => {
        let { core } = await createTestCore({
            doenetML: `
<graph><shortDescription>A graph with warnings</shortDescription>
  <line name="l1" through="(1,2) (3,4)" />
  <line name="l2" through="(1,2) (-3,4)" />
  <line name="l3" through="(-1,2) (-3,4)" />
  <angle betweenLines="$l1 $l2 $l3" name="alpha" />
</graph>
<math extend="$alpha" name="alpha2" />

    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.infos.length).eq(1);

        expect(diagnosticsByType.infos[0].message).contain(
            "Cannot define an angle between 3 lines",
        );
        expect(diagnosticsByType.infos[0].type).eq("info");
        expect(diagnosticsByType.infos[0].position.start.line).eq(6);
        expect(diagnosticsByType.infos[0].position.start.column).eq(3);
        expect(diagnosticsByType.infos[0].position.end.line).eq(6);
        expect(diagnosticsByType.infos[0].position.end.column).eq(52);
    });

    it("From state variable inverse definitions", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <circle through="(a,b) (c,d)" name="c" />

  <mathInput name="mi"><shortDescription>change radius</shortDescription>$c.radius</mathInput>
    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(0);

        expect(diagnosticsByType.warnings[0].message).contain(
            "Haven't implemented `<circle>` through 2 points in case where the points don't have numerical values",
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(44);

        // try to change radius
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });

        diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(2);
        expect(diagnosticsByType.infos.length).eq(0);

        expect(diagnosticsByType.warnings[0].message).contain(
            "Haven't implemented `<circle>` through 2 points in case where the points don't have numerical values",
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(44);

        expect(diagnosticsByType.warnings[1].message).contain(
            "Cannot change radius of circle with non-numerical through points",
        );
        expect(diagnosticsByType.warnings[1].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[1].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[1].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[1].position.end.column).eq(44);
    });

    it("From validating attributes", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <sequence type="bad" />

  <math name="m1">sin(x)</math>
  <math format="new1" name="m2">sin(x)</math>
  <math name="m3" extend="$m1" />
  <math name="m4" format="new2" extend="$m1" />
  <math name="m5" format="latex" extend="$m1" />
  <math name="m6" extend="$m2" />
  <math name="m7" format="new3" extend="$m2" />
  <math name="m8" format="latex" extend="$m2" />


  <textInput name="ti1"><shortDescription>change format</shortDescription>$m1.format</textInput>
  <textInput name="ti2"><shortDescription>change format</shortDescription>$m2.format</textInput>
  <textInput name="ti3"><shortDescription>change format</shortDescription>$m3.format</textInput>
  <textInput name="ti4"><shortDescription>change format</shortDescription>$m4.format</textInput>
  <textInput name="ti5"><shortDescription>change format</shortDescription>$m5.format</textInput>
  <textInput name="ti6"><shortDescription>change format</shortDescription>$m6.format</textInput>
  <textInput name="ti7"><shortDescription>change format</shortDescription>$m7.format</textInput>
  <textInput name="ti8"><shortDescription>change format</shortDescription>$m8.format</textInput>
    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m2")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m3")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m4")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m5")].stateValues.text,
        ).eq("s i n x");
        expect(
            stateVariables[await resolvePathToNodeIdx("m6")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m7")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m8")].stateValues.text,
        ).eq("s i n x");

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(4);

        // A primitive attribute (`type` of a `<sequence>`) is written as
        // text and can't be a reference, so a value it can't take is a
        // warning (#2506); `format` is read from a component, which can come
        // from a value, so it stays an info.
        // Infos surface in evaluation order, which under on-demand
        // dependency setup follows document order.
        expect(diagnosticsByType.warnings[0].message).contain(
            "Invalid value `bad` for attribute `type`",
        );
        expect(diagnosticsByType.warnings[0].type).eq("warning");
        expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(26);

        expect(diagnosticsByType.infos[0].message).contain(
            "Invalid value `new1` for attribute `format`",
        );
        expect(diagnosticsByType.infos[0].type).eq("info");
        expect(diagnosticsByType.infos[0].position.start.line).eq(5);
        expect(diagnosticsByType.infos[0].position.start.column).eq(3);
        expect(diagnosticsByType.infos[0].position.end.line).eq(5);
        expect(diagnosticsByType.infos[0].position.end.column).eq(46);

        expect(diagnosticsByType.infos[1].message).contain(
            "Invalid value `new2` for attribute `format`",
        );
        expect(diagnosticsByType.infos[1].type).eq("info");
        expect(diagnosticsByType.infos[1].position.start.line).eq(7);
        expect(diagnosticsByType.infos[1].position.start.column).eq(3);
        expect(diagnosticsByType.infos[1].position.end.line).eq(7);
        expect(diagnosticsByType.infos[1].position.end.column).eq(48);

        expect(diagnosticsByType.infos[2].message).contain(
            "Invalid value `new1` for attribute `format`",
        );
        expect(diagnosticsByType.infos[2].type).eq("info");
        expect(diagnosticsByType.infos[2].position.start.line).eq(9);
        expect(diagnosticsByType.infos[2].position.start.column).eq(3);
        expect(diagnosticsByType.infos[2].position.end.line).eq(9);
        expect(diagnosticsByType.infos[2].position.end.column).eq(34);

        expect(diagnosticsByType.infos[3].message).contain(
            "Invalid value `new3` for attribute `format`",
        );
        expect(diagnosticsByType.infos[3].type).eq("info");
        expect(diagnosticsByType.infos[3].position.start.line).eq(10);
        expect(diagnosticsByType.infos[3].position.start.column).eq(3);
        expect(diagnosticsByType.infos[3].position.end.line).eq(10);
        expect(diagnosticsByType.infos[3].position.end.column).eq(48);

        // try to change format
        await updateTextInputValue({
            text: "try1",
            componentIdx: await resolvePathToNodeIdx("ti1"),
            core,
        });
        await updateTextInputValue({
            text: "try2",
            componentIdx: await resolvePathToNodeIdx("ti2"),
            core,
        });
        await updateTextInputValue({
            text: "try3",
            componentIdx: await resolvePathToNodeIdx("ti3"),
            core,
        });
        await updateTextInputValue({
            text: "try4",
            componentIdx: await resolvePathToNodeIdx("ti4"),
            core,
        });
        await updateTextInputValue({
            text: "try5",
            componentIdx: await resolvePathToNodeIdx("ti5"),
            core,
        });
        await updateTextInputValue({
            text: "try6",
            componentIdx: await resolvePathToNodeIdx("ti6"),
            core,
        });
        await updateTextInputValue({
            text: "try7",
            componentIdx: await resolvePathToNodeIdx("ti7"),
            core,
        });
        await updateTextInputValue({
            text: "try8",
            componentIdx: await resolvePathToNodeIdx("ti8"),
            core,
        });

        diagnosticsByType = getDiagnosticsByType(core);

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m2")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m3")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m4")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m5")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m6")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m7")].stateValues.text,
        ).eq("sin(x)");
        expect(
            stateVariables[await resolvePathToNodeIdx("m8")].stateValues.text,
        ).eq("sin(x)");

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(14);

        expect(diagnosticsByType.infos[4].message).contain(
            "Invalid value `try1` for attribute `format`",
        );
        expect(diagnosticsByType.infos[4].position.start.line).eq(4);

        // One write reaches both `m2` and the `m6` that extends it, and each
        // reports the value it was given. Which of the two is evaluated
        // first depends on the order the update touches them, so the pair
        // is checked without an order.
        const infosByLine = (indices: number[]) =>
            indices
                .map((i) => diagnosticsByType.infos[i].position.start.line)
                .sort((a, b) => a - b);
        for (const i of [5, 6]) {
            expect(diagnosticsByType.infos[i].message).contain(
                "Invalid value `try2` for attribute `format`",
            );
        }
        expect(infosByLine([5, 6])).eqls([5, 9]);

        expect(diagnosticsByType.infos[7].message).contain(
            "Invalid value `try3` for attribute `format`",
        );
        expect(diagnosticsByType.infos[7].position.start.line).eq(6);

        expect(diagnosticsByType.infos[8].message).contain(
            "Invalid value `try4` for attribute `format`",
        );
        expect(diagnosticsByType.infos[8].position.start.line).eq(7);

        expect(diagnosticsByType.infos[9].message).contain(
            "Invalid value `try5` for attribute `format`",
        );
        expect(diagnosticsByType.infos[9].position.start.line).eq(8);

        for (const i of [10, 11]) {
            expect(diagnosticsByType.infos[i].message).contain(
                "Invalid value `try6` for attribute `format`",
            );
        }
        expect(infosByLine([10, 11])).eqls([5, 9]);

        expect(diagnosticsByType.infos[12].message).contain(
            "Invalid value `try7` for attribute `format`",
        );
        expect(diagnosticsByType.infos[12].position.start.line).eq(10);

        expect(diagnosticsByType.infos[13].message).contain(
            "Invalid value `try8` for attribute `format`",
        );
        expect(diagnosticsByType.infos[13].position.start.line).eq(11);
    });

    it("From action", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <number name="n">1</number>
  <updateValue target="$n.bad" newValue="3" name="uv" />

    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);

        // try update value action
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("uv"),
            core,
        });

        diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(0);

        expect(diagnosticsByType.warnings[0].message).contain(
            `Invalid target for \`<updateValue>\`: cannot find a state variable named "bad" on a \`<number>\``,
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(3);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(57);
    });

    it("Invalid children", async () => {
        let { core } = await createTestCore({
            doenetML: `
  <p name="p1"><graph><shortDescription>A graph</shortDescription></graph></p>

  <p name="p2">Hello</p>

  <p name="p3" extend="$p2"><graph><shortDescription>Another graph</shortDescription></graph><p/></p>

  <p name="p4" extend="$p1"><figure /></p>

    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(3);
        expect(diagnosticsByType.infos.length).eq(0);

        expect(diagnosticsByType.warnings[0].message).contain(
            `Invalid children for \`<p>\``,
        );
        expect(diagnosticsByType.warnings[0].message).contain(
            `Found invalid children: \`<graph>\``,
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(79);

        expect(diagnosticsByType.warnings[1].message).contain(
            `Invalid children for \`<p>\``,
        );
        expect(diagnosticsByType.warnings[1].message).contain(
            `Found invalid children: \`<graph>\`, \`<p>\``,
        );
        expect(diagnosticsByType.warnings[1].position.start.line).eq(6);
        expect(diagnosticsByType.warnings[1].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[1].position.end.line).eq(6);
        expect(diagnosticsByType.warnings[1].position.end.column).eq(102);

        expect(diagnosticsByType.warnings[2].message).contain(
            `Invalid children for \`<p>\``,
        );
        expect(diagnosticsByType.warnings[2].message).contain(
            `Found invalid children: \`<graph>\`, \`<figure>\``,
        );
        expect(diagnosticsByType.warnings[2].position.start.line).eq(8);
        expect(diagnosticsByType.warnings[2].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[2].position.end.line).eq(8);
        expect(diagnosticsByType.warnings[2].position.end.column).eq(43);
    });

    it("Invalid string child", async () => {
        let { core } = await createTestCore({
            doenetML: `
  <selectFromSequence>string!</selectFromSequence>
    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(0);

        expect(diagnosticsByType.warnings[0].message).contain(
            `Invalid children for \`<selectFromSequence>\``,
        );
        expect(diagnosticsByType.warnings[0].message).contain(
            `Found invalid children: string`,
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(3);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(51);
    });

    it("No erroneous attribute warning in hidden component", async () => {
        let { core } = await createTestCore({
            doenetML: `
          <boolean name="hide">true</boolean>
    
          <section hide="$hide">
            <p hide='$hide'>double hide</p>
          </section>
        `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.infos.length).eq(0);
    });

    it("Warning if omit $ in a reference attribute", async () => {
        let { core } = await createTestCore({
            doenetML: `
    <p>
        Numbers that add to 3:
        <mathInput name="n1"><shortDescription>first number</shortDescription></mathInput>
        <mathInput name="n2"><shortDescription>second number</shortDescription></mathInput>
        <answer name="sum3">
            <award referencesAreResponses="n1 n2"> <when>$n1+$n2=3</when> </award>
        </answer>
    </p>
        `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(0);

        expect(diagnosticsByType.warnings[0].message).contain(
            `Invalid value \`n1 n2\` for attribute \`referencesAreResponses\``,
        );

        expect(diagnosticsByType.warnings[0].message).contain(
            `begin with a \`$\``,
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(7);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(20);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(7);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(50);
    });

    it(
        "Invalid collect source errors (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.5"),
                "changed",
            ],
        },
        async () => {
            let { core } = await createTestCore({
                doenetML: `


    <collect componentType="math" from />
    <collect componentType="math" from="$__s" />


    `,
            });

            let diagnosticsByType = getDiagnosticsByType(core);

            // `$__s` names nothing, decided by the DoenetML: the error at the
            // reference (DIAGNOSTICS-2.7), a blank in its place in the attribute, so the
            // collect is made, with no source, as the first (DIAGNOSTICS-2.8,
            // DIAGNOSTICS-2.5)
            expect(diagnosticsByType.errors.length).eq(1);
            expect(diagnosticsByType.warnings.length).eq(2);
            expect(diagnosticsByType.infos.length).eq(0);

            expect(diagnosticsByType.errors[0].message).contain(
                "`$__s` names nothing",
            );
            expect(diagnosticsByType.errors[0].position.start.line).eq(5);
            expect(diagnosticsByType.errors[0].position.start.column).eq(41);
            expect(diagnosticsByType.errors[0].position.end.line).eq(5);
            expect(diagnosticsByType.errors[0].position.end.column).eq(45);

            expect(diagnosticsByType.warnings[0].message).contain(
                "No source found for collect",
            );
            expect(diagnosticsByType.warnings[0].position.start.line).eq(4);
            expect(diagnosticsByType.warnings[0].position.start.column).eq(5);
            expect(diagnosticsByType.warnings[0].position.end.line).eq(4);
            expect(diagnosticsByType.warnings[0].position.end.column).eq(42);

            expect(diagnosticsByType.warnings[1].message).contain(
                "No source found for collect",
            );
            expect(diagnosticsByType.warnings[1].position.start.line).eq(5);
            expect(diagnosticsByType.warnings[1].position.start.column).eq(5);
            expect(diagnosticsByType.warnings[1].position.end.line).eq(5);
            expect(diagnosticsByType.warnings[1].position.end.column).eq(49);
        },
    );

    it("Evaluate function with invalid domain", async () => {
        let { core } = await createTestCore({
            doenetML: `
<function name="f" domain="[0,2}"> x^2 </function>
<p>$$f(-1)</p>
    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(1);
        expect(diagnosticsByType.infos.length).eq(0);

        // Any closing bracket closes any opening one (Doenet/DoenetML#2492),
        // so the list the domain makes reads `[0,2}` as one interval, and the
        // function is the one to find it is not an interval it can use.
        expect(diagnosticsByType.warnings[0].message).contain(
            "Invalid format for domain for function",
        );
        expect(diagnosticsByType.warnings[0].position.start.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.start.column).eq(20);
        expect(diagnosticsByType.warnings[0].position.end.line).eq(2);
        expect(diagnosticsByType.warnings[0].position.end.column).eq(34);
    });

    it("Correctly get reference text when extend with an index", async () => {
        // Note: since extending with an index, the reference cannot be resolved in the first pass before core is initialized.
        // Instead, the diagnostic is generated after core can determine what replacements the composite has.
        // This tests that the correct text is used for the reference in that case, where the text has to be rebuilt from the source and position info.
        // A tag always makes that tag (D36): while its index names nothing,
        // it is `<text/>`, with an info. The composite is a
        // `<conditionalContent>` showing no case: an index after a `<group>`
        // names nothing by a warning of its own (D27).
        let { core } = await createTestCore({
            doenetML: `
<conditionalContent name="g" condition="false"><text>a</text></conditionalContent>
<text extend="$g[1]" />
    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.infos.length).eq(1);

        expect(diagnosticsByType.infos[0].message).eq(
            "`$g[1]` names nothing now, so this `<text>` is missing until it does.",
        );
        expect(diagnosticsByType.infos[0].position.start.line).eq(3);
        expect(diagnosticsByType.infos[0].position.start.column).eq(1);
        expect(diagnosticsByType.infos[0].position.end.line).eq(3);
        expect(diagnosticsByType.infos[0].position.end.column).eq(24);
    });

    it("Warn if simplifyOnCompare or expandOnCompare are specified with symbolicEquality set to false", async () => {
        let { core } = await createTestCore({
            doenetML: `
    <answer simplifyOnCompare><label>Enter x:</label>x</answer>
    <answer expandOnCompare><label>Enter x:</label>x</answer>
    <answer expandOnCompare simplifyOnCompare><label>Enter x:</label>x</answer>

    <answer symbolicEquality simplifyOnCompare><label>Enter x:</label>x</answer>
    <answer symbolicEquality expandOnCompare><label>Enter x:</label>x</answer>
    <answer symbolicEquality expandOnCompare simplifyOnCompare><label>Enter x:</label>x</answer>

    <answer><award simplifyOnCompare>x</award><label>Enter x:</label></answer>
    <answer><award expandOnCompare>x</award><label>Enter x:</label></answer>
    <answer><award expandOnCompare simplifyOnCompare>x</award><label>Enter x:</label></answer>

    <answer><award symbolicEquality simplifyOnCompare>x</award><label>Enter x:</label></answer>
    <answer><award symbolicEquality expandOnCompare>x</award><label>Enter x:</label></answer>
    <answer><award symbolicEquality expandOnCompare simplifyOnCompare>x</award><label>Enter x:</label></answer>

    <answer simplifyOnCompare><label>Enter x or y:</label><award>x</award><award>y</award></answer>
    <answer expandOnCompare><label>Enter x or y:</label><award>x</award><award>y</award></answer>
    <answer expandOnCompare simplifyOnCompare><label>Enter x or y:</label><award>x</award><award>y</award></answer>

    <answer symbolicEquality simplifyOnCompare><label>Enter x or y:</label><award>x</award><award>y</award></answer>
    <answer symbolicEquality expandOnCompare><label>Enter x or y:</label><award>x</award><award>y</award></answer>
    <answer symbolicEquality expandOnCompare simplifyOnCompare><label>Enter x or y:</label><award>x</award><award>y</award></answer>

    <boolean simplifyOnCompare>true</boolean>
    <boolean expandOnCompare>true</boolean>
    <boolean expandOnCompare simplifyOnCompare>true</boolean>

    <boolean symbolicEquality simplifyOnCompare>true</boolean>
    <boolean symbolicEquality expandOnCompare>true</boolean>
    <boolean symbolicEquality expandOnCompare simplifyOnCompare>true</boolean>


    `,
        });

        let diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(12);
        expect(diagnosticsByType.infos.length).eq(0);

        const expectedErrorByLine: Record<string, string> = {
            2: "The simplifyOnCompare attribute",
            3: "The expandOnCompare attribute",
            4: "The expandOnCompare and simplifyOnCompare attributes",
            10: "The simplifyOnCompare attribute",
            11: "The expandOnCompare attribute",
            12: "The expandOnCompare and simplifyOnCompare attributes",
            18: "The simplifyOnCompare attribute",
            19: "The expandOnCompare attribute",
            20: "The expandOnCompare and simplifyOnCompare attributes",
            26: "The simplifyOnCompare attribute",
            27: "The expandOnCompare attribute",
            28: "The expandOnCompare and simplifyOnCompare attributes",
        };

        for (const lineNum in expectedErrorByLine) {
            const expectedError = expectedErrorByLine[lineNum];
            const warning = diagnosticsByType.warnings.find(
                (warning) => warning.position.start.line === parseInt(lineNum),
            );
            expect(warning!.message).toContain(
                `${expectedError} will have no effect without symbolicEquality set`,
            );
        }
    });

    // The variant-time diagnostics below cover code paths that previously
    // emitted raw console.log/console.warn. They are now routed through
    // `preliminaryDiagnostics` (variant resolution) or `core.addDiagnostic`
    // (`setUpVariant`), so they surface to the user as info records instead
    // of polluting test output.
    it("`selectWeight` on an option produces an info: unique variants disabled", async () => {
        const { core } = await createTestCore({
            doenetML: `
<select name="s">
  <option selectWeight="1"><text>a</text></option>
  <option selectWeight="2"><text>b</text></option>
</select>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(
            diagnosticsByType.infos.some((info) =>
                info.message.includes(
                    "Unique variants for select disabled if have an option with selectWeight or selectForVariants specified",
                ),
            ),
        ).eq(true);
    });

    it("non-integer `numToSelect` on selectFromSequence produces an info", async () => {
        const { core } = await createTestCore({
            doenetML: `
<selectFromSequence from="1" to="10" numToSelect="2.5" />
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        const info = diagnosticsByType.infos.find((info) =>
            info.message.includes(
                "cannot determine unique variants of selectFromSequence as numToSelect isn't a non-negative integer",
            ),
        );
        expect(info).toBeDefined();

        // `pushVariantInfo` builds every one of these on its callers' behalf,
        // so the code and arguments are the only evidence that the sentence
        // came from the catalog rather than from a literal at the call site —
        // and they are the half the main thread re-renders from. The tag is an
        // argument because it is an identifier that stays as written in every
        // language; the reason it gives is what the code names.
        expect(info?.code).eq("doenet-i0022");
        expect(info?.args?.component).eq("selectFromSequence");
    });

    it("non-integer requested variant index produces an info", async () => {
        const { core } = await createTestCore({
            doenetML: `<text>hi</text>`,
            requestedVariantIndex: 2.5,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(
            diagnosticsByType.infos.some(
                (info) =>
                    info.message.includes("Variant index") &&
                    info.message.includes("must be an integer"),
            ),
        ).eq(true);
    });

    it("reports a warning about markup in index brackets once, however deeply nested", async () => {
        // A reference resolution carries the same index nodes on both its
        // `originalPath` and its `unresolvedPath`, and the load-time pipeline
        // expands both, so anything reported about markup between index
        // brackets used to arrive once per path — twice one level in, four
        // times two levels in.
        const documents = [
            `<p>$(x)[<number>1</number>]</p>`,
            `<numberList name="myList">100 300 200 50</numberList>
             <p>$myList[<p>$(x)[<number>1</number>]</p>]</p>`,
            `<numberList name="myList">100 300 200 50</numberList>
             <p>$myList[<p>$myList[<p>$(x)[<number>1</number>]</p>]</p>]</p>`,
        ];
        for (const doenetML of documents) {
            const { core } = await createTestCore({ doenetML });
            const diagnosticsByType = getDiagnosticsByType(core);
            expect(
                diagnosticsByType.warnings.filter(
                    (warning) => warning.code === "doenet-w0162",
                ).length,
                doenetML,
            ).eq(1);
            // Whatever else each document earns, no two of them are the same
            // message in the same place.
            const keys = diagnosticsByType.warnings.map((warning) =>
                JSON.stringify([
                    warning.message,
                    warning.position?.start?.offset,
                ]),
            );
            expect(new Set(keys).size, doenetML).eq(keys.length);
        }
    });

    it("says nothing about invalid children an author did not write", async () => {
        // An element in index brackets that normalization turns into an
        // `_error` used to draw a second warning beside the genuine one:
        // "Invalid children for `<_error>`: Found invalid children: `<_copy>`".
        // Neither component is anything the author wrote.
        const documents = [
            `<numberList name="myList">100 300 200 50</numberList>
             <p>$myList[<indexOf type="text" tolerance="1e-6" target="100">$myList</indexOf>]</p>`,
            `<numberList name="myList">100 300 200 50</numberList>
             <p>$myList[<number bogusAttr="1">$k</number>]</p>`,
            // Reported against `<setup>` rather than `<_error>`, from the alias
            // components `<repeat>` synthesizes, but the same cause.
            `<numberList name="myList">100 300 200 50</numberList>
             <p>$myList[<indexOf target="2"><repeat for="1 2" valueName="v"><number>$v</number></repeat></indexOf>]</p>`,
        ];
        for (const doenetML of documents) {
            const { core } = await createTestCore({ doenetML });
            const diagnosticsByType = getDiagnosticsByType(core);
            expect(
                diagnosticsByType.warnings.filter(
                    (warning) => warning.code === "doenet-w0107",
                ),
                doenetML,
            ).eqls([]);
        }

        // The first document's genuine error is still reported, and the same
        // markup written in ordinary content behaves the same way — which is
        // what made the extra message specific to an index in the first place.
        for (const doenetML of [
            `<numberList name="myList">100 300 200 50</numberList>
             <p>$myList[<indexOf type="text" tolerance="1e-6" target="100">$myList</indexOf>]</p>`,
            `<numberList name="myList">100 300 200 50</numberList>
             <p><indexOf type="text" tolerance="1e-6" target="100">$myList</indexOf></p>`,
        ]) {
            const { core } = await createTestCore({ doenetML });
            const diagnosticsByType = getDiagnosticsByType(core);
            expect(diagnosticsByType.errors.length, doenetML).eq(1);
            expect(diagnosticsByType.errors[0].message).contain(
                `Invalid attribute "tolerance"`,
            );
        }
    });

    it("an extend that would change what a tag makes is an error, located on it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<sequence name="s" from="1" to="3" />
<p name="p1"><sequence extend="$s" to="5" step="2" /></p>
<repeatForSequence from="1" to="2" valueName="v" name="r"><number>$v</number></repeatForSequence>
<p name="p2"><repeatForSequence extend="$r" to="4"><text>x</text></repeatForSequence></p>
<repeat for="a b" valueName="w" name="r2"><text>$w</text></repeat>
<p name="p3"><repeat extend="$r2" for="c d e"><text>y</text></repeat></p>
<select name="sel"><option><text>c</text></option></select>
<p name="p4"><select extend="$sel" numToSelect="1" /></p>
<p name="p5">after</p>
            `,
        });

        // Each extend shows an error in place of the content; the rest of
        // the document, its sources among it, renders.
        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: string[] = [];
        for (const name of ["p1", "p2", "p3", "p4", "p5"]) {
            texts.push(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            );
        }
        expect(texts).eqls(["", "", "", "", "after"]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.warnings).eqls([]);
        expect(diagnosticsByType.errors.map((error) => error.message)).eqls([
            "A `<sequence>` makes its content from `to`. An `extend` shows the same content as `$s`, so it can't change `to`. To show the content of `$s` again, remove `to`. To make a new `<sequence>` with a different `to`, use `copy`.",
            "A `<sequence>` makes its content from `step`. An `extend` shows the same content as `$s`, so it can't change `step`. To show the content of `$s` again, remove `step`. To make a new `<sequence>` with a different `step`, use `copy`.",
            "A `<repeatForSequence>` makes its content from `to`. An `extend` shows the same content as `$r`, so it can't change `to`. To show the content of `$r` again, remove `to`. To make a new `<repeatForSequence>` with a different `to`, use `copy`.",
            "Children written inside an `extend` of a `<repeatForSequence>` would be a new template, but an extend shows the same content as `$r`. To repeat a different template, use `copy`.",
            "A `<repeat>` makes its content from `for`. An `extend` shows the same content as `$r2`, so it can't change `for`. To show the content of `$r2` again, remove `for`. To make a new `<repeat>` with a different `for`, use `copy`.",
            "Children written inside an `extend` of a `<repeat>` would be a new template, but an extend shows the same content as `$r2`. To repeat a different template, use `copy`.",
            "A `<select>` makes its content from `numToSelect`. An `extend` shows the same content as `$sel`, so it can't change `numToSelect`. To show the content of `$sel` again, remove `numToSelect`. To make a new `<select>` with a different `numToSelect`, use `copy`.",
        ]);
        expect(diagnosticsByType.errors.map((error) => error.code)).eqls([
            "doenet-e0056",
            "doenet-e0056",
            "doenet-e0056",
            "doenet-e0057",
            "doenet-e0056",
            "doenet-e0057",
            "doenet-e0056",
        ]);
        // Each points at the extend it is about.
        expect(
            diagnosticsByType.errors.map((error) => error.position?.start.line),
        ).eqls([3, 3, 5, 5, 7, 7, 9]);
    });

    it("an extend cannot be given a type other than its source's", async () => {
        // `type` picks the class a list's values are made for, so it decides
        // what the sequence makes.
        const { core } = await createTestCore({
            doenetML: `
<sequence name="s" from="1" to="3"/>
<p name="p1"><sequence extend="$s" type="letters"/></p>
<sequence name="t" type="letters" from="a" to="c"/>
<p name="p2"><sequence extend="$t" type="number"/></p>
            `,
        });

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.errors.map((error) => error.message)).eqls([
            "A `<sequence>` makes its content from `type`. An `extend` shows the same content as `$s`, so it can't change `type`. To show the content of `$s` again, remove `type`. To make a new `<sequence>` with a different `type`, use `copy`.",
            "A `<sequence>` makes its content from `type`. An `extend` shows the same content as `$t`, so it can't change `type`. To show the content of `$t` again, remove `type`. To make a new `<sequence>` with a different `type`, use `copy`.",
        ]);
    });

    it("says nothing about what an extend applies, or about a copy", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<sequence name="s" type="math" from="1.2345" to="3.2345" />
<p name="p1"><sequence extend="$s" asList="false" displayDigits="2" hide="false" fixed /></p>
<p name="p2"><sequence copy="$s" to="5.2345" /></p>
<repeatForSequence from="1" to="2" valueName="v" name="r"><number>$v</number></repeatForSequence>
<p name="p3"><repeatForSequence extend="$r" asList="false">  </repeatForSequence></p>
<group name="g"><text>a</text></group>
<p name="p4"><group extend="$g"><text>x</text></group></p>
<p name="p5"><number extend="$s[2]" displayDigits="3" /></p>
            `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: string[] = [];
        for (const name of ["p1", "p2", "p3", "p4", "p5"]) {
            texts.push(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            );
        }
        expect(texts).eqls([
            "1.22.23.2",
            "1.23, 2.23, 3.23, 4.23, 5.23",
            "12",
            "ax",
            "2.23",
        ]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
    });

    it("applies rendered on an extend of a group or module, without a warning", async () => {
        // A `<group>`, and a `<module>`, makes its replacements again on its
        // extend, so it reads `rendered` there.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<group name="g"><text>a</text></group>
<group name="h" rendered="false"><text>b</text></group>
<p name="p1"><group extend="$h" rendered="true"/></p>
<p name="p2"><group extend="$h"/></p>
<p name="p3"><group extend="$g" rendered="false"><text>x</text></group></p>
<module name="n" rendered="false"><moduleAttributes><text name="a">q</text></moduleAttributes><text>c</text></module>
<p name="p4"><module extend="$n" rendered="true"/></p>
<p name="p5"><module extend="$n"/></p>
            `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: string[] = [];
        for (const name of ["p1", "p2", "p3", "p4", "p5"]) {
            texts.push(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            );
        }
        expect(texts).eqls(["b", "", "a", "c", ""]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.errors.length).eq(0);
        expect(diagnosticsByType.warnings.length).eq(0);
    });

    it("a module parameter named as a number-display attribute on an extend is an error", async () => {
        // A `<module>` does not declare `displayDigits`, so here it is a
        // parameter of the module, which its extend cannot change, as any
        // other.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<module name="m"><moduleAttributes><text name="displayDigits">hi</text></moduleAttributes><text>$displayDigits</text></module>
<p name="p1"><module extend="$m" displayDigits="bye" /></p>
<p name="p2"><module copy="$m" displayDigits="bye" /></p>
            `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: string[] = [];
        for (const name of ["p1", "p2"]) {
            texts.push(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            );
        }
        expect(texts).eqls(["", "bye"]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.errors.map((error) => error.message)).eqls([
            "A `<module>` makes its content from its attributes. An `extend` shows the same content as `$m`, so it can't change `displayDigits`. To make the module with a different `displayDigits`, use `copy`.",
        ]);
        expect(
            diagnosticsByType.errors.map((error) => error.position?.start.line),
        ).eqls([3]);
    });

    it("reports only the attributes an author wrote on an extend of a module", async () => {
        // A `<module>` accepts any attribute, but is not handed the `_copy`'s
        // own (`createComponentIdx`, `copyInChildren`, …), so only `a` is
        // reported.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<module name="m"><moduleAttributes><text name="a">hi</text></moduleAttributes><text>$a</text></module>
<p name="p1"><module extend="$m" /></p>
<p name="p2"><module extend="$m" a="bye" /></p>
<p name="p3"><module copy="$m" a="bye" /></p>
            `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: string[] = [];
        for (const name of ["p1", "p2", "p3"]) {
            texts.push(
                stateVariables[await resolvePathToNodeIdx(name)].stateValues
                    .text,
            );
        }
        expect(texts).eqls(["hi", "", "bye"]);

        const diagnosticsByType = getDiagnosticsByType(core);
        expect(diagnosticsByType.warnings.length).eq(0);
        expect(diagnosticsByType.errors.map((error) => error.message)).eqls([
            "A `<module>` makes its content from its attributes. An `extend` shows the same content as `$m`, so it can't change `a`. To make the module with a different `a`, use `copy`.",
        ]);
        expect(
            diagnosticsByType.errors.map((error) => error.position?.start.line),
        ).eqls([4]);
    });

    it("reports an extend's error once, wherever it is and however its source updates", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<mathInput name="n" prefill="3" />
<sequence name="s" from="1" to="$n" />
<sequence name="e" extend="$s" />
<p name="p1"><sequence extend="$e" to="5" /></p>
<repeatForSequence from="1" to="2" name="outer"><p><sequence extend="$s" to="6" /></p></repeatForSequence>
<p name="p2">$e</p>
            `,
        });

        async function check_items(text: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq("");
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq(text);

            const diagnosticsByType = getDiagnosticsByType(core);
            expect(diagnosticsByType.warnings.length).eq(0);
            expect(
                diagnosticsByType.errors.map((error) => [
                    error.message,
                    error.position?.start.line,
                ]),
            ).eqls([
                [
                    "A `<sequence>` makes its content from `to`. An `extend` shows the same content as `$e`, so it can't change `to`. To show the content of `$e` again, remove `to`. To make a new `<sequence>` with a different `to`, use `copy`.",
                    5,
                ],
                [
                    "A `<sequence>` makes its content from `to`. An `extend` shows the same content as `$s`, so it can't change `to`. To show the content of `$s` again, remove `to`. To make a new `<sequence>` with a different `to`, use `copy`.",
                    6,
                ],
            ]);
        }

        await check_items("1, 2, 3");

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        await check_items("1, 2, 3, 4");
    });

    it("non-numeric requested variant index produces an info", async () => {
        const { core } = await createTestCore({
            doenetML: `<text>hi</text>`,
            requestedVariantIndex: NaN,
        });

        const diagnosticsByType = getDiagnosticsByType(core);

        expect(diagnosticsByType.errors.length).eq(0);
        expect(
            diagnosticsByType.infos.some(
                (info) =>
                    info.message.includes("Variant index") &&
                    info.message.includes("must be a number"),
            ),
        ).eq(true);
    });

    it(
        "warns when a repeat's valueName and indexName are the same (#2175)",
        { tags: principle("REPEATS-1.1") },
        async () => {
            const { core } = await createTestCore({
                doenetML: `
<p name="p1"><repeatForSequence from="5" to="7" valueName="i" indexName="i">
  <number>$i</number>
</repeatForSequence></p>
<p name="p2"><repeat for="a b" valueName="v" indexName="v">
  <text>$v</text>
</repeat></p>
<conditionalContent condition="false">
  <repeatForSequence length="2" valueName="j" indexName="j"><number>$j</number></repeatForSequence>
</conditionalContent>
<repeat for="1 2" valueName="v" indexName="k"><number>$v</number></repeat>
<repeat for="1 2" valueName="v"><number>$v</number></repeat>
<repeatForSequence length="2" valueName="Q" indexName="q"><number>$q</number></repeatForSequence>
            `,
            });
            const { warnings } = getDiagnosticsByType(core);
            const sameName = warnings.filter((w) => w.code === "doenet-w0189");
            expect(sameName.map((w) => w.args)).eqls([
                { componentType: "repeatForSequence", name: "i" },
                { componentType: "repeat", name: "v" },
                { componentType: "repeatForSequence", name: "j" },
            ]);
            expect(sameName[0].message).eq(
                "`valueName` and `indexName` of `<repeatForSequence>` are both `i`. Give them different names.",
            );
            expect(sameName.map((w) => w.position?.start.line)).eqls([2, 5, 9]);
        },
    );
});
