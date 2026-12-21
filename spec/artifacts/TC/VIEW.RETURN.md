---
version: 1
status: draft
title: Returning to what was read
relationships:
  verify:
  - UC-VIEW.RETURN-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the display.

**Setup:** the sample project, with a section that places an artifact which derives from another one.

**Steps:**

1. Main flow, step 1: open the section, the artifact that it places, and the one that the artifact derives from. Expect each displayed in turn.
2. Main flow, steps 2 and 3: go back twice, then forward twice. Expect the artifact, the section, the artifact and the one that it derives from, in turn, each beside the graph as it was.
3. Main flow, steps 4 and 5: pin the section and the artifact, open two other artifacts, and select each pin. Expect a pin of each, the artifact's with the colour of its type, and each displaying its section or artifact.
4. Main flow, step 6: remove the section's pin by its cross. Expect it gone, and the display unchanged.
5. Main flow, step 7: close the client, and open it again. Expect the artifact's pin.
6. First alternative flow: carry out steps 2 and 3 in a window 320 pixels wide. Expect the pins in a line of their own, and each step back to bring the text to the front.
7. Second alternative flow: go back, then open another artifact. Expect nothing to go forward to.
8. Third alternative flow: delete the pinned artifact. Expect its pin to say so until it is removed.
