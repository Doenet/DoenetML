# Repeats

`<repeat>` and `<repeatForSequence>`: content written once per item.

Part of the [DoenetML principles](README.md). `REPEATS-1.n` are Tier 1, author guarantees;
`REPEATS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### REPEATS-1.1: a repeat writes its content once per item; `valueName` and `indexName` are per iteration
In iteration k, `$v` is item k and `$i` is k. A reference inside the template keeps the referent
it had where it was written.

That holds for references inside the items a repeat goes over, too. If an item contains a
reference with the same name as the repeat's `valueName`, the reference keeps its original
meaning; the repeat does not take it over:

```xml
<mathList name="m">11 22 33 44</mathList>
<repeatForSequence from="2" to="3" valueName="i" name="rounded">
  <round>$m[$i]</round>
</repeatForSequence>

<p name="p"><repeat for="$rounded" valueName="i">$i</repeat></p>
```

`p` shows `22, 33`. Each item is a copy of `<round>$m[$i]</round>`, whose `$i` still means
`rounded`'s index, 2 then 3. Read as the outer repeat's `i`, it would mean the item it sits
inside, which is circular; before #1838 that took the whole document down. The same holds for
an `$i` inside an item's attribute, such as `<updateValue target="$m[$i]">`: a copy changes the
entry its original changes.

A `valueName` that equals the `indexName` is warning `doenet-w0189`, decided at load (#2529,
closing #2175).

Evidence:
- `T/tagSpecific/repeatIterationValues.test.ts:29`, `:64`, `:137`, `:169`, `:188`, `:263`, `:277`;
- `repeat.test.ts:17-230`, `:2420`, `:2444`, `:2481`;
- `repeatForSequence.test.ts:19-150`, `:2716-2860`.

### REPEATS-1.2: `$r[k]` is iteration k, and `$r[k].x` is the `x` inside it
The index can be dynamic (`$r[$n]`), and repeats can nest (`$a[2].b[3].c`).

Evidence: `repeatForSequence.test.ts:156`, `:2800`; `repeatValueLists.test.ts:395`.

Positional double indexing, `$a[2][1][3]`, reaches the j-th component of an iteration. That
exposes the internal iteration group. It is Tier 3. It is why `$r[1][2]` does not reach into a
nested repeat today. D27 decides that an index selects only instances (entries, iterations,
picks), and that an iteration holding one repeat passes the next index through to it.

### REPEATS-1.3: a shorter repeat hides iterations; a longer one brings them back as they were
When a repeat shrinks, the extra iterations are withheld, not destroyed. When it grows again they
return with the reader's inputs, answers and drags. A select inside a dynamic repeat does not
resample when the repeat goes to zero and back.

Evidence:
- `repeatIterationValues.test.ts:325` (answers through a shrink, a regrow and a reload);
- `repeatTemplateLists.test.ts:362`, `repeatValueLists.test.ts:770`,
  `repeatPointLists.test.ts:396`;
- `select.test.ts:643`, `selectfromsequence.test.ts:753`;
- **[probe]**.

The cells core does the same (ADR 0004).

**Iteration state when items change, rather than the count, is not uniform** (D12, **[probe]**):

| Change | What happens to reader state |
|---|---|
| A list item changes value | stays at its position |
| A sequence's `from` changes | stays at its position |
| A `<sort>` reorders | stays at its position |
| `<repeatForSequence exclude=…>` changes its `exclude` | **every iteration is rebuilt, and state is lost** (`RepeatForSequence.js:511-535`, #2319) |
| A `<repeat>` over components whose identity changes | rebuilt, and state is lost (`Repeat.js:466-519`) |

The simple rule is "reader state belongs to iteration k", which the cells core gives for free.
No test pins the loss, so adopting the rule breaks nothing.

### REPEATS-2.1: a repeat's `for` holds one type, decided at load
- **Items:** as in LISTS-2.5. Literal text is cut by LISTS-1.6, a list or collection is flattened, a
  wrapper with one component stands for it, and a wrapper with several is one item:
  `for="$g"` of a group of several is one iteration.
- **One type,** found from the DoenetML by REFERENCES-2.2's typing of parts. A mix is an error at load.
  Integer, number and math count as one type, and `$v` is the widest present. A wrapper of
  several is content (D46), so it may share a `for` with `<p>`s.
- **`type`** types the literals and, when written, every item.
- So `$v` has one type in every iteration, and the template is checked at load.
- **A name after `$v`** when the items are wrappers follows LISTS-2.3 and CHOICES-1.5: `$v.P` resolves
  when every item declares `P` with one type, decided at load. If an item lacks it, it names
  nothing in every iteration (an error, `e0093`, since #2679); two types are an error. A repeat's iterations satisfy
  this by construction, so a repeat over another repeat goes over records.

**Done by #2600** (closing #2567):
- a `for` of more than one type is **`doenet-e0081`** at load, at the `for`, shown in place of
  the iterations; the types are D46's kinds (`kindOfComponentType`), read by the same
  `itemReader` as `<sort>` and `<shuffle>`;
- a wrapper of several in `for` is one item, so a repeat over another repeat's iterations goes
  over records: `$d.P is labelled $d.L.` works (it was six blanks). `$d` follows the wrapper as
  what it holds changes;
- `type`, when written, applies to every item: `for="2 $t"` with `t` a `<text>`, and
  `<repeat type="text" for="$n">`, are `e0081`;
- `$v` is typed for the checks at load: `<point extend="$v"/>` over texts is `e0065`, and a
  `<sort>` of `$v` beside a `<text>` in a repeat over maths is `e0076`;
- a name after `$v` follows the every-item rule: an item lacking it is `e0093`, two tags are
  `e0094` (since #2679; they were `w0183` and `w0184`), each naming the item ("item 2 of the `for`") where its
  place is fixed;
- a `<group>` written as an `extend` or `copy` of another, with children of its own, holds the
  other's children and its own (REFERENCES-1.6), also in a `<sort>` or `<shuffle>`.

**Known violations** (#2569): `$r[2].d.P` (a name after the value, from outside the iteration)
names nothing, and its `w0193` suggests `$r[2].d.P.P`, which names nothing either; a property
after a repeat in error (`$rmix.x`) adds `w0104` (DIAGNOSTICS-2.5); the `item` wording of `e0093` and
`e0094` is English only. **Fixed by #2602:** a `<slider>` or `<choiceInput>` in `for` is checked at
load with its type.

The Tier 3 candidates and coverage gaps of repeats are in [placement.md](placement.md).
