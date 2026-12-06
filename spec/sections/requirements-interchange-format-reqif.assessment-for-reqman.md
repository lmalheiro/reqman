---
title: Assessment for reqman
---

**For.** ReqIF is the one standard that nearly every requirement tool reads and writes, which makes it the way to reach partners and customers whose tools are not reqman. An exchange is a file, so the tools need no connection to each other, and the editable flags allow controlled round trips. ReqIF also suits modular specifications ([HLR-MODULE.INTERFACE-01](../artifacts/HLR/MODULE.INTERFACE.md)): the public interface of a release is a natural exchange document. Being XML with a published schema, it is a contained piece of work for a Rust implementation.

**Against.** Each exchange must agree on its attribute names, relation types and text conventions, and tools differ in the parts of the standard they honour. A file is a snapshot, without history, review or live link, so what an exchange brings back must enter as a change set ([HLR-COLLAB.CHANGESET-01](../artifacts/HLR/COLLAB.CHANGESET.md)). reqman's versioned identifiers need a lasting mapping, and its coverage obligations and change history do not travel unless both sides agree on extensions.

**For the decision.** ReqIF answers the exchange of whole specifications with organisations that use other tools. It does not link reqman's artifacts to resources that stay in other tools; that is the field of OSLC ([the OSLC appendix](open-services-for-lifecycle-collaboration-oslc.md)).

ReqIF is a trademark of Object Management Group, Inc.
