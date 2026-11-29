/**
 * A math is one value; several values are a list (option D, which amends
 * D46.9). Each `<math>` child of a list of maths or numbers (`<list>`,
 * `<mathList>`, `<numberList>` and the lists built on them) is one entry,
 * whatever its value, so a `<math>` written there with a comma outside
 * brackets (`<list><math>1, 2</math></list>`) would show several values as
 * one entry. That is an error at load (`doenet-e0098`), in place of the
 * `<math>`, suggesting the items be written in the list itself
 * (`<list>1, 2</list>`), whose text is split at its commas.
 *
 * Commas inside brackets (a tuple `(1, 2)`, an interval, a set, the
 * arguments of a function) are one value, so not an error. Only the text
 * written in the `<math>` is read: a reference among it (`$a, 2` has a
 * comma; `$a` alone has none) is opaque, as for the rule that splits a
 * list's text (`listSplittingOf`). A math whose value is a list only when
 * the document runs (a reference to an input given `1, 2`) is one entry.
 *
 * A top-level comma in a `<math>` anywhere else is not checked here.
 *
 * Runs after `decideListTypesAtLoad`, so a `<list>` is its typed list, and
 * before the sugar, so the children are as written.
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { listSplittingOf } from "@doenet/parser/list-separation";
import { codedDiagnostic, DiagnosticError } from "../diagnostics";
import { convertToErrorComponent } from "./errors";
import { allComponents } from "./copiedAwards";
import { writtenComponentType } from "../listTypes";
import { unwrapSource } from "./convertNormalizedDast";
import { doenetMLReferenceAsWritten } from "../sourceLocation";

/**
 * Make each `<math>` written with a comma outside brackets as a child of a
 * list of maths or numbers in `serializedComponents` an error, in its place
 * (see above), and return the diagnostics.
 */
export function mathCommasInListAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    sources?: readonly string[];
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    for (const list of allComponents(serializedComponents)) {
        if (
            !["mathList", "numberList"].some((base) =>
                inherits(list.componentType, base),
            )
        ) {
            continue;
        }
        for (const child of list.children ?? []) {
            if (
                typeof child !== "object" ||
                child.componentType !== "math" ||
                !hasCommaOutsideBrackets(child)
            ) {
                continue;
            }
            const component = writtenComponentType(list);
            const items = writtenContent(child, sources);
            const error = new DiagnosticError({
                code: "doenet-e0098",
                args: {
                    component,
                    hasItems: items === undefined ? "no" : "yes",
                    items: items ?? "",
                },
            });
            const { component: errorComponent } = convertToErrorComponent(
                child,
                error,
            );
            for (const key of Object.keys(child)) {
                delete (child as any)[key];
            }
            Object.assign(child, errorComponent);
            diagnostics.push(
                codedDiagnostic({
                    type: "error",
                    code: "doenet-e0098",
                    args: error.args as any,
                    position: errorComponent.position,
                    sourceDoc: errorComponent.sourceDoc,
                }),
            );
        }
    }

    return diagnostics;
}

/**
 * Whether the text written in `math` has a comma outside brackets (the rule
 * that splits a list's text would split it at commas). A component among
 * its children is opaque.
 */
function hasCommaOutsideBrackets(math: SerializedComponent) {
    const texts = (math.children ?? []).filter(
        (child): child is string => typeof child === "string",
    );
    if (!texts.some((text) => text.includes(","))) {
        return false;
    }
    const { splitting } = listSplittingOf(texts);
    return splitting.separator === "comma" && splitting.bracketsGroup;
}

/**
 * The content of `math` as written, trimmed (`1, 2`, `$a, 2`), for the
 * suggestion, or `undefined` when a child is neither text nor a reference.
 */
function writtenContent(
    math: SerializedComponent,
    sources: readonly string[] | undefined,
) {
    let content = "";
    for (const child of math.children ?? []) {
        if (typeof child === "string") {
            content += child;
            continue;
        }
        const ref: any =
            child.componentType === "_copy" && child.extending
                ? unwrapSource(child.extending as any)
                : undefined;
        if (!ref?.originalPath) {
            return undefined;
        }
        content += doenetMLReferenceAsWritten(ref.originalPath, sources);
    }
    return content.replace(/\s+/g, " ").trim();
}
