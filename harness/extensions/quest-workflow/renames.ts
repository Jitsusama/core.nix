/**
 * What a call to the hypha tool is taken as when it says an older
 * word: an action, an argument or a hypha's long-kept name, each given
 * the word the tool says now, so a resumed session, a skill or a habit
 * is answered rather than refused, while the schema shows only the
 * new. Kept apart from the action list so an old name is never read as
 * one the tool offers.
 */

import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import {
	isTag,
	saidActions,
	saidPriority,
	tagOf,
} from "../../lib/core/quest/said.ts";
import { isHyphaId } from "../../lib/internal/quest/creation/id.ts";
import { isRecord } from "../../lib/internal/record.ts";

/** Actions renamed before the tool spoke mycelium, by their old name. */
const RENAMED_ACTIONS: Readonly<Record<string, string>> = {
	"tree-prune": "tree-release",
	workspace: "sessions",
};

/** A spawn that named its layout in its action, as `spawn-tab` did. */
const LAID_OUT_SPAWN = /^spawn-(tab|pane|window)$/u;

/**
 * The three acts that put a quest straight into a priority, by the
 * act now said and the priority it names: a hypha is fed or starved
 * into the state.
 */
const JUMPS: Readonly<Record<string, readonly [string, string]>> = {
	drive: ["feed", saidPriority("driving")],
	park: ["starve", saidPriority("bench")],
	defer: ["starve", saidPriority("someday")],
};

/** A document's id, as against a hypha's. */
const DOCUMENT_ID = /^(?:PLAN|RSCH|BRIF|RPRT)-/u;

/**
 * Which of the two words an old `conclude` or `retire` is said as now:
 * a document's where the call says so, names one document, or names
 * nothing while one is focused, and a hypha's otherwise, as the tool
 * worked it out before its words said which.
 */
function endingSaid(
	args: Record<string, unknown>,
	said: readonly string[],
	focused: boolean,
): string | undefined {
	const [ofHypha, ofDocument] = said;
	const id = typeof args.id === "string" ? args.id.trim() : "";
	const document =
		args.scope === "document" ||
		(args.scope !== "quest" &&
			args.scope !== "hypha" &&
			(id === "" ? focused : DOCUMENT_ID.test(id) && !id.includes(",")));
	return document ? ofDocument : ofHypha;
}

/**
 * A hypha call's arguments with each older word given the one said
 * now; a call that says none comes back as it was, for the schema to
 * judge. `focused` is whether the session has a document focused.
 */
export function withRenamedAction(args: unknown, focused = false): unknown {
	if (!isRecord(args) || typeof args.action !== "string") return args;
	const leading = withoutOldArguments(args);
	const action = RENAMED_ACTIONS[args.action] ?? args.action;
	const laidOut = LAID_OUT_SPAWN.exec(action)?.[1];
	if (laidOut !== undefined) {
		// The layout it named is said beside it, unless the call said one.
		return {
			...leading,
			action: saidActions("spawn")[0],
			layout: args.layout ?? laidOut,
		};
	}
	const jump = JUMPS[action];
	if (jump !== undefined) {
		return { ...leading, action: jump[0], priority: jump[1] };
	}
	const said = saidActions(action);
	const now = said.length > 1 ? endingSaid(args, said, focused) : said[0];
	return now === args.action && leading === args
		? args
		: { ...leading, action: now };
}

/**
 * A call's arguments without the two the tool no longer declares: the
 * `parent` of a subquest, said now as the `leading` hypha of a ramus,
 * and the `scope` of an ending, which the word for the ending says. A
 * call with neither comes back as it was.
 */
function withoutOldArguments(
	args: Record<string, unknown>,
): Record<string, unknown> {
	if (!("parent" in args) && !("scope" in args)) return args;
	const { parent, scope: _said, ...rest } = args;
	return parent === undefined || "leading" in rest
		? rest
		: { ...rest, leading: parent };
}

/** The arguments that name a hypha, each one id or several by commas. */
const NAMES_HYPHAE = ["id", "leading", "target"] as const;

/**
 * A hypha call's arguments with each tag standing alone given the long
 * id of the one hypha under `root` that ends in it, and each long id
 * no folder there is named by given the same, so an id said under the
 * prefix a record no longer carries, or doesn't carry yet, still opens
 * it. A tag no folder ends in, or two do, stays as it was said, for the
 * action to answer: it may be an alias, or a hypha another machine
 * keeps. The folders are listed only for a call that names such a one.
 */
export function withTagsNamed(args: unknown, root: string): unknown {
	if (!isRecord(args)) return args;
	let folders: string[] | undefined;
	const named = (said: string): string => {
		const text = said.trim();
		const elsewhere = isHyphaId(text) && !existsSync(join(root, text));
		const tag = elsewhere ? tagOf(text) : text;
		if (tag === undefined || !isTag(tag)) return said;
		folders ??= foldersUnder(root);
		const ending = folders.filter((name) => tagOf(name) === tag);
		const [only] = ending;
		return ending.length === 1 && only !== undefined ? only : said;
	};
	let out = args;
	for (const key of NAMES_HYPHAE) {
		const value = args[key];
		if (typeof value !== "string") continue;
		const long = value.split(",").map(named).join(",");
		if (long !== value) out = { ...out, [key]: long };
	}
	return out;
}

/** The names of the folders under `root`, or none where it can't be read. */
function foldersUnder(root: string): string[] {
	try {
		return readdirSync(root);
	} catch {
		// No folder to read is no hypha to name: the tag is answered as said.
		return [];
	}
}
