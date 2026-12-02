---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
---

Children added with `addChildren` no longer make a reader's saved state grow by a full copy of the added components on every click.

Each `addChildren` saved the components it added in full, so a `<callAction>` that adds a few components to a graph made the saved state grow by kilobytes on every click, with no bound. A student who clicked often enough could push the saved state past what a host stores, after which it could no longer be restored.

Now each distinct set of added components is saved once, and each click adds only a small index to the saved state. Values captured when the children were added, such as those of a `copyWithState`, are still restored as they were. Deleting children with `deleteChildren` also drops the saved components no remaining group uses.

Saved state written by an earlier version still restores. Saved state written by this version is not read correctly by an earlier one: the added children are missing there, and further `addChildren` clicks add nothing.

Closes #2760.
