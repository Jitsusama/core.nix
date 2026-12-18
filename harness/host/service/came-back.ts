/**
 * Which version a realm's host came back on, said where its realm's
 * other host reads it, so the attended host restarts onto other host
 * code only after the background host has.
 *
 * A swap of the harness moves the install's `current` once, and both of
 * a realm's hosts then restarted themselves onto it in the same minutes
 * (1ONUK7's finding, 18 December): nothing went to one before the rest,
 * and the swap's reading of its hosts could turn the link back only once
 * the host the person watches had moved too. So a host says the version
 * it runs once it is ready, in a file beside its socket, and the
 * attended host holds its restart onto other host code until its
 * realm's background host has said a version whose host code is the
 * install's, and answers at its socket as the process that said it. A
 * background host that fell after it said so answers as another
 * process, or not at all, and holds the attended host where it is.
 *
 * The file is never taken back: it names the host that last came back,
 * so a background host that is down for its own restart still holds the
 * attended one. A realm whose background host never said anything, and
 * where nothing listens at its socket, has one host, which restarts as
 * it did before. So does a restart onto a version from before hosts
 * said what they came back on, as a swap turned back past this module
 * leaves the install: no host on that version would ever say it.
 */

import { randomUUID } from "node:crypto";
import { existsSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { realpath } from "node:fs/promises";
import { basename, dirname, isAbsolute, join } from "node:path";
import { z } from "zod";
import { runtimeDir as loginRuntimeDir } from "../../lib/internal/paths.ts";
import { installOfVersion } from "../../lib/internal/reload/loaded.ts";
import { hostKey, hostSocketPath } from "./address.ts";
import { controlRequest, nothingListens } from "./client.ts";
import { type HostIdentity, sameHost } from "./dispatch.ts";
import { identities, parseListResult } from "./protocol.ts";
import { hostCodeOf } from "./what-starts.ts";

/** How long the background host has to say who it is; its loop can hold some seconds. */
const ASK_ANSWER_MS = 10_000;

/**
 * This module in a version's tree. A version without it is from before
 * hosts said what they came back on, so none of its hosts is waited on.
 */
export const SAYS_IT = join("host", "service", "came-back.ts");

/** What the attended host's journal says its restart waits for. */
export const NOT_BACK =
	"the background host has not yet come back on the new host code";

/** How many characters of a version's name a journal line shows. */
const SHORT_VERSION = 12;

/** What a host says once it is ready: who it is and the version it runs. */
export interface CameBack {
	/** The host, as its `list` names it. */
	readonly host: HostIdentity;
	/** The package root it runs, resolved through any link. */
	readonly root: string;
}

// Fields a later version adds are passed over, so an older host still
// reads who came back on what.
const cameBack = z.object({
	host: identities.host,
	root: z.string().min(1).refine(isAbsolute),
});

/** The file the host keyed `key` says what it came back on in, beside its socket. */
export function cameBackPath(
	key: string,
	runtimeDir = loginRuntimeDir(),
): string {
	if (!runtimeDir || !isAbsolute(runtimeDir))
		throw new Error("A host says what it came back on in its runtime folder");
	return join(runtimeDir, "pi-host", `${key}.came-back`);
}

/**
 * Say in `file` what a ready host came back on, through a rename, so a
 * reader finds the last host's word or this one's, never half of one.
 * A throw leaves the last word standing.
 */
export function sayCameBack(file: string, said: CameBack): void {
	const writing = join(dirname(file), `.${basename(file)}.new`);
	writeFileSync(writing, `${JSON.stringify(said)}\n`);
	renameSync(writing, file);
}

/** What `file` says a host came back on, or nothing when it says none that reads. */
export function cameBackIn(file: string): CameBack | undefined {
	try {
		const parsed = cameBack.safeParse(JSON.parse(readFileSync(file, "utf8")));
		return parsed.success ? parsed.data : undefined;
	} catch {
		// No file, or one that isn't JSON: no host has said it came back.
		return undefined;
	}
}

/** What asking a host who it is came to. */
type Answer =
	| { readonly host: HostIdentity }
	| { readonly silent: true }
	| { readonly failed: string };

/** Ask the host listening at `socket` who it is, as its `list` says. */
async function whoListens(socket: string, answerMs: number): Promise<Answer> {
	try {
		const reply = await controlRequest(
			socket,
			{ v: 1, id: randomUUID(), op: "list" },
			answerMs,
		);
		if (!reply.ok) return { failed: reply.error.message };
		return { host: parseListResult(reply.result).host };
	} catch (error) {
		if (nothingListens(error)) return { silent: true };
		return { failed: error instanceof Error ? error.message : String(error) };
	}
}

/** A version by the start of its folder's name, as a restart's own line names one. */
function short(root: string): string {
	return basename(root).slice(0, SHORT_VERSION);
}

/**
 * How the attended host of `realm`, running the version at `root`, asks
 * whether its restart onto the install's host code must wait for the
 * realm's background host: each ask answers why, naming what it asked
 * and what it read, or nothing once the background host has come back
 * on that code. It answers nothing too for a realm with no background
 * host, a `current` naming a version from before hosts said what they
 * came back on, and a `root` outside an install. A `current` it can't
 * read throws, since it can't tell.
 */
export function waitsOnBackground(options: {
	readonly realm: string;
	readonly root: string;
	readonly runtimeDir?: string | undefined;
	/** How long the background host has to answer; ASK_ANSWER_MS by default. */
	readonly answerMs?: number;
}): () => Promise<string | undefined> {
	const install = installOfVersion(options.root);
	if (install === undefined) return async () => undefined;
	const key = hostKey(options.realm, "background");
	const link = join(install, "current");
	// A version's code never changes under its name, so each is read once.
	const codes = new Map<string, Promise<string>>();
	const codeOf = (version: string) => {
		let code = codes.get(version);
		if (!code) {
			code = hostCodeOf(version);
			codes.set(version, code);
		}
		return code;
	};
	return async () => {
		const now = await realpath(link);
		if (!existsSync(join(now, SAYS_IT))) return undefined;
		const file = cameBackPath(key, options.runtimeDir);
		const socket = hostSocketPath(
			options.realm,
			"background",
			options.runtimeDir,
		);
		const said = cameBackIn(file);
		const answer = await whoListens(socket, options.answerMs ?? ASK_ANSWER_MS);
		const last =
			said === undefined
				? `no host has said in ${file} what it came back on`
				: `pid ${said.host.owner.pid} last said it came back on ${short(said.root)}`;
		const wanted = `the install names ${short(now)}`;
		if ("silent" in answer) {
			// Never said, and nothing there: this realm has no background host.
			if (said === undefined) return undefined;
			return `${NOT_BACK}: nothing listens at ${socket}, ${last}, and ${wanted}`;
		}
		if ("failed" in answer)
			return `${NOT_BACK}: asked at ${socket} who listens, it gave no answer to go by (${answer.failed}), ${last}, and ${wanted}`;
		const { pid } = answer.host.owner;
		if (said === undefined || !sameHost(said.host, answer.host))
			return `${NOT_BACK}: pid ${pid} answers at ${socket} and has not said it came back, ${last}, and ${wanted}`;
		if (said.root === now || (await codeOf(said.root)) === (await codeOf(now)))
			return undefined;
		return `${NOT_BACK}: pid ${pid} answers at ${socket} and says it came back on ${short(said.root)}, whose host code is not that of ${short(now)}, which the install names`;
	};
}
