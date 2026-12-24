import { describe, expect, it } from "vitest";
import {
    formatEnglishDiagnostic,
    isDiagnosticCode,
    type DiagnosticArgs,
} from "@doenet/i18n";
import { headlessFactory } from "../utils/headless-cores";
import { readCaseFiles } from "../principles/specCases";

/**
 * A coded diagnostic of the cells core says, in English, what its catalog
 * entry says filled with the args the core sends (#1568, #4042): a reader in
 * another language sees the entry, in theirs, so an entry the args can't
 * fill shows its blanks (`{$reference}`) or says less than the English.
 *
 * Each spec case's DoenetML is loaded on the cells core, and each diagnostic
 * whose code the catalog answers is formatted from its code and args in
 * English and compared with its `message`. A code that differs anywhere is
 * a gap: `KNOWN_GAPS` lists those still waiting for the core to send their
 * args, with why, so a new one fails here, and so does a listed one that
 * now agrees everywhere it is seen (it comes off the list) or is seen
 * nowhere (the corpus no longer reaches it). The `cells-` codes, which the
 * catalog doesn't answer yet, are listed by `@doenet/i18n`'s
 * `cellsDiagnosticCodes.test.ts`; as each gains an entry it is checked here.
 */
const KNOWN_GAPS: Record<string, string> = {
    "doenet-e0002":
        "the core's English isn't the entry's (principles/answers.md)",
    "doenet-e0004":
        "sends no args: the entry shows its blanks (principles/diagnostics.md)",
    "doenet-e0005":
        "the core's English isn't the entry's (principles/answers.md)",
    "doenet-e0032":
        "sends no args: the entry shows its blanks (tags/select.md)",
    "doenet-e0033":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-e0034":
        "sends no args: the entry shows its blanks (tags/select.md)",
    "doenet-e0055":
        "sends no args: the entry shows its blanks (principles/names.md)",
    "doenet-e0056":
        "the core's English isn't the entry's (principles/diagnostics.md)",
    "doenet-e0057":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0058":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0059":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0060":
        "sends no args: the entry shows its blanks (principles/placement.md)",
    "doenet-e0062":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0063":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0065":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-e0068":
        "sends no args: the entry shows its blanks (principles/copies.md)",
    "doenet-e0069":
        "sends no args: the entry shows its blanks (principles/copies.md)",
    "doenet-e0071":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-e0072":
        "the core's English isn't the entry's (principles/diagnostics.md)",
    "doenet-e0076":
        "sends no args: the entry shows its blanks (principles/lists.md)",
    "doenet-e0078":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-e0081":
        "sends no args: the entry shows its blanks (principles/lists.md)",
    "doenet-e0082":
        "sends no args: the entry shows its blanks (principles/types.md)",
    "doenet-e0083":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0084":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-e0086":
        "the core's English isn't the entry's (principles/choices.md)",
    "doenet-e0091":
        "sends no args: the entry shows its blanks (principles/types.md)",
    "doenet-e0092":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-e0093":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-e0094":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-e0095":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-e0096":
        "sends no args: the entry shows its blanks (principles/actions.md)",
    "doenet-e0098":
        "the core's English isn't the entry's (principles/answers.md)",
    "doenet-e0099":
        "sends no args: the entry shows its blanks (principles/diagnostics.md)",
    "doenet-e0100":
        "sends no args: the entry shows its blanks (principles/diagnostics.md)",
    "doenet-e0101":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-e0102":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-i0048":
        "sends no args: the entry shows its blanks (principles/inheritance.md)",
    "doenet-i0053":
        "sends no args: the entry shows its blanks (principles/references.md)",
    "doenet-i0054":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-i0055":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-i0058":
        "sends no args: the entry shows its blanks (principles/lists.md)",
    "doenet-i0062":
        "sends no args: the entry shows its blanks (principles/lists.md)",
    "doenet-i0064":
        "the core's English isn't the entry's (principles/lists.md)",
    "doenet-w0007":
        "the core's English isn't the entry's (principles/diagnostics.md)",
    "doenet-w0008":
        "the core's English isn't the entry's (principles/values.md)",
    "doenet-w0018":
        "sends no args: the entry shows its blanks (principles/lists.md)",
    "doenet-w0028": "the core's English isn't the entry's (tags/circle.md)",
    "doenet-w0029": "the core's English isn't the entry's (tags/circle.md)",
    "doenet-w0030": "the core's English isn't the entry's (tags/circle.md)",
    "doenet-w0032": "the core's English isn't the entry's (tags/circle.md)",
    "doenet-w0078":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-w0104":
        "the core's English isn't the entry's (principles/actions.md)",
    "doenet-w0105":
        "the core's English isn't the entry's (principles/answers.md)",
    "doenet-w0107":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-w0108":
        "the core's English isn't the entry's (principles/lists.md)",
    "doenet-w0126":
        "sends no args: the entry shows its blanks (principles/diagnostics.md)",
    "doenet-w0127":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-w0128":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0129":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0130":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0131":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0132":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0135":
        "the core's English isn't the entry's (tags/sampleMultivariateRandomNumber.md)",
    "doenet-w0165":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0166":
        "sends no args: the entry shows its blanks (tags/sampleRandomNumbers.md)",
    "doenet-w0182":
        "sends no args: the entry shows its blanks (principles/lists.md)",
    "doenet-w0194":
        "the core's English isn't the entry's (principles/references.md)",
    "doenet-w0197":
        "sends no args: the entry shows its blanks (principles/answers.md)",
    "doenet-w0203":
        "sends no args: the entry shows its blanks (principles/actions.md)",
    "doenet-w0204":
        "sends no args: the entry shows its blanks (principles/properties.md)",
    "doenet-w0209":
        "the core's English isn't the entry's (principles/answers.md)",
    "doenet-w0212":
        "the core's English isn't the entry's (principles/lists.md)",
    "doenet-w0213":
        "sends no args: the entry shows its blanks (principles/choices.md)",
    "doenet-w0217":
        "sends no args: the entry shows its blanks (tags/slider.md)",
    "doenet-w0220": "the core's English isn't the entry's (tags/textInput.md)",
    "doenet-w0223":
        "sends no args: the entry shows its blanks (principles/actions.md)",
    "doenet-w0249":
        "the core's English isn't the entry's (principles/lists.md)",
    "doenet-w0268":
        "the core's English isn't the entry's (principles/lists.md)",
};

/** A diagnostic as the headless cells core gives it. */
type Reported = {
    code?: string;
    message?: string;
    args?: DiagnosticArgs;
};

describe("the cells core's coded diagnostics", () => {
    it("say what their catalog entry says, filled with the args they send", async () => {
        const made = await headlessFactory("cells");
        // Per code: whether it was seen, and the first place it differs.
        const seen = new Set<string>();
        const differs = new Map<string, string>();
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
                        const english = formatEnglishDiagnostic(code, d.args);
                        if (
                            english !== (d.message ?? "") &&
                            !differs.has(code)
                        ) {
                            differs.set(
                                code,
                                `${file}: ${c.name}\n    sent:   ${d.message}\n    filled: ${english}`,
                            );
                        }
                    }
                } finally {
                    await core.terminate();
                }
            }
        }
        const unlisted = [...differs]
            .filter(([code]) => !(code in KNOWN_GAPS))
            .map(([code, where]) => `${code} at ${where}`);
        const settled = Object.keys(KNOWN_GAPS).filter(
            (code) => seen.has(code) && !differs.has(code),
        );
        const unseen = Object.keys(KNOWN_GAPS).filter(
            (code) => !seen.has(code),
        );
        expect(
            unlisted,
            "codes whose entry, filled, isn't the message",
        ).toEqual([]);
        expect(settled, "listed codes that now agree: take them off").toEqual(
            [],
        );
        expect(unseen, "listed codes no case reaches").toEqual([]);
    }, 1_800_000);
});
