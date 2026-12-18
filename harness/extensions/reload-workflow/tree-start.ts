/**
 * A room's seat started again on a harness tree of its session's own.
 *
 * On a room pi is handed the harness as a folder, so no settings entry
 * is there for a reload to swap a tree in for, and a session that
 * changed this harness could only try its tree in a pi of its own,
 * which holds none of its conversation. Where the room's launcher says
 * it takes a harness tree on a start, the seat asks its node to start
 * it again with the tree named (room.ts makes the start, by the checks
 * a start for a harness laid passes), and the pi that start makes says
 * here what it runs, as a turn, so the session carries on.
 *
 * Nothing is kept between starts: one made for any other reason names
 * no tree, and the launcher then starts the harness its node laid.
 */

import { realpathSync } from "node:fs";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isRecord } from "../../lib/internal/record.ts";
import {
	fromBeforeTree,
	lacksNeeded,
	TAKES_TREE,
} from "../../lib/internal/reload/laid.ts";
import {
	launcherFile,
	launcherSays,
} from "../../lib/internal/reload/launcher-says.ts";
import {
	checkLoad,
	describeLoad,
	type LoadReport,
} from "../../lib/internal/reload/load-check.ts";
import {
	describeLoaded,
	homely,
	LOADED_MESSAGE,
	type Loaded,
} from "../../lib/internal/reload/loaded.ts";
import {
	entryFor,
	type PackageSettings,
} from "../../lib/internal/reload/settings.ts";
import { findJobHost } from "../../lib/jobs/index.ts";
import { getParentPiInstall } from "../../lib/subagent/install.ts";
import { PACKAGE_NAME } from "./lifecycle.ts";
import { treeInItsOwnPi } from "./rules.ts";
import { RESTARTING_ENTRY } from "./start-over.ts";
import { INSTALLED } from "./transitions.ts";

/** A start a session asked for: why, and the tree, or none for the harness laid. */
export interface Onto {
	/** Why, as the session said it, said back once the start is made. */
	readonly reason: string;
	/** The tree's harness folder; left out, the harness laid is started. */
	readonly tree?: string;
}

/** Why no start names a tree where the launcher doesn't say it takes one. */
export const TAKES_UNSAID =
	"this machine's launcher does not say that it starts a session on a harness tree";

/**
 * The variable a launcher sets, on a start that took a harness tree, to
 * the tree's folder as it resolved it; unset on any other start.
 */
const TOOK_ENV = "PI_ROOM_HARNESS_TREE";

/**
 * The variable it sets to why, in a line, on a start whose tree it
 * refused and began on the harness laid instead.
 */
const REFUSED_ENV = "PI_ROOM_HARNESS_TREE_REFUSED";

/**
 * The entry a pi writes once it has said what a start asked for runs,
 * with the `tree` it runs where its launcher took one.
 */
const SAID_ENTRY = "reload-onto-said";

/** What a start is asked on, as its session reads it. */
function named(asked: Onto): string {
	return asked.tree ?? "the harness laid for this machine";
}

/** What the session is answered as its ask is queued; `checked` is how the tree loaded. */
function ontoQueued(asked: Onto, checked: string): string {
	return [
		`A start on ${named(asked)} is queued.${checked}`,
		"This session starts again on it, on this conversation, as soon as this run ends, so end your turn now, without another call.",
		"When it has started, a message says which code runs and you carry on from there; where something keeps it, as a command still out that a start can't carry or text typed and unsent, a message says what.",
		...(asked.tree === undefined
			? []
			: [
					"The harness's guards inside pi are that tree's from then until the session's next start.",
				]),
	].join(" ");
}

/** Why an ask for a start is refused as it is made. */
function ontoRefused(asked: Onto, why: string): string {
	const refused = `Nothing starts this session again on ${named(asked)}: ${why}.`;
	return asked.tree === undefined
		? refused
		: `${refused} Try the tree in a pi of its own, as a command: \`${treeInItsOwnPi(asked.tree)}\`.`;
}

/**
 * The start a room's seat asks for in place of the reload its session
 * called for, or nothing where a reload answers the call: one on
 * `tree`, where the settings name no entry to swap it in for and the
 * launcher says it takes one; and one back on the harness laid, where
 * this pi runs a tree its launcher took and `onto` names the install.
 */
export function startInPlaceOfReload(
	called: { readonly reason: string; readonly onto?: string | undefined },
	tree: string | undefined,
	settings: PackageSettings,
	env: NodeJS.ProcessEnv = process.env,
	saysAt: string = launcherFile(),
): Onto | undefined {
	if (entryFor(settings, settings.read(), PACKAGE_NAME) >= 0) return undefined;
	const { reason } = called;
	if (tree !== undefined) {
		return launcherSays(TAKES_TREE, env, saysAt) ? { reason, tree } : undefined;
	}
	const runsTree = (env[TOOK_ENV]?.trim() ?? "") !== "";
	return runsTree && called.onto?.trim() === INSTALLED ? { reason } : undefined;
}

/** A seat that takes a session's ask for a start, and drops one. */
interface Starts {
	onto(asked: Onto): string | undefined;
	drop(): boolean;
}

/**
 * Put `asked` to `room`, a tree only once it holds what the launcher
 * needs of a harness and loads in a pi of its own, and answer what the
 * session is told; throws why, where nothing is queued.
 */
export async function askOnto(
	room: Starts,
	asked: Onto,
	onProgress: (text: string) => void,
	loads: (tree: string) => Promise<LoadReport> = (tree) =>
		checkLoad(getParentPiInstall(), tree),
): Promise<string> {
	const { tree } = asked;
	const lacks = tree === undefined ? undefined : lacksNeeded(tree);
	if (lacks !== undefined) {
		throw new Error(
			ontoRefused(
				asked,
				`it lacks ${lacks}, which this machine's launcher needs of a harness before it starts a session on it`,
			),
		);
	}
	const kept = room.onto(asked);
	if (kept !== undefined) throw new Error(ontoRefused(asked, kept));
	if (tree === undefined) return ontoQueued(asked, "");
	onProgress(`Checking that ${homely(tree)} loads`);
	const report = await loads(tree);
	if (!report.ok) {
		room.drop();
		throw new Error(
			`${describeLoad(report, homely(tree))}\nNothing is started again. Fix what failed and ask again.`,
		);
	}
	return ontoQueued(
		asked,
		` It loads in a pi of its own: ${report.commands} commands, no extension failed.`,
	);
}

/** What a session is told where the start it asked for wasn't made. */
export function ontoStayed(asked: Onto, why: string): string {
	const stayed = `This session was not started again on ${named(asked)}: ${why}. It keeps the code it runs.`;
	if (asked.tree === undefined) {
		return `${stayed} Call reload again once what kept it has passed.`;
	}
	const older = fromBeforeTree(why)
		? " A node from before a start could name a harness tree answers so, and takes one once this machine runs a newer node."
		: "";
	return `${stayed}${older} Try the tree in a pi of its own, as a command: \`${treeInItsOwnPi(asked.tree)}\`, or call reload again once what kept it has passed.`;
}

function asOnto(data: unknown): Onto | undefined {
	if (!isRecord(data) || data.stayed === true || !isRecord(data.asked)) {
		return undefined;
	}
	const { reason, tree } = data.asked;
	if (typeof reason !== "string") return undefined;
	return typeof tree === "string" ? { reason, tree } : { reason };
}

/** Where a conversation stands with the starts its session asked for. */
interface Stood {
	/** The start asked for last, which no pi has yet said the outcome of. */
	readonly owed?: Onto;
	/** The tree the session was last told it runs, where it was told of one. */
	readonly ran?: string;
}

/**
 * Where `branch` stands: by the newest entry a start-again left,
 * where it carries an ask and its quit held, or the newest saying,
 * whichever comes last.
 */
export function ontoStood(branch: readonly unknown[]): Stood {
	for (let at = branch.length - 1; at >= 0; at--) {
		const entry = branch.at(at);
		if (!isRecord(entry) || entry.type !== "custom") continue;
		if (entry.customType === SAID_ENTRY) {
			const tree = isRecord(entry.data) ? entry.data.tree : undefined;
			return typeof tree === "string" ? { ran: tree } : {};
		}
		if (entry.customType === RESTARTING_ENTRY) {
			const owed = asOnto(entry.data);
			return owed === undefined ? {} : { owed };
		}
	}
	return {};
}

function same(one: string, other: string): boolean {
	try {
		return realpathSync(one) === realpathSync(other);
	} catch {
		// A folder that has gone is no folder this pi runs.
		return false;
	}
}

/** Whether this pi runs `tree`, by its launcher's word or where it loaded from. */
function runsTree(
	tree: string,
	loaded: Loaded,
	env: NodeJS.ProcessEnv,
): boolean {
	return same(env[TOOK_ENV]?.trim() || loaded.root, tree);
}

/**
 * What a pi started for another reason says, quietly, to a session
 * last told it runs `tree`: a park and a wake, or its node's own start,
 * names no tree, and its model would go by the older word.
 */
function leftTreeSaid(tree: string, loaded: Loaded): string {
	return `This session no longer runs ${tree}: this pi was started afresh, and a start that names no tree takes up the harness laid for this machine. ${describeLoaded(PACKAGE_NAME, loaded)} Call reload with onto that tree to run it again.`;
}

/**
 * What the pi a start made says of it: that it runs what was asked, or
 * that its launcher did not take the tree and why, by the launcher's
 * own two variables and, where it set neither, by the folder this pi
 * loaded from.
 */
export function startedOntoSaid(
	asked: Onto,
	loaded: Loaded,
	env: NodeJS.ProcessEnv = process.env,
): string {
	const runs = describeLoaded(PACKAGE_NAME, loaded);
	if (asked.tree === undefined) {
		return `Started again on the harness laid for this machine, as asked: ${asked.reason}. ${runs} Carry on from where you were.`;
	}
	if (runsTree(asked.tree, loaded, env)) {
		return `Started again on ${asked.tree}, as asked: ${asked.reason}. ${runs} The harness's guards inside this pi are that tree's until its next start: a start made for any other reason, a park and a wake included, takes up the harness laid for this machine again, and reload with onto "installed" does so now. Carry on from where you were.`;
	}
	const refused = env[REFUSED_ENV]?.trim();
	const why = refused ? `: ${refused}` : "";
	return `This session was started again to run ${asked.tree}, as asked (${asked.reason}), and its launcher did not take the tree${why}. ${runs} Try the tree in a pi of its own, as a command: \`${treeInItsOwnPi(asked.tree)}\`.`;
}

/**
 * Say `text` as a turn nobody typed, which only the job host starts:
 * the session asked for the start, so it carries on from what it is
 * told. With no job host it is told quietly, with its next turn.
 * `label` names the start where the session didn't ask for it.
 */
export function sayAsATurn(
	pi: ExtensionAPI,
	text: string,
	label = "the start you asked for",
): void {
	const host = findJobHost(pi.events);
	if (host) {
		host.start({ kind: "reload", label }).finish({ summary: text });
		return;
	}
	pi.sendMessage({ customType: LOADED_MESSAGE, content: text, display: false });
}

/**
 * As a pi starts: say what the start its session asked for last runs,
 * once and as a turn, where one is owed; and quietly, once, that it
 * runs a tree no longer, where it was last told it runs one. Nothing
 * here may throw.
 */
export function sayStartedOnto(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	loaded: Loaded,
	env: NodeJS.ProcessEnv = process.env,
): void {
	try {
		const { owed, ran } = ontoStood(ctx.sessionManager.getBranch());
		const at = new Date().toISOString();
		if (owed !== undefined) {
			const runs = owed.tree !== undefined && runsTree(owed.tree, loaded, env);
			pi.appendEntry(SAID_ENTRY, { at, ...(runs ? { tree: owed.tree } : {}) });
			sayAsATurn(pi, startedOntoSaid(owed, loaded, env));
			return;
		}
		if (ran === undefined || runsTree(ran, loaded, env)) return;
		pi.appendEntry(SAID_ENTRY, { at });
		pi.sendMessage({
			customType: LOADED_MESSAGE,
			content: leftTreeSaid(ran, loaded),
			display: false,
		});
	} catch {
		// A context with no session behind it has no start to speak of.
	}
}
