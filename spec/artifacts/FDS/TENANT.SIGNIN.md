---
version: 2
status: draft
title: Sign-in and agent tokens
relationships:
  satisfy:
  - ADR-TENANT.AUTH-02
  trace:
  - SDS-TENANT.SCHEMA-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

People sign in through OpenID Connect; agents obtain tokens through the device authorisation grant of OAuth 2.0 ([ADR-TENANT.AUTH-02](../ADR/TENANT.AUTH.md)).

**Steps:**

1. A person: the client sends the user to the identity provider, by the authorisation code flow with a proof key; the desktop client opens the system's browser, and receives the answer on a loopback address. The service exchanges the code, checks the identity token's issuer, audience, nonce and signature, finds the user by the token's issuer and subject, and opens a session.
2. Each request of a person carries the session's secret. The service looks up its digest, refuses a session idle for longer than the operator's period ([FRE-TENANT.EXPIRY-01](../FRE/TENANT.EXPIRY.md)), and records the time of the request, at most once a minute.
3. An agent: it asks the service for a device code, naming itself and the permissions it wants. The user opens the address that the agent shows, signs in, sees the agent's name and the permissions, and approves them, or fewer. The agent, which polls meanwhile, then receives an opaque token, which names the agent and the user ([FRE-TENANT.AGENTCRED-01](../FRE/TENANT.AGENTCRED.md)). On a workstation, where no identity provider signs the user in, the user approves in the desktop client or with a command of the reqman program, either of which authenticates with the secret file ([SDS-ARCH.WORKSTATION-03](../SDS/ARCH.WORKSTATION.md)).
4. Each request of an agent carries its token, and a header with the name and version that the agent declares, which the service records with each change set that the agent submits ([FRE-AGENT.IDENTITY-01](../FRE/AGENT.IDENTITY.md)).
5. The service looks up each token's digest at each request, and refuses a token that its user has revoked, from the next request on ([FRE-TENANT.AGENTREVOKE-01](../FRE/TENANT.AGENTREVOKE.md)).

**Invariants:** a look-up's result serves its own request only. On a workstation, the secret file of [SDS-ARCH.WORKSTATION-03](../SDS/ARCH.WORKSTATION.md) takes the place of the identity provider for the user.
