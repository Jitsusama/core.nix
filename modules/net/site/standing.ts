// How the page says it stands: the one small line at its foot, which says
// whether what it shows is live, which of net's sources it was read from
// and which didn't answer; and the sentence that stands where the outline
// would be while it draws nothing. Nothing here touches the page, so each
// case is proven in node.

import type { Standing } from "../../local-sites/kit/feed.ts";
import { said } from "../../local-sites/kit/status.ts";
import type { Network, Source } from "./model.ts";
import { listed } from "./words.ts";

/** The worst standing first, the one the page says. */
const WORST_FIRST: readonly Standing["state"][] = ["broken", "stale", "connecting", "live"];

/** Each of net's watches' standing, as its feed last said it. */
class Standings {
  readonly #each = new Map<string, Standing>();

  /** Takes how the watch of `kind` stands now. */
  set(kind: string, stands: Standing): void {
    this.#each.set(kind, stands);
  }

  /** How the worst of net's feeds stands, or undefined before any has said. */
  worst(): Standing | undefined {
    return [...this.#each.values()].sort(
      (one, other) => WORST_FIRST.indexOf(one.state) - WORST_FIRST.indexOf(other.state),
    )[0];
  }
}

/** What each source is called in a sentence. */
const CALLED: { readonly [source: string]: string } = {
  modem: "the modem",
  switch: "the switch",
  sony: "Sony's receivers",
  hp: "HP's printers",
  airplay: "the Apple TVs",
  samsung: "the Samsung TVs",
};

const called = (sources: readonly Source[]): string =>
  listed(sources.map((source) => CALLED[source.name] ?? source.name));

/** Which of net's sources the house was read from, and which gave nothing, in sentences. */
function sourcesSaid(network: Network): string {
  const answering = network.sources.filter((source) => source.state === "answering");
  const signedOut = network.sources.filter((source) => source.state === "signed-out");
  const silent = network.sources.filter(
    (source) => !(answering.includes(source) || signedOut.includes(source)),
  );
  return [
    answering.length === 0 ? "" : `Read from ${called(answering)}.`,
    silent.length === 0 ? "" : `No answer from ${called(silent)}.`,
    signedOut.length === 0 ? "" : `Not signed in to ${called(signedOut)}.`,
  ]
    .filter(Boolean)
    .join(" ");
}

/**
 * The foot's line: how live the page is and since when, then, while it is
 * live, where the house was read from and what didn't answer, and last
 * what the page couldn't read. A feed that has stopped says only that,
 * since its sources are as they last stood.
 */
function footOf(
  stands: Standing | undefined,
  network: Network | undefined,
  problems: readonly string[],
): string {
  const unread = [...(network?.unread ?? []), ...problems];
  return [
    stands === undefined ? "Reaching its daemon." : said(stands),
    stands?.state === "live" && network !== undefined ? sourcesSaid(network) : "",
    unread.length === 0 ? "" : `Couldn't read ${unread.join("; ")}.`,
  ]
    .filter(Boolean)
    .join(" ");
}

/** What stands where the outline would be while net isn't answering and nothing is drawn. */
const UNANSWERED = "Net isn't answering, so no device is drawn.";
/** The same while the page can't reach the sites' server. */
const UNREACHED = "The sites' server can't be reached, so no device is drawn.";
/** The same while net answers and its records, all read, name no device. */
const NAMELESS = "Net is answering, and has named no device yet.";

/**
 * What the outline says in place of its rows while it draws none: why,
 * from the worst of net's feeds, or nothing while they're still being
 * reached, which the foot says. A network that holds a device is drawn,
 * however its feeds stand, so this says nothing of one.
 */
function emptyOf(state: Standing["state"] | undefined, network: Network | undefined): string {
  if (network !== undefined && network.devices.length > 0) {
    return "";
  }
  if (state === "broken") {
    return UNANSWERED;
  }
  if (state === "stale") {
    return UNREACHED;
  }
  return state === "live" && network !== undefined ? NAMELESS : "";
}

export { emptyOf, footOf, NAMELESS, Standings, UNANSWERED, UNREACHED };
