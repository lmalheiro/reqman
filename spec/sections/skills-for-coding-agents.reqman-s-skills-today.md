---
title: reqman's Skills Today
---

The three skills in reqman's own repository ([Predecessor Toolchain](system-context.predecessor-toolchain.md)) keep the rules of the format for names, descriptions and fields. Four things still tie them to one agent or to one place:

- `reqman-context` gives the path of its script under `.claude/skills`, in its instructions and in `allowed-tools`. In another directory, an agent does not find it.
- `req-writing` refers to files of `req-checking`, so the two work only side by side.
- The script needs Python, and the JSON export of a document build. reqman's own commands can replace it ([ADR-AGENT.PROTOCOL-01](../artifacts/ADR/AGENT.PROTOCOL.md)). The skills then have to say what an agent does where reqman is not installed, as on the machine of an agent in the cloud.
- Their examples cite artifacts of another project. Until version 0.4, the scan for citations passed over `.claude` alone, and would have reported those of a skill in `.agents`, which it now passes over, too ([FRE-CODE.CITEFILES-04](../artifacts/FRE/CODE.CITEFILES.md)).
