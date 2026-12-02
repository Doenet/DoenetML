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
import { literalText } from "./choiceErrorsAtLoad";
import { allComponents } from "./copiedAwards";
import { writtenComponentType } from "../listTypes";
import { unwrapSource } from "./convertNormalizedDast";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { hasCommaOutsideBrackets as commaOutsideBrackets } from "./listsInMathAtLoad";
import { LIST_INPUT as LIST_INPUT_TYPE } from "./listInputsAtLoad";
import { documentReferents } from "./valueReferences";
import { listReferenceReader } from "./listArgumentsAtLoad";

/**
 * Whether `content`, the children of a math as written, has a comma outside
 * brackets (`hasCommaOutsideBrackets`, braces read as brackets in LaTeX
 * too). A LaTeX control symbol is not a comma: `\,` is a thin space
 * (`\int x\,dx`, `1\,000`), and `\\` a line break.
 */
export function mathHasCommaOutsideBrackets(
    content: readonly (SerializedComponent | string)[],
) {
    return commaOutsideBrackets(
        content.map((child) =>
            typeof child === "string"
                ? child.replace(/\\(\\|[,;:! ])/g, " ")
                : child,
        ),
    );
}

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
                    where: "list",
                    component,
                    attribute: "",
                    fix: "",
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
    math: { children?: (SerializedComponent | string)[] },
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

/**
 * A math is one value (D81 item 1), so a top-level comma in any math the
 * author wrote is an error at load (`doenet-e0098`), decided from the text
 * (TYPE-1), not only in a list (above). Commas inside brackets (a tuple, an
 * interval, a set, a function's arguments, `\{…\}`, `\left(…\right)`) are
 * one value, and a reference among the text is opaque, as above.
 *
 * - a `<math>` written anywhere: the message suggests a `<list>`
 *   (`<list>1, 2</list>`); it is made the error in its place, as in a list,
 *   where its parent shows a child's error (a `<p>`, a section, the
 *   document), and a blank elsewhere (an award, a `<graph>`, a `<setup>`),
 *   so that parent isn't lost (DIAG-5, `showsChildError`);
 * - a math attribute (`prefill="1, 2"`, `x="1, 2"`) is made a blank (`＿`):
 *   an attribute's value can't be several, so the message names the
 *   attribute and suggests the fix that fits it (`<mathInput list>` for a
 *   `prefill`, `and` for `assumptions`, brackets otherwise);
 * - a math the sugar of another tag makes from what is written in it
 *   (`<mathInput>1, 2</mathInput>`, `<function>x, y</function>`, `<updateValue
 *   newValue="1, 2">` with a math target, an award's text when the answer
 *   isn't a list) is made a blank, naming the tag written, or the attribute
 *   it was written in (`newValue`) (`afterSugar`).
 *
 * Not judged: the math of a `<mathInput list>` (its content and `prefill`
 * are a list, D81 item 3), a math in a list of maths or numbers (above),
 * and `<m>`, `<me>`, `<md>`, which show LaTeX and hold no math (COMP-2).
 * Text keeps its commas (a text is one text).
 *
 * Runs twice: before the sugar (`afterSugar` false), after the answers'
 * and `<updateValue>`s' types are decided, which read a written `<math>`
 * (an award's `<math>1, 2</math>` still makes the answer a list answer, so
 * it gets a list input); and after the sugar (`afterSugar` true), for the
 * maths the sugar made.
 */
export function mathCommasAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
    afterSugar,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    sources?: readonly string[];
    afterSugar: boolean;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    /** A list of maths or numbers, whose math children are judged above. */
    function isMathOrNumberList(componentType: string) {
        return ["mathList", "numberList"].some((base) =>
            inherits(componentType, base),
        );
    }

    /** A tag as the author wrote it. */
    function tagOf(component: SerializedComponent) {
        const written = writtenComponentType(component);
        if (written === LIST_INPUT_TYPE) {
            return "mathInput";
        }
        return componentInfoObjects.componentTypeAsWritten(written) ?? written;
    }

    /**
     * Whether `parent` shows the error of a child in error in its place
     * (a `<p>`, a section, a list, the document). Any other parent would
     * itself be made the error, losing what else it holds (an `<answer>`
     * holding the award, a `<graph>` holding the point; DIAG-5), so there
     * the math is a blank instead, and the error is reported at it.
     */
    function showsChildError(parent: SerializedComponent | undefined) {
        return (
            parent !== undefined &&
            componentInfoObjects.allComponentClasses[parent.componentType]
                ?.canDisplayChildErrors === true
        );
    }

    function report({
        math,
        owner,
        args,
    }: {
        math: SerializedComponent;
        owner?: SerializedComponent;
        args: Record<string, string>;
    }) {
        // a math the sugar made has no place of its own: the tag it was
        // written in stands for it (DIAG-4)
        const located = math.position ? math : (owner ?? math);
        const items = writtenContent(math, sources);
        const allArgs = {
            component: "",
            attribute: "",
            fix: "",
            ...args,
            hasItems: items === undefined ? "no" : "yes",
            items: items ?? "",
        };
        if (args.where === "math" && showsChildError(owner)) {
            const error = new DiagnosticError({
                code: "doenet-e0098",
                args: allArgs,
            });
            const { component: errorComponent } = convertToErrorComponent(
                math,
                error,
            );
            for (const key of Object.keys(math)) {
                delete (math as any)[key];
            }
            Object.assign(math, errorComponent);
            diagnostics.push(
                codedDiagnostic({
                    type: "error",
                    code: "doenet-e0098",
                    args: error.args as any,
                    position: errorComponent.position,
                    sourceDoc: errorComponent.sourceDoc,
                }),
            );
            return;
        }
        diagnostics.push(
            codedDiagnostic({
                type: "error",
                code: "doenet-e0098",
                args: allArgs as any,
                position: located.position,
                sourceDoc: located.sourceDoc ?? math.sourceDoc,
            }),
        );
        // the blank: a math with nothing in it
        math.children = [];
    }

    /**
     * Visit `component`, the child (`attributeName` undefined) or the
     * attribute `attributeName` of `owner`; `host` is the tag written whose
     * attribute or content a component the sugar makes belongs to.
     */
    function visit(
        component: SerializedComponent,
        owner: SerializedComponent | undefined,
        attributeName: string | undefined,
        host:
            { component: SerializedComponent; attribute?: string } | undefined,
    ) {
        // `newValue` for a list target is a list (D85 item 1):
        // `<updateValue target="$l" newValue="1, 2">` sets two entries
        if (
            attributeName === "newValue" &&
            owner?.doenetAttributes?.newValueIsList
        ) {
            return;
        }
        // a list compared with an answer's plain `<mathInput>` is reported
        // already (`doenet-w0221`, `answerTypesAtLoad.ts`), and the math the
        // award's sugar makes of it is what that compares
        if (
            afterSugar &&
            component.doenetAttributes?.listComparedWithOneValue
        ) {
            return;
        }
        if (
            component.componentType === "math" &&
            !(owner && owner.componentType === LIST_INPUT_TYPE) &&
            !(owner && isMathOrNumberList(owner.componentType)) &&
            mathHasCommaOutsideBrackets(component.children ?? [])
        ) {
            judge(component, owner, attributeName, host);
            return;
        }
        // a component the sugar makes to hold an attribute's value
        // (`newValue` of an `<updateValue>`) belongs to that attribute
        const holder =
            attributeName !== undefined &&
            owner &&
            component.componentType.startsWith("_")
                ? { component: owner, attribute: attributeName }
                : component.componentType.startsWith("_") && host
                  ? host
                  : { component };
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                visit(child, component, undefined, holder);
            }
        }
        for (const [name, attribute] of Object.entries(
            component.attributes ?? {},
        )) {
            if (attribute.type === "component") {
                visit(attribute.component, component, name, {
                    component,
                    attribute: name,
                });
            }
        }
        if (!afterSugar && component.componentType === "_copy") {
            judgeCopyAttributes(component);
        }
    }

    /**
     * A math attribute written on a tag made with `extend` or `copy`
     * (`<math extend="$m" assumptions="x > 0, y > 0"/>`) is made when the
     * reference is, so it is still the text written: judged here, as it
     * would be on the tag written plainly.
     */
    function judgeCopyAttributes(copy: SerializedComponent) {
        const createdAttribute = copy.attributes?._createComponentOfType;
        const created =
            createdAttribute === undefined
                ? undefined
                : literalText(createdAttribute as any);
        const componentClass =
            created === undefined
                ? undefined
                : componentInfoObjects.allComponentClasses[created];
        if (!componentClass) {
            return;
        }
        const attributesObj = componentClass.createAttributesObject();
        const copyAttributesObj =
            componentInfoObjects.allComponentClasses._copy.createAttributesObject();
        for (const [name, attribute] of Object.entries(copy.attributes ?? {})) {
            const attr: any = attribute;
            if (
                attr.type !== "unresolved" ||
                Object.hasOwn(copyAttributesObj, name) ||
                attributesObj[name]?.createComponentOfType !== "math" ||
                (created === LIST_INPUT_TYPE && name === "prefill") ||
                !mathHasCommaOutsideBrackets(attr.children ?? [])
            ) {
                continue;
            }
            const items = writtenContent(attr, sources);
            diagnostics.push(
                codedDiagnostic({
                    type: "error",
                    code: "doenet-e0098",
                    args: {
                        where: "attribute",
                        component: tagOf({
                            ...copy,
                            componentType: created!,
                        }),
                        attribute: name,
                        fix: fixOf(created!, name),
                        hasItems: items === undefined ? "no" : "yes",
                        items: items ?? "",
                    } as any,
                    position: attr.position ?? copy.position,
                    sourceDoc: attr.sourceDoc ?? copy.sourceDoc,
                }),
            );
            // the blank (an attribute written empty is an error of its
            // own, `doenet-e0072`)
            attr.children = ["\uff3f"];
        }
    }

    /** The fix the message suggests for the math attribute `attribute`. */
    function fixOf(componentType: string, attribute: string) {
        return attribute === "prefill" && inherits(componentType, "mathInput")
            ? "listInput"
            : attribute === "assumptions"
              ? "and"
              : "brackets";
    }

    function judge(
        math: SerializedComponent,
        owner: SerializedComponent | undefined,
        attributeName: string | undefined,
        host:
            { component: SerializedComponent; attribute?: string } | undefined,
    ) {
        const attribute =
            attributeName ?? (afterSugar ? host?.attribute : undefined);
        const hostComponent =
            attributeName !== undefined ? owner : host?.component;
        if (attribute !== undefined && hostComponent) {
            const tag = tagOf(hostComponent);
            report({
                math,
                owner: hostComponent,
                args: {
                    where: "attribute",
                    component: tag,
                    attribute,
                    fix: fixOf(hostComponent.componentType, attribute),
                },
            });
            return;
        }
        if (!afterSugar || !hostComponent || hostComponent === math) {
            // a `<math>` as written
            report({
                math,
                owner,
                args: { where: "math", component: "math" },
            });
            return;
        }
        // made by the sugar of `hostComponent` from what is written in it
        report({
            math,
            owner: hostComponent,
            args: {
                where: "content",
                component: tagOf(hostComponent),
                fix: inherits(hostComponent.componentType, "mathInput")
                    ? "listInput"
                    : "list",
            },
        });
    }

    /**
     * Mark each `<updateValue>` whose target is a list (a collection, a
     * property holding several values such as `$P.xs`, a `<mathInput
     * list>`, or a one-shown-thing that may show one; `namesList`), read
     * from the DoenetML (TYPE-1): its `newValue` is a list (D85 item 1), not
     * judged here.
     */
    function markListTargets() {
        const updates = allComponents(serializedComponents).filter(
            (component) => component.componentType === "updateValue",
        );
        if (updates.length === 0) {
            return;
        }
        const { namesList } = listReferenceReader({
            componentInfoObjects,
            referents: documentReferents({
                serializedComponents,
                componentInfoObjects,
                typeRepeatValues: true,
            }),
        });
        for (const update of updates) {
            const references: SerializedComponent[] =
                (update.attributes?.target as any)?.references ?? [];
            if (references.length === 1 && namesList(references[0])) {
                update.doenetAttributes = {
                    ...update.doenetAttributes,
                    newValueIsList: true,
                };
            }
        }
    }
    if (!afterSugar) {
        markListTargets();
    }

    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component, undefined, undefined, undefined);
        }
    }

    return diagnostics;
}
