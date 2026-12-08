import React, { useEffect, useRef, useState } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { Button } from "@doenet/ui-components";
import { useT } from "../../utils/i18n";
import { isLeaf, layoutTree } from "./utils/binaryTreeLayout";
import "./binaryTree.css";

const SLOT_WIDTH_PX = 48;
const LEVEL_HEIGHT_PX = 64;
const NODE_SIZE_PX = 40;
const PADDING_PX = 12;
const MIN_ZOOM = 0.3;
const MAX_ZOOM = 2.5;
const ZOOM_STEP = 1.25;

interface BinaryTreeSVs {
    [key: string]: any;
    hidden: boolean;
    disabled?: boolean;
    editable: boolean;
    values: string[];
    shortDescription: string;
}

function clampZoom(zoom: number) {
    return Math.min(Math.max(zoom, MIN_ZOOM), MAX_ZOOM);
}

export default React.memo(function BinaryTree(props: UseDoenetRendererProps) {
    const { id, SVs, actions, callAction } =
        useDoenetRenderer<BinaryTreeSVs>(props);
    const t = useT();

    // What the student is typing, by slot, until the worker has it.
    const [drafts, setDrafts] = useState<Record<number, string>>({});
    useEffect(() => setDrafts({}), [SVs.values]);
    const [message, setMessage] = useState("");
    const [zoom, setZoom] = useState(1);

    // Ctrl+scroll (and a trackpad pinch, which the browser reports the same
    // way) and a two-finger pinch zoom the tree instead of the page. These
    // listeners must be non-passive to stop the page from zooming.
    const viewportRef = useRef<HTMLDivElement>(null);
    useEffect(() => {
        const viewport = viewportRef.current;
        if (!viewport) {
            return;
        }
        let pinch: { distance: number; zoom: number } | null = null;
        let currentZoom = zoom;
        function touchDistance(e: TouchEvent) {
            const [a, b] = [e.touches[0], e.touches[1]];
            return Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY);
        }
        function onWheel(e: WheelEvent) {
            if (e.ctrlKey) {
                e.preventDefault();
                currentZoom = clampZoom(
                    currentZoom * Math.exp(-e.deltaY / 100),
                );
                setZoom(currentZoom);
            }
        }
        function onTouchStart(e: TouchEvent) {
            if (e.touches.length === 2) {
                pinch = { distance: touchDistance(e), zoom: currentZoom };
            }
        }
        function onTouchMove(e: TouchEvent) {
            if (pinch && e.touches.length === 2) {
                e.preventDefault();
                currentZoom = clampZoom(
                    (pinch.zoom * touchDistance(e)) / pinch.distance,
                );
                setZoom(currentZoom);
            }
        }
        function onTouchEnd() {
            pinch = null;
        }
        viewport.addEventListener("wheel", onWheel, { passive: false });
        viewport.addEventListener("touchstart", onTouchStart);
        viewport.addEventListener("touchmove", onTouchMove, { passive: false });
        viewport.addEventListener("touchend", onTouchEnd);
        return () => {
            viewport.removeEventListener("wheel", onWheel);
            viewport.removeEventListener("touchstart", onTouchStart);
            viewport.removeEventListener("touchmove", onTouchMove);
            viewport.removeEventListener("touchend", onTouchEnd);
        };
    }, [zoom]);

    if (SVs.hidden) {
        return null;
    }

    const values = SVs.values;
    const editable = SVs.editable && !SVs.disabled;
    const layout = layoutTree(values, editable);
    const width =
        Math.max(layout.numColumns, 1) * SLOT_WIDTH_PX + 2 * PADDING_PX;
    const height =
        Math.max(layout.numLevels - 1, 0) * LEVEL_HEIGHT_PX +
        NODE_SIZE_PX +
        2 * PADDING_PX;

    const centers: Record<number, { x: number; y: number }> = {};
    for (const { index, column, level } of layout.slots) {
        centers[index] = {
            x: PADDING_PX + (column + 0.5) * SLOT_WIDTH_PX,
            y: PADDING_PX + NODE_SIZE_PX / 2 + level * LEVEL_HEIGHT_PX,
        };
    }

    function nodeLabel(i: number) {
        if (i === 0) {
            return t("binary-tree-root", undefined, "Root");
        }
        const parent = values[(i - 1) >> 1];
        return i % 2 === 1
            ? t("binary-tree-left-child", { parent }, `Left child of ${parent}`)
            : t(
                  "binary-tree-right-child",
                  { parent },
                  `Right child of ${parent}`,
              );
    }

    function update(i: number, value: string) {
        const deleting = value === "" || value === "x" || value === "_";
        if (deleting && values[i] !== "" && !isLeaf(values, i)) {
            setDrafts({ ...drafts, [i]: values[i] });
            setMessage(
                t(
                    "binary-tree-has-children",
                    { value: values[i] },
                    `${values[i]} has children, so it can't be deleted. Delete its children first.`,
                ),
            );
            return;
        }
        setMessage(
            deleting && values[i] !== ""
                ? t(
                      "binary-tree-deleted",
                      { value: values[i] },
                      `Deleted ${values[i]}`,
                  )
                : "",
        );
        callAction({
            action: actions.updateNode,
            args: { index: i, value },
        });
    }

    function commit(i: number) {
        if (drafts[i] !== undefined && drafts[i] !== values[i]) {
            update(i, drafts[i]);
        }
    }

    function fitZoom() {
        const available = viewportRef.current?.clientWidth ?? width;
        setZoom(clampZoom(available / width));
    }

    const edges = layout.slots.map(({ index }) => {
        if (index === 0) {
            return null;
        }
        const from = centers[(index - 1) >> 1];
        const to = centers[index];
        return (
            <line
                key={index}
                x1={from.x}
                y1={from.y}
                x2={to.x}
                y2={to.y}
                className={
                    values[index] === ""
                        ? "binary-tree-edge binary-tree-edge-empty"
                        : "binary-tree-edge"
                }
            />
        );
    });

    const nodes = layout.slots.map(({ index: i }) => {
        const value = values[i];
        const style = {
            left: centers[i].x - NODE_SIZE_PX / 2,
            top: centers[i].y - NODE_SIZE_PX / 2,
            width: NODE_SIZE_PX,
            height: NODE_SIZE_PX,
        };
        const className =
            value === ""
                ? "binary-tree-node binary-tree-empty"
                : "binary-tree-node";
        if (!editable) {
            return (
                <span
                    key={i}
                    className={className}
                    style={style}
                    role="listitem"
                    aria-label={`${nodeLabel(i)}: ${value}`}
                >
                    {value}
                </span>
            );
        }
        return (
            <div key={i} className="binary-tree-slot" style={style}>
                <input
                    className={className}
                    value={drafts[i] ?? value}
                    placeholder="_"
                    aria-label={nodeLabel(i)}
                    onChange={(e) =>
                        setDrafts({
                            ...drafts,
                            [i]: e.target.value.replace(/\s/g, ""),
                        })
                    }
                    onBlur={() => commit(i)}
                    onKeyDown={(e) => {
                        if (e.key === "Enter") {
                            commit(i);
                        } else if (e.key === "Delete" && value !== "") {
                            e.preventDefault();
                            update(i, "");
                        }
                    }}
                />
                {value !== "" && isLeaf(values, i) ? (
                    <button
                        type="button"
                        className="binary-tree-delete"
                        aria-label={t(
                            "binary-tree-delete",
                            { value },
                            `Delete ${value}`,
                        )}
                        onClick={() => update(i, "")}
                    >
                        ×
                    </button>
                ) : null}
            </div>
        );
    });

    return (
        <div className="binary-tree-container" id={id}>
            <div className="binary-tree-viewport" ref={viewportRef}>
                <div
                    className="binary-tree-sizer"
                    style={{ width: width * zoom, height: height * zoom }}
                >
                    <div
                        className="binary-tree"
                        style={{ width, height, transform: `scale(${zoom})` }}
                        role={editable ? "group" : "list"}
                        aria-label={SVs.shortDescription || undefined}
                    >
                        <svg width={width} height={height} aria-hidden="true">
                            {edges}
                        </svg>
                        {nodes}
                    </div>
                </div>
            </div>
            <div className="binary-tree-controls">
                <Button
                    onClick={() => setZoom(clampZoom(zoom / ZOOM_STEP))}
                    disabled={zoom <= MIN_ZOOM}
                    value="−"
                    ariaLabel={t("binary-tree-zoom-out", undefined, "Zoom out")}
                />
                <Button
                    onClick={() => setZoom(clampZoom(zoom * ZOOM_STEP))}
                    disabled={zoom >= MAX_ZOOM}
                    value="+"
                    ariaLabel={t("binary-tree-zoom-in", undefined, "Zoom in")}
                />
                <Button
                    onClick={fitZoom}
                    value={t("binary-tree-zoom-fit", undefined, "Fit")}
                />
                <span className="binary-tree-message" role="status">
                    {message}
                </span>
                {editable ? (
                    <span className="binary-tree-reset">
                        <Button
                            onClick={() => {
                                setMessage("");
                                callAction({ action: actions.reset, args: {} });
                            }}
                            value={t(
                                "binary-tree-reset",
                                undefined,
                                "Reset tree",
                            )}
                        />
                    </span>
                ) : null}
            </div>
        </div>
    );
});
