---
version: 1
status: draft
title: Pinning and unpinning
relationships:
  verify:
  - FRE-VIEW.PIN-01
  - FRE-VIEW.UNPIN-01
  - FRE-VIEW.PINBAR-01
  - FRE-VIEW.PINKEPT-01
  - FDS-VIEW.RETURN-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, in windows 1600 and 320 pixels wide; crate tests of the front end, for the list of pins.

**Steps:**

1. With no pin, expect no room taken by pins ([FRE-VIEW.PINBAR-01](../FRE/VIEW.PINBAR.md)). Pin an artifact from its panel, a section from its panel, and an artifact from its form. Expect three pins, in that order: the artifacts by identifier, with the colour of their type, and the section by its title ([FRE-VIEW.PIN-01](../FRE/VIEW.PIN.md)).
2. Open another artifact, and select each pin. Expect its artifact or its section displayed ([FRE-VIEW.PIN-01](../FRE/VIEW.PIN.md)).
3. Unpin one artifact by the cross of its pin, and the other from its panel. Expect each pin gone, and the display unchanged ([FRE-VIEW.UNPIN-01](../FRE/VIEW.UNPIN.md)).
4. In the window 320 pixels wide, pin twelve artifacts. Expect them in one line, which scrolls along, and no part of the page wider than the window ([FRE-VIEW.PINBAR-01](../FRE/VIEW.PINBAR.md)).
5. Load the page again. Expect the same pins. In an editor that several people share, sign in as another user in the same browser. Expect none of the first user's pins ([FRE-VIEW.PINKEPT-01](../FRE/VIEW.PINKEPT.md)).
6. Give a pinned artifact its next version, and delete another one. Expect the first pin to lead to the new version, and the second struck through until it is unpinned ([FDS-VIEW.RETURN-01](../FDS/VIEW.RETURN.md)).
