/**
 * The cells core's diagnostics (ADR 0013, `Core::diagnostics_json`) read as
 * the current core's `core.core.diagnostics`, for the parity harness
 * (`test-core-cells.ts`).
 *
 * Each entry the cells core reports becomes a record of the current core's
 * shape: its `kind` as `type`, its `code`, `level` and `args`, and the
 * `position` of the DAST node it names. Nothing is added: a finding the
 * cells core does not make is not in the list. Only the English sentence
 * may change, where the cells core's code is the i18n registry's and its
 * sentence carries the registry message's blanks: the record then holds the
 * registry's sentence, as the current core writes it. An attribute the cells
 * core does not support that the current core's type does not have either
 * is that core's invalid-attribute error (`doenet-e0004`), which names the
 * same attribute and component.
 *
 * A finding that says the cells core does not support what the document
 * uses (an unsupported tag, attribute or construct) is a gap of the core,
 * not a diagnostic about the document, so reading the list throws
 * `CellsCoreGap` naming it, as a load error does. So does reading a
 * component the cells core built as an error (an `_error`), or resolving a
 * name inside one: the gap is the error's.
 */
import { formatEnglishDiagnostic } from "@doenet/i18n";
import type { DiagnosticRecord } from "@doenet/utils";
import { allComponentClasses } from "../../../doenetml-worker-javascript/src/ComponentTypes";
import { narrowPositionToOpeningTag } from "../../../doenetml-worker-javascript/src/utils/sourceLocation";

/** One entry of `diagnostics_json` (`cells-core/src/diagnostics.rs`). */
type CellsDiagnostic = {
    kind: "error" | "warning" | "info" | "accessibility";
    level?: 1 | 2;
    code: string;
    message: string;
    node?: number;
    args?: Record<string, string>;
};

/** The cells core's codes for what it does not support, as opposed to a
 * finding about the document. */
const GAP_CODES = new Set([
    "cells-unsupported",
    "cells-unsupported-attribute",
    "cells-polygon-center-unsupported",
    "cells-intersection-unsupported",
    "cells-action-unsupported",
    "cells-best-fit-line-too-many-points",
    "cells-not-indexable",
    "cells-path-too-deep",
    "cells-dynamic-index",
    "cells-uncopyable-type",
    "cells-choice-not-constant",
    "cells-internal",
]);

/** The cells core's code for one of the parser's error nodes that names
 * no code of its own (`Diagnostic::parse`). */
const PARSE_ERROR_UNCODED = "cells-parse-error";

/** The registry message's blanks, read from the cells core's sentence for
 * a code whose sentence carries them (`cells-core/src/error.rs`). */
const ARGS_FROM_MESSAGE: Record<
    string,
    (message: string) => Record<string, string> | null
> = {
    // reference-no-referent
    "doenet-w0104": (m) => {
        const r = /^unknown reference '(\$.*)'$/.exec(m);
        return r ? { reference: r[1] } : null;
    },
    // reference-multiple-referents
    "doenet-w0105": (m) => {
        const r = /^reference '(\$.*)' is ambiguous: /.exec(m);
        return r ? { reference: r[1] } : null;
    },
    // component-type-invalid
    "doenet-e0002": (m) => {
        const r = /^unsupported tag <(.*)>$/.exec(m);
        return r ? { componentType: r[1] } : null;
    },
};

let jsClasses: Map<string, any> | null = null;
/** The current core's class of component type `tag` (its tags are
 * matched without case). */
function javascriptClass(tag: string): any {
    jsClasses ??= new Map(
        Object.entries(allComponentClasses() as Record<string, any>).map(
            ([t, c]) => [t.toLowerCase(), c],
        ),
    );
    return jsClasses.get(tag.toLowerCase());
}

/** The component type of a DAST element, as the current core reads it: a
 * division's is its `type` (`convertNormalizedDast.ts`). */
function componentTypeOf(element: any): string | undefined {
    if (element?.type !== "element") return undefined;
    if (element.name === "division") {
        const type = element.attributes?.type?.children;
        if (Array.isArray(type) && type.length === 1 && type[0].type === "text")
            return type[0].value;
    }
    return element.name;
}

/** For an attribute the cells core does not support (`d`, about
 * `element`) that the current core's type does not have either: that
 * core's invalid-attribute error's blanks (`doenet-e0004`, from
 * `expandAllUnflattenedAttributes`), the same attribute and component. */
function invalidAttribute(
    d: CellsDiagnostic,
    element: any,
): Record<string, string> | null {
    if (d.code !== "cells-unsupported-attribute") return null;
    const attribute = /^attribute '([^']*)' is not supported on </.exec(
        d.message,
    )?.[1];
    const componentType = componentTypeOf(element);
    if (attribute === undefined || componentType === undefined) return null;
    const cls = javascriptClass(componentType);
    if (!cls || cls.acceptAnyAttribute || attribute.includes(":")) return null;
    const has = Object.keys(cls.createAttributesObject()).some(
        (a) => a.toLowerCase() === attribute.toLowerCase(),
    );
    return has ? null : { attribute, componentType };
}

/** The DAST's nodes, by the id the cells core's loader gives each
 * (`cells-core/src/dast/json.rs`): the root is 0, and every other node is
 * numbered after its contents, in the order the JSON lists them (a macro's
 * index expressions, an element's attributes' children, its children). */
function dastNodes(root: any): any[] {
    const out: any[] = [root];
    const field = (o: any, key: string, f: (v: any) => void) => {
        if (o && typeof o === "object" && o[key] !== undefined) f(o[key]);
    };
    const nodes = (list: any) => {
        if (Array.isArray(list)) for (const n of list) node(n);
    };
    const node = (n: any) => {
        for (const [key, v] of Object.entries(n)) {
            if (v === undefined) continue;
            if (key === "path" && Array.isArray(v)) {
                for (const part of v)
                    field(part, "index", (index) => {
                        if (Array.isArray(index))
                            for (const i of index) field(i, "value", nodes);
                    });
            } else if (key === "attributes" && v && typeof v === "object") {
                for (const attr of Object.values(v))
                    field(attr, "children", nodes);
            } else if (key === "children") {
                nodes(v);
            } else if (key === "input" && n.type === "function") {
                if (Array.isArray(v)) for (const arg of v) nodes(arg);
            }
        }
        // A function macro, `$$f(a, b)`, is read as the `<evaluate>` it
        // stands for: a macro of its path, a comma between two arguments,
        // then the element, each at the function macro's position.
        if (n.type === "function") {
            const args = Array.isArray(n.input) ? n.input.length : 0;
            for (let k = 0; k < Math.max(args, 1); k++) out.push(n);
        }
        out.push(n);
    };
    field(root, "children", nodes);
    return out;
}

/** Whether DAST object `n` is `target` or holds it. */
function contains(n: any, target: any): boolean {
    if (n === target) return true;
    if (!n || typeof n !== "object") return false;
    return Object.values(n).some((v) => contains(v, target));
}

/** The name an element is given (`name="P"`), if one. */
function elementName(n: any): string | undefined {
    if (n?.type !== "element") return undefined;
    const name = n.attributes?.name?.children;
    return Array.isArray(name) && name.length === 1 && name[0].type === "text"
        ? name[0].value
        : undefined;
}

/** The names the elements under `n` are given, `n`'s own included. */
function namesUnder(n: any, out = new Set<string>()): Set<string> {
    if (!n || typeof n !== "object") return out;
    if (Array.isArray(n)) {
        for (const c of n) namesUnder(c, out);
        return out;
    }
    if (n.type === "element") {
        const name = elementName(n);
        if (name !== undefined) out.add(name);
        namesUnder(n.children, out);
    }
    return out;
}

/** The cells core's diagnostics for one load, read as the current core's:
 * see the module comment. `dast` is the normalized DAST the core loaded,
 * with its positions, and `source` its text; `errorNodeOf` gives the DAST
 * node of the component a name resolves to when the core built that one
 * as an error, else null. */
export class CellsDiagnostics {
    _nodes: any[] | null = null;

    constructor(
        readonly core: any,
        readonly dast: any,
        readonly source: string,
        readonly gap: (message: string) => Error,
        readonly errorNodeOf: (name: string) => number | null,
    ) {}

    _list(): CellsDiagnostic[] {
        return JSON.parse(this.core.diagnostics_json());
    }

    _node(id: number | undefined): any {
        if (id === undefined) return undefined;
        this._nodes ??= dastNodes(this.dast);
        return this._nodes[id];
    }

    _gap(d: CellsDiagnostic, what = "diagnostic"): Error {
        return this.gap(`${what} \`${d.code}\`: ${d.message}`);
    }

    /** The gap a diagnostic at DAST node `node`, or at a reference in its
     * attributes (`extend="$g[$n]"`), reports, if one: what the cells core
     * does not support of that element. */
    gapAt(node: number): Error | null {
        const element = this._node(node);
        if (!element) return null;
        const inAttributes = (n: any) =>
            Object.values(element.attributes ?? {}).some((a: any) =>
                contains(a, n),
            );
        const d = this._list().find(
            (d) =>
                this._isGap(d) &&
                (d.node === node ||
                    (d.node !== undefined && inAttributes(this._node(d.node)))),
        );
        return d ? this._gap(d) : null;
    }

    /** Whether `d` says the cells core does not support what the document
     * uses. */
    _isGap(d: CellsDiagnostic): boolean {
        if (d.code === "cells-unsupported-attribute")
            return invalidAttribute(d, this._node(d.node)) === null;
        if (GAP_CODES.has(d.code)) return true;
        if (d.code !== "doenet-e0002") return false;
        const tag = ARGS_FROM_MESSAGE[d.code](d.message)?.componentType;
        return tag !== undefined && javascriptClass(tag) !== undefined;
    }

    /** Diagnostic `d` as the current core's record of it. */
    _record(d: CellsDiagnostic): DiagnosticRecord {
        const invalid = invalidAttribute(d, this._node(d.node));
        if (invalid) d = { ...d, code: "doenet-e0004", args: invalid };
        const args =
            d.args && Object.keys(d.args).length > 0
                ? d.args
                : (ARGS_FROM_MESSAGE[d.code]?.(d.message) ?? undefined);
        const message =
            args && d.code.startsWith("doenet-")
                ? formatEnglishDiagnostic(d.code as any, args)
                : d.message;
        const record: any = { type: d.kind, message };
        // What the parser reported with no code the current core
        // reports with none (`diagnosticCodeFrom`).
        if (d.code !== PARSE_ERROR_UNCODED) record.code = d.code;
        if (d.level !== undefined) record.level = d.level;
        if (args) record.args = args;
        let position = this._node(d.node)?.position;
        // The current core points an accessibility finding at its
        // element's opening tag only (`Core.addDiagnostic`).
        if (d.kind === "accessibility")
            position = narrowPositionToOpeningTag(position, this.source);
        if (position) record.position = position;
        return record as DiagnosticRecord;
    }

    /** The record of the error the element at DAST node `node` was built
     * as (an `_error`), when that error is one the current core makes too
     * (not a gap of the cells core's); null otherwise. */
    errorRecord(node: number): DiagnosticRecord | null {
        const d = this._list().find(
            (d) => d.kind === "error" && d.node === node,
        );
        if (!d || this._isGap(d)) return null;
        return this._record(d);
    }

    /** `core.core.diagnostics`. */
    records(): DiagnosticRecord[] {
        const list = this._list();
        for (const d of list) if (this._isGap(d)) throw this._gap(d);
        const records = list.map((d) => this._record(d));
        // In document order, as the current core mostly finds them; the
        // cells core lists them by node, which numbers an element after
        // its contents.
        const at = (r: DiagnosticRecord) =>
            r.position?.start.offset ?? Number.POSITIVE_INFINITY;
        return records
            .map((r, i) => [r, i] as const)
            .sort((a, b) => at(a[0]) - at(b[0]) || a[1] - b[1])
            .map(([r]) => r);
    }

    /** Whether the `_error` at DAST node `node` is what the current core
     * makes of the parser's error nodes too (ADR 0096): one of them, of
     * severity error, or an element holding one that the core boxed for
     * it, with no error of its own. Such an `_error` is no gap. */
    fromParser(node: number): boolean {
        const n = this._node(node);
        if (n?.type === "error") return true;
        if (n?.type !== "element") return false;
        if (this._list().some((d) => d.kind === "error" && d.node === node))
            return false;
        const holds = (x: any): boolean => {
            if (!x || typeof x !== "object") return false;
            if (Array.isArray(x)) return x.some(holds);
            if (x.type === "error")
                return (x.error_type ?? "error") === "error";
            return (
                holds(x.children) ||
                (x.attributes ? holds(Object.values(x.attributes)) : false)
            );
        };
        return holds(n.children) || holds(Object.values(n.attributes ?? {}));
    }

    /** The error the cells core built the element at DAST node `node` as
     * (an `_error` component), as a gap; null if it reports none. */
    errorGap(node: number, seen = new Set<number>()): Error | null {
        const d = this._list().find(
            (d) => d.kind === "error" && d.node === node,
        );
        if (!d) return null;
        seen.add(node);
        // An element whose referent (the `$name` its message gives) the
        // core built as an error: the gap is the referent's.
        if (
            d.code === "cells-boxed-referent" ||
            d.message.includes("<_error>")
        ) {
            const name = /['"]\$([^'"]*)['"]/.exec(d.message)?.[1];
            const referent =
                name === undefined ? null : this._errorNodeOfPrefix(name);
            if (referent !== null && !seen.has(referent)) {
                const gap = this.errorGap(referent, seen);
                if (gap) return gap;
            }
        }
        return this._gap(d, "built as an error, diagnostic");
    }

    /** The DAST node of the component built as an error that `name`, or
     * the longest path it starts with, names: `tol` of `tol.value`, whose
     * last part names a prop of it, not a component. */
    _errorNodeOfPrefix(name: string): number | null {
        const parts = name.split(".");
        for (let k = parts.length; k > 0; k--) {
            const node = this.errorNodeOf(parts.slice(0, k).join("."));
            if (node !== null) return node;
        }
        // A path no name resolves to as written (`r.A` of a repeat's `A`,
        // which only `r[1].A` names): the element built as an error that
        // is named as one of its parts, the last first.
        const errors = this._list()
            .filter((d) => d.kind === "error" && d.node !== undefined)
            .map((d) => d.node as number);
        for (const part of [...parts].reverse()) {
            const node = errors.find(
                (n) => elementName(this._node(n)) === part,
            );
            if (node !== undefined) return node;
        }
        return null;
    }

    /** The first name of each reference at DAST node `node` or among its
     * children, and of each reference inside their indices (`t` of
     * `$t.categories`, `l` and `t` of `$l[$t[1]]`). */
    referenceNames(node: number): string[] {
        const n = this._node(node);
        if (!n) return [];
        const out: string[] = [];
        const macro = (m: any) => {
            if (m?.type !== "macro" || !Array.isArray(m.path)) return;
            if (typeof m.path[0]?.name === "string") out.push(m.path[0].name);
            for (const part of m.path)
                for (const index of part?.index ?? [])
                    for (const v of index?.value ?? []) macro(v);
        };
        for (const m of [n, ...(Array.isArray(n.children) ? n.children : [])])
            macro(m);
        return out;
    }

    /** The gap behind a name that resolves to nothing: the error of an
     * element built as one (`errorNodes`, their DAST nodes) that the name
     * is given inside; null if there is none. */
    unresolvedNameGap(name: string, errorNodes: number[]): Error | null {
        const last = /([\w-]+)(\[[^\]]*\])*$/.exec(name)?.[1];
        if (last === undefined) return null;
        for (const n of errorNodes) {
            const element = this._node(n);
            if (element && namesUnder(element).has(last)) {
                const gap = this.errorGap(n);
                if (gap) return gap;
            }
        }
        return null;
    }
}
