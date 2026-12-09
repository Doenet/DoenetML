import { useLayoutEffect, useMemo } from "react";
import { useStore, useStoreSnapshot } from "../hooks";
import type { Child } from "../components";
import { NumberView, PointText } from "./Number";
import { NumberInput } from "./NumberInput";
import { MathInput } from "./MathInput";
import { TextInput } from "./TextInput";
import { Slider } from "./Slider";
import { BooleanInput } from "./BooleanInput";
import { BooleanView } from "./Boolean";
import { AnswerView } from "./Answer";
import { MathView } from "./Math";
import { CaseView, ChoiceView, SectionView, TextView } from "./Choice";
import { ChoiceInputView, HintView } from "./Hint";
import { JsxGraph } from "./jsxgraph/Board";
import {
    JxCircle,
    JxLine,
    JxPoint,
    JxPolygon,
    JxPolyline,
} from "./jsxgraph/elements";
import {
    Aside,
    Cell,
    DisplayMath,
    InlineMath,
    List,
    ListItem,
    NumberText,
    Ref,
    Row,
    SideBySide,
    Stack,
    Table,
    Title,
    TriggerSet,
    TupleView,
} from "./Text";

/** A component, with the boxes of the errors placed at it (DIAG-8): before
 * it, in its place, or after it. */
export function Component({ idx, inGraph }: { idx: number; inGraph: boolean }) {
    const store = useStore();
    const boxes = inGraph ? undefined : store.errorBoxes.get(idx);
    if (!boxes) return <ComponentBody idx={idx} inGraph={inGraph} />;
    const show = (ds: { message: string }[], where: string) =>
        ds.map((d, i) => (
            <span
                key={`${where}${i}`}
                className="error-box"
                data-comp={idx}
                role="alert"
            >
                {d.message}
            </span>
        ));
    return (
        <>
            {show(boxes.before, "b")}
            {boxes.instead.length > 0 ? (
                show(boxes.instead, "i")
            ) : (
                <ComponentBody idx={idx} inGraph={inGraph} />
            )}
            {show(boxes.after, "a")}
        </>
    );
}

function ComponentBody({ idx, inGraph }: { idx: number; inGraph: boolean }) {
    const store = useStore();
    switch (store.comps.componentType(idx)) {
        case "document":
            return (
                <div className="doc">
                    <Children idx={idx} inGraph={false} />
                </div>
            );
        case "graph":
            return <JsxGraph idx={idx} />;
        case "point":
            return inGraph ? <JxPoint idx={idx} /> : <PointText idx={idx} />;
        case "number":
        case "clampNumber":
            return store.comps.attr(idx, "displayDecimals") !== null ? (
                <NumberText idx={idx} />
            ) : (
                <NumberView idx={idx} />
            );
        case "tuple":
            return <TupleView idx={idx} />;
        case "polyline":
            return inGraph ? <JxPolyline idx={idx} /> : null;
        case "title":
            return <Title idx={idx} />;
        case "ref":
            return <Ref idx={idx} />;
        case "ul":
            return <List idx={idx} />;
        case "li":
            return <ListItem idx={idx} />;
        case "m":
            return <InlineMath idx={idx} />;
        case "md":
            return <DisplayMath idx={idx} />;
        case "aside":
            return <Aside idx={idx} />;
        case "sideBySide":
            return <SideBySide idx={idx} />;
        case "stack":
            return <Stack idx={idx} />;
        case "tabular":
            return <Table idx={idx} spreadsheet={false} />;
        case "spreadsheet":
            return <Table idx={idx} spreadsheet={true} />;
        case "row":
            return <Row idx={idx} />;
        case "cell":
            return <Cell idx={idx} />;
        case "triggerSet":
            return inGraph ? null : <TriggerSet idx={idx} />;
        // Drawn by the graph itself (`GraphLegend`).
        case "legend":
            return null;
        case "numberInput":
            return <NumberInput idx={idx} />;
        case "slider":
            return <Slider idx={idx} />;
        case "booleanInput":
            return <BooleanInput idx={idx} />;
        case "boolean":
            return <BooleanView idx={idx} />;
        case "math":
            return <MathView idx={idx} />;
        case "mathInput":
            return <MathInput idx={idx} />;
        case "textInput":
            return <TextInput idx={idx} />;
        case "answer":
            return <AnswerView idx={idx} />;
        // An answer's awards, whens and submitted responses have no view.
        case "award":
        case "when":
        case "response":
        case "functionIterates":
        case "updateValue":
            return null;
        case "line":
            return inGraph ? <JxLine idx={idx} segment={false} /> : null;
        case "lineSegment":
            return inGraph ? <JxLine idx={idx} segment={true} /> : null;
        case "circle":
            return inGraph ? <JxCircle idx={idx} /> : null;
        case "polygon":
        case "triangle":
            return inGraph ? <JxPolygon idx={idx} /> : null;
        // A point list's children are points aliasing a shape's own points.
        case "pointList":
        case "group":
        case "label":
        case "stickyGroup":
            return <Children idx={idx} inGraph={inGraph} />;
        case "p":
            return inGraph ? (
                <Children idx={idx} inGraph={inGraph} />
            ) : (
                // A div: a paragraph's children may render as blocks.
                <div className="p">
                    <Children idx={idx} inGraph={inGraph} />
                </div>
            );
        case "text":
            return <TextView idx={idx} />;
        case "conditionalContent":
        case "select":
            return <ChoiceView idx={idx} inGraph={inGraph} />;
        case "case":
            return <CaseView idx={idx} inGraph={inGraph} />;
        case "section":
            return <SectionView idx={idx} inGraph={inGraph} />;
        case "hint":
            return <HintView idx={idx} />;
        case "choiceInput":
            return <ChoiceInputView idx={idx} />;
        // Rendered by its choiceInput, beside its radio button.
        case "choice":
            return null;
        // A load-time pick has no view; its value shows where it is used.
        case "selectFromSequence":
            return null;
        case "setup":
            return null;
        case "evaluate":
            return <NumberView idx={idx} />;
        // A repeat's children are every iteration's expanded template; a
        // collect's are copies of what it gathered. Both render inline.
        case "repeatForSequence":
        case "repeat":
        case "collect":
            return <Children idx={idx} inGraph={inGraph} />;
        case "sequenceValue":
            return <NumberView idx={idx} />;
        case "_error":
            return <ErrorBox idx={idx} inGraph={inGraph} />;
        default:
            return null;
    }
}

/** The box an element that could not be built stands as (ADR 0013; other
 * errors' boxes are placed by `Component`, DIAG-8): the
 * message of the error diagnostic about its DAST node. A box made for a
 * parser error keeps its children and shows them after it; one with no
 * error of its own shows no message, as the error node among its children
 * shows the parser's (ADR 0096). */
function ErrorBox({ idx, inGraph }: { idx: number; inGraph: boolean }) {
    const store = useStore();
    const node = store.comps.node(idx);
    const d = store.diagnostics.find(
        (d) => d.kind === "error" && d.node === node,
    );
    const kept = store.comps.children(idx).length > 0;
    const message =
        d || !kept ? (
            <span className="error-box" data-comp={idx} role="alert">
                {d ? d.message : "error"}
            </span>
        ) : null;
    if (!kept) return message;
    return (
        <>
            {message}
            <Children idx={idx} inGraph={inGraph} />
        </>
    );
}

/** React clones every child fiber of a parent on the update path, so a flat
 * list of N siblings costs O(N) per tick. Chunking children into a shallow
 * tree makes the update path O(CHUNK * log N) instead. */
const CHUNK = 32;

export function Children({ idx, inGraph }: { idx: number; inGraph: boolean }) {
    const store = useStore();
    // The table is replaced by a rebuild; `structureVersion` re-reads it.
    const items = useMemo(
        () => store.comps.children(idx),
        [store, store.comps, idx],
    );
    return (
        <ChildRange
            items={items}
            from={0}
            to={items.length}
            inGraph={inGraph}
        />
    );
}

/** A list of children taken from a component's (some left out). */
export function ChildItems({
    items,
    inGraph,
}: {
    items: Child[];
    inGraph: boolean;
}) {
    return (
        <ChildRange
            items={items}
            from={0}
            to={items.length}
            inGraph={inGraph}
        />
    );
}

/** Children are keyed by stable component identity (DAST node and scope),
 * not by index, so after a rebuild React updates surviving components in
 * place and mounts only the iterations that appeared. */
function ChildRange({
    items,
    from,
    to,
    inGraph,
}: {
    items: Child[];
    from: number;
    to: number;
    inGraph: boolean;
}) {
    const store = useStore();
    const n = to - from;
    if (n <= CHUNK) {
        return (
            <>
                {items
                    .slice(from, to)
                    .map((ch, i) =>
                        "c" in ch ? (
                            <Component
                                key={store.comps.key(ch.c, from + i)}
                                idx={ch.c}
                                inGraph={inGraph}
                            />
                        ) : (
                            <span key={from + i}>{ch.t}</span>
                        ),
                    )}
            </>
        );
    }
    // Split into CHUNK ranges of roughly equal size.
    const step = Math.ceil(n / CHUNK);
    const parts = [];
    for (let s = from; s < to; s += step) {
        parts.push(
            <ChildRange
                key={s}
                items={items}
                from={s}
                to={Math.min(to, s + step)}
                inGraph={inGraph}
            />,
        );
    }
    return <>{parts}</>;
}

/** Reports React commits back to the store for commit-latency samples. */
export function CommitReporter() {
    const store = useStore();
    const version = useStoreSnapshot(
        (fn) => store.subscribeAny(fn),
        () => store.version,
    );
    useLayoutEffect(() => {
        store.markCommit();
    }, [store, version]);
    return null;
}
