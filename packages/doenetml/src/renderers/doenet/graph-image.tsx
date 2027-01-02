import React from "react";
import * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import {
    finite,
    isPoints,
    refresh,
    sendClicked,
    sendFocused,
    setFixed,
    setVisible,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { onDrag } from "./jsxgraph/drag-object";
import { useCoreAction } from "./_core-action";
import { useAppStore } from "../../state/hooks";
import { doenetImageUrl } from "../../host";
import { boardLayer, isHeld } from "./jsxgraph/style";
import { layerChanged } from "./jsxgraph/painting-order";

type ImageInGraphData = {
    props: {
        /** Where it is drawn. */
        numericalAnchor: [number, number];
        /** Where it sits against its anchor (`center`, `upperright`, ...). */
        positionFromAnchor?: string;
        /** Its width in the graph's units. */
        widthForGraph?: { size: number; isAbsolute: boolean } | null;
        aspectRatio?: number | null;
        /** Its turn about its center, in radians. */
        rotate?: number;
        draggable?: boolean;
        /** Held in place, whatever `draggable` says. */
        fixed?: boolean;
        fixLocation?: boolean;
        /** One of a larger layer is drawn over what is on a smaller. */
        layer?: number;
        hidden?: boolean;
        source?: string | null;
        imageId?: string | null;
    };
};

/** Where its lower left corner is against its anchor, for a `width` by
 * `height` image, as DoenetViewer's `image` places it. */
function offsetOf(
    positionFromAnchor: string | undefined,
    width: number,
    height: number,
): [number, number] {
    switch (positionFromAnchor) {
        case "lowerleft":
            return [-width, -height];
        case "lowerright":
            return [0, -height];
        case "upperleft":
            return [-width, 0];
        case "upperright":
            return [0, 0];
        case "bottom":
            return [-width / 2, -height];
        case "top":
            return [-width / 2, 0];
        case "right":
            return [0, -height / 2];
        case "left":
            return [-width, -height / 2];
        default:
            return [-width / 2, -height / 2];
    }
}

/** Its size in the graph's units: its width (1 when it sends none) and
 * the height its aspect ratio gives (square when it sends none). */
function sizeOf(props: ImageInGraphData["props"]): [number, number] {
    const width = props.widthForGraph?.size || 1;
    const height = width / (props.aspectRatio || 1);
    return finite(width, height) ? [width, height] : [0, 0];
}

/** Whether a drag moves it. */
function canDrag(props: ImageInGraphData["props"]): boolean {
    return !isHeld(props) && props.draggable !== false;
}

/** The board's layer it is drawn on, as DoenetViewer's. */
function layerOf({ layer }: ImageInGraphData["props"]): number {
    return boardLayer(10 * (layer ?? 0) + LAYER_OFFSETS.image);
}

/** JSXGraph's image, with the methods its typings leave out. */
type BoardImage = JSG.Image & {
    W(): number;
    H(): number;
    setSize(width: number, height: number): void;
    fullUpdate(): void;
};

/** A transform's `setMatrix`, as its typings leave it out. */
type Rotation = JSG.Transformation & {
    setMatrix(board: JSG.Board, type: "rotate", params: number[]): void;
};

type Made = {
    objects: JSG.GeometryElement[];
    image: BoardImage;
    rotation: Rotation;
    board: JSG.Board;
    size: [number, number];
    offset: [number, number];
    rotate: number;
};

/**
 * An image placed in a graph (#2920, CORE-REQUESTS row 72): its picture
 * at its anchor, `widthForGraph` wide and turned about its center by
 * `rotate`, which a drag moves (`moveImage`). As DoenetViewer's, it is
 * drawn only once it has a picture to show, and its place in the page is
 * an empty span.
 */
export const ImageInGraph: BasicComponent<ImageInGraphData> = ({
    node,
    htmlId,
}) => {
    const board = React.useContext(GraphContext);
    const send = useCoreAction(node.name, node.data.id);
    const store = useAppStore();
    const props = node.data.props;
    // As the image outside a graph (`media.tsx`): a `doenet:` source names
    // an image of the host's media library, or, in another form, nothing.
    const url = props.imageId
        ? doenetImageUrl(store.instance?.host, props.imageId)
        : /^\s*doenet:/i.test(props.source ?? "")
          ? ""
          : (props.source ?? "");

    const anchor = useGraphObjects(board, props, {
        source: node,
        remake: url,
        ready: ({ numericalAnchor }) => !!url && isPoints([numericalAnchor]),
        create: (board, props, resync) => {
            const size = sizeOf(props);
            const offset = offsetOf(props.positionFromAnchor, ...size);
            const [x, y] = props.numericalAnchor;
            const draggable = canDrag(props);
            const image = board.create(
                "image",
                [url, [x + offset[0], y + offset[1]], size],
                {
                    fixed: !draggable,
                    highlight: draggable,
                    layer: layerOf(props),
                },
            ) as BoardImage;
            // Turned about its center, as DoenetViewer's (from JSXGraph's
            // documentation): moved to the origin, turned, moved back.
            const toOrigin = board.create(
                "transform",
                [
                    () => -image.X() - image.W() * 0.5,
                    () => -image.Y() - image.H() * 0.5,
                ],
                { type: "translate" },
            );
            const back = board.create(
                "transform",
                [
                    () => image.X() + image.W() * 0.5,
                    () => image.Y() + image.H() * 0.5,
                ],
                { type: "translate" },
            );
            const rotate = props.rotate ?? 0;
            const rotation = board.create("transform", [rotate], {
                type: "rotate",
            }) as Rotation;
            toOrigin.bindTo(image);
            rotation.bindTo(image);
            back.bindTo(image);
            const made: Made = {
                objects: [image],
                image,
                rotation,
                board,
                size,
                offset,
                rotate,
            };
            onDrag(image, [image], resync, ([[x, y]]) => {
                send("moveImage", {
                    x: x - made.offset[0],
                    y: y - made.offset[1],
                });
            });
            sendClicked([image], send, "imageClicked");
            sendFocused([image], send, "imageFocused");
            image.fullUpdate();
            return made;
        },
        update: (made, props) => {
            const [x, y] = props.numericalAnchor;
            const size = sizeOf(props);
            if (size[0] !== made.size[0] || size[1] !== made.size[1]) {
                made.image.setSize(...size);
                made.size = size;
            }
            made.offset = offsetOf(props.positionFromAnchor, ...size);
            const rotate = props.rotate ?? 0;
            if (rotate !== made.rotate) {
                made.rotation.setMatrix(made.board, "rotate", [rotate]);
                made.rotate = rotate;
            }
            made.image.coords.setCoordinates(JSG.COORDS_BY_USER, [
                1,
                x + made.offset[0],
                y + made.offset[1],
            ]);
            setFixed(made.image, !canDrag(props));
            if (made.image.getAttribute("layer") !== layerOf(props)) {
                made.image.setAttribute({ layer: layerOf(props) });
                layerChanged(made.image.board);
            }
            setVisible(made.image, !props.hidden && finite(x, y));
            refresh(made.image);
        },
    });
    // Its place in the page, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
