---
version: 1
status: draft
title: Learn from the sample
relationships:
  refine:
  - HLR-EDIT.SAMPLE-01
coverage:
  verify:
  - TC
---

A developer learns from the sample of a specification that reqman has just started how to write their own, and then replaces the sample with it.

**Actor:** a developer, a human user new to reqman.

**Preconditions:** reqman has started a specification in an empty directory ([UC-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)), and the desktop client displays it.

**Main flow:**

1. The developer reads the introduction: The Refinement Model, with the types that the specification declares and the relationships that lead from one to another; and Conventions, with the patterns of EARS.
2. The developer opens the sample's high-level requirement, and follows its relationships down: to a use case, to the requirements derived from it, to a decision, to the designs that satisfy the decision, and to the test case that verifies them. The graph shows each relationship, and the coverage of each artifact.
3. The developer edits the sample's structural design, and renames a class of its diagram; then its functional design, and a message of its sequence diagram. Each picture follows the source.
4. The developer reads the diagram of the sample's domain, the local diagram of its high-level requirement and the chapter As Built, and copies the LaTeX of one of them into an artifact of their own.
5. The developer writes their own artifacts beside the sample, then deletes the sample's, from its test case up, as nothing then refers to each, and the text of the sections that they no longer need.

**Alternative flows:**

- At step 1, the developer opens the list of breaches. It holds none; the obligations that only code meets stay open.
- At step 1, the developer builds the document with `latexmk`. The PDF holds the sample, every diagram included.
- At step 5, the developer keeps the introduction's two sections, and rewrites them for the refinement model and the conventions of their own project.

**Outcome:** the developer writes their first artifacts as the sample writes its own, without another specification to learn from.
