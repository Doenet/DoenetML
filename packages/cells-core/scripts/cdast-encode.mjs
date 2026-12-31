// Encode a normalized DAST (from @doenet/parser) into the compact binary
// wire format read by cells-core (`Dast::from_binary`). Little-endian.
//
//   "CDST" u32 version=2
//   u32 nStrings, stringBytesLen, nNodes, nAttrs, nChildren, nPath, nIndex
//   u32[nStrings+1] string offsets; u8[stringBytesLen] UTF-8 (padded to 4)
//   u8[nNodes] kind (0 element, 1 text, 2 macro, 3 other) (padded to 4)
//   u32[nNodes] str, attrStart, attrCount, childStart, childCount
//   u32[nAttrs] name, childStart, childCount
//   u32[nChildren] child node ids; u32[nPath] path part string ids
//   u32[nPath] indexStart, indexCount (per path part, into the index arrays)
//   u32[nIndex] childStart, childCount (per [index] expression, into children)
//
//   optional: u32 nDocs; u32[nDocs] node, sourceDoc (the elements another
//   document gave, NAMES-1.6; written only when there are some)
//   optional, after nDocs (then written even when 0): u32 nContents;
//   u32[nContents] node, string (the source an element's content was
//   written as, `contentSource`)
//
// Node 0 is a synthetic root element whose children are the top-level nodes.
// Macros use attrStart/attrCount to index the path array. Version 2 added
// the per-part index expressions (`$r[3].p`, `$r[$i-2]`).
//
// Each node is numbered after its contents (the root first) and strings are
// interned in document order (an element's name, then each attribute's name
// and children, then its children), exactly as `Dast::from_json` does, so
// the two encoders produce identical bytes for one source
// (`crates/cells-core/tests/wire.rs`). Node ids feed `<select>`'s choice, so
// the numbering is part of a document's behaviour.

const LITTLE_ENDIAN = new Uint8Array(new Uint32Array([1]).buffer)[0] === 1;

/** The length of `s` in UTF-8, as `TextEncoder` writes it (a lone surrogate
 * as U+FFFD, three bytes). */
function utf8Length(s) {
    let len = 0;
    for (let i = 0; i < s.length; i++) {
        const c = s.charCodeAt(i);
        if (c < 0x80) len += 1;
        else if (c < 0x800) len += 2;
        else if (c >= 0xd800 && c <= 0xdbff && i + 1 < s.length) {
            const d = s.charCodeAt(i + 1);
            if (d >= 0xdc00 && d <= 0xdfff) {
                len += 4;
                i++;
            } else len += 3;
        } else len += 3;
    }
    return len;
}

/** A column of the wire format: a typed array that grows as it is
 * pushed to, so a document of 10,000 elements makes a few dozen arrays
 * rather than one per value (#3026). */
class Column {
    constructor(Type = Uint32Array) {
        this.a = new Type(256);
        this.length = 0;
    }
    push(v) {
        if (this.length === this.a.length) {
            const grown = new this.a.constructor(this.a.length * 2);
            grown.set(this.a);
            this.a = grown;
        }
        this.a[this.length++] = v;
    }
    /** The values pushed. */
    view() {
        return this.a.subarray(0, this.length);
    }
}

/** The tags whose content is DoenetML to show or edit, not to
 * make (the flags `source_content` and `shows_source`). */
const SOURCE_TAGS = new Set(["codeEditor", "displayDoenetML"]);

/**
 * The DoenetML the content of element `n` was written as, from its first
 * child's start to its last one's end, as the JavaScript core reads it
 * (`childrenPosition`); undefined for an element that isn't one of
 * `SOURCE_TAGS`, has no child or whose source isn't at hand.
 * `Dast::from_json` reads the same.
 */
function contentSource(n, sources) {
    if (!SOURCE_TAGS.has(n.name)) return undefined;
    const placed = (n.children ?? []).filter(
        (c) =>
            typeof c.position?.start?.offset === "number" &&
            typeof c.position?.end?.offset === "number",
    );
    const doc = n.source_doc ?? 0;
    const source = sources?.[doc];
    if (
        placed.length === 0 ||
        typeof source !== "string" ||
        placed.some((c) => (c.source_doc ?? 0) !== doc)
    ) {
        return undefined;
    }
    return source.slice(
        placed[0].position.start.offset,
        placed[placed.length - 1].position.end.offset,
    );
}

/** Thrown by a walk under `refuseParserErrors` at the first error node. */
const PARSER_ERROR = Symbol("parser error");

/**
 * The binary wire format of `dast`. The format carries no parser error
 * node's message (`Dast`'s `parse_errors`, ADR 0096), so a DAST holding one
 * loads with less from it than from JSON: under `refuseParserErrors` the
 * walk stops at the first such node and returns `null`, for the caller to
 * send JSON instead. So it does at a function macro written with no
 * parentheses (`$$s`), an error the format doesn't carry either.
 */
export function encodeDast(dast, { refuseParserErrors = false } = {}) {
    try {
        return encode(dast, refuseParserErrors);
    } catch (e) {
        if (e === PARSER_ERROR) return null;
        throw e;
    }
}

function encode(dast, refuseParserErrors) {
    const strings = [];
    const intern = new Map();
    const str = (s) => {
        let id = intern.get(s);
        if (id === undefined) {
            id = strings.length;
            strings.push(s);
            intern.set(s, id);
        }
        return id;
    };
    const kind = new Column(Uint8Array),
        nstr = new Column(),
        aStart = new Column(),
        aCount = new Column(),
        cStart = new Column(),
        cCount = new Column();
    const attrName = new Column(),
        attrCStart = new Column(),
        attrCCount = new Column();
    const children = new Column(),
        path = new Column(),
        pathIStart = new Column(),
        pathICount = new Column(),
        idxCStart = new Column(),
        idxCCount = new Column();

    const stack = [];
    /** (element, source document) pairs, in element order. */
    const sourceDocs = [];
    /** (element, its content's source) pairs, in element order. */
    const contents = [];
    function pushNode(k, s) {
        kind.push(k);
        nstr.push(s);
        aStart.push(0);
        aCount.push(0);
        cStart.push(0);
        cCount.push(0);
        return kind.length - 1;
    }
    function setChildren(id, kids) {
        cStart.a[id] = children.length;
        cCount.a[id] = kids.length;
        for (const k of kids) children.push(k);
    }
    /** An element of the tag `name`, after its attributes' children and
     * its children. */
    function writeElement(name, attrs, kids) {
        const id = pushNode(0, name);
        aStart.a[id] = attrName.length;
        aCount.a[id] = attrs.length;
        for (const [name, attrKids] of attrs) {
            attrName.push(name);
            attrCStart.push(children.length);
            attrCCount.push(attrKids.length);
            for (const k of attrKids) children.push(k);
        }
        setChildren(id, kids);
        return id;
    }
    /** A macro's or function macro's path parts: each name, then its
     * `[index]` expressions' nodes. */
    function pathParts(n) {
        return n.path.map((p) => ({
            name: str(p.name),
            indices: (p.index ?? []).map((ix) => (ix.value ?? []).map(node)),
        }));
    }
    /** A macro of `parts`, after their index nodes. */
    function writeMacro(parts) {
        const id = pushNode(2, 0);
        aStart.a[id] = path.length;
        aCount.a[id] = parts.length;
        for (const p of parts) {
            path.push(p.name);
            pathIStart.push(idxCStart.length);
            pathICount.push(p.indices.length);
            for (const nodes of p.indices) {
                idxCStart.push(children.length);
                idxCCount.push(nodes.length);
                for (const k of nodes) children.push(k);
            }
        }
        return id;
    }
    function node(n) {
        switch (n.type) {
            case "element": {
                // The element's name, then each attribute's name and children, then
                // its children, and the element itself last (its id after theirs);
                // the attribute ranges are recorded after the recursion so each
                // element's attributes stay contiguous.
                // The ids pass through `stack`, not an array per element
                // (#3026): each attribute's name and child count, then its
                // children's ids, then the element's children's ids. A
                // nested element pushes above them and leaves the stack as
                // it found it.
                const name = str(n.name ?? "");
                const base = stack.length;
                let nAttrs = 0;
                const attributes = n.attributes;
                if (attributes) {
                    for (const key in attributes) {
                        const header = stack.length;
                        stack.push(str(key), 0);
                        const attrKids = attributes[key].children;
                        if (attrKids) {
                            for (let i = 0; i < attrKids.length; i++) {
                                stack.push(node(attrKids[i]));
                            }
                        }
                        stack[header + 1] = stack.length - header - 2;
                        nAttrs++;
                    }
                }
                const kidsStart = stack.length;
                const kids = n.children;
                if (kids) {
                    for (let i = 0; i < kids.length; i++) {
                        stack.push(node(kids[i]));
                    }
                }
                const id = pushNode(0, name);
                aStart.a[id] = attrName.length;
                aCount.a[id] = nAttrs;
                let p = base;
                for (let k = 0; k < nAttrs; k++) {
                    const count = stack[p + 1];
                    attrName.push(stack[p]);
                    attrCStart.push(children.length);
                    attrCCount.push(count);
                    for (let j = 0; j < count; j++) {
                        children.push(stack[p + 2 + j]);
                    }
                    p += 2 + count;
                }
                cStart.a[id] = children.length;
                cCount.a[id] = stack.length - kidsStart;
                for (let j = kidsStart; j < stack.length; j++) {
                    children.push(stack[j]);
                }
                stack.length = base;
                // Content an external reference loaded (NAMES-1.6).
                if (typeof n.source_doc === "number" && n.source_doc > 0) {
                    sourceDocs.push(id, n.source_doc);
                }
                const content = contentSource(n, dast.sources);
                if (content !== undefined) contents.push(id, content);
                return id;
            }
            case "text":
                return pushNode(1, str(n.value ?? ""));
            case "macro": {
                // Index value nodes first, the macro itself last.
                const id = writeMacro(pathParts(n));
                // A reference in content another document gave resolves
                // among that document's names (NAMES-1.6).
                if (typeof n.source_doc === "number" && n.source_doc > 0) {
                    sourceDocs.push(id, n.source_doc);
                }
                return id;
            }
            case "function": {
                // A function macro, `$$f(a, b)`, as the `<evaluate>` it
                // stands for, as `Dast::from_json` reads it (`json.rs`,
                // `function_macro`): the path's index nodes, the arguments'
                // nodes, then a macro of the path, a comma between two
                // arguments, and the element, `<evaluate function="$f"
                // input="a, b"/>`.
                // One written with no parentheses (`$$s`) evaluates
                // nothing, an error the binary format doesn't carry
                // (`Dast::is_bare_call`, #5118): JSON is sent instead.
                if (refuseParserErrors && n.input == null) {
                    throw PARSER_ERROR;
                }
                const parts = pathParts(n);
                const args = (n.input ?? []).map((arg) => arg.map(node));
                const m = writeMacro(parts);
                // In content another document gave, the macro and the
                // element are that document's, as a `$x` is (NAMES-1.6).
                const doc =
                    typeof n.source_doc === "number" && n.source_doc > 0
                        ? n.source_doc
                        : 0;
                if (doc > 0) sourceDocs.push(m, doc);
                const input = [];
                args.forEach((arg, k) => {
                    if (k > 0) input.push(pushNode(1, str(",")));
                    input.push(...arg);
                });
                const name = str("evaluate");
                const attrs = [[str("function"), [m]]];
                if (args.length > 0) attrs.push([str("input"), input]);
                const e = writeElement(name, attrs, []);
                if (doc > 0) sourceDocs.push(e, doc);
                return e;
            }
            default: {
                if (refuseParserErrors && n.type === "error") {
                    throw PARSER_ERROR;
                }
                // Other nodes carry no string, but `Dast::from_json` interns any
                // `name` or `value` it meets, so the tables stay identical.
                if (typeof n.name === "string") str(n.name);
                if (typeof n.value === "string") str(n.value);
                return pushNode(3, 0);
            }
        }
    }
    const root = pushNode(0, str(""));
    setChildren(root, (dast.children ?? []).map(node));
    // Interned after every other string, as `Dast::from_json` does.
    for (let i = 1; i < contents.length; i += 2) contents[i] = str(contents[i]);

    // The strings' UTF-8 lengths, then the strings themselves encoded in
    // one call into their place in the buffer: a `TextEncoder.encode` per
    // string cost more than everything else at 10,000 elements (#3026).
    const offsets = new Uint32Array(strings.length + 1);
    let total = 0;
    for (let i = 0; i < strings.length; i++) {
        offsets[i] = total;
        total += utf8Length(strings[i]);
    }
    offsets[strings.length] = total;
    const pad4 = (n) => (n + 3) & ~3;
    const n = kind.length;
    const size =
        8 +
        7 * 4 +
        offsets.byteLength +
        pad4(total) +
        pad4(n) +
        n * 4 * 5 +
        attrName.length * 4 * 3 +
        children.length * 4 +
        path.length * 4 * 3 +
        idxCStart.length * 4 * 2 +
        (sourceDocs.length || contents.length ? 4 + sourceDocs.length * 4 : 0) +
        (contents.length ? 4 + contents.length * 4 : 0);
    const buf = new ArrayBuffer(size);
    const u8 = new Uint8Array(buf);
    // Every u32 run starts at a multiple of 4, so a `Uint32Array` over the
    // buffer writes it, in the host's byte order: little-endian, as the
    // wire format is, on every wasm host. A `DataView` writes it elsewhere.
    const u32 = new Uint32Array(buf, 0, size >> 2);
    const dv = new DataView(buf);
    const put = (arr, at) => {
        if (LITTLE_ENDIAN) {
            u32.set(arr, at >> 2);
        } else {
            for (let i = 0; i < arr.length; i++) {
                dv.setUint32(at + 4 * i, arr[i], true);
            }
        }
    };
    u8.set([0x43, 0x44, 0x53, 0x54], 0); // "CDST"
    put(
        [
            2,
            strings.length,
            total,
            n,
            attrName.length,
            children.length,
            path.length,
            idxCStart.length,
        ],
        4,
    );
    let pos = 36;
    put(offsets, pos);
    pos += offsets.byteLength;
    const written = new TextEncoder().encodeInto(
        strings.join(""),
        u8.subarray(pos, pos + total),
    ).written;
    if (written !== total) {
        throw Error("the strings did not encode to their measured length");
    }
    pos = pad4(pos + total);
    u8.set(kind.view(), pos);
    pos = pad4(pos + n);
    for (const arr of [
        nstr,
        aStart,
        aCount,
        cStart,
        cCount,
        attrName,
        attrCStart,
        attrCCount,
        children,
        path,
        pathIStart,
        pathICount,
        idxCStart,
        idxCCount,
    ]) {
        put(arr.view(), pos);
        pos += arr.length * 4;
    }
    // The elements another document gave, only when there are some.
    if (sourceDocs.length || contents.length) {
        put([sourceDocs.length / 2], pos);
        pos += 4;
        put(sourceDocs, pos);
        pos += sourceDocs.length * 4;
    }
    // The content some elements were written as, only when there is some.
    if (contents.length) {
        put([contents.length / 2], pos);
        pos += 4;
        put(contents, pos);
        pos += contents.length * 4;
    }
    return u8;
}
