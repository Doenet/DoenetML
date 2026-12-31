import { useT } from "../../../../i18n";
import React from "react";

type ControlsStackProps = {
    id: string;
    ariaLabel?: string;
    children: React.ReactNode;
};

export default function ControlsStack({
    id,
    ariaLabel,
    children,
}: ControlsStackProps) {
    const t = useT();
    return (
        <div id={id} style={{ marginTop: "12px", marginBottom: "12px" }}>
            <div
                role="group"
                aria-label={
                    ariaLabel ??
                    t("graph-controls", undefined, "Graph controls")
                }
                style={{
                    display: "flex",
                    flexDirection: "column",
                    gap: "12px",
                    width: "100%",
                    minWidth: 0,
                    overflowX: "hidden",
                }}
            >
                {children}
            </div>
        </div>
    );
}
