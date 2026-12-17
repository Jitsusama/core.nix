// What the map reads of his talks with a session (the agents daemon's
// `talks` kind): the newest thing he said to each, and how it stands, as
// the launcher's Talk says one: sent, delivered, being read, being
// answered, answered, or why it never arrived. The daemon says a session's
// talks under its address, his words and the session's; the map writes
// both as text under the cell he said them to, so a line typed here is
// seen to have landed somewhere. Only this machine's sessions have any:
// the daemon reads no other machine's inboxes.

import { type Fields, type Held, isObject, text } from "../../local-sites/kit/records.ts";
import { purposeOf } from "./forage.ts";

/** The newest thing he said to a session: its address, his words and how they stand. */
interface Talk {
  readonly address: string;
  readonly words: string;
  readonly stands: string;
}

/** How a talk stands before the session says anything back, in Talk's own words. */
const STAGES: ReadonlyMap<string, string> = new Map([
  ["sent", "Sent"],
  ["delivered", "Delivered"],
  ["reading", "Reading"],
  ["replying", "Replying"],
]);

/** How `talk` stands: what the session said back, else why it never arrived, else its stage. */
function standsOf(talk: Fields): string {
  const reply = purposeOf(text(talk, "reply"));
  const why = purposeOf(text(talk, "why"));
  const stage = STAGES.get(text(talk, "stage") ?? "") ?? "";
  if (reply !== "") {
    return text(talk, "stage") === "replying" ? `${stage}: ${reply}` : reply;
  }
  return why === "" ? stage : `Never delivered: ${why}`;
}

/** The newest talk `record` says of its session that holds words of his: else none. */
function talkOf(record: Fields): Talk | undefined {
  const address = text(record, "address") ?? "";
  const said: unknown = record["talks"];
  const talks = (Array.isArray(said) ? said : [])
    .filter(isObject)
    .filter((each) => purposeOf(text(each, "words")) !== "");
  // The daemon leads with the talks still open, so the newest is found by its time.
  const [newest] = talks.toSorted((one, other) =>
    (text(other, "at") ?? "").localeCompare(text(one, "at") ?? ""),
  );
  if (address === "" || newest === undefined) {
    return undefined;
  }
  return { address, words: purposeOf(text(newest, "words")), stands: standsOf(newest) };
}

/** The newest talk with each session in `held`; none until the daemon has told any. */
function talksOf(held: Held | undefined): Talk[] {
  return (held?.all() ?? []).flatMap((record) => talkOf(record) ?? []);
}

export type { Talk };
export { talksOf };
