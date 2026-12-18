/**
 * A hypha closed on the machine that keeps it, for a cell that asked
 * from another machine: what the program the act `hypha-close` runs
 * does (`scripts/pi-hypha-close-at-home.ts`).
 *
 * A hypha a cell starts on one machine is often kept on another, and
 * its asker's machine holds no record of it. Until this program every
 * such close was a question to a session on the keeping machine, a
 * turn of that session for each cell that ended. Here the keeping
 * machine does it with no session: its node hands the program the
 * address of the session that asks, the asker feeds it which hypha
 * and which close, and the program judges from this machine's files
 * alone (./judged.ts) and closes or refuses.
 *
 * What it does can be undone. It seals the record as a close by id
 * does, journalled under a name of its own for that asker and that
 * hypha, and it removes nothing: the scratch here stands where it
 * was, so the undo, asked by the same cell, puts back the status and
 * the priority and finds the scratch as it left it. What takes an
 * ended hypha's scratch later is this machine's own keeper of its
 * disk, by its own rules. The stages of the hypha's documents, which
 * a close ends, are not put back, as no undo here puts them back.
 *
 * It closes no draft the hypha proposed and wakes no session parked
 * on it: the asking session's own tool asks the mesh to wake those
 * (../close-asked.ts), and a draft is the person's name on a host.
 *
 * Each close and each refusal is one line of the hypha's harness log,
 * written before anything changes: who asked, from which machine as
 * the mesh shows that cell, which close, why, how much scratch
 * stands, and what undoes it.
 */

import { auditQuestRecord } from "../../../../../lib/core/internal/quest/record-audit.ts";
import { createQuestState } from "../../../../../lib/core/quest/state.ts";
import {
	bulkConcludeOrRetire,
	undo,
} from "../../../../../lib/core/quest/verbs/structural.ts";
import type { ActEnded } from "../../../../../lib/core/review/posting/home/acted.ts";
import { discoverQuests } from "../../../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../../../lib/internal/quest/documents/append-journey.ts";
import { appendHarnessLog } from "../../../../../lib/internal/quest/documents/harness-log.ts";
import { askerRead } from "../../../../../lib/internal/quest/fields/asker.ts";
import { stewards } from "../../../../../lib/internal/quest/fields/orchestration.ts";
import {
	ownNewestStructuralOp,
	setJournalSession,
} from "../../../../../lib/internal/quest/fields/structural-journal.ts";
import { unansweredInAnother } from "../../../../../lib/internal/quest/sessions/wrote-in-another.ts";
import { isSealedStatus } from "../../../../../lib/internal/quest/status.ts";
import { isAddress, sessionAddress } from "../../../../../lib/mesh/address.ts";
import { recordSays, whoseWork } from "../../../../../lib/mesh/whose-work.ts";
import {
	type Facts,
	noAsker,
	noRecord,
	noShape,
	noUndo,
	refusal,
} from "./judged.ts";
import {
	answerLine,
	askFrom,
	type CloseAnswer,
	type CloseAsk,
	ENDS,
} from "./wire.ts";

/** What the program reads of the machine it runs on. */
export interface There {
	/** This machine, as it names itself. */
	readonly machine: string;
	/** Where this machine keeps its hyphae. */
	readonly questsRoot: string;
	/** A row a session here keeps over the close of `id`, read from disk. */
	readonly row: (id: string) => "left" | "waits" | undefined;
	/** The addresses of the sessions on this machine that extend `id`. */
	readonly extending: (id: string) => Promise<readonly string[]>;
	/** How many things wait on the person for `id`; nothing where unread. */
	readonly waiting: (id: string) => number | undefined;
	/** The machine the mesh shows the cell at `address` on, where it shows one. */
	readonly askerOn: (address: string) => Promise<string | undefined>;
	/** How much scratch `id` has here, said, or nothing where it has none. */
	readonly scratch: (id: string) => Promise<string | undefined>;
}

/** The name the journal of structural changes keeps such a close under. */
function journalName(address: string, id: string): string {
	return `far-close:${address.toUpperCase()}:${id}`;
}

/** What is said of the scratch a close left where it was. */
function scratchSaid(size: string | undefined): string {
	return size === undefined
		? "It has no scratch there."
		: `Its scratch there, ${size}, stands as it was: nothing was removed.`;
}

/** A hypha's id with its title in marks, where it has one. */
function named(id: string, title: string | null | undefined): string {
	const plain = title?.replace(/[«»]/gu, "").trim();
	return plain ? `${id} («${plain}»)` : id;
}

/** The closed status each close writes, and the word for having done it. */
const CLOSES = {
	autolyse: { action: "conclude", status: "concluded", did: "autolysed" },
	regress: { action: "retire", status: "retired", did: "regressed" },
} as const;

/** The answer `answer`, as the program ends well with it. */
function answered(answer: CloseAnswer): ActEnded {
	return { out: answerLine(answer) };
}

/**
 * What the sessions' logs of the hypha in `dir` hold it by, once the
 * one judge has read whose its work is: nothing where it is a cell's.
 */
async function heldBy(
	index: ReturnType<typeof discoverQuests>["index"],
	id: string,
	dir: string,
): Promise<Facts["held"]> {
	const says = recordSays(index, id);
	const listed = index.quests.get(id)?.doc.frontMatter.sessions ?? [];
	const lists: string[] = [];
	// Read once: the judge asks at most once, and only for a cell's work.
	const read = () => {
		const rest = unansweredInAnother(dir, listed, undefined, (machines) =>
			lists.push(...machines),
		);
		if (rest === undefined) return undefined;
		return rest === "unread" ? UNREAD : sessionAddress(rest.session);
	};
	const judged = whoseWork<string>({
		says,
		// No session's start is in question here, so no node is asked. A
		// record that names nobody is refused before any log is read, and
		// one that reached the judge all the same would be the person's.
		node: undefined,
		told: false,
		wrote: read,
		unanswered: read,
		unread: UNREAD,
	});
	if (judged.whose === "cell") return undefined;
	if (judged.whose === "maybe" || judged.whose === "nobody") {
		return { unread: [...new Set(lists)].sort() };
	}
	return "wrote" in judged && judged.wrote !== UNREAD
		? { unanswered: judged.wrote }
		: { unread: [...new Set(lists)].sort() };
}

/** What a log this machine can't read is said as to the judge. */
const UNREAD = "unread";

/** `facts` with what the sessions' logs and the record's audit say. */
async function withLogs(
	facts: Facts,
	index: ReturnType<typeof discoverQuests>["index"],
	dir: string,
): Promise<Facts> {
	const audit = auditQuestRecord(dir);
	return {
		...facts,
		held: await heldBy(index, facts.id, dir),
		faults:
			audit.strays.length + audit.attachments.length + audit.broken.length,
	};
}

/** Undo the close of `ask.id` that the cell at `address` asked for. */
async function undone(
	there: There,
	address: string,
	ask: CloseAsk,
	dir: string,
	from: string,
): Promise<ActEnded> {
	const { machine, questsRoot } = there;
	const name = journalName(address, ask.id);
	const none = { code: ENDS.none, why: noUndo(machine, ask.id, address) };
	if (ownNewestStructuralOp(questsRoot, name) === undefined) return none;
	setJournalSession(name);
	const result = undo(createQuestState({ questsRoot }));
	if (!result.ok || !Array.isArray(result.details?.reverted)) return none;
	if (!result.details.reverted.includes(ask.id)) return none;
	const scratch = scratchSaid(await there.scratch(ask.id));
	appendHarnessLog(
		dir,
		`Undid a close asked from another machine: ${address} on ${from} asked the undo. Its status and priority are as they were. ${scratch}`,
	);
	return answered({
		did: "undone",
		said: `${machine} undid the close of ${ask.id} that ${address} asked for: its status and priority are as they were. ${scratch}`,
	});
}

/**
 * Do what `fed` asks of a hypha this machine keeps, for the cell at
 * `address`, the word this machine's node handed the program: the
 * answer it ends well with, or the code and the one line it ends on.
 * Nothing `fed` says of who asks is read.
 */
export async function closeThere(
	there: There,
	address: string | undefined,
	fed: string,
): Promise<ActEnded> {
	const { machine, questsRoot } = there;
	const ask = askFrom(fed);
	if (ask === undefined) return { code: ENDS.shape, why: noShape(machine) };
	if (address === undefined || !isAddress(address)) {
		return { code: ENDS.shape, why: noAsker(machine) };
	}
	const { index } = discoverQuests(questsRoot);
	const entry = index.quests.get(ask.id);
	if (entry === undefined) {
		return { code: ENDS.none, why: noRecord(machine, ask.id) };
	}
	const front = entry.doc.frontMatter;
	const from =
		(await there.askerOn(address)) ?? "a machine the mesh doesn't show";
	if (ask.act === "undo") return undone(there, address, ask, entry.dir, from);
	const close = CLOSES[ask.act];
	const hypha = named(ask.id, entry.doc.title);
	if (isSealedStatus(front.status)) {
		return answered({
			did: "already",
			said: `${machine} holds ${hypha} as ${front.status} already, so nothing changed.`,
		});
	}
	const names = askerRead(index, ask.id);
	const record: Facts = {
		machine,
		id: ask.id,
		address,
		verb: ask.act,
		steward: stewards(front),
		asker: names?.asker,
		split: names?.split === true,
		row: there.row(ask.id),
		extending: await there.extending(ask.id),
		waiting: there.waiting(ask.id),
		held: undefined,
		faults: 0,
	};
	// The logs and the record's faults are read last, and only where
	// nothing read sooner refuses: reading a log says beside the
	// README what it held, which a refused ask has no call to write.
	const why =
		refusal(record) ?? refusal(await withLogs(record, index, entry.dir));
	const reason = ask.reason ? `, saying: ${ask.reason}` : "";
	const asks = `${address} on ${from} asked to ${ask.act} it${reason}`;
	if (why !== undefined) {
		if (ask.dryRun !== true) {
			appendHarnessLog(
				entry.dir,
				`Refused a close asked from another machine: ${asks}. ${why} Nothing changed, so nothing is to undo.`,
			);
		}
		return { code: ENDS.held, why };
	}
	const scratch = scratchSaid(await there.scratch(ask.id));
	if (ask.dryRun === true) {
		return answered({
			did: "would",
			said: `${machine} would ${ask.act} ${hypha} for its asker ${address}, and changed nothing. ${scratch}`,
		});
	}
	const undoes = `Undo it with \`hypha undo\` and id ${ask.id}, which puts back its status and priority.`;
	// Written before anything changes, so a close cut short is on record.
	appendHarnessLog(
		entry.dir,
		`A close asked from another machine: ${asks}. ${scratch} ${undoes}`,
	);
	setJournalSession(journalName(address, ask.id));
	const sealed = bulkConcludeOrRetire(
		createQuestState({ questsRoot }),
		close.action,
		{
			action: close.action,
			id: ask.id,
			...(ask.reason ? { reason: ask.reason } : {}),
		},
	);
	if (!sealed.ok) {
		return {
			code: ENDS.failed,
			why: `${machine} could not ${ask.act} ${ask.id}: ${sealed.guidance}`,
		};
	}
	appendJourneyByPath(
		entry.dir,
		`Closed for its asker ${address}, who asked from ${from} through this machine's node, with no session here asked.`,
	);
	const live = sealed.details?.liveChildren;
	const under =
		Array.isArray(live) && live.length > 0
			? ` It leads ${live.length} still live, left open: ${live.join(", ")}.`
			: "";
	return answered({
		did: close.did,
		said: `${machine} ${close.did} ${hypha} for its asker ${address}. ${scratch} ${undoes}${under}`,
	});
}
