import { DoenetSourceObject, RowCol } from "../../doenet-source-object";
import {
    ATTR_VALUE_CHAR,
    scanBareValueRun,
} from "../../doenet-source-object/methods/attribute-helpers";
import {
    isParenthesizedRefMacro,
    segmentFitsBareMacro,
    type CompletionContext,
    type RefMemberCompletionContext,
} from "./get-completion-context";
import type {
    CompletionItem,
    MarkupContent,
    Range,
} from "vscode-languageserver/browser";
import { CompletionItemKind, MarkupKind } from "vscode-languageserver/browser";
import type {
    CompletionSnippetCompletionItemData,
    CompletionSnippetCursor,
} from "@doenet/static-assets/completion-snippet-protocol";
import type { DastElement } from "@doenet/parser";
import { AutoCompleter } from "../index";
import { walkIndexAliases } from "../index-aliases";
import { hasImplicitIndex, isOneShownThing } from "../select-family";
import { mergeDeclaredIntoSchemaAttributes } from "../module-attributes";
import { getElementAttributeValue } from "../dast-attribute-utils";
import { generateAnnotationSkeletonSnippet } from "./generate-annotation-skeleton";
import {
    rankedChildSuggestions,
    sortTextLookup,
} from "../../child-suggestions";

// LSP's CompletionItem has no `displayLabel` field, but @codemirror/autocomplete
// supports one for "show this, filter on label". Our in-process LSP transport
// preserves unknown fields, so we attach it as an optional extension and the
// CodeMirror plugin forwards it through.
type DoenetCompletionItem = CompletionItem & { displayLabel?: string };

// Keep aligned with parser grammar in `packages/parser/src/macros/macros.peggy`:
// - SimpleIdent = [a-zA-Z_][a-zA-Z0-9_]*
const SIMPLE_IDENTIFIER_REGEX = /^[A-Za-z_][A-Za-z0-9_]*$/;

/**
 * Wrap schema description text as markdown so LSP clients render inline code
 * (e.g. `` `<answer>` ``) as code rather than literal backticks. Schema text
 * already uses markdown conventions; we just need to advertise it.
 */
function asMarkdown(text: string): MarkupContent {
    return { kind: MarkupKind.Markdown, value: text };
}

/** Global match for individual `[...]` groups; used to count brackets per raw segment. */
const BRACKET_INDEX_ALL_REGEX = /\[[^\]]*\]/g;

/**
 * Count the bracket-index groups on a raw path segment — `foo` → 0,
 * `foo[1]` → 1, `controlVectors[0][2]` → 2. Mirrors
 * `computeContextHelp.countBracketIndices` so the autocomplete chase
 * consumes the same number of dimensions the help chase does.
 */
function countBracketIndices(rawSegment: string | undefined): number {
    if (!rawSegment) return 0;
    return rawSegment.match(BRACKET_INDEX_ALL_REGEX)?.length ?? 0;
}

/**
 * Create an LSP Range from source offset positions.
 * Converts character offset positions in the source string to an LSP Range
 * with 0-based line and character positions suitable for textEdit operations.
 *
 * Note: DoenetSourceObject uses 1-based line/column positions, while LSP uses
 * 0-based line/character positions. This function handles the conversion.
 *
 * @param sourceObj - The DoenetSourceObject to query position information
 * @param startOffset - The starting character offset in the source string
 * @param endOffset - The ending character offset in the source string
 * @returns An LSP Range with 0-based line and character positions
 */
function createTextEditRange(
    sourceObj: DoenetSourceObject,
    startOffset: number,
    endOffset: number,
): Range {
    const start = sourceObj.offsetToRowCol(startOffset);
    const end = sourceObj.offsetToRowCol(endOffset);
    return {
        start: {
            line: start.line - 1,
            character: start.column - 1,
        },
        end: {
            line: end.line - 1,
            character: end.column - 1,
        },
    };
}

type CompletionTextEditOffsets = {
    sourceObj: DoenetSourceObject;
    startOffset: number;
    endOffset: number;
};

/**
 * Preserve the schema/context-help ordering within each bucket, but put items
 * whose match text starts with the typed text ahead of mid-string matches.
 */
function getPrefixAwareSortText(
    matchText: string,
    typedTextLower: string,
    baseSortText?: string,
): string | undefined {
    if (!typedTextLower) {
        return baseSortText;
    }
    const prefixBucket = matchText.toLowerCase().startsWith(typedTextLower)
        ? "0"
        : "1";
    return `${prefixBucket}:${baseSortText ?? matchText.toLowerCase()}`;
}

function createCloseTagCompletionItem(
    elementName: string,
    editOffsets?: CompletionTextEditOffsets,
): CompletionItem {
    const item: CompletionItem = {
        label: `/${elementName}>`,
        kind: CompletionItemKind.Property,
    };
    if (editOffsets) {
        item.textEdit = {
            range: createTextEditRange(
                editOffsets.sourceObj,
                editOffsets.startOffset,
                editOffsets.endOffset,
            ),
            newText: `</${elementName}>`,
        };
        // VS Code uses `filterText` (falling back to `label`) to decide
        // which items to show as the user types.  The textEdit range starts
        // at the `<` character, so the "typed prefix" VS Code compares
        // against is e.g. `<`, `</`, `</t` — none of which is a prefix of
        // the label `"/text>"`.  Setting filterText to the full close tag
        // ensures the item keeps appearing after each additional keystroke.
        item.filterText = `</${elementName}>`;
    }
    return item;
}

/**
 * Format a multiline snippet by adding indentation to subsequent lines.
 * The indentation matches the column position where the snippet starts,
 * ensuring proper alignment of multiline snippet content.
 *
 * @param sourceObj - The DoenetSourceObject to query position information
 * @param startOffset - The offset where the snippet will be inserted
 * @param snippet - The snippet text to format
 * @returns The formatted snippet plus the indentation width used
 */
function formatSnippetWithIndent(
    sourceObj: DoenetSourceObject,
    startOffset: number,
    snippet: string,
): { formattedSnippet: string; indentSize: number } {
    if (!snippet.includes("\n")) {
        return { formattedSnippet: snippet, indentSize: 0 };
    }

    const startPos = sourceObj.offsetToRowCol(startOffset);
    const indentSize = Math.max(0, startPos.column - 1);
    if (indentSize === 0) {
        return { formattedSnippet: snippet, indentSize: 0 };
    }

    const indent = " ".repeat(indentSize);
    const lines = snippet.split("\n");
    for (let i = 1; i < lines.length; i += 1) {
        lines[i] = indent + lines[i];
    }
    return {
        formattedSnippet: lines.join("\n"),
        indentSize,
    };
}

/**
 * Shift an offset to account for indentation inserted after each newline.
 */
function adjustOffsetForIndent(
    snippet: string,
    offset: number,
    indentSize: number,
) {
    if (indentSize <= 0 || !snippet.includes("\n")) {
        return offset;
    }

    let adjustedOffset = offset;
    for (let i = 0; i < snippet.length; i += 1) {
        if (snippet[i] === "\n") {
            const nextLineStart = i + 1;
            if (offset >= nextLineStart) {
                adjustedOffset += indentSize;
            }
        }
    }

    return adjustedOffset;
}

/**
 * Shift snippet cursor offsets to account for inserted indentation.
 */
function adjustCursorForIndent(
    snippet: string,
    cursor: CompletionSnippetCursor,
    indentSize: number,
): CompletionSnippetCursor {
    if ("caretOffset" in cursor) {
        return {
            caretOffset: adjustOffsetForIndent(
                snippet,
                cursor.caretOffset,
                indentSize,
            ),
        };
    }

    return {
        selectionStartOffset: adjustOffsetForIndent(
            snippet,
            cursor.selectionStartOffset,
            indentSize,
        ),
        selectionEndOffset: adjustOffsetForIndent(
            snippet,
            cursor.selectionEndOffset,
            indentSize,
        ),
    };
}

/**
 * Create snippet completion items from an array of processed snippets.
 * Each snippet is converted to a CompletionItem with a textEdit that replaces
 * from startOffset to endOffset with the (properly indented) snippet text.
 *
 * @param sourceObj - The DoenetSourceObject for position calculations
 * @param snippets - Array of processed snippets to convert to completion items
 * @param startOffset - The starting offset for the textEdit range (typically the '<' position)
 * @param endOffset - The ending offset for the textEdit range (typically the cursor position)
 * @returns Array of CompletionItems representing the snippets
 */
function createSnippetCompletionItems(
    sourceObj: DoenetSourceObject,
    snippets: Array<{
        key: string;
        snippet: string;
        description: string;
        cursor?: CompletionSnippetCursor;
    }>,
    startOffset: number,
    endOffset: number,
    /**
     * Prefix prepended to `snippet.key` when building `filterText`.
     *
     * When the textEdit range starts at `<` (i.e. the user typed `<`), VS Code
     * computes the filter prefix as the text in the range — e.g. `<ans` after
     * typing `<ans`.  Without the `<` prefix, `filterText = "answer-labeled"`
     * would not match the filter prefix `<ans` and the snippet would disappear
     * from the list.  Passing `"<"` here makes `filterText = "<answer-labeled"`,
     * which starts with `<ans` and keeps the item visible.
     *
     * CodemirrorLSP plugin strips the leading `<` before applying its own
     * substring filter, so `"<answer-labeled".includes("ans")` still matches.
     *
     * Default `""` (no prefix) is correct for explicit Ctrl+Space invocations
     * where the textEdit range is empty (starts at cursor) and the filter prefix
     * is the bare typed word without a leading `<`.
     */
    filterTextPrefix: string = "",
): CompletionItem[] {
    return snippets.map((snippet) => {
        const { formattedSnippet, indentSize } = formatSnippetWithIndent(
            sourceObj,
            startOffset,
            snippet.snippet,
        );
        const adjustedCursor = snippet.cursor
            ? adjustCursorForIndent(snippet.snippet, snippet.cursor, indentSize)
            : undefined;
        const completionData: CompletionSnippetCompletionItemData | undefined =
            adjustedCursor
                ? {
                      snippetCursor: adjustedCursor,
                  }
                : undefined;

        return {
            label: snippet.key,
            kind: CompletionItemKind.Snippet,
            documentation: snippet.description,
            textEdit: {
                range: createTextEditRange(sourceObj, startOffset, endOffset),
                newText: formattedSnippet,
            },
            filterText: filterTextPrefix + snippet.key,
            ...(completionData
                ? {
                      data: completionData,
                  }
                : {}),
        };
    });
}

function isPrefigureGraphElement(
    autoCompleter: AutoCompleter,
    element: DastElement,
): boolean {
    return (
        autoCompleter.normalizeElementName(element.name) === "graph" &&
        getElementAttributeValue(element, "renderer")?.toLowerCase() ===
            "prefigure"
    );
}

function isPrefigureGraph(
    autoCompleter: AutoCompleter,
    contextElement: DastElement | null,
): contextElement is DastElement {
    return (
        contextElement !== null &&
        isPrefigureGraphElement(autoCompleter, contextElement)
    );
}

function createDynamicSnippetCompletionItems(
    autoCompleter: AutoCompleter,
    allowedElementNames: string[],
    contextElement: DastElement | null,
    startOffset: number,
    endOffset: number,
    typedPrefix = "",
    filterTextPrefix = "",
): CompletionItem[] {
    if (!allowedElementNames.includes("annotations")) {
        return [];
    }

    if (!isPrefigureGraph(autoCompleter, contextElement)) {
        return [];
    }

    const dynamicSnippet = generateAnnotationSkeletonSnippet(contextElement);
    if (!dynamicSnippet) {
        return [];
    }

    if (
        typedPrefix &&
        !dynamicSnippet.key.toLowerCase().includes(typedPrefix.toLowerCase())
    ) {
        return [];
    }

    return createSnippetCompletionItems(
        autoCompleter.sourceObj,
        [dynamicSnippet],
        startOffset,
        endOffset,
        filterTextPrefix,
    );
}

/**
 * Create schema element and snippet completion items for a set of allowed elements.
 */
function createElementAndSnippetCompletionItems(
    autoCompleter: AutoCompleter,
    allowedElementNames: string[],
    startOffset: number,
    endOffset: number,
    typedPrefix = "",
    contextElement: DastElement | null = null,
    insertLeadingBracket = false,
): DoenetCompletionItem[] {
    const prefixLower = typedPrefix.toLowerCase();
    const parentName = contextElement?.name;
    // Compute the shared ranking once for this container — the same ordering
    // drives the context-help suggestions panel — and use it to assign
    // `sortText` per item below so the editor's lexicographic sort reproduces
    // the rank (handpicked → bucket → cluster-alphabetical, snippets clustered
    // with their element). `contextElement` is null at the document top, where
    // `<document>` is the implicit parent. Pass the grandparent so the ranker's
    // `_getAllowedChildren`/`_getChildRanks` calls see the same alias-resolved
    // child set as `allowedElementNames` (e.g. `<row>` inside `<matrix>` reads
    // children from `matrixRow`, not the tabular `<row>`).
    const grandparentName = contextElement
        ? autoCompleter.sourceObj.getParentElementName(contextElement)
        : undefined;
    const ranked = rankedChildSuggestions(
        autoCompleter,
        parentName ?? "document",
        grandparentName,
    );
    const sortTextByKey = sortTextLookup(ranked);

    // Match element names that *contain* the typed text (not just a prefix), so
    // `<num` also surfaces `isNumber`. Prefix-aware `sortText` keeps prefix
    // matches before mid-name matches for LSP clients that honor server sort
    // keys; CodeMirror's matcher also scores prefix matches higher. Keeping
    // this a substring (rather than full subsequence) match keeps the
    // suggestions predictable for short tag names.
    const schemaItems: DoenetCompletionItem[] = allowedElementNames
        .filter((name) =>
            prefixLower ? name.toLowerCase().includes(prefixLower) : true,
        )
        .map((name) => {
            const item: DoenetCompletionItem = {
                label: name,
                kind: CompletionItemKind.Property,
            };
            // When the menu was opened without a preceding `<` (an explicit
            // Ctrl+Space in an element body or at the top level), the item
            // must insert the `<` itself — the default apply (the bare name)
            // would omit it. With a `<` already typed, the existing
            // default-apply path inserts the name right after it as before.
            if (insertLeadingBracket) {
                item.textEdit = {
                    range: createTextEditRange(
                        autoCompleter.sourceObj,
                        startOffset,
                        endOffset,
                    ),
                    newText: `<${name}`,
                };
                // With no `<` typed, a bare name gives no hint these are
                // elements. Show the tag form (`<math>`) in the dropdown while
                // still matching/inserting on the bare name (CodeMirror filters
                // on `label`, renders `displayLabel`). Not set in the
                // `<`-typed path, where the visible `<` already signals a tag.
                item.displayLabel = `<${name}>`;
            }
            const ownEntry = autoCompleter.schemaElementsByName[name];
            const effectiveEntry = autoCompleter.resolveEffectiveSchemaElement(
                ownEntry,
                parentName,
            );
            if (effectiveEntry?.summary) {
                item.documentation = asMarkdown(effectiveEntry.summary);
            }
            const sortText = getPrefixAwareSortText(
                name,
                prefixLower,
                sortTextByKey.get(`elem:${name.toLowerCase()}`),
            );
            if (sortText) {
                item.sortText = sortText;
            }
            return item;
        });

    const snippets = autoCompleter._getSnippetsForElements(
        new Set(allowedElementNames),
        typedPrefix,
    );
    // When the textEdit range starts at `<` (insertLeadingBracket=false, meaning
    // the user typed `<`), VS Code computes the filter prefix from the range text
    // (e.g. `<ans`). Prepend `<` to filterText so items match that prefix while
    // still matching the bare typed word in codemirror (which uses substring).
    const snippetFilterTextPrefix = insertLeadingBracket ? "" : "<";
    const snippetItems = createSnippetCompletionItems(
        autoCompleter.sourceObj,
        snippets,
        startOffset,
        endOffset,
        snippetFilterTextPrefix,
    );
    for (const item of snippetItems) {
        // Snippet labels are unique snippet keys; look up sortText by the
        // same key the ranker emits.
        const snippetKey = item.label as string;
        const sortText = sortTextByKey.get(
            `snippet:${snippetKey.toLowerCase()}`,
        );
        const prefixAwareSortText = getPrefixAwareSortText(
            snippetKey,
            prefixLower,
            sortText,
        );
        if (prefixAwareSortText) {
            item.sortText = prefixAwareSortText;
        }
    }

    const dynamicSnippetItems = createDynamicSnippetCompletionItems(
        autoCompleter,
        allowedElementNames,
        contextElement,
        startOffset,
        endOffset,
        typedPrefix,
        snippetFilterTextPrefix,
    );

    return [...schemaItems, ...snippetItems, ...dynamicSnippetItems];
}

/**
 * Per-label override for ref completion `detail` / `documentation`. `detail`
 * is required: when a per-label override exists at all, the producer always
 * has a referent-specific detail string to surface (e.g.
 * `"(<math>, line 83)"`). `documentation` is optional — only present when
 * the referent's schema entry carries a summary.
 */
type RefCompletionLabelInfo = {
    detail: string;
    documentation?: string;
};

/**
 * Build reference-name completion items that replace only the actively typed
 * portion of a `$ref` or `$ref.member` segment.
 *
 * `labelInfo`, when provided, supplies per-label `detail`/`documentation` —
 * for example, replacing the generic "Reference name" with
 * `"(<math>, line 83)"` for bare `$name` items.
 */
function createReferenceCompletionItems(
    autoCompleter: AutoCompleter,
    labels: string[],
    startOffset: number,
    endOffset: number,
    detail: string,
    toNewText: (label: string) => string = (label) => label,
    labelInfo?: Map<string, RefCompletionLabelInfo>,
): CompletionItem[] {
    return labels.map((label) => {
        const info = labelInfo?.get(label);
        const item: CompletionItem = {
            label,
            kind: CompletionItemKind.Reference,
            detail: info?.detail ?? detail,
            textEdit: {
                range: createTextEditRange(
                    autoCompleter.sourceObj,
                    startOffset,
                    endOffset,
                ),
                newText: toNewText(label),
            },
        };
        if (info?.documentation) {
            item.documentation = asMarkdown(info.documentation);
        }
        return item;
    });
}

/**
 * Segment insertion policy for ref completion after `$`:
 * - Simple identifiers insert as-is.
 * - Hyphenated or otherwise non-simple identifiers insert parenthesized, since
 *   the bare `$name` form only accepts SimpleIdent.
 *
 * `indexSuffix` (`[]`) belongs to the segment, so it goes *inside* those
 * parentheses: `$(foo-bar[])`, never `$(foo-bar)[]`, which would end the macro
 * before its index.
 *
 * This is for the name right after the `$`, where wrapping the segment wraps
 * the whole macro. A *member* cannot be wrapped this way — `$P.(my-p)` is not
 * a reference — so members go through {@link rewriteAsParenthesizedMacro}.
 */
function toRefSegmentInsertText(label: string, indexSuffix = "") {
    return SIMPLE_IDENTIFIER_REGEX.test(label)
        ? `${label}${indexSuffix}`
        : `(${label}${indexSuffix})`;
}

/**
 * Rewrite a bare `$P.my` into `$(P.my-p)` so a member whose name needs the
 * richer `$(…)` identifier syntax can still be completed.
 *
 * The bare form's path segments are SimpleIdent, with no room for a hyphen,
 * and there is no `$P.(my-p)` form to fall back on. What is expressible is the
 * parenthesized macro, so accepting such a member replaces the macro typed so
 * far rather than just the member prefix.
 *
 * That reach back to the `$` is why the item needs a `filterText`. A client
 * filters an item by matching the text from the start of its edit to the
 * cursor — here `$base.my`, not `my` — against `filterText`, falling back to
 * the label. Left to the label, every rewriting item would be filtered out of
 * the menu (the same reason `createCloseTagCompletionItem` carries one), so
 * the filter text spells the path as the author typed it.
 */
function rewriteAsParenthesizedMacro(
    item: CompletionItem,
    sourceObj: DoenetSourceObject,
    macroStartOffset: number,
    pathSoFar: string,
    endOffset: number,
): CompletionItem {
    return {
        ...item,
        filterText: `$${pathSoFar}${item.label}`,
        textEdit: {
            range: createTextEditRange(sourceObj, macroStartOffset, endOffset),
            newText: `$(${pathSoFar}${item.label})`,
        },
    };
}

/**
 * Determine which descendant and property names should be visible for a resolved
 * element, respecting takesIndex and per-segment index semantics.
 *
 * - For `takesIndex` composites without a bracket index AND without the
 *   implicit-single-index shorthand: descendants are hidden, only properties
 *   are shown.
 * - For `takesIndex` composites with an authored bracket index: descendants
 *   are shown (replacement child names), properties are hidden (unknown type).
 * - For `takesIndex` composites whose count attribute carries the implicit
 *   shorthand (`numToSelect="1"`, or absent — issue #1181): descendants AND
 *   properties are both shown.  The shorthand only commits to descendant
 *   resolution; the author can still type `$s.numToSelect` to read a state
 *   variable on the composite itself.
 * - For regular elements: both descendants and properties are shown.
 *
 * Note: Invalid access (non-takesIndex element with an index) is handled upstream
 * in the resolver and returns null node before reaching this function.
 */
function determineVisibleNames(
    takesIndex: boolean,
    resolvedPartHasIndex: boolean,
    implicitSingleIndex: boolean,
    visibleDescendantNames: string[],
    schema: { properties?: { name: string }[] } | undefined,
): { descendantNames: Set<string>; propertyNames: string[] } {
    // Descendants gate: hidden only when takesIndex AND neither an authored
    // bracket nor the implicit-single-index shorthand applies.
    const descendantNames =
        takesIndex && !resolvedPartHasIndex && !implicitSingleIndex
            ? new Set<string>()
            : new Set(visibleDescendantNames);

    // Properties gate: hidden only when an authored bracket explicitly
    // dereferences a replacement (the schema would describe the composite,
    // not the replacement).  The implicit shorthand does NOT hide them.
    const propertyNames =
        takesIndex && resolvedPartHasIndex
            ? []
            : schema?.properties?.map((property) => property.name) || [];

    return { descendantNames, propertyNames };
}

/**
 * Build schema-property completions for the currently resolved ref target.
 * These are shown only after descendant-name candidates so concrete named
 * children win label collisions.
 */
function createPropertyCompletionItems(
    autoCompleter: AutoCompleter,
    labels: string[],
    startOffset: number,
    endOffset: number,
    componentType: string,
    propertyDescriptions?: Map<string, string>,
): CompletionItem[] {
    return labels.map((label) => {
        const item: CompletionItem = {
            label,
            kind: CompletionItemKind.Property,
            detail: `Property on ${componentType}`,
            textEdit: {
                range: createTextEditRange(
                    autoCompleter.sourceObj,
                    startOffset,
                    endOffset,
                ),
                newText: label,
            },
        };
        const description = propertyDescriptions?.get(label);
        if (description) {
            item.documentation = asMarkdown(description);
        }
        return item;
    });
}

/**
 * Build alias-name completions for a `$container.arrayProp[…].` chain that
 * the resolver couldn't walk but the schema's `indexAliases` table covers.
 * Returns `null` (not `[]`) when this branch doesn't apply, so the caller
 * can fall through to its existing "no completions" path; returns `[]`
 * when the chain matches an array prop but every dimension is already
 * consumed (e.g. `$vector.head.x.`), so we stop offering anything rather
 * than fall through to descendant/property lookup that doesn't apply
 * here. Issue #1180.
 */
function indexAliasCompletionItems(
    autoCompleter: AutoCompleter,
    containerNode: DastElement | null,
    unresolvedPathParts: string[],
    completionContext: RefMemberCompletionContext,
    offset: number,
): CompletionItem[] | null {
    if (!containerNode || unresolvedPathParts.length === 0) return null;

    const componentType = autoCompleter.normalizeElementName(
        containerNode.name,
    );
    const schema = autoCompleter.schemaElementsByName[componentType];
    if (!schema) return null;

    // Mirror the alias-aware property lookup used elsewhere — a child
    // addressed via its alias-redirected parent (e.g. `<row>` inside
    // `<matrix>`) should still see the right schema.
    const helpSchema = autoCompleter.resolveEffectiveSchemaElement(
        schema,
        autoCompleter.sourceObj.getParentElementName(containerNode),
    );
    const arrayName = unresolvedPathParts[0];
    // Property names are matched exactly (NAMES-1.1, D51), as the core
    // resolves them: `$v.HEAD` names nothing (`doenet-e0106`).
    const arrayProp = helpSchema?.properties?.find((p) => p.name === arrayName);
    if (!arrayProp) return null;

    // Locate the array-prop segment in the caller's path. `pathParts` is
    //   [...resolvedSegments, ...unresolvedPathParts, typedPrefix]
    // so the array-prop segment lives at
    //   pathParts.length - 1 - unresolvedPathParts.length
    // (the last entry is the in-progress typed prefix at the cursor —
    // empty right after a `.`, or a partial alias name like `x` mid-type).
    // We count bracket groups on the raw segment so multi-index segments
    // like `controlVectors[0][2]` consume the right number of dims
    // (a single boolean would under-consume on 3D arrays).
    const arrayPropPathIndex =
        completionContext.pathParts.length - 1 - unresolvedPathParts.length;
    if (arrayPropPathIndex < 0) return null;

    const segments: Array<{ name: string; numIndices: number }> = [
        {
            name: arrayName,
            numIndices: countBracketIndices(
                completionContext.rawPathParts[arrayPropPathIndex],
            ),
        },
    ];
    for (let i = 1; i < unresolvedPathParts.length; i++) {
        segments.push({
            name: unresolvedPathParts[i],
            numIndices: countBracketIndices(
                completionContext.rawPathParts[arrayPropPathIndex + i],
            ),
        });
    }

    const walked = walkIndexAliases(arrayProp, segments);
    // `null` here means the chain so far is invalid (e.g. an unindexed
    // segment whose name isn't a known alias). Returning `[]` rather than
    // falling through suppresses noisy guesses — the resolver already
    // declared the path unresolvable, and the alias chase is the only
    // remaining well-defined source of completions in this branch.
    if (!walked) return [];
    if (walked.dim >= walked.numDims) {
        // Every dimension already consumed — nothing further to offer.
        return [];
    }

    const aliasesForDim =
        arrayProp.indexAliases?.[walked.dim] ?? ([] as readonly string[]);
    if (aliasesForDim.length === 0) return [];

    const prefix = completionContext.typedPrefix.toLowerCase();
    const filtered = aliasesForDim.filter((name) =>
        prefix ? name.toLowerCase().startsWith(prefix) : true,
    );
    if (filtered.length === 0) return [];

    const detail = `Alias for ${arrayProp.name} (dim ${walked.dim + 1} of ${walked.numDims})`;
    return filtered.map((label) => ({
        label,
        kind: CompletionItemKind.Reference,
        detail,
        textEdit: {
            range: createTextEditRange(
                autoCompleter.sourceObj,
                completionContext.replaceFromOffset,
                offset,
            ),
            newText: label,
        },
    }));
}

/**
 * The lone "wrap in quotes" option offered for a bare value typed after `=`
 * (e.g. `name=foo` previews `name="foo"`, and accepting it replaces the bare
 * run with the quoted version).
 *
 * Returns `[]` — no menu at all — when the cursor is already inside `"..."`,
 * or sits at `=` with no value typed yet, so an expert who reflexively types
 * `"` after `=` never sees a flicker and a bare `=` doesn't pop a useless menu.
 */
function createQuoteWrapCompletionItems({
    sourceObj,
    isInsideQuotes,
    isBareValueAfterEquals,
    equalsOffset,
    typedValueStart,
    typedValuePrefix,
    endOffset,
}: {
    sourceObj: DoenetSourceObject;
    isInsideQuotes: boolean;
    isBareValueAfterEquals: boolean;
    equalsOffset: number;
    typedValueStart: number;
    typedValuePrefix: string;
    endOffset: number;
}): DoenetCompletionItem[] {
    if (
        isInsideQuotes ||
        !isBareValueAfterEquals ||
        typedValuePrefix.length === 0
    ) {
        return [];
    }
    // The replacement range starts right after `=` so any whitespace between
    // `=` and the bare value is swallowed by the edit.
    const range = createTextEditRange(sourceObj, equalsOffset + 1, endOffset);
    return [
        {
            label: typedValuePrefix,
            displayLabel: `"${typedValuePrefix}"`,
            kind: CompletionItemKind.Value,
            filterText: typedValuePrefix,
            textEdit: {
                range,
                newText: `"${typedValuePrefix}"`,
            },
            // Marker telling the CodeMirror plugin to treat this option as a
            // live preview: it must set `filter: false` on the result, anchor
            // `from` at `bareValueStartOffset`, and refresh the option's text
            // from the live document on every keystroke. Without this, the
            // cached `label`/`displayLabel` go stale (CodeMirror filters the
            // option out the moment the typed prefix exceeds the cached label
            // length) and `from` lands at the start of the typed word rather
            // than at the `=` this edit reaches back to.
            data: {
                livePreviewQuoteWrap: {
                    bareValueStartOffset: typedValueStart,
                },
            } satisfies CompletionSnippetCompletionItemData,
        },
    ];
}

/**
 * Get a list of completion items at the given offset in the source document.
 *
 * This function analyzes the cursor context to determine what type of completions
 * are appropriate and returns a combination of:
 * - Ref-name completions after `$` in text content or attribute values, including
 *   `$name[]` snippet completions for takesIndex elements,
 *   and names every branch of a `<conditionalContent>` or one-pick `<select>` declares
 * - Ref-member completions after `.` on a resolved ref chain, filtered by addressability
 *   and visibility rules (ChildrenInvisibleToTheirGrandparents, the names every
 *   branch of a branch container shares, etc.)
 * - Additional injected ref names (e.g., repeat valueName/indexName) from
 *   rustResolverAdapter.getDerivedRepeatNames()
 * - Schema-based element completions (allowed elements based on parent/context)
 * - Snippet completions (templates associated with allowed elements)
 * - Attribute name completions (when inside an opening tag)
 * - Attribute value completions for enumerated schema values
 * - Closing tag completions (when appropriate)
 *
 * The completion behavior varies depending on the cursor position context:
 * - Body or attribute-value ref context after `$` or `.`: in-scope ref names filtered
 *   through isNameAddressable(), descendant names from visibleDescendantNames,
 *   and schema properties on resolved referents
 * - Root level after `<`: top-level elements and their snippets
 * - Inside element body after `<`: allowed children and their snippets
 * - While typing element name (`openTagName`): filtered schema elements and snippets
 * - Inside opening tag (`openTag`): attribute names
 * - Inside an attribute value without ref syntax: schema value suggestions
 * - After `</`: closing tag suggestion
 *
 * Snippet completions include textEdit ranges that replace from the `<` character
 * to the cursor position, with multiline snippets properly indented based on the
 * insertion column.
 *
 * @param offset - Either a numeric offset into the source string, or a RowCol position
 * @param cachedContext - Optional pre-computed CompletionContext to avoid redundant parsing
 * @returns Array of LSP CompletionItem objects suitable for the current context
 */
export async function getCompletionItems(
    this: AutoCompleter,
    offset: number | RowCol,
    cachedContext?: CompletionContext,
    explicit = false,
): Promise<DoenetCompletionItem[]> {
    if (typeof offset !== "number") {
        offset = this.sourceObj.rowColToOffset(offset);
    }

    const prevChar = this.sourceObj.source.charAt(offset - 1);
    const prevPrevChar = this.sourceObj.source.charAt(offset - 2);

    // Element-menu trigger policy. With a `<` already typed, the menu opens
    // and items insert right after the `<` (start one char back to replace
    // it on snippet expansion) — the long-standing behavior. An explicit
    // Ctrl+Space without a `<` also opens the menu, but items must then
    // insert the `<` themselves and the replace range starts at the cursor.
    const hasLeadingLt = prevChar === "<";
    const showElementMenu = hasLeadingLt || explicit;
    const elementMenuStart = hasLeadingLt ? offset - 1 : offset;
    const insertLeadingBracket = !hasLeadingLt;
    // Always provide a textEdit range for close-tag completions so that
    // VS Code (which re-triggers completion on `/`) inserts the correct
    // text.  When `hasLeadingLt`, the range covers the `<` (offset-1 →
    // offset), and `newText` starts with `</`, replacing the whole thing.
    // When there is no leading `<` (explicit Ctrl+Space invoke), the range
    // is empty (cursor → cursor) so `</tag>` is inserted verbatim.
    const closeTagEditOffsets: CompletionTextEditOffsets = {
        sourceObj: this.sourceObj,
        startOffset: elementMenuStart,
        endOffset: offset,
    };
    let prevNonWhitespaceCharOffset = offset - 1;
    while (
        this.sourceObj.source
            .charAt(prevNonWhitespaceCharOffset)
            .match(/(\s|\n)/)
    ) {
        prevNonWhitespaceCharOffset--;
    }
    const prevNonWhitespaceChar = this.sourceObj.source.charAt(
        prevNonWhitespaceCharOffset,
    );

    let containingNode = this.sourceObj.nodeAtOffset(offset);
    let containingElement = this.sourceObj.elementAtOffsetWithContext(offset);
    const element = containingElement.node;
    let cursorPosition = containingElement.cursorPosition;

    const completionContext =
        cachedContext ?? this.getCompletionContext(offset);
    const allowRefCompletion =
        cursorPosition === "body" ||
        cursorPosition === "attributeValue" ||
        (!element && containingNode && containingNode.type === "text");

    if (allowRefCompletion && completionContext.cursorPos === "refName") {
        // Offer only top-level addressable names after `$namePrefix`.
        const prefix = completionContext.typedPrefix.toLowerCase();
        const source = this.sourceObj.source;
        const isParenthesizedContext =
            source.charAt(completionContext.replaceFromOffset - 1) === "(" &&
            source.charAt(completionContext.replaceFromOffset - 2) === "$";

        // `$name` form only supports SimpleIdent. When a suggestion needs
        // richer Ident syntax (e.g. hyphen), insert parentheses so `$f`
        // can become `$(foo-bar)`. Inside `$(` the author has already opened
        // them, so every name goes in as typed.
        const toRefNameInsertText = (name: string, indexSuffix = "") =>
            isParenthesizedContext
                ? `${name}${indexSuffix}`
                : toRefSegmentInsertText(name, indexSuffix);

        const addressableNames = this.sourceObj
            .getAddressableNamesAtOffset(offset)
            .filter((parts) => parts.length === 1)
            .map((parts) => parts[0]);
        // Inject additional names (e.g. repeat valueName/indexName) that
        // don't exist in the raw DAST but are valid at runtime.
        const additionalNames = this.getAdditionalRefNames(offset);
        // Names every branch of a `<conditionalContent>` or one-pick
        // `<select>` declares, which the walk above drops for being declared
        // more than once, but which resolve through the container to the
        // active branch's (issue #2455). `isNameAddressable` below decides
        // whether each is reachable from here.
        const branchNames =
            this._rustResolverAdapter &&
            typeof this._rustResolverAdapter.getBranchSharedNames === "function"
                ? this._rustResolverAdapter.getBranchSharedNames()
                : [];
        const uniqueNames = [
            ...new Set([
                ...addressableNames,
                ...additionalNames,
                ...branchNames,
            ]),
        ];
        const isAddressableFlags = await Promise.all(
            uniqueNames.map((name) => this.isNameAddressable(offset, name)),
        );
        const filteredNames = uniqueNames.filter(
            (name, i) =>
                (!prefix || name.toLowerCase().startsWith(prefix)) &&
                isAddressableFlags[i],
        );

        // Resolve each candidate's referent once and reuse the resulting
        // info for both the base `$name` item and the `$name[]` snippet.
        // The base item's `detail` is `(<type>, line N)` — parens and
        // the comma frame the type/line as parenthetical metadata,
        // visually separate from the completion label. `documentation`
        // carries the component-type summary (alias-aware: a `<row>`
        // inside `<matrix>` gets the `matrixRow` summary).
        type ReferentInfo = {
            takesIndex: boolean;
            labelInfo: RefCompletionLabelInfo;
        };
        const referentInfoByName = new Map<string, ReferentInfo>();
        // A branch-shared name misses the AST-only lookup and falls back to
        // a worker round trip; issue those concurrently rather than one per
        // completion item in turn.
        const resolvedByName = await Promise.all(
            filteredNames.map(
                (name) =>
                    this.resolveRefNameForHelp(offset, name) ??
                    this.resolveBranchNameForHelp(offset, name),
            ),
        );
        for (const [i, name] of filteredNames.entries()) {
            const resolved = resolvedByName[i];
            if (!resolved) continue;
            const { referent, line, ownEntry, effectiveEntry } = resolved;
            const detail =
                line !== undefined
                    ? `(<${referent.name}>, line ${line})`
                    : `(<${referent.name}>)`;
            const labelInfo: RefCompletionLabelInfo = { detail };
            if (effectiveEntry?.summary) {
                labelInfo.documentation = effectiveEntry.summary;
            }
            referentInfoByName.set(name, {
                takesIndex: ownEntry?.takesIndex ?? false,
                labelInfo,
            });
        }

        const baseItems = createReferenceCompletionItems(
            this,
            filteredNames,
            completionContext.replaceFromOffset,
            offset,
            "Reference name",
            toRefNameInsertText,
            new Map(
                Array.from(referentInfoByName, ([name, info]) => [
                    name,
                    info.labelInfo,
                ]),
            ),
        );

        // For names that refer to takesIndex elements (repeat, select, …),
        // offer an additional "$name[]" snippet with cursor between the
        // brackets so the user can type the index directly.
        const replaceRange = createTextEditRange(
            this.sourceObj,
            completionContext.replaceFromOffset,
            offset,
        );
        for (const name of filteredNames) {
            const info = referentInfoByName.get(name);
            if (!info?.takesIndex) continue;
            const insertText = toRefNameInsertText(name, "[]");
            const item: CompletionItem = {
                label: `${name}[]`,
                kind: CompletionItemKind.Reference,
                detail: info.labelInfo.detail,
                textEdit: {
                    range: replaceRange,
                    newText: insertText,
                },
                data: {
                    snippetCursor: {
                        // Between the brackets, which the closing `)` follows
                        // in the parenthesized form.
                        caretOffset: insertText.lastIndexOf("]"),
                    },
                } satisfies CompletionSnippetCompletionItemData,
            };
            if (info.labelInfo.documentation) {
                item.documentation = asMarkdown(info.labelInfo.documentation);
            }
            baseItems.push(item);
        }

        return baseItems;
    }

    if (allowRefCompletion && completionContext.cursorPos === "refMember") {
        // Resolve the ref chain up to the container of the member currently
        // being typed, then merge named descendants with schema properties.
        // A member is typed into one of two macro forms. Inside `$(P.` every
        // name is expressible as typed, hyphens included. In the bare `$P.`
        // form the segments are SimpleIdent, so a name with a hyphen only
        // fits once the whole macro becomes `$(P.my-p)` — which is what
        // accepting it rewrites, since `$P.(my-p)` is not a reference.
        const { macroStartOffset, pathStartOffset } = completionContext;
        const isParenthesizedMacro = isParenthesizedRefMacro(completionContext);
        const pathSoFar = this.sourceObj.source.slice(
            pathStartOffset,
            completionContext.replaceFromOffset,
        );
        // A segment already typed can be the one that doesn't fit: after
        // `$s.sub-sec.`, the bare form ended back at `$s.sub`, so every
        // member offered here has to rewrite, whatever its own name is.
        const typedPathFitsBareMacro = completionContext.rawPathParts
            .slice(0, -1)
            .every(segmentFitsBareMacro);
        const applyMemberInsertionPolicy = (items: CompletionItem[]) =>
            isParenthesizedMacro
                ? items
                : items.map((item) =>
                      typedPathFitsBareMacro &&
                      segmentFitsBareMacro(String(item.label))
                          ? item
                          : rewriteAsParenthesizedMacro(
                                item,
                                this.sourceObj,
                                macroStartOffset,
                                pathSoFar,
                                offset,
                            ),
                  );

        const resolved = await this.resolveRefMemberContainerAtOffset(
            offset,
            completionContext.pathParts,
            completionContext.pathPartHasIndex,
        );
        const resolvedNode = resolved.node;

        if (!resolvedNode) {
            // Before giving up, see whether the chain is a coordinate-style
            // walk through an array property's `indexAliases` table — e.g.
            // the user typed `$vector.head.` and we should offer `x/y/z`
            // even though the resolver couldn't walk through `head`. The
            // helper mirrors the help-side chase: the first unresolved
            // segment names an array prop on the partially-resolved
            // container, and bracket indices / alias names on the way
            // each consume one dimension. Issue #1180.
            const aliasItems = indexAliasCompletionItems(
                this,
                resolved.partiallyResolvedNode ?? null,
                resolved.unresolvedPathParts,
                completionContext,
                offset,
            );
            if (aliasItems) return applyMemberInsertionPolicy(aliasItems);
            return [];
        }

        const componentType = this.normalizeElementName(resolvedNode.name);
        const schema = this.schemaElementsByName[componentType];
        // Alias-aware schema for help/description (e.g. `<row>` inside
        // `<matrix>` → `matrixRow`). Behavioural fields like `takesIndex` and
        // `properties` membership still come from the canonical `schema`,
        // since aliased entries don't carry those.
        const helpSchema = this.resolveEffectiveSchemaElement(
            schema,
            this.sourceObj.getParentElementName(resolvedNode),
        );
        const takesIndex = schema?.takesIndex ?? false;
        // Read the index flag for the resolved segment — always the
        // second-to-last entry in pathParts (the last entry is always the
        // empty typed-prefix).  Examples:
        //   $rep[1].   → pathParts=["rep",""]          → index 0 (direct ref)
        //   $sec.rep[1]. → pathParts=["sec","rep",""]  → index 1 (indirect)
        //   $rep[1].myMath. → pathParts=["rep","myMath",""] → index 1 (resolved is myMath, not rep)
        const resolvedPartHasIndex =
            completionContext.pathPartHasIndex?.[
                completionContext.pathParts.length - 2
            ] ?? false;
        // Strict-rule shorthand from issue #1181: a select-family container
        // whose count attribute is absent or literal "1" lets `$s.t` resolve
        // the descendants in its pick.  We surface the predicate to
        // `determineVisibleNames` rather than collapsing it into
        // `resolvedPartHasIndex` so the shorthand offers descendants AND keeps
        // the composite's own properties (e.g. `$s.numToSelect`) accessible.
        // A select written with `copy` or `extend` and no `numToSelect`
        // picks as many as its source, which the resolver adapter follows.
        const adapter = this._rustResolverAdapter;
        const copyPicksOne = (element: DastElement) =>
            typeof adapter?.copyPicksOne === "function"
                ? adapter.copyPicksOne(element)
                : undefined;
        const implicitSingleIndex = hasImplicitIndex(
            resolvedNode,
            copyPicksOne,
        );

        // When the resolved element does NOT take an index but the user
        // wrote one (e.g. $sec[1].), the access is invalid — return nothing.
        if (!takesIndex && resolvedPartHasIndex) {
            return [];
        }

        const { descendantNames, propertyNames } = determineVisibleNames(
            takesIndex,
            resolvedPartHasIndex,
            implicitSingleIndex,
            resolved.visibleDescendantNames,
            schema,
        );

        const prefix = completionContext.typedPrefix.toLowerCase();
        const filteredDescendantNames = [...descendantNames].filter((name) =>
            prefix ? name.toLowerCase().startsWith(prefix) : true,
        );
        const hiddenMemberNames = new Set(resolved.hiddenMemberNames ?? []);
        // A one-shown-thing has no `numItems` (CHOICES-1.8): `$s.numItems` of a
        // one-pick select names nothing, though its schema, shared with a
        // select of several, lists it.
        if (
            !resolvedPartHasIndex &&
            isOneShownThing(resolvedNode, copyPicksOne)
        ) {
            hiddenMemberNames.add("numItems");
        }
        // A name the branches declare as collections of different tags:
        // only the properties every one's tag has (#2745 item 7)
        const otherPropertySets = resolvedPartHasIndex
            ? []
            : (resolved.otherDeclarations ?? []).map(
                  (other) =>
                      new Set(
                          (
                              this.schemaElementsByName[
                                  this.normalizeElementName(other.name)
                              ]?.properties ?? []
                          ).map((prop) => prop.name.toLowerCase()),
                      ),
              );
        const filteredPropertyNames = propertyNames.filter(
            (name) =>
                (!prefix || name.toLowerCase().startsWith(prefix)) &&
                !descendantNames.has(name) &&
                !hiddenMemberNames.has(name) &&
                otherPropertySets.every((props) =>
                    props.has(name.toLowerCase()),
                ),
        );

        const propertyDescriptions = new Map<string, string>();
        for (const prop of helpSchema?.properties ?? []) {
            if (prop.description) {
                propertyDescriptions.set(prop.name, prop.description);
            }
        }

        return applyMemberInsertionPolicy([
            ...createReferenceCompletionItems(
                this,
                filteredDescendantNames,
                completionContext.replaceFromOffset,
                offset,
                "Descendant reference name",
            ),
            ...createPropertyCompletionItems(
                this,
                filteredPropertyNames,
                completionContext.replaceFromOffset,
                offset,
                resolvedNode.name,
                propertyDescriptions,
            ),
        ]);
    }

    if (!containingNode && cursorPosition === "unknown" && showElementMenu) {
        return createElementAndSnippetCompletionItems(
            this,
            this.schemaTopAllowedElements,
            elementMenuStart,
            offset,
            "",
            null,
            insertLeadingBracket,
        );
    }

    // The author typed `<` (or invoked completion explicitly) immediately
    // before an existing element — the cursor sits exactly on that element's
    // opening `<`. They are inserting a new element in front of it, so offer
    // what can go in the surrounding container. Error recovery parses the
    // half-typed `<` + following tag as a complete element, which otherwise
    // leaves the cursor classified as that element's body/unknown with no
    // menu, so the popup never opens when typing a tag name before another
    // tag (#1328).
    //
    // Use the element that *starts* at the cursor as the signal rather than
    // `containingElement.node`: the latter's classification varies with
    // error-recovery state (especially at the top level, where the cursor
    // before a tag reports `{ node: null }`), whereas the element starting at
    // the offset is reliable.
    //
    // Skip this when the cursor is at `openTagName` (`<nu|<text>`): there the
    // author is typing the *name* of the element before the tag, so the
    // openTagName branch below should offer element names filtered by the
    // typed prefix rather than the surrounding container's full menu. Without
    // this guard, explicit Ctrl+Space (which sets `showElementMenu`) would
    // fire this branch and offer the half-typed element's close tag instead.
    const elementStartingAtCursor = this.sourceObj.nodeAtOffset(offset, {
        type: "element",
        side: "right",
    }) as DastElement | null;
    if (
        showElementMenu &&
        cursorPosition !== "openTagName" &&
        elementStartingAtCursor &&
        elementStartingAtCursor.position?.start?.offset === offset
    ) {
        // Error recovery can wrap the cursor's position in a half-typed,
        // empty-named element (the very `<` the author just typed). Climb past
        // any such placeholder to the real container so the menu reflects the
        // right set of allowed children.
        let containerParent = this.sourceObj.getParent(elementStartingAtCursor);
        while (
            containerParent?.type === "element" &&
            containerParent.name === ""
        ) {
            containerParent = this.sourceObj.getParent(containerParent);
        }
        const containerElement =
            containerParent?.type === "element" ? containerParent : null;
        const allowedElementNames = containerElement
            ? this._getAllowedChildren(
                  containerElement.name,
                  this.sourceObj.getParentElementName(containerElement),
              )
            : this.schemaTopAllowedElements;
        const completionItems = createElementAndSnippetCompletionItems(
            this,
            allowedElementNames,
            elementMenuStart,
            offset,
            "",
            containerElement,
            insertLeadingBracket,
        );
        if (
            containerElement &&
            !this.sourceObj.isCompleteElement(containerElement).closed
        ) {
            // Match the normal body completion path for unclosed containers:
            // first offer the parent close tag, then child elements.
            return [
                createCloseTagCompletionItem(
                    containerElement.name,
                    closeTagEditOffsets,
                ),
                ...completionItems,
            ];
        }
        return completionItems;
    }

    if (!element && containingNode && containingNode.type === "text") {
        // We're in the root of the document and not inside any special XML tags (like `<? foo ?>` or `<!DOCTYPE xml>`)
        // Find out what items we can complete.

        // Suggest all top-level elements when a `<` was typed or the user
        // explicitly invoked completion (Ctrl+Space).
        if (showElementMenu) {
            return createElementAndSnippetCompletionItems(
                this,
                this.schemaTopAllowedElements,
                elementMenuStart,
                offset,
                "",
                null,
                insertLeadingBracket,
            );
        }

        return [];
    }

    if (!element) {
        return [];
    }

    if (cursorPosition === "closeTagName") {
        // Cursor is inside a partially-typed closing tag name (e.g. `</te|`).
        // Scan backward from cursor to find the `<` so the textEdit can
        // replace the entire `</...` prefix, not just what was typed after `/`.
        // Without a textEdit, VS Code inserts at the cursor and duplicates
        // the already-typed characters.
        const src = this.sourceObj.source;
        let ltPos = offset - 1;
        while (ltPos >= 0 && src.charAt(ltPos) !== "<") {
            ltPos--;
        }
        const closeTagNameEditOffsets: CompletionTextEditOffsets | undefined =
            ltPos >= 0
                ? {
                      sourceObj: this.sourceObj,
                      startOffset: ltPos,
                      endOffset: offset,
                  }
                : undefined;
        return [
            createCloseTagCompletionItem(element.name, closeTagNameEditOffsets),
        ];
    }

    const { tagComplete, closed } = this.sourceObj.isCompleteElement(element);

    if (
        cursorPosition === "body" &&
        containingElement.node &&
        showElementMenu
    ) {
        // Pass the parent name so the alias-aware lookup uses the right
        // child set when the containing element is itself a `childContextHelp`
        // target (e.g. `<row>` inside `<matrix>` should offer `<math>` from
        // `matrixRow`, not `<cell>` from the tabular `<row>`) — #1174.
        const allowedChildrenNames = this._getAllowedChildren(
            containingElement.node.name,
            this.sourceObj.getParentElementName(containingElement.node),
        );
        const completionItems = createElementAndSnippetCompletionItems(
            this,
            allowedChildrenNames,
            elementMenuStart,
            offset,
            "",
            containingElement.node,
            insertLeadingBracket,
        );

        if (closed) {
            // We're in the body of an element. Suggest all allowed children.
            return completionItems;
        }
        // We are the child of a non-closed tag. Suggest the close tag or allowed children
        return [
            createCloseTagCompletionItem(element.name, closeTagEditOffsets),
            ...completionItems,
        ];
    }

    // Suggest closing tag after "</"
    if (
        prevPrevChar === "<" &&
        prevChar === "/" &&
        containingElement.node &&
        !closed &&
        (cursorPosition === "body" ||
            (cursorPosition === "unknown" &&
                this.sourceObj.source.charAt(offset).match(/(\s|\n)/)))
    ) {
        // Provide a textEdit so VS Code replaces the `</` prefix instead of
        // appending after the `/` (which would produce `<//text>`).
        return [
            createCloseTagCompletionItem(element.name, {
                sourceObj: this.sourceObj,
                startOffset: offset - 2,
                endOffset: offset,
            }),
        ];
    }

    if (cursorPosition === "openTagName") {
        // We're in the open tag name. Suggest element names and snippets whose
        // keys contain the current text.
        const currentText = element.name.toLowerCase();
        const parent = this.sourceObj.getParent(element);

        let allowedElements: string[];
        if (!parent || parent.type === "root") {
            allowedElements = this.schemaTopAllowedElements;
        } else {
            // Same alias-aware handoff as the `body`/`<` branch above:
            // a `<row>` inside `<matrix>` is the `matrixRow` alias, so
            // its in-tag completions must come from MathList's children.
            allowedElements = this._getAllowedChildren(
                parent.name,
                this.sourceObj.getParentElementName(parent),
            );
        }

        // For openTagName context, we need to replace from the opening '<' to the cursor.
        // Prefer element.position.start for accuracy; fallback estimates based on typed text.
        const tagStartOffset =
            element.position?.start.offset ??
            Math.max(0, offset - currentText.length - 1);

        return createElementAndSnippetCompletionItems(
            this,
            allowedElements,
            tagStartOffset,
            offset,
            currentText,
            parent?.type === "element" ? parent : null,
        );
    }

    // Detect "typing a bare value after =" (no opening quote), e.g.
    // `<math simplify=ful`. Walk back over identifier chars and see if the
    // char immediately before that run is `=` (with optional whitespace).
    // We compute this before the openTag/attributeName branch because lezer
    // often parses `=ful` as a new attribute name, which would otherwise
    // route the request to attribute-name completions.
    const source = this.sourceObj.source;
    const { valueStartOffset: typedValueStart, equalsOffset } =
        scanBareValueRun(source, offset);
    const isBareValueAfterEquals =
        equalsOffset != null && typedValueStart < offset;
    // Retained for downstream code that uses the `=` offset (e.g. for
    // `createTextEditRange(equalsScan + 1, ...)`). When `=` isn't present,
    // `isBareValueAfterEquals` is false and `equalsScan` is never read.
    const equalsScan = equalsOffset ?? -1;
    const typedValuePrefix = source.slice(typedValueStart, offset);

    // The `!isBareValueAfterEquals && prevNonWhitespaceChar !== "="` guards
    // cede those cases to the attribute-value branch below — otherwise an
    // unquoted `name=ful` would route here as an attribute-name completion.
    // The `prevNonWhitespaceChar !== "="` clause additionally covers the
    // "cursor sits immediately after `=` with no bare value typed yet" case
    // (`isBareValueAfterEquals` is false there since the prefix is empty);
    // we want that case in the attribute-value branch too so `=` alone pops
    // the value menu.
    if (
        (cursorPosition === "openTag" || cursorPosition === "attributeName") &&
        !isBareValueAfterEquals &&
        prevNonWhitespaceChar !== "="
    ) {
        // Only attribute-name completions consult the per-instance
        // `<module copy|extend=...>` allowlist, so defer the refresh until
        // we know we are in that branch. This keeps unrelated completion
        // triggers (notably close-tag flows in VS Code) off the resolver path.
        // Coalesces with the matching call in `getSchemaViolations`, so
        // back-to-back validation + completion between edits still costs at
        // most one resolver round-trip per `<module copy=…>` site total.
        await this._refreshModuleInstanceAttributes();
        const elmName = this.normalizeElementName(element.name);
        const ownEntry = this.schemaElementsByName[elmName];
        const helpEntry = this.resolveEffectiveSchemaElement(
            ownEntry,
            this.sourceObj.getParentElementName(element),
        );
        // List the alias's attributes (not the canonical entry's) when the
        // parent declares a `childContextHelp` redirect — `<row>` inside
        // `<matrix>` is the `matrixRow` alias, whose attribute set is the
        // MathList one (`unordered`, `maxNumber`, …), not the tabular
        // `<row>`'s (#1174).  The `helpEntry` already does the alias
        // resolution and is the same source the description lookup uses,
        // so the dropdown's set and the per-row docs can't drift apart.
        const canonicalAttributes = helpEntry?.attributes ?? [];
        // Per-instance augmentation for `<module copy="$x" .../>` sites
        // (issue #1154): when the precompute pass resolved `$x` to a
        // `<module>` definition with declared `<moduleAttributes>`,
        // synthesize completion entries for each declared name so the
        // dropdown lists `center` / `color` / `radius` alongside the
        // canonical `<module>` attributes.  Falls through to canonical-only
        // when no entry exists in the map.
        const perInstanceAllowlist =
            elmName === "module"
                ? this._moduleInstanceAttributeAllowlist.get(element)
                : undefined;
        const allowedAttributes = perInstanceAllowlist
            ? mergeDeclaredIntoSchemaAttributes(
                  canonicalAttributes,
                  perInstanceAllowlist,
              )
            : canonicalAttributes;
        return allowedAttributes.map((attr) => {
            const item: CompletionItem = {
                label: attr.name,
                kind: CompletionItemKind.Enum,
            };
            if (attr.description) {
                item.documentation = asMarkdown(attr.description);
            }
            return item;
        });
    }

    // Only fire the attribute-value branch when we are clearly inside an
    // open tag (or already in an attribute value). Crucially we exclude
    // cursorPosition === "body" so a literal `=` in body text doesn't get
    // misread as an attribute-value anchor.
    const isInOpenTagContext =
        cursorPosition === "openTag" ||
        cursorPosition === "attributeName" ||
        cursorPosition === "attributeValue" ||
        cursorPosition === "unknown";
    if (
        cursorPosition === "attributeValue" ||
        (isInOpenTagContext &&
            (prevNonWhitespaceChar === "=" || isBareValueAfterEquals))
    ) {
        const elmName = this.normalizeElementName(element.name);
        // Alias-aware: when the parent declares a `childContextHelp`
        // redirect (e.g. `<row>` inside `<matrix>` → `matrixRow`), values
        // and `autocompleteValues` come from the alias entry — closes
        // #1092 (the attribute-value branch was the one surface still
        // reading from the canonical entry only).  Falls back to the
        // canonical entry when no parent context applies.
        const elmEntry =
            this._resolveEffectiveByName(
                elmName,
                this.sourceObj.getParentElementName(element),
            ) ?? this.schemaElementsByName[elmName];
        const allowedAttributes = elmEntry?.attributes || [];
        const attribute = this._getAttributeContainsOffset(element, offset);
        let allowedAttribute = allowedAttributes.find(
            (a) => a.name === attribute?.name,
        );
        // Fallback: when the user is typing a bare value after `=` the parser
        // may not include the typed chars in any attribute's position range,
        // so resolve the attribute name by walking back to the `=` and reading
        // the identifier that precedes it.
        if (!allowedAttribute && isBareValueAfterEquals) {
            let nameEnd = equalsScan;
            while (nameEnd > 0 && /\s/.test(source.charAt(nameEnd - 1))) {
                nameEnd--;
            }
            let nameStart = nameEnd;
            while (
                nameStart > 0 &&
                ATTR_VALUE_CHAR.test(source.charAt(nameStart - 1))
            ) {
                nameStart--;
            }
            const attrName = source.slice(nameStart, nameEnd);
            if (attrName) {
                allowedAttribute = allowedAttributes.find(
                    (a) => a.name === attrName,
                );
            }
        }
        // Prefer the `autocompleteValues` shape (per-value descriptions) so
        // completions carry tooltips. Fall back to the plain validation
        // `values` list for any attribute that exposes `values` without
        // `autocompleteValues` — today the schema generator only emits this
        // shape for boolean primitives, but the consumer stays agnostic.
        const optionsWithDescriptions = allowedAttribute?.autocompleteValues;
        const plainValues = allowedAttribute?.values;
        const quoteWrapArgs = {
            sourceObj: this.sourceObj,
            isInsideQuotes: cursorPosition === "attributeValue",
            isBareValueAfterEquals,
            equalsOffset: equalsScan,
            typedValueStart,
            typedValuePrefix,
            endOffset: offset,
        };
        if (!optionsWithDescriptions && !plainValues) {
            // Free-text attribute: no enum to suggest, so the "wrap in quotes"
            // hint for a bare value is the only help there is to offer.
            return createQuoteWrapCompletionItems(quoteWrapArgs);
        }
        // Quotes get added via `textEdit.newText` when the cursor is anchored
        // to an `=` rather than already inside `"..."`. The display label and
        // filter text always use the bare value. The replacement range starts
        // right after `=` (rather than at the typed-value start) so any
        // whitespace between `=` and the bare value is swallowed by the
        // edit — `simplify=   ful` becomes `simplify="full"`, not
        // `simplify=   "full"`.
        const needsQuotes =
            cursorPosition !== "attributeValue" &&
            (prevNonWhitespaceChar === "=" || isBareValueAfterEquals);
        const quotedRange = needsQuotes
            ? createTextEditRange(this.sourceObj, equalsScan + 1, offset)
            : undefined;
        const filterPrefix = typedValuePrefix.toLowerCase();
        const matchesPrefix = (value: string) =>
            !needsQuotes ||
            !filterPrefix ||
            value.toLowerCase().startsWith(filterPrefix);
        // When we add quotes via textEdit, advertise the quoted form in
        // `displayLabel` so the dropdown reads `"full"` instead of `full`.
        // The bare `label` is still used by CodeMirror's fuzzy matcher, so
        // typing `fu` still ranks `full` correctly. Inside `"..."` we omit
        // `displayLabel` so the dropdown matches what actually gets inserted.
        if (optionsWithDescriptions) {
            const matching = optionsWithDescriptions.filter(({ value }) =>
                matchesPrefix(value),
            );
            // A suggestion list doesn't constrain the attribute, so a bare
            // value it doesn't contain is not a mistake — `<document lang=de`
            // gets the free-text quote hint rather than an empty menu. For a
            // closed enum an unmatched value *is* a mistake, and offering to
            // quote it would only make the wrong value look blessed.
            if (
                matching.length === 0 &&
                allowedAttribute?.suggestedValuesOnly
            ) {
                return createQuoteWrapCompletionItems(quoteWrapArgs);
            }
            return matching.map(({ value, description }) => ({
                label: value,
                kind: CompletionItemKind.Value,
                filterText: value,
                documentation: asMarkdown(description),
                ...(quotedRange
                    ? {
                          displayLabel: `"${value}"`,
                          textEdit: {
                              range: quotedRange,
                              newText: `"${value}"`,
                          },
                      }
                    : {}),
            }));
        }
        return (plainValues ?? [])
            .filter((value) => matchesPrefix(value))
            .map((value) => ({
                label: value,
                kind: CompletionItemKind.Value,
                filterText: value,
                ...(quotedRange
                    ? {
                          displayLabel: `"${value}"`,
                          textEdit: {
                              range: quotedRange,
                              newText: `"${value}"`,
                          },
                      }
                    : {}),
            }));
    }
    return [];
}
