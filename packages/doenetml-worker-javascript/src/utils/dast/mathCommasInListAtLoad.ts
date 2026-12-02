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
import { listSplittingOf, splitListText } from "@doenet/parser/list-separation";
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
            const error = new DiagnosticError({
                code: "doenet-e0098",
                args: messageArgs(writtenContent(child, sources), {
                    where: "list",
                    component,
                }),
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
 * The arguments of the message of `doenet-e0098` (see the catalog):
 * `args`, with the content written, `items` (`writtenContent`), and what
 * the suggestion is made of: for `assumptions` (`fix` `and`), the
 * assumptions written joined with `and` (`joined`); for a number that may
 * be written with a thousands separator (`1,000`), the number without it
 * (`thousands`, `plain`).
 */
function messageArgs(
    items: string | undefined,
    args: Record<string, string>,
): Record<string, string> {
    const allArgs: Record<string, string> = {
        component: "",
        attribute: "",
        fix: "",
        thousands: "no",
        plain: "",
        joined: "",
        ...args,
        hasItems: items === undefined ? "no" : "yes",
        items: items ?? "",
    };
    if (items !== undefined && allArgs.fix === "and") {
        allArgs.joined = splitListText(items)
            .entries.map((entry) => entry.trim())
            .filter((entry) => entry !== "")
            .join(" and ");
    }
    if (
        items !== undefined &&
        allArgs.where === "number" &&
        /^[+-]?\d{1,3}(,\d{3})+(\.\d*)?$/.test(items)
    ) {
        allArgs.thousands = "yes";
        allArgs.plain = items.replace(/,/g, "");
    }
    return allArgs;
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
 * The types of tag that `mathCommasAtLoad` may make the error in its place
 * whose copy of the error is a blank (＿): a bare reference to one is typed
 * as a copy of it (`typeReferencesToTagsShownAsError`).
 */
const BLANK_WHEN_COPIED = new Set(["math", "number", "integer", "interval"]);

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
 *   it was written in (`newValue`) (`afterSugar`);
 * - the content of a `<number>` or `<integer>` (one number; the message
 *   suggests a `<list>` in its place, or, for what may be a thousands
 *   separator (`1,000`), the number without the comma), and of a
 *   `<point>`, `<vector>` or `<interval>`, and their `coords` (or
 *   `displacement`), which are one object (the message suggests a tuple
 *   in brackets, `(1, 2)`): the tag written is made the error where its
 *   parent shows a child's error, as a `<math>` is, and its value a blank
 *   elsewhere.
 *
 * Not judged: the math of a `<mathInput list>` (its content and `prefill`
 * are a list, D81 item 3), a math in a list of maths or numbers (above),
 * and `<m>`, `<me>`, `<md>`, which show LaTeX and hold no math (COMP-2).
 * Text keeps its commas (a text is one text).
 *
 * Runs twice: before the sugar (`afterSugar` false), after the answers'
 * and `<updateValue>`s' types are decided (a `<math>` is one value, so an
 * award's `<math>1, 2</math>` gives the answer a plain `<mathInput>`, and
 * no credit until the author writes a `<list>`); and after the sugar
 * (`afterSugar` true), for the maths and coordinates the sugar made.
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
        written,
    }: {
        math: SerializedComponent;
        owner?: SerializedComponent;
        args: Record<string, string>;
        /**
         * The tag written that holds the value in error (a `<math>`, a
         * `<number>`, a `<point>` whose content the sugar made its
         * `coords`) and its parent: it is made the error in its place
         * where that parent shows a child's error.
         */
        written?: {
            component: SerializedComponent;
            parent: SerializedComponent | undefined;
        };
    }) {
        // a math the sugar made has no place of its own: the tag it was
        // written in stands for it (DIAG-4)
        const located = math.position ? math : (owner ?? math);
        const allArgs = messageArgs(writtenContent(math, sources), args);
        const shown =
            written ??
            (args.where === "math"
                ? { component: math, parent: owner }
                : undefined);
        if (shown && showsChildError(shown.parent)) {
            const target = shown.component;
            if (BLANK_WHEN_COPIED.has(target.componentType)) {
                shownAsError.set(target.componentIdx, target.componentType);
            }
            const error = new DiagnosticError({
                code: "doenet-e0098",
                args: allArgs,
            });
            const { component: errorComponent } = convertToErrorComponent(
                target,
                error,
            );
            for (const key of Object.keys(target)) {
                delete (target as any)[key];
            }
            Object.assign(target, errorComponent);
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
        // `newValue` for a `<mathInput list>` target is a list, as typed
        // into it (D85 item 5): `<updateValue target="$mi" newValue="1, 2">`
        // sets two items (`markListInputTargets`)
        if (
            attributeName === "newValue" &&
            owner?.doenetAttributes?.newValueKeepsCommas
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
        if (judgeObject(component, owner, attributeName)) {
            return;
        }
        if (attributeName !== undefined && owner) {
            attributeHosts.set(component, {
                component: owner,
                attribute: attributeName,
            });
        } else if (owner) {
            parents.set(component, owner);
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
     * The type of each tag written made the error in its place, of a type
     * whose copy of the error is a blank (`BLANK_WHEN_COPIED`).
     */
    const shownAsError = new Map<number, string>();

    /**
     * A bare reference (`$m`) to a tag made the error in its place (a
     * `<math>`, a `<number>`) names one of that type (TYPE-1): it is made
     * as a copy of that type (`<math copy="$m"/>`), a blank, as a bare one
     * shows (＿), the error being reported once, where it is written
     * (DIAG-5). So an answer reading it (`<answer>$m</answer>`, or a
     * `<select>` of options holding it) still gets its plain input rather
     * than none. Not a `<point>` or `<vector>`: a copy of the error would
     * be one at the origin, drawn in a graph, so a reference to one stays
     * missing (it shows nothing).
     */
    function typeReferencesToTagsShownAsError() {
        if (shownAsError.size === 0) {
            return;
        }
        for (const reference of allComponents(serializedComponents)) {
            if (
                reference.componentType !== "_copy" ||
                reference.attributes?._createComponentOfType !== undefined ||
                !reference.extending
            ) {
                continue;
            }
            const ref: any = unwrapSource(reference.extending as any);
            const componentType = ref
                ? shownAsError.get(ref.nodeIdx)
                : undefined;
            if (
                componentType !== undefined &&
                (ref.unresolvedPath ?? []).length === 0
            ) {
                reference.attributes = {
                    ...reference.attributes,
                    _createComponentOfType: {
                        type: "primitive",
                        name: "_createComponentOfType",
                        primitive: { type: "string", value: componentType },
                    } as any,
                };
            }
        }
    }

    /** The parent of each component visited as a child. */
    const parents = new Map<SerializedComponent, SerializedComponent>();
    /** The tag and attribute each component visited as an attribute is of. */
    const attributeHosts = new Map<
        SerializedComponent,
        { component: SerializedComponent; attribute: string }
    >();

    /**
     * Judge `component` if it is one value or object the author wrote with
     * a comma outside brackets that isn't a `<math>` (see above): a
     * `<number>`/`<integer>` or `<interval>` written (before the sugar), a
     * `coords`/`displacement` written (before the sugar) or made by the
     * sugar of a `<point>`/`<vector>` from its content (after it).
     * Return whether it was judged.
     */
    function judgeObject(
        component: SerializedComponent,
        owner: SerializedComponent | undefined,
        attributeName: string | undefined,
    ) {
        const type = component.componentType;
        const isNumber = type === "number" || type === "integer";
        const isCoords =
            type === "coords" &&
            (attributeName === "coords" || attributeName === "displacement");
        if (
            !(
                (!afterSugar &&
                    attributeName === undefined &&
                    (isNumber || type === "interval")) ||
                isCoords
            ) ||
            !mathHasCommaOutsideBrackets(component.children ?? [])
        ) {
            return false;
        }
        if (isNumber || type === "interval") {
            report({
                math: component,
                owner,
                args: isNumber
                    ? { where: "number", component: type }
                    : { where: "content", component: type, fix: "brackets" },
                written: { component, parent: owner },
            });
            return true;
        }
        if (!afterSugar || !owner) {
            // `<point coords="1, 2">`
            report({
                math: component,
                owner,
                args: {
                    where: "attribute",
                    component: owner ? tagOf(owner) : type,
                    attribute: attributeName!,
                    fix: "brackets",
                },
            });
            return true;
        }
        // made by the sugar of the `<point>` or `<vector>` `owner` from its
        // content; a point made for an attribute (`<vector head="1, 2">`)
        // is that attribute
        const attributeHost = attributeHosts.get(owner);
        if (attributeHost) {
            report({
                math: component,
                owner: attributeHost.component,
                args: {
                    where: "attribute",
                    component: tagOf(attributeHost.component),
                    attribute: attributeHost.attribute,
                    fix: "brackets",
                },
            });
            return true;
        }
        report({
            math: component,
            owner,
            args: {
                where: "content",
                component: tagOf(owner),
                fix: "brackets",
            },
            written: { component: owner, parent: parents.get(owner) },
        });
        return true;
    }

    /**
     * A math attribute written on a tag made with `extend` or `copy`
     * (`<math extend="$m" assumptions="x > 0, y > 0"/>`), or one of
     * coordinates or a point (`<point extend="$P" coords="1, 2"/>`,
     * `<vector extend="$v" head="1, 2"/>`), is made when the reference is,
     * so it is still the text written: judged here, as it would be on the
     * tag written plainly.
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
        // a `<mathInput list>`'s maths are a list (D81 item 3), as when
        // written plainly (`visit`)
        if (!componentClass || created === LIST_INPUT_TYPE) {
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
                !["math", "coords", "point"].includes(
                    attributesObj[name]?.createComponentOfType ?? "",
                ) ||
                !mathHasCommaOutsideBrackets(attr.children ?? [])
            ) {
                continue;
            }
            diagnostics.push(
                codedDiagnostic({
                    type: "error",
                    code: "doenet-e0098",
                    args: messageArgs(writtenContent(attr, sources), {
                        where: "attribute",
                        component: tagOf({
                            ...copy,
                            componentType: created!,
                        }),
                        attribute: name,
                        fix: fixOf(created!, name),
                    }) as any,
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
     * Mark each `<updateValue>` whose target is a `<mathInput list>`
     * (`$mi`, read from the DoenetML, TYPE-1): its `newValue` is what is
     * typed into the input (D85 item 5), a list whose commas separate items
     * (D81 item 3), so it is not judged. Any other target decides how
     * `newValue` is read (D54): a list target's (`<mathList>`, `<list>`, …)
     * is built at load as a list of its entry type (D85 item 1,
     * `updateValueTypesAtLoad.ts`), a list, not a math, so not judged
     * either; a math target's (`$P.xs` too, one tuple) is one math, and a
     * top-level comma in it is the error.
     *
     * Its own mark (`newValueKeepsCommas`), not `newValueIsList`, which
     * says `newValue` was built as a list.
     */
    function markListInputTargets() {
        const updates = allComponents(serializedComponents).filter(
            (component) => component.componentType === "updateValue",
        );
        if (updates.length === 0) {
            return;
        }
        const referents = documentReferents({
            serializedComponents,
            componentInfoObjects,
            typeRepeatValues: true,
        });
        const allClasses = componentInfoObjects.allComponentClasses as Record<
            string,
            any
        >;
        for (const update of updates) {
            const references: SerializedComponent[] =
                (update.attributes?.target as any)?.references ?? [];
            if (references.length !== 1) {
                continue;
            }
            const ref: any = references[0].extending
                ? unwrapSource(references[0].extending as any)
                : undefined;
            if (
                !ref ||
                ref.nodeIdx < 0 ||
                (ref.unresolvedPath ?? []).length > 0
            ) {
                continue;
            }
            const referentType = referents.referentType(ref.nodeIdx);
            if (
                referentType !== undefined &&
                allClasses[referentType]?.valueListEntryType !== undefined
            ) {
                update.doenetAttributes = {
                    ...update.doenetAttributes,
                    newValueKeepsCommas: true,
                };
            }
        }
    }
    if (!afterSugar) {
        markListInputTargets();
    }

    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component, undefined, undefined, undefined);
        }
    }
    typeReferencesToTagsShownAsError();

    return diagnostics;
}
