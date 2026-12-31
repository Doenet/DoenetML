import React from "react";
import type { DastError } from "@doenet/parser";
import { DastErrorComponent } from "./error";
import { useT } from "../i18n";

/**
 * Catches an error thrown while one element is drawn, and shows an error
 * box in its place, so the rest of the page is still drawn. Its element
 * changing (the core sending it again) tries it again.
 */
export class RendererErrorBoundary extends React.Component<
    React.PropsWithChildren<{ node: { name: string } }>,
    // What was thrown, as text (`detail`, absent when it has none that
    // can be shown), once something was.
    { failed: boolean; detail?: string }
> {
    state: { failed: boolean; detail?: string } = { failed: false };

    static getDerivedStateFromError(error: unknown) {
        return { failed: true, detail: messageOf(error) };
    }

    componentDidCatch(error: unknown) {
        console.error(`The <${this.props.node.name}> renderer failed:`, error);
    }

    componentDidUpdate(previous: { node: { name: string } }) {
        if (this.state.failed && previous.node !== this.props.node) {
            this.setState({ failed: false, detail: undefined });
        }
    }

    render() {
        const { failed, detail } = this.state;
        if (!failed) {
            return this.props.children;
        }
        return (
            <RendererFailed
                name={String(this.props.node.name)}
                detail={detail}
            />
        );
    }
}

/**
 * The error box of a renderer that failed, in the reader's language: the
 * element's name and what was thrown (`renderer-failed`), or, when that has
 * no text that can be shown, `renderer-failed-unshowable`'s words for it.
 */
function RendererFailed({ name, detail }: { name: string; detail?: string }) {
    const t = useT();
    const message = t(
        "renderer-failed",
        {
            name,
            detail:
                detail ??
                t(
                    "renderer-failed-unshowable",
                    undefined,
                    "an error that cannot be shown",
                ),
        },
        `<${name}> could not be shown: ${detail ?? "an error that cannot be shown"}`,
    );
    const errorNode = { type: "error", message } as DastError;
    return (
        <ErrorBoxBoundary
            message={message}
            heading={t("error-heading", undefined, "Error")}
        >
            <DastErrorComponent errorNode={errorNode} />
        </ErrorBoxBoundary>
    );
}

/**
 * What was thrown, as text. Whatever it is: a thrown value whose
 * `toString` throws, or an error whose `message` does, must not make the
 * boundary throw in turn, which would pass the error up to the element
 * around this one and blank its siblings.
 */
function messageOf(thrown: unknown): string | undefined {
    try {
        if (thrown instanceof Error) {
            return typeof thrown.message === "string"
                ? thrown.message
                : String(thrown.message);
        }
        return String(thrown);
    } catch {
        return undefined;
    }
}

/**
 * The error box's own boundary: should drawing the box throw, its message
 * is drawn as plain text in its place, so the error still stops here.
 */
class ErrorBoxBoundary extends React.Component<
    React.PropsWithChildren<{ message: string; heading: string }>,
    { failed: boolean }
> {
    state = { failed: false };

    static getDerivedStateFromError() {
        return { failed: true };
    }

    render() {
        return this.state.failed ? (
            <span data-doenet-error="">
                {this.props.heading}: {this.props.message}
            </span>
        ) : (
            this.props.children
        );
    }
}
