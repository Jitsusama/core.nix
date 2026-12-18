/**
 * What closing a hypha would do, said to the session that asked with
 * a dry run, from what was read of it and with nothing changed.
 *
 * In one day five sessions on one cloud machine each asked
 * `autolyse` with `dryRun` of the hypha they extended and were
 * refused: only a sweep of other hyphae previewed. Each wanted to
 * read, before it closed, what the close removes, since files another
 * cell still reads may lie in what goes.
 *
 * This file only says: what a close would refuse, remove and leave is
 * read where the close itself judges it, by the same functions, and
 * handed here as it was read. Not read, and said so: what the hypha
 * had waiting on the person, its parked sessions and the lanes its
 * session sprouted.
 */

import {
	saidPriority,
	saidSeal,
	saidStage,
	saidStatus,
} from "../../../core/quest/said.ts";
import type { QuestPriority } from "../../../quest/index.ts";
import { count } from "../../../ui/count.ts";

/** A folder of a hypha's scratch as a close would find it. */
export interface FolderAtClose {
	readonly path: string;
	/** How many entries it holds, or nothing where none stands there. */
	readonly holds?: number;
}

/** A hypha's scratch on this machine as a close would find it. */
export interface ScratchAtClose {
	readonly scratch: FolderAtClose;
	/** Its temporary folder: the scratch's own `tmp/`, or one apart. */
	readonly temp: FolderAtClose;
	/** Why the close would leave both standing, in whole sentences. */
	readonly stays?: string;
}

/** A tree of a hypha's as a close would find it. */
export interface TreeAtClose {
	readonly path: string;
	/** What was read of the work it holds, where git was asked. */
	readonly work?: string;
	/** What the close would do with it, with why. */
	readonly fate: string;
}

/** A document as a close would leave it. */
export interface DocumentAtClose {
	readonly id: string;
	readonly kind: string;
	readonly stage: string;
	readonly left: string;
}

/** Everything read of a close that a dry run says. */
export interface CloseRead {
	readonly action: "conclude" | "retire";
	readonly id: string;
	readonly title?: string;
	/** What the close would be refused with, under no mark. */
	readonly refusal?: string;
	/** The status and priority its record keeps now. */
	readonly status: string;
	readonly priority: QuestPriority;
	readonly scratch?: ScratchAtClose;
	/** A scratch directory recorded before workspaces, where one stands. */
	readonly older?: string;
	readonly trees: readonly TreeAtClose[];
	readonly documents: readonly DocumentAtClose[];
	/** Whole sentences of what else it would do or leave. */
	readonly more: readonly string[];
}

/** How every dry run of a close ends. */
const NOTHING_DONE = "This was a dry run: nothing was done.";

/** What a close does that a dry run doesn't read. */
const NOT_READ =
	"Not read here: what it has waiting on the person, which goes with it; its parked sessions, which are woken; and the lanes this session sprouted, each ended where its work is over.";

/** What a tree's provider may do by how it is asked. */
const BY_ITS_PROVIDER =
	"A provider told a tree's work has ended may put what the tree holds uncommitted aside and remove it; one asked plainly refuses a tree that holds work.";

/** How the dry run of `read` opens. */
function opening(read: Pick<CloseRead, "action" | "id" | "title">): string {
	const named = read.title ? `${read.id} (${read.title})` : read.id;
	return `Dry run of \`${saidSeal(read.action)}\` on ${named}, the hypha this session extends, as it reads now.`;
}

/** What one folder that stands holds. */
function holding(holds: number): string {
	return holds === 0 ? "nothing" : count(holds, "entry", "entries");
}

/** What is said of a hypha's scratch and temporary folders. */
function scratchSaid({ scratch, temp, stays }: ScratchAtClose): string[] {
	const said: string[] = [];
	const none: string[] = [];
	const folders = [
		{ ...scratch, what: "scratch folder", goes: "be removed whole" },
		{
			...temp,
			what: "temporary folder",
			goes: scratch.holds === undefined ? "be removed whole" : "go with it",
		},
	];
	for (const { what, path, holds, goes } of folders) {
		if (holds === undefined) {
			none.push(`${what} ${none.length === 0 ? "stands " : ""}at ${path}`);
			continue;
		}
		const fate = stays === undefined ? goes : "be left standing";
		said.push(
			`Its ${what}, ${path}, holds ${holding(holds)} and would ${fate}.`,
		);
	}
	if (none.length > 0) said.push(`No ${none.join(", and no ")}.`);
	if (stays !== undefined && none.length < folders.length) said.push(stays);
	return said;
}

/** What is said of the hypha's record. */
function recordSaid(read: CloseRead): string {
	const target = read.action === "conclude" ? "concluded" : "retired";
	const growth =
		read.priority === "someday"
			? `its growth would stay ${saidPriority("someday")}`
			: `its growth from ${saidPriority(read.priority)} to ${saidPriority("someday")}`;
	return `Its record would go from ${saidStatus(read.status)} to ${saidStatus(target)}, and ${growth}.`;
}

/** What is said of one document. */
function documentSaid(doc: DocumentAtClose): string {
	const left =
		doc.left === doc.stage
			? "would stay so"
			: `would be left ${saidStage(doc.left)}`;
	return `- ${doc.id}, a ${doc.kind}, is ${saidStage(doc.stage)} and ${left}.`;
}

/**
 * What a dry run of closing a hypha that is closed already says: the
 * close would find it so and change nothing of its record.
 */
export function closedAlreadySaid(
	read: Pick<CloseRead, "action" | "id" | "title">,
): string {
	const target = read.action === "conclude" ? "concluded" : "retired";
	return `${opening(read)} It is already ${saidStatus(target)}: run for real it would change nothing of its record, and would ask afresh after each tree a carry brought that still stands here. ${NOTHING_DONE}`;
}

/**
 * What a dry run of closing a hypha says, from `read`: what would
 * refuse it, then what it would do to its record, its scratch, its
 * trees and its documents, a line each, ending on the sentence that
 * says nothing was done.
 */
export function closePreviewSaid(read: CloseRead): string {
	const { refusal, scratch, older, trees, documents, more } = read;
	const lines = [opening(read)];
	if (refusal === undefined) {
		lines.push("Nothing read here would refuse it.");
	} else {
		lines.push(
			`Run for real${read.action === "conclude" ? " with no `reason`" : ""} it would be refused in these words: ${refusal}`,
			"A dry run raises no row for the person; the real call raises one where those words say so.",
			"Once nothing refuses it, it would do what follows.",
		);
	}
	lines.push(recordSaid(read));
	if (scratch) lines.push(...scratchSaid(scratch));
	if (older !== undefined) {
		lines.push(
			`Its older scratch directory, ${older}, would be removed as well.`,
		);
	}
	if (trees.length === 0) {
		lines.push("It has no tree on this machine for a close to ask after.");
	} else {
		lines.push(
			"Its trees on this machine:",
			...trees.map(
				({ path, work, fate }) =>
					`- ${path}: ${work === undefined ? "" : `${work}; `}${fate}.`,
			),
			BY_ITS_PROVIDER,
		);
	}
	if (documents.length === 0) {
		lines.push("It has no document.");
	} else {
		lines.push("Its documents:", ...documents.map(documentSaid));
	}
	lines.push(...more, NOT_READ, NOTHING_DONE);
	return lines.join("\n");
}
