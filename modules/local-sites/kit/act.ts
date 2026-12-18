// A page's one ask of a feed beside its watch: what it may ask done, and
// one act done. Each goes over a socket of its own to the local-sites
// server at /feed/<name>, which answers `hello` with the acts this page may
// ask now (`acts`, none where it is barred) and, for a page barred only by
// where it was served, the origin that may (`acting`), or, for one barred
// only by its browser not being proven as the person's, the link that
// proves it (`prove`, ../src/proof.rs); an `act` it passes to the feed's
// daemon as a steer it writes itself (../src/act.rs), and an act on the
// house, `home`, as net's own ask (../src/house.rs).
//
// The page is always answered once: with what the server said, or, where
// it said nothing in WAIT or the socket closed first, that it didn't. What
// refuses an act is told in the refuser's own words, whole, since the node
// says why better than a page can.

import { browserClock, browserSocket, feedAddress, type Reaching } from "./feed.ts";
import { type Fields, isObject } from "./records.ts";

/** What a page may ask of a feed: its acts now, and where else it may ask them. */
interface Offered {
  readonly acts: readonly string[];
  /** The origin whose pages may act, told a page that may not here; else null. */
  readonly acting: string | null;
  /** The link that proves this browser, told a page only that bars; else null. */
  readonly prove: string | null;
}

/**
 * An act a page asks: its name, the address of the session it is for,
 * a talk's words, and of an answer what it `picks`.
 */
interface Asked {
  readonly act: string;
  readonly address: string;
  readonly text?: string;
  readonly picks?: Picked;
}

/**
 * What an answer picks: the want it answers, by the id the session's own
 * record says it by, the raising of it the page was shown, or null where
 * it was shown none, and the value of the choice.
 */
interface Picked {
  readonly want: string;
  readonly raised: number | null;
  readonly value: string;
}

/**
 * What became of an act: done, on which machine, or not, and why in the
 * refuser's words. An answer `kept` went to no session yet: nothing hears
 * its session now, and it is given the answer when it asks again. One
 * refused to `reprove` asks the browser proven anew first: an unlock
 * spends a proving of the last minute (../src/proof.rs).
 */
type Outcome =
  | { readonly acted: true; readonly machine: string | null; readonly kept?: true }
  | { readonly acted: false; readonly why: string; readonly reprove?: true };

/** The code an act is refused under where its browser must be proven anew first. */
const REPROVE = "unproven";

/**
 * An act on a device of the house, by net's id for it, as the launcher's
 * rows ask it: a control set to a value, a key pressed, or an app opened
 * or closed. An unlock is marked `sure`, which a page says only once the
 * person pressed it a second time; the server refuses one unmarked.
 */
type House =
  | {
      readonly do: "set";
      readonly device: string;
      readonly control: string;
      readonly to: string;
      readonly sure?: true;
    }
  | { readonly do: "press"; readonly device: string; readonly key: string }
  | { readonly do: "open" | "close"; readonly device: string; readonly app: string };

/** How long the server has to answer, twice what it gives the node (../src/act.rs). */
const WAIT = 10_000;

/**
 * How long the server has to answer an act on the house: what it gives
 * net (../src/house.rs), since a thermostat's write and a TV's standby
 * take many seconds, and five more.
 */
const HOUSE_WAIT = 80_000;

/** What a page is told of an act the server never answered, which may have gone. */
const UNANSWERED = "the sites' server gave no answer";

const HELLO = 1;
const ACT = 2;

/** The answer in `data` where it is one to the ask under `id`. */
function answerTo(id: number, data: unknown): Fields | null {
  if (typeof data !== "string") {
    return null;
  }
  try {
    const line: unknown = JSON.parse(data);
    return isObject(line) && line["id"] === id ? line : null;
  } catch {
    return null;
  }
}

/**
 * Asks `feed` the lines `asks` and gives `heard` the answer under `id`
 * once: the server's, or null where none came in WAIT or before the socket
 * closed. The socket is closed as soon as it is answered.
 */
function once(
  feed: string,
  {
    asks,
    id,
    wait = WAIT,
  }: { readonly asks: readonly object[]; readonly id: number; readonly wait?: number },
  heard: (answer: Fields | null) => void,
  reaching: Reaching,
): void {
  const clock = reaching.clock ?? browserClock;
  const socket = (reaching.connect ?? browserSocket)(
    feedAddress(reaching.page ?? location.href, feed),
  );
  let over = false;
  const end = (answer: Fields | null): void => {
    if (over) {
      return;
    }
    over = true;
    cancel();
    socket.close();
    heard(answer);
  };
  const cancel = clock.later(wait, () => end(null));
  socket.onopen = () => {
    for (const ask of asks) {
      socket.send(JSON.stringify(ask));
    }
  };
  socket.onmessage = ({ data }) => {
    const answer = answerTo(id, data);
    if (answer !== null) {
      end(answer);
    }
  };
  socket.onclose = () => end(null);
}

/** Tells `then` what this page may ask of `feed`: nothing, where the server says nothing. */
function offered(feed: string, then: (offered: Offered) => void, reaching: Reaching = {}): void {
  const hello = { asks: [{ id: HELLO, ask: "hello" }], id: HELLO };
  once(
    feed,
    hello,
    (answer) => {
      const acts = answer?.["acts"];
      const acting = answer?.["acting"];
      const prove = answer?.["prove"];
      then({
        acts: Array.isArray(acts) ? acts.filter((name) => typeof name === "string") : [],
        acting: typeof acting === "string" ? acting : null,
        prove: typeof prove === "string" ? prove : null,
      });
    },
    reaching,
  );
}

/** What `answer` says became of an act. */
function outcomeOf(answer: Fields | null): Outcome {
  const acted = answer?.["acted"];
  if (isObject(acted)) {
    const machine = acted["machine"];
    const kept = acted["kept"] === true ? { kept: true as const } : {};
    return { acted: true, machine: typeof machine === "string" ? machine : null, ...kept };
  }
  const error = answer?.["error"];
  const why = isObject(error) ? error["message"] : undefined;
  const reprove = isObject(error) && error["code"] === REPROVE ? { reprove: true as const } : {};
  return {
    acted: false,
    why: typeof why === "string" && why !== "" ? why : UNANSWERED,
    ...reprove,
  };
}

/** What an ask says of the choice it `picks`: its raising only where the page was shown one. */
function pickOf(picks: Picked | undefined): object {
  if (picks === undefined) {
    return {};
  }
  const { want, raised, value } = picks;
  return raised === null ? { want, value } : { want, value, raised };
}

/** Asks `feed` to do `asked`, and tells `then` what became of it. */
function act(
  feed: string,
  asked: Asked,
  then: (outcome: Outcome) => void,
  reaching: Reaching = {},
): void {
  const asks = [
    { id: HELLO, ask: "hello" },
    {
      id: ACT,
      ask: "act",
      act: asked.act,
      address: asked.address,
      ...(asked.text === undefined ? {} : { text: asked.text }),
      ...pickOf(asked.picks),
    },
  ];
  once(feed, { asks, id: ACT }, (answer) => then(outcomeOf(answer)), reaching);
}

/** Asks `feed` to do `asked` to a device of the house, and tells `then` what became of it. */
function actOnHouse(
  feed: string,
  asked: House,
  then: (outcome: Outcome) => void,
  reaching: Reaching = {},
): void {
  const asks = [
    { id: HELLO, ask: "hello" },
    { id: ACT, ask: "act", act: "home", ...asked },
  ];
  once(feed, { asks, id: ACT, wait: HOUSE_WAIT }, (answer) => then(outcomeOf(answer)), reaching);
}

export type { Asked, House, Offered, Outcome, Picked };
export { act, actOnHouse, HOUSE_WAIT, offered, UNANSWERED, WAIT };
