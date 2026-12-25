---
version: 1
status: draft
title: Write the text of a section
relationships:
  refine:
  - HLR-EDIT.NARRATIVE-01
coverage:
  verify:
  - TC
---

An author writes the text of a narrative section in a client, beside the artifacts that the section holds, and saves it.

**Actor:** an author, a human user who may edit the specification.

**Preconditions:** a client displays a specification that lies in a Git repository. One of its sections holds a paragraph, then an artifact, then a figure.

**Main flow:**

1. The author opens the section in the outline. The panel shows its title, and its text as the document reads, with the artifact as a link between the paragraph and the figure.
2. The author chooses to edit the paragraph. The panel shows its LaTeX in the text editor, and beside it the paragraph as the document reads.
3. The author rewrites a sentence, and adds a reference to an artifact, which the editor offers as it does in a body. The preview follows.
4. The author saves. The file holds the new paragraph, and the lines of the artifact and of the figure as they were.
5. The author changes the section's title in the same way, and saves. The heading holds the new title, and the outline shows it.

**Alternative flows:**

- At step 3, the author refers to an artifact that the specification does not hold. reqman shows the breach at its line, naming the rule.
- At step 3, the author leaves a brace open, or writes a heading or an artifact. reqman names the construct and its line, and saves nothing until it is taken out: a section is added, and an artifact started, by other means.
- At step 3, the author opens another section without saving. The edit is kept, and listed with the unsaved edits.
- After step 4, the author undoes the edit. The file holds its earlier bytes again.
- At step 2, the author edits the figure instead, a passage of its own after the artifact. Its picture is drawn beside its source as it is written.

**Outcome:** the author writes the text around the artifacts where they write the artifacts, and the rest of the files stays as it was.
