/**
 * What flows to a session, read for the session itself: how long
 * nothing has been written to it, against the stretch its mission
 * sets, what holds it meanwhile, and which cells are live on its
 * mission.
 *
 * Joel, 16 December 2026: «the same with knowing when cell death
 * should happen outside of a cell obviously completing its mission»,
 * and of cells kept to keep the others in check: «those won't scale».
 * Until then a cell that had not finished ended only by a lead's
 * order or a hand, and a hand pass of 126 sessions two days before
 * found the web on a mission the right knower for eleven of eighteen
 * ends, with nothing telling it. A fungus empties the hyphae no food
 * flows through and moves what they held to its growing tips: the end
 * is sensed where the flow stops. So a session at rest past its
 * stretch, with nothing holding it, is told so by the harness it runs
 * on, with the cells of its own mission named, and what it does then
 * is its own: nothing here ends anything.
 *
 * Quiet is not dead. A session that names a wait, has a row waiting
 * on the person, has a question open either way or says what it waits
 * on in its strip is held, and is never told it starves. A mission
 * that stands by design (keeper, owner, lead) sets no stretch at all.
 * Each telling doubles the stretch the next one takes, until something
 * from outside is written to the session, so a cell that stays is
 * asked less and less.
 *
 * The words are fixed sentences that only counts, hours and addresses
 * of an address's shape fill, as a session's own reading is
 * (own-reading.ts), and each telling is one line of a record, a file a
 * UTC day, which a measure reads and nothing acts on.
 */

import {
	appendFileSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { automatedHeader, automatedReasonOf } from "../internal/automated.ts";
import { stateDir } from "../internal/paths.ts";
import { isRecord } from "../internal/record.ts";
import { isAddress, readsNoAnswer } from "./address.ts";
import type { Message } from "./message.ts";
import type { Presence } from "./presence.ts";
import { questChainOf } from "./quest-chain.ts";
import { unanswered } from "./unanswered.ts";

/** The stretch a mission sets where it states none, in hours. */
export const STRETCH_HOURS = 24;

/** The longest stretch a mission may state, in hours: thirty days. */
export const MOST_STRETCH_HOURS = 720;

/** The front matter field a quest states its stretch in, in hours. */
export const STRETCH_FIELD = "fallow-after";

/** The most cells of its mission a telling names by address. */
export const MOST_WEB_NAMED = 4;

/** The most bytes a line of the record takes, its break counted. */
const MOST_LINE_BYTES = 1024;

const HOUR_MS = 60 * 60_000;

/**
 * The shortest quiet that reads as a sign, and the stretch a session
 * is held to once its web gives a sign of its end ({@link FlowSigns}).
 */
export const SHORTEST_STRETCH_MS = HOUR_MS;

/** Why the block was sent, as its header says it. */
export const FLOW_REASON =
	"a reading of what flows to this session. Nobody wrote it and it orders nothing";

/** What holds a session, so that quiet is no sign of its end. */
export interface FlowHolds {
	/** Waits it names on the mesh that have not lapsed. */
	readonly waits: number;
	/** What its quest has waiting on the person. */
	readonly rows: number;
	/** Questions put to it and unanswered. */
	readonly questions: number;
	/** Questions it put that nobody has answered. */
	readonly asked: number;
	/** Whether its strip says what it waits on. */
	readonly waitingOn: boolean;
}

/**
 * What a session's web says of its end beside quiet, each read from a
 * record: the hypha it works on or one above it sealed, the cell that
 * asked for its work ended, and other cells live on its own hypha. The
 * first two cut its stretch to {@link SHORTEST_STRETCH_MS}, since the
 * need it came to be for is gone; a twin is said and cuts nothing,
 * since two sessions on one hypha are as often the person's two
 * windows.
 */
export interface FlowSigns {
	/** The sealed hypha, by its tag, and whether it is the session's own. */
	readonly movedOn?: { readonly hypha: string; readonly own: boolean };
	/** The address of its asker, where that cell's presence names an end. */
	readonly askerEnded?: string;
	/** The cells live on its own hypha, by address. */
	readonly twins: readonly string[];
}

/** A telling's signs as its line keeps them, by kind. */
export type SignKind = "moved-on" | "asker-ended" | "twin";

/** What flows to a session, as counted at one moment. */
export interface OwnFlow {
	/** How long nothing has been written to it, in milliseconds. */
	readonly quietMs: number;
	/**
	 * The stretch its mission sets, in milliseconds, or nothing for a
	 * mission that stands by design.
	 */
	readonly stretchMs: number | undefined;
	/** How often it was told since something came from outside. */
	readonly told: number;
	readonly holds: FlowHolds;
	/** The cells live on its mission, by address, nearest first. */
	readonly web: readonly string[];
	/** How many things its quest's record holds open. */
	readonly open: number;
	/** What its web says of its end; left out, it says nothing. */
	readonly signs?: FlowSigns;
}

/** A count as it is said and kept: a whole number, nought or more. */
function whole(count: number): number {
	return Number.isFinite(count) && count > 0 ? Math.trunc(count) : 0;
}

/**
 * The stretch a quest's front matter states, in milliseconds: its
 * `fallow-after` in hours where that is a whole number from one to
 * {@link MOST_STRETCH_HOURS}, and {@link STRETCH_HOURS} otherwise.
 * Nothing for a mission that `stands` by design.
 */
export function stretchOf(
	extra: Record<string, unknown> | undefined,
	stands: boolean,
): number | undefined {
	if (stands) return undefined;
	const stated = extra?.[STRETCH_FIELD];
	const hours =
		typeof stated === "number" &&
		Number.isSafeInteger(stated) &&
		stated >= 1 &&
		stated <= MOST_STRETCH_HOURS
			? stated
			: STRETCH_HOURS;
	return hours * HOUR_MS;
}

/** How many things hold `holds`' session, each kind counted once. */
export function heldBy(holds: FlowHolds): number {
	return (
		(whole(holds.waits) > 0 ? 1 : 0) +
		(whole(holds.rows) > 0 ? 1 : 0) +
		(whole(holds.questions) > 0 ? 1 : 0) +
		(whole(holds.asked) > 0 ? 1 : 0) +
		(holds.waitingOn ? 1 : 0)
	);
}

/** The most doublings a stretch takes, so no shift runs past a number. */
const MOST_DOUBLINGS = 16;

/**
 * How long `flow`'s session must be quiet before it is told again:
 * its stretch, doubled for each telling since something came from
 * outside. Nothing where its mission sets no stretch.
 */
export function stretchNow(
	flow: Pick<OwnFlow, "stretchMs" | "told" | "signs">,
): number | undefined {
	if (flow.stretchMs === undefined || !(flow.stretchMs > 0)) return undefined;
	const stretch = cutBy(flow.signs)
		? Math.min(flow.stretchMs, SHORTEST_STRETCH_MS)
		: flow.stretchMs;
	return stretch * 2 ** Math.min(whole(flow.told), MOST_DOUBLINGS);
}

/** The sealed hypha `signs` names, where its tag has an address's shape. */
const sealedIn = (signs: FlowSigns | undefined) =>
	signs?.movedOn !== undefined && isAddress(signs.movedOn.hypha)
		? signs.movedOn
		: undefined;

/** The ended asker `signs` names, where it has an address's shape. */
const endedIn = (signs: FlowSigns | undefined) =>
	signs?.askerEnded !== undefined && isAddress(signs.askerEnded)
		? signs.askerEnded
		: undefined;

/** Whether `signs` cut a stretch: a hypha sealed or an asker ended. */
function cutBy(signs: FlowSigns | undefined): boolean {
	return sealedIn(signs) !== undefined || endedIn(signs) !== undefined;
}

/** The kinds of sign `signs` holds, in the order they are said. */
function signKinds(signs: FlowSigns | undefined): SignKind[] {
	return [
		...(sealedIn(signs) === undefined ? [] : ["moved-on" as const]),
		...(endedIn(signs) === undefined ? [] : ["asker-ended" as const]),
		...((signs?.twins ?? []).some(isAddress) ? ["twin" as const] : []),
	];
}

/**
 * Whether `flow` reads as starving: quiet for its stretch as it now
 * stands, with nothing holding it. Never for a mission that sets no
 * stretch.
 */
export function starving(flow: OwnFlow): boolean {
	const stretch = stretchNow(flow);
	return (
		stretch !== undefined && flow.quietMs >= stretch && heldBy(flow.holds) === 0
	);
}

const QUEST_GROUP = "#quest/";

/**
 * The cells live on a session's mission, by the address each signs
 * with, nearest first: those on its own quest, then on a quest above
 * it, the nearest above first, then on one under it, then the cell
 * its record names as asker. `own` is the
 * session's quest group, as `#quest/a/b`; a peer is kin where the quest
 * group its own work puts it in is that group, opens it or is opened
 * by it, never by a group it only joined to hear (quest-chain.ts
 * reads a cell's chain). Nobody is kin to a session on no
 * quest but its asker. `others` holds every peer but the session
 * itself that is there to read a message ({@link thereToRead}).
 */
export function webOf(
	own: { readonly questGroup: string | undefined; readonly asker?: string },
	others: readonly Pick<
		Presence,
		"addresses" | "groups" | "joined" | "quest"
	>[],
): string[] {
	const same: string[] = [];
	const above: { address: string; levels: number }[] = [];
	const under: string[] = [];
	const asked: string[] = [];
	for (const other of others) {
		const address = other.addresses[0];
		if (address === undefined || !isAddress(address)) continue;
		const chain = questChainOf(other);
		const kin = kinship(
			own.questGroup,
			chain.length === 0 ? [] : [`${QUEST_GROUP}${chain.join("/")}`],
		);
		if (kin === "same") same.push(address);
		else if (kin === "under") under.push(address);
		else if (kin !== undefined) above.push({ address, levels: kin });
		else if (own.asker !== undefined && other.addresses.includes(own.asker)) {
			asked.push(address);
		}
	}
	above.sort((one, other) => one.levels - other.levels);
	return [
		...new Set([
			...same,
			...above.map((one) => one.address),
			...under,
			...asked,
		]),
	];
}

/**
 * The peers among `everyone` that are there to read what the session
 * `self` puts to them: not itself, not ended, parked or paused, and
 * live where `live` says which sessions are, so a crashed cell's
 * presence, which names no end, stands in for nobody.
 */
export function thereToRead<
	One extends Pick<Presence, "session" | "ended" | "state">,
>(
	everyone: readonly One[],
	self: string,
	live?: (session: string) => boolean,
): One[] {
	return everyone.filter(
		(other) =>
			other.session !== self &&
			other.ended === undefined &&
			(live?.(other.session) ?? true) &&
			other.state !== "parked" &&
			other.state !== "paused",
	);
}

/**
 * The cells among `others` on the very hypha of the session whose
 * quest group is `own`, by address: its twins, never one above or
 * under it. `others` is as {@link webOf} takes it.
 */
export function twinsOf(
	own: string | undefined,
	others: readonly Pick<
		Presence,
		"addresses" | "groups" | "joined" | "quest"
	>[],
): string[] {
	const twins = others.flatMap((other) => {
		const address = other.addresses[0];
		const chain = questChainOf(other);
		const same =
			chain.length > 0 &&
			kinship(own, [`${QUEST_GROUP}${chain.join("/")}`]) === "same";
		return same && address !== undefined && isAddress(address) ? [address] : [];
	});
	return [...new Set(twins)];
}

/**
 * Whether the cell going by `asker` has ended, as `everyone`'s
 * presences say it: one of them goes by that address and names an
 * end, and none that goes by it stands without one. A cell no
 * presence names is not known to have ended, and nothing is said.
 */
export function askerEnded(
	everyone: readonly Pick<Presence, "addresses" | "ended">[],
	asker: string | undefined,
): boolean {
	if (asker === undefined) return false;
	const its = everyone.filter((one) => one.addresses.includes(asker));
	return its.length > 0 && its.every((one) => one.ended !== undefined);
}

/** The quest group among `groups`, as a peer's work puts it in one. */
export function questGroupIn(groups: readonly string[]): string | undefined {
	return groups.find((group) => group.startsWith(QUEST_GROUP));
}

/**
 * How many questions among `messages` the session going by `own`
 * addresses put that nobody it asked has answered: the open questions
 * the mesh counts (unanswered.ts), so none older than two hours.
 * `aliases` gives every address a peer goes by, from any one of them.
 */
export function askedUnanswered(
	messages: readonly Message[],
	aliases: (address: string) => readonly string[],
	own: readonly string[],
	now: number,
): number {
	const mine = new Set(own);
	return unanswered(messages, aliases, now).filter(({ message }) =>
		mine.has(message.from),
	).length;
}

/**
 * How a peer in `groups` is kin to the quest group `own`, or not: on
 * the same quest, on one under it, or on one above it by so many
 * levels.
 */
function kinship(
	own: string | undefined,
	groups: readonly string[],
): "same" | "under" | number | undefined {
	if (own === undefined || !own.startsWith(QUEST_GROUP)) return undefined;
	let kin: "under" | number | undefined;
	for (const group of groups) {
		if (!group.startsWith(QUEST_GROUP)) continue;
		if (group === own) return "same";
		if (own.startsWith(`${group}/`)) {
			const levels = own.slice(group.length).split("/").length - 1;
			kin = typeof kin === "number" ? Math.min(kin, levels) : levels;
		} else if (group.startsWith(`${own}/`) && kin === undefined) {
			kin = "under";
		}
	}
	return kin;
}

/** A stretch of time in whole hours, at least one. */
function hoursOf(ms: number): number {
	return Math.max(1, Math.floor(whole(ms) / HOUR_MS));
}

const hoursSaid = (hours: number) =>
	hours === 1 ? "1 hour" : `${hours} hours`;

/** One thing, one and another, or a list closed by «and». */
function together(parts: readonly string[]): string {
	if (parts.length < 2) return parts.join("");
	return `${parts.slice(0, -1).join(", ")} and ${parts.at(-1)}`;
}

/** What holds it, or that nothing does, as the second sentence says it. */
function holdsSaid(holds: FlowHolds): string {
	const named = [
		whole(holds.waits) > 0 && `names ${whole(holds.waits)} of its waits`,
		whole(holds.rows) > 0 &&
			`has ${whole(holds.rows)} of its rows waiting on the person`,
		whole(holds.questions) > 0 &&
			`has ${whole(holds.questions)} of the questions put to it unanswered`,
		whole(holds.asked) > 0 &&
			`has ${whole(holds.asked)} of its own questions unanswered`,
		holds.waitingOn && "says in its strip what it waits on",
	].filter((one) => one !== false);
	return named.length === 0
		? "It names no wait, has nothing waiting on the person, no question open either way and no line in its strip saying what it waits on."
		: `It ${together(named)}.`;
}

/** The cells live on its mission, four named at the most. */
function webSaid(web: readonly string[]): string {
	const shown = web.filter(isAddress).slice(0, MOST_WEB_NAMED);
	if (shown.length === 0) return "No cell is live on its mission.";
	const more = web.length - shown.length;
	return `Cells live on its mission: ${together([...shown, ...(more > 0 ? [`${more} more`] : [])])}.`;
}

/** What its web says of its end, a sentence a sign, none where none stands. */
function signsSaid(signs: FlowSigns | undefined): string[] {
	const sealed = sealedIn(signs);
	const ended = endedIn(signs);
	const twins = (signs?.twins ?? []).filter(isAddress).slice(0, MOST_WEB_NAMED);
	return [
		...(sealed === undefined
			? []
			: [
					sealed.own
						? `Its own hypha, ${sealed.hypha}, is sealed.`
						: `The hypha above its own, ${sealed.hypha}, is sealed: the work it branched from has ended.`,
				]),
		...(ended === undefined
			? []
			: [`The cell its record names as asker, ${ended}, has ended.`]),
		...(twins.length === 0
			? []
			: [
					`${twins.length === 1 ? "Another cell is" : "Other cells are"} live on its own hypha: ${together(twins)}.`,
				]),
	];
}

/** The stretch as the first line says it: its mission's, or cut by a sign. */
function stretchSaid(flow: OwnFlow): string {
	const stretch = stretchNow(flow);
	if (stretch === undefined) return "";
	const cut = stretch < (stretchNow({ ...flow, signs: undefined }) ?? 0);
	return cut
		? ` The stretch its mission sets is cut to ${hoursSaid(hoursOf(stretch))} by the signs below.`
		: ` The stretch its mission sets stands at ${hoursSaid(hoursOf(stretch))}.`;
}

/**
 * A flow reading as it is said to a starving session: the header,
 * then each sentence on a line of its own. It names the one road by
 * which a cell that has not finished ends itself, since no other is
 * the cell's, and orders nothing.
 */
export function ownFlowSaid(flow: OwnFlow): string {
	return [
		automatedHeader(FLOW_REASON),
		`Nothing has been written to this session for ${hoursSaid(hoursOf(flow.quietMs))}: no line of the person's, no message put to it and no turn of its own.${stretchSaid(flow)}`,
		holdsSaid(flow.holds),
		webSaid(flow.web),
		...signsSaid(flow.signs),
		`Things its hypha's record holds open: ${whole(flow.open)}.`,
		"What it does on reading this is its own. A cell that still has work does it, or names what it waits on. A cell that has none ends itself with mesh_end on its own address (tool_search declares it where it is not yet), which first puts what it holds to the cells live on its mission, or to the network as a need where none is. Answer from what this session holds; run no search.",
	].join("\n");
}

/** Whether `text` opens as a flow reading does. */
export function isFlowSaid(text: string): boolean {
	return automatedReasonOf(text) === FLOW_REASON;
}

/** One telling of a flow reading, as the record keeps it. */
export interface FlowLine {
	readonly kind: "fallow";
	/** The session's id, as its log and its necromass carry it. */
	readonly session: string;
	/** The address the session signs with. */
	readonly cell: string;
	/** When it was said: a UTC ISO time with seconds and a «Z». */
	readonly at: string;
	/** Whole hours nothing was written to it. */
	readonly quiet_hours: number;
	/** Whole hours of the stretch it was held to. */
	readonly stretch_hours: number;
	/** How often it was told before, since something came from outside. */
	readonly told: number;
	/** How many cells were live on its mission. */
	readonly web: number;
	readonly open: number;
	/** The signs its web gave of its end, by kind; left out where none. */
	readonly signs?: readonly SignKind[];
}

/** The latest and earliest time a date holds, in milliseconds. */
const MOST_TIME = 8.64e15;

/**
 * The line a starving `flow` said to `said.session` at `said.at` is
 * kept as, or no line where the flow is not starving or the time is
 * one no date holds.
 */
export function flowLine(
	flow: OwnFlow,
	said: {
		readonly session: string;
		readonly cell: string;
		/** When, in milliseconds. */
		readonly at: number;
	},
): FlowLine | undefined {
	const stretch = stretchNow(flow);
	if (stretch === undefined || !starving(flow)) return undefined;
	if (!Number.isFinite(said.at) || Math.abs(said.at) > MOST_TIME) {
		return undefined;
	}
	return {
		kind: "fallow",
		session: said.session,
		cell: said.cell,
		at: new Date(said.at).toISOString(),
		quiet_hours: hoursOf(flow.quietMs),
		stretch_hours: hoursOf(stretch),
		told: whole(flow.told),
		web: flow.web.length,
		open: whole(flow.open),
		...(signKinds(flow.signs).length === 0
			? {}
			: { signs: signKinds(flow.signs) }),
	};
}

/**
 * Where this machine keeps its fallow record: the readings said to
 * its sessions and the ends they made of themselves, a file a UTC day.
 * The folder, the line's kind and the bus ask say «fallow», not
 * «flow», which already names what a machine opens between two realms
 * (lib/mesh/flow.ts).
 */
export function flowFolder(): string {
	return stateDir("fallow");
}

/** The file of `dir` a line said at `at` is kept in: its UTC day's. */
export function flowFile(dir: string, at: string): string {
	return join(dir, `${at.slice(0, "2026-12-16".length)}.jsonl`);
}

/**
 * Append `line` to its day's file in `dir`, made where it is missing,
 * as one write of the whole line, since every session on a machine
 * shares the file. Whether it was kept: not where it would run past
 * the bound or the file can't be written, and what is not kept is not
 * said.
 */
export function keepFlow<Line extends { readonly at: string }>(
	dir: string,
	line: Line,
): boolean {
	const text = `${JSON.stringify(line)}\n`;
	if (Buffer.byteLength(text, "utf8") > MOST_LINE_BYTES) return false;
	try {
		mkdirSync(dir, { recursive: true });
		appendFileSync(flowFile(dir, line.at), text);
		return true;
	} catch {
		// A folder that can't be written keeps no line, and the caller
		// says nothing: none is said that the record doesn't hold.
		return false;
	}
}

/** What a session's log says of its flow. */
export interface LogFlow {
	/** When its newest entry was written, in milliseconds. */
	readonly lastAt: number | undefined;
	/** How many flow readings it was told since something came from outside. */
	readonly told: number;
}

/** The text a message entry carries, its parts joined. */
function textOf(content: unknown): string {
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return "";
	return content
		.map((part) =>
			isRecord(part) && typeof part.text === "string" ? part.text : "",
		)
		.join("");
}

/**
 * The custom messages that bring a session work, as the harness names
 * them (extensions/mesh-workflow/delivery.ts, extensions/job-workflow/
 * outbox.ts): a peer's word, a digest of several and a background
 * command's result. The mesh hands a peer's word to pi as one of
 * these, never as a user's message.
 */
const BRINGS_WORK = new Set(["mesh", "mesh-glances", "job-results"]);

/**
 * Whether the custom message `entry` brought work to the session
 * going by `own` addresses. A delivery of the mesh's does only where
 * one of its messages was put to the session: to an address of its
 * own or to a hypha's group, and by a cell, not under a machine's or
 * a node's own name, save a line a node said for a program, which is
 * that program's word to the cell. That goes by the name alone: a log is read long
 * after a node could vouch for a line (node-word.ts), and a name
 * written falsely only leaves a word out of a reading that orders
 * nothing. A word put to a group at large is written to
 * the log of every member, at rest or not, and on 16 December 2026 a
 * repository's group heard a landing every minute or two (242 of
 * the 470 words the logs of one machine's 40 sessions held), so a
 * session in one never read as quiet for an hour, let alone a day.
 * A delivery that can't be read as messages counts, as does every
 * one where `own` is not given: quiet is never taken for more than
 * the log shows.
 */
export function broughtWork(
	entry: Record<string, unknown>,
	own: readonly string[] | undefined,
): boolean {
	if (!BRINGS_WORK.has(String(entry.customType))) return false;
	if (own === undefined || entry.customType !== "mesh") return true;
	const details = entry.details;
	const messages =
		isRecord(details) && Array.isArray(details.messages)
			? details.messages
			: [];
	if (messages.length === 0) return true;
	const homes = new Set(own.map((address) => `@${address}`));
	return messages.some((one) => {
		if (!isRecord(one) || !Array.isArray(one.to)) return true;
		if (typeof one.from === "string" && readsNoAnswer(one.from, one.program))
			return false;
		return one.to.some(
			(to) =>
				typeof to === "string" && (homes.has(to) || to.startsWith(QUEST_GROUP)),
		);
	});
}

/**
 * What the `entries` of a session's branch say of its flow: when the
 * newest message or word that brings work was written (never a note
 * the harness keeps for itself, as a reload's, which would start a
 * starving session's stretch again with nothing having reached it),
 * and how many flow readings stand after the last
 * thing written to it from outside, which is any user's message that
 * is no flow reading (a line of the person's, or a turn the harness
 * started) and any custom message that brings work, as a peer's word
 * put to one of its `own` addresses does (`broughtWork`).
 */
export function flowInLog(
	entries: readonly unknown[],
	own?: readonly string[],
): LogFlow {
	let lastAt: number | undefined;
	let told = 0;
	let counting = true;
	for (let at = entries.length - 1; at >= 0; at--) {
		const entry = entries[at];
		if (!isRecord(entry)) continue;
		const flows =
			entry.type === "message" ||
			(entry.type === "custom_message" && broughtWork(entry, own));
		if (flows && lastAt === undefined && typeof entry.timestamp === "string") {
			const stamped = Date.parse(entry.timestamp);
			if (Number.isFinite(stamped)) lastAt = stamped;
		}
		if (!counting) {
			if (lastAt !== undefined) break;
			continue;
		}
		if (entry.type === "custom_message") {
			if (broughtWork(entry, own)) counting = false;
			continue;
		}
		const message = entry.type === "message" ? entry.message : undefined;
		if (!isRecord(message) || message.role !== "user") continue;
		if (isFlowSaid(textOf(message.content))) told += 1;
		else counting = false;
	}
	return { lastAt, told };
}

/** How long a machine leaves between two sessions it tells. */
export const PACE_MS = 5 * 60_000;

/** How a turn taken in the shared folder is named, before its pace's number. */
const TURN = "turn-";

/** When the turn kept as `file` was taken, or long ago where it says none. */
function takenAt(file: string): number {
	try {
		const at = Number(readFileSync(file, "utf8").trim());
		return Number.isFinite(at) ? at : 0;
	} catch {
		// No such turn.
		return 0;
	}
}

/**
 * Take a turn to tell a session, in the folder `dir` every session of
 * the machine shares: whether one was free. A turn is a file named for
 * its pace, made only where none stands, so two sessions looking in
 * one pace never both take it, and it holds when it was taken, so a
 * session in the next pace waits out the gap: a pace is the least
 * time between two tellings, not a window of the clock. Turns older
 * than the one before are cleared. No turn is had where the folder
 * can't be written, so nothing is told unpaced.
 */
export function takeTurn(dir: string, now: number): boolean {
	const pace = Math.floor(now / PACE_MS);
	const before = takenAt(join(dir, `${TURN}${pace - 1}`));
	if (now - before < PACE_MS) return false;
	try {
		mkdirSync(dir, { recursive: true });
		writeFileSync(join(dir, `${TURN}${pace}`), `${now}\n`, { flag: "wx" });
	} catch {
		// Taken by another session this pace, or a folder that can't be
		// written: either way this session tells nothing now.
		return false;
	}
	try {
		for (const name of readdirSync(dir)) {
			const taken = Number(name.slice(TURN.length));
			if (name.startsWith(TURN) && taken < pace - 1) {
				rmSync(join(dir, name), { force: true });
			}
		}
	} catch {
		// Older turns left standing cost a few small files and no telling.
	}
	return true;
}
