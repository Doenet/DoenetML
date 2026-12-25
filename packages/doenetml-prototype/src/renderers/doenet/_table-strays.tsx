import React from "react";
import { shallowEqual } from "react-redux";
import type { FlatDastElementContent } from "@doenet/doenetml-worker";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast/slice";

/**
 * A table part's children with what it doesn't hold given a place of its
 * own, so the markup stays a table's: text, a value or an error box
 * written in a `<row>` among its cells (warning w0107) is drawn in a cell
 * of its own, and so is one written in a `<tabular>` among its rows, in a
 * row of its own. A `<div>`, a `<span>` or text directly in a `<tr>` or a
 * `<tbody>` is no table: a browser moves it out of the table, and React
 * warns. Each run of such children shares one place; text that is only
 * white space between them is dropped, as a table drops it.
 *
 * `children` are the part's children drawn (`passthroughChildren`), one per
 * entry of `node.children`; `holds` is the tag it holds (`cell`, `row`);
 * `place` draws a run of the rest, each with its tag (null for text or an
 * error).
 */
/**
 * The table element a table part's content is drawn in: `"tbody"` in a
 * tabular's body, `"tr"` in a row, none elsewhere (a cell's content, the
 * page). A `<row>` drawn where it isn't in a body, or a `<cell>` where it
 * isn't in a row (warning w0107: one written alone, extended alone, or
 * left in a `<table>` with no tabular), is drawn in the table elements it
 * lacks (`InTable`), so the markup stays a table's.
 */
export const TablePlace = React.createContext<"tbody" | "tr" | null>(null);

// Its vertical alignment inherited too, past a body's own (`middle`), as
// a bare cell inherits it from where it is drawn.
const BOXLESS: React.CSSProperties = {
    display: "contents",
    verticalAlign: "inherit",
};

/** `part` (a `<tr>` or a cell's `<td>`) as it is where its place, `needs`,
 * is the one it is drawn in, else in a table of its own. */
export function InTable({
    needs,
    children: part,
}: {
    needs: "tbody" | "tr";
    children: React.ReactNode;
}) {
    const place = React.useContext(TablePlace);
    if (place === needs) return <>{part}</>;
    // Boxless (`display: contents`), so the part is laid out as a browser
    // lays out a bare `<tr>` or `<td>`, as DoenetViewer draws one (in an
    // anonymous table of its own); only the markup is a table's.
    const row = needs === "tr" ? <tr style={BOXLESS}>{part}</tr> : part;
    return (
        // A tabular's table, so tabular.css's rules for an author's own
        // HTML table (its cells top-aligned) leave it alone.
        <table data-tabular="" style={BOXLESS}>
            <tbody style={BOXLESS}>{row}</tbody>
        </table>
    );
}

/** `content` drawn in `place`: what a table part gives its children. */
export function DrawnIn({
    place,
    children,
}: {
    place: "tbody" | "tr" | null;
    children: React.ReactNode;
}) {
    return <TablePlace.Provider value={place}>{children}</TablePlace.Provider>;
}

/** A child a table part doesn't hold: drawn, and its tag. */
export type Stray = { drawn: React.ReactNode; name: string | null };

export function useTableChildren(
    nodeChildren: FlatDastElementContent[],
    children: React.ReactNode,
    holds: string,
    place: (key: string, strays: Stray[]) => React.ReactNode,
): React.ReactNode {
    const names = useAppSelector(
        (state) =>
            nodeChildren.map((child) => {
                if (typeof child === "string") return null;
                const element = elementsArraySelector(state)[child.id] as
                    { type?: string; name?: string } | undefined;
                return element?.type === "element" ? element.name : null;
            }),
        shallowEqual,
    );
    const drawn = React.Children.toArray(children);
    if (
        drawn.length !== nodeChildren.length ||
        names.every((name) => name === holds)
    ) {
        return children;
    }
    const out: React.ReactNode[] = [];
    let strays: Stray[] = [];
    const flush = () => {
        if (strays.length > 0) {
            out.push(place(`stray-${out.length}`, strays));
            strays = [];
        }
    };
    nodeChildren.forEach((child, i) => {
        if (names[i] === holds) {
            flush();
            out.push(drawn[i]);
        } else if (typeof child !== "string" || child.trim() !== "") {
            strays.push({ drawn: drawn[i], name: names[i] ?? null });
        }
    });
    flush();
    return out;
}

/** `strays` as a row's content: a cell as it is, each run of the rest in a
 * cell of its own. */
export function inCells(strays: Stray[]): React.ReactNode[] {
    const out: React.ReactNode[] = [];
    let run: React.ReactNode[] = [];
    const flush = () => {
        if (run.length > 0) {
            out.push(
                <td key={`run-${out.length}`}>
                    <DrawnIn place={null}>{run}</DrawnIn>
                </td>,
            );
            run = [];
        }
    };
    for (const { drawn, name } of strays) {
        if (name === "cell") {
            flush();
            out.push(drawn);
        } else {
            run.push(drawn);
        }
    }
    flush();
    return out;
}
