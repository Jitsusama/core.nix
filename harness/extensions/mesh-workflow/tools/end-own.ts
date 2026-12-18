/**
 * What a session's own end reads and does, from the mesh it is on:
 * the record, the web, the one row for the person's say and the
 * sends that end-self.ts's steps are taken through.
 */

import { dirname } from "node:path";
import { hosted } from "../../../lib/core/session/host.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { journeyLinesHolding } from "../../../lib/internal/quest/documents/journey.ts";
import {
	questRecordFor,
	questsRootHere,
} from "../../../lib/internal/quest/workspace/record-of.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { reachKept } from "../../../lib/mesh/code-run.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { questsListed } from "../../../lib/mesh/open-on-quest.ts";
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
import {
	rowLaid,
	rowName,
	saidAt,
	toldTheirs,
} from "../../../lib/mesh/remains.ts";
import { carriedSaid } from "../../../lib/mesh/remains-carried.ts";
import { starterOf } from "../../../lib/mesh/started-by.ts";
import {
	cellAskedStart,
	type StartAsked,
	startAsked,
} from "../../../lib/mesh/started-own.ts";
import { heldPutDown, hyphaStands } from "../../../lib/mesh/told-put-down.ts";
import { waitingFolder, waitingKnown } from "../../../lib/mesh/waiting.ts";
import { isLaid, unlaidAsked } from "../../../lib/mesh/waiting-laid.ts";
import {
	askerSaidYes,
	nodeSaid,
	type RecordSays,
	recordSays,
	whoseWork,
} from "../../../lib/mesh/whose-work.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { sayToDos, waitOnPerson } from "../wait.ts";
import { waitTold } from "./ask.ts";
import { type OwnEnding, type Put, theirsBy } from "./end-self.ts";
import { type Local, peers } from "./local.ts";
import type { NeedDetails } from "./need.ts";
import { send } from "./send.ts";

/**
 * What the record of the hypha `quest` under `quests` says of whose
 * it is, as the one judge takes it: a folder of hyphae that can't be
 * read names nobody, which is read as the person's.
 */
function saysOf(quests: string, quest: string): RecordSays {
	try {
		return recordSays(questsListed(quests), quest);
	} catch {
		// A walk that gave up on the disk read nothing of the record.
		return { named: "nobody", serves: false };
	}
}

/** What else a session did not write, and where it is read from. */
interface Unwritten {
	readonly session: string;
	readonly quest: string | undefined;
	/** The cell its record names as asker, by its address. */
	readonly asker: string | undefined;
	/** Every address the session itself goes by. */
	readonly mine: readonly string[];
	aliases(address: string): readonly string[];
	messagesSince(since: number): readonly Message[];
	asked(socket: string): Promise<StartAsked>;
}

/**
 * Whether something a session did not write, beside a cell its node
 * names, says a `cell` asked for its work (lib/mesh/whose-work.ts):
 * the hypha's title or summary named a session it serves when the
 * session was told the say is the person's, or the cell its record
 * names has said yes by address to a question the session put since
 * then. Where neither does, that cell's yes is still the session's
 * to `ask` for. Never where its node may say the person asked its
 * start or stood behind it, whatever else says a cell did: the work
 * is then `theirs`, as it is where the record names no address to
 * ask.
 */
async function unwrittenSays(
	of: Unwritten,
): Promise<"cell" | "ask" | "theirs"> {
	const socket = workerSocket();
	if (
		socket !== undefined &&
		!hosted() &&
		(await of.asked(socket)).person !== undefined
	)
		return "theirs";
	const told = toldTheirs(flowFolder(), of.session, of.quest);
	if (told?.serves === true) return "cell";
	if (of.asker === undefined) return "theirs";
	const since = told?.at ?? rowLaid(flowFolder(), of.session);
	if (since === undefined) return "ask";
	const yes = askerSaidYes(
		of.messagesSince(Date.parse(since)),
		of.asker,
		of.mine,
		of.aliases,
	);
	return yes ? "cell" : "ask";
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
 * What a call answers this session where the person's say holds it
 * for a hypha it has put down (lib/mesh/told-put-down.ts), read as
 * things stand at the call: the hyphae this machine holds, and the
 * census a send reads for who extends one now. A parked session
 * still extends its hypha, so it counts.
 */
function heldDownOf(
	at: Local,
	quest: string | undefined,
): NonNullable<OwnEnding["heldDown"]> {
	return () =>
		heldPutDown({
			dir: flowFolder(),
			session: at.peer.session,
			quest,
			stands: async (hypha) => {
				try {
					const quests = at.quests ?? (await questsRootHere());
					return hyphaStands(questsListed(quests), hypha);
				} catch {
					// Hyphae that can't be read are not known to be sealed or gone.
					return "open";
				}
			},
			extendedByAnother: async (hypha) =>
				(await peers(at)).present.some(
					(one) =>
						one.session !== at.peer.session &&
						one.ended === undefined &&
						one.quest === hypha,
				),
		});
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
 * known to have reached them. `asked` asks a node who asked this
 * session's start, for the one judge of whose its work is.
 */
export async function endingOf(
	at: Local,
	own: Pick<OwnEnding, "close" | "stay" | "typed"> & {
		readonly wrote?: string;
		/** That the newest line they typed in it has no finished reply. */
		readonly unanswered?: string;
	},
	starter: () => Promise<string | undefined> = () => starterOf(workerSocket()),
	reach: () => Promise<ReachKept | undefined> = () => reachKept(),
	asked: (socket: string) => Promise<StartAsked> = startAsked,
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
	const says = quest === undefined ? undefined : saysOf(places.quests, quest);
	const left =
		quest === undefined ? undefined : ownLeft(places, quest, await reach());
	const record = left?.dir;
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
	const aliases = (address: string) =>
		at.presences.all().find((one) => one.addresses.includes(address))
			?.addresses ?? [];
	const messagesSince = (since: number) =>
		at.transport
			.idsFromDayOf(`${since}`)
			.filter((id) => !(Number.parseInt(id, 10) < since))
			.flatMap((id) => at.transport.read(id) ?? []);
	const unwritten = () =>
		unwrittenSays({
			session: at.peer.session,
			quest,
			asker: reading.asker.by === "cell" ? reading.asker.address : undefined,
			mine: [at.peer.signature, ...aliases(at.peer.signature)],
			aliases,
			messagesSince,
			asked,
		});
	return {
		session: at.peer.session,
		cell: at.peer.signature,
		aliases,
		quest,
		reading,
		...(left?.title === undefined ? {} : { title: left.title }),
		open: left?.open,
		web,
		mayBeTheirs: () =>
			theirsBy(own.wrote, workerSocket(), cellAskedStart, unwritten),
		whose: async () => {
			if (says === undefined) return { whose: "cell", serves: false };
			const judged = whoseWork({
				says,
				// A room whose socket this process can't name has a node
				// that says nothing; a machine that is no room has none.
				node:
					at.onARoom === true
						? ((await nodeSaid(says.named, true, workerSocket(), asked)) ?? {
								cell: false,
							})
						: undefined,
				told: false,
				wrote: () => own.wrote,
				unanswered: () => own.unanswered,
			});
			const by = judged.whose === "person" ? judged.by : undefined;
			return {
				// A log that may hold a line of theirs is said as one that does.
				whose: judged.whose === "maybe" ? "person" : judged.whose,
				serves: says.serves,
				...(by === "unanswered" ? { held: "line" as const } : {}),
				...(by === "start" ? { held: "start" as const } : {}),
			};
		},
		asks: at.peer.asks,
		dir: flowFolder(),
		now: () => Date.now(),
		messagesSince,
		put: (to, text) => putFrom(at, to, text, left?.title),
		row: rowOf(at, quest),
		...(own.typed === undefined ? {} : { typed: own.typed }),
		// Read as the end is made: the cell that answered may have come
		// onto its hypha since this call began.
		...(quest === undefined || record === undefined
			? {}
			: {
					carried: (taker) =>
						carriedSaid({
							dir: record,
							own: quest,
							taker,
							seen: at.presences.all(),
							now: Date.now(),
						}),
				}),
		journal: (line) =>
			left?.dir !== undefined && appendJourneyByPath(left.dir, line),
		counted: (line) =>
			left?.dir !== undefined &&
			journeyLinesHolding(left.dir, (kept) => kept.includes(line)).length > 0,
		close: own.close,
		stay: own.stay,
		heldDown: heldDownOf(at, quest),
	};
}
