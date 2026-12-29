import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A diagnostic's level follows where its condition comes from (DIAGNOSTICS-2.2, DIAGNOSTICS-2.1,
 * DIAGNOSTICS-2.2, #2422): a warning when what the author wrote causes it, and an
 * info when a value that can change does (an input, a reference, the active
 * case), which appears and goes away with the value (B33). These are the
 * sampling, selection, collect, action-target and graph sites.
 */

async function setup(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
    });

    /** The diagnostics with `code` now, as type and line. */
    function diagnostics(code: string) {
        return (core as any).core.diagnostics
            .filter((d: any) => d.code === code)
            .map((d: any) => ({
                type: d.type,
                line: d.position?.start.line,
            }));
    }
    // diagnostics are decided again when what shows them is
    async function refresh() {
        await core.returnAllStateVariables(false, true);
    }
    async function setMath(name: string, latex: string) {
        await updateMathInputValue({
            latex,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
        await refresh();
    }
    async function setText(name: string, text: string) {
        await updateTextInputValue({
            text,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
        await refresh();
    }
    async function setBoolean(name: string, boolean: boolean) {
        await updateBooleanInputValue({
            boolean,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
        await refresh();
    }

    return { core, diagnostics, refresh, setMath, setText, setBoolean };
}

describe("Warning levels by the source of the condition: sampling, collect, targets, graphs", () => {
    it(
        "w0126: a gaussian with a negative standard deviation",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<sampleRandomNumbers type="gaussian" standardDeviation="-1"/>
<mathInput name="sd" prefill="-1"/>
<sampleRandomNumbers type="gaussian" standardDeviation="$sd"/>
`);
            expect(diagnostics("doenet-w0126")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("sd", "2");
            expect(diagnostics("doenet-w0126")).eqls([
                { type: "warning", line: 2 },
            ]);

            await setMath("sd", "-3");
            expect(diagnostics("doenet-w0126")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);
        },
    );

    it(
        "w0131: a poisson with a negative mean",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<sampleRandomNumbers type="poisson" mean="-2"/>
<mathInput name="m" prefill="-2"/>
<sampleRandomNumbers type="poisson" mean="$m"/>
`);
            expect(diagnostics("doenet-w0131")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("m", "3");
            expect(diagnostics("doenet-w0131")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0129: a binomial with a probability above 1, by type from an input",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath, setText } = await setup(`
<sampleRandomNumbers type="binomial" numTrials="3" probability="2"/>
<mathInput name="p" prefill="2"/>
<sampleRandomNumbers type="binomial" numTrials="3" probability="$p"/>
<textInput name="t" prefill="binomial"/>
<sampleRandomNumbers type="$t" numTrials="3" probability="2"/>
`);
            expect(diagnostics("doenet-w0129")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
                { type: "info", line: 6 },
            ]);

            await setMath("p", "0.5");
            await setText("t", "uniform");
            expect(diagnostics("doenet-w0129")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0135: a multivariate hypergeometric drawing more than there are",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<sampleMultivariateRandomNumber type="hypergeometric" numInCategories="2 3" numDraws="9"/>
<mathInput name="n" prefill="9"/>
<sampleMultivariateRandomNumber type="hypergeometric" numInCategories="2 3" numDraws="$n"/>
`);
            expect(diagnostics("doenet-w0135")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("n", "4");
            expect(diagnostics("doenet-w0135")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0126: a selectRandomNumbers that can't select is an error, from another random choice too",
        { tags: principle("CHOICES-2.5") },
        async () => {
            // A selection that can't be made as written is an error, wherever
            // its parameters come from (CHOICES-2.5). (One from an input is an error
            // for that, CHOICES-2.1.) A sampler's stays a warning or an info.
            const { diagnostics } = await setup(`
<selectRandomNumbers type="gaussian" standardDeviation="-1"/>
<selectFromSequence name="sd" from="-1" to="-1"/>
<selectRandomNumbers type="gaussian" standardDeviation="$sd"/>
<sampleRandomNumbers type="gaussian" standardDeviation="-1"/>
`);
            expect(diagnostics("doenet-w0126")).eqls([
                { type: "error", line: 2 },
                { type: "error", line: 4 },
                { type: "warning", line: 5 },
            ]);
        },
    );

    it(
        "w0051: coprime for letters",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics } = await setup(`
<selectFromSequence type="letters" from="a" to="e" coprime/>
<select name="c"><option><boolean>true</boolean></option></select>
<selectFromSequence type="letters" from="a" to="e" coprime="$c"/>
`);
            expect(diagnostics("doenet-w0051")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);
        },
    );

    it(
        "w0072: a collect whose source is in a case that is not active (DIAGNOSTICS-2.2, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-2.5"),
                "changed",
            ],
        },
        async () => {
            const { diagnostics, setBoolean } = await setup(`
<collect componentType="math"/>
<collect componentType="math" from="$nothing"/>
<booleanInput name="b"/>
<conditionalContent name="cc">
  <case condition="$b"><section name="S"><math>x</math></section></case>
</conditionalContent>
<p><collect componentType="math" from="$cc.S"/></p>
<conditionalContent name="cc2">
  <case condition="false"><section name="S"><math>x</math></section></case>
</conditionalContent>
<p><collect componentType="math" from="$cc2.S"/></p>
`);
            // a case whose condition is written as `false` can't become
            // active, so its source is missing by the DoenetML: a warning
            // `$nothing` names nothing, decided by the DoenetML: the error at
            // the reference (DIAGNOSTICS-2.7), a blank in its place in the attribute, so
            // the collect is made and collects nothing, as from no source
            // (DIAGNOSTICS-2.8, DIAGNOSTICS-2.5)
            expect(diagnostics("doenet-e0104")).eqls([
                { type: "error", line: 3 },
            ]);
            expect(diagnostics("doenet-w0072")).eqls([
                { type: "warning", line: 2 },
                { type: "warning", line: 3 },
                { type: "info", line: 8 },
                { type: "warning", line: 12 },
            ]);

            await setBoolean("b", true);
            expect(diagnostics("doenet-w0072")).eqls([
                { type: "warning", line: 2 },
                { type: "warning", line: 3 },
                { type: "warning", line: 12 },
            ]);
        },
    );

    it(
        "w0072: a case that can't become active, whatever is written to it",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // A reader can drag what is in a graph, and an updateValue writes
            // to its target, but neither makes the case active.
            const { diagnostics } = await setup(`
<graph><conditionalContent name="cc">
  <case condition="false"><point name="S">(1,2)</point></case>
</conditionalContent></graph>
<p><collect componentType="point" from="$cc.S"/></p>
<conditionalContent name="cc2">
  <case condition="false"><section name="S"><math>x</math></section></case>
</conditionalContent>
<updateValue target="$cc2" newValue="1"/>
<p><collect componentType="math" from="$cc2.S"/></p>
<select name="s"><option><math name="S">1</math></option><option><math>2</math></option></select>
<p><collect componentType="math" from="$s.S"/></p>
`);
            expect(diagnostics("doenet-w0072")).eqls([
                { type: "warning", line: 5 },
                { type: "warning", line: 10 },
                { type: "info", line: 12 },
            ]);
        },
    );

    it(
        "w0073: a component type to collect that is not one",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setText } = await setup(`
<p name="p"><math>x</math></p>
<collect componentType="banana" from="$p"/>
<textInput name="t" prefill="banana"/>
<collect componentType="$t" from="$p"/>
`);
            expect(diagnostics("doenet-w0073")).eqls([
                { type: "warning", line: 3 },
                { type: "info", line: 5 },
            ]);

            await setText("t", "math");
            expect(diagnostics("doenet-w0073")).eqls([
                { type: "warning", line: 3 },
            ]);
        },
    );

    it(
        "w0043: an action whose target has nothing in it now (DIAGNOSTICS-2.2, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.2", "DIAGNOSTICS-2.5"),
                "changed",
            ],
        },
        async () => {
            const { diagnostics, refresh, setBoolean } = await setup(`
<updateValue target="$nothing" newValue="1"/>
<booleanInput name="b"/>
<conditionalContent name="cc">
  <case condition="$b"><math>1</math></case>
</conditionalContent>
<updateValue target="$cc" newValue="2"/>
<animateFromSequence target="$cc" from="1" to="3"/>
`);
            // nothing asks an action for its targets until it is used, or
            // until every state variable is asked for, as here
            await refresh();
            // `$nothing` names nothing, decided by the DoenetML: the error at
            // the reference (DIAGNOSTICS-2.7), a blank in its place in the attribute, so
            // the action is made, with a target that holds nothing (DIAGNOSTICS-2.8,
            // DIAGNOSTICS-2.5)
            expect(diagnostics("doenet-e0104")).eqls([
                { type: "error", line: 2 },
            ]);
            expect(diagnostics("doenet-w0043")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 7 },
                { type: "info", line: 8 },
            ]);

            await setBoolean("b", true);
            expect(diagnostics("doenet-w0043")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0043: a target that holds nothing, and cannot come to, is a warning",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            // An action's target is written to by the action, so whether it
            // can change says nothing here: what can change is which
            // replacements or entries it gives. An index past an entry's
            // coordinates is read through one entry (`$ml2[1].xs[5]`): a
            // property after a list is the list's own (LISTS-2.3). An empty list
            // (`$ml`, line 8) is a target, the list itself, set as a whole
            // (ACTIONS-1.4), so it is not reported.
            const { diagnostics, refresh } = await setup(`
<conditionalContent name="cc">
  <case condition="false"><math>1</math></case>
</conditionalContent>
<updateValue target="$cc" newValue="2"/>
<animateFromSequence target="$cc" from="1" to="3"/>
<mathList name="ml"/>
<updateValue target="$ml" newValue="2"/>
<repeatForSequence name="r" from="1" to="0" valueName="v"><math>$v</math></repeatForSequence>
<updateValue target="$r" newValue="2"/>
<mathInput name="mi"/>
<repeatForSequence name="r2" from="1" to="$mi" valueName="v"><math>$v</math></repeatForSequence>
<updateValue target="$r2" newValue="2"/>
<mathList name="ml2">1 2</mathList>
<updateValue target="$ml2[1].xs[5]" newValue="2"/>
<number name="n">5</number>
<updateValue target="$ml2[1].xs[$n]" newValue="2"/>
<mathInput name="i" prefill="5"/>
<updateValue target="$ml2[1].xs[$i]" newValue="2"/>
<mathList name="ml3">$mi 2</mathList>
<updateValue target="$ml3[1].xs[5]" newValue="2"/>
`);
            await refresh();
            expect(diagnostics("doenet-w0043")).eqls([
                { type: "warning", line: 5 },
                { type: "warning", line: 6 },
                { type: "warning", line: 10 },
                { type: "info", line: 13 },
                { type: "warning", line: 15 },
                { type: "warning", line: 17 },
                { type: "info", line: 19 },
                { type: "info", line: 21 },
            ]);
        },
    );

    it(
        "w0044: a target with no value to change is a warning, or an info when the case shown decides it",
        { tags: principle("DIAGNOSTICS-2.2", "LISTS-2.4") },
        async () => {
            // A shown case holding one component stands for it (LISTS-2.4): the
            // `<math>` has a value, and the `<p>` of the `<else>` has none,
            // which the input deciding the case decides (DIAGNOSTICS-2.2). A `<p>`
            // written as the target has none by its type.
            const { diagnostics, refresh, setBoolean } = await setup(`
<p name="p">hi</p>
<updateValue target="$p" newValue="1"/>
<booleanInput name="b" prefill="true"/>
<conditionalContent name="cc">
  <case condition="$b"><math>1</math></case>
  <else><p>no</p></else>
</conditionalContent>
<updateValue target="$cc" newValue="2"/>
`);
            await refresh();
            expect(diagnostics("doenet-w0044")).eqls([
                { type: "warning", line: 3 },
            ]);

            await setBoolean("b", false);
            expect(diagnostics("doenet-w0044")).eqls([
                { type: "warning", line: 3 },
                { type: "info", line: 9 },
            ]);
        },
    );

    it(
        "w0044: a group holding one component with no value is a warning",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, refresh } = await setup(`
<group name="g"><p>hi</p></group>
<updateValue target="$g" newValue="1"/>
`);
            await refresh();
            expect(diagnostics("doenet-w0044")).eqls([
                { type: "warning", line: 3 },
            ]);
        },
    );

    it(
        "w0062: a PreFigure graph with bounds that are not numbers",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<graph renderer="prefigure" xMin="x"/>
<mathInput name="a"/>
<graph renderer="prefigure" xMin="$a"/>
`);
            expect(diagnostics("doenet-w0062")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("a", "-5");
            expect(diagnostics("doenet-w0062")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0119: a grid that cannot be used",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<graph grid="1 -2"/>
<mathInput name="gx" prefill="-2"/>
<graph grid="1 $gx"/>
`);
            expect(diagnostics("doenet-w0119")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("gx", "2");
            expect(diagnostics("doenet-w0119")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0064: a PreFigure graph with an aspect ratio that is not positive",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<graph renderer="prefigure" aspectRatio="-1"/>
<mathInput name="a" prefill="-1"/>
<graph renderer="prefigure" aspectRatio="$a"/>
`);
            expect(diagnostics("doenet-w0064")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("a", "2");
            expect(diagnostics("doenet-w0064")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );

    it(
        "w0118: a PreFigure grid too fine for the axes",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics, setMath } = await setup(`
<graph renderer="prefigure" grid="0.000001 1"/>
<mathInput name="a" prefill="0.000001"/>
<graph renderer="prefigure" grid="$a 1"/>
`);
            expect(diagnostics("doenet-w0118")).eqls([
                { type: "warning", line: 2 },
                { type: "info", line: 4 },
            ]);

            await setMath("a", "1");
            expect(diagnostics("doenet-w0118")).eqls([
                { type: "warning", line: 2 },
            ]);
        },
    );
});
