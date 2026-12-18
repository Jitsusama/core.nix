/**
 * A parked session packed by a command in the agent fence, as its
 * node asks it: the node lays `pi-carry QUEST --to MACHINE --session
 * ID --parked` as a run in the fence its session runs in, where the
 * harness's own state can be read and not written, and neither can
 * the folder beside the scratches that carries stage in. The pack
 * reads the session's log, its marker, its cache carry and its will
 * there, and stages and writes only in its hypha's scratch.
 *
 * Most cases run the pack itself; the last runs the whole word
 * through pi-fence, as its node lays it.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { writeWarmingCarry } from "../../../../lib/internal/cache/warming-carry.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { sandboxFor } from "../../../../lib/internal/sandbox/sandbox.ts";
import {
	markParked,
	parkedPath,
} from "../../../../lib/internal/session/park-marker.ts";
import {
	leavingWith,
	linesOf,
	PI_CARRY,
} from "../../../scripts/support/carry-machines.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
	removeAll,
} from "./support/machines.ts";

const HARNESS = join(import.meta.dirname, "..", "..", "..", "..");
const PI_FENCE = join(HARNESS, "scripts", "pi-fence.ts");
const PACK = join(HARNESS, "lib", "internal", "carry", "pack-parked.ts");
const EXEC = join(HARNESS, "lib", "core", "exec", "index.ts");

const QUEST = "QEST-20261107-FENCED";
const SESSION = "01a19111-pi-parked";
const QUIET = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";
const REFRESHED = Date.parse("2026-12-18T14:50:00.000Z");

/**
 * A program that packs the parked session its command line describes
 * and prints what the pack said, one JSON line. It lies in the
 * scratch, which a fenced command reads where it can't read a test's
 * own folders.
 */
const PACKS = `
import { packParked } from ${JSON.stringify(PACK)};
import { spawnExec } from ${JSON.stringify(EXEC)};
const asked = JSON.parse(process.argv[2]);
const said = [];
const whole = await packParked({
	...asked,
	exec: spawnExec(),
	here: { ...asked.here, sessions: new Set(asked.here.sessions) },
	say: (line) => said.push(line),
	clock: Date,
	timed: () => undefined,
});
console.log(JSON.stringify({ whole, said }));
`;

/** Whether this machine lays the agent fence for a command. */
function fenceLaid(): boolean {
	if (process.platform !== "linux") return false;
	return sandboxFor({ PI_SANDBOX: "fence" }).kind === "fence";
}

/**
 * How long a child is given: the fence is laid and a program loaded
 * in a second or two, and a spawn that waits holds this file's only
 * thread, where no test's own timer can end it.
 */
const CHILD_WITHIN_MS = 30_000;

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A home of its own where the session rests parked with a cache
 * carry, holding each of `trees`, and what packs it: `fenced` through
 * pi-fence as a node's run is, or as the account itself.
 */
function parkedHome(trees: readonly string[] = []) {
	const home = folder(made, "fenced");
	const workspaces = join(
		home,
		".cache",
		"pi",
		"agentic-harness.pi",
		"quest-workspace",
	);
	const scratch = join(workspaces, QUEST);
	const into = join(scratch, "handover", "kestrel");
	const state = join(home, ".local", "state", "pi", "agentic-harness.pi");
	const sessions = join(home, ".pi", "agent", "sessions");
	mkdirSync(join(scratch, "tmp"), { recursive: true });
	mkdirSync(sessions, { recursive: true });
	const file = join(sessions, `2026-12-18_${SESSION}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id: SESSION })}\n`);
	const from = {
		warming: join(state, "compaction-workflow", "warming"),
		pending: join(state, "compaction-workflow", "warming-pending"),
		claims: join(state, "compaction-workflow", "warming-claims"),
		flow: join(state, "fallow"),
	};
	writeWarmingCarry(from.warming, {
		sessionId: SESSION,
		payload: { messages: ["the last request, as sent"] },
		headers: {},
		provider: "anthropic",
		modelId: "claude",
		at: REFRESHED - 60_000,
		refreshedAt: REFRESHED,
		warms: 1,
		drawsOn: null,
	});
	const lay = join(from.warming, `${SESSION}.json.gz`);
	utimesSync(lay, REFRESHED / 1000, REFRESHED / 1000);
	const asked = {
		into,
		home,
		session: SESSION,
		hypha: false,
		marker: {
			session: SESSION,
			sessionFile: file,
			cwd: scratch,
			addresses: ["FENCD1"],
			quest: QUEST,
			parkedAt: "2026-12-18T14:40:00.000Z",
			pid: 4242,
			wake: "",
		},
		from,
		fence: "fence",
		here: {
			quest: QUEST,
			resting: [{ id: SESSION, cwd: scratch, file }],
			hosted: [],
			sessions: [SESSION],
			held: trees.map((path) => ({ path, sessions: [SESSION] })),
			trees: [],
			above: [],
		},
	};
	const program = join(scratch, "packs.mjs");
	writeFileSync(program, PACKS);
	// As a node's run of the hypha has them: its own hypha named, a
	// temporary folder in that hypha's scratch, which is how the fence
	// tells whose scratch a command may write, and nothing of the
	// session this test runs in.
	const own = Object.entries(process.env).filter(
		([name]) => !name.startsWith("PI_") && !name.startsWith("XDG_"),
	);
	const env = {
		...Object.fromEntries(own),
		HOME: home,
		PI_QUEST: QUEST,
		TMPDIR: join(scratch, "tmp"),
		PI_QUEST_WORKSPACES: workspaces,
	};
	/** Runs node with `words`, in the fence or as the account itself. */
	const runs = (fenced: boolean, words: readonly string[]) => {
		const fence = [QUIET, PI_FENCE, "--kind", "fence", "--folder", scratch];
		const ran = spawnSync(
			"node",
			fenced ? [...fence, "--", "node", ...words] : words,
			{ env, encoding: "utf8", timeout: CHILD_WITHIN_MS },
		);
		const failed = ran.error ? `\n${ran.error.message}` : "";
		return {
			status: ran.status,
			out: ran.stdout ?? "",
			said: `${ran.stdout ?? ""}\n${ran.stderr ?? ""}${failed}`,
		};
	};
	const packs = (fenced: boolean) => {
		const ran = runs(fenced, [QUIET, program, JSON.stringify(asked)]);
		try {
			const line = ran.out.trim().split("\n").at(-1) ?? "";
			return JSON.parse(line) as { whole?: boolean; said?: unknown[] };
		} catch {
			// Not the pack's line, so said whole for the failure.
			return { said: [ran.said] };
		}
	};
	return { home, scratch, into, state, lay, runs, packs, workspaces };
}

/** What the scratch's temporary folder holds of a pack's staging. */
const stagedIn = (scratch: string): string[] => {
	const root = join(scratch, "tmp", ".carrying");
	return existsSync(root) ? readdirSync(root) : [];
};

describe.skipIf(!fenceLaid())(
	"a parked session packed in the agent fence",
	() => {
		it("runs where a command can read the harness's state and can't write it, and can write the hypha's scratch", {
			timeout: 60_000,
		}, () => {
			const { scratch, state, lay, runs } = parkedHome();
			const writes = (at: string) =>
				`require("node:fs").writeFileSync(${JSON.stringify(at)}, "x")`;
			const reads = (at: string) =>
				`require("node:fs").readFileSync(${JSON.stringify(at)})`;

			const inState = runs(true, ["-e", writes(join(state, "canary"))]);
			const ofState = runs(true, ["-e", reads(lay)]);
			const inScratch = runs(true, ["-e", writes(join(scratch, "canary"))]);

			expect(inState.status, inState.said).not.toBe(0);
			expect(inState.said).toMatch(/EROFS|EACCES|EPERM/);
			expect(existsSync(join(state, "canary")), "no canary in the state").toBe(
				false,
			);
			expect(ofState.status, ofState.said).toBe(0);
			expect(inScratch.status, inScratch.said).toBe(0);
			expect(readdirSync(scratch)).toContain("canary");
		});

		it("writes the session's done file, its log and its cache carry into the handover", {
			timeout: 60_000,
		}, () => {
			const { into, lay, packs } = parkedHome();

			const ran = packs(true);

			expect(ran.whole, JSON.stringify(ran.said)).toBe(true);
			const done = JSON.parse(
				readFileSync(doneFileOf(into, SESSION), "utf8"),
			) as {
				landsParked?: unknown;
				fence?: unknown;
				parked?: { warm?: string };
			};
			expect(done.landsParked, "the landing parks it").toBe(true);
			expect(done.fence, "in the fence its run lay in").toBe("fence");
			expect(
				readFileSync(join(into, done.parked?.warm ?? "")).equals(
					readFileSync(lay),
				),
				"its cache carry went as it lay",
			).toBe(true);
		});

		it("stages in its hypha's scratch, the folder beside the scratches being read-only there, and leaves nothing staged", {
			timeout: 60_000,
		}, () => {
			const { scratch, workspaces, runs, packs } = parkedHome();
			const beside = join(workspaces, ".carrying");
			const makes = `require("node:fs").mkdirSync(${JSON.stringify(join(beside, QUEST))})`;

			const made = runs(true, ["-e", makes]);
			const ran = packs(true);

			expect(made.status, made.said).not.toBe(0);
			expect(made.said, "the fence keeps that folder").toMatch(/EROFS/);
			expect(ran.whole, JSON.stringify(ran.said)).toBe(true);
			expect(
				existsSync(beside) ? readdirSync(beside) : [],
				"nothing was staged beside the scratches",
			).toEqual([]);
			expect(
				existsSync(join(scratch, "tmp", ".carrying")),
				"and the folder it staged in is gone",
			).toBe(false);
		});

		// Each fenced run counts its processes apart, so a pid says nothing
		// of another's: two packs into one handover must not undo each other.
		it("leaves what another pack into its handover staged lately, whose process it can't ask after", {
			timeout: 60_000,
		}, () => {
			const { scratch, into, packs } = parkedHome();
			const theirs = join(scratch, "tmp", ".carrying", "carrying-theirs");
			mkdirSync(join(theirs, ".before"), { recursive: true });
			writeFileSync(
				join(theirs, ".carry.json"),
				JSON.stringify({
					into,
					owner: "01a19111-another",
					machine: hostname(),
					pid: 8,
					pidSpace: "pid:[1]",
					placed: [],
				}),
			);

			const ran = packs(true);

			expect(ran.whole, JSON.stringify(ran.said)).toBe(true);
			expect(stagedIn(scratch), "the other pack's folder stands").toEqual([
				"carrying-theirs",
			]);
		});

		it("packs a tree the session holds, a commit no remote has and a file never committed with it", {
			timeout: 60_000,
		}, async () => {
			const app = await cloneAt(
				await bareOrigin(made),
				join(folder(made, "trees"), "app"),
			);
			await commit(app, "ahead.txt", "no remote has this\n");
			writeFileSync(join(app, "loose.txt"), "never committed\n");
			const { into, packs } = parkedHome([app]);

			const ran = packs(true);

			expect(ran.whole, JSON.stringify(ran.said)).toBe(true);
			const done = JSON.parse(
				readFileSync(doneFileOf(into, SESSION), "utf8"),
			) as { trees: { bundle?: string; patch?: string }[] };
			expect(done.trees.length, "its one tree went").toBe(1);
			expect(
				existsSync(join(into, done.trees[0]?.bundle ?? "none")),
				"with a bundle of the commit no remote has",
			).toBe(true);
			expect(
				existsSync(join(into, done.trees[0]?.patch ?? "none")),
				"and a patch of what was never committed",
			).toBe(true);
		});

		it("says the same done file in the fence and outside it", {
			timeout: 60_000,
		}, () => {
			const fenced = parkedHome();
			const outside = parkedHome();

			const within = fenced.packs(true);
			const itself = outside.packs(false);

			const said = (at: string) => {
				const done = JSON.parse(
					readFileSync(doneFileOf(at, SESSION), "utf8"),
				) as Record<string, unknown>;
				// When it was written and how long it took are each run's own.
				const { at: _at, timed: _timed, cwd: _cwd, ...rest } = done;
				return { ...rest, sessionFile: typeof done.sessionFile };
			};
			expect(within.whole, JSON.stringify(within.said)).toBe(true);
			expect(itself.whole, JSON.stringify(itself.said)).toBe(true);
			expect(said(fenced.into), "the fence changes nothing it says").toEqual(
				said(outside.into),
			);
		});

		it("packs through the whole word, laid as its node lays it, and ends well", {
			timeout: 60_000,
		}, async () => {
			const cache = folder(made, "cache");
			const one = await leavingWith(made, cache, QUEST, SESSION);
			const workspaces = join(
				cache,
				"pi",
				"agentic-harness.pi",
				"quest-workspace",
			);
			const scratch = join(workspaces, QUEST);
			mkdirSync(join(scratch, "tmp"), { recursive: true });
			const park = join(
				one.home,
				".local",
				"state",
				"pi",
				"agentic-harness.pi",
				"park-workflow",
			);
			markParked(
				{
					session: SESSION,
					sessionFile: join(
						one.home,
						".pi",
						"agent",
						"sessions",
						"--src-app--",
						`2026-11-07T20-00-00-000Z_${SESSION}.jsonl`,
					),
					cwd: join(one.home, "src", "app"),
					addresses: ["FENCD1"],
					quest: QUEST,
					parkedAt: "2026-12-18T14:40:00.000Z",
					pid: 2,
					wake: "",
				},
				park,
			);

			const ran = spawnSync(
				"node",
				[
					QUIET,
					PI_FENCE,
					"--kind",
					"fence",
					"--folder",
					scratch,
					"--",
					"node",
					QUIET,
					PI_CARRY,
					QUEST,
					"--to",
					"elsewhere-machine",
					"--session",
					SESSION,
					"--parked",
				],
				{
					env: {
						...one.env,
						PI_QUEST: QUEST,
						PI_SESSION_ID: SESSION,
						PI_SANDBOX: "fence",
						PI_QUEST_WORKSPACES: workspaces,
						TMPDIR: join(scratch, "tmp"),
					},
					encoding: "utf8",
					timeout: CHILD_WITHIN_MS,
				},
			);

			const said = `${ran.stdout}\n${ran.stderr}`;
			expect(ran.status, said).toBe(0);
			const handovers = join(scratch, "handover");
			const [machine] = readdirSync(handovers);
			const done = JSON.parse(
				readFileSync(
					doneFileOf(join(handovers, machine ?? ""), SESSION),
					"utf8",
				),
			) as { landsParked?: unknown; fence?: unknown; trees: unknown[] };
			expect(done.landsParked, "the landing parks it").toBe(true);
			expect(done.fence, "in the fence its run lay in").toBe("fence");
			expect(done.trees.length, "with the tree it holds").toBe(1);
			expect(
				linesOf(ran.stdout).filter(
					(line) => (line as { kind?: string }).kind === "failed",
				),
				"and it says nothing failed",
			).toEqual([]);
			expect(
				existsSync(parkedPath(SESSION, park)),
				"its park here stands, which the fence couldn't have taken",
			).toBe(true);
			expect(stagedIn(scratch), "and nothing is left staged").toEqual([]);
		});
	},
);
