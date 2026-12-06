---
title: The Language
---

Leslie Lamport created TLA+, the Temporal Logic of Actions, to describe a system as a state machine. A specification states the system's initial states, the actions that may take it from one state to the next, and the properties that every behaviour of the system must have: invariants, which hold in every reachable state, and temporal properties, such as every request being answered in the end. PlusCal, an algorithm language that translates to TLA+, offers a notation closer to code. Industry uses TLA+ to find design errors in distributed systems before they are built. Since April 2023 the TLA+ Foundation, launched by the Linux Foundation with Amazon Web Services, Oracle and Microsoft as founding members, stewards the language and its tools.
