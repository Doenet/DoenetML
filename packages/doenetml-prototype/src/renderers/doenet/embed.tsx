import React from "react";
import { BasicComponent } from "../types";
import { sizeToCSS } from "../../utils/size-to-css";
import { useElementId } from "../utils";

/** A size as a core sends it: a CSS length, or the current core's
 * `{ size, isAbsolute }`. */
type Size = string | { size: string; isAbsolute: boolean } | undefined;

type EmbedData = {
    props: {
        hidden?: boolean;
        width?: Size;
        height?: Size;
        /** A GeoGebra material's id, shown in GeoGebra's iframe. */
        geogebra?: string;
        /** A GeoGebra file (base64), run in an applet on the page. */
        encodedGeogebraContent?: string;
    };
};

const cssSize = (size: Size) =>
    typeof size === "string" ? size : sizeToCSS(size);

/**
 * Embed: a GeoGebra material, as the current viewer's `embed` shows one:
 * by its id in GeoGebra's iframe, or from its file in an applet the page's
 * GeoGebra script (`GGBApplet`, served at `/geogebra/`) injects; nothing
 * when it names neither.
 */
export const Embed: BasicComponent<EmbedData> = ({ node, htmlId }) => {
    const { hidden, geogebra, encodedGeogebraContent } = node.data.props;
    const width = cssSize(node.data.props.width);
    const height = cssSize(node.data.props.height);
    const id = useElementId(htmlId);

    // The applet, once, as the current viewer injects it.
    React.useEffect(() => {
        if (!encodedGeogebraContent) return;
        const inject = () => {
            const GGBApplet = (window as any).GGBApplet;
            if (!GGBApplet) return;
            const applet = new GGBApplet(
                {
                    id,
                    width,
                    height,
                    showResetIcon: false,
                    enableLabelDrags: false,
                    useBrowserForJS: true,
                    showMenubar: false,
                    errorDialogsActive: true,
                    showToolbar: false,
                    showAlgebraicInput: false,
                    enableShiftDragZoom: true,
                    enableRightClick: true,
                    showToolBarHelp: false,
                    ggbBase64: encodedGeogebraContent.trim(),
                    language: "en",
                    country: "US",
                    isPreloader: false,
                    screenshotGenerator: false,
                    preventFocus: false,
                    fixApplet: false,
                    prerelease: false,
                    playButtonAutoDecide: true,
                    playButton: false,
                    canary: false,
                    allowUpscale: false,
                },
                true,
            );
            applet.setHTML5Codebase("/geogebra/HTML5/5.0/web/", "true");
            applet.inject("container_" + id, "preferhtml5");
        };
        const mathJax = (window as any).MathJax;
        if (mathJax?.startup?.promise) {
            mathJax.startup.promise.then(inject);
        } else {
            inject();
        }
        // Once, as the current viewer does.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    if (hidden) return null;

    if (geogebra) {
        return (
            <div className="geogebra" id={htmlId}>
                <iframe
                    scrolling="no"
                    title=""
                    src={`https://www.geogebra.org/material/iframe/id/${geogebra}/width/${width}/height/${height}/border/888888/sfsb/true/smb/false/stb/false/stbh/false/ai/false/asb/false/sri/false/rc/false/ld/false/sdz/false/ctl/false`}
                    width={width}
                    height={height}
                    style={{ border: "0px" }}
                >
                    {" "}
                </iframe>
            </div>
        );
    }
    if (encodedGeogebraContent) {
        return (
            <div className="javascriptapplet" id={htmlId}>
                <div
                    className="geogebrawebapplet"
                    id={"container_" + id}
                    style={{ minWidth: width, minHeight: height }}
                />
            </div>
        );
    }
    return null;
};
