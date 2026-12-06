---
version: 1
status: draft
title: Share a release with an account
relationships:
  refine:
  - HLR-TENANT.SHARE-01
coverage:
  verify:
  - TC
---

An account's administrator shares the public interface of a release with another account.

**Actors:** the administrators of a supplier's account and of a customer's; an author of the customer's account.

**Main flow:**

1. The supplier's administrator shares the public interface of release 3.1 of a component's specification with the customer's account.
2. An author of a customer's project declares a dependency on that release, and derives requirements from its interface ([UC-MODULE.DEPEND-01](MODULE.DEPEND.md)). The rest of the supplier's account stays out of the author's sight.
3. Later, the supplier's administrator withdraws the share. The customer's project keeps its dependency on release 3.1, but no project of the customer's account can declare a new one.

**Outcome:** the customer builds on the supplier's interface, and sees nothing else of the supplier's account.
