import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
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

/** Each case starts two nodes, or four: a busy machine's five seconds is one. */
const TWO_PIS = { timeout: 30_000 };

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "restart-probe-"));
});
afterEach(() => {
	vi.unstubAllEnvs();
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

const user = (content: string) => ({ role: "user", content });

describe(
	"a session begun on one tree and restarted on another",
	TWO_PIS,
	() => {
		it("says what it sent last before the restart and first after", async () => {
			const from = tree("from", { tools: [{ name: "quest" }] });
			const to = tree("to", { tools: [{ name: "hypha" }] });

			const sent = await sentAcrossRestart(STAND_IN, { from, to });

			expect(sent).toMatchObject({
				before: { tools: [{ name: "quest" }], messages: [user("first")] },
				after: {
					tools: [{ name: "hypha" }],
					messages: [user("first"), user("second")],
				},
			});
		});

		it("takes the last of several before it and the first of several after", async () => {
			const from = tree("from", { asides: 2 });

			const sent = await sentAcrossRestart(STAND_IN, { from, to: from });

			expect(sent).toMatchObject({
				before: { metadata: { nth: 3, continued: false } },
				after: { metadata: { nth: 1, continued: true } },
			});
		});

		it("runs each pi off the machine's state and this session's words", async () => {
			const from = tree("from", {});
			const mine = { ...process.env };
			vi.stubEnv("PI_CACHE_RETENTION", "short");
			vi.stubEnv("PI_SESSION_ID", "01a1b240");
			vi.stubEnv("SUBAGENT_RUN_ID", "a-fleet");

			const sent = await sentAcrossRestart(STAND_IN, { from, to: from });

			expect(sent).toMatchObject({
				after: {
					metadata: {
						retention: null,
						session: null,
						fleet: null,
						offline: "1",
						continued: true,
						loads: from,
						args: expect.arrayContaining([
							"--offline",
							"--no-extensions",
							"--no-skills",
							"--no-prompt-templates",
							"--no-context-files",
						]),
					},
				},
				before: { metadata: { continued: false } },
			});
			const { state, agent, config, cwd } = (
				sent as { after: { metadata: Record<string, string> } }
			).after.metadata;
			const sandbox = dirname(agent ?? "");
			expect(agent).not.toBe(mine.PI_CODING_AGENT_DIR);
			expect(state, "its state is the sandbox's").toContain(sandbox);
			expect(config, "and its settings").toContain(sandbox);
			expect(cwd, "and it runs there").toContain(sandbox);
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

		it("weighs nothing where a pi loaded less than the package", async () => {
			const from = tree("from", {});
			const half = piThat(
				`process.stderr.write('Error: Failed to load extension "${from}/extensions/hypha": Failed to load extension: no such module\\n');\n` +
					`await import(${JSON.stringify(STAND_IN.entry)});`,
			);

			expect(await sentAcrossRestart(half, { from, to: from })).toEqual({
				problem: `The pi begun on ${from} did not load the whole package: ${from}/extensions/hypha: no such module`,
			});
		});

		it("says at once why a pi refused its prompt", async () => {
			const from = tree("from", {});
			const refusing = piThat(
				'process.stdin.once("data", () => process.stdout.write(JSON.stringify(' +
					'{ type: "response", id: "restart-probe", success: false, error: "no model is chosen" }) + "\\n"));' +
					"setInterval(() => {}, 1000);",
			);

			expect(await sentAcrossRestart(refusing, { from, to: from })).toEqual({
				problem: `The pi begun on ${from} refused its prompt: no model is chosen`,
			});
		});

		it("gives up on a pi that never settles", async () => {
			const from = tree("from", {});
			const hung = piThat("setInterval(() => {}, 1000);");

			expect(await sentAcrossRestart(hung, { from, to: from }, 300)).toEqual({
				problem: `The pi begun on ${from} had not settled after 1s`,
			});
		});

		it("says what a pi that never settled wrote of why", async () => {
			const from = tree("from", {});
			const hung = piThat(
				'process.stderr.write("waiting on a lock\\n"); setInterval(() => {}, 1000);',
			);

			expect(await sentAcrossRestart(hung, { from, to: from }, 4000)).toEqual({
				problem: `The pi begun on ${from} had not settled after 4s: waiting on a lock`,
			});
		});
	},
);
