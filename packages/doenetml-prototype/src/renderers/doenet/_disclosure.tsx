import React from "react";
import "./_disclosure.css";

/**
 * The open and close control of a disclosure (a collapsible section, an
 * aside, a solution), as `DoenetViewer`'s: a native `<button>`, so Enter
 * and Space press it as any button, with `aria-expanded` carrying whether
 * it is open and, while it is, `aria-controls` naming its content.
 */
export function DisclosureButton({
    open,
    contentId,
    onToggle,
    id,
    className,
    children,
    ...rest
}: {
    open: boolean;
    contentId: string | undefined;
    onToggle: () => void;
    id?: string;
    className?: string;
    children: React.ReactNode;
} & Omit<
    React.ButtonHTMLAttributes<HTMLButtonElement>,
    "onClick" | "type" | "id" | "className" | "children"
>) {
    return (
        <button
            {...rest}
            type="button"
            id={id}
            className={`disclosure-button${className ? ` ${className}` : ""}`}
            aria-expanded={open}
            aria-controls={open ? contentId : undefined}
            onClick={(e) => {
                // A click on the box around the button is the box's; this
                // one is the button's alone.
                e.stopPropagation();
                onToggle();
            }}
        >
            {children}
        </button>
    );
}
