import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { _ServerSafeMath } from "./_server-safe-math";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { useContentT } from "../../i18n";
import { MathSlot, MathSlotProvider, useMathSlots } from "./_math-slots";
import "../../../../doenetml/src/Viewer/renderers/math.css";

/**
 * `<m>` and the math-valued types: the LaTeX the core sends in `latex`,
 * typeset. A type the cells bridge has no contract for is sent with its
 * children and no props, so without `latex` the children are typeset. An
 * `<m>` with inputs written in it sends a `latexTemplate` and its
 * `embeddedInputs`, and is drawn with each input over a slot of the
 * expression, as `DoenetViewer` draws it.
 */
type MData = {
    props: {
        latex?: string;
        selectedStyle: ResolvedStyleDefinition;
        renderMode?: "inline" | "display" | "numbered" | "align";
        equationTag?: string;
        latexTemplate?: string;
        embeddedInputs?: number[];
    };
};

export const M: BasicComponentWithPassthroughChildren<MData> = ({
    node,
    children,
    htmlId,
}) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    const { latexTemplate, embeddedInputs } = node.data.props;
    if (latexTemplate != null && embeddedInputs?.length) {
        return (
            <MathWithEmbeddedInputs
                htmlId={htmlId ?? String(node.data.id)}
                style={style}
                template={latexTemplate}
                embeddedInputs={embeddedInputs}
            >
                {children}
            </MathWithEmbeddedInputs>
        );
    }

    // Construct a suitable `renderMode` prop for `_ServerSafeMath`
    const renderMode =
        node.data.props.renderMode === "numbered"
            ? { numbered: node.data.props.equationTag ?? "" }
            : node.data.props.renderMode;

    return (
        <span id={htmlId} style={style}>
            <_ServerSafeMath
                latex={node.data.props.latex}
                renderMode={renderMode}
            >
                {children}
            </_ServerSafeMath>
        </span>
    );
};

/**
 * An expression with live inputs in it, as `DoenetViewer`'s
 * `MathWithEmbeddedInputs` draws it: the root with the expression typeset
 * around each input's measured box, and a layer with each input over its box.
 */
function MathWithEmbeddedInputs({
    htmlId,
    style,
    template,
    embeddedInputs,
    children,
}: {
    htmlId: string;
    style: React.CSSProperties | undefined;
    template: string;
    embeddedInputs: number[];
    children: React.ReactNode;
}) {
    const t = useContentT();
    const describeSlot = React.useCallback(
        (ordinal: number, total: number) =>
            total > 1
                ? t(
                      "math-embedded-input-blank-ordinal",
                      { ordinal, total },
                      `blank ${ordinal} of ${total}`,
                  )
                : t("math-embedded-input-blank", undefined, "blank"),
        [t],
    );
    const {
        rootRef,
        layerRef,
        latexForTypeset,
        readPositions,
        contextValue,
        editing,
    } = useMathSlots({
        rootId: htmlId,
        template,
        embeddedInputs,
        describeSlot,
    });

    // The inputs are the element's only children, each an `<Element>` with
    // its id.
    const slots = React.Children.toArray(children).flatMap((child) => {
        const id = React.isValidElement<{ id?: number }>(child)
            ? child.props.id
            : undefined;
        return id != null && embeddedInputs.includes(id)
            ? [
                  <MathSlot key={id} id={id}>
                      {child}
                  </MathSlot>,
              ]
            : [];
    });

    return (
        <MathSlotProvider value={contextValue}>
            <span
                ref={rootRef}
                id={htmlId}
                style={style}
                className="doenet-math-root"
            >
                {latexForTypeset !== null && (
                    <_ServerSafeMath
                        latex={latexForTypeset}
                        onTypeset={readPositions}
                        immediate={editing}
                    />
                )}
                <span ref={layerRef} className="doenet-math-slot-layer">
                    {slots}
                </span>
            </span>
        </MathSlotProvider>
    );
}
