/**
 * What a host receives of a submission: each document is run on both cores,
 * and the `submitted` events, the score reported and a second submission
 * after the state is loaded again are the same (`componentIdx` and the
 * component's names aside). A host keeps these responses as they are sent, so
 * the cells core's must be the JavaScript core's exactly.
 */
import { beforeAll, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { stepActions } from "../../doenetml-worker-javascript/src/test/principles/runCase";
vi.hoisted(() => {
    (globalThis as any).addEventListener ??= () => {};
});
vi.stubGlobal("postMessage", vi.fn());
vi.stubGlobal("__DOENET_STANDALONE_VERSION__", "0.0.0-test");
const { CellsCoreWorker } = await import("../src/cells/worker");
const { CoreWorker } = await import("../src/CoreWorker");
const r = (p: string) =>
    fs.readFileSync(path.resolve(import.meta.dirname, "../..", p));
beforeAll(async () => {
    await initCellsCore(r("cells-core/pkg-test/cells_wasm_bg.wasm"));
    vi.stubGlobal(
        "__doenetWorkerWasmUrl",
        "data:application/wasm;base64," +
            r(
                "doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
            ).toString("base64"),
    );
});
const FLAGS = {
    showCorrectness: true,
    readOnly: false,
    solutionDisplayMode: "button",
    showFeedback: true,
    showHints: true,
    allowLoadState: true,
    allowSaveState: true,
    saveRendererState: false,
    allowSaveEvents: true,
    messageParent: false,
    autoSubmit: false,
};
const act = (t: string, actionName: string, args: any, n = 0) => ({
    t,
    n,
    actionName,
    args,
});
const st = (t: string, step: any, n = 0) => ({ t, n, step });
const sub = (t: string, n = 0) => act(t, "submitAnswer", {}, n);
const M3 = `<match><premise>one</premise><response>uno</response></match><match><premise>two</premise><response>dos</response></match><match><premise>three</premise><response>tres</response></match>`;
const m = (p: number, q: number, t = "matching") =>
    act(t, "setMatch", { premiseSlot: p, responseSlot: q });
const DOCS: Record<string, [string, any[]]> = {
    math: [
        `<answer>x+1</answer>`,
        [st("mathInput", { do: "typeMath", value: "2x" }), sub("answer")],
    ],
    mathRight: [
        `<answer>x+1</answer>`,
        [st("mathInput", { do: "typeMath", value: "1+x" }), sub("answer")],
    ],
    mathBlank: [`<answer>x+1</answer>`, [sub("answer")]],
    text: [
        `<answer type="text">hello</answer>`,
        [st("textInput", { do: "typeText", value: "good bye" }), sub("answer")],
    ],
    boolean: [
        `<answer type="boolean">true</answer>`,
        [st("booleanInput", { do: "setBoolean", value: true }), sub("answer")],
    ],
    choice: [
        `<answer><choice>cat</choice><choice credit="1">dog</choice><choice credit="0.5">fox</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [3],
            }),
            sub("answer"),
        ],
    ],
    choiceMany: [
        `<answer selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>fox</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2, 3],
            }),
            sub("answer"),
        ],
    ],
    mathList: [
        `<answer><mathInput list name="i"/><award><when>$i = <mathList>3 5 7</mathList></when></award></answer>`,
        [
            st("mathInput|_mathListInput", {
                do: "typeMath",
                value: "5, 3, 8",
            }),
            sub("answer"),
        ],
    ],
    twoInputs: [
        `<answer><mathInput name="a"/><mathInput name="b"/><award credit="0.5"><when>$a=3</when></award><award><when>$a=2 and $b=4</when></award></answer>`,
        [
            st("mathInput", { do: "typeMath", value: "3" }),
            st("mathInput", { do: "typeMath", value: "y^2" }, 1),
            sub("answer"),
        ],
    ],
    mixed: [
        `<answer><mathInput name="a"/><textInput name="b"/><booleanInput name="c"/><award><when>$a=3 and $b=q and $c</when></award></answer>`,
        [
            st("mathInput", { do: "typeMath", value: "3" }),
            st("textInput", { do: "typeText", value: "q r" }),
            st("booleanInput", { do: "setBoolean", value: true }),
            sub("answer"),
        ],
    ],
    boolChoice: [
        `<answer><booleanInput name="b"/><choiceInput name="c"><choice>cat</choice><choice>dog</choice><choice>fox</choice></choiceInput><award><when>$b</when></award></answer>`,
        [
            st("booleanInput", { do: "setBoolean", value: true }),
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [3],
            }),
            sub("answer"),
        ],
    ],
    listLater: [
        `<answer><mathInput name="a"/><mathInput list name="i"/><award><when>$a=1</when></award></answer>`,
        [
            st("mathInput", { do: "typeMath", value: "1" }),
            st(
                "mathInput|_mathListInput",
                { do: "typeMath", value: "5, 3" },
                1,
            ),
            sub("answer"),
        ],
    ],
    numberType: [
        `<answer type="number">5</answer>`,
        [st("mathInput", { do: "typeMath", value: "2+3" }), sub("answer")],
    ],
    choiceInput: [
        `<answer><choiceInput name="c"><choice>cat</choice><choice credit="1">dog</choice><choice credit="1">fox</choice></choiceInput></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [3],
            }),
            sub("answer"),
        ],
    ],
    choiceInputMany: [
        `<answer><choiceInput name="c" selectMultiple><choice>cat</choice><choice credit="1">dog</choice><choice credit="1">fox</choice></choiceInput></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2, 3],
            }),
            sub("answer"),
        ],
    ],
    choiceMath: [
        `<answer><choice><math>x^2</math></choice><choice credit="1">$$f(x)</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceNone: [
        `<answer><choice>cat</choice><choice credit="1">dog</choice></answer>`,
        [sub("answer")],
    ],
    choiceNoneMany: [
        `<answer selectMultiple><choice>cat</choice><choice credit="1">dog</choice></answer>`,
        [sub("answer")],
    ],
    choiceInputNoneMany: [
        `<answer><choiceInput selectMultiple><choice>cat</choice><choice credit="1">dog</choice></choiceInput></answer>`,
        [sub("answer")],
    ],
    choiceMathAll: [
        `<answer><choice><math>x^2</math></choice><choice credit="1"><math>2y</math></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceMathNone: [
        `<answer><choice><math>x^2</math></choice><choice credit="1"><math>2y</math></choice></answer>`,
        [sub("answer")],
    ],
    choiceMathAllMany: [
        `<answer selectMultiple><choice><math>x^2</math></choice><choice credit="1"><math>2y</math></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2, 1],
            }),
            sub("answer"),
        ],
    ],
    choiceInputMathAll: [
        `<answer><choiceInput name="c"><choice><math>x^2</math></choice><choice credit="1"><math>2y</math></choice></choiceInput></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceInputMathAllMany: [
        `<answer><choiceInput name="c" selectMultiple><choice><math>x^2</math></choice><choice credit="1"><math>2y</math></choice></choiceInput></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2, 1],
            }),
            sub("answer"),
        ],
    ],
    choiceNumber: [
        `<answer><choice><number>1/2</number></choice><choice credit="1"><number>3</number></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceMathText: [
        `<answer><choice>a <m>\\frac{x}{2}</m> b</choice><choice credit="1"><m>x^2</m></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2],
            }),
            sub("answer"),
        ],
    ],
    choiceSpace: [
        `<answer><choice>  a   b
 c </choice><choice credit="1"> <math>x</math> </choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2],
            }),
            sub("answer"),
        ],
    ],
    manyBeside: [
        `<answer><mathInput name="a"/><choiceInput name="c" selectMultiple><choice>cat, dog</choice><choice>dog</choice><choice>fox</choice></choiceInput><award><when>$a=3</when></award></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [3, 1],
            }),
            sub("answer"),
        ],
    ],
    noneBeside: [
        `<answer><mathInput name="a"/><choiceInput name="c" selectMultiple><choice>cat</choice><choice>dog</choice></choiceInput><choiceInput name="d"><choice>cat</choice><choice>dog</choice></choiceInput><textInput name="t"/><booleanInput name="b"/><award><when>$a=3</when></award></answer>`,
        [sub("answer")],
    ],
    listOne: [
        `<answer><mathInput list name="i"/><award><when>$i = <mathList>3 5</mathList></when></award></answer>`,
        [
            st("mathInput|_mathListInput", { do: "typeMath", value: "7" }),
            sub("answer"),
        ],
    ],
    listNone: [
        `<answer><mathInput list name="i"/><award><when>$i = <mathList>3 5</mathList></when></award></answer>`,
        [sub("answer")],
    ],
    listGap: [
        `<answer><mathInput list name="i"/><award><when>$i = <mathList>3 5</mathList></when></award></answer>`,
        [
            st("mathInput|_mathListInput", {
                do: "typeMath",
                value: "x, (1,2), y^2",
            }),
            sub("answer"),
        ],
    ],
    listContent: [
        `<answer><mathList>3 5</mathList></answer>`,
        [
            st("mathInput|_mathListInput", { do: "typeMath", value: "3, 5" }),
            sub("answer"),
        ],
    ],
    commaTyped: [
        `<answer>x</answer>`,
        [st("mathInput", { do: "typeMath", value: "1, 2" }), sub("answer")],
    ],
    forAnswer: [
        `<mathInput name="m" forAnswer="$a"/><answer name="a">x</answer>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    values: [
        `<number name="n">3.5</number><math name="m">x+1</math><text name="t">hi there</text><boolean name="b">true</boolean><graph><point name="P">(1,2)</point><line name="l" through="(0,0) (1,1)"/><circle name="c"/><vector name="v" head="(3,4)"/></graph><answer><award><when>true</when></award><considerAsResponses>$n $m $t $b $P $P.x</considerAsResponses></answer>`,
        [sub("answer")],
    ],
    valuesNumber: [
        `<number name="n">3.5</number><answer><award><when>$n=2</when></award></answer>`,
        [sub("answer")],
    ],
    valuesMath: [
        `<math name="m">x+1</math><answer><award><when>$m=2</when></award></answer>`,
        [sub("answer")],
    ],
    valuesText: [
        `<text name="t">hi</text><answer><award><when>$t=ho</when></award></answer>`,
        [sub("answer")],
    ],
    valuesBoolean: [
        `<boolean name="b">false</boolean><answer><award><when>$b</when></award></answer>`,
        [sub("answer")],
    ],
    valuesCoord: [
        `<graph><point name="P">(1,2)</point></graph><answer><award><when>$P.x=1</when></award></answer>`,
        [sub("answer")],
    ],
    valuesCoords: [
        `<graph><point name="P">(1,2)</point></graph><answer><award><when>$P.coords=(1,2)</when></award></answer>`,
        [sub("answer")],
    ],
    valuesVector: [
        `<graph><vector name="v" head="(3,4)"/></graph><answer><award><when>$v=(3,4)</when></award></answer>`,
        [sub("answer")],
    ],
    valuesLine: [
        `<graph><line name="l" through="(0,0) (1,1)"/></graph><answer><award><when>$l=(y=x)</when></award></answer>`,
        [sub("answer")],
    ],
    valuesFunction: [
        `<function name="f">x^2</function><answer><award><when>$f=x^2</when></award></answer>`,
        [sub("answer")],
    ],
    valuesSlider: [
        `<slider name="s" from="0" to="10" initialValue="4"/><answer><award><when>$s=4</when></award></answer>`,
        [sub("answer")],
    ],
    valuesNumberList: [
        `<numberList name="s">1 2 3</numberList><answer><award><when>$s=<numberList>1 2</numberList></when></award></answer>`,
        [sub("answer")],
    ],
    valuesMathList: [
        `<mathList name="s">x y</mathList><answer><award><when>$s=<mathList>1 2</mathList></when></award></answer>`,
        [sub("answer")],
    ],
    valuesVertices: [
        `<graph><polygon name="p" vertices="(1,2) (3,4) (5,6)"/></graph><answer><award><when>true</when></award><considerAsResponses>$p.vertices</considerAsResponses></answer>`,
        [sub("answer")],
    ],
    valuesMatrix: [
        `<matrix name="M"><row>1 2</row></matrix><answer><award><when>$M=<matrix><row>1 2</row></matrix></when></award></answer>`,
        [sub("answer")],
    ],
    valuesNotMath: [
        `<answer><award><when>$t.numWords=3 and $p.area=2 and $c.radius=1 and $c.center=(0,0) and $l.slope=1</when></award></answer><text name="t">a b c</text><graph><polygon name="p" vertices="(0,0) (2,0) (0,2)"/><circle name="c"/><line name="l" through="(0,0) (1,1)"/></graph>`,
        [sub("answer")],
    ],
    valuesInterval: [
        `<interval name="i">(1,2)</interval><subsetOfReals name="r">(1,2)</subsetOfReals><answer><award><when>true</when></award><considerAsResponses>$i $r</considerAsResponses></answer>`,
        [sub("answer")],
    ],
    valuesFunctionConsidered: [
        `<function name="f">x^2</function><answer><award><when>true</when></award><considerAsResponses>$f</considerAsResponses></answer>`,
        [sub("answer")],
    ],
    valuesEntry: [
        `<numberList name="s">4 5 6</numberList><math name="m">(a,b)</math><answer><award><when>$s[2]=5 and $m.x1=a and $m=(a,b)</when></award></answer>`,
        [sub("answer")],
    ],
    valuesInSection: [
        `<section name="sec"><math name="m">y</math></section><answer><award><when>$sec.m=y</when></award></answer>`,
        [sub("answer")],
    ],
    valuesTwice: [
        `<math name="m">y</math><answer><award><when>$m=y</when></award><award credit="0.5"><when>$m=z</when></award></answer>`,
        [sub("answer")],
    ],
    valuesRepeat: [
        `<repeat name="r" for="7 8" valueName="v"><math name="m">$v x</math></repeat><answer><award><when>$r[2].m=8x</when></award></answer>`,
        [sub("answer")],
    ],
    valuesExtended: [
        `<math name="m">y</math><math name="k" extend="$m"/><number name="n" copy="$q"/><number name="q">3</number><answer><award><when>$k=y and $n=3</when></award></answer>`,
        [sub("answer")],
    ],
    markedSum: [
        `<math name="m">y</math><answer><award><when><math isResponse>$m+1</math>=y+1</when></award></answer>`,
        [sub("answer")],
    ],
    markedNamed: [
        `<math name="m">y</math><answer><award><when><math isResponse name="k" extend="$m"/>=y</when></award></answer>`,
        [sub("answer")],
    ],
    markedList: [
        `<mathInput name="a" prefill="3"/><mathInput name="b" prefill="4"/><answer><award><when><list type="math" isResponse>$a $b</list>=<list type="math">3 4</list></when></award></answer>`,
        [sub("answer")],
    ],
    markedTexts: [
        `<textInput name="a" prefill="p"/><textInput name="b" prefill="q"/><answer><award><when><list type="text" isResponse>$a $b</list>=<list type="text">p q</list></when></award></answer>`,
        [sub("answer")],
    ],
    consideredInput: [
        `<answer><mathInput name="a"/><award><when>$a=x</when></award><considerAsResponses>$n $a</considerAsResponses></answer><number name="n">3</number>`,
        [sub("answer")],
    ],
    consideredElements: [
        `<answer><mathInput name="a"/><award><when>$a=x</when></award><considerAsResponses><math>x+1</math><text>hi</text><point>(1,2)</point></considerAsResponses></answer>`,
        [sub("answer")],
    ],
    valuesNumberListLate: [
        `<numberInput name="q" prefill="2"/><numberList name="s">1 $q</numberList><answer><award><when>$s=<numberList>1 2</numberList></when></award></answer>`,
        [sub("answer")],
    ],
    valuesTextLate: [
        `<textInput name="q" prefill="ho"/><answer><award><when>$q=ho</when></award></answer>`,
        [
            sub("answer"),
            st("textInput", { do: "typeText", value: "hi" }),
            sub("answer"),
        ],
    ],
    valuesListLate: [
        `<mathInput name="q" prefill="2"/><mathList name="s">1 $q</mathList><answer><award><when>$s=<mathList>1 2</mathList></when></award></answer>`,
        [
            sub("answer"),
            st("mathInput", { do: "typeMath", value: "9" }),
            sub("answer"),
        ],
    ],
    valuesLineLate: [
        `<mathInput name="q" prefill="1"/><graph><line name="l">y=$q x</line></graph><answer><award><when>$l=(y=x)</when></award></answer>`,
        [
            sub("answer"),
            st("mathInput", { do: "typeMath", value: "9" }),
            sub("answer"),
        ],
    ],
    markedLate: [
        `<mathInput name="q" prefill="1"/><answer><award><when><math isResponse>$q+1</math>=2</when></award></answer>`,
        [
            sub("answer"),
            st("mathInput", { do: "typeMath", value: "9" }),
            sub("answer"),
        ],
    ],
    inNamedRepeat: [
        `<repeat name="r" for="1 2" valueName="v"><answer><mathInput name="i"/><award>$v</award></answer></repeat>`,
        [
            st("mathInput", { do: "typeMath", value: "x/2" }, 1),
            sub("answer", 1),
        ],
    ],
    repeatInAnswer: [
        `<answer><repeat for="1 2" valueName="v"><mathInput name="i"/></repeat><mathInput name="j"/><award><when>$j=1</when></award></answer>`,
        [sub("answer")],
    ],
    copiedSection: [
        `<section name="s"><answer name="a"><mathInput name="i"/><award>1</award></answer></section><section copy="$s" name="u"/>`,
        [sub("answer", 1)],
    ],
    sameNames: [
        `<section name="s"><answer name="a"><mathInput name="i"/><award>1</award></answer></section><section name="u"><answer name="a"><mathInput name="i"/><award>1</award></answer></section>`,
        [sub("answer", 1)],
    ],
    copiedOriginal: [
        `<answer name="a"><mathInput name="i"/><award>1</award></answer><answer copy="$a" name="b"/>`,
        [sub("answer")],
    ],
    copiedNoName: [
        `<answer name="a"><mathInput name="i"/><award>1</award></answer><answer copy="$a"/>`,
        [sub("answer", 1)],
    ],
    markedBooleans: [
        `<booleanInput name="a"/><booleanInput name="b"/><answer><award><when><list type="boolean" isResponse>$a $b</list>=<list type="boolean">true false</list></when></award></answer>`,
        [sub("answer")],
    ],
    markedOwn: [
        `<answer><mathInput name="q"/><award><when><math isResponse>$q+1</math>=x+1</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    markedMixed: [
        `<math name="m">y</math><math name="n">z</math><answer><award><when><math isResponse>$m+1</math>=y+1 and $n=z</when></award></answer>`,
        [sub("answer")],
    ],
    valuesNaN: [
        `<number name="n">0/0</number><number name="k">1/0</number><answer><award><when>$n=1 and $k=2</when></award></answer>`,
        [sub("answer")],
    ],
    valuesBlank: [
        `<mathInput name="q"/><number name="n">$q</number><math name="m"/><text name="t"/><answer><award><when>$n=1 and $m=2 and $t=a</when></award></answer>`,
        [sub("answer")],
    ],
    // An answer of a repeat shown again in a repeat, submitted at its last
    // copy.
    extendedInRepeats: [
        `<section name="g"><repeatForSequence length="2"><answer>x</answer></repeatForSequence></section><repeatForSequence length="2"><section extend="$g"/></repeatForSequence>`,
        [st("mathInput", { do: "typeMath", value: "y" }, 5), sub("answer", 5)],
    ],
    referencedInRepeats: [
        `<section name="g"><repeatForSequence length="2"><answer>x</answer></repeatForSequence></section><repeatForSequence length="2">$g</repeatForSequence>`,
        [st("mathInput", { do: "typeMath", value: "y" }, 4), sub("answer", 4)],
    ],
    valuesBooleanList: [
        `<booleanList name="s">true false</booleanList><answer><award><when>$s=<booleanList>true false</booleanList></when></award></answer>`,
        [sub("answer")],
    ],
    valuesTextListLate: [
        `<textInput name="t"/><answer><award><when>$s=<textList>a b</textList></when></award></answer><textList name="s">$t b</textList>`,
        [st("textInput", { do: "typeText", value: "a" }), sub("answer")],
    ],
    // A list whose count only the run knows: its entries, none past its end.
    valuesBooleanListLive: [
        `<mathInput name="n" prefill="2"/><booleanList name="s"><repeatForSequence length="$n" valueName="v"><boolean>$v > 1</boolean></repeatForSequence></booleanList><answer><award><when>$s=<booleanList>false true</booleanList></when></award></answer>`,
        [
            sub("answer"),
            st("mathInput", { do: "typeMath", value: "3" }),
            sub("answer"),
            st("mathInput", { do: "typeMath", value: "0" }),
            sub("answer"),
        ],
    ],
    // The awards' conditions read what is not an answer's own input.
    conditionPointAndInput: [
        `<graph><point name="P">(1,2)</point></graph><mathInput name="mi"/><answer name="a"><award><when>$P.x > 0 and $mi = 1</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "1" }), sub("answer")],
    ],
    conditionListEntryAndInput: [
        `<numberList name="l">1 2</numberList><mathInput name="mi"/><answer name="a"><award><when>$l[1] = $mi</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "1" }), sub("answer")],
    ],
    conditionThreeInputs: [
        `<mathInput name="mi"/><mathInput name="t"/><booleanInput name="b"/><answer name="a"><award><when>$mi = 1 and $t = 1 and not $b</when></award></answer>`,
        [
            st("mathInput", { do: "typeMath", value: "1" }),
            st("mathInput", { do: "typeMath", value: "1" }, 1),
            sub("answer"),
        ],
    ],
    conditionInCopiedSection: [
        `<section name="s"><number name="n">3</number><mathInput name="mi"/><answer name="a"><award><when>$n = $mi</when></award></answer></section><section name="k" copy="$s"/>`,
        [
            st("mathInput", { do: "typeMath", value: "3" }, 1),
            sub("answer", 1),
            sub("answer"),
        ],
    ],
    conditionInExtendedSection: [
        `<section name="s"><number name="n">3</number><mathInput name="mi"/><answer name="a"><award><when>$n = $mi</when></award></answer></section><section name="k" extend="$s"/>`,
        [
            st("mathInput", { do: "typeMath", value: "3" }, 1),
            sub("answer", 1),
            sub("answer"),
        ],
    ],
    conditionInCopiedSectionOfOutside: [
        `<number name="n">3</number><section name="s"><numberList name="l">3 4</numberList><mathInput name="mi"/><answer name="a"><award><when>$n = $mi and $l[1] = 3</when></award></answer></section><section name="k" copy="$s"/>`,
        [
            st("mathInput", { do: "typeMath", value: "3" }, 1),
            sub("answer", 1),
            sub("answer"),
        ],
    ],
    markedNamedInput: [
        `<mathInput name="i"/><answer><award><when><math isResponse name="k" extend="$i"/>=4</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "4" }), sub("answer")],
    ],
    valuesTextList: [
        `<textList name="s">a b</textList><answer><award><when>$s=<textList>a b</textList></when></award></answer>`,
        [sub("answer")],
    ],
    valuesListEmpty: [
        `<mathList name="s"/><answer><award><when>$s=<mathList>1 2</mathList></when></award></answer>`,
        [sub("answer")],
    ],
    inNamedParagraph: [
        `<answer name="a"><p name="s"><mathInput name="m"/></p><award>x</award></answer>`,
        [sub("answer")],
    ],
    inNamedParagraphTwice: [
        `<answer name="a"><p name="s"><mathInput name="m"/></p><award>x</award></answer><p name="t"><math name="m">3</math></p>`,
        [sub("answer")],
    ],
    inNamedSection: [
        `<section name="t"><answer name="a"><p name="s"><mathInput name="m"/></p><award>x</award></answer></section>`,
        [sub("answer")],
    ],
    marked: [
        `<answer><award><when><math isResponse>x+1</math>=x and <number isResponse>7</number>=8 and <text isResponse>q</text>=r</when></award></answer>`,
        [sub("answer")],
    ],
    fraction: [
        `<answer><matrixInput numRows="1" numColumns="2" name="mi"/><award><when>$mi=<matrix><row>1 2</row></matrix></when></award></answer>`,
        [sub("answer")],
    ],
    extended: [
        `<answer name="a"><mathInput name="i" list/><award><when>$i=<mathList>1 2</mathList></when></award></answer><answer copy="$a" name="b"/>`,
        [
            st(
                "mathInput|_mathListInput",
                { do: "typeMath", value: "7, 8" },
                1,
            ),
            sub("answer", 1),
        ],
    ],
    copiedChoice: [
        `<answer name="a" selectMultiple><choice>cat</choice><choice credit="1">dog</choice></answer><answer copy="$a" name="b"/>`,
        [
            act(
                "choiceInput",
                "updateSelectedIndices",
                { selectedIndices: [2, 1] },
                1,
            ),
            sub("answer", 1),
        ],
    ],
    inRepeat: [
        `<repeat for="1 2" valueName="v"><answer><mathInput name="i"/><award>$v</award></answer></repeat>`,
        [
            st("mathInput", { do: "typeMath", value: "x/2" }, 1),
            sub("answer", 1),
        ],
    ],
    decimals: [
        `<answer>x</answer>`,
        [st("mathInput", { do: "typeMath", value: "3.0" }), sub("answer")],
    ],
    textBlank: [`<answer type="text">hello</answer>`, [sub("answer")]],
    booleanFresh: [`<answer type="boolean">true</answer>`, [sub("answer")]],
    choiceNotation: [
        `<answer><choice><m>\\frac{x}{2}</m></choice><choice credit="1"><m>x^2</m></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceRef: [
        `<math name="m">x^2</math><answer><choice>$m</choice><choice credit="1"><math>3</math></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceInputRef: [
        `<math name="m">x^2</math><answer><choiceInput name="c"><choice>$m</choice><choice credit="1"><math>3</math></choice></choiceInput></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceInputNumber: [
        `<answer><choiceInput name="c"><choice><number>1/2</number></choice><choice credit="1"><math>3</math></choice></choiceInput></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceText: [
        `<answer><choice><text>hi</text></choice><choice credit="1"><em>a</em> b</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2],
            }),
            sub("answer"),
        ],
    ],
    choiceBoolean: [
        `<answer><choice><boolean>true</boolean></choice><choice credit="1"><boolean>false</boolean></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2],
            }),
            sub("answer"),
        ],
    ],
    choiceShuffled: [
        `<answer shuffleOrder selectMultiple><choice>cat</choice><choice>dog</choice><choice>fox</choice><choice>ant</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [3, 1],
            }),
            sub("answer"),
        ],
    ],
    choiceMath2: [
        `<answer><mathInput name="a"/><choiceInput name="c"><choice><math>x^2</math></choice><choice><math>2y</math></choice></choiceInput><award><when>$a=3 and $c=2y</when></award></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceIfs: [
        `<answer inline><choice>cat</choice><choice credit="1">dog</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2],
            }),
            sub("answer"),
        ],
    ],
    choicesRepeated: [
        `<answer><choiceInput name="c"><repeat for="cat dog" type="text" valueName="v"><choice>$v</choice></repeat></choiceInput><award><when>$c=dog</when></award></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [2],
            }),
            sub("answer"),
        ],
    ],
    forAfter: [
        `<answer name="a"><mathInput name="i"/><award><when>$i=x and $m=y</when></award></answer><mathInput name="m" forAnswer="$a"/>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    forBefore: [
        `<mathInput name="m" forAnswer="$a"/><answer name="a"><mathInput name="i"/><award><when>$i=x and $m=y</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    forBoth: [
        `<mathInput name="m" forAnswer="$a"/><answer name="a"><mathInput name="i"/><award><when>$n=1 and $i=x and $m=y</when></award></answer><mathInput name="n" forAnswer="$a"/>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    readOrder: [
        `<answer name="a"><mathInput name="i"/><textInput name="t"/><mathInput name="k"/><award><when>$k=1 and $i=x and $t=y</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    choiceEval: [
        `<function name="f">x^2</function><answer><choice><math>x^2</math></choice><choice credit="1">$$f(x)</choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    choiceMathLive: [
        `<mathInput name="q" prefill="z"/><answer><choice><math>$q+1</math></choice><choice credit="1"><math>3</math></choice></answer>`,
        [
            act("choiceInput", "updateSelectedIndices", {
                selectedIndices: [1],
            }),
            sub("answer"),
        ],
    ],
    slider: [
        `<slider from="0" to="10"/>`,
        [st("slider", { do: "slide", to: 4 })],
    ],
    choiceAlone: [
        `<choiceInput><choice>cat</choice><choice>dog</choice></choiceInput>`,
        [act("choiceInput", "updateSelectedIndices", { selectedIndices: [2] })],
    ],
    point: [
        `<graph><point>(1,2)</point></graph>`,
        [st("point", { do: "drag", to: [3, 4] })],
    ],
    problem: [
        `<problem><answer>x</answer><answer>y</answer></problem>`,
        [st("mathInput", { do: "typeMath", value: "x" }), sub("answer")],
    ],
    twice: [
        `<answer maxNumAttempts="3">x</answer>`,
        [
            st("mathInput", { do: "typeMath", value: "y" }),
            sub("answer"),
            st("mathInput", { do: "typeMath", value: "x" }),
            sub("answer"),
        ],
    ],
    matrix: [
        `<answer><matrixInput numRows="2" numColumns="2" name="mi"/><award><when>$mi = <matrix><row>1 2</row><row>3 4</row></matrix></when></award></answer>`,
        [
            st("mathInput|_matrixComponentInput", {
                do: "typeMath",
                value: "7",
            }),
            sub("answer"),
        ],
    ],
    noInput: [
        `<mathInput name="z"/><answer><award><when>$z=5</when></award></answer>`,
        [st("mathInput", { do: "typeMath", value: "5" }), sub("answer")],
    ],
    answerPoint: [
        `<graph><point name="p">(3,4)</point></graph><answer><award><when>$p=(3,4)</when></award></answer>`,
        [sub("answer")],
    ],
    matching: [
        `<matching shuffleOrder="false"><label>L</label>${M3}</matching>`,
        [m(1, 3), m(2, 2), m(3, 1), sub("matching")],
    ],
    matchingPart: [
        `<matching shuffleOrder="false"><label>L</label>${M3}</matching>`,
        [m(2, 3), sub("matching")],
    ],
    matchingMany: [
        `<matching shuffleOrder="false" allowMultipleMatches><label>L</label>${M3}</matching>`,
        [m(1, 3), m(1, 1), m(3, 2), sub("matching")],
    ],
    cardSort: [
        `<cardSort shuffleOrder="false"><pile><card>a1</card><card>a2</card></pile><pile><card>b1</card></pile><card>c</card></cardSort>`,
        [
            act("matching|cardSort", "setMatch", {
                premiseSlot: 1,
                pile: "new",
            }),
            act("matching|cardSort", "setMatch", {
                premiseSlot: 3,
                pile: "new",
            }),
            act("matching|cardSort", "setMatch", { premiseSlot: 2, pile: 2 }),
            sub("matching|cardSort"),
        ],
    ],
    pretzel: [
        `<pretzel><problem><statement>first</statement><answer>cat</answer></problem><problem><statement>second</statement><answer>dog</answer></problem></pretzel>`,
        [
            act("textInput|_pretzelResponse", "updateImmediateValue", {
                text: "2",
            }),
            act("textInput|_pretzelResponse", "updateValue", {}),
            act(
                "textInput|_pretzelResponse",
                "updateImmediateValue",
                { text: "7" },
                1,
            ),
            act("textInput|_pretzelResponse", "updateValue", {}, 1),
            sub("pretzel"),
        ],
    ],
};
/** The documents whose `submitted` events differ from the JavaScript core's,
 * and why. Each is expected to differ: take it out of the list when it stops.
 */
const DIFFERS: Record<string, string> = {
    copiedChoice: "JavaScript gives a copied answer no `answerNumber`",
    copiedNoName: "JavaScript gives a copied answer no `answerNumber`",
    extended: "JavaScript gives a copied answer no `answerNumber`",
    extendedInRepeats: "JavaScript gives a copied answer no `answerNumber`",
    referencedInRepeats: "JavaScript gives a copied answer no `answerNumber`",
    inNamedRepeat:
        "an input in a named repeat has a path, `r[2].i` (ANSWERS-1.2); JavaScript says `i`, or none",
    conditionInExtendedSection:
        "a value and an input in an extended section have paths that name them, `k.n` and `s.mi`; JavaScript says `n` and `mi`, which name nothing outside the sections",
    ...Object.fromEntries(
        ["inNamedParagraph", "inNamedParagraphTwice", "inNamedSection"].map(
            (name) => [
                name,
                "an input in a `<p>` in its answer has a path; JavaScript says none",
            ],
        ),
    ),
    repeatInAnswer:
        "an input in a repeat in its answer is a response of it; JavaScript records none",
    valuesLine:
        "a line where a math is read is its equation (REFERENCES-2.2); JavaScript records an empty text, and no credit",
    valuesLineLate:
        "a line where a math is read is its equation (REFERENCES-2.2); JavaScript records an empty text, and no credit",
    valuesFunctionConsidered:
        "a function is recorded as its formula; JavaScript records an empty text",
    valuesTwice:
        "one value named in two whens is one response (ANSWERS-2.1); JavaScript records it twice",
    consideredInput:
        "an input named in a when and considered is one response (ANSWERS-2.1); JavaScript records it twice",
    pretzel:
        "the order of the problems is the variant's, and a variant index names another order than JavaScript's (ADR 0085), so the responses, recorded in the order shown, come in another order",
};
/** The documents whose `answered` and `selected` events differ from the
 * JavaScript core's, and why. Each is expected to differ: take it out of the
 * list when it stops. */
const WORKING_DIFFERS: Record<string, string> = {};
describe("what a host receives of a submission", () => {
    it.each(Object.keys(DOCS))("%s", async (name) => {
        const [source, steps] = DOCS[name];
        const out: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            // Everything a host keeps: the events, the score reported,
            // and the events of a submit after the state is loaded again.
            const open = async (state?: any) => {
                const w: any =
                    kind === "cells" ? new CellsCoreWorker() : new CoreWorker();
                w.setCoreType(kind);
                await w.setSource({
                    source,
                    dast: normalizeDocumentDast(
                        lezerToDast(source),
                        kind === "javascript",
                    ),
                });
                const events: any[] = [],
                    reports: any[] = [];
                w.setEventSender((e: any) => events.push(e));
                w.setStateReporter((r: any) => reports.push(r));
                await w.initialize({
                    flags: FLAGS,
                    activityId: "a",
                    docId: "d",
                    attemptNumber: 1,
                    ...(state ? { initialState: state } : {}),
                });
                const root = await w.returnDast();
                events.length = 0;
                const run = async (steps: any[]) => {
                    for (const s of steps) {
                        const e = root.elements.filter(
                            (e: any) =>
                                e?.type === "element" &&
                                s.t.split("|").includes(e.name),
                        )[s.n];
                        if (!e)
                            throw Error(
                                `no ${s.t} ${s.n}: ${[...new Set(root.elements.map((x: any) => x?.name))]}`,
                            );
                        const acts = s.step
                            ? stepActions(
                                  kind === "cells" ? "cells" : "js",
                                  s.step,
                                  e.data.id,
                                  s.t.split("|")[0],
                              )
                            : [
                                  {
                                      componentIdx: e.data.id,
                                      actionName: s.actionName,
                                      args: s.args,
                                  },
                              ];
                        for (const a of acts)
                            await w.dispatchAction({ component: e.name, ...a });
                    }
                    await w.flushState?.();
                    await w.saveImmediately?.();
                    await new Promise((ok) => setTimeout(ok, 50));
                    const p = (x: any) =>
                        typeof x === "string" ? JSON.parse(x) : x;
                    return events
                        .filter(
                            (e) => !["experienced", "viewed"].includes(e.verb),
                        )
                        .map((e) => {
                            const o = p(e.object);
                            delete o.componentIdx;
                            delete o.rootName;
                            delete o.componentName;
                            const context = p(e.context);
                            // An answer by its number in the core.
                            if ("answerAncestor" in context) {
                                context.answerAncestor = "answer";
                            }
                            return {
                                verb: e.verb,
                                object: o,
                                result: p(e.result),
                                context,
                            };
                        });
                };
                return { run, reports };
            };
            const one = await open();
            const events = await one.run(steps);
            const last = one.reports.at(-1);
            const two = await open(last?.state);
            const again = await two.run(
                steps.filter((s) => s.actionName === "submitAnswer").slice(-1),
            );
            out[kind] = {
                submitted: events.filter((e) => e.verb === "submitted"),
                other: events.filter((e) => e.verb !== "submitted"),
                score: last?.score,
                again,
            };
        }
        // After the state is loaded again, the same responses are submitted
        // once more: checked against the cells core's own first submission.
        const first = out.cells.submitted.at(-1);
        const again = first
            ? [
                  {
                      ...first,
                      result: {
                          ...first.result,
                          numSubmissions: first.result.numSubmissions + 1,
                          numAttemptsLeft:
                              first.result.numAttemptsLeft === null
                                  ? null
                                  : first.result.numAttemptsLeft - 1,
                      },
                  },
              ]
            : [];
        expect(out.cells.again).toEqual(again);
        // What is sent while a student works: an entry's `answered` or
        // `selected`.
        const working = (kind: "cells" | "javascript") =>
            out[kind].other.filter((e: any) =>
                ["answered", "selected", "interacted"].includes(e.verb),
            );
        if (name in WORKING_DIFFERS) {
            expect(working("cells")).not.toEqual(working("javascript"));
        } else {
            expect(working("cells")).toEqual(working("javascript"));
        }
        if (name in DIFFERS) {
            expect(out.cells.submitted).not.toEqual(out.javascript.submitted);
        } else {
            expect(out.cells.submitted).toEqual(out.javascript.submitted);
            expect(out.cells.score).toEqual(out.javascript.score);
        }
    });
});

/** An answer shown several times, by an extend, is one answer: a press is
 * one event, naming the answer pressed, whichever it is, and a check work's
 * is one for each it submits. */
const SHOWN = `<answer name="last"><mathInput/><award>1</award></answer>`;
const SHOWN_AGAIN = `<answer name="copy" extend="$last"/>`;
const PRESSED: Record<string, [string, [string, number][]]> = {
    "the answer": [SHOWN + SHOWN_AGAIN, [["last", 0]]],
    "its extend": [SHOWN + SHOWN_AGAIN, [["copy", 1]]],
    "its extend, written before it": [SHOWN_AGAIN + SHOWN, [["copy", 0]]],
    "one and then the other": [
        SHOWN + SHOWN_AGAIN,
        [
            ["copy", 1],
            ["last", 0],
            ["copy", 1],
        ],
    ],
    "an extend in a section": [
        `${SHOWN}<section name="s">${SHOWN_AGAIN}</section><answer name="b" extend="$last"/>`,
        [["copy", 1]],
    ],
    "the whole document": [SHOWN_AGAIN + SHOWN, []],
    "the whole document, with a check work": [
        `<section sectionWideCheckWork>${SHOWN + SHOWN_AGAIN}</section>`,
        [],
    ],
    "the whole document, with attempts of its own": [
        SHOWN.replace("><", ` maxNumAttempts="3"><`) + SHOWN_AGAIN,
        [],
    ],
    "the whole document, with fewer attempts": [
        SHOWN.replace("><", ` maxNumAttempts="1"><`) + SHOWN_AGAIN,
        [],
    ],
};
/** Where the current core submits an answer and its extend each, using two
 * of the answer's submissions, which one answer shown twice is not: one
 * click submits it once (REFERENCES-1.9; docs/tags/answer.md, "one click
 * submits an answer and its extend in the container once", its js marker
 * #5154). The cells core sends one event, the source's (the answer a
 * host numbers and keys its responses by, wherever its extend is
 * written), as the current core's first submission: the one submission,
 * and the attempts it leaves. With one attempt, the current core's second
 * is refused too. */
const SUBMITS_ONCE = new Set([
    "the whole document",
    "the whole document, with a check work",
    "the whole document, with attempts of its own",
]);
describe("the answer a submission names", () => {
    it.each(Object.keys(PRESSED))("%s pressed", async (name) => {
        const [source, presses] = PRESSED[name];
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const w: any =
                kind === "cells" ? new CellsCoreWorker() : new CoreWorker();
            w.setCoreType(kind);
            await w.setSource({
                source,
                dast: normalizeDocumentDast(
                    lezerToDast(source),
                    kind === "javascript",
                ),
            });
            const events: any[] = [];
            w.setEventSender((e: any) => events.push(e));
            w.setStateReporter(() => {});
            await w.initialize({
                flags: FLAGS,
                activityId: "a",
                docId: "d",
                attemptNumber: 1,
            });
            const root = await w.returnDast();
            const answers = root.elements.filter(
                (e: any) => e?.name === "answer",
            );
            for (const [, n] of presses) {
                await w.dispatchAction({
                    component: "answer",
                    componentIdx: answers[n].data.id,
                    actionName: "submitAnswer",
                    args: {},
                });
            }
            if (presses.length === 0) {
                await w.submitAllAnswers();
                // Each is just submitted, so this submits none.
                await w.submitAllAnswers();
            }
            await new Promise((ok) => setTimeout(ok, 50));
            const p = (x: any) => (typeof x === "string" ? JSON.parse(x) : x);
            sent[kind] = events
                .filter((e) => e.verb === "submitted")
                .map((e) => ({ object: p(e.object), result: p(e.result) }))
                .filter((e) => e.object.componentType === "answer")
                .map((e) => [
                    e.object.rootName.split(".").at(-1),
                    e.result.numSubmissions,
                    e.result.numAttemptsLeft,
                ]);
        }
        if (SUBMITS_ONCE.has(name)) {
            expect(sent.javascript.length).toBe(2);
            const [, count, left] = sent.javascript[0];
            expect(sent.cells).toEqual([["last", count, left]]);
        } else {
            expect(sent.cells).toEqual(sent.javascript);
        }
        if (presses.length > 0) {
            expect(sent.cells).toEqual(
                presses.map(([name], k) => [name, k + 1, null]),
            );
        }
    });
});

/** A submission that shows more of the document numbers its components
 * anew, and is still told. */
it("a submission that shows more content sends its event", async () => {
    const answer = (name: string) =>
        `<answer name="${name}"><mathInput/><award>1</award></answer>`;
    const source = `<repeatForSequence length="$y.numSubmissions + $w.numSubmissions + $z.numSubmissions + $u.numSubmissions" valueName="v"><p>$v <math>$v</math></p></repeatForSequence>${["w", "x", "y", "z", "u"].map(answer).join("")}`;
    const w: any = new CellsCoreWorker();
    w.setCoreType("cells");
    await w.setSource({
        source,
        dast: normalizeDocumentDast(lezerToDast(source), "referenced"),
    });
    const events: any[] = [];
    w.setEventSender((e: any) => events.push(e));
    w.setStateReporter(() => {});
    await w.initialize({
        flags: FLAGS,
        activityId: "a",
        docId: "d",
        attemptNumber: 1,
    });
    const answers = (await w.returnDast()).elements.filter(
        (e: any) => e?.name === "answer",
    );
    const pressed = [..."yywwzzuuuuuuxwyzu"];
    for (const name of pressed) {
        await w.dispatchAction({
            component: "answer",
            componentIdx: answers["wxyzu".indexOf(name)].data.id,
            actionName: "submitAnswer",
            args: {},
        });
    }
    const p = (x: any) => (typeof x === "string" ? JSON.parse(x) : x);
    expect(
        events
            .filter((e) => e.verb === "submitted")
            .map((e) => p(e.object).rootName),
    ).toEqual(pressed);
});

/** Submitting the whole document leaves what is just submitted, so a host
 * that asks twice takes no more of the reader's attempts, until an entry
 * changes. */
it("submits the whole document again only after a change", async () => {
    const source = `<answer name="a" maxNumAttempts="3"><booleanInput name="b"/><award><when>$b</when></award></answer>`;
    const sent: any = {};
    for (const kind of ["javascript", "cells"] as const) {
        const w: any =
            kind === "cells" ? new CellsCoreWorker() : new CoreWorker();
        w.setCoreType(kind);
        await w.setSource({
            source,
            dast: normalizeDocumentDast(
                lezerToDast(source),
                kind === "javascript",
            ),
        });
        const events: any[] = [];
        w.setEventSender((e: any) => events.push(e));
        w.setStateReporter(() => {});
        await w.initialize({
            flags: FLAGS,
            activityId: "a",
            docId: "d",
            attemptNumber: 1,
        });
        const input = (await w.returnDast()).elements.find(
            (e: any) => e?.name === "booleanInput",
        );
        await w.submitAllAnswers();
        await w.submitAllAnswers();
        await w.dispatchAction({
            component: "booleanInput",
            componentIdx: input.data.id,
            actionName: "updateBoolean",
            args: { boolean: true },
        });
        await w.submitAllAnswers();
        await w.submitAllAnswers();
        await new Promise((ok) => setTimeout(ok, 50));
        const p = (x: any) => (typeof x === "string" ? JSON.parse(x) : x);
        sent[kind] = events
            .filter((e) => e.verb === "submitted")
            .filter((e) => p(e.object).componentType === "answer")
            .map((e) => p(e.result))
            .map((r) => [
                r.numSubmissions,
                r.numAttemptsLeft,
                r.creditAchieved,
            ]);
    }
    expect(sent.cells).toEqual(sent.javascript);
    expect(sent.cells).toEqual([
        [1, 2, 0],
        [2, 1, 1],
    ]);
});

/** A container's check work (a section's button, the host's submit of the
 * whole document) sends a `submitted` event of its own, before its
 * answers': its credit, its press and its attempts, as JavaScript sends. */
it("sends a container's check work as JavaScript does", async () => {
    const source = `<section name="s" sectionWideCheckWork maxNumAttempts="2"><answer name="a"><booleanInput name="b"/><award><when>$b</when></award></answer><answer name="c"><booleanInput name="d"/><award><when>$d</when></award></answer></section><answer name="e"><booleanInput name="f"/><award><when>$f</when></award></answer>`;
    const sent: any = {};
    for (const kind of ["javascript", "cells"] as const) {
        const w: any =
            kind === "cells" ? new CellsCoreWorker() : new CoreWorker();
        w.setCoreType(kind);
        await w.setSource({
            source,
            dast: normalizeDocumentDast(
                lezerToDast(source),
                kind === "javascript",
            ),
        });
        const events: any[] = [];
        w.setEventSender((e: any) => events.push(e));
        w.setStateReporter(() => {});
        await w.initialize({
            flags: FLAGS,
            activityId: "a",
            docId: "d",
            attemptNumber: 1,
        });
        const elements = (await w.returnDast()).elements;
        const find = (name: string) =>
            elements.find((e: any) => e?.name === name);
        // A section is rendered as a division.
        const section = find("division");
        const inputs = elements.filter((e: any) => e?.name === "booleanInput");
        const press = () =>
            w.dispatchAction({
                component: "section",
                componentIdx: section.data.id,
                actionName: "submitAllAnswers",
                args: {},
            });
        await w.dispatchAction({
            component: "booleanInput",
            componentIdx: inputs[0].data.id,
            actionName: "updateBoolean",
            args: { boolean: true },
        });
        await press();
        await w.dispatchAction({
            component: "booleanInput",
            componentIdx: inputs[1].data.id,
            actionName: "updateBoolean",
            args: { boolean: true },
        });
        await press();
        // Its attempts are used up: a third press submits nothing.
        await press();
        await w.submitAllAnswers();
        await new Promise((ok) => setTimeout(ok, 50));
        const p = (x: any) => (typeof x === "string" ? JSON.parse(x) : x);
        sent[kind] = events
            .filter((e) => e.verb === "submitted")
            .map((e) => [p(e.object).componentType, p(e.result)])
            .map(([type, r]) => [
                type,
                r.creditAchieved,
                r.numSubmissions,
                // An answer in a container with check work sends the
                // container's `maxNumAttempts`, the limit that applies to it
                // (ANSWERS-1.4); JavaScript sends its own, none (#3221).
                type === "answer" ? undefined : r.maxNumAttempts,
                r.numAttemptsLeft,
            ]);
    }
    expect(sent.cells).toEqual(sent.javascript);
    expect(sent.cells.map(([type]: any) => type)).toContain("section");
    expect(sent.cells.map(([type]: any) => type)).toContain("document");
});

/** What a submission counts toward (#5944), in its `context`: the scored
 * item it is in, an aggregating section or the answer itself, by its place
 * in the document; that item's credit; and the document's. A host records
 * the response under them. Each document is pressed in the order given, by
 * the place of its answers, and `variant` is the variant it is shown in. */
const RIGHT = (name = "") =>
    `<answer${name && ` name="${name}"`}><award><when>true</when></award></answer>`;
const WRONG = `<answer><award><when>false</when></award></answer>`;
const HALF = `<answer><award credit="0.5"><when>true</when></award></answer>`;
const COUNTS_TOWARD: Record<
    string,
    { source: string; presses: number[]; variant?: number; numbers?: number[] }
> = {
    "answers outside any section": {
        source: RIGHT() + HALF + WRONG,
        presses: [1, 0, 2],
        numbers: [2, 1, 3],
    },
    "answers in a section that does not aggregate": {
        source: `<section>${RIGHT() + HALF}</section>${WRONG}`,
        presses: [1, 2, 0],
        numbers: [2, 3, 1],
    },
    "a section that aggregates beside an answer": {
        source: `<section aggregateScores>${RIGHT() + HALF}</section>${RIGHT()}`,
        presses: [1, 2, 0],
        numbers: [1, 2, 1],
    },
    "sections in one that aggregates": {
        source: `${WRONG}<section aggregateScores><section aggregateScores weight="3">${RIGHT() + HALF}</section><section>${RIGHT()}</section></section>${HALF}`,
        presses: [2, 3, 0, 4, 1],
        numbers: [2, 2, 1, 3, 2],
    },
    "a section that aggregates in one that does not": {
        source: `<section>${WRONG}<section aggregateScores>${RIGHT() + HALF}</section></section>${HALF}`,
        presses: [2, 3, 1],
        numbers: [2, 3, 2],
    },
    "problems and weights": {
        source: `<problem weight="2">${HALF + RIGHT()}</problem><problem>${RIGHT()}</problem><exercise weight="0">${RIGHT()}</exercise>`,
        presses: [0, 3, 2],
        numbers: [1, 3, 2],
    },
    "answers in a repeat": {
        source: `${HALF}<repeatForSequence length="3">${RIGHT()}</repeatForSequence>${WRONG}`,
        presses: [2, 4, 1],
        numbers: [3, 5, 2],
    },
    "problems in a repeat": {
        source: `<repeatForSequence length="2"><problem>${RIGHT() + HALF}</problem></repeatForSequence>${HALF}`,
        presses: [3, 4, 0],
        numbers: [2, 3, 1],
    },
    "a copied and an extended section": {
        source: `<section name="s" aggregateScores>${RIGHT("a") + HALF}</section><section copy="$s" name="c"/><section extend="$s" name="e"/>${HALF}`,
        presses: [2, 6, 4],
        numbers: [2, 4, 3],
    },
    "a copied and an extended problem": {
        source: `<problem name="s">${RIGHT("a") + HALF}</problem><problem copy="$s" name="c"/><problem extend="$s" name="e"/>${HALF}`,
        presses: [3, 5, 6],
        numbers: [2, 3, 4],
    },
    "a copied answer": {
        source: `${RIGHT("a")}<answer copy="$a" name="b"/>${HALF}`,
        presses: [1, 2],
        numbers: [2, 3],
    },
    "a module": {
        source: `<setup><module name="m">${RIGHT() + HALF}</module></setup>${WRONG}<module copy="$m"/><module copy="$m"/>`,
        presses: [2, 3],
    },
    "a select": {
        source: `${WRONG}<select name="s"><option><problem>${RIGHT() + HALF}</problem></option><option>${RIGHT() + HALF}</option></select>${HALF}`,
        presses: [2, 3, 1],
    },
    "a select, in another variant": {
        source: `${WRONG}<select name="s"><option><problem>${RIGHT() + HALF}</problem></option><option>${RIGHT() + HALF}</option></select>${HALF}`,
        presses: [2, 3, 1],
        variant: 2,
    },
    "a component scored as one block": {
        source: `${RIGHT()}<problem><matching>${M3}</matching>${RIGHT()}</problem>`,
        presses: [1, 0],
        numbers: [2, 1],
    },
};
/** More of them, each of whose answers is pressed, the last first. */
const RIGHT_ALONE = "<answer><booleanInput/><award>false</award></answer>";
const HALF_OF_3 = `<answer weight="3"><booleanInput/><award credit="0.5">false</award></answer>`;
const LOST = `<answer><mathInput/><award><when>$nothing</when></award></answer>`;
const ITEMS: Record<string, string> = {
    "answers of the document": RIGHT_ALONE + HALF_OF_3 + RIGHT_ALONE,
    "a section that doesn't aggregate its scores": `${RIGHT_ALONE}<section>${RIGHT_ALONE}${HALF_OF_3}</section>${RIGHT_ALONE}`,
    "a section that does": `${RIGHT_ALONE}<section aggregateScores weight="2">${RIGHT_ALONE}${HALF_OF_3}</section>${RIGHT_ALONE}`,
    "a problem": `<problem>${RIGHT_ALONE}${HALF_OF_3}</problem><problem>${RIGHT_ALONE}</problem>`,
    "one aggregating section in another": `<section aggregateScores>${RIGHT_ALONE}<section aggregateScores>${HALF_OF_3}${RIGHT_ALONE}</section></section>${RIGHT_ALONE}`,
    "an aggregating section in one that doesn't": `<section>${RIGHT_ALONE}<section aggregateScores>${HALF_OF_3}${RIGHT_ALONE}</section></section>${RIGHT_ALONE}`,
    "an aggregating section with nothing to score": `<problem><p>Read.</p></problem>${RIGHT_ALONE}<section aggregateScores><problem/></section>${RIGHT_ALONE}`,
    "an aggregating section whose answers weigh nothing": `<problem><answer weight="0"><booleanInput/><award>false</award></answer></problem>${RIGHT_ALONE}`,
    "a check work's section": `<section sectionWideCheckWork>${RIGHT_ALONE}</section>${RIGHT_ALONE}`,
    "answers in a paragraph and a list": `<p>${RIGHT_ALONE}</p><ol><li>${RIGHT_ALONE}</li><li>${HALF_OF_3}</li></ol>`,
    "a case not taken": `<conditionalContent><case condition="false">${RIGHT_ALONE}</case><else>${HALF_OF_3}</else></conditionalContent>${RIGHT_ALONE}`,
    "a repeat": `${RIGHT_ALONE}<repeatForSequence from="1" to="3">${HALF_OF_3}</repeatForSequence>${RIGHT_ALONE}`,
    "a repeat of problems": `<repeatForSequence from="1" to="2"><problem>${RIGHT_ALONE}${HALF_OF_3}</problem></repeatForSequence>${RIGHT_ALONE}`,
    "an answer lost to an error": LOST + RIGHT_ALONE,
    "an answer in a cascade": `<cascade><section>${RIGHT_ALONE}</section><problem>${HALF_OF_3}${RIGHT_ALONE}</problem></cascade>${RIGHT_ALONE}`,
    "an extend of an answer in another item": `<problem><answer name="a"><booleanInput/><award>false</award></answer></problem><problem><answer extend="$a"/></problem>${RIGHT_ALONE}`,
};
/** The documents whose contexts differ from the JavaScript core's, and
 * why. */
const COUNTS_DIFFER: Record<string, string> = {};

/** A worker with `source` shown, what it has sent, and how to press. */
async function shown(
    kind: "javascript" | "cells",
    source: string,
    variant = 1,
) {
    const w: any = kind === "cells" ? new CellsCoreWorker() : new CoreWorker();
    w.setCoreType(kind);
    await w.setSource({
        source,
        dast: normalizeDocumentDast(lezerToDast(source), kind === "javascript"),
    });
    const events: any[] = [];
    w.setEventSender((e: any) => events.push(e));
    w.setStateReporter(() => {});
    await w.initialize({
        flags: FLAGS,
        activityId: "a",
        docId: "d",
        attemptNumber: 1,
        requestedVariantIndex: variant,
    });
    const root = await w.returnDast();
    /** The components of type `type` now, by their ids. */
    const all = (type: string): number[] => {
        if (kind === "cells") {
            const { table, _idByComponent } = w._cells.bridge;
            table.sync();
            return Array.from({ length: table.length }, (_, c) => c)
                .filter((c) => table.componentType(c) === type)
                .map((c) => _idByComponent.get(c));
        }
        return w.javascriptCore.core._components
            .filter((c: any) => c?.componentType === type)
            .map((c: any) => c.componentIdx);
    };
    const act = (
        component: string,
        componentIdx: number,
        actionName: string,
        args: any = {},
    ) => w.dispatchAction({ component, componentIdx, actionName, args });
    return {
        w,
        root,
        all,
        act,
        /** Press the `n`th answer, in document order. */
        submit: async (n: number) => {
            let ids: number[];
            if (kind === "cells") {
                const { bridge } = w._cells;
                ids = bridge
                    .scored()
                    .map((c: number) => bridge._idByComponent.get(c));
            } else {
                const { document } = w.javascriptCore.core;
                ids = (await document.stateValues.answerDescendants).map(
                    (a: any) => a.componentIdx,
                );
            }
            await act("answer", ids.at(n)!, "submitAnswer");
        },
        contexts: async () => {
            await new Promise((ok) => setTimeout(ok, 50));
            return events
                .filter((e) => e.verb === "submitted")
                .map((e) => [
                    JSON.parse(e.object).componentType,
                    JSON.parse(e.context),
                ]);
        },
    };
}

describe("what a submission counts toward", () => {
    it.each(Object.keys(COUNTS_TOWARD))("%s", async (name) => {
        const { source, presses, variant, numbers } = COUNTS_TOWARD[name];
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const doc = await shown(kind, source, variant);
            for (const n of presses) await doc.submit(n);
            sent[kind] = await doc.contexts();
        }
        expect(sent.cells.length).toBe(presses.length);
        if (numbers) {
            expect(sent.cells.map(([, c]: any) => c.componentNumber)).toEqual(
                numbers,
            );
        }
        if (name in COUNTS_DIFFER) {
            expect(sent.cells).not.toEqual(sent.javascript);
        } else {
            expect(sent.cells).toEqual(sent.javascript);
        }
    });

    it("answers in a repeat whose count an input gives", async () => {
        const source = `<mathInput name="n" prefill="1"/><repeatForSequence length="$n"><problem>${RIGHT() + HALF}</problem></repeatForSequence>${HALF}`;
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const doc = await shown(kind, source);
            await doc.submit(2);
            for (const value of ["3", "2"]) {
                const [input] = doc.all("mathInput");
                for (const a of stepActions(
                    kind === "cells" ? "cells" : "js",
                    { do: "typeMath", value } as any,
                    input,
                    "mathInput",
                )) {
                    await doc.w.dispatchAction({
                        component: "mathInput",
                        ...a,
                    });
                }
                await doc.submit(-1);
                await doc.submit(-2);
            }
            sent[kind] = await doc.contexts();
        }
        expect(sent.cells.map(([, c]: any) => c.componentNumber)).toEqual([
            2, 4, 3, 3, 2,
        ]);
        expect(sent.cells).toEqual(sent.javascript);
    });

    it("a case shown and taken away", async () => {
        const source = `<booleanInput name="b"/><conditionalContent condition="$b"><problem>${RIGHT()}</problem></conditionalContent>${HALF}`;
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const doc = await shown(kind, source);
            for (const boolean of [true, false]) {
                await doc.submit(-1);
                const [input] = doc.all("booleanInput");
                await doc.act("booleanInput", input, "updateBoolean", {
                    boolean,
                });
            }
            await doc.submit(-1);
            sent[kind] = await doc.contexts();
        }
        expect(sent.cells.map(([, c]: any) => c.componentNumber)).toEqual([
            1, 2, 1,
        ]);
        expect(sent.cells).toEqual(sent.javascript);
    });

    /** A press of a check work is one submission: each answer it submits
     * tells the credit once all are in. JavaScript submits them one after
     * another, so all but its last tell a credit still being added to. */
    it.each(["a problem", "the document"])("%s's check work", async (whole) => {
        const source = `<problem sectionWideCheckWork>${RIGHT() + HALF}</problem>${RIGHT()}<section>${HALF}</section>`;
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const doc = await shown(kind, source);
            if (whole === "the document") {
                await doc.w.submitAllAnswers();
            } else {
                // A section of the tag `problem` on the cells core.
                const [problem] = doc.all(
                    kind === "cells" ? "section" : "problem",
                );
                await doc.act("problem", problem, "submitAllAnswers");
            }
            sent[kind] = await doc.contexts();
        }
        const { javascript, cells } = sent;
        const numbers = (sent: any[]) =>
            sent.map(([type, c]) => [type, c.componentNumber]);
        expect(numbers(cells)).toEqual(numbers(javascript));
        // The press's own event, which counts toward no item.
        expect(cells[0]).toEqual(javascript[0]);
        expect(cells.at(-1)).toEqual(javascript.at(-1));
        const doc = javascript.at(-1)[1].docCreditAchieved;
        const items = new Map<number, number>(
            javascript.map(([, c]: any) => [
                c.componentNumber,
                c.componentCreditAchieved,
            ]),
        );
        for (const [, c] of cells.slice(1)) {
            expect(c.docCreditAchieved).toBe(doc);
            expect(c.componentCreditAchieved).toBe(
                items.get(c.componentNumber),
            );
        }
    });

    it.each([
        "section",
        "subsection",
        "problem",
        "exercise",
        "part",
        "activity",
        "objectives",
        "aside",
    ])("a <%s>'s check work is told by its tag", async (tag) => {
        const source = `<${tag} sectionWideCheckWork>${RIGHT()}</${tag}>`;
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const doc = await shown(kind, source);
            const [container] =
                kind === "cells" && tag !== "aside"
                    ? doc.all("section")
                    : doc.all(tag);
            await doc.act(tag, container, "submitAllAnswers");
            sent[kind] = await doc.contexts();
        }
        expect(sent.cells).toEqual(sent.javascript);
    });

    it.each(Object.keys(ITEMS))("each answer of %s", async (name) => {
        const sent: any = {};
        for (const kind of ["javascript", "cells"] as const) {
            const doc = await shown(kind, ITEMS[name]);
            const { root } = doc;
            const answers: number[] = [];
            const visit = (n: any) => {
                if (n?.name === "answer") answers.push(n.data.id);
                for (const c of n?.children ?? []) {
                    if (c?.id !== undefined) visit(root.elements[c.id]);
                }
            };
            visit(root);
            for (const id of answers.reverse()) {
                await doc.act("answer", id, "submitAnswer");
            }
            sent[kind] = await doc.contexts();
        }
        expect(sent.javascript.length).toBeGreaterThan(0);
        // The two add the document's credit up in their own order.
        const rounded = (contexts: any[]) =>
            contexts.map(([type, c]) => [
                type,
                { ...c, docCreditAchieved: +c.docCreditAchieved.toFixed(12) },
            ]);
        expect(rounded(sent.cells)).toEqual(rounded(sent.javascript));
    });
});
