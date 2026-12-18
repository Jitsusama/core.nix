/**
 * What the cases of a gate's yes read at its host share: an origin
 * whose main names a gate and says of its yes, a checkout cloned
 * from it, and a host whose one change stands at the origin's topic
 * and holds the statuses a case gives it.
 */

import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, vi } from "vitest";
import {
	type CommitStatus,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../lib/core/review/index.ts";
import { restoreSessionModes } from "../../../lib/guardian/policy.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
// For the time it gives a case that drives real git on a busy machine.
import "../../support/git-fixture.ts";
import {
	type MergeEndings,
	mergeAsked,
	mergingBackend,
	panelChange,
} from "./merging-backend.ts";

/** The repository the change is of, as its backend keys it. */
export const KEY = panelChange("").ref.repo.key;

/** The status the repository says its gate's yes is written as. */
export const STATUS = "gate-tool/ready";

/** Where a repository says that status, from its checkout's top. */
export const YES_FILE = ".pi/merge-gate-yes.json";

/** What the repository says of its gate's yes, unless a case says otherwise. */
export const YES = { status: STATUS, minutes: 2 };

/**
 * The folder of the case in hand, the bare origin in it and the
 * checkout cloned from that. Each is set anew before every case, so
 * a case reads them as they stand then.
 */
export let root: string;
export let origin: string;
export let checkout: string;

/** One file of a commit, as fast-import reads it. */
export function file(path: string, content: string): string {
	return `M 100644 inline ${path}\ndata ${Buffer.byteLength(content)}\n${content}\n`;
}

/** One commit on `branch`, from `from` where it has a parent, holding `files`. */
export function commit(
	branch: string,
	from: string | undefined,
	files: string,
): string {
	return [
		`commit refs/heads/${branch}`,
		"committer Test <test@example.com> 1700000000 +0000",
		`data ${branch.length}`,
		branch,
		...(from === undefined ? [] : [`from refs/heads/${from}`]),
		files,
	].join("\n");
}

/** Write `stream` into the bare repository at `origin`, signing nothing. */
export function imported(into: string, stream: string): void {
	execFileSync("git", ["--git-dir", into, "fast-import", "--quiet"], {
		input: stream,
	});
}

/** The commit `name` is at on origin, in full. */
export function at(name: string): string {
	return execFileSync(
		"git",
		["--git-dir", origin, "rev-parse", `refs/heads/${name}`],
		{ encoding: "utf8" },
	).trim();
}

/** The first twelve characters of where `name` is on origin. */
export const short = (name: string) => at(name).slice(0, 12);

/** Move origin's main to where `branch` is, as a merge landing does. */
export function mainMovesTo(branch: string): void {
	execFileSync("git", [
		"--git-dir",
		origin,
		"update-ref",
		"refs/heads/main",
		`refs/heads/${branch}`,
	]);
}

/**
 * What a gate runs to have `branch` land on origin's main while it
 * reads, as another merge does; the checkout fetches it, as a gate
 * that weighs the head against main does, unless `fetched` is false.
 */
export function landing(branch: string, fetched = true): string {
	const lands = `git --git-dir ${JSON.stringify(origin)} update-ref refs/heads/main refs/heads/${branch}`;
	return fetched
		? `${lands} && git -C ${JSON.stringify(checkout)} fetch -q origin main`
		: lands;
}

/** Each head the gate was run with, in order. */
export function gateRan(): string[] {
	return readFileSync(join(root, "ran"), "utf8").split("\n").filter(Boolean);
}

/**
 * A repository at origin whose main names a gate that keeps each head
 * it is run with and exits `exit`, and says of its yes what `yes`
 * holds (nothing where that is null); a `topic` that adds `moves`
 * to main, a `quiet` that adds another file to it, a `clash` that
 * adds topic.txt too and an `apart` that holds no commit of main's;
 * and a checkout cloned from it. The gate runs `during` as it reads.
 */
export function repository({
	yes = YES,
	exit = 0,
	during = "",
	moves = "topic.txt",
}: {
	yes?: unknown;
	exit?: number;
	during?: string;
	moves?: string;
} = {}): void {
	writeFileSync(
		join(root, "gate.sh"),
		`echo "$1" >> ${JSON.stringify(join(root, "ran"))}\n${during}\necho "the gate's own word" >&2\nexit ${exit}\n`,
	);
	const gate = { command: `sh ${join(root, "gate.sh")}`, minutes: 1 };
	execFileSync("git", [
		"init",
		"-q",
		"--bare",
		"--initial-branch=main",
		origin,
	]);
	imported(
		origin,
		[
			commit(
				"main",
				undefined,
				file(".pi/merge-gate.json", JSON.stringify(gate)) +
					(yes === null ? "" : file(YES_FILE, JSON.stringify(yes))) +
					file("shared.txt", "shared\n"),
			),
			commit("topic", "main", file(moves, "the change's\n")),
			commit("quiet", "main", file("other.txt", "another's\n")),
			commit("clash", "main", file("topic.txt", "another's\n")),
			commit("apart", undefined, file("other.txt", "from nowhere\n")),
			"",
		].join("\n"),
	);
	execFileSync("git", ["clone", "-q", origin, checkout]);
}

/** A yes on the topic as its gate writes one, said with main where `main` is. */
export function yesSaid(
	main = "main",
	part: Partial<CommitStatus> = {},
): CommitStatus {
	return {
		context: STATUS,
		state: "success",
		description: `ready said yes to ${at("topic").slice(0, 12)}, with main at ${at(main).slice(0, 12)}`,
		at: new Date(Date.now() - 20_000).toISOString(),
		...part,
	};
}

/**
 * A host of that repository whose change 438 stands at the topic, and that
 * holds `held` as the topic's statuses, newest first, and none on any
 * other commit; `asked` keeps each commit its statuses were asked for.
 * `held` left out, it is a host that reads no commit's statuses. Its
 * merges end as `endings` says, and `change` is the change it reads,
 * for a case to move.
 */
export function host(
	held?: CommitStatus[] | Error,
	endings: MergeEndings = "merged",
) {
	const asked: string[] = [];
	const change = { ...panelChange(at("topic")), base: "main" };
	const { provider, merges } = mergingBackend(
		change,
		endings,
		held === undefined
			? undefined
			: async (commit) => {
					asked.push(commit);
					if (held instanceof Error) throw held;
					return commit === at("topic") ? held : [];
				},
	);
	registerReviewProvider(provider);
	return { merges, asked, change };
}

/** Merge 438 from the checkout: what was said, and the details beside it. */
export const merged = () => mergeAsked(checkout);

/**
 * Give each case of the file a folder of its own for its origin and
 * its checkout, and take it away after, with the host, the machine's
 * config and the session's modes the case left.
 */
export function anOriginEachCase(): void {
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "gate-yes-"));
		// What the gate keeps each head it is run with in, empty until it runs.
		writeFileSync(join(root, "ran"), "");
		// The origin's folder ends as the repository is named, so the
		// checkout reads as one of it; git makes the folder above it.
		origin = join(root, ...KEY.slice(KEY.indexOf(":") + 1).split("/"));
		checkout = join(root, "checkout");
	});
	afterEach(() => {
		vi.unstubAllEnvs();
		clearReviewProviders();
		clearTargetBindings();
		rmSync(packageConfigPath(), { force: true });
		restoreSessionModes({});
		rmSync(root, { recursive: true, force: true });
	});
}
