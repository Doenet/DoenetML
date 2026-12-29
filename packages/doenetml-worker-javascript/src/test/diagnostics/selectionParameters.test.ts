import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Load `doenetML` and return its errors, and the text of the `<p>` named
 * `p`, if there is one.
 */
async function load(doenetML: string, requestedVariantIndex = 1) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
        requestedVariantIndex,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const pIdx = await resolvePathToNodeIdx("p").catch(() => undefined);
    const p =
        typeof pIdx === "number"
            ? stateVariables[pIdx]?.stateValues.text
            : undefined;
    const diagnostics = getDiagnosticsByType(core);
    return {
        core,
        resolvePathToNodeIdx,
        stateVariables,
        p,
        errors: diagnostics.errors,
    };
}

/**
 * A random choice's parameters come from the DoenetML, the variant and the
 * choice's position, never from what a reader can change (CHOICES-2.1): one
 * that reaches what a reader can change is an error at load, at the
 * parameter, in every variant.
 */
describe("A choice's parameter a reader can change is an error at load @group4", () => {
    const cases: {
        tag: string;
        doenetML: string;
        attribute: string;
        componentType: string;
        reference: string;
        changeableType: string;
        /** `sampler` when what is reached is a sampler; `reader` if not given. */
        kind?: "sampler";
        /** The text of the parameter as written, where the error is. */
        written: string;
    }[] = [
        {
            tag: "<select numToSelect> from an input",
            doenetML: `<mathInput name="n" prefill="2"/>
<p name="p">A <select name="s" numToSelect="$n">u v w</select> B</p>`,
            attribute: "numToSelect",
            componentType: "select",
            reference: "$n",
            changeableType: "mathInput",
            written: `numToSelect="$n"`,
        },
        {
            tag: "<selectFromSequence to> from an input's property",
            doenetML: `<mathInput name="n" prefill="5"/>
<p name="p">A <selectFromSequence name="s" to="$n.value"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$n.value",
            changeableType: "mathInput",
            written: `to="$n.value"`,
        },
        {
            tag: "<selectFromSequence exclude> through a <number> reading an input",
            doenetML: `<mathInput name="n" prefill="2"/>
<number name="m">$n + 1</number>
<p name="p">A <selectFromSequence name="s" to="10" exclude="$m"/> B</p>`,
            attribute: "exclude",
            componentType: "selectFromSequence",
            reference: "$m",
            changeableType: "mathInput",
            written: `exclude="$m"`,
        },
        {
            tag: "<selectPrimeNumbers to> from a slider",
            doenetML: `<slider name="sl" from="10" to="20" step="1"/>
<p name="p">A <selectPrimeNumbers name="s" to="$sl"/> B</p>`,
            attribute: "to",
            componentType: "selectPrimeNumbers",
            reference: "$sl",
            changeableType: "slider",
            written: `to="$sl"`,
        },
        {
            tag: "<selectRandomNumbers mean> from a number a dragged point writes to",
            doenetML: `<number name="a">3</number>
<graph><point>($a, 2)</point></graph>
<p name="p">A <selectRandomNumbers name="s" type="gaussian" mean="$a"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$a",
            changeableType: "number",
            written: `mean="$a"`,
        },
        {
            tag: "<selectRandomNumbers numToSelect> from a number an input is bound to",
            doenetML: `<number name="k">2</number>
<mathInput bindValueTo="$k"/>
<p name="p">A <selectRandomNumbers name="s" numToSelect="$k"/> B</p>`,
            attribute: "numToSelect",
            componentType: "selectRandomNumbers",
            reference: "$k",
            changeableType: "number",
            written: `numToSelect="$k"`,
        },
        {
            tag: "<selectFromSequence to> from a code editor",
            doenetML: `<codeEditor name="ce" prefill="3"/>
<p name="p">A <selectFromSequence name="s" to="$ce"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$ce",
            changeableType: "codeEditor",
            written: `to="$ce"`,
        },
        {
            tag: "<selectFromSequence to> from an orbital diagram input's rows, which a reader adds",
            doenetML: `<orbitalDiagramInput name="o"/>
<p name="p">A <selectFromSequence name="s" to="$o.numRows"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$o.numRows",
            changeableType: "orbitalDiagramInput",
            written: `to="$o.numRows"`,
        },
        {
            tag: "<selectFromSequence to> from a graph's axis, which a reader pans",
            doenetML: `<graph name="g"/>
<p name="p">A <selectFromSequence name="s" to="$g.xMax"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$g.xMax",
            // named as the author wrote it
            changeableType: "graph",
            written: `to="$g.xMax"`,
        },
        {
            tag: "<selectFromSequence to> from a graph's axis, with the axes fixed and the limit from an input",
            doenetML: `<mathInput name="mi" prefill="7"/>
<graph name="g" fixAxes xMax="$mi"/>
<p name="p">A <selectFromSequence name="s" to="$g.xMax"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$g.xMax",
            changeableType: "mathInput",
            written: `to="$g.xMax"`,
        },
        {
            tag: "<selectFromSequence to> from a number in a graph that a point there reads, which a reader drags",
            doenetML: `<graph><number name="n">3</number><point>($n, 2)</point></graph>
<p name="p">A <selectFromSequence name="s" to="$n"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$n",
            changeableType: "number",
            written: `to="$n"`,
        },
        {
            tag: "<selectFromSequence to> from a number the anchor of a text in a graph reads, which a reader drags",
            doenetML: `<number name="a">3</number>
<graph><text anchor="($a, 1)">hi</text></graph>
<p name="p">A <selectFromSequence name="s" to="$a"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$a",
            changeableType: "number",
            written: `to="$a"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of a number in a graph, which a reader drags",
            doenetML: `<graph><number name="n">3</number></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$n.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$n.anchor",
            changeableType: "number",
            written: `mean="$n.anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of an extend of a number in a graph, which shares the anchor a reader drags",
            doenetML: `<graph><number name="n">3</number></graph>
<number name="n3" extend="$n"/>
<p name="p">A <selectRandomNumbers name="s" mean="$n3.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$n3.anchor",
            changeableType: "number",
            written: `mean="$n3.anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of a number a number in a graph extends through another extend",
            doenetML: `<number name="n0">3</number>
<number name="n4" extend="$n0"/>
<graph><number extend="$n4"/></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$n0.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$n0.anchor",
            changeableType: "number",
            written: `mean="$n0.anchor"`,
        },
        {
            tag: "<selectFromSequence to> from a math the anchor of what a number in a graph extends reads, which a reader drags",
            doenetML: `<math name="q">(3, 0)</math>
<number name="n0" anchor="$q">1</number>
<graph><number extend="$n0"/></graph>
<p name="p">A <selectFromSequence name="s" to="$q"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$q",
            changeableType: "math",
            written: `to="$q"`,
        },
        {
            tag: "<selectFromSequence to> from a math the anchor of what a number in a graph copies reads, which a reader drags",
            doenetML: `<math name="q">(3, 0)</math>
<number name="n0" anchor="$q">1</number>
<graph><number copy="$n0"/></graph>
<p name="p">A <selectFromSequence name="s" to="$q"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$q",
            changeableType: "math",
            written: `to="$q"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of a math an entry of a list in a graph references, which a reader drags",
            doenetML: `<math name="a">x</math>
<graph><mathList>$a y</mathList></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$a.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$a.anchor",
            changeableType: "math",
            written: `mean="$a.anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of an entry of a list in a graph, which a reader drags",
            doenetML: `<graph><mathList name="ml"><math>x</math> y</mathList></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$ml[1].anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$ml[1].anchor",
            changeableType: "mathList",
            written: `mean="$ml[1].anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of an entry of a list that references a math in a graph, which a reader drags",
            doenetML: `<graph><math name="a">x</math></graph>
<mathList name="ml">$a y</mathList>
<p name="p">A <selectRandomNumbers name="s" mean="$ml[1].anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$ml[1].anchor",
            // the math a reader drags, which the entry is placed as
            changeableType: "math",
            written: `mean="$ml[1].anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of a number in a repeat that a number in a graph extends, which shares the anchor a reader drags",
            doenetML: `<repeat name="r" for="1"><number name="n">3</number></repeat>
<graph><number extend="$r[1].n"/></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$r[1].n.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$r[1].n.anchor",
            changeableType: "number",
            written: `mean="$r[1].n.anchor"`,
        },
        {
            tag: "<selectFromSequence to> from a math the anchor of a number in a repeat reads, which a number in a graph extends",
            doenetML: `<math name="q">(3, 0)</math>
<repeat name="r" for="1"><number name="n" anchor="$q">3</number></repeat>
<graph><number extend="$r[1].n"/></graph>
<p name="p">A <selectFromSequence name="s" to="$q"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$q",
            changeableType: "math",
            written: `to="$q"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of a number in a graph in an option, which a reader drags",
            doenetML: `<select name="sl"><option><graph><number name="n">3</number></graph></option></select>
<p name="p">A <selectRandomNumbers name="s" mean="$sl.n.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$sl.n.anchor",
            changeableType: "number",
            written: `mean="$sl.n.anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of an input in a graph, which a reader drags",
            doenetML: `<graph><mathInput name="mi"/></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$mi.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$mi.anchor",
            changeableType: "mathInput",
            written: `mean="$mi.anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of a button in a graph, which a reader drags",
            doenetML: `<number name="q">3</number>
<graph><updateValue name="uv" target="$q" newValue="$q+1"/></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$uv.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$uv.anchor",
            changeableType: "updateValue",
            written: `mean="$uv.anchor"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the anchor of an m in a graph, which a reader drags",
            doenetML: `<graph><m name="mm">x</m></graph>
<p name="p">A <selectRandomNumbers name="s" mean="$mm.anchor"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$mm.anchor",
            changeableType: "m",
            written: `mean="$mm.anchor"`,
        },
        {
            tag: "<selectFromSequence to> from a point in a graph an m placed there also holds, which a reader drags",
            doenetML: `<graph><point name="P">(3, 4)</point><m>$P</m></graph>
<p name="p">A <selectFromSequence name="s" to="$P.x"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$P.x",
            changeableType: "point",
            written: `to="$P.x"`,
        },
        {
            tag: "<selectFromSequence to> from a point shown in a graph by a reference, which a reader drags",
            doenetML: `<point name="P">(3, 4)</point>
<graph>$P</graph>
<p name="p">A <selectFromSequence name="s" to="$P.x"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$P.x",
            changeableType: "point",
            written: `to="$P.x"`,
        },
        {
            tag: "<selectFromSequence to> from a section's credit, which an answer in it decides",
            doenetML: `<section name="sec"><answer><mathInput/><award>1</award></answer></section>
<p name="p">A <selectFromSequence name="s" to="$sec.creditAchieved"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$sec.creditAchieved",
            changeableType: "answer",
            written: `to="$sec.creditAchieved"`,
        },
        {
            tag: "<selectFromSequence to> from a section's number, whether it includes its parent's from an input",
            doenetML: `<booleanInput name="b"/>
<section><subsection name="sec" includeParentNumber="$b"><mathInput/></subsection></section>
<p name="p">A <selectFromSequence name="s" to="$sec.sectionNumber"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$sec.sectionNumber",
            changeableType: "booleanInput",
            written: `to="$sec.sectionNumber"`,
        },
        {
            tag: "<selectRandomNumbers mean> from a section's number, after a section an input shows",
            doenetML: `<booleanInput name="b"/>
<div><conditionalContent condition="$b"><section/></conditionalContent></div>
<section name="sec"/>
<p name="p">A <selectRandomNumbers name="s" mean="$sec.sectionNumber"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$sec.sectionNumber",
            changeableType: "booleanInput",
            written: `mean="$sec.sectionNumber"`,
        },
        {
            tag: "<selectRandomNumbers mean> from a section's number, after sections an input counts",
            doenetML: `<mathInput name="n" prefill="2"/>
<repeatForSequence length="$n"><section/></repeatForSequence>
<section name="sec"/>
<p name="p">A <selectRandomNumbers name="s" mean="$sec.sectionNumber"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$sec.sectionNumber",
            changeableType: "mathInput",
            written: `mean="$sec.sectionNumber"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the number of a section that includes its parent's, after a section a case shows",
            doenetML: `<booleanInput name="b"/>
<conditionalContent><case condition="$b"><section/></case></conditionalContent>
<section><subsection name="sec" includeParentNumber/></section>
<p name="p">A <selectRandomNumbers name="s" mean="$sec.sectionNumber"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$sec.sectionNumber",
            changeableType: "booleanInput",
            written: `mean="$sec.sectionNumber"`,
        },
        {
            tag: "<selectRandomNumbers mean> from a fixed graph's axis, which an extend of it with its axes not fixed pans",
            doenetML: `<graph name="g" fixAxes xMax="7"/>
<graph extend="$g" fixAxes="false"/>
<p name="p">A <selectRandomNumbers name="s" mean="$g.xMax"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$g.xMax",
            changeableType: "graph",
            written: `mean="$g.xMax"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the axis of a graph with its axes fixed, extending a graph a reader pans",
            doenetML: `<graph name="g0" xMax="7"/>
<graph name="g" extend="$g0" fixAxes/>
<p name="p">A <selectRandomNumbers name="s" mean="$g.xMax"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$g.xMax",
            changeableType: "graph",
            written: `mean="$g.xMax"`,
        },
        {
            tag: "<selectFromSequence to> from a section's number, after a section an input shows: this error, not doenet-e0074",
            doenetML: `<booleanInput name="b"/>
<conditionalContent condition="$b"><section/></conditionalContent>
<section name="sec"/>
<p name="p">A <selectFromSequence name="s" to="$sec.sectionNumber"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$sec.sectionNumber",
            changeableType: "booleanInput",
            written: `to="$sec.sectionNumber"`,
        },
        {
            tag: "<selectRandomNumbers mean> from the aspect ratio of a graph with identical axis scales, which a reader pans or zooms",
            doenetML: `<graph name="g" identicalAxisScales/>
<p name="p">A <selectRandomNumbers name="s" mean="$g.aspectRatio"/> B</p>`,
            attribute: "mean",
            componentType: "selectRandomNumbers",
            reference: "$g.aspectRatio",
            changeableType: "graph",
            written: `mean="$g.aspectRatio"`,
        },
        {
            tag: "<selectFromSequence to> from a number an action writes to",
            doenetML: `<number name="k">3</number>
<updateValue target="$k" newValue="$k+1"/>
<p name="p">A <selectFromSequence name="s" to="$k"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$k",
            changeableType: "number",
            written: `to="$k"`,
        },
        {
            tag: "<selectPrimeNumbers numToSelect> from an answer",
            doenetML: `<answer name="ans"><mathInput/><award>1</award></answer>
<p name="p">A <selectPrimeNumbers name="s" numToSelect="$ans.creditAchieved"/> B</p>`,
            attribute: "numToSelect",
            componentType: "selectPrimeNumbers",
            reference: "$ans.creditAchieved",
            changeableType: "answer",
            written: `numToSelect="$ans.creditAchieved"`,
        },
        {
            tag: "a select reading a sampler, whose parameters are literals",
            doenetML: `<sampleRandomNumbers name="r" from="1" to="10" numSamples="1"/>
<p name="p">A <selectFromSequence name="s" to="$r"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$r",
            changeableType: "sampleRandomNumbers",
            kind: "sampler",
            written: `to="$r"`,
        },
        {
            tag: "a select reading a <number> made from a sampler",
            doenetML: `<samplePrimeNumbers name="r" to="20"/>
<number name="m">$r + 1</number>
<p name="p">A <select name="s" numToSelect="$m">a b c d e f g h i j k l m n o p q r s t u v w x y z</select> B</p>`,
            attribute: "numToSelect",
            componentType: "select",
            reference: "$m",
            changeableType: "samplePrimeNumbers",
            kind: "sampler",
            written: `numToSelect="$m"`,
        },
        {
            tag: "an <option>'s selectWeight, an error of the <select>",
            doenetML: `<mathInput name="w" prefill="2"/>
<p name="p">A <select name="s"><option selectWeight="$w">u</option><option>v</option></select> B</p>`,
            attribute: "selectWeight",
            componentType: "select",
            reference: "$w",
            changeableType: "mathInput",
            written: `selectWeight="$w"`,
        },
        {
            tag: "a repeat's valueName, when the sequence's from is an input",
            doenetML: `<mathInput name="n" prefill="2"/>
<p name="p"><repeatForSequence from="$n" to="4" valueName="v"><selectFromSequence to="$v"/></repeatForSequence></p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$v",
            changeableType: "mathInput",
            written: `to="$v"`,
        },
        {
            tag: "a repeat's valueName, when the repeat is for an input's value",
            doenetML: `<mathInput name="n" prefill="2"/>
<p name="p"><repeat for="$n" valueName="v"><selectFromSequence to="$v"/></repeat></p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$v",
            changeableType: "mathInput",
            written: `to="$v"`,
        },
        {
            tag: "an index that reads an input, in a list reference",
            doenetML: `<mathInput name="i" prefill="1"/>
<numberList name="l">3 4 5</numberList>
<p name="p">A <selectFromSequence name="s" to="$l[$i]"/> B</p>`,
            attribute: "to",
            componentType: "selectFromSequence",
            reference: "$l[$i]",
            changeableType: "mathInput",
            written: `to="$l[$i]"`,
        },
    ];

    for (const c of cases) {
        it(c.tag, { tags: principle("CHOICES-2.1") }, async () => {
            for (const requestedVariantIndex of [1, 2]) {
                const { errors } = await load(
                    c.doenetML,
                    requestedVariantIndex,
                );
                expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
                const [error] = errors;
                expect(error.args).eqls({
                    attribute: c.attribute,
                    componentType: c.componentType,
                    reference: c.reference,
                    changeableType: c.changeableType,
                    kind: c.kind ?? "reader",
                });
                // at the parameter, as written
                const start = error.position!.start.offset!;
                const end = error.position!.end.offset!;
                expect(c.doenetML.slice(start, end)).eq(c.written);
            }
        });
    }

    it(
        "the message for a sampler says it draws again, not that a reader changes it",
        { tags: principle("CHOICES-2.1") },
        async () => {
            // a sampler with literal parameters is an error too, though no
            // reader changes it
            const { errors } = await load(
                `<sampleRandomNumbers name="r" from="1" to="10"/><selectFromSequence to="$r"/>`,
            );
            expect(errors[0].message).eq(
                "`to` of `<selectFromSequence>` reads `$r`, which reaches a `<sampleRandomNumbers>`, a sampler, which draws again when what it reads changes or when it is resampled. What a random selection chooses from must come from what the author wrote: literals, other random selections (not samplers), content that can't change, and a repeat's `indexName`.",
            );
        },
    );

    it(
        "the message names the parameter, the reference and what can change",
        { tags: principle("CHOICES-2.1") },
        async () => {
            const { errors } = await load(
                `<mathInput name="n" prefill="2"/><select numToSelect="$n">u v w</select>`,
            );
            expect(errors[0].message).eq(
                "`numToSelect` of `<select>` reads `$n`, which reaches a `<mathInput>` that a reader can change. What a random selection chooses from must come from what the author wrote: literals, other random selections (not samplers), content that can't change, and a repeat's `indexName`.",
            );
        },
    );

    it(
        "the choice chooses nothing, and a reference to it shows the error too, reported once",
        { tags: principle("CHOICES-2.1") },
        async () => {
            const { errors, stateVariables, resolvePathToNodeIdx } = await load(
                `<mathInput name="n" prefill="2"/><p name="p">A <select name="s" numToSelect="$n">u v w</select> B</p><p name="q">$s</p>`,
            );
            expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
            const p = stateVariables[await resolvePathToNodeIdx("p")];
            expect(p.stateValues.text).not.toMatch(/[uvw]/);
            // the reference shows the error's blank, not a selection
            const q = stateVariables[await resolvePathToNodeIdx("q")];
            expect(q.stateValues.text).eq("＿");
        },
    );

    it(
        "a choice that extends or copies a choice in error is the same error, reported once",
        { tags: principle("CHOICES-2.1") },
        async () => {
            for (const tag of [
                "selectFromSequence",
                "selectPrimeNumbers",
                "selectRandomNumbers",
            ]) {
                const { errors, p } =
                    await load(`<mathInput name="n" prefill="20"/>
<p name="p">A <${tag} name="a" to="$n"/> <${tag} name="b" extend="$a"/> <${tag} name="c" copy="$b"/> B</p>`);
                expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
                // none of them chooses anything
                expect(p).not.toMatch(/\d/);
            }
        },
    );

    it(
        "a property after a list reads no entry's anchor, so is not a parameter a reader changes (LISTS-2.3)",
        { tags: principle("CHOICES-2.1") },
        async () => {
            // `$ml.anchor` was every entry's anchor, one of them the anchor of
            // a math a reader drags (`e0070`); a property after a list is the
            // list's own, so it names nothing (`w0200`). `$ml[1].anchor` is the
            // entry's (above).
            const doenetML = `<graph><math name="a">x</math></graph>
<mathList name="ml">$a y</mathList>
<p name="p">A <selectRandomNumbers name="s" mean="$ml.anchor"/> B</p>`;
            const { core } = await createTestCore({ doenetML });
            const { errors, warnings } = getDiagnosticsByType(core);
            // after a list, `w0200` is an error
            expect(errors.map((w) => w.code)).eqls(["doenet-w0200"]);
            // (a uniform selection, the default, doesn't read `mean`: `w0217`)
            expect(
                besideTypedListTagDeprecations(warnings, doenetML).map(
                    (w) => w.code,
                ),
            ).eqls(["doenet-w0217"]);
        },
    );

    it(
        "a property of a choice in error reports nothing more",
        { tags: principle("DIAGNOSTICS-2.4", "DIAGNOSTICS-2.5") },
        async () => {
            // the `_error` in the choice's place has no `value`, but its error
            // is reported already, at the parameter (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5). (After a
            // select that picks several, only its own properties are read:
            // `$s.value` names nothing whether or not it is in error, LISTS-2.3.)
            for (const doenetML of [
                `<mathInput name="n" prefill="2"/>
<p name="p">A <select name="s" numToSelect="$n">u v w</select> B</p>
<p name="q">$s.numItems</p>`,
                // written as a tag too
                `<mathInput name="n" prefill="2"/>
<p name="p">A <selectFromSequence name="s" to="$n"/> B</p>
<p name="q">$s.value <number extend="$s.value"/> <number extend="$s"/></p>`,
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const { errors, warnings } = getDiagnosticsByType(core);
                expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
                expect(warnings).eqls([]);
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const q = stateVariables[await resolvePathToNodeIdx("q")];
                expect(q.stateValues.text).not.toMatch(/[uvw\d]/);
            }
        },
    );

    it(
        "a selectFromSequence extending a sampler or another kind of choice is an error, and the document loads",
        { tags: principle("REFERENCES-2.2") },
        async () => {
            for (const source of [
                `<selectRandomNumbers name="r"/>`,
                `<sampleRandomNumbers name="r"/>`,
                `<samplePrimeNumbers name="r"/>`,
                `<selectPrimeNumbers name="r"/>`,
            ]) {
                const { errors, p } = await load(
                    `<p name="p">${source} <selectFromSequence name="t" extend="$r"/> B</p>`,
                );
                // an extend of another type (REFERENCES-2.2)
                expect(errors.map((e) => e.code)).eqls(["doenet-e0071"]);
                // the source is shown, and the rest of the document
                expect(p).toMatch(/^\d.* B$/);
            }
        },
    );

    it("an extend already in error is that error, not this one", async () => {
        // extending a choice and changing what it chooses from is an extend
        // error (`extendErrorsAtLoad`), reported alone
        const { errors } = await load(`<mathInput name="n" prefill="1"/>
<selectFromSequence name="a" to="5"/>
<p name="p"><selectFromSequence name="b" extend="$a" to="$n"/></p>`);
        expect(errors.map((e) => e.code)).eqls(["doenet-e0056"]);
    });

    it(
        "a choice in a case that isn't shown is reported at load",
        { tags: principle("CHOICES-2.1") },
        async () => {
            const { errors } = await load(`<mathInput name="n" prefill="2"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <select name="s" numToSelect="$n">u v w</select>
</conditionalContent>`);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
        },
    );

    it(
        "a choice in an option not picked is reported at load",
        { tags: principle("CHOICES-2.1") },
        async () => {
            for (const requestedVariantIndex of [1, 2, 3, 4]) {
                const { errors } = await load(
                    `<mathInput name="n" prefill="2"/>
<select>
  <option>a</option>
  <option><selectFromSequence to="$n"/></option>
</select>`,
                    requestedVariantIndex,
                );
                expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
            }
        },
    );

    it(
        "an error once, with the other errors of the document, after the input changes",
        { tags: principle("CHOICES-2.1") },
        async () => {
            const { core, errors, resolvePathToNodeIdx } = await load(
                `<mathInput name="n" prefill="2"/><p name="p"><select name="s" numToSelect="$n">u v w</select></p>`,
            );
            expect(errors.map((e) => e.code)).eqls(["doenet-e0070"]);
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            expect(getDiagnosticsByType(core).errors.map((e) => e.code)).eqls([
                "doenet-e0070",
            ]);
        },
    );
});

/**
 * What CHOICES-2.1 allows a parameter to read: literals, content that can't
 * change, other random choices, a repeat's `indexName` (whatever decides the
 * count), and its `valueName` when what it iterates over is allowed.
 */
describe(
    "What a choice's parameter may read @group4",
    { tags: principle("CHOICES-2.1") },
    () => {
        const allowed: { tag: string; doenetML: string }[] = [
            {
                tag: "another random choice",
                doenetML: `<selectFromSequence name="a" from="3" to="5"/>
<selectFromSequence name="s" to="10" numToSelect="$a" exclude="$a"/>`,
            },
            {
                tag: "an input, in a sampler, which draws again when it changes",
                doenetML: `<mathInput name="n" prefill="4"/>
<mathInput name="m" prefill="2"/>
<sampleRandomNumbers name="s" numSamples="$n" mean="$m" type="gaussian"/>
<samplePrimeNumbers numSamples="$n" to="$n + 10"/>
<sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="$n"/>`,
            },
            {
                tag: "another random choice, in a sampler of several numbers",
                doenetML: `<selectFromSequence name="a" from="3" to="5"/>
<sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="$a"/>`,
            },
            {
                tag: "a <number> written as a literal",
                doenetML: `<number name="m">3</number>
<select name="s" numToSelect="$m">u v w</select>`,
            },
            {
                tag: "a <number> made of another choice",
                doenetML: `<selectFromSequence name="a" to="3"/>
<number name="m">$a + 2</number>
<selectFromSequence name="s" to="$m"/>`,
            },
            {
                tag: "a repeat's indexName, with the count from an input",
                doenetML: `<mathInput name="n" prefill="3"/>
<repeatForSequence to="$n" indexName="i"><selectFromSequence to="$i"/></repeatForSequence>`,
            },
            {
                tag: "a repeat's valueName, with the count from an input",
                doenetML: `<mathInput name="n" prefill="3"/>
<repeatForSequence from="2" to="$n" valueName="v"><selectFromSequence to="$v"/></repeatForSequence>`,
            },
            {
                tag: "a repeat's valueName, with whether the repeat is hidden from an input",
                doenetML: `<booleanInput name="b"/>
<repeat for="2 3" valueName="v" hide="$b"><selectFromSequence to="$v"/></repeat>
<repeatForSequence from="2" to="3" valueName="w" hide="$b"><selectFromSequence to="$w"/></repeatForSequence>`,
            },
            {
                tag: "a repeat's valueName, of a literal list",
                doenetML: `<repeat for="2 3 4" valueName="v"><selectFromSequence to="$v"/></repeat>`,
            },
            {
                tag: "a repeat's valueName, of another choice",
                doenetML: `<selectFromSequence name="a" from="2" to="9" numToSelect="2"/>
<repeat for="$a" valueName="v"><selectFromSequence to="$v"/></repeat>`,
            },
            {
                tag: "a number an input's prefill reads, which the input doesn't write to",
                doenetML: `<number name="k">3</number>
<mathInput prefill="$k"/>
<selectFromSequence name="s" to="$k"/>`,
            },
            {
                tag: "a point outside a graph, which a reader can't drag",
                doenetML: `<number name="a">3</number>
<point>($a, 2)</point>
<selectFromSequence name="s" to="$a"/>`,
            },
            {
                tag: "a number a fixed point in a graph reads",
                doenetML: `<number name="a">3</number>
<graph><point fixed>($a, 2)</point></graph>
<selectFromSequence name="s" to="$a"/>`,
            },
            {
                tag: "whether a number is hidden, from an input",
                doenetML: `<booleanInput name="b"/>
<number name="m" hide="$b">3</number>
<selectFromSequence name="s" to="$m"/>`,
            },
            {
                tag: "an option's selectForVariants, which drops a reference",
                doenetML: `<textInput name="t" prefill="a"/>
<select name="s"><option selectForVariants="$t">u</option><option>w</option></select>`,
            },
            {
                tag: "a label from an input, on a number",
                doenetML: `<textInput name="t"/>
<number name="m"><label>$t</label>3</number>
<selectFromSequence name="s" to="$m"/>`,
            },
            {
                tag: "a sort an input decides, which orders what was chosen",
                doenetML: `<booleanInput name="b"/>
<selectFromSequence name="s" to="10" numToSelect="3" sort="$b"/>`,
            },
            {
                tag: "a section's number, with an input in the section",
                doenetML: `<section name="sec"><mathInput/></section>
<section name="sec2"><mathInput/></section>
<p><selectRandomNumbers name="s" mean="$sec2.sectionNumber"/></p>`,
            },
            {
                tag: "a section's number, with what shows sections or decides how its title looks from an input elsewhere",
                doenetML: `<booleanInput name="b"/>
<section name="sec" includeAutoNumber="$b"><mathInput/></section>
<group><section><mathInput/></section></group>
<conditionalContent condition="$b"><p>no section</p></conditionalContent>
<blockQuote><conditionalContent condition="$b"><section/></conditionalContent></blockQuote>
<section name="sec2"/>
<conditionalContent condition="$b"><section/></conditionalContent>
<p><selectRandomNumbers name="s" mean="$sec.sectionNumber" standardDeviation="$sec2.sectionNumber"/></p>`,
            },
            {
                tag: "a graph's axis, with the axes fixed on what it extends",
                doenetML: `<graph name="g0" fixAxes xMax="7"><point/></graph>
<graph name="g" extend="$g0"/>
<selectRandomNumbers name="s" mean="$g.xMax" standardDeviation="$g0.xMax"/>`,
            },
            {
                tag: "a number placed in a graph, which a reader drags only to place it",
                doenetML: `<graph><number name="n">3</number></graph>
<selectFromSequence name="s" to="$n"/>`,
            },
            {
                tag: "the anchor of what a number placed in a graph extends, when the number writes its own anchor",
                doenetML: `<number name="n0" anchor="(5, 0)">3</number>
<graph><number extend="$n0" anchor="(1, 1)"/></graph>
<selectRandomNumbers name="s" mean="$n0.anchor"/>`,
            },
            {
                tag: "the anchor of an extend of a number placed in a graph, when the extend writes its own anchor",
                doenetML: `<graph><number name="n">3</number></graph>
<number name="n3" extend="$n" anchor="(1, 1)"/>
<selectRandomNumbers name="s" mean="$n3.anchor"/>`,
            },
            {
                tag: "a number a math placed in a graph reads",
                doenetML: `<number name="a">3</number>
<graph><math>$a</math><text>$a</text></graph>
<selectFromSequence name="s" to="$a"/>`,
            },
            {
                tag: "a boolean a math placed in a graph reads, and a number in a text placed there",
                doenetML: `<boolean name="b">true</boolean>
<graph><math>$b</math><text>x is <number name="inner" anchor="(5,0)">3</number></text></graph>
<selectRandomNumbers name="s" mean="$b"/>
<selectRandomNumbers name="s2" mean="$inner.anchor"/>`,
            },
            {
                tag: "the anchor of what a math in a graph extends a property of, and of an entry of a list one extends, which have their own anchors",
                doenetML: `<math name="a" anchor="(5, 0)">x</math><mathList name="ml">x y</mathList>
<graph><math extend="$a.value"/><math extend="$ml[1]"/></graph>
<selectRandomNumbers name="s" mean="$a.anchor" standardDeviation="$ml[1].anchor"/>`,
            },
            {
                tag: "a graph's axis, with the axes fixed",
                doenetML: `<graph name="g" fixAxes xMax="7"><point/></graph>
<graph name="h" fixed yMin="-3"><point/></graph>
<selectRandomNumbers name="s" mean="$g.xMax" standardDeviation="$h.yMin"/>`,
            },
            {
                tag: "a graph's axis, with the graph in a fixed group",
                doenetML: `<group fixed><graph name="h"><point/></graph></group>
<selectRandomNumbers name="s" mean="$h.xMax"/>`,
            },
            {
                tag: "a number and a point an m and an md placed in a graph hold",
                doenetML: `<number name="q">3</number><point name="P">(3, 4)</point>
<graph><m>$P</m><md><mrow>$q</mrow></md></graph>
<selectRandomNumbers name="s" mean="$q" standardDeviation="$P.x"/>`,
            },
            {
                tag: "a number the label of an input or a button in a graph reads, or a button's new value",
                doenetML: `<number name="k">2</number><number name="q">3</number>
<graph><mathInput><label><number>$k</number></label></mathInput>
<callAction target="$q" actionName="reset"><label><number>$k</number></label></callAction>
<updateValue target="$q" newValue="$k"/></graph>
<selectFromSequence name="s" to="$k"/>`,
            },
            {
                tag: "the anchor of a math a list in a text placed in a graph references, which is drawn in the text",
                doenetML: `<math name="a" anchor="(5, 0)">x</math>
<graph><text><mathList>$a y</mathList></text></graph>
<selectRandomNumbers name="s" mean="$a.anchor"/>`,
            },
            {
                tag: "a text, a label and an image placed in a graph, which a reader drags only to place them",
                doenetML: `<graph><text name="t">3</text><label name="l">4</label><image name="i" width="3"/></graph>
<selectRandomNumbers name="s" mean="$t" standardDeviation="$l" from="$i.width"/>`,
            },
            {
                tag: "a number placed in a graph in each iteration of a repeat, read there",
                doenetML: `<repeat for="1 2"><graph><number name="n">3</number></graph>
<selectFromSequence name="s" to="$n"/></repeat>`,
            },
            {
                tag: "a graph's property other than its axes, with a point a reader drags in it",
                doenetML: `<graph name="g"><point/></graph>
<selectRandomNumbers name="s" mean="$g.aspectRatio"/>`,
            },
            {
                tag: "an input inside an option, which is what is chosen",
                doenetML: `<select name="s"><option><mathInput/></option><option>x</option></select>`,
            },
        ];

        for (const { tag, doenetML } of allowed) {
            it(tag, async () => {
                const { errors } = await load(doenetML);
                expect(errors).eqls([]);
            });
        }

        it(
            "a section's number, or a fixed graph's axis, is allowed, though not in a form a parameter that decides whether a selection can be made can take",
            { tags: principle("CHOICES-2.6") },
            async () => {
                // CHOICES-2.1 allows them; CHOICES-2.6 doesn't analyse them (`doenet-e0074`)
                for (const doenetML of [
                    `<section name="sec"><mathInput/></section>
<selectFromSequence name="s" to="$sec.sectionNumber"/>`,
                    `<graph name="g" fixAxes xMax="7"/>
<selectFromSequence name="s" to="$g.xMax"/>`,
                ]) {
                    const { errors } = await load(doenetML);
                    expect(errors.map((e) => e.code)).eqls(["doenet-e0074"]);
                }
            },
        );
    },
);

/**
 * A choice made later is the one its position gives (CHOICES-2.3): iteration
 * *k*'s choice depends only on the variant and *k*, not on when or in what
 * order the iterations were made, nor on a reload.
 */
describe(
    "An iteration's choice is the one its position gives @group4",
    { tags: principle("CHOICES-2.3") },
    () => {
        const templates: { tag: string; doenetML: string }[] = [
            {
                tag: "<repeatForSequence>",
                doenetML: `<mathInput name="n" prefill="1"/>
<repeatForSequence name="r" to="$n" indexName="i">
  <selectFromSequence name="s" to="1000000" numToSelect="2"/>
</repeatForSequence>`,
            },
            {
                tag: "<repeatForSequence>, the choice reading the valueName",
                doenetML: `<mathInput name="n" prefill="1"/>
<repeatForSequence name="r" from="3" length="$n" valueName="v">
  <selectFromSequence name="s" to="$v" numToSelect="2"/>
</repeatForSequence>`,
            },
            {
                // the selected-distribution tests that changed a parameter by an
                // input are now e0070 tests; this is where a `<selectRandomNumbers>`
                // still sees a parameter change, as its iteration is withheld
                tag: "<repeatForSequence>, a <selectRandomNumbers> reading the valueName",
                doenetML: `<mathInput name="n" prefill="1"/>
<repeatForSequence name="r" from="3" length="$n" valueName="v">
  <selectRandomNumbers name="s" from="0" to="$v" numToSelect="2"/>
</repeatForSequence>`,
            },
            {
                tag: "<repeatForSequence>, the choice in a <group>, reading the index",
                doenetML: `<mathInput name="n" prefill="1"/>
<repeatForSequence name="r" to="$n" indexName="i">
  <group><selectFromSequence name="t" from="$i" to="$i+1000000"/><select name="s" numToSelect="3">a b c d e f g h</select></group>
</repeatForSequence>`,
            },
            {
                tag: "a sampler whose seed the variant decides",
                doenetML: `<mathInput name="n" prefill="1"/>
<repeatForSequence name="r" to="$n" valueName="v">
  <sampleRandomNumbers name="s" from="0" to="1" numSamples="2" variantDeterminesSeed/>
</repeatForSequence>`,
            },
        ];

        /**
         * The values chosen in iteration `k` of the repeat `r`: of its `s`, and
         * of its `t`, if it has one.
         */
        async function iterationValues(
            core: any,
            resolvePathToNodeIdx: any,
            k: number,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const values = [];
            for (const name of ["s", "t"]) {
                const idx = await resolvePathToNodeIdx(`r[${k}].${name}`).catch(
                    () => undefined,
                );
                const stateValues = stateVariables[idx]?.stateValues;
                if (stateValues) {
                    values.push(
                        stateValues.selectedValues ??
                            stateValues.sampledValues ??
                            stateValues.selectedIndices,
                    );
                }
            }
            return values;
        }

        async function setCount(
            core: any,
            resolvePathToNodeIdx: any,
            n: number,
        ) {
            await updateMathInputValue({
                latex: String(n),
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
        }

        for (const { tag, doenetML } of templates) {
            it(tag, { tags: ["internal"] }, async () => {
                for (const requestedVariantIndex of [1, 2]) {
                    // 1 → 5
                    const direct = await createTestCore({
                        doenetML,
                        requestedVariantIndex,
                    });
                    await setCount(direct.core, direct.resolvePathToNodeIdx, 5);
                    const valuesDirect: any[] = [];
                    for (let k = 1; k <= 5; k++) {
                        valuesDirect.push(
                            await iterationValues(
                                direct.core,
                                direct.resolvePathToNodeIdx,
                                k,
                            ),
                        );
                    }
                    // the iterations differ from each other
                    expect(
                        new Set(valuesDirect.map((v) => JSON.stringify(v)))
                            .size,
                    ).eq(5);

                    // 1 → 3 → 5
                    const stepped = await createTestCore({
                        doenetML,
                        requestedVariantIndex,
                    });
                    await setCount(
                        stepped.core,
                        stepped.resolvePathToNodeIdx,
                        3,
                    );
                    await setCount(
                        stepped.core,
                        stepped.resolvePathToNodeIdx,
                        5,
                    );
                    for (let k = 1; k <= 5; k++) {
                        expect(
                            await iterationValues(
                                stepped.core,
                                stepped.resolvePathToNodeIdx,
                                k,
                            ),
                        ).eqls(valuesDirect[k - 1]);
                    }

                    // 1 → 5 → 2 → 5: shrinking and growing brings them back
                    await setCount(
                        stepped.core,
                        stepped.resolvePathToNodeIdx,
                        2,
                    );
                    await setCount(
                        stepped.core,
                        stepped.resolvePathToNodeIdx,
                        5,
                    );
                    for (let k = 1; k <= 5; k++) {
                        expect(
                            await iterationValues(
                                stepped.core,
                                stepped.resolvePathToNodeIdx,
                                k,
                            ),
                        ).eqls(valuesDirect[k - 1]);
                    }

                    // 1 → 2, reloaded, then → 5
                    const before = await createTestCore({
                        doenetML,
                        requestedVariantIndex,
                    });
                    await setCount(before.core, before.resolvePathToNodeIdx, 2);
                    await before.core.saveImmediately();
                    const stateVariables =
                        await before.core.returnAllStateVariables(false, true);
                    const generatedVariantInfo = JSON.parse(
                        JSON.stringify(
                            stateVariables[
                                await before.resolvePathToNodeIdx("_document1")
                            ].stateValues.generatedVariantInfo,
                        ),
                    );
                    const reloaded = await createTestCore({
                        doenetML,
                        requestedVariant: generatedVariantInfo,
                        initialState: before.scoreState.state,
                    });
                    await setCount(
                        reloaded.core,
                        reloaded.resolvePathToNodeIdx,
                        5,
                    );
                    for (let k = 1; k <= 5; k++) {
                        expect(
                            await iterationValues(
                                reloaded.core,
                                reloaded.resolvePathToNodeIdx,
                                k,
                            ),
                        ).eqls(valuesDirect[k - 1]);
                    }
                }
            });
        }
    },
);
