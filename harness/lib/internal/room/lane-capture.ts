/**
 * The capture of what is only in a lane's folder, written before the
 * folder is taken (`lane-goes.ts`) and read back before it counts.
 *
 * A lane holds three kinds of thing. Files a session wrote beside its
 * repositories are nowhere else, so each outside the folder's `.tmp`
 * is copied as it lies, a link as a link. A repository is mostly
 * somewhere else already: what only the folder has of it is its
 * uncommitted changes, kept as a patch against its head, files never
 * added included (`../carry/changes.ts`), and the commits no remote's
 * branch it views holds, of every local branch, its head and its
 * stash, kept as a bundle. Repositories are looked for six levels
 * down, in `.tmp` too, and one inside another is kept apart and left
 * out of the outer one's patch. The rest is a build's to make again:
 * what lies in `.tmp` outside a repository, and what git ignores.
 *
 * It is written into a folder nothing lies in yet, with a note,
 * {@link CAPTURE_NOTE}, of what it holds and how it comes back. Then
 * it is read back: each copy against its file, each bundle by git,
 * the note against what was meant. Anything short of whole fails the
 * capture, which then leaves nothing behind and says why: more files
 * or more of them than a capture keeps, a repository deeper than six
 * levels outside `.tmp` (its files would go in as loose ones), one
 * with no commit or whose settings keep git from being run in it on
 * a room (`../carry/room-git.ts`), more commits than a bundle takes,
 * as a repository that views no remote holds its whole history. A
 * refusal for holding more than a capture keeps, or a repository
 * deeper than it looks, says so apart (`over`): the folder would be
 * refused the same however often it was asked, so whoever asked may
 * do other than ask again (`lane-aside.ts`).
 *
 * Known wrong: a file written into the folder after it was copied,
 * or a commit made after its repository was bundled, is not kept;
 * whoever takes the folder asks who stands in it before and after.
 * A repository deeper than six levels inside `.tmp` or inside another
 * goes unseen, and so does an empty folder.
 */

import { createHash } from "node:crypto";
import {
	copyFileSync,
	type Dirent,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	rmdirSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import type { Exec, ExecResult } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { patchChanges } from "../carry/changes.ts";
import { messageOf } from "../carry/message.ts";
import { whyNotRun } from "../carry/room-git.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { WRITING } from "../write-whole.ts";
import { liesAt } from "./lane.ts";

/** The note a capture keeps of what it holds, beside it. */
export const CAPTURE_NOTE = "capture.json";

/** The folder of a lane whose files, outside a repository, a build makes again. */
const TEMP = ".tmp";

/** The folder a capture keeps a lane's loose files under. */
const FILES = "files";

/** How many levels down a repository is looked for. */
const LEVELS = 6;

/** How much a capture keeps, past which it fails and the folder stays. */
export interface LaneBounds {
	/** The most files outside `.tmp` and outside any repository. */
	readonly files: number;
	/** The most bytes those files hold between them. */
	readonly bytes: number;
	/** The most repositories. */
	readonly clones: number;
	/** The most commits no remote holds, of one repository. */
	readonly commits: number;
	/** The most bytes of one repository's patch, and of its bundle. */
	readonly kept: number;
	/** The most folders looked through. */
	readonly folders: number;
	/** The most bytes a hypha's record keeps of one lane, all told. */
	readonly record: number;
}

/**
 * What a capture keeps unless told: a session's notes and unpushed
 * work, never a build. It is kept in a hypha's record, which is no
 * store, so the bounds are a record's.
 */
export const LANE_BOUNDS: LaneBounds = {
	files: 400,
	bytes: 8 * 1024 * 1024,
	clones: 40,
	commits: 2000,
	kept: 8 * 1024 * 1024,
	folders: 100_000,
	record: 16 * 1024 * 1024,
};

/** A repository of a lane, as its capture names it. */
export interface KeptClone {
	/** Where it lay, within the lane; `.` for the lane itself. */
	readonly path: string;
	/** The commit it stood at. */
	readonly head: string;
	/** The branch it was on; absent where it was on none. */
	readonly branch?: string;
	/** Where its origin is; absent where it had none. */
	readonly origin?: string;
	/** How many commits no remote's branch it viewed held, all in the bundle. */
	readonly commits: number;
	/** Its uncommitted changes, beside the note; absent where it was clean. */
	readonly patch?: string;
	/** The bundle of those commits, beside the note; absent where there were none. */
	readonly bundle?: string;
}

/** What a capture holds, as its note says it. */
export interface LaneCapture {
	/** The folder captured, on the machine it lay on. */
	readonly folder: string;
	/** The session it was made for. */
	readonly session: string;
	/** When it was captured. */
	readonly at: string;
	/** Each file kept under `files/`, by its path within the lane. */
	readonly files: readonly string[];
	/** Each repository found. */
	readonly clones: readonly KeptClone[];
	/** What was neither a file, a link nor a folder, and so was passed over. */
	readonly passed: readonly string[];
	/** How it comes back, step by step. */
	readonly back: readonly string[];
}

/** What capturing a lane did, or why nothing is kept of it. */
export type Captured =
	| { readonly ok: true; readonly capture: LaneCapture }
	| {
			readonly ok: false;
			readonly why: string;
			/** That the folder holds more than a capture keeps, however often it is asked. */
			readonly over?: true;
	  };

/** What a capture is asked. */
export interface Capturing {
	/** Runs git, on a room with each repository's own settings put aside. */
	readonly exec: Exec;
	readonly folder: string;
	/** The folder to write it into, which nothing may lie at yet. */
	readonly into: string;
	readonly session: string;
	readonly at: Date;
	readonly bounds?: Partial<LaneBounds> | undefined;
}

/** How a capture comes back, as its note says it. */
const BACK = [
	"Copy what lies under files/ into a folder: the files that lay outside .tmp and outside any repository, each at its path.",
	"For each of clones, clone its origin at its path, or make a repository there where it names no origin. Where it names a bundle, `git fetch <bundle> 'refs/heads/*:refs/remotes/lane/*'` brings each branch it had as lane/<branch>. Then `git checkout --detach <head>`, or its branch from lane/<branch>, and where it names a patch, `git apply --index <patch>`.",
	"Not kept: what lay in .tmp outside a repository, the files git ignores, empty folders and what passed names.",
];

/** Why something failed, and whether for holding more than a capture keeps. */
interface Failed {
	readonly why: string;
	readonly over?: true;
}

/** What a look through a lane found. */
interface Found {
	readonly files: string[];
	readonly clones: string[];
	readonly passed: string[];
}

/** `count` of a thing, said with its noun. */
const some = (count: number, one: string, many: string): string =>
	`${count} ${count === 1 ? one : many}`;

/**
 * What lies in the lane at `folder`: its loose files, its repositories
 * and what is neither, each by its path within it; or why it couldn't
 * be looked through whole.
 */
function look(folder: string, bounds: LaneBounds): Found | Failed {
	const found: Found = { files: [], clones: [], passed: [] };
	// Each folder still to look in: how deep, and whether a build's or
	// a repository's, where only a repository is looked for.
	const ahead = [{ rel: "", level: 0, temp: false, cloned: false }];
	let looked = 0;
	for (let at = ahead.pop(); at !== undefined; at = ahead.pop()) {
		looked += 1;
		if (looked > bounds.folders) {
			return {
				why: `more than ${bounds.folders} folders lie in it, which is as many as a capture looks through`,
				over: true,
			};
		}
		let entries: Dirent[];
		try {
			entries = readdirSync(join(folder, at.rel), { withFileTypes: true });
		} catch (error) {
			return {
				why: `its folder ${at.rel || "."} couldn't be listed (${oneLine(messageOf(error))})`,
			};
		}
		const clone = entries.some((entry) => entry.name === ".git");
		if (clone && at.level > LEVELS) {
			return {
				why: `a repository lies at ${at.rel}, deeper than the six levels a capture looks to, so its files would be kept as loose ones`,
				over: true,
			};
		}
		if (clone) found.clones.push(at.rel || ".");
		const within = at.temp || at.cloned || clone;
		for (const entry of entries) {
			if (entry.name === ".git") continue;
			const rel = at.rel === "" ? entry.name : `${at.rel}/${entry.name}`;
			if (entry.isDirectory()) {
				const temp = at.temp || (at.level === 0 && entry.name === TEMP);
				if ((temp || within) && at.level >= LEVELS) continue;
				ahead.push({
					rel,
					level: at.level + 1,
					temp,
					cloned: at.cloned || clone,
				});
			} else if (within) {
			} else if (entry.isFile() || entry.isSymbolicLink()) {
				found.files.push(rel);
			} else {
				found.passed.push(rel);
			}
		}
		if (found.files.length > bounds.files) {
			return {
				why: `more than ${some(bounds.files, "file lies", "files lie")} in it outside .tmp and outside any repository, which is as many as a capture keeps`,
				over: true,
			};
		}
		if (found.clones.length > bounds.clones) {
			return {
				why: `more than ${some(bounds.clones, "repository lies", "repositories lie")} in it, which is as many as a capture keeps of`,
				over: true,
			};
		}
	}
	found.files.sort();
	found.clones.sort();
	found.passed.sort();
	return found;
}

/** Copies the lane's loose `files` under `into`; answers why it couldn't, or nothing. */
function copyFiles(
	folder: string,
	files: readonly string[],
	into: string,
	bounds: LaneBounds,
): Failed | undefined {
	let bytes = 0;
	for (const rel of files) {
		const from = join(folder, rel);
		const to = join(into, FILES, rel);
		const at = lstatSync(from);
		mkdirSync(dirname(to), { recursive: true });
		if (at.isSymbolicLink()) {
			symlinkSync(readlinkSync(from), to);
			continue;
		}
		if (!at.isFile()) {
			return { why: `${rel} was no file any more as it was copied` };
		}
		bytes += at.size;
		if (bytes > bounds.bytes) {
			return {
				why: `the files in it outside .tmp and outside any repository hold more than ${bounds.bytes} bytes, which is as much as a capture keeps`,
				over: true,
			};
		}
		copyFileSync(from, to);
	}
	return undefined;
}

/** What a file's bytes hash to. */
const hashOf = (path: string): string =>
	createHash("sha256").update(readFileSync(path)).digest("hex");

/** Why a copy under `into` is not its file in the lane, or nothing where each is. */
function copiesUnlike(
	folder: string,
	files: readonly string[],
	into: string,
): string | undefined {
	for (const rel of files) {
		const from = join(folder, rel);
		const to = join(into, FILES, rel);
		const same = lstatSync(from).isSymbolicLink()
			? lstatSync(to).isSymbolicLink() &&
				readlinkSync(to) === readlinkSync(from)
			: lstatSync(to).isFile() && hashOf(to) === hashOf(from);
		if (!same) return `the copy of ${rel} is not the file as it lies there`;
	}
	return undefined;
}

/** What git said of a run that failed, on one line. */
export function gitSaid(ran: ExecResult): string {
	return (
		oneLine(whyNotRun(ran) ?? ran.stderr).replace(/\.+$/, "") ||
		`git exited ${ran.code}`
	);
}

/**
 * Keeps the repository at `rel` of the lane under `into` as `name`:
 * its changes as a patch, leaving out each repository `inner` names
 * within it, and its commits no remote holds as a bundle; or why it
 * couldn't be kept whole.
 */
async function keepClone(
	asked: Pick<Capturing, "exec" | "folder" | "into">,
	rel: string,
	name: string,
	inner: readonly string[],
	bounds: LaneBounds,
): Promise<KeptClone | Failed> {
	const { exec, into } = asked;
	const at = rel === "." ? asked.folder : join(asked.folder, rel);
	const git = (...args: string[]) => exec("git", ["-C", at, ...args]);
	const failed = (what: string, ran: ExecResult): Failed => ({
		why: `the repository at ${rel} ${what} (${gitSaid(ran)})`,
	});
	const head = await git("rev-parse", "--verify", "HEAD");
	if (head.code !== 0) {
		return failed(
			"names no commit as its head, so its changes can't be told",
			head,
		);
	}
	const branch = await git("symbolic-ref", "--short", "-q", "HEAD");
	const origin = await git("config", "--get", "remote.origin.url");
	const patched = await patchChanges(exec, at, into, name, inner);
	if (patched.kind === "refused") {
		return {
			why: `the repository at ${rel} wouldn't give its uncommitted changes (${oneLine(patched.reason)})`,
		};
	}
	const patch = patched.kind === "patched" ? patched.patch : undefined;
	if (patch !== undefined && statSync(join(into, patch)).size > bounds.kept) {
		return {
			why: `the uncommitted changes of the repository at ${rel} are more than ${bounds.kept} bytes, which is as much as a capture keeps of one`,
			over: true,
		};
	}
	const stash = await git("rev-parse", "-q", "--verify", "refs/stash");
	const unheld = [
		"--branches",
		"--tags",
		"HEAD",
		...(stash.code === 0 ? ["refs/stash"] : []),
		"--not",
		"--remotes",
	];
	const counted = await git("rev-list", "--count", ...unheld);
	if (counted.code !== 0 || !/^\d+$/.test(counted.stdout.trim())) {
		return failed("couldn't have its commits no remote holds counted", counted);
	}
	const commits = Number(counted.stdout);
	if (commits > bounds.commits) {
		return {
			why: `the repository at ${rel} holds ${some(commits, "commit", "commits")} no remote's branch it views holds, more than the ${bounds.commits} a capture bundles`,
			over: true,
		};
	}
	const bundle = commits > 0 ? `${name}.bundle` : undefined;
	if (bundle !== undefined) {
		const file = join(into, bundle);
		const made = await git("bundle", "create", file, ...unheld);
		if (made.code !== 0) return failed("couldn't be bundled", made);
		if (statSync(file).size > bounds.kept) {
			return {
				why: `the bundle of the repository at ${rel} is more than ${bounds.kept} bytes, which is as much as a capture keeps of one`,
				over: true,
			};
		}
		const read = await git("bundle", "verify", file);
		if (read.code !== 0) {
			return failed("was bundled, but the bundle didn't read back", read);
		}
	}
	return {
		path: rel,
		head: head.stdout.trim(),
		...(branch.code === 0 ? { branch: branch.stdout.trim() } : {}),
		...(origin.code === 0 ? { origin: origin.stdout.trim() } : {}),
		commits,
		...(patch === undefined ? {} : { patch }),
		...(bundle === undefined ? {} : { bundle }),
	};
}

/** The repositories among `clones` that lie within the one at `rel`, each from its top. */
export function innerOf(rel: string, clones: readonly string[]): string[] {
	if (rel === ".") return clones.filter((one) => one !== ".");
	return clones
		.filter((one) => one.startsWith(`${rel}/`))
		.map((one) => one.slice(rel.length + 1));
}

/** Writes the capture into the folder made for it; answers it, or why it isn't whole. */
async function written(
	asked: Capturing,
	bounds: LaneBounds,
): Promise<LaneCapture | Failed> {
	const { folder, into } = asked;
	const found = look(folder, bounds);
	if ("why" in found) return found;
	const uncopied = copyFiles(folder, found.files, into, bounds);
	if (uncopied !== undefined) return uncopied;
	const clones: KeptClone[] = [];
	for (const [at, rel] of found.clones.entries()) {
		const inner = innerOf(rel, found.clones);
		const kept = await keepClone(asked, rel, `clone-${at + 1}`, inner, bounds);
		if ("why" in kept) return kept;
		clones.push(kept);
	}
	try {
		// The folder a patch is written through, empty once each is in place.
		rmdirSync(join(into, WRITING));
	} catch {
		// None was made, as with no repository: nothing to tidy.
	}
	const capture: LaneCapture = {
		folder,
		session: asked.session,
		at: asked.at.toISOString(),
		files: found.files,
		clones,
		passed: found.passed,
		back: BACK,
	};
	const note = `${JSON.stringify(capture, null, 2)}\n`;
	writeFileSync(join(into, CAPTURE_NOTE), note);
	const unlike =
		copiesUnlike(folder, found.files, into) ??
		(readFileSync(join(into, CAPTURE_NOTE), "utf8") === note
			? undefined
			: "its note is not what was written");
	return unlike === undefined
		? capture
		: { why: `what was written didn't read back: ${unlike}` };
}

/**
 * Captures what is only in the lane at `asked.folder` into
 * `asked.into`, read back before it answers. Where it can't be made
 * whole it leaves nothing there and says why.
 */
export async function captureLane(asked: Capturing): Promise<Captured> {
	const { into } = asked;
	if (liesAt(into)) {
		return { ok: false, why: `something lies already at ${into}` };
	}
	const bounds = { ...LANE_BOUNDS, ...asked.bounds };
	let kept: LaneCapture | Failed;
	try {
		mkdirSync(into, { recursive: true });
		kept = await written(asked, bounds);
	} catch (error) {
		kept = { why: `it couldn't be written (${oneLine(messageOf(error))})` };
	}
	if (!("why" in kept)) return { ok: true, capture: kept };
	const left = tidyTree(into);
	return {
		ok: false,
		why:
			left === undefined
				? kept.why
				: `${kept.why}; and what was written of it at ${into} couldn't be removed (${oneLine(left)})`,
		...(kept.over === true ? { over: true as const } : {}),
	};
}
