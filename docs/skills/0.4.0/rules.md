# reqman's default rules

These are the artifact types of a specification that reqman has started, and the
rules that reqman takes where a project sets no others. The command `reqman rules`
prints those of the project at hand. Where the two differ, the project's hold.

## Artifact types

- **HLR** (requirement, «stakeholderRequirement»): High-Level Requirement: a stakeholder need or expectation, stated without commitment to a solution.
- **UC** (use case, «useCase»): Use Case: a behavioural scenario elaborating a stakeholder goal.
- **REQ** (requirement, «requirement»): Base Requirement: a solution-neutral statement of capability or constraint.
- **FRE** (requirement, «functionalRequirement»): Functional Requirement: a solution-neutral statement of a verifiable function that the system must perform.
- **ADR** (decision, «designConstraint»): Architecture Decision Record: a choice among alternatives, closing design freedom; argued by context, alternatives, and consequences.
- **SDS** (design, «structuralRequirement»): Structural Design: the static aspect of a design — the shape realising the decisions above it; it specifies rather than decides.
- **FDS** (design, «functionalRequirement»): Functional Design: the dynamic aspect of a design — the behaviour realising the decisions above it; it specifies rather than decides.
- **TC** (test case, «verify», terminal): Test Case: verifies that a requirement, decision, or design holds.
- **IMP** (implementation, «requirement», terminal): Implementation: source code satisfying a requirement or design.

## Relationships

- **deriveReqt**: from a requirement to a requirement or a decision
- **refine**: from a requirement, a use case, a test case or an implementation to a requirement; from a decision to a requirement or a decision; from a design to a requirement, a decision or a design
- **satisfy**: from a decision to a requirement; from a design to a requirement or a decision; from an implementation to a requirement, a decision, a design or a test case
- **verify**: from a test case to any artifact
- **trace**: from any artifact to any artifact
- **copies**: from any artifact to any artifact
- **conflictsWith**: from any artifact to any artifact

## Rules

### format.schema — Files follow the format (on, blocking)

Every file of the specification follows the format of its kind: it holds only the keys that the format knows, with values of their type.

- Breach: A row of the file of external links whose kind is `implements`
- Fix: `satisfy`, which is a relationship kind of the model.

### format.latex — LaTeX can set the texts (on, not blocking)

A text in LaTeX holds nothing at which LaTeX stops, as far as reqman knows without running it: a brace or an environment that does not close, a sign that means something else to LaTeX, or a character that it lacks.

- Breach: `The file a_b shall hold at most 5 ≤ n entries.`
- Fix: `The file a\_b shall hold at most $5 \leq n$ entries.`

### model.undeclared-prefix — Prefixes name declared types (on, not blocking)

An artifact's prefix names a type that the project declares; otherwise reqman cannot tell the artifact's role.

- Breach: XYZ-A-01, where the project declares no type XYZ
- Fix: Declare the type XYZ, or move the artifact to a declared type.

### model.dangling — References to existing artifacts (on, blocking)

A relationship, a reference in a title, a body or a narrative section, or a row of the file of external links, targets an artifact that exists, at a version that exists. An artifact not yet written is named by a coverage obligation instead.

- Breach: `\deriveReqt{X-NEW-01}` before X-NEW-01 is written
- Fix: Write X-NEW-01 first, or declare an obligation that names it: `\reqexpect{refine}{X-NEW-01}{why}`.

### model.meetable — Obligations that can be met (on, blocking)

A coverage obligation names a relationship kind of the model, and an artifact type that the project declares; otherwise no relationship could ever meet it.

- Breach: `\reqcover{implements}{IMP}`
- Fix: `\reqcover{satisfy}{IMP}`

### model.former-key — Renamed artifacts keep their former keys (on, blocking)

A change that gives an artifact another type or SUBID keeps its earlier key with it, as a former key: on that key rest the artifact's history, the marks of the artifacts that rely on it, and the citations of it.

- Breach: X-A renamed to X-B, which keeps no former key
- Fix: The line `% formerly X-A` right under the header of X-B.

### model.former-taken — Former keys stay their artifact's (on, blocking)

No artifact takes a key that another keeps as a former key, and no two keep the same one: a citation or a review that names the key would name two artifacts.

- Breach: X-A, while X-B keeps X-A as a former key
- Fix: Give X-A another key.

### history.version — Altered artifacts take their next version (on, blocking)

A change that alters an artifact's title or body gives it its next version, once per change; a change that leaves them as they were keeps the version. A rename, and the update of a reference that follows a new version or a rename, alter nothing.

- Breach: The body of X-A-02 altered, its version still 2
- Fix: Run `reqman fix`, which gives X-A its version 3 and updates the references to it.

### history.stale-reference — References follow new versions (on, blocking)

A relationship, an obligation, a reference or a row of the file of external links names its target by its current key and version.

- Breach: `\deriveReqt{X-A-01}` while X-A is at version 2
- Fix: `\deriveReqt{X-A-02}`, which `reqman fix` writes.

### coverage.unmet — Coverage obligations met (on, not blocking)

Each coverage obligation of an artifact that is not deprecated is met by a relationship of its kind from a source that is not deprecated.

- Breach: `\reqcover{verify}{TC}`, and no test case verifies the artifact
- Fix: Write the test case, with `\verify{X-A-01}` for the artifact X-A-01.

### coverage.unaccounted — Artifacts account for their coverage (on, not blocking)

An artifact of a type that is not terminal declares a coverage obligation or a terminal marker.

- Breach: A requirement without `\reqcover`, `\reqexpect` and `\reqterminal`
- Fix: `\reqcover{refine}{UC}`, or `\reqterminal[why nothing answers to it]`

### structure.orphan — No artifact without a tie (on, not blocking)

An artifact is the source or the target of a relationship, or declares a coverage obligation or a terminal marker.

- Breach: An artifact with no relationship, no obligation and no terminal marker
- Fix: Relate it to the artifact it serves, or declare what it expects.

### structure.roles — Relationships join roles that the project allows (on, blocking)

Each relationship joins roles that the project allows for its kind. By default, a satisfy relationship runs from a decision or a design to a requirement, from a design to a decision, or from an implementation to any of these or to a test case. A refine relationship runs to a requirement or, within the solution, from the detailed decision or design to the broader one. The project file sets others in its tables rules.roles.

- Breach: A requirement that satisfies a decision
- Fix: The decision satisfies the requirement.

### structure.cycle — No cycle of derivation (on, blocking)

The deriveReqt and refine relationships form no cycle.

- Breach: X-A derives from X-B, which derives from X-A
- Fix: Remove the relationship that points down the chain.

### structure.copy-differs — Copies repeat their master (on, blocking)

A copy's title and body equal its master's.

- Breach: A copy whose body was altered alone
- Fix: Alter the master, or remove the copies relationship.

### writing.shall — One binding word (on, not blocking)

The statement of a requirement holds the binding word `shall` exactly once.

- Breach: The archive shall check the file and shall report each error.
- Fix: The archive shall report each error in the file.

### writing.vague — No vague terms (on, not blocking)

The statement of a requirement holds no term of the project's list of vague terms.

- Breach: The program shall display the graph in an intuitive way.
- Fix: The program shall display the graph within 200 ms of a change.

### writing.escape — No escape clauses (on, not blocking)

The statement of a requirement holds no clause of the project's list of escape clauses.

- Breach: The editor shall keep the line ends where possible.
- Fix: The editor shall keep the end of each line that the author leaves unchanged.

### writing.ears — EARS patterns (on, not blocking)

The statement of a requirement follows one of the EARS patterns: WHEN, WHILE and WHERE end their clause with a comma before the response, and IF has its THEN.

- Breach: IF the check fails the program shall report it.
- Fix: IF the check fails, THEN the program shall report it.

### writing.title-length — Titles fit their card (on, not blocking)

An artifact's title is no longer than the project's limit, so that diagrams draw it on one line.

- Breach: A title of fifty characters
- Fix: A title of thirty.

### code.unknown-citation — Citations name artifacts (on, not blocking)

An identifier of a declared type, cited in the governed system's files, names an artifact of the specification.

- Breach: `// see X-TYPO-01`
- Fix: `// see X-TYPE-01`

### code.stale-citation — Citations name current versions (on, blocking)

A citation names the current version of its artifact, by its current key; the code that cites an earlier version was written against what the specification no longer states.

- Breach: `// CODE-A-01: satisfy X-B-01`, while X-B is at version 2
- Fix: Check the code against X-B-02, then cite X-B-02.

### code.deprecated-citation — No citation of a deprecated artifact (on, blocking)

The code cites no deprecated artifact: it would implement or verify what the specification no longer asks for.

- Breach: `// CODE-A-01: satisfy X-OLD-03`, which is deprecated
- Fix: Cite the artifact that replaces X-OLD, or remove the code.

### code.duplicate-marker — One place per implementation marker (on, blocking)

An implementation marker's identifier is written at one place of the code.

- Breach: `// CODE-A-01: …` in two files
- Fix: Give the second marker an identifier of its own.

### records.only-added — Records are only added (on, blocking)

A change adds records and alters or removes none: a later state is a further record that follows the first.

- Breach: `records/review/01J.yaml` edited
- Fix: Add a record that follows it.

### conflict.human — Only humans settle conflicts (on, blocking)

A change that an agent co-authored adds no record that confirms, dismisses or resolves a conflict.

- Breach: A resolution added in a commit co-authored by an agent
- Fix: A human user writes the resolution in a commit of their own.

### open.suspect — Suspect artifacts (on, not blocking)

An artifact is suspect while it holds a mark of an alteration of what it depends on that no review has cleared.

- Breach: X-A-02 suspect since X-B-03
- Fix: Review X-A against X-B-03: `reqman review X-A-02 --answers X-B-03`.

Settings: titles of at most 36 characters; vague terms: appropriate, adequate, user-friendly, robust, seamless, seamlessly, intuitive, flexible, efficient, sufficient, easy, minimize, maximize, etc., and/or; escape clauses: where possible, if possible, as far as possible, if practical, where practical, as appropriate, as required, if necessary, where necessary, to the extent possible.
