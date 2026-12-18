/**
 * Every file that hears a session's shutdown says, in one table, what
 * it does when the session is frozen at a park in place of quitting.
 *
 * On a room a parked session asks its node to freeze it where it
 * stands (`extensions/park-workflow/freeze.ts`), and no shutdown runs,
 * since the process may run again. Its node may end it frozen at any
 * instant, and the wake after that is a cold start that must find all
 * a quit would have left. So whatever a shutdown writes for a later
 * start has to be written before the freeze, and a handler added with
 * such a write and no thought of the freeze loses it, silently, on the
 * machines that freeze and nowhere else.
 *
 * So each file that names the event has a row, a file of its own under
 * `data/shutdowns/` named for it (`lib/a.ts` makes
 * `data/shutdowns/lib+a.ts.json`, so two changes that each add one
 * share no path), which says `where`, `why` and `at`:
 *
 * - `before-freeze`: what its shutdown writes for a start after a park
 *   is written before the node is asked, through `acrossFreeze`
 *   (`lib/internal/session/freeze.ts`), by the file itself or the one
 *   its `by` names. This fails where that file joins no freeze.
 * - `at-thaw`: nothing is written, and its part of a start after a
 *   park is done as the process runs again, by the file its `by` names.
 * - `harmless`: it ends only what lives in the process, or what no
 *   start after a park reads.
 *
 * It fails on a file with no row, a row whose file hears no shutdown
 * any more, and a row that doesn't read. What it can't hold is the
 * `why`, which is prose, and whether a file said harmless is: that is
 * a reviewer's, and the process case that ends a frozen pi and wakes
 * it cold (`tests/extensions/park-workflow/`) shows the whole.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { extensionOf, packageFiles } from "../code/package-files.ts";
import {
	hearsShutdown,
	SHUTDOWN_ROWS,
	shutdownFaults,
	shutdownRowFile,
} from "./shutdowns.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The extensions of the files read for the event. */
const READ = new Set(["ts", "mts", "mjs", "cjs", "js"]);

/** How long reading every code file may take in a whole-suite run. */
const WALK_MS = 300_000;

/** Whether a file of the package is code that may hear a shutdown. */
function isRead(file: string): boolean {
	return (
		READ.has(extensionOf(file)) &&
		!file.startsWith("tests/") &&
		!file.split("/").includes("node_modules") &&
		!/\.d\.m?ts$/.test(file)
	);
}

/** A planted row for `where`. */
const row = (where: string, at: string, by?: string) => ({
	where,
	at,
	...(by === undefined ? {} : { by }),
	why: "A planted row.",
});

/** A planted table of these rows, a file each. */
const table = (...rows: ReturnType<typeof row>[]) =>
	new Map<string, unknown>(
		rows.map((one) => [shutdownRowFile(one.where), one]),
	);

const HEARS = 'pi.on("session_shutdown", () => stop());';
const JOINS = `${HEARS}\nacrossFreeze(pi, { end: () => keep() });`;

describe("what each shutdown handler does at a freeze", () => {
	it(
		"holds for the tree: each file that hears a shutdown has its row, and each row holds",
		() => {
			const sources = new Map<string, string>();
			const rows = new Map<string, unknown>();
			for (const file of packageFiles(ROOT)) {
				if (file.startsWith(SHUTDOWN_ROWS) && extensionOf(file) === "json") {
					const text = readFileSync(join(ROOT, file), "utf8");
					try {
						rows.set(file, JSON.parse(text) as unknown);
					} catch {
						// No JSON is no row, which the rule says of the file.
						rows.set(file, text);
					}
				} else if (isRead(file)) {
					sources.set(file, readFileSync(join(ROOT, file), "utf8"));
				}
			}

			expect(shutdownFaults(sources, rows)).toEqual([]);
			expect(
				[...sources.values()].filter(hearsShutdown).length,
				"the walk read the code",
			).toBeGreaterThan(50);
		},
		WALK_MS,
	);

	it("names the row file", () => {
		expect(shutdownRowFile("extensions/a-workflow/index.ts")).toBe(
			"data/shutdowns/extensions+a-workflow+index.ts.json",
		);
	});

	it("fails on a file that hears a shutdown and has no row, saying where the row goes", () => {
		const faults = shutdownFaults(
			new Map([
				["lib/a.ts", HEARS],
				["lib/b.ts", "export const b = 1;"],
			]),
			new Map(),
		);

		expect(faults).toHaveLength(1);
		expect(faults[0]).toContain("lib/a.ts hears a session's shutdown");
		expect(faults[0]).toContain("data/shutdowns/lib+a.ts.json");
	});

	it("passes a file said harmless, one that joins the freeze itself and one another joins for", () => {
		expect(
			shutdownFaults(
				new Map([
					["lib/a.ts", HEARS],
					["lib/b.ts", JOINS],
					["lib/c.ts", HEARS],
					["lib/d.ts", HEARS],
					["lib/frozen.ts", "acrossFreeze(pi, { end });"],
				]),
				table(
					row("lib/a.ts", "harmless"),
					row("lib/b.ts", "before-freeze"),
					row("lib/c.ts", "before-freeze", "lib/frozen.ts"),
					row("lib/d.ts", "at-thaw", "lib/frozen.ts"),
				),
			),
		).toEqual([]);
	});

	it("fails on a row said before-freeze whose file joins no freeze", () => {
		const faults = shutdownFaults(
			new Map([
				["lib/a.ts", HEARS],
				["lib/c.ts", HEARS],
				["lib/other.ts", "export const other = 1;"],
			]),
			table(
				row("lib/a.ts", "before-freeze"),
				row("lib/c.ts", "before-freeze", "lib/other.ts"),
			),
		);

		expect(faults).toEqual([
			"data/shutdowns/lib+a.ts.json says before-freeze, and lib/a.ts joins no freeze: it calls no acrossFreeze",
			"data/shutdowns/lib+c.ts.json says before-freeze, and lib/other.ts joins no freeze: it calls no acrossFreeze",
		]);
	});

	it("fails on a row whose file is gone or hears no shutdown any more", () => {
		const faults = shutdownFaults(
			new Map([["lib/a.ts", "export const a = 1;"]]),
			table(row("lib/a.ts", "harmless"), row("lib/gone.ts", "harmless")),
		);

		expect(faults).toEqual([
			"data/shutdowns/lib+a.ts.json is a row for lib/a.ts, which hears no shutdown: take the row out",
			"data/shutdowns/lib+gone.ts.json is a row for lib/gone.ts, which hears no shutdown: take the row out",
		]);
	});

	it("fails on a row that doesn't read, is kept under another name or names a file that isn't", () => {
		const sources = new Map([["lib/a.ts", HEARS]]);
		const at = (held: unknown, file = "data/shutdowns/lib+a.ts.json") =>
			shutdownFaults(sources, new Map([[file, held]]));

		expect(at("{")[0]).toContain("is no JSON object");
		expect(at({ at: "harmless", why: "w" })[0]).toContain("names no `where`");
		expect(at({ where: "lib/a.ts", at: "later", why: "w" })[0]).toContain(
			'says `at` is "later"',
		);
		expect(at({ where: "lib/a.ts", at: "harmless", why: " " })[0]).toContain(
			"says no `why`",
		);
		expect(
			at(row("lib/a.ts", "harmless"), "data/shutdowns/a.json").join("\n"),
		).toContain("whose file is data/shutdowns/lib+a.ts.json");
		expect(at(row("lib/a.ts", "harmless", "lib/a.ts"))[0]).toContain(
			"a `by` that does nothing",
		);
		expect(at(row("lib/a.ts", "at-thaw"))[0]).toContain("names no `by`");
		expect(at(row("lib/a.ts", "at-thaw", "lib/none.ts"))[0]).toContain(
			"names lib/none.ts, which is no file",
		);
	});
});
