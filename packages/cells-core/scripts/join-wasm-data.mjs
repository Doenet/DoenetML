/**
 * Joins a wasm module's data segments across short runs of zeros.
 *
 * wasm-opt's `-O` splits the constant data at each run of zeros longer than
 * a segment's header, since memory starts as zeros: 13 thousand segments in
 * the cells core's wasm. That is the smallest file, but not the smallest
 * download: a header in each few dozen bytes hides from brotli what repeats
 * across them. Written out, the short runs cost the raw file 150 kB and save
 * the download 25 kB. The memory a module starts with is the same.
 */

/** The longest run of zeros written out. All of them would save 5 kB more
 * with brotli, for 98 kB more of raw file, which the browser keeps. */
const MAX_ZEROS = 64;

const DATA = 11;
const DATA_COUNT = 12;
const I32_CONST = 0x41;
const END = 0x0b;

/** `wasm`, the bytes of a module, with its data segments joined. A module
 * whose data is not all placed at constant addresses, in order and without
 * overlap, is refused: it is not one this toolchain writes. */
export function joinWasmData(wasm) {
    let at = 8;
    const unsigned = () => {
        let value = 0;
        let scale = 1;
        let byte;
        do {
            byte = wasm[at++];
            value += (byte & 127) * scale;
            scale *= 128;
        } while (byte & 128);
        return value;
    };

    /** Each segment made: its address, its length and its pieces. */
    const joined = [];
    const readData = () => {
        for (let left = unsigned(); left > 0; left--) {
            if (unsigned() !== 0 || wasm[at++] !== I32_CONST) {
                throw Error("a data segment without a constant address");
            }
            const address = signed();
            if (address < 0 || wasm[at++] !== END) {
                throw Error("a data segment without a constant address");
            }
            const length = unsigned();
            const bytes = wasm.subarray(at, at + length);
            at += length;
            const last = joined.at(-1);
            const zeros = last ? address - (last.address + last.length) : 0;
            if (zeros < 0) throw Error("data segments out of order");
            if (last && zeros <= MAX_ZEROS) {
                last.pieces.push(Buffer.alloc(zeros), bytes);
                last.length += zeros + length;
            } else {
                joined.push({ address, length, pieces: [bytes] });
            }
        }
    };
    const signed = () => {
        let value = 0;
        let shift = 0;
        let byte;
        do {
            byte = wasm[at++];
            value |= (byte & 127) << shift;
            shift += 7;
        } while (byte & 128);
        return shift < 32 && byte & 64 ? value | (-1 << shift) : value;
    };

    const sections = [];
    while (at < wasm.length) {
        const id = wasm[at++];
        const length = unsigned();
        const end = at + length;
        sections.push({ id, content: wasm.subarray(at, end) });
        if (id === DATA) readData();
        at = end;
    }
    const out = [wasm.subarray(0, 8)];
    for (const { id, content } of sections) {
        const made =
            id === DATA
                ? dataSection(joined)
                : id === DATA_COUNT
                  ? leb(joined.length)
                  : content;
        out.push(Buffer.from([id]), leb(made.length), made);
    }
    return Buffer.concat(out);
}

function dataSection(segments) {
    const out = [leb(segments.length)];
    for (const { address, length, pieces } of segments) {
        out.push(
            Buffer.from([0, I32_CONST]),
            signedLeb(address),
            Buffer.from([END]),
            leb(length),
            ...pieces,
        );
    }
    return Buffer.concat(out);
}

function leb(value) {
    const out = [];
    do {
        const rest = Math.floor(value / 128);
        out.push((value % 128) | (rest > 0 ? 128 : 0));
        value = rest;
    } while (value > 0);
    return Buffer.from(out);
}

/** `value`, not negative, as a signed number: its last byte's sign bit
 * is clear. */
function signedLeb(value) {
    const out = [];
    while (value >= 64) {
        out.push((value % 128) | 128);
        value = Math.floor(value / 128);
    }
    out.push(value);
    return Buffer.from(out);
}
