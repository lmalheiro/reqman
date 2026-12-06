---
title: For the Text Format
---

The formats above are the candidates for the decision on reqman's own text format (ADR-INTEROP.FORMAT-01). Markdown with structured front matter is what agents and reviewers read most fluently. YAML and TOML hold structured attributes well and long prose less so. reStructuredText and LaTeX carry rich documents, at the cost of heavier markup. Whatever the choice, [HLR-INTEROP.VCS-01](../artifacts/HLR/INTEROP.VCS.md) asks that a change to one artifact alter only that artifact's lines, which favours one block, or one file, per artifact.
