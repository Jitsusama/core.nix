/**
 * Who a message reaches: the peers it wakes, those it can't, and what
 * the sender is told of each.
 */

import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { isAddress } from "../../../lib/mesh/address.ts";
import { toRepositoriesAlone } from "../../../lib/mesh/attention.ts";
import { MACHINE_SENDER } from "../../../lib/mesh/crossing.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import type { Census } from "../../../lib/mesh/liveness.ts";
import { overNow, roomLeft } from "../../../lib/mesh/load.ts";
import { markedPeers } from "../../../lib/mesh/marked-peers.ts";
import {
	clock,
	isHomeTo,
	isPutTo,
	type Message,
	PUT_TO_MOST,
	reaches,
} from "../../../lib/mesh/message.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { Reader } from "../../../lib/mesh/thread.ts";
import { type Refusal, refusedNotes } from "../refusals.ts";
import type { Local } from "./local.ts";
import { answered, wantSaid } from "./said.ts";
import { knownCell } from "./unheard.ts";

/**
 * The peers' home groups among `groups` that no session in this mesh
 * goes by, there or ended. The node writes the presence of every
 * session in this realm here, those on other machines too, so such an
 * address is mistyped, belongs to a realm kept apart from this one, or
 * is a cell's whose session a node let go, which the records still
 * know (unheard.ts).
 * `known` names homes heard of otherwise, as a message's sender.
 */
export function unheardOf(
	groups: readonly string[],
	standing: Census,
	known: readonly string[] = [],
): string[] {
	const homes = new Set([
		...known,
		...[...standing.present, ...standing.gone].flatMap((one) =>
			one.addresses.map(homeOf),
		),
	]);
	return groups.filter((group) => group.startsWith("@") && !homes.has(group));
}

/** A direct send counts a park here before an old record of a carry away. */
export async function withParks(
	at: Local,
	standing: Census,
	addressed: readonly string[],
) {
	const missing = new Set(unheardOf(addressed, standing));
	if (missing.size === 0) return { ...standing, marked: [] };
	const listed = new Set(
		[...standing.present, ...standing.gone].map((one) => one.session),
	);
	const candidates = (markedPeers() ?? []).filter(
		(one) =>
			!listed.has(one.session) &&
			one.addresses.some((address) => missing.has(homeOf(address))),
	);
	// A marker may outlive its session. Check all its names: the record
	// of a sealed hypha is under its tag, even on a send to the alias.
	const checked = await Promise.all(
		candidates.map(async (one) => {
			const parked = Date.parse(one.at);
			for (const address of one.addresses) {
				const cell = await knownCell(at, address, standing.present);
				if (
					isSealedStatus(cell?.hypha?.status) ||
					(cell?.endedAt && Date.parse(cell.endedAt) >= parked) ||
					(cell?.carried && Date.parse(cell.carried.since) >= parked)
				)
					return undefined;
			}
			return one;
		}),
	);
	const marked = checked.filter((one) => one !== undefined);
	return { ...standing, marked, present: [...standing.present, ...marked] };
}

/**
 * The address a sender is told a peer goes by. A presence's addresses
 * are read only in an address's shape (lib/mesh/presence.ts), which
 * `person` and `machine` have too, and each note opens on this one, so
 * a peer that names no address is left unnamed.
 */
function told(one: Presence): string | undefined {
	return one.addresses.find(isAddress);
}

/**
 * Peers said by the addresses they are told by, then how many named
 * none, as "WCJQSG, P9R1KI and a peer naming no address" (or "and 2
 * peers naming no address"), so a peer
 * left unnamed is still counted and never reads as nobody. Said where
 * it `opens` a sentence, it opens on a capital either way.
 */
export function peersNamed(
	addresses: readonly (string | undefined)[],
	opens = true,
): string {
	const named = addresses.filter(
		(address): address is string => address !== undefined,
	);
	const unnamed = addresses.length - named.length;
	const nameless =
		unnamed === 0
			? ""
			: `${unnamed === 1 ? "a peer" : `${unnamed} peers`} naming no address`;
	if (named.length === 0 && opens) {
		return `${nameless.charAt(0).toUpperCase()}${nameless.slice(1)}`;
	}
	return [named.join(", "), nameless].filter(Boolean).join(" and ");
}

/**
 * Who a message just sent goes to, and which addressed peers it misses.
 * `known` are the homes the send took as heard though no presence names
 * them, as the asker's: one is said to show no presence now, never to
 * be an address nobody goes by, which reads as a refusal of what was
 * written. On 1 December an answer written to a cloud lane whose
 * presence hadn't reached the desktop told its sender no peer went by it,
 * and the sender took the send for refused. `lately` are those taken
 * as heard because they spoke within the hour, said with their own
 * line. `kept` are those written to as cells no record says ended,
 * which the send says of itself (unheard.ts), so nothing is said of
 * them here.
 */
export function reach(
	message: Message,
	standing: Census,
	peer: Peer,
	read: Reader,
	refusal: Refusal,
	known: readonly string[] = [],
	lately: readonly string[] = [],
	kept: readonly string[] = [],
): { notes: string[]; reached: string[]; gone: string[] } {
	const everyone = standing.present;
	const reaching = everyone
		.filter((one) => one.session !== peer.session)
		.filter((one) => reaches(message, one, -1));
	const reached = reaching.flatMap((one) => told(one) ?? []);
	const homes = (list: readonly Presence[]) =>
		new Set(list.flatMap((one) => one.addresses.map(homeOf)));
	const there = homes(everyone);
	const ended = homes(standing.gone);
	const addressed = message.to.filter((group) => group.startsWith("@"));
	const gone = addressed
		.filter((group) => !there.has(group) && ended.has(group))
		.map((group) => group.slice(1));
	const unheard = unheardOf(addressed, standing).filter(
		(group) => !kept.includes(group),
	);
	const unknown = unheard
		.filter((group) => !known.includes(group) && !lately.includes(group))
		.map((group) => group.slice(1));
	// Heard from within the hour: its presence may only be missing for
	// a moment (send.ts, knownLately).
	const spoke = unheard
		.filter((group) => !known.includes(group) && lately.includes(group))
		.map((group) => group.slice(1));
	// The crossing mirror's sender never has a presence, and its hold
	// ends as it is answered, so it is never waited back for.
	const unseen = unheard
		.filter((group) => known.includes(group))
		.map((group) => group.slice(1))
		.filter((address) => address !== MACHINE_SENDER);
	// Waited on as though it were free to answer, it would hold its asker up.
	const waiting = everyone.flatMap((one) => {
		const address = told(one);
		if (
			one.session === peer.session ||
			address === undefined ||
			!one.addresses.some((each) => addressed.includes(homeOf(each)))
		) {
			return [];
		}
		if (one.wants) {
			// Its person has answered: it waits on them no longer.
			if (answered(one.wants)) return [];
			return [`${address} (${wantSaid(one.wants, (at) => clock({ at }))})`];
		}
		// A stub of a session past another link says no want, only that it
		// waits, so it is named with nothing of what it waits for.
		return stubWaits(one) ? [address] : [];
	});
	const idle = idleAddressed(message, everyone, peer, addressed, read);
	const refused = refusedNotes(
		everyone.filter(
			(one) =>
				one.session !== peer.session &&
				one.addresses.some((address) => addressed.includes(homeOf(address))),
		),
		refusal,
	);
	const notes = [
		reaching.length > 0
			? `It goes to ${peersNamed(reaching.map(told), false)}; mesh_read says when each has it.`
			: "No peer on the mesh is reached by it yet.",
		gone.length > 0
			? gone.length === 1
				? `${gone[0]} runs no session now: it ended, or is starting again. If it ended, this may never be read, so send what matters to a live peer.`
				: `${gone.join(", ")} run no session now: they ended, or are starting again. What any that ended is sent may never be read, so send what matters to a live peer.`
			: "",
		unknown.length > 0
			? `No peer goes by ${unknown.join(", ")}; one never will if the address is wrong.`
			: "",
		unseen.length > 0
			? `It is written to ${unseen.join(", ")}, which sent what this answers but shows no presence here now, so it is read only once ${unseen.length === 1 ? "that peer is back, and by nobody if it has ended" : "they are back, and by none of them that has ended"}.`
			: "",
		spoke.length > 0
			? `It is written to ${spoke.join(", ")}, which ${spoke.length === 1 ? "shows" : "show"} no presence here now but spoke within the hour, so it is read once ${spoke.length === 1 ? "that peer is back, and by nobody if it has ended" : "they are back, and by none of them that has ended"}.`
			: "",
		waiting.length > 0
			? `${waiting.join(" and ")} ${waiting.length === 1 ? "is waiting on its person, so it" : "are waiting on their people, so they"} may be slow to take this up.`
			: "",
		idle.length > 0 ? idleText(idle, message.intent) : "",
		...roomNotes(message, reaching, addressed),
		...ownWindows(message, everyone, peer, addressed, read),
		...refused,
	].filter(Boolean);
	return { notes, reached, gone };
}

/**
 * What a sender is told of each addressed peer that is its person's
 * own window, where a question or hold starts no turn
 * (lib/mesh/own-window.ts): that it is kept for the person to read,
 * and where to send it for an answer now: the person's path, naming
 * the steward that peer's presence names, unless that is the sender,
 * since a steward is never sent to itself. Never the orchestrator a
 * mark names above that window, which was offered first until 16
 * December. Nothing for news, which starts no
 * turn anywhere; nor for an answer to a question that window asked,
 * which it waits on and takes its turn for, though one answering its
 * news or its hold is kept as any other.
 */
function ownWindows(
	message: Message,
	everyone: readonly Presence[],
	peer: Peer,
	addressed: readonly string[],
	read: Reader,
): string[] {
	if (!["question", "hold"].includes(message.intent)) return [];
	const answered = message.re === undefined ? undefined : read(message.re);
	return everyone.flatMap((one) => {
		const address = told(one);
		if (
			address === undefined ||
			one.ownWindow !== true ||
			one.session === peer.session ||
			(answered?.intent === "question" &&
				one.addresses.includes(answered.from)) ||
			!one.addresses.some((each) => addressed.includes(homeOf(each)))
		) {
			return [];
		}
		const kept = `${address} is the person's own window: this starts no turn there and is read with their next line`;
		const own = (other: string | undefined) =>
			other !== undefined && peer.addresses.includes(other);
		// The person's path leads to their steward: never to the sender.
		if (own(one.stewardedBy)) return [`${kept}.`];
		const steward = one.stewardedBy ? ` (${one.stewardedBy})` : "";
		return [`${kept}; for an answer now send it to: person${steward}.`];
	});
}

/** How much of what a peer works on a sender is shown beside its address. */
const HOLDS_CHARS = 60;

/** How a sender is pointed at the one cell that holds what its news is about. */
const TO_WHO_HOLDS_IT =
	"mesh_send to: need, with about, reaches only the cell that holds what it is about";

/**
 * What a sender of news is told of where it is read as one line: a
 * peer past what its hour takes is spared news that bears on nothing
 * it holds (lib/mesh/damping.ts), and more addresses than news is put
 * to make it news to a group for each of them, which the sender is
 * shown with what each holds, so it can name the few it is for. On 15
 * December one cell sent the same line to 24 addresses 111 times, and
 * each of the 24 read each whole.
 *
 * News to repositories' groups and no other is one line to each peer
 * it reaches there and names nothing of, room or no room
 * (lib/mesh/attention.ts), so its sender is told who reads it so and
 * how the few whose work it changes read it whole, once for all of
 * them, a full one among them included.
 *
 * News put to a peer by address is never cut, so a peer over a bar on
 * it is helped only by its senders: one is told that the peer it names
 * is past what lets it work and reads this whole all the same. Not of
 * an answer, which that peer asked for. From 9 to 15 December four of
 * every five messages a cell read whole were ones it had not asked
 * for, most of them news sent to it by address.
 */
function roomNotes(
	message: Message,
	reaching: readonly Presence[],
	addressed: readonly string[],
): string[] {
	if (message.intent !== "fyi") return [];
	const now = Date.now();
	const named = (one: Presence) =>
		one.addresses.some((each) => addressed.includes(homeOf(each)));
	const byGroup = toRepositoriesAlone(message)
		? reaching.filter((one) => !isHomeTo(message, one.addresses))
		: [];
	const full = reaching
		.filter(
			(one) =>
				!byGroup.includes(one) &&
				!isPutTo(message, one.addresses) &&
				roomLeft(one.load, now) === 0,
		)
		.flatMap((one) => told(one) ?? []);
	const spelled = addressed.length > PUT_TO_MOST;
	const holds = reaching.filter(named).flatMap((one) => {
		const address = told(one);
		return address === undefined
			? []
			: [`${address}: ${cut(one.worksOn, HOLDS_CHARS)}`];
	});
	const over =
		message.re === undefined
			? reaching
					.filter(
						(each) =>
							isPutTo(message, each.addresses) &&
							overNow(each.load, now).length > 0,
					)
					.flatMap((each) => told(each) ?? [])
			: [];
	const one = full.length === 1;
	const sole = over.length === 1;
	const lone = byGroup.length === 1;
	return [
		byGroup.length > 0
			? `It goes to a repository's group and no other, so ${lone ? "the one peer it reaches there reads" : `the ${byGroup.length} peers it reaches there read`} it as one line unless its words bear on what ${lone ? "it holds" : "they hold"}. Put it by address to those whose work it changes, at most ${PUT_TO_MOST}, and they read it whole; ${TO_WHO_HOLDS_IT}.`
			: "",
		spelled
			? `It names ${addressed.length} addresses, more than the ${PUT_TO_MOST} that news is put to, so each takes it as news to a group: whole while its hour has room for it, one line past that. What each holds: ${holds.join("; ")}. Name only those it is for; ${TO_WHO_HOLDS_IT}.`
			: "",
		full.length > 0
			? `${full.join(" and ")} ${one ? "is" : "are"} past what ${one ? "its" : "their"} hour takes of news, so this reaches ${one ? "it" : "them"} as one line unless its words bear on what ${one ? "it holds" : "they hold"}${spelled ? "" : `; ${TO_WHO_HOLDS_IT}`}.`
			: "",
		over.length > 0
			? `${over.join(" and ")} ${sole ? "has" : "have"} been sent more this hour than lets a cell work. Put to ${sole ? "it" : "them"} by address, this is still read whole: send ${sole ? "it" : "them"} only what changes what ${sole ? "it does" : "they do"}.`
			: "",
	].filter(Boolean);
}

/** Words cut to `most` characters, on one line. */
function cut(words: string, most: number): string {
	const line = words.replace(/\s+/g, " ").trim();
	return line.length > most ? `${line.slice(0, most - 1)}…` : line;
}

/**
 * The idle peers an fyi or finding is addressed to that it starts no
 * turn for. On 9 November builders sat idle on fyis their orchestrator
 * meant them to act on, since a note waits for a turn something else
 * starts (lib/mesh/attention.ts). An idle orchestrator acts on what a
 * session it leads sends, so it is left out, as is a peer waiting on
 * its person, which the note before says already, and one whose own
 * question this answers, which takes its turn however it is sent.
 */
function idleAddressed(
	message: Message,
	everyone: readonly Presence[],
	peer: Peer,
	addressed: readonly string[],
	read: Reader,
): string[] {
	if (message.intent !== "fyi" && message.intent !== "finding") return [];
	const asked = message.re === undefined ? undefined : read(message.re);
	const asker = asked?.intent === "question" ? asked.from : undefined;
	return everyone.flatMap((one) => {
		const address = told(one);
		if (
			address === undefined ||
			one.session === peer.session ||
			one.busy ||
			one.wants ||
			stubWaits(one) ||
			(asker !== undefined && one.addresses.includes(asker)) ||
			!one.addresses.some((each) => addressed.includes(homeOf(each)))
		) {
			return [];
		}
		return [address];
	});
}

/**
 * Whether `one` is a stub of a session past another machine's link that
 * says it waits on its person. A stub says no want, only a state, and
 * the waiting note names it; one paused, parked or in a state this
 * harness doesn't know takes up an fyi no sooner than an idle one, so it
 * is named with those.
 */
function stubWaits(one: Presence): boolean {
	return one.relayedFrom !== undefined && one.state === "waiting";
}

/** Why an fyi or finding to idle peers waits, and what would wake them. */
function idleText(idle: readonly string[], intent: string): string {
	const one = idle.length === 1;
	const names = idle.join(" and ");
	return `${names} ${one ? "is" : "are"} idle, and ${intent === "fyi" ? "an fyi" : "a finding"} starts no turn, so ${one ? "it reads" : "they read"} this only when something else starts ${one ? "its" : "their"} next. Send a question if ${one ? "it" : "they"} should act on it now.`;
}
