---
version: 1
status: draft
title: Releases shared between accounts
coverage:
  refine:
  - UC-TENANT.SHARE-01: Show an administrator sharing the interface of a component's release with a customer's account, whose projects then depend on it.
  deriveReqt:
  - FRE-TENANT.UNSHARE-01: "Settle what withdrawing a share does: projects that already depend on the release keep it, and no new dependency on it is allowed."
---

reqman shall let an account's administrators share the public interface of a release of one of the account's projects with other accounts.

*Rationale:* a component's specification is written once and depended upon ([HLR-MODULE.DEPEND-01](MODULE.DEPEND.md)), also by the projects of other organisations. Sharing the public interface of a release gives them what they may reference ([HLR-MODULE.ENCAPSULATE-01](MODULE.ENCAPSULATE.md)), and nothing more.
