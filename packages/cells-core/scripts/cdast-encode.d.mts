/** The binary wire format of a normalized DAST (`Dast::from_binary`). */
export function encodeDast(dast: unknown): Uint8Array;
/** As above; `null` under `refuseParserErrors` when `dast` holds a parser
 * error node, whose message the format does not carry. */
export function encodeDast(
    dast: unknown,
    options: { refuseParserErrors?: boolean },
): Uint8Array | null;
