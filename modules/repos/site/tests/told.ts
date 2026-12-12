// The daemon's records as a case tells them: a watch per kind, each holding
// its kind's records whole, as the page's feed holds them once every watch
// has answered.

import { Held } from "../../../local-sites/kit/records.ts";
import type { Feed } from "../model.ts";

/** A watch per kind, each told its kind's records whole. */
function told(these: readonly { readonly key: string; readonly kind: string }[]): Feed {
  const kept = (kind: string): Held => {
    const held = new Held();
    held.took({ records: these.filter((record) => record.kind === kind) });
    return held;
  };
  return {
    reading: kept("reading"),
    repository: kept("repository"),
    checkout: kept("checkout"),
    tree: kept("tree"),
    change: kept("change"),
    using: kept("using"),
  };
}

export { told };
