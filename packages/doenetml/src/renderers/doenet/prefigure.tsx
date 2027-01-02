/**
 * A graph with `renderer="prefigure"`, and a `<chart>`, drawn through
 * PreFigure, as `DoenetViewer`'s `prefigure.tsx`, `chart.tsx` and
 * `GraphFrame.tsx` draw them: the diagram XML (`_prefigure-xml.ts`, from
 * the core's view) is built by the PreFigure service or, once it is
 * warm, by the PreFigure runtime in the page, whichever answers first;
 * the first build at once, a later one after a debounce; what comes back
 * sanitized; and diagcess run over the authored annotations.
 *
 * The runtime, the build race, the sanitizing and diagcess are shared
 * with `DoenetViewer` (`@doenet/utils/prefigure/runtime`), so both viewers
 * build alike. This module is a chunk of its own, loaded only by a page
 * that draws one (`renderers.ts`), so a page without PreFigure loads
 * none of it.
 */
import React from "react";
import { useElementId } from "../utils";
import {
    type GraphControlsProps,
    GraphWithControls,
    useAvailableWidth,
} from "./graph-controls/layout";
import {
    buildPrefigureDiagram,
    currentPrefigureDebounceMs,
    diagcessApi,
    ensureDiagcessScriptLoaded,
    hasAnnotationsXml,
    isAbortError,
    isPrefigureRuntimeReady,
    normalizeSerializedMarkup,
    queueDiagcessReinit,
    removeDiagcessMessages,
    sanitizeBuildResult,
    warmupPrefigureInBackground,
} from "@doenet/utils/prefigure/runtime";
import type { FlatDastElement } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppSelector, useAppStore } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";
import { darkModeSelector } from "../../state/redux-slices/global";
import { useDescription } from "./_description";
import { useContentT, useT } from "../../i18n";
import { ErrorsWithin } from "../element";
import { type Size, sizeToCss } from "./_size";
import { type PrefigureXml, prefigureXmlOf } from "./_prefigure-xml";

/** How a graph or a chart is framed, as the core's view sends it: the
 * framing `DoenetViewer`'s `GraphFrameSVs` asks for. */
type FrameProps = {
    width?: Size;
    aspectRatio?: number | string;
    displayMode?: string;
    horizontalAlign?: string;
    showBorder?: boolean;
    shortDescription?: string;
    decorative?: boolean;
    renderInlineForListItem?: boolean;
    hidden?: boolean;
    descriptionElementId?: number;
};

type PrefigureData = { props: FrameProps & Record<string, unknown> };

/**
 * The diagram XML of `node`, from the view of it and its descendants and
 * the page's theme: made again when an element of the view changes, and
 * a new value only when the XML does, so an update elsewhere on the page
 * asks for no build.
 */
function usePrefigureXml(node: FlatDastElement): PrefigureXml {
    const store = useAppStore();
    const darkMode = useAppSelector(darkModeSelector);
    const translate = useContentT();
    const cache = React.useRef<{
        elements: unknown;
        node: FlatDastElement;
        darkMode: boolean;
        translate: unknown;
        value: PrefigureXml;
    } | null>(null);
    const snapshot = React.useCallback(() => {
        const elements = elementsArraySelector(store.getState());
        const known = cache.current;
        if (
            known &&
            known.elements === elements &&
            known.node === node &&
            known.darkMode === darkMode &&
            known.translate === translate
        ) {
            return known.value;
        }
        const value = prefigureXmlOf({ node, elements, darkMode, translate });
        const same =
            known &&
            known.value.xml === value.xml &&
            known.value.hasAuthorAnnotations === value.hasAuthorAnnotations;
        cache.current = {
            elements,
            node,
            darkMode,
            translate,
            value: same ? known.value : value,
        };
        return cache.current.value;
    }, [store, node, darkMode, translate]);
    return React.useSyncExternalStore(store.subscribe, snapshot, snapshot);
}

/** The style of the diagram's surface, as `DoenetViewer`'s `GraphFrame`
 * gives it: its width (425 pixels when the core doesn't say) and ratio,
 * no wider than the line, its border, 12 pixels above and below (none
 * above when it leads a list item), and the canvas colors. */
function surfaceStyleOf(props: FrameProps): React.CSSProperties {
    const ratio = Number(props.aspectRatio);
    const style: React.CSSProperties = {
        width:
            (props.width && props.width.size > 0 && sizeToCss(props.width)) ||
            "425px",
        aspectRatio: Number.isFinite(ratio) && ratio > 0 ? String(ratio) : "1",
        maxWidth: "100%",
        border: props.showBorder ? "2px solid var(--canvasText)" : "none",
        marginBottom: "12px",
        marginTop: props.renderInlineForListItem ? "0px" : "12px",
        backgroundColor: "var(--canvas)",
        color: "var(--canvasText)",
    };
    if (props.hidden) {
        style.display = "none";
    }
    return style;
}

/**
 * The frame around a diagram, as `DoenetViewer`'s `GraphFrame` draws a
 * PreFigure one: the placement, `<id>-container`; a group named by its
 * short description, `<id>-description`, which names its description in
 * `aria-details`; the diagram; and the description, behind an info
 * button (under it, for a block).
 */
function PrefigureFrame({
    htmlId,
    props,
    withDescription,
    containerRef,
    children,
}: {
    htmlId: string | undefined;
    props: FrameProps;
    withDescription: boolean;
    /** The frame's outer element, whose width a controls panel is laid out
     * by. */
    containerRef?: React.Ref<HTMLDivElement>;
    children: React.ReactNode;
}) {
    const inline = props.displayMode === "inline";
    const { descriptionId, description } = useDescription(
        withDescription ? props : {},
        htmlId,
        undefined,
        !inline,
    );
    let outerStyle: React.CSSProperties = {};
    let innerStyle: React.CSSProperties = {};
    if (props.hidden) {
        // As `GraphFrame`: the surface is hidden, the frame drawn.
    } else if (inline) {
        outerStyle = { display: "inline-block", verticalAlign: "middle" };
        innerStyle = {
            display: "inline-flex",
            alignItems: "start",
            width: "100%",
        };
    } else {
        const align = ["left", "center", "right"].includes(
            props.horizontalAlign ?? "",
        )
            ? props.horizontalAlign
            : "center";
        outerStyle = { display: "flex", justifyContent: align };
        innerStyle = { maxWidth: "100%" };
    }
    const decorative = props.decorative === true;
    return (
        <div
            style={outerStyle}
            id={htmlId ? `${htmlId}-container` : undefined}
            ref={containerRef}
        >
            <div style={innerStyle}>
                <div
                    id={htmlId ? `${htmlId}-description` : undefined}
                    aria-label={decorative ? undefined : props.shortDescription}
                    role={decorative ? undefined : "group"}
                    aria-hidden={decorative}
                    style={{ maxWidth: "100%" }}
                    aria-details={descriptionId}
                >
                    {children}
                </div>
                {description}
            </div>
        </div>
    );
}

/** Why a diagram is not drawn: it is being built, its build failed, or the
 * build gave no picture or one not safe to show; or nothing to say. */
type BuildStatus =
    | { kind: "building" | "invalid" | "noSvg" | "none" }
    | { kind: "error"; message: string };

/** The status a sanitized build leaves, as `sanitizeBuildResult` words it
 * for `DoenetViewer`: none with a picture; else the build gave one not
 * safe to show, or none. */
function statusOf(sanitized: { svgMarkup: string }, svg: unknown): BuildStatus {
    if (sanitized.svgMarkup) return { kind: "none" };
    return { kind: normalizeSerializedMarkup(svg) ? "invalid" : "noSvg" };
}

/**
 * The diagram: its XML built, the first time at once and then after a
 * debounce (short once the runtime is warm), only the newest build's
 * answer shown, sanitized; diagcess run over it when the author wrote
 * annotations. As `DoenetViewer`'s `prefigure.tsx`.
 */
function PrefigureDiagram({
    htmlId,
    xml,
    hasAuthorAnnotations,
    props,
    surfaceStyle,
}: {
    htmlId: string | undefined;
    xml: string | null;
    hasAuthorAnnotations: boolean;
    props: FrameProps;
    surfaceStyle: React.CSSProperties;
}) {
    const [svgMarkup, setSvgMarkup] = React.useState("");
    // What is shown in the diagram's place, and announced, when it is not
    // drawn: building, or why it could not be.
    const [status, setStatus] = React.useState<BuildStatus>({
        kind: "building",
    });
    const [annotationsXml, setAnnotationsXml] = React.useState("");
    const [diagcessReady, setDiagcessReady] = React.useState(
        Boolean(diagcessApi()),
    );

    const debounceTimer = React.useRef<ReturnType<typeof setTimeout> | null>(
        null,
    );
    const abortController = React.useRef<AbortController | null>(null);
    const diagcessTimer = React.useRef<ReturnType<typeof setTimeout> | null>(
        null,
    );
    const container = React.useRef<HTMLDivElement | null>(null);
    const requestSequence = React.useRef(0);
    const hasStartedBuild = React.useRef(false);

    // The diagcess script, once for the page.
    React.useEffect(() => {
        let active = true;
        ensureDiagcessScriptLoaded().then(
            () => {
                if (active) setDiagcessReady(true);
            },
            (error) => console.error(error),
        );
        return () => {
            active = false;
        };
    }, []);

    // The runtime warmed at once, without holding up the first build: the
    // service builds until the runtime is ready.
    React.useEffect(() => {
        warmupPrefigureInBackground();
    }, []);

    React.useEffect(() => {
        const cancel = () => {
            if (debounceTimer.current) {
                clearTimeout(debounceTimer.current);
                debounceTimer.current = null;
            }
            if (abortController.current) {
                abortController.current.abort();
                abortController.current = null;
            }
        };
        cancel();

        if (!xml) {
            // The next XML is a fresh build, drawn at once.
            hasStartedBuild.current = false;
            setSvgMarkup("");
            setStatus({ kind: "none" });
            setAnnotationsXml("");
            return;
        }

        const build = async () => {
            const sequence = ++requestSequence.current;
            const controller = new AbortController();
            abortController.current = controller;
            // Warm, the last drawing stays while the fast local build runs.
            if (!isPrefigureRuntimeReady()) {
                setSvgMarkup("");
                setStatus({ kind: "building" });
                setAnnotationsXml("");
            }
            try {
                const data = await buildPrefigureDiagram(
                    xml,
                    controller.signal,
                );
                if (sequence !== requestSequence.current) return;
                const sanitized = sanitizeBuildResult(data);
                setSvgMarkup(sanitized.svgMarkup);
                setStatus(statusOf(sanitized, data.svg));
                setAnnotationsXml(sanitized.annotationsXml);
            } catch (error) {
                if (isAbortError(error)) return;
                if (sequence !== requestSequence.current) return;
                console.error(error);
                setSvgMarkup("");
                setStatus({
                    kind: "error",
                    message:
                        error instanceof Error ? error.message : String(error),
                });
            } finally {
                if (abortController.current === controller) {
                    abortController.current = null;
                }
            }
        };
        const run = () => {
            build().catch((error) =>
                console.error("[prefigure] build failed", error),
            );
        };

        if (!hasStartedBuild.current) {
            hasStartedBuild.current = true;
            run();
        } else {
            debounceTimer.current = setTimeout(
                run,
                currentPrefigureDebounceMs(),
            );
        }
        return cancel;
    }, [xml]);

    React.useEffect(() => {
        // diagcess only over annotations the author wrote: without them
        // the XML carries an empty `<annotations>`, which keeps PreFigure
        // from making its own, and there is nothing to navigate.
        const diagcess = diagcessApi();
        const element = container.current;
        if (!hasAuthorAnnotations) {
            removeDiagcessMessages(element);
        }
        if (
            diagcessReady &&
            svgMarkup &&
            hasAuthorAnnotations &&
            hasAnnotationsXml(annotationsXml) &&
            diagcess &&
            element
        ) {
            removeDiagcessMessages(element);
            diagcessTimer.current = queueDiagcessReinit({
                diagcess,
                priorTimer: diagcessTimer.current,
            });
        }
        return () => {
            if (diagcessTimer.current) {
                clearTimeout(diagcessTimer.current);
                diagcessTimer.current = null;
            }
        };
    }, [svgMarkup, annotationsXml, diagcessReady, hasAuthorAnnotations]);

    const t = useT();
    const statusText =
        status.kind === "building"
            ? t("prefigure-building", undefined, "Building...")
            : status.kind === "error"
              ? t(
                    "prefigure-build-error",
                    { message: status.message },
                    `Error: ${status.message}. Check the Console (F12) for CORS details if this failed immediately.`,
                )
              : status.kind === "invalid"
                ? t(
                      "prefigure-invalid-svg",
                      undefined,
                      "Error: Invalid or unsafe SVG in build response.",
                  )
                : status.kind === "noSvg"
                  ? t(
                        "prefigure-no-svg",
                        undefined,
                        "Error: No SVG found in response.",
                    )
                  : "";
    const { marginTop, marginBottom, ...frameSurfaceStyle } = surfaceStyle;
    const decorative = props.decorative === true;
    const showBorder = props.showBorder === true;
    const fill: React.CSSProperties = { width: "100%", height: "100%" };

    return (
        <div
            id={htmlId}
            ref={container}
            style={{ marginTop, marginBottom, position: "relative" }}
        >
            {/* Build progress and errors, for a screen reader; nothing once
                the diagram is drawn, which says it is there itself. */}
            <span
                aria-live="polite"
                aria-atomic="true"
                style={{
                    position: "absolute",
                    width: "1px",
                    height: "1px",
                    overflow: "hidden",
                    clip: "rect(0, 0, 0, 0)",
                    whiteSpace: "nowrap",
                    border: 0,
                }}
            >
                {svgMarkup ? "" : statusText}
            </span>
            <div
                className="ChemAccess-element"
                style={{
                    ...frameSurfaceStyle,
                    overflow: "hidden",
                    backgroundColor: "var(--canvas)",
                    color: "var(--canvasText)",
                    boxSizing: "border-box",
                    border: showBorder ? "2px solid var(--canvasText)" : "none",
                    borderRadius: showBorder ? "10px" : undefined,
                }}
                tabIndex={decorative ? undefined : 0}
                role={decorative ? undefined : "img"}
                aria-label={
                    decorative
                        ? undefined
                        : props.shortDescription?.trim() ||
                          t("prefigure-diagram", undefined, "Diagram")
                }
            >
                {svgMarkup ? (
                    <div
                        className="svg"
                        style={fill}
                        // Coordinates stay left-to-right, as on a board; the
                        // annotations below are prose and inherit.
                        dir="ltr"
                        dangerouslySetInnerHTML={{ __html: svgMarkup }}
                    />
                ) : (
                    <div
                        className="svg"
                        style={{
                            ...fill,
                            display: "flex",
                            alignItems: "center",
                            justifyContent: "center",
                        }}
                    >
                        {statusText}
                    </div>
                )}
                <div
                    className="cml"
                    dangerouslySetInnerHTML={{ __html: annotationsXml }}
                />
            </div>
        </div>
    );
}

/** A `<graph renderer="prefigure">`: its description is its own
 * `<description>`, as a JSXGraph graph's. */
export const PrefigureGraph: BasicComponent<PrefigureData> = ({
    node,
    htmlId,
}) => {
    const { xml, hasAuthorAnnotations } = usePrefigureXml(node);
    const props = node.data.props;
    // Its controls panel beside the diagram, as a JSXGraph graph's (#3345),
    // and as `DoenetViewer` lays out a PreFigure graph's.
    const containerRef = React.useRef<HTMLDivElement>(null);
    const availableWidth = useAvailableWidth(containerRef);
    const controlsId = useElementId(htmlId);
    return (
        <>
            <PrefigureFrame
                htmlId={htmlId}
                props={props}
                withDescription={true}
                containerRef={containerRef}
            >
                <GraphWithControls
                    htmlId={controlsId}
                    props={props as GraphControlsProps}
                    availableWidth={availableWidth}
                >
                    <PrefigureDiagram
                        htmlId={htmlId}
                        xml={xml}
                        hasAuthorAnnotations={hasAuthorAnnotations}
                        props={props}
                        surfaceStyle={surfaceStyleOf(props)}
                    />
                </GraphWithControls>
            </PrefigureFrame>
            {/* The errors written in it, after it, as a graph on a board has. */}
            <ErrorsWithin content={node.children} />
        </>
    );
};

/**
 * A `<chart>`: a frame and a hand-off, as `DoenetViewer`'s `chart.tsx`.
 * With no XML (no type, or one the converter doesn't draw), nothing at
 * all: an empty bordered box would read as a chart that failed to load.
 */
export const PrefigureChart: BasicComponent<PrefigureData> = ({
    node,
    htmlId,
}) => {
    const { xml, hasAuthorAnnotations } = usePrefigureXml(node);
    if (xml === null) {
        return null;
    }
    const props = node.data.props;
    return (
        <PrefigureFrame htmlId={htmlId} props={props} withDescription={false}>
            <PrefigureDiagram
                htmlId={htmlId}
                xml={xml}
                hasAuthorAnnotations={hasAuthorAnnotations}
                props={props}
                surfaceStyle={surfaceStyleOf(props)}
            />
        </PrefigureFrame>
    );
};
