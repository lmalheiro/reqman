---
version: 1
status: draft
title: Drawn passwords, no provider
relationships:
  satisfy:
  - HLR-TENANT.REMOTE-01
  - FRE-TENANT.NAMED-01
  refine:
  - ADR-TENANT.AUTH-02
  trace:
  - ADR-TENANT.ACCESS-01
coverage:
  satisfy:
  - FDS
---

**Decision:**

- The user of a workstation names each person who may open a specification there, and gives them a role in it. reqman draws the person's password at random, shows it to the user once, and keeps only its digest.
- The person signs in with the name and the password, on a page of the service. The service then keeps a session for them, and ends it after a period without use ([FRE-TENANT.EXPIRY-01](../FRE/TENANT.EXPIRY.md)).
- The roles are reader and author: those of [FRE-TENANT.ROLES-01](../FRE/TENANT.ROLES.md) whose operations a working copy knows. They are read again at each request, as [ADR-TENANT.ACCESS-01](TENANT.ACCESS.md) decides.
- The service goes on listening to the machine itself only. A reverse proxy or a tunnel that the user runs answers on the internet, over TLS, and hands the requests on. reqman accepts no address without TLS, other than one of the workstation itself.
- Nobody is let in unless the user names them, and the service is open to other machines only while the user runs it so.

**Context:** [HLR-TENANT.REMOTE-01](../HLR/TENANT.REMOTE.md) opens a workstation to the internet, often for one person and their phone. A workstation has no identity provider ([ADR-TENANT.AUTH-02](TENANT.AUTH.md)). Whoever scans the internet finds the address sooner or later, and tries what is usual.

**Alternatives:**

- OpenID Connect here as well: no password in reqman's care, but the user would register reqman with a provider, or run one, before a phone could open the specification. It stays the way to sign in to a service that a team shares.
- Passwords that people choose: easier to remember, but also to guess, and often those of another site, which may have lost them. They need a slow digest and a limit to the attempts, and such a limit lets a stranger lock people out.
- A secret in the address, as on the workstation itself: nothing to type, but browsers, proxies and messages keep addresses, and one secret for all tells nobody apart.
- The access control of the proxy or the tunnel alone: no sign-in in reqman, but then reqman knows neither who edits nor what each may do, and a mistake in the proxy's settings opens the specification to everybody.
- TLS in reqman itself: no proxy to run, but certificates to obtain and to renew, and a port of the workstation open to the network.

**Consequences:** nobody guesses a password of 100 random bits, so that wrong ones need no limit, and a fast digest keeps the right ones safely. A password that is lost cannot be looked up: the user has a new one drawn. The user hands each password over, in a way that others do not read, and runs the proxy or the tunnel. Where the operator of a tunnel ends the TLS, they can read what passes. The files that people edit are the user's, and so is the commit that follows: only the output of the service tells who edited what.
