import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { principle } from "../principles/principle";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * `<variantControl>` never stops the document (DIAGNOSTICS-2.5, D47 decision 1,
 * Doenet/DoenetML#2579). What it can't follow is an error at the attribute,
 * with a fallback, and the document loads:
 * - names that exclude every variant: every variant is included (`e0087`);
 * - a name repeated in `variantNames`: the first is kept (`e0086`);
 * - an empty `variantsToInclude`: ignored (`e0072`);
 * - a reference in any of its attributes: ignored (`e0085`), as variants are
 *   decided before a reference can be read.
 *
 * And a section's `<variantControl>` is followed in a document without
 * unique variants.
 */
async function load(
    doenetML: string,
    {
        componentName = "_document1",
        requestedVariantIndex,
    }: { componentName?: string; requestedVariantIndex?: number } = {},
) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
        requestedVariantIndex,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const { errors, warnings } = getDiagnosticsByType(core);
    const sharedParameters =
        stateVariables[await resolvePathToNodeIdx(componentName)]
            .sharedParameters;
    return {
        variants: sharedParameters.allPossibleVariants,
        variantName: sharedParameters.variantName,
        errors,
        warnings,
        stateVariables,
        resolvePathToNodeIdx,
    };
}

// enough unique variants that they don't limit the variants named
const select = `<selectFromSequence name="n" length="100000" />`;

describe("variantControl fallbacks @group1", async () => {
    describe(
        "names that exclude every variant",
        { tags: principle("DIAGNOSTICS-2.5", "CHOICES-2.9") },
        () => {
            it(
                "variantsToExclude names every variant: every variant is included",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="2" variantsToExclude="a b" />
${select}
`);
                    expect(variants).eqls(["a", "b"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0087");
                    expect(errors[0].message).eq(
                        "`variantsToExclude` excludes every variant of this document, which leaves none. Every variant is included.",
                    );
                    // at the attribute
                    expect(errors[0].position?.start.line).eq(2);
                    expect(errors[0].position?.start.column).eq(33);
                },
            );

            it(
                "variantsToExclude excludes what variantsToInclude names: every variant is included",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="3" variantsToInclude="a" variantsToExclude="A" />
${select}
`);
                    expect(variants).eqls(["a", "b", "c"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0087");
                    expect(errors[0].message).eq(
                        "`variantsToExclude` excludes every variant of this document that `variantsToInclude` names, which leaves none. Every variant is included.",
                    );
                    expect(errors[0].position?.start.column).eq(55);
                },
            );

            it(
                "with an unknown name too, each gets its error",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="2" variantsToExclude="a b grape" />
${select}
`);
                    expect(variants).eqls(["a", "b"]);
                    expect(errors.map((e) => e.code)).eqls([
                        "doenet-e0079",
                        "doenet-e0087",
                    ]);
                },
            );

            it(
                "with unique variants, excluding every unique variant",
                { tags: ["internal"] },
                async () => {
                    // two unique variants, though three are named
                    const { variants, errors } = await load(`
<variantControl numVariants="3" variantsToExclude="a b" />
<selectFromSequence name="n" from="1" to="2" />
`);
                    expect(variants).eqls(["a", "b"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0087");
                },
            );

            it("in a problem", { tags: ["internal"] }, async () => {
                const { variants, errors } = await load(
                    `
<p>Hello!</p>
<problem name="problem1">
    <variantControl numVariants="2" variantsToExclude="a b" />
    ${select}
</problem>
`,
                    { componentName: "problem1" },
                );
                expect(variants).eqls(["a", "b"]);
                expect(errors.length).eq(1);
                expect(errors[0].message).eq(
                    "`variantsToExclude` excludes every variant of this `<problem>`, which leaves none. Every variant is included.",
                );
                expect(errors[0].position?.start.line).eq(4);
            });
        },
    );

    describe(
        "a name repeated in variantNames",
        { tags: principle("DIAGNOSTICS-2.5", "CHOICES-2.9") },
        () => {
            it("the first is kept", { tags: ["internal"] }, async () => {
                const { variants, errors } = await load(`
<variantControl numVariants="3" variantNames="x X y" />
${select}
`);
                // `X` is ignored, so the third variant gets a letter name
                expect(variants).eqls(["x", "y", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].code).eq("doenet-e0086");
                expect(errors[0].message).eq(
                    "`variantNames` names `X` again. Variant names are compared without case, so each must be different. The name is kept where it is first written, and the repeat is ignored.",
                );
                expect(errors[0].position?.start.line).eq(2);
                expect(errors[0].position?.start.column).eq(33);
            });

            it(
                "several repeats, each named once, as first repeated",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="3" variantNames="Apple banana APPLE Banana apple cherry" />
${select}
`);
                    expect(variants).eqls(["apple", "banana", "cherry"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].message).eq(
                        "`variantNames` names `APPLE` and `Banana` again. Variant names are compared without case, so each must be different. Each name is kept where it is first written, and the repeats are ignored.",
                    );
                },
            );

            it(
                "a variant is named as first written",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="2" variantNames="Apple apple Banana" variantsToInclude="grape" />
${select}
`);
                    expect(variants).eqls(["apple", "banana"]);
                    expect(errors.map((e) => e.code)).eqls([
                        "doenet-e0086",
                        "doenet-e0079",
                    ]);
                    expect(errors[1].message).eq(
                        "`variantsToInclude` names `grape`, which is not a variant of this document. Its 2 variants are named `Apple`, `Banana`. As `variantsToInclude` names no variant, every variant is included.",
                    );
                },
            );

            it(
                "a name repeated after numVariants is still a repeat",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="2" variantNames="x y X" />
${select}
`);
                    expect(variants).eqls(["x", "y"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0086");
                },
            );
        },
    );

    describe(
        "an empty variantsToInclude",
        { tags: principle("DIAGNOSTICS-2.5", "CHOICES-2.9") },
        () => {
            for (const value of ["", "   "]) {
                it(
                    `variantsToInclude="${value}" is ignored`,
                    { tags: ["internal"] },
                    async () => {
                        const { variants, errors } = await load(`
<variantControl numVariants="3" variantsToInclude="${value}" variantsToExclude="b" />
${select}
`);
                        expect(variants).eqls(["a", "c"]);
                        expect(errors.length).eq(1);
                        expect(errors[0].code).eq("doenet-e0072");
                        expect(errors[0].message).eq(
                            'The `variantsToInclude` attribute is empty, and it needs a value. Write one, as `variantsToInclude="…"`, or remove the attribute.',
                        );
                        expect(errors[0].position?.start.line).eq(2);
                        expect(errors[0].position?.start.column).eq(33);
                    },
                );
            }
        },
    );

    describe("an empty numVariants", () => {
        // `Number("")` is 0, which gave one variant, silently (#2614 item 7)
        for (const written of [
            'numVariants=""',
            'numVariants="   "',
            "numVariants",
        ]) {
            it(
                `${written} is ignored, and the other attributes followed`,
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl ${written} variantNames="x y" />
${select}
`);
                    // the default, 100, with the names written
                    expect(variants.length).eq(100);
                    expect(variants.slice(0, 3)).eqls(["x", "y", "c"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0072");
                    expect(errors[0].message).eq(
                        'The `numVariants` attribute is empty, and it needs a value. Write one, as `numVariants="…"`, or remove the attribute.',
                    );
                    // at the attribute
                    expect(errors[0].position?.start.line).eq(2);
                    expect(errors[0].position?.start.column).eq(17);
                },
            );
        }

        it("in a problem", { tags: ["internal"] }, async () => {
            const { variants, errors } = await load(
                `
<problem name="problem1">
    <variantControl numVariants="" variantsToInclude="b c" />
    ${select}
</problem>
`,
                { componentName: "problem1" },
            );
            expect(variants).eqls(["b", "c"]);
            expect(errors.map((e) => e.code)).eqls(["doenet-e0072"]);
            expect(errors[0].position?.start.line).eq(3);
        });
    });

    describe("a numVariants that isn't a number", () => {
        // `Number("abc")` is `NaN`, which fell back to 100 variants,
        // silently (#2623 item 5)
        for (const written of ["abc", "3x", "Infinity", "$"]) {
            it(
                `numVariants="${written}" is ignored, with an error at the attribute`,
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="${written}" variantNames="x y" />
${select}
`);
                    // the default, 100, with the names written
                    expect(variants.length).eq(100);
                    expect(variants.slice(0, 3)).eqls(["x", "y", "c"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0089");
                    expect(errors[0].message).eq(
                        `The \`numVariants\` attribute needs a number, and \`${written}\` isn't one, so the attribute is ignored. Write a number, or remove the attribute.`,
                    );
                    expect(errors[0].position?.start.line).eq(2);
                    expect(errors[0].position?.start.column).eq(17);
                },
            );
        }

        it(
            "a number with spaces around it is a number",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(`
<variantControl numVariants=" 3 " />
${select}
`);
                expect(variants).eqls(["a", "b", "c"]);
                expect(errors).eqls([]);
            },
        );

        // A numeric character reference is decoded by the parser, as a
        // named entity is, so it is the number it spells (#2623 item 6).
        for (const written of ["&#x33;", "&#51;"]) {
            it(
                `numVariants="${written}" is 3`,
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="${written}" />
${select}
`);
                    expect(variants).eqls(["a", "b", "c"]);
                    expect(errors).eqls([]);
                },
            );
        }

        it(
            "beside a reference, the text left is read",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(`
<variantControl numVariants="x$m" />
<number name="m">3</number>
${select}
`);
                expect(variants.length).eq(100);
                expect(errors.map((e) => e.code)).eqls([
                    "doenet-e0085",
                    "doenet-e0089",
                ]);
            },
        );
    });

    describe("a reference to a variantControl names nothing", () => {
        // `$vc.numVariants` gave `w0104` ("No referent found") though `vc`
        // exists, `<p>$vc</p>` gave `w0107` (invalid children), and `$vc`
        // where a `<variantControl>` can be written made another, silently
        // (#2623 item 7, DIAGNOSTICS-2.3)
        const start =
            "names nothing to show. A `<variantControl>` only sets how the variants of the document or section it is written in are chosen, before anything in it is made, so it shows nothing and nothing can be read from it";

        it(
            "a property that is one of its attributes says so",
            { tags: [...principle("DIAGNOSTICS-2.3"), "internal"] },
            async () => {
                const {
                    warnings,
                    errors,
                    stateVariables,
                    resolvePathToNodeIdx,
                } = await load(
                    `
<variantControl name="vc" numVariants="3" />
<p name="p">$vc.numVariants</p>
${select}
`,
                    { componentName: "p" },
                );
                expect(errors).eqls([]);
                expect(warnings.length).eq(1);
                expect(warnings[0].code).eq("doenet-w0199");
                expect(warnings[0].message).eq(
                    `\`$vc.numVariants\` ${start}: \`numVariants\` is one of its attributes, which a reference can't read.`,
                );
                expect(warnings[0].position?.start.line).eq(3);
                expect(warnings[0].position?.start.column).eq(13);
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                ).eq("＿");
            },
        );

        it(
            "any other property, and the variantControl itself",
            { tags: [...principle("DIAGNOSTICS-2.3"), "internal"] },
            async () => {
                const {
                    warnings,
                    errors,
                    stateVariables,
                    resolvePathToNodeIdx,
                } = await load(
                    `
<variantControl name="vc" numVariants="3" />
<p name="p">$vc.foo $vc.hide $vc.hidden $vc</p>
${select}
`,
                    { componentName: "p" },
                );
                expect(errors).eqls([]);
                expect(warnings.map((w) => w.message)).eqls([
                    `\`$vc.foo\` ${start}.`,
                    `\`$vc.hide\` ${start}.`,
                    `\`$vc.hidden\` ${start}.`,
                    `\`$vc\` ${start}.`,
                ]);
                expect(warnings.every((w) => w.code === "doenet-w0199")).eq(
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                ).eq("＿ ＿ ＿ ＿");
            },
        );

        it(
            "a tag made from one of its properties is missing, with the same warning",
            { tags: [...principle("DIAGNOSTICS-2.3"), "internal"] },
            async () => {
                const {
                    warnings,
                    errors,
                    stateVariables,
                    resolvePathToNodeIdx,
                } = await load(
                    `
<variantControl name="vc" numVariants="3" />
<p name="p"><number extend="$vc.numVariants"/> <text copy="$vc.seeds"/></p>
${select}
`,
                    { componentName: "p" },
                );
                expect(errors).eqls([]);
                expect(warnings.map((w) => w.message)).eqls([
                    `\`$vc.numVariants\` ${start}: \`numVariants\` is one of its attributes, which a reference can't read.`,
                    `\`$vc.seeds\` ${start}: \`seeds\` is one of its attributes, which a reference can't read.`,
                ]);
                expect(warnings.every((w) => w.code === "doenet-w0199")).eq(
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("p")].stateValues
                        .text,
                ).eq("＿ ＿");
            },
        );

        it(
            "a tag made from the variantControl itself is a type change",
            { tags: [...principle("DIAGNOSTICS-2.3"), "internal"] },
            async () => {
                const { warnings, errors } = await load(
                    `
<variantControl name="vc" numVariants="3" />
<text extend="$vc"/>
${select}
`,
                );
                expect(warnings).eqls([]);
                expect(errors.map((e) => e.code)).eqls(["doenet-e0065"]);
                // writing `$vc` would show nothing (`doenet-w0199`), so the
                // error doesn't advise it (DIAGNOSTICS-2.3, #2637 item 1)
                expect(errors[0].message).eq(
                    "A `<text>` can't be made from `$vc`, which gives a `<variantControl>`. A `<variantControl>` shows nothing, and nothing can be read from it.",
                );
            },
        );

        it(
            "where a variantControl can be written, it makes none",
            { tags: ["internal"] },
            async () => {
                const { variants, warnings, errors } = await load(
                    `
<section><variantControl name="vc" numVariants="3" /></section>
<problem name="p">
    $vc
    <selectFromSequence length="100000" />
</problem>
`,
                    { componentName: "p" },
                );
                expect(errors).eqls([]);
                expect(warnings.map((w) => w.code)).eqls(["doenet-w0199"]);
                // the problem's variants aren't set by the reference
                expect(variants.length).eq(100);
            },
        );
    });

    describe("a variantControl made from another is an error", () => {
        const message =
            "A `<variantControl>` can't be made with `extend`, `copy` or `copyWithState`. A document's variants are decided before any reference in it can be read. Write the attributes on the `<variantControl>` itself.";

        for (const attribute of ["extend", "copy", "copyWithState"]) {
            it(
                `with ${attribute}, the variantControl written out is followed`,
                { tags: ["internal"] },
                async () => {
                    const { variants, errors, warnings } = await load(`
<variantControl name="vc" numVariants="2" />
<variantControl ${attribute}="$vc" numVariants="$m" />
<number name="m">3</number>
${select}
`);
                    expect(variants).eqls(["a", "b"]);
                    // one error, at the tag, and no `e0085` for its reference
                    expect(errors.length).eq(1);
                    expect(errors[0].code).eq("doenet-e0088");
                    expect(errors[0].message).eq(message);
                    expect(errors[0].position?.start.line).eq(3);
                    expect(errors[0].position?.start.column).eq(1);
                    expect(warnings).eqls([]);
                },
            );
        }

        it(
            "extending a section's, written before it",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(`
<variantControl extend="$vc" />
<section><variantControl name="vc" numVariants="2" />${select}</section>
`);
                // the document has no `<variantControl>` of its own, so its
                // variants are its one section's
                expect(variants).eqls(["a", "b"]);
                expect(errors.map((e) => e.code)).eqls(["doenet-e0088"]);
                expect(errors[0].position?.start.line).eq(2);
            },
        );

        it(
            "in a problem, extending another problem's",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(
                    `
<problem name="p1"><variantControl name="vc" numVariants="2" />${select}</problem>
<problem name="p2"><variantControl extend="$vc" />${select}</problem>
`,
                    { componentName: "p2" },
                );
                expect(variants.length).eq(100);
                expect(errors.map((e) => e.code)).eqls(["doenet-e0088"]);
                expect(errors[0].position?.start.line).eq(3);
            },
        );

        it(
            "whether or not what it extends is found (DIAGNOSTICS-2.1)",
            { tags: [...principle("DIAGNOSTICS-2.1"), "changed", "internal"] },
            async () => {
                const { variants, errors, warnings } = await load(`
<variantControl extend="$nothing" />
${select}
`);
                expect(variants.length).eq(100);
                // and the reference names nothing, an error of its own (DIAGNOSTICS-2.7)
                expect(errors.map((e) => e.code)).eqls([
                    "doenet-e0104",
                    "doenet-e0088",
                ]);
                expect(errors[1].position?.start.line).eq(2);
                expect(warnings).eqls([]);
            },
        );

        it(
            "a reference to a variantControl is not one",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(`
<variantControl name="vc" numVariants="2" />
<p>$vc</p>
${select}
`);
                expect(variants).eqls(["a", "b"]);
                expect(errors.length).eq(0);
            },
        );
    });

    describe(
        "a reference is ignored",
        { tags: principle("DIAGNOSTICS-2.5", "CHOICES-2.9") },
        () => {
            const message = (attribute: string) =>
                `\`${attribute}\` of \`<variantControl>\` holds a reference. A document's variants are decided before anything else in it, so references can't be read there and are ignored. Write the value itself.`;

            it("variantsToInclude", { tags: ["internal"] }, async () => {
                let { variants, errors } = await load(`
<variantControl numVariants="3" variantsToInclude="$v" />
<text name="v">b</text>
${select}
`);
                expect(variants).eqls(["a", "b", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].code).eq("doenet-e0085");
                expect(errors[0].message).eq(message("variantsToInclude"));
                expect(errors[0].position?.start.line).eq(2);
                expect(errors[0].position?.start.column).eq(33);

                // the names written beside it are kept
                ({ variants, errors } = await load(`
<variantControl numVariants="3" variantsToInclude="a $v c" />
<text name="v">b</text>
${select}
`));
                expect(variants).eqls(["a", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].code).eq("doenet-e0085");
            });

            it("variantsToExclude", { tags: ["internal"] }, async () => {
                const { variants, errors } = await load(`
<variantControl numVariants="3" variantsToExclude="b, $v" />
<text name="v">a</text>
${select}
`);
                expect(variants).eqls(["a", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].message).eq(message("variantsToExclude"));
            });

            it("variantNames", { tags: ["internal"] }, async () => {
                const { variants, errors } = await load(`
<variantControl numVariants="3" variantNames="x $v" />
<text name="v">y</text>
${select}
`);
                expect(variants).eqls(["x", "b", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].message).eq(message("variantNames"));
            });

            it(
                "numVariants, with the other attributes followed",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="$m" variantNames="x y" variantsToExclude="y" />
<number name="m">3</number>
${select}
`);
                    // the default number of variants
                    expect(variants.length).eq(99);
                    expect(variants.slice(0, 3)).eqls(["x", "c", "d"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].message).eq(message("numVariants"));
                    expect(errors[0].position?.start.column).eq(17);
                },
            );

            it("seeds", { tags: ["internal"] }, async () => {
                const doenetML = (seeds: string) => `
<variantControl numVariants="2" seeds="${seeds}" />
<text name="v">7</text>
${select}
`;
                let { errors, stateVariables, resolvePathToNodeIdx } =
                    await load(doenetML("5 $v"));
                expect(errors.length).eq(1);
                expect(errors[0].message).eq(message("seeds"));
                // with fewer seeds than variants, the seeds are 1, 2, …
                const { stateVariables: stateVariables2 } = await load(
                    doenetML("1 2"),
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("_document1")]
                        .sharedParameters.variantSeed,
                ).eq(
                    stateVariables2[await resolvePathToNodeIdx("_document1")]
                        .sharedParameters.variantSeed,
                );
            });

            it("uniqueVariants", { tags: ["internal"] }, async () => {
                const { variants, errors } = await load(`
<variantControl numVariants="3" uniqueVariants="$b" variantsToInclude="a c" />
<boolean name="b">false</boolean>
${select}
`);
                expect(variants).eqls(["a", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].message).eq(message("uniqueVariants"));
            });

            it(
                "one error for each attribute that holds one",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="3" variantNames="$v $w" variantsToInclude="$v" />
<text name="v">x</text>
<text name="w">y</text>
${select}
`);
                    expect(variants).eqls(["a", "b", "c"]);
                    expect(errors.map((e) => e.args?.attribute)).eqls([
                        "variantNames",
                        "variantsToInclude",
                    ]);
                    expect(errors.every((e) => e.code === "doenet-e0085")).eq(
                        true,
                    );
                },
            );

            it(
                "two references in one attribute, one error",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(`
<variantControl numVariants="3" variantsToInclude="$v $w c" />
<text name="v">a</text>
<text name="w">b</text>
${select}
`);
                    expect(variants).eqls(["c"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].message).eq(message("variantsToInclude"));
                },
            );

            it("in a problem", { tags: ["internal"] }, async () => {
                const { variants, errors } = await load(
                    `
<p>Hello!</p>
<problem name="problem1">
    <variantControl numVariants="3" variantsToInclude="$v c" />
    ${select}
</problem>
<text name="v">a</text>
`,
                    { componentName: "problem1" },
                );
                expect(variants).eqls(["c"]);
                expect(errors.length).eq(1);
                expect(errors[0].code).eq("doenet-e0085");
                expect(errors[0].position?.start.line).eq(4);
            });

            it(
                "in a problem in a module, naming a module attribute",
                { tags: ["internal"] },
                async () => {
                    const { variants, errors } = await load(
                        `
<module name="m">
    <moduleAttributes><text name="nm">x</text></moduleAttributes>
    <problem name="p">
        <variantControl numVariants="2" variantNames="$nm y" />
        ${select}
    </problem>
</module>
`,
                        { componentName: "m.p" },
                    );
                    expect(variants).eqls(["y", "b"]);
                    expect(errors.length).eq(1);
                    expect(errors[0].message).eq(message("variantNames"));
                },
            );
        },
    );

    describe("a problem's variantControl, in a document without unique variants", () => {
        const doenetML = (problemAttributes: string) => `
<variantControl numVariants="30" uniqueVariants="false" />
<selectFromSequence name="m" from="1" to="2" />
<problem name="p">
    <variantControl numVariants="3" ${problemAttributes} />
    <selectFromSequence name="n" from="1" to="3" />
    <number name="nn">$n</number>
</problem>
`;

        it("is followed", { tags: ["internal"] }, async () => {
            const { variants, errors } = await load(
                doenetML(`variantsToInclude="b"`),
                { componentName: "p" },
            );
            expect(variants).eqls(["b"]);
            expect(errors.length).eq(0);
        });

        it(
            "an unknown name in it is an error",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(
                    doenetML(`variantsToInclude="q"`),
                    { componentName: "p" },
                );
                expect(variants).eqls(["a", "b", "c"]);
                expect(errors.length).eq(1);
                expect(errors[0].code).eq("doenet-e0079");
                expect(errors[0].message).eq(
                    "`variantsToInclude` names `q`, which is not a variant of this `<problem>`. Its 3 variants are named `a`, `b`, `c`. As `variantsToInclude` names no variant, every variant is included.",
                );
            },
        );

        it(
            "a section's is followed too, with its errors",
            { tags: ["internal"] },
            async () => {
                const { variants, errors } = await load(
                    `
<variantControl numVariants="30" uniqueVariants="false" />
<selectFromSequence name="m" from="1" to="2" />
<section name="s">
    <variantControl numVariants="3" variantNames="x X y" variantsToInclude="y q" />
    <selectFromSequence name="n" from="1" to="3" />
</section>
`,
                    { componentName: "s" },
                );
                expect(variants).eqls(["y"]);
                expect(errors.map((e) => e.code)).eqls([
                    "doenet-e0086",
                    "doenet-e0079",
                ]);
            },
        );

        it(
            "its variants are unique, and the same as in a document with unique variants",
            { tags: ["internal"] },
            async () => {
                // each variant of the problem selects the same `n` in any variant
                // of the document, and the three select different ones
                const nByVariant: Record<string, Set<number>> = {};
                for (let ind = 1; ind <= 30; ind++) {
                    const {
                        variantName,
                        stateVariables,
                        resolvePathToNodeIdx,
                    } = await load(doenetML(""), {
                        componentName: "p",
                        requestedVariantIndex: ind,
                    });
                    const n =
                        stateVariables[await resolvePathToNodeIdx("nn")]
                            .stateValues.value;
                    (nByVariant[variantName] ??= new Set()).add(n);
                }
                expect(Object.keys(nByVariant).sort()).eqls(["a", "b", "c"]);
                const ns = Object.values(nByVariant).map((s) => [...s]);
                expect(ns.every((s) => s.length === 1)).eq(true);
                expect(new Set(ns.flat()).size).eq(3);

                // in a document with unique variants, each problem variant
                // selects the same `n` as above
                for (const variantName of ["a", "b", "c"]) {
                    const { stateVariables, resolvePathToNodeIdx } = await load(
                        `
<problem name="p">
    <variantControl numVariants="3" variantsToInclude="${variantName}" />
    <selectFromSequence name="n" from="1" to="3" />
    <number name="nn">$n</number>
</problem>
`,
                        { componentName: "p" },
                    );
                    expect(
                        stateVariables[await resolvePathToNodeIdx("nn")]
                            .stateValues.value,
                    ).eq([...nByVariant[variantName]][0]);
                }
            },
        );
    });

    it(
        "a saved attempt still shows the content it was saved with",
        { tags: [...principle("SAVING-2.1"), "internal"] },
        async () => {
            // SAVING-2.1. Before #2579, the problem's `<variantControl>` was ignored
            // in this document, and its selection was made at random: the
            // document's variant `h` was saved with the problem as its variant
            // `h` (from the document's variants) and `n` as 1. The problem's own
            // variants now read that index 8 as its variant `b`, which selects
            // `n` as 3, but a saved attempt carries what each selection was, so
            // it still shows `n` as 1.
            const doenetML = `
<variantControl numVariants="30" uniqueVariants="false" />
<selectFromSequence name="m" from="1" to="2" />
<problem name="p">
    <variantControl numVariants="3" />
    <selectFromSequence name="n" from="1" to="3" />
    <number name="nn">$n</number>
</problem>
`;
            const nOf = async (requestedVariant?: Record<string, any>) => {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    requestedVariantIndex: 8,
                    requestedVariant,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return {
                    n: stateVariables[await resolvePathToNodeIdx("nn")]
                        .stateValues.value,
                    generatedVariantInfo:
                        stateVariables[await resolvePathToNodeIdx("_document1")]
                            .stateValues.generatedVariantInfo,
                };
            };

            const savedBefore = {
                index: 8,
                name: "h",
                meta: { createdBy: 0 },
                subvariants: [
                    { indices: [1], meta: { createdBy: 2 } },
                    {
                        index: 8,
                        name: "h",
                        meta: { createdBy: 3 },
                        subvariants: [{ indices: [1], meta: { createdBy: 5 } }],
                    },
                ],
            };
            expect((await nOf()).n).not.eq(1);
            expect((await nOf(savedBefore)).n).eq(1);

            // and one saved now comes back the same
            const now = await nOf();
            const reloaded = await nOf(
                JSON.parse(JSON.stringify(now.generatedVariantInfo)),
            );
            expect(reloaded.n).eq(now.n);
            expect(reloaded.generatedVariantInfo).eqls(
                now.generatedVariantInfo,
            );
        },
    );

    it(
        "a problem's variantControl after a selection whose variants can't be counted",
        { tags: ["internal"] },
        async () => {
            // The selection's `to` is a reference, so the document's unique
            // variants can't be counted, and the count stopped before the
            // problem.
            const { variants, errors } = await load(
                `
<number name="k">5</number>
<selectFromSequence name="m" from="1" to="$k" />
<problem name="p">
    <variantControl numVariants="3" variantsToInclude="b q" />
    <selectFromSequence name="n" from="1" to="3" />
</problem>
`,
                { componentName: "p" },
            );
            expect(variants).eqls(["b"]);
            expect(errors.length).eq(1);
            expect(errors[0].code).eq("doenet-e0079");
        },
    );

    it.each([
        [
            "too many variants to be unique",
            `
<selectFromSequence length="100000" />
<selectFromSequence length="100000" />
<problem name="p">
    <variantControl numVariants="3" />
    <selectFromSequence name="n" from="1" to="3" />
    <number name="nn">$n</number>
</problem>
`,
        ],
        [
            "a selection after the problem whose variants can't be counted",
            `
<problem name="p">
    <variantControl numVariants="3" />
    <selectFromSequence name="n" from="1" to="3" />
    <number name="nn">$n</number>
</problem>
<number name="k">5</number>
<selectFromSequence name="m" from="1" to="$k" />
`,
        ],
    ])(
        "a problem's variants are unique in a document without unique variants: %s",
        { tags: ["internal"] },
        async (_, doenetML) => {
            // The count of the document's variants reaches the problem, so
            // its `<variantControl>` was followed before #2579, but the
            // document's variants aren't unique, so the problem isn't handed
            // its subvariants with its variant.
            const nByVariant: Record<string, Set<number>> = {};
            for (let ind = 1; ind <= 8; ind++) {
                const {
                    variants,
                    variantName,
                    stateVariables,
                    resolvePathToNodeIdx,
                } = await load(doenetML, {
                    componentName: "p",
                    requestedVariantIndex: ind,
                });
                expect(variants).eqls(["a", "b", "c"]);
                const n =
                    stateVariables[await resolvePathToNodeIdx("nn")].stateValues
                        .value;
                (nByVariant[variantName] ??= new Set()).add(n);
            }
            const ns = Object.values(nByVariant).map((s) => [...s]);
            expect(ns.length).greaterThan(1);
            expect(ns.every((s) => s.length === 1)).eq(true);
            expect(new Set(ns.flat()).size).eq(ns.length);
        },
    );

    it.each([
        [
            "uniqueVariants is false",
            `<variantControl numVariants="4" uniqueVariants="false" />`,
        ],
        [
            "a selection before the problem whose variants can't be counted",
            `<variantControl numVariants="4" />
    <number name="k">5</number>
    <selectFromSequence name="m" from="1" to="$k" />`,
        ],
    ])(
        "a problem's variantControl, in a section without unique variants: %s",
        { tags: ["internal"] },
        async (_, sectionStart) => {
            // The document's variants are unique, but the section's aren't, so
            // the count stops in the section before the problem, and the problem
            // isn't handed its subvariants. Before #2579 its `<variantControl>`
            // was ignored, and the problem took the section's variant names.
            const { stateVariables: unique, resolvePathToNodeIdx: resolve } =
                await load(`
<problem name="p">
    <variantControl numVariants="3" variantsToInclude="a" />
    <selectFromSequence name="n" from="1" to="3" />
    <number name="nn">$n</number>
</problem>
`);
            const nOfA = unique[await resolve("nn")].stateValues.value;

            const variantNames = new Set<string>();
            for (let ind = 1; ind <= 4; ind++) {
                const {
                    variants,
                    variantName,
                    stateVariables,
                    resolvePathToNodeIdx,
                } = await load(
                    `
<section>
    ${sectionStart}
    <problem name="p">
        <variantControl numVariants="3" variantsToExclude="b c" />
        <selectFromSequence name="n" from="1" to="3" />
        <number name="nn">$n</number>
    </problem>
</section>
`,
                    { componentName: "p", requestedVariantIndex: ind },
                );
                expect(variants).eqls(["a"]);
                variantNames.add(variantName);
                expect(
                    stateVariables[await resolvePathToNodeIdx("nn")].stateValues
                        .value,
                ).eq(nOfA);
            }
            expect([...variantNames]).eqls(["a"]);
        },
    );

    it(
        "a problem's error is reported once in a document with unique variants",
        { tags: ["internal"] },
        async () => {
            const { variants, errors } = await load(
                `
<p>Hello!</p>
<problem name="p">
    <variantControl numVariants="3" variantsToInclude="b q" />
    <selectFromSequence name="n" from="1" to="3" />
</problem>
`,
                { componentName: "p" },
            );
            expect(variants).eqls(["b"]);
            expect(errors.length).eq(1);
            expect(errors[0].code).eq("doenet-e0079");
        },
    );
});
