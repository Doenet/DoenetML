import React from "react";
import type { DastError } from "@doenet/parser";
import { DastErrorComponent } from "./error";

/**
 * Catches an error thrown while one element is drawn, and shows an error
 * box in its place, so the rest of the page is still drawn. Its element
 * changing (the core sending it again) tries it again.
 */
export class RendererErrorBoundary extends React.Component<
    React.PropsWithChildren<{ node: { name: string } }>,
    { error: Error | null }
> {
    state = { error: null as Error | null };

    static getDerivedStateFromError(error: unknown) {
        return {
            error: error instanceof Error ? error : new Error(String(error)),
        };
    }

    componentDidCatch(error: unknown) {
        console.error(`The <${this.props.node.name}> renderer failed:`, error);
    }

    componentDidUpdate(previous: { node: { name: string } }) {
        if (this.state.error && previous.node !== this.props.node) {
            this.setState({ error: null });
        }
    }

    render() {
        const { error } = this.state;
        if (!error) {
            return this.props.children;
        }
        const errorNode = {
            type: "error",
            message: `<${this.props.node.name}> could not be shown: ${error.message}`,
        } as DastError;
        return <DastErrorComponent errorNode={errorNode} />;
    }
}
