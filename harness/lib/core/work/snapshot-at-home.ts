/**
 * What the program a home machine's act runs does when another
 * machine asks it for one commit of a repository: fetch that commit
 * alone, with this machine's sign-in, and hand it over as a bundle.
 *
 * A machine made for the work has an address of its own, which an
 * owner that lists the addresses its repositories answer refuses, so
 * a snapshot there can fetch nothing. It asks its node for the act
 * `commit-carry` on the machine that made it (`snapshot-home.ts`).
 * The sign-in never crosses. The program
 * (`scripts/pi-commit-carry-at-home.ts`) is held to the hosts its row
 * lists and, where the row names any, to its repositories. It asks no
 * node and knows nothing of who asked: it leaves one file in the
 * folder its node gave the run and says its name, bytes and sum on
 * its last line, and the node sends that file to the machine the ask
 * came from.
 *
 * The commit is fetched at depth one, so the bundle holds its tree
 * and none of its history: a snapshot is read at a commit, and a
 * repository's history can run to many times its tree.
 */

import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { rm, stat } from "node:fs/promises";
import { join } from "node:path";
import { isRecord } from "../../internal/record.ts";
import type { Exec } from "../exec/index.ts";
import type { ActEnded } from "../review/posting/home/acted.ts";
import {
	AS_GH,
	NO_NAME,
	rowOf,
	said,
	unlistedBy,
} from "../review/posting/home/push-at-home.ts";
import { ENDS } from "../review/posting/home/wire.ts";

/** The act a home machine declares for it. */
export const CARRY_ACT = "commit-carry";

/** The variable in which a node names the folder a run leaves its file in. */
export const HANDS_VARIABLE = "MYCELIUM_ACT_HANDS";

/** The most bytes one commit's bundle is handed over in. */
export const CARRY_MOST_BYTES = 2_147_483_648;

/** A commit's whole id. */
export const WHOLE_COMMIT = /^[0-9a-f]{40}$/;

/** The ref a carried commit is kept under, in the bundle and the store. */
export const carriedRef = (commit: string) => `refs/carried/${commit}`;

/** The file a commit's bundle goes by: the commit's id, so one ask is one name. */
export const bundleNamed = (commit: string) => `${commit}.bundle`;

/** What the program says it handed over, on its last line. */
export interface Handed {
	/** The file's bare name in the run's folder. */
	readonly file: string;
	readonly bytes: number;
	/** The SHA-256 of those bytes, in lower-case hex. */
	readonly sha256: string;
	readonly commit: string;
	/** The repository, as OWNER/NAME. */
	readonly repo: string;
}

/** What was handed over, as the last line says it. */
export function handedWritten(handed: Handed): string {
	return `${JSON.stringify(handed)}\n`;
}

/** What `stdout`'s last line says was handed over, or nothing. */
export function handedFrom(stdout: string): Handed | undefined {
	let read: unknown;
	try {
		read = JSON.parse(stdout.trimEnd().split("\n").at(-1) ?? "");
	} catch {
		// A line cut short, or one that is no JSON, says nothing.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { file, bytes, sha256, commit, repo } = read;
	return typeof file === "string" &&
		typeof commit === "string" &&
		file === bundleNamed(commit) &&
		WHOLE_COMMIT.test(commit) &&
		typeof bytes === "number" &&
		Number.isSafeInteger(bytes) &&
		bytes > 0 &&
		typeof sha256 === "string" &&
		/^[0-9a-f]{64}$/.test(sha256) &&
		typeof repo === "string"
		? { file, bytes, sha256, commit, repo }
		: undefined;
}

/** The SHA-256 of the file at `path`, read a piece at a time. */
export async function sumOf(path: string): Promise<string> {
	const sum = createHash("sha256");
	for await (const piece of createReadStream(path)) sum.update(piece);
	return sum.digest("hex");
}

/** How the words are written, said where they are in no shape. */
const SHAPE =
	"its words are --host NAME [--host NAME]... [--repo OWNER/NAME]... PAGE, the page a commit's, as https://HOST/OWNER/NAME/commit/ID, the id whole";

/** A commit's page: a host, an owner, a repository and the commit's whole id. */
const COMMIT_PAGE =
	/^https:\/\/([a-z0-9.-]+)\/([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+)\/commit\/([0-9a-f]{40})$/;

/** What the row lets through, as its refusal ends. */
const DOES = "a commit is carried from for another machine";

/** The words read: the row's, then the commit's page last. */
type Asked =
	| {
			readonly ok: true;
			readonly page: string;
			readonly host: string;
			readonly owner: string;
			readonly repo: string;
			readonly commit: string;
	  }
	| { readonly ok: false; readonly why: string };

/** The words read, held to the hosts and repositories the row lists. */
export function carryAsked(words: readonly string[]): Asked {
	const row = rowOf(words.slice(0, -1));
	const page = words.at(-1) ?? "";
	const [, host, owner, repo, commit] = COMMIT_PAGE.exec(page) ?? [];
	if (
		row === undefined ||
		host === undefined ||
		owner === undefined ||
		repo === undefined ||
		commit === undefined ||
		NO_NAME.test(owner) ||
		NO_NAME.test(repo)
	) {
		return { ok: false, why: SHAPE };
	}
	const why = unlistedBy(row, host, owner, repo, DOES);
	return why === undefined
		? { ok: true, page, host, owner, repo, commit }
		: { ok: false, why };
}

/** What the program is given on the machine it runs on. */
export interface CarryDeps {
	readonly exec: Exec;
	/** Keeps one line of the record, or throws where it can't. */
	readonly record: (line: Record<string, unknown>) => void;
	/** An empty folder of this run's own, removed by whoever made it. */
	readonly folder: string;
	/** The folder its node gave the run to leave a file in, if it gave one. */
	readonly hands: string | undefined;
	/** Where the repository is fetched from. */
	readonly address?: (host: string, owner: string, repo: string) => string;
	/** Settings git is given before its verb, as how it signs in. */
	readonly settings?: readonly string[];
	readonly now?: () => Date;
}

/** The commit fetched alone and bundled into the run's folder. */
async function carried(
	deps: CarryDeps,
	ask: Asked & { ok: true },
	hands: string,
): Promise<ActEnded & { readonly bytes?: number }> {
	const store = join(deps.folder, "store");
	const address = (deps.address ?? ((h, o, r) => `https://${h}/${o}/${r}.git`))(
		ask.host,
		ask.owner,
		ask.repo,
	);
	const failed = (what: string, ran: { stdout: string; stderr: string }) => ({
		code: ENDS.failed,
		why: `${what}: ${said(ran)}`,
	});
	const made = await deps.exec("git", ["init", "--bare", "-q", store]);
	if (made.code !== 0) return failed("git made no folder to fetch into", made);
	const git = (...args: string[]) =>
		deps.exec("git", ["-C", store, ...(deps.settings ?? AS_GH), ...args]);
	const ref = carriedRef(ask.commit);
	const fetched = await git(
		"fetch",
		"-q",
		"--no-tags",
		"--depth=1",
		address,
		`${ask.commit}:${ref}`,
	);
	if (fetched.code !== 0) {
		return failed(
			`the host gave no commit ${ask.commit} of ${ask.owner}/${ask.repo}`,
			fetched,
		);
	}
	const file = bundleNamed(ask.commit);
	const path = join(hands, file);
	const bundled = await git("bundle", "create", "-q", path, ref);
	if (bundled.code !== 0) return failed("git made no bundle of it", bundled);
	const { size: bytes } = await stat(path);
	if (bytes > CARRY_MOST_BYTES) {
		await rm(path, { force: true });
		return {
			code: ENDS.shape,
			why: `the commit's bundle is ${bytes} bytes, more than the ${CARRY_MOST_BYTES} one is handed over in`,
		};
	}
	const handed: Handed = {
		file,
		bytes,
		sha256: await sumOf(path),
		commit: ask.commit,
		repo: `${ask.owner}/${ask.repo}`,
	};
	return { out: handedWritten(handed), bytes };
}

/**
 * Do what the program is asked by `words`: fetch the commit where
 * the row lets its repository through, leave its bundle in the run's
 * folder, and say how it ended. Every end is a line of the record.
 */
export async function carryAtHome(
	deps: CarryDeps,
	words: readonly string[],
): Promise<ActEnded> {
	const ask = carryAsked(words);
	let ended: ActEnded & { readonly bytes?: number };
	if (!ask.ok) {
		ended = { code: ENDS.shape, why: ask.why };
	} else if (deps.hands === undefined || deps.hands === "") {
		ended = {
			code: ENDS.shape,
			why: `this run was given no folder to leave a file in (${HANDS_VARIABLE}), as an act whose row says it hands one is`,
		};
	} else {
		try {
			ended = await carried(deps, ask, deps.hands);
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			ended = { code: ENDS.failed, why };
		}
	}
	deps.record({
		at: (deps.now?.() ?? new Date()).toISOString(),
		act: CARRY_ACT,
		page: words.at(-1) ?? "",
		...(ask.ok && "out" in ended
			? {
					ended: 0,
					commit: ask.commit,
					repo: `${ask.owner}/${ask.repo}`,
					bytes: ended.bytes,
				}
			: "out" in ended
				? { ended: 0 }
				: { ended: ended.code, why: ended.why }),
	});
	return "out" in ended ? { out: ended.out } : ended;
}
