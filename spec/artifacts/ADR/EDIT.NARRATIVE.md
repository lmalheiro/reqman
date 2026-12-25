---
version: 1
status: draft
title: Sections edited by passages
relationships:
  satisfy:
  - FRE-EDIT.PASSAGE-01
  - FRE-EDIT.RETITLE-01
  - FRE-EDIT.SECTIONLINES-01
  - FRE-EDIT.SECTIONVIEW-01
  - FRE-EDIT.SECTIONBREACH-01
  - FRE-EDIT.SECTIONBROKEN-01
  trace:
  - ADR-EDIT.EDITOR-02
  - ADR-EDIT.INPLACE-01
  - ADR-EDIT.KEEP-01
coverage:
  satisfy:
  - FDS
---

**Decision:** a client edits a section's text one passage at a time, as LaTeX in the editor of a body, and its title in a field.

- The lines that frame a section are its heading with the label that follows it, each artifact, each `\ input` and each heading of a subsection. A passage is a run of lines between two of them that holds more than blanks and comments. The reader of a section offers to edit each passage, and the title ([FRE-EDIT.PASSAGE-01](../FRE/EDIT.PASSAGE.md)).
- A passage is written in the text editor of a body, with its bar, the artifacts that it offers for a reference, and the insertions of diagrams ([ADR-EDIT.INSERT-01](EDIT.INSERT.md)). Its preview is drawn as a body's ([ADR-EDIT.PREVIEW-01](EDIT.PREVIEW.md), [FRE-EDIT.SECTIONVIEW-01](../FRE/EDIT.SECTIONVIEW.md)).
- The title is plain text in a field, which reqman writes in the heading's argument. A short title in brackets, and the label, stay as they are ([FRE-EDIT.RETITLE-01](../FRE/EDIT.RETITLE.md)).
- The service rewrites the lines of the passage, or the argument of the heading, alone, as it rewrites an artifact ([ADR-EDIT.INPLACE-01](EDIT.INPLACE.md), [FRE-EDIT.SECTIONLINES-01](../FRE/EDIT.SECTIONLINES.md)). It refuses what it refuses in a body, and in a passage a line that frames the section ([FRE-EDIT.SECTIONBROKEN-01](../FRE/EDIT.SECTIONBROKEN.md)). It checks the result with the core library, and shows the breaches that the edit brings in ([FRE-EDIT.SECTIONBREACH-01](../FRE/EDIT.SECTIONBREACH.md)).
- An unsaved passage is kept, and listed, as an unsaved artifact is, and a saved one is undone as any edit is ([ADR-EDIT.KEEP-01](EDIT.KEEP.md)). Editing a section takes the role that edits an artifact, and a specification in a Git repository ([FDS-ARCH.NOREPO-01](../FDS/ARCH.NOREPO.md)).

**Context:** [HLR-EDIT.NARRATIVE-01](../HLR/EDIT.NARRATIVE.md). The LaTeX sources are the master ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), and an edit rewrites them in place. The editor already shows a section's text, with its artifacts as links between the passages.

**Alternatives:**

- The whole source of the section in one editor, its artifacts included: one edit, but the artifacts would be written outside their forms, and a slip in a paragraph could break an artifact.
- The section's text as rich text: easier for some authors, but the reasons that [ADR-EDIT.EDITOR-02](EDIT.EDITOR.md) gives against it hold here too.
- The section's Markdown edited, and written back as LaTeX: the Markdown loses what it does not know, and the bytes of the passage would change with every edit.
- The text before the first artifact alone: simpler, but the text between the artifacts and after them, such as a figure, would stay out of reach.

**Consequences:** an environment that an artifact stands in, such as a list around artifacts, makes no passage, and its section says so. A section has no version, so an edit of its text makes none. A section's name follows its title, so a retitled section takes another name, which the page's address, its pins and its unsaved edits follow; references to its label do not change.
