---
version: 2
status: draft
title: The log and records in the store
relationships:
  verify:
  - SDS-MODEL.STORE-02
coverage:
  satisfy:
  - IMP
---

**Method:** API, with PostgreSQL and with SQLite; inspection of the schema.

**Steps:**

1. Compare the store's tables with the design. Expect each table and column it lists, and the account on each row of an account's data ([SDS-MODEL.STORE-02](../SDS/MODEL.STORE.md)).
2. Accept change sets and write records, then, connected as the instances are, update and delete a row of `log_entries` and one of `records`. Expect the database to refuse each: PostgreSQL by the role's grants, SQLite by its triggers ([SDS-MODEL.STORE-02](../SDS/MODEL.STORE.md)).
3. Drop the derived indexes and build them again from the log and the records. Expect them equal to those that the service kept current ([SDS-MODEL.STORE-02](../SDS/MODEL.STORE.md)).
4. With the bootstrap release, merge change sets and records of the sample project to its main line, then list what the store holds. Expect no log and no records: only data derived from the repository, the queue, the events and the agents' tokens ([SDS-MODEL.STORE-02](../SDS/MODEL.STORE.md)).
