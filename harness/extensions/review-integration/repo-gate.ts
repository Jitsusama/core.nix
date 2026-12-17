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
 * Where the file is read from decides who names the command a merge
 * runs, so it is read narrowly:
 *
 * - As origin's own branch holds it in the checkout (`origin/HEAD`,
 *   the repository's default), never from the working tree and never
 *   from the change's base. The change being merged is often what the
 *   checkout stands on, and a stacked change's base is its author's
 *   own lower branch: read from either, a change would name the gate
 *   it is held to. Only a clone that doesn't say which branch is
 *   origin's own is read at the change's base. A change to the gate
 *   so takes hold once it has merged, under the gate it replaces.
 * - Only in a checkout whose origin is the change's repository, so a
 *   merge asked from another repository's folder never runs that
 *   one's gate.
 * - Never in a session whose commands run in a sandbox (offer-merge.ts
 *   asks before it calls here). The gate runs outside it, and a fenced
 *   command can write the refs and objects the file is read from, and
 *   the settings git itself runs by. A reload onto a tree is refused
 *   there for the same reason.
 * - Believed only as origin has it now. A clone's refs and objects
 *   are what a fenced command may write, one of another session that
 *   shares the clone too: it could write a commit that holds the file
 *   and put the clone's copy of origin's branch at it, for the next
 *   unfenced merge to run as the account. So the clone's copy says
 *   only whether a file is there to ask about. Where it shows one,
 *   origin is asked which branch is its own and where that stands,
 *   and the file is read at that commit, the branch fetched first
 *   where the clone lacks it; where origin can't be asked, nothing
 *   merges, since a gate skipped whenever it can't be read guards
 *   nothing. The name of a commit is no more than a name where the
 *   clone's objects are another's to write, since git hashes no
 *   object again as it reads one: so each object on the way from the
 *   commit to the file is read once, hashed here, and refused where
 *   its bytes aren't the ones its name is of (`trueObject`). Where it shows none, origin is asked nothing: a merge
 *   that pulled a large repository's history over a person's own line
 *   is what a gate's own reads were kept from (merge-gate.ts), and the
 *   sentence that says none ran names the commit last fetched, so a
 *   checkout behind the commit that names the gate shows as one.
 *
 * Where no gate ran and the host refuses the merge for a status it
 * wants, the refusal says which status, on which head, and why no
 * gate ran that might have earned it. A host says the same of a check
 * still running, so the refusal says that too, and names a command
 * only as what a program of the status's name would be asked.
 *
 * The gate's yes may already stand on the head at its host, where the
 * repository says which status its gate writes: tools/offer-yes-stands.ts
 * reads that
 * beside the gate, from the same commit of origin's own branch, which
 * a gate read here carries for it.
 */

import { createHash } from "node:crypto";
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
 * objects, at most one small file fetched where a clone keeps none,
 * and origin asked where its own branch stands.
 */
export const READ_MS = 30_000;

/**
 * How long the fetch of origin's own branch may take, where the clone
 * lacks the commit origin says it stands at: a fetch stopped part way
 * keeps nothing, so one held to a read's seconds would be refused at
 * every try on a slow line.
 */
const FETCH_MS = 120_000;

/**
 * Origin's own branch as a checkout holds it: as origin said it stands
 * where a gate was read there, as last fetched where none was found.
 */
export interface OriginsOwn {
	/** The checkout it was read in. */
	readonly cwd: string;
	/** The branch, as the checkout tracks it: `origin/main`. */
	readonly tracking: string;
	/** The commit it is read at, in full. */
	readonly at: string;
}

/** What a repository says of its gate, as its checkout reads. */
type RepoGate =
	/** It names none that can be read here, and why. */
	| { readonly kind: "none"; readonly why: string }
	/** Its gate, and the commit of origin's own branch that names it. */
	| ({ readonly kind: "gate"; readonly own: OriginsOwn } & Gate)
	/** It names one that can't be read as a gate, or couldn't be read. */
	| { readonly kind: "malformed"; readonly problem: string };

/** A file of the repository's, as a commit of origin's own branch holds it. */
export type Held =
	/** The commit holds no such path. */
	| { readonly kind: "absent" }
	/** The path is there and is no file. */
	| { readonly kind: "no-file" }
	| { readonly kind: "text"; readonly text: string }
	/** It couldn't be read: what was being read, and how that ended. */
	| { readonly kind: "unread"; readonly what: string; readonly how: string };

/** Whether a read ended by the runner's hand, not git's. */
export function stopped(ran: GateRun): boolean {
	return ran.killed || ran.aborted === true;
}

/** How a read that gave nothing to go on ended, for a refusal. */
export function ended(ran: GateRun): string {
	if (ran.killed) return `took more than ${READ_MS / 1000} seconds`;
	if (ran.aborted === true) return "was stopped with the call";
	const last = ran.stderr.trim().split("\n").at(-1);
	return `failed (exit ${ran.code})${last ? `: ${last}` : ""}`;
}

/**
 * The gate `repo` names for itself, read in the checkout at `cwd` from
 * the file as origin's own branch holds it. Whether one is there to
 * ask about is read from the clone's copy of that branch, or of
 * origin's `base` where the clone doesn't say which branch is origin's
 * own; one that is there is believed only as origin has it now.
 * A session whose commands run in `sandbox` reads none, and that is
 * said as the reason none ran. `queueLands` says whether a queue lands
 * the repo's changes, as its provider tells it, so the file may say
 * its base is queued.
 */
export async function repoGate(
	repo: string,
	base: string,
	{
		cwd,
		run,
		sandbox,
		queueLands = false,
	}: { cwd: string; run: RunGate; sandbox?: string; queueLands?: boolean },
): Promise<RepoGate> {
	const none = (why: string): RepoGate => ({ kind: "none", why });
	if (sandbox !== undefined) {
		return none(
			`this session's commands run in the ${sandbox} sandbox, where a command may have written what the repository's gate is read from, so it is neither read nor run outside it`,
		);
	}
	if (!(await isFolder(cwd))) return none(`${cwd} is no folder`);
	const unread = (what: string, ran: GateRun): RepoGate => ({
		kind: "malformed",
		problem: `Whether ${repo} names a merge gate couldn't be read in ${cwd}: ${what} ${ended(ran)}. Merge again once it can be.`,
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

	const own = await read(
		"git symbolic-ref --quiet --short refs/remotes/origin/HEAD",
	);
	if (stopped(own)) return unread("reading which branch is origin's own", own);
	const said = own.code === 0 ? own.stdout.trim() : "";
	if (said === "" && base === "") {
		return none(
			`the checkout at ${cwd} doesn't say which branch is origin's own, and the change names no base`,
		);
	}
	const tracking = said === "" ? `origin/${base}` : said;
	const tip = await read(
		`git rev-parse --verify --quiet ${quoted(`refs/remotes/${tracking}^{commit}`)}`,
	);
	if (stopped(tip)) return unread(`reading ${tracking}`, tip);
	const at = tip.stdout.trim();
	if (tip.code !== 0 || at === "") {
		return none(`the checkout at ${cwd} has no ${tracking}`);
	}
	const shown: OriginsOwn = { cwd, tracking, at };
	const held = await heldAt(shown, REPO_GATE_FILE, run);
	if (held.kind === "unread") {
		return {
			kind: "malformed",
			problem: `Whether ${repo} names a merge gate couldn't be read in ${cwd}: ${held.what} ${held.how}. Merge again once it can be.`,
		};
	}
	if (held.kind === "absent") {
		return none(
			`${tracking} in ${cwd}, last fetched at ${at.slice(0, 12)}, holds no ${REPO_GATE_FILE}`,
		);
	}
	return await asOriginHas(repo, shown, held, { run, queueLands });
}

/**
 * The gate `repo` names, where the clone's copy of origin's branch,
 * `shown`, holds a gate file, `held`: read again at the commit origin
 * now says its own branch stands at, where that is another, since the
 * clone's copy is what a fenced command may have written.
 */
async function asOriginHas(
	repo: string,
	shown: OriginsOwn,
	held: Exclude<Held, { kind: "absent" | "unread" }>,
	{ run, queueLands }: { run: RunGate; queueLands: boolean },
): Promise<RepoGate> {
	const { cwd } = shown;
	const unread = (what: string, how: string): RepoGate => ({
		kind: "malformed",
		problem: `Whether ${repo} names a merge gate couldn't be read in ${cwd}: ${what} ${how}. Merge again once it can be.`,
	});
	const read = (line: string) => run(line, cwd, READ_MS);

	const asked = await read("git ls-remote --symref origin HEAD");
	if (stopped(asked) || asked.code !== 0) {
		return unread("asking origin where its own branch stands", ended(asked));
	}
	// Only the lines that name HEAD itself: ls-remote matches a name as
	// a path's tail, so a branch called x/HEAD is listed beside it.
	const branch = /^ref: refs\/heads\/(\S+)\tHEAD$/m.exec(asked.stdout)?.[1];
	const at = /^([0-9a-f]{40}|[0-9a-f]{64})\tHEAD$/m.exec(asked.stdout)?.[1];
	if (branch === undefined || at === undefined) {
		return {
			kind: "none",
			why: `${shown.tracking} in ${cwd} holds a ${REPO_GATE_FILE}, which is believed only as origin's own branch holds it, and origin names no branch as its own`,
		};
	}
	const origins: OriginsOwn = { cwd, tracking: `origin/${branch}`, at };
	const has = `origin's ${branch}, which origin has at ${at.slice(0, 12)},`;

	let theirs: Held = held;
	if (at !== shown.at) {
		// Asked of what the clone holds alone: one that keeps only part
		// of its history would otherwise fetch the commit by itself.
		const there = await read(
			`git --no-lazy-fetch cat-file -e ${quoted(`${at}^{commit}`)}`,
		);
		if (stopped(there)) return unread(`looking for ${has}`, ended(there));
		if (there.code !== 0) {
			const fetched = await run(
				`git fetch --quiet origin ${quoted(`refs/heads/${branch}`)}`,
				cwd,
				FETCH_MS,
			);
			if (stopped(fetched) || fetched.code !== 0) {
				return unread(
					`fetching ${branch} from origin`,
					fetched.killed
						? `took more than ${FETCH_MS / 60_000} minutes, and a fetch stopped part way keeps nothing: fetch ${branch} in ${cwd} first`
						: ended(fetched),
				);
			}
		}
		theirs = await heldAt(origins, REPO_GATE_FILE, run);
	}
	if (theirs.kind === "unread") return unread(theirs.what, theirs.how);
	if (theirs.kind === "absent") {
		return {
			kind: "none",
			why: `${has} holds no ${REPO_GATE_FILE}, whatever ${shown.tracking} in ${cwd} holds`,
		};
	}

	const where = `${REPO_GATE_FILE} on ${origins.tracking}`;
	const mend = `It is read as origin has ${branch} now, at ${at.slice(0, 12)}: mend it on ${branch}, then merge again.`;
	if (theirs.kind === "no-file") {
		return {
			kind: "malformed",
			problem: `${where} is no file, so it names no gate. ${mend}`,
		};
	}
	let named: unknown;
	try {
		named = JSON.parse(theirs.text);
	} catch {
		return {
			kind: "malformed",
			problem: `${where} isn't JSON, so the gate it names can't be read. ${mend}`,
		};
	}
	const gate = gateNamed(named, repo, where, queueLands);
	if (gate.kind === "malformed") {
		return { kind: "malformed", problem: `${gate.problem} ${mend}` };
	}
	return gate.kind === "gate"
		? { ...gate, own: origins }
		: { kind: "none", why: `${where} names none` };
}

/** An object of the clone's whose bytes hash to the name asked, or why not. */
type TrueObject = { readonly bytes: Buffer } | { readonly how: string };

/**
 * The object `name`, a `type`, of the clone at `cwd`, read once and
 * held to its name. Git hashes no object again on an ordinary read,
 * and a clone's objects and refs are a fenced command's to write: a
 * pack, a loose file or a replacement could answer a true name with
 * other bytes. So the bytes are hashed here as git names an object,
 * and whoever asks reads on from those bytes alone, never from a
 * second read of the same name. Replacements are not followed.
 */
async function trueObject(
	type: "commit" | "tree" | "blob",
	name: string,
	cwd: string,
	run: RunGate,
): Promise<TrueObject> {
	const ran = await run(
		`set -o pipefail; git --no-replace-objects cat-file ${type} ${quoted(name)} | base64`,
		cwd,
		READ_MS,
	);
	if (stopped(ran) || ran.code !== 0) return { how: ended(ran) };
	const bytes = Buffer.from(ran.stdout, "base64");
	const hashed = createHash(name.length === 64 ? "sha256" : "sha1")
		.update(`${type} ${bytes.length}\0`)
		.update(bytes)
		.digest("hex");
	if (hashed === name) return { bytes };
	return {
		how: `gave bytes that hash to ${hashed.slice(0, 12)}, not to ${name.slice(0, 12)}, the name asked`,
	};
}

/**
 * The entry called `wanted` in a tree's bytes, as git writes one: its
 * mode, a space, its name, a zero byte, then its object's name as
 * `width` raw bytes.
 */
function entryOf(
	tree: Buffer,
	wanted: string,
	width: number,
): { mode: string; name: string } | undefined {
	let at = 0;
	while (at < tree.length) {
		const space = tree.indexOf(0x20, at);
		const end = space < 0 ? -1 : tree.indexOf(0, space);
		if (end < 0) return undefined;
		const next = end + 1 + width;
		if (tree.toString("utf8", space + 1, end) === wanted) {
			return {
				mode: tree.toString("latin1", at, space),
				name: tree.toString("hex", end + 1, next),
			};
		}
		at = next;
	}
	return undefined;
}

/**
 * The file at `path`, from the checkout's top, as the commit `own`
 * names holds it: read from git's objects, never the working tree,
 * each object on the way down held to its name (`trueObject`).
 */
export async function heldAt(
	own: OriginsOwn,
	path: string,
	run: RunGate,
): Promise<Held> {
	const where = `${path} on ${own.tracking}`;
	const unread = (how: string, what = `looking for ${where}`): Held => ({
		kind: "unread",
		what,
		how,
	});
	const commit = await trueObject("commit", own.at, own.cwd, run);
	if ("how" in commit) return unread(commit.how);
	let tree = /^tree ([0-9a-f]+)\n/.exec(commit.bytes.toString("latin1"))?.[1];
	if (tree === undefined) return unread("read a commit that names no tree");
	// From the top whatever folder of the checkout the merge runs in.
	const parts = path.split("/");
	for (const [depth, part] of parts.entries()) {
		const folder = await trueObject("tree", tree, own.cwd, run);
		if ("how" in folder) return unread(folder.how);
		const entry = entryOf(folder.bytes, part, own.at.length / 2);
		if (entry === undefined) return { kind: "absent" };
		if (depth < parts.length - 1) {
			if (entry.mode !== "40000") return { kind: "absent" };
			tree = entry.name;
			continue;
		}
		if (!entry.mode.startsWith("100")) return { kind: "no-file" };
		const file = await trueObject("blob", entry.name, own.cwd, run);
		if ("how" in file) return unread(file.how, `reading ${where}`);
		return { kind: "text", text: file.bytes.toString("utf8") };
	}
	return { kind: "absent" };
}

/** A host's refusal of a merge for a status the head lacks. */
const STATUS_WANTED = /Required status check "([^"]+)" is expected/;

/** A status named as a program and its verb, as `merge-net/ready` is. */
const PROGRAM_AND_VERB = /^([A-Za-z0-9._-]+)\/([A-Za-z0-9._-]+)$/;

/** What a merge its host refused for a wanted status is asked of. */
export interface Unearned {
	/** The change, as a refusal names it. */
	readonly label: string;
	/**
	 * The head the merge was held to, in full where it can be known:
	 * asked only once the refusal is one for a wanted status.
	 */
	readonly head: () => Promise<string | undefined>;
	readonly cwd: string;
	/** The gate that ran and passed, where one did. */
	readonly ran: Gate | undefined;
	/**
	 * Set where no gate ran because its yes was read as standing on
	 * the head at the host (tools/offer-yes-stands.ts).
	 */
	readonly stood?: boolean;
	/** Why none ran, where none did. */
	readonly why: string | undefined;
	readonly run: RunGate;
}

/**
 * Whether a program named `program` is a file on this machine's PATH,
 * as bash run in `cwd` finds it: no builtin, keyword or function, so a
 * status called `test/unit` names none.
 */
async function onPath(
	program: string,
	cwd: string,
	run: RunGate,
): Promise<boolean> {
	if (!(await isFolder(cwd))) return false;
	return run(`type -P -- ${quoted(program)} > /dev/null`, cwd, READ_MS).then(
		(ran) => ran.code === 0 && !stopped(ran),
		() => false,
	);
}

/**
 * What to say of a merge the host refused with `said`, where that
 * refusal is for a status the head lacks, or nothing where it isn't.
 * The host says the same of a check still running as of a status a
 * gate never wrote, so both are said, and the host's own words are
 * kept last.
 */
export async function unearnedStatus(
	said: string,
	merge: Unearned,
): Promise<string | undefined> {
	const status = STATUS_WANTED.exec(said)?.[1];
	if (status === undefined) return undefined;
	const full = await merge.head();
	const wants = `${merge.label} was not merged: its host wants the status "${status}" on ${full?.slice(0, 12) ?? "its head"}`;
	const host = `The host said: ${said.trim()}`;
	if (merge.stood === true) {
		return `${wants}, though a yes of its merge gate was read as standing there before the merge was asked, so the gate was not run here. Where a no has since been written over that yes, merge again and the gate runs here; where it is another check still running, wait for it. ${host}`;
	}
	if (merge.ran !== undefined) {
		return `${wants}, which its merge gate \`${merge.ran.command}\`, though it passed, did not leave there. Where it is a check still running, wait for it; where the gate is what writes it, running the gate by hand in ${merge.cwd} shows why it wasn't written. ${host}`;
	}
	const named = PROGRAM_AND_VERB.exec(status);
	const byName =
		named !== null &&
		full !== undefined &&
		(await onPath(named[1] ?? "", merge.cwd, merge.run))
			? ` A program of the status's name is on this machine: where \`${named[1]} ${named[2]} ${full}\`, run in a checkout of the repository at that head, is what writes it, run that, then merge again.`
			: "";
	return `${wants}, and no merge gate ran that might have earned it, since ${merge.why ?? "none is named"}.${byName} Where it is a check still running, wait for it; where a gate writes it, the repository names that gate in ${REPO_GATE_FILE} on its own branch, which a merge asked with \`repo\` naming a checkout of it then runs itself. ${host}`;
}
