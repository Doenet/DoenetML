---
name: fetch-doenet-activity
description: Get the DoenetML source behind a doenet.org activity link (activityViewer, activityEditor, or similar). The pages are a client-rendered SPA, so fetching the URL (WebFetch/curl) returns an empty shell — call the content JSON API instead. Use when asked to read, extract, reproduce, or debug the DoenetML of a Doenet activity link.
---

# Fetching DoenetML from a Doenet activity link

Use this skill when you need the **DoenetML source** behind a Doenet activity URL such as `https://doenet.org/activityViewer/<contentId>`, where `<contentId>` is the trailing path segment (e.g. `tR1fAfVDZERpMUMxi9EEDF`).

## Why the obvious approach fails

The activity pages are a client-rendered React single-page app. Fetching the page HTML (WebFetch, `curl`, etc.) returns only the empty app shell — the title "Doenet" and no activity content. The DoenetML is loaded at runtime from a JSON API, so you must call that API directly.

## Fast path (verified on doenet.org, December 2026)

Call the content API with the id from the URL and read `.activity.doenetML`:

```bash
id=tR1fAfVDZERpMUMxi9EEDF   # the trailing segment of /activityViewer/<id>
f=$(mktemp -d)/activity.json
curl -sS -o "$f" "https://doenet.org/api/activityEditView/getActivityViewerData/$id"
jq -r '.activity.doenetML' "$f"
```

Save the response to a file first, as above. Don't pipe `curl` into `python3` or another interpreter: this repo's safety hook (`.claude/hooks/block-dangerous-commands.py`) blocks that.

The endpoint is public — no auth needed for public activities. Other useful fields on `.activity`:

- `name` — the human title.
- `type` — `singleDoc` for a single document. Other types (problem sets, sequences, folders) hold child activities rather than one `doenetML`; inspect the JSON to find the children's ids and fetch each one.
- `numVariants` — how many variants the activity has.

## Which DoenetML version the document runs

Read the version from the `xmlns` on the document tag, e.g. `<document xmlns="https://doenet.org/spec/doenetml/v0.7.27-dev.943">`. doenet.org loads that exact version. The API's `.activity.doenetmlVersion` is only the version-channel row; its `fullVersion` can be far behind the version the document actually runs, so don't treat a mismatch between the two as a bug.

When reproducing a bug locally, compare that version against the repo: a bug fixed after it may already be gone on `main`.

## Reproducing the document locally

Save the source to a file and load it into the dev server (`npm run dev`, port 8012) or into a Cypress test, where it runs on the code in your working tree.

## If the endpoint 404s or the host differs (self-healing)

This API belongs to the Doenet **website** (a separate product from this rendering-engine repo), and its routes can change. Re-derive the route from the site's JS bundle rather than guessing:

```bash
# 1. find the main bundle the page loads
curl -s https://doenet.org/activityViewer/<id> | grep -oE '/assets/index-[^"]+\.js'
# 2. pull it and list the content/activity API routes it calls
curl -s https://doenet.org/assets/index-XXXXXXXX.js \
  | grep -oE '`?/api/[a-zA-Z0-9/_.${}-]+' | sort -u | grep -iE 'activity|content|view'
```

Find a `get…ViewerData` / `getContentSource` / `getPublicContent` route, call it with the id, and inspect the JSON for the field holding the source.

## Caveats

- This is the **website API**, not part of this repo — treat it as external and subject to change. If the literal URL above fails, trust the self-healing grep over the cached route.
- Fetches **public** content only. Private or unshared activities need authentication this skill doesn't cover.
- A sandboxed or cloud container may block outbound requests to doenet.org. If `curl` can't reach the host, say so and ask the user to paste the DoenetML; don't reconstruct it from the page title or from memory.
