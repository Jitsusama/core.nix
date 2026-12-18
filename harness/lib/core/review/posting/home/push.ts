/**
 * A push to the branch of the person's own open pull, asked of the
 * person's own machine by a machine the host refuses.
 *
 * Git's own push is refused there by the machine's address, whatever
 * its sign-in, so a session's commits went nowhere until the person's
 * steward pushed them by hand. Here the commits cross as data: a thin
 * bundle of what the branch holds that this checkout's remote does
 * not, after one line that names the head this checkout last read of
 * the branch, the commit pushed and whether it replaces. The machine
 * that made this one is asked for the act `branch-push` with the
 * branch's page as its word, since a checkout knows its remote and
 * its branch and can ask the host for no pull's number, and that
 * machine judges the push from what the host tells it
 * (`push-at-home.ts`).
 *
 * This is the asking side, and what both sides hold in common: the
 * line, the answer and the bound.
 */

import { mkdtemp, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { removeTreeOff } from "../../../../internal/files/remove-tree.ts";
import { isRecord } from "../../../../internal/record.ts";
import type { Exec } from "../../../exec/index.ts";
import type { HomeRoad } from "../../../web/at-home.ts";
import {
	actedAtHome,
	type HomeAct,
	HomeActRefused,
	strictRefusal,
} from "./acted.ts";

/** The act a machine declares for pushing a pull's branch for another. */
export const PUSH_ACT = "branch-push";

/** The most the act is fed: the line and the bundle together. */
export const PUSH_MOST_BYTES = 16_777_216;

/** A commit's whole name. */
const WHOLE_COMMIT = /^[0-9a-f]{40}$/;

/** The line the bundle follows. */
export interface PushLine {
	/** The head this checkout last read of the branch, where it read one. */
	readonly old?: string;
	/** The commit pushed. */
	readonly head: string;
	/** Whether the push replaces what the host holds. */
	readonly replace: boolean;
}

/** What the person's own machine answers once the host holds the commit. */
export interface Pushed {
	readonly head: string;
	/** The pull whose head branch was written. */
	readonly pull: number;
	/** Whether the host held the commit before anything was pushed. */
	readonly already: boolean;
}

/** The line as it is written, its newline last. */
export function lineWritten(line: PushLine): string {
	return `${JSON.stringify(line)}\n`;
}

/** The line read, or nothing where it is no such line. */
export function lineFrom(said: string): PushLine | undefined {
	let read: unknown;
	try {
		read = JSON.parse(said);
	} catch {
		// No JSON: no line this road wrote.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { old, head, replace } = read;
	if (typeof head !== "string" || !WHOLE_COMMIT.test(head)) return undefined;
	if (typeof replace !== "boolean") return undefined;
	if (old === undefined) return { head, replace };
	return typeof old === "string" && WHOLE_COMMIT.test(old)
		? { old, head, replace }
		: undefined;
}

/** The answer as it is written. */
export function pushedWritten(pushed: Pushed): string {
	return `${JSON.stringify(pushed)}\n`;
}

/** The answer read, or nothing where it is no such answer. */
export function pushedFrom(stdout: string): Pushed | undefined {
	let read: unknown;
	try {
		read = JSON.parse(stdout);
	} catch {
		// No JSON: an answer that did not arrive whole.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { head, pull, already } = read;
	return typeof head === "string" &&
		typeof pull === "number" &&
		typeof already === "boolean"
		? { head, pull, already }
		: undefined;
}

/** A remote's address, as an https one or either of ssh's two forms. */
const REMOTE =
	/^(?:https:\/\/(?:[^@/]+@)?|ssh:\/\/(?:[^@/]+@)?|[^@/:]+@)([A-Za-z0-9.-]+)[/:]([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+?)(?:\.git)?\/?$/;

/**
 * The page of the repository at the remote address `remote`, or
 * nothing where the address names no repository on a host.
 */
export function repositoryPage(remote: string): string | undefined {
	const [, host, owner, repo] = REMOTE.exec(remote.trim()) ?? [];
	return host === undefined || owner === undefined || repo === undefined
		? undefined
		: `https://${host.toLowerCase()}/${owner}/${repo}`;
}

/** The page of `branch` in that repository, or nothing where it has none. */
export function branchPage(remote: string, branch: string): string | undefined {
	const page = repositoryPage(remote);
	return page === undefined ? undefined : `${page}/tree/${branch}`;
}

/** One push, as the tree's publisher asks for it. */
export interface HomePush {
	readonly treePath: string;
	readonly remote: string;
	readonly branch: string;
	/** The commit pushed, when git could say. */
	readonly pushing: string | undefined;
	readonly replace: boolean;
	/** What a replace expects the remote to hold, when the tree knows. */
	readonly lease: string | undefined;
}

/** How a push fared by the person's own machine. */
export type HomePushed =
	| { readonly kind: "sent"; readonly road: string }
	| { readonly kind: "refused"; readonly reason: string };

/** What the asking side runs. */
export interface PushHomeDeps {
	readonly exec: Exec;
	readonly road: HomeRoad;
	/** Whether this session is fenced strict, which asks no act. */
	readonly strict: boolean;
	readonly signal?: AbortSignal;
}

/** What git answered, trimmed, or nothing where it failed. */
async function git(
	exec: Exec,
	tree: string,
	args: string[],
): Promise<string | undefined> {
	const ran = await exec("git", ["-C", tree, ...args]);
	return ran.code === 0 ? ran.stdout.trim() : undefined;
}

/** Why this machine made nothing to send, said as a refusal. */
function unmade(why: string): HomeActRefused {
	return new HomeActRefused(
		"unmade",
		`The host refuses this machine by its address, so the push goes from the person's own machine, and ${why} Nothing was pushed.`,
	);
}

/** The act for `push`, once this checkout says what it carries. */
async function actOf(
	exec: Exec,
	push: HomePush,
	folder: string,
): Promise<HomeAct> {
	const { treePath, remote, branch } = push;
	const address = await git(exec, treePath, ["remote", "get-url", remote]);
	const page = address === undefined ? undefined : branchPage(address, branch);
	if (page === undefined) {
		throw unmade(
			`${remote}'s address${address === undefined ? "" : `, ${address},`} names no repository on a host that machine could push to.`,
		);
	}
	const standing = await git(exec, treePath, [
		"rev-parse",
		"--verify",
		"-q",
		`refs/heads/${branch}`,
	]);
	if (push.pushing === undefined || standing !== push.pushing) {
		throw unmade(
			`${branch} moved while it was being pushed, so what it would carry is not what was asked.`,
		);
	}
	const old = push.replace
		? push.lease
		: await git(exec, treePath, [
				"rev-parse",
				"--verify",
				"-q",
				`refs/remotes/${remote}/${branch}`,
			]);
	if (push.replace && old === undefined) {
		throw unmade(
			`a replace goes only by the head this checkout last read of ${remote}/${branch}, and it has read none.`,
		);
	}
	const file = join(folder, "push.bundle");
	const bundled = await exec("git", [
		"-C",
		treePath,
		"bundle",
		"create",
		file,
		`refs/heads/${branch}`,
		"--not",
		`--remotes=${remote}`,
	]);
	if (bundled.code !== 0) {
		throw unmade(
			`git made no bundle of what ${branch} holds that ${remote} does not: ${bundled.stderr.replace(/\s+/g, " ").trim()}`,
		);
	}
	const line = Buffer.from(
		lineWritten({
			...(old === undefined ? {} : { old }),
			head: push.pushing,
			replace: push.replace,
		}),
	);
	const bundle = await readFile(file);
	if (line.length + bundle.length > PUSH_MOST_BYTES) {
		throw unmade(
			`its commits come to ${bundle.length} bytes as a bundle, more than the ${PUSH_MOST_BYTES} that machine is fed. Hand them to a machine the host answers (work carry bundles them).`,
		);
	}
	return {
		act: PUSH_ACT,
		word: page,
		input: Buffer.concat([line, bundle]),
		what: `the push of ${branch} to ${page}`,
		moved:
			"A push goes only onto the head this checkout last read of the branch, and this machine can't fetch what the host holds now. Hand the commits to a machine the host answers (work carry bundles them), which fetches the branch and pushes.",
	};
}

/**
 * How a tree's push goes by the person's own machine, where the host
 * refuses this one: asked once git's own push was refused so.
 */
export function pushingHome(
	deps: PushHomeDeps,
): (push: HomePush) => Promise<HomePushed> {
	return async (push) => {
		const folder = await mkdtemp(join(tmpdir(), "pi-push-home-"));
		try {
			const of = await actOf(deps.exec, push, folder);
			if (deps.strict) throw strictRefusal(of);
			const acted = await actedAtHome(
				deps.road,
				of,
				(stdout) => pushedFrom(stdout)?.head === push.pushing,
				deps.signal,
			);
			return {
				kind: "sent",
				road: `mycelium act ${PUSH_ACT} --on ${acted.home}`,
			};
		} catch (error) {
			if (error instanceof HomeActRefused) {
				return { kind: "refused", reason: error.message };
			}
			throw error;
		} finally {
			// A bundle left behind is the temporary folder's to lose: what
			// the push came to is said either way.
			await removeTreeOff(folder).catch(() => undefined);
		}
	};
}
