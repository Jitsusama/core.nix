// How the page says it stands: the one small line at its foot, which says
// whether what it shows is live, which of net's sources it was read from
// and which didn't answer; what the outline says of a source that stopped
// answering, where the reader is looking; and the sentence that stands
// where the outline would be while it draws nothing. Nothing here touches
// the page, so each case is proven in node.

import type { Standing } from "../../local-sites/kit/feed.ts";
import { said } from "../../local-sites/kit/status.ts";
import type { Network, Source } from "./model.ts";
import type { House } from "./storeys.ts";
import { listed } from "./words.ts";

/** The worst standing first, the one the page says. */
const WORST_FIRST: readonly Standing["state"][] = ["broken", "stale", "connecting", "live"];

/**
 * Each of net's watches' standing, as its feed last said it. Only the kinds the page waits for
 * are counted in the worst: a watch the page draws without, as of the consoles away, can't say
 * the page isn't live, though what it holds is drawn only while it is.
 */
class Standings {
  readonly #each = new Map<string, Standing>();
  readonly #counted: ReadonlySet<string>;

  constructor(counted: readonly string[]) {
    this.#counted = new Set(counted);
  }

  /** Takes how the watch of `kind` stands now. */
  set(kind: string, stands: Standing): void {
    this.#each.set(kind, stands);
  }

  /** How the worst of the kinds counted stands, or undefined before any has said. */
  worst(): Standing | undefined {
    return [...this.#each.entries()]
      .filter(([kind]) => this.#counted.has(kind))
      .map(([, stands]) => stands)
      .sort((one, other) => WORST_FIRST.indexOf(one.state) - WORST_FIRST.indexOf(other.state))[0];
  }

  /**
   * `network` with the consoles away left out unless their watch stands live: what a feed
   * that broke or went stale last held may be a console since switched on, and the foot,
   * which counts only the kinds the house waits for, would pass it off as now.
   */
  awayAsNow(network: Network): Network {
    return this.#each.get("away")?.state === "live" ? network : { ...network, away: [] };
  }
}

/** What each source is called in a sentence. */
const CALLED: ReadonlyMap<string, string> = new Map([
  ["modem", "the modem"],
  ["switch", "the switch"],
  ["sony", "Sony's receivers"],
  ["hp", "HP's printers"],
  ["airplay", "the Apple TVs"],
  ["samsung", "the Samsung TVs"],
]);

const called = (sources: readonly Source[]): string =>
  listed(sources.map((source) => CALLED.get(source.name) ?? source.name));

/** The source `name`, where net tells it and it isn't answering. */
function quiet(network: Network, name: string): Source | undefined {
  return network.sources.find((source) => source.name === name && source.state !== "answering");
}

/** A sentence's own stop, which net ends some of its reasons with. */
const STOP = /\.$/u;

/** Why `source` isn't answering, in net's own words after a colon, or nothing with none given. */
function whyOf(source: Source): string {
  return source.reason === undefined ? "" : `: ${source.reason.replace(STOP, "")}`;
}

/**
 * The sources of `network` whose reason the outline says as it stands:
 * eero's, under the house it last read or in the house's place where it
 * tells none, and the modem's on the line in, where one is drawn. The
 * foot only names those, so each reason is said once, where the reader
 * is looking. While the outline is `found`, the rows a find matched and
 * no more (`finding`), it says no source's reason, so the foot says each.
 */
function saidInside(network: Network, house: House, found = false): ReadonlySet<string> {
  const inside = new Set<string>();
  if (found) {
    return inside;
  }
  inside.add("eero");
  const line = house.modem !== undefined || network.internet !== undefined;
  if (network.devices.length > 0 && line) {
    inside.add("modem");
  }
  return inside;
}

/**
 * `sources`, none of them answering, said after `lead`: those the outline
 * says the reason of, or net gave none for, named together, and each of
 * the rest in a sentence of its own with net's reason.
 */
function unheard(
  lead: string,
  sources: readonly Source[],
  inside: ReadonlySet<string>,
): readonly string[] {
  const named = sources.filter((source) => inside.has(source.name) || whyOf(source) === "");
  const reasoned = sources.filter((source) => !named.includes(source));
  return [
    named.length === 0 ? "" : `${lead} ${called(named)}.`,
    ...reasoned.map((source) => `${lead} ${called([source])}${whyOf(source)}.`),
  ];
}

/**
 * Which of net's sources the house was read from, and which gave nothing
 * and why, in sentences; `inside` names those whose reason the outline
 * says.
 */
function sourcesSaid(network: Network, inside: ReadonlySet<string>): string {
  const answering = network.sources.filter((source) => source.state === "answering");
  const signedOut = network.sources.filter((source) => source.state === "signed-out");
  const silent = network.sources.filter(
    (source) => !(answering.includes(source) || signedOut.includes(source)),
  );
  return [
    answering.length === 0 ? "" : `Read from ${called(answering)}.`,
    ...unheard("No answer from", silent, inside),
    ...unheard("Not signed in to", signedOut, inside),
  ]
    .filter(Boolean)
    .join(" ");
}

/**
 * The foot's line: how live the page is and since when, then, while it is
 * live, where the house was read from, what didn't answer and why, and
 * last what the page couldn't read. A feed that has stopped says only
 * that, since its sources are as they last stood. `inside` names the
 * sources whose reason the outline says, which the foot then only names.
 */
function footOf(
  stands: Standing | undefined,
  network: Network | undefined,
  problems: readonly string[],
  inside: ReadonlySet<string> = new Set(),
): string {
  const unread = [...(network?.unread ?? []), ...problems];
  return [
    stands === undefined ? "Reaching its daemon." : said(stands),
    stands?.state === "live" && network !== undefined ? sourcesSaid(network, inside) : "",
    unread.length === 0 ? "" : `Couldn't read ${unread.join("; ")}.`,
  ]
    .filter(Boolean)
    .join(" ");
}

/** What the outline says under the house while eero isn't answering. */
interface Stale {
  readonly lead: string;
  /** When eero last answered, in seconds since the epoch, where net says. */
  readonly at: number | undefined;
  /** Net's reason after a colon, and the sentence's stop. */
  readonly why: string;
}

/**
 * What stands under the house while eero isn't answering: net keeps the
 * devices eero last told, so the house is drawn still, and this says, once
 * and where the reader is looking, that it is from then, and why.
 */
function staleOf(network: Network): Stale | undefined {
  const eero = quiet(network, "eero");
  return eero === undefined
    ? undefined
    : { lead: "The house is as eero last read it", at: eero.readAt, why: `${whyOf(eero)}.` };
}

/**
 * Since when the source `name` hasn't answered, and why, where it isn't:
 * what the line in says of the modem in place of what its pages would.
 */
function unansweredOf(
  network: Network,
  name: string,
): { readonly since: number | undefined; readonly why: string } | undefined {
  const source = quiet(network, name);
  return source === undefined ? undefined : { since: source.since, why: whyOf(source) };
}

/** That no device of the house is drawn because eero isn't answering, and why, or nothing. */
function unheardSaid(network: Network): string {
  const eero = quiet(network, "eero");
  return eero === undefined ? "" : `eero isn't answering, so no device is drawn${whyOf(eero)}.`;
}

/**
 * What stands in the house's place, over the line in, while net tells no
 * Wi-Fi point because eero isn't answering: as in the round before eero's
 * daemon has written its record, the first after a login, when net tells
 * the modem and the switch alone. Nothing of a house eero told.
 */
function unhousedOf(network: Network, house: House): string {
  return house.storeys.length > 0 ? "" : unheardSaid(network);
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
 * reached, which the foot says. A net that answers and names no device
 * because eero isn't answering says that, with net's reason. A network
 * that holds a device is drawn, however its feeds stand, so this says
 * nothing of one.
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
  if (state !== "live" || network === undefined) {
    return "";
  }
  return unheardSaid(network) || NAMELESS;
}

/**
 * Whether the outline is the rows a find matched: `query` holds a name, and
 * no sentence stands in the outline's place, which is said whatever the
 * find holds and gives its own reason.
 */
function finding(
  state: Standing["state"] | undefined,
  network: Network | undefined,
  query: string,
): boolean {
  return network !== undefined && query.trim() !== "" && emptyOf(state, network) === "";
}

export type { Stale };
export {
  emptyOf,
  finding,
  footOf,
  NAMELESS,
  quiet,
  saidInside,
  Standings,
  staleOf,
  UNANSWERED,
  UNREACHED,
  unansweredOf,
  unhousedOf,
};
