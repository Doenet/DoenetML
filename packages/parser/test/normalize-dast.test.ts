import { describe, expect, it } from "vitest";
import util from "util";
import { lezerToDast } from "../src/lezer-to-dast";
import { toXml } from "../src/dast-to-xml/dast-util-to-xml";
import { normalizeDocumentDast } from "../src/dast-normalize/normalize-dast";
import { extractDastErrors } from "../src";
import type { DastElement, DastMacro } from "../src/types";

const origLog = console.log;
console.log = (...args) => {
    origLog(...args.map((x) => util.inspect(x, false, 10, true)));
};

describe("Normalize dast", async () => {
    it("makes up the names a reference asks for, and no other", () => {
        const normalized = (source: string) =>
            toXml(normalizeDocumentDast(lezerToDast(source), "referenced"));
        for (const [source, expected] of [
            [
                `<md><mrow>a</mrow><mrow>b</mrow></md><p>$_mrow2.latex</p>`,
                `<md><mrow>a</mrow><mrow name="_mrow2">b</mrow></md><p>$_mrow2.latex</p>`,
            ],
            [
                `<md><mrow>a</mrow></md><p>$_md1.latex</p>`,
                `<md name="_md1"><mrow>a</mrow></md><p>$_md1.latex</p>`,
            ],
            // one with a name of its own is counted and keeps it
            [
                `<number>1</number><number name="x">2</number><number>3</number><p>$_number2 $_number3</p>`,
                `<number>1</number><number name="x">2</number><number name="_number3">3</number><p>$_number2 $_number3</p>`,
            ],
            [
                `<group name="g"><number>1</number></group><p>$g._number1</p>`,
                `<group name="g"><number name="_number1">1</number></group><p>$g._number1</p>`,
            ],
            [
                `<curve through="(1,2) (3,4)" /><p>$_curve1.splineForm</p>`,
                `<curve through="(1,2) (3,4)" name="_curve1" /><p>$_curve1.splineForm</p>`,
            ],
            // without a reference so written nothing is named
            [
                `<number>1</number><p name="p">$p</p>`,
                `<number>1</number><p name="p">$p</p>`,
            ],
        ]) {
            expect(normalized(source)).toEqual(
                `<document>${expected}</document>`,
            );
        }
    });

    it("gives a fraction input its two boxes, unless it is made from another", () => {
        expect(
            toXml(normalizeDocumentDast(lezerToDast(`<fractionInput/>`))),
        ).toEqual(
            `<document><fractionInput><_fractionInputComponent part="numerator" /><_fractionInputComponent part="denominator" /></fractionInput></document>`,
        );
        // its source's boxes come with it (#2614 item 3)
        for (const attribute of ["extend", "copy", "copyWithState"]) {
            expect(
                toXml(
                    normalizeDocumentDast(
                        lezerToDast(`<fractionInput ${attribute}="$f"/>`),
                    ),
                ),
            ).toEqual(
                `<document><fractionInput ${attribute}="$f" /></document>`,
            );
        }
    });
    it("wraps a field's bare expression in a <function> child", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(`<slopeField>y - x</slopeField>`),
        );
        expect(toXml(dast)).toEqual(
            `<document><slopeField><function variables="x y">y - x</function></slopeField></document>`,
        );
    });
    it("moves a field's variables onto the <function> it wraps", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(
                `<vectorField variables="$v1 $v2">($v2,-$v1)</vectorField>`,
            ),
        );
        // The references are carried over untouched, so they resolve against
        // whatever names them rather than being read here.
        expect(toXml(dast)).toEqual(
            `<document><vectorField><function variables="$v1 $v2">($v2,-$v1)</function></vectorField></document>`,
        );
    });
    it("moves a field's variables however it was capitalized", () => {
        // Attribute names are matched case-insensitively when the components
        // are built, so one left behind here would name nothing while the
        // wrapper defaulted to `x y` and `s - t` came out NaN everywhere.
        const dast = normalizeDocumentDast(
            lezerToDast(`<slopeField VARIABLES="s t">s - t</slopeField>`),
        );
        expect(toXml(dast)).toEqual(
            `<document><slopeField><function variables="s t">s - t</function></slopeField></document>`,
        );
    });
    it("warns that a field's variables are ignored beside an explicit <function> child", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(
                `<slopeField variables="s t"><function variables="u v">u-v</function></slopeField>`,
            ),
        );
        // The child is used as it stands, and the attribute stays where it was
        // written rather than being quietly deleted along with its meaning.
        expect(toXml(dast)).toContain(`<slopeField variables="s t">`);
        expect(toXml(dast)).toContain(
            `<function variables="u v">u-v</function>`,
        );

        const warnings = extractDastErrors(dast).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                error_type: "warning",
                code: "doenet-w0124",
                args: { component: "slopeField", reason: "function-child" },
            },
        ]);
        expect(warnings[0].message).toContain(
            "which names its own variables, so `variables` is ignored",
        );
    });
    it("warns that a field's variables are ignored when it has no expression", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(`<vectorField variables="u v" />`),
        );
        const warnings = extractDastErrors(dast).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                error_type: "warning",
                code: "doenet-w0124",
                args: { component: "vectorField", reason: "no-expression" },
            },
        ]);
    });
    it("does not warn about a field's variables when it uses them", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(`<slopeField variables="s t">s - t</slopeField>`),
        );
        expect(
            extractDastErrors(dast).filter(
                (error) => error.error_type === "warning",
            ),
        ).toEqual([]);
    });
    it("leaves a field's label child outside the <function> it wraps", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(`<slopeField>y - x<label>hi</label></slopeField>`),
        );
        expect(toXml(dast)).toEqual(
            `<document><slopeField><function variables="x y">y - x</function><label>hi</label></slopeField></document>`,
        );
    });
    it("keeps a field's set-aside child on the side it was written", () => {
        // The line breaks matter: the whitespace around the expression is
        // swallowed into the wrapper, so the wrapper has to land where the
        // expression is rather than where the first swallowed child was.
        const dast = normalizeDocumentDast(
            lezerToDast(
                `<slopeField>\n<label>hi</label>\ny - x\n</slopeField>`,
            ),
        );
        expect(toXml(dast)).toEqual(
            `<document><slopeField><label>hi</label><function variables="x y">\n\ny - x\n</function></slopeField></document>`,
        );
    });
    it("does not give a field a <function> when it has no expression", () => {
        const dast = normalizeDocumentDast(
            lezerToDast(`<slopeField>   </slopeField>`),
        );
        expect(toXml(dast)).toEqual(
            `<document><slopeField>   </slopeField></document>`,
        );
    });
    it("wraps in a <document> tag", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = `<p>hi</p>`;
        dast = lezerToDast(source);
        expect(normalizeDocumentDast(dast)).toMatchObject({
            type: "root",
            children: [{ type: "element", name: "document" }],
        });
    });
    it("removes leading and trailing whitespace", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = `  <p>hi</p>  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><p>hi</p></document>",
        );

        source = `  ho <p>hi</p> there  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document>ho <p>hi</p> there</document>",
        );
    });
    it("removes xml instructions and doctypes", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = ` <? foo ?> <p>hi</p>  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><p>hi</p></document>",
        );

        source = `<!doctype html> <p>hi</p>  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><p>hi</p></document>",
        );
    });
    it("removes comments", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = ` <!-- foo --> <p>hi</p>  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><p>hi</p></document>",
        );

        source = ` <p><!-- bar -->hi</p>  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><p>hi</p></document>",
        );
    });
    it("converts CDATA to text", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = `<![CDATA[foo]]><p>hi</p>`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document>foo<p>hi</p></document>",
        );

        source = `<section><![CDATA[foo]]><p>hi</p></section>`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><division type="section">foo<p>hi</p><_dynamicChildren /></division></document>',
        );
    });
    it("marks dynamic children that are postponed with their parent", () => {
        function getDynamicChildrenAttributes(source: string) {
            const dast = lezerToDast(source);
            const normalized = normalizeDocumentDast(dast);
            const document = normalized.children[0] as DastElement;
            const section = document.children[0] as DastElement;
            const dynamicChildren = section.children.find(
                (child): child is DastElement =>
                    child.type === "element" &&
                    child.name === "_dynamicChildren",
            );
            expect(dynamicChildren).toBeDefined();
            return dynamicChildren!.attributes;
        }

        expect(
            getDynamicChildrenAttributes(
                `<aside postponeRendering><title>Hint</title><p>Secret.</p></aside>`,
            ).deferUntilParentRendered,
        ).toMatchObject({
            type: "attribute",
            name: "deferUntilParentRendered",
            children: [{ type: "text", value: "true" }],
        });

        expect(
            getDynamicChildrenAttributes(
                `<aside><title>Hint</title><p>Already created.</p></aside>`,
            ),
        ).not.toHaveProperty("deferUntilParentRendered");
    });
    it("preserves existing document tag", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = `  <document id="foo">   <p>hi</p>  </document>  `;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            `<document id="foo"><p>hi</p></document>`,
        );
    });
    it("converts xml:id to name", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = `<p xml:id="foo-bar">hi</p>`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><p name="foo-bar">hi</p></document>',
        );
    });
    it("converts xref ref to dollar-sign form", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = `<xref ref="$(foo-bar)" />`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><xref ref="$(foo-bar)" /></document>',
        );

        source = `<xref ref="foo-bar" />`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><xref ref="$(foo-bar)" /></document>',
        );
    });

    it("migrates deprecated selectPrimeNumbers minValue/maxValue attributes", () => {
        const source = `<selectPrimeNumbers minValue="5" maxValue="19" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><selectPrimeNumbers from="5" to="19" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );

        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `minValue` on `<selectPrimeNumbers>` is deprecated; use `from` instead.",
            },
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `maxValue` on `<selectPrimeNumbers>` is deprecated; use `to` instead.",
            },
        ]);
    });

    it("prefers canonical selectPrimeNumbers attributes when deprecated and new names coexist", () => {
        const source = `<selectPrimeNumbers minValue="5" from="7" maxValue="19" to="17" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><selectPrimeNumbers from="7" to="17" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `minValue` on `<selectPrimeNumbers>` is deprecated and ignored because `from` is also specified.",
            },
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `maxValue` on `<selectPrimeNumbers>` is deprecated and ignored because `to` is also specified.",
            },
        ]);
        expect(warnings?.[0].position).toBeDefined();
    });

    it("migrates deprecated samplePrimeNumbers minValue/maxValue attributes", () => {
        const source = `<samplePrimeNumbers minValue="5" maxValue="19" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><samplePrimeNumbers from="5" to="19" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );

        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `minValue` on `<samplePrimeNumbers>` is deprecated; use `from` instead.",
            },
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `maxValue` on `<samplePrimeNumbers>` is deprecated; use `to` instead.",
            },
        ]);
    });

    it("prefers canonical samplePrimeNumbers attributes when deprecated and new names coexist", () => {
        const source = `<samplePrimeNumbers minValue="5" from="7" maxValue="19" to="17" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><samplePrimeNumbers from="7" to="17" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `minValue` on `<samplePrimeNumbers>` is deprecated and ignored because `from` is also specified.",
            },
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `maxValue` on `<samplePrimeNumbers>` is deprecated and ignored because `to` is also specified.",
            },
        ]);
        expect(warnings?.[0].position).toBeDefined();
    });

    it("drops deprecated description attributes", () => {
        const source = `<description aggregateScores weight="2">hello</description>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            "<document><description>hello</description></document>",
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `aggregateScores` on `<description>` is deprecated and ignored.",
            },
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `weight` on `<description>` is deprecated and ignored.",
            },
        ]);
        expect(warnings?.[0].position).toBeDefined();
    });

    it("drops deprecated shortDescription attributes", () => {
        const source = `<shortDescription draggable layer="2">hi</shortDescription>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            "<document><shortDescription>hi</shortDescription></document>",
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `draggable` on `<shortDescription>` is deprecated and ignored.",
            },
            {
                type: "error",
                error_type: "warning",
                message:
                    "[deprecation] Attribute `layer` on `<shortDescription>` is deprecated and ignored.",
            },
        ]);
    });

    it("drops the deprecated odeSystem renderMode attribute", () => {
        const source = `<odeSystem renderMode="display">x</odeSystem>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            "<document><odeSystem>x</odeSystem></document>",
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toHaveLength(1);
        expect(warnings[0].message).toContain(
            "[deprecation] Attribute `renderMode` on `<odeSystem>` is deprecated and ignored.",
        );
    });

    it("drops modifyIndirectly from any component, suggesting fixed and disabled", () => {
        const source = `<mathInput name="x" modifyIndirectly="false"/><point ModifyIndirectly>($x, 1)</point>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><mathInput name="x" /><point>($x, 1)</point></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                type: "error",
                error_type: "warning",
                code: "doenet-w0177",
                args: { component: "mathInput" },
                message:
                    "[deprecation] Attribute `modifyIndirectly` on `<mathInput>` is deprecated and ignored. To keep the components that use this value from changing it, add `fixed` to them. To keep users from changing an input, use `disabled`.",
            },
            {
                type: "error",
                error_type: "warning",
                code: "doenet-w0177",
                args: { component: "point" },
            },
        ]);
        expect(warnings[0].position).toBeDefined();
    });

    it("rewrites each typed list tag to a <list> of its type, with a deprecation warning", () => {
        const source = `<mathList name="ml">1 2</mathList><numberList>1</numberList><textList>a</textList><booleanList>true</booleanList><pointList>(1,2)</pointList><vectorList>(1,2)</vectorList><intervalList>(1,2)</intervalList><tupleList>(1,2)</tupleList>`;
        const normalized = normalizeDocumentDast(lezerToDast(source));

        expect(toXml(normalized)).toEqual(
            '<document><list type="math" name="ml">1 2</list><list type="number">1</list><list type="text">a</list><list type="boolean">true</list><list type="point">(1,2)</list><list type="vector">(1,2)</list><list type="interval">(1,2)</list><list type="math">(1,2)</list></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings.map((w) => w.args)).toEqual(
            [
                ["mathList", "math"],
                ["numberList", "number"],
                ["textList", "text"],
                ["booleanList", "boolean"],
                ["pointList", "point"],
                ["vectorList", "vector"],
                ["intervalList", "interval"],
                ["tupleList", "math"],
            ].map(([tag, type]) => ({ tag, type, extend: "false" })),
        );
        expect(warnings[0]).toMatchObject({
            code: "doenet-w0267",
            message:
                '[deprecation] `<mathList>` is deprecated; use `<list type="math">` instead.',
        });
        // at the tag
        expect(warnings[0].position?.start.offset).toBe(0);
        expect(warnings[0].position?.end.offset).toBe(
            source.indexOf("</mathList>") + "</mathList>".length,
        );
    });

    it("rewrites a typed list tag with a copy to a <list> of its type, and one with an extend to a <list> with no type", () => {
        const source = `<mathList copy="$a" /><pointList extend="$b" /><textList Extend="$c" type="text" />`;
        const normalized = normalizeDocumentDast(lezerToDast(source));

        expect(toXml(normalized)).toEqual(
            '<document><list type="math" copy="$a" /><list extend="$b" /><list extend="$c" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(
            warnings
                .filter((w) => w.code === "doenet-w0267")
                .map((w) => [w.args, w.message]),
        ).toEqual([
            [
                { tag: "mathList", type: "math", extend: "false" },
                '[deprecation] `<mathList>` is deprecated; use `<list type="math">` instead.',
            ],
            [
                {
                    tag: "pointList",
                    type: "point",
                    extend: "true",
                    source: "$b",
                },
                '[deprecation] `<pointList>` is deprecated; use `<list>` instead, which takes its type from the list it extends. To make a list from something that isn\'t a list, write `<list type="point">$b</list>`.',
            ],
            [
                { tag: "textList", type: "text", extend: "true", source: "$c" },
                '[deprecation] `<textList>` is deprecated; use `<list>` instead, which takes its type from the list it extends. To make a list from something that isn\'t a list, write `<list type="text">$c</list>`.',
            ],
        ]);
    });

    it("drops the section attributes a cascade no longer has", () => {
        const source = `<cascade name="c" boxed weight="2" forceIndividualAnswerColoring hideFutureSections><p>x</p></cascade>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><cascade name="c" hideFutureSections="true"><p>x</p></cascade></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings.map((x) => x.message).sort()).toEqual([
            "[deprecation] Attribute `boxed` on `<cascade>` is deprecated and ignored.",
            "[deprecation] Attribute `forceIndividualAnswerColoring` on `<cascade>` is deprecated and ignored.",
            "[deprecation] Attribute `weight` on `<cascade>` is deprecated and ignored.",
        ]);
    });

    it("keeps non-deprecated attributes when dropping deprecated ones", () => {
        const source = `<description name="d" aggregateScores>hello</description>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><description name="d">hello</description></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toHaveLength(1);
        expect(warnings[0].message).toContain(
            "[deprecation] Attribute `aggregateScores` on `<description>` is deprecated and ignored.",
        );
    });

    it("drops deprecated attributes regardless of case", () => {
        // DoenetML matches attribute names case-insensitively; the deprecation
        // pass must too, or `<description WeIgHt>` would slip through and
        // hard-error after `weight` is removed from <description>.
        const source = `<description WeIgHt="2" AGGREGATESCORES>hello</description>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            "<document><description>hello</description></document>",
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        // Warnings come out in registry-iteration order (aggregateScores
        // listed before weight), not source order.
        expect(warnings).toMatchObject([
            {
                message:
                    "[deprecation] Attribute `aggregateScores` on `<description>` is deprecated and ignored.",
            },
            {
                message:
                    "[deprecation] Attribute `weight` on `<description>` is deprecated and ignored.",
            },
        ]);
    });

    it("drops renamed scored-section coloring attributes on description", () => {
        const source = `<description forceIndividualAnswerColoring>hello</description>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            "<document><description>hello</description></document>",
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings.map((x) => x.message).sort()).toEqual([
            "[deprecation] Attribute `forceIndividualAnswerColoring` on `<description>` is deprecated and ignored.",
        ]);
    });

    it("renames submitLabelNoCorrectness to submitLabel (#349)", () => {
        // On an answer and on a scored section; where both are written,
        // `submitLabel` is kept and the retired one dropped.
        const source = `<answer submitLabelNoCorrectness="Guess">x</answer><p submitLabelNoCorrectness="Go">y</p><answer submitLabel="Hit it!" submitLabelNoCorrectness="Guess">z</answer>`;
        const normalized = normalizeDocumentDast(lezerToDast(source));

        expect(toXml(normalized)).toEqual(
            '<document><answer submitLabel="Guess">x</answer><p submitLabel="Go">y</p><answer submitLabel="Hit it!">z</answer></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings.map((x) => x.message)).toEqual([
            "[deprecation] Attribute `submitLabelNoCorrectness` is deprecated; use `submitLabel` instead.",
            "[deprecation] Attribute `submitLabelNoCorrectness` is deprecated; use `submitLabel` instead.",
            "[deprecation] Attribute `submitLabelNoCorrectness` is deprecated and ignored because `submitLabel` is also specified.",
        ]);
    });

    it("renames submitLabelNoCorrectness on the tags that take it from a div or a scored block", () => {
        const tags = [
            "statement",
            "introduction",
            "conclusion",
            "cascadeMessage",
            "pretzel",
        ];
        const source = tags
            .map((tag) => `<${tag} submitLabelNoCorrectness="Go"/>`)
            .join("");
        const normalized = normalizeDocumentDast(lezerToDast(source));

        const xml = toXml(normalized);
        for (const tag of tags) {
            expect(xml).toContain(`<${tag} submitLabel="Go"`);
        }
        expect(xml).not.toContain("submitLabelNoCorrectness");
    });

    it("renames deprecated attributes regardless of case", () => {
        const source = `<selectPrimeNumbers MINvalue="5" maxVALUE="19" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><selectPrimeNumbers from="5" to="19" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            {
                message:
                    "[deprecation] Attribute `minValue` on `<selectPrimeNumbers>` is deprecated; use `from` instead.",
            },
            {
                message:
                    "[deprecation] Attribute `maxValue` on `<selectPrimeNumbers>` is deprecated; use `to` instead.",
            },
        ]);
    });

    it("detects rename conflicts case-insensitively", () => {
        // `MinValue` and `From` refer to the same canonical attribute; the
        // deprecated form must be dropped with a conflict warning, not silently
        // co-exist with the canonical form. (`From` is given its spelling,
        // `from`, first, with a warning of its own: NAMES-1.1.)
        const source = `<selectPrimeNumbers MinValue="5" From="7" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        expect(toXml(normalized)).toEqual(
            '<document><selectPrimeNumbers from="7" /></document>',
        );

        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings).toMatchObject([
            { code: "doenet-w0197" },
            {
                message:
                    "[deprecation] Attribute `minValue` on `<selectPrimeNumbers>` is deprecated and ignored because `from` is also specified.",
            },
        ]);
    });

    it("corrects the case of name, extend, copy and copyWithState on a tag the schema doesn't list", () => {
        // NAMES-1.1: every tag has these four, and the resolver reads them before
        // the core could correct them. Other attributes of such a tag are
        // left as written, for the core.
        const source = `<h Name="a" Copy="$b" Hide /><foo Extend="$c" CopyWithState="$d" />`;
        const normalized = normalizeDocumentDast(lezerToDast(source));

        expect(toXml(normalized)).toEqual(
            '<document><h name="a" copy="$b" Hide="true" /><foo extend="$c" copyWithState="$d" /></document>',
        );
        const warnings = extractDastErrors(normalized).filter(
            (error) => error.error_type === "warning",
        );
        expect(warnings.map((w) => w.code)).toEqual([
            "doenet-w0197",
            "doenet-w0197",
            "doenet-w0197",
            "doenet-w0197",
        ]);
    });

    it("Sugars in repeat template and _repeatSetup children", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        // nothing added with no valueName or indexName
        source = "<repeat>x</repeat>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><repeat>x</repeat></document>",
        );

        // with valueName
        source = "<repeat valueName='q'>x</repeat>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><repeat valueName="q">x<_repeatSetup><_placeholder name="q" /></_repeatSetup></repeat></document>',
        );

        // with indexName
        source = "<repeat indexName='i'>x</repeat>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><repeat indexName="i">x<_repeatSetup><integer name="i" /></_repeatSetup></repeat></document>',
        );

        // with valueName and indexName
        source = "<repeat valueName='v' indexName='j'>x</repeat>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><repeat valueName="v" indexName="j">x<_repeatSetup><_placeholder name="v" /><integer name="j" /></_repeatSetup></repeat></document>',
        );
    });

    it("Sugars in cases of conditionalContent", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        // nothing changed with just case
        source =
            '<conditionalContent><case condition="a">b</case></conditionalContent>';
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><conditionalContent><case condition="a"><group>b</group></case></conditionalContent></document>',
        );

        // else changes to cases
        source =
            '<conditionalContent><case condition="a">b</case><else>c</else></conditionalContent>';
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><conditionalContent><case condition="a"><group>b</group></case><case><group>c</group></case></conditionalContent></document>',
        );

        // with no else/cases, we add a single case
        source = '<conditionalContent condition="a">b</conditionalContent>';
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><conditionalContent><case _madeBySugar="true" condition="a"><group>b</group></case></conditionalContent></document>',
        );
    });

    it("Leaves a conditionalContent or repeat written with extend, or a childless copy, as written", () => {
        // An extend takes no content of its own, so the sugar is skipped,
        // so that what is written on it is reported as written, and a bare
        // one has no generated child (#2404).
        for (const [source, expected] of [
            [
                '<conditionalContent extend="$c" />',
                '<document><conditionalContent extend="$c" /></document>',
            ],
            [
                '<conditionalContent extend="$c" condition="a">b</conditionalContent>',
                '<document><conditionalContent extend="$c" condition="a">b</conditionalContent></document>',
            ],
            [
                // in another case, given its spelling first (NAMES-1.1)
                '<conditionalContent Extend="$c"><else>b</else></conditionalContent>',
                '<document><conditionalContent extend="$c"><else>b</else></conditionalContent></document>',
            ],
            [
                "<repeat extend='$r' valueName='v' indexName='i' />",
                '<document><repeat extend="$r" valueName="v" indexName="i" /></document>',
            ],
            [
                "<repeatForSequence extend='$r' valueName='v' />",
                '<document><repeatForSequence extend="$r" valueName="v" /></document>',
            ],
            // a copy with content of its own is sugared as before
            [
                '<conditionalContent copy="$c" condition="a">b</conditionalContent>',
                '<document><conditionalContent copy="$c"><case _madeBySugar="true" condition="a"><group>b</group></case></conditionalContent></document>',
            ],
            // A copy with none keeps its `condition`, which is the condition
            // of its source's one case, rather than adding an empty case of
            // its own (#2217).
            [
                '<conditionalContent copy="$c" condition="a" />',
                '<document><conditionalContent copy="$c" condition="a" /></document>',
            ],
            [
                '<conditionalContent copyWithState="$c" condition="a"> </conditionalContent>',
                '<document><conditionalContent copyWithState="$c" condition="a"> </conditionalContent></document>',
            ],
        ]) {
            const dast = lezerToDast(source);
            expect(toXml(normalizeDocumentDast(dast)), source).toEqual(
                expected,
            );
        }
    });

    it("Wraps a point in a list of vectors in a vector", () => {
        for (const [source, expected] of [
            // a point written in a list of vectors, which a vector list
            // would leave out, read as `<vector>` reads it
            [
                `<list type="vector"><point>(1,2)</point> (3,4)</list>`,
                `<document><list type="vector"><vector><point>(1,2)</point></vector> (3,4)</list></document>`,
            ],
            // the text and references around it kept as written
            [
                `<list type="vector">$a, <point>(1,2)</point>, ($b, 3)</list>`,
                `<document><list type="vector">$a, <vector><point>(1,2)</point></vector>, ($b, 3)</list></document>`,
            ],
            // a type in another letter case, applied by the core
            [
                `<list type="Vector"><point>(1,2)</point></list>`,
                `<document><list type="Vector"><vector><point>(1,2)</point></vector></list></document>`,
            ],
        ]) {
            expect(
                toXml(normalizeDocumentDast(lezerToDast(source))),
                source,
            ).toEqual(expected);
        }
    });

    it("Leaves a list with a type alone when the list it is made reads its entries", () => {
        for (const source of [
            // references alone, whatever their type
            `<list type="vector">$P (3,4)</list>`,
            `<list type="point">$mi, $Q</list>`,
            // components of its type, or of another type the typed list
            // reads as its tag does
            `<list type="vector"><vector>(1,2)</vector> <math>(3,4)</math></list>`,
            `<list type="point"><math>(1,2)</math> <vector>(3,4)</vector></list>`,
            `<list type="math"><number>1</number> <text>x</text></list>`,
            `<list type="text"><math>x</math> <boolean>true</boolean></list>`,
            `<list type="boolean"><number>1</number> true</list>`,
            // text with references, which the list reads itself
            `<list type="point">($a, 3) (3,4)</list>`,
            // a component with no conversion, an error the core reports
            `<list type="point"><text>a</text></list>`,
            // no type, or a type of no wrapped tag
            `<list><point>(1,2)</point> $a+1</list>`,
            `<list type="polygon"><triangle/></list>`,
            `<list type="content"><p>a</p></list>`,
        ]) {
            expect(
                toXml(normalizeDocumentDast(lezerToDast(source))),
                source,
            ).toEqual(`<document>${toXml(lezerToDast(source))}</document>`);
        }
    });

    it("Gives the wrapper of a list entry the position of what it wraps", () => {
        const source = `<list type="vector">(3,4) <point>(1,2)</point></list>`;
        const list = (
            normalizeDocumentDast(lezerToDast(source))
                .children[0] as DastElement
        ).children[0] as DastElement;
        const wrapper = list.children[1] as DastElement;
        expect(wrapper.name).toEqual("vector");
        expect(
            source.slice(
                wrapper.position!.start.offset,
                wrapper.position!.end.offset,
            ),
        ).toEqual("<point>(1,2)</point>");
    });

    it("Sugars in options and component wrapper of select", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        // nothing changes if have options already
        source = "<select><option>$a</option><option>b</option></select>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><select><option>$a</option><option>b</option></select></document>",
        );

        // defaults to math
        source = "<select>$a b</select>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><select><option><math>$a</math></option><option><math>b</math></option></select></document>",
        );

        // set type to "text"
        source = `<select type="text">$a b</select>`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            `<document><select type="text"><option><text>$a</text></option><option><text>b</text></option></select></document>`,
        );

        // invalid type becomes "math"
        source = `<select type="bad">$a b</select>`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            `<document><select type="bad"><option><math>$a</math></option><option><math>b</math></option></select></document>`,
        );

        // parentheses prevent a split
        source = `<select> ($a b (c - $$f(x)) ) d$e</select>`;
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            `<document><select><option><math>($a b (c - $$f(x)) )</math></option><option><math>d$e</math></option></select></document>`,
        );
    });

    it("Invalidly named elements get replaced with <_error>", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        source = "<_foo />";
        dast = lezerToDast(source);
        expect(extractDastErrors(normalizeDocumentDast(dast))).toMatchObject([
            {
                message: `Invalid component name "_foo". Names must start with a letter.`,
                type: "error",
            },
        ]);

        source = "<p name='_foo' />";
        dast = lezerToDast(source);
        expect(extractDastErrors(normalizeDocumentDast(dast))).toMatchObject([
            {
                message: `Invalid attribute name='_foo'. Names must start with a letter.`,
                type: "error",
            },
        ]);
    });

    it("Attributes whose names start with `_` are removed, with an error after the element", () => {
        // A leading `_` is kept for the attributes core sets itself, such as
        // the `_link` of a copy, so an author cannot write one.
        const source = `<p name="a" _link="true" title="t" _x="1">hi</p>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);
        expect(toXml(normalized)).toEqual(
            `<document><p name="a" title="t">hi</p></document>`,
        );
        expect(extractDastErrors(normalized)).toMatchObject([
            {
                code: "doenet-e0054",
                args: { attribute: "_link" },
                type: "error",
            },
            {
                code: "doenet-e0054",
                args: { attribute: "_x" },
                type: "error",
            },
        ]);
    });

    it("Errors about an element's attributes come in the order the attributes are written", () => {
        // An invalid `name` between two attributes starting with `_`
        const source = `<p _a="1" name="1st" _b="2">hi</p>`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);
        expect(toXml(normalized)).toEqual(`<document><p>hi</p></document>`);
        expect(extractDastErrors(normalized)).toMatchObject([
            { code: "doenet-e0054", args: { attribute: "_a" } },
            { code: "doenet-e0025", args: { name: "1st", reason: "start" } },
            { code: "doenet-e0054", args: { attribute: "_b" } },
        ]);
    });

    it("Adds error when answer type=videoWatched is missing video attribute", () => {
        const source = `<answer type="videoWatched" />`;
        const dast = lezerToDast(source);

        expect(extractDastErrors(normalizeDocumentDast(dast))).toMatchObject([
            {
                message:
                    "Answer with type videoWatched must have a video attribute",
                type: "error",
            },
        ]);
    });

    it("Sugars answer type=videoWatched with an award referencing the video", () => {
        const source = `<answer type="videoWatched" video="$v" />`;
        const dast = lezerToDast(source);
        const normalized = normalizeDocumentDast(dast);

        function findElementByName(node: any, name: string): any {
            if (node?.type === "element" && node.name === name) {
                return node;
            }
            if (!Array.isArray(node?.children)) {
                return undefined;
            }
            for (const child of node.children) {
                const found = findElementByName(child, name);
                if (found) {
                    return found;
                }
            }
            return undefined;
        }

        const answerElement = findElementByName(normalized, "answer");
        expect(answerElement).toBeDefined();

        const awardElement = answerElement.children.find(
            (child: any) => child.type === "element" && child.name === "award",
        );
        expect(awardElement).toBeDefined();

        expect(awardElement).toMatchObject({
            attributes: {
                credit: {
                    children: [
                        {
                            type: "macro",
                            path: [{ name: "v" }, { name: "fractionWatched" }],
                        },
                    ],
                },
            },
            children: [
                {
                    type: "element",
                    name: "when",
                    children: [{ type: "text", value: "true" }],
                },
            ],
        });
    });

    // See `postponeRenderSugar` in component-sugar/postponeRender.ts. For
    // `<solution>`/`<givenAnswer>` it always runs (unlike `<aside>`/`<proof>`
    // below, where it's conditional on `postponeRendering`).
    it("Sugars solution/givenAnswer into a _postponeRenderContainer", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        // content with no title gets wrapped
        source = "<solution><p>hi</p></solution>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><solution><_postponeRenderContainer><p>hi</p></_postponeRenderContainer></solution></document>",
        );

        // a leading title is hoisted out of the container
        source = "<solution><title>T</title><p>hi</p></solution>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><solution><title>T</title><_postponeRenderContainer><p>hi</p></_postponeRenderContainer></solution></document>",
        );

        // givenAnswer follows the same unconditional wrapping
        source = "<givenAnswer><p>hi</p></givenAnswer>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><givenAnswer><_postponeRenderContainer><p>hi</p></_postponeRenderContainer></givenAnswer></document>",
        );
    });

    // `<aside>`/`<proof>` both support dynamic children (see
    // COMPONENTS_WITH_DYNAMIC_CHILDREN in component-sugar/dynamicChildren.ts),
    // so a `<_dynamicChildren>` sibling is always appended regardless of
    // `postponeRendering`. What's conditional is only the postpone-render
    // wrapping, and whether `<_dynamicChildren>` gets a
    // `deferUntilParentRendered="true"` attribute (it does exactly when the
    // sibling `<_postponeRenderContainer>` is present, so the runtime knows
    // to defer creating these children until the parent renders).
    it("Sugars aside/proof into a _postponeRenderContainer only when postponeRendering is truthy", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        // no postponeRendering attribute: left untouched, no deferral flag
        source = "<aside><title>Hint</title><p>Secret.</p></aside>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><aside><title>Hint</title><p>Secret.</p><_dynamicChildren /></aside></document>",
        );

        // bare postponeRendering (no value) counts as truthy: wrapped, and
        // the attribute itself is normalized to postponeRendering="true"
        source =
            "<aside postponeRendering><title>Hint</title><p>Secret.</p></aside>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><aside postponeRendering="true"><title>Hint</title><_postponeRenderContainer><p>Secret.</p></_postponeRenderContainer><_dynamicChildren deferUntilParentRendered="true" /></aside></document>',
        );

        // postponeRendering="TRUE": still wrapped (case-insensitive)
        source = '<aside postponeRendering="TRUE"><p>x</p></aside>';
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><aside postponeRendering="TRUE"><_postponeRenderContainer><p>x</p></_postponeRenderContainer><_dynamicChildren deferUntilParentRendered="true" /></aside></document>',
        );

        // postponeRendering="false": explicitly opted out, left untouched
        source =
            '<aside postponeRendering="false"><title>Hint</title><p>Secret.</p></aside>';
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><aside postponeRendering="false"><title>Hint</title><p>Secret.</p><_dynamicChildren /></aside></document>',
        );

        // proof follows the same conditional branch as aside
        source = "<proof postponeRendering><p>Secret.</p></proof>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><proof postponeRendering="true"><_postponeRenderContainer><p>Secret.</p></_postponeRenderContainer><_dynamicChildren deferUntilParentRendered="true" /></proof></document>',
        );
    });

    // See `pretzelSugar` in component-sugar/pretzel.ts. All of a <pretzel>'s
    // children get wrapped in a single <_pretzelArranger>, and any <answer>
    // that is a direct child of a direct <problem> child is renamed to
    // <givenAnswer>.
    it("Sugars pretzel into a _pretzelArranger and renames nested answers to givenAnswer", () => {
        let source: string;
        let dast: ReturnType<typeof lezerToDast>;

        // an <answer> inside a direct <problem> child is renamed to <givenAnswer>.
        // The tree walk in normalize-dast.ts is pre-order and re-reads a node's
        // children after mutating them, so this renamed node is immediately
        // revisited and picks up givenAnswer's own postpone-render sugar too -
        // hence the (empty, since <answer/> had no children of its own) nested
        // <_postponeRenderContainer />, and <problem>'s own <_dynamicChildren />
        // (problem supports dynamic children independent of pretzel).
        source = "<pretzel><problem><answer/></problem></pretzel>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><pretzel><_pretzelArranger><problem><givenAnswer><_postponeRenderContainer /></givenAnswer><_dynamicChildren /></problem></_pretzelArranger></pretzel></document>",
        );

        // an <answer> not nested in a <problem> is left alone - the rename is
        // scoped to direct problem > answer pairs only, not all descendants
        source = "<pretzel><answer/></pretzel>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><pretzel><_pretzelArranger><answer /></_pretzelArranger></pretzel></document>",
        );

        // a mode attribute is forwarded onto the arranger
        source = '<pretzel mode="foo"><problem><answer/></problem></pretzel>';
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            '<document><pretzel mode="foo"><_pretzelArranger mode="foo"><problem><givenAnswer><_postponeRenderContainer /></givenAnswer><_dynamicChildren /></problem></_pretzelArranger></pretzel></document>',
        );

        // with no mode attribute, the arranger has none either
        source = "<pretzel><p>hi</p></pretzel>";
        dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><pretzel><_pretzelArranger><p>hi</p></_pretzelArranger></pretzel></document>",
        );
    });

    // Regression guard: addDynamicChildrenSugar only checks a node's *direct*
    // children for a <_postponeRenderContainer> before adding
    // deferUntilParentRendered (see component-sugar/dynamicChildren.ts). A
    // <solution> nested inside a <problem> produces its own container, but
    // it's not a direct child of <problem>, so <problem>'s <_dynamicChildren>
    // must stay unaffected (no deferUntilParentRendered attribute).
    it("Does not let an inner solution's postpone-render sugar affect an outer problem's dynamicChildren sugar", () => {
        const source = "<problem><solution><p>hi</p></solution></problem>";
        const dast = lezerToDast(source);
        expect(toXml(normalizeDocumentDast(dast))).toEqual(
            "<document><problem><solution><_postponeRenderContainer><p>hi</p></_postponeRenderContainer></solution><_dynamicChildren /></problem></document>",
        );
    });

    it("Adds error when answer type=videoWatched has non-reference video attribute", () => {
        const source = `<answer type="videoWatched" video="myVideo" />`;
        const dast = lezerToDast(source);

        expect(extractDastErrors(normalizeDocumentDast(dast))).toMatchObject([
            {
                message:
                    "Answer with type videoWatched must have video attribute that is a reference",
                type: "error",
            },
        ]);
    });

    describe("reaches inside a reference's index brackets", () => {
        // An index could only hold text and references until `gobblePropIndices`
        // began moving elements into one, so `visit` did not descend there. These
        // cover the `includePathIndices` option that lets normalization in.

        it("strips comments from an element written in an index", () => {
            const dast = normalizeDocumentDast(
                lezerToDast(`<p>$a[<number>1<!-- drop me --></number>]</p>`),
            );
            expect(toXml(dast)).toEqual(
                `<document><p>$a[<number>1</number>]</p></document>`,
            );
        });

        it("strips a comment written beside the element, and its whitespace", () => {
            // The parser leaves this one in so the pretty-printer can round-trip
            // it; removing it is this pass's job. Left in, the index would hold
            // two nodes instead of one and would not resolve — a comment, which
            // an author expects to be able to write anywhere, would silently
            // stop the index working.
            for (const source of [
                `<p>$a[<!-- which one --><n/>]</p>`,
                `<p>$a[ <!-- which one --> <n/> ]</p>`,
            ]) {
                const dast = normalizeDocumentDast(lezerToDast(source));
                expect(toXml(dast)).toEqual(
                    `<document><p>$a[<n />]</p></document>`,
                );
            }
        });

        it("expands an aliased element written in an index", () => {
            const dast = normalizeDocumentDast(
                lezerToDast(`<p>$a[<section>1</section>]</p>`),
            );
            // `<section>` is an alias for `<division type="section">`, so what
            // lands in the index is the expansion, not the name as written.
            // Asserted by what it contains rather than whole: the expansion
            // also picks up the component sugar a `<division>` gets anywhere
            // else, which is the point, but not what this test is pinning.
            const xml = toXml(dast);
            expect(xml).toContain(`<division type="section">`);
            expect(xml).not.toContain(`<section`);
        });

        it("strips a doctype written in an index", () => {
            // A doctype really can be written between the brackets at root
            // level, so the raw parse carries one and this pass takes it out.
            const raw: any = lezerToDast(`$a[<!DOCTYPE html><n/>]`);
            expect(
                raw.children[0].path[0].index[0].value.map((n: any) => n.type),
            ).toEqual(["doctype", "element"]);
            expect(
                toXml(
                    normalizeDocumentDast(
                        lezerToDast(`$a[<!DOCTYPE html><n/>]`),
                    ),
                ),
            ).toEqual(`<document>$a[<n />]</document>`);
        });

        it("strips a comment written as a function reference's argument", () => {
            // A function reference's arguments are nobody's children either, so
            // the filter has to reach them too. Left in, the comment does not
            // fail to deserialize — the core's text node carries its tag but
            // does not check it — so the comment's own words arrive as content
            // and render.
            const dast = normalizeDocumentDast(
                lezerToDast(`<p>$$f(<!-- c --><math>3</math>)</p>`),
            );
            expect(toXml(dast)).toEqual(
                `<document><p>$$f(<math>3</math>)</p></document>`,
            );
            // The parse keeps it, so the pretty-printer still round-trips.
            expect(
                toXml(lezerToDast(`<p>$$f(<!-- c --><math>3</math>)</p>`)),
            ).toContain(`<!-- c -->`);
        });

        it("collects an error from a function reference's element argument", () => {
            // A function reference's arguments are no more anybody's children
            // than an index's contents are, so the error there needs collecting
            // too or the language server never shows it.
            const errors = extractDastErrors(
                normalizeDocumentDast(
                    lezerToDast(
                        `<p>$$f(<b><number name="1st">1</number></b>)</p>`,
                    ),
                ),
            );
            expect(errors).toMatchObject([{ code: "doenet-e0025" }]);
        });

        it("validates every invalid element in an index, not just the first", () => {
            // Reporting one removes it from the index's `value`, so the next
            // shifts into that slot. The walk has to be told to resume there
            // rather than stepping over it.
            const dast = normalizeDocumentDast(
                lezerToDast(`<p>$a[<_bad/><_alsoBad/>]</p>`),
            );
            const errors = extractDastErrors(dast);
            expect(errors).toMatchObject([
                { code: "doenet-e0024" },
                { code: "doenet-e0024" },
            ]);
        });

        it("validates a name written on an element in an index", () => {
            // The `_error` is reported from the nearest element rather than
            // from the index's own `value`, which holds only text, references
            // and elements — an `_error` carried into one is a deserialization
            // failure in the core rather than a diagnostic.
            const dast = normalizeDocumentDast(
                lezerToDast(`<p>$a[<number name="1st">1</number>]</p>`),
            );
            expect(extractDastErrors(dast)).toMatchObject([
                { type: "error", code: "doenet-e0025" },
            ]);
            const p = (dast.children[0] as DastElement).children[0];
            expect(p).toMatchObject({
                name: "p",
                children: [{ type: "macro" }, { type: "error" }],
            });
            // The element itself stays in the index — only its name was
            // invalid, and that has been removed — so the index still resolves.
            const reference = (p as DastElement).children[0] as DastMacro;
            expect(reference.path[0].index[0].value).toMatchObject([
                { type: "element", name: "number", attributes: {} },
            ]);
        });

        it("collects an error from inside an element written in an index", () => {
            // Here the error does belong where it was put — a `children` array
            // inside the index element — so what the index's own `value` needs
            // is a collector that descends into it.
            const dast = normalizeDocumentDast(
                lezerToDast(
                    `<p>$a[<indexOf><number name="1st">1</number></indexOf>]</p>`,
                ),
            );
            expect(extractDastErrors(dast)).toMatchObject([
                { type: "error", code: "doenet-e0025" },
            ]);
        });

        it("does not leave an element with an invalid component name in an index", () => {
            // The element cannot be replaced by the `_error` where it sits, so
            // it is lifted out and the error is reported from the nearest
            // element. An empty index reads as any other index that resolves to
            // nothing.
            const dast = normalizeDocumentDast(
                lezerToDast(`<p>$a[<_weird>1</_weird>]</p>`),
            );
            expect(extractDastErrors(dast)).toMatchObject([
                { type: "error", code: "doenet-e0024" },
            ]);
            expect(toXml(dast)).toEqual(`<document><p>$a[]</p></document>`);
        });
    });
});
