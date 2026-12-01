---
name: define-specs
description: >
  Define a feature's spec, or change an existing one, by interviewing the user,
  as step 1 of the spec-driven flow in ADR 2. Use before user-visible behaviour
  is built or rewritten, when asked to write or change a spec, or when
  verification finds a spec itself is wrong.
---

# Define specs

The user decides what the spec says; the agent draws it out and keeps it lean.

## Steps

1. **Read** ADR 2, `docs/spec-template.md`, the triggering issue, nearby
   specs, and, for a rewrite, the current code.
2. **Interview** one functionality at a time, in chat. Ask open questions
   before drafting anything.
   - Probe for failures, edge cases and what it must *not* do: the spec is
     closed-world.
   - Propose the strongest realistic verifier, with a reason; the user
     decides.
   - Flag `Critical:` candidates when you see one.
   - Never fill a gap with an assumption.
3. **Write** `spec.md` next to the feature as you go. Describe *what*, not
   *how*. Scenario titles become test names, so keep them short and
   distinct.
4. **Critique** with the `spec-critique` skill.

## Changing a spec

Start from the verification finding, if any, and settle whether the spec or
the code is wrong. Interview only about what changes. Name the fallout:
renamed scenarios need renamed tests, removed ones leave code to delete.
Get the user's approval of the diff before the critique.
