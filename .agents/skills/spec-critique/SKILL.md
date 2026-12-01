---
name: spec-critique
description: >
  Critique a feature spec before it is committed, as step 2 of the spec-driven
  flow in ADR 2: a format check, then parallel agents for clarity, consistency,
  leanness and verification strength. Use after a spec is defined or changed,
  or when asked to critique or review a spec.
---

# Spec critique

The agents ask and suggest; the user decides. Nothing in the spec changes
until the user has approved it.

## Steps

1. **Check the format.** Run `cargo xtask check-spec <spec.md>`. Fix what it
   reports with the user before going on: agents should not spend their
   judgement on what a script can settle.
2. **Critique** with four agents in parallel, one per lens below. Each is
   read-only, so none can change the spec, and each gets only the context its
   lens names, pointed at by path rather than summarised. Give each the output
   contract below and the decisions the user has made, while defining the
   spec and in earlier rounds, so they aren't raised again.
3. **Merge** their findings into one report. Drop duplicates, keeping the
   clearer one, and anything the user already decided.
4. **Fix** with the user, item by item.
   - An approved suggestion is applied as written.
   - For an answered question, propose the change that writes the answer
     into the spec, and apply it once approved.
5. **Critique again** from step 1 if the round had findings. Once a round
   has none, the spec is ready to commit, on its own and before any code.

## Lenses

- **Clarity.** Context: the spec alone, so it reads as a newcomer would.
  Looks for wording two readers could take differently, edge cases and
  failures no scenario covers, and behaviour the closed-world spec would
  forbid by leaving it out.
- **Consistency.** Context: the spec and every other `spec.md` in the
  repository. Looks for rules that contradict another spec, or each other
  within this one, and for one term used in two senses.
- **Lean.** Context: the spec, `docs/spec-template.md` and ADR 2. Looks for
  anything a reader could lose without losing a rule: repetition, rationale
  the rule doesn't need, scenarios that show nothing new. Also for *how*
  leaking into *what*: names of types, tables, endpoints or components.
- **Verification strength.** Context: the spec, ADR 2 and
  `docs/spec-template.md`, which defines the verifiers and the `Critical:`
  areas. Looks for a `review` scenario whose outcome a test could observe, a
  `test` the types could carry instead, and functionality that should be
  marked `Critical:`.

## Output contract

Each agent returns a list, or an empty one when nothing survives scrutiny.
Each finding names its functionality, or the whole spec, and is one of:

- a **question**, when only the user can decide, or
- a **suggestion**, with the exact text to replace and its replacement, or,
  for an addition, the line it goes after.

## Report

One numbered list in chat, grouped by functionality in spec order, with
whole-spec findings first under the feature heading, so the user can answer
with "apply 2 and 5, for 3 the answer is…":

```
## Log a set

1. [clarity] question: What happens when a set is logged twice in a row?
2. [verification] suggestion: Mark it `Critical: data`, since a lost set
   is lost training history.
     ## Log a set
   + Critical: data
```
