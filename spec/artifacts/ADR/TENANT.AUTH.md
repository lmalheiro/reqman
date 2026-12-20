---
version: 2
status: draft
title: OpenID Connect and agent tokens
relationships:
  satisfy:
  - HLR-TENANT.AUTH-01
  - FRE-TENANT.ONESIGNIN-01
  - FRE-TENANT.EXPIRY-01
  - FRE-TENANT.AGENTCRED-01
  - FRE-TENANT.AGENTREVOKE-01
  - FRE-AGENT.IDENTITY-01
  trace:
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:**

- Human users sign in through OpenID Connect, with an identity provider that the operator configures; one identity reaches every account of which the user is a member ([FRE-TENANT.ONESIGNIN-01](../FRE/TENANT.ONESIGNIN.md)). The service keeps each session in its store, and ends it after the period without requests that the operator sets ([FRE-TENANT.EXPIRY-01](../FRE/TENANT.EXPIRY.md)).
- An agent authenticates with a token that reqman issues to the agent, for a human user, through the device authorisation grant of OAuth 2.0, which the user approves in a browser. The token is distinct from the user's credential, and names the agent and the user ([FRE-TENANT.AGENTCRED-01](../FRE/TENANT.AGENTCRED.md)). reqman identifies the agent by its token, and records with each change set the name and version that the agent declares in its requests ([FRE-AGENT.IDENTITY-01](../FRE/AGENT.IDENTITY.md)).
- Tokens are opaque, and the service looks each up in the store at each request, so a token that its user revokes is refused from the next request ([FRE-TENANT.AGENTREVOKE-01](../FRE/TENANT.AGENTREVOKE.md)).
- On a workstation, the service listens to the machine itself only, and authenticates with a secret that it writes to a file that only the user can read. The desktop client and the command-line program read it; agents get tokens of their own. People whom the user lets in from other machines sign in as [ADR-TENANT.PASSWORD-01](TENANT.PASSWORD.md) decides.

**Context:** [HLR-TENANT.AUTH-01](../HLR/TENANT.AUTH.md) authenticates every request, [HLR-TENANT.MEMBERSHIP-01](../HLR/TENANT.MEMBERSHIP.md) lets a user belong to several accounts, and [HLR-TENANT.DELEGATE-01](../HLR/TENANT.DELEGATE.md) and [HLR-AGENT.PROVENANCE-01](../HLR/AGENT.PROVENANCE.md) tell an agent's acts from its user's.

**Alternatives:**

- Passwords kept by reqman: no provider needed, but reqman would hold credentials, and users would have one more password.
- Self-contained signed tokens, such as JSON Web Tokens: no look-up per request, but a revoked token stays valid until it expires.
- Agents that use their user's session: simplest, but an agent's acts could not be told from its user's.

**Consequences:** an operator runs or chooses an identity provider; a workstation needs none. The look-up per request reads the store, and the result is kept for that request only ([REQ-ARCH.STATELESS-01](../REQ/ARCH.STATELESS.md)).
