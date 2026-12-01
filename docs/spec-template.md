# Feature

What the feature is and what it is for, in a few lines.

## Functionality

Critical: security, privacy, data, performance (optional, one or more)

The rule in a sentence or two, with a brief why where the rule needs one.

- **scenario title** `types | test | review`
  GIVEN … WHEN … THEN …

---

The template ends above the line. A spec follows it and these rules:

- The purpose and each rule are prose: no lists, tables, quotes, code or
  HTML.
- A scenario's GIVEN … WHEN … THEN … is one block, with no blank lines
  inside it.
- A scenario's title becomes its test's name, so titles are unique within a
  spec once casing and separators are ignored. Functionality names are
  unique in the same way.

The verifier says how a scenario is shown to hold, strongest first:

- **types**: the type system rules out any other behaviour.
- **test**: a test named after the scenario exercises it.
- **review**: an agent or a person checks it by reading the code.

`Critical:` marks a functionality where a mistake would be costly, so its
code is read by a person and not only verified by agents. It names one or
more of these areas:

- **security**: who may do what: authentication, authorisation, and input an
  attacker controls.
- **privacy**: personal information, and who can see it.
- **data**: stored data that a mistake could lose or corrupt.
- **performance**: speed or resource use that the user would notice.
