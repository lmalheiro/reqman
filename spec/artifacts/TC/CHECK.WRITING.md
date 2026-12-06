---
version: 1
status: draft
title: Mechanical writing rules
relationships:
  verify:
  - FRE-CHECK.MECHANICAL-01
  - FRE-CHECK.WORDS-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library.

**Setup:** a project whose list of vague terms holds `appropriate`, whose list of escape clauses holds `where possible`, and whose longest title is 36 characters.

**Steps:**

1. Check statements of requirement artifacts that hold the binding word twice, that hold it not at all, that hold `appropriate`, that hold `where possible`, and that follow no EARS pattern, and a title of 37 characters. Expect each breach reported ([FRE-CHECK.MECHANICAL-01](../FRE/CHECK.MECHANICAL.md)) with the words that breach it quoted ([FRE-CHECK.WORDS-01](../FRE/CHECK.WORDS.md)).
2. Check a statement in each EARS pattern of the Conventions, and the statements of step 1 in artifacts of a type with the design role. Expect no breach ([FRE-CHECK.MECHANICAL-01](../FRE/CHECK.MECHANICAL.md)).
