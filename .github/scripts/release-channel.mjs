/**
 * Work out which npm dist-tag a release goes out under, from its version.
 *
 * A stable version takes `latest`. A prerelease takes the tag named by its
 * first identifier (`0.8.0-alpha.1` -> `alpha`), and never `latest`. It has to
 * be named: a publish without a tag aims at `latest`, which npm 11 refuses for a
 * prerelease and older versions of npm allow. Any other prerelease identifier is
 * refused, so that a mistyped version stops here, before anything is published,
 * rather than creating a new dist-tag.
 *
 * Required environment variables:
 *   RELEASE_VERSION  - The version being released (e.g. "0.8.0-alpha.1")
 *
 * Writes to $GITHUB_OUTPUT (or stdout when unset):
 *   dist_tag    - "latest", or the prerelease channel
 *   prerelease  - "true" or "false"
 *   line        - the version's "major.minor"; empty for a prerelease, which
 *                 no line range (`@0.8`) resolves to
 */

import { appendFileSync } from "node:fs";

const CHANNELS = ["alpha", "beta", "rc"];

const version = process.env.RELEASE_VERSION ?? "";
// Build metadata (`+…`) is matched on its own: a `-` inside it is not a
// prerelease part.
const match = version.match(
    /^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z.-]+)?$/,
);
if (!match) {
    console.error(
        `RELEASE_VERSION is not a version: ${JSON.stringify(version)}`,
    );
    process.exit(1);
}

const [, major, minor, , prerelease] = match;
const channel = prerelease?.split(".")[0];
if (channel !== undefined && !CHANNELS.includes(channel)) {
    console.error(
        `${version} is a prerelease of no known channel. Its first identifier must be one of ${CHANNELS.join(", ")}, followed by a dot (e.g. 0.8.0-alpha.1).`,
    );
    process.exit(1);
}

const output = [
    `dist_tag=${channel ?? "latest"}`,
    `prerelease=${channel !== undefined}`,
    `line=${channel === undefined ? `${major}.${minor}` : ""}`,
].join("\n");
console.log(output);
if (process.env.GITHUB_OUTPUT) {
    appendFileSync(process.env.GITHUB_OUTPUT, output + "\n");
}
