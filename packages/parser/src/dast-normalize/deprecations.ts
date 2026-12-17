import { Plugin } from "unified";
import { DastElement, DastError, DastRoot } from "../types";
import { codedDastError } from "../coded-dast-error";
import { visitIncludingPathIndices } from "../pretty-printer/normalize/utils/visit";
import { isDastElement } from "../types-util";
import {
    TYPED_LIST_TAGS,
    isTypedListTag,
    typedListTagDeprecation,
    extendSourceText,
} from "../typed-list-tags";

/**
 * A rule names the attributes it is about rather than carrying a finished
 * sentence.
 *
 * The registry used to hold seventeen hand-written strings that differed only
 * in two identifiers, which no translation could reach and which had to be
 * kept in step by hand. Now each rule carries the pieces, one code covers each
 * shape of message, and the English is assembled in one place beside the code
 * that names it (#1518).
 */
type AttributeRenameRule = {
    /** The deprecated attribute, in the casing the message should show. */
    from: string;
    /** The attribute that replaces it. */
    to: string;
    /**
     * The component the message names, when naming one is right.
     *
     * Left out for a rename that applies to every component accepting the
     * attribute: the message would otherwise single out whichever component
     * the author happened to use, as if the rule were narrower than it is.
     */
    component?: string;
};

type AttributeRemovalRule = {
    /** The dropped attribute, in the casing the message should show. */
    attribute: string;
    /** The component it is dropped from. */
    component: string;
};

/**
 * A rename of one *value* of an attribute, leaving the attribute name alone.
 *
 * Scoped to a component because the same attribute name can name different
 * things on different components: `labelPosition` on an input picks a side of
 * the input in DOM order, and `left`/`right` there deserve the logical
 * `start`/`end`, while `labelPosition` on a `<point>` places a label in
 * coordinate space, where left is left in every writing direction.
 */
type AttributeValueRenameRule = {
    /** The attribute the value belongs to, in the casing to show. */
    attribute: string;
    /** The deprecated value, in the casing the message should show. */
    from: string;
    /** The value that replaces it. */
    to: string;
    /** The component the message names. */
    component: string;
};

type DeprecationRegistry = {
    attributeRenames: Record<string, Record<string, AttributeRenameRule>>;
    attributeRemovals: Record<string, Record<string, AttributeRemovalRule>>;
    /**
     * Keyed by component, then by lower-cased attribute name, then by
     * lower-cased deprecated value.
     */
    attributeValueRenames: Record<
        string,
        Record<string, Record<string, AttributeValueRenameRule>>
    >;
};

/**
 * Indexed view of the registry, built once at module load. The component-name
 * keys are kept verbatim (component names are case-sensitive), but the inner
 * attribute-name keys are lower-cased so the deprecation pass can match
 * attributes case-insensitively. Without this, `<description WeIgHt="2">`
 * would slip past the deprecation pass and hard-error once `weight` is no
 * longer a valid attribute on `<description>`.
 *
 * Same shape as the registry — only the keys differ — so it is an alias
 * rather than a second declaration to keep in step. The distinct name is what
 * makes a signature say which of the two it wants.
 */
type DeprecationIndex = DeprecationRegistry;

/**
 * All component types that accept scored-section attributes (returnScoredSectionAttributes).
 * Used to register attribute rename deprecations that apply across all of them.
 */
const SCORED_SECTION_COMPONENT_TYPES = [
    "document",
    "section",
    "subsection",
    "subsubsection",
    "paragraphs",
    "aside",
    "objectives",
    "problem",
    "exercise",
    "question",
    "activity",
    "example",
    "definition",
    "note",
    "theorem",
    "part",
    "task",
    "proof",
    "problems",
    "exercises",
    "standinForFutureLayoutTag",
    "externalContent",
    "div",
    "span",
    "ol",
    "ul",
    "li",
    "p",
];

/**
 * Build rename rules for every scored-section component type for a single
 * attribute rename.
 */
function renamedScoredSectionAttribute(
    oldName: string,
    newName: string,
): Record<string, Record<string, AttributeRenameRule>> {
    // No `component`: the rename applies to every scored section, so naming
    // the one the author used would misrepresent the rule.
    const rule: AttributeRenameRule = { from: oldName, to: newName };
    return Object.fromEntries(
        SCORED_SECTION_COMPONENT_TYPES.map((comp) => [
            comp,
            { [oldName]: rule },
        ]),
    );
}

/**
 * Build "deprecated and ignored" removal rules for attributes that are no longer
 * valid on a component. Using such an attribute emits a warning, and the attribute
 * is dropped from the DAST so it does not become an "invalid attribute" error.
 */
function ignoredAttributes(
    componentName: string,
    attributeNames: string[],
): Record<string, AttributeRemovalRule> {
    return Object.fromEntries(
        attributeNames.map((attributeName) => [
            attributeName,
            { attribute: attributeName, component: componentName },
        ]),
    );
}

/**
 * Every component type that takes the input `labelPosition` attribute
 * (the components extending `Input`). Graph components also have a
 * `labelPosition`, and it stays physical — see AttributeValueRenameRule.
 */
const INPUT_COMPONENT_TYPES = [
    "booleanInput",
    "choiceInput",
    "fractionInput",
    "mathInput",
    "matrixInput",
    "textInput",
];

/** Components taking the tabular `hAlign` attribute. */
const TABULAR_HALIGN_COMPONENT_TYPES = ["cell", "row", "tabular"];

/**
 * The tabular border attributes, per component, in the physical names Doenet
 * inherited from PreTeXt's `<tabular>` and the logical names that replace them.
 * Doenet renders these with logical CSS, so `left` on a row is the row's
 * leading edge, which in a right-to-left document is its right edge — the
 * physical name says the opposite of what it does.
 */
const TABULAR_BORDER_RENAMES: Record<string, string[]> = {
    cell: ["right", "bottom"],
    row: ["left", "bottom"],
    tabular: ["top", "left", "bottom", "right"],
};

const BORDER_ATTRIBUTE_REPLACEMENTS: Record<string, string> = {
    left: "startBorder",
    right: "endBorder",
    top: "topBorder",
    bottom: "bottomBorder",
};

function tabularBorderRenames(): Record<
    string,
    Record<string, AttributeRenameRule>
> {
    return Object.fromEntries(
        Object.entries(TABULAR_BORDER_RENAMES).map(([component, edges]) => [
            component,
            Object.fromEntries(
                edges.map((edge) => [
                    edge,
                    {
                        from: edge,
                        to: BORDER_ATTRIBUTE_REPLACEMENTS[edge],
                        component,
                    },
                ]),
            ),
        ]),
    );
}

/**
 * Build value-rename rules for one attribute on one component from a
 * deprecated-value → replacement-value mapping.
 */
function renamedAttributeValues(
    component: string,
    attribute: string,
    mapping: Record<string, string>,
): Record<string, Record<string, AttributeValueRenameRule>> {
    return {
        [attribute]: Object.fromEntries(
            Object.entries(mapping).map(([from, to]) => [
                from,
                { attribute, from, to, component },
            ]),
        ),
    };
}

/** The same value renames applied to each of several component types. */
function renamedAttributeValuesAcross(
    components: string[],
    attribute: string,
    mapping: Record<string, string>,
): DeprecationRegistry["attributeValueRenames"] {
    return Object.fromEntries(
        components.map((component) => [
            component,
            renamedAttributeValues(component, attribute, mapping),
        ]),
    );
}

const SCORED_SECTION_COLORING_RENAMES = renamedScoredSectionAttribute(
    "forceIndividualAnswerColoring",
    "colorAnswersSeparately",
);

/**
 * `submitLabelNoCorrectness` is retired (#349): one
 * `submitLabel`, whose default depends on `showCorrectness`, labels the button
 * whether or not correctness is shown. On `<answer>` and on every scored
 * section, which take the same pair of attributes: those listed, and the
 * tags that take them from a `<div>` or a scored block (`<statement>`,
 * `<introduction>`, `<conclusion>`, `<cascadeMessage>`, `<pretzel>`), on
 * which the attribute would otherwise be invalid.
 */
const SUBMIT_LABEL_RENAMES: Record<
    string,
    Record<string, AttributeRenameRule>
> = {
    ...renamedScoredSectionAttribute("submitLabelNoCorrectness", "submitLabel"),
    ...Object.fromEntries(
        [
            "statement",
            "introduction",
            "conclusion",
            "cascadeMessage",
            "pretzel",
        ].map((component) => [
            component,
            {
                submitLabelNoCorrectness: {
                    from: "submitLabelNoCorrectness",
                    to: "submitLabel",
                },
            },
        ]),
    ),
    answer: {
        submitLabelNoCorrectness: {
            from: "submitLabelNoCorrectness",
            to: "submitLabel",
        },
    },
};

/** Merge per-component rename rules; a later map's rules win on conflict. */
function mergeRenames(
    ...maps: Record<string, Record<string, AttributeRenameRule>>[]
): Record<string, Record<string, AttributeRenameRule>> {
    const merged: Record<string, Record<string, AttributeRenameRule>> = {};
    for (const map of maps) {
        for (const [component, rules] of Object.entries(map)) {
            merged[component] = { ...merged[component], ...rules };
        }
    }
    return merged;
}

const SCORED_SECTION_RENAMES = mergeRenames(
    SCORED_SECTION_COLORING_RENAMES,
    SUBMIT_LABEL_RENAMES,
);

const TABULAR_BORDER_ATTRIBUTE_RENAMES = tabularBorderRenames();

/**
 * Every tag that took `asList`, which is renamed `displayWithCommas`
 * (LISTS-1.1, #2845): the attribute only ever decided how the items are
 * shown, with commas or without, never what they are.
 *
 * Kept by hand, since the parser does not read the schema. It is the list of
 * elements with `displayWithCommas` in
 * `packages/static-assets/src/generated/doenet-schema.json`, and
 * `doenetml-worker-javascript`'s `diagnostics/asListDeprecation.test.ts`
 * checks the two agree. `<cascade>` is not here:
 * it drops `asList` instead (see `attributeRemovals`).
 */
export const DISPLAY_WITH_COMMAS_COMPONENT_TYPES = [
    "activity",
    "anyOrder",
    "aside",
    "binCounts",
    "collect",
    "controlVectors",
    "cumulativeMax",
    "cumulativeMin",
    "cumulativeProduct",
    "cumulativeSum",
    "definition",
    "differences",
    "example",
    "exercise",
    "exercises",
    "functionIterates",
    "group",
    "indexOf",
    "intersection",
    "list",
    "match",
    "module",
    "note",
    "objectives",
    "paragraphs",
    "part",
    "pile",
    "problem",
    "problems",
    "proof",
    "question",
    "repeat",
    "repeatForSequence",
    "samplePrimeNumbers",
    "sampleMultivariateRandomNumber",
    "sampleRandomNumbers",
    "searchSorted",
    "section",
    "select",
    "selectFromSequence",
    "selectPrimeNumbers",
    "selectRandomNumbers",
    "sequence",
    "shuffle",
    "sort",
    "sortIndices",
    "split",
    "subsection",
    "subsubsection",
    "tally",
    "task",
    "theorem",
];

const DEPRECATION_REGISTRY: DeprecationRegistry = {
    attributeRenames: {
        // Merge per-component rules, spreading scored-section rename rules
        // first so component-specific rules take precedence on conflict.
        ...SCORED_SECTION_RENAMES,
        ...TABULAR_BORDER_ATTRIBUTE_RENAMES,
        document: {
            // document already has the scored-section renames (spread above)
            // plus its own documentWideCheckWork rename.
            ...SCORED_SECTION_RENAMES["document"],
            documentWideCheckWork: {
                from: "documentWideCheckWork",
                to: "sectionWideCheckWork",
                component: "document",
            },
        },
        selectFromSequence: {
            sortResults: {
                from: "sortResults",
                to: "sort",
                component: "selectFromSequence",
            },
        },
        selectPrimeNumbers: {
            minValue: {
                from: "minValue",
                to: "from",
                component: "selectPrimeNumbers",
            },
            maxValue: {
                from: "maxValue",
                to: "to",
                component: "selectPrimeNumbers",
            },
            sortResults: {
                from: "sortResults",
                to: "sort",
                component: "selectPrimeNumbers",
            },
        },
        samplePrimeNumbers: {
            minValue: {
                from: "minValue",
                to: "from",
                component: "samplePrimeNumbers",
            },
            maxValue: {
                from: "maxValue",
                to: "to",
                component: "samplePrimeNumbers",
            },
        },
    },
    attributeRemovals: {
        // `description` and `shortDescription` previously inherited these
        // attributes from `Div` / `Text`, which are inappropriate parents for
        // them. The attributes never had a meaningful effect on these
        // components; they are dropped with a warning.
        description: ignoredAttributes("description", [
            "aggregateScores",
            "weight",
            "sectionWideCheckWork",
            "showCorrectness",
            "colorCorrectness",
            "forceIndividualAnswerColoring",
            "submitLabel",
            "submitLabelNoCorrectness",
            "displayDigitsForCreditAchieved",
        ]),
        shortDescription: ignoredAttributes("shortDescription", [
            "draggable",
            "layer",
            "isLatex",
            "anchor",
            "positionFromAnchor",
        ]),
        // `align` was the only mode an ODE system could ever be rendered in:
        // its LaTeX carries `&` alignment markers and its own `\tag`/`\notag`
        // (equation numbering is controlled by `number`), none of which are
        // legal in the delimiters the other modes of the math renderer supply.
        // The mode is now fixed by the component, so the attribute is dropped.
        odeSystem: ignoredAttributes("odeSystem", ["renderMode"]),
        // `<cascade>` was a sectioning component and took these attributes
        // from it. It now only reveals its children step by step, so they are
        // dropped with a warning. (A cascade's comma display now always
        // follows its parent's.) An invalid attribute would turn the whole cascade,
        // content and all, into an error.
        cascade: ignoredAttributes("cascade", [
            "aggregateScores",
            "asList",
            "boxed",
            "collapsible",
            "colorAnswersSeparately",
            "colorCorrectness",
            "displayDigitsForCreditAchieved",
            "forceIndividualAnswerColoring",
            "includeAutoName",
            "includeAutoNameIfNoTitle",
            "includeAutoNumber",
            "includeAutoNumberIfNoTitle",
            "level",
            "maxNumAttempts",
            "noAutoTitle",
            "renameTo",
            "sectionWideCheckWork",
            "showCorrectness",
            "startOpen",
            "submitLabel",
            "submitLabelNoCorrectness",
            "weight",
        ]),
    },
    attributeValueRenames: {
        // The label sits beside the input in DOM order, which mirrors with the
        // writing direction, so `left`/`right` name the side wrongly in a
        // right-to-left document.
        ...renamedAttributeValuesAcross(
            INPUT_COMPONENT_TYPES,
            "labelPosition",
            { left: "start", right: "end" },
        ),
        // The results panel and the editor are placed in DOM order and mirror
        // with the writing direction, the way panes conventionally do.
        codeEditor: renamedAttributeValues("codeEditor", "resultsLocation", {
            left: "start",
            right: "end",
        }),
        // `hAlign` becomes `text-align`, whose `left`/`right` do not mirror
        // while everything around them does.
        ...renamedAttributeValuesAcross(
            TABULAR_HALIGN_COMPONENT_TYPES,
            "hAlign",
            { left: "start", right: "end" },
        ),
    },
};

function lowerKeys<T>(o: Record<string, T>): Record<string, T> {
    return Object.fromEntries(
        Object.entries(o).map(([k, v]) => [k.toLowerCase(), v]),
    );
}

function buildDeprecationIndex(
    registry: DeprecationRegistry,
): DeprecationIndex {
    // Component names are case-sensitive — keep top-level keys verbatim.
    // Attribute names are case-insensitive — lower-case the inner keys so
    // we can match against actual attribute keys on the node case-insensitively.
    return {
        attributeRenames: Object.fromEntries(
            Object.entries(registry.attributeRenames).map(([comp, rules]) => [
                comp,
                lowerKeys(rules),
            ]),
        ),
        attributeRemovals: Object.fromEntries(
            Object.entries(registry.attributeRemovals).map(([comp, rules]) => [
                comp,
                lowerKeys(rules),
            ]),
        ),
        // Attribute values are matched case-insensitively too, so
        // `labelPosition="Left"` is as much the deprecated value as `left` is.
        attributeValueRenames: Object.fromEntries(
            Object.entries(registry.attributeValueRenames).map(
                ([comp, attrRules]) => [
                    comp,
                    lowerKeys(
                        Object.fromEntries(
                            Object.entries(attrRules).map(([attr, rules]) => [
                                attr,
                                lowerKeys(rules),
                            ]),
                        ),
                    ),
                ],
            ),
        ),
    };
}

const DEPRECATION_INDEX: DeprecationIndex =
    buildDeprecationIndex(DEPRECATION_REGISTRY);

/** Find an attribute on `node` by case-insensitive name match. */
function findAttributeKey(
    node: DastElement,
    lowerName: string,
): string | undefined {
    return Object.keys(node.attributes).find(
        (k) => k.toLowerCase() === lowerName,
    );
}

/**
 * Apply deprecation migrations directly on DAST nodes.
 *
 * Component renames used to live here too, alongside attribute renames and
 * removals. The registry never had one — the branch was dead from the day it
 * was written — and giving deprecations codes left it as the only rule shape
 * with no message of its own to name (#1518). Whoever needs to rename a
 * component should add it back with the code and the catalog entry that go
 * with it, rather than inherit a path that has never run.
 *
 * This plugin:
 * 1. Mutates deprecated syntax to canonical syntax (e.g., renamed attributes)
 * 2. Emits warning error nodes for all deprecation issues
 * 3. Automatically appends warnings to the document element for diagnostics
 *
 * Define new deprecations in DEPRECATION_REGISTRY. The one exception is
 * `modifyIndirectly` (see applyModifyIndirectlyRemoval), which applies to
 * every element rather than to a list of components. This plugin runs during
 * DAST normalization after all initial structure validation, allowing
 * deprecated syntax to be migrated while still alerting users.
 */
export const pluginApplyDeprecations: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        const warnings: DastError[] = [];

        visitIncludingPathIndices(tree, (node) => {
            if (!isDastElement(node)) {
                return;
            }

            applyTypedListTagRewrite(node, warnings);
            applyAttributeRenames(node, warnings);
            applyAttributeRemovals(node, warnings);
            applyAttributeValueRenames(node, warnings);
            applyModifyIndirectlyRemoval(node, warnings);
        });

        if (warnings.length > 0) {
            const documentElement = tree.children.find(
                (child): child is DastElement =>
                    isDastElement(child) && child.name === "document",
            );

            if (documentElement) {
                documentElement.children.push(...warnings);
            }
        }
    };
};

function applyAttributeRenames(
    node: DastElement,
    warnings: DastError[],
    renameRules:
        | Record<string, AttributeRenameRule>
        | undefined = DEPRECATION_INDEX.attributeRenames[node.name],
) {
    // Apply attribute rename rules scoped to this component type.
    if (!renameRules) {
        return;
    }

    // `new` attribute names take precedence over deprecated names when both are
    // present; in that conflict case, deprecated attributes are dropped. Rule
    // keys are lower-cased (see DEPRECATION_INDEX) and matched against the
    // actual attribute keys on the node case-insensitively.
    for (const [oldLowerName, renameRule] of Object.entries(renameRules)) {
        const oldActualKey = findAttributeKey(node, oldLowerName);
        if (!oldActualKey) {
            continue;
        }

        const oldAttribute = node.attributes[oldActualKey];
        const position = oldAttribute.position ?? node.position;
        const source_doc = oldAttribute.source_doc ?? node.source_doc;

        delete node.attributes[oldActualKey];

        const conflictKey = findAttributeKey(node, renameRule.to.toLowerCase());
        if (conflictKey) {
            warnings.push(
                renamedAttributeConflictWarning(
                    renameRule,
                    position,
                    source_doc,
                ),
            );
        } else {
            node.attributes[renameRule.to] = {
                ...oldAttribute,
                name: renameRule.to,
            };
            warnings.push(
                renamedAttributeWarning(renameRule, position, source_doc),
            );
        }
    }
}

function applyAttributeRemovals(node: DastElement, warnings: DastError[]) {
    // Drop attributes that are deprecated with no replacement, scoped to this
    // component type. The attribute is removed from the DAST and a warning emitted.
    const removalRules = DEPRECATION_INDEX.attributeRemovals[node.name];
    if (!removalRules) {
        return;
    }

    // Rule keys are lower-cased; match the actual attribute key on the node
    // case-insensitively so e.g. `WeIgHt` is still recognized.
    for (const [lowerName, removalRule] of Object.entries(removalRules)) {
        const actualKey = findAttributeKey(node, lowerName);
        if (!actualKey) {
            continue;
        }

        const attribute = node.attributes[actualKey];
        const position = attribute.position ?? node.position;
        const source_doc = attribute.source_doc ?? node.source_doc;

        delete node.attributes[actualKey];
        warnings.push(
            deprecationWarning({
                code: "doenet-w0110",
                message: `[deprecation] Attribute \`${removalRule.attribute}\` on \`<${removalRule.component}>\` is deprecated and ignored.`,
                args: {
                    attribute: removalRule.attribute,
                    component: removalRule.component,
                },
                position,
                source_doc,
            }),
        );
    }
}

function applyAttributeValueRenames(node: DastElement, warnings: DastError[]) {
    const attributeRules = DEPRECATION_INDEX.attributeValueRenames[node.name];
    if (!attributeRules) {
        return;
    }

    for (const [lowerAttrName, valueRules] of Object.entries(attributeRules)) {
        const actualKey = findAttributeKey(node, lowerAttrName);
        if (!actualKey) {
            continue;
        }

        const attribute = node.attributes[actualKey];

        // Only a value written out literally can be recognized. An attribute
        // built from a macro is not known until the document runs, and by then
        // the worker's own validation is what sees it.
        const [child, ...rest] = attribute.children;
        if (rest.length > 0 || child?.type !== "text") {
            continue;
        }

        const rule = valueRules[child.value.trim().toLowerCase()];
        if (!rule) {
            continue;
        }

        child.value = rule.to;
        warnings.push(
            deprecationWarning({
                code: "doenet-w0121",
                message: `[deprecation] Value \`${rule.from}\` of attribute \`${rule.attribute}\` on \`<${rule.component}>\` is deprecated; use \`${rule.to}\` instead.`,
                args: {
                    value: rule.from,
                    attribute: rule.attribute,
                    component: rule.component,
                    to: rule.to,
                },
                position: attribute.position ?? node.position,
                source_doc: attribute.source_doc ?? node.source_doc,
            }),
        );
    }
}

/**
 * Rewrite a typed list tag (`<mathList>`, `<pointList>`, …) to the `<list>`
 * of its type, with a deprecation warning at the tag (`doenet-w0267`), so
 * that no core receives a typed tag (#2678).
 *
 * `<mathList>` becomes `<list type="math">`, and a `copy` of one
 * `<list type="math" copy="…">`. An extend takes its type from its source
 * and can't be given one (REFERENCES-1.9: `type` on an extend is
 * `doenet-e0056`), so `<mathList extend="$ml">` becomes
 * `<list extend="$ml">` with no `type`. A `type` the author wrote on the
 * typed tag, which it never took, is replaced by the tag's own.
 */
function applyTypedListTagRewrite(node: DastElement, warnings: DastError[]) {
    if (!isTypedListTag(node.name)) {
        return;
    }
    const tag = node.name;
    const type = TYPED_LIST_TAGS[tag];
    const extendKey = findAttributeKey(node, "extend");
    const isExtend = extendKey !== undefined;
    const extendSource = isExtend
        ? extendSourceText(node.attributes[extendKey])
        : undefined;

    const typeKey = findAttributeKey(node, "type");
    if (typeKey !== undefined) {
        delete node.attributes[typeKey];
    }
    node.name = "list";
    if (!isExtend) {
        // `type` first, where an author writes it
        node.attributes = {
            type: {
                type: "attribute",
                name: "type",
                children: [{ type: "text", value: type }],
            },
            ...node.attributes,
        };
    }

    warnings.push(
        deprecationWarning({
            ...typedListTagDeprecation(tag, extendSource),
            position: node.position,
            source_doc: node.source_doc,
        }),
    );
}

/**
 * Drop `modifyIndirectly`, from any component, with a warning that says what
 * to write instead (#2336).
 *
 * `modifyIndirectly="false"` refused the writes that reached a component
 * through the components that use its value, while still letting a user
 * change it directly. `fixed` on those components refuses the same writes
 * where they start, so the warning points there; an author who set it on an
 * input to lock the input wanted `disabled`, so the warning names that too.
 *
 * It lives outside DEPRECATION_REGISTRY because the registry is keyed by
 * component, and every component accepted `modifyIndirectly` (it was declared
 * on `BaseComponent`), so the rule matches any element, including one that is
 * not a component, which is reported as invalid anyway. It also has a code of
 * its own, rather than `doenet-w0110`, so that its message can say what to
 * write instead.
 *
 * When this deprecation is removed, also remove `"modifyindirectly"` from
 * `RESERVED_MODULE_ATTRIBUTE_NAMES_NOT_IN_SCHEMA` in
 * `lsp-tools/src/auto-completer/module-attributes.ts` (and from its test).
 * It is reserved there only because this rule drops the attribute from
 * every element, a `<module>` included.
 */
function applyModifyIndirectlyRemoval(
    node: DastElement,
    warnings: DastError[],
) {
    const actualKey = findAttributeKey(node, "modifyindirectly");
    if (!actualKey) {
        return;
    }

    const attribute = node.attributes[actualKey];
    const position = attribute.position ?? node.position;
    const source_doc = attribute.source_doc ?? node.source_doc;

    delete node.attributes[actualKey];
    warnings.push(
        deprecationWarning({
            code: "doenet-w0177",
            message: `[deprecation] Attribute \`modifyIndirectly\` on \`<${node.name}>\` is deprecated and ignored. To keep the components that use this value from changing it, add \`fixed\` to them. To keep users from changing an input, use \`disabled\`.`,
            args: { component: node.name },
            position,
            source_doc,
        }),
    );
}

/**
 * The ` on `<component>`` clause, or nothing.
 *
 * Mirrors the `$component` select in the catalog's `deprecated-attribute-*`
 * messages, which is where a translation gets to place the clause — or drop
 * it, or put the component first — rather than receiving it pre-assembled.
 */
function onComponent(component?: string): string {
    return component === undefined ? "" : ` on \`<${component}>\``;
}

/**
 * The arguments both rename messages take.
 *
 * `component` is `none` rather than absent when the rule names no component:
 * that is the catalog's variant key for "this rename is not about one
 * component", not a component called `none`.
 */
function renameArgs(rule: AttributeRenameRule) {
    return {
        from: rule.from,
        to: rule.to,
        component: rule.component ?? "none",
    };
}

function renamedAttributeWarning(
    rule: AttributeRenameRule,
    position?: DastElement["position"],
    source_doc?: number,
): DastError {
    return deprecationWarning({
        code: "doenet-w0108",
        message: `[deprecation] Attribute \`${rule.from}\`${onComponent(rule.component)} is deprecated; use \`${rule.to}\` instead.`,
        args: renameArgs(rule),
        position,
        source_doc,
    });
}

function renamedAttributeConflictWarning(
    rule: AttributeRenameRule,
    position?: DastElement["position"],
    source_doc?: number,
): DastError {
    return deprecationWarning({
        code: "doenet-w0109",
        message: `[deprecation] Attribute \`${rule.from}\`${onComponent(rule.component)} is deprecated and ignored because \`${rule.to}\` is also specified.`,
        args: renameArgs(rule),
        position,
        source_doc,
    });
}

/**
 * Materialize a deprecation as a DAST `error` node with `error_type: "warning"`.
 *
 * The Rust flattening bridge preserves `error_type`, the code and the
 * arguments, and the JS normalized DAST conversion maps warning/info error
 * nodes into diagnostics without rendering `_error` components.
 */
function deprecationWarning(
    diagnostic: Omit<Parameters<typeof codedDastError>[0], "error_type">,
): DastError {
    return codedDastError({ ...diagnostic, error_type: "warning" });
}

// No `component`: the rename applies to every tag that takes it, so naming
// the one the author used would misrepresent the rule. Keyed by the
// lower-cased attribute name, as `DEPRECATION_INDEX` is.
const AS_LIST_RENAME: Record<string, AttributeRenameRule> = {
    aslist: { from: "asList", to: "displayWithCommas" },
};

const DISPLAY_WITH_COMMAS_TAGS = new Set(DISPLAY_WITH_COMMAS_COMPONENT_TYPES);

/**
 * Whether `node` is written with `extend`, `copy` or `copyWithState`, so is
 * made into a copy, which takes `displayWithCommas` whatever its tag
 * (`ATTRIBUTES_OF_A_COPY` in `../attribute-name-case.ts`).
 */
function writtenAsCopy(node: DastElement): boolean {
    return ["extend", "copy", "copywithstate"].some(
        (name) => findAttributeKey(node, name) !== undefined,
    );
}

/**
 * Rename `asList` to `displayWithCommas` (LISTS-1.1, #2845), with
 * `doenet-w0108`, or drop it with `doenet-w0109` when both are written, on
 * every tag in {@link DISPLAY_WITH_COMMAS_COMPONENT_TYPES} and on any tag
 * written as a copy. Warnings are appended to the document element, as
 * {@link pluginApplyDeprecations} does.
 *
 * Not part of `normalizeDocumentDast`, which every core reads: only the
 * JavaScript core has renamed the attribute so far, and the cells core still
 * reads `asList`. The JavaScript core calls this on the normalized DAST it
 * receives. When the cells core takes the new name, move this into
 * `pluginApplyDeprecations` (as an entry in `DEPRECATION_REGISTRY`, plus the
 * copy rule) and drop the JavaScript core's call.
 */
export function renameAsListAttribute(tree: DastRoot): void {
    const warnings: DastError[] = [];

    visitIncludingPathIndices(tree, (node) => {
        if (!isDastElement(node)) {
            return;
        }
        if (DISPLAY_WITH_COMMAS_TAGS.has(node.name) || writtenAsCopy(node)) {
            applyAttributeRenames(node, warnings, AS_LIST_RENAME);
        }
    });

    if (warnings.length > 0) {
        const documentElement = tree.children.find(
            (child): child is DastElement =>
                isDastElement(child) && child.name === "document",
        );

        if (documentElement) {
            documentElement.children.push(...warnings);
        }
    }
}
