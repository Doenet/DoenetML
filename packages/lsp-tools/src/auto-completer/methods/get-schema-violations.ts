import type { Diagnostic } from "vscode-languageserver/browser";
import { DiagnosticSeverity } from "vscode-languageserver/browser";
import {
    DastAttribute,
    DastElement,
    DastNodes,
    DastRoot,
    isTypedListTag,
    splitListText,
    typedListTagDeprecation,
    extendSourceText,
    toXml,
    visit,
} from "@doenet/parser";
import {
    ATTRIBUTES_OF_A_COPY,
    ATTRIBUTES_OF_EVERY_TAG,
    attributeNameCaseCorrections,
} from "@doenet/parser/attribute-name-case";
import { AutoCompleter } from "..";
import { codedLspDiagnostic } from "../../coded-lsp-diagnostic";
import { listReferenceHints } from "./list-reference-hints";

/**
 * Get a list of places where the schema is violated.
 *
 * Async because `_refreshModuleInstanceAttributes` issues resolver
 * round-trips per `<module copy=…>` (or `extend=`) site to populate the
 * per-instance allowlist used below.  See `AutoCompleter._refreshModuleInstanceAttributes`
 * for the coalescing strategy — back-to-back violation runs between edits
 * pay one round-trip per site total.
 */
export async function getSchemaViolations(
    this: AutoCompleter,
): Promise<Diagnostic[]> {
    await this._refreshModuleInstanceAttributes();

    /** An LSP range from a pair of source offsets. */
    const offsetRange = (start: number, end: number) => ({
        start: this.sourceObj.offsetToLSPPosition(start),
        end: this.sourceObj.offsetToLSPPosition(end),
    });

    /** The opening tag, which is what an element-level violation points at. */
    const elementTagRange = (node: DastElement) => {
        const [openTag] = this.sourceObj.getElementTagRanges(node);
        return offsetRange(openTag.start, openTag.end);
    };

    /**
     * The whole `name="value"` pair, which is what an attribute-level
     * violation points at. A pair the parser gave no position falls back to
     * the top of the document rather than dropping the violation.
     */
    const attributeRange = (attr: DastAttribute) =>
        offsetRange(
            attr.position?.start.offset || 0,
            attr.position?.end.offset || 0,
        );

    /**
     * Get all pairs of elements and their parent.
     *
     * Deliberately children-only, so an element written between a reference's
     * index brackets (#1909) is not checked. It has no parent in the schema's
     * sense: pairing it with the element the reference sits in would ask
     * whether `<indexOf>` is allowed inside `<p>`, which is not the question —
     * the schema has no notion of what may appear in an index. Until it does,
     * silence beats a violation that names the wrong relationship.
     */
    function getElementPairs(
        node: DastElement | DastRoot,
        grandparent: DastElement | DastRoot | null = null,
    ): {
        node: DastElement;
        parent: DastElement | DastRoot;
        grandparent: DastElement | DastRoot | null;
    }[] {
        return node.children.flatMap((child) => {
            if (child.type === "element") {
                return [
                    { node: child, parent: node, grandparent },
                    ...getElementPairs(child, node),
                ];
            }
            return [];
        });
    }

    const allPairs = getElementPairs(this.sourceObj.dast);

    /**
     * The tag an element is checked as. A typed list tag (`<mathList>`, …)
     * is not in the schema: the parser rewrites it to a `<list>`, with a
     * deprecation warning (`doenet-w0267`), so it is checked as a `<list>`,
     * and that warning is reported below.
     */
    const elementName = (written: string) =>
        isTypedListTag(written) ? "list" : this.normalizeElementName(written);

    const ret: Diagnostic[] = allPairs.flatMap(
        ({ node, parent, grandparent }) => {
            const ret: Diagnostic[] = [];
            const name = elementName(node.name);

            if (isTypedListTag(node.name)) {
                // The parser's warning, in its words and with its arguments
                // and range (the whole element), so that the core's copy,
                // forwarded as an additional diagnostic, folds into it in
                // `dedupeLspDiagnostics`. The DAST checked here is not
                // normalized, so the parser's own is not among
                // `extractDastErrors`. A quick fix rewrites the tag
                // (`typedListTagFixes`).
                const extendKey = Object.keys(node.attributes).find(
                    (a) => a.toLowerCase() === "extend",
                );
                const extendSource =
                    extendKey === undefined
                        ? undefined
                        : extendSourceText(node.attributes[extendKey]);
                ret.push(
                    codedLspDiagnostic({
                        ...typedListTagDeprecation(node.name, extendSource),
                        range: offsetRange(
                            node.position?.start.offset || 0,
                            node.position?.end.offset || 0,
                        ),
                        severity: DiagnosticSeverity.Warning,
                    }),
                );
            }

            if (name === "UNKNOWN_NAME") {
                // No further checking for unknown elements. Tag names are
                // matched exactly (NAMES-1.1), so `<MATH>` is one too, as
                // the core reports it (`doenet-e0002`), suggesting the tag it
                // differs from only in case, as the core does. Its children
                // and attributes are not checked against `<math>`'s.
                const suggestion = this.elementNameDifferingOnlyInCase(
                    node.name,
                );
                return codedLspDiagnostic({
                    code: "doenet-w0112",
                    message:
                        `Element \`<${node.name}>\` is not a recognized Doenet element.` +
                        (suggestion === undefined
                            ? ""
                            : ` Did you mean \`<${suggestion}>\`?`),
                    args: {
                        tag: node.name,
                        suggestion: suggestion ?? "",
                        hasSuggestion:
                            suggestion === undefined ? "false" : "true",
                    },
                    range: elementTagRange(node),
                    severity: DiagnosticSeverity.Warning,
                });
            }

            const schema = this.schemaElementsByName[name];
            //
            // Check parent-child relationship
            //
            if (parent.type === "root") {
                if (!schema) {
                    return [];
                }
                if (!schema.top) {
                    ret.push(
                        codedLspDiagnostic({
                            code: "doenet-w0113",
                            message: `Element \`<${name}>\` is not allowed at the root of the document.`,
                            args: { tag: name },
                            range: elementTagRange(node),
                            severity: DiagnosticSeverity.Warning,
                        }),
                    );
                }
            } else {
                const parentName = elementName(parent.name);
                // Pass grandparent name through so the alias-aware path
                // resolves `<row>` inside `<matrix>` against the
                // `matrixRow` alias's children (`<math>` is fine) rather
                // than the tabular `<row>`'s (`<cell>` only) — #1174.
                const grandparentName =
                    grandparent && grandparent.type === "element"
                        ? grandparent.name
                        : undefined;
                if (
                    parentName !== "UNKNOWN_NAME" &&
                    !this.isAllowedChild(parentName, name, grandparentName)
                ) {
                    ret.push(
                        codedLspDiagnostic({
                            code: "doenet-w0114",
                            message: `Element \`<${name}>\` is not allowed inside of \`<${parentName}>\`.`,
                            args: { tag: name, parent: parentName },
                            range: elementTagRange(node),
                            severity: DiagnosticSeverity.Warning,
                        }),
                    );
                }
            }

            // Direct-parent name for the attribute checks below. For the
            // attribute-validation path, the "alias-relevant parent" is
            // `node`'s own parent (one level shallower than for the child
            // check above), since the alias redirects `<row>`'s schema
            // when `<row>` is a child of `<matrix>`.
            const directParentName =
                parent.type === "element" ? parent.name : undefined;

            //
            // Check attributes
            //
            // For `<module copy="$x" .../>` (or `extend=`) sites, pick up the
            // per-instance allowlist of names declared by `$x`'s
            // `<moduleAttributes>` block (issue #1154).  The allowlist is keyed
            // by the declared names, as declared; `null` here means "no
            // augmentation applies", in which case the canonical schema
            // decides as today and unknown attributes remain a (correct)
            // warning.
            const perInstanceAllowlist =
                this._moduleInstanceAttributeAllowlist.get(node) ?? null;

            // Attribute names are matched exactly (NAMES-1.1), but for one
            // release one written in another case than the element's is
            // still applied, with a warning that it will be an error
            // (`doenet-w0197`): the parser renames it (`dast-normalize/
            // attribute-name-case.ts`) before anything reads it. The DAST
            // checked here is not normalized, so the rename has not run and
            // the parser's warning is not among `extractDastErrors`; this
            // reports it, in the parser's words and with its arguments and
            // range, so that the core's copy (forwarded as an additional
            // diagnostic) folds into it in `dedupeLspDiagnostics`. The
            // attribute is then checked under the element's spelling, as
            // the core applies it, rather than reported unknown
            // (`doenet-w0115`). Same rule, `attributeNameCaseCorrections`.
            const written = Object.keys(node.attributes);
            const effectiveEntry = this._resolveEffectiveByName(
                name,
                parent.type === "element" ? parent.name : undefined,
            );
            const madeFromAnother = ATTRIBUTES_OF_EVERY_TAG.some((every) =>
                written.some((w) => w.toLowerCase() === every.toLowerCase()),
            );
            const caseCorrections = new Map(
                attributeNameCaseCorrections({
                    written,
                    known: [
                        ...(effectiveEntry?.attributes ?? []).map(
                            (a) => a.name,
                        ),
                        ...ATTRIBUTES_OF_EVERY_TAG,
                        ...(madeFromAnother ? ATTRIBUTES_OF_A_COPY : []),
                    ],
                }).map(({ written, corrected }) => [written, corrected]),
            );
            // On a `<module copy="$m">`, an attribute its definition declares
            // (`<moduleAttributes>`) written in another case sets it, with the
            // same warning, reported by the core (`moduleAttributesWritten`),
            // among the names left after the rename above.
            const moduleCaseCorrections = new Map(
                perInstanceAllowlist
                    ? attributeNameCaseCorrections({
                          written: written.map(
                              (w) => caseCorrections.get(w) ?? w,
                          ),
                          known: perInstanceAllowlist.keys(),
                      }).map(({ written, corrected }) => [written, corrected])
                    : [],
            );
            /** The parser's (and the core's) `doenet-w0197` for `attr`. */
            const caseWarning = (
                attr: DastAttribute,
                corrected: string,
                componentType: string,
            ) =>
                codedLspDiagnostic({
                    code: "doenet-w0197",
                    message: `Attribute names are case-sensitive: write \`${corrected}\`, not \`${attr.name}\`, on a \`<${componentType}>\`. It is applied for now, but will be an error in a later release.`,
                    args: {
                        attribute: attr.name,
                        suggestion: corrected,
                        componentType,
                    },
                    range: attributeRange(attr),
                    severity: DiagnosticSeverity.Warning,
                });

            // Unquoted attribute values (`<math name=foo>`) are detected
            // and emitted as a single DAST error by the parser layer
            // (#1197); both pair halves are filtered out of
            // `node.attributes` there, so the loop below never sees them
            // and no further suppression is needed here.
            for (const attr of Object.values(node.attributes)) {
                // Author-declared module attribute (e.g. `color` on a
                // `<module copy="$drawBalloon" color="1" />` where the target
                // declared `<number name="color"/>`).  Bypass both the
                // UNKNOWN_NAME branch (the name may not exist in the global
                // schema at all — `color` doesn't) and the canonical
                // attribute check.  Names-only scope: no value validation.
                // Matched exactly; in another case, `doenet-w0197`.
                if (
                    perInstanceAllowlist &&
                    perInstanceAllowlist.has(attr.name)
                ) {
                    continue;
                }
                const moduleCorrected = moduleCaseCorrections.get(attr.name);
                if (moduleCorrected !== undefined) {
                    ret.push(caseWarning(attr, moduleCorrected, "module"));
                    continue;
                }

                const corrected = caseCorrections.get(attr.name);
                if (corrected !== undefined) {
                    ret.push(caseWarning(attr, corrected, node.name));
                }
                const attrName = this.normalizeAttributeName(
                    corrected ?? attr.name,
                );

                // Make sure that `name` attributes start with a letter.
                if (attrName === "name") {
                    const value = toXml(attr.children);
                    if (!value.charAt(0).match(/[a-zA-Z]/)) {
                        // `doenet-e0025` is the parser's own name check, in
                        // `enforce-valid-names.ts`, raising this same
                        // sentence. A code names a situation, so both reports
                        // of one mistake share it, which is what lets
                        // `dedupeLspDiagnostics` collapse them into a single
                        // hover entry once they stop being the same string.
                        // That message branches on which rule the name broke;
                        // this check reads only the first character, so it is
                        // always the `start` branch.
                        ret.push(
                            codedLspDiagnostic({
                                code: "doenet-e0025",
                                message: `Invalid attribute name='${value}'. Names must start with a letter.`,
                                args: { name: value, reason: "start" },
                                range: attributeRange(attr),
                                severity: DiagnosticSeverity.Error,
                            }),
                        );
                    }
                }

                if (
                    attrName === "UNKNOWN_NAME" ||
                    !this.isAllowedAttribute(
                        name,
                        attrName,
                        directParentName,
                        perInstanceAllowlist ?? undefined,
                    )
                ) {
                    // Quoted as written: names are matched exactly, so
                    // this is the author's own spelling either way.
                    const attribute = attr.name;
                    ret.push(
                        codedLspDiagnostic({
                            code: "doenet-w0115",
                            message: `Element \`<${name}>\` doesn't have an attribute called \`${attribute}\`.`,
                            args: { tag: name, attribute },
                            range: attributeRange(attr),
                            severity: DiagnosticSeverity.Warning,
                        }),
                    );
                    continue;
                }

                // A value naming a tag (`<collect componentType>`, a
                // `<list>`'s `type`) is matched exactly (NAMES-1.1); one
                // naming a tag in another case is applied under the tag's
                // spelling, with the core's `doenet-w0197`, for now
                // (`correctValueNameCase` in the worker).
                const valueCorrected = valueNameCaseCorrection(
                    this,
                    name,
                    attrName,
                    attr,
                );
                if (valueCorrected !== undefined) {
                    ret.push(
                        codedLspDiagnostic({
                            code: "doenet-w0197",
                            message: `Names are case-sensitive: write \`${attr.name}="${valueCorrected.suggestion}"\`, not \`${attr.name}="${valueCorrected.value}"\`, on a \`<${name}>\`. It is applied for now, but will be an error in a later release.`,
                            args: {
                                kind: "value",
                                attribute: attr.name,
                                value: valueCorrected.value,
                                suggestion: valueCorrected.suggestion,
                                componentType: name,
                            },
                            range: attributeRange(attr),
                            severity: DiagnosticSeverity.Warning,
                        }),
                    );
                }

                // If there are no macros/functions in the attribute value and the list of allowed values is non-empty,
                // check that the value is in the list of allowed values.
                // Pass the direct parent so the alias-aware path picks
                // up alias-specific enumerations (#1092).
                const allowedValues = this.getAttributeAllowedValues(
                    name,
                    attrName,
                    directParentName,
                );
                // A `<list>`'s `type` names a value type, an object tag or
                // `content` (LISTS-2.8), matched exactly (TYPES-2.5), and one naming
                // no type of list is the core's error `doenet-e0099` (DIAGNOSTICS-2.8),
                // not this warning: the core reports it as an error at the
                // attribute, with the keywords a list's type may be and, for
                // `integer` or a content tag, the type to write, so the
                // editor says the same. A value differing only in case is
                // the core's `doenet-w0197`; an attribute with no value, its
                // `doenet-e0072`.
                if (
                    name === "list" &&
                    attrName === "type" &&
                    allowedValues &&
                    !allowedValues.isList
                ) {
                    if (
                        !hasMacroOrFunctionChild(attr.children) &&
                        attr.children.length > 0
                    ) {
                        // as the core reads it: its text, entities
                        // decoded, under the tag's spelling when it names
                        // one in another case
                        const type =
                            valueCorrected?.suggestion ??
                            attributeText(attr.children);
                        if (!allowedValues.lowerCase.has(type.toLowerCase())) {
                            const schemaAttribute = this.schemaElementsByName[
                                name
                            ]?.attributes.find((a) => a.name === "type");
                            const suggestions =
                                schemaAttribute?.valueSuggestions ?? {};
                            // a tag in another case is the core's
                            // `doenet-w0197`, then this error
                            const suggestion =
                                Object.entries(suggestions).find(
                                    ([value]) =>
                                        value.toLowerCase() ===
                                        type.toLowerCase(),
                                )?.[1] ?? "none";
                            const allowed = [
                                "math",
                                "number",
                                "text",
                                "boolean",
                                "content",
                            ]
                                .map((v) => `"${v}"`)
                                .join(", ");
                            const write =
                                suggestion === "number"
                                    ? ' Write `type="number"`: integers, numbers and maths are one type.'
                                    : suggestion === "content"
                                      ? ' Write `type="content"`: all content is one type.'
                                      : "";
                            ret.push(
                                codedLspDiagnostic({
                                    code: "doenet-e0099",
                                    message: `\`type="${type}"\` names no type of list: a \`<list>\`'s \`type\` is one of ${allowed}, or the tag of an object, such as \`point\` or \`atom\`.${write} It is ignored, and the list's type is decided from what it holds.`,
                                    args: { type, allowed, suggestion },
                                    range: attributeRange(attr),
                                    severity: DiagnosticSeverity.Error,
                                }),
                            );
                        }
                    }
                    continue;
                }

                if (!hasMacroOrFunctionChild(attr.children) && allowedValues) {
                    // Attributes specified without a value are considered to have a value of "true".
                    const attrValue =
                        attr.children.length === 0
                            ? "true"
                            : toXml(attr.children);
                    const valueRange = getAttributeValueRange(attr);
                    // List-valued attributes constrain each item, so split
                    // the authored value into its entries by the rule for
                    // lists (`splitListText`: commas if it has one, spaces
                    // otherwise) and flag any token that isn't allowed.
                    // Scalar attributes validate the whole value as before.
                    const tokensToCheck = allowedValues.isList
                        ? splitListText(attrValue).entries.filter(
                              (t) => t.length > 0,
                          )
                        : [attrValue];
                    const invalidTokens = tokensToCheck.filter(
                        (token) =>
                            !allowedValues.lowerCase.has(token.toLowerCase()),
                    );
                    if (invalidTokens.length > 0) {
                        // The permitted values go over quoted and unjoined as
                        // well as spelled into the English sentence, so the
                        // catalog can enumerate them with `Intl.ListFormat` in
                        // a language that does not separate a list with a bare
                        // comma. `type: "unit"` is that bare enumeration,
                        // which in English is the `", "` used just below — the
                        // agreement the round-trip test checks.
                        const allowed = [...allowedValues.correctCase].map(
                            (v) => `"${v}"`,
                        );
                        const allowedList = allowed.join(", ");
                        const isList = Boolean(allowedValues.isList);
                        ret.push(
                            codedLspDiagnostic({
                                code: "doenet-w0116",
                                message: isList
                                    ? `Attribute \`${attrName}\` of element \`<${name}>\` must be a list whose items are each one of: ${allowedList}`
                                    : `Attribute \`${attrName}\` of element \`<${name}>\` must be one of: ${allowedList}`,
                                args: {
                                    tag: name,
                                    attribute: attrName,
                                    isList,
                                    allowed: { list: allowed, type: "unit" },
                                },
                                range: offsetRange(
                                    valueRange.start,
                                    valueRange.end,
                                ),
                                severity: DiagnosticSeverity.Warning,
                            }),
                        );
                    }
                }
            }
            return ret;
        },
    );

    // Not a violation, but a hint where a list joins a reference to the
    // text beside it (`2$a` is one entry), Doenet/DoenetML#2168.
    ret.push(
        ...listReferenceHints(
            this.sourceObj.dast,
            this.sourceObj.source,
            offsetRange,
            elementName,
        ),
    );

    return ret;
}

/**
 * The text of an attribute's value as the core reads it: its text with
 * entities decoded (`&amp;` is `&`).
 */
function attributeText(nodes: DastNodes[]): string {
    return nodes
        .map((node) => (node.type === "text" ? node.value : toXml(node)))
        .join("");
}

/**
 * For the attribute `attr` (`attrName`) of a `<name>`, whose value names a
 * tag (`namesComponentType`), written as text naming a tag only in another
 * case (`componentType="Point"`): the value as written and the tag's
 * spelling, as the core corrects it (`correctValueNameCase`). Otherwise
 * `undefined`: a value matching a tag exactly, or none, or two that differ
 * only in case, or one holding a reference.
 */
function valueNameCaseCorrection(
    autoCompleter: AutoCompleter,
    name: string,
    attrName: string,
    attr: DastAttribute,
): { value: string; suggestion: string } | undefined {
    const schemaAttribute = autoCompleter.schemaElementsByName[
        name
    ]?.attributes.find((a) => a.name === attrName);
    if (
        !schemaAttribute?.namesComponentType ||
        attr.children.length === 0 ||
        hasMacroOrFunctionChild(attr.children)
    ) {
        return undefined;
    }
    // trimmed, as the core reads a tag's name
    const value = attributeText(attr.children).trim();
    if (
        Object.prototype.hasOwnProperty.call(
            autoCompleter.schemaElementsByName,
            value,
        )
    ) {
        return undefined;
    }
    const matches = Object.keys(autoCompleter.schemaElementsByName).filter(
        (tag) => tag.toLowerCase() === value.toLowerCase(),
    );
    return matches.length === 1 ? { value, suggestion: matches[0] } : undefined;
}

/**
 * Determine if the list of nodes contains a macro or function descendant.
 */
function hasMacroOrFunctionChild(nodes: DastNodes[]): boolean {
    let ret = false;
    visit(nodes, (node) => {
        if (node.type === "macro" || node.type === "function") {
            ret = true;
        }
    });

    return ret;
}

/**
 * Get the offset of the start and end of the attribute value.
 */
function getAttributeValueRange(node: DastAttribute): {
    start: number;
    end: number;
} {
    if (node.children.length === 0) {
        return {
            start: node.position?.end.offset || 0,
            end: node.position?.end.offset || 0,
        };
    }
    const first = node.children[0];
    const last = node.children[node.children.length - 1];
    const firstStart = first.position?.start.offset || 0;
    const lastEnd = last.position?.end.offset || 0;
    const attrStart = node.position?.start.offset;
    const attrEnd = node.position?.end.offset;

    return {
        // Include the surrounding quote characters when present.
        start:
            attrStart == null
                ? Math.max(0, firstStart - 1)
                : Math.max(attrStart, firstStart - 1),
        end: attrEnd == null ? lastEnd + 1 : Math.min(attrEnd, lastEnd + 1),
    };
}
