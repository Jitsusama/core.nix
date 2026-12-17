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
 */

import { isMachineName } from "../../../lib/internal/machine/machine.ts";
import { ROWS_MOST } from "../../../lib/mesh/chemosense.ts";
import {
	hyphaOfTag,
	type KnownCell,
	knownCellSaid,
} from "../../../lib/mesh/known-cell.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { Local } from "./local.ts";
import { NEED_WAIT_MS } from "./recall.ts";
import { farOf } from "./recall-far.ts";

/** What of the session a look for a known cell acts through. */
type Looking = Pick<
	Local,
	"peer" | "quests" | "chemosense" | "goneElsewhere" | "machineStands" | "flows"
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
 * session was let go in, where that names a machine. Nothing where no
 * record knows it. The node is asked
 * the tag itself and for every row it gives, since a hypha that only
 * says the tag may be named before the one that goes by it. The
 * node is waited on for what is left of {@link NEED_WAIT_MS} once the
 * folder is read, however many things it is asked.
 */
async function knownCell(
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
 * addresses nobody in this realm goes by.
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
	const flows = nobody.length > 0 ? ((await at.flows?.()) ?? []) : [];
	return [
		...looked.flatMap(({ known }) => (known ? [knownCellSaid(known)] : [])),
		...(nobody.length > 0 ? [nobodyText(nobody, flows)] : []),
	].join(" And ");
}
