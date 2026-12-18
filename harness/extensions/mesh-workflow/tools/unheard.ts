/**
 * Why a send leaves out the addresses no presence holds: what stands
 * of each the records know as a cell's (lib/mesh/known-cell.ts), and
 * for one no record knows, that nobody in this realm goes by it.
 *
 * Such a send is refused and not written to be held: a cell whose
 * machine is only out of reach is written to as any peer is for as
 * long as its presence is kept here (lib/mesh/liveness.ts), and one
 * that spoke within
 * the hour is written to and read when it is back (send.ts,
 * knownLately). An address reaches this refusal once neither holds,
 * so nothing says a session will ever read what is written to it, and
 * a sender that took such a line as sent waited on its answer
 * (2026-11-01). Refused, it is the tool's error, and its words name
 * the live cell to send to in its place.
 *
 * A record is looked for where a recall looks: the hyphae's folder on
 * this machine, and this machine's node, asked the tag as a recall
 * asks a need's words and for no longer than a lost need's refusal
 * waits on the records.
 *
 * A finding refused for one such cell alone is not left there: it
 * goes on by itself the way the refusal names
 * (lib/mesh/finding-goes-on.ts), to the other cells showing a presence
 * on that cell's hypha, or with none, to a need about the hypha. What
 * goes on is a send of its own, so everything a send refuses is
 * refused of it too. It answers no question its reader asked this
 * peer, since the sender named another cell, and a need put so starts
 * no cell, since the sender never said what it is about: a finding
 * written to a cell long ended would otherwise start one to read it.
 */

import { isMachineName } from "../../../lib/internal/machine/machine.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { ROWS_MOST } from "../../../lib/mesh/chemosense.ts";
import {
	type GoesOn,
	goesOn,
	sentOnLead,
	wentOnSaid,
} from "../../../lib/mesh/finding-goes-on.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import {
	type CellAsker,
	hyphaOfTag,
	type KnownCell,
	knownCellSaid,
} from "../../../lib/mesh/known-cell.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { type Answer, answer, type Local } from "./local.ts";
import { NEED_WAIT_MS } from "./recall.ts";
import { farOf } from "./recall-far.ts";
import type { SendParams } from "./send.ts";

/** What of the session a look for a known cell acts through. */
type Looking = Pick<
	Local,
	| "peer"
	| "quests"
	| "chemosense"
	| "goneElsewhere"
	| "machineStands"
	| "flows"
	| "leftOut"
>;

/** An address that is a hypha's tag, which alone a hypha's id can end in. */
const TAG = /^[A-Z0-9]{6}$/;

/** `asked`, or nothing once `withinMs` has passed or it fails. */
function within<T>(
	asked: Promise<T>,
	withinMs: number,
): Promise<T | undefined> {
	let timer: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<undefined>((resolve) => {
		timer = setTimeout(() => resolve(undefined), withinMs);
	});
	return Promise.race([asked.catch(() => undefined), late]).finally(() =>
		clearTimeout(timer),
	);
}

/**
 * What the records know of `address`, which no presence holds: its
 * hypha's record here, or the one a node names where none is here,
 * and the machine its session was last on: the node's word of where
 * it went, or the record's newest session's where that started since
 * or no node says; and with the node's word, the carry it says the
 * session was let go in, where that names a machine; and what that
 * session's last presence said, an end or a link that dropped, and
 * the cell a record names as asking for it, the sender apart. Nothing
 * where no record knows it. The node is asked
 * the tag itself and for every row it gives, since a hypha that only
 * says the tag may be named before the one that goes by it. The
 * node is waited on for what is left of {@link NEED_WAIT_MS} once the
 * folder is read, however many things it is asked.
 */
export async function knownCell(
	at: Looking,
	address: string,
	present: readonly Presence[],
): Promise<KnownCell | undefined> {
	const until = Date.now() + NEED_WAIT_MS;
	const here =
		at.quests === undefined ? undefined : await hyphaOfTag(at.quests, address);
	const left = Math.max(0, until - Date.now());
	const gone = at.goneElsewhere?.(address);
	const since = gone !== undefined && (here?.ranAt ?? 0) > gone.at;
	const from = since ? undefined : gone?.machine;
	const went = isMachineName(from);
	const machine = went ? from : here?.machine;
	const carried =
		went && isMachineName(gone?.carrying?.to) ? gone?.carrying : undefined;
	const [far, stands] = await Promise.all([
		here === undefined && TAG.test(address)
			? within(farOf(at, [address.toLowerCase()], ROWS_MOST, left), left)
			: undefined,
		machine === undefined || at.machineStands === undefined
			? undefined
			: within(at.machineStands(machine, left), left),
	]);
	const named = far?.rows.find(({ row }) => row.quest.endsWith(`-${address}`));
	const hypha =
		here ??
		(named === undefined
			? undefined
			: {
					id: named.row.quest,
					...(named.row.title === undefined ? {} : { title: named.row.title }),
				});
	if (hypha === undefined && gone === undefined) return undefined;
	const mine = new Set(at.peer.addresses);
	const last = went ? gone?.last : undefined;
	const asker: CellAsker | undefined =
		hypha !== undefined && "asker" in hypha && hypha.asker !== undefined
			? { address: hypha.asker, by: "record" }
			: last?.startedBy === undefined
				? undefined
				: { address: last.startedBy, by: "node" };
	const on =
		hypha === undefined
			? []
			: present
					.filter((one) => one.quest === hypha.id)
					.flatMap((one) => one.addresses.slice(0, 1))
					.filter((other) => !mine.has(other));
	return {
		address,
		...(hypha === undefined ? {} : { hypha }),
		...(here === undefined && named !== undefined
			? { keptOn: named.machine }
			: {}),
		...(machine === undefined ? {} : { machine, went }),
		...(stands === undefined ? {} : { stands }),
		...(carried === undefined ? {} : { carried }),
		...(last?.ended === undefined ? {} : { endedAt: last.ended }),
		...(last?.unreachableSince === undefined || last.ended !== undefined
			? {}
			: { quietSince: last.unreachableSince }),
		...(asker === undefined ||
		asker.address === address ||
		mine.has(asker.address)
			? {}
			: { asker }),
		on,
	};
}

/** Why a send leaves out addresses no record knows either. */
function nobodyText(unheard: readonly string[], flows: readonly string[]) {
	const names = unheard.map((group) => group.slice(1)).join(" or ");
	const elsewhere =
		flows.length > 0
			? `. This realm's node lets it send to ${flows.join(" and ")}: if it is meant for a session there, send it again with realm set to that realm.`
			: "; tell the person in your reply what it was for if it is meant for another realm.";
	return `no session in this realm goes by ${names}, there or ended. Realms are kept apart, so a session in another realm can't be reached from here, and a mistyped address reaches nobody. mesh_groups lists who is here${elsewhere}`;
}

/**
 * Why a send leaves out `unheard`, the homes no presence holds: each
 * the records know as a cell's said as it stands, and the rest as
 * addresses nobody in this realm goes by. The cells known are told to
 * the session's `leftOut`, where it has one.
 */
export async function unheardText(
	at: Looking,
	unheard: readonly string[],
	present: readonly Presence[],
): Promise<string> {
	const looked = await Promise.all(
		unheard.map(async (home) => ({
			home,
			known: await knownCell(at, home.slice(1), present),
		})),
	);
	const nobody = looked
		.filter(({ known }) => known === undefined)
		.map(({ home }) => home);
	at.leftOut?.(looked.flatMap(({ known }) => (known ? [known] : [])));
	const flows = nobody.length > 0 ? ((await at.flows?.()) ?? []) : [];
	return [
		...looked.flatMap(({ known }) => (known ? [knownCellSaid(known)] : [])),
		...(nobody.length > 0 ? [nobodyText(nobody, flows)] : []),
	].join(" And ");
}

/** mesh_send as a session's tool calls it. */
type Send = (at: Local, params: SendParams) => Promise<Answer>;

/** Whether a send is a finding of its own, which answers and replaces nothing. */
function isBareFinding(params: SendParams): boolean {
	return (
		params.intent === "finding" &&
		!params.re &&
		!params.supersedes &&
		params.notMine === undefined
	);
}

/** The words an answer says. */
const textOf = (answered: Answer): string => answered.content[0]?.text ?? "";

/** What an answer says of its send beside its words. */
function detailsOf(answered: Answer): Record<string, unknown> {
	const details: unknown = answered.details;
	return isRecord(details) ? details : {};
}

/** Whether an answer says its message was written. */
const wasSent = (answered: Answer): boolean =>
	detailsOf(answered).sent === true;

/** How many homes an answer says it refused to write to. */
function refusedOf(answered: Answer): number {
	const { refused } = detailsOf(answered);
	return Array.isArray(refused) ? refused.length : 0;
}

/** What a need put for a finding says where it found no cell. */
const STARTS_NO_CELL =
	"A need the mesh puts for a finding starts no cell: put one yourself, with about in your own words, where a cell should hold it.";

/**
 * The finding sent where `on` says, opening with why it came. A need
 * about the finding's own words is found by its text, so that goes as
 * it was written: the opening's words would be read as its work. A
 * need is put through a session that may start no cell for it.
 */
function sentOn(
	send: Send,
	at: Local,
	params: SendParams,
	on: GoesOn,
): Promise<Answer> {
	const toNeed = on.to.length === 0;
	const byItsText = toNeed && on.about === undefined;
	const { startForNeed: _starts, ...startsNone } = at;
	return send(toNeed ? startsNone : at, {
		intent: "finding",
		text: byItsText ? params.text : `${sentOnLead(on)} ${params.text}`,
		answersNothing: true,
		...(toNeed
			? { to: "need", ...(on.about === undefined ? {} : { about: on.about }) }
			: { to: on.to.map(homeOf).join(", ") }),
	});
}

/**
 * Send as `send` does, and send a finding on where it was refused for
 * one cell alone that no presence holds. A send that named more, was
 * written anywhere or left out a second address stands as it was
 * answered, each way said for its sender to take: what went on beside
 * it could reach one cell twice. The answer says why the cell was not
 * written to and where the finding went, then what that send
 * answered; one that went nowhere stays the tool's error.
 */
export async function sendOrOn(
	send: Send,
	at: Local,
	params: SendParams,
): Promise<Answer> {
	if (!isBareFinding(params)) return send(at, params);
	const left: KnownCell[] = [];
	const first = await send(
		{ ...at, leftOut: (cells) => left.push(...cells) },
		params,
	);
	const [cell, ...others] = left;
	const alone = others.length === 0 && refusedOf(first) === 1;
	if (cell === undefined || !alone || wasSent(first)) return first;
	const now = new Date();
	const on = goesOn(cell, now);
	if (on === undefined) return first;
	const answered = await sentOn(send, at, params, on);
	const went = `${wentOnSaid(on, now)} ${textOf(answered)}`;
	if (wasSent(answered)) {
		return answer(`Not written to ${cell.address}: ${went}`, answered.details);
	}
	const unstarted = on.to.length === 0 ? ` ${STARTS_NO_CELL}` : "";
	return answer(`Not sent: ${went}${unstarted}`, answered.details);
}
