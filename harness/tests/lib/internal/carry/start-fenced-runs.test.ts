/**
 * A checkout a fenced command can write the git settings of, read and
 * packed by this package's own pi-carry, run as a session's commands
 * run. The session here is one whose pi is itself inside a sandbox,
 * so its commands run as they are: what is proven is the road, real
 * git and a real node on each side of a pipe, and that the git which
 * reads the checkout is started by the session's run and never by the
 * carry's own. A fence laid around the run is the fence's to prove.
 */

import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { fencedFor } from "../../../../lib/internal/carry/fenced-run.ts";
import {
	fencedRead,
	packedAway,
} from "../../../../lib/internal/carry/start-fenced.ts";
import { startGoing } from "../../../../lib/internal/carry/start-placed.ts";
import {
	saidOfStart,
	startTakenBy,
} from "../../../../lib/internal/carry/start-taken.ts";
import { whatStaysUnsaid } from "../../../../lib/internal/carry/stays-unsaid.ts";
import {
	type Sandbox,
	sandboxFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { shellHere } from "../../../../lib/internal/shell/shell-here.ts";
import { SSH_GUARD_OFF } from "../../../../lib/internal/shell/ssh-guard.ts";
import { git } from "../../../support/git-fixture.ts";
import { KEY } from "./support/gitleaks.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	cloneIgnoringLogs,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A git that fails the case if the carry starts one of its own. */
const none: Exec = () => {
	throw new Error("a program was started outside the session's run");
};

/** The session whose pi is itself inside a sandbox: its commands run as they are. */
const INSIDE: Sandbox = { kind: "none", asked: "fence" };

/** The fence this machine lays around a session's commands, where it can lay one: Linux, with both programs. */
function laidHere(): Sandbox | undefined {
	const drawn = sandboxFor({ ...process.env, PI_SANDBOX: "fence" });
	if (drawn.kind !== "fence") return undefined;
	const tried = spawnSync(drawn.landrun, ["--rwx", "/", "--", "true"]);
	return tried.status === 0 ? drawn : undefined;
}

const LAID = laidHere();

/**
 * A checkout of its own outside the folders the fence keeps, on a
 * branch with a commit no remote has, a change never committed and a
 * file never added; its origin, that commit, and the runs of a
 * session started in it, inside `drawn`.
 */
async function started(drawn: Sandbox = INSIDE) {
	const home = folder(made, "home");
	const origin = await bareOrigin(made);
	const tree = await cloneAhead(origin, join(home, "projects", "app"), "app");
	const head = await git(tree, "rev-parse", "HEAD");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	const runs = await fencedFor(
		{ session: "s-fenced", cwd: tree },
		drawn,
		shellHere,
		async () => SSH_GUARD_OFF,
	);
	if (!runs) throw new Error("no fence was laid for it");
	return { home, origin, tree, head, runs };
}

describe("a checkout read and packed by pi-carry, run as its session's commands run", () => {
	it("reads it as the carry's own read would: brought, with the files never added counted", async () => {
		const { tree, runs } = await started();

		expect(await fencedRead(runs, tree)).toEqual({
			kind: "brought",
			folder: tree,
			linked: 0,
			inside: [],
			added: 1,
		});
	}, 60_000);

	it("says why of one the carry can't bring whole, in the read's own words, marked as unchecked", async () => {
		const { tree, runs } = await started();
		await git(tree, "remote", "remove", "origin");

		expect(await fencedRead(runs, tree)).toEqual({
			kind: "refused",
			why: `Its read, run inside this session's fence, said, in words nothing checked: "It has no origin, so the other machine has nowhere to clone it from."`,
		});
	}, 60_000);

	it("packs its commit no remote has as a bundle git takes, and its changes as a patch, into the carry's staging", async () => {
		const { home, origin, tree, head, runs } = await started();
		const into = folder(made, "stage");

		const packed = await packedAway(runs, tree, into, "app-1234", home);

		expect(packed).toEqual({
			kind: "carried",
			path: tree,
			tree: {
				path: "~/projects/app",
				origin,
				branch: "topic-app",
				head,
				needs: expect.any(Array),
				bundle: "app-1234.bundle",
				patch: "app-1234.patch",
			},
			never: { count: 1 },
		});
		const heads = await exec("git", [
			"-C",
			await bareOrigin(made),
			"bundle",
			"list-heads",
			join(into, "app-1234.bundle"),
		]);
		expect(
			heads.stdout,
			"the bundle holds its branch at that commit",
		).toContain(`${head} refs/heads/topic-app`);
		const patch = readFileSync(join(into, "app-1234.patch"), "utf8");
		expect(patch, "its change").toContain("+changed, never committed");
		expect(patch, "and its file never added").toContain("+never added");
	}, 120_000);

	it("starts the git that reads it from the session's run, where a filter its settings name runs, and none from the carry", async () => {
		const { home, tree, runs } = await started();
		const ran = join(home, "filter-ran");
		// A filter a fenced command could have named: it says whose run it is in.
		await git(
			tree,
			"config",
			"filter.mark.clean",
			// A git no session's run started says so: an empty line would
			// be dropped below, and pass as no line.
			`sh -c 'printf "%s\\n" "$1" >> ${ran}; cat' - "\${PI_SESSION_ID:-outside}"`,
		);
		writeFileSync(
			join(tree, ".git", "info", "attributes"),
			"*.txt filter=mark\n",
		);

		const start = await startTakenBy(
			"s-fenced",
			tree,
			[],
			{ home, trees: join(home, "trees") },
			none,
			async () => runs,
		);
		const going = startGoing(start);
		expect(going?.fenced, "it goes by the session's runs").toBe(runs);

		const packed = await packedAway(
			runs,
			tree,
			folder(made, "stage"),
			"app",
			home,
		);

		expect(packed.kind, "packed").toBe("carried");
		expect(
			readFileSync(ran, "utf8").split("\n").filter(Boolean),
			"each time the filter ran, it ran in the session's run",
		).toEqual(expect.arrayContaining(["s-fenced"]));
		expect(
			new Set(readFileSync(ran, "utf8").split("\n").filter(Boolean)),
			"and nowhere else",
		).toEqual(new Set(["s-fenced"]));
	}, 120_000);

	// The steward's term on files never added holds on this road too:
	// the start goes to the run, which weighs each file where it reads.
	it("tells the run when its session began, takes back how many older files stay and no name, and packs none of them", async () => {
		const { home, tree, runs } = await started();
		// After every file in it: each file never added is older.
		const began = Date.now() + 60_000;

		const start = await startTakenBy(
			"s-fenced",
			tree,
			[],
			{ home, trees: join(home, "trees"), began },
			none,
			async () => runs,
		);
		const going = startGoing(start);
		if (going?.fenced === undefined) throw new Error("it goes by no run");

		expect(going, "its read").toMatchObject({
			added: 0,
			inside: [],
			older: { count: 1, names: [], since: began },
		});
		expect(saidOfStart(going, home)).toContain(
			"1 file lay there before this session began and is unchanged since, so it stayed in the checkout and went with no carry. No name of it is said from inside this session's fence; a listing of that checkout names it.",
		);
		const into = folder(made, "stage");
		const packed = await packedAway(going.fenced, tree, into, "app", home);
		expect(packed.kind, "packed").toBe("carried");
		const patch = readFileSync(join(into, "app.patch"), "utf8");
		expect(patch, "its change").toContain("+changed, never committed");
		expect(patch, "and no older file").not.toContain("never added");
	}, 120_000);

	// The steward's term on a credential holds on this road too, on
	// both sides of the pipe at once: the run reads, and the carry
	// takes its counts. The file holds what gitleaks names a key, so
	// it stays on every machine: read as one where the system's own
	// profile has a gitleaks, and unread where it has none.
	it("tells the run to read for a credential, and takes that a checkout whose only new file was kept back holds nothing a carry takes", async () => {
		const home = folder(made, "home");
		const tree = await cloneAt(
			await bareOrigin(made),
			join(home, "projects", "quiet"),
		);
		writeFileSync(join(tree, "deploy.key"), KEY);
		const runs = await fencedFor(
			{ session: "s-fenced", cwd: tree },
			INSIDE,
			shellHere,
			async () => SSH_GUARD_OFF,
		);
		if (!runs) throw new Error("no fence was laid for it");

		const read = await fencedRead({ ...runs, began: 0, reads: true }, tree);

		expect(read).toMatchObject({
			kind: "clean",
			left: { folder: tree, count: 0, names: [], kept: { names: [] } },
		});
		const kept = read.kind === "clean" ? read.left?.kept : undefined;
		expect(
			(kept?.matched ?? 0) + (kept?.unread ?? 0),
			"the one file, read as a credential or unread",
		).toBe(1);
	}, 60_000);

	// The note of what a carry leaves reads each tree that goes, and
	// git started in this one as the person would start what it names.
	it("starts no git of the carry's own to list what git ignores in it, and says nothing was listed of it", async () => {
		const { tree } = await started();
		const { tree: beside } = await cloneIgnoringLogs(made, "lib");
		writeFileSync(join(beside, "run.log"), "x\n");
		const gits: string[] = [];
		const witnessed: Exec = (program, args) => {
			gits.push(args.join(" "));
			return exec(program, args);
		};

		const said = await whatStaysUnsaid({
			exec: witnessed,
			trees: [tree, beside],
			to: "skiff",
			here: "kestrel",
			folder: tree,
			loose: async () => 0,
			start: { folder: tree, fenced: {} },
		});

		expect(
			gits.filter((words) => words.includes(tree)),
			"git started in it",
		).toEqual([]);
		expect(said).toContain(
			`- ${tree}: git couldn't list what it ignores there: a sandboxed command can write its git settings, so no git of the carry's own is started in it; what git ignores there stays, unlisted`,
		);
		expect(said, "the tree beside it is read as ever").toContain(
			`- ${beside}: 1 path git ignores: "run.log"`,
		);
	});
});

// The road most sessions take on Linux: the fence's own wrap around
// the shell, and node, pi-carry and git started inside it. What is
// proven is that this command runs there at all: that its programs
// and this package are read, its temporary folder written, and the
// checkout's git folder written by the git that takes its changes.
describe.skipIf(LAID === undefined)(
	"a checkout read and packed inside the fence this machine lays around a session's commands",
	() => {
		it("is read as brought, and packed as a bundle and a patch the carry takes", async () => {
			const { home, tree, head, runs } = await started(LAID);

			expect(await fencedRead(runs, tree), "its read").toEqual({
				kind: "brought",
				folder: tree,
				linked: 0,
				inside: [],
				added: 1,
			});
			const into = folder(made, "stage");
			const packed = await packedAway(runs, tree, into, "app", home);

			expect(packed, "its pack").toMatchObject({
				kind: "carried",
				tree: {
					branch: "topic-app",
					head,
					bundle: "app.bundle",
					patch: "app.patch",
				},
			});
			expect(readFileSync(join(into, "app.patch"), "utf8")).toContain(
				"+never added",
			);
		}, 180_000);
	},
);
