/**
 * A scratch's parts laid by a command in the agent fence, as a node
 * asks it: the node lays `pi-carry lays` as a run in the fence its
 * session runs in, where the harness's own state can't be written.
 * The laying writes down how far it came before it takes a part
 * away, so where that can't be written it stops after the first
 * part, and a resting session's parts stay unlaid.
 *
 * The cases run the laying of parts a late lay comes to, not the
 * whole of `pi-carry lays`: what else that command writes is its
 * own tests' to hold.
 */

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { sandboxFor } from "../../../../lib/internal/sandbox/sandbox.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry } from "./support/scratch-archive.ts";

const HARNESS = join(import.meta.dirname, "..", "..", "..", "..");
const PI_FENCE = join(HARNESS, "scripts", "pi-fence.ts");
const LATE_PARTS = join(
	HARNESS,
	"lib",
	"internal",
	"carry",
	"scratch-late-parts.ts",
);

const QUEST = "QEST-20261107-FENCED";
const SESSION = "01a19111-pi-fenced";
const QUIET = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/** What the three parts hold, a file each. */
const HELD: readonly (readonly RawEntry[])[] = [
	[{ path: "labs/out.txt", holds: "ran\n" }],
	[{ path: "notes.md", holds: "read it\n" }],
	[{ path: "runs/last.log", holds: "ended\n" }],
];

/**
 * A program that lays the parts named on its command line into the
 * scratch it runs in and prints what the laying said, one JSON line.
 * It lies in the scratch, which a fenced command reads where it
 * can't read a test's own folders.
 */
const LAYS = `
import { partsLaidLate } from ${JSON.stringify(LATE_PARTS)};
const [scratch, session, parts] = process.argv.slice(2);
const landing = { machine: "kestrel", scratch, session, carry: "carry-1", now: Date.now() };
console.log(JSON.stringify(partsLaidLate(JSON.parse(parts), landing)));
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
 * A home of its own holding a hypha's scratch, the three parts
 * landed in it as a node brings them, and what lays them: `fenced`
 * through pi-fence as a node's run is, or as the account itself.
 */
function landed() {
	const home = folder(made, "fenced");
	const scratch = join(
		home,
		".cache",
		"pi",
		"agentic-harness.pi",
		"quest-workspace",
		QUEST,
	);
	const into = join(scratch, "bulk", "kestrel");
	mkdirSync(into, { recursive: true });
	mkdirSync(join(home, ".local", "state", "pi", "agentic-harness.pi"), {
		recursive: true,
	});
	const parts = HELD.map((entries, at) => {
		const file = `${SESSION}.scratch.${at + 1}.tar`;
		const held = readFileSync(archiveOf(join(into, file), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
	const program = join(scratch, "lays.mjs");
	writeFileSync(program, LAYS);
	// As a node's run of the hypha has them: its own hypha named, a
	// temporary folder in that hypha's scratch, which is how the fence
	// tells whose scratch a command may write, and nothing of the
	// session this test runs in.
	mkdirSync(join(scratch, "tmp"));
	const own = Object.entries(process.env).filter(
		([name]) => !name.startsWith("PI_") && !name.startsWith("XDG_"),
	);
	const env = {
		...Object.fromEntries(own),
		HOME: home,
		PI_QUEST: QUEST,
		TMPDIR: join(scratch, "tmp"),
		PI_QUEST_WORKSPACES: join(scratch, ".."),
	};
	/** Runs node with `asked`, in the fence or as the account itself. */
	const runs = (fenced: boolean, asked: readonly string[]) => {
		const fence = [QUIET, PI_FENCE, "--kind", "fence", "--folder", scratch];
		const words = fenced ? [...fence, "--", "node", ...asked] : asked;
		const ran = spawnSync("node", words, {
			env,
			encoding: "utf8",
			timeout: CHILD_WITHIN_MS,
		});
		const failed = ran.error ? `\n${ran.error.message}` : "";
		return {
			status: ran.status,
			out: ran.stdout ?? "",
			said: `${ran.stdout ?? ""}\n${ran.stderr ?? ""}${failed}`,
		};
	};
	const lays = (fenced: boolean) => {
		const asked = [QUIET, program, scratch, SESSION, JSON.stringify(parts)];
		const ran = runs(fenced, asked);
		try {
			const line = ran.out.trim().split("\n").at(-1) ?? "";
			return JSON.parse(line) as Record<string, unknown>;
		} catch {
			// Not the laying's line, so said whole for the failure.
			return { unread: ran.said };
		}
	};
	return { home, scratch, into, lays, runs };
}

describe.skipIf(!fenceLaid())(
	"a scratch's parts laid in the agent fence",
	() => {
		it("runs where a command can't write the harness's state, and can write the hypha's scratch", {
			timeout: 60_000,
		}, () => {
			const { home, scratch, runs } = landed();
			const state = join(home, ".local", "state", "pi", "agentic-harness.pi");
			const writes = (at: string) =>
				`require("node:fs").writeFileSync(${JSON.stringify(at)}, "x")`;

			const inState = runs(true, ["-e", writes(join(state, "canary"))]);
			const inScratch = runs(true, ["-e", writes(join(scratch, "canary"))]);

			expect(inState.status, inState.said).not.toBe(0);
			expect(inState.said).toMatch(/EROFS|EACCES|EPERM/);
			expect(readdirSync(state)).not.toContain("canary");
			expect(inScratch.status, inScratch.said).toBe(0);
			expect(readdirSync(scratch)).toContain("canary");
		});

		it("lays every part and takes each away, where the harness's state can't be written", {
			timeout: 60_000,
		}, () => {
			const { scratch, into, lays } = landed();

			const said = lays(true);

			expect(said).toMatchObject({ laid: true, files: 3, stayed: [] });
			expect(readdirSync(into), "no part stays").toEqual([]);
			expect(readFileSync(join(scratch, "runs", "last.log"), "utf8")).toBe(
				"ended\n",
			);
		});

		it("is told whole again by a laying in the fence and by one outside it", {
			timeout: 60_000,
		}, () => {
			const { lays } = landed();
			const first = lays(true);

			const again = lays(true);
			const outside = lays(false);

			expect(first).toMatchObject({ laid: true, files: 3 });
			// Its parts are gone, so only what it wrote down says they came.
			expect(again).toMatchObject({ laid: true, files: 3, stayed: [] });
			expect(outside).toMatchObject({ laid: true, files: 3, stayed: [] });
		});

		it("is told whole in the fence after a laying outside it, which wrote nothing in the harness's state", {
			timeout: 60_000,
		}, () => {
			const { home, lays } = landed();
			const first = lays(false);

			const again = lays(true);

			expect(first).toMatchObject({ laid: true, files: 3 });
			expect(again).toMatchObject({ laid: true, files: 3, stayed: [] });
			// What a laying in the fence can't write, one outside it doesn't
			// either: each reads what the other wrote down.
			const state = join(home, ".local", "state", "pi", "agentic-harness.pi");
			expect(readdirSync(state)).not.toContain("carry-laid");
		});
	},
);
