// A cell as the page holds one, for the tests that read cells: waiting on
// kestrel with nothing said, but for what each test says of it.

import type { Cell } from "../words.ts";

/** A cell at `address`, named by it, waiting on kestrel, but for what `more` says. */
function cell(address: string, more: Partial<Cell> = {}): Cell {
  return {
    address,
    short: address,
    named: "purpose",
    receptor: false,
    standing: "quiet",
    wants: null,
    doing: null,
    machine: "kestrel",
    host: "kestrel",
    since: null,
    repository: null,
    branch: null,
    cwd: null,
    usage: null,
    ...more,
  };
}

export { cell };
