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
        return { error: new Error(messageOf(error)) };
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
        const message = `<${String(this.props.node.name)}> could not be shown: ${error.message}`;
        const errorNode = { type: "error", message } as DastError;
        return (
            <ErrorBoxBoundary message={message}>
                <DastErrorComponent errorNode={errorNode} />
            </ErrorBoxBoundary>
        );
    }
}

/**
 * What was thrown, as text. Whatever it is: a thrown value whose
 * `toString` throws, or an error whose `message` does, must not make the
 * boundary throw in turn, which would pass the error up to the element
 * around this one and blank its siblings.
 */
function messageOf(thrown: unknown): string {
    try {
        if (thrown instanceof Error) {
            return typeof thrown.message === "string"
                ? thrown.message
                : String(thrown.message);
        }
        return String(thrown);
    } catch {
        return "an error that cannot be shown";
    }
}

/**
 * The error box's own boundary: should drawing the box throw, its message
 * is drawn as plain text in its place, so the error still stops here.
 */
class ErrorBoxBoundary extends React.Component<
    React.PropsWithChildren<{ message: string }>,
    { failed: boolean }
> {
    state = { failed: false };

    static getDerivedStateFromError() {
        return { failed: true };
    }

    render() {
        return this.state.failed ? (
            <span data-doenet-error="">Error: {this.props.message}</span>
        ) : (
            this.props.children
        );
    }
}
