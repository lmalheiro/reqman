# The model

A specification is a set of artifacts, each with a type, an identifier, a status,
a title and a body. Relationships join them, from what is needed down to the code
that does it and the tests that show it. This page says what each part means.
[Artifacts and relationships](artifacts.md) says how it is written.

## The types

A main file declares its own types. Those of a new specification are these, in
the order in which a need is refined:

| Type | It holds |
|---|---|
| HLR | A high-level requirement: what a stakeholder needs, without a solution. |
| UC | A use case: how somebody reaches a goal, step by step. |
| REQ | A base requirement: a capability or a constraint. |
| FRE | A functional requirement: something the system must do, that a test can verify. |
| ADR | An architecture decision: a choice among alternatives, and why. |
| SDS | A structural design: the parts, and how they fit together. |
| FDS | A functional design: what the parts do, in which order. |
| TC | A test case: the steps that show that something holds. |
| IMP | An implementation: a marker in the source code. |

Each type has a role: requirement, use case, decision, design, test case or
implementation. The rules below speak of roles, so that a specification with other
types follows them too.

## The relationships

A relationship is written in its source, and points at its target, which is
usually the older or the broader of the two.

| Relationship | From | To | It says |
|---|---|---|---|
| deriveReqt | requirement | requirement, decision | The source adds detail or a constraint. |
| refine | requirement, use case | requirement | The source works the target out. |
| refine | decision | requirement, decision | The same, by a narrower choice. |
| refine | design | requirement, decision, design | The same, in a part of the system. |
| satisfy | decision | requirement | The source fulfils the target. |
| satisfy | design | requirement, decision | The same. |
| satisfy | implementation | requirement, decision, design, test case | The code does it. |
| verify | test case | any | The source shows that the target holds. |
| trace | any | any | A dependency that no other kind describes. |
| copies | any | any | The source repeats the text of the target. |
| conflictsWith | any | any | The two cannot both hold. |

A project may set other roles in its file `reqman.toml`.

## The obligations

Each artifact says what it still needs: that a use case refine it, that a test
case verify it. reqman shows an obligation as met once such a relationship points
at the artifact. A test case or an implementation ends the chain, and needs
nothing. So does an artifact that says why it needs nothing further.

An obligation that nothing meets is work to do, and no error.

## A good requirement

The statement comes first in the body, in one of the five patterns of EARS, the
Easy Approach to Requirements Syntax:

| Pattern | For | Form |
|---|---|---|
| Ubiquitous | what always holds | The *system* shall *response*. |
| Event-driven | an event | WHEN *trigger*, the *system* shall *response*. |
| State-driven | a state that lasts | WHILE *state*, the *system* shall *response*. |
| Unwanted behaviour | what goes wrong | IF *condition*, THEN the *system* shall *response*. |
| Optional feature | what some systems have | WHERE *feature*, the *system* shall *response*. |

Write one “shall” in each requirement, and only there. Say what a test can
observe, with its numbers and units. What explains the statement follows it, and
binds nothing.

## Identifiers and versions

In `FRE-NOTES.SAVE-01`, `FRE` is the type, `NOTES.SAVE` the name and `01` the
version. `NOTES`, the name up to its first dot, is the domain, by which the graph
groups the artifacts.

A new title or a new body gives the artifact its next version, once for a whole
change. A new status, relationship or obligation gives none, and neither does
another name. reqman's editor counts the versions by itself, and writes the new
identifier into every reference.

## Statuses

An artifact is a `draft` until it is `proposed`, then `accepted`, and
`implemented` once the code does it. Give the status `deprecated` to one that
holds no longer, and that others still name.

## Changes and marks

The changes are the difference between the files as they are and the last commit
that your branch shares with the main one.

- **new**: the main line does not hold it yet.
- **altered**: its title or its text changed, so it has a new version.
- **edited**: its status, relationships or obligations changed.
- **affected**: an artifact that it depends on changed, so it may have to follow.
- **in conflict**: a relationship says that it conflicts with another.
- **uncovered**: an obligation of it is not met yet.
- **breach**: it breaks a rule.

## The rules

reqman checks these at each change of the text, and `reqman check` does in a
build:

- An identifier has the form above, and no two artifacts hold the same.
- A type is declared, and a relationship points at an artifact that exists, at its
  current version.
- A relationship joins roles that it may join, and no chain of them leads back to
  where it started.
- An artifact that is not terminal declares an obligation, and one that its type
  can meet.
- A requirement holds one “shall”, in a pattern of EARS, without vague words such
  as “easy” or “flexible”, and without a way out such as “where possible”.
- A title takes 36 characters at most.
- The code names artifacts that exist, by their current version.

Some of them keep a check from passing, and the others are advice. The list of
problems, on the left, puts the first kind first. A breach that the files hold
already does not keep an edit from being saved.
