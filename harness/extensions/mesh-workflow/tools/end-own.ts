/**
 * What a session's own end reads and does, from the mesh it is on:
 * the record, the web, the one row for the person's say and the
 * sends that end-self.ts's steps are taken through.
 */

import { dirname } from "node:path";
import { hosted } from "../../../lib/core/session/host.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { questRecordFor } from "../../../lib/internal/quest/workspace/record-of.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import { machinesRunAt } from "../../../lib/mesh/code-run.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import {
	flowFolder,
	questGroupIn,
	thereToRead,
	webOf,
} from "../../../lib/mesh/own-flow.ts";
import {
	ownLeft,
	ownRecordCounted,
	type ReachKept,
} from "../../../lib/mesh/own-record.ts";
import { rowName, saidAt } from "../../../lib/mesh/remains.ts";
import { starterOf } from "../../../lib/mesh/started-by.ts";
import { personMayHaveAskedStart } from "../../../lib/mesh/started-own.ts";
import { waitingFolder, waitingKnown } from "../../../lib/mesh/waiting.ts";
import { isLaid, unlaidAsked } from "../../../lib/mesh/waiting-laid.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { sayToDos, waitOnPerson } from "../wait.ts";
import { waitTold } from "./ask.ts";
import { type OwnEnding, type Put, theirsBy } from "./end-self.ts";
import { type Local, peers } from "./local.ts";
import type { NeedDetails } from "./need.ts";
import { send } from "./send.ts";

/**
 * Whether this pi's node may say the person asked its start or stood
 * behind it, asked as a hypha whose record names nobody would have a
 * row written, by what the seal of such a hypha asks
 * (`personMayHaveAskedStart`). False in a conversation a host runs,
 * where no node speaks of this session's start, on a machine that
 * names no worker socket, and where the node gives no answer: nothing
 * there shows they asked.
 */
async function personAskedStartHere(): Promise<boolean> {
	const socket = workerSocket();
	if (hosted() || socket === undefined) return false;
	return personMayHaveAskedStart(socket);
}

/** What sending `text` from this session came to. */
async function putFrom(
	at: Local,
	to: readonly string[] | "need",
	text: string,
	about: string | undefined,
): Promise<Put> {
	const sent = await send(
		at,
		to === "need"
			? // A finding, since no answer could reach a cell that has gone.
				{ to, intent: "finding", text, ...(about ? { about } : {}) }
			: { to: to.join(", "), intent: "question", text },
	);
	const details: unknown = sent.details;
	const went = isRecord(details) ? (details as Partial<NeedDetails>) : {};
	const said = sent.content[0]?.text ?? "nothing was said of why";
	if (went.sent === true && went.message !== undefined) {
		return { id: went.message.id, reached: went.reached ?? [] };
	}
	// A need the network took and found no other cell for was put
	// (tools/need.ts says which refusals are that); any other put nothing.
	return to === "need" && went.lost === true
		? { lost: said }
		: { unsent: said };
}

/**
 * The one row the person has their say from, as this session lays it.
 * Their say is read from where their own answer keeps it (wait.ts),
 * never from the row being gone or the session being told it settled.
 */
function rowOf(at: Local, quest: string | undefined): OwnEnding["row"] {
	const waiting = at.waiting;
	const row = rowName(at.peer.signature);
	// At home the launcher reads the folder the row is written in. On a
	// worker machine the session's presence carries it and the person's
	// steward is told, and neither says the person's side holds it: only
	// their machine's to-do daemon does, by the mark its word leaves.
	const far = at.onARoom === true;
	const written = () =>
		waiting === undefined || quest === undefined
			? undefined
			: waitingKnown(waiting.folder, quest)?.find(
					(item) => item.id === row && item.owner?.session === at.peer.session,
				);
	// Said in its presence, and the steward told as a courtesy: whether
	// that line went is said, and decides nothing.
	const told = (outcome: ReturnType<typeof waitOnPerson>) => {
		if (waiting && outcome.written) sayToDos(waiting, at.peer);
		return waitTold(at, outcome);
	};
	return {
		get side() {
			if (!far) return "laid" as const;
			const item = written();
			if (item !== undefined && isLaid(item)) return "laid" as const;
			return item !== undefined && unlaidAsked(item)
				? ("asked" as const)
				: ("awaited" as const);
		},
		state: (since, now) => {
			if (waiting === undefined || quest === undefined) return "gone";
			// Rows that can't be read may hold it: it waits.
			const items = waitingKnown(waiting.folder, quest);
			if (items?.some((item) => item.id === row) ?? true) return "waits";
			// A say from before the row was laid was for another end.
			const said = saidAt(flowFolder(), at.peer.session);
			return said !== undefined && said >= since && said <= now
				? "settled"
				: "gone";
		},
		lay: async (undelivered) => {
			if (!waiting) {
				return {
					written: false,
					said: "this pi keeps no folder for what waits on the person",
				};
			}
			const outcome = waitOnPerson(
				waiting,
				{
					id: row,
					title: "A session means to stop with your ask unfinished",
					why: undelivered,
					minutes: 2,
					doneWhen: { by: "person" },
					steps: [
						"Read what is not delivered",
						"Mark it done to let the session stop and hand on what is left",
						"Or tell the session to carry on",
					],
				},
				far,
			);
			const steward = await told(outcome);
			if (!far || !outcome.written) {
				return {
					written: outcome.written,
					said: outcome.text + steward.note,
				};
			}
			// An unconfirmed row stands whether or not its steward was told:
			// the person's to-do daemon may read it from this presence, and
			// their answer to it must still find it to be taken.
			const mine = outcome.kept?.item.owner?.session === at.peer.session;
			return {
				written: true,
				said: `A row for it is written on this machine${mine ? " and said in this session's presence" : ""}, and the person's steward was told ${steward.reached ? "of it" : "nothing of it"}.${steward.note}`,
			};
		},
		settle: () => {
			if (!waiting) return;
			const outcome = waitOnPerson(waiting, { id: row, done: true });
			told(outcome).catch(() => {
				// The row is settled on this machine; only word of it failed.
			});
		},
	};
}

/**
 * What an end holds its landings against: the builds `built` says the
 * realm's machines run, each with the code its living sessions run as
 * the seal reads it (code-run.ts), with the folder `trunkHeld` keeps
 * what each holds of a trunk in. Nothing where no node answers or the ask
 * fails, so that what was merged and reached no machine goes unsaid
 * rather than counted as none.
 */
export async function reachKept(
	built: () => Promise<readonly BuiltFrom[] | undefined> = () =>
		machinesRunAt(),
	trunkHeld: string = stateDir("trunk-held"),
): Promise<ReachKept | undefined> {
	const said = await built().catch(() => undefined);
	return said === undefined ? undefined : { trunkHeld, built: said };
}

/**
 * What this session's own end reads and does, from the mesh it is on:
 * its record and its web as they stand now, and `own` for what only
 * its pi holds: what its log says of the person having written in it
 * (`wrote`, as {@link theirsBy} takes it), what their typed word on
 * its hold awaits (`typed`, where a window of theirs stands), and its
 * close once its turn is over or that taken back. `starter` names the cell its
 * node says started it, which a quest another cell started keeps no
 * word of. What it leaves is counted against `reach`; its reading is
 * not, so the person's say goes on being asked as where no landing is
 * known to have reached them. `personAsked` says whether anything
 * shows the person asked for this session's start.
 */
export async function endingOf(
	at: Local,
	own: Pick<OwnEnding, "close" | "stay" | "typed"> & {
		readonly wrote?: string;
	},
	starter: () => Promise<string | undefined> = () => starterOf(workerSocket()),
	reach: () => Promise<ReachKept | undefined> = () => reachKept(),
	personAsked: () => Promise<boolean> = personAskedStartHere,
): Promise<OwnEnding> {
	const quest = at.waiting?.quest();
	const places = {
		quests:
			at.quests ??
			(quest === undefined ? "" : dirname((await questRecordFor(quest)).dir)),
		ownChanges: ownChangesBeside(at.looks ?? stateDir("looks")),
		waiting: at.waiting?.folder ?? waitingFolder(),
	};
	const reading = ownRecordCounted(places, quest, { unanswered: [], waits: 0 });
	const left =
		quest === undefined ? undefined : ownLeft(places, quest, await reach());
	const asker =
		reading.asker.by === "cell" && reading.asker.address !== undefined
			? reading.asker.address
			: await starter();
	const web = webOf(
		{
			questGroup: questGroupIn(at.peer.scopes),
			...(asker === undefined ? {} : { asker }),
		},
		// The census a send reads: a crashed cell's presence names no end,
		// and counted as live it would stand in for the person's say.
		thereToRead((await peers(at)).present, at.peer.session),
	);
	return {
		session: at.peer.session,
		cell: at.peer.signature,
		aliases: (address) =>
			at.presences.all().find((one) => one.addresses.includes(address))
				?.addresses ?? [],
		quest,
		reading,
		open: left?.open,
		web,
		mayBeTheirs: () => theirsBy(own.wrote),
		showsNoAsk: async () =>
			at.onARoom === true && own.wrote === undefined && !(await personAsked()),
		asks: at.peer.asks,
		dir: flowFolder(),
		now: () => Date.now(),
		messagesSince: (since) =>
			at.transport
				.idsFromDayOf(`${since}`)
				.filter((id) => !(Number.parseInt(id, 10) < since))
				.flatMap((id) => at.transport.read(id) ?? []),
		put: (to, text) => putFrom(at, to, text, left?.title),
		row: rowOf(at, quest),
		...(own.typed === undefined ? {} : { typed: own.typed }),
		journal: (line) =>
			left?.dir !== undefined && appendJourneyByPath(left.dir, line),
		close: own.close,
		stay: own.stay,
	};
}
