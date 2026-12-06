---
title: Users
---

reqman has two kinds of user, and treats both as first-class.

- **Human users** write and review specifications, decide on the changes agents propose, and develop the governed systems. Among them, an *operator* deploys and runs the reqman service, and, once accounts exist, an account's administrators manage its groups and the roles its users hold in its projects. One person may belong to several accounts, with a different role in each.
- **AI agents** act on behalf of a human user. A coding agent reads the requirements that bear on the code it writes and cites them in that code; a specification agent drafts, checks and revises artifacts. Agents reach reqman through a programmatic interface rather than a graphical client, and receive text sized for a model's context rather than whole documents.
