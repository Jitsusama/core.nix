/**
 * A repository's own word on its merge gate, read from its checkout.
 *
 * A gate was named only in the package config of the machine a merge
 * was asked on (merge-gate.ts), so every machine had to be laid with
 * each repository's entry, and one that wasn't merged unread. A cloud
 * machine's config named none: on 16 December eight merges of one
 * repository there went to its host with no gate run, and each was
 * refused for a status only that repository's gate writes. So a
 * repository says its gate itself, in `.pi/merge-gate.json` at its
 * top, in either form a machine's config gives one:
 *
 *   { "command": "merge-net ready", "minutes": 60 }
 *
 * and `review_offer merge` runs it wherever a machine's config names
 * none for the repository. A machine's entry still wins, so one
 * machine may name another gate.
 *
 * The file is read as origin's base branch holds it in the checkout,
 * never from the working tree: the change being merged is often what
 * the checkout stands on, and a change that could rewrite its own gate
 * would be held to nothing. A change to the gate so takes hold once it
 * has merged, under the gate it replaces. Only a checkout whose origin
 * is the change's repository is read, so a merge asked from another
 * repository's folder never runs that one's gate.
 *
 * Where no gate ran and the host refuses the merge for a status it
 * wants, the refusal says which status, why no gate ran to earn it,
 * and the command that does where the status's own name gives one
 * that is on this machine.
 */

import { repoElsewhere } from "../../lib/core/review/index.ts";
import {
	type Gate,
	type GateRun,
	gateNamed,
	isFolder,
	quoted,
	type RunGate,
} from "./merge-gate.ts";

/** Where a repository says its gate, from its checkout's top. */
export const REPO_GATE_FILE = ".pi/merge-gate.json";

/**
 * How long each read of the checkout may take: git reading its own
 * objects, and at most one small file fetched where a clone keeps none.
 */
const READ_MS = 30_000;

/** What a repository says of its gate, as its checkout reads. */
export type RepoGate =
	/** It names none that can be read here, and why. */
	| { readonly kind: "none"; readonly why: string }
	| ({ readonly kind: "gate" } & Gate)
	/** It names one that can't be read as a gate, or couldn't be read. */
	| { readonly kind: "malformed"; readonly problem: string };

/** Whether a read ended by the runner's hand, not git's. */
function stopped(ran: GateRun): boolean {
	return ran.killed || ran.aborted === true;
}

/**
 * The gate `repo` names for itself, read in the checkout at `cwd` from
 * the file as origin's `base` holds it.
 */
export async function repoGate(
	repo: string,
	base: string,
	cwd: string,
	run: RunGate,
): Promise<RepoGate> {
	const none = (why: string): RepoGate => ({ kind: "none", why });
	if (base === "") return none("the change names no base branch");
	if (!(await isFolder(cwd))) return none(`${cwd} is no folder`);
	const unread = (what: string, ran: GateRun): RepoGate => ({
		kind: "malformed",
		problem: `Whether ${repo} names a merge gate couldn't be read in ${cwd}: ${what} ${ran.killed ? `took more than ${READ_MS / 1000} seconds` : ran.aborted === true ? "was stopped with the call" : `failed (exit ${ran.code})${ran.stderr.trim() ? `: ${ran.stderr.trim().split("\n").at(-1)}` : ""}`}. Merge again once it can be.`,
	});
	const read = (line: string) => run(line, cwd, READ_MS);

	const origin = await read("git remote get-url origin");
	if (stopped(origin)) return unread("reading its origin", origin);
	if (origin.code !== 0) {
		return none(`${cwd} is no checkout with an origin to say whose it is`);
	}
	const apart = repoElsewhere(origin.stdout.trim(), repo);
	if (apart !== undefined) {
		return none(`${cwd} is a checkout of ${apart.checkout}, not of ${repo}`);
	}

	const tracking = `origin/${base}`;
	const tip = await read(
		`git rev-parse --verify --quiet ${quoted(`refs/remotes/${tracking}^{commit}`)}`,
	);
	if (stopped(tip)) return unread(`reading ${tracking}`, tip);
	const at = tip.stdout.trim();
	if (tip.code !== 0 || at === "") {
		return none(`the checkout at ${cwd} has no ${tracking}`);
	}

	const where = `${REPO_GATE_FILE} on ${tracking}`;
	const listed = await read(
		`git ls-tree ${quoted(at)} -- ${quoted(REPO_GATE_FILE)}`,
	);
	if (stopped(listed) || listed.code !== 0) {
		return unread(`looking for ${where}`, listed);
	}
	const entry = /^\d+ (\w+) ([0-9a-f]+)\t/.exec(listed.stdout);
	if (entry === null)
		return none(`${tracking} in ${cwd} holds no ${REPO_GATE_FILE}`);
	const mend = `It is read as ${tracking} holds it in ${cwd}: mend it on ${base}, then merge again.`;
	if (entry[1] !== "blob") {
		return {
			kind: "malformed",
			problem: `${where} is no file, so it names no gate. ${mend}`,
		};
	}
	const file = await read(`git cat-file blob ${quoted(entry[2] ?? "")}`);
	if (stopped(file) || file.code !== 0) return unread(`reading ${where}`, file);
	let named: unknown;
	try {
		named = JSON.parse(file.stdout);
	} catch {
		return {
			kind: "malformed",
			problem: `${where} isn't JSON, so the gate it names can't be read. ${mend}`,
		};
	}
	const gate = gateNamed(named, repo, where);
	if (gate.kind === "malformed") {
		return { kind: "malformed", problem: `${gate.problem} ${mend}` };
	}
	return gate.kind === "gate" ? gate : none(`${where} names none`);
}

/** A host's refusal of a merge for a status the head lacks. */
const STATUS_WANTED = /Required status check "([^"]+)" is expected/;

/** A status named as a program and its verb, as `merge-net/ready` is. */
const PROGRAM_AND_VERB = /^([A-Za-z0-9._-]+)\/([A-Za-z0-9._-]+)$/;

/** What a merge its host refused for a wanted status is asked of. */
export interface Unearned {
	/** The change, as a refusal names it. */
	readonly label: string;
	/** The head the merge was held to, in full where it is known. */
	readonly head: string | undefined;
	readonly cwd: string;
	/** The gate that ran and passed, where one did. */
	readonly ran: Gate | undefined;
	/** Why none ran, where none did. */
	readonly why: string | undefined;
	readonly run: RunGate;
}

/**
 * What to say of a merge the host refused with `said`, where that
 * refusal is for a status the head lacks, or nothing where it isn't.
 * The host's own words are kept last.
 */
export async function unearnedStatus(
	said: string,
	merge: Unearned,
): Promise<string | undefined> {
	const status = STATUS_WANTED.exec(said)?.[1];
	if (status === undefined) return undefined;
	const head = merge.head?.slice(0, 12) ?? "its head";
	const wants = `${merge.label} was not merged: its host wants the status "${status}" on ${head}`;
	const host = `The host said: ${said.trim()}`;
	if (merge.ran !== undefined) {
		return `${wants}, and its merge gate \`${merge.ran.command}\`, which passed it, left no such status there. Where the gate writes it, running the gate by hand in ${merge.cwd} shows why the write failed; merge again once the head holds it. ${host}`;
	}
	const named = PROGRAM_AND_VERB.exec(status);
	const here =
		named !== null &&
		merge.head !== undefined &&
		(await isFolder(merge.cwd)) &&
		(await merge
			.run(
				`command -v -- ${quoted(named[1] ?? "")} > /dev/null`,
				merge.cwd,
				READ_MS,
			)
			.then(
				(ran) => ran.code === 0 && !stopped(ran),
				() => false,
			));
	const byName =
		named !== null && here
			? ` By its name, \`${named[1]} ${named[2]} ${merge.head}\`, run in a checkout of the repository, earns it: run that, then merge again.`
			: "";
	return `${wants}, and no merge gate ran to earn it, since ${merge.why ?? "none is named"}.${byName} The repository says what earns it by naming its gate in ${REPO_GATE_FILE} on its base branch, which a merge asked with \`repo\` naming a checkout of it then runs itself. ${host}`;
}
