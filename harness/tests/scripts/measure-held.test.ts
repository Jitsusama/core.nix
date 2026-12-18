/**
 * A daily measure beside a session's pass that holds the ledger's write
 * lock still writes its report, as pi-measure.service didn't at 06:08,
 * 06:49 and 09:30 on 25 November, when all five of its tries met the
 * lock. OXUW1Y wrote the case.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	claimLease,
	readStamp,
} from "../../extensions/spend-workflow/keeper.ts";
import { openDb } from "../../lib/core/internal/sqlite/db.ts";
import { openTurnStore } from "../../lib/core/observability/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { keepOwnLine } from "../../lib/internal/session/own-lines.ts";
import { measure, whileBusy } from "../../scripts/measure.ts";
import { realmSection } from "../../scripts/waits-of-realm.ts";

/** Five tries, each meeting a 5 s busy timeout, fit well inside this. */
const PAST_EVERY_RETRY_MS = 60_000;

const KEPT = ["HOME", "XDG_STATE_HOME", "PI_CODING_AGENT_DIR"] as const;

describe("a measure beside a pass holding the ledger", () => {
	let home: string;
	const kept: Partial<Record<(typeof KEPT)[number], string>> = {};

	beforeEach(() => {
		// The measure finds its ledger and the session logs from these, so
		// a case of its own touches neither of the machine's.
		home = mkdtempSync(join(tmpdir(), "measure-held-"));
		for (const name of KEPT) {
			const value = process.env[name];
			if (value !== undefined) kept[name] = value;
		}
		process.env.HOME = home;
		process.env.XDG_STATE_HOME = join(home, ".local", "state");
		process.env.PI_CODING_AGENT_DIR = join(home, ".pi", "agent");
		mkdirSync(join(home, ".pi", "agent", "sessions"), { recursive: true });
	});

	afterEach(() => {
		for (const name of KEPT) {
			const value = kept[name];
			if (value === undefined) delete process.env[name];
			else process.env[name] = value;
		}
		vi.restoreAllMocks();
		rmSync(home, { recursive: true, force: true });
	});

	it(
		"writes the day's measure from the ledger as it stands, and says it didn't index",
		async () => {
			vi.spyOn(console, "error").mockImplementation(() => undefined);
			const dir = stateDir("observability");
			mkdirSync(dir, { recursive: true });
			const ledger = join(dir, "ledger.db");
			// Shape the ledger, then hold its lease and its write lock, as a
			// keeper's pass over a backlog does for minutes at a time.
			await (await openTurnStore(ledger)).close();
			const release = claimLease(dir);
			expect(release, "the case's own pass took the lease").toBeDefined();
			const holder = await openDb(ledger);
			await holder.exec("BEGIN IMMEDIATE");
			try {
				const out = await whileBusy(
					() =>
						measure({
							now: Date.now(),
							span: "day",
							out: join(home, "measure.md"),
							leaseWaitMs: 0,
						}),
					async () => undefined,
				);
				expect(existsSync(out), "the measure wrote its report").toBe(true);
				expect(readFileSync(out, "utf8")).toContain(
					"this measure didn't index the logs",
				);
			} finally {
				await holder.exec("ROLLBACK");
				await holder.close();
				release?.();
			}
		},
		PAST_EVERY_RETRY_MS,
	);

	it(
		"waits for a pass that frees the lease, then indexes",
		async () => {
			const dir = stateDir("observability");
			mkdirSync(dir, { recursive: true });
			const release = claimLease(dir);
			expect(release, "the case's own pass took the lease").toBeDefined();
			const freed = setTimeout(() => release?.(), 200);
			// One live cell and one line typed to it, where the mesh and the
			// record of his lines keep them, so the section on what cells
			// are for is in the report and reads the folders they are in.
			const session = "019a0000-0000-7000-8000-0000abcd1234";
			const presences = join(stateDir("mesh-workflow"), "presence");
			mkdirSync(presences, { recursive: true });
			writeFileSync(
				join(presences, `${session}.json`),
				JSON.stringify({ session, addresses: ["CELL01"], groups: [] }),
			);
			const now = Date.now();
			expect(
				keepOwnLine(stateDir("own-lines"), {
					at: now - 60_000,
					session,
					machine: "kestrel",
					words: "what is your purpose?",
					how: "typed",
				}),
				"the line was kept",
			).toBeUndefined();
			try {
				const out = await measure({
					now,
					span: "day",
					out: join(home, "measure.md"),
					leaseWaitMs: 60_000,
					leaseLookMs: 50,
				});

				const report = readFileSync(out, "utf8");
				expect(report).toContain("## What Cells Are For");
				expect(report).toContain("## Cell Load, ");
				expect(report).toContain("Of 1 live cell on 1 machine");
				expect(report).toContain("Joel typed 1 line, to 1 cell");
				expect(readFileSync(out, "utf8")).not.toContain("didn't index");
				expect(readStamp(dir)).toMatchObject({ ok: true, by: "measure" });
			} finally {
				clearTimeout(freed);
				release?.();
			}
		},
		PAST_EVERY_RETRY_MS,
	);

	it(
		"indexes and stamps its pass when nobody holds the lease",
		async () => {
			const out = await measure({
				now: Date.now(),
				span: "day",
				out: join(home, "measure.md"),
			});

			const report = readFileSync(out, "utf8");
			expect(report).not.toContain("didn't index");
			expect(report).toContain("\n## Pains This Machine Read on Itself\n");
			expect(report).toContain("\n## Waits on One Named Cell or Machine\n");
			expect(report).not.toContain("Not counted this time");
			// No node here says the work realm is this machine's first.
			expect(report).toContain(
				"- waits-on-one: left out: this machine's mesh is not the work realm's",
			);
			expect(report).toContain(
				"- talk-sorted: left out: this machine's mesh is not the work realm's",
			);
			expect(report).toContain("\n## Hyphae That Stand With No End\n");
			expect(report).toContain(
				"- hyphae-standing: left out: this machine's mesh is not the work realm's",
			);
			expect(readStamp(stateDir("observability"))).toMatchObject({
				ok: true,
				by: "measure",
			});
		},
		PAST_EVERY_RETRY_MS,
	);

	it(
		"holds the nodes behind where it is given what asks the node, and not otherwise",
		async () => {
			const machines = JSON.stringify({
				Ok: {
					Machines: [{ name: "kestrel", state: "ready", revision: 1797400000 }],
				},
			});
			const without = await measure({
				now: Date.now(),
				span: "day",
				out: join(home, "without.md"),
			});
			const out = await measure({
				now: Date.now(),
				span: "day",
				out: join(home, "measure.md"),
				nodes: async (program, args) =>
					program === "mycelium" && args[0] === "machines"
						? machines
						: undefined,
			});

			expect(readFileSync(without, "utf8")).not.toContain("Nodes Behind");
			expect(readFileSync(out, "utf8")).toMatch(
				/\n## Nodes Behind Green\n\n.*behind: \*\*none\*\* of 1 that said/,
			);
		},
		PAST_EVERY_RETRY_MS,
	);

	it(
		"ends a day by writing the runs as a count a run from another machine may read",
		async () => {
			const now = Date.now();
			const day = new Date(now - 86_400_000).toISOString().slice(0, 10);
			const nodes = join(home, ".local", "state", "mycelium");
			mkdirSync(nodes, { recursive: true });
			writeFileSync(join(nodes, "realm"), "work\n");
			writeFileSync(
				join(nodes, "runs.jsonl"),
				`${JSON.stringify({
					run: "kestrel.1",
					at: `${day}T12:00:00Z`,
					by: { Agent: "fence" },
					sessions: [],
					from: "kestrel",
					on: "osprey",
					folder: null,
					command: ["true"],
				})}\n`,
			);

			const out = await measure({
				now,
				span: "day",
				out: join(home, "measure.md"),
				// This machine is asked for the file the measure has just written.
				realm: (of) =>
					realmSection(
						of,
						() => ["kestrel"],
						async () =>
							readFileSync(
								join(stateDir("counts"), of, "waits-on-one.json"),
								"utf8",
							),
					),
			});
			const week = await measure({
				now,
				span: "week",
				out: join(home, "week.md"),
			});

			const report = readFileSync(out, "utf8");
			expect(report).toContain(
				"\n## Counts a Run From Another Machine May Read\n",
			);
			expect(report).toContain("- runs-by-pair: written, ");
			expect(report).toContain(
				"\n## What the Judge Let Leave This Machine, on ",
			);
			expect(report).toContain("- judge-answers: ");
			expect(report).toContain("\n## What the Busiest Cells Were Sent, ");
			expect(report).toContain("- talk-sorted: written, 1 rows");
			expect(report).toContain("- hyphae-standing: written, 1 rows");
			expect(report).toContain(
				`\n## What Sessions Were Told of Their Own Record, ${day}\n`,
			);
			expect(report).toContain("- readings-day: written, 1 rows");
			expect(report).toContain(`\n## Strains Sensed Here, ${day}\n`);
			expect(report).toContain("- strains-sensed: written, 1 rows");
			expect(readFileSync(week, "utf8")).not.toContain(
				"Counts a Run From Another Machine May Read",
			);
			const written: unknown = JSON.parse(
				readFileSync(
					join(stateDir("counts"), day, "runs-by-pair.json"),
					"utf8",
				),
			);
			expect(written).toMatchObject({
				schema: "pi.counts/1",
				section: "runs-by-pair",
				day,
				rows: [{ kind: "pair", began: 1, "no-end": 1 }],
			});
			expect(report).toContain("- waits-on-one: written, ");
			expect(report).toMatch(
				new RegExp(
					`\\n## Waits on One Named Cell or Machine Across the Realm, ${day}\\n\\n1 of the 1 machines asked gave their day\\.[^]*\\n\\| kestrel \\| 0 \\| 0 \\| 0 \\| 0 \\| 0 \\|\\n`,
				),
			);
			const waits: unknown = JSON.parse(
				readFileSync(
					join(stateDir("counts"), day, "waits-on-one.json"),
					"utf8",
				),
			);
			expect(waits).toMatchObject({
				section: "waits-on-one",
				day,
				rows: expect.arrayContaining([
					expect.objectContaining({ kind: "day", day, needless: 0 }),
					expect.objectContaining({ kind: "act", act: "merge", waits: 0 }),
				]),
			});

			// The asks that reached the person are written beside them, a row
			// a day, the closed day's among them.
			expect(report).toContain("- asks-reached: written, ");
			const asks: unknown = JSON.parse(
				readFileSync(
					join(stateDir("counts"), day, "asks-reached.json"),
					"utf8",
				),
			);
			expect(asks).toMatchObject({
				section: "asks-reached",
				day,
				rows: expect.arrayContaining([
					expect.objectContaining({ kind: "day", day, asks: 0, open: 0 }),
				]),
			});

			// A second realm's sessions log beside the first's, and no log
			// says its realm: the waits are then read from the logs this
			// realm's record of sessions names, and a count that can't tell
			// its sessions apart stays on this machine.
			mkdirSync(join(stateDir("measure"), "..", "realms", "home"), {
				recursive: true,
			});
			const waited = (session: string, on: string) => {
				const at = Date.parse(`${day}T12:00:00.000Z`);
				writeFileSync(
					join(home, ".pi", "agent", "sessions", `${day}_${session}.jsonl`),
					[
						{
							type: "custom",
							customType: "standing",
							data: { waitingOn: { text: on, at } },
							timestamp: `${day}T12:00:00.000Z`,
						},
						{ type: "message", timestamp: `${day}T14:00:00.000Z` },
					]
						.map((line) => JSON.stringify(line))
						.join("\n"),
				);
			};
			waited("tern", "the laptop's update");
			waited("osprey", "a restart of the desktop");
			const named = join(stateDir("quest-workflow"), "sessions");
			mkdirSync(named, { recursive: true });
			writeFileSync(join(named, "tern.json"), "{}");
			const both = await measure({
				now,
				span: "day",
				out: join(home, "both.md"),
			});
			expect(readFileSync(both, "utf8")).toContain(
				"\nRead from the logs of this realm's sessions alone, 1 of them: this machine keeps another realm's sessions too, and 1 logs this realm's record of sessions doesn't name were not read.\n",
			);
			expect(readFileSync(both, "utf8")).toContain("- waits-on-one: written, ");
			const alone: unknown = JSON.parse(
				readFileSync(
					join(stateDir("counts"), day, "waits-on-one.json"),
					"utf8",
				),
			);
			expect(
				alone,
				"only the session this realm's record names is counted",
			).toMatchObject({
				rows: expect.arrayContaining([
					expect.objectContaining({
						kind: "day",
						day,
						sessions: 1,
						"one-place": 1,
					}),
					expect.objectContaining({
						kind: "day-act",
						act: "restart",
						waits: 0,
					}),
				]),
			});
			expect(readFileSync(both, "utf8")).toContain(
				"- asks-reached: left out: this machine's sessions are of more than one realm",
			);
		},
		PAST_EVERY_RETRY_MS,
	);
});
