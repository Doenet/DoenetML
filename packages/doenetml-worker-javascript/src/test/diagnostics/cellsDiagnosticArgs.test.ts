import { describe, expect, it } from "vitest";
import {
    createDiagnosticFormatter,
    createTranslator,
    isDiagnosticCode,
    type DiagnosticArgs,
} from "@doenet/i18n";
import { headlessFactory } from "../utils/headless-cores";
import { readCaseFiles } from "../principles/specCases";

/**
 * A coded diagnostic of the cells core sends every value its catalog entry
 * reads (#1568, #4042). In English a diagnostic says the core's own
 * `message`; in another language the locale's entry, filled with the args,
 * when the args fill all of it (the renderer's rule), so a code whose args
 * leave a placeholder of its entry empty is one a reader in another
 * language sees only in English.
 *
 * Each spec case's DoenetML is loaded on the cells core, and each
 * diagnostic whose code the catalog answers is formatted from its code and
 * args with the English entries, which name the same placeholders every
 * locale's do; each variable Fluent can't find, in the text or in a
 * selector, is a placeholder the core didn't send. `KNOWN_GAPS` lists the
 * codes still waiting for theirs, with why: a new one fails here, and so
 * does a listed one that now sends them all wherever it is seen (it comes
 * off the list) or is seen nowhere (the corpus no longer reaches it). The
 * `cells-` codes, which the catalog doesn't answer yet, are listed by
 * `@doenet/i18n`'s `cellsDiagnosticCodes.test.ts`; as each gains an entry
 * it is checked here.
 */
const KNOWN_GAPS: Record<string, string> = {
    "doenet-e0002": "sends no hasSuggestion (principles/answers.md)",
    "doenet-e0004":
        "sends no attribute, componentType, hasSuggestion (principles/diagnostics.md)",
    "doenet-e0032":
        "sends no numOptions, numToSelect, variantName (tags/select.md)",
    "doenet-e0033": "sends no variantName (principles/choices.md)",
    "doenet-e0034": "sends no variantName (tags/select.md)",
    "doenet-e0055": "sends no name (principles/names.md)",
    "doenet-e0056": "sends no sourceIsList (principles/references.md)",
    "doenet-e0057":
        "sends no componentType, kind, source (principles/references.md)",
    "doenet-e0058": "sends no source (principles/references.md)",
    "doenet-e0059": "sends no source (principles/references.md)",
    "doenet-e0060": "sends no attribute, source (principles/placement.md)",
    "doenet-e0062":
        "sends no componentType, hasPrefill, mix, source, sourceType (principles/references.md)",
    "doenet-e0063":
        "sends no componentType, source, sourceType (principles/references.md)",
    "doenet-e0065":
        "sends no componentType, groupFrom, mix, source, sourceType (principles/answers.md)",
    "doenet-e0068": "sends no attribute, componentType (principles/copies.md)",
    "doenet-e0069":
        "sends no childType, componentType, kind (principles/copies.md)",
    "doenet-e0071":
        "sends no componentType, makes, source, sourceIs (principles/choices.md)",
    "doenet-e0076":
        "sends no component, first, firstKind, second, secondKind, suggestType, wrap (principles/lists.md)",
    "doenet-e0078":
        "sends no componentType, how, parentType, source (principles/answers.md)",
    "doenet-e0081":
        "sends no first, firstKind, reason, second, secondKind, suggestText (principles/lists.md)",
    "doenet-e0082": "sends no firstType, secondType (principles/types.md)",
    "doenet-e0083": "sends no attribute, source (principles/references.md)",
    "doenet-e0084": "sends no source (principles/references.md)",
    "doenet-e0091": "sends no source, what (principles/types.md)",
    "doenet-e0092":
        "sends no input, inputType, type, typeWritten (principles/answers.md)",
    "doenet-e0093":
        "sends no branch, container, hasName, kind, name, ordinal, reference (principles/choices.md)",
    "doenet-e0094":
        "sends no branch, container, firstType, hasName, kind, name, reference, secondType (principles/choices.md)",
    "doenet-e0095":
        "sends no branch, byReference, container, hasName, ordinals, ordinalsCount, reason, reference, withElse (principles/choices.md)",
    "doenet-e0096": "sends no reference (principles/actions.md)",
    "doenet-e0098": "sends no hasItems, where (principles/answers.md)",
    "doenet-e0099":
        "sends no allowed, component, suggestion, type (principles/diagnostics.md)",
    "doenet-e0100":
        "sends no copied, input, reason, tag (principles/diagnostics.md)",
    "doenet-e0101":
        "sends no field, reason, record, reference (principles/answers.md)",
    "doenet-e0102":
        "sends no property, reason, record, reference, suggestion (principles/answers.md)",
    "doenet-i0048":
        "sends no attribute, default, value (principles/inheritance.md)",
    "doenet-i0053":
        "sends no componentType, source, value, valueCheck (principles/references.md)",
    "doenet-i0054": "sends no componentType, source (principles/answers.md)",
    "doenet-i0055": "sends no componentType, source (principles/choices.md)",
    "doenet-i0058": "sends no componentType (principles/lists.md)",
    "doenet-i0062": "sends no piece (principles/lists.md)",
    "doenet-i0064": "sends no hasReference (principles/lists.md)",
    "doenet-w0008":
        "sends no first, firstCount, firstNames, remove, second, secondCount (tags/vector.md)",
    "doenet-w0018": "sends no component (principles/lists.md)",
    "doenet-w0078": "sends no type (principles/answers.md)",
    "doenet-w0104": "sends no hasSuggestion (principles/actions.md)",
    "doenet-w0107":
        "sends no children, componentType, rowOfTabular (principles/answers.md)",
    "doenet-w0126":
        "sends no mean, standardDeviation (principles/diagnostics.md)",
    "doenet-w0127":
        "sends no numDraws, numSuccesses, numTotal (principles/choices.md)",
    "doenet-w0128":
        "sends no maxDraws, numDraws, numTotal (tags/sampleRandomNumbers.md)",
    "doenet-w0129":
        "sends no numTrials, probability (tags/sampleRandomNumbers.md)",
    "doenet-w0130":
        "sends no maxDraws, numTrials (tags/sampleRandomNumbers.md)",
    "doenet-w0131": "sends no mean (tags/sampleRandomNumbers.md)",
    "doenet-w0132": "sends no maxDraws, mean (tags/sampleRandomNumbers.md)",
    "doenet-w0165":
        "sends no logMean, logStandardDeviation (tags/sampleRandomNumbers.md)",
    "doenet-w0166":
        "sends no means, standardDeviations, weights (tags/sampleRandomNumbers.md)",
    "doenet-w0182":
        "sends no component, property, reference, suggestion (principles/lists.md)",
    "doenet-w0197":
        "sends no attribute, componentType, kind, suggestion (principles/answers.md)",
    "doenet-w0203":
        "sends no form, reason, source, valueKind (principles/actions.md)",
    "doenet-w0204":
        "sends no isSectionNumber, operator, source (principles/properties.md)",
    "doenet-w0213": "sends no item, kind (principles/choices.md)",
    "doenet-w0217":
        "sends no componentType, mode, value, values, written (tags/slider.md)",
    "doenet-w0223": "sends no reason, reference (principles/actions.md)",
    "doenet-w0249": "sends no count, form, given, kind (tags/evaluate.md)",
};

/** A diagnostic as the headless cells core gives it. */
type Reported = {
    code?: string;
    message?: string;
    args?: DiagnosticArgs;
};

/** The variables Fluent reports missing while it formats with the English
 * entries: the placeholders a diagnostic's args leave empty. */
function missingPlaceholders() {
    let missing: string[] = [];
    const translate = createTranslator(
        ["en"],
        {},
        {
            useIsolating: false,
            onError: (error) => {
                const m = /Unknown variable: \$(\w+)/.exec(String(error));
                if (m) missing.push(m[1]);
            },
        },
    );
    const format = createDiagnosticFormatter(translate, "en");
    return (d: Reported): string[] => {
        missing = [];
        format({ code: d.code, args: d.args, message: d.message ?? "" });
        return [...new Set(missing)].sort();
    };
}

describe("the cells core's coded diagnostics", () => {
    it("send every placeholder their catalog entry reads", async () => {
        const made = await headlessFactory("cells");
        const missing = missingPlaceholders();
        // Per code: whether it was seen, and the first place it leaves a
        // placeholder empty.
        const seen = new Set<string>();
        const gaps = new Map<string, string>();
        for (const { file, cases } of readCaseFiles()) {
            for (const c of cases) {
                let core;
                try {
                    core = await made.create({
                        doenetML: c.doenetML,
                        variantIndex: c.variants?.[0],
                        flags: c.flags,
                    });
                } catch {
                    continue;
                }
                try {
                    for (const d of (await core.getDiagnostics()) as Reported[]) {
                        const code = d.code;
                        if (!code || !isDiagnosticCode(code)) continue;
                        seen.add(code);
                        const empty = missing(d);
                        if (empty.length > 0 && !gaps.has(code)) {
                            gaps.set(
                                code,
                                `${file}: ${c.name}: no ${empty.join(", ")}`,
                            );
                        }
                    }
                } finally {
                    await core.terminate();
                }
            }
        }
        const unlisted = [...gaps]
            .filter(([code]) => !(code in KNOWN_GAPS))
            .map(([code, where]) => `${code} at ${where}`);
        const settled = Object.keys(KNOWN_GAPS).filter(
            (code) => seen.has(code) && !gaps.has(code),
        );
        const unseen = Object.keys(KNOWN_GAPS).filter(
            (code) => !seen.has(code),
        );
        expect(unlisted, "codes that leave a placeholder empty").toEqual([]);
        expect(
            settled,
            "listed codes that now send every placeholder: take them off",
        ).toEqual([]);
        expect(unseen, "listed codes no case reaches").toEqual([]);
    }, 1_800_000);
});
