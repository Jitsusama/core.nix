/**
 * Every ask's take names what became of the answer it was given.
 *
 * What a take answers is read loosely (`took.ts`): one that names
 * nothing is read as taken, since a row outlives the load that raised
 * it and an older load's take took what it was given. So nothing but
 * this case holds a take written now to a name, and one that returned
 * nothing where it took nothing would be said taken on the person's
 * list. It reads the takes in the source: an ask is known by the
 * choices it offers, or by the ask it spreads, a few lines above its
 * take.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";

const HARNESS = join(import.meta.dirname, "../../../..");
const NAMES = "(?:TAKEN|LINE|UNTOLD|GONE|UNREAD|UNVOUCHED)";
const NAMED = new RegExp(
	`^return (?:\\w+ \\? )?${NAMES}(?: : ${NAMES})?;$`,
	"u",
);
const TAKE = /^\s*take(?:\(|: \()/u;
const ASK = /^\s*(?:choices: |\.\.\.ask,)/u;

/** How far above its take an ask says its choices, or spreads its ask. */
const ABOVE = 30;

/** Every TypeScript source under `folder`, by path. */
function sources(folder: string): string[] {
	return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
		const path = join(folder, entry.name);
		if (entry.isDirectory()) return sources(path);
		return entry.name.endsWith(".ts") ? [path] : [];
	});
}

/** The statements of the take that starts at `lines[at]`, one a line. */
function bodyOf(lines: readonly string[], at: number): string[] {
	const first = lines[at] ?? "";
	// An arrow with no block answers its one expression.
	const arrow = /[=]> ([^{]+?),?$/u.exec(first);
	if (arrow) return [`return ${arrow[1]};`];
	let depth = 0;
	const body: string[] = [];
	for (const line of lines.slice(at)) {
		depth += line.split("{").length - line.split("}").length;
		if (depth <= 0) break;
		body.push(line.trim());
	}
	return body.slice(1);
}

/** Each ask's take in the source, by where it is, with what is wrong with it. */
function takes(): { where: string; wrong: string[] }[] {
	return ["extensions", "lib"]
		.flatMap((folder) => sources(join(HARNESS, folder)))
		.flatMap((path) => {
			const lines = readFileSync(path, "utf8").split("\n");
			return lines.flatMap((line, at) => {
				const above = lines.slice(Math.max(0, at - ABOVE), at);
				if (!TAKE.test(line) || !above.some((one) => ASK.test(one))) return [];
				const body = bodyOf(lines, at);
				const returns = body.filter((one) => /^return\b/u.test(one));
				const wrong = returns.filter((one) => !NAMED.test(one));
				if (!/^return\b/u.test(body.at(-1) ?? ""))
					wrong.push("ends on no name");
				return [{ where: `${relative(HARNESS, path)}:${at + 1}`, wrong }];
			});
		});
}

describe("an ask's take, as the source has it", () => {
	it("names what became of the answer on every way out", () => {
		const found = takes();

		expect(found.length, "the asks this read knows").toBeGreaterThanOrEqual(6);
		expect(found.filter((take) => take.wrong.length > 0)).toEqual([]);
	});
});
