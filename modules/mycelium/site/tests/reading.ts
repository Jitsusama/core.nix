// A reading that holds nothing, for the tests that make a small realm of
// their own: what each says of it, and nothing else.

import type { Now } from "../model.ts";

/** The moment every such reading is taken at. */
const AT = "2026-12-12T00:12:00.000Z";

/** A reading of `more` and nothing else. */
const reading = (more: Partial<Now>): Now => ({
  at: AT,
  cells: [],
  machines: [],
  builders: [],
  balance: null,
  ties: [],
  fed: [],
  made: [],
  forages: [],
  ...more,
});

export { AT, reading };
