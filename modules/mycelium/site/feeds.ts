// The map's watches of the node, over the sites' server: its cells and
// machines, which the page is never drawn without, and apart from them the
// ties, the feedings, the forages, the networks, the questions waiting, the
// builders and the balance, each of which only a node new enough, or one where its service
// runs, serves. His looks are watched apart too, of the to-do daemon's feed,
// and his talks, of the agents daemon's, once the page may say one: the server feeds that
// daemon to no page that may not act, and a watch refused isn't asked again.
// A kind watched apart moves the page as any does, but its
// standing and its trouble aren't the page's, so a node that doesn't serve
// it just says none of it. The web is laid out once the ties have answered, so until then the
// page says it is reaching; a node that refuses to tell them, as one too old
// to keep them does, is said as that instead (tieless).
//
// A reading is handed over at most every FLOOR_MS, however fast the node
// moves, since each is drawn, and none while the tab is hidden: idle means
// zero, and the latest is handed over as it shows again.

import { follow, type Standing } from "../../local-sites/kit/feed.ts";
import type { Held } from "../../local-sites/kit/records.ts";
import { type Landing, landingsOf } from "./landed.ts";
import { expiryOf, type Heard, type Now, nowOf } from "./model.ts";

/** The least time between two readings handed over. */
const FLOOR_MS = 2000;

const KINDS = ["cell", "machine"] as const;
type Kind = (typeof KINDS)[number];

/** What the page is told as the node moves. */
interface Heeding {
  /** A reading, as it stands now. */
  readonly reading: (now: Now) => void;
  /** How the watches stand, or what they couldn't read, changed. */
  readonly stands: () => void;
}

/** The watches under way: how they stand, and what they couldn't read. */
interface Watches {
  /** The worst of the watches' standings, the one the page says. */
  readonly standing: () => Standing | undefined;
  /** The last thing each watch couldn't read, said until it reads another. */
  readonly unread: () => readonly string[];
  /**
   * Whether the node tells its cells and machines and refused to tell its ties, as one too
   * old to keep them does: the web is laid out by them, so no map will come.
   */
  readonly tieless: () => boolean;
  /** Begins reading his talks, once: for a page that may say one, which alone is fed them. */
  readonly spoken: () => void;
  /**
   * The work each cell had landed on the day of `at` by then, as the landings held say it:
   * what a reading of an earlier moment caps (past.ts). None where the node tells none.
   */
  readonly landed: (at: string) => readonly Landing[] | null;
}

/** A kind watched apart from those the page waits on: whether it has answered, or was refused. */
interface Apart {
  readonly held: Held;
  readonly answered: () => boolean;
  /** Whether its watch stands broken with nothing ever told, as one the node refused does. */
  readonly refused: () => boolean;
}

/** Watches the node, telling `heeding` each reading and each change of standing. */
function watch(heeding: Heeding): Watches {
  const answered = new Set<Kind>();
  const standings = new Map<Kind, Standing>();
  const unread = new Map<Kind, string>();
  // When the last reading was handed over, on the page's own clock, which never steps
  // back: on the wall clock, one set back would hold the next reading for as long as it went.
  let handed = Number.NEGATIVE_INFINITY;
  let waiting: number | undefined;
  let owed = false;
  let expires: number | undefined;
  let heard: Heard | undefined;

  /** Whether the page can be drawn: its cells and machines heard. */
  const drawable = (): boolean => KINDS.every((kind) => answered.has(kind));

  /** Hands a reading over once the floor allows, and while the tab shows. */
  const owe = (): void => {
    owed = true;
    if (document.hidden || !drawable() || waiting !== undefined) {
      return;
    }
    const wait = handed + FLOOR_MS - performance.now();
    if (wait <= 0) {
      handOver();
    } else {
      waiting = globalThis.setTimeout(handOver, wait);
    }
  };

  /** Hands over the reading as it stands now. */
  const handOver = (): void => {
    waiting = undefined;
    owed = false;
    handed = performance.now();
    if (heard === undefined) {
      return;
    }
    const at = Date.now();
    const now = nowOf(heard, at);
    heeding.reading(now);
    // A balance goes stale, and a feeding has had its time, with nothing else
    // moving, so read again the moment the first of them does.
    globalThis.clearTimeout(expires);
    const due = expiryOf(now);
    expires = due === undefined ? undefined : globalThis.setTimeout(owe, due - at + 1);
  };

  /**
   * Watches a kind the page is drawn without, saying none of its trouble; the page is told
   * as its watch breaks or mends, since a kind refused is one it may have to say.
   */
  const apart = (kind: string, feed = "node"): Apart => {
    let once = false;
    let broken = false;
    const { held } = follow(
      { feed, kind },
      {
        moved: () => {
          once = true;
          owe();
        },
        stands: (now) => {
          const was = broken;
          broken = now.state === "broken";
          if (broken !== was) {
            heeding.stands();
          }
        },
        problem: () => undefined,
      },
    );
    return { held, answered: () => once, refused: () => broken && !once };
  };

  /** Watches a kind the page waits on, answering with the records its watch holds. */
  const held = (kind: Kind): Held =>
    follow(
      { feed: "node", kind },
      {
        moved: () => {
          const news = !answered.has(kind) || unread.has(kind);
          answered.add(kind);
          unread.delete(kind);
          if (news) {
            heeding.stands();
          }
          owe();
        },
        stands: (now) => {
          standings.set(kind, now);
          heeding.stands();
        },
        problem: (what) => {
          unread.set(kind, `${kind}: ${what}`);
          heeding.stands();
        },
      },
    ).held;

  const [ties, feedings, forages] = [apart("tie"), apart("fed"), apart("forage")];
  const networks = apart("network");
  const questions = apart("unanswered");
  const landings = apart("landing");
  const looks = apart("look", "to-do");
  let talks: Apart | undefined;
  // What each watch holds, filled as its records arrive. A kind watched apart is
  // there only once it has answered, so a node that doesn't serve it reads as
  // one that says nothing of it rather than one with none.
  heard = {
    cell: held("cell"),
    machine: held("machine"),
    balance: apart("balance").held,
    builder: apart("builder").held,
    get tie() {
      return ties.answered() ? ties.held : undefined;
    },
    get fed() {
      return feedings.answered() ? feedings.held : undefined;
    },
    get forage() {
      return forages.answered() ? forages.held : undefined;
    },
    // A watch broken before its first answer is one the node dropped, is slow to answer or
    // refused, and the page can't tell which: an address naming a network waits through all
    // three, and is taken once the node says its networks.
    get network() {
      return networks.answered() ? networks.held : undefined;
    },
    // A machine whose sites name no such feed, or whose daemon is away, says none.
    get look() {
      return looks.answered() ? looks.held : undefined;
    },
    get talks() {
      return talks?.answered() === true ? talks.held : undefined;
    },
    get unanswered() {
      return questions.answered() ? questions.held : undefined;
    },
    get landing() {
      return landings.answered() ? landings.held : undefined;
    },
  };
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden && owed) {
      owe();
    }
  });
  const order = ["broken", "stale", "connecting", "live"];
  return {
    standing: () =>
      [...standings.values()].sort(
        (one, other) => order.indexOf(one.state) - order.indexOf(other.state),
      )[0],
    unread: () => [...unread.values()],
    // A node that is away breaks every watch; one that answers for its cells and machines
    // and not for its ties has refused them.
    tieless: () =>
      ties.refused() && drawable() && KINDS.every((kind) => standings.get(kind)?.state === "live"),
    spoken: () => {
      talks ??= apart("talks", "agents");
    },
    landed: (at) => landingsOf(landings.answered() ? landings.held : undefined, at),
  };
}

export type { Heeding, Watches };
export { watch };
