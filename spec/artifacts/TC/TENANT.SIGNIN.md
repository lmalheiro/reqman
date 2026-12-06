---
version: 1
status: draft
title: Signing in and sessions
relationships:
  verify:
  - FRE-TENANT.ONESIGNIN-01
  - FRE-TENANT.EXPIRY-01
  - FDS-TENANT.SIGNIN-02
coverage:
  satisfy:
  - IMP
---

**Method:** API, with the identity provider of the fixtures; client, for the desktop client's sign-in.

**Steps:**

1. Sign in as a user who belongs to two accounts. Expect one session that reaches both ([FRE-TENANT.ONESIGNIN-01](../FRE/TENANT.ONESIGNIN.md)).
2. Present identity tokens with a wrong issuer, audience, nonce or signature. Expect each refused ([FDS-TENANT.SIGNIN-02](../FDS/TENANT.SIGNIN.md)).
3. Sign in from the desktop client. Expect the system's browser opened, and the answer received on a loopback address ([FDS-TENANT.SIGNIN-02](../FDS/TENANT.SIGNIN.md)).
4. Leave a session idle for longer than the operator's period, and another for less. Expect the first refused and the second served ([FRE-TENANT.EXPIRY-01](../FRE/TENANT.EXPIRY.md)).
