---
version: 1
status: draft
title: Isolation between accounts
coverage:
  refine:
  - UC-TENANT.ACCESS-01: Show a user who belongs to several accounts working in the projects of each, and seeing nothing of the accounts they do not belong to.
  deriveReqt:
  - FRE-TENANT.NOTFOUND-01: "Settle what a refusal says: the same as for a project that does not exist, so that it reveals nothing of another account."
  - FRE-TENANT.SCOPED-01: Leave out of every search, list and report what the user may not read.
---

IF a user requests to read or change a project of an account the user is not a member of, THEN reqman shall refuse the request, unless it reads the public interface of a release that the account shares with one of the user's accounts.
