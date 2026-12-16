import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sentAcrossRestart } from "../../../../lib/internal/cache/restart-probe.ts";

/**
 * A session is begun on one tree of the package and restarted on
 * another, each in a pi of its own, and what it sent a provider last
 * before the restart and first after it is read back. The pi here is a
 * stand-in that sends what its tree's `request.json` says, so the cases
 * hold what the probe does around a pi, and no pi is loaded.
 */

/** The stand-in pi, which node runs by its path. */
const STAND_IN = {
	node: process.execPath,
	entry: join(import.meta.dirname, "../../../scripts/fixtures/stand-in-pi.mts"),
};

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "restart-probe-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A pi entry script that does only this. */
function piThat(body: string): { node: string; entry: string } {
	const entry = join(dir, "pi.mjs");
	writeFileSync(entry, body);
	return { node: process.execPath, entry };
}

/** A tree of the package whose sessions send `request`. */
function tree(name: string, request: object): string {
	const root = join(dir, name);
	mkdirSync(root, { recursive: true });
	writeFileSync(join(root, "request.json"), JSON.stringify(request));
	return root;
}

describe("a session begun on one tree and restarted on another", () => {
	it("says what it sent last before the restart and first after", async () => {
		const from = tree("from", { tools: [{ name: "quest" }] });
		const to = tree("to", { tools: [{ name: "hypha" }] });

		const sent = await sentAcrossRestart(STAND_IN, { from, to });

		expect(sent).toMatchObject({
			before: { tools: [{ name: "quest" }], said: ["first"] },
			after: { tools: [{ name: "hypha" }], said: ["first", "second"] },
		});
	});

	it("runs each pi off the machine's state and this session's words", async () => {
		const from = tree("from", {});
		const before = { ...process.env };
		process.env.PI_CACHE_RETENTION = "short";
		process.env.PI_SESSION_ID = "01a1b240";
		try {
			const sent = await sentAcrossRestart(STAND_IN, { from, to: from });

			expect(sent).toMatchObject({
				after: {
					retention: null,
					session: null,
					offline: "1",
					continued: true,
					loads: from,
				},
				before: { continued: false },
			});
			const { state, agent } = (sent as { after: Record<string, string> })
				.after;
			expect(state).not.toBe(before.XDG_STATE_HOME);
			expect(agent).not.toBe(before.PI_CODING_AGENT_DIR);
		} finally {
			process.env = before;
		}
	});

	it("says which tree's pi sent nothing, and what it said", async () => {
		const from = tree("from", {});
		const quiet = piThat(
			'process.stderr.write("no model\\n"); process.stdin.resume(); process.stdin.on("end", () => process.exit(1));' +
				'process.stdout.write(JSON.stringify({ type: "agent_settled" }) + "\\n");',
		);

		expect(await sentAcrossRestart(quiet, { from, to: from })).toEqual({
			problem: `The pi begun on ${from} sent no request: no model`,
		});
	});

	it("gives up on a pi that never settles", async () => {
		const from = tree("from", {});
		const hung = piThat("setInterval(() => {}, 1000);");

		expect(await sentAcrossRestart(hung, { from, to: from }, 300)).toEqual({
			problem: `The pi begun on ${from} had not settled after 1s`,
		});
	});
});
