/**
 * A host started as its unit starts it, on the node the host's pi runs
 * on, keeps what node stripped of its TypeScript, so its next start reads
 * that back rather than loading node's stripper. The tests' own node is
 * one the cache stands aside on, so only this lane sees it keep anything
 * (scripts/pi-host.test.ts checks the order on any node). pi-carry,
 * which a session's move starts on that same node before its pi, keeps
 * it the same way (scripts/pi-carry-starts-stripped.process.test.ts
 * checks its order).
 */
import { execFile, execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { whyNot } from "../../../lib/internal/stripped-source.mjs";
import { ROOT_FILE } from "../../../lib/internal/stripped-source-sweep.mjs";
import { KEPT_UNDER, keptReads } from "../../scripts/support/kept-source.ts";
import { hostNodeFor } from "../end-to-end/support/host-pi.ts";

const run = promisify(execFile);
const SCRIPT = join(
	import.meta.dirname,
	"..",
	"..",
	"..",
	"scripts",
	"pi-host.mjs",
);
/** pi-carry's entry, as a node and a room's bar start it. */
const CARRY = join(SCRIPT, "..", "pi-carry.ts");
/** How long a host refused for want of its proof may take, under a busy machine. */
const ONE_RUN_MS = 20_000;

/**
 * What the cache reads of the node it runs in, said as JSON: its
 * version and its hooks. Whether it strips types and keeps source maps
 * is the host's start's to say, not the node's.
 */
const NODE_FACTS = `
const m = require("node:module");
console.log(JSON.stringify({
	version: process.version,
	hooks: typeof m.registerHooks === "function" && typeof m.stripTypeScriptTypes === "function",
}));
`;

let node = "";
let home = "";
beforeEach(({ skip }) => {
	node = hostNodeFor(skip);
	// A host's node the cache stands aside on keeps nothing to find, so
	// it is asked what the cache asks of the node it runs in.
	const aside = whyNot({
		env: {},
		typescript: "strip",
		sourceMaps: false,
		...JSON.parse(execFileSync(node, ["-e", NODE_FACTS], { encoding: "utf8" })),
	});
	if (aside !== undefined) skip(`the host's node: ${aside}`);
	home = realpathSync(mkdtempSync(join(tmpdir(), "h2-stripped-start-")));
});
afterEach(() => {
	rmSync(home, { recursive: true, force: true });
});

/**
 * The entries the cache kept under `home`, by name: whole ones, not its
 * root files or a write's `.part` left torn.
 */
function keptUnder(state: string): string[] {
	return readdirSync(join(state, ...KEPT_UNDER), {
		recursive: true,
		withFileTypes: true,
	})
		.filter(
			(entry) =>
				entry.isFile() &&
				entry.name !== ROOT_FILE &&
				!entry.name.endsWith(".part"),
		)
		.map((entry) => entry.name);
}

describe("a host's start on the host's node", { timeout: ONE_RUN_MS }, () => {
	it("keeps what node stripped of the host's TypeScript", async () => {
		const state = join(home, ".local", "state");
		// With no realm named, host/service/address.ts refuses it, so its
		// TypeScript has loaded by then.
		const ran = await run(node, [SCRIPT, "attended"], {
			env: {
				PATH: process.env.PATH,
				HOME: home,
				TMPDIR: home,
				XDG_STATE_HOME: state,
			},
			timeout: ONE_RUN_MS,
		}).then(
			() => "ran on, unrefused",
			(failed: { stderr?: string }) => failed.stderr ?? "",
		);
		expect(ran).toMatch(/needs MYCELIUM_REALM/u);
		expect(keptUnder(state), ran).not.toEqual([]);
	});
});

describe("pi-carry's start on the host's node", { timeout: ONE_RUN_MS }, () => {
	it("keeps what node stripped of the carry's TypeScript, and a second start runs what was kept", async () => {
		const state = join(home, ".local", "state");
		// Asked where a session with no record begins, it answers
		// nothing and has loaded the whole of the carry by then.
		const begins = () =>
			run(node, [CARRY, "begins", "--session", "01a19111-begins"], {
				env: {
					PATH: process.env.PATH,
					HOME: home,
					TMPDIR: home,
					XDG_STATE_HOME: state,
				},
				timeout: ONE_RUN_MS,
			});

		const first = await begins();
		expect(first.stdout).toBe("");

		// The carry program's own entry, put in other words: a second
		// start that says them read the entry rather than strip the file.
		keptReads(
			state,
			realpathSync(join(CARRY, "..", "carry", "pi-carry.ts")),
			'process.stdout.write("read back\\n");\n',
		);

		const second = await begins();

		expect(second.stdout, second.stderr).toBe("read back\n");
	});
});
