/**
 * An attribute a tag has that does nothing as written, because the tag's
 * mode doesn't read it (`mean` on `<sampleRandomNumbers type="uniform">`,
 * `from` on a gaussian one), is a warning at the attribute saying why
 * (`doenet-w0217`, DIAGNOSTICS-2.8, DIAGNOSTICS-2.1), not silence. It is decided when the
 * document loads, from what is written: the attribute declares the modes
 * that read it (`appliesOnlyWhen` in its definition), and the mode is the
 * attribute that picks it, written as a literal, or its default when not
 * written. A mode written with a reference (`type="$t"`), or as a value the
 * attribute doesn't take (reported for itself), decides nothing, and is not
 * warned of. On a tag written with `copy`, `copyWithState` or `extend`, the
 * mode is the one the copy will have: written on it, else written on what
 * it is made from, else its default, when the DoenetML says what that is
 * (#2738 item 6).
 */
import { codedDiagnostic } from "../diagnostics";
import type { DiagnosticRecord } from "@doenet/utils";
import type { AttributeDefinition } from "./types";
import type { UnflattenedAttribute } from "./intermediateTypes";

export function attributesIgnoredInModeDiagnostics({
    unflattenedAttributes,
    classAttributes,
    componentType,
    source,
}: {
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
    classAttributes: Record<string, AttributeDefinition<any>>;
    /** The tag as the author wrote it, for the message. */
    componentType: string;
    /**
     * On a tag written with `copy`, `copyWithState` or `extend`, the
     * attributes written on what it is made from, which give the mode when
     * the tag doesn't write it (#2738 item 6), or `null` when the DoenetML
     * doesn't say what that is (a property, an index, a source made from
     * another), so a mode not written decides nothing.
     */
    source?: {
        attributes: Record<string, Pick<UnflattenedAttribute, "children">>;
        madeFromAnother: boolean;
    } | null;
}): DiagnosticRecord[] {
    const diagnostics: DiagnosticRecord[] = [];
    for (const [attrName, attribute] of Object.entries(unflattenedAttributes)) {
        const appliesOnlyWhen = Object.hasOwn(classAttributes, attrName)
            ? classAttributes[attrName].appliesOnlyWhen
            : undefined;
        if (!appliesOnlyWhen) {
            continue;
        }
        const mode = modeAsWritten({
            attrName: appliesOnlyWhen.attribute,
            unflattenedAttributes,
            classAttributes,
            source,
        });
        if (mode === undefined || appliesOnlyWhen.values.includes(mode.value)) {
            continue;
        }
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0217",
                args: {
                    attribute: attrName,
                    componentType,
                    mode: appliesOnlyWhen.attribute,
                    value: mode.spelled,
                    values: {
                        list: appliesOnlyWhen.values.map(
                            (value) =>
                                `\`${spelling(value, appliesOnlyWhen.attribute, classAttributes)}\``,
                        ),
                        type: "disjunction",
                    },
                    written: mode.written ? "true" : "false",
                },
                position: attribute.position,
                sourceDoc: attribute.sourceDoc,
            }),
        );
    }
    return diagnostics;
}

/**
 * The mode the attribute `attrName` picks, as the DoenetML gives it: in
 * lower case (`value`), as its valid values spell it (`spelled`), and
 * whether it is written. `undefined` when the DoenetML doesn't give one:
 * written with a reference, as a value it doesn't take, or not written,
 * with no default.
 */
function modeAsWritten({
    attrName,
    unflattenedAttributes,
    classAttributes,
    source,
}: {
    attrName: string;
    unflattenedAttributes: Record<string, UnflattenedAttribute>;
    classAttributes: Record<string, AttributeDefinition<any>>;
    source?: Parameters<typeof attributesIgnoredInModeDiagnostics>[0]["source"];
}): { value: string; spelled: string; written: boolean } | undefined {
    const definition = classAttributes[attrName];
    if (!definition) {
        return undefined;
    }
    let text: unknown;
    // written on the tag, or, on a copy, on what it is made from
    const writtenOn = Object.hasOwn(unflattenedAttributes, attrName)
        ? unflattenedAttributes
        : source && Object.hasOwn(source.attributes, attrName)
          ? source.attributes
          : undefined;
    const written = writtenOn !== undefined;
    if (writtenOn) {
        const children = writtenOn[attrName].children;
        if (!children.every((child) => typeof child === "string")) {
            return undefined;
        }
        text = children.join("").trim();
    } else if (source === null || source?.madeFromAnother) {
        // what it is made from isn't known as written
        return undefined;
    } else {
        text = definition.defaultValue ?? definition.defaultPrimitiveValue;
    }
    const isBoolean = definition.createComponentOfType === "boolean";
    if (isBoolean && typeof text === "boolean") {
        text = String(text);
    } else if (isBoolean && written && text === "") {
        // a boolean written with no value (`asToggleButton`) is true
        text = "true";
    }
    if (typeof text !== "string" || text === "") {
        return undefined;
    }
    const value = text.toLowerCase();
    const valid = isBoolean
        ? ["true", "false"]
        : definition.validValues?.map((entry) => entry.value.toLowerCase());
    if (!valid?.includes(value)) {
        return undefined;
    }
    return {
        value,
        spelled: spelling(value, attrName, classAttributes),
        written,
    };
}

/** `value` as the valid values of the attribute `attrName` spell it. */
function spelling(
    value: string,
    attrName: string,
    classAttributes: Record<string, AttributeDefinition<any>>,
) {
    return (
        classAttributes[attrName]?.validValues?.find(
            (entry) => entry.value.toLowerCase() === value,
        )?.value ?? value
    );
}
