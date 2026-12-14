// A row of the outline as the page holds one, for the tests that write rows:
// an idle cell with nothing said of it, but for what each test says.

import type { Line } from "../outline.ts";

/** A row of the outline with nothing said of it but what `more` says. */
const line = (id: string, more: Partial<Line> = {}): Line => ({
  id,
  kind: "cell",
  name: id,
  code: false,
  says: "",
  tone: "",
  quiet: false,
  machine: "",
  marks: [],
  when: "",
  drawn: "idle",
  open: false,
  small: false,
  cell: id,
  kids: [],
  facts: [],
  figure: null,
  ...more,
});

export { line };
